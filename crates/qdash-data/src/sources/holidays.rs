//! `holidays`: the public holiday calendar
//! `https://feeds.qhome.cloud/qhome-holidays.ics` (contract B1), feed only,
//! read with [`crate::ics`] (R1-PAYLOADS § 3); [`upcoming`] merges holidays
//! with the config occasions.
//!
//! Never stale by age (the file changes only when it is rebuilt): a good
//! read is dated by the time it was read, and the policy has no age limits.
//! An update with no event in the next [`HORIZON_DAYS`] days, or that is not
//! a calendar, is rejected and the held value stays; one log line after
//! [`QUIET`] without a good read ([`Watch`]).
//!
//! Event checks: `UID` `<YYYYMMDD>-<slug>@…` with slug `[a-z0-9-]+`, unique;
//! start in 2000–2100; end after start, at most [`MAX_SPAN_DAYS`] days;
//! summary non-empty and at most 200 characters. A failing event is left
//! out (one log line per read); an unknown category is kept as `other`
//! and logged once.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::time::Duration;

use jiff::Timestamp;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use super::occasions::{OccasionDay, jdn};
use super::{LogOnce, Setup};
use crate::clock::seconds_between;
use crate::http::{ErrorKind, FetchError, Request};
use crate::ics;
use crate::source::{FetchCx, Fetched, Policy, Source, Update};

/// The config id.
pub const ID: &str = "holidays";
/// `true`: R1-04 landed the adapter.
pub const BUILT: bool = true;

/// A read must hold an event within this many days of today.
pub const HORIZON_DAYS: i32 = 400;
/// Longest event accepted (the builder refuses longer ranges).
pub const MAX_SPAN_DAYS: i32 = 15;
/// Longest summary accepted, in characters.
pub const MAX_SUMMARY: usize = 200;
/// After this long without a good read, one log line.
pub const QUIET: Duration = Duration::from_secs(7 * 86_400);

/// Every event of the calendar file, by start date; stored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Holidays {
    pub events: Vec<Holiday>,
}

/// One event (all-day, possibly several days).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holiday {
    /// The UID slug (`tet-nguyen-dan-mung-1`): the month grid's holiday id
    /// and the key of its English name ([`english`]). A slug without one is
    /// shown in Vietnamese with `lang="vi"`.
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

impl Kind {
    fn of(category: &str) -> Option<Self> {
        match category.trim() {
            "Nghỉ lễ" => Some(Self::DayOff),
            "Kỷ niệm" => Some(Self::Observance),
            "Âm lịch" => Some(Self::Lunar),
            _ => None,
        }
    }

    /// Which of several events on one day the grid names first.
    fn rank(self) -> u8 {
        match self {
            Self::DayOff => 0,
            Self::Lunar => 1,
            Self::Observance => 2,
            Self::Other => 3,
        }
    }
}

impl Holiday {
    fn span(&self) -> i32 {
        jdn(self.end).saturating_sub(jdn(self.start))
    }
}

impl Holidays {
    /// The events that cover `date`, in file order.
    pub fn covering(&self, date: Date) -> impl Iterator<Item = &Holiday> {
        self.events
            .iter()
            .filter(move |e| e.start <= date && date <= e.end)
    }

    /// The month grid's holiday id for `date`: of the events covering it,
    /// the shortest (Tết Mùng 1 before the week of days off around it), then
    /// a day off before a lunar day before an observance.
    pub fn id_on(&self, date: Date) -> Option<&str> {
        self.covering(date)
            .min_by_key(|e| (e.span(), e.kind.rank()))
            .map(|e| e.id.as_str())
    }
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

/// English names of the 25 summaries the calendar builder takes from its
/// fixed tables, by UID slug. The hand-kept days off (`nghi-tet-nguyen-dan`,
/// `nghi-bu-…`, `nghi-le-quoc-khanh`) have none and show in Vietnamese.
const ENGLISH: &[(&str, &str)] = &[
    ("dem-giang-sinh", "Christmas Eve"),
    ("giao-thua", "Lunar New Year's Eve"),
    ("gio-to-hung-vuong", "Hùng Kings' Commemoration Day"),
    ("le-giang-sinh", "Christmas Day"),
    ("le-phat-dan", "Buddha's Birthday"),
    ("le-tinh-nhan", "Valentine's Day"),
    ("le-vu-lan", "Vu Lan Festival"),
    ("mung-2-tet", "Second day of Tết"),
    ("mung-3-tet", "Third day of Tết"),
    ("ngay-giai-phong-mien-nam", "Reunification Day"),
    ("ngay-nha-giao-viet-nam", "Vietnamese Teachers' Day"),
    ("ngay-phu-nu-viet-nam", "Vietnamese Women's Day"),
    (
        "ngay-thanh-lap-dang-cong-san-viet-nam",
        "Founding Day of the Communist Party of Vietnam",
    ),
    (
        "ngay-thanh-lap-quan-doi-nhan-dan-viet-nam",
        "Founding Day of the Vietnam People's Army",
    ),
    ("ngay-van-hoa-viet-nam", "Vietnamese Culture Day"),
    ("ong-cong-ong-tao", "Kitchen Gods' Day"),
    ("quoc-khanh", "National Day"),
    ("quoc-te-lao-dong", "International Labour Day"),
    ("quoc-te-phu-nu", "International Women's Day"),
    ("quoc-te-thieu-nhi", "International Children's Day"),
    ("ram-thang-gieng", "First Full Moon Festival"),
    ("tet-doan-ngo", "Đoan Ngọ Festival"),
    ("tet-duong-lich", "New Year's Day"),
    ("tet-nguyen-dan-mung-1", "Tết (Lunar New Year)"),
    ("tet-trung-thu", "Mid-Autumn Festival"),
];

/// The English name of a holiday slug, when it has one.
pub fn english(id: &str) -> Option<&'static str> {
    ENGLISH.iter().find(|(k, _)| *k == id).map(|(_, v)| *v)
}

