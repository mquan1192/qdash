//! `GET /api/calendar/{yyyy-mm}` (B1a; owner task R1-10): the month grid of
//! `qdash_data::calendar::month`, language-free without `?lang=`; with it
//! each day has its reading in words (`text`). The same for every visitor,
//! so it is cached for an hour (`public, max-age=3600`,
//! ARCHITECTURE-D0 § 3.1; a new holiday file shows within the hour). Years
//! 1900–2100, else `404` with `no-store`.

use axum::extract::{Path, Query, State};
use axum::http::header::CACHE_CONTROL;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use qdash_data::calendar;
use qplat_web::assets::NO_STORE;

use super::{LangQuery, json};
use crate::state::AppState;
use crate::views::calendar::reading_line;

/// `Cache-Control` of a month.
pub const CACHE: &str = "public, max-age=3600";

/// `GET /api/calendar/{month}`.
pub async fn calendar(
    State(state): State<AppState>,
    Path(month): Path<String>,
    Query(query): Query<LangQuery>,
    headers: HeaderMap,
) -> Response {
    let config = state.config();
    let slots = state.sources();
    let held = slots
        .holidays
        .as_ref()
        .and_then(|slot| slot.snapshot().value);
    let offset_min = config.utc_offset_minutes();
    let grid = calendar::parse_month(&month)
        .and_then(|(y, m)| calendar::month(y, m, offset_min, held.as_deref().map(|v| &v.value)));
    match grid {
        Some(mut grid) => {
            if let Some(lang) = query.lang() {
                for d in &mut grid.days {
                    d.text = Some(reading_line(&state.i18n, lang, d.date, offset_min, None));
                }
            }
            json(&grid, CACHE, &headers)
        }
        None => (
            StatusCode::NOT_FOUND,
            [(CACHE_CONTROL, NO_STORE)],
            "not found",
        )
            .into_response(),
    }
}
