//! Sign-in (1.9.0): off by default without a trace; on, the page is the same
//! for every visitor and the pet answers only to a session. A whole sign-in
//! needs a sign-in service: that part is tested in the `qid` repository, and
//! the panel against a stand-in in `tests/browser/specs/account.spec.mjs`.

use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use qdash::account::Account;
use qdash::state::{AppState, Hooks};
use qdash_data::clock::{FakeClock, Zone};
use qdash_data::http::{Http, HttpOptions};
use qdash_data::hub::Hub;
use qdash_data::store::Store;
use qplat_web::ops::LoadTime;
use qplat_web::security::CspReports;
use tower::ServiceExt;

const EXAMPLE: &str = include_str!("../../../config/example/qdash.toml");

/// The example page; `account`: what `[account]` says, sign-in on if given.
fn app(account: Option<&str>) -> Router {
    let text = match account {
        Some(keys) => EXAMPLE.replace(
            "[account]\nenabled = false",
            &format!("[account]\nenabled = true\n{keys}#"),
        ),
        None => EXAMPLE.to_owned(),
    };
    let text = match account {
        Some(k) if k.contains("button") => text.replace("\nbutton = false", "\n#"),
        _ => text,
    };
    let config = Arc::new(
        qdash_config::load_str(&text, "t.toml")
            .expect("config")
            .config,
    );
    let hub = Hub::new(
        FakeClock::new("2026-12-30T03:00:00Z".parse().unwrap()),
        Http::new(HttpOptions::default()),
        Store::in_memory(),
        Zone::from_minutes(420),
    );
    let assets = qdash::assets::load().expect("assets");
    let on = config.account.enabled;
    let state = AppState::new(config, assets, hub, Hooks::default(), false).expect("state");
    if on {
        let env = |k: &str| {
            Some(match k {
                "QID_CLIENT_ID" | "QID_CLIENT_SECRET" => "test".to_owned(),
                "QID_REDIRECT_URL" => "https://qhome.test/auth/callback".to_owned(),
                "QID_ISSUER" => "http://localhost:9/auth/v1/".to_owned(),
                _ => return None,
            })
        };
        let qid =
            qid_client::Config::from_lookup("dashboard", qid_client::Access::OpenByDefault, env)
                .expect("sign-in config");
        // nothing is ever written: no request here has a session
        let account = Account::new(qid, &PathBuf::from("/nonexistent")).expect("account");
        assert!(state.account.set(account).is_ok());
    }
    qdash::routes::router(state, LoadTime::default(), CspReports::default())
}

