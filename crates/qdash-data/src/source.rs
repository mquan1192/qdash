//! `trait Source`, [`Policy`], [`Fetched`], the state model of
//! ARCHITECTURE-D0 § 4.2, and the generic feed-file adapter of § 4.4.
//!
//! A source only fetches and validates. The hub owns its slot, its schedule,
//! its disk copy and its state; the state is derived at read time from the
//! value's own `as_of`, so a dead job still ages correctly.
//!
//! Per-source value types and their checks (weather, markets, news, almanac,
//! holidays, Đu đỉnh) are not here: each implements [`Source`], or builds a
//! [`Feed`] with its own `decode` function.

use std::future::Future;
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
        }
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
            "holidays" => Policy::new(s(DAY)),
            "weather" => Policy::new(s(10 * MIN))
                .stale_after(s(60 * MIN))
                .expire_after(s(6 * HOUR)),
            "markets" => Policy::new(s(10 * MIN))
                .stale_after(s(8 * DAY))
                .expire_after(s(30 * DAY)),
            "dudinh" => Policy::new(s(30 * MIN)).stale_after(s(90 * MIN)),
            "news" => Policy::new(s(10 * MIN))
                .stale_after(s(90 * MIN))
                .expire_after(s(DAY)),
            _ => return None,
        })
    }

    /// Applies the `refresh_s`, `stale_after_s` and `expire_after_s` of a
    /// `[sources]` entry (validated: positive, stale < expire).
    pub fn with_config(mut self, cfg: &qdash_config::model::Source) -> Self {
        let secs = |v: u32| Duration::from_secs(u64::from(v));
        if let Some(r) = &cfg.refresh_s {
            self.refresh = secs(*r.get_ref());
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
            self.refresh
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
        "{:?} {} {:?} {:?} {:?}",
        cfg.mode.get_ref(),
        cfg.url.get_ref(),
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
#[derive(Clone)]
pub struct FetchCx {
    pub http: Http,
    pub clock: SharedClock,
    pub zone: Zone,
    /// `ETag` of the value we hold, if any.
    pub etag: Option<String>,
}

impl FetchCx {
    pub fn now(&self) -> Timestamp {
        self.clock.now()
    }
}

/// One live data source (ARCHITECTURE-D0 § 4.1). A `feed` and a `native`
/// adapter of the same source return the same `Value`; config `mode` only
/// selects which one is built.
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
        cx: &FetchCx,
    ) -> impl Future<Output = Result<Update<Self::Value>, FetchError>> + Send;

    /// A valid, legitimately empty value (an empty list) shows the `empty` state.
    fn is_empty(&self, _value: &Self::Value) -> bool {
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

/// Reads a feed file `globalThis.__NAME__=<JSON>;`: strips the exact prefix
/// and the final `;`, parses JSON, never evaluates anything (§ 4.4).
pub fn parse_feed_file(body: &[u8], global: &str) -> Result<serde_json::Value, FetchError> {
    let text = std::str::from_utf8(body)
        .map_err(|_| FetchError::new(ErrorKind::Parse, "feed file is not UTF-8"))?;
    let text = text.trim_start_matches('\u{feff}').trim();
    let prefix = format!("globalThis.{global}=");
    let json = text
        .strip_prefix(prefix.as_str())
        .and_then(|rest| rest.strip_suffix(';'))
        .ok_or_else(|| {
            FetchError::new(ErrorKind::Parse, format!("feed file is not `{prefix}…;`"))
        })?;
    serde_json::from_str(json).map_err(|e| FetchError::new(ErrorKind::Parse, format!("JSON: {e}")))
}

/// Adds a query value that changes every `window`, so an edge cache cannot
/// serve a copy older than one window (RQ-03).
pub fn cache_bust(url: &str, now: Timestamp, window: Duration) -> String {
    let step = now.as_second().div_euclid(window.as_secs().max(1) as i64);
    let (base, fragment) = match url.split_once('#') {
        Some((b, f)) => (b, Some(f)),
        None => (url, None),
    };
    let sep = if base.contains('?') { '&' } else { '?' };
    match fragment {
        Some(f) => format!("{base}{sep}w={step}#{f}"),
        None => format!("{base}{sep}w={step}"),
    }
}

/// Turns the JSON of a feed file into a checked value.
pub type Decode<V> = fn(serde_json::Value, Timestamp) -> Result<Fetched<V>, FetchError>;

/// The generic `feed` adapter: one `globalThis.__NAME__=<JSON>;` file over
/// https, re-read every `refresh` with a 10-minute cache-busting value.
pub struct Feed<V> {
    id: &'static str,
    url: String,
    global: &'static str,
    policy: Policy,
    decode: Decode<V>,
    empty: fn(&V) -> bool,
}

impl<V> Feed<V> {
    pub fn new(
        id: &'static str,
        url: impl Into<String>,
        global: &'static str,
        policy: Policy,
        decode: Decode<V>,
    ) -> Self {
        Self {
            id,
            url: url.into(),
            global,
            policy,
            decode,
            empty: |_| false,
        }
    }

    /// How to tell a legitimately empty value.
    pub fn with_empty(mut self, empty: fn(&V) -> bool) -> Self {
        self.empty = empty;
        self
    }
}

/// The cache-busting window of feed reads.
pub const FEED_WINDOW: Duration = Duration::from_secs(600);

impl<V> Source for Feed<V>
where
    V: Serialize + DeserializeOwned + Send + Sync + 'static,
{
    type Value = V;

    fn id(&self) -> &'static str {
        self.id
    }

    fn policy(&self) -> Policy {
        self.policy.clone()
    }

    async fn fetch(&self, cx: &FetchCx) -> Result<Update<V>, FetchError> {
        let now = cx.now();
        let url = cache_bust(&self.url, now, FEED_WINDOW);
        let resp = cx.http.get(&url).await?;
        if resp.status != 200 {
            return Err(FetchError::new(
                ErrorKind::Http,
                format!("status {}", resp.status),
            ));
        }
        let json = parse_feed_file(&resp.body, self.global)?;
        let fetched = (self.decode)(json, now)?;
        Ok(Update::New(fetched))
    }

    fn is_empty(&self, value: &V) -> bool {
        (self.empty)(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ts(s: &str) -> Timestamp {
        s.parse().unwrap()
    }

    #[test]
    fn feed_file_prefix_and_suffix_are_exact() {
        let v = parse_feed_file(b"globalThis.__X__={\"a\":1};\n", "__X__").unwrap();
        assert_eq!(v["a"], 1);
        for bad in [
            &b"globalThis.__Y__={};"[..],
            b"globalThis.__X__={}",
            b"window.__X__={};",
            b"globalThis.__X__=alert(1);",
            b"\xff",
        ] {
            assert_eq!(
                parse_feed_file(bad, "__X__").unwrap_err().kind(),
                ErrorKind::Parse
            );
        }
    }

    #[test]
    fn cache_bust_changes_every_ten_minutes() {
        let a = cache_bust(
            "https://f.example/x.js",
            ts("2026-12-17T00:00:00Z"),
            FEED_WINDOW,
        );
        let b = cache_bust(
            "https://f.example/x.js",
            ts("2026-12-17T00:09:59Z"),
            FEED_WINDOW,
        );
        let c = cache_bust(
            "https://f.example/x.js?a=1",
            ts("2026-12-17T00:10:00Z"),
            FEED_WINDOW,
        );
        assert_eq!(a, b);
        assert!(a.starts_with("https://f.example/x.js?w="));
        assert!(c.starts_with("https://f.example/x.js?a=1&w="));
        assert_ne!(a[a.len() - 4..], c[c.len() - 4..]);
    }

    #[test]
    fn retry_steps_then_refresh_and_daily_run() {
        let z = Zone::VIETNAM;
        let p = Policy::for_source("weather").unwrap();
        let now = ts("2026-12-17T05:00:00Z");
        let mins = |f| p.next_delay(f, now, z).as_secs() / 60;
        assert_eq!(
            [mins(0), mins(1), mins(2), mins(3), mins(4), mins(9)],
            [10, 1, 2, 5, 10, 10]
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
