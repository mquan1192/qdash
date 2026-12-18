//! The news adapter (R1-08) against the `news` fixtures of
//! `tests/fixtures/upstream/`: item checks and list rules without a
//! network, then the whole adapter through the hub against a loopback
//! server (fresh, stale, expired, kept-old, empty).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use qdash_config::Config;
use qdash_data::clock::{Clock, FakeClock, Zone};
use qdash_data::http::{ErrorKind, Http, HttpOptions};
use qdash_data::hub::{Hub, Limits, Part, SlotHandle};
use qdash_data::source::{State, parse_feed_file};
use qdash_data::sources::news::{self, MAX_TITLE, News, decode};
use qdash_data::sources::{self, Overrides};
use qdash_data::store::Store;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const NOW: &str = "2026-12-17T03:12:00Z";

fn ts(s: &str) -> Timestamp {
    s.parse().unwrap()
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(repo().join("tests/fixtures/upstream/news").join(name)).unwrap()
}

fn json_of(name: &str) -> Value {
    parse_feed_file(&fixture(name), news::GLOBAL).unwrap()
}

/// `ok.js` with `edit` applied, decoded at the test clock.
fn decoded(edit: impl FnOnce(&mut Value)) -> Result<News, ErrorKind> {
    let mut v = json_of("ok.js");
    edit(&mut v);
    decode(v, ts(NOW)).map(|f| f.value).map_err(|e| e.kind())
}

fn item(title: &str, url: &str, category: &str) -> Value {
    json!({ "title": title, "url": url, "source": "Mẫu", "category": category, "publishedAt": "" })
}

/// A file with exactly these items.
fn file(items: Vec<Value>) -> Value {
    json!({ "updatedAt": "2026-12-17T03:01:07.512331+00:00", "items": items })
}

/// `n` good items of a category, titles `t0`, `t1`, ...
fn good(category: &str, n: usize) -> Vec<Value> {
    (0..n)
        .map(|i| {
            item(
                &format!("t{i}"),
                &format!("https://a.example/{i}"),
                category,
            )
        })
        .collect()
}

fn both(d: usize, w: usize) -> Value {
    let mut v = good("Trong nước", d);
    v.extend(good("Thế giới", w));
    file(v)
}

fn run(v: Value) -> Result<News, ErrorKind> {
    decode(v, ts(NOW)).map(|f| f.value).map_err(|e| e.kind())
}

struct Capture(Mutex<Vec<String>>);

impl log::Log for Capture {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }
    fn log(&self, r: &log::Record<'_>) {
        self.0.lock().unwrap().push(r.args().to_string());
    }
    fn flush(&self) {}
}

static LOG: Capture = Capture(Mutex::new(Vec::new()));

#[test]
fn ok_fixture_gives_two_lists_of_fifteen() {
    let f = decode(json_of("ok.js"), ts(NOW)).unwrap();
    // `as_of` is `updatedAt` (microseconds and a numeric offset parsed).
    assert_eq!(f.as_of, ts("2026-12-17T03:01:07.512331Z"));
    let n = f.value;
    assert_eq!((n.domestic.len(), n.world.len()), (15, 15));
    assert!(!news::is_empty(&n));
    let first = &n.domestic[0];
    assert_eq!(first.source, "CafeF");
    assert_eq!(
        first.url,
        "https://news.google.com/rss/articles/CBMiqdashFixture01?oc=5"
    );
    assert_eq!(first.published_at, Some(ts("2026-12-17T02:55:00Z")));
    // Order within a list is the feed's; the two lists do not mix.
    assert!(
        n.domestic
            .iter()
            .all(|i| i.title.starts_with("Tiêu đề mẫu"))
    );
    assert!(n.world.iter().all(|i| i.title.starts_with("Tin thế giới")));
    // One item has `publishedAt` `""`: kept, without a time.
    assert_eq!(
        n.domestic
            .iter()
            .filter(|i| i.published_at.is_none())
            .count(),
        1
    );
}

