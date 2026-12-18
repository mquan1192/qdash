//! The six live sources of R1 (R1-PLAN § 4, R1-PAYLOADS) and [`apply`],
//! which starts, keeps or stops their jobs for a config.
//!
//! Each module owns one source id and declares, as its final interface:
//!
//! - `ID`: the config id, the disk copy's name and the `data-qd-src` value;
//! - the stored value type (what the slot and `<data_dir>/cache/<ID>.json`
//!   hold) and the envelope value types of `/api/*` (ARCHITECTURE-D0 § 4.3
//!   as changed by R1-PAYLOADS § 9);
//! - `adapter(setup)`: the adapter for the configured mode;
//! - `BUILT`: `false` while the adapter is a stub. [`apply`] then *holds*
//!   the slot ([`Hub::hold`]): the disk copy is loaded and ages, nothing is
//!   fetched, a source without a copy stays `pending`. The task that builds
//!   the adapter sets it to `true`;
//! - `is_empty`: whether a valid value is a legitimately empty one.
//!
//! [`occasions`] has no slot: occasions are computed from config.

use std::collections::BTreeSet;
use std::time::Duration;

use qdash_config::Config;
use qdash_config::model::Source as SourceCfg;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::http::{ErrorKind, FetchError};
use crate::hub::{Hub, SlotHandle};
use crate::source::{FetchCx, Policy, Source, Update, fingerprint};

pub mod almanac;
pub mod dudinh;
pub mod holidays;
pub mod markets;
pub mod news;
pub mod occasions;
pub mod weather;

/// Names a source has already logged (an unknown category, an activity
/// without a key), so that each is logged once. Bounded against a feed
/// that changes the name on every read (R1-21 m1): a name is cut to
/// [`LogOnce::CHARS`] characters, and after [`LogOnce::MAX`] names nothing
/// more is remembered or logged.
#[derive(Debug, Default)]
pub(crate) struct LogOnce(BTreeSet<String>);

impl LogOnce {
    pub(crate) const MAX: usize = 32;
    pub(crate) const CHARS: usize = 40;

    pub(crate) const fn new() -> Self {
        Self(BTreeSet::new())
    }

    /// `name` cut to [`LogOnce::CHARS`] characters, the first time it is
    /// seen while there is room; `None` otherwise.
    pub(crate) fn first(&mut self, name: &str) -> Option<String> {
        if self.0.len() >= Self::MAX {
            return None;
        }
        let cut = Self::cut(name);
        self.0.insert(cut.clone()).then_some(cut)
    }

    /// The first [`LogOnce::CHARS`] characters of `name`.
    pub(crate) fn cut(name: &str) -> String {
        name.chars().take(Self::CHARS).collect()
    }
}

/// The typed slot of every configured source; `None`: not in the config
/// (its cards show their empty state).
#[derive(Clone, Default)]
pub struct Slots {
    pub almanac: Option<SlotHandle<almanac::Almanac>>,
    pub holidays: Option<SlotHandle<holidays::Holidays>>,
    pub weather: Option<SlotHandle<weather::WeatherFile>>,
    pub markets: Option<SlotHandle<markets::Markets>>,
    pub dudinh: Option<SlotHandle<dudinh::DuDinh>>,
    pub news: Option<SlotHandle<news::News>>,
}

/// Test overrides of the sources (`QDASH_TEST_SOURCES`, feature
/// `test-hooks` of the binary only; empty in a release build).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Overrides {
    /// `id → url` read instead of the config's URL (plain `http://` to a
    /// loopback address is then allowed by the client).
    pub urls: Vec<(String, String)>,
    /// Ids never fetched: the slot keeps its disk copy (a seeded value) and
    /// ages by the clock, or stays `pending` without one. `*` names all.
    pub never: Vec<String>,
}

impl Overrides {
    fn url<'a>(&'a self, id: &str, cfg: &'a SourceCfg) -> &'a str {
        self.urls
            .iter()
            .find(|(k, _)| k == id)
            .map_or(cfg.url.get_ref().as_str(), |(_, u)| u.as_str())
    }

    fn never(&self, id: &str) -> bool {
        self.never.iter().any(|n| n == id || n == "*")
    }
}

/// What [`apply`] hands an adapter.
pub struct Setup<'a> {
    /// The `[sources]` entry (mode, timing, credits).
    pub cfg: &'a SourceCfg,
    /// The URL to read: the config's, or a test override.
    pub url: String,
    /// `Policy::for_source(ID)` with the entry's timing overrides.
    pub policy: Policy,
}

