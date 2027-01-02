//! The two drawings of the scene as the pages print them, no pure black in
//! them, the constellations of the night, and the night actors in their
//! inert template.

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use qdash::state::{AppState, Hooks};
use qdash_data::clock::{SystemClock, Zone};
use qdash_data::http::{Http, HttpOptions};
use qdash_data::hub::Hub;
use qdash_data::store::Store;
use qplat_web::ops::LoadTime;
use qplat_web::security::CspReports;
use tower::ServiceExt;

const EXAMPLE: &str = include_str!("../../../config/example/qdash.toml");

fn app() -> Router {
    let config = Arc::new(
        qdash_config::load_str(EXAMPLE, "qdash.toml")
            .expect("config loads")
            .config,
    );
    let hub = Hub::new(
        SystemClock::shared(),
        Http::new(HttpOptions::default()),
        Store::new(&std::env::temp_dir().join("qdash-night-test-no-dir/none")),
        Zone::from_minutes(config.utc_offset_minutes()),
    );
    let assets = qdash::assets::load().expect("assets");
    let state = AppState::new(config, assets, hub, Hooks::default(), false).expect("state");
    qdash::routes::router(state, LoadTime::default(), CspReports::default())
}

async fn get(app: &Router, path: &str) -> (StatusCode, String) {
    let response = app
        .clone()
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), 1 << 22).await.unwrap();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

fn at(body: &str, needle: &str) -> usize {
    body.find(needle)
        .unwrap_or_else(|| panic!("{needle:?} not in the page"))
}

#[tokio::test]
async fn every_page_has_both_drawings_and_the_constellations() {
    let app = app();
    for path in ["/", "/en/", "/khong-co-trang-nay"] {
        let (status, body) = get(&app, path).await;
        assert!(
            status == StatusCode::OK || status == StatusCode::NOT_FOUND,
            "{path}: {status}"
        );
        for theme in ["day", "night"] {
            let art = format!("<svg class=\"scene__art scene__art--{theme}\"");
            let start = at(&body, &art);
            let art = &body[start..start + at(&body[start..], "</svg>")];
            // nothing left unrendered: a template mark, a colour's or an id's name
            for mark in ["{{", "}}", "$", "@"] {
                assert!(!art.contains(mark), "{path}, {theme}: {mark}");
            }
            // OLED: never pure black
            let lower = art.to_ascii_lowercase();
            for black in ["#000\"", "#000)", "#000000", "black"] {
                assert!(!lower.contains(black), "{path}, {theme}: {black}");
            }
        }
        for name in ["dipper", "cass", "orion", "scorpio"] {
            let class = format!("class=\"sao sao--{name}\"");
            assert_eq!(body.matches(&class).count(), 1, "{path}: {name}");
        }
    }
}

#[tokio::test]
async fn the_night_actors_wait_in_their_template() {
    let (_, body) = get(&app(), "/").await;
    let start = at(&body, "<template id=\"qd-actors-night\">");
    let end = start + at(&body[start..], "</template>");
    let actors = &body[start..end];
    for class in [
        "na--fish",
        "na--ripple",
        "na--duck",
        "na--star",
        "na--flies",
    ] {
        assert_eq!(
            actors
                .matches(&format!("<svg class=\"na {class}\""))
                .count(),
            1,
            "{class}"
        );
    }
    assert_eq!(actors.matches("aria-hidden=\"true\"").count(), 5);
}
