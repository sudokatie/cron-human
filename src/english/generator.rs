use crate::cron::ast::{CronExpression, CronField};
use crate::english::formatter::{format_day_list, format_ordinal, format_time};

pub fn to_english(expr: &CronExpression, use_24h: bool) -> String {
    // Special cases first
    if is_every_minute(expr) {
        return "Every minute".to_string();
    }

    if is_every_hour_on_hour(expr) {
        return "Every hour, on the hour".to_string();
    }

    let mut parts = Vec::new();

    // Frequency component
    if let Some(freq) = describe_frequency(expr) {
        parts.push(freq);
    }

    // Time component
    if let Some(time) = describe_time(expr, use_24h) {
        parts.push(time);
    }

    // Day component
    if let Some(day) = describe_days(expr) {
        parts.push(day);
    }

    // Month component
    if let Some(month) = describe_months(expr) {
        parts.push(month);
    }

    if parts.is_empty() {
        // Fallback: generate a basic description from the fields
        return generate_fallback_description(expr, use_24h);
    }

    capitalize_first(&parts.join(", "))
}

fn generate_fallback_description(expr: &CronExpression, _use_24h: bool) -> String {
    // Generate a basic description using the detailed field descriptions
    let mut parts = Vec::new();
    
    // Describe minute
    let min_desc = describe_field(&expr.minute, "minute", 0, 59);
    if !expr.minute.is_any() {
        parts.push(min_desc);
    }
    
    // Describe hour
    let hour_desc = describe_field(&expr.hour, "hour", 0, 23);
    if !expr.hour.is_any() {
        parts.push(hour_desc);
    }
    
    // Describe day of week
    if !expr.day_of_week.is_any() {
        let dow_desc = describe_field(&expr.day_of_week, "day of week", 0, 6);
        parts.push(dow_desc);
    }
    
    // Describe day of month
    if !expr.day_of_month.is_any() {
        let dom_desc = describe_field(&expr.day_of_month, "day of month", 1, 31);
        parts.push(dom_desc);
    }
    
    // Describe month
    if !expr.month.is_any() {
        let month_desc = describe_field(&expr.month, "month", 1, 12);
        parts.push(month_desc);
    }
    
    if parts.is_empty() {
        // Everything is *, so it's every minute
        "Every minute".to_string()
    } else {
        capitalize_first(&parts.join(", "))
    }
}

pub fn to_english_detailed(expr: &CronExpression, use_24h: bool) -> DetailedDescription {
    DetailedDescription {
        summary: to_english(expr, use_24h),
        minute: describe_field(&expr.minute, "minute", 0, 59),
        hour: describe_field(&expr.hour, "hour", 0, 23),
        day_of_month: describe_field(&expr.day_of_month, "day of month", 1, 31),
        month: describe_field(&expr.month, "month", 1, 12),
        day_of_week: describe_field(&expr.day_of_week, "day of week", 0, 6),
        frequency: estimate_frequency(expr),
    }
}

#[derive(Debug)]
pub struct DetailedDescription {
    pub summary: String,
    pub minute: String,
    pub hour: String,
    pub day_of_month: String,
    pub month: String,
    pub day_of_week: String,
    pub frequency: String,
}

fn is_every_minute(expr: &CronExpression) -> bool {
    expr.minute.is_any()
        && expr.hour.is_any()
        && expr.day_of_month.is_any()
        && expr.month.is_any()
        && expr.day_of_week.is_any()
}

fn is_every_hour_on_hour(expr: &CronExpression) -> bool {
    matches!(expr.minute, CronField::Specific(0))
        && expr.hour.is_any()
        && expr.day_of_month.is_any()
        && expr.month.is_any()
        && expr.day_of_week.is_any()
}

