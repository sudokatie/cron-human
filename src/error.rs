use std::fmt;

#[derive(Debug)]
pub enum CronHumanError {
    // Cron parsing
    InvalidFieldCount { expected: usize, got: usize },
    InvalidCronSyntax { field: &'static str, value: String, reason: String },
    InvalidRange { field: &'static str, min: u8, max: u8, got: u8 },
    InvalidStepValue { value: u8, reason: String },

    // NL parsing
    UnparseableInput { input: String, suggestion: Option<String> },
    AmbiguousInput { input: String, options: Vec<String> },

    // Runtime
    TimezoneNotFound { name: String },
    NoValidRun { expr: String, reason: String },

    // IO
    ConfigError { path: String, reason: String },
    IoError(std::io::Error),
}

impl std::error::Error for CronHumanError {}

impl fmt::Display for CronHumanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFieldCount { expected, got } => {
                write!(f, "Expected {} fields, got {}", expected, got)
            }
            Self::InvalidCronSyntax { field, value, reason } => {
                write!(f, "Invalid {} field '{}': {}", field, value, reason)
            }
            Self::InvalidRange { field, min, max, got } => {
                write!(f, "{} must be {}-{} (got {})", field, min, max, got)
            }
            Self::InvalidStepValue { value, reason } => {
                write!(f, "Invalid step value {}: {}", value, reason)
            }
            Self::UnparseableInput { input, suggestion } => {
                let mut msg = format!("Could not parse '{}'", input);
                if let Some(s) = suggestion {
                    msg.push_str(&format!(". Did you mean '{}'?", s));
                }
                write!(f, "{}", msg)
            }
            Self::AmbiguousInput { input, options } => {
                write!(f, "'{}' is ambiguous. Did you mean: {}?", input, options.join(", "))
            }
            Self::TimezoneNotFound { name } => {
                write!(f, "Timezone not found: {}", name)
            }
            Self::NoValidRun { expr, reason } => {
                write!(f, "No valid run for '{}': {}", expr, reason)
            }
            Self::ConfigError { path, reason } => {
                write!(f, "Config error in '{}': {}", path, reason)
            }
            Self::IoError(e) => write!(f, "IO error: {}", e),
        }
    }
}

impl From<std::io::Error> for CronHumanError {
    fn from(e: std::io::Error) -> Self {
        Self::IoError(e)
    }
}

pub type Result<T> = std::result::Result<T, CronHumanError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invalid_field_count_display() {
        let err = CronHumanError::InvalidFieldCount { expected: 5, got: 4 };
        assert_eq!(err.to_string(), "Expected 5 fields, got 4");
    }

    #[test]
    fn test_invalid_range_display() {
        let err = CronHumanError::InvalidRange {
            field: "minute",
            min: 0,
            max: 59,
            got: 60,
        };
        assert_eq!(err.to_string(), "minute must be 0-59 (got 60)");
    }

    #[test]
    fn test_unparseable_with_suggestion() {
        let err = CronHumanError::UnparseableInput {
            input: "evry monday".to_string(),
            suggestion: Some("every monday".to_string()),
        };
        assert!(err.to_string().contains("Did you mean"));
    }

    #[test]
    fn test_from_io_error() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let err: CronHumanError = io_err.into();
        assert!(matches!(err, CronHumanError::IoError(_)));
    }
}
