//! Month grid of `/api/calendar/{yyyy-mm}` (contract B1a): every day of a
//! Gregorian month with its lunar date and solar term from `qplat-astro`,
//! and the holiday that covers it; and the traditional reading of any day
//! ([`reading`]). Computed, cacheable (no `today` in it).

use jiff::civil::Date;
use qplat_astro::terms::{solar_term_of, solar_term_on};
use qplat_astro::{SolarDate, day_stem_branch};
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
    /// The facts of the day's card in the language asked for (`?lang=`),
    /// cut at "|" (qdash `views::calendar::day_facts`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// The traditional reading of a day: its god and its Trực, as keys of the
/// almanac's vocabularies ([`crate::sources::almanac`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reading {
    pub god: &'static str,
    /// Hoàng đạo; else hắc đạo.
    pub good: bool,
    pub truc: &'static str,
}

/// The twelve day gods in the order of their cycle; hoàng đạo or not.
const GODS: [(&str, bool); 12] = [
    ("thanh-long", true),
    ("minh-duong", true),
    ("thien-hinh", false),
    ("chu-tuoc", false),
    ("kim-quy", true),
    ("bao-quang", true),
    ("bach-ho", false),
    ("ngoc-duong", true),
    ("thien-lao", false),
    ("huyen-vu", false),
    ("tu-menh", true),
    ("cau-tran", false),
];
/// The twelve Trực in order; Kiến falls on the month's own branch.
const TRUC: [&str; 12] = [
    "kien", "tru", "man", "binh", "dinh", "chap", "pha", "nguy", "thanh", "thu", "khai", "be",
];

/// The reading of `date`, by the branch of the day and of the solar-term
/// month, as QMystic counts them. The gods start (Thanh Long) at Thân in a
/// Tý or a Ngọ month and two branches later for each next pair. `None` on
/// the day a new month begins (twelve a year): the almanacs differ there on
/// whether it still belongs to the old month.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "a term is under 24 and a branch under 12: every sum and difference stays between 0 and 60"
)]
pub fn reading(date: SolarDate, offset_min: i32) -> Option<Reading> {
    // Lập xuân (index 2) opens the Dần month (branch 2): the even terms
    // open a month.
    if solar_term_on(date, offset_min).is_some_and(|t| t.index() % 2 == 0) {
        return None;
    }
    let month = solar_term_of(date, offset_min).index() / 2 + 1;
    let day = day_stem_branch(date).branch as usize;
    let start = 8 + 2 * (month % 6);
    let (god, good) = *GODS.get((day + 48 - start) % 12)?;
    let truc = *TRUC.get((day + 24 - month) % 12)?;
    Some(Reading { god, good, truc })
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
                text: None,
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
    fn readings_match_qmystic() {
        // QMystic's own answers (fixtures of 16 and 17/12/2026 with their
        // next day; the page of 30/12/2026 with its next day).
        let on = |m, d| reading(SolarDate::new(2026, m, d).expect("date"), 420).expect("a reading");
        for (m, d, god, good, truc) in [
            (12, 16, "kim-quy", true, Some("kien")),
            (12, 17, "bao-quang", true, Some("tru")),
            (12, 18, "bach-ho", false, None),
            (12, 30, "bach-ho", false, Some("man")),
            (12, 31, "ngoc-duong", true, None),
        ] {
            let r = on(m, d);
            assert_eq!((r.god, r.good), (god, good), "{d}/{m}");
            assert!(truc.is_none_or(|t| t == r.truc), "{d}/{m}: {}", r.truc);
        }
    }

    #[test]
    fn readings_skip_the_first_day_of_a_solar_month_only() {
        use qplat_astro::terms::{SolarTerm, solar_term_date};
        let mut date = SolarDate::new(2027, 1, 1).expect("date");
        let mut skipped = Vec::new();
        while date.year() == 2027 {
            match reading(date, 420) {
                None => skipped.push(date),
                // Kiến is the day of the month's own branch, whatever the month.
                Some(r) => assert_eq!(r.good, GODS.contains(&(r.god, true))),
            }
            date = SolarDate::from_jdn(date.jdn() + 1);
        }
        assert_eq!(skipped.len(), 12);
        assert!(skipped.contains(&solar_term_date(2027, SolarTerm::LapXuan, 420)));
        // The Dần month (from Lập xuân): Thanh Long at Tý, Kiến at Dần.
        let (mut long, mut kien) = (None, None);
        for d in 5..28 {
            let day = SolarDate::new(2027, 2, d).expect("date");
            let r = reading(day, 420).expect("a reading");
            let branch = day_stem_branch(day).branch;
            if r.god == "thanh-long" {
                long = Some(branch);
            }
            if r.truc == "kien" {
                kien = Some(branch);
            }
        }
        use qplat_astro::canchi::Branch;
        assert_eq!((long, kien), (Some(Branch::Ty), Some(Branch::Dan)));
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