fn describe_frequency(expr: &CronExpression) -> Option<String> {
    // Check for step patterns
    if let CronField::Step { step, .. } = &expr.minute {
        return Some(format!("every {} minutes", step));
    }

    if let CronField::Step { step, .. } = &expr.hour {
        if matches!(expr.minute, CronField::Specific(0)) {
            return Some(format!("every {} hours", step));
        }
    }

    // If minute is 0 and hour is specific, it's a daily schedule
    if matches!(expr.minute, CronField::Specific(0)) {
        if let CronField::Specific(_) = &expr.hour {
            return Some("every day".to_string());
        }
    }

    // If minute is a list and hour is any, describe as "every hour at minutes X"
    if let CronField::List(mins) = &expr.minute {
        if expr.hour.is_any() {
            let min_vals: Vec<String> = mins.iter().filter_map(|m| {
                if let CronField::Specific(v) = m { Some(format!(":{:02}", v)) } else { None }
            }).collect();
            if !min_vals.is_empty() {
                return Some(format!("every hour at {}", min_vals.join(" and ")));
            }
        }
    }

    // If minute is specific and hour is any, it's "every hour at :XX"
    if let CronField::Specific(min) = &expr.minute {
        if expr.hour.is_any() && *min != 0 {
            return Some(format!("every hour at :{:02}", min));
        }
    }

    None
}

fn describe_time(expr: &CronExpression, use_24h: bool) -> Option<String> {
    // Time range
    if let CronField::Range { start, end } = &expr.hour {
        if matches!(expr.minute, CronField::Step { .. }) {
            return Some(format!(
                "between {} and {}",
                format_time(*start, 0, use_24h),
                format_time(*end, 59, use_24h)
            ));
        }
    }

    // Specific time
    if let CronField::Specific(hour) = &expr.hour {
        if let CronField::Specific(minute) = &expr.minute {
            let time_str = format_time(*hour, *minute, use_24h);
            return Some(format!("at {}", time_str));
        }
        // Specific hour with multiple minutes (e.g., 0,30 9 * * *)
        if let CronField::List(mins) = &expr.minute {
            let times: Vec<String> = mins.iter().filter_map(|m| {
                if let CronField::Specific(min) = m {
                    Some(format_time(*hour, *min, use_24h))
                } else {
                    None
                }
            }).collect();
            if times.len() == 2 {
                return Some(format!("at {} and {}", times[0], times[1]));
            } else if !times.is_empty() {
                let last = times.last().unwrap();
                let rest = &times[..times.len() - 1];
                return Some(format!("at {}, and {}", rest.join(", "), last));
            }
        }
    }

    // Step hour with multiple minutes (e.g., 0,30 */2 * * *)
    if let CronField::Step { step, .. } = &expr.hour {
        if let CronField::List(mins) = &expr.minute {
            let min_strs: Vec<String> = mins.iter().filter_map(|m| {
                if let CronField::Specific(min) = m {
                    Some(format!(":{:02}", min))
                } else {
                    None
                }
            }).collect();
            if !min_strs.is_empty() {
                return Some(format!("every {} hours at {}", step, min_strs.join(" and ")));
            }
        }
    }
    
    // Range hour with multiple minutes (e.g., 0,30 9-17 * * *)
    if let CronField::Range { start, end } = &expr.hour {
        if let CronField::List(mins) = &expr.minute {
            let min_strs: Vec<String> = mins.iter().filter_map(|m| {
                if let CronField::Specific(min) = m {
                    Some(format!(":{:02}", min))
                } else {
                    None
                }
            }).collect();
            if !min_strs.is_empty() {
                return Some(format!("between {} and {}, at {}", 
                    format_time(*start, 0, use_24h),
                    format_time(*end, 59, use_24h),
                    min_strs.join(" and ")));
            }
        }
    }

    // Multiple times (list of hours with specific minute)
    if let CronField::List(hours) = &expr.hour {
        if let CronField::Specific(minute) = &expr.minute {
            let times: Vec<String> = hours
                .iter()
                .filter_map(|h| {
                    if let CronField::Specific(h) = h {
                        Some(format_time(*h, *minute, use_24h))
                    } else {
                        None
                    }
                })
                .collect();

            if times.len() == 2 {
                return Some(format!("at {} and {}", times[0], times[1]));
            } else if !times.is_empty() {
                let last = times.last().unwrap();
                let rest = &times[..times.len() - 1];
                return Some(format!("at {}, and {}", rest.join(", "), last));
            }
        }
        // List of hours with list of minutes
        if let CronField::List(mins) = &expr.minute {
            let hour_vals: Vec<u8> = hours.iter().filter_map(|h| {
                if let CronField::Specific(v) = h { Some(*v) } else { None }
            }).collect();
            let min_strs: Vec<String> = mins.iter().filter_map(|m| {
                if let CronField::Specific(min) = m { Some(format!(":{:02}", min)) } else { None }
            }).collect();
            if !hour_vals.is_empty() && !min_strs.is_empty() {
                let hour_strs: Vec<String> = hour_vals.iter().map(|h| format_time(*h, 0, use_24h).split(':').next().unwrap_or("").to_string()).collect();
                return Some(format!("at {} {}", hour_strs.join(" and "), min_strs.join(" and ")));
            }
        }
    }

    None
}

