//! The Đu đỉnh adapter (R1-07) against the `dudinh` fixtures of
//! `tests/fixtures/upstream/`: both modes decode to the same value and pass
//! the same value checks; the Atom reader on hostile input; then the whole
//! adapter in each mode through the hub against a loopback server (fresh,
//! a 404 or an empty feed keeps the last video, stale after 90 min without
//! a good read, never expired).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::{SignedDuration, Timestamp};
use qdash_config::Config;
use qdash_data::clock::{Clock, FakeClock, Zone};
use qdash_data::http::{ErrorKind, Http, HttpOptions};
use qdash_data::hub::{Hub, SlotHandle};
use qdash_data::source::{State, parse_feed_file};
use qdash_data::sources::dudinh::{
    self, AgeClass, DuDinh, Latest, TITLE_MAX, age_class, decode_atom, decode_feed, xml,
};
use qdash_data::sources::{self, Overrides};
use qdash_data::store::Store;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const NOW: &str = "2026-12-17T03:12:00Z";
/// The synthetic channel of the Atom fixtures.
const CHANNEL: &str = "UCqdashFixtureChannel000";

fn ts(s: &str) -> Timestamp {
    s.parse().unwrap()
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(repo().join("tests/fixtures/upstream/dudinh").join(name)).unwrap()
}

fn feed(name: &str) -> Result<DuDinh, ErrorKind> {
    let json = parse_feed_file(&fixture(name), dudinh::GLOBAL).map_err(|e| e.kind())?;
    decode_feed(json, ts(NOW))
        .map(|f| f.value)
        .map_err(|e| e.kind())
}

fn atom(body: &[u8]) -> Result<DuDinh, ErrorKind> {
    decode_atom(body, CHANNEL, ts(NOW))
        .map(|f| f.value)
        .map_err(|e| e.kind())
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// A one-entry Atom document with these fields (no `yt:videoId`, so the
/// link alone names the video, as in the feed file).
fn atom_doc(title: &str, link: &str, published: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns:yt="http://www.youtube.com/xml/schemas/2015" xmlns="http://www.w3.org/2005/Atom">
 <yt:channelId>{CHANNEL}</yt:channelId>
 <title>Kênh mẫu</title>
 <entry>
  <title>{}</title>
  <link rel="alternate" href="{}"/>
  <published>{}</published>
 </entry>
</feed>"#,
        esc(title),
        esc(link),
        esc(published)
    )
}

/// The same three fields through both modes.
fn both(title: &str, link: &str, published: &str) -> Result<DuDinh, ErrorKind> {
    let json = json!({
        "title": title, "link": link, "published": published,
        "alertHours": 12, "hotHours": 24, "freshHours": 48, "recentHours": 72,
    });
    let f = decode_feed(json, ts(NOW))
        .map(|f| f.value)
        .map_err(|e| e.kind());
    let a = atom(atom_doc(title, link, published).as_bytes());
    assert_eq!(
        f, a,
        "feed and native disagree on {title:?} {link:?} {published:?}"
    );
    f
}

const T: &str = "Phiên chiều mẫu";
const L: &str = "https://www.youtube.com/watch?v=qdTestVid01";
const P: &str = "2026-12-17T01:30:05+00:00";

// ---------------------------------------------------------------------------
// Values: both modes.
// ---------------------------------------------------------------------------

