//! `trait Source`, [`Policy`], [`Fetched`] and the state model of
//! ARCHITECTURE-D0 § 4.2.
//!
//! A source only fetches and validates. The hub owns its slot, its schedule,
//! its disk copy and its state; the state is derived at read time from the
//! value's own `as_of`, so a dead job still ages correctly.
//!
//! Per-source value types and their checks (weather, markets, news, almanac,
//! holidays, Đu đỉnh) are not here: each implements [`Source`].

use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::clock::{SharedClock, Zone, add};
use crate::http::{ErrorKind, FetchError, Http};

/// Retry steps after failed attempts: 1, 2, 5, then 10 minutes (§ 4.2).
pub const RETRY_STEPS: [Duration; 4] = [
    Duration::from_secs(60),
    Duration::from_secs(120),
    Duration::from_secs(300),
    Duration::from_secs(600),
];

/// A payload time further ahead than this is a failed update (RQ-03).
pub const MAX_FUTURE: Duration = Duration::from_secs(5 * 60);

/// How often a source is fetched and how its value ages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy {
    /// Time between successful attempts.
    pub refresh: Duration,
    /// Older than this (from `as_of`) is `stale`; `None`: never by age.
    pub stale_after: Option<Duration>,
    /// Older than this is `expired` and the value is withheld; `None`: never by age.
    pub expire_after: Option<Duration>,
    /// Waits after the 1st, 2nd, … failure in a row; the last one repeats.
    /// Never longer than `refresh`.
    pub retry: Vec<Duration>,
    /// Also run this long after each local midnight (almanac: 5 s).
    pub daily_at: Option<Duration>,
    /// Hard limit for one whole `fetch` call (all its requests).
    pub fetch_limit: Duration,
    /// A slower refresh outside some hours of the day (markets).
    pub off_hours: Option<OffHours>,
}

/// Outside `from..to` (local hours) a source is refreshed every `refresh`,
/// and in any case when `from` comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OffHours {
    pub from: u8,
    pub to: u8,
    pub refresh: Duration,
}

impl OffHours {
    /// The wait at `now`, or `None` inside the busy hours.
    fn delay(&self, now: Timestamp, zone: Zone) -> Option<Duration> {
        const DAY: i64 = 86_400;
        let local = now
            .as_second()
            .saturating_add(i64::from(zone.offset_seconds()))
            .rem_euclid(DAY);
        let (from, to) = (
            i64::from(self.from).saturating_mul(3600),
            i64::from(self.to).saturating_mul(3600),
        );
        if (from..to).contains(&local) {
            return None;
        }
        let until = from.saturating_sub(local).rem_euclid(DAY).max(1);
        Some(self.refresh.min(Duration::from_secs(until as u64)))
    }
}

impl Policy {
    /// `refresh` with the default retry steps, no ageing, 30 s fetch limit.
    pub fn new(refresh: Duration) -> Self {
        Self {
            refresh,
            stale_after: None,
            expire_after: None,
            retry: RETRY_STEPS.to_vec(),
            daily_at: None,
            fetch_limit: Duration::from_secs(30),
            off_hours: None,
        }
    }

    pub fn fetch_limit(mut self, d: Duration) -> Self {
        self.fetch_limit = d;
        self
    }

    pub fn off_hours(mut self, off: OffHours) -> Self {
        self.off_hours = Some(off);
        self
    }

    pub fn stale_after(mut self, d: Duration) -> Self {
        self.stale_after = Some(d);
        self
    }

    pub fn expire_after(mut self, d: Duration) -> Self {
        self.expire_after = Some(d);
        self
    }

    pub fn daily_at(mut self, d: Duration) -> Self {
        self.daily_at = Some(d);
        self
    }