/// The next `limit` days from `today`: holidays starting today or later and
/// the occasions given (those with `countdown`, dated today or later), by
/// date. On a date that has an occasion, the occasion stands for the day and
/// the holidays of that date are left out (the owner's name wins, and one
/// day never takes two lines). Several holidays on one date: day off first.
pub fn upcoming(
    holidays: Option<&Holidays>,
    occasions: &[OccasionDay],
    today: Date,
    limit: usize,
) -> Vec<Upcoming> {
    let t = jdn(today);
    let mut out: Vec<(Upcoming, u8)> = Vec::new();
    for o in occasions.iter().filter(|o| o.countdown && o.date >= today) {
        if out.iter().any(|(u, _)| u.id == o.id && u.date == o.date) {
            continue;
        }
        out.push((
            Upcoming {
                id: o.id.clone(),
                date: o.date,
                days_left: jdn(o.date).saturating_sub(t),
                name: o.name.clone(),
                from: From::Occasion,
            },
            0,
        ));
    }
    let taken: BTreeSet<Date> = out.iter().map(|(u, _)| u.date).collect();
    for e in holidays.map_or(&[][..], |h| &h.events[..]) {
        if e.start < today || taken.contains(&e.start) {
            continue;
        }
        out.push((
            Upcoming {
                id: e.id.clone(),
                date: e.start,
                days_left: jdn(e.start).saturating_sub(t),
                name: Name {
                    vi: e.name.clone(),
                    en: english(&e.id).map(str::to_owned),
                },
                from: From::Holiday,
            },
            e.kind.rank().saturating_add(1),
        ));
    }
    // Stable: file order breaks the remaining ties.
    out.sort_by_key(|(u, rank)| (u.date, *rank));
    out.into_iter().take(limit).map(|(u, _)| u).collect()
}

/// What one read of the calendar gave.
#[derive(Debug, Clone, PartialEq)]
pub struct Decoded {
    pub holidays: Holidays,
    /// Events left out by the reader or by the checks.
    pub dropped: usize,
    /// Categories that are none of the three known ones, sorted.
    pub unknown_categories: Vec<String>,
}

/// Reads and checks a calendar body at local date `today`.
pub fn decode(body: &[u8], today: Date) -> Result<Decoded, FetchError> {
    let cal = ics::parse(body)?;
    let mut dropped = cal.skipped;
    let mut unknown = BTreeSet::new();
    let mut ids = BTreeSet::new();
    let mut events = Vec::with_capacity(cal.events.len());
    for e in cal.events {
        let Some(h) = check(&e, &mut unknown) else {
            dropped = dropped.saturating_add(1);
            continue;
        };
        if !ids.insert(e.uid) {
            dropped = dropped.saturating_add(1);
            continue;
        }
        events.push(h);
    }
    events.sort_by_key(|e| (e.start, e.end));
    let t = jdn(today);
    let soon = events
        .iter()
        .any(|e| jdn(e.end) >= t && jdn(e.start) <= t.saturating_add(HORIZON_DAYS));
    if !soon {
        return Err(FetchError::new(
            ErrorKind::Invalid,
            format!(
                "no event in the next {HORIZON_DAYS} days ({} read)",
                events.len()
            ),
        ));
    }
    Ok(Decoded {
        holidays: Holidays { events },
        dropped,
        unknown_categories: unknown.into_iter().collect(),
    })
}

