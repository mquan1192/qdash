//! The rain card (R1-11; contract B3, B3a): the summary from the seeded
//! weather value (six-hour sentence, peak, three days, hourly bars, one
//! screen-reader sentence) in both languages, the Windy placeholder with the
//! contract URL, four sandbox tokens and a title, the kit's states by the
//! clock, and the two parts independent of each other. Seeded data, a fixed
//! clock; nothing is fetched.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use qdash::state::{AppState, Hooks};
use qdash_config::Config;
use qdash_data::clock::FakeClock;
use qdash_data::http::{Http, HttpOptions};
use qdash_data::hub::Hub;
use qdash_data::store::Store;
use qplat_web::ops::LoadTime;
use qplat_web::security::CspReports;
use tower::ServiceExt;

const EXAMPLE: &str = include_str!("../../../config/example/qdash.toml");
/// The seed's instant (`tests/fixtures/seed/fresh`).
const NOW: &str = "2026-12-17T03:12:00Z";
/// Contract B3, as the example config gives it.
const WINDY: &str = "https://embed.windy.com/embed2.html?lat=10.7769&#38;lon=106.7009&#38;zoom=8&#38;level=surface&#38;overlay=rain&#38;product=ecmwf&#38;metricWind=km%2Fh&#38;metricTemp=%C2%B0C";
const SANDBOX: &str = "allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn app_with(toml: &str, at: &str, seed: &str) -> Router {
    let config: Config = qdash_config::load_str(toml, "config/example/qdash.toml")
        .expect("config loads")
        .config;
    let config = Arc::new(config);
    let hub = Hub::new(
        FakeClock::new(at.parse().unwrap()),
        Http::new(HttpOptions::default()),
        Store::new(&repo().join(seed)),
        qdash_data::clock::Zone::from_minutes(config.utc_offset_minutes()),
    );
    let assets = qdash::assets::load().expect("assets");
    let state = AppState::new(config, assets, hub, Hooks::default(), false).expect("state");
    qdash::routes::router(state, LoadTime::default(), CspReports::default())
}

fn app(at: &str) -> Router {
    app_with(EXAMPLE, at, "tests/fixtures/seed/fresh")
}

async fn html(app: &Router, path: &str) -> String {
    let response = app
        .clone()
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK, "{path}");
    let bytes = to_bytes(response.into_body(), 1 << 22).await.unwrap();
    String::from_utf8(bytes.to_vec()).expect("utf-8")
}

/// The rain card's markup (from `<article class="card rain"` to its end).
fn card(page: &str) -> &str {
    let start = page
        .find(r#"<article class="card rain""#)
        .expect("rain card");
    let end = page[start..].find("</article>").expect("card end") + start;
    &page[start..end]
}

fn slot<'a>(card: &'a str, key: &str) -> &'a str {
    let mark = format!(r#"data-qd-text="{key}">"#);
    let start = card.find(&mark).unwrap_or_else(|| panic!("{key}")) + mark.len();
    let end = card[start..].find('<').unwrap() + start;
    &card[start..end]
}

