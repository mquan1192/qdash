//! The host's site list on the page (T-102): an added site's tile in both
//! languages (no Vietnamese text on English pages), the "needs sign-in"
//! line, and the local check address absent from every page, answer and
//! log line.

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use qdash::state::{AppState, Hooks};
use qdash_config::sites::Env;
use qdash_data::clock::{SystemClock, Zone};
use qdash_data::http::{Http, HttpOptions};
use qdash_data::hub::Hub;
use qdash_data::store::Store;
use qplat_web::ops::LoadTime;
use qplat_web::security::CspReports;
use tower::ServiceExt;

const EXAMPLE: &str = include_str!("../../../config/example/qdash.toml");

const LIST: &str = r#"{ "version": 1, "sites": [
  { "access": false, "description": "Tra cứu văn bản pháp luật Việt Nam", "icon": "scale",
    "id": "qlaw", "name": "QLaw", "url": "https://qlaw.qhome.cloud/" },
  { "access": false, "description": "Tử vi, lịch, chọn ngày", "icon": "yin-yang",
    "id": "khk", "name": "Khảo Huyền Kinh", "url": "https://khk.qhome.cloud/" },
  { "access": true, "description": "Sổ tay gia đình", "icon": "book",
    "id": "family", "name": "QFamily", "url": "https://family.qhome.cloud/" }
] }"#;

/// A local address that must never leave the health checker.
const SECRET_HOST: &str = "leak-probe.invalid";
const SECRET_PORT: &str = "47113";

/// Every log record of this test binary, whatever its level.
struct Capture;

static LOGS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static CAPTURE: Capture = Capture;

impl log::Log for Capture {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        LOGS.lock()
            .unwrap()
            .push(format!("{} {}", record.level(), record.args()));
    }

    fn flush(&self) {}
}

fn capture_logs() {
    if log::set_logger(&CAPTURE).is_ok() {
        log::set_max_level(log::LevelFilter::Trace);
    }
}

fn app(name: &str, env: Env) -> (Router, AppState, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("qdash-sites-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("sites.json");
    std::fs::write(&file, LIST).unwrap();
    let source = format!("sites_file = {:?}\n{EXAMPLE}", file.display().to_string());
    let config = Arc::new(
        qdash_config::load_str(&source, "sites-test.toml")
            .expect("config loads")
            .config,
    );
    let http = Http::new(HttpOptions::default());
    let store = Store::new(&dir.join("no-data/none"));
    let hub = Hub::new(
        SystemClock::shared(),
        http,
        store,
        Zone::from_minutes(config.utc_offset_minutes()),
    );
    let assets = qdash::assets::load().expect("assets");
    let state =
        AppState::with_sites(config, assets, hub, Hooks::default(), false, env).expect("state");
    let router = qdash::routes::router(state.clone(), LoadTime::default(), CspReports::default());
    (router, state, dir)
}

async fn get(app: &Router, path: &str) -> (StatusCode, String) {
    let response = app
        .clone()
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let headers: String = response
        .headers()
        .iter()
        .map(|(k, v)| format!("{k}: {}\n", v.to_str().unwrap_or("")))
        .collect();
    let body = to_bytes(response.into_body(), 1 << 22).await.unwrap();
    (
        status,
        format!("{headers}\n{}", String::from_utf8_lossy(&body)),
    )
}

/// The `<li>` of tile `id` in a page.
fn tile<'a>(page: &'a str, id: &str) -> &'a str {
    let start = page
        .find(&format!("data-svc=\"{id}\""))
        .unwrap_or_else(|| panic!("tile {id}"));
    let end = page[start..]
        .find("</li>")
        .map_or(page.len(), |i| start + i);
    &page[start..end]
}

