//! Ops routes for the home operator (ARCHITECTURE-D0 § 3.1, § 10):
//! `GET /healthz` and `GET /version`, both `Cache-Control: no-store`.
//!
//! `/healthz` answers `200 ok` as soon as the router serves: the app mounts
//! it only after its config is valid and the listener is up, and it never
//! looks at an upstream. `/version` gives name, version, commit and the
//! load time of the active config, which the app updates on each reload
//! through [`LoadTime`].

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::extract::State;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Json, Response};
use axum::routing::get;
use serde::Serialize;

/// Unix seconds of the active config's load, shared between the reloader
/// and `/version`. Unset until the first [`LoadTime::set`].
#[derive(Clone, Debug)]
pub struct LoadTime(Arc<AtomicI64>);

const UNSET: i64 = i64::MIN;

impl Default for LoadTime {
    fn default() -> Self {
        Self(Arc::new(AtomicI64::new(UNSET)))
    }
}

impl LoadTime {
    /// Records a load at `unix_secs`.
    pub fn set(&self, unix_secs: i64) {
        self.0.store(unix_secs, Ordering::Relaxed);
    }

    /// Records a load now (wall clock).
    pub fn set_now(&self) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX));
        self.set(now);
    }

    /// The last recorded load, if any.
    pub fn get(&self) -> Option<i64> {
        Some(self.0.load(Ordering::Relaxed)).filter(|t| *t != UNSET)
    }
}

/// What `/version` reports. `name`, `version` and `commit` are fixed at
/// build time (`env!("CARGO_PKG_VERSION")`, a commit from the build script).
#[derive(Clone, Debug)]
pub struct BuildInfo {
    pub name: &'static str,
    pub version: &'static str,
    pub commit: &'static str,
    pub config_loaded: LoadTime,
}

#[derive(Serialize)]
struct VersionBody<'a> {
    name: &'a str,
    version: &'a str,
    commit: &'a str,
    /// RFC 3339 UTC, or `null` before the first load.
    config_loaded: Option<String>,
}

/// `GET /healthz` and `GET /version` (`HEAD` follows `GET`; other methods
/// get 405).
pub fn router<S: Clone + Send + Sync + 'static>(info: BuildInfo) -> Router<S> {
    Router::new()
        .route("/healthz", get(healthz))
        .route("/version", get(version))
        .with_state(Arc::new(info))
}

async fn healthz() -> Response {
    (
        [
            (CACHE_CONTROL, "no-store"),
            (CONTENT_TYPE, "text/plain; charset=utf-8"),
        ],
        "ok",
    )
        .into_response()
}

async fn version(State(info): State<Arc<BuildInfo>>) -> Response {
    let body = VersionBody {
        name: info.name,
        version: info.version,
        commit: info.commit,
        config_loaded: info.config_loaded.get().map(crate::fmt::rfc3339_utc),
    };
    ([(CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request, StatusCode};
    use tower::ServiceExt;

    fn app(loaded: &LoadTime) -> Router {
        router(BuildInfo {
            name: "qdash",
            version: "0.1.0",
            commit: "abc1234",
            config_loaded: loaded.clone(),
        })
    }

    async fn call(
        app: Router,
        method: Method,
        path: &str,
    ) -> (StatusCode, Vec<(String, String)>, String) {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .body(Body::empty())
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        let status = response.status();
        let headers = response
            .headers()
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap().to_owned()))
            .collect();
        let body = to_bytes(response.into_body(), 1 << 16).await.unwrap();
        (status, headers, String::from_utf8(body.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn healthz_is_ok_and_not_cached() {
        let (status, headers, body) =
            call(app(&LoadTime::default()), Method::GET, "/healthz").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, "ok");
        assert!(headers.contains(&("cache-control".into(), "no-store".into())));
        assert!(headers.contains(&("content-type".into(), "text/plain; charset=utf-8".into())));
        let (status, _, body) = call(app(&LoadTime::default()), Method::HEAD, "/healthz").await;
        assert_eq!((status, body.as_str()), (StatusCode::OK, ""));
        let (status, _, _) = call(app(&LoadTime::default()), Method::POST, "/healthz").await;
        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    }

    #[tokio::test]
    async fn version_reports_the_build_and_the_config_load() {
        let loaded = LoadTime::default();
        let (status, headers, body) = call(app(&loaded), Method::GET, "/version").await;
        assert_eq!(status, StatusCode::OK);
        assert!(headers.contains(&("cache-control".into(), "no-store".into())));
        assert_eq!(
            body,
            r#"{"name":"qdash","version":"0.1.0","commit":"abc1234","config_loaded":null}"#
        );
        // A reload updates the same handle.
        loaded.set(1_797_528_600);
        let (_, _, body) = call(app(&loaded), Method::GET, "/version").await;
        assert!(
            body.ends_with(r#""config_loaded":"2026-12-17T17:30:00Z"}"#),
            "{body}"
        );
        loaded.set_now();
        assert!(loaded.get().is_some_and(|t| t > 1_797_528_600));
    }
}
