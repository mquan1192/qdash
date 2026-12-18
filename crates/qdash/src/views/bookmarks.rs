//! Bookmarks (owner task R1-16): the config's bookmark categories with
//! `section = "bookmarks"` as compact link rows, with category chips from
//! R1-16. Also the link rows other groups reuse (brokers in Markets).
//! Templates: `components/{bookmarks,link-row}.html`; strings:
//! `bookmarks.ftl`.

use qdash_config::Lang;
use qdash_config::model::Section;

use super::kit::Group;
use super::{Inputs, icons, initial, tag};

/// The "Lối tắt" group; shown only when it has links.
pub struct Bookmarks {
    pub group: Group,
    pub links: Vec<LinkGroup>,
}

/// One config category as a row of links.
pub struct LinkGroup {
    pub title: String,
    pub items: Vec<LinkItem>,
}

pub struct LinkItem {
    pub href: String,
    pub name: String,
    pub icon: Option<String>,
    pub icon_class: &'static str,
    pub initial: String,
}

/// Bookmarks get their own group, never the news heading (R0-1 m13).
pub fn build(inp: &Inputs<'_>, lang: Lang) -> Bookmarks {
    Bookmarks {
        group: Group::new("shortcuts", inp.i18n.t(tag(lang), "shortcuts-title")),
        links: link_groups(inp, lang, Section::Bookmarks),
    }
}

/// Script strings of the bookmarks group (chips); R1-16.
pub fn island(_inp: &Inputs<'_>, _lang: Lang) -> Option<serde_json::Value> {
    None
}

/// The categories of one section as link rows.
pub fn link_groups(inp: &Inputs<'_>, lang: Lang, section: Section) -> Vec<LinkGroup> {
    inp.config
        .bookmarks
        .iter()
        .filter(|b| b.section == section)
        .map(|cat| LinkGroup {
            title: cat.title.get_ref().get(lang).to_owned(),
            items: cat
                .links
                .iter()
                .map(|link| {
                    let name = link.name.get_ref().get(lang).to_owned();
                    LinkItem {
                        href: link.href.get_ref().clone(),
                        icon: link
                            .icon
                            .as_ref()
                            .and_then(|i| icons::url(inp.assets, i.get_ref())),
                        icon_class: icons::class(link.icon.as_ref().map(|i| i.get_ref().as_str())),
                        initial: initial(&name),
                        name,
                    }
                })
                .collect(),
        })
        .collect()
}
