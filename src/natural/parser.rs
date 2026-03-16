use crate::error::CronHumanError;
use crate::natural::schedule::{
    DayOfMonth, Days, Frequency, Period, Schedule, Time, TimeRange, Weekday,
};
use crate::natural::tokenizer::{tokenize, Token, TokenStream};

/// Parse natural language with default business hours (9-17)
pub fn parse_natural(input: &str) -> Result<Schedule, CronHumanError> {
    parse_natural_with_config(input, 9, 17)
}

/// Parse natural language with configurable business hours
pub fn parse_natural_with_config(
    input: &str,
    business_hours_start: u8,
    business_hours_end: u8,
) -> Result<Schedule, CronHumanError> {
    let tokens = tokenize(input);
    if tokens.is_empty() {
        return Err(CronHumanError::UnparseableInput {
            input: input.to_string(),
            suggestion: None,
        });
    }

    let mut stream = TokenStream::new(tokens);
    let mut schedule = Schedule::default();
    let business_start = business_hours_start;
    let business_end = business_hours_end;

    while !stream.is_empty() {
        match stream.peek() {
            Some(Token::Every) | Some(Token::Each) => {
                stream.advance();
                parse_every(&mut stream, &mut schedule)?;
            }
            Some(Token::Hourly) => {
                stream.advance();
                schedule.frequency = Some(Frequency::EveryHour);
            }
            Some(Token::Daily) => {
                stream.advance();
                schedule.frequency = Some(Frequency::EveryDay);
            }
            Some(Token::Weekly) => {
                stream.advance();
                schedule.frequency = Some(Frequency::EveryWeek);
            }
            Some(Token::Monthly) => {
                stream.advance();
                schedule.frequency = Some(Frequency::EveryMonth);
            }
            Some(Token::Yearly) | Some(Token::Annually) => {
                stream.advance();
                schedule.frequency = Some(Frequency::EveryYear);
            }
            Some(Token::Twice) => {
                stream.advance();
                parse_twice(&mut stream, &mut schedule)?;
            }
            Some(Token::At) => {
                stream.advance();
                parse_at(&mut stream, &mut schedule)?;
            }
            Some(Token::On) => {
                stream.advance();
                parse_on(&mut stream, &mut schedule)?;
            }
            Some(Token::Between) => {
                stream.advance();
                parse_between(&mut stream, &mut schedule)?;
            }
            Some(Token::During) => {
                stream.advance();
                parse_during_with_config(&mut stream, &mut schedule, business_start, business_end)?;
            }
            Some(Token::Time { .. }) => {
                parse_time_token(&mut stream, &mut schedule)?;
            }
            Some(Token::Weekday) | Some(Token::Weekdays) => {
                stream.advance();
                schedule.days = Some(Days::Weekdays);
            }
            Some(Token::Weekend) | Some(Token::Weekends) => {
                stream.advance();
                schedule.days = Some(Days::Weekends);
            }
            Some(Token::And) | Some(Token::Or) => {
                stream.advance();
            }
            Some(Token::Unknown(s)) => {
                let s = s.clone();
                return Err(CronHumanError::UnparseableInput {
                    input: input.to_string(),
                    suggestion: suggest_for_unknown(&s),
                });
            }
            _ => {
                stream.advance();
            }
        }
    }

    Ok(schedule)
}

