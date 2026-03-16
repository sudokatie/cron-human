//! Integration tests for cron expression parsing

use cron_human::cron::parser::parse_cron;
use cron_human::cron::ast::CronField;

#[test]
fn test_standard_expressions() {
    // Every minute
    let expr = parse_cron("* * * * *").unwrap();
    assert!(expr.minute.is_any());
    assert!(expr.hour.is_any());
    
    // Every hour on the hour
    let expr = parse_cron("0 * * * *").unwrap();
    assert!(matches!(expr.minute, CronField::Specific(0)));
    
    // Daily at midnight
    let expr = parse_cron("0 0 * * *").unwrap();
    assert!(matches!(expr.minute, CronField::Specific(0)));
    assert!(matches!(expr.hour, CronField::Specific(0)));
    
    // Weekly on Sunday at 1am
    let expr = parse_cron("0 1 * * 0").unwrap();
    assert!(matches!(expr.day_of_week, CronField::Specific(0)));
    
    // Monthly on 1st at noon
    let expr = parse_cron("0 12 1 * *").unwrap();
    assert!(matches!(expr.day_of_month, CronField::Specific(1)));
    assert!(matches!(expr.hour, CronField::Specific(12)));
}

#[test]
fn test_ranges() {
    // Weekdays
    let expr = parse_cron("0 9 * * 1-5").unwrap();
    assert!(matches!(expr.day_of_week, CronField::Range { start: 1, end: 5 }));
    
    // Business hours
    let expr = parse_cron("0 9-17 * * *").unwrap();
    assert!(matches!(expr.hour, CronField::Range { start: 9, end: 17 }));
}

#[test]
fn test_steps() {
    // Every 15 minutes
    let expr = parse_cron("*/15 * * * *").unwrap();
    if let CronField::Step { step, .. } = expr.minute {
        assert_eq!(step, 15);
    } else {
        panic!("Expected step");
    }
    
    // Every 2 hours
    let expr = parse_cron("0 */2 * * *").unwrap();
    if let CronField::Step { step, .. } = expr.hour {
        assert_eq!(step, 2);
    } else {
        panic!("Expected step");
    }
}

#[test]
fn test_lists() {
    // Specific days
    let expr = parse_cron("0 9 * * 1,3,5").unwrap();
    if let CronField::List(days) = &expr.day_of_week {
        assert_eq!(days.len(), 3);
    } else {
        panic!("Expected list");
    }
    
    // Specific hours
    let expr = parse_cron("0 8,12,18 * * *").unwrap();
    if let CronField::List(hours) = &expr.hour {
        assert_eq!(hours.len(), 3);
    } else {
        panic!("Expected list");
    }
}

#[test]
fn test_named_values() {
    // Named days
    let expr = parse_cron("0 9 * * MON-FRI").unwrap();
    assert!(matches!(expr.day_of_week, CronField::Range { start: 1, end: 5 }));
    
    // Named months
    let expr = parse_cron("0 0 1 JAN-DEC *").unwrap();
    assert!(matches!(expr.month, CronField::Range { start: 1, end: 12 }));
}

#[test]
fn test_complex_expressions() {
    // Every 15 minutes during business hours on weekdays
    let expr = parse_cron("*/15 9-17 * * 1-5").unwrap();
    if let CronField::Step { step, .. } = expr.minute {
        assert_eq!(step, 15);
    }
    assert!(matches!(expr.hour, CronField::Range { start: 9, end: 17 }));
    assert!(matches!(expr.day_of_week, CronField::Range { start: 1, end: 5 }));
    
    // Quarterly report: 9am on first of Jan, Apr, Jul, Oct
    let expr = parse_cron("0 9 1 1,4,7,10 *").unwrap();
    assert!(matches!(expr.day_of_month, CronField::Specific(1)));
    if let CronField::List(months) = &expr.month {
        assert_eq!(months.len(), 4);
    }
}

#[test]
fn test_invalid_expressions() {
    // Too few fields
    assert!(parse_cron("* * *").is_err());
    
    // Too many fields
    assert!(parse_cron("* * * * * * *").is_err());
    
    // Invalid range
    assert!(parse_cron("60 * * * *").is_err());
    
    // Invalid day
    assert!(parse_cron("* * 32 * *").is_err());
}
