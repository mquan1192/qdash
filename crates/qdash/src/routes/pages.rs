//! `/`, `/en/` and the designed 404 page (ARCHITECTURE-D0 § 3.1).
//!
//! The URL is the language: `/` Vietnamese, `/en/` English. Only `/` looks
//! at the `qdash_lang` cookie (set by the language switch): `en` sends a
//! `302` to `/en/`, never cached. Query strings are ignored and never echoed.

use askama::Template;
use axum::extract::{Request, State};
use axum::http::header::{CACHE_CONTROL, COOKIE, LOCATION, VARY};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use qdash_config::Lang;
use qplat_web::assets::{self, HTML_TYPE, NO_STORE};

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
    let mut response = home(&state, Lang::Vi, &headers);
    response
        .headers_mut()
        .append(VARY, HeaderValue::from_static("Cookie"));
    response
}

/// `GET /en/`: English; never redirects by cookie.
pub async fn home_en(State(state): State<AppState>, headers: HeaderMap) -> Response {
    home(&state, Lang::En, &headers)
}

/// `GET /en` → `308 /en/`.
pub async fn en_slash() -> Response {
    (StatusCode::PERMANENT_REDIRECT, [(LOCATION, "/en/")]).into_response()
}

fn home(state: &AppState, lang: Lang, headers: &HeaderMap) -> Response {
    let config = state.config();
    let status = state.health.status();
    let inputs = Inputs {
        config: &config,
        i18n: &state.i18n,
        assets: &state.assets,
        status: &status,
        now: state.now(),
    };
    match views::index(&inputs, lang).render() {
        Ok(body) => assets::html(body, headers),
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
    let status = state.health.status();
    let inputs = Inputs {
        config: &config,
        i18n: &state.i18n,
        assets: &state.assets,
        status: &status,
        now: state.now(),
    };
    match views::not_found(&inputs, lang).render() {
        Ok(body) => {
            let mut response = assets::compressed(body, HTML_TYPE, NO_STORE, request.headers());
            *response.status_mut() = StatusCode::NOT_FOUND;
            response
        }
        Err(e) => render_error(&e),
    }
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
}
