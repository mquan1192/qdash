//! `GET /api/today` (B1, B2, B2a; owner task R1-09). Shape: R1-PLAN
//! § Seams "/api/today". R1-01 answers the envelopes; R1-09 adds the
//! computed blocks (`lunar`, `sun`, `moon`, `season`) and the `text` maps.

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use qdash_data::hub::{Part, to_json};
use qdash_data::sources::{holidays, occasions, weather};
use qplat_web::assets::NO_STORE;
use serde::Serialize;

use super::{LangQuery, Req, SCHEMA, Sourced, json};
use crate::state::AppState;
use crate::views::today as view;

/// How many upcoming days the countdown lists.
pub const UPCOMING: usize = 3;

#[derive(Debug, Serialize)]
pub struct Today {
    pub schema: u32,
    pub generated_at: String,
    /// Local date, `yyyy-mm-dd`.
    pub date: String,
    /// `+07:00`.
    pub utc_offset: String,
    pub almanac: Sourced,
    pub weather: Sourced,
    pub air: Sourced,
    pub holidays: Sourced,
}

/// `GET /api/today`.
pub async fn today(
    State(state): State<AppState>,
    Query(query): Query<LangQuery>,
    headers: HeaderMap,
) -> Response {
    let config = state.config();
    let req = Req::new(&state, &config, &query);
    json(&answer(&state, &req), NO_STORE, &headers)
}

/// The answer at `req.now`.
pub fn answer(state: &AppState, req: &Req<'_>) -> Today {
    let slots = state.sources();
    let zone = req.zone();
    let date = zone.date(req.now);
    let almanac = match &slots.almanac {
        Some(slot) => {
            let snap = slot.snapshot_at(req.now);
            let value = snap.value.clone();
            req.sourced(
                "almanac",
                None,
                snap.envelope(),
                value.as_deref().map(|v| &v.value),
                view::almanac_text,
            )
        }
        None => req.absent("almanac", None),
    };
    let (weather, air) = match &slots.weather {
        Some(slot) => {
            let snap = slot.snapshot_at(req.now);
            let value = snap.value.clone();
            let file = value.as_deref().map(|v| &v.value);
            let weather = req.sourced(
                "weather",
                Some("weather"),
                snap.envelope_of(|w| Some(to_json(&w.weather))),
                file.map(|f| &f.weather),
                view::weather_text,
            );
            let air_env = snap.part(req.now, weather::AIR, |w| {
                w.air.as_ref().map(|a| Part::of(a, Some(a.generated_at)))
            });
            let air = req.sourced(
                "weather",
                Some("air"),
                air_env,
                file.and_then(|f| f.air.as_ref()),
                view::air_text,
            );
            (weather, air)
        }
        None => (
            req.absent("weather", Some("weather")),
            req.absent("weather", Some("air")),
        ),
    };
    // Holidays: the countdown is computed at read time from the feed's
    // events and the config's occasions.
    let occasions = occasions::active(req.config, date, zone.offset_seconds() / 60);
    let holidays = match &slots.holidays {
        Some(slot) => {
            let snap = slot.snapshot_at(req.now);
            let countdown = holidays::Countdown {
                upcoming: holidays::upcoming(
                    snap.value.as_deref().map(|v| &v.value),
                    &occasions,
                    date,
                    UPCOMING,
                ),
            };
            let env = snap.envelope_of(|_| Some(to_json(&countdown)));
            req.sourced("holidays", None, env, Some(&countdown), view::holidays_text)
        }
        None => req.absent("holidays", None),
    };
    let offset = zone.offset_seconds();
    Today {
        schema: SCHEMA,
        generated_at: req.generated_at(),
        date: date.to_string(),
        utc_offset: format!(
            "{}{:02}:{:02}",
            if offset < 0 { '-' } else { '+' },
            offset.abs() / 3600,
            offset.abs() % 3600 / 60
        ),
        almanac,
        weather,
        air,
        holidays,
    }
}
