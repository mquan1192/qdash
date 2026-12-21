//! `GET /embed/tv`, the world prices frame's page (owner change 2 of
//! 21/12/2026): answered only when the config frames it, its own sandboxed
//! policy framed by the page only, an hour's cache, the theme as the page's
//! colour scheme, and `'self'` in the page's `frame-src`.

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use qdash::state::{AppState, Hooks};
use qdash_config::Config;
use qdash_data::clock::{SystemClock, Zone};
use qdash_data::http::{Http, HttpOptions};
use qdash_data::hub::Hub;
use qdash_data::store::Store;
use qplat_web::ops::LoadTime;
use qplat_web::security::CspReports;
use tower::ServiceExt;

const EXAMPLE: &str = include_str!("../../../config/example/qdash.toml");

fn app(text: &str) -> Router {
    let config = Arc::new(
        qdash_config::load_str(text, "qdash.toml")
            .expect("config loads")
            .config,
    );
    app_of(config)
}

fn app_of(config: Arc<Config>) -> Router {
    let http = Http::new(HttpOptions::default());
    let store = Store::new(&std::env::temp_dir().join("qdash-embed-test-no-dir/none"));
    let hub = Hub::new(
        SystemClock::shared(),
        http,
        store,
        Zone::from_minutes(config.utc_offset_minutes()),
    );
    let assets = qdash::assets::load().expect("assets");
    let state = AppState::new(config, assets, hub, Hooks::default(), false).expect("state");
    qdash::routes::router(state, LoadTime::default(), CspReports::default())
}

struct Reply {
    status: StatusCode,
    headers: Vec<(String, String)>,
    body: String,
}

impl Reply {
    fn header(&self, name: &str) -> &str {
        self.headers
            .iter()
            .find(|(k, _)| k == name)
            .map_or("", |(_, v)| v.as_str())
    }
}

async fn call(app: &Router, method: Method, path: &str) -> Reply {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(path)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let headers = response
        .headers()
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_owned()))
        .collect();
    let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
    Reply {
        status,
        headers,
        body: String::from_utf8(body.to_vec()).unwrap(),
    }
}

/// The directive `name` of a policy, without its name ("" when absent).
fn directive<'a>(csp: &'a str, name: &str) -> &'a str {
    csp.split(';')
        .map(str::trim)
        .find_map(|d| {
            d.strip_prefix(name)
                .filter(|r| r.is_empty() || r.starts_with(' '))
        })
        .map_or("", str::trim)
}

#[tokio::test]
async fn the_page_its_policy_and_cache() {
    let app = app(EXAMPLE);
    let r = call(&app, Method::GET, "/embed/tv?lang=vi&theme=dark").await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.header("content-type"), "text/html; charset=utf-8");
    assert_eq!(r.header("cache-control"), "public, max-age=3600");
    assert_eq!(r.header("x-frame-options"), "SAMEORIGIN");
    assert_eq!(r.header("x-content-type-options"), "nosniff");
    let csp = r.header("content-security-policy");
    assert_eq!(directive(csp, "default-src"), "'none'");
    assert_eq!(directive(csp, "frame-ancestors"), "'self'");
    // an opaque origin, even when opened by itself: no allow-same-origin
    assert_eq!(
        directive(csp, "sandbox"),
        "allow-scripts allow-popups allow-popups-to-escape-sandbox"
    );
    // scripts from TradingView's widget hosts only: none of qdash's, no
    // inline script, no eval
    assert_eq!(
        directive(csp, "script-src"),
        "https://widgets.tradingview-widget.com https://www.tradingview-widget.com"
    );
    assert!(!csp.contains("unsafe-eval"), "{csp}");
    assert_eq!(directive(csp, "form-action"), "'none'");
    assert_eq!(directive(csp, "base-uri"), "'none'");
    assert_eq!(directive(csp, "report-uri"), "/api/csp-report");
    assert!(!csp.contains("require-trusted-types-for"), "{csp}");

    // the widgets: transparent, no theme attribute, the page's scheme dark
    let b = &r.body;
    assert!(b.starts_with("<!doctype html><html lang=\"vi\">"), "{b}");
    assert!(
        b.contains("<meta name=\"color-scheme\" content=\"dark\">"),
        "{b}"
    );
    assert!(b.contains(":root{color-scheme:dark}"), "{b}");
    assert!(b.contains("<meta name=\"darkreader-lock\">"), "{b}");
    assert!(
        b.contains("<tv-mini-chart symbol=\"OANDA:XAUUSD\" transparent></tv-mini-chart>"),
        "{b}"
    );
    assert!(
        b.contains(
            "<tv-tickers symbols=\"OANDA:XAUUSD,TVC:USOIL,TVC:DXY,BITSTAMP:BTCUSD\" transparent>"
        ),
        "{b}"
    );
    assert!(!b.contains("theme="), "{b}");
    assert!(b.contains("Đang chờ TradingView"), "{b}");
    // inline scripts: none (both script elements have a src)
    assert_eq!(
        b.matches("<script").count(),
        b.matches("<script type=\"module\" src=\"https://widgets.tradingview-widget.com/")
            .count()
    );
}

