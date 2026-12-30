//! Typed config model: what `/etc/qdash/qdash.toml` may contain (RQ-02,
//! ARCHITECTURE-D0 § 5, 04-DESIGN-DIRECTIONS § Owner choice).
//!
//! Rules: `deny_unknown_fields` on every table, no `untagged`, no `flatten`
//! (both lose positions and field checks). Fields that pass 2 checks are
//! `Spanned`, so its messages point into the file. Defaults come from
//! `#[serde(default)]`. Pass 1 (`toml::from_str`) checks syntax, types,
//! unknown and missing keys; everything else is in `validate`.

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

use serde::Deserialize;
use serde::de::{self, Deserializer, MapAccess, Visitor};
use toml::Spanned;

/// The whole file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Address and port of the plain HTTP listener; `QDASH_LISTEN` overrides it.
    #[serde(default = "default_listen")]
    pub listen: Spanned<String>,
    /// `https://` origin the page is served from (hreflang, canonical links).
    pub public_origin: Spanned<String>,
    #[serde(default)]
    pub default_lang: Lang,
    /// Fixed offset used for "today", the lunar calendar and display, `±HH:MM`.
    #[serde(default = "default_utc_offset")]
    pub utc_offset: Spanned<String>,
    #[serde(default = "default_data_dir")]
    pub data_dir: PathBuf,
    /// The host's site list (`version: 1` JSON, see [`crate::sites`]): read
    /// at start and on every reload; a missing or broken file is a warning.
    #[serde(default)]
    pub sites_file: Option<Spanned<String>>,
    /// `X-Forwarded-*` is honoured only from these IP addresses.
    #[serde(default)]
    pub trusted_proxies: Vec<Spanned<String>>,
    /// Paths that belong to other apps behind the same proxy (`/khk`, …).
    #[serde(default)]
    pub reserved_prefixes: Vec<Spanned<String>>,
    /// Body of `/robots.txt`, instead of the built-in one.
    #[serde(default)]
    pub robots_txt: Option<String>,
    /// `Strict-Transport-Security` for this many seconds; absent: not sent.
    /// Browsers then refuse plain `http://` to the host until it runs out,
    /// so it goes on only once every way in (LAN included) has TLS.
    #[serde(default)]
    pub hsts_max_age_s: Option<Spanned<u32>>,
    /// The city of the weather, the sky and the sun times.
    pub place: Place,
    /// Defaults for every app check.
    #[serde(default)]
    pub health: Health,
    #[serde(default)]
    pub site: Site,
    #[serde(default)]
    pub sources: Sources,
    /// Launcher apps (contract C1–C9), in page order.
    #[serde(default)]
    pub apps: Vec<App>,
    /// Link categories (AI, brokers, other bookmarks), in page order.
    #[serde(default)]
    pub bookmarks: Vec<Bookmarks>,
    /// The Đu đỉnh item (B7): link, warning text; its data is `sources.dudinh`.
    #[serde(default)]
    pub dudinh: Option<DuDinh>,
    /// Sandboxed third-party frames (B3 Windy, B4 ticker).
    #[serde(default)]
    pub embeds: Vec<Embed>,
    /// Days the page decorates and counts down to; the owner adds family days here.
    #[serde(default)]
    pub occasions: Vec<Occasion>,
    /// Days off decided year by year (the Tết week, days in lieu), added to
    /// the holidays qdash computes.
    #[serde(default)]
    pub days_off: Vec<DayOff>,
    /// The drawn sky of the hero: landmarks, occasional animations, rain (R2-PLAN § 2.1, § 2.3).
    #[serde(default)]
    pub scene: Scene,
    /// The zodiac mascot on the Today card (A13, R2-PLAN § 2.4).
    #[serde(default)]
    pub mascot: Mascot,
    /// Sign-in and the visitor's own pet (owner, 28/12/2026).
    #[serde(default)]
    pub account: Account,
    /// Idle mode (R2-PLAN § 2.8).
    #[serde(default)]
    pub idle: Idle,
    /// The installable app and its service worker (R2-PLAN § 2.6).
    #[serde(default)]
    pub pwa: Pwa,
}

fn default_listen() -> Spanned<String> {
    Spanned::new(0..0, "127.0.0.1:8080".to_owned())
}

