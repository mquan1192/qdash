//! The page shell end to end through the router (R0-09, R0-12): `/`, `/en/`,
//! the 404 page, the redirects, the CSP hash of the inlined bootstrap and
//! the shape of `/api/status`. Health checks are off (every app unknown);
//! `crates/qdash-data` tests the checker itself.

use std::collections::BTreeSet;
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
use sha2::{Digest, Sha256};
use tower::ServiceExt;

const EXAMPLE: &str = include_str!("../../../config/example/qdash.toml");

fn config() -> Config {
    qdash_config::load_str(EXAMPLE, "config/example/qdash.toml")
        .expect("example config loads")
        .config
}

fn app() -> (Router, AppState) {
    let config = Arc::new(config());
    let http = Http::new(HttpOptions::default());
    let store = Store::new(&std::env::temp_dir().join("qdash-pages-test-no-dir/none"));
    let hub = Hub::new(
        SystemClock::shared(),
        http,
        store,
        Zone::from_minutes(config.utc_offset_minutes()),
    );
    let assets = qdash::assets::load().expect("assets");
    let state = AppState::new(config, assets, hub, Hooks::default(), false).expect("state");
    let router = qdash::routes::router(state.clone(), LoadTime::default(), CspReports::default());
    (router, state)
}

struct Reply {
    status: StatusCode,
    headers: Vec<(String, String)>,
    body: String,
}

impl Reply {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}