async fn call(
    app: &Router,
    method: Method,
    path: &str,
    headers: &[(&str, &str)],
) -> (StatusCode, Option<String>, String) {
    let mut request = Request::builder().method(method).uri(path);
    for (k, v) in headers {
        request = request.header(*k, *v);
    }
    let body = Body::from(r#"{"sign":"ngo","name":""}"#);
    let response = app
        .clone()
        .oneshot(request.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let cache = response
        .headers()
        .get("cache-control")
        .map(|v| v.to_str().unwrap().to_owned());
    let body = to_bytes(response.into_body(), 1 << 22).await.unwrap();
    (status, cache, String::from_utf8_lossy(&body).into_owned())
}

#[tokio::test]
async fn off_leaves_no_trace() {
    let app = app(None);
    let (_, _, html) = call(&app, Method::GET, "/", &[]).await;
    for gone in ["/auth/", "qd-me", "pet-egg", "chip--me"] {
        assert!(!html.contains(gone), "{gone}");
    }
    for path in ["/api/me", "/api/pet", "/auth/qid.js", "/auth/login"] {
        let (status, _, _) = call(&app, Method::GET, path, &[]).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
    }
}

#[tokio::test]
async fn on_the_page_is_the_same_for_everyone() {
    let app = app(Some(""));
    for path in ["/", "/en/", "/nope"] {
        let (_, _, guest) = call(&app, Method::GET, path, &[]).await;
        let cookies = [("cookie", "__Host-qid_session=abc; qid_sso=1")];
        let (_, _, other) = call(&app, Method::GET, path, &cookies).await;
        // the render time is the one thing that may differ
        let still = |h: &str| {
            let at = h.find("data-rendered=\"").unwrap() + 15;
            format!("{}{}", &h[..at], &h[at + h[at..].find('"').unwrap()..])
        };
        assert_eq!(still(&guest), still(&other), "{path}");
        assert!(guest.contains(" data-account"));
        assert!(guest.contains("id=\"qd-me\""));
        assert!(!guest.contains("chip--in"), "the guests' button is off");
        assert!(!guest.contains("missing:"), "{path}: a text is missing");
    }
    let (_, _, html) = call(&app, Method::GET, "/", &[]).await;
    assert!(html.contains("ty:Tý (chuột)|suu:Sửu (trâu)"));
    assert!(html.contains("data-tet-line=\"Tết {year} là ngày {date}.\""));
    assert!(html.contains("pet-egg"));
}

#[tokio::test]
async fn the_guests_button_has_its_own_switch() {
    let app = app(Some("button = true\n"));
    let (_, _, html) = call(&app, Method::GET, "/en/", &[]).await;
    assert!(html.contains("chip--in\" href=\"/auth/login?next=/en/\""));
}

#[tokio::test]
async fn a_pet_needs_a_session() {
    let app = app(Some(""));
    let same = ("origin", "https://qhome.test");
    let json = ("content-type", "application/json");
    let api = ("sec-fetch-mode", "cors");
    for (method, path) in [
        (Method::GET, "/api/pet"),
        (Method::PUT, "/api/pet"),
        (Method::DELETE, "/api/pet"),
        (Method::GET, "/api/pet/export"),
    ] {
        let (status, cache, body) = call(&app, method.clone(), path, &[same, json, api]).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {path}: {body}");
        assert_eq!(cache.as_deref(), Some("no-store"), "{method} {path}");
    }
    // a write from another site is refused before the session is looked at
    for method in [Method::PUT, Method::DELETE] {
        let other = ("origin", "https://law.qhome.test");
        let (status, _, _) = call(&app, method, "/api/pet", &[other, json]).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }
    let (status, cache, body) = call(&app, Method::GET, "/api/me", &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cache.as_deref(), Some("no-store"));
    assert!(body.contains("\"signed_in\":false"));
}

#[tokio::test]
async fn the_silent_sign_in_may_use_a_frame() {
    let csp = async |app: &Router, path: &str, cookie: &str| {
        let request = Request::builder()
            .uri(path)
            .header("cookie", cookie)
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let header = |name: &str| {
            response
                .headers()
                .get(name)
                .map(|v| v.to_str().unwrap().to_owned())
                .unwrap_or_default()
        };
        (header("content-security-policy"), header("x-frame-options"))
    };
    let on = app(Some(""));
    let (page, frame_options) = csp(&on, "/", "").await;
    let frames = page
        .split("; ")
        .find(|d| d.starts_with("frame-src "))
        .unwrap();
    assert!(frames.starts_with("frame-src 'self' "), "{frames}");
    assert!(frames.contains(" https://id.qhome.cloud"), "{frames}");
    assert_eq!(frame_options, "DENY");
    // the page that ends the frame may be framed by this origin, and only it
    let (done, frame_options) = csp(&on, "/auth/silent-done", "").await;
    assert_eq!(done, "default-src 'none'; frame-ancestors 'self'");
    assert_eq!(frame_options, "SAMEORIGIN");

    let off = app(None);
    let (page, _) = csp(&off, "/", "").await;
    assert!(!page.contains("id.qhome.cloud"), "{page}");
    assert!(!page.contains("frame-src 'self'"), "{page}");
}
