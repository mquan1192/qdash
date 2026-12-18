//! `sources::apply` on start and reload (R1-01): every configured source gets
//! a slot, unchanged ids keep their job, changed ones restart, removed ones
//! stop; held sources (adapter not built, or `never`) load their disk copy
//! and are never fetched. Also: every seeded cache file of
//! `tests/fixtures/seed/` reads as its source's value type. No network.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;
use qdash_config::Config;
use qdash_data::clock::{FakeClock, Zone};
use qdash_data::http::{Http, HttpOptions};
use qdash_data::hub::{Hub, Limits, Part};
use qdash_data::source::State;
use qdash_data::sources::{self, Overrides, markets, news, weather};
use qdash_data::store::Store;

const NOW: &str = "2026-12-17T03:12:00Z";

fn ts(s: &str) -> Timestamp {
    s.parse().unwrap()
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The example config with its `[sources]` replaced by `sources`.
fn config(sources: &str) -> Config {
    let example = std::fs::read_to_string(repo().join("config/example/qdash.toml")).unwrap();
    let head = &example[..example.find("[sources]").unwrap()];
    let apps =
        "# ---------------------------------------------------------------------------\n# Apps";
    let tail = &example[example.find(apps).unwrap()..];
    let text = format!("{head}[sources]\n{sources}\n{tail}");
    qdash_config::load_str(&text, "t.toml")
        .unwrap_or_else(|p| panic!("{}", p.iter().map(|p| format!("{p}\n")).collect::<String>()))
        .config
}

const ALL: &str = r#"
almanac = { mode = "native", url = "https://qhome.cloud/khk/api/lich-ngay" }
holidays = { mode = "feed", url = "https://feeds.qhome.cloud/qhome-holidays.ics" }
weather = { mode = "feed", url = "https://feeds.qhome.cloud/qhome-weather.js" }
markets = { mode = "feed", url = "https://feeds.qhome.cloud/qhome-vn-markets.js" }
dudinh = { mode = "native", url = "https://www.youtube.com/feeds/videos.xml?channel_id=UCKDEaSuvVRCaQ6VzwMoQuLQ" }
news = { mode = "feed", url = "https://feeds.qhome.cloud/qhome-news-index.js" }
"#;

fn hub(store: Store) -> (Arc<FakeClock>, Hub) {
    let clock = FakeClock::new(ts(NOW));
    let http = Http::with_roots(HttpOptions::default(), rustls::RootCertStore::empty());
    let hub = Hub::new(clock.clone(), http, store, Zone::VIETNAM);
    (clock, hub)
}

fn generations(hub: &Hub) -> Vec<(&'static str, u64)> {
    hub.ids()
        .into_iter()
        .map(|id| (id, hub.generation(id).unwrap()))
        .collect()
}

#[tokio::test]
async fn reload_restarts_only_changed_sources() {
    let (_clock, hub) = hub(Store::in_memory());
    let none = Overrides::default();
    let slots = sources::apply(&hub, &config(ALL), &none);
    assert!(slots.almanac.is_some() && slots.news.is_some());
    assert_eq!(
        hub.ids(),
        [
            "almanac", "dudinh", "holidays", "markets", "news", "weather"
        ]
    );
    let first = generations(&hub);

    // Same file again (a reload that changed something else): nothing restarts.
    sources::apply(&hub, &config(ALL), &none);
    assert_eq!(generations(&hub), first);

    // Weather gets a new URL and a timing override, news is removed, a
    // credit is added to markets (credits do not restart a job).
    let changed = ALL
        .replace(
            "qhome-weather.js\" }",
            "qhome-weather-2.js\", stale_after_s = 1800 }",
        )
        .replace(
            "qhome-vn-markets.js\" }",
            "qhome-vn-markets.js\", credit = [{ part = \"usd\", name = \"X\", href = \"https://x.example/\" }] }",
        )
        .lines()
        .filter(|l| !l.starts_with("news"))
        .collect::<Vec<_>>()
        .join("\n");
    let slots = sources::apply(&hub, &config(&changed), &none);
    assert!(slots.news.is_none());
    let after = generations(&hub);
    assert_eq!(
        hub.ids(),
        ["almanac", "dudinh", "holidays", "markets", "weather"]
    );
    for (id, now) in &after {
        let before = first.iter().find(|(i, _)| i == id).unwrap().1;
        if *id == "weather" {
            assert_ne!(*now, before, "weather changed and restarts");
        } else {
            assert_eq!(*now, before, "{id} did not change and keeps its job");
        }
    }
    // The restarted slot runs with the new policy.
    let w = slots.weather.unwrap().snapshot();
    assert_eq!(w.policy.stale_after, Some(Duration::from_secs(1800)));

    // A test override of the URL counts as a change of settings.
    let urls = Overrides {
        urls: vec![(
            "almanac".into(),
            "http://127.0.0.1:9/almanac/ok.json".into(),
        )],
        never: Vec::new(),
    };
    sources::apply(&hub, &config(&changed), &urls);
    assert_ne!(hub.generation("almanac"), Some(after[0].1));
}

#[tokio::test]
async fn held_sources_stay_pending() {
    let (_clock, hub) = hub(Store::in_memory());
    // `never` holds every slot the way a stub (`BUILT = false`) is held, so
    // this stays true once the adapters are built.
    let never = Overrides {
        urls: Vec::new(),
        never: vec!["*".into()],
    };
    let slots = sources::apply(&hub, &config(ALL), &never);
    // Let any job run: a held slot never fetches, so it stays pending.
    tokio::time::sleep(Duration::from_millis(20)).await;
    let w = slots.weather.as_ref().unwrap().snapshot();
    assert_eq!(w.state, State::Pending);
    assert!(w.checked_at.is_none() && w.error.is_none());
    let env = w.envelope();
    assert_eq!(env.state, State::Pending);
    assert!(env.value.is_none());
    let air = w.part(ts(NOW), weather::AIR, |v| {
        v.air.as_ref().map(|a| Part::of(a, Some(a.generated_at)))
    });
    assert_eq!(air.state, State::Pending);
}

#[tokio::test]
async fn seeded_values_load_and_age_without_a_fetch() {
    let seed = repo().join("tests/fixtures/seed/fresh");
    let (_clock, hub) = hub(Store::new(&seed));
    let never = Overrides {
        urls: Vec::new(),
        never: vec!["*".into()],
    };
    let slots = sources::apply(&hub, &config(ALL), &never);
    let now = ts(NOW);
    let state = |s: Option<State>| s.expect("slot with a seeded value");
    assert_eq!(
        state(slots.almanac.as_ref().map(|s| s.snapshot().state)),
        State::Fresh
    );
    assert_eq!(
        state(slots.holidays.as_ref().map(|s| s.snapshot().state)),
        State::Fresh
    );
    assert_eq!(
        state(slots.dudinh.as_ref().map(|s| s.snapshot().state)),
        State::Fresh
    );
    let n = slots.news.as_ref().unwrap().snapshot_at(now);
    assert_eq!(n.state, State::Fresh);
    let list = n.part(now, Limits::of(&n.policy), |v: &news::News| {
        Some(Part::of(&news::List { items: &v.world }, None))
    });
    assert_eq!(list.state, State::Fresh);
    assert_eq!(list.value.unwrap()["items"].as_array().unwrap().len(), 15);

    // Market rows age by their own limits: 7 h later the USD and gold rows
    // are stale (6 h), petrol is still fresh (8 days).
    let later = now + jiff::SignedDuration::from_hours(7);
    let m = slots.markets.as_ref().unwrap().snapshot_at(later);
    let usd = m.part(later, markets::USD_GOLD, |v: &markets::Markets| {
        v.usd.as_ref().map(|r| Part::of(r, Some(r.fetched_at)))
    });
    let fuel = m.part(later, markets::FUEL, |v: &markets::Markets| {
        v.fuel.as_ref().map(|r| Part::of(r, Some(r.fetched_at)))
    });
    assert_eq!((usd.state, fuel.state), (State::Stale, State::Fresh));
    assert_eq!(usd.value.unwrap()["sell"], 26290);
    // The almanac expires at the next local midnight (its `expires_at`).
    let a = slots
        .almanac
        .as_ref()
        .unwrap()
        .snapshot_at(ts("2026-12-17T17:00:00Z"));
    assert_eq!(a.state, State::Expired);
    assert!(a.value.is_none(), "yesterday's almanac is withheld");
    // Weather: stale after 60 min; the air block by its own 90 min.
    let t = ts("2026-12-17T04:20:00Z");
    let w = slots.weather.as_ref().unwrap().snapshot_at(t);
    let air = w.part(t, weather::AIR, |v| {
        v.air.as_ref().map(|a| Part::of(a, Some(a.generated_at)))
    });
    assert_eq!((w.state, air.state), (State::Stale, State::Fresh));
}

#[test]
fn every_seed_file_reads_as_its_value_type() {
    let store = Store::new(&repo().join("tests/fixtures/seed/fresh"));
    let mut ids = Vec::new();
    macro_rules! check {
        ($id:expr, $t:ty) => {{
            let saved = store
                .load::<$t>($id)
                .unwrap_or_else(|| panic!("seed {}: missing or not a {}", $id, stringify!($t)));
            assert!(saved.as_of <= ts(NOW));
            ids.push($id);
        }};
    }
    check!(sources::almanac::ID, sources::almanac::Almanac);
    check!(sources::holidays::ID, sources::holidays::Holidays);
    check!(sources::weather::ID, sources::weather::WeatherFile);
    check!(sources::markets::ID, sources::markets::Markets);
    check!(sources::dudinh::ID, sources::dudinh::DuDinh);
    check!(sources::news::ID, sources::news::News);
    assert_eq!(ids.len(), 6);
}