fn default_utc_offset() -> Spanned<String> {
    Spanned::new(0..0, "+07:00".to_owned())
}

fn default_data_dir() -> PathBuf {
    PathBuf::from("/var/lib/qdash")
}

/// Page language.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Vi,
    En,
}

/// Text the operator owns, in both languages.
///
/// In the file: `"QTask"` (same in both languages, for product names) or
/// `{ vi = "Mật khẩu", en = "Passwords" }`. A table without `en` falls back to
/// `vi` and is a warning. Hand-written visitor, not `untagged` (RQ-02 trap 7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    vi: String,
    en: Option<String>,
}

impl Text {
    /// A text built in code (the site list): `en: None` falls back to `vi`.
    pub fn new(vi: impl Into<String>, en: Option<String>) -> Self {
        Self { vi: vi.into(), en }
    }

    /// The text in `lang`; English falls back to Vietnamese.
    pub fn get(&self, lang: Lang) -> &str {
        match lang {
            Lang::Vi => &self.vi,
            Lang::En => self.en.as_deref().unwrap_or(&self.vi),
        }
    }

    pub fn vi(&self) -> &str {
        &self.vi
    }

    /// `None` when the file gave only `vi`.
    pub fn en(&self) -> Option<&str> {
        self.en.as_deref()
    }
}

impl<'de> Deserialize<'de> for Text {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(TextVisitor)
    }
}

struct TextVisitor;

impl<'de> Visitor<'de> for TextVisitor {
    type Value = Text;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a string, or a table { vi = \"...\", en = \"...\" }")
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<Text, E> {
        Ok(Text {
            vi: v.to_owned(),
            en: Some(v.to_owned()),
        })
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Text, A::Error> {
        const FIELDS: &[&str] = &["vi", "en"];
        let mut vi = None;
        let mut en = None;
        while let Some(key) = map.next_key::<String>()? {
            let slot = match key.as_str() {
                "vi" => &mut vi,
                "en" => &mut en,
                other => return Err(de::Error::unknown_field(other, FIELDS)),
            };
            if slot.is_some() {
                return Err(de::Error::duplicate_field(if key == "vi" {
                    "vi"
                } else {
                    "en"
                }));
            }
            *slot = Some(map.next_value::<String>()?);
        }
        let vi = vi.ok_or_else(|| de::Error::missing_field("vi"))?;
        Ok(Text { vi, en })
    }
}

/// The city of the weather and the sun times.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub name: Spanned<Text>,
    pub lat: Spanned<f64>,
    pub lon: Spanned<f64>,
}

/// Health check settings (RQ-08). Defaults: 60 s, 5000 ms, 1000 ms.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Health {
    #[serde(default = "default_interval_s")]
    pub interval_s: Spanned<u32>,
    #[serde(default = "default_timeout_ms")]
    pub timeout_ms: Spanned<u32>,
    /// Slower than this is "slow"; `0` turns "slow" off.
    #[serde(default = "default_slow_ms")]
    pub slow_ms: Spanned<u32>,
}

impl Default for Health {
    fn default() -> Self {
        Self {
            interval_s: default_interval_s(),
            timeout_ms: default_timeout_ms(),
            slow_ms: default_slow_ms(),
        }
    }
}

fn default_interval_s() -> Spanned<u32> {
    Spanned::new(0..0, 60)
}

fn default_timeout_ms() -> Spanned<u32> {
    Spanned::new(0..0, 5000)
}

fn default_slow_ms() -> Spanned<u32> {
    Spanned::new(0..0, 1000)
}

/// Page-wide settings: footer, search, donate images.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    /// Source code link in the footer and the about popover.
    #[serde(default)]
    pub repo: Option<Spanned<String>>,
    /// Name in "Maintained by …".
    #[serde(default)]
    pub maintainer: Option<String>,
    /// Search engines (A3). The page shows only the first (owner, 18/12/2026:
    /// Google only, no picker), and only its origin joins `form-action`.
    #[serde(default)]
    pub search: Vec<SearchEngine>,
    /// The donate popover's QR image (A9, A12).
    #[serde(default)]
    pub donate: Option<Donate>,
}

/// One web search engine: a GET form to `action` with the query in `param`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchEngine {
    pub id: Spanned<String>,
    pub name: Spanned<Text>,
    pub action: Spanned<String>,
    #[serde(default = "default_param")]
    pub param: String,
}