fn describe_days(expr: &CronExpression) -> Option<String> {
    // Day of week
    match &expr.day_of_week {
        CronField::Range { start: 1, end: 5 } => {
            return Some("Monday through Friday".to_string());
        }
        CronField::Range { start, end } => {
            return Some(format_day_list(&(*start..=*end).collect::<Vec<_>>()));
        }
        CronField::Specific(dow) => {
            return Some(format_day_list(&[*dow]));
        }
        CronField::List(days) => {
            let dow_values: Vec<u8> = days
                .iter()
                .filter_map(|d| {
                    if let CronField::Specific(v) = d {
                        Some(*v)
                    } else {
                        None
                    }
                })
                .collect();

            // Check for weekends
            let mut sorted = dow_values.clone();
            sorted.sort();
            if sorted == vec![0, 6] {
                return Some("on weekends".to_string());
            }

            if !dow_values.is_empty() {
                return Some(format_day_list(&dow_values));
            }
        }
        _ => {}
    }

    // Day of month
    if let CronField::Specific(dom) = &expr.day_of_month {
        return Some(format!("on the {}", format_ordinal(*dom)));
    }

    if let CronField::List(days) = &expr.day_of_month {
        let dom_values: Vec<String> = days
            .iter()
            .filter_map(|d| {
                if let CronField::Specific(v) = d {
                    Some(format_ordinal(*v))
                } else {
                    None
                }
            })
            .collect();

        if dom_values.len() == 2 {
            return Some(format!("on the {} and {}", dom_values[0], dom_values[1]));
        } else if !dom_values.is_empty() {
            let last = dom_values.last().unwrap();
            let rest = &dom_values[..dom_values.len() - 1];
            return Some(format!("on the {}, and {}", rest.join(", "), last));
        }
    }

    None
}

fn describe_months(expr: &CronExpression) -> Option<String> {
    let month_name = |m: u8| -> &'static str {
        match m {
            1 => "January",
            2 => "February",
            3 => "March",
            4 => "April",
            5 => "May",
            6 => "June",
            7 => "July",
            8 => "August",
            9 => "September",
            10 => "October",
            11 => "November",
            12 => "December",
            _ => "Unknown",
        }
    };

    if let CronField::Specific(month) = &expr.month {
        return Some(format!("in {}", month_name(*month)));
    }

    if let CronField::List(months) = &expr.month {
        let names: Vec<&str> = months
            .iter()
            .filter_map(|m| {
                if let CronField::Specific(v) = m {
                    Some(month_name(*v))
                } else {
                    None
                }
            })
            .collect();

        if names.len() == 2 {
            return Some(format!("in {} and {}", names[0], names[1]));
        } else if !names.is_empty() {
            let last = names.last().unwrap();
            let rest = &names[..names.len() - 1];
            return Some(format!("in {}, and {}", rest.join(", "), last));
        }
    }

    None
}

fn describe_field(field: &CronField, name: &str, _min: u8, max: u8) -> String {
    match name {
        "minute" => describe_minute_field(field, max),
        "hour" => describe_hour_field(field),
        "day of month" => describe_dom_field(field),
        "month" => describe_month_field(field),
        "day of week" => describe_dow_field(field),
        _ => describe_generic_field(field),
    }
}

