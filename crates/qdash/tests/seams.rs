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
    let app = app("[mascot]\nshow = true\n", Hooks::default());
    for path in ["/", "/en/"] {
        let (status, _, body) = get(&app, path).await;
        assert_eq!(status, StatusCode::OK);
        let hero = at(&body, "<section class=\"pg pg--home hero\"");
        let today = at(&body, "<section class=\"today");
        let scene = at(
            &body,
            "<div class=\"scene\" data-qd=\"scene\" aria-hidden=\"true\">",
        );
        let day = at(&body, "scene__art--day");
        let night = at(&body, "scene__art--night");
        let alt = at(&body, "<template id=\"qd-scene-alt\">");
        let life = at(&body, "<div class=\"scene__life\"></div>");
        // R2-PLAN § 2.2: the Today card first in the stream, the sky last in the hero.
        assert!(
            hero < today && today < scene && scene < day.min(night),
            "{path}: {hero} {today} {scene} {day} {night}"
        );
        // R2-01b: the other theme's drawing inert first, then the server's one
        let (drawn, waiting) = if html_tag(&body).contains(" data-theme-auto=\"dark\"") {
            (night, day)
        } else {
            (day, night)
        };
        assert!(
            scene < alt && alt < waiting && waiting < drawn,
            "{path}: {alt} {waiting} {drawn}"
        );
        assert_eq!(body.matches("id=\"qd-scene-alt\"").count(), 1, "{path}");
        assert!(drawn < life, "{path}");
        assert!(
            body[life..].starts_with("<div class=\"scene__life\"></div>\n</div>\n</section>"),
            "{path}: the sky closes the hero"
        );
        // R2-11: the effect's layer lies over the page, and only on a day
        // whose occasion has an effect (crates/qdash/tests/occasion.rs)
        assert!(!body.contains("scene__fx"), "{path}");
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
        // The mascot slot draws the year's animal inside the Today card
        // (owner, 20/12/2026: its top right corner).
        let mascot = at(
            &body,
            "<button class=\"mascot\" type=\"button\" data-qd=\"mascot\" data-art=\"mascot-",
        );
        assert!(
            today < mascot && mascot < at(&body, "<div class=\"today__top\""),
            "{path}"
        );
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
    for attr in ["data-hints", "data-occasion", "data-fx", "data-test-life"] {
        assert!(!tag.contains(attr), "{attr}: {tag}");
    }

    let off = "[scene]\nlife = false\n[mascot]\nshow = false\nhints = false\n[idle]\nafter_min = 0\n[pwa]\nenabled = false\n";
    let (_, _, body) = get(&app(off, Hooks::default()), "/en/").await;
    let tag = html_tag(&body);
    for attr in [" data-idle-min=\"0\"", " data-hints=\"off\""] {
        assert!(tag.contains(attr), "{attr}: {tag}");
    }
    assert!(
        !tag.contains("data-life") && !tag.contains("data-pwa"),
        "{tag}"
    );
    // no drawing, no tooltip and no switch either
    assert!(!body.contains("data-qd=\"mascot\"") && !body.contains("mhint"));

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

/// `get` with extra request headers, the body as bytes.
async fn get_with(
    app: &Router,
    path: &str,
    headers: &[(&str, &str)],
) -> (StatusCode, Vec<(String, String)>, Vec<u8>) {
    let mut request = Request::get(path);
    for (k, v) in headers {
        request = request.header(*k, *v);
    }
    let response = app
        .clone()
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let headers = response
        .headers()
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_owned()))
        .collect();
    let body = to_bytes(response.into_body(), 1 << 22).await.unwrap();
    (status, headers, body.to_vec())
}

fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

