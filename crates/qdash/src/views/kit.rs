//! The card kit (owner task R1-02): what every live card shares. Group
//! header (A15), card states of ARCHITECTURE-D0 § 4.2 (the placeholder of
//! final size, the "cũ · N" badge, the error with its source link and
//! "Thử lại", the empty state), the age line (A7), the about popover (A16)
//! and the sandboxed embed. Templates: `components/{group-head,card-state,
//! about,embed,offline}.html`; strings: `states.ftl`; script:
//! `web/js/core/live.js` (same state rule and age words as here).
//!
//! A live card is printed as
//!
//! ```text
//! <article class="card live" data-qd-src="{{ live.src }}" data-state="{{ live.state }}"
//!   {% if live.busy %} aria-busy="true"{% endif %}>
//!   <div class="live__head"><h3>…</h3>{% include "components/about.html" %}</div>
//!   <div class="live__value">… [data-qd-text="key"] …</div>
//!   {% include "components/card-state.html" %}
//! </article>
//! ```
//!
//! The value, the placeholder and the message share one grid cell, so every
//! state keeps the card's box (`--live-h` sets the cell's least height).

use std::collections::BTreeMap;

use qdash_config::{Config, Lang};
use qdash_data::hub::Envelope;
use qdash_data::source::State;
use qplat_web::fmt as qfmt;
use qplat_web::i18n::I18n;
use serde_json::json;

use super::{Inputs, Num, args, home, locale, placeholders, tag};

/// The flat `text` map of `/api/*?lang=` and of a card's `data-qd-text`
/// slots: key → ready-to-print string (R1-PLAN § 1 convention 2).
pub type Text = BTreeMap<&'static str, String>;

/// What a `text` function needs: the strings, the language, the config
/// (place, offset) and the wall clock (Unix seconds). Built by the API
/// handlers for `?lang=` and by the views from [`Inputs`].
pub struct Cx<'a> {
    pub i18n: &'a I18n,
    pub lang: Lang,
    pub config: &'a Config,
    pub now: i64,
}

impl<'a> Cx<'a> {
    pub fn of(inp: &Inputs<'a>, lang: Lang) -> Self {
        Self {
            i18n: inp.i18n,
            lang,
            config: inp.config,
            now: inp.now,
        }
    }
}

/// A group below the first screen: a `<section class="group">` with its
/// header. `id` is the section's anchor (`#markets`); the heading is
/// `<id>-h`. The header is a `<details>` disclosure (works without script);
/// `features/groups.js` remembers a collapse.
pub struct Group {
    pub id: &'static str,
    pub title: String,
}

impl Group {
    pub fn new(id: &'static str, title: String) -> Self {
        Self { id, title }
    }
}

/// A plain link (source credit, "Mở …").
pub struct Link {
    pub href: String,
    pub label: String,
}

/// The credit of source `id` (and `part`) in `lang`, from the config
/// (`[sources] <id>.credit`), as the "Nguồn: …" link of a card.
pub fn credit(cx: &Cx<'_>, id: &str, part: Option<&str>) -> Option<Link> {
    let (_, cfg) = cx.config.sources.iter().find(|(k, _)| *k == id)?;
    let c = cfg.credit(part)?;
    let name = c.name.get_ref().get(cx.lang);
    Some(Link {
        href: c.href.get_ref().clone(),
        label: cx.i18n.t_args(
            tag(cx.lang),
            "source-link",
            &args(&[("name", super::Text(name))]),
        ),
    })
}

/// The short name of a source: "Petrolimex" of "Petrolimex
/// (giaxanghomnay.com)"; the whole name is in [`credit`]'s link.
pub fn credit_name(cx: &Cx<'_>, id: &str, part: Option<&str>) -> String {
    cx.config
        .sources
        .iter()
        .find(|(k, _)| *k == id)
        .and_then(|(_, cfg)| cfg.credit(part))
        .map(|c| c.name.get_ref().get(cx.lang))
        .map(|n| n.split_once(" (").map_or(n, |(short, _)| short).to_owned())
        .unwrap_or_default()
}

/// The `data-state` word of a source state: the envelope's own key
/// (`pending`, `fresh`, `stale`, `expired`, `empty`).
pub fn state_key(state: State) -> &'static str {
    match state {
        State::Pending => "pending",
        State::Fresh => "fresh",
        State::Stale => "stale",
        State::Expired => "expired",
        State::Empty => "empty",
    }
}

