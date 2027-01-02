//! The apps card of the overview (C1–C9, A10, A16; owner tasks R1-14 and
//! layout v3): apps by kind ("QHome", "Tiện ích" from `door.ftl`), each
//! group a grid that grows with the config, live health as a small badge on
//! the icon only when an app is slow or down, and the card's about box with
//! the status legend and every app (each row opens that app's about box).
//! Tiles show the short name; the hint (`hint`, else `subtitle`) is the
//! tooltip on hover, keyboard focus and long press, and the link's
//! accessible description (owner, 18/12/2026). Apps of the host's site list
//! (`qdash_config::sites`) come merged into the config; a site behind a
//! sign-in adds "needs sign-in" to the tooltip. The link tiles of the
//! Shortcut zone reuse [`Tile`] ([`link_tile`], `views/shortcut.rs`).
//! Templates: `components/{door,app-card}.html`; strings: `door.ftl`;
//! scripts: `features/status.js` (`/api/status`), `features/tips.js`.

use qdash_config::Lang;
use qdash_config::model::AppKind;
use qdash_data::health::State as Health;
use qplat_web::i18n::I18n;
use serde_json::json;

use super::{Inputs, Num, Text, args, icons, initial, kit, placeholders, tag};

/// The apps card.
pub struct Door {
    /// The card's heading for screen readers ("Ứng dụng").
    pub title: String,
    pub about: String,
    pub about_label: String,
    pub groups: Vec<TileGroup>,
    /// Every app with its status word, in the card's about box: the path a
    /// touch screen has to each app's description and status (R0-1 M1).
    pub apps_title: String,
    pub apps: Vec<AppRow>,
    pub legend: Vec<LegendItem>,
    pub every: String,
    /// Title of the status legend in the about box.
    pub legend_title: String,
    /// "Mã nguồn qdash" in the about box (`site.repo`; owner choice 7 of
    /// 04-DESIGN-DIRECTIONS: footer and an about popover).
    pub source: Option<kit::Link>,
}

/// One app in the door's about box; it opens the app's own about box.
pub struct AppRow {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub state: &'static str,
    pub label: String,
}

pub struct LegendItem {
    pub state: &'static str,
    pub label: String,
    pub note: String,
}

pub struct TileGroup {
    pub kind: &'static str,
    /// `id` of the group (`sc-<category id>` for a Shortcut category).
    pub anchor: Option<String>,
    pub title: String,
    pub tiles: Vec<Tile>,
}

pub struct Tile {
    pub id: String,
    pub kind: &'static str,
    pub href: String,
    pub name: String,
    pub icon: Option<String>,
    pub icon_class: &'static str,
    pub initial: String,
    pub subtitle: Option<String>,
    pub about: Option<String>,
    /// The tooltip and accessible description: an app's hint, a link's
    /// description; `None` when it would only repeat the visible name, and
    /// on English pages for an app the site list added (its description is
    /// Vietnamese only; the large tooltip then shows name and address).
    pub hint: Option<String>,
    /// "Needs sign-in" in the tooltip: the site list marks the app's site
    /// as behind a sign-in (`access`).
    pub sign_in: Option<String>,
    pub open_label: String,
    pub status: Option<TileStatus>,
    /// The full description of an app's large tooltip (`[apps.tip]`, owner
    /// 21/12/2026); it takes the hint's place in the tooltip.
    pub tip: Option<RichTip>,
}

/// A rich tooltip: the title line with the group's badge, then the
/// optional lede, list and note, all in the page's language.
pub struct RichTip {
    pub title: String,
    /// "QHome" for the own apps, "Selfhost" for the others.
    pub badge: String,
    pub lede: Option<String>,
    pub items: Vec<TipLine>,
    pub note: Option<String>,
}

/// One list item of a rich tooltip: the bold label, then its text.
pub struct TipLine {
    pub label: String,
    pub text: String,
}

