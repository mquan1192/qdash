//! `dudinh`: the latest video of the Đu đỉnh channel (contract B7). Two
//! modes return the same value (R1-PAYLOADS § 6): `native` reads the public
//! YouTube Atom feed `https://www.youtube.com/feeds/videos.xml?channel_id=…`
//! with the small reader of [`xml`] (no DTD, no entities beyond the five
//! predefined ones and character references, no dependency); `feed` reads
//! `https://feeds.qhome.cloud/qhome-du-dinh.js`. Built by R1-07.
//!
//! `as_of` is the last good read (the payload's only time is the video's).
//! Stale after 90 min without a good read; never expires; an empty, broken
//! or 404 answer keeps the last video. The age class is computed at read
//! time ([`age_class`]), never stored. The warnings of the Đu đỉnh item come
//! from the config (`[dudinh] about`), not from this source.

use jiff::Timestamp;
use qdash_config::model::Mode;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Setup;
use crate::http::{ErrorKind, FetchError};
use crate::source::{Feed, FetchCx, Fetched, Policy, Source, Update, check_as_of, parse_time};

/// The config id.
pub const ID: &str = "dudinh";
/// `true`: the adapters are built (R1-07).
pub const BUILT: bool = true;
/// The feed file's global name.
pub const GLOBAL: &str = "__QHOME_DU_DINH__";
/// Upper bounds of the age classes, hours (RQ-03; the feed's own values are
/// ignored).
pub const AGE_HOURS: [u32; 4] = [12, 24, 48, 72];
/// The longest title kept, in characters.
pub const TITLE_MAX: usize = 300;
/// No video is older than YouTube: 2005-01-01T00:00:00Z.
pub const EARLIEST_S: i64 = 1_104_537_600;
/// Atom and YouTube namespaces of the native feed.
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

/// The channel id of a native-mode URL (`…?channel_id=<id>`), which the
/// feed's `yt:channelId` must equal.
pub fn channel_id(url: &str) -> Option<&str> {
    let query = url.split_once('?')?.1;
    let query = query.split('#').next().unwrap_or(query);
    query
        .split('&')
        .find_map(|kv| kv.strip_prefix("channel_id="))
        .filter(|id| !id.is_empty())
}

/// The adapter for `setup` and its mode.
pub fn adapter(setup: &Setup<'_>) -> impl Source<Value = DuDinh> + use<> {
    let how = match setup.cfg.mode.get_ref() {
        Mode::Feed => How::Feed(
            Feed::new(
                ID,
                setup.url.clone(),
                GLOBAL,
                setup.policy.clone(),
                decode_feed,
            )
            .with_empty(is_empty),
        ),
        Mode::Native => How::Native {
            url: setup.url.clone(),
        },
    };
    Adapter {
        policy: setup.policy.clone(),
        how,
    }
}

/// The last video is always shown once held.
pub fn is_empty(_: &DuDinh) -> bool {
    false
}

/// Both modes behind one type.
struct Adapter {
    policy: Policy,
    how: How,
}

enum How {
    /// The feed file, re-read with a cache-busting value.
    Feed(Feed<DuDinh>),
    /// The YouTube Atom feed, read as is.
    Native { url: String },
}

impl Source for Adapter {
    type Value = DuDinh;

    fn id(&self) -> &'static str {
        ID
    }

    fn policy(&self) -> Policy {
        self.policy.clone()
    }

    async fn fetch(&self, cx: &FetchCx) -> Result<Update<DuDinh>, FetchError> {
        match &self.how {
            How::Feed(feed) => feed.fetch(cx).await,
            How::Native { url } => {
                let channel = channel_id(url)
                    .ok_or_else(|| invalid("the native URL names no `channel_id`"))?;
                let now = cx.now();
                let resp = cx.http.get(url).await?;
                if resp.status != 200 {
                    return Err(FetchError::new(
                        ErrorKind::Http,
                        format!("status {}", resp.status),
                    ));
                }
                decode_atom(&resp.body, channel, now).map(Update::New)
            }
        }
    }

    fn is_empty(&self, value: &DuDinh) -> bool {
        is_empty(value)
    }
}

