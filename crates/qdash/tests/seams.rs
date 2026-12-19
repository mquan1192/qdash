//! The R2 seams (R2-PLAN § 3, task R2-02): the slots later tasks fill are in
//! the page, in the place the plan gives them, and print nothing visible
//! yet; the `<html>` attributes follow the R2 config keys; `/sw.js` is a
//! route of its own.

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

/// The example without its R2 tables (`[scene]` to `[pwa]`) and without its
/// occasions (the clock here is the real one: an occasion day would print
/// `data-occasion`), plus `extra`.
fn app(extra: &str, hooks: Hooks) -> Router {
    let start = EXAMPLE.find("\n[scene]\n").expect("[scene] in the example");
    let end = start + EXAMPLE[start..].find("\n# ---").expect("next section");
    let occasions = EXAMPLE.find("\n[[occasions]]").expect("occasions last");
    assert!(end < occasions, "the R2 tables come before the occasions");
    let text = format!("{}{}\n{extra}", &EXAMPLE[..start], &EXAMPLE[end..occasions]);
    let config = Arc::new(
        qdash_config::load_str(&text, "qdash.toml")
            .expect("config loads")
            .config,
    );
    let hub = Hub::new(
        SystemClock::shared(),
        Http::new(HttpOptions::default()),
        Store::new(&std::env::temp_dir().join("qdash-seams-test-no-dir/none")),
        Zone::from_minutes(config.utc_offset_minutes()),
    );
    let assets = qdash::assets::load().expect("assets");
    let state = AppState::new(config, assets, hub, hooks, false).expect("state");
    qdash::routes::router(state, LoadTime::default(), CspReports::default())
}

async fn get(app: &Router, path: &str) -> (StatusCode, Vec<(String, String)>, String) {
    let response = app
        .clone()
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let headers = response
        .headers()
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_owned()))
        .collect();
    let body = to_bytes(response.into_body(), 1 << 22).await.unwrap();
    (status, headers, String::from_utf8(body.to_vec()).unwrap())
}

/// The `<html …>` start tag.
fn html_tag(body: &str) -> &str {
    let start = body.find("<html ").expect("<html>");
    &body[start..start + body[start..].find('>').unwrap() + 1]
}

fn at(body: &str, needle: &str) -> usize {
    body.find(needle)
        .unwrap_or_else(|| panic!("{needle:?} not in the page"))
}

#[tokio::test]
async fn hero_ends_with_the_sky_and_its_slots() {
    let app = app("", Hooks::default());
    for path in ["/", "/en/"] {
        let (status, _, body) = get(&app, path).await;
        assert_eq!(status, StatusCode::OK);
        let hero = at(&body, "<section class=\"pg pg--home hero\"");
        let today = at(&body, "<section class=\"today lg\"");
        let scene = at(&body, "<div class=\"scene\" aria-hidden=\"true\">");
        let day = at(&body, "scene__art--day");
        let night = at(&body, "scene__art--night");
        let life = at(&body, "<div class=\"scene__life\"></div>");
        let fx = at(&body, "<div class=\"scene__fx\"></div>");
        // R2-PLAN § 2.2: the Today card first in the stream, the sky last in the hero.
        assert!(
            hero < today && today < scene && scene < day && day < night,
            "{path}: {hero} {today} {scene} {day} {night}"
        );
        assert!(night < life && life < fx, "{path}");
        assert!(
            body[fx..].starts_with("<div class=\"scene__fx\"></div>\n</div>\n</section>"),
            "{path}: the sky closes the hero"
        );
        assert_eq!(body.matches("class=\"scene\"").count(), 1, "{path}");
        // Tier 3: three inert templates after the island, at the end of <body>.
        let island = at(&body, "id=\"qd-strings\"");
        let mut last = island;
        for id in ["qd-actors-day", "qd-actors-night", "qd-fx"] {
            let t = at(&body, &format!("<template id=\"{id}\">"));
            assert!(t > last, "{path}: {id} in order after the island");
            last = t;
        }
        assert!(last < at(&body, "</body>"), "{path}");
        // The mascot slot still draws the year's animal on the Today card.
        let mascot = at(&body, "<span class=\"mascot\" data-art=\"mascot-");
        assert!(mascot < today, "{path}");
    }
}

#[tokio::test]
async fn html_attributes_follow_the_r2_keys() {
    let (_, _, body) = get(&app("", Hooks::default()), "/").await;
    let tag = html_tag(&body);
    let rendered: i64 = tag
        .split("data-rendered=\"")
        .nth(1)
        .and_then(|r| r.split('"').next())
        .and_then(|v| v.parse().ok())
        .expect("data-rendered is a number");
    let wall = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let wall = i64::try_from(wall).unwrap();
    assert!((wall - rendered).abs() <= 5, "{rendered} against {wall}");
    for attr in [" data-idle-min=\"5\"", " data-life=\"60 180\"", " data-pwa"] {
        assert!(tag.contains(attr), "{attr}: {tag}");
    }
    // Printed only when the operator turns them off; never on an ordinary day.
    for attr in [
        "data-mascot-default",
        "data-hints",
        "data-occasion",
        "data-fx",
        "data-test-life",
    ] {
        assert!(!tag.contains(attr), "{attr}: {tag}");
    }

    let off = "[scene]\nlife = false\n[mascot]\nshow = false\nhints = false\n[idle]\nafter_min = 0\n[pwa]\nenabled = false\n";
    let (_, _, body) = get(&app(off, Hooks::default()), "/en/").await;
    let tag = html_tag(&body);
    for attr in [
        " data-idle-min=\"0\"",
        " data-mascot-default=\"off\"",
        " data-hints=\"off\"",
    ] {
        assert!(tag.contains(attr), "{attr}: {tag}");
    }
    assert!(
        !tag.contains("data-life") && !tag.contains("data-pwa"),
        "{tag}"
    );

    let gap = "[scene]\nlife_gap_s = [30, 45]\n";
    let (_, _, body) = get(&app(gap, Hooks::default()), "/").await;
    assert!(html_tag(&body).contains(" data-life=\"30 45\""));
}

#[tokio::test]
async fn test_life_sequence_reaches_the_home_page_only_when_set() {
    let hooks = Hooks {
        life: Some("star@2,fish@5".to_owned()),
        ..Hooks::default()
    };
    let app = app("", hooks);
    for path in ["/", "/en/"] {
        let (_, _, body) = get(&app, path).await;
        assert!(
            html_tag(&body).contains(" data-test-life=\"star@2,fish@5\""),
            "{path}"
        );
    }
}

#[tokio::test]
async fn service_worker_path_is_its_own_route() {
    let (status, headers, body) = get(&app("", Hooks::default()), "/sw.js").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let header = |name: &str| {
        headers
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    };
    assert_eq!(header("content-type"), Some("text/plain; charset=utf-8"));
    assert_eq!(header("cache-control"), Some("no-store"));
    assert_eq!(
        header("content-security-policy"),
        Some("default-src 'none'; connect-src 'self'; frame-ancestors 'none'")
    );
    assert_eq!(body, "not found");
}