fn parse_every(stream: &mut TokenStream, schedule: &mut Schedule) -> Result<(), CronHumanError> {
    match stream.peek() {
        Some(Token::Number(n)) => {
            let n = *n;
            stream.advance();
            match stream.peek() {
                Some(Token::Minute) | Some(Token::Minutes) => {
                    stream.advance();
                    schedule.frequency = Some(Frequency::EveryNMinutes(n));
                }
                Some(Token::Hour) | Some(Token::Hours) => {
                    stream.advance();
                    schedule.frequency = Some(Frequency::EveryNHours(n));
                }
                Some(Token::Day) | Some(Token::Days) => {
                    stream.advance();
                    schedule.frequency = Some(Frequency::EveryNDays(n));
                }
                _ => {}
            }
        }
        Some(Token::Other) => {
            stream.advance();
            match stream.peek() {
                Some(Token::Day) | Some(Token::Days) => {
                    stream.advance();
                    schedule.frequency = Some(Frequency::EveryNDays(2));
                }
                Some(Token::Week) | Some(Token::Weeks) => {
                    stream.advance();
                    schedule.frequency = Some(Frequency::EveryNDays(14));
                }
                _ => {}
            }
        }
        Some(Token::Minute) | Some(Token::Minutes) => {
            stream.advance();
            schedule.frequency = Some(Frequency::EveryMinute);
        }
        Some(Token::Hour) | Some(Token::Hours) => {
            stream.advance();
            schedule.frequency = Some(Frequency::EveryHour);
        }
        Some(Token::Day) | Some(Token::Days) => {
            stream.advance();
            schedule.frequency = Some(Frequency::EveryDay);
        }
        Some(Token::Week) | Some(Token::Weeks) => {
            stream.advance();
            schedule.frequency = Some(Frequency::EveryWeek);
        }
        Some(Token::Month) | Some(Token::Months) => {
            stream.advance();
            schedule.frequency = Some(Frequency::EveryMonth);
        }
        Some(Token::Year) | Some(Token::Years) => {
            stream.advance();
            schedule.frequency = Some(Frequency::EveryYear);
        }
        Some(Token::Weekday) | Some(Token::Weekdays) => {
            stream.advance();
            schedule.days = Some(Days::Weekdays);
        }
        Some(Token::Weekend) | Some(Token::Weekends) => {
            stream.advance();
            schedule.days = Some(Days::Weekends);
        }
        Some(Token::Monday) => {
            stream.advance();
            parse_day_list(stream, schedule, Weekday::Monday)?;
        }
        Some(Token::Tuesday) => {
            stream.advance();
            parse_day_list(stream, schedule, Weekday::Tuesday)?;
        }
        Some(Token::Wednesday) => {
            stream.advance();
            parse_day_list(stream, schedule, Weekday::Wednesday)?;
        }
        Some(Token::Thursday) => {
            stream.advance();
            parse_day_list(stream, schedule, Weekday::Thursday)?;
        }
        Some(Token::Friday) => {
            stream.advance();
            parse_day_list(stream, schedule, Weekday::Friday)?;
        }
        Some(Token::Saturday) => {
            stream.advance();
            parse_day_list(stream, schedule, Weekday::Saturday)?;
        }
        Some(Token::Sunday) => {
            stream.advance();
            parse_day_list(stream, schedule, Weekday::Sunday)?;
        }
        _ => {}
    }
    Ok(())
}

fn parse_day_list(
    stream: &mut TokenStream,
    schedule: &mut Schedule,
    first_day: Weekday,
) -> Result<(), CronHumanError> {
    let mut days = vec![first_day];

    while matches!(stream.peek(), Some(Token::And) | Some(Token::Or)) {
        stream.advance();
        match stream.peek() {
            Some(Token::Monday) => {
                stream.advance();
                days.push(Weekday::Monday);
            }
            Some(Token::Tuesday) => {
                stream.advance();
                days.push(Weekday::Tuesday);
            }
            Some(Token::Wednesday) => {
                stream.advance();
                days.push(Weekday::Wednesday);
            }
            Some(Token::Thursday) => {
                stream.advance();
                days.push(Weekday::Thursday);
            }
            Some(Token::Friday) => {
                stream.advance();
                days.push(Weekday::Friday);
            }
            Some(Token::Saturday) => {
                stream.advance();
                days.push(Weekday::Saturday);
            }
            Some(Token::Sunday) => {
                stream.advance();
                days.push(Weekday::Sunday);
            }
            _ => break,
        }
    }

    schedule.days = Some(Days::Specific(days));
    Ok(())
}

fn parse_twice(stream: &mut TokenStream, schedule: &mut Schedule) -> Result<(), CronHumanError> {
    match stream.peek() {
        Some(Token::Daily) | Some(Token::Day) => {
            stream.advance();
            schedule.frequency = Some(Frequency::Twice(Period::Day));
        }
        Some(Token::Weekly) | Some(Token::Week) => {
            stream.advance();
            schedule.frequency = Some(Frequency::Twice(Period::Week));
        }
        _ => {
            schedule.frequency = Some(Frequency::Twice(Period::Day));
        }
    }
    Ok(())
}

fn parse_at(stream: &mut TokenStream, schedule: &mut Schedule) -> Result<(), CronHumanError> {
    match stream.peek() {
        Some(Token::Time { hour, minute, .. }) => {
            let h = *hour;
            let m = *minute;
            stream.advance();

            // Check for "and" to add multiple times
            if matches!(stream.peek(), Some(Token::And)) {
                stream.advance();
                if let Some(Token::Time {
                    hour: h2,
                    minute: m2,
                    ..
                }) = stream.peek()
                {
                    schedule.times.push(Time { hour: h, minute: m });
                    schedule.times.push(Time {
                        hour: *h2,
                        minute: *m2,
                    });
                    stream.advance();
                    return Ok(());
                }
            }

            schedule.time = Some(Time { hour: h, minute: m });
        }
        Some(Token::Noon) => {
            stream.advance();
            schedule.time = Some(Time { hour: 12, minute: 0 });
        }
        Some(Token::Midnight) => {
            stream.advance();
            schedule.time = Some(Time { hour: 0, minute: 0 });
        }
        Some(Token::Number(n)) => {
            let h = *n;
            stream.advance();
            schedule.time = Some(Time { hour: h, minute: 0 });
        }
        _ => {}
    }
    Ok(())
}

