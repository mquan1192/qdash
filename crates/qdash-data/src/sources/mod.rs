//! The six live sources (R1-PLAN § 4, R1-PAYLOADS) and [`apply`], which
//! starts, keeps or stops their jobs for a config; [`check`] asks each of
//! them once for `qdash check-sources`.
//!
//! Each module owns one source id and declares, as its final interface:
//!
//! - `ID`: the config id, the disk copy's name and the `data-qd-src` value;
//! - the stored value type (what the slot and `<data_dir>/cache/<ID>.json`
//!   hold) and the envelope value types of `/api/*` (ARCHITECTURE-D0 § 4.3
//!   as changed by R1-PAYLOADS § 9);
//! - `adapter(setup)`: the adapter;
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
use qdash_config::model::{DayOff, Source as SourceCfg};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::http::{ErrorKind, FetchError};
use crate::hub::{Hub, SlotHandle};
use crate::source::{FetchCx, Parts, Policy, Source, Update, fingerprint};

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
    /// `id → url` read instead of the source's address (plain `http://` to
    /// a loopback address is then allowed by the client). For a source with
    /// several addresses it is their base: `<url>/<name>`.
    pub urls: Vec<(String, String)>,
    /// Ids never fetched: the slot keeps its disk copy (a seeded value) and
    /// ages by the clock, or stays `pending` without one. `*` names all.
    pub never: Vec<String>,
}

impl Overrides {
    fn url(&self, id: &str) -> Option<&str> {
        self.urls
            .iter()
            .find(|(k, _)| k == id)
            .map(|(_, u)| u.as_str())
    }

    fn never(&self, id: &str) -> bool {
        self.never.iter().any(|n| n == id || n == "*")
    }
}

/// What [`apply`] hands an adapter.
pub struct Setup<'a> {
    /// The `[sources]` entry (addresses, timing, credits).
    pub cfg: &'a SourceCfg,
    /// The test override of the address, if any.
    pub base: Option<String>,
    /// `Policy::for_source(ID)` with the entry's timing overrides.
    pub policy: Policy,
    /// Latitude and longitude of `[place]` (weather).
    pub place: (f64, f64),
    /// The configured offset in minutes (holidays on lunar dates).
    pub offset_min: i32,
    /// `[[days_off]]` (holidays).
    pub days_off: &'a [DayOff],
}

/// The `User-Agent` of the sources whose publishers expect a browser.
const AGENT: &str = concat!("Mozilla/5.0 (qdash/", env!("CARGO_PKG_VERSION"), ")");

impl Setup<'_> {
    /// The entry's own `url` (`almanac`, `dudinh`), empty when it has none:
    /// the client then refuses the request.
    pub fn cfg_url(&self) -> &str {
        self.cfg.url.as_ref().map_or("", |u| u.get_ref().as_str())
    }

    /// The address called `name`: the test override (`<base>/<name>` for a
    /// source with several), else the config's `urls`, else `built_in`.
    pub fn url(&self, name: &str, built_in: &str) -> String {
        match &self.base {
            Some(base) if self.cfg.url.is_some() => base.clone(),
            Some(base) => format!("{base}/{name}"),
            None => self
                .cfg
                .urls
                .get(name)
                .map_or(built_in, |u| u.get_ref().as_str())
                .to_owned(),
        }
    }

    /// The entry's `user_agent`, else [`AGENT`].
    pub fn agent(&self) -> String {
        self.cfg
            .user_agent
            .as_ref()
            .map_or(AGENT, |a| a.get_ref().as_str())
            .to_owned()
    }

    /// Everything the adapter was built from; a job restarts only when this
    /// changes.
    fn fingerprint(&self, id: &str) -> String {
        let mut print = format!("{} @ {:?}", fingerprint(self.cfg), self.base);
        match id {
            weather::ID => print.push_str(&format!(" {:?}", self.place)),
            holidays::ID => {
                print.push_str(&format!(" {}", self.offset_min));
                for d in self.days_off {
                    print.push_str(&format!(" {:?} {:?}", d.dates(), d.name.get_ref()));
                }
            }
            _ => {}
        }
        print
    }
}

