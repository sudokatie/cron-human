// Natural language parser integration tests

use cron_human::natural::parser::parse_natural;
use cron_human::natural::converter::to_cron;

fn parse_to_cron(input: &str) -> String {
    let schedule = parse_natural(input).expect(&format!("Failed to parse: {}", input));
    let expr = to_cron(&schedule).expect("Failed to convert to cron");
    expr.to_string()
}

#[test]
fn test_every_minute() {
    assert_eq!(parse_to_cron("every minute"), "* * * * *");
}

#[test]
fn test_every_hour() {
    assert_eq!(parse_to_cron("every hour"), "0 * * * *");
}

#[test]
fn test_every_day() {
    assert_eq!(parse_to_cron("every day"), "0 0 * * *");
}

#[test]
fn test_hourly() {
    assert_eq!(parse_to_cron("hourly"), "0 * * * *");
}

#[test]
fn test_daily() {
    assert_eq!(parse_to_cron("daily"), "0 0 * * *");
}

#[test]
fn test_weekly() {
    assert_eq!(parse_to_cron("weekly"), "0 0 * * 0");
}

#[test]
fn test_monthly() {
    assert_eq!(parse_to_cron("monthly"), "0 0 1 * *");
}

#[test]
fn test_yearly() {
    assert_eq!(parse_to_cron("yearly"), "0 0 1 1 *");
}

#[test]
fn test_every_n_minutes() {
    assert_eq!(parse_to_cron("every 5 minutes"), "*/5 * * * *");
    assert_eq!(parse_to_cron("every 15 minutes"), "*/15 * * * *");
    assert_eq!(parse_to_cron("every 30 minutes"), "*/30 * * * *");
}

#[test]
fn test_every_n_hours() {
    assert_eq!(parse_to_cron("every 2 hours"), "0 */2 * * *");
    assert_eq!(parse_to_cron("every 4 hours"), "0 */4 * * *");
}

#[test]
fn test_at_specific_time() {
    let result = parse_to_cron("at 9am");
    assert!(result.starts_with("0 9"), "Expected '0 9 ...', got '{}'", result);
    
    let result = parse_to_cron("at 9:30am");
    assert!(result.starts_with("30 9"), "Expected '30 9 ...', got '{}'", result);
}

#[test]
fn test_at_noon() {
    let result = parse_to_cron("at noon");
    assert!(result.contains("12"), "Expected noon (12), got '{}'", result);
}

#[test]
fn test_at_midnight() {
    let result = parse_to_cron("at midnight");
    assert!(result.starts_with("0 0"), "Expected '0 0 ...', got '{}'", result);
}

#[test]
fn test_every_weekday() {
    let result = parse_to_cron("every weekday");
    assert!(result.contains("1-5"), "Expected weekday range 1-5, got '{}'", result);
}

#[test]
fn test_every_monday() {
    let result = parse_to_cron("every monday");
    assert!(result.ends_with("1"), "Expected day 1 (Monday), got '{}'", result);
}

#[test]
fn test_weekday_at_time() {
    let result = parse_to_cron("every weekday at 9am");
    assert!(result.contains("9") && result.contains("1-5"), 
        "Expected 9am on weekdays, got '{}'", result);
}

#[test]
fn test_typo_suggestion() {
    let result = parse_natural("evry monday");
    assert!(result.is_err());
    let err = result.unwrap_err();
    let err_msg = format!("{}", err);
    assert!(err_msg.contains("every"), "Expected suggestion for 'every', got '{}'", err_msg);
}

#[test]
fn test_business_hours() {
    let result = parse_to_cron("during business hours");
    assert!(result.contains("9-17") || result.contains("9") && result.contains("17"),
        "Expected business hours (9-17), got '{}'", result);
}

#[test]
fn test_multiple_days() {
    let result = parse_to_cron("every monday and wednesday");
    assert!(result.contains("1") && result.contains("3"),
        "Expected Monday (1) and Wednesday (3), got '{}'", result);
}
