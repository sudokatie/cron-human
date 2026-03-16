use crate::cron::ast::{CronExpression, CronField};
use crate::error::CronHumanError;
use crate::natural::schedule::{DayOfMonth, Days, Frequency, Period, Schedule};

pub fn to_cron(schedule: &Schedule) -> Result<CronExpression, CronHumanError> {
    let minute = convert_minute(schedule);
    let hour = convert_hour(schedule);
    let day_of_month = convert_day_of_month(schedule);
    let month = convert_month(schedule);
    let day_of_week = convert_day_of_week(schedule);

    Ok(CronExpression::new(minute, hour, day_of_month, month, day_of_week))
}

fn convert_month(schedule: &Schedule) -> CronField {
    match &schedule.frequency {
        Some(Frequency::EveryYear) => CronField::Specific(1), // January
        _ => CronField::Any,
    }
}

fn convert_minute(schedule: &Schedule) -> CronField {
    match &schedule.frequency {
        Some(Frequency::EveryMinute) => CronField::Any,
        Some(Frequency::EveryNMinutes(n)) => CronField::Step {
            base: Box::new(CronField::Any),
            step: *n,
        },
        Some(Frequency::Twice(Period::Day)) => CronField::Specific(0),
        _ => {
            if let Some(time) = &schedule.time {
                CronField::Specific(time.minute)
            } else if !schedule.times.is_empty() {
                CronField::Specific(schedule.times[0].minute)
            } else {
                CronField::Specific(0)
            }
        }
    }
}

fn convert_hour(schedule: &Schedule) -> CronField {
    match &schedule.frequency {
        Some(Frequency::EveryMinute) => CronField::Any,
        Some(Frequency::EveryNMinutes(_)) => {
            if let Some(range) = &schedule.time_range {
                CronField::Range {
                    start: range.start.hour,
                    end: range.end.hour,
                }
            } else {
                CronField::Any
            }
        }
        Some(Frequency::EveryHour) => CronField::Any,
        Some(Frequency::EveryNHours(n)) => CronField::Step {
            base: Box::new(CronField::Any),
            step: *n,
        },
        Some(Frequency::Twice(Period::Day)) => {
            // 0,12 for twice daily
            CronField::List(vec![CronField::Specific(0), CronField::Specific(12)])
        }
        Some(Frequency::Twice(Period::Week)) => {
            // For twice weekly, use default time or 0
            if let Some(time) = &schedule.time {
                CronField::Specific(time.hour)
            } else {
                CronField::Specific(0)
            }
        }
        _ => {
            // Use time if specified
            if let Some(time) = &schedule.time {
                CronField::Specific(time.hour)
            } else if !schedule.times.is_empty() {
                let hours: Vec<CronField> = schedule
                    .times
                    .iter()
                    .map(|t| CronField::Specific(t.hour))
                    .collect();
                CronField::List(hours)
            } else if let Some(range) = &schedule.time_range {
                CronField::Range {
                    start: range.start.hour,
                    end: range.end.hour,
                }
            } else {
                CronField::Specific(0)
            }
        }
    }
}

fn convert_day_of_month(schedule: &Schedule) -> CronField {
    // Handle explicit day_of_month first
    match &schedule.day_of_month {
        Some(DayOfMonth::Specific(days)) => {
            if days.len() == 1 {
                return CronField::Specific(days[0]);
            } else {
                return CronField::List(days.iter().map(|d| CronField::Specific(*d)).collect());
            }
        }
        Some(DayOfMonth::First) => return CronField::Specific(1),
        Some(DayOfMonth::Last) => {
            // Last day isn't standard cron - approximate with 28 for now
            return CronField::Specific(28);
        }
        None => {}
    }
    
    // Handle frequency-based day_of_month
    match &schedule.frequency {
        Some(Frequency::EveryMonth) | Some(Frequency::EveryYear) => CronField::Specific(1),
        _ => CronField::Any,
    }
}

fn convert_day_of_week(schedule: &Schedule) -> CronField {
    match &schedule.days {
        Some(Days::Weekdays) => CronField::Range { start: 1, end: 5 },
        Some(Days::Weekends) => CronField::List(vec![CronField::Specific(0), CronField::Specific(6)]),
        Some(Days::Specific(days)) => {
            if days.len() == 1 {
                CronField::Specific(days[0].as_u8())
            } else {
                CronField::List(days.iter().map(|d| CronField::Specific(d.as_u8())).collect())
            }
        }
        None => {
            match &schedule.frequency {
                // EveryWeek defaults to Sunday
                Some(Frequency::EveryWeek) => CronField::Specific(0),
                // For twice weekly with no specific days, use Sun and Wed
                Some(Frequency::Twice(Period::Week)) => {
                    CronField::List(vec![CronField::Specific(0), CronField::Specific(3)])
                }
                _ => CronField::Any,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::natural::parser::parse_natural;

    fn parse_and_convert(input: &str) -> String {
        let schedule = parse_natural(input).unwrap();
        to_cron(&schedule).unwrap().to_string()
    }

    #[test]
    fn test_every_minute() {
        assert_eq!(parse_and_convert("every minute"), "* * * * *");
    }

    #[test]
    fn test_every_5_minutes() {
        assert_eq!(parse_and_convert("every 5 minutes"), "*/5 * * * *");
    }

    #[test]
    fn test_every_hour() {
        assert_eq!(parse_and_convert("every hour"), "0 * * * *");
    }

    #[test]
    fn test_daily() {
        assert_eq!(parse_and_convert("daily"), "0 0 * * *");
    }

    #[test]
    fn test_daily_at_9am() {
        assert_eq!(parse_and_convert("daily at 9am"), "0 9 * * *");
    }

    #[test]
    fn test_every_weekday() {
        assert_eq!(parse_and_convert("every weekday"), "0 0 * * 1-5");
    }

    #[test]
    fn test_weekday_at_9am() {
        assert_eq!(parse_and_convert("every weekday at 9am"), "0 9 * * 1-5");
    }

    #[test]
    fn test_every_monday() {
        assert_eq!(parse_and_convert("every monday"), "0 0 * * 1");
    }

    #[test]
    fn test_monday_wednesday_friday() {
        let result = parse_and_convert("every monday and wednesday and friday");
        assert!(result.contains("1,3,5") || result.ends_with("1,3,5"));
    }

    #[test]
    fn test_twice_daily() {
        let result = parse_and_convert("twice daily");
        assert!(result.contains("0,12"));
    }

    #[test]
    fn test_on_15th() {
        let result = parse_and_convert("on the 15th");
        assert!(result.contains(" 15 "));
    }

    #[test]
    fn test_every_15_minutes_business_hours() {
        let result = parse_and_convert("every 15 minutes during business hours");
        assert!(result.starts_with("*/15"));
        assert!(result.contains("9-17"));
        assert!(result.ends_with("1-5"));
    }
}