fn default_param() -> String {
    "q".to_owned()
}

/// Donate popover images.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Donate {
    pub qr: Spanned<String>,
    /// Unused since 1.1.0 (the popover shows only the QR code); still read
    /// so an older config loads.
    #[serde(default)]
    pub beer: Option<Spanned<String>>,
}

/// Live data sources (ARCHITECTURE-D0 § 4.2, § 4.4). A source that is absent
/// is not fetched and its card shows its empty state.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sources {
    /// QMystic `lich-ngay` (B1, B1b); native only.
    #[serde(default)]
    pub almanac: Option<Source>,
    /// Public holidays (B1), computed; the yearly days off are [`Config::days_off`].
    #[serde(default)]
    pub holidays: Option<Source>,
    /// Weather and air quality (B2, B2a, B3a) from Open-Meteo.
    #[serde(default)]
    pub weather: Option<Source>,
    /// USD, gold and petrol (B8), one upstream each.
    #[serde(default)]
    pub markets: Option<Source>,
    /// Đu đỉnh latest video (B7) from the YouTube Atom feed.
    #[serde(default)]
    pub dudinh: Option<Source>,
    /// Headlines (D1, D2) from the publishers' RSS files.
    #[serde(default)]
    pub news: Option<Source>,
}

impl Sources {
    /// Every configured source with its id, in a fixed order.
    pub fn iter(&self) -> impl Iterator<Item = (&'static str, &Source)> {
        [
            ("almanac", &self.almanac),
            ("holidays", &self.holidays),
            ("weather", &self.weather),
            ("markets", &self.markets),
            ("dudinh", &self.dudinh),
            ("news", &self.news),
        ]
        .into_iter()
        .filter_map(|(id, s)| s.as_ref().map(|s| (id, s)))
    }

    /// The parts of a source that have their own envelope and may have their
    /// own credit (ARCHITECTURE-D0 § 4.3 as changed by R1-PAYLOADS § 9).
    pub fn parts(id: &str) -> &'static [&'static str] {
        match id {
            "weather" => &["weather", "air"],
            "markets" => &["usd", "gold", "fuel"],
            "news" => &["domestic", "world"],
            _ => &[],
        }
    }

    /// The addresses a source reads, by name: what `urls` may replace. A
    /// source with none here reads its `url` (`almanac`, `dudinh`) or reads
    /// nothing at all (`holidays`).
    pub fn upstreams(id: &str) -> &'static [&'static str] {
        match id {
            "weather" => &["forecast", "air"],
            "markets" => &["usd", "gold", "fuel"],
            "news" => &[
                "cafef",
                "vnexpress-thoi-su",
                "vnexpress-kinh-doanh",
                "thanhnien-home",
                "thanhnien-kinh-te",
                "thanhnien-thoi-su",
                "tuoitre-kinh-doanh",
                "tuoitre-thoi-su",
                "dantri-thoi-su",
                "dantri-kinh-doanh",
                "vnexpress-the-gioi",
                "dantri-the-gioi",
                "thanhnien-the-gioi",
                "tuoitre-the-gioi",
            ],
            _ => &[],
        }
    }
}

/// One source: how to read it and, optionally, its own timing.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub mode: Spanned<Mode>,
    /// The one address of `almanac` and `dudinh`; the other sources have
    /// built-in addresses that [`Source::urls`] may replace.
    #[serde(default)]
    pub url: Option<Spanned<String>>,
    /// Replacements of built-in addresses, by name ([`Sources::upstreams`]).
    #[serde(default)]
    pub urls: BTreeMap<String, Spanned<String>>,
    /// Replaces the `User-Agent` of this source's requests, for a publisher
    /// that refuses qdash's own.
    #[serde(default)]
    pub user_agent: Option<Spanned<String>>,
    /// Override of the built-in refresh interval.
    #[serde(default)]
    pub refresh_s: Option<Spanned<u32>>,
    #[serde(default)]
    pub stale_after_s: Option<Spanned<u32>>,
    #[serde(default)]
    pub expire_after_s: Option<Spanned<u32>>,
    /// Who published the data, shown beside it with a link (contract B2,
    /// B8a, D1): never taken from the payload. An entry without `part`
    /// covers the whole source; `part` names one block of it (see
    /// [`Sources::parts`]) and wins for that block.
    #[serde(default)]
    pub credit: Vec<Credit>,
}

