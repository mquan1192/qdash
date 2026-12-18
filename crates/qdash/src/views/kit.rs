//! The card kit (owner task R1-02): what every card below the first screen
//! shares. Group header (A15), card states of ARCHITECTURE-D0 § 4.2 (the
//! placeholder of final size, the "cũ · N" badge, the error with its source
//! link and "Thử lại", the empty state), the about popover (A16) and the
//! sandboxed embed. Templates: `components/{group-head,card-state,about,
//! embed,offline}.html`; strings: `states.ftl`.
//!
//! R1-01 declares the shapes the cards use; R1-02 fills them in.

use std::collections::BTreeMap;

use qdash_config::{Config, Lang};
use qplat_web::i18n::I18n;

use super::Inputs;

/// The flat `text` map of `/api/*?lang=` and of a card's `data-qd-text`
/// slots: key → ready-to-print string (R1-PLAN § 1 convention 2).
pub type Text = BTreeMap<&'static str, String>;

/// What a `text` function needs: the strings, the language, the config
/// (place, offset) and the wall clock (Unix seconds). Built by the API
/// handlers for `?lang=` and by the views from [`Inputs`].
pub struct Cx<'a> {
    pub i18n: &'a I18n,
    pub lang: Lang,
    pub config: &'a Config,
    pub now: i64,
}

impl<'a> Cx<'a> {
    pub fn of(inp: &Inputs<'a>, lang: Lang) -> Self {
        Self {
            i18n: inp.i18n,
            lang,
            config: inp.config,
            now: inp.now,
        }
    }
}

/// A group below the first screen: a `<section class="group">` with its
/// header. `id` is the section's anchor (`#markets`); the heading is
/// `<id>-h`.
pub struct Group {
    pub id: &'static str,
    pub title: String,
}

impl Group {
    pub fn new(id: &'static str, title: String) -> Self {
        Self { id, title }
    }
}

/// Script strings shared by every card (ages, "Thử lại", offline banner);
/// R1-02.
pub fn island(_inp: &Inputs<'_>, _lang: Lang) -> Option<serde_json::Value> {
    None
}
