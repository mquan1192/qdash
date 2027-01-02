//! `GET /api/today` (R1-09, R1-PLAN § 9 "/api/today"): the exact top-level
//! shape with the computed blocks `lunar`, `sun`, `moon` and `season`;
//! with every source down those blocks are still there and each envelope
//! has its own state; the seeded answer's words (`?lang=`), the countdown
//! that always reaches Tết, and the time-shifted states of the R1-PLAN § 5
//! table (weather stale, weather and air expired, the almanac expired after
//! local midnight). Sources never fetch here.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::Request;
use qdash::state::{AppState, Hooks};
use qdash_config::Config;
use qdash_data::clock::{FakeClock, SharedClock};
use qdash_data::http::{Http, HttpOptions};
use qdash_data::hub::Hub;
use qdash_data::store::Store;
use qplat_web::ops::LoadTime;
use qplat_web::security::CspReports;
use serde_json::Value;
use tower::ServiceExt;

const EXAMPLE: &str = include_str!("../../../config/example/qdash.toml");
/// The test clock of the seed: 10:12 in Ho Chi Minh City.
const NOW: &str = "2026-12-17T03:12:00Z";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn app(clock: SharedClock, data_dir: &Path) -> Router {
    let config: Config = qdash_config::load_str(EXAMPLE, "config/example/qdash.toml")
        .expect("example config loads")
        .config;
    let config = Arc::new(config);
    let hub = Hub::new(
        clock,
        Http::new(HttpOptions::default()),
        Store::new(data_dir),
        qdash_data::clock::Zone::from_minutes(config.utc_offset_minutes()),
    );
    let assets = qdash::assets::load().expect("assets");
    let state = AppState::new(config, assets, hub, Hooks::default(), false).expect("state");
    qdash::routes::router(state, LoadTime::default(), CspReports::default())
}

/// The answer at `at`, from the seed (`Some("fresh")`) or no data at all.
async fn today(at: &str, seed: Option<&str>, query: &str) -> Value {
    let dir = match seed {
        Some(name) => repo().join("tests/fixtures/seed").join(name),
        None => std::env::temp_dir().join("qdash-today-api-test-no-dir/none"),
    };
    let app = app(FakeClock::new(at.parse().unwrap()), &dir);
    let response = app
        .oneshot(
            Request::get(format!("/api/today{query}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(response.status().is_success());
    let body = to_bytes(response.into_body(), 1 << 22).await.unwrap();
    serde_json::from_slice(&body).expect("JSON")
}

fn keys(v: &Value) -> BTreeSet<&str> {
    v.as_object()
        .expect("object")
        .keys()
        .map(String::as_str)
        .collect()
}

fn set<'a>(names: &[&'a str]) -> BTreeSet<&'a str> {
    names.iter().copied().collect()
}

const ENVELOPES: [&str; 4] = ["almanac", "weather", "air", "holidays"];

/// The computed blocks: their keys, value ranges and `from`.
fn computed_blocks(t: &Value) {
    let lunar = &t["lunar"];
    assert_eq!(
        keys(lunar),
        set(&["day", "month", "leap", "year_name", "solar_term", "from"])
    );
    let day = lunar["day"].as_u64().unwrap();
    let month = lunar["month"].as_u64().unwrap();
    assert!((1..=30).contains(&day) && (1..=12).contains(&month));
    assert!(lunar["leap"].is_boolean());
    assert!(!lunar["year_name"].as_str().unwrap().is_empty());
    assert!(!lunar["solar_term"].as_str().unwrap().is_empty());
    assert_eq!(lunar["from"], "computed");

    let sun = &t["sun"];
    assert_eq!(
        keys(sun),
        set(&["sunrise", "sunset", "sky", "theme_auto", "from"])
    );
    let rise: jiff::Timestamp = sun["sunrise"].as_str().unwrap().parse().unwrap();
    let set_at: jiff::Timestamp = sun["sunset"].as_str().unwrap().parse().unwrap();
    assert!(rise < set_at);
    assert!(["light", "dark"].contains(&sun["theme_auto"].as_str().unwrap()));
    assert!(["feed", "computed"].contains(&sun["from"].as_str().unwrap()));

    let moon = &t["moon"];
    assert_eq!(
        keys(moon),
        set(&["phase", "illumination", "age_days", "from"])
    );
    let lit = moon["illumination"].as_f64().unwrap();
    assert!((0.0..=1.0).contains(&lit));
    assert!((0.0..30.0).contains(&moon["age_days"].as_f64().unwrap()));
    assert_eq!(moon["from"], "computed");

    assert_eq!(keys(&t["season"]), set(&["key", "from"]));
    assert!(["dry", "rainy"].contains(&t["season"]["key"].as_str().unwrap()));
}

