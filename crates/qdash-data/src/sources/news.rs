//! `news`: `https://feeds.qhome.cloud/qhome-news-index.js` (contract D1,
//! D2), feed only. Task R1-08 builds the adapter (R1-PAYLOADS § 7).
//!
//! Two lists from one file, both aged from `updatedAt` (stale 90 min,
//! expired 24 h). Items with a non-`http(s)` link, an empty title or an
//! unknown category are dropped (an unknown category is logged once);
//! fewer than [`MIN_PER_LIST`] valid items in a list is a failed update;
//! more than [`PER_LIST`] are cut. Titles stay text: templates escape them.

use std::sync::Mutex;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{LogOnce, Setup};
use crate::http::{ErrorKind, FetchError};
use crate::source::{Feed, Fetched, Source, check_as_of, parse_time};

/// The config id.
pub const ID: &str = "news";
/// `true`: the adapter is built (R1-08).
pub const BUILT: bool = true;
/// The feed file's global name.
pub const GLOBAL: &str = "__QHOME_NEWS_INDEX__";
/// Items kept per list.
pub const PER_LIST: usize = 15;
/// Fewer valid items than this in a list rejects the update.
pub const MIN_PER_LIST: usize = 3;
/// Longest title kept, in characters (longer ones end in `…`).
pub const MAX_TITLE: usize = 300;
/// Longest publisher name kept, in characters.
pub const MAX_SOURCE: usize = 40;
/// Longest link kept, in bytes (longer ones are dropped).
pub const MAX_URL: usize = 2048;
/// The feed's category names.
const DOMESTIC: &str = "Trong nước";
const WORLD: &str = "Thế giới";

/// Both lists; stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct News {
    /// `Trong nước`.
    pub domestic: Vec<Item>,
    /// `Thế giới`.
    pub world: Vec<Item>,
}

/// The `domestic` and `world` envelope values of `/api/news`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct List<'a> {
    pub items: &'a [Item],
}

/// One headline. Vietnamese in both languages (`lang="vi"` on `/en/`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub title: String,
    /// Absolute `http` or `https` URL with a host.
    pub url: String,
    /// Publisher shown before the headline (`VnExpress`, `CafeF`).
    pub source: String,
    /// `None` when the feed had `""`.
    pub published_at: Option<Timestamp>,
}

/// The adapter for `setup`: the feed file, read every refresh.
pub fn adapter(setup: &Setup<'_>) -> impl Source<Value = News> + use<> {
    Feed::new(ID, setup.url.clone(), GLOBAL, setup.policy.clone(), decode).with_empty(is_empty)
}

/// Both lists empty (only ever held from an old copy).
pub fn is_empty(v: &News) -> bool {
    v.domestic.is_empty() && v.world.is_empty()
}

/// Checks the JSON of the feed file at `now`. `updatedAt` (not ahead of
/// `now` by more than 5 min) becomes `as_of`. Each item is checked alone;
/// a bad one is dropped (an unknown category is logged once per name). A
/// list with fewer than [`MIN_PER_LIST`] valid items rejects the whole
/// update, so the held value stays; a list is cut to [`PER_LIST`].
pub fn decode(json: Value, now: Timestamp) -> Result<Fetched<News>, FetchError> {
    let root = json
        .as_object()
        .ok_or_else(|| bad("the file is not an object"))?;
    let updated = parse_time("updatedAt", str_of(root, "updatedAt")?)?;
    check_as_of(updated, now)?;
    let items = root
        .get("items")
        .and_then(Value::as_array)
        .ok_or_else(|| bad("`items` is not an array"))?;
    let (mut domestic, mut world) = (Vec::new(), Vec::new());
    for v in items {
        let Some(o) = v.as_object() else { continue };
        let list = match o.get("category").and_then(Value::as_str) {
            Some(DOMESTIC) => &mut domestic,
            Some(WORLD) => &mut world,
            other => {
                unknown_category(other.unwrap_or("(not text)"));
                continue;
            }
        };
        if let Some(item) = item(o) {
            list.push(item);
        }
    }
    for (name, list) in [(DOMESTIC, &mut domestic), (WORLD, &mut world)] {
        if list.len() < MIN_PER_LIST {
            return Err(bad(format!(
                "`{name}` has {} valid items, fewer than {MIN_PER_LIST}",
                list.len()
            )));
        }
        list.truncate(PER_LIST);
    }
    Ok(Fetched::new(News { domestic, world }, updated))
}