#[tokio::test]
async fn added_site_tile_in_both_languages_and_the_sign_in_line() {
    let (app, state, dir) = app("tiles", Env::default());
    let config = state.config();
    let ids: Vec<&str> = config
        .apps
        .iter()
        .map(|a| a.id.get_ref().as_str())
        .collect();
    assert_eq!(
        &ids[..6],
        ["astrology", "law", "plans", "stocks", "health", "family"]
    );

    let (status, vi) = get(&app, "/").await;
    assert_eq!(status, StatusCode::OK);
    let (status, en) = get(&app, "/en/").await;
    assert_eq!(status, StatusCode::OK);

    // Vietnamese: the description as the hint, then "needs sign-in"
    let family = tile(&vi, "family");
    assert!(
        family.contains("href=\"https://family.qhome.cloud/\""),
        "{family}"
    );
    assert!(
        family.contains("aria-describedby=\"tip-family\""),
        "{family}"
    );
    assert!(
        family.contains(
            "<span class=\"tip__t\">Sổ tay gia đình</span><span class=\"tip__a\">Cần đăng nhập</span>"
        ),
        "{family}"
    );
    assert!(
        family.contains("/assets/icons/"),
        "an embedded icon: {family}"
    );

    // English: no Vietnamese text anywhere for the added site; the sign-in
    // line stays; the about box shows the address
    let family = tile(&en, "family");
    assert!(!family.contains("tip__t"), "{family}");
    assert!(
        family.contains("<span class=\"tip__a\">Needs sign-in</span>"),
        "{family}"
    );
    assert!(family.contains("family.qhome.cloud"), "{family}");
    for vi_text in [
        "Sổ tay gia đình",
        "Tra cứu văn bản pháp luật",
        "Tử vi, lịch, chọn ngày",
        "Cần đăng nhập",
    ] {
        assert!(!en.contains(vi_text), "English page shows {vi_text:?}");
    }

    // named tiles keep their own words and take the list's link; no sign-in
    for page in [&vi, &en] {
        let law = tile(page, "law");
        assert!(law.contains("href=\"https://qlaw.qhome.cloud/\""), "{law}");
        assert!(!law.contains("tip__a"), "{law}");
        let astro = tile(page, "astrology");
        assert!(
            astro.contains("href=\"https://khk.qhome.cloud/\""),
            "{astro}"
        );
    }
    // (its full description, in English)
    assert!(tile(&en, "law").contains("QLaw — Vietnamese law search"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn local_check_addresses_never_reach_a_page_an_answer_or_a_log() {
    capture_logs();
    let env = Env::from_pairs([
        (
            "QHOME_LOCAL_KHK".to_owned(),
            format!("http://{SECRET_HOST}:{SECRET_PORT}"),
        ),
        (
            "QHOME_LOCAL_FAMILY".to_owned(),
            format!("http://{SECRET_HOST}:{SECRET_PORT}/"),
        ),
        // refused (not http): logged as a warning that names the variable only
        (
            "QHOME_LOCAL_QLAW".to_owned(),
            format!("ftp://{SECRET_HOST}:{SECRET_PORT}"),
        ),
    ]);
    let (app, state, dir) = app("leak", env);
    // the reload path reads the list and the variables again
    state.apply(Arc::clone(&state.config())).expect("apply");

    let mut seen = Vec::new();
    for path in [
        "/",
        "/en/",
        "/api/status",
        "/api/today",
        "/api/markets",
        "/api/news",
        "/api/calendar/2026-12",
        "/sw.js",
        "/manifest.webmanifest",
        "/version",
        "/healthz",
        "/no-such-page",
    ] {
        let (status, text) = get(&app, path).await;
        assert!(
            status.is_success() || status == StatusCode::NOT_FOUND,
            "{path}: {status}"
        );
        seen.push((path, text));
    }
    let (_, status) = &seen[2];
    assert!(status.contains("\"id\":\"family\""), "{status}");
    assert!(status.contains("\"id\":\"astrology\""), "{status}");
    for (path, text) in &seen {
        assert!(
            !text.contains(SECRET_HOST),
            "{path} shows the local address"
        );
        assert!(!text.contains(SECRET_PORT), "{path} shows the local port");
    }
    let debug = format!("{:?}", state.config());
    assert!(
        !debug.contains(SECRET_HOST),
        "the config holds the local address"
    );

    let logs = LOGS.lock().unwrap().clone();
    assert!(
        logs.iter().any(|l| l.contains("QHOME_LOCAL_QLAW")),
        "the refused variable is reported: {logs:#?}"
    );
    for line in &logs {
        assert!(
            !line.contains(SECRET_HOST) && !line.contains(SECRET_PORT),
            "log line names the local address: {line}"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn a_broken_list_keeps_the_configured_tiles() {
    capture_logs();
    let (app, state, dir) = app("broken", Env::default());
    std::fs::write(dir.join("sites.json"), r#"{ "version": 9, "sites": [] }"#).unwrap();
    state
        .apply(Arc::new(
            qdash_config::load_str(
                &format!(
                    "sites_file = {:?}\n{EXAMPLE}",
                    dir.join("sites.json").display().to_string()
                ),
                "t.toml",
            )
            .unwrap()
            .config,
        ))
        .expect("a broken list never fails a reload");
    let config = state.config();
    assert!(config.apps.iter().all(|a| a.id.get_ref() != "family"));
    let law = config
        .apps
        .iter()
        .find(|a| a.id.get_ref() == "law")
        .unwrap();
    assert_eq!(law.href.get_ref(), "https://qlaw.qhome.cloud/");
    let (status, _) = get(&app, "/healthz").await;
    assert_eq!(status, StatusCode::OK);
    let (status, page) = get(&app, "/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(tile(&page, "law").contains("href=\"https://qlaw.qhome.cloud/\""));
    assert!(
        LOGS.lock()
            .unwrap()
            .iter()
            .any(|l| l.contains("version 9 is not known")),
        "one warning for the file"
    );
    std::fs::remove_dir_all(dir).unwrap();
}
