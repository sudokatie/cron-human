use std::env;

use chrono::{DateTime, Local, TimeZone};
use chrono_tz::Tz;
use serde::Serialize;

use crate::cli::args::{Args, Command};
use crate::cron::{is_cron_expression, next_runs, parse_cron, time_until_next, validate_cron, validate_strict};
use crate::english::{to_english, to_english_detailed};
use crate::error::CronHumanError;
use crate::natural::{parse_natural, to_cron};

/// Get timezone from args or TZ environment variable
fn get_timezone(args: &Args) -> Option<Tz> {
    // CLI flag takes precedence
    if let Some(tz_name) = &args.timezone {
        return tz_name.parse().ok();
    }
    // Fall back to TZ environment variable
    if let Ok(tz_name) = env::var("TZ") {
        return tz_name.parse().ok();
    }
    None
}

/// Get timezone name for display
fn get_timezone_name(args: &Args) -> String {
    if let Some(tz_name) = &args.timezone {
        tz_name.clone()
    } else if let Ok(tz_name) = env::var("TZ") {
        tz_name
    } else {
        "Local".to_string()
    }
}

pub fn run(args: Args) -> Result<(), CronHumanError> {
    // Handle subcommands first
    if let Some(ref cmd) = args.command {
        return match cmd {
            Command::Parse { expression } => cmd_parse(expression, &args),
            Command::English { expression } => cmd_english(expression, &args),
            Command::Next {
                expression,
                count,
                from,
                until,
            } => cmd_next(expression, *count, from.clone(), until.clone(), &args),
            Command::Until { expression } => cmd_until(expression, &args),
            Command::Validate { expression, strict } => cmd_validate(expression, *strict, &args),
            Command::Explain { expression } => cmd_explain(expression, &args),
            Command::Diff { expr1, expr2 } => cmd_diff(expr1, expr2, &args),
        };
    }

    // Auto-detect mode
    if let Some(expr) = &args.expression {
        if is_cron_expression(expr) {
            cmd_english(expr, &args)
        } else {
            cmd_parse(expr, &args)
        }
    } else {
        // No input - show help hint
        eprintln!("Usage: cron-human <expression>");
        eprintln!("       cron-human --help for more options");
        Ok(())
    }
}

fn cmd_parse(input: &str, args: &Args) -> Result<(), CronHumanError> {
    let schedule = parse_natural(input)?;
    let expr = to_cron(&schedule)?;
    let cron_str = expr.to_string();

    if args.json {
        let output = ParseOutput {
            input: input.to_string(),
            cron: cron_str.clone(),
            english: to_english(&expr, args.use_24h),
        };
        println!("{}", serde_json::to_string_pretty(&output).unwrap());
    } else {
        println!("{}", cron_str);
    }

    Ok(())
}

fn cmd_english(cron: &str, args: &Args) -> Result<(), CronHumanError> {
    let expr = parse_cron(cron)?;
    let english = to_english(&expr, args.use_24h);

    if args.json {
        let output = EnglishOutput {
            cron: cron.to_string(),
            english: english.clone(),
        };
        println!("{}", serde_json::to_string_pretty(&output).unwrap());
    } else {
        println!("{}", english);
    }

    Ok(())
}

fn cmd_next(
    cron: &str,
    count: usize,
    from: Option<String>,
    _until: Option<String>,
    args: &Args,
) -> Result<(), CronHumanError> {
    let expr = parse_cron(cron)?;
    let tz_name = get_timezone_name(args);

    // Parse start time
    let start: DateTime<Local> = if let Some(from_str) = from {
        DateTime::parse_from_rfc3339(&from_str)
            .map(|dt| dt.with_timezone(&Local))
            .map_err(|_| CronHumanError::InvalidCronSyntax {
                field: "from",
                value: from_str,
                reason: "Invalid date format (expected ISO 8601)".to_string(),
            })?
    } else {
        Local::now()
    };

    // Get timezone from args or TZ env
    let runs: Vec<String> = if let Some(tz) = get_timezone(args) {
        let start_tz = start.with_timezone(&tz);
        next_runs(&expr, count, start_tz)
            .into_iter()
            .map(|dt| format_datetime(&dt, args.use_24h))
            .collect()
    } else {
        next_runs(&expr, count, start)
            .into_iter()
            .map(|dt| format_datetime(&dt, args.use_24h))
            .collect()
    };

    if args.json {
        let output = NextOutput {
            expression: cron.to_string(),
            timezone: tz_name,
            runs: runs.clone(),
        };
        println!("{}", serde_json::to_string_pretty(&output).unwrap());
    } else if args.quiet {
        for run in &runs {
            println!("{}", run);
        }
    } else {
        println!("Next {} runs (timezone: {}):", count, tz_name);
        for run in &runs {
            println!("  {}", run);
        }
    }

    Ok(())
}

fn cmd_until(cron: &str, args: &Args) -> Result<(), CronHumanError> {
    let expr = parse_cron(cron)?;
    let tz_name = get_timezone_name(args);

    // Get timezone-aware now
    let (next_str, duration) = if let Some(tz) = get_timezone(args) {
        let now = Local::now().with_timezone(&tz);
        if let Some(d) = time_until_next(&expr, now) {
            let next = now + d;
            (format_datetime(&next, args.use_24h), Some(d))
        } else {
            (String::new(), None)
        }
    } else {
        let now = Local::now();
        if let Some(d) = time_until_next(&expr, now) {
            let next = now + d;
            (format_datetime(&next, args.use_24h), Some(d))
        } else {
            (String::new(), None)
        }
    };

    if let Some(d) = duration {
        if args.json {
            let output = UntilOutput {
                next_run: next_str.clone(),
                timezone: tz_name,
                duration_seconds: d.num_seconds(),
                human_duration: crate::english::formatter::format_duration(d),
            };
            println!("{}", serde_json::to_string_pretty(&output).unwrap());
        } else if args.quiet {
            println!("{}", crate::english::formatter::format_duration(d));
        } else {
            println!("Next run: {} (timezone: {})", next_str, tz_name);
            println!(
                "Time until: {}",
                crate::english::formatter::format_duration(d)
            );
        }
    } else {
        eprintln!("No valid next run found");
    }

    Ok(())
}

