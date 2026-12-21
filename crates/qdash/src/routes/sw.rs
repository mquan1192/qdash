//! `GET /sw.js`, the service worker script (R2-PLAN § 2.6, RQ-09). Its
//! response takes the worker's own small policy by path and content type
//! (`qplat_web::security::SERVICE_WORKER_PATH`, R0-sec n3); its `304` by
//! path and status, since the browser merges those headers into the copy it
//! installs from (R2-sec M1).
//!
//! `[pwa] enabled = true`: the worker `cargo xtask assets` filled from
//! `web/sw.js` (disk mode: the template with version `dev` and an empty
//! precache list). `false`: [`KILL`], a worker that deletes the caches of
//! ours and unregisters itself; the page stops registering (no
//! `data-pwa`). Both are `text/javascript`, `Cache-Control: no-cache` with
//! a weak `ETag`, compressed per request; `Service-Worker-Allowed` is never
//! sent, so the scope cannot grow past `/`.

use std::borrow::Cow;
use std::hash::{DefaultHasher, Hash, Hasher};

use axum::extract::State;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, ETAG, IF_NONE_MATCH};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use qplat_web::assets::{self, NO_STORE};

use crate::state::AppState;

/// `Content-Type` of the worker.
pub const JS_TYPE: &str = "text/javascript; charset=utf-8";
/// `Cache-Control` of the worker: the browser asks again at each update
/// check, so a release (or the kill switch) reaches it at the next visit.
pub const WORKER_CACHE: &str = "no-cache";

/// The worker served while `[pwa] enabled = false`: it takes over at once,
/// deletes our caches by their exact names ([`OUR_CACHES`]; the origin's
/// other apps share Cache Storage, R2-sec n4), and unregisters. Open
/// pages keep working from the network; nothing reloads them.
pub const KILL: &str = "// qdash: the installable app is switched off ([pwa] enabled = false).\n\
self.addEventListener(\"install\",()=>self.skipWaiting());\n\
self.addEventListener(\"activate\",(e)=>e.waitUntil((async()=>{\
for(const k of await caches.keys())if(/^qd-(pages|assets-([0-9a-f]{16}|dev))$/.test(k))await caches.delete(k);\
await self.registration.unregister();})()));\n";

/// Our cache names, exactly, as the worker, the kill worker and
/// `features/pwa.js` write them: `qd-pages` and `qd-assets-<version>`.
pub const OUR_CACHES: &str = "/^qd-(pages|assets-([0-9a-f]{16}|dev))$/";

/// The template markers `cargo xtask assets` replaces; disk mode fills them
/// here.
const VERSION_MARKER: &str = "\"__QD_VERSION__\"";
const PRECACHE_MARKER: &str = "[\"__QD_PRECACHE__\"]";

/// `GET /sw.js`.
pub async fn worker(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let body = if state.config().pwa.enabled {
        match crate::assets::worker() {
            Some(script) => fill_dev(script),
            None => return not_found(),
        }
    } else {
        Cow::Borrowed(KILL)
    };
    // Weak: the coding differs per request. A hash of this build's bytes
    // (the same in every process of one binary) is all a validator needs.
    let mut hasher = DefaultHasher::new();
    body.hash(&mut hasher);
    let etag = format!("W/\"{:016x}\"", hasher.finish());
    if headers
        .get_all(IF_NONE_MATCH)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .any(|tag| tag.trim().trim_start_matches("W/") == etag.trim_start_matches("W/"))
    {
        return (
            StatusCode::NOT_MODIFIED,
            [(CACHE_CONTROL, WORKER_CACHE), (ETAG, etag.as_str())],
        )
            .into_response();
    }
    let mut response = assets::compressed(body.into_owned(), JS_TYPE, WORKER_CACHE, &headers);
    if let Ok(value) = HeaderValue::from_str(&etag) {
        response.headers_mut().insert(ETAG, value);
    }
    response
}