impl Source {
    /// The credit of `part` (`None`: the whole source), else the one
    /// without a part.
    pub fn credit(&self, part: Option<&str>) -> Option<&Credit> {
        let named = part.and_then(|p| {
            self.credit
                .iter()
                .find(|c| c.part.as_ref().is_some_and(|q| q.get_ref() == p))
        });
        named.or_else(|| self.credit.iter().find(|c| c.part.is_none()))
    }
}

/// Attribution of a source or of one part of it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Credit {
    /// The block it covers (`usd`, `air`, `world`, …); absent: the whole source.
    #[serde(default)]
    pub part: Option<Spanned<String>>,
    /// Publisher name as shown ("Open-Meteo.com", "Vietcombank").
    pub name: Spanned<Text>,
    /// The publisher's public page (`https://` only).
    pub href: Spanned<String>,
}

/// How qdash gets a source. Only `native` works; `feed` (a file written by
/// a job on another machine) ended with 1.4.0 and is still read so that an
/// older config gets a clear message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Native,
    Feed,
}

/// The two kinds of launcher apps (owner, 18/12/2026).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppKind {
    /// Built at home: QMystic, QLaw, QTask, stocks.
    Own,
    /// Installed from another project: Vaultwarden, Immich, …
    Selfhost,
}

/// One launcher app with a health check.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct App {
    pub id: Spanned<String>,
    pub kind: AppKind,
    /// Short name on the tile ("Tử Vi", "Kế Hoạch").
    pub name: Spanned<Text>,
    /// One line under the name: the app's product name and job.
    pub subtitle: Spanned<Text>,
    /// The tile's hover and long-press hint ("Vaultwarden: két mật khẩu",
    /// the old site's description); defaults to `subtitle`.
    #[serde(default)]
    pub hint: Option<Spanned<Text>>,
    /// Longer text of the about popover (A16).
    #[serde(default)]
    pub about: Option<Spanned<Text>>,
    pub href: Spanned<String>,
    /// Name of an icon embedded in the binary, or an `https://` URL.
    pub icon: Spanned<String>,
    /// Without `check`, the link itself is checked with the `[health]` defaults.
    #[serde(default)]
    pub check: Option<Check>,
    /// The large tooltip's full description (`[apps.tip]`, owner
    /// 21/12/2026, as on the old site); without it the tooltip shows the
    /// hint.
    #[serde(default)]
    pub tip: Option<Tip>,
    /// Id of the app's entry in the host's site list (`khk`, `qlaw`, …): its
    /// address comes from `QHOME_URL_<ID>`, else the list, else `href`
    /// ([`crate::sites`]).
    #[serde(default)]
    pub site: Option<Spanned<String>>,
    /// Set from the site list, never from the file.
    #[serde(skip)]
    pub listed: Listed,
}

/// What the site list adds to an app (see [`crate::sites::resolve`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Listed {
    /// The site sits behind a sign-in (the tooltip says so).
    pub access: bool,
    /// The app is not in the file: the list added it. Its description is
    /// Vietnamese only, so English pages show no hint for it.
    pub added: bool,
}

impl App {
    /// The tile's hint in `lang` (`hint`, else `subtitle`); `None` on English
    /// pages for an app the site list added (its text is Vietnamese only).
    pub fn hint_in(&self, lang: Lang) -> Option<&str> {
        if self.listed.added && lang == Lang::En {
            return None;
        }
        Some(
            self.hint
                .as_ref()
                .unwrap_or(&self.subtitle)
                .get_ref()
                .get(lang),
        )
    }
}

/// An app's full description in its large tooltip (`[apps.tip]`): a title
/// line ("QTask — không gian kế hoạch riêng"), an optional one-line lede, an
/// optional list whose items start with a bold label ("Sự kiện: lịch trình
/// từng ngày") and an optional muted note. The badge on the title line
/// comes from the app's kind, not from the file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tip {
    pub title: Spanned<Text>,
    #[serde(default)]
    pub lede: Option<Spanned<Text>>,
    #[serde(default)]
    pub items: Vec<TipItem>,
    #[serde(default)]
    pub note: Option<Spanned<Text>>,
}

/// One item of a tooltip's list: `label` is shown in bold before `text`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TipItem {
    pub label: Spanned<Text>,
    pub text: Spanned<Text>,
}

