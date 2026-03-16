use crate::cron::ast::{CronExpression, CronField};
use crate::error::CronHumanError;

pub fn parse_cron(input: &str) -> Result<CronExpression, CronHumanError> {
    let input = input.trim();
    let fields: Vec<&str> = input.split_whitespace().collect();

    if fields.len() != 5 {
        return Err(CronHumanError::InvalidFieldCount {
            expected: 5,
            got: fields.len(),
        });
    }

    let minute = parse_field(fields[0], "minute", 0, 59)?;
    let hour = parse_field(fields[1], "hour", 0, 23)?;
    let day_of_month = parse_field(fields[2], "day of month", 1, 31)?;
    let month = parse_month_field(fields[3])?;
    let day_of_week = parse_dow_field(fields[4])?;

    Ok(CronExpression::new(minute, hour, day_of_month, month, day_of_week)
        .with_original(input.to_string()))
}

pub fn is_cron_expression(input: &str) -> bool {
    let input = input.trim();
    let fields: Vec<&str> = input.split_whitespace().collect();

    if fields.len() != 5 {
        return false;
    }

    // Check if fields look like cron (contain *, numbers, /, -, or named values)
    fields.iter().all(|f| {
        f.chars().all(|c| {
            c.is_ascii_digit()
                || c == '*'
                || c == '/'
                || c == '-'
                || c == ','
                || c.is_ascii_alphabetic()
        })
    })
}

fn parse_field(
    input: &str,
    field_name: &'static str,
    min: u8,
    max: u8,
) -> Result<CronField, CronHumanError> {
    // Handle list first
    if input.contains(',') {
        let parts: Vec<&str> = input.split(',').collect();
        let fields: Result<Vec<CronField>, _> = parts
            .iter()
            .map(|p| parse_field(p, field_name, min, max))
            .collect();
        return Ok(CronField::List(fields?));
    }

    // Handle step
    if input.contains('/') {
        let parts: Vec<&str> = input.splitn(2, '/').collect();
        if parts.len() != 2 {
            return Err(CronHumanError::InvalidCronSyntax {
                field: field_name,
                value: input.to_string(),
                reason: "Invalid step format".to_string(),
            });
        }
        let base = parse_field(parts[0], field_name, min, max)?;
        let step: u8 = parts[1].parse().map_err(|_| CronHumanError::InvalidCronSyntax {
            field: field_name,
            value: input.to_string(),
            reason: format!("Invalid step value: {}", parts[1]),
        })?;
        if step == 0 {
            return Err(CronHumanError::InvalidStepValue {
                value: step,
                reason: "Step cannot be 0".to_string(),
            });
        }
        return Ok(CronField::Step {
            base: Box::new(base),
            step,
        });
    }

    // Handle range
    if input.contains('-') {
        let parts: Vec<&str> = input.splitn(2, '-').collect();
        if parts.len() != 2 {
            return Err(CronHumanError::InvalidCronSyntax {
                field: field_name,
                value: input.to_string(),
                reason: "Invalid range format".to_string(),
            });
        }
        let start: u8 = parts[0].parse().map_err(|_| CronHumanError::InvalidCronSyntax {
            field: field_name,
            value: input.to_string(),
            reason: format!("Invalid range start: {}", parts[0]),
        })?;
        let end: u8 = parts[1].parse().map_err(|_| CronHumanError::InvalidCronSyntax {
            field: field_name,
            value: input.to_string(),
            reason: format!("Invalid range end: {}", parts[1]),
        })?;
        validate_range(start, field_name, min, max)?;
        validate_range(end, field_name, min, max)?;
        return Ok(CronField::Range { start, end });
    }

    // Handle wildcard
    if input == "*" {
        return Ok(CronField::Any);
    }

    // Handle specific number
    let value: u8 = input.parse().map_err(|_| CronHumanError::InvalidCronSyntax {
        field: field_name,
        value: input.to_string(),
        reason: "Expected number or *".to_string(),
    })?;
    validate_range(value, field_name, min, max)?;
    Ok(CronField::Specific(value))
}

fn parse_month_field(input: &str) -> Result<CronField, CronHumanError> {
    let input_lower = input.to_lowercase();
    let converted = convert_month_name(&input_lower);
    parse_field(&converted, "month", 1, 12)
}

fn convert_month_name(s: &str) -> String {
    // Handle ranges and lists with month names
    let mut result = s.to_string();
    let months = [
        ("jan", "1"), ("feb", "2"), ("mar", "3"), ("apr", "4"),
        ("may", "5"), ("jun", "6"), ("jul", "7"), ("aug", "8"),
        ("sep", "9"), ("oct", "10"), ("nov", "11"), ("dec", "12"),
    ];
    for (name, num) in months {
        result = result.replace(name, num);
    }
    result
}

