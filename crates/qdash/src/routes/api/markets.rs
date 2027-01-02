//! `GET /api/markets` (B7, B8, B8a; owner task R1-12). Shape: R1-PLAN
//! § Seams "/api/markets": one envelope per row (`usd`, `gold`, `fuel`),
//! each aged from its own `fetched_at` with its own limits, plus `dudinh`
//! with the age class computed at read time.

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use qdash_data::hub::{Limits, Part, Snapshot, to_json};
use qdash_data::sources::dudinh::{self, Latest};
use qdash_data::sources::markets::{self, DayPrices, Markets as Rows};
use qplat_web::assets::NO_STORE;
use serde::Serialize;

use super::{LangQuery, Req, SCHEMA, Sourced, json};
use crate::state::AppState;
use crate::views::kit::{Cx, Text};
use crate::views::markets as view;

#[derive(Debug, Serialize)]
pub struct Markets {
    pub schema: u32,
    pub generated_at: String,
    pub usd: Sourced,
    pub gold: Sourced,
    pub fuel: Sourced,
    pub dudinh: Sourced,
}

/// `GET /api/markets`.
pub async fn markets(
    State(state): State<AppState>,
    Query(query): Query<LangQuery>,
    headers: HeaderMap,
) -> Response {
    let config = state.config();
    let req = Req::new(&state, &config, &query);
    json(&answer(&state, &req), NO_STORE, &headers)
}

/// The answer at `req.now`.
pub fn answer(state: &AppState, req: &Req<'_>) -> Markets {
    let slots = state.sources();
    let (usd, gold, fuel) = match &slots.markets {
        Some(slot) => {
            let snap = slot.snapshot_at(req.now);
            (
                row(
                    req,
                    &snap,
                    "usd",
                    markets::USD_GOLD,
                    |m| m.usd.as_ref(),
                    |u| u.fetched_at,
                    view::usd_text,
                ),
                row(
                    req,
                    &snap,
                    "gold",
                    markets::USD_GOLD,
                    |m| m.gold.as_ref(),
                    |g| g.fetched_at,
                    view::gold_text,
                ),
                row(
                    req,
                    &snap,
                    "fuel",
                    markets::FUEL,
                    |m| m.fuel.as_ref(),
                    |f| f.fetched_at,
                    view::fuel_text,
                ),
            )
        }
        None => (
            req.absent("markets", Some("usd")),
            req.absent("markets", Some("gold")),
            req.absent("markets", Some("fuel")),
        ),
    };
    let dudinh = match &slots.dudinh {
        Some(slot) => {
            let snap = slot.snapshot_at(req.now);
            let env = snap.envelope_of(|video| {
                Some(to_json(&Latest {
                    video,
                    age_class: dudinh::age_class(video.published_at, req.now),
                }))
            });
            let value = snap.value.clone();
            req.sourced(
                "dudinh",
                None,
                env,
                value.as_deref().map(|v| &v.value),
                view::dudinh_text,
            )
        }
        None => req.absent("dudinh", None),
    };
    Markets {
        schema: SCHEMA,
        generated_at: req.generated_at(),
        usd,
        gold,
        fuel,
        dudinh,
    }
}

/// One row: its own time and limits (`Snapshot::part`).
fn row<T: Serialize>(
    req: &Req<'_>,
    snap: &Snapshot<Rows>,
    part: &'static str,
    limits: Limits,
    pick: impl Fn(&Rows) -> Option<&T>,
    as_of: impl Fn(&T) -> jiff::Timestamp,
    text: impl FnOnce(&Cx<'_>, &T, &[DayPrices]) -> Text,
) -> Sourced {
    let env = snap.part(req.now, limits, |m| {
        pick(m).map(|r| Part::of(r, Some(as_of(r))))
    });
    let held = snap.value.clone();
    let value = held.as_deref().and_then(|v| pick(&v.value));
    let history = held.as_deref().map_or(&[][..], |v| &v.value.history);
    req.sourced("markets", Some(part), env, value, |cx, v| {
        text(cx, v, history)
    })
}
