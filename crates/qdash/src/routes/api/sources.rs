//! `GET /api/sources`: how every live data source stands, for the home
//! operator's monitor. States, ages and kinds of error only: no value, no
//! address and no message of an upstream.

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;
use qdash_data::clock::rfc3339;
use qdash_data::hub::SourceStatus;
use qdash_data::source;
use qplat_web::assets::NO_STORE;
use serde::Serialize;

use crate::state::AppState;

#[derive(Serialize)]
struct Body {
    schema: u32,
    generated_at: String,
    /// Every source is [`healthy`]: one field for a monitor to watch.
    ok: bool,
    sources: Vec<SourceStatus>,
}

pub async fn sources(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let sources = state.hub.status();
    let body = Body {
        schema: super::SCHEMA,
        generated_at: rfc3339(state.clock.now()),
        ok: sources.iter().all(healthy),
        sources,
    };
    super::json(&body, NO_STORE, &headers)
}

/// A single failed attempt between good ones is normal; a second one in a
/// row, or a value past its age, is worth a look.
fn healthy(s: &SourceStatus) -> bool {
    matches!(s.state, source::State::Fresh) && s.failures < 2
}
