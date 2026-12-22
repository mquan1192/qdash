//! `dudinh`: the latest video of the Đu đỉnh channel (contract B7), from the
//! public YouTube Atom feed
//! `https://www.youtube.com/feeds/videos.xml?channel_id=…` (R1-PAYLOADS § 6),
//! read with [`crate::xml`].
//!
//! `as_of` is the last good read (the payload's only time is the video's).
//! Stale after 90 min without a good read; never expires; an empty, broken
//! or 404 answer keeps the last video. The age class is computed at read
//! time ([`age_class`]), never stored. The warnings of the Đu đỉnh item come
//! from the config (`[dudinh] about`), not from this source.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::Setup;
use crate::http::{ErrorKind, FetchError};
use crate::source::{FetchCx, Fetched, Policy, Source, Update, check_as_of, parse_time};
use crate::xml;

/// The config id.
pub const ID: &str = "dudinh";
/// `true`: the adapter is built (R1-07).
pub const BUILT: bool = true;
/// Upper bounds of the age classes, hours (RQ-03; the feed's own values are
/// ignored).
pub const AGE_HOURS: [u32; 4] = [12, 24, 48, 72];
/// The longest title kept, in characters.
pub const TITLE_MAX: usize = 300;
/// No video is older than YouTube: 2005-01-01T00:00:00Z.
pub const EARLIEST_S: i64 = 1_104_537_600;
/// Atom and YouTube namespaces of the feed.
pub const ATOM_NS: &str = "http://www.w3.org/2005/Atom";
pub const YT_NS: &str = "http://www.youtube.com/xml/schemas/2015";

/// The latest video; stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuDinh {
    /// `[A-Za-z0-9_-]{11}`; `None` when the feed links the channel page
    /// (valid, no pulse).
    pub video_id: Option<String>,
    pub title: String,
    /// `https://www.youtube.com/…` only.
    pub url: String,
    pub published_at: Timestamp,
}

/// The `dudinh` envelope value of `/api/markets`: the video and its age
/// class at read time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Latest<'a> {
    #[serde(flatten)]
    pub video: &'a DuDinh,
    pub age_class: AgeClass,
}

/// How old the video is: ≤ 12 h, ≤ 24 h, ≤ 48 h, ≤ 72 h, older.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AgeClass {
    H12,
    H24,
    H48,
    H72,
    Older,
}

/// The age class of a video published at `published_at`, at `now`.
pub fn age_class(published_at: Timestamp, now: Timestamp) -> AgeClass {
    let hours = crate::clock::seconds_between(published_at, now).max(0) / 3600;
    match AGE_HOURS.iter().position(|&h| hours < i64::from(h)) {
        Some(0) => AgeClass::H12,
        Some(1) => AgeClass::H24,
        Some(2) => AgeClass::H48,
        Some(_) => AgeClass::H72,
        None => AgeClass::Older,
    }
}

/// The channel id of a feed URL (`…?channel_id=<id>`), which the
/// feed's `yt:channelId` must equal.
pub fn channel_id(url: &str) -> Option<&str> {
    let query = url.split_once('?')?.1;
    let query = query.split('#').next().unwrap_or(query);
    query
        .split('&')
        .find_map(|kv| kv.strip_prefix("channel_id="))
        .filter(|id| !id.is_empty())
}

/// The adapter for `setup`.
pub fn adapter(setup: &Setup<'_>) -> impl Source<Value = DuDinh> + use<> {
    Adapter {
        policy: setup.policy.clone(),
        url: setup.url("feed", setup.cfg_url()),
    }
}

/// One line for `qdash check-sources`.
pub fn describe(v: &DuDinh) -> String {
    format!("latest video of {}", v.published_at)
}

/// The last video is always shown once held.
pub fn is_empty(_: &DuDinh) -> bool {
    false
}

/// The YouTube Atom feed, read as is.
struct Adapter {
    policy: Policy,
    url: String,
}

impl Source for Adapter {
    type Value = DuDinh;