#[tokio::test]
async fn shape_is_the_seam_with_the_computed_blocks() {
    for (seed, query) in [(None, ""), (Some("fresh"), ""), (Some("fresh"), "?lang=en")] {
        let t = today(NOW, seed, query).await;
        assert_eq!(
            keys(&t),
            set(&[
                "schema",
                "generated_at",
                "date",
                "utc_offset",
                "lunar",
                "sun",
                "moon",
                "season",
                "almanac",
                "weather",
                "air",
                "holidays",
            ]),
            "{seed:?} {query}"
        );
        assert_eq!(t["schema"], 1);
        assert_eq!(t["date"], "2026-12-17");
        assert_eq!(t["utc_offset"], "+07:00");
        computed_blocks(&t);
        // the computed facts moved out of the almanac value
        assert!(t["almanac"]["value"].get("solar_term").is_none());
    }
}

#[tokio::test]
async fn every_source_down_still_has_the_lunar_date_and_sun_times() {
    let t = today(NOW, None, "?lang=vi").await;
    for name in ENVELOPES {
        assert_eq!(t[name]["state"], "pending", "{name}");
        assert!(t[name]["value"].is_null(), "{name}");
    }
    // 17/12/2026 is lunar 9/11 Bính Ngọ, in Đại tuyết; sun times computed
    assert_eq!(t["lunar"]["day"], 9);
    assert_eq!(t["lunar"]["month"], 11);
    assert_eq!(t["lunar"]["year_name"], "Bính Ngọ");
    assert_eq!(t["lunar"]["solar_term"], "dai-tuyet");
    assert_eq!(t["sun"]["from"], "computed");
    assert_eq!(t["sun"]["sky"], "day");
    assert_eq!(t["season"]["key"], "dry");
}

#[tokio::test]
async fn seeded_answer_has_words_and_feed_sun_times() {
    let t = today(NOW, Some("fresh"), "?lang=vi").await;
    for name in ENVELOPES {
        assert_eq!(t[name]["state"], "fresh", "{name}");
    }
    let alm = &t["almanac"]["text"];
    assert_eq!(alm["q"], "hoang-dao");
    assert!(!alm["quality"].as_str().unwrap().is_empty());
    assert!(alm["good_for"].as_str().unwrap().contains("Xuất hành"));
    assert!(!alm["avoid"].as_str().unwrap().is_empty());
    let wx = &t["weather"]["text"];
    assert_eq!(wx["temp"], "29°");
    assert_eq!(wx["sky_key"], "partly-day");
    assert_eq!(t["air"]["text"]["aqi_key"], "moderate");
    // the four tiles and the line under the weather now (02/01/2027)
    let air = &t["air"]["text"];
    assert_eq!(
        ["aqi", "aqi_word", "uv", "uv_max"].map(|k| air[k].as_str().unwrap()),
        ["74", "Trung bình", "6", "cao nhất 9"]
    );
    assert_eq!(wx["humidity"], "66%");
    assert_eq!(wx["wind"], "9 km/h");
    assert_eq!(wx["range"], "24° đến 32° · cảm giác 32°");
    // the fresh feed's times win over the computed ones
    assert_eq!(t["sun"]["from"], "feed");
    assert_eq!(t["sun"]["sunrise"], "2026-12-16T23:05:00Z");
    assert_eq!(t["sun"]["sunset"], "2026-12-17T10:34:00Z");
    // the rain columns (owner, 21/12/2026 20:30): the seed's next six
    // hours, 0.1 to 0.4 mm, peak at 15:00 (the sixth column), and the
    // sentence over them
    assert_eq!(wx["strip_say"], "Có mưa");
    assert_eq!(wx["strip_in"], "trong 6 giờ tới");
    assert_eq!(wx["strip_hint"], "nhiều nhất 0,4 mm lúc 15h");
    assert_eq!(wx["strip_dry"], "0");
    assert_eq!(wx["strip_top"], "5");
    let col = |k: &str| wx[k].as_str().unwrap().to_owned();
    assert_eq!(
        ["hr_v0", "hr_v1", "hr_v2", "hr_v3", "hr_v4", "hr_v5"].map(col),
        ["0,1", "0,1", "0,1", "0,2", "0,3", "0,4"]
    );
    assert_eq!(
        ["hr_h0", "hr_h1", "hr_h5"].map(col),
        ["Bây giờ", "11h", "15h"]
    );
    assert_eq!(
        ["hr_l0", "hr_l3", "hr_l4", "hr_l5"].map(col),
        ["1", "2", "2", "3"]
    );
    // English words for the same day; Hợp and Kỵ stay Vietnamese
    let en = today(NOW, Some("fresh"), "?lang=en").await;
    assert_eq!(en["weather"]["text"]["strip_say"], "Rain");
    assert_eq!(
        en["weather"]["text"]["strip_hint"],
        "at most 0.4 mm at 15:00"
    );
    assert_ne!(en["weather"]["text"]["sky"], wx["sky"]);
    assert_eq!(en["almanac"]["text"]["good_for"], alm["good_for"]);
}