/// Per-app health check overrides.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    /// Defaults to the app's `href`.
    #[serde(default)]
    pub url: Option<Spanned<String>>,
    /// Status codes that mean "up"; default 200–399, 401, 403 (RQ-08).
    #[serde(default)]
    pub expect: Option<Spanned<Vec<u16>>>,
    #[serde(default)]
    pub interval_s: Option<Spanned<u32>>,
    #[serde(default)]
    pub timeout_ms: Option<Spanned<u32>>,
    #[serde(default)]
    pub slow_ms: Option<Spanned<u32>>,
}

/// Where a link category sits on the page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Section {
    /// The front-door launcher on the first screen (AI).
    Door,
    /// The markets group (brokers).
    Markets,
    /// The compact bookmark area.
    #[default]
    Bookmarks,
}

/// A category of plain links, without health checks.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bookmarks {
    pub id: Spanned<String>,
    pub title: Spanned<Text>,
    #[serde(default)]
    pub section: Section,
    #[serde(default)]
    pub links: Vec<Link>,
}

/// One plain link.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub id: Spanned<String>,
    pub name: Spanned<Text>,
    pub href: Spanned<String>,
    #[serde(default)]
    pub icon: Option<Spanned<String>>,
    #[serde(default)]
    pub about: Option<Spanned<Text>>,
    /// A long card in the small link rows: the icon with the name beside
    /// it. Named tiles (`section` "door" or "markets") ignore it.
    #[serde(default)]
    pub wide: bool,
}

/// The Đu đỉnh item (B7).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DuDinh {
    pub name: Spanned<Text>,
    /// The channel's video page.
    pub href: Spanned<String>,
    #[serde(default)]
    pub icon: Option<Spanned<String>>,
    /// About text, with the owner's warning.
    #[serde(default)]
    pub about: Option<Spanned<Text>>,
}

/// A sandboxed third-party frame: `src`, and for the world prices card
/// the frames stacked under it (`below`). TradingView widget pages
/// ([`crate::tradingview`]) get the page's theme and language in their
/// address.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Embed {
    pub id: Spanned<String>,
    pub title: Spanned<Text>,
    /// Frame URL; its origin joins `frame-src`. Must not be `public_origin`.
    pub src: Spanned<String>,
    /// More frames under `src`, top to bottom (the TradingView ticker row
    /// under its chart); the same rules as `src`, at most [`EMBED_BELOW_MAX`].
    #[serde(default)]
    pub below: Vec<Spanned<String>>,
    /// "Open …" link shown beside the frame and when it fails.
    pub href: Spanned<String>,
    #[serde(default)]
    pub about: Option<Spanned<Text>>,
}

/// The most frames `below` may stack under `src`.
pub const EMBED_BELOW_MAX: usize = 2;

impl Embed {
    /// `src`, then the frames `below` it.
    pub fn frames(&self) -> impl Iterator<Item = &Spanned<String>> {
        std::iter::once(&self.src).chain(&self.below)
    }
}

/// `[scene]`: what the drawn sky shows and how often it comes alive.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    /// Landmarks of the day scene, left to right; unknown ids are errors.
    #[serde(default = "default_landmarks")]
    pub landmarks: Vec<Spanned<Landmark>>,
    /// Occasional short animations (a plane, a boat, a fish jump, …).
    #[serde(default = "yes")]
    pub life: bool,
    /// Seconds between two of them: the shortest and the longest gap (two
    /// numbers; read it through [`Scene::life_gap`]).
    #[serde(default = "default_life_gap_s")]
    pub life_gap_s: Spanned<Vec<u32>>,
    /// Light rain layer and the mascot's nón lá while the weather source
    /// reports rain (May to November, no dated occasion active).
    #[serde(default = "yes")]
    pub rain: bool,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            landmarks: default_landmarks(),
            life: true,
            life_gap_s: default_life_gap_s(),
            rain: true,
        }
    }
}

fn default_landmarks() -> Vec<Spanned<Landmark>> {
    Landmark::ALL
        .iter()
        .map(|l| Spanned::new(0..0, *l))
        .collect()
}

fn default_life_gap_s() -> Spanned<Vec<u32>> {
    Spanned::new(0..0, vec![60, 180])
}

