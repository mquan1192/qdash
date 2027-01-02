//! Logic-free view models with Askama derives (RQ-01 rule 3): templates only
//! print ready values. Every string the page shows comes from Fluent
//! (a literal Fluent key in a template or here) or from the config's `Text`;
//! numbers and times are formatted here, never in a template.
//!
//! One module per card slice (R1-PLAN § 1): each owns its view model, its
//! `build` function and, if it needs any, its part of the JSON island. This
//! file holds what every page shares and composes the pages; after R1-01
//! only the coordinator changes it.

use std::fmt;

use askama::Template;
use qdash_config::{Config, Lang};
use qdash_data::health::StatusView;
use qdash_data::sources::Slots;
use qplat_astro::{LocalTime, SolarDate, SunTimes};
use qplat_web::assets::Assets;
use qplat_web::fmt::Locale;
use qplat_web::i18n::{FluentArgs, I18n};
use serde_json::json;

pub mod account;
pub mod bookmarks;
pub mod calendar;
pub mod chrome;
pub mod door;
pub mod footer;
pub mod history;
pub mod icons;
pub mod kit;
pub mod markets;
pub mod mascot;
pub mod news;
pub mod occasion;
pub mod rain;
pub mod shortcut;
pub mod sky;
pub mod today;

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
    /// The live sources (`None` slots: not configured). A card reads its
    /// slot with `snapshot_at(now)`, never by waiting for a fetch.
    pub sources: &'a Slots,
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
    pub brand: String,
    pub alt_vi: String,
    pub alt_en: String,
    /// Open Graph (R2-25f): this page's absolute address, the static
    /// 1200 x 630 image `/og.png` on the configured origin, the page's
    /// locale and the other one.
    pub og_url: String,
    pub og_image: String,
    /// The head icons, each with its content hash ([`Assets::versioned`]).
    pub favicon_ico: String,
    pub favicon_svg: String,
    pub touch_icon: String,
    pub og_locale: &'static str,
    pub og_locale_alt: &'static str,
    pub home: &'static str,
    /// Header, jump bar, search and control sheet (R1-15).
    pub chrome: chrome::Chrome,
    /// Footer (R1-17).
    pub footer: footer::Footer,
    /// Real wall clock when the body was rendered, Unix seconds
    /// (`data-rendered`): never the test clock, so the browser can tell a
    /// page the service worker stored long ago (R2-PLAN § 2.6).
    pub rendered: i64,
    /// The binary that rendered the page (`data-build`,
    /// `crate::routes::build`).
    pub build: &'static str,
    /// The occasion of the day (`data-occasion`, `data-fx`); `None` on an
    /// ordinary day.
    pub occasion: Option<occasion::Occasion>,
    /// `[idle] after_min` (`data-idle-min`; 0: never).
    pub idle_min: u32,
    /// `[scene] life_gap_s` while `[scene] life` is on (`data-life`).
    pub life_gap: Option<(u32, u32)>,
    /// `[pwa] enabled` (`data-pwa`).
    pub pwa: bool,
    /// `[mascot] show`: print the mascot of the year and its switch.
    pub mascot_show: bool,
    /// The account button, its panel and the egg; `None` while sign-in is off.
    pub account: Option<account::Account>,
    /// `[mascot] hints` (`data-hints="off"` when false).
    pub hints: bool,
    /// The fixed life sequence of `QDASH_TEST_LIFE` (`data-test-life`);
    /// only the test-hook build ever sets it.
    pub test_life: Option<String>,
}

impl Page {
    /// Sign-in is on: print its markup, the same for every visitor. The
    /// corner of the Today card is then for the visitor's own pet, so the
    /// mascot of the year gives way.
    pub fn sign_in(&mut self, inp: &Inputs<'_>, lang: Lang) {
        self.account = Some(account::build(inp, lang));
        self.mascot_show = false;
    }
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
    pub today: today::Today,
    /// The zodiac mascot on the Today card (`components/mascot.html`).
    pub mascot: mascot::Mascot,
    /// The one-line price strip of the first screen (R1-12).
    pub strip: markets::Strip,
    pub door: door::Door,
    pub shortcut: shortcut::Shortcut,
    /// The overview's Đu đỉnh zone.
    pub ddz: Option<markets::DuDinhTile>,
    pub markets: markets::Markets,
    pub calendar: calendar::Calendar,
    pub rain: rain::Rain,
    pub news: news::News,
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

/// The number and date formats of a language.
pub fn locale(lang: Lang) -> Locale {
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

/// Fluent arguments from literal pairs.
pub(crate) fn args(pairs: &[(&'static str, ArgValue<'_>)]) -> FluentArgs<'static> {
    let mut a = FluentArgs::new();
    for (k, v) in pairs {
        match v {
            ArgValue::Num(n) => a.set(*k, *n),
            ArgValue::Text(t) => a.set(*k, t.to_string()),
        }
    }
    a
}

/// Arguments that keep `{name}` in the text, for strings a script fills in.
pub(crate) fn placeholders(pairs: &[(&'static str, &'static str)]) -> FluentArgs<'static> {
    let mut a = FluentArgs::new();
    for (k, v) in pairs {
        a.set(*k, *v);
    }
    a
}