/// Starts, keeps or stops the job of every source of `config`; runs at start
/// and after each accepted reload. A source whose settings did not change
/// keeps its job and value; a changed one restarts and keeps its value; a
/// removed one stops (its disk copy stays).
pub fn apply(hub: &Hub, config: &Config, overrides: &Overrides) -> Slots {
    let s = &config.sources;
    let mut slots = Slots::default();
    if let Some(cfg) = &s.almanac {
        let setup = setup(almanac::ID, cfg, config, overrides);
        slots.almanac = Some(start(
            hub,
            almanac::adapter(&setup),
            &setup,
            almanac::BUILT,
            overrides,
        ));
    }
    if let Some(cfg) = &s.holidays {
        let setup = setup(holidays::ID, cfg, config, overrides);
        slots.holidays = Some(start(
            hub,
            holidays::adapter(&setup),
            &setup,
            holidays::BUILT,
            overrides,
        ));
    }
    if let Some(cfg) = &s.weather {
        let setup = setup(weather::ID, cfg, config, overrides);
        slots.weather = Some(start(
            hub,
            weather::adapter(&setup),
            &setup,
            weather::BUILT,
            overrides,
        ));
    }
    if let Some(cfg) = &s.markets {
        let setup = setup(markets::ID, cfg, config, overrides);
        slots.markets = Some(start(
            hub,
            markets::adapter(&setup),
            &setup,
            markets::BUILT,
            overrides,
        ));
    }
    if let Some(cfg) = &s.dudinh {
        let setup = setup(dudinh::ID, cfg, config, overrides);
        slots.dudinh = Some(start(
            hub,
            dudinh::adapter(&setup),
            &setup,
            dudinh::BUILT,
            overrides,
        ));
    }
    if let Some(cfg) = &s.news {
        let setup = setup(news::ID, cfg, config, overrides);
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

fn setup<'a>(
    id: &'static str,
    cfg: &'a SourceCfg,
    config: &'a Config,
    overrides: &Overrides,
) -> Setup<'a> {
    let policy = Policy::for_source(id)
        .unwrap_or_else(|| Policy::new(Duration::from_secs(600)))
        .with_config(cfg);
    Setup {
        cfg,
        base: overrides.url(id).map(str::to_owned),
        policy,
        place: (*config.place.lat.get_ref(), *config.place.lon.get_ref()),
        offset_min: config.utc_offset_minutes(),
        days_off: &config.days_off,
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
    let print = setup.fingerprint(id);
    if built && !overrides.never(id) {
        hub.run(source, print)
    } else {
        hub.hold(source, print)
    }
}

/// What one source answered to [`check`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    pub id: &'static str,
    /// `None`: the source as a whole; else one of its upstreams.
    pub part: Option<&'static str>,
    /// What came, in a few words, or why it failed.
    pub answer: Result<String, String>,
}

/// Asks every configured source once and says what each upstream answered.
/// Keeps nothing: no slot, no disk copy.
pub async fn check(
    config: &Config,
    http: &crate::http::Http,
    clock: &crate::clock::SharedClock,
    overrides: &Overrides,
) -> Vec<Checked> {
    let s = &config.sources;
    let zone = crate::clock::Zone::from_minutes(config.utc_offset_minutes());
    let mut out = Vec::new();
    macro_rules! ask {
        ($($m:ident),*) => {$(
            if let Some(cfg) = &s.$m {
                let source = $m::adapter(&setup($m::ID, cfg, config, overrides));
                ask(source, http, clock, zone, $m::describe, &mut out).await;
            }
        )*};
    }
    ask!(almanac, holidays, weather, markets, dudinh, news);
    out
}

async fn ask<S: Source>(
    source: S,
    http: &crate::http::Http,
    clock: &crate::clock::SharedClock,
    zone: crate::clock::Zone,
    describe: fn(&S::Value) -> String,
    out: &mut Vec<Checked>,
) {
    let (id, limit) = (source.id(), source.policy().fetch_limit);
    let parts = Parts::default();
    let cx = FetchCx {
        http: http.clone(),
        clock: clock.clone(),
        zone,
        held: None,
        parts: parts.clone(),
    };
    let result = crate::hub::attempt(&std::sync::Arc::new(source), cx, clock, limit).await;
    let line = |part, answer| Checked { id, part, answer };
    for (name, answer) in parts.take() {
        out.push(line(Some(name), answer.map_err(|e| e.to_string())));
    }
    out.push(line(
        None,
        match result {
            Ok(Update::New(f)) => Ok(describe(&f.value)),
            Ok(Update::NotModified) => Ok("not modified".to_owned()),
            Err(e) => Err(e.to_string()),
        },
    ));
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

    async fn fetch(&self, _cx: &FetchCx<V>) -> Result<Update<V>, FetchError> {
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
        let mut seen = LogOnce::default();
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
