// Plain text output formatting
// Currently, text formatting is handled inline in cli/commands.rs
// This module provides reusable text formatters for future use

use crate::cron::ast::CronExpression;
use crate::cron::validator::Warning;
use crate::english::generator::to_english;
use chrono::{DateTime, TimeZone};

/// Format a parse result for text output
pub fn format_parse_result(cron: &str, english: &str, quiet: bool) -> String {
    if quiet {
        cron.to_string()
    } else {
        format!("{}\n{}", cron, english)
    }
}

/// Format next runs for text output
pub fn format_next_runs<Tz: TimeZone>(runs: &[DateTime<Tz>], quiet: bool) -> String 
where
    Tz::Offset: std::fmt::Display,
{
    if quiet {
        runs.iter()
            .map(|dt| dt.to_rfc3339())
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        let mut output = format!("Next {} runs:\n", runs.len());
        for run in runs {
            output.push_str(&format!("  {}\n", run.to_rfc3339()));
        }
        output
    }
}

/// Format validation result for text output
pub fn format_validation_result(
    expr: &CronExpression,
    use_24h: bool,
    warnings: &[Warning],
) -> String {
    let mut output = format!("Valid: {}", to_english(expr, use_24h));
    for warning in warnings {
        output.push_str(&format!("\nWarning: {}", warning.message));
    }
    output
}