/// The template as disk mode reads it, with a development version and an
/// empty precache list; a filled worker passes unchanged.
fn fill_dev(script: Cow<'static, str>) -> Cow<'static, str> {
    if script.contains(VERSION_MARKER) {
        Cow::Owned(
            script
                .replacen(VERSION_MARKER, "\"dev\"", 1)
                .replacen(PRECACHE_MARKER, "[]", 1),
        )
    } else {
        script
    }
}

fn not_found() -> Response {
    (
        StatusCode::NOT_FOUND,
        [
            (CONTENT_TYPE, "text/plain; charset=utf-8"),
            (CACHE_CONTROL, NO_STORE),
        ],
        "not found",
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE: &str = include_str!("../../../../web/sw.js");

    /// The one line `const NAME = [...];` of the template, as its strings.
    fn list(name: &str) -> Vec<String> {
        let start = TEMPLATE
            .find(&format!("const {name} = ["))
            .unwrap_or_else(|| panic!("const {name} in web/sw.js"));
        let line = TEMPLATE[start..].lines().next().unwrap();
        let inner = &line[line.find('[').unwrap() + 1..line.rfind(']').unwrap()];
        inner
            .split(',')
            .map(|s| s.trim().trim_matches('"').to_owned())
            .filter(|s| !s.is_empty())
            .collect()
    }

    /// The scope guard of R2-PLAN § 2.6: the worker answers the two home
    /// pages, `/assets/*` and three fixed names (files without a query,
    /// R2-sec n1), nothing else.
    #[test]
    fn the_worker_answers_only_the_listed_requests() {
        assert_eq!(list("HOME"), ["/", "/en/"]);
        let fixed = list("FIXED");
        assert_eq!(
            fixed,
            [
                "/favicon.ico",
                "/apple-touch-icon.png",
                "/manifest.webmanifest"
            ]
        );
        for name in &fixed {
            assert!(
                assets::FIXED_NAMES.contains(&&name[1..]),
                "{name} is a fixed name"
            );
        }
        // The one function that decides, and the three answers it gives.
        let route = &TEMPLATE[TEMPLATE.find("function route(").unwrap()..];
        let route = &route[..route.find("\n}\n").unwrap()];
        for needle in [
            "if (request.method !== \"GET\") return \"\";",
            "if (url.origin !== self.location.origin) return \"\";",
            "if (request.mode === \"navigate\") return HOME.includes(url.pathname) ? \"page\" : \"\";",
            // R2-sec n1: no query variant of a file fills the cache.
            "if (url.search) return \"\";",
            "if (url.pathname.startsWith(\"/assets/\")) return \"asset\";",
            "return FIXED.includes(url.pathname) ? \"fixed\" : \"\";",
        ] {
            assert!(route.contains(needle), "route() lacks {needle}");
        }
        assert_eq!(route.matches("return").count(), 6, "{route}");
        // /api/* is never named, so never handled.
        assert!(!TEMPLATE.contains("\"/api"), "the worker names /api");
        // respondWith only through route()'s three kinds.
        assert_eq!(TEMPLATE.matches(".respondWith(").count(), 3);
    }

    /// R2-sec n4: one exact list of our cache names wherever caches are
    /// deleted; the dev version is the one disk mode fills in.
    #[test]
    fn caches_are_deleted_by_their_exact_names() {
        let pwa = include_str!("../../../../web/js/features/pwa.js");
        assert!(TEMPLATE.contains(&format!("const OURS = {OUR_CACHES};")));
        assert!(pwa.contains(&format!("const OURS = {OUR_CACHES};")));
        for script in [TEMPLATE, pwa, KILL] {
            assert!(!script.contains("startsWith(\"qd-"), "{script}");
        }
        assert!(fill_dev(Cow::Borrowed(TEMPLATE)).contains("const VERSION = \"dev\";"));
    }

    #[test]
    fn markers_are_present_once_and_disk_mode_fills_them() {
        assert_eq!(TEMPLATE.matches(VERSION_MARKER).count(), 1);
        assert_eq!(TEMPLATE.matches(PRECACHE_MARKER).count(), 1);
        let dev = fill_dev(Cow::Borrowed(TEMPLATE));
        assert!(dev.contains("const VERSION = \"dev\";"));
        assert!(dev.contains("const PRECACHE = [];"));
        let filled = Cow::Borrowed("const VERSION = \"abc\";");
        assert!(matches!(fill_dev(filled), Cow::Borrowed(_)));
    }

    #[test]
    fn kill_worker_deletes_our_caches_and_unregisters() {
        assert!(KILL.contains("skipWaiting()"));
        assert!(KILL.contains(&format!("if({OUR_CACHES}.test(k))")));
        assert!(
            !KILL.contains("startsWith"),
            "a prefix would reach other apps"
        );
        assert!(KILL.contains("self.registration.unregister()"));
        assert!(
            !KILL.contains("fetch"),
            "the kill worker handles no request"
        );
    }
}