impl Scene {
    /// The shortest and the longest gap between two animations, seconds (validated).
    pub fn life_gap(&self) -> (u32, u32) {
        match self.life_gap_s.get_ref().as_slice() {
            [low, high] => (*low, *high),
            _ => panic!("validated: life_gap_s has two numbers"),
        }
    }
}

/// A landmark the day scene can draw (R2-PLAN § 2.1, owner question Q1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum Landmark {
    #[serde(rename = "golden-gate")]
    GoldenGate,
    #[serde(rename = "big-ben")]
    BigBen,
    #[serde(rename = "eiffel")]
    Eiffel,
    #[serde(rename = "landmark-81")]
    Landmark81,
    #[serde(rename = "cau-rong")]
    CauRong,
    #[serde(rename = "tokyo-tower")]
    TokyoTower,
    #[serde(rename = "sydney-opera")]
    SydneyOpera,
}

impl Landmark {
    /// Every landmark, in the default order (left to right).
    pub const ALL: [Landmark; 7] = [
        Landmark::GoldenGate,
        Landmark::BigBen,
        Landmark::Eiffel,
        Landmark::Landmark81,
        Landmark::CauRong,
        Landmark::TokyoTower,
        Landmark::SydneyOpera,
    ];

    /// The id as written in the file.
    pub fn id(self) -> &'static str {
        match self {
            Landmark::GoldenGate => "golden-gate",
            Landmark::BigBen => "big-ben",
            Landmark::Eiffel => "eiffel",
            Landmark::Landmark81 => "landmark-81",
            Landmark::CauRong => "cau-rong",
            Landmark::TokyoTower => "tokyo-tower",
            Landmark::SydneyOpera => "sydney-opera",
        }
    }
}

/// `[mascot]`: the zodiac mascot of the Today card.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mascot {
    /// Print the mascot and its switch (A13). Off by default since 1.8.0:
    /// the owner keeps it for signed-in visitors (28/12/2026).
    #[serde(default)]
    pub show: bool,
    /// The first-visit hint and the occasion greeting.
    #[serde(default = "yes")]
    pub hints: bool,
}

impl Default for Mascot {
    fn default() -> Self {
        Self {
            show: false,
            hints: true,
        }
    }
}

/// `[account]`: sign-in through QHome ID and the pet of a signed-in visitor.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Account {
    /// Turn sign-in on; needs the `QID_*` variables, read once at start.
    #[serde(default)]
    pub enabled: bool,
    /// Show guests the sign-in button (off until sign-up is open to all).
    #[serde(default)]
    pub button: bool,
}

/// `[idle]`: when the page rests (motion off, polling paused, dimmed).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Idle {
    /// Minutes without input; `0` never rests.
    #[serde(default = "default_idle_after_min")]
    pub after_min: Spanned<u32>,
}

impl Default for Idle {
    fn default() -> Self {
        Self {
            after_min: default_idle_after_min(),
        }
    }
}

fn default_idle_after_min() -> Spanned<u32> {
    Spanned::new(0..0, 5)
}

/// `[pwa]`: the installable app.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pwa {
    /// `false`: the page stops registering and `/sw.js` answers a worker
    /// that deletes its caches and unregisters itself.
    #[serde(default = "yes")]
    pub enabled: bool,
}

impl Default for Pwa {
    fn default() -> Self {
        Self { enabled: true }
    }
}

/// Days off of one year, `start` to `end` inclusive (`end` absent: one day).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DayOff {
    /// `YYYY-MM-DD`.
    pub start: Spanned<String>,
    #[serde(default)]
    pub end: Option<Spanned<String>>,
    pub name: Spanned<Text>,
}

impl DayOff {
    /// Most days in one entry.
    pub const MAX_DAYS: i64 = 15;

    /// `(year, month, day)` of the first and the last day.
    pub fn dates(&self) -> Option<(YearDay, YearDay)> {
        let start = year_day(self.start.get_ref())?;
        let end = match &self.end {
            Some(e) => year_day(e.get_ref())?,
            None => start,
        };
        Some((start, end))
    }
}

/// A Gregorian year, month and day.
pub type YearDay = (i16, u8, u8);

