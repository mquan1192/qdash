//! Logic-free view models with Askama derives (RQ-01 rule 3): templates only
//! print ready values. Every string the page shows comes from Fluent
//! (a literal Fluent key in a template or here) or from the config's `Text`;
//! numbers and times are formatted here, never in a template.

use std::fmt;

use askama::Template;
use qdash_config::model::{AppKind, Section};
use qdash_config::{Config, Lang};
use qdash_data::health::{State as Health, StatusView};
use qplat_astro::{LocalTime, SolarDate, SunTimes};
use qplat_web::assets::Assets;
use qplat_web::fmt::{self as qfmt, Locale};
use qplat_web::i18n::{FluentArgs, I18n};
use serde_json::json;

pub mod icons;
pub mod sky;

/// The bootstrap the page inlines: the only non-template value printed with
/// `|safe` besides [`Island`] (`cargo xtask lint` keeps that list).
pub struct BootScript<'a>(pub &'a str);

impl fmt::Display for BootScript<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// The JSON island (`<script type="application/json">`): the `js-` strings
/// and refresh settings. `<`, `>` and `&` are written as `\u003c`, `\u003e`,
/// `\u0026`, so no value can close the element (ARCHITECTURE-D0 § 4.3).
pub struct Island(String);

impl Island {
    pub fn new(value: &serde_json::Value) -> Self {
        let text = value.to_string();
        let mut out = String::with_capacity(text.len());
        for c in text.chars() {
            match c {
                '<' => out.push_str("\\u003c"),
                '>' => out.push_str("\\u003e"),
                '&' => out.push_str("\\u0026"),
                '\u{2028}' => out.push_str("\\u2028"),
                '\u{2029}' => out.push_str("\\u2029"),
                c => out.push(c),
            }
        }
        Self(out)
    }
}

impl fmt::Display for Island {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Everything a request needs to render a page.
pub struct Inputs<'a> {
    pub config: &'a Config,
    pub i18n: &'a I18n,
    pub assets: &'a Assets,
    pub status: &'a StatusView,
    /// Wall clock, Unix seconds.
    pub now: i64,
}

/// The `<html>` attributes, `<head>`, header and footer of every page.
pub struct Page {
    pub title: String,
    pub theme_auto: &'static str,
    pub sky: &'static str,
    pub sunrise: i64,
    pub sunset: i64,
    pub now: i64,
    pub today: String,
    pub theme_color: &'static str,
    pub css: String,
    pub main_js: String,
    pub modules: Vec<String>,
    pub font: String,
    pub icon_light: String,
    pub icon_dark: String,
    pub brand_light: String,
    pub brand_dark: String,
    pub alt_vi: String,
    pub alt_en: String,
    pub home: &'static str,
    pub apps_href: String,
    pub other_lang: &'static str,
    pub other_lang_href: &'static str,
    pub nav: Vec<NavItem>,
    pub themes: Vec<ThemeOption>,
    pub chip: Chip,
    pub repo: Option<String>,
    pub maintained: Option<String>,
    pub version: &'static str,
    pub version_label: String,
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

/// The Today card shell.
pub struct Today {
    pub greeting: String,
    pub hm: String,
    pub s: String,
    pub iso: String,
    pub offset_s: i32,
    pub date_long: String,
    pub date_short: String,
    pub lunar: String,
    pub lunar_short: String,
    pub lunar_year: String,
    pub sun_line: String,
    pub sun_glyph: &'static str,
    /// Share of the daylight already gone, 0–100 (SVG width).
    pub day_progress: u8,
    pub mascot: Option<String>,
}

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
    pub tooltip: String,
    pub about_label: String,
    pub open_label: String,
    pub status: Option<TileStatus>,
}

pub struct TileStatus {
    pub state: &'static str,
    pub label: String,
    pub title: String,
}

/// A section below the first screen; R1 fills it.
pub struct SectionView {
    pub id: &'static str,
    pub title: String,
    /// The R1 placeholder text; `None` for a section that is complete.
    pub soon: Option<String>,
    pub links: Vec<LinkGroup>,
}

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

/// `/` and `/en/`.
#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexPage<'a> {
    pub i18n: &'a I18n,
    pub lang: &'static str,
    pub boot: BootScript<'a>,
    pub island: Island,
    pub page: Page,
    pub scene: sky::Scene,
    pub today: Today,
    pub door: Door,
    pub sections: Vec<SectionView>,
}

/// The designed 404 page.
#[derive(Template)]
#[template(path = "404.html")]
pub struct NotFoundPage<'a> {
    pub i18n: &'a I18n,
    pub lang: &'static str,
    pub boot: BootScript<'a>,
    pub island: Island,
    pub page: Page,
    pub scene: sky::Scene,
}

