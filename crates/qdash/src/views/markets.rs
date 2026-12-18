//! The markets group (B4, B6, B7, B8, B8a; owner task R1-12): the compact
//! prices card, the one-line price strip of the first screen, the ticker
//! frame, the brokers' links and the Đu đỉnh tile's content, from the
//! `markets` and `dudinh` sources. Templates: `components/{prices,
//! price-strip,ticker,brokers,dudinh}.html`; strings: `markets.ftl`; API:
//! `routes/api/markets.rs`.

use qdash_config::Lang;
use qdash_config::model::Section;
use qdash_data::sources::dudinh::DuDinh;
use qdash_data::sources::markets::{Fuel, Gold, Usd};

use super::bookmarks::{LinkGroup, link_groups};
use super::kit::{Cx, Group, Text};
use super::{Inputs, tag};

/// The "Thị trường" group.
pub struct Markets {
    pub group: Group,
    /// The R1 placeholder text; `None` once R1-12 ships the prices card.
    pub soon: Option<String>,
    /// B6: the config's bookmark categories with `section = "markets"`.
    pub brokers: Vec<LinkGroup>,
}

/// The one-line price strip under the Today card; `shown` is `false` until
/// R1-12 (nothing is printed).
pub struct Strip {
    pub shown: bool,
}

/// The Đu đỉnh tile's live content (latest video, age class, warning);
/// built by R1-12, printed by `components/dudinh.html` inside the tile.
pub struct DuDinhTile {}

pub fn build(inp: &Inputs<'_>, lang: Lang) -> Markets {
    let l = tag(lang);
    Markets {
        group: Group::new("markets", inp.i18n.t(l, "nav-markets")),
        soon: Some(inp.i18n.t(l, "soon-markets")),
        brokers: link_groups(inp, lang, Section::Markets),
    }
}

pub fn strip(_inp: &Inputs<'_>, _lang: Lang) -> Strip {
    Strip { shown: false }
}

/// The Đu đỉnh tile's content; `None` until R1-12 (the tile stays a link).
pub fn dudinh(_inp: &Inputs<'_>, _lang: Lang) -> Option<DuDinhTile> {
    None
}

/// Script strings of the markets group; R1-12.
pub fn island(_inp: &Inputs<'_>, _lang: Lang) -> Option<serde_json::Value> {
    None
}

// The `text` maps of `/api/markets?lang=` (R1-PLAN § 1 convention 2), one
// per row envelope. Empty until R1-12.

pub fn usd_text(_cx: &Cx<'_>, _value: &Usd) -> Text {
    Text::new()
}

pub fn gold_text(_cx: &Cx<'_>, _value: &Gold) -> Text {
    Text::new()
}

pub fn fuel_text(_cx: &Cx<'_>, _value: &Fuel) -> Text {
    Text::new()
}

pub fn dudinh_text(_cx: &Cx<'_>, _value: &DuDinh) -> Text {
    Text::new()
}