/// `YYYY-MM-DD`, a real day of 2000–2100.
fn year_day(s: &str) -> Option<YearDay> {
    let b = s.as_bytes();
    let shape = b.len() == 10
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            _ => c.is_ascii_digit(),
        });
    if !shape {
        return None;
    }
    let (y, m, d): (i16, u8, u8) = (
        s[..4].parse().ok()?,
        s[5..7].parse().ok()?,
        s[8..].parse().ok()?,
    );
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let last = match m {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    ((2000..=2100).contains(&y) && (1..=last).contains(&d)).then_some((y, m, d))
}

/// A day the page marks: a countdown and, in its window, decorations.
///
/// Dates are `MM-DD` in the calendar named by the key: `solar = "12-25"` or
/// `lunar = "01-01"`. A lunar date matches the ordinary month, not a leap one.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Occasion {
    pub id: Spanned<String>,
    pub name: Spanned<Text>,
    #[serde(default)]
    pub solar: Option<Spanned<String>>,
    #[serde(default)]
    pub lunar: Option<Spanned<String>>,
    /// First and last day of the decorations, same calendar; default the day itself.
    #[serde(default)]
    pub from: Option<Spanned<String>>,
    #[serde(default)]
    pub to: Option<Spanned<String>>,
    /// Built-in one-shot effect played on load; none when absent.
    #[serde(default)]
    pub effect: Option<Effect>,
    /// The effect goes on lightly while the page is in use, on every day of
    /// the window, instead of playing once a day (owner, 22/12/2026: the
    /// Christmas snow). Only for an effect that falls ([`Effect::falls`]).
    #[serde(default)]
    pub effect_lasts: bool,
    /// Shown in the "coming days" countdown.
    #[serde(default = "yes")]
    pub countdown: bool,
    /// Built-in accessory the mascot wears in the window; none when absent.
    #[serde(default)]
    pub outfit: Option<Outfit>,
    /// Built-in corner or strip piece over the scene; none when absent.
    #[serde(default)]
    pub decoration: Option<Decoration>,
    /// The mascot's line in the window, at most 60 characters per language.
    #[serde(default)]
    pub greeting: Option<Spanned<Text>>,
}

fn yes() -> bool {
    true
}

/// Occasion effects drawn by the page (effects on only): one shot of ≤ 3 s,
/// or, for one that falls, all along with `effect_lasts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Effect {
    Mai,
    Spark,
    Star,
    Petal,
    Lantern,
    Snow,
    Carp,
    Balloon,
    Bat,
}

/// Built-in accessories of the mascot (R2-PLAN § 2.4; drawn in `web/art/`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outfit {
    Tet,
    TetDuongLich,
    GioTo,
    KhanDo,
    VuLan,
    TrungThu,
    Hoa,
    Sach,
    Noel,
    NonLa,
    OngTao,
    BongBay,
    Halloween,
}

impl Outfit {
    /// The id as written in the file.
    pub fn id(self) -> &'static str {
        match self {
            Outfit::Tet => "tet",
            Outfit::TetDuongLich => "tet-duong-lich",
            Outfit::GioTo => "gio-to",
            Outfit::KhanDo => "khan-do",
            Outfit::VuLan => "vu-lan",
            Outfit::TrungThu => "trung-thu",
            Outfit::Hoa => "hoa",
            Outfit::Sach => "sach",
            Outfit::Noel => "noel",
            Outfit::NonLa => "non-la",
            Outfit::OngTao => "ong-tao",
            Outfit::BongBay => "bong-bay",
            Outfit::Halloween => "halloween",
        }
    }
}

/// Built-in decorations over the scene (R2-PLAN § 2.4; drawn in `web/art/`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Decoration {
    Tet,
    TrungThu,
    Noel,
    /// Small red flags with the yellow star (30/4, 2/9).
    CoDo,
    /// Carps leaping to heaven (23 tháng Chạp).
    OngTao,
    /// Flowers (8/3).
    Hoa,
    /// Balloons, bunting and pinwheels (1/6).
    ThieuNhi,
    /// Pumpkins and bats (31/10).
    Halloween,
}

impl Decoration {
    /// The id as written in the file.
    pub fn id(self) -> &'static str {
        match self {
            Decoration::Tet => "tet",
            Decoration::TrungThu => "trung-thu",
            Decoration::Noel => "noel",
            Decoration::CoDo => "co-do",
            Decoration::OngTao => "ong-tao",
            Decoration::Hoa => "hoa",
            Decoration::ThieuNhi => "thieu-nhi",
            Decoration::Halloween => "halloween",
        }
    }
}

