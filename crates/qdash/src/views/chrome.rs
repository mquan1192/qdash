//! Header and global controls (A2–A6, A8, A10, A12–A14; owner task R1-15):
//! brand, jump bar, service chip, "Chữ to", theme segment, language menu,
//! search dialog and control sheet. Templates: `components/{header,search,controls}.html`;
//! strings: `chrome.ftl`; scripts: `features/{search,palette,controls,jump,mascot,idle}.js`.
//!
//! Search is Google only (owner, 18/12/2026): the page prints one form, to the
//! first engine of `[site] search`, and the CSP `form-action` lists that
//! engine's origin alone (`Config::form_origins`). No engine picker.

use qdash_config::Lang;
use serde_json::json;

use super::{Inputs, Num, Text, args, home, placeholders, tag, worst};

/// Everything the header, the language menu, the search dialog and the control
/// sheet print.
pub struct Chrome {
    /// Where the service chip leads on a page without the apps card (404);
    /// `None`: the chip opens that card's status box (A10).
    pub apps_href: Option<String>,
    /// The language menu, Vietnamese first; one entry is the page's own.
    pub langs: [LangOption; 2],
    /// Code and name of the page's language, as the menu button prints them.
    pub lang_code: &'static str,
    pub lang_name: &'static str,
    pub nav: Vec<NavItem>,
    pub themes: Vec<ThemeOption>,
    pub chip: Chip,
    /// The web search (A3); `None` when the config lists no engine.
    pub search: Option<Search>,
}

pub struct NavItem {
    pub href: String,
    pub label: String,
    pub glyph: &'static str,
    /// What else a reader types to find the page (features/palette.js).
    pub words: String,
}