fn rich_tip(tip: &qdash_config::model::Tip, badge: &str, lang: Lang) -> RichTip {
    let text = |t: &qdash_config::Text| t.get(lang).to_owned();
    RichTip {
        title: text(tip.title.get_ref()),
        badge: badge.to_owned(),
        lede: tip.lede.as_ref().map(|t| text(t.get_ref())),
        items: tip
            .items
            .iter()
            .map(|i| TipLine {
                label: text(i.label.get_ref()),
                text: text(i.text.get_ref()),
            })
            .collect(),
        note: tip.note.as_ref().map(|t| text(t.get_ref())),
    }
}

pub struct TileStatus {
    pub state: &'static str,
    pub label: String,
    pub title: String,
}

/// The `status` part of the JSON island (the `js-` strings of RQ-10
/// decision 6): placeholders in braces are filled by `features/status.js`;
/// wording stays in Fluent.
pub fn island(inp: &Inputs<'_>, lang: Lang) -> serde_json::Value {
    let l = tag(lang);
    let i18n = inp.i18n;
    let ph = placeholders;
    let counts = ph(&[("up", "{up}"), ("total", "{total}")]);
    json!({
        "url": "/api/status",
        "every_s": 30,
        "stale_s": 150,
        "state": {
            "up": i18n.t(l, "status-up"),
            "slow": i18n.t(l, "status-slow"),
            "down": i18n.t(l, "status-down"),
            "unknown": i18n.t(l, "status-unknown"),
        },
        "latency": i18n.t_args(l, "status-with-latency", &ph(&[("label", "{label}"), ("ms", "{ms}")])),
        "chip": i18n.t_args(l, "svc-chip", &counts),
        "chip_short": i18n.t_args(l, "svc-chip-short", &counts),
        "chip_checking": i18n.t(l, "svc-chip-checking"),
        "chip_offline": i18n.t(l, "svc-chip-offline"),
        "chip_checking_short": i18n.t(l, "svc-chip-checking-short"),
        "checked": i18n.t_args(l, "checked-ago", &ph(&[("ago", "{ago}")])),
    })
}

pub(crate) fn tile_status(inp: &Inputs<'_>, lang: Lang, id: &str) -> TileStatus {
    let l = tag(lang);
    let view = inp.status.service(id);
    let state = view.map_or(Health::Unknown, |v| v.state);
    let label = state_label(inp.i18n, l, state);
    let title = match view.and_then(|v| v.latency_median_ms) {
        Some(ms) if matches!(state, Health::Up | Health::Slow) => inp.i18n.t_args(
            l,
            "status-with-latency",
            &args(&[("label", Text(&label)), ("ms", Num(f64::from(ms)))]),
        ),
        _ => label.clone(),
    };
    TileStatus {
        state: state.key(),
        label,
        title,
    }
}

pub(crate) fn state_label(i18n: &I18n, l: &str, state: Health) -> String {
    match state {
        Health::Up => i18n.t(l, "status-up"),
        Health::Slow => i18n.t(l, "status-slow"),
        Health::Down => i18n.t(l, "status-down"),
        Health::Unknown => i18n.t(l, "status-unknown"),
    }
}

