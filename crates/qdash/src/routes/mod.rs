//! The closed route list of ARCHITECTURE-D0 § 3.1; a new top-level path needs
//! a line in that table first.

use axum::Router;
use axum::routing::get;
use qplat_web::ops::{self, BuildInfo, LoadTime};
use qplat_web::security::{self, CspReports};

use crate::state::AppState;

pub mod api;
pub mod embed;
pub mod pages;
pub mod sw;

/// The commit the binary was built from (`QDASH_COMMIT` at build time).
pub const COMMIT: &str = match option_env!("QDASH_COMMIT") {
    Some(c) => c,
    None => "unknown",
};

/// Every route, with the security headers on every response.
pub fn router(state: AppState, load_time: LoadTime, reports: CspReports) -> Router {
    let info = BuildInfo {
        name: env!("CARGO_PKG_NAME"),
        version: env!("CARGO_PKG_VERSION"),
        commit: COMMIT,
        config_loaded: load_time,
    };
    let policy = state.policy.clone();
    Router::new()
        .route("/", get(pages::home_vi))
        .route("/en/", get(pages::home_en))
        .route("/en", get(pages::en_slash))
        .route("/api/status", get(api::status))
        .route("/api/today", get(api::today::today))
        .route("/api/markets", get(api::markets::markets))
        .route("/api/news", get(api::news::news))
        .route("/api/calendar/{month}", get(api::calendar::calendar))
        .route("/sw.js", get(sw::worker))
        .route(embed::PATH, get(embed::tv))
        .fallback(pages::not_found)
        .with_state(state.clone())
        .merge(ops::router(info))
        .merge(security::report_router(reports))
        .merge(state.assets.router())
        .layer(security::layer(policy))
}
