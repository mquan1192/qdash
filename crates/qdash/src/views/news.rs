//! The news group (D1, D2; owner task R1-13): two lists of headlines
//! (domestic, world) from the `news` source. Template:
//! `components/news.html`; strings: `news.ftl`; API: `routes/api/news.rs`;
//! script: `features/news.js`.
//!
//! Each list is its own live card (`data-qd-src="news.domestic"`,
//! `news.world`) aged from the feed's `updatedAt` (stale after 90 min,
//! expired after 24 h). The card always prints [`data::PER_LIST`] row slots
//! with fixed `text` keys (`t0` title, `u0` link, `s0` publisher, `h0`
//! time, …); a slot without a headline is `hidden`. The first [`SHOWN`]
//! rows show; "Xem thêm" opens the rest (all are in the HTML, so a page
//! without script shows every headline). Headlines stay Vietnamese on the
//! English page (`lang="vi"`); titles are text, escaped by the template;
//! links are `http(s)` only (the adapter checks, `news.js` checks again).

use jiff::Timestamp;
use qdash_config::Lang;
use qdash_data::hub::{Envelope, Limits, Part, Snapshot};
use qdash_data::sources::news::{self as data, Item, List as Payload, News as Lists};
use qplat_web::fmt as qfmt;
use serde_json::json;

use super::kit::{About, Cx, Group, Link, Live, Text};
use super::{Inputs, Text as Arg, args, tag};

/// How often the page re-reads `/api/news` (the feed job runs every
/// 30 min; the source is read every 10 min).
pub const EVERY_S: u32 = 300;
/// Rows shown before "Xem thêm" (the loading placeholder has as many
/// bars; `news.css` uses the same number).
pub const SHOWN: usize = 5;
/// Headlines on the overview's "Tin mới" card (`components/news-top.html`).
pub const TOP: usize = 3;

/// The `text` keys of one row slot.
pub struct Slot {
    pub title: &'static str,
    pub url: &'static str,
    pub source: &'static str,
    pub time: &'static str,
}

const fn slot(
    title: &'static str,
    url: &'static str,
    source: &'static str,
    time: &'static str,
) -> Slot {
    Slot {
        title,
        url,
        source,
        time,
    }
}

/// One slot per headline a list can hold.
pub const SLOTS: [Slot; data::PER_LIST] = [
    slot("t0", "u0", "s0", "h0"),
    slot("t1", "u1", "s1", "h1"),
    slot("t2", "u2", "s2", "h2"),
    slot("t3", "u3", "s3", "h3"),
    slot("t4", "u4", "s4", "h4"),
    slot("t5", "u5", "s5", "h5"),
    slot("t6", "u6", "s6", "h6"),
    slot("t7", "u7", "s7", "h7"),
    slot("t8", "u8", "s8", "h8"),
    slot("t9", "u9", "s9", "h9"),
    slot("t10", "u10", "s10", "h10"),
    slot("t11", "u11", "s11", "h11"),
    slot("t12", "u12", "s12", "h12"),
    slot("t13", "u13", "s13", "h13"),
    slot("t14", "u14", "s14", "h14"),
];

/// The `text` key of "Cập nhật lúc HH:MM".
pub const AT: &str = "at";

/// The two lists: config part and `data-qd-src`.
pub const LISTS: [(&str, &str); 2] = [("domestic", "news.domestic"), ("world", "news.world")];

/// The "Tin tức" group.
pub struct News {
    pub group: Group,
    /// Domestic then world; empty without a `news` source.
    pub lists: Vec<NewsList>,
}

/// One list card.
pub struct NewsList {
    /// `domestic` or `world`.
    pub key: &'static str,
    pub title: String,
    pub live: Live,
    pub about: About,
    pub rows: Vec<Row>,
    /// The `text` keys at render ("" for a key without a value).
    pub text: Text,
    /// "Xem thêm".
    pub more: String,
    /// More than [`SHOWN`] headlines: the button shows.
    pub folds: bool,
}

impl NewsList {
    /// The text of `key` at render ("" when absent).
    pub fn val(&self, key: &str) -> &str {
        self.text.get(key).map_or("", String::as_str)
    }