#[test]
fn ok_js_and_ok_xml_give_the_same_value() {
    let f = decode_feed(
        parse_feed_file(&fixture("ok.js"), dudinh::GLOBAL).unwrap(),
        ts(NOW),
    )
    .unwrap();
    let a = decode_atom(&fixture("ok.xml"), CHANNEL, ts(NOW)).unwrap();
    // No payload time of its own: `as_of` is the read.
    assert_eq!((f.as_of, a.as_of), (ts(NOW), ts(NOW)));
    assert_eq!(f.value, a.value);
    let v = f.value;
    assert_eq!(v.video_id.as_deref(), Some("qdTestVid01"));
    assert_eq!(v.url, "https://www.youtube.com/watch?v=qdTestVid01");
    assert_eq!(
        v.title,
        "Phiên chiều mẫu: nhận định giả lập cho kiểm thử, không phải video thật"
    );
    assert_eq!(v.published_at, ts("2026-12-17T01:30:05Z"));
    assert_eq!(age_class(v.published_at, ts(NOW)), AgeClass::H12);
    assert!(!dudinh::is_empty(&v));
    // The seeded disk copy is this value.
    let seed: Value = serde_json::from_slice(
        &std::fs::read(repo().join("tests/fixtures/seed/fresh/cache/dudinh.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(serde_json::to_value(&v).unwrap(), seed["value"]);
}

#[test]
fn old_empty_and_bad_fixtures() {
    for v in [feed("old.js").unwrap(), atom(&fixture("old.xml")).unwrap()] {
        assert_eq!(age_class(v.published_at, ts(NOW)), AgeClass::Older);
        assert_eq!(v.video_id.as_deref(), Some("qdTestVid00"));
    }
    // `{}` and a feed without entries: rejected, the last video stays.
    assert_eq!(feed("empty.js").unwrap_err(), ErrorKind::Invalid);
    assert_eq!(atom(&fixture("empty.xml")).unwrap_err(), ErrorKind::Invalid);
    // A link on example.com and a time 5 h 48 min ahead.
    assert_eq!(feed("bad.js").unwrap_err(), ErrorKind::Invalid);
    // Atom cut inside the first entry.
    assert_eq!(atom(&fixture("bad.xml")).unwrap_err(), ErrorKind::Parse);
}

#[test]
fn both_modes_check_the_value_alike() {
    assert_eq!(
        both(T, L, P).unwrap().video_id.as_deref(),
        Some("qdTestVid01")
    );
    // Title: whitespace folded, markup kept as text, 300 characters at most.
    assert_eq!(both("  a\n\tb  ", L, P).unwrap().title, "a b");
    assert_eq!(both("x & <b>y</b>", L, P).unwrap().title, "x & <b>y</b>");
    assert!(both(&"đ".repeat(TITLE_MAX), L, P).is_ok());
    for title in [
        "",
        "  \n ",
        &"đ".repeat(TITLE_MAX + 1),
        "a\u{1}b",
        "a\u{9f}b",
    ] {
        assert_eq!(
            both(title, L, P).unwrap_err(),
            ErrorKind::Invalid,
            "{title:?}"
        );
    }
    // Link: https on (www.)youtube.com only; the video id from `v=` or
    // `/shorts/`; the channel page is valid without an id.
    let v = both(T, "https://youtube.com/shorts/qdTestVid_9", P).unwrap();
    assert_eq!(v.video_id.as_deref(), Some("qdTestVid_9"));
    assert_eq!(v.url, "https://www.youtube.com/watch?v=qdTestVid_9");
    let v = both(T, "https://www.youtube.com/watch?v=qdTestVid01&t=30s", P).unwrap();
    assert_eq!(v.url, L);
    let v = both(T, "https://www.youtube.com/@kenh-mau/videos", P).unwrap();
    assert_eq!(v.video_id, None);
    assert_eq!(v.url, "https://www.youtube.com/@kenh-mau/videos");
    for link in [
        "https://example.com/watch?v=qdTestVid01",
        "http://www.youtube.com/watch?v=qdTestVid01",
        "https://www.youtube.com:444/watch?v=qdTestVid01",
        "https://a@www.youtube.com/watch?v=qdTestVid01",
        "https://www.youtube.com/watch?v=qdTestVid0",
        "https://www.youtube.com/watch?v=qdTestVid01%3C",
        "https://www.youtube.com/watch",
        "javascript:alert(1)",
        "",
    ] {
        assert_eq!(both(T, link, P).unwrap_err(), ErrorKind::Invalid, "{link}");
    }
    // Published: an offset is required; up to 5 min ahead is clock skew;
    // nothing before 2005.
    assert!(both(T, L, "2026-12-17T10:17:00+07:00").is_ok());
    assert_eq!(
        both(T, L, "2026-12-17T03:12:01.5+00:00")
            .unwrap()
            .published_at,
        ts("2026-12-17T03:12:01.5Z")
    );
    for published in [
        "2026-12-17T03:17:01+00:00",
        "2026-12-17T01:30:05",
        "2004-12-31T23:59:59+00:00",
        "yesterday",
        "",
    ] {
        assert_eq!(
            both(T, L, published).unwrap_err(),
            ErrorKind::Invalid,
            "{published}"
        );
    }
    assert!(both(T, L, "2005-01-01T00:00:00+00:00").is_ok());
}

#[test]
fn the_feed_file_needs_its_three_strings() {
    let ok = json!({ "title": T, "link": L, "published": P });
    assert!(decode_feed(ok.clone(), ts(NOW)).is_ok());
    for key in ["title", "link", "published"] {
        let mut v = ok.clone();
        v.as_object_mut().unwrap().remove(key);
        assert_eq!(
            decode_feed(v, ts(NOW)).unwrap_err().kind(),
            ErrorKind::Invalid
        );
        let mut v = ok.clone();
        v[key] = json!(12);
        assert_eq!(
            decode_feed(v, ts(NOW)).unwrap_err().kind(),
            ErrorKind::Invalid
        );
    }
    for v in [json!([]), json!(null), json!("x")] {
        assert_eq!(
            decode_feed(v, ts(NOW)).unwrap_err().kind(),
            ErrorKind::Invalid
        );
    }
}

// ---------------------------------------------------------------------------
// Native mode only.
// ---------------------------------------------------------------------------

fn ok_xml() -> String {
    String::from_utf8(fixture("ok.xml")).unwrap()
}

#[test]
fn native_reads_the_latest_entry_of_the_configured_channel() {
    // Another channel: rejected.
    assert_eq!(
        decode_atom(&fixture("ok.xml"), "UCKDEaSuvVRCaQ6VzwMoQuLQ", ts(NOW))
            .unwrap_err()
            .kind(),
        ErrorKind::Invalid
    );
    // Entries out of order: the latest `published` wins, not the first.
    let doc = ok_xml();
    let first = doc.find(" <entry>").unwrap();
    let second = doc[first + 1..].find(" <entry>").unwrap() + first + 1;
    let swapped = format!(
        "{}{}{}{}",
        &doc[..first],
        &doc[second..doc.rfind("</feed>").unwrap()],
        &doc[first..second],
        "</feed>"
    );
    assert!(swapped.find("qdTestVid00").unwrap() < swapped.find("qdTestVid01").unwrap());
    assert_eq!(
        atom(swapped.as_bytes()).unwrap(),
        atom(doc.as_bytes()).unwrap()
    );
    // The third entry's escaped title decodes as text.
    let third = doc.replace("2026-12-10T12:00:00", "2026-12-17T02:00:00");
    let v = atom(third.as_bytes()).unwrap();
    assert_eq!(v.video_id.as_deref(), Some("qdTestVid_9"));
    assert_eq!(v.title, "Video mẫu thứ ba & ký tự đặc biệt <b>");
    // `yt:videoId` must be the link's video.
    let other = doc.replacen(
        "<yt:videoId>qdTestVid01</yt:videoId>",
        "<yt:videoId>qdTestVid0X</yt:videoId>",
        1,
    );
    assert_eq!(atom(other.as_bytes()).unwrap_err(), ErrorKind::Invalid);
    let bad_id = doc.replacen(
        "<yt:videoId>qdTestVid01</yt:videoId>",
        "<yt:videoId>qd</yt:videoId>",
        1,
    );
    assert_eq!(atom(bad_id.as_bytes()).unwrap_err(), ErrorKind::Invalid);
    // Without a link, the video id gives the watch URL.
    let no_link = doc.replacen(
        r#"<link rel="alternate" href="https://www.youtube.com/watch?v=qdTestVid01"/>"#,
        "",
        1,
    );
    assert_eq!(
        atom(no_link.as_bytes()).unwrap(),
        atom(doc.as_bytes()).unwrap()
    );
    // An entry of another channel, a feed without a channel id, an entry
    // without `published`, a title holding markup elements.
    for (from, to) in [
        (
            "<yt:channelId>UCqdashFixtureChannel000</yt:channelId>\n  <title>Phiên",
            "<yt:channelId>UCother</yt:channelId>\n  <title>Phiên",
        ),
        (
            " <yt:channelId>UCqdashFixtureChannel000</yt:channelId>\n <title>Kênh",
            " <title>Kênh",
        ),
        ("<published>2026-12-12T12:00:00+00:00</published>", ""),
        ("<title>Phiên chiều", "<title><b>x</b>Phiên chiều"),
    ] {
        assert!(doc.contains(from), "{from}");
        let changed = doc.replacen(from, to, 1);
        assert_eq!(
            atom(changed.as_bytes()).unwrap_err(),
            ErrorKind::Invalid,
            "{to}"
        );
    }
    // Not an Atom feed.
    let rss = br#"<rss version="2.0"><channel><title>x</title></channel></rss>"#;
    assert_eq!(atom(rss).unwrap_err(), ErrorKind::Invalid);
    let no_ns = doc.replace(r#" xmlns="http://www.w3.org/2005/Atom""#, "");
    assert_eq!(atom(no_ns.as_bytes()).unwrap_err(), ErrorKind::Invalid);
}

#[test]
fn native_accepts_the_channel_id_with_or_without_its_uc_prefix() {
    // The live feed of 21/12/2026 wrote `KDEa…` for the URL's `UCKDEa…`:
    // the feed and its entries may drop the `UC`, and the configured id may
    // be written either way.
    let doc = ok_xml();
    let bare = doc.replace(
        "<yt:channelId>UCqdashFixtureChannel000</yt:channelId>",
        "<yt:channelId>qdashFixtureChannel000</yt:channelId>",
    );
    assert_ne!(bare, doc);
    let want = atom(doc.as_bytes()).unwrap();
    assert_eq!(atom(bare.as_bytes()).unwrap(), want);
    let configured_bare = |body: &[u8]| {
        decode_atom(body, "qdashFixtureChannel000", ts(NOW))
            .map(|f| f.value)
            .map_err(|e| e.kind())
    };
    assert_eq!(configured_bare(doc.as_bytes()).unwrap(), want);
    assert_eq!(configured_bare(bare.as_bytes()).unwrap(), want);
    // Only that one prefix: another prefix, a shorter id or an empty id is
    // still another channel.
    for other in [
        "XXqdashFixtureChannel000",
        "dashFixtureChannel000",
        "UC",
        "",
    ] {
        let changed = doc.replace(
            "<yt:channelId>UCqdashFixtureChannel000</yt:channelId>",
            &format!("<yt:channelId>{other}</yt:channelId>"),
        );
        assert_eq!(
            atom(changed.as_bytes()).unwrap_err(),
            ErrorKind::Invalid,
            "{other}"
        );
    }
    assert_eq!(
        decode_atom(doc.as_bytes(), "UC", ts(NOW))
            .unwrap_err()
            .kind(),
        ErrorKind::Invalid
    );
}

// ---------------------------------------------------------------------------
// The Atom reader on hostile input.
// ---------------------------------------------------------------------------

fn parse_kind(doc: &[u8]) -> Result<(), ErrorKind> {
    xml::parse(doc).map(|_| ()).map_err(|e| e.kind())
}

#[test]
fn no_dtd_so_no_entity_is_declared_expanded_or_fetched() {
    let xxe = format!(
        r#"<?xml version="1.0"?>
<!DOCTYPE feed [ <!ENTITY x SYSTEM "file:///etc/passwd"> ]>
{}"#,
        atom_doc("&x;", L, P).split_once("?>\n").unwrap().1
    );
    assert_eq!(atom(xxe.as_bytes()).unwrap_err(), ErrorKind::Parse);
    let laughs = br#"<?xml version="1.0"?>
<!DOCTYPE lolz [<!ENTITY lol "lol"><!ENTITY lol2 "&lol;&lol;&lol;&lol;&lol;&lol;">]>
<lolz>&lol2;</lolz>"#;
    assert_eq!(parse_kind(laughs), Err(ErrorKind::Parse));
    let external = br#"<!DOCTYPE feed SYSTEM "http://127.0.0.1:9/x.dtd"><feed/>"#;
    assert_eq!(parse_kind(external), Err(ErrorKind::Parse));
    // An entity that is not predefined is an error, never looked up.
    for title in ["&nbsp;", "&x;", "&#0;", "&#xDFFF;", "& alone", "&amp"] {
        let doc = ok_xml().replacen("<title>Phiên chiều mẫu", &format!("<title>{title}"), 1);
        assert_eq!(
            atom(doc.as_bytes()).unwrap_err(),
            ErrorKind::Parse,
            "{title}"
        );
    }
    // Character references decode.
    let doc = ok_xml().replacen("<title>Phiên", "<title>&#272;&#x1EC9;nh ", 1);
    assert!(
        atom(doc.as_bytes())
            .unwrap()
            .title
            .starts_with("Đỉnh chiều mẫu")
    );
}

#[test]
fn cdata_comments_and_processing_instructions() {
    let doc = ok_xml().replacen(
        "<title>Phiên chiều mẫu",
        "<title><!-- note --><?pi x?><![CDATA[<i>A</i> & &amp; ]]>Phiên chiều mẫu",
        1,
    );
    assert!(
        atom(doc.as_bytes())
            .unwrap()
            .title
            .starts_with("<i>A</i> & &amp; Phiên chiều mẫu")
    );
    for cut in ["<![CDATA[x", "<!-- x", "<?pi x"] {
        let doc = ok_xml().replacen("</feed>", cut, 1);
        assert_eq!(atom(doc.as_bytes()).unwrap_err(), ErrorKind::Parse, "{cut}");
    }
    // CDATA cannot carry an end tag out of its element.
    let doc = ok_xml().replacen(
        "<title>Phiên chiều mẫu",
        "<title><![CDATA[</title></entry>]]>Phiên chiều mẫu",
        1,
    );
    assert!(
        atom(doc.as_bytes())
            .unwrap()
            .title
            .starts_with("</title></entry>")
    );
    assert_eq!(parse_kind(b"<![CDATA[x]]><a/>"), Err(ErrorKind::Parse));
}

#[test]
fn every_truncation_of_ok_xml_is_rejected() {
    let full = fixture("ok.xml");
    let end = full.len()
        - full
            .iter()
            .rev()
            .take_while(|b| b.is_ascii_whitespace())
            .count();
    for cut in 0..end {
        let got = atom(&full[..cut]);
        assert!(
            matches!(got, Err(ErrorKind::Parse | ErrorKind::Invalid)),
            "cut at {cut}: {got:?}"
        );
    }
    assert!(atom(&full[..end]).is_ok());
}

#[test]
fn malformed_documents_are_parse_errors() {
    for doc in [
        &b""[..],
        b"   ",
        b"\xff\xfe<feed/>",
        b"<a></b>",
        b"</a>",
        b"<a><b></a></b>",
        b"<a/><b/>",
        b"text<a/>",
        b"<a/>text",
        b"<a k=v/>",
        b"<a k=\"v/>",
        b"<a k=\"v\"k=\"w\"/>",
        b"<a k=\"1\" k=\"2\"/>",
        b"<a k=\"<\"/>",
        b"<a <b/>",
        b"<p:a/>",
        b"<a xmlns:p=\"\"/>",
        b"<1a/>",
        b"<a:b:c/>",
        b"<a",
        b"<a>",
        b"<a></a",
        b"<!ELEMENT a ANY><a/>",
    ] {
        assert_eq!(
            parse_kind(doc),
            Err(ErrorKind::Parse),
            "{}",
            String::from_utf8_lossy(doc)
        );
    }
    // A byte-order mark and a declaration are fine.
    assert!(xml::parse("\u{feff}<?xml version=\"1.0\"?>\n<a k='&quot;'/>\n".as_bytes()).is_ok());
}

#[test]
fn huge_or_deep_documents_stop_at_the_limits() {
    // Deep nesting stops at the depth limit without recursing.
    let deep = "<a>".repeat(100_000);
    assert_eq!(parse_kind(deep.as_bytes()), Err(ErrorKind::Parse));
    let ok_depth = format!(
        "{}{}",
        "<a>".repeat(xml::MAX_DEPTH),
        "</a>".repeat(xml::MAX_DEPTH)
    );
    assert!(xml::parse(ok_depth.as_bytes()).is_ok());
    let too_deep = format!(
        "{}{}",
        "<a>".repeat(xml::MAX_DEPTH + 1),
        "</a>".repeat(xml::MAX_DEPTH + 1)
    );
    assert_eq!(parse_kind(too_deep.as_bytes()), Err(ErrorKind::Parse));
    // Many nodes.
    let wide = format!("<a>{}</a>", "<b/>".repeat(xml::MAX_NODES + 1));
    assert_eq!(parse_kind(wide.as_bytes()), Err(ErrorKind::TooLarge));
    // Too many bytes.
    let big = format!("<a>{}</a>", "x".repeat(xml::MAX_BYTES));
    assert_eq!(parse_kind(big.as_bytes()), Err(ErrorKind::TooLarge));
    // Many attributes.
    let attrs: String = (0..=xml::MAX_ATTRS)
        .map(|i| format!(" k{i}=\"\""))
        .collect();
    assert_eq!(
        parse_kind(format!("<a{attrs}/>").as_bytes()),
        Err(ErrorKind::Parse)
    );
    // A long title inside a valid feed is a value error, not a crash.
    let long = ok_xml().replacen(
        "<title>Phiên",
        &format!("<title>{}", "x".repeat(500_000)),
        1,
    );
    assert_eq!(atom(long.as_bytes()).unwrap_err(), ErrorKind::Invalid);
}

#[test]
fn random_damage_never_panics() {
    // A fixed xorshift: every run checks the same 3000 damaged documents.
    let base = fixture("ok.xml");
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    const BYTES: &[u8] = b"<>&;/='\"!?[]-:x \n";
    for _ in 0..3000 {
        let mut doc = base.clone();
        for _ in 0..(next() % 6 + 1) {
            let at = (next() as usize) % doc.len();
            match next() % 3 {
                0 => doc[at] = BYTES[(next() as usize) % BYTES.len()],
                1 => {
                    doc.remove(at);
                }
                _ => doc.insert(at, BYTES[(next() as usize) % BYTES.len()]),
            }
        }
        // Accepted or rejected, but always a value that passes the checks.
        if let Ok(v) = atom(&doc) {
            assert!(v.url.starts_with("https://www.youtube.com/"));
            assert!(!v.title.is_empty() && v.title.chars().count() <= TITLE_MAX);
        }
    }
}

#[test]
fn latest_serialises_with_its_age_class() {
    let v = feed("ok.js").unwrap();
    let now = ts(NOW);
    let j = serde_json::to_value(Latest {
        video: &v,
        age_class: age_class(v.published_at, now),
    })
    .unwrap();
    assert_eq!(j["age_class"], "h12");
    assert_eq!(j["video_id"], "qdTestVid01");
    assert_eq!(j["published_at"], "2026-12-17T01:30:05Z");
    let at = |h: i64| {
        age_class(
            v.published_at,
            v.published_at + SignedDuration::from_hours(h),
        )
    };
    let names: Vec<Value> = [0, 12, 24, 48, 72]
        .map(|h| serde_json::to_value(at(h)).unwrap())
        .into();
    assert_eq!(
        names,
        [
            json!("h12"),
            json!("h24"),
            json!("h48"),
            json!("h72"),
            json!("older")
        ]
    );
}

// ---------------------------------------------------------------------------
// The whole adapter through the hub, against a loopback server.
// ---------------------------------------------------------------------------

type Answer = Arc<Mutex<(u16, Vec<u8>)>>;

/// Serves whatever `answer` holds (status and body).
async fn serve(answer: Answer) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                return;
            };
            let (status, body) = answer.lock().unwrap().clone();
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut chunk = [0u8; 1024];
                while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    match sock.read(&mut chunk).await {
                        Ok(0) | Err(_) => return,
                        Ok(n) => buf.extend_from_slice(&chunk[..n]),
                    }
                }
                let head = format!(
                    "HTTP/1.1 {status} X\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    body.len()
                );
                let _ = sock.write_all(head.as_bytes()).await;
                let _ = sock.write_all(&body).await;
                let _ = sock.shutdown().await;
            });
        }
    });
    format!("http://{addr}")
}

