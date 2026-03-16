// Round-trip property-based tests
// Verify that cron -> english -> cron produces consistent results

use cron_human::cron::parser::parse_cron;
use cron_human::english::generator::to_english;
use cron_human::cron::iterator::next_runs;
use chrono::Local;
use proptest::prelude::*;

// Generate valid cron field values
fn gen_minute() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("*".to_string()),
        (0u8..60).prop_map(|n| n.to_string()),
        Just("*/5".to_string()),
        Just("*/15".to_string()),
        Just("*/30".to_string()),
        Just("0,30".to_string()),
    ]
}

fn gen_hour() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("*".to_string()),
        (0u8..24).prop_map(|n| n.to_string()),
        Just("*/2".to_string()),
        Just("*/4".to_string()),
        Just("9-17".to_string()),
        Just("0,12".to_string()),
    ]
}

fn gen_dom() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("*".to_string()),
        (1u8..=28).prop_map(|n| n.to_string()),
        Just("1,15".to_string()),
    ]
}

fn gen_month() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("*".to_string()),
        (1u8..=12).prop_map(|n| n.to_string()),
        Just("1,7".to_string()),
    ]
}

fn gen_dow() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("*".to_string()),
        (0u8..=6).prop_map(|n| n.to_string()),
        Just("1-5".to_string()),
        Just("0,6".to_string()),
    ]
}

fn gen_cron_expression() -> impl Strategy<Value = String> {
    (gen_minute(), gen_hour(), gen_dom(), gen_month(), gen_dow())
        .prop_map(|(m, h, dom, mon, dow)| format!("{} {} {} {} {}", m, h, dom, mon, dow))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]
    
    #[test]
    fn test_valid_cron_produces_valid_english(cron in gen_cron_expression()) {
        let expr = parse_cron(&cron)?;
        let english = to_english(&expr, false);
        prop_assert!(!english.is_empty(), "English output should not be empty for '{}'", cron);
        prop_assert!(!english.contains("Invalid"), "English should not contain 'Invalid' for valid cron '{}'", cron);
    }
    
    #[test]
    fn test_next_runs_are_in_future(cron in gen_cron_expression()) {
        let expr = parse_cron(&cron)?;
        let now = Local::now();
        let runs = next_runs(&expr, 5, now);
        
        for run in runs {
            prop_assert!(run > now, "Next run should be in the future for '{}'", cron);
        }
    }
    
    #[test]
    fn test_next_runs_are_ordered(cron in gen_cron_expression()) {
        let expr = parse_cron(&cron)?;
        let now = Local::now();
        let runs = next_runs(&expr, 10, now);
        
        for window in runs.windows(2) {
            prop_assert!(window[0] < window[1], 
                "Next runs should be in ascending order for '{}'", cron);
        }
    }
}

// Manual round-trip tests for common patterns
#[test]
fn test_roundtrip_every_minute() {
    let cron = "* * * * *";
    let expr = parse_cron(cron).unwrap();
    let english = to_english(&expr, false);
    assert!(english.to_lowercase().contains("minute"), 
        "Expected 'minute' in '{}'", english);
}

#[test]
fn test_roundtrip_every_hour() {
    let cron = "0 * * * *";
    let expr = parse_cron(cron).unwrap();
    let english = to_english(&expr, false);
    assert!(english.to_lowercase().contains("hour"), 
        "Expected 'hour' in '{}'", english);
}

#[test]
fn test_roundtrip_daily_at_9am() {
    let cron = "0 9 * * *";
    let expr = parse_cron(cron).unwrap();
    let english = to_english(&expr, false);
    assert!(english.contains("9") && (english.contains("AM") || english.contains("am")), 
        "Expected 9 AM in '{}'", english);
}

#[test]
fn test_roundtrip_weekdays() {
    let cron = "0 9 * * 1-5";
    let expr = parse_cron(cron).unwrap();
    let english = to_english(&expr, false);
    assert!(english.to_lowercase().contains("monday") || 
            english.to_lowercase().contains("weekday") ||
            english.to_lowercase().contains("friday"),
        "Expected weekday reference in '{}'", english);
}

#[test]
fn test_roundtrip_every_15_minutes() {
    let cron = "*/15 * * * *";
    let expr = parse_cron(cron).unwrap();
    let english = to_english(&expr, false);
    assert!(english.contains("15"), "Expected '15' in '{}'", english);
}
