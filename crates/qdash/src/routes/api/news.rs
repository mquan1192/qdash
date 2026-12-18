//! `GET /api/news` (D1, D2; owner task R1-13). Shape: R1-PLAN § Seams
//! "/api/news": one envelope per list (`domestic`, `world`), value
//! `{ "items": [...] }`; headlines are Vietnamese in both languages.

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use qdash_data::hub::{Limits, Part, Snapshot};
use qdash_data::sources::news::{Item, List, News as Lists};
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
            (
                list(req, &snap, "domestic", |n| &n.domestic),
                list(req, &snap, "world", |n| &n.world),
            )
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
fn list(
    req: &Req<'_>,
    snap: &Snapshot<Lists>,
    part: &'static str,
    pick: impl Fn(&Lists) -> &Vec<Item>,
) -> Sourced {
    let env = snap.part(req.now, Limits::of(&snap.policy), |n| {
        let items = pick(n);
        Some(Part::of(&List { items }, None).empty(items.is_empty()))
    });
    let held = snap.value.clone();
    let items = held.as_deref().map(|v| pick(&v.value).as_slice());
    req.sourced("news", Some(part), env, items, view::list_text)
}
