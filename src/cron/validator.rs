use crate::cron::ast::{CronExpression, CronField};
use crate::error::CronHumanError;

pub struct Warning {
    pub message: String,
}

pub fn validate_cron(expr: &CronExpression) -> Result<(), CronHumanError> {
    validate_field(&expr.minute, "minute", 0, 59)?;
    validate_field(&expr.hour, "hour", 0, 23)?;
    validate_field(&expr.day_of_month, "day of month", 1, 31)?;
    validate_field(&expr.month, "month", 1, 12)?;
    validate_field(&expr.day_of_week, "day of week", 0, 6)?;
    Ok(())
}

pub fn validate_strict(expr: &CronExpression) -> Result<Vec<Warning>, CronHumanError> {
    validate_cron(expr)?;

    let mut warnings = Vec::new();

    // Check for February edge cases
    if let CronField::Specific(dom) = &expr.day_of_month {
        if *dom > 28 {
            if let CronField::Specific(2) = &expr.month {
                warnings.push(Warning {
                    message: format!(
                        "February never has {} days - this schedule will skip February",
                        dom
                    ),
                });
            }
        }
        if *dom == 31 {
            warnings.push(Warning {
                message: "Day 31 only exists in 7 months - schedule may run less often than expected".to_string(),
            });
        }
    }

    // Check for day 7 (Sunday) portability
    fn has_day_7(field: &CronField) -> bool {
        match field {
            CronField::Specific(7) => true,
            CronField::Range { end, .. } if *end == 7 => true,
            CronField::List(fields) => fields.iter().any(has_day_7),
            CronField::Step { base, .. } => has_day_7(base),
            _ => false,
        }
    }
    if has_day_7(&expr.day_of_week) {
        warnings.push(Warning {
            message: "Day 7 is Sunday in some implementations but invalid in others. Use 0 for portability.".to_string(),
        });
    }

    Ok(warnings)
}

fn validate_field(
    field: &CronField,
    field_name: &'static str,
    min: u8,
    max: u8,
) -> Result<(), CronHumanError> {
    match field {
        CronField::Any => Ok(()),
        CronField::Specific(v) => {
            if *v < min || *v > max {
                Err(CronHumanError::InvalidRange {
                    field: field_name,
                    min,
                    max,
                    got: *v,
                })
            } else {
                Ok(())
            }
        }
        CronField::Range { start, end } => {
            if *start < min || *start > max {
                return Err(CronHumanError::InvalidRange {
                    field: field_name,
                    min,
                    max,
                    got: *start,
                });
            }
            if *end < min || *end > max {
                return Err(CronHumanError::InvalidRange {
                    field: field_name,
                    min,
                    max,
                    got: *end,
                });
            }
            Ok(())
        }
        CronField::Step { base, step } => {
            validate_field(base, field_name, min, max)?;
            if *step == 0 {
                return Err(CronHumanError::InvalidStepValue {
                    value: *step,
                    reason: "Step cannot be 0".to_string(),
                });
            }
            if *step > max {
                return Err(CronHumanError::InvalidStepValue {
                    value: *step,
                    reason: format!("Step {} exceeds field maximum {}", step, max),
                });
            }
            Ok(())
        }
        CronField::List(fields) => {
            for f in fields {
                validate_field(f, field_name, min, max)?;
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cron::parser::parse_cron;

    #[test]
    fn test_valid_expression() {
        let expr = parse_cron("0 9 * * 1-5").unwrap();
        assert!(validate_cron(&expr).is_ok());
    }

    #[test]
    fn test_strict_feb_30() {
        let expr = parse_cron("0 0 30 2 *").unwrap();
        let warnings = validate_strict(&expr).unwrap();
        assert!(warnings.iter().any(|w| w.message.contains("February")));
    }

    #[test]
    fn test_strict_day_31() {
        let expr = parse_cron("0 0 31 * *").unwrap();
        let warnings = validate_strict(&expr).unwrap();
        assert!(warnings.iter().any(|w| w.message.contains("7 months")));
    }

    #[test]
    fn test_no_warnings_for_normal_expression() {
        let expr = parse_cron("0 9 * * 1-5").unwrap();
        let warnings = validate_strict(&expr).unwrap();
        assert!(warnings.is_empty());
    }
}