    fn id(&self) -> &'static str {
        ID
    }

    fn policy(&self) -> Policy {
        self.policy.clone()
    }

    async fn fetch(&self, cx: &FetchCx<DuDinh>) -> Result<Update<DuDinh>, FetchError> {
        let channel =
            channel_id(&self.url).ok_or_else(|| invalid("the URL names no `channel_id`"))?;
        let resp = cx.http.get(&self.url).await?.ok()?;
        decode_atom(&resp.body, channel, cx.now()).map(Update::New)
    }

    fn is_empty(&self, value: &DuDinh) -> bool {
        is_empty(value)
    }

    fn same(&self, old: &DuDinh, new: &DuDinh) -> bool {
        old == new
    }
}

/// Checks a YouTube Atom document read at `now`: the feed's `yt:channelId`
/// is `channel`, and the entry with the latest `published` (every entry
/// needs one) is the video. Its `yt:videoId`, when present, must be the id
/// of its `alternate` link. No entry is a failed read (the last video
/// stays). `as_of` is `now`.
pub fn decode_atom(
    body: &[u8],
    channel: &str,
    now: Timestamp,
) -> Result<Fetched<DuDinh>, FetchError> {
    let root = xml::parse(body)?;
    if !root.is(ATOM_NS, "feed") {
        return Err(invalid("the root is not an Atom `feed`"));
    }
    let feed_channel = root
        .child(YT_NS, "channelId")
        .ok_or_else(|| invalid("the feed has no `yt:channelId`"))?;
    if !same_channel(text_of(feed_channel)?.trim(), channel) {
        return Err(invalid("the feed is not the configured channel"));
    }
    let mut latest: Option<(&xml::Element, Timestamp)> = None;
    for entry in root.elements().filter(|e| e.is(ATOM_NS, "entry")) {
        let published = entry
            .child(ATOM_NS, "published")
            .ok_or_else(|| invalid("an entry has no `published`"))?;
        let t = parse_time("published", text_of(published)?.trim())?;
        if latest.is_none_or(|(_, best)| t > best) {
            latest = Some((entry, t));
        }
    }
    let (entry, _) = latest.ok_or_else(|| invalid("the feed has no entry"))?;
    let video = atom_entry(entry, channel, now)?;
    Ok(Fetched::new(video, now))
}

/// Whether a feed's `yt:channelId` names the configured channel. Since
/// December 2026 the feed can write the id without the `UC` that starts it in
/// the URL (`KDEa…` for `UCKDEa…`, observed on the live host 21/12/2026), so
/// the two match with or without that one prefix; nothing else is loosened.
fn same_channel(feed: &str, configured: &str) -> bool {
    fn bare(id: &str) -> Option<&str> {
        id.strip_prefix("UC").filter(|rest| !rest.is_empty())
    }
    !feed.is_empty()
        && (feed == configured || bare(configured) == Some(feed) || bare(feed) == Some(configured))
}

fn atom_entry(entry: &xml::Element, channel: &str, now: Timestamp) -> Result<DuDinh, FetchError> {
    if let Some(c) = entry.child(YT_NS, "channelId")
        && !same_channel(text_of(c)?.trim(), channel)
    {
        return Err(invalid("an entry is from another channel"));
    }
    let title = entry
        .child(ATOM_NS, "title")
        .ok_or_else(|| invalid("the entry has no `title`"))?;
    let published = entry
        .child(ATOM_NS, "published")
        .ok_or_else(|| invalid("the entry has no `published`"))?;
    let vid = match entry.child(YT_NS, "videoId") {
        Some(v) => {
            let id = text_of(v)?.trim().to_owned();
            check_id(&id)?;
            Some(id)
        }
        None => None,
    };
    // `rel` defaults to `alternate` in Atom.
    let link = entry
        .elements()
        .find(|e| e.is(ATOM_NS, "link") && e.attribute("rel").is_none_or(|r| r == "alternate"))
        .map(|l| {
            l.attribute("href")
                .ok_or_else(|| invalid("the entry's link has no `href`"))
                .and_then(check_link)
        })
        .transpose()?;
    let (video_id, url) = match (vid, link) {
        (Some(v), Some((Some(l), url))) if v == l => (Some(v), url),
        (Some(_), Some(_)) => return Err(invalid("`yt:videoId` is not the video of the link")),
        (Some(v), None) => {
            let url = watch_url(&v);
            (Some(v), url)
        }
        (None, Some(link)) => link,
        (None, None) => return Err(invalid("the entry has neither a video id nor a link")),
    };
    Ok(DuDinh {
        video_id,
        title: check_title(&text_of(title)?)?,
        url,
        published_at: check_published(text_of(published)?.trim(), now)?,
    })
}

