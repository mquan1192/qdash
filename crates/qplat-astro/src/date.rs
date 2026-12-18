//! Gregorian dates as Julian day numbers, and instants as local wall time.

/// Julian date of the Unix epoch, 1970-01-01T00:00:00Z.
pub(crate) const UNIX_EPOCH_JD: f64 = 2_440_587.5;

/// A Gregorian calendar date (proleptic for dates before 1582).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SolarDate {
    year: i32,
    month: u8,
    day: u8,
}

/// Day of the week; `Sunday` first, as Vietnamese calendars print it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weekday {
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

impl SolarDate {
    /// A valid date, or `None` (month 1–12, day within the month).
    #[must_use]
    pub const fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        if month < 1 || month > 12 || day < 1 || day > days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    #[must_use]
    pub const fn year(self) -> i32 {
        self.year
    }

    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Julian day number: the integer day count whose noon is the Julian date
    /// of the same value (2000-01-01 = 2 451 545).
    #[must_use]
    pub const fn jdn(self) -> i32 {
        // Count from 1 March so that the leap day ends the counting year.
        let a = (14 - self.month as i32) / 12;
        let y = self.year + 4800 - a;
        let m = self.month as i32 + 12 * a - 3;
        self.day as i32 + (153 * m + 2) / 5 + 365 * y + y.div_euclid(4) - y.div_euclid(100)
            + y.div_euclid(400)
            - 32_045
    }

    /// The date with this Julian day number.
    #[must_use]
    pub const fn from_jdn(jdn: i32) -> Self {
        // Inverse of `jdn`: split into 400-year cycles, centuries, 4-year
        // cycles and years, all counted from 1 March.
        let a = jdn + 32_044;
        let b = (4 * a + 3).div_euclid(146_097);
        let c = a - 146_097 * b / 4;
        let d = (4 * c + 3) / 1461;
        let e = c - 1461 * d / 4;
        let m = (5 * e + 2) / 153;
        let day = e - (153 * m + 2) / 5 + 1;
        let month = m + 3 - 12 * (m / 10);
        let year = 100 * b + d - 4800 + m / 10;
        Self {
            year,
            month: month as u8,
            day: day as u8,
        }
    }

    /// The date `n` days later (earlier when negative).
    #[must_use]
    pub const fn add_days(self, n: i32) -> Self {
        Self::from_jdn(self.jdn() + n)
    }

    #[must_use]
    pub const fn weekday(self) -> Weekday {
        match (self.jdn() + 1).rem_euclid(7) {
            0 => Weekday::Sunday,
            1 => Weekday::Monday,
            2 => Weekday::Tuesday,
            3 => Weekday::Wednesday,
            4 => Weekday::Thursday,
            5 => Weekday::Friday,
            _ => Weekday::Saturday,
        }
    }
}

/// `true` for Gregorian leap years.
#[must_use]
pub const fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Number of days in a Gregorian month (0 for an invalid month).
#[must_use]
pub const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// Local wall time of an instant at a fixed UTC offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalTime {
    pub date: SolarDate,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl LocalTime {
    /// `unix` seconds since 1970-01-01T00:00:00Z, shown at `offset_min`
    /// minutes east of UTC.
    #[must_use]
    pub const fn from_unix(unix: i64, offset_min: i32) -> Self {
        let local = unix + offset_min as i64 * 60;
        let days = local.div_euclid(86_400);
        let secs = local.rem_euclid(86_400);
        // 1970-01-01 has Julian day number 2 440 588.
        let date = SolarDate::from_jdn((days + 2_440_588) as i32);
        Self {
            date,
            hour: (secs / 3600) as u8,
            minute: (secs / 60 % 60) as u8,
            second: (secs % 60) as u8,
        }
    }
}

/// Julian date (UT) of a Unix instant.
pub(crate) fn unix_to_jd(unix: i64) -> f64 {
    unix as f64 / 86_400.0 + UNIX_EPOCH_JD
}

/// Unix seconds of a Julian date (UT), rounded to the nearest second.
pub(crate) fn jd_to_unix(jd: f64) -> i64 {
    ((jd - UNIX_EPOCH_JD) * 86_400.0).round() as i64
}

/// Local civil day (as a Julian day number) that contains the UT instant `jd`.
pub(crate) fn local_day(jd_ut: f64, offset_min: i32) -> i32 {
    (jd_ut + 0.5 + f64::from(offset_min) / 1440.0).floor() as i32
}

/// Julian date (UT) of local midnight that starts the day `jdn`.
pub(crate) fn local_midnight(jdn: i32, offset_min: i32) -> f64 {
    f64::from(jdn) - 0.5 - f64::from(offset_min) / 1440.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jdn_round_trip() {
        assert_eq!(SolarDate::new(2000, 1, 1).unwrap().jdn(), 2_451_545);
        assert_eq!(SolarDate::new(1970, 1, 1).unwrap().jdn(), 2_440_588);
        let start = SolarDate::new(1899, 1, 1).unwrap().jdn();
        let end = SolarDate::new(2101, 12, 31).unwrap().jdn();
        for j in start..=end {
            let d = SolarDate::from_jdn(j);
            assert_eq!(d.jdn(), j);
            assert_eq!(SolarDate::new(d.year(), d.month(), d.day()), Some(d));
        }
    }

    #[test]
    fn invalid_dates() {
        assert!(SolarDate::new(2026, 2, 29).is_none());
        assert!(SolarDate::new(2024, 2, 29).is_some());
        assert!(SolarDate::new(1900, 2, 29).is_none());
        assert!(SolarDate::new(2000, 2, 29).is_some());
        assert!(SolarDate::new(2026, 13, 1).is_none());
        assert!(SolarDate::new(2026, 4, 31).is_none());
    }

    #[test]
    fn weekday_and_local_time() {
        // 6/2/2027 is a Saturday, 17/2/2026 a Tuesday.
        assert_eq!(
            SolarDate::new(2027, 2, 6).unwrap().weekday(),
            Weekday::Saturday
        );
        assert_eq!(
            SolarDate::new(2026, 2, 17).unwrap().weekday(),
            Weekday::Tuesday
        );
        // 2026-12-17T17:30:00Z is 00:30 on 18/12 at UTC+7.
        let t = LocalTime::from_unix(1_797_528_600, 420);
        assert_eq!(t.date, SolarDate::new(2026, 12, 18).unwrap());
        assert_eq!((t.hour, t.minute, t.second), (0, 30, 0));
    }
}