/// Checks the JSON of the feed file (`title`, `link`, `published`; the
/// `*Hours` fields are ignored) read at `now`. `as_of` is `now`: the file
/// has no time of its own.
pub fn decode_feed(json: Value, now: Timestamp) -> Result<Fetched<DuDinh>, FetchError> {
    let o = json
        .as_object()
        .ok_or_else(|| invalid("the file is not an object"))?;
    let text = |key: &str| {
        o.get(key)
            .and_then(Value::as_str)
            .ok_or_else(|| invalid(format!("`{key}` is missing or not a string")))
    };
    let (title, link, published) = (text("title")?, text("link")?, text("published")?);
    let (video_id, url) = check_link(link)?;
    let video = DuDinh {
        video_id,
        title: check_title(title)?,
        url,
        published_at: check_published(published, now)?,
    };
    Ok(Fetched::new(video, now))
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

/// A small, non-validating XML reader for the Atom feed, safe on hostile
/// input: no DTD (a `<!DOCTYPE` is refused, so no entity can be declared
/// or fetched), only the five predefined entities and character
/// references, CDATA as text, comments and processing instructions
/// skipped, namespaces resolved, and hard limits on size, depth and node
/// count. Never recursive while reading. A truncated document is a `parse`
/// error.
pub mod xml {
    use std::borrow::Cow;

    use crate::http::{ErrorKind, FetchError};

    /// Largest document read (the HTTP client caps bodies at 1 MiB).
    pub const MAX_BYTES: usize = 2 * 1024 * 1024;
    /// Deepest element nesting (an Atom feed needs 5).
    pub const MAX_DEPTH: usize = 32;
    /// Elements and text nodes together (a 15-entry feed has about 500).
    pub const MAX_NODES: usize = 20_000;
    /// Attributes on one element.
    pub const MAX_ATTRS: usize = 32;

    const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Element {
        /// Namespace URI; `None` outside any namespace.
        pub ns: Option<String>,
        pub local: String,
        /// Attributes without a prefix (`xmlns` declarations excluded).
        pub attrs: Vec<(String, String)>,
        pub children: Vec<Node>,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Node {
        Element(Element),
        /// Character data and CDATA, entities decoded.
        Text(String),
    }

    impl Element {
        pub fn is(&self, ns: &str, local: &str) -> bool {
            self.ns.as_deref() == Some(ns) && self.local == local
        }

        pub fn elements(&self) -> impl Iterator<Item = &Element> {
            self.children.iter().filter_map(|n| match n {
                Node::Element(e) => Some(e),
                Node::Text(_) => None,
            })
        }

        pub fn child(&self, ns: &str, local: &str) -> Option<&Element> {
            self.elements().find(|e| e.is(ns, local))
        }

        pub fn attribute(&self, name: &str) -> Option<&str> {
            self.attrs
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.as_str())
        }
    }

    fn err(detail: impl Into<String>) -> FetchError {
        FetchError::new(ErrorKind::Parse, format!("XML: {}", detail.into()))
    }

    struct Open {
        el: Element,
        qname: String,
        scope_len: usize,
    }

    struct Reader {
        stack: Vec<Open>,
        /// `(prefix, uri)`; prefix `""` is the default namespace, uri `""`
        /// undeclares it.
        scopes: Vec<(String, String)>,
        root: Option<Element>,
        nodes: usize,
    }

    impl Reader {
        fn count(&mut self) -> Result<(), FetchError> {
            self.nodes = self.nodes.saturating_add(1);
            if self.nodes > MAX_NODES {
                return Err(FetchError::new(ErrorKind::TooLarge, "XML: too many nodes"));
            }
            Ok(())
        }

        fn text(&mut self, t: Cow<'_, str>) -> Result<(), FetchError> {
            let Some(top) = self.stack.last_mut() else {
                return if t.trim().is_empty() {
                    Ok(())
                } else {
                    Err(err("text outside the root element"))
                };
            };
            if t.is_empty() {
                return Ok(());
            }
            if let Some(Node::Text(prev)) = top.el.children.last_mut() {
                prev.push_str(&t);
                return Ok(());
            }
            top.el.children.push(Node::Text(t.into_owned()));
            self.count()
        }

        fn close(&mut self, el: Element) -> Result<(), FetchError> {
            match self.stack.last_mut() {
                Some(parent) => parent.el.children.push(Node::Element(el)),
                None => self.root = Some(el),
            }
            Ok(())
        }

        fn lookup(&self, prefix: &str) -> Option<&str> {
            self.scopes
                .iter()
                .rev()
                .find(|(p, _)| p == prefix)
                .map(|(_, u)| u.as_str())
        }

        /// A start tag's inside (between `<` and `>`, the `/` of an empty
        /// element removed).
        fn start(&mut self, inner: &str, empty: bool) -> Result<(), FetchError> {
            if self.stack.is_empty() && self.root.is_some() {
                return Err(err("a second root element"));
            }
            if self.stack.len() >= MAX_DEPTH {
                return Err(err("elements nested too deep"));
            }
            self.count()?;
            let name_end = inner
                .find(|c: char| c.is_ascii_whitespace())
                .unwrap_or(inner.len());
            let (qname, attr_text) = inner.split_at_checked(name_end).unwrap_or((inner, ""));
            check_name(qname)?;
            let raw_attrs = attributes(attr_text)?;
            let scope_len = self.scopes.len();
            let mut attrs = Vec::new();
            for (k, v) in raw_attrs {
                if k == "xmlns" {
                    self.scopes.push((String::new(), v.into_owned()));
                } else if let Some(p) = k.strip_prefix("xmlns:") {
                    if v.is_empty() || p == "xmlns" || p == "xml" {
                        return Err(err("a bad namespace declaration"));
                    }
                    self.scopes.push((p.to_owned(), v.into_owned()));
                } else if !k.contains(':') {
                    attrs.push((k.to_owned(), v.into_owned()));
                }
            }
            let (prefix, local) = match qname.split_once(':') {
                Some((p, l)) => (p, l),
                None => ("", qname),
            };
            let ns = match self.lookup(prefix) {
                Some("") | None if prefix.is_empty() => None,
                Some(uri) => Some(uri.to_owned()),
                None => return Err(err("an unbound namespace prefix")),
            };
            let el = Element {
                ns,
                local: local.to_owned(),
                attrs,
                children: Vec::new(),
            };
            if empty {
                self.scopes.truncate(scope_len);
                self.close(el)
            } else {
                self.stack.push(Open {
                    el,
                    qname: qname.to_owned(),
                    scope_len,
                });
                Ok(())
            }
        }

        fn end(&mut self, qname: &str) -> Result<(), FetchError> {
            let top = self
                .stack
                .pop()
                .ok_or_else(|| err("an end tag without a start tag"))?;
            if top.qname != qname {
                return Err(err("mismatched end tag"));
            }
            self.scopes.truncate(top.scope_len);
            self.close(top.el)
        }
    }

    /// Reads a whole document into its root element.
    pub fn parse(body: &[u8]) -> Result<Element, FetchError> {
        if body.len() > MAX_BYTES {
            return Err(FetchError::new(
                ErrorKind::TooLarge,
                "XML: the document is too large",
            ));
        }
        let text = std::str::from_utf8(body).map_err(|_| err("not UTF-8"))?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut r = Reader {
            stack: Vec::new(),
            scopes: vec![("xml".to_owned(), XML_NS.to_owned())],
            root: None,
            nodes: 0,
        };
        // `rest` is what is left to read; each step takes a piece off its
        // head (no byte offsets, so no cut inside a character).
        let mut rest = text;
        while !rest.is_empty() {
            if !rest.starts_with('<') {
                let end = rest.find('<').unwrap_or(rest.len());
                let (chars, tail) = rest.split_at_checked(end).unwrap_or((rest, ""));
                r.text(unescape(chars)?)?;
                rest = tail;
                continue;
            }
            if let Some(body) = rest.strip_prefix("<?") {
                (_, rest) = body
                    .split_once("?>")
                    .ok_or_else(|| err("an unterminated processing instruction"))?;
            } else if let Some(body) = rest.strip_prefix("<!--") {
                (_, rest) = body
                    .split_once("-->")
                    .ok_or_else(|| err("an unterminated comment"))?;
            } else if let Some(body) = rest.strip_prefix("<![CDATA[") {
                let (data, tail) = body
                    .split_once("]]>")
                    .ok_or_else(|| err("an unterminated CDATA section"))?;
                if r.stack.is_empty() {
                    return Err(err("CDATA outside the root element"));
                }
                r.text(Cow::Borrowed(data))?;
                rest = tail;
            } else if rest.starts_with("<!") {
                // `<!DOCTYPE`, `<!ENTITY` and the like: no DTD is read, so
                // no entity is ever declared, expanded or fetched.
                return Err(err("a DTD or markup declaration is not accepted"));
            } else if let Some(body) = rest.strip_prefix("</") {
                let (name, tail) = body
                    .split_once('>')
                    .ok_or_else(|| err("the document is truncated"))?;
                r.end(name.trim_end())?;
                rest = tail;
            } else {
                let (inner, tail) = start_tag(rest)?;
                let (inner, empty) = match inner.strip_suffix('/') {
                    Some(i) => (i, true),
                    None => (inner, false),
                };
                r.start(inner, empty)?;
                rest = tail;
            }
        }
        if !r.stack.is_empty() {
            return Err(err("the document is truncated"));
        }
        r.root.ok_or_else(|| err("no root element"))
    }

    /// The start tag at the head of `s` (`<` … `>`; quoted values may hold
    /// `>`): what is between the brackets, and the text after it.
    fn start_tag(s: &str) -> Result<(&str, &str), FetchError> {
        let mut quote = None;
        for (i, c) in s.char_indices().skip(1) {
            match (quote, c) {
                (Some(q), _) if c == q => quote = None,
                (Some(_), '<') => return Err(err("`<` in an attribute value")),
                (Some(_), _) => {}
                (None, '"' | '\'') => quote = Some(c),
                (None, '>') => {
                    let (head, tail) = s.split_at_checked(i).unwrap_or((s, ""));
                    let inner = head.strip_prefix('<').unwrap_or(head);
                    return Ok((inner, tail.strip_prefix('>').unwrap_or(tail)));
                }
                (None, '<') => return Err(err("`<` inside a tag")),
                (None, _) => {}
            }
        }
        Err(err("the document is truncated"))
    }

    /// Letters, digits, `_`, `-`, `.`, non-ASCII, and at most one inner `:`.
    fn check_name(name: &str) -> Result<(), FetchError> {
        let ok = !name.is_empty()
            && !name.starts_with([':', '-', '.'])
            && !name.ends_with(':')
            && name.matches(':').count() <= 1
            && !name.starts_with(|c: char| c.is_ascii_digit())
            && name.chars().all(|c| {
                c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | ':') || !c.is_ascii()
            });
        if ok {
            Ok(())
        } else {
            Err(err("a bad element or attribute name"))
        }
    }

    /// `name="value"` pairs; no duplicates, at most [`MAX_ATTRS`].
    fn attributes(mut s: &str) -> Result<Vec<(&str, Cow<'_, str>)>, FetchError> {
        let mut out: Vec<(&str, Cow<'_, str>)> = Vec::new();
        loop {
            let trimmed = s.trim_start_matches(|c: char| c.is_ascii_whitespace());
            if trimmed.is_empty() {
                return Ok(out);
            }
            if trimmed.len() == s.len() {
                return Err(err("attributes are not separated by spaces"));
            }
            s = trimmed;
            let (name, v) = s
                .split_once('=')
                .ok_or_else(|| err("an attribute without a value"))?;
            let name = name.trim_end_matches(|c: char| c.is_ascii_whitespace());
            check_name(name)?;
            let v = v.trim_start_matches(|c: char| c.is_ascii_whitespace());
            let mut chars = v.chars();
            let quote = chars
                .next()
                .filter(|&c| c == '"' || c == '\'')
                .ok_or_else(|| err("an unquoted attribute value"))?;
            let (raw, tail) = chars
                .as_str()
                .split_once(quote)
                .ok_or_else(|| err("an unterminated attribute value"))?;
            let value = unescape(raw)?;
            if out.iter().any(|(k, _)| *k == name) {
                return Err(err("a duplicate attribute"));
            }
            out.push((name, value));
            if out.len() > MAX_ATTRS {
                return Err(err("too many attributes"));
            }
            s = tail;
        }
    }

    /// Decodes `&lt; &gt; &amp; &quot; &apos;` and `&#…;` / `&#x…;`; any
    /// other entity is an error (nothing is ever looked up or expanded).
    pub fn unescape(s: &str) -> Result<Cow<'_, str>, FetchError> {
        if !s.contains('&') {
            return Ok(Cow::Borrowed(s));
        }
        let mut out = String::with_capacity(s.len());
        let mut rest = s;
        while let Some((head, after)) = rest.split_once('&') {
            out.push_str(head);
            let (name, tail) = after
                .split_once(';')
                .filter(|(name, _)| name.len() <= 10)
                .ok_or_else(|| err("a bare `&`"))?;
            let c = match name {
                "lt" => '<',
                "gt" => '>',
                "amp" => '&',
                "quot" => '"',
                "apos" => '\'',
                _ => {
                    let code = if let Some(hex) = name.strip_prefix("#x") {
                        digits(hex, 16)
                    } else if let Some(dec) = name.strip_prefix('#') {
                        digits(dec, 10)
                    } else {
                        None
                    };
                    code.and_then(char::from_u32)
                        .filter(|&c| is_xml_char(c))
                        .ok_or_else(|| err("an unknown entity or a bad character reference"))?
                }
            };
            out.push(c);
            rest = tail;
        }
        out.push_str(rest);
        Ok(Cow::Owned(out))
    }

    fn digits(s: &str, radix: u32) -> Option<u32> {
        if s.is_empty() || !s.chars().all(|c| c.is_digit(radix)) {
            return None;
        }
        u32::from_str_radix(s, radix).ok()
    }

    /// XML 1.0 `Char`.
    fn is_xml_char(c: char) -> bool {
        matches!(c, '\t' | '\n' | '\r')
            || ('\u{20}'..='\u{d7ff}').contains(&c)
            || ('\u{e000}'..='\u{fffd}').contains(&c)
            || c >= '\u{10000}'
    }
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
        use xml::{Node, parse, unescape};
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