#[test]
fn a_script_closing_title_survives_as_text() {
    let n = decode(json_of("ok.js"), ts(NOW)).unwrap().value;
    let t = n
        .domestic
        .iter()
        .find(|i| i.title.contains("</script>"))
        .unwrap();
    assert!(t.title.contains("</script><b>thẻ HTML</b>"));
    let amp = n.domestic.iter().find(|i| i.title.contains('&')).unwrap();
    assert!(amp.title.contains("\"mẫu\""));
    // Stored and served as JSON, the text is the same text.
    let back: News = serde_json::from_str(&serde_json::to_string(&n).unwrap()).unwrap();
    assert_eq!(back, n);
}

#[test]
fn bad_fixture_drops_items_then_rejects_the_update() {
    // Each list is left with fewer than three valid items.
    assert_eq!(run(json_of("bad.js")).unwrap_err(), ErrorKind::Invalid);
}

#[test]
fn empty_fixture_is_rejected() {
    assert_eq!(run(json_of("empty.js")).unwrap_err(), ErrorKind::Invalid);
}

#[test]
fn old_fixture_decodes_age_is_the_states_business() {
    let f = decode(json_of("old.js"), ts(NOW)).unwrap();
    assert_eq!(f.as_of, ts("2026-12-16T23:40:00.100000Z"));
}

#[test]
fn fewer_than_three_in_a_category_fails_the_update() {
    assert!(run(both(3, 3)).is_ok());
    assert_eq!(run(both(2, 3)).unwrap_err(), ErrorKind::Invalid);
    assert_eq!(run(both(3, 2)).unwrap_err(), ErrorKind::Invalid);
    assert_eq!(run(both(0, 0)).unwrap_err(), ErrorKind::Invalid);
    assert_eq!(run(both(15, 0)).unwrap_err(), ErrorKind::Invalid);
    // Dropped items do not count towards the three.
    let mut v = both(3, 3);
    v["items"][0]["url"] = json!("ftp://a.example/x");
    assert_eq!(run(v).unwrap_err(), ErrorKind::Invalid);
}

#[test]
fn lists_are_cut_to_fifteen_in_feed_order() {
    let n = run(both(20, 17)).unwrap();
    assert_eq!((n.domestic.len(), n.world.len()), (15, 15));
    assert_eq!(n.domestic[14].title, "t14");
}

#[test]
fn only_http_and_https_links_with_a_host_stay() {
    let ok = [
        "https://vnexpress.net/tin.html",
        "http://a.example/x",
        "HTTPS://A.example/x",
        "https://a.example:8443/x?q=1#f",
        "https://a.example",
        "https://a.example?x=1",
        "https://[2001:db8::1]:8443/x",
        "https://news.google.com/rss/articles/CBMi?oc=5",
    ];
    let no = [
        "javascript:alert(1)",
        "JavaScript://a.example/%0aalert(1)",
        "data:text/html,x",
        "ftp://a.example/x",
        "file:///etc/hosts",
        "//a.example/x",
        "/x",
        "a.example/x",
        "https://",
        "https:///x",
        "https://:80/x",
        "https://u@/x",
        // R1-21 m2: forms whose real host is not the one shown.
        "https://vnexpress.net@evil.example/a",
        "https://user:pass@vnexpress.net/a",
        "https://evil.example\\@vnexpress.net/a",
        "https://vnexpress.net\\a",
        "https://vnéxpress.net/a",
        "https://vnexpress.net%2eevil.example/a",
        "https://[]/a",
        "https://a.example/a b",
        "https://a.example/\n",
        "",
    ];
    for u in ok {
        let mut items = good("Thế giới", 3);
        items.push(item("probe", u, "Trong nước"));
        items.extend(good("Trong nước", 3));
        let n = run(file(items)).unwrap();
        assert!(n.domestic.iter().any(|i| i.title == "probe"), "{u} dropped");
    }
    for u in no {
        let mut items = good("Thế giới", 3);
        items.push(item("probe", u, "Trong nước"));
        items.extend(good("Trong nước", 3));
        let n = run(file(items)).unwrap();
        assert!(n.domestic.iter().all(|i| i.title != "probe"), "{u} kept");
    }
    let long = format!("https://a.example/{}", "x".repeat(2100));
    let mut items = both(3, 3)["items"].as_array().unwrap().clone();
    items.push(item("probe", &long, "Trong nước"));
    let n = run(file(items)).unwrap();
    assert!(n.domestic.iter().all(|i| i.title != "probe"));
}