impl Effect {
    /// The id as written in the file (`data-fx` on the page).
    pub fn id(self) -> &'static str {
        match self {
            Effect::Mai => "mai",
            Effect::Spark => "spark",
            Effect::Star => "star",
            Effect::Petal => "petal",
            Effect::Lantern => "lantern",
            Effect::Snow => "snow",
            Effect::Carp => "carp",
            Effect::Balloon => "balloon",
            Effect::Bat => "bat",
        }
    }

    /// Whether its particles fall from the sky, so that it may go on
    /// (`effect_lasts`).
    pub fn falls(self) -> bool {
        matches!(self, Effect::Mai | Effect::Petal | Effect::Snow)
    }
}

/// A month and day, as checked by validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonthDay {
    pub month: u8,
    pub day: u8,
}

impl MonthDay {
    /// Parses `MM-DD` (one or two digits each); range checks are the caller's.
    pub fn parse(s: &str) -> Option<Self> {
        let (m, d) = s.split_once('-')?;
        let digits = |p: &str| (1..=2).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit());
        if !digits(m) || !digits(d) {
            return None;
        }
        Some(Self {
            month: m.parse().ok()?,
            day: d.parse().ok()?,
        })
    }
}

/// Which calendar an occasion's dates are in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Calendar {
    Solar,
    Lunar,
}

impl Occasion {
    /// The calendar and the day; `None` only on a file that failed validation.
    pub fn day(&self) -> Option<(Calendar, MonthDay)> {
        match (&self.solar, &self.lunar) {
            (Some(s), None) => Some((Calendar::Solar, MonthDay::parse(s.get_ref())?)),
            (None, Some(l)) => Some((Calendar::Lunar, MonthDay::parse(l.get_ref())?)),
            _ => None,
        }
    }

    /// First and last day of the window (both inclusive; may wrap over the year end).
    pub fn window(&self) -> Option<(MonthDay, MonthDay)> {
        let (_, day) = self.day()?;
        let from = match &self.from {
            Some(f) => MonthDay::parse(f.get_ref())?,
            None => day,
        };
        let to = match &self.to {
            Some(t) => MonthDay::parse(t.get_ref())?,
            None => day,
        };
        Some((from, to))
    }
}

impl Config {
    /// The listen address (validated).
    pub fn listen_addr(&self) -> std::net::SocketAddr {
        self.listen
            .get_ref()
            .parse()
            .expect("validated: listen is a socket address")
    }

    /// The UTC offset in minutes (validated).
    pub fn utc_offset_minutes(&self) -> i32 {
        crate::validate::parse_utc_offset(self.utc_offset.get_ref())
            .expect("validated: utc_offset is ±HH:MM")
    }

    /// Origins of every frame (`frame-src`), sorted, without duplicates.
    pub fn frame_origins(&self) -> Vec<String> {
        collect_origins(
            self.embeds
                .iter()
                .flat_map(Embed::frames)
                .map(|s| s.get_ref().as_str()),
        )
    }

    /// Origins of remote images: icons given as URLs and donate images (`img-src`).
    pub fn image_origins(&self) -> Vec<String> {
        let icons = self
            .apps
            .iter()
            .map(|a| a.icon.get_ref().as_str())
            .chain(
                self.bookmarks
                    .iter()
                    .flat_map(|b| &b.links)
                    .filter_map(|l| l.icon.as_ref().map(|i| i.get_ref().as_str())),
            )
            .chain(
                self.dudinh
                    .iter()
                    .filter_map(|d| d.icon.as_ref().map(|i| i.get_ref().as_str())),
            );
        let donate = self.site.donate.iter().map(|d| d.qr.get_ref().as_str());
        collect_origins(icons.chain(donate))
    }

    /// Origin of the search form (`form-action`): the first engine only, the
    /// one the page prints.
    pub fn form_origins(&self) -> Vec<String> {
        collect_origins(
            self.site
                .search
                .iter()
                .take(1)
                .map(|s| s.action.get_ref().as_str()),
        )
    }
}

fn collect_origins<'a>(urls: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut out: Vec<String> = urls.filter_map(crate::validate::canonical_origin).collect();
    out.sort();
    out.dedup();
    out
}
