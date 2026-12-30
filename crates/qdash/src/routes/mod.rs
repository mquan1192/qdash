//! The closed route list of ARCHITECTURE-D0 § 3.1; a new top-level path needs
//! a line in that table first.

use axum::Router;
use axum::routing::get;
use qplat_web::ops::{self, BuildInfo, LoadTime};
use qplat_web::security::{self, CspReports};

use crate::account::Signed;
use crate::state::AppState;

pub mod api;
pub mod pages;
pub mod sw;

/// The commit the binary was built from (`QDASH_COMMIT` at build time).
pub const COMMIT: &str = match option_env!("QDASH_COMMIT") {
    Some(c) => c,
    None => "unknown",
};

/// The running binary as one word: `1.4.0-<commit>`.
pub fn build() -> &'static str {
    static BUILD: std::sync::LazyLock<String> =
        std::sync::LazyLock::new(|| format!("{}-{COMMIT}", env!("CARGO_PKG_VERSION")));
    &BUILD
}

/// Every route, with the security headers on every response.
pub fn router(state: AppState, load_time: LoadTime, reports: CspReports) -> Router {
    let info = BuildInfo {
        name: env!("CARGO_PKG_NAME"),
        version: env!("CARGO_PKG_VERSION"),
        commit: COMMIT,
        config_loaded: load_time,
    };
    let policy = state.policy.clone();
    // Sign-in (1.9.0): `/auth/*`, `/api/me` and `/api/pet`, only while on.
    let account = state.account.get().map_or_else(Router::new, |account| {
        account.qid.routes().merge(api::pet::router(Signed {
            app: state.clone(),
            account: account.clone(),
        }))
    });
    Router::new()
        .route("/", get(pages::home_vi))
        .route("/en/", get(pages::home_en))
        .route("/en", get(pages::en_slash))
        .route("/api/status", get(api::status))
        .route("/api/sources", get(api::sources::sources))
        .route("/api/today", get(api::today::today))
        .route("/api/markets", get(api::markets::markets))
        .route("/api/news", get(api::news::news))
        .route("/api/calendar/{month}", get(api::calendar::calendar))
        .route("/robots.txt", get(pages::robots))
        .route("/sw.js", get(sw::worker))
        .fallback(pages::not_found)
        .with_state(state.clone())
        .merge(account)
        .merge(ops::router(info))
        .merge(security::report_router(reports))
        .merge(state.assets.router())
        .layer(security::layer(policy))
}
