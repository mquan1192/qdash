//! Month grid of `/api/calendar/{yyyy-mm}` (contract B1a): every day of a
//! Gregorian month with its lunar date and solar term from `qplat-astro`,
//! and the holiday that covers it. Computed, cacheable (no `today` in it).
//! Task R1-10 fills the days.

use jiff::civil::Date;
use serde::Serialize;

use crate::sources::holidays::Holidays;

/// Gregorian years the endpoint answers; others are 404.
pub const YEARS: std::ops::RangeInclusive<i16> = 1900..=2100;

/// The answer of `/api/calendar/{yyyy-mm}`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Month {
    pub schema: u32,
    /// `2027-02`.
    pub month: String,
    pub days: Vec<Day>,
}

/// One day of the month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Day {
    pub date: Date,
    pub lunar_day: u8,
    pub lunar_month: u8,
    pub leap: bool,
    /// Key of the solar term that starts on this day (`lap-xuan`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub term: Option<&'static str>,
    /// Holiday slug, when one covers this day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holiday: Option<String>,
}

/// Parses `yyyy-mm` within [`YEARS`].
pub fn parse_month(s: &str) -> Option<(i16, i8)> {
    let (y, m) = s.split_once('-')?;
    if y.len() != 4 || m.len() != 2 || !(y.bytes().chain(m.bytes())).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (y, m): (i16, i8) = (y.parse().ok()?, m.parse().ok()?);
    (YEARS.contains(&y) && (1..=12).contains(&m)).then_some((y, m))
}

/// The grid of `year`-`month` at the configured offset; `None` outside
/// [`YEARS`]. Stub until R1-10: no days yet.
pub fn month(
    year: i16,
    month: i8,
    _offset_min: i32,
    _holidays: Option<&Holidays>,
) -> Option<Month> {
    if !YEARS.contains(&year) {
        return None;
    }
    qplat_astro::SolarDate::new(i32::from(year), u8::try_from(month).ok()?, 1)?;
    Some(Month {
        schema: 1,
        month: format!("{year:04}-{month:02}"),
        days: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn months_parse_within_the_range() {
        assert_eq!(parse_month("2027-02"), Some((2027, 2)));
        for bad in [
            "1899-12", "2101-01", "2027-13", "2027-00", "2027-2", "27-02", "2027_02", "+027-02",
        ] {
            assert_eq!(parse_month(bad), None, "{bad}");
        }
    }
}