#[tokio::test]
async fn summary_in_both_languages() {
    let app = app(NOW);
    let vi = html(&app, "/").await;
    let c = card(&vi);
    assert!(c.contains("Dự báo mưa TP.HCM"), "title");
    assert!(c.contains(r#"data-qd-src="weather" data-state="fresh""#));
    // the seed's next six hours peak at 40 %: "possible"
    assert_eq!(slot(c, "rain_6h"), "Có thể mưa trong 6 giờ tới");
    assert_eq!(slot(c, "rain_level"), "possible");
    assert_eq!(slot(c, "rain_peak"), "Cao nhất 40% lúc 15h");
    assert_eq!(slot(c, "rain_d0"), "Hôm nay");
    assert_eq!(slot(c, "rain_d1"), "Ngày mai");
    assert_eq!(slot(c, "rain_d2"), "Thứ Bảy");
    assert!(slot(c, "rain_d0_t").ends_with('°'));
    assert!(slot(c, "rain_d0_p").starts_with("Mưa "));
    // twelve bars, 10h to 21h local
    assert_eq!(c.matches("<li data-p=").count(), 12);
    assert_eq!(slot(c, "rain_h0"), "10h");
    assert_eq!(slot(c, "rain_h11"), "21h");
    assert_eq!(slot(c, "rain_p5"), "40");
    // 10:12: the first bar is the current hour's, it reads "Bây giờ"
    assert_eq!(slot(c, "rain_now"), "0");
    assert_eq!(c.matches("data-now=").count(), 1);
    assert!(c.contains(r#"data-now="Bây giờ" data-qd-text="rain_h0""#));
    assert!(c.contains(r#"<li data-p="40">"#));
    let sr = slot(c, "rain_sr");
    assert!(
        sr.starts_with("Có thể mưa trong 6 giờ tới. Cao nhất 40% lúc 15h. Hôm nay cao "),
        "{sr}"
    );
    assert!(sr.contains("12 giờ từ 10h: cao nhất 40% lúc 15h"), "{sr}");
    assert!(c.contains("Mở Windy"));
    assert!(c.contains("Nguồn: Open-Meteo.com"));

    let en = html(&app, "/en/").await;
    let c = card(&en);
    assert!(c.contains("Rain forecast, Ho Chi Minh City"));
    assert_eq!(slot(c, "rain_6h"), "Rain possible in the next 6 hours");
    assert_eq!(slot(c, "rain_peak"), "Peak 40% at 15:00");
    assert_eq!(slot(c, "rain_d2"), "Saturday");
    assert!(c.contains(r#"data-now="Now" data-qd-text="rain_h0""#));
    assert!(slot(c, "rain_sr").contains("12 hours from 10:00: peak 40% at 15:00"));
    assert!(c.contains("Open Windy"));
}

#[tokio::test]
async fn windy_placeholder_follows_the_contract() {
    let page = html(&app(NOW), "/").await;
    let c = card(&page);
    assert!(
        c.contains(&format!(r#"data-src="{WINDY}""#)),
        "contract URL"
    );
    assert!(c.contains(&format!(r#"data-sandbox="{SANDBOX}""#)));
    assert!(c.contains(r#"data-title="Bản đồ mưa Windy""#));
    assert!(c.contains(r#"data-size="map""#));
    assert!(c.contains(r#"data-timeout="12000""#));
    assert!(c.contains(r#"href="https://www.windy.com/10.7769/106.7009""#));
    // the frame itself only without script (lazy); the script adds it later
    let frames = c.matches("<iframe").count();
    assert_eq!(frames, 1);
    assert!(c.contains("<noscript><iframe"));
}

#[tokio::test]
async fn states_by_the_clock() {
    // 2 h after the value: stale (badge), still shown
    let page = html(&app("2026-12-17T05:12:00Z"), "/").await;
    let c = card(&page);
    assert!(c.contains(r#"data-qd-src="weather" data-state="stale""#));
    assert_eq!(slot(c, "rain_6h"), "Có thể mưa trong 6 giờ tới");
    // 12:12: "Bây giờ" moves to the third bar (12h)
    assert_eq!(slot(c, "rain_now"), "2");
    assert!(c.contains(r#"data-now="Bây giờ" data-qd-text="rain_h2""#));
    // 7 h after: expired, no value, the message with "Mở Windy"; the map stays
    let page = html(&app("2026-12-17T10:12:00Z"), "/").await;
    let c = card(&page);
    assert!(c.contains(r#"data-qd-src="weather" data-state="expired""#));
    assert_eq!(slot(c, "rain_6h"), "");
    assert_eq!(slot(c, "rain_sr"), "");
    assert!(!c.contains("data-now="), "no bar without a value");
    assert!(c.contains("Dự báo mưa đã cũ, chưa có bản mới."));
    let msg = &c[c.find("live__msg").unwrap()..];
    assert!(msg.contains(r#"href="https://www.windy.com/10.7769/106.7009""#));
    assert!(
        c.contains(r#"data-qd="embed""#),
        "the frame does not depend on the summary"
    );
    // the empty state keeps the same parts: three day boxes, twelve bars
    assert_eq!(c.matches("<li data-p=\"0\">").count(), 12);
    assert_eq!(c.matches("data-qd-text=\"rain_d").count(), 9);
}

#[tokio::test]
async fn no_data_still_shows_the_map() {
    let empty = std::env::temp_dir().join(format!("qdash-rain-{}", std::process::id()));
    std::fs::create_dir_all(&empty).unwrap();
    let app = app_with(EXAMPLE, NOW, empty.to_str().unwrap());
    let page = html(&app, "/").await;
    let c = card(&page);
    assert!(c.contains(r#"data-qd-src="weather" data-state="pending""#));
    assert!(c.contains(r#"data-qd="embed""#));
    let _ = std::fs::remove_dir_all(&empty);
}

#[tokio::test]
async fn no_map_still_shows_the_summary() {
    let start = EXAMPLE
        .find("[[embeds]]\nid = \"rain-map\"")
        .expect("rain-map");
    let end = EXAMPLE[start..].find("\n\n").unwrap() + start;
    let toml = format!("{}{}", &EXAMPLE[..start], &EXAMPLE[end + 2..]);
    let page = html(&app_with(&toml, NOW, "tests/fixtures/seed/fresh"), "/").await;
    let c = card(&page);
    assert!(!c.contains(r#"data-qd="embed""#));
    assert!(!c.contains("Mở Windy"));
    assert_eq!(slot(c, "rain_6h"), "Có thể mưa trong 6 giờ tới");
    assert!(c.contains("Nguồn: Open-Meteo.com"));
}