/// The apps card: apps by kind, the legend and the about box.
pub fn build(inp: &Inputs<'_>, lang: Lang) -> Door {
    let l = tag(lang);
    let i18n = inp.i18n;
    let cfg = inp.config;
    let named = |name: &str| args(&[("name", Text(name))]);
    let mut groups = Vec::new();
    for (kind, key, title, badge) in [
        (
            AppKind::Own,
            "own",
            i18n.t(l, "group-own"),
            i18n.t(l, "tip-badge-own"),
        ),
        (
            AppKind::Selfhost,
            "selfhost",
            i18n.t(l, "group-selfhost"),
            i18n.t(l, "tip-badge-selfhost"),
        ),
    ] {
        let tiles: Vec<Tile> = cfg
            .apps
            .iter()
            .filter(|a| a.kind == kind)
            .map(|app| {
                let name = app.name.get_ref().get(lang).to_owned();
                let subtitle = app.subtitle.get_ref().get(lang).to_owned();
                let hint = app.hint_in(lang).map(str::to_owned);
                Tile {
                    id: app.id.get_ref().clone(),
                    kind: "app",
                    href: app.href.get_ref().clone(),
                    icon: icons::url(inp.assets, app.icon.get_ref()),
                    icon_class: icons::class(Some(app.icon.get_ref())),
                    initial: initial(&name),
                    about: app.about.as_ref().map(|t| t.get_ref().get(lang).to_owned()),
                    hint,
                    sign_in: app.listed.access.then(|| i18n.t(l, "tip-sign-in")),
                    open_label: i18n.t_args(l, "open-link", &named(&name)),
                    status: Some(tile_status(inp, lang, app.id.get_ref())),
                    tip: app.tip.as_ref().map(|t| rich_tip(t, &badge, lang)),
                    subtitle: Some(subtitle),
                    name,
                }
            })
            .collect();
        if !tiles.is_empty() {
            groups.push(TileGroup {
                kind: key,
                anchor: None,
                title,
                tiles,
            });
        }
    }

    let interval = f64::from(*cfg.health.interval_s.get_ref());
    let slow_ms = f64::from(*cfg.health.slow_ms.get_ref());
    let stale_s = interval * 2.5;
    let ms = args(&[("ms", Num(slow_ms))]);
    let legend = vec![
        LegendItem {
            state: "up",
            label: i18n.t(l, "status-up"),
            note: i18n.t_args(l, "legend-up", &ms),
        },
        LegendItem {
            state: "slow",
            label: i18n.t(l, "status-slow"),
            note: i18n.t_args(l, "legend-slow", &ms),
        },
        LegendItem {
            state: "down",
            label: i18n.t(l, "status-down"),
            note: i18n.t(l, "legend-down"),
        },
        LegendItem {
            state: "unknown",
            label: i18n.t(l, "status-unknown"),
            note: i18n.t_args(l, "legend-unknown", &args(&[("s", Num(stale_s))])),
        },
    ];
    let apps = cfg
        .apps
        .iter()
        .map(|app| {
            let st = tile_status(inp, lang, app.id.get_ref());
            AppRow {
                id: app.id.get_ref().clone(),
                subtitle: app.subtitle.get_ref().get(lang).to_owned(),
                state: st.state,
                label: st.label,
                name: app.name.get_ref().get(lang).to_owned(),
            }
        })
        .collect();
    let title = i18n.t(l, "group-apps");
    Door {
        about: i18n.t_args(l, "door-about", &args(&[("s", Num(interval))])),
        about_label: i18n.attr_args(l, "about-button", "aria-label", &named(&title)),
        title,
        groups,
        apps_title: i18n.t(l, "door-apps"),
        apps,
        legend,
        every: i18n.t_args(l, "legend-every", &args(&[("s", Num(interval))])),
        legend_title: i18n.t(l, "legend-title"),
        source: cfg.site.repo.as_ref().map(|r| kit::Link {
            href: r.get_ref().trim_end_matches('/').to_owned(),
            label: i18n.t(l, "footer-source"),
        }),
    }
}

/// A Shortcut link with its name under the logo (AI, brokers): no status,
/// no about box; its description (`about`) is the tooltip.
pub(crate) fn link_tile(
    inp: &Inputs<'_>,
    lang: Lang,
    link: &qdash_config::model::Link,
    kind: &'static str,
) -> Tile {
    let l = tag(lang);
    let i18n = inp.i18n;
    let name = link.name.get_ref().get(lang).to_owned();
    let named = args(&[("name", Text(&name))]);
    let about = link
        .about
        .as_ref()
        .map(|t| t.get_ref().get(lang).to_owned());
    Tile {
        id: link.id.get_ref().clone(),
        kind,
        href: link.href.get_ref().clone(),
        icon: link
            .icon
            .as_ref()
            .and_then(|i| super::bookmarks::icon_url(inp.assets, i.get_ref())),
        icon_class: icons::class(link.icon.as_ref().map(|i| i.get_ref().as_str())),
        initial: initial(&name),
        subtitle: None,
        hint: about.clone().filter(|a| *a != name),
        sign_in: None,
        about,
        open_label: i18n.t_args(l, "open-link", &named),
        status: None,
        tip: None,
        name,
    }
}
