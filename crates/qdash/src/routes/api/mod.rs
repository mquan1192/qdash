//! `/api/*` (ARCHITECTURE-D0 § 3.1 and § 4.3 as changed by R1-PLAN § Seams):
//! `/api/status` (RQ-08), `/api/sources`, `/api/today`, `/api/markets`, `/api/news` and
//! `/api/calendar/{yyyy-mm}`. One module per endpoint, owned by its card
//! task; this file holds what they share.
//!
//! Every answer reads the sources' memory now and never starts a fetch.
//! Without `?lang=` it is language-free; `?lang=vi|en` adds a flat `text`
//! map to each envelope (R1-PLAN § 1 convention 2). Answers are compressed
//! per request; all but the calendar are `no-store`.

use axum::http::HeaderMap;
use axum::response::Response;
use jiff::Timestamp;
use qdash_config::{Config, Lang};
use qdash_data::clock::{Zone, rfc3339};
use qdash_data::hub::Envelope;
use qplat_web::assets;
use qplat_web::i18n::I18n;
use serde::{Deserialize, Serialize};

use crate::state::AppState;
use crate::views::kit::{Cx, Text};

pub mod calendar;
pub mod markets;
pub mod news;
pub mod pet;
pub mod sources;
pub mod status;
pub mod today;

pub use status::status;

/// The `schema` of `/api/today`, `/api/markets`, `/api/news` (rises on a
/// breaking change).
pub const SCHEMA: u32 = 1;

/// `?lang=vi|en`; any other value is ignored (no `text`).
#[derive(Debug, Default, Deserialize)]
pub struct LangQuery {
    pub lang: Option<String>,
}

impl LangQuery {
    pub fn lang(&self) -> Option<Lang> {
        match self.lang.as_deref() {
            Some("vi") => Some(Lang::Vi),
            Some("en") => Some(Lang::En),
            _ => None,
        }
    }
}

/// The attribution shown next to the data (config `credit`).
#[derive(Debug, Clone, Serialize)]
pub struct Attribution {
    pub name: String,
    pub url: String,
}

/// One source (or part) in an answer: the envelope of
/// `qdash_data::hub::Envelope`, its attribution, and `text` with `?lang=`.
#[derive(Debug, Serialize)]
pub struct Sourced {
    #[serde(flatten)]
    pub envelope: Envelope,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<Attribution>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<Text>,
}

/// What every handler reads once per request.
pub struct Req<'a> {
    pub config: &'a Config,
    pub i18n: &'a I18n,
    /// `None`: no `?lang=` (no `text`).
    pub lang: Option<Lang>,
    pub now: Timestamp,
}

impl<'a> Req<'a> {
    pub fn new(state: &'a AppState, config: &'a Config, query: &LangQuery) -> Self {
        Self {
            config,
            i18n: &state.i18n,
            lang: query.lang(),
            now: state.clock.now(),
        }
    }

    /// The configured zone (`utc_offset`).
    pub fn zone(&self) -> Zone {
        Zone::from_minutes(self.config.utc_offset_minutes())
    }

    /// `generated_at` of an answer.
    pub fn generated_at(&self) -> String {
        rfc3339(self.now)
    }

    /// The context of the `text` functions, with `?lang=` only.
    pub fn cx(&self) -> Option<Cx<'a>> {
        self.lang.map(|lang| Cx {
            i18n: self.i18n,
            lang,
            config: self.config,
            now: self.now.as_second(),
        })
    }

    /// The attribution of source `id` (and `part`), in the asked language
    /// (Vietnamese without `?lang=`).
    pub fn attribution(&self, id: &str, part: Option<&str>) -> Option<Attribution> {
        let (_, cfg) = self.config.sources.iter().find(|(k, _)| *k == id)?;
        let credit = cfg.credit(part)?;
        Some(Attribution {
            name: credit
                .name
                .get_ref()
                .get(self.lang.unwrap_or(Lang::Vi))
                .to_owned(),
            url: credit.href.get_ref().clone(),
        })
    }

    /// `envelope` of source `id` (`part`) with its attribution and, with
    /// `?lang=` and a shown value, `text(cx, value)`. `value` is the typed
    /// value behind the envelope; pass `None` when the envelope holds none.
    pub fn sourced<V: ?Sized>(
        &self,
        id: &str,
        part: Option<&str>,
        envelope: Envelope,
        value: Option<&V>,
        text: impl FnOnce(&Cx<'_>, &V) -> Text,
    ) -> Sourced {
        let text = self.cx().map(|cx| match value {
            Some(v) if envelope.value.is_some() => text(&cx, v),
            _ => Text::new(),
        });
        Sourced {
            source: self.attribution(id, part),
            envelope,
            text,
        }
    }
}

impl Req<'_> {
    /// A source that is not in the config: `empty`.
    pub fn absent(&self, id: &str, part: Option<&str>) -> Sourced {
        Sourced {
            envelope: Envelope::absent(),
            source: self.attribution(id, part),
            text: self.cx().map(|_| Text::new()),
        }
    }
}

/// A JSON answer, compressed for `headers`, with `cache`.
pub fn json<T: Serialize>(value: &T, cache: &'static str, headers: &HeaderMap) -> Response {
    let body = serde_json::to_vec(value).unwrap_or_else(|_| b"{}".to_vec());
    assets::compressed(body, "application/json", cache, headers)
}
