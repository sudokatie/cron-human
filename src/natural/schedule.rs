#[derive(Debug, Clone, Default)]
pub struct Schedule {
    pub frequency: Option<Frequency>,
    pub time: Option<Time>,
    pub times: Vec<Time>,
    pub time_range: Option<TimeRange>,
    pub days: Option<Days>,
    pub day_of_month: Option<DayOfMonth>,
}

#[derive(Debug, Clone)]
pub enum Frequency {
    EveryMinute,
    EveryNMinutes(u8),
    EveryHour,
    EveryNHours(u8),
    EveryDay,
    EveryNDays(u8),
    EveryWeek,
    EveryMonth,
    EveryYear,
    Twice(Period),
}

#[derive(Debug, Clone, Copy)]
pub enum Period {
    Day,
    Week,
    Month,
    Year,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Time {
    pub hour: u8,
    pub minute: u8,
}

#[derive(Debug, Clone)]
pub struct TimeRange {
    pub start: Time,
    pub end: Time,
}

#[derive(Debug, Clone)]
pub enum Days {
    Weekdays,
    Weekends,
    Specific(Vec<Weekday>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weekday {
    Sunday = 0,
    Monday = 1,
    Tuesday = 2,
    Wednesday = 3,
    Thursday = 4,
    Friday = 5,
    Saturday = 6,
}

impl Weekday {
    pub fn as_u8(self) -> u8 {
        self as u8
    }
}

#[derive(Debug, Clone)]
pub enum DayOfMonth {
    Specific(Vec<u8>),
    First,
    Last,
}

impl Schedule {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_frequency(mut self, freq: Frequency) -> Self {
        self.frequency = Some(freq);
        self
    }

    pub fn with_time(mut self, time: Time) -> Self {
        self.time = Some(time);
        self
    }

    pub fn with_days(mut self, days: Days) -> Self {
        self.days = Some(days);
        self
    }

    pub fn with_day_of_month(mut self, dom: DayOfMonth) -> Self {
        self.day_of_month = Some(dom);
        self
    }
}

impl Time {
    pub fn new(hour: u8, minute: u8) -> Self {
        Self { hour, minute }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_schedule() {
        let schedule = Schedule::default();
        assert!(schedule.frequency.is_none());
        assert!(schedule.time.is_none());
        assert!(schedule.days.is_none());
    }

    #[test]
    fn test_builder_pattern() {
        let schedule = Schedule::new()
            .with_frequency(Frequency::EveryDay)
            .with_time(Time::new(9, 0))
            .with_days(Days::Weekdays)
            .with_day_of_month(DayOfMonth::Specific(vec![15]));

        assert!(schedule.frequency.is_some());
        assert!(schedule.time.is_some());
        assert!(schedule.days.is_some());
        assert!(schedule.day_of_month.is_some());
    }
    
    #[test]
    fn test_time_new() {
        let time = Time::new(14, 30);
        assert_eq!(time.hour, 14);
        assert_eq!(time.minute, 30);
    }

    #[test]
    fn test_weekday_as_u8() {
        assert_eq!(Weekday::Sunday.as_u8(), 0);
        assert_eq!(Weekday::Monday.as_u8(), 1);
        assert_eq!(Weekday::Saturday.as_u8(), 6);
    }
}
