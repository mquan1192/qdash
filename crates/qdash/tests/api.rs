//! The four `/api/*` routes of R1 (R1-01 seams): shapes, `pending`
//! envelopes without data, the attribution from config credits, `text`
//! only with `?lang=`, the calendar's range, and seeded values read from a
//! data directory (the path of the `QDASH_TEST_SOURCES` hook). Checks and
//! sources never fetch here.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use qdash::state::{AppState, Hooks};
use qdash_config::Config;
use qdash_data::clock::{FakeClock, SharedClock, SystemClock, Zone};
use qdash_data::http::{Http, HttpOptions};
use qdash_data::hub::Hub;
use qdash_data::store::Store;
use qplat_web::ops::LoadTime;
use qplat_web::security::CspReports;
use serde_json::Value;
use tower::ServiceExt;

const EXAMPLE: &str = include_str!("../../../config/example/qdash.toml");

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
        Zone::from_minutes(config.utc_offset_minutes()),
    );
    let assets = qdash::assets::load().expect("assets");
    let state = AppState::new(config, assets, hub, Hooks::default(), false).expect("state");
    qdash::routes::router(state, LoadTime::default(), CspReports::default())
}

fn empty_app() -> Router {
    app(
        SystemClock::shared(),
        &std::env::temp_dir().join("qdash-api-test-no-dir/none"),
    )
}

fn seeded_app() -> Router {
    let clock = FakeClock::new("2026-12-17T03:12:00Z".parse().unwrap());
    app(clock, &repo().join("tests/fixtures/seed/fresh"))
}

async fn get(app: &Router, path: &str) -> (StatusCode, Option<String>, Value) {
    let response = app
        .clone()
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let cache = response
        .headers()
        .get("cache-control")
        .map(|v| v.to_str().unwrap().to_owned());
    let body = to_bytes(response.into_body(), 1 << 22).await.unwrap();
    let value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    (status, cache, value)
}

fn keys(v: &Value) -> BTreeSet<&str> {
    v.as_object().unwrap().keys().map(String::as_str).collect()
}

const ENVELOPE: [&str; 7] = [
    "state",
    "as_of",
    "age_s",
    "checked_at",
    "stale_after_s",
    "expire_after_s",
    "value",
];

/// Every envelope of an answer, by key.
fn envelopes<'a>(answer: &'a Value, names: &[&'a str]) -> Vec<(&'a str, &'a Value)> {
    names.iter().map(|n| (*n, &answer[*n])).collect()
}

const ROUTES: [(&str, &[&str]); 3] = [
    ("/api/today", &["almanac", "weather", "air", "holidays"]),
    ("/api/markets", &["usd", "gold", "fuel", "dudinh"]),
    ("/api/news", &["domestic", "world"]),
];

#[tokio::test]
async fn new_routes_answer_pending_envelopes_without_data() {
    let app = empty_app();
    for (path, names) in ROUTES {
        let (status, cache, v) = get(&app, path).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert_eq!(cache.as_deref(), Some("no-store"), "{path}");
        assert_eq!(v["schema"], 1, "{path}");
        assert!(v["generated_at"].as_str().unwrap().ends_with('Z'), "{path}");
        for (name, env) in envelopes(&v, names) {
            assert_eq!(env["state"], "pending", "{path} {name}");
            assert!(env["value"].is_null(), "{path} {name}");
            assert!(
                env.get("text").is_none(),
                "{path} {name}: text without ?lang="
            );
            // `source` only where the config credits one (not holidays).
            let mut got = keys(env);
            got.remove("source");
            assert_eq!(got, ENVELOPE.into_iter().collect(), "{path} {name}");
        }
    }
    let (_, _, today) = get(&app, "/api/today").await;
    assert_eq!(today["utc_offset"], "+07:00");
    assert_eq!(today["date"].as_str().unwrap().len(), 10);
}

#[tokio::test]
async fn attribution_comes_from_config_credits_per_part() {
    let app = empty_app();
    let (_, _, m) = get(&app, "/api/markets").await;
    assert_eq!(m["usd"]["source"]["name"], "Vietcombank");
    assert_eq!(m["gold"]["source"]["name"], "PNJ");
    assert!(
        m["fuel"]["source"]["url"]
            .as_str()
            .unwrap()
            .starts_with("https://")
    );
    let (_, _, t) = get(&app, "/api/today").await;
    // The air part has no credit of its own: the source's credit applies.
    assert_eq!(t["air"]["source"], t["weather"]["source"]);
    assert_eq!(t["weather"]["source"]["name"], "Open-Meteo.com");
}