    /// Built-in numbers of ARCHITECTURE-D0 § 4.2 for each config source id.
    ///
    /// `almanac` has no age limits: its adapter sets `expires_at` to the next
    /// local midnight, so yesterday's almanac is never shown as today's.
    /// `markets` holds three rows with their own rules (USD and gold 6 h /
    /// 72 h, petrol 8 days / 30 days); the slot uses the loosest pair and the
    /// row envelopes apply the tighter ones.
    pub fn for_source(id: &str) -> Option<Policy> {
        const MIN: u64 = 60;
        const HOUR: u64 = 3600;
        const DAY: u64 = 86_400;
        let s = Duration::from_secs;
        Some(match id {
            "almanac" => Policy::new(s(HOUR)).daily_at(s(5)),
            "holidays" => Policy::new(s(DAY)).daily_at(s(5)),
            "weather" => Policy::new(s(15 * MIN))
                .stale_after(s(60 * MIN))
                .expire_after(s(6 * HOUR)),
            "markets" => Policy::new(s(10 * MIN))
                .stale_after(s(8 * DAY))
                .expire_after(s(30 * DAY))
                .off_hours(OffHours {
                    from: 8,
                    to: 18,
                    refresh: s(30 * MIN),
                }),
            "dudinh" => Policy::new(s(30 * MIN)).stale_after(s(90 * MIN)),
            // Fourteen files, four at a time, 8 s each at most.
            "news" => Policy::new(s(15 * MIN))
                .stale_after(s(90 * MIN))
                .expire_after(s(DAY))
                .fetch_limit(s(45)),
            _ => return None,
        })
    }

    /// Applies the `refresh_s`, `stale_after_s` and `expire_after_s` of a
    /// `[sources]` entry (validated: positive, stale < expire).
    pub fn with_config(mut self, cfg: &qdash_config::model::Source) -> Self {
        let secs = |v: u32| Duration::from_secs(u64::from(v));
        if let Some(r) = &cfg.refresh_s {
            self.refresh = secs(*r.get_ref());
            // The operator's number holds all day.
            self.off_hours = None;
        }
        if let Some(st) = &cfg.stale_after_s {
            self.stale_after = Some(secs(*st.get_ref()));
        }
        if let Some(ex) = &cfg.expire_after_s {
            self.expire_after = Some(secs(*ex.get_ref()));
        }
        self
    }

    /// How long to wait after an attempt that left `failures` failures in a row.
    pub fn next_delay(&self, failures: u32, now: Timestamp, zone: Zone) -> Duration {
        let base = if failures == 0 {
            self.off_hours
                .and_then(|o| o.delay(now, zone))
                .unwrap_or(self.refresh)
        } else {
            let i = (failures as usize)
                .saturating_sub(1)
                .min(self.retry.len().saturating_sub(1));
            self.retry
                .get(i)
                .copied()
                .unwrap_or(self.refresh)
                .min(self.refresh)
        };
        match self.daily_at {
            Some(after) => {
                let midnight = zone.next_midnight(now);
                let until = crate::clock::seconds_between(now, add(midnight, after));
                base.min(Duration::from_secs(until.max(1) as u64))
            }
            None => base,
        }
    }
}

/// Names the settings of a `[sources]` entry; [`crate::hub::Hub::run`]
/// restarts a job only when this changes.
pub fn fingerprint(cfg: &qdash_config::model::Source) -> String {
    format!(
        "{:?} {:?} {:?} {:?} {:?} {:?}",
        cfg.url.as_ref().map(|u| u.get_ref()),
        cfg.urls
            .iter()
            .map(|(k, u)| (k, u.get_ref()))
            .collect::<Vec<_>>(),
        cfg.user_agent.as_ref().map(|u| u.get_ref()),
        cfg.refresh_s.as_ref().map(|s| *s.get_ref()),
        cfg.stale_after_s.as_ref().map(|s| *s.get_ref()),
        cfg.expire_after_s.as_ref().map(|s| *s.get_ref())
    )
}

/// A validated value and the time it describes.
#[derive(Debug, Clone, PartialEq)]
pub struct Fetched<V> {
    pub value: V,
    /// The payload's own time (`generatedAt`, `fetchedAt`, `updatedAt`), never the fetch time.
    pub as_of: Timestamp,
    /// After this instant the value is `expired` whatever its age (almanac: next local midnight).
    pub expires_at: Option<Timestamp>,
    /// For revalidation with `If-None-Match`.
    pub etag: Option<String>,
}