fn describe_minute_field(field: &CronField, max: u8) -> String {
    match field {
        CronField::Any => "Every minute (0-59)".to_string(),
        CronField::Specific(v) => format!("At minute {}", v),
        CronField::Range { start, end } => format!("Minutes {} through {}", start, end),
        CronField::Step { step, .. } => {
            let values = field.expand(max);
            let vals_str: Vec<String> = values.iter().map(|v| v.to_string()).collect();
            format!("Every {} minutes ({})", step, vals_str.join(", "))
        }
        CronField::List(fields) => {
            let mins: Vec<String> = fields.iter().filter_map(|f| {
                if let CronField::Specific(v) = f { Some(v.to_string()) } else { None }
            }).collect();
            format!("At minutes {}", mins.join(", "))
        }
    }
}

fn describe_hour_field(field: &CronField) -> String {
    match field {
        CronField::Any => "Every hour (0-23)".to_string(),
        CronField::Specific(v) => format!("At {}", format_hour_for_explain(*v)),
        CronField::Range { start, end } => {
            format!("Between {} and {}", format_hour_for_explain(*start), format_hour_for_explain(*end))
        }
        CronField::Step { step, .. } => format!("Every {} hours", step),
        CronField::List(fields) => {
            let hours: Vec<String> = fields.iter().filter_map(|f| {
                if let CronField::Specific(v) = f { Some(format_hour_for_explain(*v)) } else { None }
            }).collect();
            format!("At {}", hours.join(" and "))
        }
    }
}

fn describe_dom_field(field: &CronField) -> String {
    match field {
        CronField::Any => "Every day of the month".to_string(),
        CronField::Specific(v) => format!("On the {}", format_ordinal(*v)),
        CronField::Range { start, end } => {
            format!("Days {} through {}", start, end)
        }
        CronField::Step { step, .. } => format!("Every {} days", step),
        CronField::List(fields) => {
            let days: Vec<String> = fields.iter().filter_map(|f| {
                if let CronField::Specific(v) = f { Some(format_ordinal(*v)) } else { None }
            }).collect();
            format!("On the {}", days.join(" and "))
        }
    }
}

fn describe_month_field(field: &CronField) -> String {
    let month_name = |m: u8| -> &'static str {
        match m {
            1 => "January", 2 => "February", 3 => "March", 4 => "April",
            5 => "May", 6 => "June", 7 => "July", 8 => "August",
            9 => "September", 10 => "October", 11 => "November", 12 => "December",
            _ => "Unknown",
        }
    };
    
    match field {
        CronField::Any => "Every month".to_string(),
        CronField::Specific(v) => format!("In {}", month_name(*v)),
        CronField::Range { start, end } => {
            format!("{} through {}", month_name(*start), month_name(*end))
        }
        CronField::Step { step, .. } => format!("Every {} months", step),
        CronField::List(fields) => {
            let months: Vec<&str> = fields.iter().filter_map(|f| {
                if let CronField::Specific(v) = f { Some(month_name(*v)) } else { None }
            }).collect();
            format!("In {}", months.join(" and "))
        }
    }
}

fn describe_dow_field(field: &CronField) -> String {
    let day_name = |d: u8| -> &'static str {
        match d {
            0 | 7 => "Sunday", 1 => "Monday", 2 => "Tuesday", 3 => "Wednesday",
            4 => "Thursday", 5 => "Friday", 6 => "Saturday",
            _ => "Unknown",
        }
    };
    
    match field {
        CronField::Any => "Every day of the week".to_string(),
        CronField::Specific(v) => format!("On {}", day_name(*v)),
        CronField::Range { start, end } => {
            // Special cases
            if *start == 1 && *end == 5 {
                "Monday through Friday".to_string()
            } else if (*start == 0 || *start == 7) && *end == 6 {
                "Every day".to_string()
            } else {
                format!("{} through {}", day_name(*start), day_name(*end))
            }
        }
        CronField::Step { step, .. } => format!("Every {} days", step),
        CronField::List(fields) => {
            // Check for weekends
            let values: Vec<u8> = fields.iter().filter_map(|f| {
                if let CronField::Specific(v) = f { Some(*v) } else { None }
            }).collect();
            if values == vec![0, 6] || values == vec![6, 0] {
                "Saturday and Sunday".to_string()
            } else {
                let days: Vec<&str> = values.iter().map(|v| day_name(*v)).collect();
                days.join(" and ")
            }
        }
    }
}