/// The badge's duration: whole minutes under an hour, hours under two days,
/// then days (the same buckets as `durationText` in `core/live.js`).
pub fn duration(i18n: &I18n, lang: Lang, secs: i64) -> String {
    let (l, s) = (tag(lang), secs.max(0));
    let n = |unit: i64| args(&[("n", Num((s / unit) as f64))]);
    if s < 3_600 {
        i18n.t_args(l, "age-minutes", &n(60))
    } else if s < 172_800 {
        i18n.t_args(l, "age-hours", &n(3_600))
    } else {
        i18n.t_args(l, "age-days", &n(86_400))
    }
}

/// The age line under a card (A7): "Đang tải…" while pending, nothing while
/// stale (the badge says it) or without a value, else "Cập nhật … trước".
/// `core/live.js` writes the same words as the age grows.
pub fn foot(i18n: &I18n, lang: Lang, state: State, age_s: Option<i64>) -> String {
    let l = tag(lang);
    match (state, age_s) {
        (State::Pending, _) => i18n.t(l, "state-loading"),
        (State::Stale, _) | (_, None) => String::new(),
        (_, Some(age)) => i18n.t_args(
            l,
            "updated-ago",
            &args(&[(
                "ago",
                super::Text(&qfmt::relative(locale(lang), age.max(0))),
            )]),
        ),
    }
}

/// One live card's state: what `card-state.html` prints and what
/// `core/live.js` reads back (`data-age-s`, `data-stale-s`, `data-expire-s`
/// on the age line; `data-state` on the card).
pub struct Live {
    /// `data-qd-src`: the source (or `source.part`) the card shows.
    pub src: &'static str,
    /// `data-state` (see [`state_key`]).
    pub state: &'static str,
    /// `pending`: the card prints `aria-busy="true"`.
    pub busy: bool,
    /// The age at render and the limits, in seconds; "" when unknown.
    pub age_s: String,
    pub stale_s: String,
    pub expire_s: String,
    /// The age line at render (see [`foot`]).
    pub foot: String,
    /// "Cũ · 2 giờ", shown while stale.
    pub badge: String,
    /// The message of the `expired` and of the `empty` state.
    pub expired: String,
    pub empty: String,
    /// "Nguồn: …" beside the message.
    pub source: Option<Link>,
    pub retry: String,
    /// "Thử lại" without script: the form reloads the page.
    pub action: &'static str,
}

fn secs(v: Option<impl ToString>) -> String {
    v.map(|v| v.to_string()).unwrap_or_default()
}

impl Live {
    /// The card of `src` in the state of `env`, with the kit's default
    /// messages ([`Live::messages`] sets the card's own).
    pub fn new(cx: &Cx<'_>, src: &'static str, env: &Envelope, source: Option<Link>) -> Self {
        let l = tag(cx.lang);
        let i18n = cx.i18n;
        Self {
            src,
            state: state_key(env.state),
            busy: env.state == State::Pending,
            age_s: secs(env.age_s),
            stale_s: secs(env.stale_after_s),
            expire_s: secs(env.expire_after_s),
            foot: foot(i18n, cx.lang, env.state, env.age_s),
            badge: stale_badge(i18n, cx.lang, env.age_s.unwrap_or(0)),
            expired: i18n.t(l, "state-expired"),
            empty: i18n.t(l, "state-empty"),
            source,
            retry: i18n.t(l, "retry"),
            action: home(cx.lang),
        }
    }

    /// The card's own messages for `expired` and `empty`.
    pub fn messages(mut self, expired: String, empty: String) -> Self {
        self.expired = expired;
        self.empty = empty;
        self
    }
}

/// "Cũ · 2 giờ".
pub fn stale_badge(i18n: &I18n, lang: Lang, age_s: i64) -> String {
    i18n.t_args(
        tag(lang),
        "stale-badge",
        &args(&[("time", super::Text(&duration(i18n, lang, age_s)))]),
    )
}

/// The about popover of a card (A16): a 44 px button and a popover that
/// opens by tap, click and keyboard (no hover).
pub struct About {
    /// The popover is `about-<id>`.
    pub id: String,
    /// The button's accessible name ("Giới thiệu …").
    pub label: String,
    pub title: String,
    pub body: Vec<String>,
    pub source: Option<Link>,
    /// When the data was last read, and the words of its stale badge
    /// (`{time}` for the age): told here by a card that shows another age
    /// (Đu đỉnh shows its video's).
    pub read: Option<(Live, String)>,
}

