//! Vietnamese lunar calendar at a given UTC offset (UTC+7 for Vietnam).
//!
//! Rules (see the crate README for the sources): a month starts on the local
//! day of a new moon; the month containing the local day of the December
//! solstice is month 11; when 13 months separate two months 11, the first of
//! them without a principal solar term is a leap month and repeats the number
//! of the month before it.

use crate::date::{SolarDate, local_day};
use crate::meeus::{Quarter, lunation_near, moon_phase_ut};
use crate::terms::{SolarTerm, has_principal_term, solar_term_on, winter_solstice_day};

/// Gregorian years for which the conversions are checked (1900–2100).
pub const SUPPORTED_YEARS: core::ops::RangeInclusive<i32> = 1900..=2100;

/// A date of the Vietnamese lunar calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LunarDate {
    /// Lunar year, numbered as the Gregorian year in which it mostly falls
    /// (the year that starts on 6/2/2027 is 2027, Đinh Mùi).
    pub year: i32,
    /// 1 (tháng Giêng) to 12 (tháng Chạp).
    pub month: u8,
    /// 1 to 30.
    pub day: u8,
    /// `true` for a leap month (tháng nhuận).
    pub leap: bool,
}

/// One day of a Gregorian month with its lunar date and the solar term that
/// starts on it, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridDay {
    pub solar: SolarDate,
    pub lunar: LunarDate,
    pub term: Option<SolarTerm>,
}

/// Local day (Julian day number) of the new moon of lunation `k`.
fn new_moon_day(k: i32, offset_min: i32) -> i32 {
    local_day(moon_phase_ut(k, Quarter::New), offset_min)
}

/// Lunation whose month contains the local day `jdn`.
fn lunation_containing(jdn: i32, offset_min: i32) -> i32 {
    let mut k = lunation_near(f64::from(jdn));
    while new_moon_day(k, offset_min) > jdn {
        k -= 1;
    }
    while new_moon_day(k + 1, offset_min) <= jdn {
        k += 1;
    }
    k
}

/// The months from month 11 of lunar year `year` (the one containing the
/// December solstice of Gregorian `year`) up to the next month 11.
struct Frame {
    year: i32,
    /// Lunation of month 11.
    k11: i32,
    /// Offset of the leap month from month 11, when there is one.
    leap: Option<i32>,
}

impl Frame {
    fn new(year: i32, offset_min: i32) -> Self {
        let k11 = lunation_containing(winter_solstice_day(year, offset_min), offset_min);
        let next = lunation_containing(winter_solstice_day(year + 1, offset_min), offset_min);
        let leap = (next - k11 == 13)
            .then(|| {
                (1..13).find(|&i| {
                    let start = new_moon_day(k11 + i, offset_min);
                    let end = new_moon_day(k11 + i + 1, offset_min);
                    !has_principal_term(start, end, offset_min)
                })
            })
            .flatten();
        Self { year, k11, leap }
    }

    /// Lunar year, month number and leap flag of the month at `offset`.
    fn month_at(&self, offset: i32) -> (i32, u8, bool) {
        let is_leap = self.leap == Some(offset);
        let eff = match self.leap {
            Some(l) if offset >= l => offset - 1,
            _ => offset,
        };
        let number = (eff + 10) % 12 + 1;
        let year = if eff < 2 { self.year } else { self.year + 1 };
        (year, number as u8, is_leap)
    }

    /// Offset from month 11 of a month number and leap flag, if it exists.
    fn offset_of(&self, month: u8, leap: bool) -> Option<i32> {
        let eff = if month >= 11 {
            i32::from(month) - 11
        } else {
            i32::from(month) + 1
        };
        match (self.leap, leap) {
            (Some(l), true) => (l - 1 == eff).then_some(l),
            (Some(l), false) if eff >= l => Some(eff + 1),
            (_, false) => Some(eff),
            (None, true) => None,
        }
    }
}

fn supported(date: SolarDate) -> bool {
    SUPPORTED_YEARS.contains(&date.year())
}

/// Lunar date of a Gregorian date, days counted at `offset_min` minutes east
/// of UTC. `None` outside [`SUPPORTED_YEARS`].
#[must_use]
pub fn lunar_from_solar(date: SolarDate, offset_min: i32) -> Option<LunarDate> {
    if !supported(date) {
        return None;
    }
    let jdn = date.jdn();
    let k = lunation_containing(jdn, offset_min);
    let mut frame = Frame::new(date.year(), offset_min);
    if k < frame.k11 {
        frame = Frame::new(date.year() - 1, offset_min);
    }
    let (year, month, leap) = frame.month_at(k - frame.k11);
    let day = jdn - new_moon_day(k, offset_min) + 1;
    Some(LunarDate {
        year,
        month,
        day: day as u8,
        leap,
    })
}

/// Start day and length of a lunar month, if it exists.
fn month_bounds(year: i32, month: u8, leap: bool, offset_min: i32) -> Option<(i32, u8)> {
    if !(1..=12).contains(&month) {
        return None;
    }
    let frame = Frame::new(if month >= 11 { year } else { year - 1 }, offset_min);
    let k = frame.k11 + frame.offset_of(month, leap)?;
    let start = new_moon_day(k, offset_min);
    let len = new_moon_day(k + 1, offset_min) - start;
    Some((start, len as u8))
}

/// Gregorian date of a lunar date; `None` when the day or the leap month does
/// not exist, or outside [`SUPPORTED_YEARS`].
#[must_use]
pub fn solar_from_lunar(lunar: LunarDate, offset_min: i32) -> Option<SolarDate> {
    let (start, len) = month_bounds(lunar.year, lunar.month, lunar.leap, offset_min)?;
    if lunar.day < 1 || lunar.day > len {
        return None;
    }
    let date = SolarDate::from_jdn(start + i32::from(lunar.day) - 1);
    supported(date).then_some(date)
}

/// Number of days (29 or 30) of a lunar month; `None` if it does not exist.
#[must_use]
pub fn lunar_month_days(year: i32, month: u8, leap: bool, offset_min: i32) -> Option<u8> {
    month_bounds(year, month, leap, offset_min).map(|(_, len)| len)
}

/// The leap month of lunar year `year` (1–12), if it has one.
#[must_use]
pub fn leap_month(year: i32, offset_min: i32) -> Option<u8> {
    // A leap month of year `year` sits in the frame that starts at month 11
    // of `year - 1` (months 1–10) or in the one that starts at month 11 of
    // `year` (a leap 11 or 12).
    [year - 1, year].into_iter().find_map(|y| {
        let frame = Frame::new(y, offset_min);
        let l = frame.leap?;
        let (ly, month, _) = frame.month_at(l);
        (ly == year).then_some(month)
    })
}

/// Gregorian date of Tết (1 Giêng) of the lunar year `year`.
#[must_use]
pub fn tet(year: i32, offset_min: i32) -> Option<SolarDate> {
    solar_from_lunar(
        LunarDate {
            year,
            month: 1,
            day: 1,
            leap: false,
        },
        offset_min,
    )
}

/// Every day of Gregorian `year`-`month` with its lunar date and solar term.
#[must_use]
pub fn month_grid(year: i32, month: u8, offset_min: i32) -> Option<Vec<GridDay>> {
    let first = SolarDate::new(year, month, 1)?;
    let days = crate::date::days_in_month(year, month);
    (0..i32::from(days))
        .map(|i| {
            let solar = first.add_days(i);
            Some(GridDay {
                solar,
                lunar: lunar_from_solar(solar, offset_min)?,
                term: solar_term_on(solar, offset_min),
            })
        })
        .collect()
}