/// Starts, keeps or stops the job of every source of `config`; runs at start
/// and after each accepted reload. A source whose settings did not change
/// keeps its job and value; a changed one restarts and keeps its value; a
/// removed one stops (its disk copy stays).
pub fn apply(hub: &Hub, config: &Config, overrides: &Overrides) -> Slots {
    let s = &config.sources;
    let mut slots = Slots::default();
    if let Some(cfg) = &s.almanac {
        let setup = setup(almanac::ID, cfg, overrides);
        slots.almanac = Some(start(
            hub,
            almanac::adapter(&setup),
            &setup,
            almanac::BUILT,
            overrides,
        ));
    }
    if let Some(cfg) = &s.holidays {
        let setup = setup(holidays::ID, cfg, overrides);
        slots.holidays = Some(start(
            hub,
            holidays::adapter(&setup),
            &setup,
            holidays::BUILT,
            overrides,
        ));
    }
    if let Some(cfg) = &s.weather {
        let setup = setup(weather::ID, cfg, overrides);
        slots.weather = Some(start(
            hub,
            weather::adapter(&setup),
            &setup,
            weather::BUILT,
            overrides,
        ));
    }
    if let Some(cfg) = &s.markets {
        let setup = setup(markets::ID, cfg, overrides);
        slots.markets = Some(start(
            hub,
            markets::adapter(&setup),
            &setup,
            markets::BUILT,
            overrides,
        ));
    }
    if let Some(cfg) = &s.dudinh {
        let setup = setup(dudinh::ID, cfg, overrides);
        slots.dudinh = Some(start(
            hub,
            dudinh::adapter(&setup),
            &setup,
            dudinh::BUILT,
            overrides,
        ));
    }
    if let Some(cfg) = &s.news {
        let setup = setup(news::ID, cfg, overrides);
        slots.news = Some(start(
            hub,
            news::adapter(&setup),
            &setup,
            news::BUILT,
            overrides,
        ));
    }
    let keep: Vec<&str> = s.iter().map(|(id, _)| id).collect();
    hub.retain(&keep);
    slots
}

fn setup<'a>(id: &'static str, cfg: &'a SourceCfg, overrides: &Overrides) -> Setup<'a> {
    let policy = Policy::for_source(id)
        .unwrap_or_else(|| Policy::new(Duration::from_secs(600)))
        .with_config(cfg);
    Setup {
        cfg,
        url: overrides.url(id, cfg).to_owned(),
        policy,
    }
}

fn start<S: Source>(
    hub: &Hub,
    source: S,
    setup: &Setup<'_>,
    built: bool,
    overrides: &Overrides,
) -> SlotHandle<S::Value> {
    let id = source.id();
    // The URL in use (a test override included) is part of the settings.
    let print = format!("{} @ {}", fingerprint(setup.cfg), setup.url);
    if built && !overrides.never(id) {
        hub.run(source, print)
    } else {
        hub.hold(source, print)
    }
}

/// The adapter of a source whose task has not landed yet: it holds the
/// slot's type, policy and emptiness rule. [`apply`] never fetches it
/// (`BUILT` is `false`); a call fails as `invalid`.
pub struct NotBuilt<V> {
    id: &'static str,
    policy: Policy,
    empty: fn(&V) -> bool,
}

impl<V> NotBuilt<V> {
    pub fn new(id: &'static str, policy: Policy, empty: fn(&V) -> bool) -> Self {
        Self { id, policy, empty }
    }
}

impl<V> Source for NotBuilt<V>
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

    async fn fetch(&self, _cx: &FetchCx) -> Result<Update<V>, FetchError> {
        Err(FetchError::new(
            ErrorKind::Invalid,
            format!("source {}: adapter not built yet", self.id),
        ))
    }

    fn is_empty(&self, value: &V) -> bool {
        (self.empty)(value)
    }
}

#[cfg(test)]
mod tests {
    use super::LogOnce;

    #[test]
    fn log_once_is_cut_and_capped() {
        let mut seen = LogOnce::new();
        let long = "ệ".repeat(1_000_000);
        assert_eq!(seen.first(&long), Some("ệ".repeat(40)));
        assert_eq!(seen.first(&long), None, "logged once");
        for i in 1..LogOnce::MAX {
            assert!(seen.first(&format!("name {i}")).is_some());
        }
        assert_eq!(seen.first("one more"), None, "full: nothing more");
        assert!(seen.0.iter().map(String::len).sum::<usize>() < 32 * 40 * 4);
    }
}