    /// The first [`TOP`] rows: the overview's card. It is a second live
    /// card of the same part, so both keep the same headlines and state.
    pub fn top(&self) -> &[Row] {
        &self.rows[..TOP]
    }
}

/// One row slot.
pub struct Row {
    pub slot: &'static Slot,
    /// A headline is in this slot.
    pub shown: bool,
    /// The link ("" without a headline).
    pub href: String,
}

pub fn build(inp: &Inputs<'_>, lang: Lang) -> News {
    let l = tag(lang);
    let cx = Cx::of(inp, lang);
    let lists = match &inp.sources.news {
        Some(slot) => {
            let now = at(inp.now);
            let snap = slot.snapshot_at(now);
            LISTS
                .iter()
                .map(|&(key, src)| list(&cx, &snap, now, key, src))
                .collect()
        }
        None => Vec::new(),
    };
    News {
        group: Group::new("news", inp.i18n.t(l, "nav-news")),
        lists,
    }
}

/// Script strings of the news group: the endpoint, how often to read it,
/// and the words of the fold button (`features/news.js`).
pub fn island(inp: &Inputs<'_>, lang: Lang) -> Option<serde_json::Value> {
    let l = tag(lang);
    inp.config.sources.news.is_some().then(|| {
        json!({
            "url": format!("/api/news?lang={l}"),
            "every_s": EVERY_S,
            "more": inp.i18n.t(l, "news-more"),
            "less": inp.i18n.t(l, "news-less"),
        })
    })
}

/// The list `part` of the value.
pub fn pick<'a>(news: &'a Lists, part: &str) -> &'a [Item] {
    if part == "world" {
        &news.world
    } else {
        &news.domestic
    }
}

/// The envelope of list `part` at `now`, aged with the source (the feed's
/// `updatedAt`); value `{ "items": [...] }`. The page and `/api/news` use
/// this one rule.
pub fn envelope(snap: &Snapshot<Lists>, now: Timestamp, part: &str) -> Envelope {
    snap.part(now, Limits::of(&snap.policy), |n| {
        let items = pick(n, part);
        Some(Part::of(&Payload { items }, None).empty(items.is_empty()))
    })
}

/// The `text` map of one list (`domestic` or `world`) in `/api/news?lang=`:
/// every slot's title, link, publisher and time; "" for an empty slot, so
/// an answer with fewer headlines clears the rest. An item whose link is
/// not `http(s)` is skipped (the adapter already drops it; this is the
/// second check).
pub fn list_text(cx: &Cx<'_>, items: &[Item]) -> Text {
    let items = usable(items);
    let mut text = Text::new();
    for (i, s) in SLOTS.iter().enumerate() {
        let item = items.get(i).copied();
        let get = |f: fn(&Item) -> String| item.map(f).unwrap_or_default();
        text.insert(s.title, get(|it| it.title.clone()));
        text.insert(s.url, get(|it| it.url.clone()));
        text.insert(s.source, get(|it| it.source.clone()));
        text.insert(
            s.time,
            item.and_then(|it| it.published_at)
                .map(|t| clock(cx, t, false))
                .unwrap_or_default(),
        );
    }
    text
}

/// The items with an absolute `http(s)` link and a title, in feed order.
pub fn usable(items: &[Item]) -> Vec<&Item> {
    items
        .iter()
        .filter(|it| web_url(&it.url) && !it.title.trim().is_empty())
        .collect()
}

/// The adapter's link rule ([`data::web_url`]), checked again here: a disk
/// copy written by an older version did not pass the current one.
pub fn web_url(url: &str) -> bool {
    data::web_url(url)
}

/// [`list_text`] with "Cập nhật lúc HH:MM" of the feed's time (`as_of`).
pub fn text(cx: &Cx<'_>, items: &[Item], as_of: Option<Timestamp>) -> Text {
    let mut text = list_text(cx, items);
    if let Some(t) = as_of {
        text.insert(AT, updated(cx, t));
    }
    text
}

/// "Cập nhật lúc 10:01"; with the date when it is not today
/// ("Cập nhật lúc 22:10, 16/12").
pub fn updated(cx: &Cx<'_>, t: Timestamp) -> String {
    let mut time = qfmt::time(local(cx, t.as_second()));
    if !same_day(cx, t) {
        time = format!("{time}, {}", clock(cx, t, true));
    }
    cx.i18n
        .t_args(tag(cx.lang), "news-updated", &args(&[("time", Arg(&time))]))
}