fn cmd_validate(cron: &str, strict: bool, args: &Args) -> Result<(), CronHumanError> {
    let expr = parse_cron(cron)?;

    if strict {
        let warnings = validate_strict(&expr)?;
        let english = to_english(&expr, args.use_24h);

        if args.json {
            let output = ValidateOutput {
                valid: true,
                expression: cron.to_string(),
                english,
                warnings: warnings.iter().map(|w| w.message.clone()).collect(),
            };
            println!("{}", serde_json::to_string_pretty(&output).unwrap());
        } else {
            println!("Valid: {}", to_english(&expr, args.use_24h));
            for warning in warnings {
                println!("Warning: {}", warning.message);
            }
        }
    } else {
        validate_cron(&expr)?;

        if args.json {
            let output = ValidateOutput {
                valid: true,
                expression: cron.to_string(),
                english: to_english(&expr, args.use_24h),
                warnings: vec![],
            };
            println!("{}", serde_json::to_string_pretty(&output).unwrap());
        } else if args.quiet {
            println!("Valid");
        } else {
            println!("Valid: {}", to_english(&expr, args.use_24h));
        }
    }

    Ok(())
}

fn cmd_explain(cron: &str, args: &Args) -> Result<(), CronHumanError> {
    let expr = parse_cron(cron)?;
    let detailed = to_english_detailed(&expr, args.use_24h);

    if args.json {
        let output = ExplainOutput {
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
        };
        println!("{}", serde_json::to_string_pretty(&output).unwrap());
    } else {
        println!("Expression: {}", cron);
        println!();
        println!("+{:-<11}+{:-<11}+{:-<35}+", "", "", "");
        println!("| {:9} | {:9} | {:33} |", "Field", "Value", "Meaning");
        println!("+{:-<11}+{:-<11}+{:-<35}+", "", "", "");
        println!("| {:9} | {:9} | {:33} |", "Minute", &expr.minute.to_string(), &detailed.minute);
        println!("| {:9} | {:9} | {:33} |", "Hour", &expr.hour.to_string(), &detailed.hour);
        println!("| {:9} | {:9} | {:33} |", "Day", &expr.day_of_month.to_string(), &detailed.day_of_month);
        println!("| {:9} | {:9} | {:33} |", "Month", &expr.month.to_string(), &detailed.month);
        println!("| {:9} | {:9} | {:33} |", "Weekday", &expr.day_of_week.to_string(), &detailed.day_of_week);
        println!("+{:-<11}+{:-<11}+{:-<35}+", "", "", "");
        println!();
        println!("Summary: {}", detailed.summary);
        println!("Frequency: {}", detailed.frequency);
    }

    Ok(())
}

fn cmd_diff(cron1: &str, cron2: &str, args: &Args) -> Result<(), CronHumanError> {
    let expr1 = parse_cron(cron1)?;
    let expr2 = parse_cron(cron2)?;

    let english1 = to_english(&expr1, args.use_24h);
    let english2 = to_english(&expr2, args.use_24h);

    let detailed1 = to_english_detailed(&expr1, args.use_24h);
    let detailed2 = to_english_detailed(&expr2, args.use_24h);

    if args.json {
        let output = DiffOutput {
            expression1: DiffItem {
                cron: cron1.to_string(),
                english: english1,
                frequency: detailed1.frequency,
            },
            expression2: DiffItem {
                cron: cron2.to_string(),
                english: english2,
                frequency: detailed2.frequency,
            },
        };
        println!("{}", serde_json::to_string_pretty(&output).unwrap());
    } else {
        println!("Expression 1: {}", cron1);
        println!("  {}", english1);
        println!("  Runs: {}", detailed1.frequency);
        println!();
        println!("Expression 2: {}", cron2);
        println!("  {}", english2);
        println!("  Runs: {}", detailed2.frequency);
    }

    Ok(())
}

fn format_datetime<Tz: TimeZone>(dt: &DateTime<Tz>, _use_24h: bool) -> String
where
    Tz::Offset: std::fmt::Display,
{
    // Use ISO 8601 format for JSON compatibility
    dt.to_rfc3339()
}

// Output structs for JSON serialization
#[derive(Serialize)]
struct ParseOutput {
    input: String,
    cron: String,
    english: String,
}

#[derive(Serialize)]
struct EnglishOutput {
    cron: String,
    english: String,
}

#[derive(Serialize)]
struct NextOutput {
    expression: String,
    timezone: String,
    runs: Vec<String>,
}

#[derive(Serialize)]
struct UntilOutput {
    next_run: String,
    timezone: String,
    duration_seconds: i64,
    human_duration: String,
}

#[derive(Serialize)]
struct ValidateOutput {
    valid: bool,
    expression: String,
    english: String,
    warnings: Vec<String>,
}

#[derive(Serialize)]
struct ExplainOutput {
    expression: String,
    summary: String,
    fields: ExplainFields,
    frequency: String,
}

#[derive(Serialize)]
struct ExplainFields {
    minute: String,
    hour: String,
    day_of_month: String,
    month: String,
    day_of_week: String,
}

#[derive(Serialize)]
struct DiffOutput {
    expression1: DiffItem,
    expression2: DiffItem,
}

#[derive(Serialize)]
struct DiffItem {
    cron: String,
    english: String,
    frequency: String,
}
