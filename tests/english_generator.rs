//! Integration tests for English generation from cron expressions

use cron_human::cron::parser::parse_cron;
use cron_human::english::generator::to_english;

fn cron_to_english(cron: &str) -> String {
    let expr = parse_cron(cron).expect(&format!("Failed to parse cron: {}", cron));
    to_english(&expr, false)
}

#[test]
fn test_simple_expressions() {
    // Every minute
    let english = cron_to_english("* * * * *");
    assert!(english.to_lowercase().contains("every minute"));
    
    // Every hour
    let english = cron_to_english("0 * * * *");
    assert!(english.to_lowercase().contains("every hour") || english.to_lowercase().contains("on the hour"));
    
    // Daily at midnight
    let english = cron_to_english("0 0 * * *");
    assert!(english.to_lowercase().contains("midnight") || english.to_lowercase().contains("12 am") || english.to_lowercase().contains("12:00"));
}

#[test]
fn test_specific_times() {
    // 9am daily
    let english = cron_to_english("0 9 * * *");
    assert!(english.contains("9") && (english.to_lowercase().contains("am") || english.contains("09:00")));
    
    // 5pm daily
    let english = cron_to_english("0 17 * * *");
    assert!(english.contains("5") || english.contains("17"));
    
    // Noon
    let english = cron_to_english("0 12 * * *");
    assert!(english.to_lowercase().contains("noon") || english.contains("12"));
}

#[test]
fn test_intervals() {
    // Every 15 minutes
    let english = cron_to_english("*/15 * * * *");
    assert!(english.contains("15") && english.to_lowercase().contains("minute"));
    
    // Every 2 hours
    let english = cron_to_english("0 */2 * * *");
    assert!(english.contains("2") && english.to_lowercase().contains("hour"));
}

#[test]
fn test_day_of_week() {
    // Weekdays at 9am
    let english = cron_to_english("0 9 * * 1-5");
    assert!(
        english.to_lowercase().contains("weekday") ||
        english.to_lowercase().contains("monday") ||
        (english.to_lowercase().contains("through") && english.to_lowercase().contains("friday"))
    );
    
    // Sunday at 10am
    let english = cron_to_english("0 10 * * 0");
    assert!(english.to_lowercase().contains("sunday"));
    
    // Monday and Wednesday
    let english = cron_to_english("0 9 * * 1,3");
    assert!(english.to_lowercase().contains("monday") || english.contains("1"));
}

#[test]
fn test_day_of_month() {
    // 1st of month
    let english = cron_to_english("0 9 1 * *");
    assert!(english.contains("1st") || english.contains("1"));
    
    // 15th of month
    let english = cron_to_english("0 12 15 * *");
    assert!(english.contains("15"));
}

#[test]
fn test_specific_months() {
    // January only
    let english = cron_to_english("0 9 1 1 *");
    assert!(english.to_lowercase().contains("january") || english.to_lowercase().contains("jan"));
    
    // Quarterly (Jan, Apr, Jul, Oct)
    let english = cron_to_english("0 9 1 1,4,7,10 *");
    assert!(
        english.to_lowercase().contains("january") ||
        english.to_lowercase().contains("april") ||
        english.contains("1") // month numbers
    );
}

#[test]
fn test_complex_expressions() {
    // Every 15 minutes during business hours on weekdays
    let english = cron_to_english("*/15 9-17 * * 1-5");
    assert!(english.contains("15"));
    assert!(english.to_lowercase().contains("minute"));
    
    // Every Monday at 9:30am
    let english = cron_to_english("30 9 * * 1");
    assert!(english.to_lowercase().contains("monday"));
    assert!(english.contains("30") || english.contains("9:30"));
}

#[test]
fn test_readable_output() {
    // Ensure output is readable English, not cron-like
    let english = cron_to_english("0 9 * * 1-5");
    
    // Should not contain raw cron syntax
    assert!(!english.contains("* *"));
    assert!(!english.contains("1-5")); // Should be expanded to day names or "weekday"
    
    // Should be a sentence or phrase
    assert!(english.len() > 10);
}