#[tokio::test]
async fn theme_and_language_from_the_query_only() {
    let app = app(EXAMPLE);
    for (q, scheme, lang) in [
        ("?lang=en&theme=light", "light", "en"),
        ("?theme=dark", "dark", "vi"),
        ("", "light dark", "vi"),
        ("?theme=%22%3E%3Cscript%3E&lang=xx", "light dark", "vi"),
    ] {
        let r = call(&app, Method::GET, &format!("/embed/tv{q}")).await;
        assert_eq!(r.status, StatusCode::OK, "{q}");
        assert!(
            r.body.contains(&format!(":root{{color-scheme:{scheme}}}")),
            "{q}: {}",
            r.body
        );
        assert!(r.body.contains(&format!("<html lang=\"{lang}\">")), "{q}");
        assert!(!r.body.contains("<script>"), "{q}");
    }
    let en = call(&app, Method::GET, "/embed/tv?lang=en").await;
    assert!(en.body.contains("Waiting for TradingView"), "{}", en.body);
    // HEAD follows GET; other methods are refused
    let head = call(&app, Method::HEAD, "/embed/tv").await;
    assert_eq!(head.status, StatusCode::OK);
    let post = call(&app, Method::POST, "/embed/tv").await;
    assert_eq!(post.status, StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn the_page_frames_it_and_nothing_else_does() {
    let app = app(EXAMPLE);
    let page = call(&app, Method::GET, "/").await;
    assert_eq!(page.status, StatusCode::OK);
    let csp = page.header("content-security-policy");
    assert_eq!(
        directive(csp, "frame-src"),
        "'self' https://embed.windy.com"
    );
    assert_eq!(directive(csp, "frame-ancestors"), "'none'");
    assert_eq!(page.header("x-frame-options"), "DENY");
    // the frame: its own address with the language, no same-origin access
    assert!(
        page.body.contains(
            "data-src=\"/embed/tv?lang=vi\" data-title=\"Giá thế giới\" \
             data-sandbox=\"allow-scripts allow-popups allow-popups-to-escape-sandbox\""
        ),
        "{}",
        page.body
    );
    assert!(
        page.body.contains(" data-themed>"),
        "the frame follows the theme"
    );
    // the Windy map keeps its sandbox (another origin, same-origin access)
    assert!(page.body.contains(
        "data-sandbox=\"allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox\""
    ));
}

#[tokio::test]
async fn without_the_embed_in_config_the_page_is_not_answered() {
    let text = EXAMPLE.replace(
        "src = \"/embed/tv\"",
        "src = \"https://feeds.qhome.cloud/t.html\"",
    );
    assert_ne!(text, EXAMPLE);
    let app = app(&text);
    let r = call(&app, Method::GET, "/embed/tv?theme=dark").await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert_eq!(r.header("cache-control"), "no-store");
    let page = call(&app, Method::GET, "/").await;
    let csp = page.header("content-security-policy");
    assert_eq!(
        directive(csp, "frame-src"),
        "https://embed.windy.com https://feeds.qhome.cloud"
    );
}
