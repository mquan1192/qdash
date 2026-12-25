//! The Shortcut zone of the overview (layout v3, owner 18/12/2026): the
//! link categories of the config in one card. Categories with section
//! "door" or "markets" (AI, brokers) are logo tiles with the name under the
//! logo; the other categories (the old "Lối tắt" card: Gmail, Drive, Maps,
//! GitHub, …) are a row of small logo-only links whose name is the tooltip
//! and the accessible name. No status, no about button. Template:
//! `components/shortcut.html`; script: `features/tips.js` (long press,
//! tooltip edge).

use qdash_config::Lang;
use qdash_config::model::Section;

use super::bookmarks::{LinkGroup, link_groups};
use super::door::{TileGroup, link_tile};
use super::{Inputs, tag};

pub struct Shortcut {
    /// The zone's heading for screen readers ("Lối tắt").
    pub title: String,
    /// Logo tiles with names (AI, brokers), in config order.
    pub named: Vec<TileGroup>,
    /// Logo-only rows (tools).
    pub icons: Vec<LinkGroup>,
}

impl Shortcut {
    pub fn is_empty(&self) -> bool {
        self.named.is_empty() && self.icons.is_empty()
    }
}

pub fn build(inp: &Inputs<'_>, lang: Lang) -> Shortcut {
    let named = inp
        .config
        .bookmarks
        .iter()
        .filter(|b| matches!(b.section, Section::Door | Section::Markets) && !b.links.is_empty())
        .map(|cat| TileGroup {
            // brokers show the logo only from 1000 px (css/desk.css)
            kind: if cat.section == Section::Markets {
                "brokers"
            } else {
                "links"
            },
            anchor: Some(format!("sc-{}", cat.id.get_ref())),
            title: cat.title.get_ref().get(lang).to_owned(),
            tiles: cat
                .links
                .iter()
                .map(|link| link_tile(inp, lang, link, "link"))
                .collect(),
        })
        .collect();
    Shortcut {
        title: inp.i18n.t(tag(lang), "shortcuts-title"),
        named,
        icons: link_groups(inp, lang, Section::Bookmarks),
    }
}