fn at(now: i64) -> Timestamp {
    Timestamp::from_second(now).unwrap_or(Timestamp::UNIX_EPOCH)
}

fn local(cx: &Cx<'_>, t: i64) -> qfmt::DateTime {
    qfmt::DateTime::from_unix(t, cx.config.utc_offset_minutes() * 60)
}

fn same_day(cx: &Cx<'_>, t: Timestamp) -> bool {
    local(cx, t.as_second()).date == local(cx, cx.now).date
}

/// `HH:MM` in the configured zone; a headline from another day shows its
/// date instead (`date`: always the date).
fn clock(cx: &Cx<'_>, t: Timestamp, date: bool) -> String {
    let dt = local(cx, t.as_second());
    if date || !same_day(cx, t) {
        qfmt::day_month(super::locale(cx.lang), dt.date)
    } else {
        qfmt::time(dt)
    }
}

/// "Mở VnExpress": the list's credit (config `[sources.news] credit`).
fn open_link(cx: &Cx<'_>, part: &str) -> Option<Link> {
    let (_, cfg) = cx.config.sources.iter().find(|(k, _)| *k == data::ID)?;
    let c = cfg.credit(Some(part))?;
    let name = c.name.get_ref().get(cx.lang);
    Some(Link {
        href: c.href.get_ref().clone(),
        label: cx
            .i18n
            .t_args(tag(cx.lang), "open-link", &args(&[("name", Arg(name))])),
    })
}

fn list(
    cx: &Cx<'_>,
    snap: &Snapshot<Lists>,
    now: Timestamp,
    key: &'static str,
    src: &'static str,
) -> NewsList {
    let i18n = cx.i18n;
    let l = tag(cx.lang);
    let env = envelope(snap, now, key);
    let held = snap.value.as_deref();
    let items = held.map(|v| pick(&v.value, key)).unwrap_or_default();
    let text = if env.value.is_some() {
        text(cx, items, held.map(|v| v.as_of))
    } else {
        Text::new()
    };
    let shown = if env.value.is_some() {
        usable(items).len().min(SLOTS.len())
    } else {
        0
    };
    let rows = SLOTS
        .iter()
        .enumerate()
        .map(|(i, slot)| Row {
            slot,
            shown: i < shown,
            href: text.get(slot.url).cloned().unwrap_or_default(),
        })
        .collect();
    let empty = i18n.t(l, "news-empty");
    let (title, what) = match key {
        "world" => (i18n.t(l, "news-world"), i18n.t(l, "news-about-world")),
        _ => (i18n.t(l, "news-domestic"), i18n.t(l, "news-about-domestic")),
    };
    let open = open_link(cx, key);
    let about = About::new(
        cx,
        format!("news-{key}"),
        title.clone(),
        vec![
            what,
            i18n.t(l, "news-about-open"),
            i18n.t(l, "news-about-limits"),
        ],
    );
    NewsList {
        key,
        live: Live::new(cx, src, &env, open).messages(empty.clone(), empty),
        about,
        rows,
        text,
        more: i18n.t(l, "news-more"),
        folds: shown > SHOWN,
        title,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_are_unique_keys() {
        let mut seen = std::collections::BTreeSet::new();
        for s in &SLOTS {
            for k in [s.title, s.url, s.source, s.time] {
                assert!(seen.insert(k), "{k} twice");
            }
        }
        assert!(!seen.contains(AT));
        assert_eq!(SLOTS.len(), data::PER_LIST);
        assert!(TOP <= SLOTS.len());
    }

    #[test]
    fn only_web_links() {
        for ok in ["https://vnexpress.net/a", "HTTP://x.example/", "http://a"] {
            assert!(web_url(ok), "{ok}");
        }
        for bad in [
            "javascript:alert(1)",
            "ftp://x.example/",
            "https://",
            "https:///x",
            "//x.example/",
            "https://a b",
            "data:text/html,x",
            "https://vnexpress.net@evil.example/a",
            "https://evil.example\\@vnexpress.net/a",
            "",
        ] {
            assert!(!web_url(bad), "{bad}");
        }
    }
}
