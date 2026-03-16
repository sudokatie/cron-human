use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct CronExpression {
    pub minute: CronField,
    pub hour: CronField,
    pub day_of_month: CronField,
    pub month: CronField,
    pub day_of_week: CronField,
    original: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CronField {
    Any,
    Specific(u8),
    Range { start: u8, end: u8 },
    Step { base: Box<CronField>, step: u8 },
    List(Vec<CronField>),
}

impl CronExpression {
    pub fn new(
        minute: CronField,
        hour: CronField,
        day_of_month: CronField,
        month: CronField,
        day_of_week: CronField,
    ) -> Self {
        let original = format!("{} {} {} {} {}", minute, hour, day_of_month, month, day_of_week);
        Self { minute, hour, day_of_month, month, day_of_week, original }
    }

    pub fn with_original(mut self, original: String) -> Self {
        self.original = original;
        self
    }

    /// Get the original expression string
    #[allow(dead_code)]
    pub fn original(&self) -> &str {
        &self.original
    }

    /// Get all fields as an array
    #[allow(dead_code)]
    pub fn fields(&self) -> [&CronField; 5] {
        [&self.minute, &self.hour, &self.day_of_month, &self.month, &self.day_of_week]
    }
}

impl CronField {
    pub fn matches(&self, value: u8, max: u8) -> bool {
        match self {
            Self::Any => true,
            Self::Specific(v) => *v == value,
            Self::Range { start, end } => value >= *start && value <= *end,
            Self::Step { base, step } => {
                let start = match base.as_ref() {
                    Self::Any => 0,
                    Self::Specific(v) => *v,
                    Self::Range { start, .. } => *start,
                    _ => 0,
                };
                let end = match base.as_ref() {
                    Self::Any => max,
                    Self::Range { end, .. } => *end,
                    Self::Specific(v) => *v,
                    _ => max,
                };
                if value < start || value > end {
                    return false;
                }
                (value - start) % step == 0
            }
            Self::List(fields) => fields.iter().any(|f| f.matches(value, max)),
        }
    }

    pub fn expand(&self, max: u8) -> Vec<u8> {
        match self {
            Self::Any => (0..=max).collect(),
            Self::Specific(v) => vec![*v],
            Self::Range { start, end } => (*start..=*end).collect(),
            Self::Step { base, step } => {
                let values = base.expand(max);
                values
                    .into_iter()
                    .enumerate()
                    .filter(|(i, _)| i % (*step as usize) == 0)
                    .map(|(_, v)| v)
                    .collect()
            }
            Self::List(fields) => {
                let mut result: Vec<u8> = fields.iter().flat_map(|f| f.expand(max)).collect();
                result.sort();
                result.dedup();
                result
            }
        }
    }

    pub fn is_any(&self) -> bool {
        matches!(self, Self::Any)
    }

    pub fn is_restricted(&self) -> bool {
        !self.is_any()
    }
}

impl fmt::Display for CronExpression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} {} {} {}",
            self.minute, self.hour, self.day_of_month, self.month, self.day_of_week
        )
    }
}

impl fmt::Display for CronField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Any => write!(f, "*"),
            Self::Specific(v) => write!(f, "{}", v),
            Self::Range { start, end } => write!(f, "{}-{}", start, end),
            Self::Step { base, step } => write!(f, "{}/{}", base, step),
            Self::List(fields) => {
                let strs: Vec<String> = fields.iter().map(|field| field.to_string()).collect();
                write!(f, "{}", strs.join(","))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_any_matches_all() {
        let field = CronField::Any;
        for v in 0..=59 {
            assert!(field.matches(v, 59));
        }
    }

    #[test]
    fn test_specific_matches_only_value() {
        let field = CronField::Specific(5);
        assert!(field.matches(5, 59));
        assert!(!field.matches(4, 59));
        assert!(!field.matches(6, 59));
    }

    #[test]
    fn test_range_matches_within_bounds() {
        let field = CronField::Range { start: 1, end: 5 };
        assert!(!field.matches(0, 59));
        assert!(field.matches(1, 59));
        assert!(field.matches(3, 59));
        assert!(field.matches(5, 59));
        assert!(!field.matches(6, 59));
    }

    #[test]
    fn test_step_on_any() {
        let field = CronField::Step {
            base: Box::new(CronField::Any),
            step: 15,
        };
        assert!(field.matches(0, 59));
        assert!(field.matches(15, 59));
        assert!(field.matches(30, 59));
        assert!(field.matches(45, 59));
        assert!(!field.matches(1, 59));
        assert!(!field.matches(14, 59));
    }

    #[test]
    fn test_step_on_range() {
        let field = CronField::Step {
            base: Box::new(CronField::Range { start: 0, end: 30 }),
            step: 10,
        };
        assert!(field.matches(0, 59));
        assert!(field.matches(10, 59));
        assert!(field.matches(20, 59));
        assert!(field.matches(30, 59));
        assert!(!field.matches(40, 59)); // Outside range
        assert!(!field.matches(5, 59));
    }

    #[test]
    fn test_list_matches_any_element() {
        let field = CronField::List(vec![
            CronField::Specific(1),
            CronField::Specific(3),
            CronField::Specific(5),
        ]);
        assert!(field.matches(1, 59));
        assert!(field.matches(3, 59));
        assert!(field.matches(5, 59));
        assert!(!field.matches(2, 59));
        assert!(!field.matches(4, 59));
    }

    #[test]
    fn test_expand_any() {
        let field = CronField::Any;
        assert_eq!(field.expand(5), vec![0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_display_expression() {
        let expr = CronExpression::new(
            CronField::Specific(0),
            CronField::Specific(9),
            CronField::Any,
            CronField::Any,
            CronField::Range { start: 1, end: 5 },
        );
        assert_eq!(expr.to_string(), "0 9 * * 1-5");
    }
}