/// R2-06: `/sw.js` is the filled worker, a script under the worker's own
/// policy, revalidated on every update check, never widening its scope.
#[tokio::test]
async fn service_worker_is_served_with_its_own_policy() {
    let app = app("", Hooks::default());
    let (status, headers, body) = get(&app, "/sw.js").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        header(&headers, "content-type"),
        Some("text/javascript; charset=utf-8")
    );
    assert_eq!(header(&headers, "cache-control"), Some("no-cache"));
    assert_eq!(
        header(&headers, "content-security-policy"),
        Some("default-src 'none'; connect-src 'self'; frame-ancestors 'none'")
    );
    assert_eq!(header(&headers, "x-content-type-options"), Some("nosniff"));
    assert_eq!(header(&headers, "service-worker-allowed"), None);
    // the built worker comes without the template's spaces (xtask jsstrip)
    let body = body.replace(' ', "");
    assert!(body.contains("constHOME=[\"/\",\"/en/\"];"), "{body}");
    assert!(!body.contains("__QD_"), "markers left in the worker");
    let version = body
        .lines()
        .find_map(|l| l.strip_prefix("constVERSION=\""))
        .and_then(|l| l.strip_suffix("\";"))
        .expect("a version line");
    assert!(
        version == "dev" || (version.len() == 16 && version.bytes().all(|b| b.is_ascii_hexdigit())),
        "{version}"
    );

    // Revalidation: the same bytes answer 304.
    let etag = header(&headers, "etag").expect("an ETag").to_owned();
    assert!(etag.starts_with("W/\""), "{etag}");
    let (status, headers, body) = get_with(&app, "/sw.js", &[("if-none-match", &etag)]).await;
    assert_eq!(status, StatusCode::NOT_MODIFIED);
    assert!(body.is_empty());
    assert_eq!(header(&headers, "cache-control"), Some("no-cache"));
    // R2-sec M1: the browser merges a 304's headers into its stored copy
    // and installs from it, so the 304 names the worker's policy too.
    assert_eq!(
        header(&headers, "content-security-policy"),
        Some("default-src 'none'; connect-src 'self'; frame-ancestors 'none'")
    );
    assert_eq!(header(&headers, "x-content-type-options"), Some("nosniff"));

    // Compressed per request.
    let (_, headers, _) = get_with(&app, "/sw.js", &[("accept-encoding", "gzip")]).await;
    assert_eq!(header(&headers, "content-encoding"), Some("gzip"));
}

/// R2-06 kill switch: `[pwa] enabled = false` answers the worker that
/// deletes our caches and unregisters, and the page stops registering.
#[tokio::test]
async fn kill_switch_serves_the_worker_that_removes_itself() {
    let app = app("[pwa]\nenabled = false\n", Hooks::default());
    let (status, headers, body) = get(&app, "/sw.js").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, qdash::routes::sw::KILL);
    assert_eq!(
        header(&headers, "content-security-policy"),
        Some("default-src 'none'; connect-src 'self'; frame-ancestors 'none'")
    );
    let (_, _, page) = get(&app, "/").await;
    assert!(!html_tag(&page).contains("data-pwa"));
}

/// R2-06 installability: the manifest's fields and every icon it names,
/// served at its fixed name with the size it claims.
#[tokio::test]
async fn manifest_is_installable_and_its_icons_are_served() {
    let app = app("", Hooks::default());
    let (status, headers, body) = get(&app, "/manifest.webmanifest").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        header(&headers, "content-type"),
        Some("application/manifest+json")
    );
    let m: serde_json::Value = serde_json::from_str(&body).expect("manifest is JSON");
    assert_eq!(m["start_url"], "/");
    assert_eq!(m["scope"], "/");
    assert_eq!(m["id"], "/");
    assert_eq!(m["display"], "standalone");
    assert!(!m["name"].as_str().unwrap_or("").is_empty());
    assert!(!m["short_name"].as_str().unwrap_or("").is_empty());
    // The page's own light colour (views/sky.rs); dark comes from the
    // page's <meta name="theme-color"> (features/theme.js).
    assert_eq!(m["theme_color"], "#b5d6da");
    assert_eq!(m["background_color"], "#b5d6da");
    let icons = m["icons"].as_array().expect("icons");
    let mut found = Vec::new();
    for icon in icons {
        let src = icon["src"].as_str().unwrap();
        let (status, headers, bytes) = get_with(&app, src, &[]).await;
        assert_eq!(status, StatusCode::OK, "{src}");
        if icon["type"] != "image/png" {
            continue;
        }
        assert_eq!(header(&headers, "content-type"), Some("image/png"), "{src}");
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "{src}");
        let w = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
        let h = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
        assert_eq!(icon["sizes"], format!("{w}x{h}"), "{src}");
        found.push((w, icon["purpose"].as_str().unwrap_or("any").to_owned()));
    }
    for want in [(192, "any"), (512, "any"), (512, "maskable")] {
        assert!(
            found.iter().any(|(w, p)| *w == want.0 && p == want.1),
            "{want:?} in {found:?}"
        );
    }
}
