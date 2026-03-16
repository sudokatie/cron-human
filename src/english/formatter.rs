use chrono::Duration;

pub fn format_time(hour: u8, minute: u8, use_24h: bool) -> String {
    if use_24h {
        format!("{:02}:{:02}", hour, minute)
    } else {
        let (h, period) = if hour == 0 {
            (12, "AM")
        } else if hour < 12 {
            (hour, "AM")
        } else if hour == 12 {
            (12, "PM")
        } else {
            (hour - 12, "PM")
        };

        if minute == 0 {
            format!("{} {}", h, period)
        } else {
            format!("{}:{:02} {}", h, minute, period)
        }
    }
}

/// Format hour only (convenience wrapper)
#[allow(dead_code)]
pub fn format_hour(hour: u8, use_24h: bool) -> String {
    format_time(hour, 0, use_24h)
}

pub fn format_ordinal(n: u8) -> String {
    let suffix = match n {
        1 | 21 | 31 => "st",
        2 | 22 => "nd",
        3 | 23 => "rd",
        _ => "th",
    };
    format!("{}{}", n, suffix)
}

pub fn format_weekday(dow: u8) -> &'static str {
    match dow {
        0 => "Sunday",
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        4 => "Thursday",
        5 => "Friday",
        6 => "Saturday",
        _ => "Unknown",
    }
}

/// Format weekday as short name (e.g., "Mon")
#[allow(dead_code)]
pub fn format_weekday_short(dow: u8) -> &'static str {
    match dow {
        0 => "Sun",
        1 => "Mon",
        2 => "Tue",
        3 => "Wed",
        4 => "Thu",
        5 => "Fri",
        6 => "Sat",
        _ => "???",
    }
}

pub fn format_month(month: u8) -> &'static str {
    match month {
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
}

pub fn format_duration(duration: Duration) -> String {
    let total_secs = duration.num_seconds();
    if total_secs < 0 {
        return "in the past".to_string();
    }

    let days = total_secs / 86400;
    let hours = (total_secs % 86400) / 3600;
    let minutes = (total_secs % 3600) / 60;

    let mut parts = Vec::new();

    if days > 0 {
        parts.push(format!("{} day{}", days, if days == 1 { "" } else { "s" }));
    }
    if hours > 0 {
        parts.push(format!("{} hour{}", hours, if hours == 1 { "" } else { "s" }));
    }
    if minutes > 0 || parts.is_empty() {
        parts.push(format!(
            "{} minute{}",
            minutes,
            if minutes == 1 { "" } else { "s" }
        ));
    }

    parts.join(", ")
}

pub fn format_day_list(days: &[u8]) -> String {
    if days.is_empty() {
        return String::new();
    }

    if days.len() == 1 {
        return format_weekday(days[0]).to_string();
    }

    // Check for consecutive ranges
    let mut sorted: Vec<u8> = days.to_vec();
    sorted.sort();
    sorted.dedup();

    // Check for weekdays (1-5)
    if sorted == vec![1, 2, 3, 4, 5] {
        return "Monday through Friday".to_string();
    }

    // Check for weekends (0, 6)
    if sorted == vec![0, 6] {
        return "Saturday and Sunday".to_string();
    }

    // Format as list
    let names: Vec<&str> = sorted.iter().map(|d| format_weekday(*d)).collect();
    if names.len() == 2 {
        format!("{} and {}", names[0], names[1])
    } else {
        let last = names.last().unwrap();
        let rest = &names[..names.len() - 1];
        format!("{}, and {}", rest.join(", "), last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_time_12h() {
        assert_eq!(format_time(0, 0, false), "12 AM");
        assert_eq!(format_time(9, 0, false), "9 AM");
        assert_eq!(format_time(12, 0, false), "12 PM");
        assert_eq!(format_time(17, 0, false), "5 PM");
        assert_eq!(format_time(23, 30, false), "11:30 PM");
    }

    #[test]
    fn test_format_time_24h() {
        assert_eq!(format_time(0, 0, true), "00:00");
        assert_eq!(format_time(9, 30, true), "09:30");
        assert_eq!(format_time(17, 0, true), "17:00");
    }

    #[test]
    fn test_format_ordinal() {
        assert_eq!(format_ordinal(1), "1st");
        assert_eq!(format_ordinal(2), "2nd");
        assert_eq!(format_ordinal(3), "3rd");
        assert_eq!(format_ordinal(4), "4th");
        assert_eq!(format_ordinal(11), "11th");
        assert_eq!(format_ordinal(12), "12th");
        assert_eq!(format_ordinal(13), "13th");
        assert_eq!(format_ordinal(21), "21st");
        assert_eq!(format_ordinal(22), "22nd");
        assert_eq!(format_ordinal(23), "23rd");
        assert_eq!(format_ordinal(31), "31st");
    }

    #[test]
    fn test_format_weekday() {
        assert_eq!(format_weekday(0), "Sunday");
        assert_eq!(format_weekday(1), "Monday");
        assert_eq!(format_weekday(6), "Saturday");
    }

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(Duration::minutes(30)), "30 minutes");
        assert_eq!(format_duration(Duration::hours(2)), "2 hours");
        assert_eq!(
            format_duration(Duration::hours(2) + Duration::minutes(15)),
            "2 hours, 15 minutes"
        );
        assert_eq!(
            format_duration(Duration::days(1) + Duration::hours(3)),
            "1 day, 3 hours"
        );
    }

    #[test]
    fn test_format_day_list() {
        assert_eq!(format_day_list(&[1, 2, 3, 4, 5]), "Monday through Friday");
        assert_eq!(format_day_list(&[0, 6]), "Saturday and Sunday");
        assert_eq!(format_day_list(&[1]), "Monday");
        assert_eq!(format_day_list(&[1, 3, 5]), "Monday, Wednesday, and Friday");
    }
}