fn describe_generic_field(field: &CronField) -> String {
    match field {
        CronField::Any => "*".to_string(),
        CronField::Specific(v) => v.to_string(),
        CronField::Range { start, end } => format!("{}-{}", start, end),
        CronField::Step { base, step } => {
            format!("{}/{}", describe_generic_field(base), step)
        }
        CronField::List(fields) => {
            fields.iter().map(describe_generic_field).collect::<Vec<_>>().join(",")
        }
    }
}

fn format_hour_for_explain(hour: u8) -> String {
    match hour {
        0 => "12 AM (midnight)".to_string(),
        1..=11 => format!("{} AM", hour),
        12 => "12 PM (noon)".to_string(),
        13..=23 => format!("{} PM", hour - 12),
        _ => hour.to_string(),
    }
}

fn estimate_frequency(expr: &CronExpression) -> String {
    // Simple estimation
    let minute_runs = field_cardinality(&expr.minute, 60);
    let hour_runs = field_cardinality(&expr.hour, 24);
    let dom_runs = field_cardinality(&expr.day_of_month, 31);
    let month_runs = field_cardinality(&expr.month, 12);
    let dow_runs = field_cardinality(&expr.day_of_week, 7);

    // Approximate runs per year
    let daily_runs = (minute_runs * hour_runs) as f64;
    let monthly_runs = daily_runs * dom_runs.min(28) as f64;
    let yearly_runs = monthly_runs * month_runs as f64;

    // Adjust for DOW (rough approximation)
    let yearly_runs = if dow_runs < 7 {
        yearly_runs * (dow_runs as f64 / 7.0)
    } else {
        yearly_runs
    };

    if yearly_runs > 1000.0 {
        format!("~{:.0} times/year", yearly_runs)
    } else if yearly_runs > 1.0 {
        format!("{:.0} times/year", yearly_runs)
    } else {
        "less than once/year".to_string()
    }
}

fn field_cardinality(field: &CronField, max: u8) -> u32 {
    match field {
        CronField::Any => max as u32,
        CronField::Specific(_) => 1,
        CronField::Range { start, end } => (end - start + 1) as u32,
        CronField::Step { base, step } => {
            let base_card = field_cardinality(base, max);
            base_card.div_ceil(*step as u32)
        }
        CronField::List(fields) => fields.iter().map(|f| field_cardinality(f, max)).sum(),
    }
}

fn capitalize_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        None => String::new(),
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cron::parser::parse_cron;

    fn to_en(cron: &str) -> String {
        let expr = parse_cron(cron).unwrap();
        to_english(&expr, false)
    }

    #[test]
    fn test_every_minute() {
        assert_eq!(to_en("* * * * *"), "Every minute");
    }

    #[test]
    fn test_every_hour() {
        assert_eq!(to_en("0 * * * *"), "Every hour, on the hour");
    }

    #[test]
    fn test_daily_at_9am() {
        let result = to_en("0 9 * * *");
        assert!(result.contains("9 AM") || result.contains("9:00 AM"));
    }

    #[test]
    fn test_weekdays() {
        let result = to_en("0 9 * * 1-5");
        assert!(result.contains("Monday through Friday"));
    }

    #[test]
    fn test_every_15_minutes() {
        let result = to_en("*/15 * * * *");
        assert!(result.to_lowercase().contains("every 15 minutes"));
    }

    #[test]
    fn test_specific_day_of_month() {
        let result = to_en("0 0 15 * *");
        assert!(result.contains("15th"));
    }

    #[test]
    fn test_specific_month() {
        let result = to_en("0 0 1 1 *");
        assert!(result.contains("January"));
    }

    #[test]
    fn test_multiple_hours() {
        let result = to_en("0 9,17 * * *");
        assert!(result.contains("9 AM") || result.contains("9:00 AM"));
        assert!(result.contains("5 PM") || result.contains("17:00"));
    }

    #[test]
    fn test_detailed_description() {
        let expr = parse_cron("*/15 9-17 * * 1-5").unwrap();
        let detailed = to_english_detailed(&expr, false);
        assert!(!detailed.summary.is_empty());
        assert!(!detailed.frequency.is_empty());
    }
}