#[tokio::test]
async fn text_comes_only_with_a_known_lang() {
    let app = empty_app();
    for (path, names) in ROUTES {
        for (query, has) in [("?lang=vi", true), ("?lang=en", true), ("?lang=fr", false)] {
            let (_, _, v) = get(&app, &format!("{path}{query}")).await;
            for (name, env) in envelopes(&v, names) {
                assert_eq!(env.get("text").is_some(), has, "{path}{query} {name}");
            }
        }
    }
}

#[tokio::test]
async fn calendar_answers_months_in_range_only() {
    let app = empty_app();
    let (status, _, v) = get(&app, "/api/calendar/2027-02").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["schema"], 1);
    assert_eq!(v["month"], "2027-02");
    assert!(v["days"].is_array());
    for bad in ["1899-12", "2101-01", "2027-13", "2027-2", "x"] {
        let (status, cache, _) = get(&app, &format!("/api/calendar/{bad}")).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{bad}");
        assert_eq!(cache.as_deref(), Some("no-store"), "{bad}");
    }
}

#[tokio::test]
async fn seeded_values_are_served_without_a_fetch() {
    let app = seeded_app();
    let (_, _, t) = get(&app, "/api/today?lang=vi").await;
    assert_eq!(t["date"], "2026-12-17");
    assert_eq!(t["almanac"]["state"], "fresh");
    assert_eq!(t["almanac"]["value"]["quality"], "hoang-dao");
    assert!(t["almanac"]["value"].get("solar_term").is_none());
    assert_eq!(t["weather"]["state"], "fresh");
    assert_eq!(t["weather"]["value"]["now"]["sky"], "partly-cloudy");
    assert!(t["weather"]["value"].get("air").is_none());
    assert!(t["air"]["value"]["aqi"].is_number());
    assert!(t["text"].is_null());
    assert!(t["almanac"]["text"].is_object());

    let (_, _, m) = get(&app, "/api/markets").await;
    for row in ["usd", "gold", "fuel"] {
        assert_eq!(m[row]["state"], "fresh", "{row}");
    }
    assert_eq!(m["usd"]["value"]["sell"], 26290);
    // Rows age by their own limits: petrol is fresh for 8 days.
    assert_eq!(m["fuel"]["stale_after_s"], 8 * 86_400);
    assert_eq!(m["usd"]["stale_after_s"], 6 * 3600);
    assert_eq!(m["dudinh"]["value"]["age_class"], "h12");

    let (_, _, n) = get(&app, "/api/news").await;
    assert_eq!(n["domestic"]["state"], "fresh");
    assert!(
        !n["domestic"]["value"]["items"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(n["world"]["value"]["items"].is_array());
}

/// `/api/sources`: one line for a monitor; states and kinds of error only.
#[tokio::test]
async fn sources_say_how_they_stand() {
    let ids = [
        "almanac", "holidays", "weather", "markets", "dudinh", "news",
    ];
    let (status, cache, v) = get(&seeded_app(), "/api/sources").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cache.as_deref(), Some("no-store"));
    let want = ["disk_ok", "generated_at", "ok", "schema", "sources"];
    assert_eq!(keys(&v), want.into());
    assert_eq!((&v["ok"], &v["disk_ok"]), (&true.into(), &true.into()));
    let list = v["sources"].as_array().unwrap();
    let mut got: Vec<&str> = list.iter().map(|s| s["id"].as_str().unwrap()).collect();
    got.sort_unstable();
    let mut want = ids.to_vec();
    want.sort_unstable();
    assert_eq!(got, want);
    // nothing of the values or the addresses
    let text = v.to_string();
    assert!(!text.contains("http") && !text.contains("26290"), "{text}");
    // no data at all is worth an alarm
    let (_, _, v) = get(&empty_app(), "/api/sources").await;
    assert_eq!(v["ok"], false, "{v}");
}

#[tokio::test]
async fn robots_txt_is_always_answered() {
    let response = empty_app()
        .oneshot(Request::get("/robots.txt").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response.headers()["content-type"]
            .to_str()
            .unwrap()
            .starts_with("text/plain")
    );
    let body = to_bytes(response.into_body(), 1 << 12).await.unwrap();
    assert_eq!(&body[..], b"User-agent: *\nDisallow: /api/\n");
}
