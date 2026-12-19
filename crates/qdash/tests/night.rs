//! The night scene v2 (R2-PLAN § 2.1, task R2-04) as the pages print it:
//! three layers in order (sky, far, near), the moon from the real phase
//! with its glow, the Trung thu ring slot, no pure black, and the night
//! actors in their inert template.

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

/// The night drawing: from its first layer to the end of its last one.
fn night(body: &str) -> &str {
    let start = at(
        body,
        "<svg class=\"scene__art scene__art--night sn sn--sky\"",
    );
    let near = start + at(&body[start..], "sn--near");
    let end = near + at(&body[near..], "</svg>") + "</svg>".len();
    &body[start..end]
}

#[tokio::test]
async fn the_night_scene_is_three_layers_with_the_real_moon() {
    let app = app();
    for path in ["/", "/en/", "/khong-co-trang-nay"] {
        let (status, body) = get(&app, path).await;
        assert!(
            status == StatusCode::OK || status == StatusCode::NOT_FOUND,
            "{path}: {status}"
        );
        let art = night(&body);
        let (sky, far, near) = (at(art, "sn--sky"), at(art, "sn--far"), at(art, "sn--near"));
        assert!(sky < far && far < near, "{path}: layer order");
        assert_eq!(art.matches("scene__art--night").count(), 3, "{path}");
        // the server filled the per-request moon; nothing left unrendered
        assert!(!art.contains("{{") && !art.contains("}}"), "{path}");
        let lit = at(art, "<path id=\"qdn-lit\" d=\"") + "<path id=\"qdn-lit\" d=\"".len();
        let d = &art[lit..lit + art[lit..].find('"').unwrap()];
        assert!(
            d.is_empty() || d.starts_with("M860 57"),
            "{path}: lit path {d}"
        );
        let glow = at(art, "fill=\"url(#qdn-halo)\" opacity=\"") + 32;
        let glow: f64 = art[glow..glow + art[glow..].find('"').unwrap()]
            .parse()
            .expect("glow is a number");
        assert!((0.0..=1.0).contains(&glow), "{path}: glow {glow}");
        assert_eq!(d.is_empty(), glow == 0.0, "{path}: no lit part, no glow");
        // the Trung thu ring slot sits on the moon, before its disc
        let ring = at(
            art,
            "<use class=\"sn-ring\" href=\"#trungthu-ring\" x=\"795\" y=\"17\"",
        );
        assert!(
            ring < at(art, "fill=\"url(#qdn-halo)\""),
            "{path}: ring under the moon"
        );
        // OLED: never pure black
        let lower = art.to_ascii_lowercase();
        for black in ["#000\"", "#000)", "#000000", "black"] {
            assert!(!lower.contains(black), "{path}: {black}");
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
