//! `GET /api/calendar/{yyyy-mm}` (B1a; owner task R1-10): the month grid of
//! `qdash_data::calendar::month`, language-free and the same for every
//! visitor. Years 1900–2100, else `404`. R1-10 switches `Cache-Control` to
//! `public, max-age=3600` (ARCHITECTURE-D0 § 3.1) once the grid is real;
//! the stub answers `no-store` so no empty grid is cached.

use axum::extract::{Path, State};
use axum::http::header::CACHE_CONTROL;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use qdash_data::calendar;
use qplat_web::assets::NO_STORE;

use super::json;
use crate::state::AppState;

/// `GET /api/calendar/{month}`.
pub async fn calendar(
    State(state): State<AppState>,
    Path(month): Path<String>,
    headers: HeaderMap,
) -> Response {
    let config = state.config();
    let slots = state.sources();
    let held = slots
        .holidays
        .as_ref()
        .and_then(|slot| slot.snapshot().value);
    let grid = calendar::parse_month(&month).and_then(|(y, m)| {
        calendar::month(
            y,
            m,
            config.utc_offset_minutes(),
            held.as_deref().map(|v| &v.value),
        )
    });
    match grid {
        Some(grid) => json(&grid, NO_STORE, &headers),
        None => (
            StatusCode::NOT_FOUND,
            [(CACHE_CONTROL, NO_STORE)],
            "not found",
        )
            .into_response(),
    }
}
