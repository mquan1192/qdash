//! `/`, `/en/` and the designed 404 page (ARCHITECTURE-D0 § 3.1).
//!
//! The URL is the language: `/` Vietnamese, `/en/` English. Only `/` looks
//! at the `qdash_lang` cookie (set by the language switch): `en` sends a
//! `302` to `/en/`, never cached. Query strings are ignored and never echoed.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use askama::Template;
use axum::body::{Body, Bytes};
use axum::extract::{Request, State};
use axum::http::header::{CACHE_CONTROL, COOKIE, LOCATION, VARY};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use qdash_config::{Config, Lang};
use qplat_web::assets::{self, Encoding, HTML_TYPE, NO_STORE};

use crate::state::AppState;
use crate::views::{self, Inputs};

/// `GET /`: Vietnamese, unless the language cookie says `en`.
pub async fn home_vi(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if lang_cookie(&headers) == Some(Lang::En) {
        return (
            StatusCode::FOUND,
            [
                (LOCATION, "/en/"),
                (CACHE_CONTROL, "private, no-store"),
                (VARY, "Cookie"),
            ],
        )
            .into_response();
    }
    let mut response = home(&state, Lang::Vi, &headers).await;
    response
        .headers_mut()
        .append(VARY, HeaderValue::from_static("Cookie"));
    response
}

/// `GET /en/`: English; never redirects by cookie.
pub async fn home_en(State(state): State<AppState>, headers: HeaderMap) -> Response {
    home(&state, Lang::En, &headers).await
}

/// `GET /en` → `308 /en/`.
pub async fn en_slash() -> Response {
    (StatusCode::PERMANENT_REDIRECT, [(LOCATION, "/en/")]).into_response()
}

/// `GET /robots.txt`: the config's `robots_txt`, else [`ROBOTS`].
pub async fn robots(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let config = state.config();
    let body = config.robots_txt.as_deref().unwrap_or(ROBOTS).to_owned();
    assets::compressed(
        body,
        "text/plain; charset=utf-8",
        "public, max-age=3600",
        &headers,
    )
}

/// The pages stay readable, so that a crawler sees their `noindex`; the
/// answers of the API are nothing to read.
const ROBOTS: &str = "User-agent: *\nDisallow: /api/\n";

/// The home page, rendered and compressed at most once per second for each
/// language and content coding while no source, status or config changed
/// (R1-21 m4: about 5.5 ms per render). The ages on the page also move in
/// the browser, so a body up to one second old shows nothing different.
async fn home(state: &AppState, lang: Lang, headers: &HeaderMap) -> Response {
    let config = state.config();
    let second = state.now();
    let key = Key {
        lang,
        encoding: assets::negotiate(headers, true, true),
        second,
        day: local_day(second, &config),
        // Read before the data, so the copy is never older than its key.
        generation: state.data_generation(),
    };
    if let Some(hit) = state.home.get(key, &config) {
        return hit;
    }
    let status = state.health.status();
    let sources = state.sources();
    let inputs = Inputs {
        config: &config,
        i18n: &state.i18n,
        assets: &state.assets,
        status: &status,
        sources: &sources,
        now: key.second,
    };
    let mut view = views::index(&inputs, lang);
    view.page.test_life.clone_from(&state.hooks.life);
    if state.account.get().is_some() {
        view.page.sign_in(&inputs, lang);
    }
    match view.render() {
        Ok(body) => {
            state
                .home
                .keep(key, config, assets::html(body, headers))
                .await
        }
        Err(e) => render_error(&e),
    }
}

/// Everything no route answers: a reserved prefix gets a plain `404`; any
/// other path the designed page, English under `/en/`. Methods other than
/// `GET` and `HEAD` get `405`.
pub async fn not_found(State(state): State<AppState>, request: Request) -> Response {
    if !matches!(*request.method(), Method::GET | Method::HEAD) {
        return (
            StatusCode::METHOD_NOT_ALLOWED,
            [(CACHE_CONTROL, NO_STORE)],
            "method not allowed",
        )
            .into_response();
    }
    let path = request.uri().path();
    let config = state.config();
    let reserved = config.reserved_prefixes.iter().any(|p| {
        let p = p.get_ref().trim_end_matches('/');
        path == p || path.starts_with(&format!("{p}/"))
    });
    if reserved || path.starts_with("/api/") || path.starts_with(assets::PREFIX) {
        return (
            StatusCode::NOT_FOUND,
            [
                (
                    axum::http::header::CONTENT_TYPE,
                    "text/plain; charset=utf-8",
                ),
                (CACHE_CONTROL, NO_STORE),
            ],
            "not found",
        )
            .into_response();
    }
    let lang = if path == "/en" || path.starts_with("/en/") {
        Lang::En
    } else {
        Lang::Vi
    };
    let second = state.now();
    let key = Key {
        lang,
        encoding: assets::negotiate(request.headers(), true, true),
        second,
        day: local_day(second, &config),
        generation: state.data_generation(),
    };
    if let Some(hit) = state.not_found.get(key, &config) {
        return hit;
    }
    let status = state.health.status();
    let sources = state.sources();
    let inputs = Inputs {
        config: &config,
        i18n: &state.i18n,
        assets: &state.assets,
        status: &status,
        sources: &sources,
        now: key.second,
    };
    let mut view = views::not_found(&inputs, lang);
    if state.account.get().is_some() {
        view.page.sign_in(&inputs, lang);
    }
    match view.render() {
        Ok(body) => {
            let response = assets::compressed(body, HTML_TYPE, NO_STORE, request.headers());
            let (mut parts, body) = response.into_parts();
            parts.status = StatusCode::NOT_FOUND;
            let response = Response::from_parts(parts, body);
            state.not_found.keep(key, config, response).await
        }
        Err(e) => render_error(&e),
    }
}

