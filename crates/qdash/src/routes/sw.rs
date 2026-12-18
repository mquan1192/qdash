//! `GET /sw.js`, the service worker script (R2-PLAN § 2.6, RQ-09). Its
//! response takes the worker's own small policy by path
//! (`qplat_web::security::SERVICE_WORKER_PATH`).
//!
//! R2-02 stub: no worker yet, so a plain `404`, never stored, and never the
//! designed HTML page (a browser asked for a script). R2-06 serves
//! `web/sw.js` here with `Cache-Control: no-cache`, and with `[pwa] enabled
//! = false` a worker that deletes its caches and unregisters itself.

use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use qplat_web::assets::NO_STORE;

/// `GET /sw.js`.
pub async fn worker() -> Response {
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