impl About {
    pub fn new(cx: &Cx<'_>, id: impl Into<String>, title: String, body: Vec<String>) -> Self {
        Self {
            id: id.into(),
            label: cx.i18n.attr_args(
                tag(cx.lang),
                "about-button",
                "aria-label",
                &args(&[("name", super::Text(&title))]),
            ),
            title,
            body,
            source: None,
            read: None,
        }
    }

    pub fn source(mut self, source: Option<Link>) -> Self {
        self.source = source;
        self
    }

    pub fn read(mut self, live: Live, badge_fmt: String) -> Self {
        self.read = Some((live, badge_fmt));
        self
    }
}

/// A sandboxed frame (B3 Windy, B4 ticker): a placeholder of the frame's
/// size with the "Mở …" link; `features/embed.js` adds the frame near the
/// viewport and shows the failure state when it does not load in time.
pub struct Embed {
    pub id: String,
    /// The frames' addresses, top to bottom (config `src`, then `below`),
    /// in the light theme or for a frame without a theme.
    pub frames: Vec<String>,
    /// The same in the dark theme, when a frame takes the theme in its
    /// address (a TradingView widget page): `features/embed.js` picks the
    /// list of the page's theme and loads the frames again when it
    /// changes. Empty otherwise.
    pub frames_dark: Vec<String>,
    pub title: String,
    pub href: String,
    /// "Mở …".
    pub open: String,
    pub loading: String,
    pub failed: String,
    pub retry: String,
    /// "Bấm để dùng khung này", on the clear layer over the loaded frame.
    pub hint: String,
    /// `map` or `ticker`: the placeholder's height (`embed.css`).
    pub size: &'static str,
    /// The frame counts as failed after this long without a `load`.
    pub timeout_ms: u32,
}

/// The four sandbox tokens of ARCHITECTURE-D0 § 8 (no top navigation, no
/// forms, no modals, no downloads). `features/embed.js` sets the same.
/// Every frame is another origin (config check), so `allow-same-origin`
/// keeps the frame's own origin, never the page's.
pub const SANDBOX: &str =
    "allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox";

impl Embed {
    /// The frame of a config `[[embeds]]` entry. A TradingView widget page
    /// gets the page's language and theme in its address.
    pub fn of(cx: &Cx<'_>, e: &qdash_config::model::Embed, size: &'static str) -> Self {
        let themed = |dark: bool| -> Vec<String> {
            e.frames()
                .map(|s| {
                    qdash_config::tradingview::address(s.get_ref(), cx.lang, dark)
                        .unwrap_or_else(|| s.get_ref().clone())
                })
                .collect()
        };
        let frames = themed(false);
        let dark = themed(true);
        let mut embed = Self::new(
            cx.i18n,
            cx.lang,
            e.id.get_ref().clone(),
            e.title.get_ref().get(cx.lang).to_owned(),
            String::new(),
            e.href.get_ref().clone(),
            size,
        );
        if dark != frames {
            embed.frames_dark = dark;
        }
        embed.frames = frames;
        embed
    }

    pub fn new(
        i18n: &I18n,
        lang: Lang,
        id: String,
        title: String,
        src: String,
        href: String,
        size: &'static str,
    ) -> Self {
        let l = tag(lang);
        let named = args(&[("name", super::Text(&title))]);
        Self {
            open: i18n.t_args(l, "open-link", &named),
            loading: i18n.t_args(l, "embed-loading", &named),
            failed: i18n.t_args(l, "embed-failed", &named),
            retry: i18n.t(l, "retry"),
            hint: i18n.t(l, "embed-hint"),
            id,
            frames: vec![src],
            frames_dark: Vec::new(),
            title,
            href,
            size,
            timeout_ms: 8_000,
        }
    }

    /// `data-src`: the addresses, one space between (an address has none).
    pub fn src(&self) -> String {
        self.frames.join(" ")
    }

    /// `data-src-dark`, when the frames take the theme.
    pub fn src_dark(&self) -> Option<String> {
        (!self.frames_dark.is_empty()).then(|| self.frames_dark.join(" "))
    }

    pub fn sandbox(&self) -> &'static str {
        SANDBOX
    }
}

/// Script strings shared by every card (ages, "Thử lại", offline banner):
/// the island's `states` key. `{n}`, `{ago}` and `{time}` are filled by
/// `core/live.js`; the relative time is `Intl.RelativeTimeFormat`, as
/// `qplat_web::fmt::relative` on this side.
pub fn island(inp: &Inputs<'_>, lang: Lang) -> Option<serde_json::Value> {
    let l = tag(lang);
    let i18n = inp.i18n;
    let n = placeholders(&[("n", "{n}")]);
    Some(json!({
        "loading": i18n.t(l, "state-loading"),
        "updated": i18n.t_args(l, "updated-ago", &placeholders(&[("ago", "{ago}")])),
        "stale": i18n.t_args(l, "stale-badge", &placeholders(&[("time", "{time}")])),
        "dur": {
            "m": i18n.t_args(l, "age-minutes", &n),
            "h": i18n.t_args(l, "age-hours", &n),
            "d": i18n.t_args(l, "age-days", &n),
        },
    }))
}