/// The language tag Fluent and `<html lang>` use.
pub fn tag(lang: Lang) -> &'static str {
    match lang {
        Lang::Vi => "vi",
        Lang::En => "en",
    }
}

fn locale(lang: Lang) -> Locale {
    match lang {
        Lang::Vi => Locale::Vi,
        Lang::En => Locale::En,
    }
}

/// Home path of a language.
pub fn home(lang: Lang) -> &'static str {
    match lang {
        Lang::Vi => "/",
        Lang::En => "/en/",
    }
}

/// Modules loaded at boot, preloaded so the imports do not wait in a chain.
/// Kept in step with `web/js/registry.js` (`when: "boot"`) by a test.
pub const BOOT_MODULES: [&str; 11] = [
    "js/main.js",
    "js/registry.js",
    "js/core/motion.js",
    "js/core/store.js",
    "js/core/dom.js",
    "js/core/api.js",
    "js/features/theme.js",
    "js/features/effects.js",
    "js/features/lang.js",
    "js/features/clock.js",
    "js/features/status.js",
];

/// The font file, preloaded (RQ-13).
pub const FONT: &str = "fonts/be-vietnam-pro-qdash-var.woff2";

fn args(pairs: &[(&'static str, ArgValue<'_>)]) -> FluentArgs<'static> {
    let mut a = FluentArgs::new();
    for (k, v) in pairs {
        match v {
            ArgValue::Num(n) => a.set(*k, *n),
            ArgValue::Text(t) => a.set(*k, t.to_string()),
        }
    }
    a
}

enum ArgValue<'a> {
    Num(f64),
    Text(&'a str),
}

use ArgValue::{Num, Text};

/// Time facts of a render: local time, sun, sky slot, auto theme.
pub struct Moment {
    pub local: LocalTime,
    pub offset_s: i32,
    pub sunrise: i64,
    pub sunset: i64,
    pub slot: sky::Slot,
    pub theme_auto: &'static str,
}

impl Moment {
    pub fn new(config: &Config, now: i64) -> Self {
        let offset_min = config.utc_offset_minutes();
        let local = LocalTime::from_unix(now, offset_min);
        let sun = qplat_astro::sun_times(
            local.date,
            *config.place.lat.get_ref(),
            *config.place.lon.get_ref(),
            offset_min,
        );
        let midnight = now
            - i64::from(local.hour) * 3600
            - i64::from(local.minute) * 60
            - i64::from(local.second);
        // Polar days cannot happen at the configured latitudes; fall back to
        // 06:00 and 18:00 all the same.
        let sunrise = midnight + i64::from(sun.sunrise.unwrap_or(6 * 3600));
        let sunset = midnight + i64::from(sun.sunset.unwrap_or(18 * 3600));
        let slot = sky::Slot::at(now, sunrise, sunset);
        let theme_auto = if (sunrise..sunset).contains(&now) {
            "light"
        } else {
            "dark"
        };
        Self {
            local,
            offset_s: offset_min * 60,
            sunrise,
            sunset,
            slot,
            theme_auto,
        }
    }

    fn date(&self) -> SolarDate {
        self.local.date
    }
}

fn hm(seconds_after_midnight: i64) -> String {
    let (h, m) = SunTimes::hm(seconds_after_midnight as i32);
    format!("{h:02}:{m:02}")
}

/// The parts every page shares.
pub fn page(inp: &Inputs<'_>, lang: Lang, moment: &Moment) -> Page {
    let l = tag(lang);
    let i18n = inp.i18n;
    let a = inp.assets;
    let origin = inp.config.public_origin.get_ref().trim_end_matches('/');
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
    let version = env!("CARGO_PKG_VERSION");
    let (other_lang, other_lang_href) = match lang {
        Lang::Vi => ("en", "/en/"),
        Lang::En => ("vi", "/"),
    };
    Page {
        title: i18n.t(l, "site-title"),
        theme_auto: moment.theme_auto,
        sky: moment.slot.key(),
        sunrise: moment.sunrise,
        sunset: moment.sunset,
        now: inp.now,
        today: format!(
            "{:04}-{:02}-{:02}",
            moment.date().year(),
            moment.date().month(),
            moment.date().day()
        ),
        theme_color: if moment.theme_auto == "dark" {
            sky::THEME_COLOR_DARK
        } else {
            sky::THEME_COLOR_LIGHT
        },
        css: a.url(qplat_web::assets::STYLESHEET),
        main_js: a.url("js/main.js"),
        modules: BOOT_MODULES.iter().skip(1).map(|m| a.url(m)).collect(),
        font: a.url(FONT),
        icon_light: a.url(icons::BRAND_ON_LIGHT),
        icon_dark: a.url(icons::BRAND_ON_DARK),
        brand_light: a.url(icons::BRAND_ON_LIGHT),
        brand_dark: a.url(icons::BRAND_ON_DARK),
        alt_vi: format!("{origin}/"),
        alt_en: format!("{origin}/en/"),
        home,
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
        repo: inp.config.site.repo.as_ref().map(|r| r.get_ref().clone()),
        maintained: inp
            .config
            .site
            .maintainer
            .as_ref()
            .map(|name| i18n.t_args(l, "footer-maintained", &args(&[("name", Text(name))]))),
        version,
        version_label: i18n.t_args(l, "footer-version", &args(&[("version", Text(version))])),
    }
}

