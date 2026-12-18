//! Occasions: the `[[occasions]]` of config on solar or lunar dates
//! (contract B1, decorations), computed with `qplat-astro`; no slot, no
//! fetch. R2 draws the decorations.
//!
//! Rules (decided in R1-04):
//!
//! - A lunar date is in the ordinary month, never the leap one (config
//!   contract). A day the month does not have (`30` in a 29-day month) is the
//!   month's last day, so `lunar = "12-30"` is always the eve of Tết.
//! - A solar `02-29` exists only in leap years; in other years the occasion
//!   is not placed.
//! - The window runs from the last `from` on or before the day to the first
//!   `to` on or after it, in the occasion's own calendar, so it may cross the
//!   year end (`from = "12-23"` for lunar `01-01`). No `from` / `to`: the day
//!   itself.

use jiff::civil::Date;
use qdash_config::Config;
use qdash_config::model::{Calendar, Effect, MonthDay, Occasion};
use qplat_astro::{LunarDate, SolarDate};
use serde::Serialize;

use super::holidays::Name;

/// One occasion placed on the solar calendar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OccasionDay {
    /// The config id.
    pub id: String,
    /// The config name (`en: None` when the file gave only `vi`).
    pub name: Name,
    /// The day itself (a lunar date converted at the configured offset).
    pub date: Date,
    /// First and last day of the decorations, inclusive.
    pub from: Date,
    pub to: Date,
    pub effect: Option<Effect>,
    /// Shown in the countdown.
    pub countdown: bool,
}

/// Every occasion of `config` that falls in Gregorian `year`, by date (a
/// lunar day in month 11 or 12 can fall twice in one Gregorian year).
pub fn in_year(config: &Config, year: i16, offset_min: i32) -> Vec<OccasionDay> {
    let mut out: Vec<OccasionDay> = config
        .occasions
        .iter()
        .flat_map(|o| place(o, i32::from(year), offset_min))
        .collect();
    out.sort_by(|a, b| a.date.cmp(&b.date).then_with(|| a.id.cmp(&b.id)));
    out
}

/// The occasions whose decoration window contains `today`, by date.
pub fn active(config: &Config, today: Date, offset_min: i32) -> Vec<OccasionDay> {
    let y = i32::from(today.year());
    let mut out: Vec<OccasionDay> = config
        .occasions
        .iter()
        .flat_map(|o| {
            (y.saturating_sub(1)..=y.saturating_add(1))
                .flat_map(move |year| place(o, year, offset_min))
        })
        .filter(|d| d.from <= today && today <= d.to)
        .collect();
    out.sort_by(|a, b| a.date.cmp(&b.date).then_with(|| a.id.cmp(&b.id)));
    out.dedup_by(|a, b| a.id == b.id && a.date == b.date);
    out
}

/// The days of `o` in Gregorian `year`, with their windows.
fn place(o: &Occasion, year: i32, offset_min: i32) -> Vec<OccasionDay> {
    let (Some((calendar, day)), Some((from, to))) = (o.day(), o.window()) else {
        return Vec::new();
    };
    let days: Vec<(Date, Date, Date)> = match calendar {
        Calendar::Solar => solar_day(year, day)
            .map(|d| (d, solar_on_or_before(d, from), solar_on_or_after(d, to)))
            .into_iter()
            .collect(),
        // The lunar years whose months can fall in Gregorian `year`.
        Calendar::Lunar => [year.saturating_sub(1), year]
            .into_iter()
            .filter_map(|ly| {
                let d = lunar_day(ly, day, offset_min)?;
                if i32::from(d.year()) != year {
                    return None;
                }
                let before = (from.month, from.day) > (day.month, day.day);
                let after = (to.month, to.day) < (day.month, day.day);
                let f =
                    lunar_day(ly.saturating_sub(i32::from(before)), from, offset_min).unwrap_or(d);
                let t = lunar_day(ly.saturating_add(i32::from(after)), to, offset_min).unwrap_or(d);
                Some((d, f, t))
            })
            .collect(),
    };
    let name = o.name.get_ref();
    days.into_iter()
        .map(|(date, from, to)| OccasionDay {
            id: o.id.get_ref().clone(),
            name: Name {
                vi: name.vi().to_owned(),
                en: name.en().map(str::to_owned),
            },
            date,
            from: from.min(date),
            to: to.max(date),
            effect: o.effect,
            countdown: o.countdown,
        })
        .collect()
}

/// The solar `md` of `year`; `None` for 29/2 outside a leap year.
fn solar_day(year: i32, md: MonthDay) -> Option<Date> {
    from_solar(SolarDate::new(year, md.month, md.day)?)
}

/// A window end in a year that lacks it (29/2) moves to 28/2.
fn solar_clamped(year: i32, md: MonthDay) -> Option<Date> {
    solar_day(year, md).or_else(|| {
        solar_day(
            year,
            MonthDay {
                month: md.month,
                day: 28,
            },
        )
    })
}

fn solar_on_or_before(d: Date, md: MonthDay) -> Date {
    let y = i32::from(d.year());
    match solar_clamped(y, md) {
        Some(c) if c <= d => c,
        _ => solar_clamped(y.saturating_sub(1), md).unwrap_or(d),
    }
}

fn solar_on_or_after(d: Date, md: MonthDay) -> Date {
    let y = i32::from(d.year());
    match solar_clamped(y, md) {
        Some(c) if c >= d => c,
        _ => solar_clamped(y.saturating_add(1), md).unwrap_or(d),
    }
}

/// Lunar `md` of lunar year `ly` (ordinary month; day clamped to the
/// month's length) on the solar calendar.
fn lunar_day(ly: i32, md: MonthDay, offset_min: i32) -> Option<Date> {
    let len = qplat_astro::lunar::lunar_month_days(ly, md.month, false, offset_min)?;
    let solar = qplat_astro::solar_from_lunar(
        LunarDate {
            year: ly,
            month: md.month,
            day: md.day.min(len),
            leap: false,
        },
        offset_min,
    )?;
    from_solar(solar)
}

/// `qplat-astro` date to `jiff` date.
pub(crate) fn from_solar(s: SolarDate) -> Option<Date> {
    Date::new(
        i16::try_from(s.year()).ok()?,
        i8::try_from(s.month()).ok()?,
        i8::try_from(s.day()).ok()?,
    )
    .ok()
}

/// Julian day number of a `jiff` date (whole days between two dates).
pub(crate) fn jdn(d: Date) -> i32 {
    // A jiff date has month 1–12 and a valid day, so the casts are exact.
    SolarDate::new(i32::from(d.year()), d.month() as u8, d.day() as u8).map_or(0, SolarDate::jdn)
}