/// One language: its own name is never translated.
pub struct LangOption {
    pub code: &'static str,
    pub name: &'static str,
    pub href: &'static str,
    pub current: bool,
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

/// The one web search form: a plain `GET` to the engine in a new tab.
pub struct Search {
    pub action: String,
    pub param: String,
    /// Dialog heading and the input's accessible name ("Tìm trên Google").
    pub title: String,
    /// Line under the input ("Mở kết quả trong tab mới").
    pub hint: String,
}

/// The jump bar's targets (A14, layout v3 of 18/12/2026): the four pages
/// in page order, Tổng quan, Lịch & Thời tiết, Thị trường, Tin tức (order:
/// owner, 19/12/2026). Each is a
/// full-viewport page (`<section class="pg">` in `index.html`); without a
/// `news` source the page has no news page and no item for it.
fn nav(inp: &Inputs<'_>, lang: Lang) -> Vec<NavItem> {
    let l = tag(lang);
    let i18n = inp.i18n;
    let home = home(lang);
    let news = inp.sources.news.is_some().then(|| {
        (
            "#news",
            i18n.t(l, "nav-news"),
            i18n.attr(l, "nav-news", "words"),
            "news",
        )
    });
    [
        Some((
            "#overview",
            i18n.t(l, "nav-overview"),
            i18n.attr(l, "nav-overview", "words"),
            "home",
        )),
        Some((
            "#calendar",
            i18n.t(l, "nav-calendar"),
            i18n.attr(l, "nav-calendar", "words"),
            "calendar",
        )),
        Some((
            "#markets",
            i18n.t(l, "nav-markets"),
            i18n.attr(l, "nav-markets", "words"),
            "chart",
        )),
        news,
    ]
    .into_iter()
    .flatten()
    .map(|(hash, label, words, glyph)| NavItem {
        href: format!("{home}{hash}"),
        label,
        glyph,
        words,
    })
    .collect()
}

/// The header of every page.
pub fn build(inp: &Inputs<'_>, lang: Lang) -> Chrome {
    let l = tag(lang);
    let i18n = inp.i18n;
    let place = inp.config.place.name.get_ref().get(lang).to_owned();
    let themes = vec![
        ThemeOption {
            key: "auto",
            label: i18n.t(l, "theme-auto"),
            note: Some(i18n.t_args(l, "theme-auto-note", &args(&[("place", Text(&place))]))),
            glyph: "auto",
        },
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
    ];
    let s = &inp.status.summary;
    let running = (s.up + s.slow) as f64;
    let chip_args = args(&[("up", Num(running)), ("total", Num(s.total as f64))]);
    // before every app has had its first check a count would read as
    // failures ("1/9"): say that checking is under way instead
    let checking = inp.status.checker.state == "starting";
    let vi = matches!(lang, Lang::Vi);
    let langs = [
        LangOption {
            code: "vi",
            name: "Tiếng Việt",
            href: "/",
            current: vi,
        },
        LangOption {
            code: "en",
            name: "English",
            href: "/en/",
            current: !vi,
        },
    ];
    let (lang_code, lang_name) = if vi {
        ("VI", "Tiếng Việt")
    } else {
        ("EN", "English")
    };
    let search = inp.config.site.search.first().map(|engine| {
        let name = engine.name.get_ref().get(lang).to_owned();
        Search {
            action: engine.action.get_ref().clone(),
            param: engine.param.clone(),
            title: i18n.t_args(l, "search-title", &args(&[("name", Text(&name))])),
            hint: i18n.t(l, "search-hint"),
        }
    });
    Chrome {
        apps_href: None,
        langs,
        lang_code,
        lang_name,
        nav: nav(inp, lang),
        themes,
        chip: Chip {
            state: worst(inp.status),
            long: if checking {
                i18n.t(l, "svc-chip-checking")
            } else {
                i18n.t_args(l, "svc-chip", &chip_args)
            },
            short: if checking {
                i18n.t(l, "svc-chip-checking-short")
            } else {
                i18n.t_args(l, "svc-chip-short", &chip_args)
            },
        },
        search,
    }
}

/// Script strings of the header: the command palette's group words, its
/// result count (`{n}` filled by `features/palette.js`; `one` is the
/// singular, for languages that have one), the line of a typed date, the
/// language command and the refresh message.
pub fn island(inp: &Inputs<'_>, lang: Lang) -> Option<serde_json::Value> {
    let l = tag(lang);
    let i18n = inp.i18n;
    Some(json!({
        "apps": i18n.t(l, "search-group-apps"),
        "links": i18n.t(l, "search-group-links"),
        "sections": i18n.t(l, "search-group-sections"),
        "days": i18n.t(l, "search-group-days"),
        "commands": i18n.t(l, "search-group-commands"),
        "web": i18n.t(l, "search-group-web"),
        "count": i18n.t_args(l, "search-count", &placeholders(&[("n", "{n}")])),
        "one": i18n.t_args(l, "search-count", &args(&[("n", Num(1.0))])),
        "day": i18n.t(l, "search-day"),
        "lang": i18n.t(l, "lang-menu"),
        "refreshed": i18n.t(l, "refresh-done"),
    }))
}

#[cfg(test)]
mod tests {
    use qplat_astro::{SolarDate, lunar_from_solar, year_stem_branch};

    use super::super::icons;

    /// A13: the mascot is the zodiac animal of the lunar year, so it turns
    /// from the horse (Bính Ngọ) to the goat (Đinh Mùi) at Tết, 6/2/2027
    /// (UTC+07:00), not on 1 January.
    #[test]
    fn mascot_follows_the_lunar_year() {
        let at = |y, m, d| {
            let date = SolarDate::new(y, m, d).expect("date");
            let lunar = lunar_from_solar(date, 420).expect("lunar date");
            icons::mascot(year_stem_branch(lunar.year).branch)
        };
        assert_eq!(at(2026, 12, 18), Some("art/mascot-ngo.svg"));
        assert_eq!(at(2027, 1, 1), Some("art/mascot-ngo.svg"));
        assert_eq!(at(2027, 2, 5), Some("art/mascot-ngo.svg"));
        assert_eq!(at(2027, 2, 6), Some("art/mascot-mui.svg"));
        assert_eq!(at(2027, 12, 31), Some("art/mascot-mui.svg"));
    }
}
