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
//!
//! The look of a day (R2-PLAN § 2.4, [`current`]): at most one occasion
//! dresses the page (effect, outfit, decoration, greeting). Among the dressed
//! occasions whose window holds the day, the one whose day is nearest wins
//! (the day itself first), ties by config order. An occasion with none of
//! the four only counts down, so a family day never takes the Tết look
//! away. With no dressed occasion, the built-in rain look applies while the
//! weather reports rain from May to November (`[scene] rain`).

use jiff::civil::Date;
use qdash_config::Config;
use qdash_config::model::{Calendar, Decoration, Effect, MonthDay, Occasion, Outfit, Text};
use qplat_astro::{LunarDate, SolarDate};
use serde::Serialize;

use super::holidays::Name;
use super::weather::Sky;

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

/// The `data-occasion` id of the built-in rain look.
pub const RAIN: &str = "rain";

/// What dresses the page on one day.
#[derive(Debug, Clone)]
pub enum Current<'a> {
    /// A config occasion whose window holds the day.
    Occasion {
        config: &'a Occasion,
        /// Its day and window, as [`active`] places them.
        day: OccasionDay,
    },
    /// The built-in rain look: the nón lá and a light rain layer, no effect.
    Rain,
}

impl Current<'_> {
    /// The config id, or [`RAIN`].
    pub fn id(&self) -> &str {
        match self {
            Current::Occasion { day, .. } => &day.id,
            Current::Rain => RAIN,
        }
    }

    /// The effect, one shot unless [`Current::effect_lasts`].
    pub fn effect(&self) -> Option<Effect> {
        match self {
            Current::Occasion { config, .. } => config.effect,
            Current::Rain => None,
        }
    }

    /// Whether the effect goes on while the page is in use.
    pub fn effect_lasts(&self) -> bool {
        match self {
            Current::Occasion { config, .. } => config.effect_lasts,
            Current::Rain => false,
        }
    }

    /// The mascot's accessory.
    pub fn outfit(&self) -> Option<Outfit> {
        match self {
            Current::Occasion { config, .. } => config.outfit,
            Current::Rain => Some(Outfit::NonLa),
        }
    }

    /// The piece over the sky (the rain layer is not a config decoration).
    pub fn decoration(&self) -> Option<Decoration> {
        match self {
            Current::Occasion { config, .. } => config.decoration,
            Current::Rain => None,
        }
    }

    /// The mascot's line.
    pub fn greeting(&self) -> Option<&Text> {
        match self {
            Current::Occasion { config, .. } => config.greeting.as_ref().map(|g| g.get_ref()),
            Current::Rain => None,
        }
    }
}

/// Whether an occasion changes the page beyond its countdown.
fn dresses(o: &Occasion) -> bool {
    o.effect.is_some() || o.outfit.is_some() || o.decoration.is_some() || o.greeting.is_some()
}

/// Rain for the rain look: drizzle, rain, showers or thunder.
pub fn is_rain(sky: Sky) -> bool {
    matches!(sky, Sky::Drizzle | Sky::Rain | Sky::Showers | Sky::Thunder)
}

/// The look of `today` (see the module notes). `raining`: the weather value
/// is fresh and its code is rain ([`is_rain`]); the caller decides both.
pub fn current(
    config: &Config,
    today: Date,
    offset_min: i32,
    raining: bool,
) -> Option<Current<'_>> {
    let dated = active(config, today, offset_min)
        .into_iter()
        .filter_map(|day| {
            let (index, o) = config
                .occasions
                .iter()
                .enumerate()
                .find(|(_, o)| *o.id.get_ref() == day.id)?;
            dresses(o).then(|| {
                let distance = jdn(day.date).abs_diff(jdn(today));
                ((distance, index), Current::Occasion { config: o, day })
            })
        })
        .min_by_key(|(key, _)| *key)
        .map(|(_, current)| current);
    dated.or_else(|| {
        (raining && config.scene.rain && (5..=11).contains(&today.month())).then_some(Current::Rain)
    })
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
    let name = name(o.name.get_ref());
    days.into_iter()
        .map(|(date, from, to)| OccasionDay {
            id: o.id.get_ref().clone(),
            name: name.clone(),
            date,
            from: from.min(date),
            to: to.max(date),
            effect: o.effect,
            countdown: o.countdown,
        })
        .collect()
}

/// A config text as a name.
pub(super) fn name(t: &Text) -> Name {
    Name {
        vi: t.vi().to_owned(),
        en: t.en().map(str::to_owned),
    }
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