impl<V> Fetched<V> {
    pub fn new(value: V, as_of: Timestamp) -> Self {
        Self {
            value,
            as_of,
            expires_at: None,
            etag: None,
        }
    }

    pub fn expires_at(mut self, t: Timestamp) -> Self {
        self.expires_at = Some(t);
        self
    }

    pub fn etag(mut self, etag: Option<String>) -> Self {
        self.etag = etag;
        self
    }
}

/// Result of one successful attempt.
#[derive(Debug, Clone, PartialEq)]
pub enum Update<V> {
    /// A new value (it replaces the old one only if it is not older).
    New(Fetched<V>),
    /// The upstream said 304: the value we hold is still current.
    NotModified,
}

/// What a fetch may use.
pub struct FetchCx<V> {
    pub http: Http,
    pub clock: SharedClock,
    pub zone: Zone,
    /// The value we hold, whatever its age: a part whose upstream fails
    /// falls back on it, and changes and the price history grow from it.
    pub held: Option<Arc<crate::hub::Value<V>>>,
    /// How each upstream of a source with several answered.
    pub parts: Parts,
}

impl<V> FetchCx<V> {
    pub fn now(&self) -> Timestamp {
        self.clock.now()
    }

    /// `ETag` of the value we hold, if any.
    pub fn etag(&self) -> Option<&str> {
        self.held.as_ref().and_then(|h| h.etag.as_deref())
    }

    /// The held value itself.
    pub fn held(&self) -> Option<&V> {
        self.held.as_ref().map(|h| &h.value)
    }
}

/// How one upstream answered: `Ok` with a word for the operator, or its error.
pub type Answer = Result<String, FetchError>;

