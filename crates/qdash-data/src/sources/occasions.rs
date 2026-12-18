//! Occasions: the `[[occasions]]` of config on solar or lunar dates
//! (contract B1, decorations), computed with `qplat-astro`; no slot, no
//! fetch. Task R1-04 fills these functions; R2 draws the decorations.

use jiff::civil::Date;
use qdash_config::Config;
use qdash_config::model::Effect;
use serde::Serialize;

/// One occasion placed on the solar calendar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OccasionDay {
    /// The config id.
    pub id: String,
    /// The day itself (a lunar date converted at the configured offset).
    pub date: Date,
    /// First and last day of the decorations, inclusive.
    pub from: Date,
    pub to: Date,
    pub effect: Option<Effect>,
    /// Shown in the countdown.
    pub countdown: bool,
}

/// Every occasion of `config` that falls in Gregorian `year` (stub until
/// R1-04: empty).
pub fn in_year(_config: &Config, _year: i16, _offset_min: i32) -> Vec<OccasionDay> {
    Vec::new()
}

/// The occasions whose decoration window contains `today` (stub until R1-04:
/// empty).
pub fn active(_config: &Config, _today: Date, _offset_min: i32) -> Vec<OccasionDay> {
    Vec::new()
}