fn config(source: &str) -> Config {
    let example = std::fs::read_to_string(repo().join("config/example/qdash.toml")).unwrap();
    let head = &example[..example.find("[sources]").unwrap()];
    let apps =
        "# ---------------------------------------------------------------------------\n# Apps";
    let tail = &example[example.find(apps).unwrap()..];
    let text = format!("{head}[sources]\n{source}\n{tail}");
    qdash_config::load_str(&text, "t.toml")
        .unwrap_or_else(|p| panic!("{}", p.iter().map(|p| format!("{p}\n")).collect::<String>()))
        .config
}

#[derive(Clone, Copy)]
enum Mode {
    Feed,
    Native,
}

struct Rig {
    clock: Arc<FakeClock>,
    _hub: Hub,
    slot: SlotHandle<DuDinh>,
    answer: Answer,
}

impl Rig {
    async fn start(mode: Mode, status: u16, first: &str) -> Self {
        let body = if status == 200 {
            fixture(first)
        } else {
            Vec::new()
        };
        let answer = Arc::new(Mutex::new((status, body)));
        let base = serve(answer.clone()).await;
        let (source, url) = match mode {
            Mode::Feed => (
                r#"dudinh = { mode = "feed", url = "https://feeds.qhome.cloud/qhome-du-dinh.js" }"#,
                format!("{base}/qhome-du-dinh.js"),
            ),
            Mode::Native => (
                r#"dudinh = { mode = "native", url = "https://www.youtube.com/feeds/videos.xml?channel_id=UCKDEaSuvVRCaQ6VzwMoQuLQ" }"#,
                format!("{base}/feeds/videos.xml?channel_id={CHANNEL}"),
            ),
        };
        let clock = FakeClock::new(ts(NOW));
        let http = Http::with_roots(
            HttpOptions {
                allow_loopback_http: true,
                ..HttpOptions::default()
            },
            rustls::RootCertStore::empty(),
        );
        let hub = Hub::new(clock.clone(), http, Store::in_memory(), Zone::VIETNAM);
        let overrides = Overrides {
            urls: vec![("dudinh".into(), url)],
            never: Vec::new(),
        };
        let slots = sources::apply(&hub, &config(source), &overrides);
        let rig = Self {
            clock,
            _hub: hub,
            slot: slots.dudinh.unwrap(),
            answer,
        };
        rig.until(|s| s.checked_at.is_some()).await;
        rig
    }

