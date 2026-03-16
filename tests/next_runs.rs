//! Integration tests for next run calculation

use cron_human::cron::parser::parse_cron;
use cron_human::cron::iterator::{next_run, next_runs, runs_until};
use chrono::{TimeZone, Utc, Duration, Datelike, Timelike};

#[test]
fn test_next_run_every_minute() {
    let expr = parse_cron("* * * * *").unwrap();
    let now = Utc::now();
    
    let next = next_run(&expr, now).expect("Should find next run");
    
    // Should be within the next minute
    let diff = next - now;
    assert!(diff >= Duration::zero());
    assert!(diff <= Duration::minutes(1));
}

#[test]
fn test_next_run_specific_time() {
    let expr = parse_cron("0 9 * * *").unwrap();
    let now = Utc.with_ymd_and_hms(2026, 2, 23, 8, 0, 0).unwrap();
    
    let next = next_run(&expr, now).expect("Should find next run");
    
    // Should be 9am today
    assert_eq!(next.hour(), 9);
    assert_eq!(next.minute(), 0);
    assert_eq!(next.day(), 23);
}

#[test]
fn test_next_run_past_time_today() {
    let expr = parse_cron("0 9 * * *").unwrap();
    let now = Utc.with_ymd_and_hms(2026, 2, 23, 10, 0, 0).unwrap();
    
    let next = next_run(&expr, now).expect("Should find next run");
    
    // Should be 9am tomorrow
    assert_eq!(next.hour(), 9);
    assert_eq!(next.minute(), 0);
    assert_eq!(next.day(), 24);
}

#[test]
fn test_next_run_weekday_only() {
    let expr = parse_cron("0 9 * * 1-5").unwrap();
    // Saturday Feb 21, 2026
    let saturday = Utc.with_ymd_and_hms(2026, 2, 21, 10, 0, 0).unwrap();
    
    let next = next_run(&expr, saturday).expect("Should find next run");
    
    // Should be Monday (weekday 1)
    assert_eq!(next.weekday().num_days_from_monday(), 0); // Monday = 0
}

#[test]
fn test_next_runs_multiple() {
    let expr = parse_cron("0 9 * * *").unwrap();
    let now = Utc.with_ymd_and_hms(2026, 2, 23, 8, 0, 0).unwrap();
    
    let runs = next_runs(&expr, 5, now);
    
    assert_eq!(runs.len(), 5);
    
    // Should be consecutive days at 9am
    for (i, run) in runs.iter().enumerate() {
        assert_eq!(run.hour(), 9);
        assert_eq!(run.minute(), 0);
        assert_eq!(run.day(), 23 + i as u32);
    }
}

#[test]
fn test_next_runs_every_15_minutes() {
    let expr = parse_cron("*/15 * * * *").unwrap();
    let now = Utc.with_ymd_and_hms(2026, 2, 23, 10, 0, 0).unwrap();
    
    let runs = next_runs(&expr, 4, now);
    
    assert_eq!(runs.len(), 4);
    
    // Should be at :00, :15, :30, :45 (or next aligned times)
    for run in &runs {
        assert!(run.minute() % 15 == 0);
    }
}

#[test]
fn test_runs_until() {
    let expr = parse_cron("0 * * * *").unwrap();
    let start = Utc.with_ymd_and_hms(2026, 2, 23, 10, 0, 0).unwrap();
    let end = Utc.with_ymd_and_hms(2026, 2, 23, 15, 0, 0).unwrap();
    
    let runs = runs_until(&expr, start, end);
    
    // Should have runs between start and end
    assert!(!runs.is_empty());
    for run in &runs {
        assert!(*run >= start);
        assert!(*run <= end);
    }
}

#[test]
fn test_year_rollover() {
    let expr = parse_cron("0 0 1 1 *").unwrap(); // Jan 1st at midnight
    let dec = Utc.with_ymd_and_hms(2026, 12, 31, 10, 0, 0).unwrap();
    
    let next = next_run(&expr, dec).expect("Should find next run");
    
    // Should be Jan 1, 2027
    assert_eq!(next.year(), 2027);
    assert_eq!(next.month(), 1);
    assert_eq!(next.day(), 1);
}

#[test]
fn test_month_rollover() {
    let expr = parse_cron("0 9 1 * *").unwrap(); // 1st of each month
    let mid_feb = Utc.with_ymd_and_hms(2026, 2, 15, 10, 0, 0).unwrap();
    
    let next = next_run(&expr, mid_feb).expect("Should find next run");
    
    // Should be March 1
    assert_eq!(next.month(), 3);
    assert_eq!(next.day(), 1);
}

#[test]
fn test_february_edge_case() {
    // 30th of every month - February never has 30th
    let expr = parse_cron("0 9 30 * *").unwrap();
    let jan = Utc.with_ymd_and_hms(2026, 1, 31, 10, 0, 0).unwrap();
    
    let runs = next_runs(&expr, 3, jan);
    
    // Should skip February entirely
    let months: Vec<u32> = runs.iter().map(|r| r.month()).collect();
    assert!(!months.contains(&2)); // No February
}

#[test]
fn test_runs_ordering() {
    let expr = parse_cron("*/15 * * * *").unwrap();
    let now = Utc::now();
    
    let runs = next_runs(&expr, 10, now);
    
    // Verify runs are in chronological order
    for i in 1..runs.len() {
        assert!(runs[i] > runs[i-1], "Runs should be in chronological order");
    }
}