fn bad(detail: impl Into<String>) -> FetchError {
    FetchError::new(ErrorKind::Invalid, detail)
}

fn str_of<'a>(o: &'a Map<String, Value>, key: &str) -> Result<&'a str, FetchError> {
    o.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| bad(format!("`{key}` is missing or not a string")))
}

/// One item, or `None` when any part fails its check.
fn item(o: &Map<String, Value>) -> Option<Item> {
    let title = clean(o.get("title")?.as_str()?, MAX_TITLE);
    let source = clean(o.get("source")?.as_str()?, MAX_SOURCE);
    let url = o.get("url")?.as_str()?;
    if title.is_empty() || source.is_empty() || !web_url(url) {
        return None;
    }
    let published_at = match o.get("publishedAt")?.as_str()? {
        "" => None,
        s => Some(s.parse::<Timestamp>().ok()?),
    };
    Some(Item {
        title,
        url: url.to_owned(),
        source,
        published_at,
    })
}

/// Text for a template: control and invisible formatting characters out (tabs and
/// line breaks become a space), runs of spaces folded, trimmed, at most `max` characters. The
/// characters `<`, `>`, `&` and quotes stay as they came.
fn clean(s: &str, max: usize) -> String {
    let mut out = String::with_capacity(s.len().min(max.saturating_mul(4)));
    let mut gap = false;
    for c in s.chars() {
        let c = if c.is_control() && c.is_whitespace() {
            ' '
        } else {
            c
        };
        if c.is_control() || hidden(c) {
            continue;
        }
        if c.is_whitespace() {
            gap = !out.is_empty();
            continue;
        }
        if gap {
            out.push(' ');
            gap = false;
        }
        out.push(c);
    }
    if out.chars().count() > max {
        let cut: String = out.chars().take(max.saturating_sub(1)).collect();
        return format!("{}…", cut.trim_end());
    }
    out
}

/// Invisible formatting characters that can reorder or hide text: bidi
/// marks, embeddings, overrides and isolates, zero-width spaces, the BOM.
fn hidden(c: char) -> bool {
    matches!(c,
        '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'
        | '\u{2066}'..='\u{2069}' | '\u{feff}')
}

/// An absolute `http` or `https` link that a browser opens on the host it
/// shows (R1-21 m2): within [`MAX_URL`]; no space, control character or
/// backslash (a browser reads `\` as `/` in an http URL, so
/// `https://evil.example\@vnexpress.net/` opens `evil.example`); parsed by
/// `http::Uri` as [`super::dudinh`]'s links are; no user info
/// (`https://vnexpress.net@evil.example/` opens `evil.example`); a host of
/// letters, digits, `.` and `-` (any case), or a bracketed IPv6 address.
/// `http://` stays accepted (RQ-03: publishers' own links).
pub fn web_url(u: &str) -> bool {
    if u.len() > MAX_URL
        || u.chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
    {
        return false;
    }
    let Ok(uri) = u.parse::<http::Uri>() else {
        return false;
    };
    let web = uri
        .scheme_str()
        .is_some_and(|s| s.eq_ignore_ascii_case("http") || s.eq_ignore_ascii_case("https"));
    let Some(auth) = uri.authority() else {
        return false;
    };
    if !web || auth.as_str().contains('@') {
        return false;
    }
    let host = auth.host();
    match host.strip_prefix('[').and_then(|h| h.strip_suffix(']')) {
        Some(ip6) => {
            ip6.contains(':')
                && ip6
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() || b == b':' || b == b'.')
        }
        None => {
            host.bytes().any(|b| b.is_ascii_alphanumeric())
                && host
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
        }
    }
}

/// Logs an unknown category the first time it is seen (bounded memory:
/// [`LogOnce`]).
fn unknown_category(name: &str) {
    static SEEN: Mutex<LogOnce> = Mutex::new(LogOnce::new());
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(name) = seen.first(&clean(name, LogOnce::CHARS)) {
        log::warn!("news: item dropped, unknown category {name:?}");
    }
}