async fn call(app: &Router, method: Method, path: &str, cookie: Option<&str>) -> Reply {
    let mut request = Request::builder().method(method).uri(path);
    if let Some(c) = cookie {
        request = request.header("cookie", c);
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
    Reply {
        status,
        headers,
        body: String::from_utf8(body.to_vec()).expect("utf-8 body"),
    }
}

fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = u32::from(b[0]) << 16 | u32::from(b[1]) << 8 | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The bytes between the first `<script>` and its `</script>`.
fn inline_boot(body: &str) -> &str {
    let start = body.find("<script>").expect("inline bootstrap") + "<script>".len();
    let end = body[start..].find("</script>").unwrap() + start;
    &body[start..end]
}

fn assert_page_rules(reply: &Reply, lang: &str) {
    let body = &reply.body;
    assert!(body.starts_with("<!doctype html>"), "doctype first");
    assert!(body.contains(&format!("<html lang=\"{lang}\" data-theme=\"")));
    // the bootstrap is the first thing after <meta charset>, before any CSS:
    // the theme is decided before first paint
    let charset = body.find("<meta charset=\"utf-8\">").unwrap();
    let script = body.find("<script>").unwrap();
    let css = body.find("rel=\"stylesheet\"").unwrap();
    assert!(charset < script && script < css);
    assert_eq!(
        &body[charset + "<meta charset=\"utf-8\">".len()..script],
        "\n"
    );
    // the CSP allows exactly the bytes the page inlines
    let digest = Sha256::digest(inline_boot(body).as_bytes());
    let hash = format!("'sha256-{}'", base64(&digest));
    let csp = reply.header("content-security-policy").expect("CSP header");
    assert!(csp.contains(&format!("script-src 'self' {hash}")), "{csp}");
    assert!(csp.contains("require-trusted-types-for 'script'"));
    assert!(csp.contains("style-src 'self';"));
    // one inline script only (plus the JSON island, which is data)
    assert_eq!(body.matches("<script>").count(), 1);
    assert!(!body.contains(" style=\""));
    assert!(!body.contains("<style"));
    // the island is valid JSON with nothing that could close the element
    let start = body.find("id=\"qd-strings\">").unwrap() + "id=\"qd-strings\">".len();
    let end = body[start..].find("</script>").unwrap() + start;
    let island: serde_json::Value = serde_json::from_str(&body[start..end]).expect("island JSON");
    assert_eq!(island["lang"], lang);
    assert_eq!(island["status"]["url"], "/api/status");
}

#[tokio::test]
async fn home_pages_render_in_both_languages() {
    let (app, state) = app();
    let config = state.config();
    for (path, lang) in [("/", "vi"), ("/en/", "en")] {
        let reply = call(&app, Method::GET, path, None).await;
        assert_eq!(reply.status, StatusCode::OK, "{path}");
        assert!(
            reply
                .header("content-type")
                .unwrap()
                .starts_with("text/html")
        );
        assert_eq!(reply.header("cache-control"), Some("no-cache"));
        assert_page_rules(&reply, lang);
        let l = if lang == "vi" {
            qdash_config::Lang::Vi
        } else {
            qdash_config::Lang::En
        };
        for app in &config.apps {
            let name = app.name.get_ref().get(l);
            assert!(reply.body.contains(name), "{path}: app {name}");
            // health is off in this test: every tile says unknown
            assert!(
                reply.body.contains(&format!(
                    "data-svc=\"{}\" data-state=\"unknown\"",
                    app.id.get_ref()
                )),
                "{path}: tile {}",
                app.id.get_ref()
            );
        }
        let source = if lang == "vi" {
            "Mã nguồn qdash"
        } else {
            "qdash source code"
        };
        assert!(reply.body.contains(source), "{path}: footer source link");
        assert!(
            reply
                .body
                .contains(&format!("v{}", env!("CARGO_PKG_VERSION")))
        );
    }
    let vi = call(&app, Method::GET, "/", None).await;
    assert!(
        vi.headers
            .iter()
            .any(|(k, v)| k == "vary" && v.contains("Cookie")),
        "Vary: Cookie on /"
    );
}

/// § 6 test 4, second half: no isolation marks in either page, and every
/// card name of the example config shows up in both languages.
#[tokio::test]
async fn pages_have_no_isolation_marks_and_show_every_card_name() {
    let (app, state) = app();
    let config = state.config();
    for (path, l) in [
        ("/", qdash_config::Lang::Vi),
        ("/en/", qdash_config::Lang::En),
    ] {
        let reply = call(&app, Method::GET, path, None).await;
        assert!(
            !reply
                .body
                .contains(['\u{2068}', '\u{2069}', '\u{27E6}', '\u{27E7}']),
            "{path}: isolation mark or missing-key marker"
        );
        let mut names: Vec<&str> = Vec::new();
        for app in &config.apps {
            names.push(app.name.get_ref().get(l));
        }
        for cat in config
            .bookmarks
            .iter()
            .filter(|b| b.section != qdash_config::model::Section::Door)
        {
            names.push(cat.title.get_ref().get(l));
        }
        for cat in &config.bookmarks {
            for link in &cat.links {
                names.push(link.name.get_ref().get(l));
            }
        }
        if let Some(dd) = &config.dudinh {
            names.push(dd.name.get_ref().get(l));
        }
        for name in names {
            let escaped = name
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('\'', "&#x27;");
            assert!(
                reply.body.contains(name) || reply.body.contains(&escaped),
                "{path}: card name {name:?} missing"
            );
        }
    }
}

#[tokio::test]
async fn language_cookie_and_slash_redirects() {
    let (app, _) = app();
    let reply = call(&app, Method::GET, "/", Some("qdash_lang=en")).await;
    assert_eq!(reply.status, StatusCode::FOUND);
    assert_eq!(reply.header("location"), Some("/en/"));
    assert_eq!(reply.header("cache-control"), Some("private, no-store"));
    let reply = call(&app, Method::GET, "/", Some("qdash_lang=vi")).await;
    assert_eq!(reply.status, StatusCode::OK);
    let reply = call(&app, Method::GET, "/en/", Some("qdash_lang=vi")).await;
    assert_eq!(reply.status, StatusCode::OK, "/en/ never redirects");
    let reply = call(&app, Method::GET, "/en", None).await;
    assert_eq!(reply.status, StatusCode::PERMANENT_REDIRECT);
    assert_eq!(reply.header("location"), Some("/en/"));
}

#[tokio::test]
async fn not_found_is_designed_and_never_cached() {
    let (app, _) = app();
    for (path, lang) in [("/nope", "vi"), ("/en/nope", "en")] {
        let reply = call(&app, Method::GET, path, None).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(reply.header("cache-control"), Some("no-store"));
        assert_page_rules(&reply, lang);
        assert!(reply.body.contains("404"));
    }
    // a query string is never echoed
    let reply = call(&app, Method::GET, "/x?q=%3Cscript%3E", None).await;
    assert!(!reply.body.contains("%3Cscript") && !reply.body.contains("q="));
    // reserved prefixes get a plain 404, other methods 405
    let reply = call(&app, Method::GET, "/api/nope", None).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert!(!reply.body.contains("<html"));
    let reply = call(&app, Method::POST, "/nope", None).await;
    assert_eq!(reply.status, StatusCode::METHOD_NOT_ALLOWED);
}

/// R0 security review m5: unknown paths reuse one rendered, compressed page
/// per language, coding and second, and the cache never mixes languages.
#[tokio::test]
async fn not_found_is_rendered_once_per_second_and_language() {
    use std::io::Read;
    let (app, state) = app();
    let first = state.now();
    for i in 0..40 {
        let (path, lang) = if i % 2 == 0 {
            (format!("/x{i}"), "vi")
        } else {
            (format!("/en/x{i}"), "en")
        };
        let request = Request::builder()
            .uri(&path)
            .header("accept-encoding", "br")
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(response.headers()["content-encoding"], "br");
        assert_eq!(response.headers()["cache-control"], "no-store");
        let packed = to_bytes(response.into_body(), 1 << 22).await.unwrap();
        let mut html = String::new();
        brotli::Decompressor::new(&packed[..], 4096)
            .read_to_string(&mut html)
            .unwrap();
        assert!(html.contains(&format!("<html lang=\"{lang}\"")), "{path}");
    }
    // Plain requests are a third and fourth entry, not a copy of the br one.
    let plain = call(&app, Method::GET, "/en/y", None).await;
    assert_page_rules(&plain, "en");
    let seconds = u64::try_from(state.now() - first + 1).unwrap();
    assert!(
        state.not_found.renders() <= 3 * seconds,
        "{} renders in {seconds} s",
        state.not_found.renders()
    );
}

/// R1-21 m4: `/` and `/en/` are rendered at most once per second while
/// nothing changes, and again as soon as a source or the status changes.
#[tokio::test]
async fn home_is_rendered_once_per_second_until_the_data_changes() {
    let (app, state) = app();
    // Twenty requests in one second: at most one render (retried if the
    // second turns during the loop; on a retry the new second may already
    // hold the copy the late requests of the last round made, so 0 renders).
    loop {
        let (second, before) = (state.now(), state.home.renders());
        let mut bodies = BTreeSet::new();
        for _ in 0..20 {
            let r = call(&app, Method::GET, "/en/", None).await;
            assert_page_rules(&r, "en");
            bodies.insert(r.body);
        }
        if state.now() == second {
            assert!(state.home.renders() - before <= 1);
            assert!(state.home.renders() >= 1);
            assert_eq!(bodies.len(), 1);
            break;
        }
    }
    // A finished check changes the status: rendered again at once, with it.
    // Each round brings another app up: a retry (the second turned) must not
    // record a status the page already shows.
    for id in ["astrology", "law", "plans", "stocks", "passwords", "files"] {
        let second = state.now();
        let before = call(&app, Method::GET, "/en/", None).await.body;
        let renders = state.home.renders();
        assert!(
            state
                .health
                .record(id, qdash_data::health::Outcome::Ok { latency_ms: 20 })
        );
        let after = call(&app, Method::GET, "/en/", None).await.body;
        if state.now() == second {
            assert_eq!(state.home.renders(), renders + 1);
            assert_ne!(before, after, "the new status is on the page");
            return;
        }
    }
    panic!("the second turned in every round");
}

#[tokio::test]
async fn api_status_has_the_rq08_shape() {
    let (app, state) = app();
    let reply = call(&app, Method::GET, "/api/status", None).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.header("cache-control"), Some("no-store"));
    assert!(
        reply
            .header("content-type")
            .unwrap()
            .starts_with("application/json")
    );
    let v: serde_json::Value = serde_json::from_str(&reply.body).unwrap();
    let keys = |v: &serde_json::Value| -> BTreeSet<String> {
        v.as_object().unwrap().keys().cloned().collect()
    };
    let set = |k: &[&str]| -> BTreeSet<String> { k.iter().map(|s| (*s).to_owned()).collect() };
    assert_eq!(
        keys(&v),
        set(&[
            "schema",
            "build",
            "generated_at",
            "checker",
            "summary",
            "services"
        ])
    );
    // the page carries the same build, so an open tab sees a new release
    let build = v["build"].as_str().unwrap();
    assert!(build.starts_with(env!("CARGO_PKG_VERSION")), "{build}");
    let page = call(&app, Method::GET, "/", None).await.body;
    assert!(page.contains(&format!("data-build=\"{build}\"")));
    assert_eq!(v["schema"], 1);
    assert_eq!(
        keys(&v["checker"]),
        set(&["state", "interval_s", "stale_after_s"])
    );
    assert_eq!(v["checker"]["interval_s"], 60);
    assert_eq!(v["checker"]["stale_after_s"], 150);
    assert_eq!(
        keys(&v["summary"]),
        set(&["total", "up", "slow", "down", "unknown"])
    );
    let config = state.config();
    assert_eq!(v["summary"]["total"], config.apps.len());
    assert_eq!(v["summary"]["unknown"], config.apps.len());
    let services = v["services"].as_array().unwrap();
    let ids: Vec<&str> = services.iter().map(|s| s["id"].as_str().unwrap()).collect();
    let want: Vec<&str> = config
        .apps
        .iter()
        .map(|a| a.id.get_ref().as_str())
        .collect();
    assert_eq!(ids, want, "config order");
    for s in services {
        assert_eq!(
            keys(s),
            set(&[
                "id",
                "state",
                "since",
                "checked_at",
                "age_s",
                "latency_ms",
                "latency_median_ms",
                "stale"
            ])
        );
        assert_eq!(s["state"], "unknown");
        assert!(s["checked_at"].is_null());
    }
}

#[test]
fn boot_modules_follow_the_registry() {
    let registry = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/js/registry.js"),
    )
    .unwrap();
    let boot: BTreeSet<String> = registry
        .lines()
        // A stub is never started, so it is not preloaded either.
        .filter(|l| l.contains("when: \"boot\"") && !l.contains("stub: true"))
        .filter_map(|l| {
            let s = l.find("import(\"./")? + "import(\"./".len();
            Some(format!("js/{}", &l[s..s + l[s..].find('"')?]))
        })
        .collect();
    assert!(!boot.is_empty());
    let preloaded: BTreeSet<String> = qdash::views::BOOT_MODULES
        .iter()
        .filter(|m| m.starts_with("js/features/"))
        .map(|m| (*m).to_owned())
        .collect();
    assert_eq!(
        preloaded, boot,
        "BOOT_MODULES features = registry boot features"
    );
    let web = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web");
    for m in qdash::views::BOOT_MODULES {
        assert!(web.join(m).is_file(), "{m}");
    }
    for (_, file) in qdash::views::icons::ICONS {
        assert!(web.join(file).is_file(), "{file}");
    }
}
