//! `GET /embed/tv`: the page of the world prices frame (B4; owner change
//! 2 of 21/12/2026). qdash serves it so the frame follows the page's theme:
//! TradingView's `tv-mini-chart` (gold, XAUUSD) over the `tv-tickers` row
//! (gold, crude oil, the dollar index, Bitcoin), both `transparent` and
//! without a `theme` attribute, so they follow the page's `color-scheme`
//! (TradingView's widget docs, "Styling and themes"), set here from
//! `?theme=light|dark` (anything else: `light dark`, the system's).
//! `?lang=vi|en` picks the words (default `vi`).
//!
//! The parent frames it without `allow-same-origin` (views/kit.rs), and
//! this page's own policy ([`CSP`]) sandboxes it again, so TradingView's
//! script runs in an opaque origin even when the page is opened by itself:
//! it never acts as qdash. Answered only when the config frames it
//! (`[[embeds]] src = "/embed/tv"`), else a plain 404.
//!
//! Without the widget hosts (offline, a test, a blocked host) the custom
//! elements are never defined and the page shows one line of text in their
//! place; the parent's "Mở TradingView" link stays under the frame. No
//! script of qdash runs here and nothing is inline but the style.

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use qdash_config::Lang;
use qplat_web::assets::{HTML_TYPE, NO_STORE};
use serde::Deserialize;

use crate::state::AppState;

/// The path (config `[[embeds]] src`).
pub const PATH: &str = "/embed/tv";

/// One hour: the page depends only on its query and on the binary.
pub const CACHE: &str = "public, max-age=3600";

/// The page's policy; `security.rs` appends the report endpoint.
/// TradingView's hosts, as its widget docs and public CSP write-ups give
/// them (21/12/2026; the docs site itself was not reachable from the build
/// machine, so the reports at `/api/csp-report` are the check on the real
/// site): the web components load as modules from
/// `widgets.tradingview-widget.com` (`/w/<lang>/tv-<name>.js`), some from
/// `www.tradingview-widget.com`; their data, images and any inner frame
/// come from `*.tradingview.com` and `*.tradingview-widget.com`, quotes
/// over `wss:`. `style-src 'unsafe-inline'`: this page's own `<style>` and
/// the components' styles; harmless in an opaque origin with no data.
pub const CSP: &str = "default-src 'none'; \
     script-src https://widgets.tradingview-widget.com https://www.tradingview-widget.com; \
     style-src 'unsafe-inline' https://*.tradingview-widget.com https://*.tradingview.com; \
     img-src data: blob: https://*.tradingview.com https://*.tradingview-widget.com; \
     font-src data: https://*.tradingview-widget.com https://*.tradingview.com; \
     connect-src https://*.tradingview.com https://*.tradingview-widget.com \
     wss://*.tradingview.com wss://*.tradingview-widget.com; \
     frame-src https://*.tradingview.com https://*.tradingview-widget.com; \
     worker-src blob: https://*.tradingview-widget.com; \
     base-uri 'none'; form-action 'none'; frame-ancestors 'self'; \
     sandbox allow-scripts allow-popups allow-popups-to-escape-sandbox";

/// Where the web components come from.
const WIDGETS: &str = "https://widgets.tradingview-widget.com/w/en";
/// The chart's symbol: gold against the dollar.
pub const CHART: &str = "OANDA:XAUUSD";
/// The ticker row: gold, crude oil, the dollar index, Bitcoin (as the
/// feeds page of the old dashboard).
pub const TICKERS: &str = "OANDA:XAUUSD,TVC:USOIL,TVC:DXY,BITSTAMP:BTCUSD";

/// The page's own style: the chart takes the height the ticker row leaves;
/// the waiting line shows while the components are not defined.
/// `light-dark()` follows the page's colour scheme, like the widgets.
const STYLE: &str = "html,body{margin:0;height:100%;background:transparent}\
body{display:flex;flex-direction:column;font:14px/1.45 system-ui,sans-serif;\
color:light-dark(#4f5a52,#a4ab9f)}\
tv-mini-chart{display:block;flex:1 1 auto;min-height:0}\
tv-tickers{display:block;flex:none}\
:is(tv-mini-chart,tv-tickers):not(:defined){display:none}\
.wait{display:none;margin:auto;padding:0 16px;text-align:center}\
body:has(tv-mini-chart:not(:defined)) .wait{display:block}";

/// `?theme=` and `?lang=`; other values are ignored, never echoed.
#[derive(Debug, Default, Deserialize)]
pub struct EmbedQuery {
    pub theme: Option<String>,
    pub lang: Option<String>,
}

impl EmbedQuery {
    /// The page's `color-scheme`.
    pub fn scheme(&self) -> &'static str {
        match self.theme.as_deref() {
            Some("light") => "light",
            Some("dark") => "dark",
            _ => "light dark",
        }
    }

    pub fn lang(&self) -> Lang {
        match self.lang.as_deref() {
            Some("en") => Lang::En,
            _ => Lang::Vi,
        }
    }
}

/// `GET /embed/tv`.
pub async fn tv(State(state): State<AppState>, Query(q): Query<EmbedQuery>) -> Response {
    if !state.config().frames_self(PATH) {
        return (
            StatusCode::NOT_FOUND,
            [
                (CONTENT_TYPE, "text/plain; charset=utf-8"),
                (CACHE_CONTROL, NO_STORE),
            ],
            "not found",
        )
            .into_response();
    }
    let body = page(&state, &q);
    ([(CONTENT_TYPE, HTML_TYPE), (CACHE_CONTROL, CACHE)], body).into_response()
}

/// The page for `q`.
pub fn page(state: &AppState, q: &EmbedQuery) -> String {
    let lang = q.lang();
    let l = crate::views::tag(lang);
    let scheme = q.scheme();
    let title = escape(&state.i18n.t(l, "embed-tv-title"));
    let wait = escape(&state.i18n.t(l, "embed-tv-wait"));
    format!(
        "<!doctype html><html lang=\"{l}\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<meta name=\"color-scheme\" content=\"{scheme}\"><meta name=\"darkreader-lock\">\
<meta name=\"referrer\" content=\"strict-origin-when-cross-origin\">\
<title>{title}</title><style>:root{{color-scheme:{scheme}}}{STYLE}</style>\
<script type=\"module\" src=\"{WIDGETS}/tv-mini-chart.js\"></script>\
<script type=\"module\" src=\"{WIDGETS}/tv-tickers.js\"></script></head>\
<body><tv-mini-chart symbol=\"{CHART}\" transparent></tv-mini-chart>\
<tv-tickers symbols=\"{TICKERS}\" transparent></tv-tickers>\
<p class=\"wait\">{wait}</p></body></html>"
    )
}

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}