/// One event as a [`Holiday`], or `None` when a check fails.
fn check(e: &ics::Event, unknown: &mut BTreeSet<String>) -> Option<Holiday> {
    let id = slug(&e.uid)?;
    if !(2000..=2100).contains(&e.start.year()) {
        return None;
    }
    let span = jdn(e.end).saturating_sub(jdn(e.start));
    if !(1..=MAX_SPAN_DAYS).contains(&span) {
        return None;
    }
    let name = e.summary.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() || name.chars().count() > MAX_SUMMARY {
        return None;
    }
    let kind = e.categories.iter().find_map(|c| Kind::of(c));
    if kind.is_none() {
        // Cut and capped like the log that reads them (R1-21 m1).
        for c in &e.categories {
            if unknown.len() < LogOnce::MAX {
                unknown.insert(LogOnce::cut(c));
            }
        }
    }
    Some(Holiday {
        id: id.to_owned(),
        start: e.start,
        end: e.end.yesterday().ok()?,
        kind: kind.unwrap_or(Kind::Other),
        name,
    })
}

/// The slug of `<YYYYMMDD>-<slug>@<host>`.
fn slug(uid: &str) -> Option<&str> {
    let (local, host) = uid.split_once('@')?;
    if host.is_empty() {
        return None;
    }
    let (date, slug) = local.split_once('-')?;
    let ok = date.len() == 8
        && date.bytes().all(|b| b.is_ascii_digit())
        && !slug.is_empty()
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    ok.then_some(slug)
}

/// Counts the time since the last good read and says when to write the one
/// log line of [`QUIET`]. The count starts at the first attempt.
#[derive(Debug, Default)]
pub struct Watch {
    since: Option<Timestamp>,
    warned: bool,
}

impl Watch {
    /// Records an attempt at `now`; `true` when this one must log.
    pub fn attempt(&mut self, ok: bool, now: Timestamp) -> bool {
        if ok {
            self.since = Some(now);
            self.warned = false;
            return false;
        }
        let since = *self.since.get_or_insert(now);
        let quiet = seconds_between(since, now) >= QUIET.as_secs() as i64;
        if quiet && !self.warned {
            self.warned = true;
            return true;
        }
        false
    }
}

/// The feed adapter.
pub struct Adapter {
    url: String,
    policy: Policy,
    watch: Mutex<Watch>,
    /// Unknown categories already logged.
    logged: Mutex<LogOnce>,
}

impl Adapter {
    async fn read(&self, cx: &FetchCx) -> Result<Update<Holidays>, FetchError> {
        let now = cx.now();
        let req = Request::get(&self.url).if_none_match(cx.etag.as_deref());
        let resp = cx.http.send(req).await?;
        match resp.status {
            200 => {}
            304 => return Ok(Update::NotModified),
            s => return Err(FetchError::new(ErrorKind::Http, format!("status {s}"))),
        }
        let d = decode(&resp.body, cx.zone.date(now))?;
        if d.dropped > 0 {
            log::warn!("source {ID}: {} events left out", d.dropped);
        }
        let mut logged = self.logged.lock().unwrap_or_else(|p| p.into_inner());
        for c in d.unknown_categories {
            if let Some(c) = logged.first(&c) {
                log::warn!("source {ID}: unknown category {c:?}, shown as `other`");
            }
        }
        // The file has no time of its own (`DTSTAMP` is fixed): the read is
        // dated when it was made.
        Ok(Update::New(Fetched::new(d.holidays, now).etag(resp.etag)))
    }
}

impl Source for Adapter {
    type Value = Holidays;

    fn id(&self) -> &'static str {
        ID
    }

    fn policy(&self) -> Policy {
        self.policy.clone()
    }

    async fn fetch(&self, cx: &FetchCx) -> Result<Update<Holidays>, FetchError> {
        let result = self.read(cx).await;
        let now = cx.now();
        let quiet = self
            .watch
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .attempt(result.is_ok(), now);
        if quiet {
            log::warn!(
                "source {ID}: no good read for {} days; the held calendar stays in use",
                QUIET.as_secs() / 86_400
            );
        }
        result
    }

    fn is_empty(&self, value: &Holidays) -> bool {
        is_empty(value)
    }
}

/// The adapter for `setup`.
pub fn adapter(setup: &Setup<'_>) -> impl Source<Value = Holidays> + use<> {
    Adapter {
        url: setup.url.clone(),
        policy: setup.policy.clone(),
        watch: Mutex::new(Watch::default()),
        logged: Mutex::new(LogOnce::new()),
    }
}

/// A calendar without events (only ever held from an old copy).
pub fn is_empty(v: &Holidays) -> bool {
    v.events.is_empty()
}
