//! The world prices frame (B4, release 1.1.1): TradingView's own widget
//! pages framed directly. The page frames them with the four sandbox
//! tokens (their origin is TradingView's, never the page's), with the
//! language and the theme in their address; `frame-src` names their host
//! and not `'self'`; qdash no longer answers `/embed/tv`.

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
    let store = Store::new(&std::env::temp_dir().join("qdash-ticker-test-no-dir/none"));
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

const OVERVIEW: &str = "https://www.tradingview-widget.com/embed-widget/market-overview/";

/// The value of attribute `name` on the ticker's placeholder.
fn ticker_attr<'a>(body: &'a str, name: &str) -> Option<&'a str> {
    let at = body.find("data-qd=\"embed\" data-size=\"ticker\"")?;
    let tag = &body[at..at + body[at..].find('>')?];
    let start = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(&tag[start..start + tag[start..].find('"')?])
}

#[tokio::test]
async fn the_page_frames_tradingview_with_its_language_and_theme() {
    let app = app(EXAMPLE);
    let page = call(&app, Method::GET, "/").await;
    assert_eq!(page.status, StatusCode::OK);
    let csp = page.header("content-security-policy");
    assert_eq!(
        directive(csp, "frame-src"),
        "https://embed.windy.com https://www.tradingview-widget.com"
    );
    assert_eq!(page.header("x-frame-options"), "DENY");

    let light: Vec<_> = ticker_attr(&page.body, "data-src")
        .expect("ticker frame")
        .split(' ')
        .collect();
    let dark: Vec<_> = ticker_attr(&page.body, "data-src-dark")
        .expect("dark addresses")
        .split(' ')
        .collect();
    assert_eq!(light.len(), 1, "one frame: the chart over the four symbols");
    assert!(light[0].starts_with(&format!("{OVERVIEW}?locale=vi_VN#%7B")));
    let symbols = &qdash_config::tradingview::settings(light[0]).unwrap()["tabs"][0]["symbols"];
    let names: Vec<_> = symbols
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["s"].as_str().unwrap())
        .collect();
    // TradingView's widgets give no price for TVC:DXY (seen on the host, 22/12/2026)
    assert_eq!(
        names,
        [
            "OANDA:XAUUSD",
            "TVC:USOIL",
            "CAPITALCOM:DXY",
            "BITSTAMP:BTCUSD"
        ]
    );
    for (l, d) in light.iter().zip(&dark) {
        let ls = qdash_config::tradingview::settings(l).unwrap();
        let ds = qdash_config::tradingview::settings(d).unwrap();
        assert_eq!(
            (ls["colorTheme"].as_str(), ds["colorTheme"].as_str()),
            (Some("light"), Some("dark"))
        );
        assert_eq!(ls["locale"], "vi_VN");
        assert_eq!(ls["isTransparent"], true);
    }
    assert_eq!(
        ticker_attr(&page.body, "data-sandbox"),
        Some("allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox")
    );

    let en = call(&app, Method::GET, "/en/").await;
    let dark_en = ticker_attr(&en.body, "data-src-dark").unwrap();
    assert!(
        dark_en.starts_with(&format!("{OVERVIEW}?locale=en#%7B")),
        "{dark_en}"
    );
    assert!(dark_en.contains("%22colorTheme%22%3A%22dark%22"));
    assert!(dark_en.contains("%22locale%22%3A%22en%22"));

    // the Windy map has no theme in its address
    let windy = page.body.find("data-size=\"map\"").map(|i| &page.body[i..]);
    let windy = &windy.unwrap()[..windy.unwrap().find('>').unwrap()];
    assert!(!windy.contains("data-src-dark"), "{windy}");
}

#[tokio::test]
async fn the_old_frame_page_is_gone() {
    let app = app(EXAMPLE);
    for path in ["/embed/tv", "/embed/tv?lang=vi&theme=dark"] {
        let r = call(&app, Method::GET, path).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{path}");
        assert!(!r.header("content-security-policy").contains("sandbox"));
    }
}
