// Table formatting for explain command
// Currently, table formatting is handled inline in cli/commands.rs
// This module provides reusable table formatters for future use

use crate::cron::ast::CronExpression;
use crate::english::generator::{to_english_detailed, DetailedDescription};

/// Format explain output as an ASCII table
pub fn format_explain_table(cron: &str, expr: &CronExpression, use_24h: bool) -> String {
    let detailed = to_english_detailed(expr, use_24h);
    
    let mut output = String::new();
    output.push_str(&format!("Expression: {}\n\n", cron));
    
    // Table header
    output.push_str(&format!("+{:-<11}+{:-<11}+{:-<35}+\n", "", "", ""));
    output.push_str(&format!("| {:9} | {:9} | {:33} |\n", "Field", "Value", "Meaning"));
    output.push_str(&format!("+{:-<11}+{:-<11}+{:-<35}+\n", "", "", ""));
    
    // Table rows
    output.push_str(&format_row("Minute", &expr.minute.to_string(), &detailed.minute));
    output.push_str(&format_row("Hour", &expr.hour.to_string(), &detailed.hour));
    output.push_str(&format_row("Day", &expr.day_of_month.to_string(), &detailed.day_of_month));
    output.push_str(&format_row("Month", &expr.month.to_string(), &detailed.month));
    output.push_str(&format_row("Weekday", &expr.day_of_week.to_string(), &detailed.day_of_week));
    
    // Table footer
    output.push_str(&format!("+{:-<11}+{:-<11}+{:-<35}+\n", "", "", ""));
    output.push_str(&format!("\nSummary: {}\n", detailed.summary));
    output.push_str(&format!("Frequency: {}\n", detailed.frequency));
    
    output
}

fn format_row(field: &str, value: &str, meaning: &str) -> String {
    // Truncate meaning if too long
    let meaning_truncated = if meaning.len() > 33 {
        format!("{}...", &meaning[..30])
    } else {
        meaning.to_string()
    };
    
    format!("| {:9} | {:9} | {:33} |\n", field, value, meaning_truncated)
}

/// Get detailed description for programmatic use
pub fn get_detailed_description(expr: &CronExpression, use_24h: bool) -> DetailedDescription {
    to_english_detailed(expr, use_24h)
}
