//! `GET /api/today` (B1, B2, B2a; task R1-09). Shape: R1-PLAN § Seams
//! "/api/today": the envelopes `almanac`, `weather`, `air`, `holidays` and
//! the computed blocks `lunar`, `sun`, `moon`, `season`
//! (`views::today::computed`).
//!
//! The almanac expires at the next local midnight; the answer's `date` and
//! `utc_offset` tell a client when that is, so no extra field is needed.
//! `holidays.value` is the countdown (`views::today::countdown`): computed
//! at read time from the feed's days, the config occasions and Tết; while
//! the feed holds nothing the envelope carries no value (the page still
//! counts down to the occasions and Tết, which it computes itself).

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use qdash_data::hub::{Part, to_json};
use qdash_data::source::State as SourceState;
use qdash_data::sources::weather;
use qplat_web::assets::NO_STORE;
use serde::Serialize;

use super::{LangQuery, Req, SCHEMA, Sourced, json};
use crate::state::AppState;
use crate::views::today::{self as view, LunarBlock, MoonBlock, SeasonBlock, SunBlock};

pub use crate::views::today::UPCOMING;

#[derive(Debug, Serialize)]
pub struct Today {
    pub schema: u32,
    pub generated_at: String,
    /// Local date, `yyyy-mm-dd`.
    pub date: String,
    /// `+07:00`.
    pub utc_offset: String,
    /// Computed by `qplat-astro`; `null` outside its range (1900–2100).
    pub lunar: Option<LunarBlock>,
    pub sun: SunBlock,
    pub moon: MoonBlock,
    pub season: SeasonBlock,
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
    let mut fresh_weather = None;
    let (weather, air) = match &slots.weather {
        Some(slot) => {
            let snap = slot.snapshot_at(req.now);
            let value = snap.value.clone();
            let file = value.as_deref().map(|v| &v.value);
            if snap.state == SourceState::Fresh {
                fresh_weather = file.map(|f| f.weather.clone());
            }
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
    let offset = zone.offset_seconds();
    let holidays = match &slots.holidays {
        Some(slot) => {
            let snap = slot.snapshot_at(req.now);
            let countdown = view::countdown(
                req.config,
                req.i18n,
                snap.value.as_deref().map(|v| &v.value),
                date,
                offset / 60,
            );
            // `envelope_of` gives no value while the feed holds none.
            let env = snap.envelope_of(|_| Some(to_json(&countdown)));
            req.sourced("holidays", None, env, Some(&countdown), view::holidays_text)
        }
        None => req.absent("holidays", None),
    };
    let (lunar, sun, moon, season) =
        view::computed(req.config, req.now.as_second(), fresh_weather.as_ref());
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
        lunar,
        sun,
        moon,
        season,
        almanac,
        weather,
        air,
        holidays,
    }
}