fn parse_on(stream: &mut TokenStream, schedule: &mut Schedule) -> Result<(), CronHumanError> {
    match stream.peek() {
        Some(Token::Weekday) | Some(Token::Weekdays) => {
            stream.advance();
            schedule.days = Some(Days::Weekdays);
        }
        Some(Token::Weekend) | Some(Token::Weekends) => {
            stream.advance();
            schedule.days = Some(Days::Weekends);
        }
        Some(Token::Ordinal(n)) => {
            let day = *n;
            stream.advance();
            schedule.day_of_month = Some(DayOfMonth::Specific(vec![day]));
        }
        Some(Token::First) => {
            stream.advance();
            if matches!(stream.peek(), Some(Token::Day)) {
                stream.advance();
                schedule.day_of_month = Some(DayOfMonth::First);
            }
        }
        Some(Token::Last) => {
            stream.advance();
            if matches!(stream.peek(), Some(Token::Day)) {
                stream.advance();
                schedule.day_of_month = Some(DayOfMonth::Last);
            }
        }
        Some(Token::Monday) => {
            stream.advance();
            parse_day_list(stream, schedule, Weekday::Monday)?;
        }
        Some(Token::Tuesday) => {
            stream.advance();
            parse_day_list(stream, schedule, Weekday::Tuesday)?;
        }
        Some(Token::Wednesday) => {
            stream.advance();
            parse_day_list(stream, schedule, Weekday::Wednesday)?;
        }
        Some(Token::Thursday) => {
            stream.advance();
            parse_day_list(stream, schedule, Weekday::Thursday)?;
        }
        Some(Token::Friday) => {
            stream.advance();
            parse_day_list(stream, schedule, Weekday::Friday)?;
        }
        Some(Token::Saturday) => {
            stream.advance();
            parse_day_list(stream, schedule, Weekday::Saturday)?;
        }
        Some(Token::Sunday) => {
            stream.advance();
            parse_day_list(stream, schedule, Weekday::Sunday)?;
        }
        _ => {}
    }
    Ok(())
}

fn parse_between(stream: &mut TokenStream, schedule: &mut Schedule) -> Result<(), CronHumanError> {
    let start = match stream.peek() {
        Some(Token::Time { hour, minute, .. }) => {
            let t = Time {
                hour: *hour,
                minute: *minute,
            };
            stream.advance();
            t
        }
        Some(Token::Number(n)) => {
            let t = Time {
                hour: *n,
                minute: 0,
            };
            stream.advance();
            t
        }
        _ => return Ok(()),
    };

    if matches!(stream.peek(), Some(Token::And)) {
        stream.advance();
    }

    let end = match stream.peek() {
        Some(Token::Time { hour, minute, .. }) => {
            let t = Time {
                hour: *hour,
                minute: *minute,
            };
            stream.advance();
            t
        }
        Some(Token::Number(n)) => {
            let t = Time {
                hour: *n,
                minute: 0,
            };
            stream.advance();
            t
        }
        _ => return Ok(()),
    };

    schedule.time_range = Some(TimeRange { start, end });
    Ok(())
}

fn parse_during_with_config(
    stream: &mut TokenStream,
    schedule: &mut Schedule,
    business_start: u8,
    business_end: u8,
) -> Result<(), CronHumanError> {
    match stream.peek() {
        Some(Token::BusinessHours) => {
            stream.advance();
            schedule.time_range = Some(TimeRange {
                start: Time { hour: business_start, minute: 0 },
                end: Time { hour: business_end, minute: 0 },
            });
            if schedule.days.is_none() {
                schedule.days = Some(Days::Weekdays);
            }
        }
        Some(Token::Morning) => {
            stream.advance();
            schedule.time_range = Some(TimeRange {
                start: Time { hour: 6, minute: 0 },
                end: Time {
                    hour: 11,
                    minute: 59,
                },
            });
        }
        Some(Token::Afternoon) => {
            stream.advance();
            schedule.time_range = Some(TimeRange {
                start: Time {
                    hour: 12,
                    minute: 0,
                },
                end: Time {
                    hour: 17,
                    minute: 59,
                },
            });
        }
        Some(Token::Evening) => {
            stream.advance();
            schedule.time_range = Some(TimeRange {
                start: Time {
                    hour: 18,
                    minute: 0,
                },
                end: Time {
                    hour: 21,
                    minute: 59,
                },
            });
        }
        _ => {}
    }
    Ok(())
}

