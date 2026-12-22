//! `GET /api/status` (RQ-08): the checker's memory, read now; never starts a
//! check. `build` names the running binary: the page carries the one that
//! rendered it (`<html data-build>`), so an open tab learns of a new release
//! (`features/status.js`). Owner: R1-14 (door).

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;
use qplat_web::assets::NO_STORE;
use serde::Serialize;

use crate::state::AppState;

#[derive(Serialize)]
struct Body<T> {
    build: &'static str,
    #[serde(flatten)]
    status: T,
}

/// `GET /api/status`.
pub async fn status(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let body = Body {
        build: crate::routes::build(),
        status: state.health.status(),
    };
    super::json(&body, NO_STORE, &headers)
}