#[test]
fn titles_are_trimmed_cleaned_and_capped() {
    let probe = |title: &str| {
        let mut items = both(3, 3)["items"].as_array().unwrap().clone();
        items.push(item(title, "https://a.example/p", "Trong nước"));
        run(file(items)).unwrap().domestic.pop().unwrap().title
    };
    assert_eq!(probe("  hai   bên \t\n giữa  "), "hai bên giữa");
    assert_eq!(probe("a\u{0}b\u{7}c\u{1b}[31md\u{7f}"), "abc[31md");
    assert_eq!(probe("a\u{85}b\u{202e}c\u{200b}d\u{feff}"), "a bcd");
    // Markup and quotes are text: nothing is escaped or removed.
    assert_eq!(
        probe("</script><b>x</b> & \"y\" 'z'"),
        "</script><b>x</b> & \"y\" 'z'"
    );
    // Capped at MAX_TITLE characters, not bytes, and marked.
    let long = "ế".repeat(MAX_TITLE + 50);
    let t = probe(&long);
    assert_eq!(t.chars().count(), MAX_TITLE);
    assert!(t.ends_with('…'));
    let exact = "ế".repeat(MAX_TITLE);
    assert_eq!(probe(&exact), exact);
    // Nothing left after cleaning: the item is dropped.
    let mut items = both(3, 3)["items"].as_array().unwrap().clone();
    items.push(item(" \u{0}\t ", "https://a.example/p", "Trong nước"));
    assert_eq!(run(file(items)).unwrap().domestic.len(), 3);
}

#[test]
fn the_publisher_is_cleaned_and_capped_and_must_not_be_empty() {
    let mut items = both(3, 3)["items"].as_array().unwrap().clone();
    let mut a = item("a", "https://a.example/a", "Trong nước");
    a["source"] = json!(format!("  {}  ", "S".repeat(60)));
    let mut b = item("b", "https://a.example/b", "Trong nước");
    b["source"] = json!("  ");
    let mut c = item("c", "https://a.example/c", "Trong nước");
    c["source"] = json!(7);
    items.extend([a, b, c]);
    let n = run(file(items)).unwrap();
    assert_eq!(n.domestic.len(), 4);
    let a = n.domestic.last().unwrap();
    assert_eq!(a.title, "a");
    assert_eq!(a.source.chars().count(), 40);
}

#[test]
fn wrong_types_and_times_drop_the_item_alone() {
    type Break = fn(&mut Value);
    let cases: [(&str, Break); 9] = [
        ("title number", |v| v["title"] = json!(12345)),
        ("title missing", |v| {
            v.as_object_mut().unwrap().remove("title");
        }),
        ("url null", |v| v["url"] = json!(null)),
        ("source missing", |v| {
            v.as_object_mut().unwrap().remove("source");
        }),
        ("time garbage", |v| v["publishedAt"] = json!("not-a-date")),
        ("time number", |v| v["publishedAt"] = json!(1_765_000_000)),
        ("time missing", |v| {
            v.as_object_mut().unwrap().remove("publishedAt");
        }),
        ("item is a string", |v| *v = json!("x")),
        ("category number", |v| v["category"] = json!(1)),
    ];
    for (name, break_it) in cases {
        let mut probe = item("probe", "https://a.example/p", "Trong nước");
        break_it(&mut probe);
        let mut items = both(3, 3)["items"].as_array().unwrap().clone();
        items.push(probe);
        let n = run(file(items)).unwrap_or_else(|e| panic!("{name}: rejected {e:?}"));
        assert_eq!((n.domestic.len(), n.world.len()), (3, 3), "{name}");
    }
    // Offsets are accepted and normalised to UTC.
    let mut items = both(3, 3)["items"].as_array().unwrap().clone();
    let mut t = item("probe", "https://a.example/p", "Trong nước");
    t["publishedAt"] = json!("2026-12-17T09:55:00.250000+07:00");
    items.push(t);
    let n = run(file(items)).unwrap();
    assert_eq!(
        n.domestic.last().unwrap().published_at,
        Some(ts("2026-12-17T02:55:00.250Z"))
    );
}