/// The kit's test card (feature `test-hooks` with `QDASH_TEST_KIT=1` only):
/// one card per state of R1-PLAN § 5 and one embed, printed after the
/// footer by `offline.html`. `None` in every other build.
pub struct Demo {
    pub cards: Vec<DemoCard>,
    pub embed: Embed,
    pub label: String,
}

pub struct DemoCard {
    /// The R1-PLAN § 5 column it shows (`loading` … `offline`).
    pub case: &'static str,
    pub title: String,
    pub value: String,
    pub note: String,
    pub live: Live,
    pub about: About,
}

/// One row of the state table (`tests/browser/lib/states.mjs`): what the
/// server's rule (`qdash_data::source::state_at`) reads.
#[derive(Debug, Clone, Copy)]
pub struct Row {
    pub held: bool,
    pub attempted: bool,
    pub empty: bool,
    pub age: i64,
    pub stale: Option<u64>,
    pub expire: Option<u64>,
}

impl Row {
    /// The state by the server's rule, with the clock at `as_of + age`.
    pub fn state(&self) -> State {
        use std::time::Duration;
        const NOW: i64 = 1_800_000_000;
        let at = |s: i64| jiff::Timestamp::from_second(s).unwrap_or(jiff::Timestamp::UNIX_EPOCH);
        let now = at(NOW);
        let as_of = at(NOW - self.age);
        let mut policy = qdash_data::source::Policy::new(Duration::from_secs(600));
        policy.stale_after = self.stale.map(Duration::from_secs);
        policy.expire_after = self.expire.map(Duration::from_secs);
        let held = self.held.then_some(qdash_data::source::Held {
            as_of,
            expires_at: None,
            empty: self.empty,
        });
        qdash_data::source::state_at(&policy, held, self.attempted, now)
    }

    /// The envelope a source in this row answers.
    pub fn envelope(&self) -> Envelope {
        let mut env = Envelope::absent();
        env.state = self.state();
        env.age_s = self.held.then_some(self.age);
        env.stale_after_s = self.stale;
        env.expire_after_s = self.expire;
        env
    }
}

/// The demo's cases: stale after 1 h, expired after 6 h (the weather limits).
pub const DEMO: [(&str, Row); 6] = {
    const fn row(held: bool, attempted: bool, age: i64) -> Row {
        Row {
            held,
            attempted,
            empty: false,
            age,
            stale: Some(3_600),
            expire: Some(21_600),
        }
    }
    [
        ("loading", row(false, false, 0)),
        ("fresh", row(true, true, 300)),
        ("stale", row(true, true, 7_200)),
        ("error", row(true, true, 30_000)),
        ("empty", row(false, true, 0)),
        // fresh at render; the browser goes offline and the age grows
        ("offline", row(true, true, 3_000)),
    ]
};

/// The demo, or `None` (see [`Demo`]).
pub fn demo(i18n: &I18n, lang: &str) -> Option<Demo> {
    if !demo_on() {
        return None;
    }
    let lang = if lang == "en" { Lang::En } else { Lang::Vi };
    let l = tag(lang);
    let cards = DEMO
        .iter()
        .map(|(case, row)| {
            let env = row.envelope();
            let source = Some(Link {
                href: "https://qhome.cloud/".to_owned(),
                label: i18n.t_args(l, "source-link", &args(&[("name", super::Text("QHome"))])),
            });
            let title = i18n.t_args(l, "kit-demo-title", &args(&[("label", super::Text(case))]));
            let cx_about = About {
                id: format!("kit-{case}"),
                label: i18n.attr_args(
                    l,
                    "about-button",
                    "aria-label",
                    &args(&[("name", super::Text(&title))]),
                ),
                title: title.clone(),
                body: vec![i18n.t(l, "kit-demo-about")],
                source: None,
                read: None,
            };
            let live = Live {
                src: "demo",
                state: state_key(env.state),
                busy: env.state == State::Pending,
                age_s: secs(env.age_s),
                stale_s: secs(env.stale_after_s),
                expire_s: secs(env.expire_after_s),
                foot: foot(i18n, lang, env.state, env.age_s),
                badge: stale_badge(i18n, lang, env.age_s.unwrap_or(0)),
                expired: i18n.t(l, "state-expired"),
                empty: i18n.t(l, "state-empty"),
                source,
                retry: i18n.t(l, "retry"),
                action: home(lang),
            };
            let shown = matches!(env.state, State::Fresh | State::Stale);
            DemoCard {
                case,
                value: if shown {
                    qfmt::money_vnd(locale(lang), 26_290.0)
                } else {
                    String::new()
                },
                note: if shown {
                    i18n.t(l, "kit-demo-note")
                } else {
                    String::new()
                },
                title,
                live,
                about: cx_about,
            }
        })
        .collect();
    let embed = Embed {
        timeout_ms: 3_000,
        ..Embed::new(
            i18n,
            lang,
            "kit-embed".to_owned(),
            i18n.t(l, "kit-demo-embed"),
            DEMO_FRAME.to_owned(),
            "https://www.tradingview.com/".to_owned(),
            "ticker",
        )
    };
    Some(Demo {
        cards,
        embed,
        label: i18n.t(l, "kit-demo-label"),
    })
}