#[tokio::test]
async fn countdown_is_sorted_and_always_reaches_tet() {
    let t = today(NOW, Some("fresh"), "?lang=vi").await;
    let list = t["holidays"]["value"]["upcoming"].as_array().unwrap();
    assert!(!list.is_empty() && list.len() <= 3, "{list:?}");
    let mut last = 0;
    let mut ids = BTreeSet::new();
    for item in list {
        assert_eq!(
            keys(item),
            set(&["id", "date", "days_left", "name", "from"]),
            "{item}"
        );
        let left = item["days_left"].as_u64().unwrap();
        assert!(left >= last, "sorted: {list:?}");
        last = left;
        assert!(ids.insert(item["id"].as_str().unwrap()), "one row per id");
        assert!(["holiday", "occasion"].contains(&item["from"].as_str().unwrap()));
    }
    // Tết Đinh Mùi (6/2/2027) is in the list although three days come sooner
    let tet = list.last().unwrap();
    assert_eq!(tet["date"], "2027-02-06");
    assert_eq!(tet["days_left"], 51);
    // Tết has its own tile; the two days beside it are the next two others
    let text = &t["holidays"]["text"];
    assert_eq!(text["tet_n"], "51");
    assert_eq!(text["tet_say"], "ngày nữa đến Tết");
    assert_eq!(text["tet_date"], "Mùng 1 là 06/02");
    assert_eq!(text["c0_date"], "22/12");
    assert_eq!(text["c0_left"], "còn 5 ngày");
    assert_eq!(text["c1_date"], "25/12");
    assert_ne!(text["c1"], text["tet"]);
    // 1/2/2027, five days before Tết: Tết is still there, only once
    let t = today("2027-02-01T03:00:00Z", Some("fresh"), "").await;
    let list = t["holidays"]["value"]["upcoming"].as_array().unwrap();
    let tets: Vec<_> = list.iter().filter(|i| i["date"] == "2027-02-06").collect();
    assert_eq!(tets.len(), 1, "{list:?}");
    assert_eq!(tets[0]["days_left"], 5);
    // the day itself: words without a number
    let t = today("2027-02-06T03:00:00Z", Some("fresh"), "?lang=vi").await;
    assert_eq!(t["holidays"]["text"]["tet_n"], "");
    assert_eq!(t["holidays"]["text"]["tet_say"], "Hôm nay là Tết");
}

#[tokio::test]
async fn states_follow_the_clock_per_block() {
    // 12:20 local: weather and air older than their stale limits
    let t = today("2026-12-17T05:20:00Z", Some("fresh"), "?lang=vi").await;
    assert_eq!(t["almanac"]["state"], "fresh");
    assert_eq!(t["weather"]["state"], "stale");
    assert_eq!(t["air"]["state"], "stale");
    assert_eq!(t["sun"]["from"], "computed");
    assert!(t["weather"]["text"]["temp"].is_string());
    // 16:30 local: weather and air expired, no value, no words
    let t = today("2026-12-17T09:30:00Z", Some("fresh"), "?lang=vi").await;
    assert_eq!(t["almanac"]["state"], "fresh");
    for name in ["weather", "air"] {
        assert_eq!(t[name]["state"], "expired", "{name}");
        assert!(t[name]["value"].is_null(), "{name}");
    }
    computed_blocks(&t);
    // 00:30 local on 18/12: yesterday's almanac has expired; the lunar date moved on
    let t = today("2026-12-17T17:30:00Z", Some("fresh"), "?lang=vi").await;
    assert_eq!(t["date"], "2026-12-18");
    assert_eq!(t["almanac"]["state"], "expired");
    assert!(t["almanac"]["value"].is_null());
    assert_eq!(t["lunar"]["day"], 10);
    assert_eq!(t["holidays"]["state"], "fresh");
}
