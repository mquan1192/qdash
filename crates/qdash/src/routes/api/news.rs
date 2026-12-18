//! `GET /api/news` (D1, D2; owner task R1-13). Shape: R1-PLAN § Seams
//! "/api/news": one envelope per list (`domestic`, `world`), value
//! `{ "items": [...] }`; headlines are Vietnamese in both languages. With
//! `?lang=` each list's `text` holds its row slots (`views::news::SLOTS`)
//! and "Cập nhật lúc HH:MM" (`at`).

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use qdash_data::hub::Snapshot;
use qdash_data::sources::news::News as Lists;
use qplat_web::assets::NO_STORE;
use serde::Serialize;

use super::{LangQuery, Req, SCHEMA, Sourced, json};
use crate::state::AppState;
use crate::views::news as view;

#[derive(Debug, Serialize)]
pub struct News {
    pub schema: u32,
    pub generated_at: String,
    pub domestic: Sourced,
    pub world: Sourced,
}

/// `GET /api/news`.
pub async fn news(
    State(state): State<AppState>,
    Query(query): Query<LangQuery>,
    headers: HeaderMap,
) -> Response {
    let config = state.config();
    let req = Req::new(&state, &config, &query);
    json(&answer(&state, &req), NO_STORE, &headers)
}

/// The answer at `req.now`.
pub fn answer(state: &AppState, req: &Req<'_>) -> News {
    let slots = state.sources();
    let (domestic, world) = match &slots.news {
        Some(slot) => {
            let snap = slot.snapshot_at(req.now);
            (list(req, &snap, "domestic"), list(req, &snap, "world"))
        }
        None => (
            req.absent("news", Some("domestic")),
            req.absent("news", Some("world")),
        ),
    };
    News {
        schema: SCHEMA,
        generated_at: req.generated_at(),
        domestic,
        world,
    }
}

/// One list, aged with the source (the feed's `generatedAt`).
fn list(req: &Req<'_>, snap: &Snapshot<Lists>, part: &'static str) -> Sourced {
    let env = view::envelope(snap, req.now, part);
    let held = snap.value.as_deref();
    let items = held.map(|v| view::pick(&v.value, part));
    let as_of = held.map(|v| v.as_of);
    req.sourced("news", Some(part), env, items, |cx, items| {
        view::text(cx, items, as_of)
    })
}
