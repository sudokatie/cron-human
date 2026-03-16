use chrono::{DateTime, Datelike, Duration, TimeZone, Timelike};
use crate::cron::ast::CronExpression;

pub fn next_run<Tz: TimeZone>(expr: &CronExpression, from: DateTime<Tz>) -> Option<DateTime<Tz>> {
    // Start from next minute
    let mut current = from
        .with_second(0)?
        .with_nanosecond(0)?
        + Duration::minutes(1);

    let max_iterations = 366 * 24 * 60; // ~1 year of minutes

    for _ in 0..max_iterations {
        // Check month first (most coarse)
        if !expr.month.matches(current.month() as u8, 12) {
            current = advance_to_next_month(current)?;
            continue;
        }

        // Check day (day_of_month OR day_of_week if both restricted)
        let dom_matches = expr.day_of_month.matches(current.day() as u8, 31);
        let dow_matches = expr.day_of_week.matches(current.weekday().num_days_from_sunday() as u8, 6);

        let day_matches = if expr.day_of_month.is_restricted() && expr.day_of_week.is_restricted() {
            // Both restricted: OR semantics
            dom_matches || dow_matches
        } else if expr.day_of_month.is_restricted() {
            dom_matches
        } else if expr.day_of_week.is_restricted() {
            dow_matches
        } else {
            true
        };

        if !day_matches {
            current = advance_to_next_day(current)?;
            continue;
        }

        // Check hour
        if !expr.hour.matches(current.hour() as u8, 23) {
            current = advance_to_next_hour(current)?;
            continue;
        }

        // Check minute
        if !expr.minute.matches(current.minute() as u8, 59) {
            current += Duration::minutes(1);
            continue;
        }

        return Some(current);
    }

    None
}

pub fn next_runs<Tz: TimeZone>(
    expr: &CronExpression,
    count: usize,
    from: DateTime<Tz>,
) -> Vec<DateTime<Tz>> {
    let mut results = Vec::with_capacity(count);
    let mut current = from;

    for _ in 0..count {
        if let Some(next) = next_run(expr, current.clone()) {
            current = next.clone();
            results.push(next);
        } else {
            break;
        }
    }

    results
}

pub fn runs_until<Tz: TimeZone>(
    expr: &CronExpression,
    from: DateTime<Tz>,
    until: DateTime<Tz>,
) -> Vec<DateTime<Tz>> {
    let mut results = Vec::new();
    let mut current = from;

    while let Some(next) = next_run(expr, current.clone()) {
        if next > until {
            break;
        }
        current = next.clone();
        results.push(next);
    }

    results
}

pub fn time_until_next<Tz: TimeZone>(expr: &CronExpression, from: DateTime<Tz>) -> Option<Duration> {
    next_run(expr, from.clone()).map(|next| next.signed_duration_since(from))
}

fn advance_to_next_hour<Tz: TimeZone>(dt: DateTime<Tz>) -> Option<DateTime<Tz>> {
    Some(dt.with_minute(0)?.with_second(0)? + Duration::hours(1))
}

fn advance_to_next_day<Tz: TimeZone>(dt: DateTime<Tz>) -> Option<DateTime<Tz>> {
    Some(
        dt.with_hour(0)?
            .with_minute(0)?
            .with_second(0)?
            + Duration::days(1),
    )
}

fn advance_to_next_month<Tz: TimeZone>(dt: DateTime<Tz>) -> Option<DateTime<Tz>> {
    let year = if dt.month() == 12 {
        dt.year() + 1
    } else {
        dt.year()
    };
    let month = if dt.month() == 12 { 1 } else { dt.month() + 1 };
    dt.timezone()
        .with_ymd_and_hms(year, month, 1, 0, 0, 0)
        .single()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cron::parser::parse_cron;
    use chrono::Utc;

    #[test]
    fn test_every_minute() {
        let expr = parse_cron("* * * * *").unwrap();
        let now = Utc::now();
        let next = next_run(&expr, now).unwrap();
        assert!(next > now);
        // Should be within 2 minutes
        assert!(next <= now + Duration::minutes(2));
    }

    #[test]
    fn test_every_hour() {
        let expr = parse_cron("0 * * * *").unwrap();
        let from = Utc.with_ymd_and_hms(2024, 2, 23, 9, 15, 0).unwrap();
        let next = next_run(&expr, from).unwrap();
        assert_eq!(next.hour(), 10);
        assert_eq!(next.minute(), 0);
    }

    #[test]
    fn test_daily_at_9am() {
        let expr = parse_cron("0 9 * * *").unwrap();
        let from = Utc.with_ymd_and_hms(2024, 2, 23, 10, 0, 0).unwrap();
        let next = next_run(&expr, from).unwrap();
        assert_eq!(next.day(), 24);
        assert_eq!(next.hour(), 9);
        assert_eq!(next.minute(), 0);
    }

    #[test]
    fn test_weekdays_only() {
        let expr = parse_cron("0 9 * * 1-5").unwrap();
        // Friday Feb 23, 2024
        let from = Utc.with_ymd_and_hms(2024, 2, 23, 10, 0, 0).unwrap();
        let next = next_run(&expr, from).unwrap();
        // Should skip weekend to Monday Feb 26
        assert_eq!(next.day(), 26);
        assert_eq!(next.weekday().num_days_from_monday(), 0); // Monday
    }

    #[test]
    fn test_dom_and_dow_or_semantics() {
        // Runs on 15th AND every Monday
        let expr = parse_cron("0 9 15 * 1").unwrap();
        let from = Utc.with_ymd_and_hms(2024, 2, 1, 0, 0, 0).unwrap();
        
        // Get next several runs
        let runs = next_runs(&expr, 5, from);
        assert!(!runs.is_empty());
        
        // Each run should be either the 15th or a Monday
        for run in runs {
            let is_15th = run.day() == 15;
            let is_monday = run.weekday().num_days_from_monday() == 0;
            assert!(is_15th || is_monday, "Run should be 15th or Monday: {:?}", run);
        }
    }

    #[test]
    fn test_next_runs_count() {
        let expr = parse_cron("0 9 * * *").unwrap();
        let from = Utc.with_ymd_and_hms(2024, 2, 23, 8, 0, 0).unwrap();
        let runs = next_runs(&expr, 5, from);
        assert_eq!(runs.len(), 5);
    }

    #[test]
    fn test_year_rollover() {
        let expr = parse_cron("0 0 1 1 *").unwrap(); // Jan 1 midnight
        let from = Utc.with_ymd_and_hms(2024, 12, 31, 0, 0, 0).unwrap();
        let next = next_run(&expr, from).unwrap();
        assert_eq!(next.year(), 2025);
        assert_eq!(next.month(), 1);
        assert_eq!(next.day(), 1);
    }

    #[test]
    fn test_time_until_next() {
        let expr = parse_cron("0 * * * *").unwrap();
        let from = Utc.with_ymd_and_hms(2024, 2, 23, 9, 30, 0).unwrap();
        let duration = time_until_next(&expr, from).unwrap();
        assert_eq!(duration, Duration::minutes(30));
    }

    #[test]
    fn test_runs_until() {
        let expr = parse_cron("0 * * * *").unwrap();
        let from = Utc.with_ymd_and_hms(2024, 2, 23, 9, 0, 0).unwrap();
        let until = Utc.with_ymd_and_hms(2024, 2, 23, 12, 0, 0).unwrap();
        let runs = runs_until(&expr, from, until);
        assert_eq!(runs.len(), 3); // 10:00, 11:00, 12:00
    }
}
