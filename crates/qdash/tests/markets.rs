//! The markets group (R1-12): `/api/markets?lang=` text (money format
//! `26.290 ₫` / `26,290 VND`, gold in millions, change and its basis, the
//! Đu đỉnh age class), each row aged by its own limits, and the page: the
//! first-screen strip and the prices card print one live node per row, an
//! expired row shows "—" with its source link, and the Đu đỉnh card shows
//! its warning in full. Seeded data, a fixed clock; nothing is fetched.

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
use serde_json::Value;
use tower::ServiceExt;

const EXAMPLE: &str = include_str!("../../../config/example/qdash.toml");
/// The seed's instant (`tests/fixtures/seed/fresh`).
const NOW: &str = "2026-12-17T03:12:00Z";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn app(at: &str) -> Router {
    let config: Config = qdash_config::load_str(EXAMPLE, "config/example/qdash.toml")
        .expect("example config loads")
        .config;
    let config = Arc::new(config);
    let hub = Hub::new(
        FakeClock::new(at.parse().unwrap()),
        Http::new(HttpOptions::default()),
        Store::new(&repo().join("tests/fixtures/seed/fresh")),
        qdash_data::clock::Zone::from_minutes(config.utc_offset_minutes()),
    );
    let assets = qdash::assets::load().expect("assets");
    let state = AppState::new(config, assets, hub, Hooks::default(), false).expect("state");
    qdash::routes::router(state, LoadTime::default(), CspReports::default())
}

async fn body(app: &Router, path: &str) -> (StatusCode, Vec<u8>) {
    let response = app
        .clone()
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    (
        status,
        to_bytes(response.into_body(), 1 << 22)
            .await
            .unwrap()
            .to_vec(),
    )
}

async fn json(app: &Router, path: &str) -> Value {
    let (status, bytes) = body(app, path).await;
    assert_eq!(status, StatusCode::OK, "{path}");
    serde_json::from_slice(&bytes).expect("json")
}

async fn html(app: &Router, path: &str) -> String {
    let (status, bytes) = body(app, path).await;
    assert_eq!(status, StatusCode::OK, "{path}");
    String::from_utf8(bytes).expect("utf-8")
}

#[tokio::test]
async fn text_in_both_languages() {
    let app = app(NOW);
    let vi = json(&app, "/api/markets?lang=vi").await;
    assert_eq!(vi["usd"]["text"]["sell"], "26.290 ₫");
    assert_eq!(vi["usd"]["text"]["buy"], "mua 25.880 ₫");
    // the change over the chart's 30 days, beside the day's
    assert_eq!(vi["usd"]["text"]["t_up"], "▲ 0,7%");
    assert_eq!(vi["usd"]["text"]["t_basis"], "từ 17/11");
    assert_eq!(vi["usd"]["text"]["up"], "▲ 30 ₫");
    assert_eq!(vi["usd"]["text"]["basis"], "từ đầu ngày");
    assert_eq!(vi["gold"]["text"]["sell"], "135,5 tr ₫");
    assert_eq!(vi["gold"]["text"]["strip"], "135,5 tr");
    assert_eq!(vi["fuel"]["text"]["sell"], "21.030 ₫");
    assert_eq!(vi["fuel"]["text"]["down"], "▼ 690 ₫");
    assert_eq!(vi["fuel"]["text"]["t_down"], "▼ 1,5%");
    assert_eq!(vi["fuel"]["text"]["buy"], "kỳ 11/12");
    assert_eq!(vi["fuel"]["text"]["basis"], "so với kỳ 11/12");
    assert_eq!(vi["dudinh"]["text"]["latest"], "Mới nhất · 1 giờ trước");
    assert_eq!(vi["dudinh"]["text"]["age_class"], "h12");
    assert_eq!(vi["dudinh"]["text"]["vid"], "qdTestVid01");
    let en = json(&app, "/api/markets?lang=en").await;
    assert_eq!(en["usd"]["text"]["sell"], "26,290 VND");
    assert_eq!(en["gold"]["text"]["sell"], "135.5M VND");
    assert_eq!(en["dudinh"]["text"]["latest"], "Latest · 1 hour ago");
}

