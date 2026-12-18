//! `holidays`: the public holiday calendar
//! `https://feeds.qhome.cloud/qhome-holidays.ics` (contract B1), feed only.
//! Task R1-04 builds the adapter on [`crate::ics`] (R1-PAYLOADS § 3) and
//! [`upcoming`], which merges holidays with the config occasions.
//!
//! Never stale by age (the file changes only when it is rebuilt); an update
//! with no event in the next 400 days, or that is not a calendar, is
//! rejected and the held value stays; one log line after 7 days without a
//! good read.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use super::occasions::OccasionDay;
use super::{NotBuilt, Setup};
use crate::source::Source;

/// The config id.
pub const ID: &str = "holidays";
/// `true` once R1-04 lands the adapter.
pub const BUILT: bool = false;

/// Every event of the calendar file, by start date; stored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Holidays {
    pub events: Vec<Holiday>,
}

/// One event (all-day, possibly several days).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holiday {
    /// The UID slug (`tet-nguyen-dan`): the Fluent key of its English name
    /// and the month grid's holiday id. A slug without a key is shown in
    /// Vietnamese with `lang="vi"`.
    pub id: String,
    pub start: Date,
    /// Last day, inclusive (`DTEND` − 1).
    pub end: Date,
    pub kind: Kind,
    /// `SUMMARY`, Vietnamese.
    pub name: String,
}

/// `CATEGORIES`: `Nghỉ lễ`, `Kỷ niệm`, `Âm lịch`; anything else is `other`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    DayOff,
    Observance,
    Lunar,
    Other,
}

/// The `holidays` envelope value of `/api/today`: the next days to count
/// down to, holidays and config occasions merged, soonest first.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Countdown {
    pub upcoming: Vec<Upcoming>,
}

/// One day in the countdown.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Upcoming {
    /// Holiday slug or occasion id.
    pub id: String,
    pub date: Date,
    /// Whole local days from today (0 = today).
    pub days_left: i32,
    pub name: Name,
    pub from: From,
}

/// A name in both languages; `en: None` shows `vi` with `lang="vi"`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Name {
    pub vi: String,
    pub en: Option<String>,
}

/// Where a countdown day comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum From {
    Holiday,
    Occasion,
}

/// The next `limit` days from `today` (stub until R1-04: empty).
pub fn upcoming(
    _holidays: Option<&Holidays>,
    _occasions: &[OccasionDay],
    _today: Date,
    _limit: usize,
) -> Vec<Upcoming> {
    Vec::new()
}

/// The adapter for `setup` (stub until R1-04).
pub fn adapter(setup: &Setup<'_>) -> impl Source<Value = Holidays> + use<> {
    NotBuilt::new(ID, setup.policy.clone(), is_empty)
}

/// A calendar without events (only ever held from an old copy).
pub fn is_empty(v: &Holidays) -> bool {
    v.events.is_empty()
}
