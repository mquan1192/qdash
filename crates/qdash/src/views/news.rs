//! The news group (D1, D2; owner task R1-13): two lists of headlines
//! (domestic, world) from the `news` source. Template:
//! `components/news.html`; strings: `news.ftl`; API: `routes/api/news.rs`.

use qdash_config::Lang;
use qdash_data::sources::news::Item;

use super::kit::{Cx, Group, Text};
use super::{Inputs, tag};

/// The "Tin tức" group.
pub struct News {
    pub group: Group,
    /// The R1 placeholder text; `None` once R1-13 ships the lists.
    pub soon: Option<String>,
}

pub fn build(inp: &Inputs<'_>, lang: Lang) -> News {
    let l = tag(lang);
    News {
        group: Group::new("news", inp.i18n.t(l, "nav-news")),
        soon: Some(inp.i18n.t(l, "soon-news")),
    }
}

/// Script strings of the news group; R1-13.
pub fn island(_inp: &Inputs<'_>, _lang: Lang) -> Option<serde_json::Value> {
    None
}

/// The `text` map of one list (`domestic` or `world`) in `/api/news?lang=`;
/// R1-13.
pub fn list_text(_cx: &Cx<'_>, _items: &[Item]) -> Text {
    Text::new()
}