pub(crate) enum ArgValue<'a> {
    Num(f64),
    Text(&'a str),
}

pub(crate) use ArgValue::{Num, Text};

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

    /// The local date.
    pub fn date(&self) -> SolarDate {
        self.local.date
    }
}

/// `HH:MM` of seconds after local midnight.
pub(crate) fn hm(seconds_after_midnight: i64) -> String {
    let (h, m) = SunTimes::hm(seconds_after_midnight as i32);
    format!("{h:02}:{m:02}")
}

/// The parts every page shares.
pub fn page(inp: &Inputs<'_>, lang: Lang, moment: &Moment) -> Page {
    let l = tag(lang);
    let a = inp.assets;
    let origin = inp.config.public_origin.get_ref().trim_end_matches('/');
    Page {
        title: inp.i18n.t(l, "site-title"),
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
        brand: a.url(icons::BRAND),
        alt_vi: format!("{origin}/"),
        alt_en: format!("{origin}/en/"),
        og_url: if tag(lang) == "en" {
            format!("{origin}/en/")
        } else {
            format!("{origin}/")
        },
        og_image: format!("{origin}{}", a.versioned("og.png")),
        favicon_ico: a.versioned("favicon.ico"),
        favicon_svg: a.versioned("favicon.svg"),
        touch_icon: a.versioned("apple-touch-icon.png"),
        og_locale: if tag(lang) == "en" { "en_US" } else { "vi_VN" },
        og_locale_alt: if tag(lang) == "en" { "vi_VN" } else { "en_US" },
        home: home(lang),
        chrome: chrome::build(inp, lang),
        footer: footer::build(inp, lang),
        rendered: wall_clock(),
        build: crate::routes::build(),
        occasion: occasion::current(inp, moment),
        idle_min: *inp.config.idle.after_min.get_ref(),
        life_gap: inp.config.scene.life.then(|| inp.config.scene.life_gap()),
        pwa: inp.config.pwa.enabled,
        mascot_show: inp.config.mascot.show,
        account: None,
        hints: inp.config.mascot.hints,
        test_life: None,
    }
}

/// The system clock, Unix seconds (not `Inputs::now`, which the test hooks
/// may shift).
fn wall_clock() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

/// The worst state for the header chip and the door line: down, then slow,
/// then unknown, else up.
pub(crate) fn worst(status: &StatusView) -> &'static str {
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

/// First letter of a name, upper case: the badge of a link without an icon.
pub(crate) fn initial(name: &str) -> String {
    name.chars()
        .next()
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default()
}

/// The script strings (the `js-` part of RQ-10 decision 6): one key per
/// slice that needs strings its `/api/*?lang=` answer does not carry. A
/// slice whose `island` returns `None` adds nothing.
pub fn island(inp: &Inputs<'_>, lang: Lang) -> Island {
    let mut map = serde_json::Map::new();
    map.insert("lang".to_owned(), json!(tag(lang)));
    map.insert("status".to_owned(), door::island(inp, lang));
    let parts = [
        ("today", today::island(inp, lang)),
        ("markets", markets::island(inp, lang)),
        ("calendar", calendar::island(inp, lang)),
        ("rain", rain::island(inp, lang)),
        ("news", news::island(inp, lang)),
        ("chrome", chrome::island(inp, lang)),
        ("states", kit::island(inp, lang)),
    ];
    for (key, part) in parts {
        if let Some(part) = part {
            map.insert(key.to_owned(), part);
        }
    }
    Island::new(&serde_json::Value::Object(map))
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
        scene: sky::Scene::new(&inp.config.scene),
        today: today::build(inp, lang, &moment),
        mascot: mascot::build(inp, lang, &moment),
        strip: markets::strip(inp, lang),
        door: door::build(inp, lang),
        shortcut: shortcut::build(inp, lang),
        ddz: markets::dudinh(inp, lang),
        markets: markets::build(inp, lang),
        calendar: calendar::build(inp, lang, &moment),
        rain: rain::build(inp, lang),
        news: news::build(inp, lang),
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
    page.chrome.apps_href = Some(format!("{}#apps", home(lang)));
    NotFoundPage {
        i18n: inp.i18n,
        lang: tag(lang),
        boot: BootScript(inp.assets.boot_script()),
        island: island(inp, lang),
        page,
        scene: sky::Scene::new(&inp.config.scene),
    }
}