    /// Waits until the job's last attempt meets `done` and the job sleeps.
    async fn until(&self, done: impl Fn(&qdash_data::hub::Snapshot<DuDinh>) -> bool) {
        for _ in 0..2000 {
            if done(&self.slot.snapshot()) && self.clock.sleepers() >= 1 {
                tokio::time::sleep(Duration::from_millis(10)).await;
                return;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        panic!("the dudinh job did not reach the expected state");
    }

    /// Serves `status` with `name` (empty for an error status) and lets
    /// the job run again; waits for an attempt that ends in `error`.
    async fn next(&self, status: u16, name: &str, error: Option<ErrorKind>) {
        let before = self.slot.snapshot().checked_at;
        *self.answer.lock().unwrap() = (
            status,
            if name.is_empty() {
                Vec::new()
            } else {
                fixture(name)
            },
        );
        self.clock.advance(Duration::from_secs(31 * 60));
        self.until(|s| s.checked_at != before && s.error == error)
            .await;
    }

    fn state_after(&self, secs: i64) -> State {
        self.slot
            .snapshot_at(ts(NOW) + SignedDuration::from_secs(secs))
            .state
    }
}

#[tokio::test]
async fn both_modes_hold_the_same_fresh_value() {
    let f = Rig::start(Mode::Feed, 200, "ok.js").await;
    let n = Rig::start(Mode::Native, 200, "ok.xml").await;
    for r in [&f, &n] {
        let s = r.slot.snapshot();
        assert_eq!(
            (s.state, s.error, s.as_of),
            (State::Fresh, None, Some(ts(NOW)))
        );
        let env = r.slot.envelope();
        assert_eq!(env.stale_after_s, Some(90 * 60));
        assert_eq!(env.expire_after_s, None);
    }
    assert_eq!(
        f.slot.snapshot().value.unwrap().json,
        n.slot.snapshot().value.unwrap().json
    );
    // An old video is still a good read: fresh, the age class says old.
    let r = Rig::start(Mode::Native, 200, "old.xml").await;
    assert_eq!(r.slot.snapshot().state, State::Fresh);
}

#[tokio::test]
async fn a_failed_read_keeps_the_last_video_stale_after_90_min_never_expired() {
    for mode in [Mode::Feed, Mode::Native] {
        let (ok, empty, bad) = match mode {
            Mode::Feed => ("ok.js", "empty.js", "bad.js"),
            Mode::Native => ("ok.xml", "empty.xml", "bad.xml"),
        };
        let r = Rig::start(mode, 200, ok).await;
        let held = r.slot.snapshot().value.unwrap().json.clone();
        // A 404, an empty feed, a broken one: the video stays, `as_of` too.
        r.next(404, "", Some(ErrorKind::Http)).await;
        r.next(200, empty, Some(ErrorKind::Invalid)).await;
        let bad_kind = match mode {
            Mode::Feed => ErrorKind::Invalid,
            Mode::Native => ErrorKind::Parse,
        };
        r.next(200, bad, Some(bad_kind)).await;
        let s = r.slot.snapshot();
        assert_eq!(s.as_of, Some(ts(NOW)));
        assert_eq!(s.value.unwrap().json, held);
        // 90 min after the last good read: fresh; one second later stale;
        // a year later still stale with its value (never expired).
        assert_eq!(r.state_after(90 * 60), State::Fresh);
        assert_eq!(r.state_after(90 * 60 + 1), State::Stale);
        let year = r
            .slot
            .snapshot_at(ts(NOW) + SignedDuration::from_hours(24 * 365));
        assert_eq!(year.state, State::Stale);
        assert!(year.value.is_some());
        // A good read again: fresh from that read.
        r.next(200, ok, None).await;
        let s = r.slot.snapshot();
        assert_eq!(s.state, State::Fresh);
        assert_eq!(s.as_of, Some(r.clock.now()));
        assert!(s.as_of > Some(ts(NOW)));
    }
}

#[tokio::test]
async fn never_a_good_read_is_empty() {
    for (mode, status, name, kind) in [
        (Mode::Feed, 404, "", ErrorKind::Http),
        (Mode::Feed, 200, "empty.js", ErrorKind::Invalid),
        (Mode::Feed, 200, "bad.js", ErrorKind::Invalid),
        (Mode::Native, 404, "", ErrorKind::Http),
        (Mode::Native, 200, "empty.xml", ErrorKind::Invalid),
        (Mode::Native, 200, "bad.xml", ErrorKind::Parse),
    ] {
        let r = Rig::start(mode, status, name).await;
        let s = r.slot.snapshot();
        assert!(s.value.is_none(), "{name}");
        assert_eq!((s.state, s.error), (State::Empty, Some(kind)), "{name}");
    }
}