/// What a cached page depends on, besides the config.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Key {
    lang: Lang,
    encoding: Encoding,
    /// The clock's second (ages on the page).
    second: i64,
    /// The local day ([`local_day`]): the occasion, its decoration, the
    /// mascot's outfit and the animal of the year change with it, so a page
    /// is never served across midnight even if it were kept longer than its
    /// second.
    day: i64,
    /// [`AppState::data_generation`] (sources and app status).
    generation: u64,
}

/// A rendered and compressed page, used again only for the same language,
/// content coding, second, data generation and config. For the designed
/// 404 page (R0 security review m5) and the home page (R1-21 m4), so that
/// many requests in one second cost one render.
#[derive(Debug, Default)]
pub struct PageCache {
    entries: Mutex<Vec<Cached>>,
    renders: AtomicU64,
}

#[derive(Debug)]
struct Cached {
    key: Key,
    config: Arc<Config>,
    status: StatusCode,
    headers: HeaderMap,
    body: Bytes,
}

impl Cached {
    fn response(&self) -> Response {
        let mut response = Response::new(Body::from(self.body.clone()));
        *response.status_mut() = self.status;
        *response.headers_mut() = self.headers.clone();
        response
    }
}

impl PageCache {
    /// How many times the page was rendered (for tests).
    pub fn renders(&self) -> u64 {
        self.renders.load(Ordering::Relaxed)
    }

    fn get(&self, key: Key, config: &Arc<Config>) -> Option<Response> {
        let entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        entries
            .iter()
            .find(|c| c.key == key && Arc::ptr_eq(&c.config, config))
            .map(Cached::response)
    }

    /// Stores `response` (whole body) under `key` and returns it. Entries of
    /// another second, generation or config are dropped, so the cache holds
    /// at most one page per language and content coding.
    async fn keep(&self, key: Key, config: Arc<Config>, response: Response) -> Response {
        let (parts, body) = response.into_parts();
        let Ok(body) = axum::body::to_bytes(body, usize::MAX).await else {
            return render_error(&askama::Error::Fmt);
        };
        self.renders.fetch_add(1, Ordering::Relaxed);
        let cached = Cached {
            key,
            config,
            status: parts.status,
            headers: parts.headers,
            body,
        };
        let response = cached.response();
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        entries.retain(|c| {
            c.key.second == key.second
                && c.key.generation == key.generation
                && Arc::ptr_eq(&c.config, &cached.config)
                && !(c.key.lang == key.lang && c.key.encoding == key.encoding)
        });
        entries.push(cached);
        response
    }
}

/// Days since 1970-01-01 on the configured local clock.
fn local_day(second: i64, config: &Config) -> i64 {
    (second + i64::from(config.utc_offset_minutes()) * 60).div_euclid(86_400)
}

fn render_error(e: &askama::Error) -> Response {
    log::error!("page render failed: {e}");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        [(CACHE_CONTROL, NO_STORE)],
        "internal error",
    )
        .into_response()
}

/// `qdash_lang` from the `Cookie` headers: `vi`, `en` or absent.
fn lang_cookie(headers: &HeaderMap) -> Option<Lang> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == "qdash_lang")
        .and_then(|(_, value)| match value.trim() {
            "en" => Some(Lang::En),
            "vi" => Some(Lang::Vi),
            _ => None,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_language_cookie() {
        let mut h = HeaderMap::new();
        assert_eq!(lang_cookie(&h), None);
        h.insert(COOKIE, HeaderValue::from_static("a=1; qdash_lang=en; b=2"));
        assert_eq!(lang_cookie(&h), Some(Lang::En));
        h.insert(COOKIE, HeaderValue::from_static("qdash_lang=fr"));
        assert_eq!(lang_cookie(&h), None);
    }

    #[test]
    fn the_cache_key_day_turns_at_local_midnight() {
        let text = include_str!("../../../../config/example/qdash.toml");
        let config = qdash_config::load_str(text, "qdash.toml").unwrap().config;
        // 2027-02-05T16:59:59Z is 23:59:59 on 5/2 in Hồ Chí Minh City (UTC+7).
        let eve = 1_801_846_799;
        assert_eq!(local_day(eve, &config) + 1, local_day(eve + 1, &config));
        assert_eq!(local_day(eve - 86_399, &config), local_day(eve, &config));
    }
}