fn parse_dow_field(input: &str) -> Result<CronField, CronHumanError> {
    let input_lower = input.to_lowercase();
    let converted = convert_dow_name(&input_lower);
    let mut field = parse_field(&converted, "day of week", 0, 7)?;
    // Normalize 7 to 0 (both are Sunday)
    field = normalize_dow(field);
    Ok(field)
}

fn convert_dow_name(s: &str) -> String {
    let mut result = s.to_string();
    let days = [
        ("sun", "0"), ("mon", "1"), ("tue", "2"), ("wed", "3"),
        ("thu", "4"), ("fri", "5"), ("sat", "6"),
    ];
    for (name, num) in days {
        result = result.replace(name, num);
    }
    result
}

fn normalize_dow(field: CronField) -> CronField {
    match field {
        CronField::Specific(7) => CronField::Specific(0),
        CronField::Range { start, end } => {
            let start = if start == 7 { 0 } else { start };
            let end = if end == 7 { 0 } else { end };
            CronField::Range { start, end }
        }
        CronField::List(fields) => {
            CronField::List(fields.into_iter().map(normalize_dow).collect())
        }
        CronField::Step { base, step } => CronField::Step {
            base: Box::new(normalize_dow(*base)),
            step,
        },
        other => other,
    }
}

fn validate_range(value: u8, field_name: &'static str, min: u8, max: u8) -> Result<(), CronHumanError> {
    if value < min || value > max {
        return Err(CronHumanError::InvalidRange {
            field: field_name,
            min,
            max,
            got: value,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_all_any() {
        let expr = parse_cron("* * * * *").unwrap();
        assert!(expr.minute.is_any());
        assert!(expr.hour.is_any());
        assert!(expr.day_of_month.is_any());
        assert!(expr.month.is_any());
        assert!(expr.day_of_week.is_any());
    }

    #[test]
    fn test_parse_specific_values() {
        let expr = parse_cron("0 9 15 1 1").unwrap();
        assert_eq!(expr.minute, CronField::Specific(0));
        assert_eq!(expr.hour, CronField::Specific(9));
        assert_eq!(expr.day_of_month, CronField::Specific(15));
        assert_eq!(expr.month, CronField::Specific(1));
        assert_eq!(expr.day_of_week, CronField::Specific(1));
    }

    #[test]
    fn test_parse_range() {
        let expr = parse_cron("0 9-17 * * 1-5").unwrap();
        assert_eq!(expr.hour, CronField::Range { start: 9, end: 17 });
        assert_eq!(expr.day_of_week, CronField::Range { start: 1, end: 5 });
    }

    #[test]
    fn test_parse_step() {
        let expr = parse_cron("*/15 */2 * * *").unwrap();
        assert!(matches!(expr.minute, CronField::Step { step: 15, .. }));
        assert!(matches!(expr.hour, CronField::Step { step: 2, .. }));
    }

    #[test]
    fn test_parse_list() {
        let expr = parse_cron("0 9 * * 1,3,5").unwrap();
        assert!(matches!(expr.day_of_week, CronField::List(_)));
    }

    #[test]
    fn test_parse_named_months() {
        let expr = parse_cron("0 0 1 jan *").unwrap();
        assert_eq!(expr.month, CronField::Specific(1));

        let expr = parse_cron("0 0 1 dec *").unwrap();
        assert_eq!(expr.month, CronField::Specific(12));
    }

    #[test]
    fn test_parse_named_days() {
        let expr = parse_cron("0 9 * * mon").unwrap();
        assert_eq!(expr.day_of_week, CronField::Specific(1));

        let expr = parse_cron("0 9 * * mon-fri").unwrap();
        assert_eq!(expr.day_of_week, CronField::Range { start: 1, end: 5 });
    }

    #[test]
    fn test_sunday_normalization() {
        let expr = parse_cron("0 0 * * 7").unwrap();
        assert_eq!(expr.day_of_week, CronField::Specific(0));
    }

    #[test]
    fn test_invalid_field_count() {
        let err = parse_cron("* * * *").unwrap_err();
        assert!(matches!(err, CronHumanError::InvalidFieldCount { .. }));
    }

    #[test]
    fn test_invalid_minute() {
        let err = parse_cron("60 * * * *").unwrap_err();
        assert!(matches!(err, CronHumanError::InvalidRange { .. }));
    }

    #[test]
    fn test_invalid_step_zero() {
        let err = parse_cron("*/0 * * * *").unwrap_err();
        assert!(matches!(err, CronHumanError::InvalidStepValue { .. }));
    }

    #[test]
    fn test_is_cron_expression_true() {
        assert!(is_cron_expression("* * * * *"));
        assert!(is_cron_expression("0 9 * * 1-5"));
        assert!(is_cron_expression("*/15 9-17 * * mon-fri"));
    }

    #[test]
    fn test_is_cron_expression_false() {
        assert!(!is_cron_expression("every day"));
        assert!(!is_cron_expression("* * * *")); // Only 4 fields
        assert!(!is_cron_expression("every monday at 9am"));
    }
}