/// The worst state for the header chip and the door line: down, then slow,
/// then unknown, else up.
fn worst(status: &StatusView) -> &'static str {
    let s = &status.summary;
    if s.down > 0 {
        "down"
    } else if s.slow > 0 {
        "slow"
    } else if s.unknown > 0 {
        "unknown"
    } else {
        "up"
    }
}

/// The script strings (the `js-` part of RQ-10 decision 6): placeholders in
/// braces are filled by `features/status.js`; wording stays in Fluent.
pub fn island(inp: &Inputs<'_>, lang: Lang) -> Island {
    let l = tag(lang);
    let i18n = inp.i18n;
    let ph = |pairs: &[(&'static str, &'static str)]| {
        let mut a = FluentArgs::new();
        for (k, v) in pairs {
            a.set(*k, *v);
        }
        a
    };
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
    let counts = ph(&[("up", "{up}"), ("total", "{total}")]);
    Island::new(&json!({
        "lang": l,
        "status": {
            "url": "/api/status",
            "every_s": 30,
            "stale_s": 150,
            "names": names,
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
        },
    }))
}

/// The Today card shell.
pub fn today(inp: &Inputs<'_>, lang: Lang, moment: &Moment) -> Today {
    let l = tag(lang);
    let i18n = inp.i18n;
    let loc = locale(lang);
    let t = moment.local;
    let date = qfmt::Date::new(t.date.year(), t.date.month(), t.date.day())
        .expect("a calendar date from qplat-astro");
    let period = match t.hour {
        4..=10 => "morning",
        11..=12 => "noon",
        13..=17 => "afternoon",
        _ => "evening",
    };
    let offset_min = moment.offset_s / 60;
    let lunar = qplat_astro::lunar_from_solar(t.date, offset_min);
    let (lunar_line, lunar_short, lunar_year, mascot) = match lunar {
        Some(ld) => {
            let a = args(&[
                ("day", Num(f64::from(ld.day))),
                ("month", Num(f64::from(ld.month))),
                ("prefix", Text(if ld.day <= 10 { "mung" } else { "ngay" })),
                ("leap", Text(if ld.leap { "yes" } else { "no" })),
            ]);
            let year = qplat_astro::year_stem_branch(ld.year);
            let year_name = year.name_vi();
            (
                i18n.t_args(l, "lunar-date", &a),
                i18n.t_args(l, "lunar-short", &a),
                i18n.t_args(l, "lunar-year", &args(&[("year", Text(&year_name))])),
                icons::mascot(year.branch).map(|f| inp.assets.url(f)),
            )
        }
        None => (String::new(), String::new(), String::new(), None),
    };
    let now = inp.now;
    let local_secs = |unix: i64| (unix + i64::from(moment.offset_s)).rem_euclid(86_400);
    let at = |unix: i64| args(&[("time", Text(&hm(local_secs(unix))))]);
    let (sun_line, sun_glyph) = if now < moment.sunrise {
        (i18n.t_args(l, "sun-rise", &at(moment.sunrise)), "sunrise")
    } else if now < moment.sunset {
        (i18n.t_args(l, "sun-set", &at(moment.sunset)), "sunset")
    } else {
        (
            i18n.t_args(l, "sun-rise-tomorrow", &at(moment.sunrise + 86_400)),
            "sunrise",
        )
    };
    let day_len = (moment.sunset - moment.sunrise).max(1);
    let progress = ((now - moment.sunrise).clamp(0, day_len) * 100 / day_len) as u8;
    Today {
        greeting: i18n.t_args(l, "greeting", &args(&[("period", Text(period))])),
        hm: format!("{:02}:{:02}", t.hour, t.minute),
        s: format!("{:02}", t.second),
        iso: qfmt::rfc3339_utc(now),
        offset_s: moment.offset_s,
        date_long: qfmt::date_long(loc, date),
        date_short: format!(
            "{}, {}",
            qfmt::weekday_name(loc, date.weekday()),
            qfmt::day_month(loc, date)
        ),
        lunar: lunar_line,
        lunar_short,
        lunar_year,
        sun_line,
        sun_glyph,
        day_progress: progress,
        mascot,
    }
}

