//! CLI integration tests using assert_cmd

#![allow(deprecated)]

use assert_cmd::Command;
use predicates::prelude::*;

fn cron_human() -> Command {
    Command::cargo_bin("cron-human").unwrap()
}

#[test]
fn test_help() {
    cron_human()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("cron-human"));
}

#[test]
fn test_version() {
    cron_human()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("0.1.0"));
}

#[test]
fn test_auto_detect_cron() {
    cron_human()
        .arg("0 9 * * 1-5")
        .assert()
        .success()
        .stdout(predicate::str::contains("9")); // Should contain time reference
}

#[test]
fn test_auto_detect_natural() {
    cron_human()
        .arg("every weekday at 9am")
        .assert()
        .success()
        .stdout(predicate::str::contains("0 9 * * 1-5"));
}

#[test]
fn test_parse_command() {
    cron_human()
        .args(["parse", "every hour"])
        .assert()
        .success()
        .stdout(predicate::str::contains("0 * * * *"));
}

#[test]
fn test_english_command() {
    cron_human()
        .args(["english", "*/15 * * * *"])
        .assert()
        .success()
        .stdout(predicate::str::contains("15"))
        .stdout(predicate::str::contains("minute").or(predicate::str::contains("Minute")));
}

#[test]
fn test_next_command() {
    cron_human()
        .args(["next", "0 9 * * *", "--count", "3"])
        .assert()
        .success();
}

#[test]
fn test_validate_valid() {
    cron_human()
        .args(["validate", "0 9 * * *"])
        .assert()
        .success();
}

#[test]
fn test_validate_invalid() {
    cron_human()
        .args(["validate", "60 9 * * *"])
        .assert()
        .failure()
        .code(1);
}

#[test]
fn test_validate_strict() {
    // Feb 31 - valid syntax but impossible date
    cron_human()
        .args(["validate", "--strict", "0 9 31 2 *"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Warning").or(predicate::str::contains("warning")));
}

#[test]
fn test_explain_command() {
    cron_human()
        .args(["explain", "*/15 9-17 * * 1-5"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Minute"))
        .stdout(predicate::str::contains("Hour"));
}

#[test]
fn test_diff_command() {
    cron_human()
        .args(["diff", "0 9 * * *", "0 10 * * *"])
        .assert()
        .success();
}

#[test]
fn test_json_output() {
    cron_human()
        .args(["--json", "every hour"])
        .assert()
        .success()
        .stdout(predicate::str::contains("{"))
        .stdout(predicate::str::contains("cron"));
}

#[test]
fn test_quiet_mode() {
    let output = cron_human()
        .args(["-q", "every day at noon"])
        .assert()
        .success();
    
    // In quiet mode, just the cron expression
    let stdout = String::from_utf8(output.get_output().stdout.clone()).unwrap();
    assert!(stdout.trim() == "0 12 * * *" || stdout.contains("0 12 * * *"));
}

#[test]
fn test_invalid_input() {
    cron_human()
        .arg("not a valid schedule")
        .assert()
        .failure();
}

#[test]
fn test_empty_input() {
    cron_human()
        .arg("")
        .assert()
        .failure();
}

#[test]
fn test_next_with_timezone_flag() {
    cron_human()
        .args(["next", "0 9 * * *", "--count", "1", "-z", "America/New_York"])
        .assert()
        .success()
        .stdout(predicate::str::contains("America/New_York"));
}

#[test]
fn test_next_with_tz_env() {
    cron_human()
        .env("TZ", "Europe/London")
        .args(["next", "0 9 * * *", "--count", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Europe/London"));
}

#[test]
fn test_timezone_flag_overrides_env() {
    cron_human()
        .env("TZ", "Europe/London")
        .args(["next", "0 9 * * *", "--count", "1", "-z", "America/Los_Angeles"])
        .assert()
        .success()
        .stdout(predicate::str::contains("America/Los_Angeles"));
}

#[test]
fn test_until_with_timezone() {
    cron_human()
        .args(["until", "0 9 * * *", "-z", "Asia/Tokyo"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Asia/Tokyo"));
}

#[test]
fn test_json_output_includes_timezone() {
    cron_human()
        .args(["next", "0 9 * * *", "--count", "1", "--json", "-z", "UTC"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"timezone\": \"UTC\""));
}
