#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Frequency
    Every,
    Each,
    Once,
    Twice,
    Hourly,
    Daily,
    Weekly,
    Monthly,
    Yearly,
    Annually,

    // Time markers
    At,
    On,
    During,
    Between,
    And,
    Or,
    From,
    To,
    Until,

    // Numbers
    Number(u8),
    Ordinal(u8),

    // Units
    Minute,
    Minutes,
    Hour,
    Hours,
    Day,
    Days,
    Week,
    Weeks,
    Month,
    Months,
    Year,
    Years,

    // Days
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
    Weekday,
    Weekdays,
    Weekend,
    Weekends,

    // Time values
    Time { hour: u8, minute: u8, is_pm: Option<bool> },
    Noon,
    Midnight,
    Morning,
    Afternoon,
    Evening,
    Night,
    BusinessHours,

    // Modifiers
    Other,
    First,
    Last,
    Second,
    Third,
    Fourth,

    // Unknown
    Unknown(String),
}

pub struct TokenStream {
    tokens: Vec<Token>,
    pos: usize,
}

impl TokenStream {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    pub fn advance(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.pos).cloned();
        if token.is_some() {
            self.pos += 1;
        }
        token
    }

    pub fn is_empty(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    pub fn remaining(&self) -> &[Token] {
        &self.tokens[self.pos..]
    }
}

pub fn tokenize(input: &str) -> Vec<Token> {
    let input = input.to_lowercase();
    let mut tokens = Vec::new();

    // Split and normalize
    let normalized = input.replace(',', " , ");
    let words: Vec<&str> = normalized.split_whitespace().collect();

    let mut i = 0;
    while i < words.len() {
        let word = words[i];

        // Try multi-word tokens first
        if i + 1 < words.len() {
            let two_word = format!("{} {}", word, words[i + 1]);
            if let Some(token) = match_multi_word(&two_word) {
                tokens.push(token);
                i += 2;
                continue;
            }
        }

        // Try single word
        if let Some(token) = match_single_word(word) {
            tokens.push(token);
        } else if let Some(token) = parse_time(word) {
            tokens.push(token);
        } else if let Some(token) = parse_number(word) {
            tokens.push(token);
        } else if word != "," && word != "the" && word != "of" && word != "a" {
            tokens.push(Token::Unknown(word.to_string()));
        }

        i += 1;
    }

    tokens
}

fn match_multi_word(s: &str) -> Option<Token> {
    match s {
        "every other" => Some(Token::Other),
        "business hours" => Some(Token::BusinessHours),
        _ => None,
    }
}

fn match_single_word(word: &str) -> Option<Token> {
    match word {
        "every" => Some(Token::Every),
        "each" => Some(Token::Each),
        "once" => Some(Token::Once),
        "twice" => Some(Token::Twice),
        "hourly" => Some(Token::Hourly),
        "daily" => Some(Token::Daily),
        "weekly" => Some(Token::Weekly),
        "monthly" => Some(Token::Monthly),
        "yearly" => Some(Token::Yearly),
        "annually" => Some(Token::Annually),
        "at" => Some(Token::At),
        "on" => Some(Token::On),
        "during" => Some(Token::During),
        "between" => Some(Token::Between),
        "and" => Some(Token::And),
        "or" => Some(Token::Or),
        "from" => Some(Token::From),
        "to" => Some(Token::To),
        "until" => Some(Token::Until),
        "minute" => Some(Token::Minute),
        "minutes" => Some(Token::Minutes),
        "hour" => Some(Token::Hour),
        "hours" => Some(Token::Hours),
        "day" => Some(Token::Day),
        "days" => Some(Token::Days),
        "week" => Some(Token::Week),
        "weeks" => Some(Token::Weeks),
        "month" => Some(Token::Month),
        "months" => Some(Token::Months),
        "year" => Some(Token::Year),
        "years" => Some(Token::Years),
        "monday" | "mon" => Some(Token::Monday),
        "tuesday" | "tue" | "tues" => Some(Token::Tuesday),
        "wednesday" | "wed" => Some(Token::Wednesday),
        "thursday" | "thu" | "thur" | "thurs" => Some(Token::Thursday),
        "friday" | "fri" => Some(Token::Friday),
        "saturday" | "sat" => Some(Token::Saturday),
        "sunday" | "sun" => Some(Token::Sunday),
        "weekday" => Some(Token::Weekday),
        "weekdays" => Some(Token::Weekdays),
        "weekend" => Some(Token::Weekend),
        "weekends" => Some(Token::Weekends),
        "noon" => Some(Token::Noon),
        "midnight" => Some(Token::Midnight),
        "morning" => Some(Token::Morning),
        "afternoon" => Some(Token::Afternoon),
        "evening" => Some(Token::Evening),
        "night" => Some(Token::Night),
        "other" => Some(Token::Other),
        "first" => Some(Token::First),
        "second" => Some(Token::Second),
        "third" => Some(Token::Third),
        "fourth" => Some(Token::Fourth),
        "last" => Some(Token::Last),
        _ => None,
    }
}