fn tile_status(inp: &Inputs<'_>, lang: Lang, id: &str) -> TileStatus {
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

fn state_label(i18n: &I18n, l: &str, state: Health) -> String {
    match state {
        Health::Up => i18n.t(l, "status-up"),
        Health::Slow => i18n.t(l, "status-slow"),
        Health::Down => i18n.t(l, "status-down"),
        Health::Unknown => i18n.t(l, "status-unknown"),
    }
}

fn initial(name: &str) -> String {
    name.chars()
        .next()
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default()
}

/// The front door: apps by kind, then the door bookmark categories with
/// Đu đỉnh after the first of them.
pub fn door(inp: &Inputs<'_>, lang: Lang) -> Door {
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
                Tile {
                    id: app.id.get_ref().clone(),
                    kind: "app",
                    href: app.href.get_ref().clone(),
                    icon: icons::url(inp.assets, app.icon.get_ref()),
                    icon_class: icons::class(Some(app.icon.get_ref())),
                    initial: initial(&name),
                    about: app.about.as_ref().map(|t| t.get_ref().get(lang).to_owned()),
                    note: None,
                    tooltip: subtitle.clone(),
                    about_label: i18n.attr_args(l, "about-button", "aria-label", &named(&name)),
                    open_label: i18n.t_args(l, "open-link", &named(&name)),
                    status: Some(tile_status(inp, lang, app.id.get_ref())),
                    subtitle: Some(subtitle),
                    name,
                }
            })
            .collect();
        if !tiles.is_empty() {
            groups.push(TileGroup {
                kind: key,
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
            title,
            note: None,
            tiles,
        });
    }
    if let Some(dd) = dudinh {
        groups.push(TileGroup {
            kind: "links",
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
    }
}

fn link_tile(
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
        name,
    }
}

fn link_groups(inp: &Inputs<'_>, lang: Lang, section: Section) -> Vec<LinkGroup> {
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

/// The sections below the first screen (R1 placeholders, real links).
pub fn sections(inp: &Inputs<'_>, lang: Lang) -> Vec<SectionView> {
    let l = tag(lang);
    let i18n = inp.i18n;
    let mut out = vec![
        SectionView {
            id: "markets",
            title: i18n.t(l, "nav-markets"),
            soon: Some(i18n.t(l, "soon-markets")),
            links: link_groups(inp, lang, Section::Markets),
        },
        SectionView {
            id: "calendar",
            title: i18n.t(l, "nav-calendar"),
            soon: Some(i18n.t(l, "soon-calendar")),
            links: Vec::new(),
        },
        SectionView {
            id: "news",
            title: i18n.t(l, "nav-news"),
            soon: Some(i18n.t(l, "soon-news")),
            links: Vec::new(),
        },
    ];
    // Bookmarks get their own section, never the news heading (R0-1 m13).
    let bookmarks = link_groups(inp, lang, Section::Bookmarks);
    if !bookmarks.is_empty() {
        out.push(SectionView {
            id: "shortcuts",
            title: i18n.t(l, "shortcuts-title"),
            soon: None,
            links: bookmarks,
        });
    }
    out
}

/// `/` or `/en/`.
pub fn index<'a>(inp: &Inputs<'a>, lang: Lang) -> IndexPage<'a> {
    let moment = Moment::new(inp.config, inp.now);
    IndexPage {
        i18n: inp.i18n,
        lang: tag(lang),
        boot: BootScript(inp.assets.boot_script()),
        island: island(inp, lang),
        page: page(inp, lang, &moment),
        scene: sky::Scene::new(inp.now, &moment),
        today: today(inp, lang, &moment),
        door: door(inp, lang),
        sections: sections(inp, lang),
    }
}

/// The 404 page in `lang`.
pub fn not_found<'a>(inp: &Inputs<'a>, lang: Lang) -> NotFoundPage<'a> {
    let moment = Moment::new(inp.config, inp.now);
    let mut page = page(inp, lang, &moment);
    page.title = format!(
        "{} · {}",
        inp.i18n.t(tag(lang), "not-found-title"),
        page.title
    );
    NotFoundPage {
        i18n: inp.i18n,
        lang: tag(lang),
        boot: BootScript(inp.assets.boot_script()),
        island: island(inp, lang),
        page,
        scene: sky::Scene::new(inp.now, &moment),
    }
}