/// The demo frame's address (tests route it).
pub const DEMO_FRAME: &str = "https://www.tradingview-widget.com/embed-widget/ticker-tape/";

#[cfg(feature = "test-hooks")]
fn demo_on() -> bool {
    std::env::var_os("QDASH_TEST_KIT").is_some_and(|v| v == "1")
}

#[cfg(not(feature = "test-hooks"))]
fn demo_on() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table both sides run: `tests/browser/lib/states.mjs` between
    /// its `table:begin` and `table:end` marks (strict JSON).
    fn table() -> Vec<serde_json::Value> {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/browser/lib/states.mjs"
        );
        let text = std::fs::read_to_string(path).expect("states.mjs");
        let start = text.find("/* table:begin */").expect("table:begin") + 17;
        let end = text.find("/* table:end */").expect("table:end");
        serde_json::from_str(&text[start..end]).expect("the table is JSON")
    }

    #[test]
    fn server_rule_matches_the_shared_table() {
        let rows = table();
        assert!(rows.len() >= 12, "{} rows", rows.len());
        for r in rows {
            let num = |k: &str| r[k].as_u64();
            let row = Row {
                held: r["held"].as_bool().unwrap_or(false),
                attempted: r["attempted"].as_bool().unwrap_or(false),
                empty: r["empty"].as_bool().unwrap_or(false),
                age: r["age"].as_i64().unwrap_or(0),
                stale: num("stale"),
                expire: num("expire"),
            };
            assert_eq!(
                state_key(row.state()),
                r["expect"].as_str().unwrap_or(""),
                "{r}"
            );
        }
    }

    #[test]
    fn demo_rows_give_their_case() {
        let want = ["pending", "fresh", "stale", "expired", "empty", "fresh"];
        for ((case, row), want) in DEMO.iter().zip(want) {
            assert_eq!(state_key(row.state()), want, "{case}");
        }
    }

    #[test]
    fn duration_buckets() {
        let i18n = crate::state::i18n().expect("locales");
        let d = |s| duration(&i18n, Lang::Vi, s);
        assert_eq!(d(59), "0 phút");
        assert_eq!(d(3_599), "59 phút");
        assert_eq!(d(3_600), "1 giờ");
        assert_eq!(d(172_799), "47 giờ");
        assert_eq!(d(172_800), "2 ngày");
        assert_eq!(duration(&i18n, Lang::En, 7_200), "2 h");
        assert_eq!(stale_badge(&i18n, Lang::Vi, 7_200), "Cũ · 2 giờ");
        assert_eq!(stale_badge(&i18n, Lang::En, 300), "Stale · 5 min");
    }

    #[test]
    fn foot_follows_the_state() {
        let i18n = crate::state::i18n().expect("locales");
        assert_eq!(foot(&i18n, Lang::Vi, State::Pending, None), "Đang tải…");
        assert_eq!(
            foot(&i18n, Lang::Vi, State::Fresh, Some(300)),
            "Cập nhật 5 phút trước"
        );
        assert_eq!(
            foot(&i18n, Lang::En, State::Fresh, Some(60)),
            "Updated 1 minute ago"
        );
        assert_eq!(foot(&i18n, Lang::Vi, State::Stale, Some(7_200)), "");
        assert_eq!(foot(&i18n, Lang::Vi, State::Empty, None), "");
    }
}