fn parse_time(word: &str) -> Option<Token> {
    let word = word.to_lowercase();

    // Check for am/pm suffix
    let (time_part, is_pm) = if word.ends_with("am") {
        (&word[..word.len() - 2], Some(false))
    } else if word.ends_with("pm") {
        (&word[..word.len() - 2], Some(true))
    } else {
        (word.as_str(), None)
    };

    // Parse hour:minute or just hour
    let (hour, minute) = if time_part.contains(':') {
        let parts: Vec<&str> = time_part.split(':').collect();
        if parts.len() != 2 {
            return None;
        }
        let h: u8 = parts[0].parse().ok()?;
        let m: u8 = parts[1].parse().ok()?;
        (h, m)
    } else {
        // Must have am/pm to be a time without colon
        is_pm?;
        let h: u8 = time_part.parse().ok()?;
        (h, 0)
    };

    // Convert 12-hour to 24-hour
    let hour = match is_pm {
        Some(true) if hour < 12 => hour + 12,
        Some(true) if hour == 12 => 12,
        Some(false) if hour == 12 => 0,
        _ => hour,
    };

    if hour > 23 || minute > 59 {
        return None;
    }

    Some(Token::Time { hour, minute, is_pm })
}

fn parse_number(word: &str) -> Option<Token> {
    // Try ordinals: 1st, 2nd, 3rd, 15th
    if word.ends_with("st") || word.ends_with("nd") || word.ends_with("rd") || word.ends_with("th")
    {
        let num_part = &word[..word.len() - 2];
        if let Ok(n) = num_part.parse::<u8>() {
            return Some(Token::Ordinal(n));
        }
    }

    // Try plain number
    if let Ok(n) = word.parse::<u8>() {
        return Some(Token::Number(n));
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_tokenize() {
        let tokens = tokenize("every minute");
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0], Token::Every);
        assert_eq!(tokens[1], Token::Minute);
    }

    #[test]
    fn test_time_12h() {
        let tokens = tokenize("at 9am");
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0], Token::At);
        assert!(matches!(tokens[1], Token::Time { hour: 9, minute: 0, .. }));
    }

    #[test]
    fn test_time_12h_with_minutes() {
        let tokens = tokenize("at 9:30am");
        assert_eq!(tokens.len(), 2);
        assert!(matches!(tokens[1], Token::Time { hour: 9, minute: 30, .. }));
    }

    #[test]
    fn test_time_24h() {
        let tokens = tokenize("at 14:30");
        assert_eq!(tokens.len(), 2);
        assert!(matches!(tokens[1], Token::Time { hour: 14, minute: 30, .. }));
    }

    #[test]
    fn test_pm_conversion() {
        let tokens = tokenize("9pm");
        assert!(matches!(tokens[0], Token::Time { hour: 21, minute: 0, .. }));
    }

    #[test]
    fn test_noon_midnight_edge() {
        let tokens = tokenize("12pm");
        assert!(matches!(tokens[0], Token::Time { hour: 12, minute: 0, .. }));

        let tokens = tokenize("12am");
        assert!(matches!(tokens[0], Token::Time { hour: 0, minute: 0, .. }));
    }

    #[test]
    fn test_day_names() {
        let tokens = tokenize("monday");
        assert_eq!(tokens[0], Token::Monday);

        let tokens = tokenize("mon");
        assert_eq!(tokens[0], Token::Monday);
    }

    #[test]
    fn test_ordinals() {
        let tokens = tokenize("1st");
        assert_eq!(tokens[0], Token::Ordinal(1));

        let tokens = tokenize("15th");
        assert_eq!(tokens[0], Token::Ordinal(15));

        let tokens = tokenize("2nd");
        assert_eq!(tokens[0], Token::Ordinal(2));

        let tokens = tokenize("3rd");
        assert_eq!(tokens[0], Token::Ordinal(3));
    }

    #[test]
    fn test_multi_word() {
        let tokens = tokenize("every other day");
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0], Token::Other);
        assert_eq!(tokens[1], Token::Day);
    }

    #[test]
    fn test_business_hours() {
        let tokens = tokenize("during business hours");
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0], Token::During);
        assert_eq!(tokens[1], Token::BusinessHours);
    }

    #[test]
    fn test_filler_words_skipped() {
        let tokens = tokenize("on the 15th of the month");
        // Should not contain "the" or "of"
        assert!(!tokens.iter().any(|t| matches!(t, Token::Unknown(s) if s == "the" || s == "of")));
    }
    
    #[test]
    fn test_token_stream_remaining() {
        let tokens = tokenize("every day at 9am");
        let mut stream = TokenStream::new(tokens);
        
        // Consume first two tokens
        stream.advance();
        stream.advance();
        
        // Check remaining
        let remaining = stream.remaining();
        assert_eq!(remaining.len(), 2);
        assert_eq!(remaining[0], Token::At);
    }
    
    #[test]
    fn test_token_stream_is_empty() {
        let tokens = tokenize("daily");
        let mut stream = TokenStream::new(tokens);
        
        assert!(!stream.is_empty());
        stream.advance();
        assert!(stream.is_empty());
    }
}