#[test]
fn the_envelope_is_checked() {
    for edit in [
        (|v: &mut Value| *v = json!([])) as fn(&mut Value),
        |v| *v = json!(null),
        |v| {
            v.as_object_mut().unwrap().remove("updatedAt");
        },
        |v| v["updatedAt"] = json!("yesterday"),
        |v| v["updatedAt"] = json!(5),
        |v| {
            v.as_object_mut().unwrap().remove("items");
        },
        |v| v["items"] = json!("none"),
        // More than 5 min ahead of the test clock.
        |v| v["updatedAt"] = json!("2026-12-17T10:17:01.000000+07:00"),
    ] {
        assert_eq!(decoded(edit).unwrap_err(), ErrorKind::Invalid);
    }
    // Up to 5 min ahead is clock skew.
    assert!(decoded(|v| v["updatedAt"] = json!("2026-12-17T10:17:00.000000+07:00")).is_ok());
}

#[test]
fn an_unknown_category_is_dropped_and_logged_once() {
    log::set_logger(&LOG).unwrap();
    log::set_max_level(log::LevelFilter::Warn);
    let mut items = both(3, 3)["items"].as_array().unwrap().clone();
    for i in 0..4 {
        items.push(item(&format!("x{i}"), "https://a.example/x", "Kinh tế mẫu"));
    }
    items.push(item("y", "https://a.example/y", "Thể thao mẫu"));
    for _ in 0..3 {
        let n = run(file(items.clone())).unwrap();
        assert_eq!((n.domestic.len(), n.world.len()), (3, 3));
    }
    let lines = LOG.0.lock().unwrap().clone();
    let count = |name: &str| lines.iter().filter(|l| l.contains(name)).count();
    assert_eq!(count("Kinh tế mẫu"), 1, "{lines:?}");
    assert_eq!(count("Thể thao mẫu"), 1, "{lines:?}");
}

// ---------------------------------------------------------------------------
// The whole adapter through the hub, against a loopback server.
// ---------------------------------------------------------------------------

/// Serves whatever `body` holds, as a 200.
async fn serve(body: Arc<Mutex<Vec<u8>>>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!(
        "http://{}/qhome-news-index.js",
        listener.local_addr().unwrap()
    );
    tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                return;
            };
            let body = body.lock().unwrap().clone();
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
                    "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    body.len()
                );
                let _ = sock.write_all(head.as_bytes()).await;
                let _ = sock.write_all(&body).await;
                let _ = sock.shutdown().await;
            });
        }
    });
    url
}

fn config() -> Config {
    let example = std::fs::read_to_string(repo().join("config/example/qdash.toml")).unwrap();
    let head = &example[..example.find("[sources]").unwrap()];
    let apps =
        "# ---------------------------------------------------------------------------\n# Apps";
    let tail = &example[example.find(apps).unwrap()..];
    let sources =
        r#"news = { mode = "feed", url = "https://feeds.qhome.cloud/qhome-news-index.js" }"#;
    let text = format!("{head}[sources]\n{sources}\n{tail}");
    qdash_config::load_str(&text, "t.toml")
        .unwrap_or_else(|p| panic!("{}", p.iter().map(|p| format!("{p}\n")).collect::<String>()))
        .config
}

struct Rig {
    clock: Arc<FakeClock>,
    _hub: Hub,
    slot: SlotHandle<News>,
    body: Arc<Mutex<Vec<u8>>>,
}