/// The text of an element that holds only text (and CDATA).
fn text_of(el: &xml::Element) -> Result<String, FetchError> {
    let mut out = String::new();
    for node in &el.children {
        match node {
            xml::Node::Text(t) => out.push_str(t),
            xml::Node::Element(_) => {
                return Err(invalid(format!("`{}` is not plain text", el.local)));
            }
        }
    }
    Ok(out)
}

fn invalid(detail: impl Into<String>) -> FetchError {
    FetchError::new(ErrorKind::Invalid, detail)
}

/// Whitespace runs become one space; non-empty, at most [`TITLE_MAX`]
/// characters, no control character. Markup is kept as text.
fn check_title(raw: &str) -> Result<String, FetchError> {
    let mut out = String::with_capacity(raw.len().min(4 * TITLE_MAX));
    for word in raw.split(char::is_whitespace).filter(|w| !w.is_empty()) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    if out.is_empty() {
        return Err(invalid("the title is empty"));
    }
    if out.chars().any(char::is_control) {
        return Err(invalid("the title holds a control character"));
    }
    if out.chars().count() > TITLE_MAX {
        return Err(invalid(format!(
            "the title is longer than {TITLE_MAX} characters"
        )));
    }
    Ok(out)
}

/// RFC 3339 with an offset; not more than 5 min ahead; not before 2005.
fn check_published(s: &str, now: Timestamp) -> Result<Timestamp, FetchError> {
    let t = parse_time("published", s)?;
    check_as_of(t, now)?;
    if t.as_second() < EARLIEST_S {
        return Err(invalid("`published` is before 2005"));
    }
    Ok(t)
}

/// `[A-Za-z0-9_-]{11}`.
fn check_id(id: &str) -> Result<(), FetchError> {
    if id.len() == 11
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        Ok(())
    } else {
        Err(invalid("not a YouTube video id"))
    }
}

fn watch_url(id: &str) -> String {
    format!("https://www.youtube.com/watch?v={id}")
}

