//! Header and global controls (A2–A6, A8, A10, A12–A14; owner task R1-15):
//! brand, jump bar, service chip, language switch, theme menu, control
//! sheet and, from R1-15, the search dialog. Templates:
//! `components/{header,search,controls}.html`; strings: `chrome.ftl`.

use qdash_config::Lang;

use super::{Inputs, Num, Text, args, home, tag, worst};

/// Everything the header, the theme menu and the control sheet print.
pub struct Chrome {
    pub apps_href: String,
    pub other_lang: &'static str,
    pub other_lang_href: &'static str,
    pub nav: Vec<NavItem>,
    pub themes: Vec<ThemeOption>,
    pub chip: Chip,
}

pub struct NavItem {
    pub href: String,
    pub label: String,
    pub glyph: &'static str,
}

pub struct ThemeOption {
    pub key: &'static str,
    pub label: String,
    pub note: Option<String>,
    pub glyph: &'static str,
}

/// Header service chip (A10).
pub struct Chip {
    pub state: &'static str,
    pub long: String,
    pub short: String,
}

/// The header of every page.
pub fn build(inp: &Inputs<'_>, lang: Lang) -> Chrome {
    let l = tag(lang);
    let i18n = inp.i18n;
    let home = home(lang);
    let nav = [
        ("#top", i18n.t(l, "nav-overview"), "home"),
        ("#apps", i18n.t(l, "nav-apps"), "grid"),
        ("#markets", i18n.t(l, "nav-markets"), "chart"),
        ("#calendar", i18n.t(l, "nav-calendar"), "calendar"),
        ("#news", i18n.t(l, "nav-news"), "news"),
    ]
    .into_iter()
    .map(|(hash, label, glyph)| NavItem {
        href: format!("{home}{hash}"),
        label,
        glyph,
    })
    .collect();
    let place = inp.config.place.name.get_ref().get(lang).to_owned();
    let themes = vec![
        ThemeOption {
            key: "light",
            label: i18n.t(l, "theme-light"),
            note: None,
            glyph: "sun",
        },
        ThemeOption {
            key: "dark",
            label: i18n.t(l, "theme-dark"),
            note: None,
            glyph: "moon",
        },
        ThemeOption {
            key: "auto",
            label: i18n.t(l, "theme-auto"),
            note: Some(i18n.t_args(l, "theme-auto-note", &args(&[("place", Text(&place))]))),
            glyph: "auto",
        },
    ];
    let s = &inp.status.summary;
    let running = (s.up + s.slow) as f64;
    let chip_args = args(&[("up", Num(running)), ("total", Num(s.total as f64))]);
    let (other_lang, other_lang_href) = match lang {
        Lang::Vi => ("en", "/en/"),
        Lang::En => ("vi", "/"),
    };
    Chrome {
        apps_href: format!("{home}#apps"),
        other_lang,
        other_lang_href,
        nav,
        themes,
        chip: Chip {
            state: worst(inp.status),
            long: i18n.t_args(l, "svc-chip", &chip_args),
            short: i18n.t_args(l, "svc-chip-short", &chip_args),
        },
    }
}

/// Script strings of the header (search, controls, jump bar); R1-15.
pub fn island(_inp: &Inputs<'_>, _lang: Lang) -> Option<serde_json::Value> {
    None
}