impl Rig {
    async fn start(first: &str) -> Self {
        let body = Arc::new(Mutex::new(fixture(first)));
        let url = serve(body.clone()).await;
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
            urls: vec![("news".into(), url)],
            never: Vec::new(),
        };
        let slots = sources::apply(&hub, &config(), &overrides);
        let slot = slots.news.unwrap();
        let rig = Self {
            clock,
            _hub: hub,
            slot,
            body,
        };
        rig.first_attempt().await;
        rig
    }

    /// Waits until the first attempt finished (good or failed) and the job
    /// is asleep until its next one.
    async fn first_attempt(&self) {
        for _ in 0..2000 {
            let s = self.slot.snapshot();
            if (s.checked_at.is_some() || s.error.is_some()) && self.clock.sleepers() >= 1 {
                tokio::time::sleep(Duration::from_millis(10)).await;
                return;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        panic!("the news job did not finish its first attempt");
    }

    fn state_at(&self, now: Timestamp) -> State {
        self.slot.snapshot_at(now).state
    }
}
#[tokio::test]
async fn ok_is_fresh_old_is_stale_and_ages_follow_updated_at() {
    let r = Rig::start("ok.js").await;
    assert_eq!(r.state_at(r.clock.now()), State::Fresh);
    let now = r.clock.now();
    let snap = r.slot.snapshot_at(now);
    let env = snap.envelope();
    assert_eq!(env.as_of.as_deref(), Some("2026-12-17T03:01:07Z"));
    assert_eq!(env.stale_after_s, Some(90 * 60));
    assert_eq!(env.expire_after_s, Some(24 * 3600));
    // The lists share the file's limits.
    let list = snap.part(now, Limits::of(&snap.policy), |v: &News| {
        Some(Part::of(&news::List { items: &v.domestic }, None))
    });
    assert_eq!(list.state, State::Fresh);
    assert!(list.value.is_some());

    // 3 h 32 min old: stale, still shown.
    let r = Rig::start("old.js").await;
    assert_eq!(r.state_at(r.clock.now()), State::Stale);
    assert!(r.slot.snapshot().value.is_some());
}

#[tokio::test]
async fn boundaries_of_90_minutes_and_24_hours() {
    let r = Rig::start("ok.js").await;
    // Ages count whole seconds from `updatedAt` (03:01:07.51).
    let at = |t: &str| r.state_at(ts(t));
    assert_eq!(at("2026-12-17T04:31:07Z"), State::Fresh);
    assert_eq!(at("2026-12-17T04:31:09Z"), State::Stale);
    assert_eq!(at("2026-12-18T03:01:07Z"), State::Stale);
    assert_eq!(at("2026-12-18T03:01:09Z"), State::Expired);
}

#[tokio::test]
async fn a_bad_read_keeps_the_old_value_and_an_empty_file_is_rejected() {
    let r = Rig::start("ok.js").await;
    assert_eq!(r.state_at(r.clock.now()), State::Fresh);
    let before = r.slot.snapshot().value.unwrap().json.clone();

    for next in ["bad.js", "empty.js"] {
        *r.body.lock().unwrap() = fixture(next);
        r.clock.advance(Duration::from_secs(11 * 60));
        let mut seen = None;
        for _ in 0..2000 {
            let s = r.slot.snapshot();
            if s.error == Some(ErrorKind::Invalid) {
                seen = Some(s);
                break;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let s = seen.unwrap_or_else(|| panic!("{next} was never rejected"));
        assert_eq!(s.as_of, Some(ts("2026-12-17T03:01:07.512331Z")), "{next}");
        assert_eq!(s.value.unwrap().json, before, "{next}");
        // Let the job go back to sleep before the next round.
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    // As the first answer there is nothing to show: `empty`.
    for first in ["empty.js", "bad.js"] {
        let r = Rig::start(first).await;
        let s = r.slot.snapshot();
        assert!(s.value.is_none(), "{first}");
        assert_eq!(s.state, State::Empty, "{first}");
        assert_eq!(s.error, Some(ErrorKind::Invalid), "{first}");
    }
}