fn parse_time_token(stream: &mut TokenStream, schedule: &mut Schedule) -> Result<(), CronHumanError> {
    if let Some(Token::Time { hour, minute, .. }) = stream.peek() {
        schedule.time = Some(Time {
            hour: *hour,
            minute: *minute,
        });
        stream.advance();
    }
    Ok(())
}

fn suggest_for_unknown(word: &str) -> Option<String> {
    match word {
        "evry" | "evey" | "ervey" => Some("every".to_string()),
        "mnday" | "monda" => Some("monday".to_string()),
        "dayly" => Some("daily".to_string()),
        "wekly" => Some("weekly".to_string()),
        "minuts" | "minut" => Some("minutes".to_string()),
        "houer" | "hors" => Some("hours".to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_every_minute() {
        let schedule = parse_natural("every minute").unwrap();
        assert!(matches!(schedule.frequency, Some(Frequency::EveryMinute)));
    }

    #[test]
    fn test_every_n_minutes() {
        let schedule = parse_natural("every 5 minutes").unwrap();
        assert!(matches!(schedule.frequency, Some(Frequency::EveryNMinutes(5))));
    }

    #[test]
    fn test_every_hour() {
        let schedule = parse_natural("every hour").unwrap();
        assert!(matches!(schedule.frequency, Some(Frequency::EveryHour)));
    }

    #[test]
    fn test_daily() {
        let schedule = parse_natural("daily").unwrap();
        assert!(matches!(schedule.frequency, Some(Frequency::EveryDay)));
    }

    #[test]
    fn test_weekly() {
        let schedule = parse_natural("weekly").unwrap();
        assert!(matches!(schedule.frequency, Some(Frequency::EveryWeek)));
    }

    #[test]
    fn test_every_weekday() {
        let schedule = parse_natural("every weekday").unwrap();
        assert!(matches!(schedule.days, Some(Days::Weekdays)));
    }

    #[test]
    fn test_every_monday() {
        let schedule = parse_natural("every monday").unwrap();
        if let Some(Days::Specific(days)) = &schedule.days {
            assert!(days.contains(&Weekday::Monday));
        } else {
            panic!("Expected Specific days");
        }
    }

    #[test]
    fn test_multiple_days() {
        let schedule = parse_natural("every monday and wednesday").unwrap();
        if let Some(Days::Specific(days)) = &schedule.days {
            assert!(days.contains(&Weekday::Monday));
            assert!(days.contains(&Weekday::Wednesday));
        } else {
            panic!("Expected Specific days");
        }
    }

    #[test]
    fn test_at_9am() {
        let schedule = parse_natural("at 9am").unwrap();
        assert_eq!(schedule.time, Some(Time { hour: 9, minute: 0 }));
    }

    #[test]
    fn test_at_noon() {
        let schedule = parse_natural("at noon").unwrap();
        assert_eq!(schedule.time, Some(Time { hour: 12, minute: 0 }));
    }

    #[test]
    fn test_between_times() {
        let schedule = parse_natural("between 9am and 5pm").unwrap();
        let range = schedule.time_range.unwrap();
        assert_eq!(range.start.hour, 9);
        assert_eq!(range.end.hour, 17);
    }

    #[test]
    fn test_business_hours() {
        let schedule = parse_natural("during business hours").unwrap();
        assert!(matches!(schedule.days, Some(Days::Weekdays)));
        let range = schedule.time_range.unwrap();
        assert_eq!(range.start.hour, 9);
        assert_eq!(range.end.hour, 17);
    }

    #[test]
    fn test_weekday_at_time() {
        let schedule = parse_natural("every weekday at 9am").unwrap();
        assert!(matches!(schedule.days, Some(Days::Weekdays)));
        assert_eq!(schedule.time, Some(Time { hour: 9, minute: 0 }));
    }

    #[test]
    fn test_on_the_15th() {
        let schedule = parse_natural("on the 15th").unwrap();
        if let Some(DayOfMonth::Specific(days)) = &schedule.day_of_month {
            assert!(days.contains(&15));
        } else {
            panic!("Expected Specific day of month");
        }
    }

    #[test]
    fn test_twice_daily() {
        let schedule = parse_natural("twice daily").unwrap();
        assert!(matches!(schedule.frequency, Some(Frequency::Twice(Period::Day))));
    }

    #[test]
    fn test_typo_suggestion() {
        let err = parse_natural("evry day").unwrap_err();
        if let CronHumanError::UnparseableInput { suggestion, .. } = err {
            assert_eq!(suggestion, Some("every".to_string()));
        } else {
            panic!("Expected UnparseableInput error");
        }
    }
}
