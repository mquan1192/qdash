//! `/api/*` (ARCHITECTURE-D0 § 4.3). R0: `/api/status` (RQ-08). `/api/today`,
//! `/api/markets`, `/api/news` and `/api/calendar/{yyyy-mm}` come with R1.
//! Answers are language-free, `no-store`, and compressed per request.

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;
use qplat_web::assets::{self, NO_STORE};

use crate::state::AppState;

/// `GET /api/status`: the checker's memory, read now; never starts a check.
pub async fn status(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let body = serde_json::to_vec(&state.health.status()).unwrap_or_else(|_| b"{}".to_vec());
    assets::compressed(body, "application/json", NO_STORE, &headers)
}