/// A link on `https://www.youtube.com` or `https://youtube.com` (no port,
/// no credentials). `/watch?v=<id>` and `/shorts/<id>` give the video id
/// and the canonical watch URL; any other page of the site (the channel
/// page) is kept without an id.
fn check_link(link: &str) -> Result<(Option<String>, String), FetchError> {
    if link.len() > 2048 || link.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(invalid("the link is too long or holds spaces"));
    }
    let uri: http::Uri = link.parse().map_err(|_| invalid("the link is not a URL"))?;
    if uri.scheme_str() != Some("https") {
        return Err(invalid("the link is not https"));
    }
    let auth = uri
        .authority()
        .ok_or_else(|| invalid("the link has no host"))?;
    if auth.as_str().contains('@') || auth.port().is_some() {
        return Err(invalid("the link carries credentials or a port"));
    }
    let host = auth.host().to_ascii_lowercase();
    if host != "www.youtube.com" && host != "youtube.com" {
        return Err(invalid("the link is not on youtube.com"));
    }
    let path = uri.path();
    if path == "/watch" {
        let id = uri
            .query()
            .and_then(|q| q.split('&').find_map(|kv| kv.strip_prefix("v=")))
            .ok_or_else(|| invalid("a watch link without `v=`"))?;
        check_id(id)?;
        return Ok((Some(id.to_owned()), watch_url(id)));
    }
    if let Some(id) = path.strip_prefix("/shorts/") {
        check_id(id)?;
        return Ok((Some(id.to_owned()), watch_url(id)));
    }
    let rest = uri.path_and_query().map_or(path, |p| p.as_str());
    Ok((None, format!("https://www.youtube.com{rest}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn age_classes_and_channel_id() {
        let now: Timestamp = "2026-12-17T03:12:00Z".parse().unwrap();
        let at = |h: i64| now - jiff::SignedDuration::from_hours(h);
        assert_eq!(age_class(at(1), now), AgeClass::H12);
        assert_eq!(age_class(at(12), now), AgeClass::H24);
        assert_eq!(age_class(at(47), now), AgeClass::H48);
        assert_eq!(age_class(at(71), now), AgeClass::H72);
        assert_eq!(age_class(at(72), now), AgeClass::Older);
        assert_eq!(
            channel_id(
                "https://www.youtube.com/feeds/videos.xml?channel_id=UCKDEaSuvVRCaQ6VzwMoQuLQ"
            ),
            Some("UCKDEaSuvVRCaQ6VzwMoQuLQ")
        );
        assert_eq!(
            channel_id("https://feeds.qhome.cloud/qhome-du-dinh.js"),
            None
        );
    }

    #[test]
    fn links_titles_and_ids() {
        let ok = |l: &str| check_link(l).unwrap();
        assert_eq!(
            ok("https://youtube.com/watch?v=abcDEF_-123&t=5"),
            (
                Some("abcDEF_-123".to_owned()),
                "https://www.youtube.com/watch?v=abcDEF_-123".to_owned()
            )
        );
        assert_eq!(
            ok("https://www.youtube.com/shorts/abcDEF_-123")
                .0
                .as_deref(),
            Some("abcDEF_-123")
        );
        assert_eq!(
            ok("https://www.youtube.com/@kenh/videos"),
            (None, "https://www.youtube.com/@kenh/videos".to_owned())
        );
        for bad in [
            "http://www.youtube.com/watch?v=abcDEF_-123",
            "https://www.youtube.com:8443/watch?v=abcDEF_-123",
            "https://u:p@www.youtube.com/watch?v=abcDEF_-123",
            "https://www.youtube.com.example/watch?v=abcDEF_-123",
            "https://m.youtube.com/watch?v=abcDEF_-123",
            "https://www.youtube.com/watch?v=short",
            "https://www.youtube.com/watch?list=x",
            "https://www.youtube.com/shorts/abcDEF_-12/",
            "https://www.youtube.com/watch?v=abc DEF_-123",
            "javascript:alert(1)",
            "/watch?v=abcDEF_-123",
            "",
        ] {
            assert_eq!(
                check_link(bad).unwrap_err().kind(),
                ErrorKind::Invalid,
                "{bad}"
            );
        }
        assert_eq!(check_title("  a \n\t b  ").unwrap(), "a b");
        assert_eq!(check_title("<b>&</b>").unwrap(), "<b>&</b>");
        assert!(check_title(" \n ").is_err());
        assert!(check_title("a\u{7}b").is_err());
        assert!(check_title(&"đ".repeat(TITLE_MAX)).is_ok());
        assert!(check_title(&"đ".repeat(TITLE_MAX + 1)).is_err());
        assert!(check_id("abcDEF_-123").is_ok());
        assert!(check_id("abcDEF_-12+").is_err());
        assert!(check_id("abcDEF_-1234").is_err());
    }

    #[test]
    fn xml_entities_and_namespaces() {
        use crate::xml::{Node, parse, unescape};
        assert_eq!(
            unescape("a &lt;b&gt; &amp; &quot;&apos; &#273;&#x1EC9;").unwrap(),
            "a <b> & \"' đỉ"
        );
        for bad in [
            "&nbsp;",
            "&",
            "& x",
            "&#0;",
            "&#xD800;",
            "&#x110000;",
            "&#-1;",
            "&#x+41;",
            "&#;",
            "&#xFFFE;",
            "&e;",
        ] {
            assert_eq!(unescape(bad).unwrap_err().kind(), ErrorKind::Parse, "{bad}");
        }
        let doc = parse(
            br#"<?xml version="1.0"?><!-- c --><a xmlns="urn:a" xmlns:p="urn:p" k='v&amp;'><p:b/><c xmlns="">t<![CDATA[<x>&amp;]]>u</c></a>"#,
        )
        .unwrap();
        assert!(doc.is("urn:a", "a"));
        assert_eq!(doc.attribute("k"), Some("v&"));
        assert!(doc.child("urn:p", "b").is_some());
        let c = doc.elements().nth(1).unwrap();
        assert_eq!((c.ns.as_deref(), c.local.as_str()), (None, "c"));
        assert_eq!(c.children, vec![Node::Text("t<x>&amp;u".to_owned())]);
    }
}