#[tokio::test]
async fn rows_age_alone_and_an_expired_row_has_no_text() {
    // four days on: USD and gold are past 72 h, petrol (8 days) is fresh,
    // Đu đỉnh never expires
    let later = app("2026-12-21T03:12:00Z");
    let v = json(&later, "/api/markets?lang=vi").await;
    for row in ["usd", "gold"] {
        assert_eq!(v[row]["state"], "expired", "{row}");
        assert!(v[row]["value"].is_null(), "{row}");
        assert_eq!(v[row]["text"], serde_json::json!({}), "{row}");
    }
    assert_eq!(v["fuel"]["state"], "fresh");
    assert_eq!(v["dudinh"]["state"], "stale");
    assert_eq!(v["dudinh"]["value"]["age_class"], "older");
    // seven hours on: USD and gold stale, petrol fresh
    let v = json(&app("2026-12-17T10:12:00Z"), "/api/markets").await;
    assert_eq!(
        [&v["usd"]["state"], &v["gold"]["state"], &v["fuel"]["state"]],
        ["stale", "stale", "fresh"]
    );
}

#[tokio::test]
async fn page_prints_the_strip_the_card_and_the_dudinh_card() {
    let page = html(&app(NOW), "/").await;
    let strip = page.find("class=\"pstrip").expect("strip");
    let door = page.find("class=\"door\"").expect("door");
    assert!(strip < door, "the strip comes before the front door");
    // one node in the strip, one in the card, one in the card's age line, where
    // gold is as old as the dollar and so has no words of its own
    for src in ["markets.usd", "markets.gold", "markets.fuel"] {
        assert_eq!(
            page.matches(&format!("data-qd-src=\"{src}\" data-state=\"fresh\""))
                .count(),
            3,
            "{src}"
        );
    }
    assert!(page.contains("data-qd-twin=\"markets.usd\" data-same-age>"));
    assert!(page.contains(">26.290 ₫<"));
    assert!(page.contains(">135,5 tr ₫<"));
    assert!(page.contains("Chỉ để tham khảo, không phải lời khuyên đầu tư."));
    assert!(page.contains(
        "data-qd=\"dudinh\" data-qd-src=\"dudinh\" data-state=\"fresh\" data-age=\"h12\""
    ));
    assert!(page.contains("Mới nhất · 1 giờ trước"));
    // the ticker frame is a placeholder until it nears the viewport
    assert!(page.contains("data-qd=\"embed\" data-size=\"ticker\""));
    let en = html(&app(NOW), "/en/").await;
    assert!(en.contains(">26,290 VND<"));
    assert!(en.contains("For reference only, not investment advice."));
}

#[tokio::test]
async fn an_expired_row_shows_a_dash_and_its_source_link() {
    let page = html(&app("2026-12-21T03:12:00Z"), "/").await;
    let at = page
        .find("<li class=\"prow\" data-qd-src=\"markets.usd\" data-state=\"expired\"")
        .expect("expired USD row");
    let row = &page[at..at + page[at..].find("</li>").unwrap()];
    assert!(row.contains("<span aria-hidden=\"true\">—</span>"));
    assert!(row.contains("href=\"https://www.vietcombank.com.vn/"));
    assert!(row.contains("Nguồn: Vietcombank"));
    assert!(page.contains("data-qd-src=\"markets.fuel\" data-state=\"fresh\""));
}

/// The price opens its 30-day chart without a script: a button, a popover, a
/// line drawn by the server and the exact price of each day.
#[tokio::test]
async fn a_price_opens_its_chart() {
    let page = html(&app(NOW), "/").await;
    for key in ["usd", "gold", "fuel"] {
        assert_eq!(
            page.matches(&format!("popovertarget=\"ph-{key}\"")).count(),
            1,
            "{key}"
        );
        assert_eq!(page.matches(&format!("id=\"ph-{key}\"")).count(), 1);
    }
    assert_eq!(page.matches("<polyline class=\"ph__line\"").count(), 3);
    let fuel = &page[page.find("id=\"ph-fuel\"").unwrap()..].replace('\u{a0}', " ");
    assert!(fuel.contains("E10 RON 95-III"));
    assert!(fuel.contains("20.530 ₫"));
    assert!(fuel.contains("E5 RON 92"));
    assert!(fuel.contains("19.880 ₫"));
}

/// The petrol price wears its label for 24 hours after the ministry's change
/// (11/12 15:10 in the seed), and never without a change.
#[tokio::test]
async fn a_new_petrol_price_is_marked_for_a_day() {
    let new = |at: &'static str| async move {
        json(&app(at), "/api/markets?lang=vi").await["fuel"]["text"]["new"].clone()
    };
    assert_eq!(new("2026-12-11T09:00:00Z").await, "Vừa điều chỉnh");
    assert_eq!(new("2026-12-12T08:09:00Z").await, "Vừa điều chỉnh");
    for late in ["2026-12-12T08:11:00Z", NOW] {
        let text = new(late).await;
        assert!(text.is_null() || text == "", "{late}: {text}");
    }
}