/// The answers of one fetch, by upstream name. A source with one upstream
/// reports none: its state says it all.
#[derive(Clone, Default)]
pub struct Parts(Arc<Mutex<Vec<(&'static str, Answer)>>>);

impl Parts {
    pub fn report(&self, name: &'static str, answer: Answer) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push((name, answer));
    }

    /// The answers so far; leaves none behind.
    pub fn take(&self) -> Vec<(&'static str, Answer)> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

/// One live data source (ARCHITECTURE-D0 § 4.1).
pub trait Source: Send + Sync + 'static {
    /// Stored on disk as JSON and shown in the API envelope.
    type Value: Serialize + DeserializeOwned + Send + Sync + 'static;

    /// The config id (`weather`, `news`, …); also the disk copy's file name.
    fn id(&self) -> &'static str;

    fn policy(&self) -> Policy;

    /// One attempt. Must validate everything it returns; an error keeps the
    /// previous value.
    fn fetch(
        &self,
        cx: &FetchCx<Self::Value>,
    ) -> impl Future<Output = Result<Update<Self::Value>, FetchError>> + Send;

    /// A valid, legitimately empty value (an empty list) shows the `empty` state.
    fn is_empty(&self, _value: &Self::Value) -> bool {
        false
    }

    /// Whether `new` tells nothing more than `old` but a later time. The
    /// disk copy is then rewritten once an hour at most.
    fn same(&self, _old: &Self::Value, _new: &Self::Value) -> bool {
        false
    }
}

/// The state of a source at one instant (ARCHITECTURE-D0 § 4.2). `offline`
/// is browser-only: the server never reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// No value and the first attempt has not finished (page: `loading`).
    Pending,
    /// Age ≤ `stale_after` (page: `ok`).
    Fresh,
    /// Age > `stale_after`: value with a "cũ · N" badge.
    Stale,
    /// Age > `expire_after`, or past `expires_at`: value withheld (page: `error`).
    Expired,
    /// Attempts made and never a valid value, or a valid empty value.
    Empty,
}

/// What the state depends on, besides the clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Held {
    pub as_of: Timestamp,
    pub expires_at: Option<Timestamp>,
    /// The source says the value is a legitimately empty list.
    pub empty: bool,
}

/// Derives the state at `now`. Order: expired, stale, empty, fresh, so an
/// old value is always flagged as old.
pub fn state_at(policy: &Policy, held: Option<Held>, attempted: bool, now: Timestamp) -> State {
    let Some(held) = held else {
        return if attempted {
            State::Empty
        } else {
            State::Pending
        };
    };
    let age = crate::clock::seconds_between(held.as_of, now).max(0) as u64;
    let past = |limit: Option<Duration>| limit.is_some_and(|l| age > l.as_secs());
    if held.expires_at.is_some_and(|e| now >= e) || past(policy.expire_after) {
        State::Expired
    } else if past(policy.stale_after) {
        State::Stale
    } else if held.empty {
        State::Empty
    } else {
        State::Fresh
    }
}

/// Rejects a payload time more than [`MAX_FUTURE`] ahead of `now`.
pub fn check_as_of(as_of: Timestamp, now: Timestamp) -> Result<(), FetchError> {
    if crate::clock::seconds_between(now, as_of) > MAX_FUTURE.as_secs() as i64 {
        return Err(FetchError::new(
            ErrorKind::Invalid,
            format!("timestamp {as_of} is in the future"),
        ));
    }
    Ok(())
}

/// Parses an RFC 3339 payload time (`2026-12-17T12:40:00+07:00`).
pub fn parse_time(field: &str, s: &str) -> Result<Timestamp, FetchError> {
    s.parse::<Timestamp>()
        .map_err(|e| FetchError::new(ErrorKind::Invalid, format!("`{field}`: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ts(s: &str) -> Timestamp {
        s.parse().unwrap()
    }

    #[test]
    fn retry_steps_then_refresh_and_daily_run() {
        let z = Zone::VIETNAM;
        let p = Policy::for_source("weather").unwrap();
        let now = ts("2026-12-17T05:00:00Z");
        let mins = |f| p.next_delay(f, now, z).as_secs() / 60;
        assert_eq!(
            [mins(0), mins(1), mins(2), mins(3), mins(4), mins(9)],
            [15, 1, 2, 5, 10, 10]
        );
        // Holidays: 24 h refresh, retries capped at 10 min.
        let h = Policy::for_source("holidays").unwrap();
        assert_eq!(h.next_delay(7, now, z), Duration::from_secs(600));
        // Almanac: hourly, but 00:00:05 local wins when it is sooner.
        let a = Policy::for_source("almanac").unwrap();
        let late = ts("2026-12-17T16:30:00Z"); // 23:30 local
        assert_eq!(a.next_delay(0, late, z), Duration::from_secs(30 * 60 + 5));
        assert_eq!(a.next_delay(0, now, z), Duration::from_secs(3600));
        assert!(Policy::for_source("health").is_none());
    }

    #[test]
    fn prices_are_asked_less_often_at_night() {
        let z = Zone::VIETNAM;
        let p = Policy::for_source("markets").unwrap();
        let mins = |t: &str| p.next_delay(0, ts(t), z).as_secs() / 60;
        assert_eq!(mins("2026-12-17T01:00:00Z"), 10, "08:00");
        assert_eq!(mins("2026-12-17T10:59:00Z"), 10, "17:59");
        assert_eq!(mins("2026-12-17T11:00:00Z"), 30, "18:00");
        assert_eq!(mins("2026-12-17T17:30:00Z"), 30, "00:30");
        // Never past the opening hour.
        assert_eq!(mins("2026-12-17T00:48:00Z"), 12, "07:48");
        // A failure keeps its own steps.
        assert_eq!(
            p.next_delay(1, ts("2026-12-17T17:30:00Z"), z),
            Duration::from_secs(60)
        );
    }

    #[test]
    fn future_timestamps_are_rejected() {
        let now = ts("2026-12-17T05:00:00Z");
        assert!(check_as_of(ts("2026-12-17T05:05:00Z"), now).is_ok());
        assert_eq!(
            check_as_of(ts("2026-12-17T05:05:01Z"), now)
                .unwrap_err()
                .kind(),
            ErrorKind::Invalid
        );
        assert_eq!(
            parse_time("updatedAt", "2026-12-17T12:40:00+07:00").unwrap(),
            ts("2026-12-17T05:40:00Z")
        );
        assert!(parse_time("updatedAt", "yesterday").is_err());
    }
}
