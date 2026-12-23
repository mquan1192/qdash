//! `GET /api/sources`: how every live data source stands, for the home
//! operator's monitor. States, ages and kinds of error only: no value, no
//! address and no message of an upstream.

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;
use qdash_data::clock::rfc3339;
use qdash_data::hub::SourceStatus;
use qdash_data::source;
use qdash_data::sources::news;
use qplat_web::assets::NO_STORE;
use serde::Serialize;

use crate::state::AppState;

#[derive(Serialize)]
struct Body {
    schema: u32,
    generated_at: String,
    /// Every source is [`healthy`] and the disk takes the copies: one field
    /// for a monitor to watch.
    ok: bool,
    /// `false`: a copy was not written, so a restart would lose it.
    disk_ok: bool,
    sources: Vec<SourceStatus>,
}

pub async fn sources(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let sources = state.hub.status();
    let disk_ok = state.hub.disk_ok();
    let body = Body {
        schema: super::SCHEMA,
        generated_at: rfc3339(state.clock.now()),
        ok: disk_ok && sources.iter().all(healthy),
        disk_ok,
        sources,
    };
    super::json(&body, NO_STORE, &headers)
}

/// A single failed attempt between good ones is normal; a second one in a
/// row, or a value past its age, is worth a look. A source with several
/// addresses succeeds as long as one of them answers, so each address counts
/// too: gold may be dead while the dollar is read. Of the many newspapers a
/// few may be down; half of them may not.
fn healthy(s: &SourceStatus) -> bool {
    let down = s.parts.values().filter(|p| p.failures >= 2).count();
    let parts = if s.id == news::ID {
        down.saturating_mul(2) < s.parts.len().max(1)
    } else {
        down == 0
    };
    matches!(s.state, source::State::Fresh) && s.failures < 2 && parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use qdash_data::hub::PartStatus;
    use qdash_data::sources::markets;

    fn status(id: &'static str, parts: &[(&'static str, u32)]) -> SourceStatus {
        SourceStatus {
            id,
            state: source::State::Fresh,
            age_s: Some(0),
            checked_at: None,
            failures: 0,
            error: None,
            parts: parts
                .iter()
                .map(|&(name, failures)| {
                    let part = PartStatus {
                        failures,
                        ..PartStatus::default()
                    };
                    (name, part)
                })
                .collect(),
        }
    }

    #[test]
    fn one_dead_price_is_worth_a_look() {
        assert!(healthy(&status(markets::ID, &[])));
        assert!(healthy(&status(markets::ID, &[("usd", 0), ("gold", 1)])));
        assert!(!healthy(&status(markets::ID, &[("usd", 0), ("gold", 2)])));
    }

    #[test]
    fn a_few_newspapers_may_be_down_but_not_half() {
        let four = |a, b| status(news::ID, &[("a", a), ("b", b), ("c", 0), ("d", 0)]);
        assert!(healthy(&four(9, 0)));
        assert!(!healthy(&four(9, 9)));
        assert!(healthy(&status(news::ID, &[])));
    }
}
