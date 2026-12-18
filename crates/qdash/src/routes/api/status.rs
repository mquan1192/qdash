//! `GET /api/status` (RQ-08): the checker's memory, read now; never starts a
//! check. Owner: R1-14 (door).

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;
use qplat_web::assets::NO_STORE;

use crate::state::AppState;

/// `GET /api/status`.
pub async fn status(State(state): State<AppState>, headers: HeaderMap) -> Response {
    super::json(&state.health.status(), NO_STORE, &headers)
}
