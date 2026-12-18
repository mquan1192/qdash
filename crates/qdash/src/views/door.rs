//! The front door (C1–C9, B5, A10, A16; owner task R1-14): apps by kind
//! ("QHome", "Tiện ích" from `door.ftl`), the door bookmark categories (AI)
//! with the Đu đỉnh tile, live health, the incident line in the head, the
//! one-line legend (full legend on hover, focus or tap) and the door's
//! about box with every app. Tiles show the short name only (owner,
//! 18/12/2026); the subtitle and description are in each tile's about box
//! and tooltip. Templates: `components/{door,app-card}.html`; strings:
//! `door.ftl`; script: `features/status.js` (`/api/status`).

use qdash_config::Lang;
use qdash_config::model::{AppKind, Section};
use qdash_data::health::State as Health;
use qplat_web::i18n::I18n;
use serde_json::json;

use super::{Inputs, Num, Text, args, icons, initial, kit, markets, placeholders, tag, worst};

/// The front door.
pub struct Door {
    pub summary: Summary,
    pub about: String,
    pub about_label: String,
    pub groups: Vec<TileGroup>,
    /// Every app with its status word, in the door's about box: the path a
    /// touch screen has to each app's description and status (R0-1 M1).
    pub apps_title: String,
    pub apps: Vec<AppRow>,
    pub legend: Vec<LegendItem>,
    pub every: String,
    /// Title of the full legend (its popover) and the hidden prefix of the
    /// one-line legend button.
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

pub struct Summary {
    pub state: &'static str,
    pub text: String,
    pub count: String,
}

pub struct LegendItem {
    pub state: &'static str,
    pub label: String,
    pub note: String,
}

pub struct TileGroup {
    pub kind: &'static str,
    /// `id` of a link group, `door-<category id>`: the jump bar's "AI" target (R1-15).
    pub anchor: Option<String>,
    pub title: String,
    pub note: Option<String>,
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
    pub note: Option<String>,
    /// The link's tooltip: an app's subtitle with its status, else the
    /// link's description or name.
    pub tooltip: String,
    pub about_label: String,
    pub open_label: String,
    pub status: Option<TileStatus>,
    /// The Đu đỉnh tile's live content (latest video, age class); R1-12.
    pub dudinh: Option<markets::DuDinhTile>,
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
    let names: serde_json::Map<String, serde_json::Value> = inp
        .config
        .apps
        .iter()
        .map(|app| {
            (
                app.id.get_ref().clone(),
                json!(app.name.get_ref().get(lang)),
            )
        })
        .collect();
    let subs: serde_json::Map<String, serde_json::Value> = inp
        .config
        .apps
        .iter()
        .map(|app| {
            (
                app.id.get_ref().clone(),
                json!(app.subtitle.get_ref().get(lang)),
            )
        })
        .collect();
    let counts = ph(&[("up", "{up}"), ("total", "{total}")]);
    json!({
        "url": "/api/status",
        "every_s": 30,
        "stale_s": 150,
        "names": names,
        "subs": subs,
        "tip": i18n.t_args(l, "tile-tip", &ph(&[("first", "{sub}"), ("second", "{state}")])),
        "state": {
            "up": i18n.t(l, "status-up"),
            "slow": i18n.t(l, "status-slow"),
            "down": i18n.t(l, "status-down"),
            "unknown": i18n.t(l, "status-unknown"),
        },
        "latency": i18n.t_args(l, "status-with-latency", &ph(&[("label", "{label}"), ("ms", "{ms}")])),
        "chip": i18n.t_args(l, "svc-chip", &counts),
        "chip_short": i18n.t_args(l, "svc-chip-short", &counts),
        "door": {
            "up": i18n.t(l, "door-status-ok"),
            "slow": i18n.t_args(l, "door-status-slow", &ph(&[("names", "{names}")])),
            "down": i18n.t_args(l, "door-status-down", &ph(&[("names", "{names}")])),
            "both": i18n.t_args(l, "door-status-both", &ph(&[("down", "{down}"), ("slow", "{slow}")])),
            "unknown": i18n.t_args(l, "door-status-unknown", &ph(&[("n", "{n}")])),
            // the plural form for one app ("1 app"); the line above is the other form
            "unknown_one": i18n.t_args(l, "door-status-unknown", &args(&[("n", Num(1.0))])),
        },
        "count": i18n.t_args(l, "door-count", &counts),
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

/// The front door: apps by kind, then the door bookmark categories with
/// Đu đỉnh after the first of them.
pub fn build(inp: &Inputs<'_>, lang: Lang) -> Door {
    let l = tag(lang);
    let i18n = inp.i18n;
    let cfg = inp.config;
    let named = |name: &str| args(&[("name", Text(name))]);
    let mut groups = Vec::new();
    for (kind, key, title, note) in [
        (
            AppKind::Own,
            "own",
            i18n.t(l, "group-own"),
            i18n.t(l, "group-own-note"),
        ),
        (
            AppKind::Selfhost,
            "selfhost",
            i18n.t(l, "group-selfhost"),
            i18n.t(l, "group-selfhost-note"),
        ),
    ] {
        let tiles: Vec<Tile> = cfg
            .apps
            .iter()
            .filter(|a| a.kind == kind)
            .map(|app| {
                let name = app.name.get_ref().get(lang).to_owned();
                let subtitle = app.subtitle.get_ref().get(lang).to_owned();
                let status = tile_status(inp, lang, app.id.get_ref());
                Tile {
                    id: app.id.get_ref().clone(),
                    kind: "app",
                    href: app.href.get_ref().clone(),
                    icon: icons::url(inp.assets, app.icon.get_ref()),
                    icon_class: icons::class(Some(app.icon.get_ref())),
                    initial: initial(&name),
                    about: app.about.as_ref().map(|t| t.get_ref().get(lang).to_owned()),
                    note: None,
                    tooltip: i18n.t_args(
                        l,
                        "tile-tip",
                        &args(&[("first", Text(&subtitle)), ("second", Text(&status.title))]),
                    ),
                    about_label: i18n.attr_args(l, "about-button", "aria-label", &named(&name)),
                    open_label: i18n.t_args(l, "open-link", &named(&name)),
                    status: Some(status),
                    dudinh: None,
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
                note: Some(note),
                tiles,
            });
        }
    }
    let mut dudinh = cfg.dudinh.as_ref().map(|dd| {
        let name = dd.name.get_ref().get(lang).to_owned();
        let about = dd.about.as_ref().map(|t| t.get_ref().get(lang).to_owned());
        Tile {
            id: "dudinh".to_owned(),
            kind: "dd",
            href: dd.href.get_ref().clone(),
            icon: dd
                .icon
                .as_ref()
                .and_then(|i| icons::url(inp.assets, i.get_ref())),
            icon_class: icons::class(dd.icon.as_ref().map(|i| i.get_ref().as_str())),
            initial: initial(&name),
            subtitle: None,
            tooltip: about.clone().unwrap_or_else(|| name.clone()),
            about,
            note: None,
            about_label: i18n.attr_args(l, "about-button", "aria-label", &named(&name)),
            open_label: i18n.t_args(l, "open-link", &named(&name)),
            status: None,
            dudinh: markets::dudinh(inp, lang),
            name,
        }
    });
    for cat in cfg.bookmarks.iter().filter(|b| b.section == Section::Door) {
        let mut tiles: Vec<Tile> = cat
            .links
            .iter()
            .map(|link| link_tile(inp, lang, link, "ai"))
            .collect();
        let mut title = cat.title.get_ref().get(lang).to_owned();
        if let Some(dd) = dudinh.take() {
            title = i18n.t_args(
                l,
                "group-pair",
                &args(&[("first", Text(&title)), ("second", Text(&dd.name))]),
            );
            tiles.push(dd);
        }
        groups.push(TileGroup {
            kind: "links",
            anchor: Some(format!("door-{}", cat.id.get_ref())),
            title,
            note: None,
            tiles,
        });
    }
    if let Some(dd) = dudinh {
        groups.push(TileGroup {
            kind: "links",
            anchor: None,
            title: dd.name.clone(),
            note: None,
            tiles: vec![dd],
        });
    }

    let status = inp.status;
    let s = &status.summary;
    let state = worst(status);
    let names_in = |want: Health| {
        status
            .services
            .iter()
            .filter(|v| v.state == want)
            .filter_map(|v| cfg.apps.iter().find(|a| a.id.get_ref() == &v.id))
            .map(|a| a.name.get_ref().get(lang).to_owned())
            .collect::<Vec<_>>()
            .join(", ")
    };
    // Every app that is down or slow is named, down first (R0-1 M1).
    let down = (s.down > 0).then(|| {
        i18n.t_args(
            l,
            "door-status-down",
            &args(&[("names", Text(&names_in(Health::Down)))]),
        )
    });
    let slow = (s.slow > 0).then(|| {
        i18n.t_args(
            l,
            "door-status-slow",
            &args(&[("names", Text(&names_in(Health::Slow)))]),
        )
    });
    let text = match (down, slow) {
        (Some(down), Some(slow)) => i18n.t_args(
            l,
            "door-status-both",
            &args(&[("down", Text(&down)), ("slow", Text(&slow))]),
        ),
        (Some(line), None) | (None, Some(line)) => line,
        (None, None) if state == "unknown" => i18n.t_args(
            l,
            "door-status-unknown",
            &args(&[("n", Num(s.unknown as f64))]),
        ),
        (None, None) => i18n.t(l, "door-status-ok"),
    };
    let counts = args(&[
        ("up", Num((s.up + s.slow) as f64)),
        ("total", Num(s.total as f64)),
    ]);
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
    let door_title = i18n.t(l, "door-title");
    Door {
        summary: Summary {
            state,
            text,
            count: i18n.t_args(l, "door-count", &counts),
        },
        about: i18n.t_args(l, "door-about", &args(&[("s", Num(interval))])),
        about_label: i18n.attr_args(l, "about-button", "aria-label", &named(&door_title)),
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
            .and_then(|i| icons::url(inp.assets, i.get_ref())),
        icon_class: icons::class(link.icon.as_ref().map(|i| i.get_ref().as_str())),
        initial: initial(&name),
        subtitle: None,
        tooltip: about.clone().unwrap_or_else(|| name.clone()),
        about,
        note: None,
        about_label: i18n.attr_args(l, "about-button", "aria-label", &named),
        open_label: i18n.t_args(l, "open-link", &named),
        status: None,
        dudinh: None,
        name,
    }
}
