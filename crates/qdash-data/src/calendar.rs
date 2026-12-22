//! Month grid of `/api/calendar/{yyyy-mm}` (contract B1a): every day of a
//! Gregorian month with its lunar date and solar term from `qplat-astro`,
//! and the holiday that covers it. Computed, cacheable (no `today` in it).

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
/// [`YEARS`] or for a month that does not exist.
pub fn month(year: i16, month: i8, offset_min: i32, holidays: Option<&Holidays>) -> Option<Month> {
    if !YEARS.contains(&year) {
        return None;
    }
    let grid = qplat_astro::month_grid(i32::from(year), u8::try_from(month).ok()?, offset_min)?;
    let days = grid
        .into_iter()
        .map(|g| {
            let date = Date::new(
                i16::try_from(g.solar.year()).ok()?,
                i8::try_from(g.solar.month()).ok()?,
                i8::try_from(g.solar.day()).ok()?,
            )
            .ok()?;
            Some(Day {
                date,
                lunar_day: g.lunar.day,
                lunar_month: g.lunar.month,
                leap: g.lunar.leap,
                term: g.term.map(|t| t.key()),
                holiday: holidays.and_then(|h| h.id_on(date)).map(str::to_owned),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Month {
        schema: 1,
        month: format!("{year:04}-{month:02}"),
        days,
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

    fn day(m: &Month, d: usize) -> &Day {
        &m.days[d - 1]
    }

    #[test]
    fn tet_dinh_mui_is_6_february_2027() {
        let m = month(2027, 2, 420, None).expect("2027-02");
        assert_eq!(m.month, "2027-02");
        assert_eq!(m.days.len(), 28);
        let tet = day(&m, 6);
        assert_eq!(tet.date, jiff::civil::date(2027, 2, 6));
        assert_eq!((tet.lunar_day, tet.lunar_month, tet.leap), (1, 1, false));
        // the day before is the last of tháng Chạp
        let eve = day(&m, 5);
        assert_eq!(eve.lunar_month, 12);
        assert!(eve.lunar_day >= 29);
        // Lập xuân 2027 starts on 4 February (UTC+7)
        assert_eq!(day(&m, 4).term, Some("lap-xuan"));
        assert_eq!(m.days.iter().filter(|d| d.term.is_some()).count(), 2);
    }

    #[test]
    fn every_month_of_the_range_has_its_days() {
        for (y, mo, n) in [(1900, 1, 31), (2024, 2, 29), (2100, 2, 28), (2100, 12, 31)] {
            let m = month(y, mo, 420, None).unwrap_or_else(|| panic!("{y}-{mo}"));
            assert_eq!(m.days.len(), n, "{y}-{mo}");
            assert!(m.days.iter().all(|d| (1..=30).contains(&d.lunar_day)));
        }
        assert_eq!(month(1899, 12, 420, None), None);
        assert_eq!(month(2101, 1, 420, None), None);
        assert_eq!(month(2027, 13, 420, None), None);
    }

    #[test]
    fn leap_months_are_marked() {
        // 2025 has a leap sixth lunar month (from 25/7/2025).
        let m = month(2025, 7, 420, None).expect("2025-07");
        let d = day(&m, 25);
        assert_eq!((d.lunar_day, d.lunar_month, d.leap), (1, 6, true));
    }

    #[test]
    fn holidays_mark_their_days() {
        use crate::sources::holidays::{Holiday, Kind};
        let ev = |id: &str, s: (i16, i8, i8), e: (i16, i8, i8), kind| Holiday {
            id: id.to_owned(),
            start: jiff::civil::date(s.0, s.1, s.2),
            end: jiff::civil::date(e.0, e.1, e.2),
            kind,
            name: id.to_owned(),
            en: None,
        };
        let h = Holidays {
            events: vec![
                ev("nghi-tet", (2027, 2, 4), (2027, 2, 10), Kind::DayOff),
                ev("tet", (2027, 2, 6), (2027, 2, 6), Kind::Lunar),
            ],
        };
        let m = month(2027, 2, 420, Some(&h)).expect("2027-02");
        assert_eq!(day(&m, 3).holiday, None);
        assert_eq!(day(&m, 4).holiday.as_deref(), Some("nghi-tet"));
        assert_eq!(day(&m, 6).holiday.as_deref(), Some("tet"));
        let json = serde_json::to_value(&m).expect("json");
        assert_eq!(json["days"][5]["date"], "2027-02-06");
        assert!(json["days"][0].get("holiday").is_none());
        assert!(json["days"][0].get("term").is_none());
    }
}
