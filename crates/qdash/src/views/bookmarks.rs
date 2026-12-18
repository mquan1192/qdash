//! Bookmarks (owner task R1-16): the config's bookmark categories with
//! `section = "bookmarks"` as compact logo-only links (owner, 18/12: every
//! bookmark, no visible name, no status dot; the name is the link's
//! accessible name and its tooltip), grouped by category, with category
//! chips that filter. Also the link rows other groups reuse (brokers in
//! Markets). Templates: `components/{bookmarks,link-row}.html`; strings:
//! `bookmarks.ftl`; script: `features/bookmarks.js` (chips, tooltip edge).

use qdash_config::Lang;
use qdash_config::model::Section;
use qplat_web::assets::Assets;

use super::kit::{About, Cx, Group};
use super::{Inputs, icons, initial, tag};

/// Logos of bookmark sites, embedded under `web/icons/bookmarks/` (sources
/// and licences in `web/icons/SOURCES.md`). Looked up before the shared
/// table of [`icons::ICONS`].
pub const ICONS: &[(&str, &str)] = &[
    ("github", "icons/bookmarks/github.svg"),
    ("gmail", "icons/bookmarks/gmail.svg"),
    ("google-drive", "icons/bookmarks/google-drive.svg"),
    ("google-maps", "icons/bookmarks/google-maps.svg"),
    ("google-news", "icons/bookmarks/google-news.svg"),
    ("google-translate", "icons/bookmarks/google-translate.svg"),
    ("perplexity", "icons/bookmarks/perplexity.svg"),
];

/// The "Lối tắt" group; shown only when it has links.
pub struct Bookmarks {
    pub group: Group,
    pub links: Vec<LinkGroup>,
    /// Accessible name of the chip toolbar.
    pub chips_label: String,
    /// The chip that shows every category.
    pub chip_all: String,
    /// The card's about box (A16).
    pub about: About,
}

/// One config category as a row of links.
pub struct LinkGroup {
    /// The category's config id (chip target, heading id).
    pub id: String,
    pub title: String,
    pub items: Vec<LinkItem>,
    /// The row's about box (A16) when it is a card of its own (brokers).
    pub about: Option<About>,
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
    let l = tag(lang);
    let title = inp.i18n.t(l, "shortcuts-title");
    Bookmarks {
        about: About::new(
            &Cx::of(inp, lang),
            "shortcuts",
            title.clone(),
            vec![inp.i18n.t(l, "shortcuts-about")],
        ),
        group: Group::new("shortcuts", title),
        links: link_groups(inp, lang, Section::Bookmarks),
        chips_label: inp.i18n.t(l, "shortcuts-chips"),
        chip_all: inp.i18n.t(l, "shortcuts-all"),
    }
}

/// Script strings of the bookmarks group: none (the chips' words are in the
/// markup).
pub fn island(_inp: &Inputs<'_>, _lang: Lang) -> Option<serde_json::Value> {
    None
}

/// The URL of a link's icon: a bookmark logo of [`ICONS`] first, then the
/// shared table and `https://` URLs of [`icons::url`]; `None` for an
/// unknown name (the link then shows its initial).
pub fn icon_url(assets: &Assets, icon: &str) -> Option<String> {
    ICONS
        .iter()
        .find(|(name, _)| *name == icon)
        .map(|(_, file)| icons::file_url(assets, file))
        .or_else(|| icons::url(assets, icon))
}

/// The categories of one section as link rows.
pub fn link_groups(inp: &Inputs<'_>, lang: Lang, section: Section) -> Vec<LinkGroup> {
    inp.config
        .bookmarks
        .iter()
        .filter(|b| b.section == section && !b.links.is_empty())
        .map(|cat| LinkGroup {
            id: cat.id.get_ref().clone(),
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
                            .and_then(|i| icon_url(inp.assets, i.get_ref())),
                        icon_class: icons::class(link.icon.as_ref().map(|i| i.get_ref().as_str())),
                        initial: initial(&name),
                        name,
                    }
                })
                .collect(),
            about: None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn web() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web")
    }

    #[test]
    fn every_bookmark_logo_exists_and_every_file_is_listed() {
        for (_, file) in ICONS {
            assert!(web().join(file).is_file(), "{file}");
        }
        let mut listed: Vec<String> = ICONS
            .iter()
            .map(|(_, f)| (*f).trim_start_matches("icons/bookmarks/").to_owned())
            .collect();
        listed.sort();
        let mut found: Vec<String> = std::fs::read_dir(web().join("icons/bookmarks"))
            .expect("web/icons/bookmarks")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        found.sort();
        assert_eq!(listed, found, "web/icons/bookmarks = bookmarks::ICONS");
    }

    #[test]
    fn bookmark_logos_do_not_shadow_shared_icons_and_are_listed_in_sources() {
        let sources = std::fs::read_to_string(web().join("icons/SOURCES.md")).expect("SOURCES.md");
        for (name, file) in ICONS {
            assert!(
                !icons::ICONS.iter().any(|(n, _)| n == name),
                "{name} is also a shared icon"
            );
            let base = file.trim_start_matches("icons/");
            assert!(sources.contains(base), "{base} has no line in SOURCES.md");
        }
    }

    #[test]
    fn icon_names_resolve_in_order_and_unknown_names_give_none() {
        let assets = Assets::disk(web()).expect("web/");
        assert_eq!(
            icon_url(&assets, "perplexity").as_deref(),
            Some("/assets/icons/bookmarks/perplexity.svg")
        );
        assert_eq!(
            icon_url(&assets, "openai").as_deref(),
            Some("/assets/icons/openai.svg")
        );
        assert_eq!(
            icon_url(&assets, "https://example.com/a.svg").as_deref(),
            Some("https://example.com/a.svg")
        );
        assert_eq!(icon_url(&assets, "no-such-logo"), None);
    }
}
