// JSON output formatting
// Currently, JSON serialization is handled inline in cli/commands.rs
// This module provides reusable JSON formatters for future use

use serde::Serialize;
use crate::cron::ast::CronExpression;
use crate::english::generator::{to_english, to_english_detailed};

/// JSON output for parse command
#[derive(Serialize)]
pub struct ParseOutput {
    pub input: String,
    pub cron: String,
    pub english: String,
}

impl ParseOutput {
    pub fn new(input: &str, expr: &CronExpression, use_24h: bool) -> Self {
        Self {
            input: input.to_string(),
            cron: expr.to_string(),
            english: to_english(expr, use_24h),
        }
    }
    
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

/// JSON output for next command
#[derive(Serialize)]
pub struct NextOutput {
    pub expression: String,
    pub runs: Vec<String>,
}

impl NextOutput {
    pub fn new(expression: &str, runs: Vec<String>) -> Self {
        Self {
            expression: expression.to_string(),
            runs,
        }
    }
    
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

/// JSON output for validate command
#[derive(Serialize)]
pub struct ValidateOutput {
    pub valid: bool,
    pub expression: String,
    pub english: String,
    pub warnings: Vec<String>,
}

impl ValidateOutput {
    pub fn new(expr: &CronExpression, use_24h: bool, warnings: Vec<String>) -> Self {
        Self {
            valid: true,
            expression: expr.to_string(),
            english: to_english(expr, use_24h),
            warnings,
        }
    }
    
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

/// JSON output for explain command
#[derive(Serialize)]
pub struct ExplainOutput {
    pub expression: String,
    pub summary: String,
    pub fields: ExplainFields,
    pub frequency: String,
}

#[derive(Serialize)]
pub struct ExplainFields {
    pub minute: String,
    pub hour: String,
    pub day_of_month: String,
    pub month: String,
    pub day_of_week: String,
}

impl ExplainOutput {
    pub fn new(cron: &str, expr: &CronExpression, use_24h: bool) -> Self {
        let detailed = to_english_detailed(expr, use_24h);
        Self {
            expression: cron.to_string(),
            summary: detailed.summary,
            fields: ExplainFields {
                minute: detailed.minute,
                hour: detailed.hour,
                day_of_month: detailed.day_of_month,
                month: detailed.month,
                day_of_week: detailed.day_of_week,
            },
            frequency: detailed.frequency,
        }
    }
    
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

/// JSON output for diff command
#[derive(Serialize)]
pub struct DiffOutput {
    pub expression1: DiffItem,
    pub expression2: DiffItem,
}

#[derive(Serialize)]
pub struct DiffItem {
    pub cron: String,
    pub english: String,
    pub frequency: String,
}

impl DiffOutput {
    pub fn new(cron1: &str, expr1: &CronExpression, cron2: &str, expr2: &CronExpression, use_24h: bool) -> Self {
        let detailed1 = to_english_detailed(expr1, use_24h);
        let detailed2 = to_english_detailed(expr2, use_24h);
        Self {
            expression1: DiffItem {
                cron: cron1.to_string(),
                english: to_english(expr1, use_24h),
                frequency: detailed1.frequency,
            },
            expression2: DiffItem {
                cron: cron2.to_string(),
                english: to_english(expr2, use_24h),
                frequency: detailed2.frequency,
            },
        }
    }
    
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}
