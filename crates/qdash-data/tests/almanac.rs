//! R1-03: the QMystic `lich-ngay` adapter. Fixture decoding (accepted only
//! with `ok`, the schema and today's date; partial answers; closed sets),
//! the cross-check with `qplat-astro`, and the job under a fake clock
//! against a local test server: ETag revalidation, expiry at local
//! midnight, retry steps, bad answers keeping the old value. No network.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use jiff::civil::Date;
use qdash_config::Config;
use qdash_data::clock::{Clock, FakeClock, Zone};
use qdash_data::http::{ErrorKind, Http, HttpOptions};
use qdash_data::hub::{Hub, SlotHandle};
use qdash_data::source::State;
use qdash_data::sources::almanac::{
    self, ACTIVITIES, Almanac, BRANCHES, DIRECTIONS, Element, Folk, GODS, NAP_AM, Quality, STEMS,
    TRUC, cross_check, decode,
};
use qdash_data::sources::{self, Overrides};
use qdash_data::store::Store;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// 10:12 at +07:00 on 2026-12-17, the fixtures' reference clock.
const NOW: &str = "2026-12-17T03:12:00Z";
const TAG: &str = "\"0123456789abcdef0123456789abcdef\"";
const MIN: u64 = 60;

fn ts(s: &str) -> Timestamp {
    s.parse().unwrap()
}

fn day(s: &str) -> Date {
    s.parse().unwrap()
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(repo().join("tests/fixtures/upstream/almanac").join(name)).unwrap()
}

fn fixture_json(name: &str) -> Value {
    serde_json::from_slice(&fixture(name)).unwrap()
}

fn bytes(v: &Value) -> Vec<u8> {
    serde_json::to_vec(v).unwrap()
}

/// `ok.json` with one change at a JSON pointer.
fn ok_with(pointer: &str, v: Value) -> Vec<u8> {
    let mut j = fixture_json("ok.json");
    *j.pointer_mut(pointer)
        .unwrap_or_else(|| panic!("{pointer}")) = v;
    bytes(&j)
}

/// A valid answer for 2026-12-18 (lunar 10/11, Bính Dần, Lư Trung Hỏa).
fn next_day() -> Vec<u8> {
    let mut j = fixture_json("ok.json");
    j["date"] = json!("2026-12-18");
    j["weekday"] = json!(5);
    j["lunar"]["day"] = json!(10);
    j["ganzhi"]["day"] = json!({ "han": "丙寅", "vi": "Bính Dần" });
    j["nap_am"] = json!({ "han": "爐中火", "vi": "Lư Trung Hỏa", "element": "Hỏa" });
    j["than"] = json!({ "han": "白虎", "vi": "Bạch Hổ", "hoang_dao": false });
    j["quality"] = json!({ "key": "hac-dao", "vi": "Hắc đạo" });
    j["ngay_mai"]["date"] = json!("2026-12-19");
    bytes(&j)
}

const TODAY: &str = "2026-12-17";

fn dec(body: &[u8]) -> Result<Almanac, ErrorKind> {
    decode(body, day(TODAY), Zone::VIETNAM).map_err(|e| e.kind())
}

// --- Decoding --------------------------------------------------------------

#[test]
fn ok_fixture_gives_stable_keys() {
    let a = dec(&fixture("ok.json")).unwrap();
    assert_eq!(a.date, day(TODAY));
    assert_eq!(
        (a.lunar.day, a.lunar.month, a.lunar.leap, a.lunar.year),
        (9, 11, false, 2026)
    );
    assert_eq!(
        (
            a.can_chi.day.as_str(),
            a.can_chi.month.as_str(),
            a.can_chi.year.as_str()
        ),
        ("at-suu", "canh-ty", "binh-ngo")
    );
    assert_eq!(a.quality, Quality::HoangDao);
    assert_eq!(a.god, "bao-quang");
    let truc = a.truc.as_ref().unwrap();
    assert_eq!((truc.key.as_str(), truc.good), ("tru", true));
    assert_eq!(
        (a.nap_am.as_str(), a.element),
        ("hai-trung-kim", Element::Kim)
    );
    let keys = |l: &Option<Vec<almanac::Activity>>| {
        l.as_ref()
            .unwrap()
            .iter()
            .map(|a| a.key.clone().unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        keys(&a.good_for),
        ["cung-te", "cau-phuc", "gap-ho-hang", "don-nha", "cat-toc"]
    );
    assert_eq!(keys(&a.avoid), ["dong-tho", "pha-tho", "an-tang"]);
    assert_eq!(a.good_for.as_ref().unwrap()[0].vi, "Cúng tế");
    assert_eq!(
        (
            a.directions.joy.as_str(),
            a.directions.wealth.as_str(),
            a.directions.fortune.as_str()
        ),
        ("tay-bac", "dong-bac", "dong-nam")
    );
    assert!(a.folk.is_empty() && a.alt.is_none());
    assert_eq!(a.tomorrow.date, day("2026-12-18"));
    assert_eq!(
        (a.tomorrow.god.as_str(), a.tomorrow.quality),
        ("bach-ho", Quality::HacDao)
    );
    assert!(a.note.starts_with("Theo "));
    assert!(!a.is_partial());
    // The stored value is the `/api/today` shape: keys, no Han, no solar term.
    let v = serde_json::to_value(&a).unwrap();
    assert_eq!(v["quality"], "hoang-dao");
    assert_eq!(v["element"], "kim");
    assert!(v.get("solar_term").is_none());
    assert!(!v.to_string().contains('寶'));
}

#[test]
fn partial_answer_is_valid_without_hop_and_ky() {
    let a = dec(&fixture("partial.json")).unwrap();
    assert!(a.is_partial());
    assert!(a.good_for.is_none() && a.avoid.is_none());
    assert_eq!(a.god, "bao-quang");
    // Null lists need the warning, and both lists null together.
    let mut j = fixture_json("partial.json");
    j["warnings"] = json!([]);
    assert_eq!(dec(&bytes(&j)), Err(ErrorKind::Invalid));
    assert_eq!(dec(&ok_with("/hop", Value::Null)), Err(ErrorKind::Invalid));
}

#[test]
fn only_ok_schema_and_today_are_accepted() {
    // Yesterday's answer (`old.json`) is never today's.
    assert_eq!(dec(&fixture("old.json")), Err(ErrorKind::Invalid));
    assert!(decode(&fixture("old.json"), day("2026-12-16"), Zone::VIETNAM).is_ok());
    // QMystic's error body is a failed attempt (`http`).
    assert_eq!(dec(&fixture("empty.json")), Err(ErrorKind::Http));
    // `bad.json`: lunar day 31, quality "tot", `hop` a string, direction 北.
    assert_eq!(dec(&fixture("bad.json")), Err(ErrorKind::Invalid));
    assert_eq!(dec(b"{\"ok\":tru"), Err(ErrorKind::Parse));
    assert_eq!(dec(b"<html>busy</html>"), Err(ErrorKind::Parse));
    for (pointer, v) in [
        ("/ok", json!("true")),
        ("/schema", json!("KHK_LICH_NGAY_V2")),
        ("/date", json!("2026-12-18")),
        ("/date", json!("17/12/2026")),
        ("/weekday", json!(3)),
        ("/utc_offset", json!(8.0)),
        ("/lunar/day", json!(0)),
        ("/lunar/month", json!(13)),
        ("/lunar/year", json!(2024)),
        ("/lunar/year_ganzhi", json!("丙丑")),
        ("/lunar/year_vi", json!("")),
        ("/ganzhi/day/han", json!("乙")),
        ("/ganzhi/month/han", json!("甲丑")),
        (
            "/nap_am",
            json!({ "han": "無名", "vi": "Vô Danh", "element": "Kim" }),
        ),
        ("/nap_am/element", json!("Mộc")),
        ("/truc/han", json!("開開")),
        ("/than/han", json!("龍")),
        ("/than/hoang_dao", json!(false)),
        ("/quality/key", json!("hac-dao")),
        ("/huong/tai_than/han", json!("北")),
        ("/folk", json!([{ "code": "SAT_CHU", "vi": "Sát chủ" }])),
        (
            "/folk",
            json!([{ "code": "TAM_NUONG", "vi": "x" }, { "code": "TAM_NUONG", "vi": "x" }]),
        ),
        ("/ky", json!(["Cúng tế"])),
        ("/ngay_mai/date", json!("2026-12-19")),
        ("/ngay_mai/quality/key", json!("hoang-dao")),
        ("/note", json!("")),
        ("/note", json!("x".repeat(301))),
        (
            "/alt",
            json!({ "month_branch": "丑", "truc": { "han": "建", "vi": "Kiến" } }),
        ),
    ] {
        assert_eq!(
            dec(&ok_with(pointer, v.clone())),
            Err(ErrorKind::Invalid),
            "{pointer} = {v}"
        );
    }
    let mut j = fixture_json("ok.json");
    j.as_object_mut().unwrap().remove("huong");
    assert_eq!(dec(&bytes(&j)), Err(ErrorKind::Invalid), "missing field");
}

#[test]
fn optional_parts_and_unknown_phrases() {
    // `truc` may be null; `alt` and folk days are read with keys.
    let mut j = fixture_json("ok.json");
    j["truc"] = Value::Null;
    j["folk"] = json!([{ "code": "NGUYET_KY", "vi": "Nguyệt Kỵ" }]);
    j["alt"] = json!({
        "month_branch": "丑",
        "truc": { "han": "閉", "vi": "Bế" },
        "than": { "han": "勾陳", "vi": "Câu Trần", "hoang_dao": false }
    });
    let a = dec(&bytes(&j)).unwrap();
    assert!(a.truc.is_none());
    assert_eq!(a.folk, [Folk::NguyetKy]);
    let alt = a.alt.unwrap();
    assert_eq!(
        (
            alt.month_branch.as_str(),
            alt.truc.as_str(),
            alt.god.as_str(),
            alt.quality
        ),
        ("suu", "be", "cau-tran", Quality::HacDao)
    );
    // A phrase QMystic added later: kept in Vietnamese, no key.
    let a = dec(&ok_with("/hop/1", json!("Đi chợ"))).unwrap();
    let hop = a.good_for.unwrap();
    assert_eq!(
        (hop[1].key.as_deref(), hop[1].vi.as_str()),
        (None, "Đi chợ")
    );
    // Without `ruleset.viec`, activities still map by their Vietnamese name.
    let mut j = fixture_json("ok.json");
    j.as_object_mut().unwrap().remove("ruleset");
    let a = dec(&bytes(&j)).unwrap();
    assert_eq!(a.avoid.unwrap()[2].key.as_deref(), Some("an-tang"));
}

#[test]
fn closed_sets_have_unique_ascii_kebab_keys() {
    fn check(set: &str, keys: Vec<&str>, size: usize) {
        assert_eq!(keys.len(), size, "{set}");
        let mut seen = std::collections::BTreeSet::new();
        for k in keys {
            assert!(
                !k.is_empty()
                    && k.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
                    && !k.starts_with('-')
                    && !k.ends_with('-'),
                "{set}: {k:?}"
            );
            assert!(seen.insert(k), "{set}: {k} twice");
        }
    }
    check("stems", STEMS.iter().map(|p| p.1).collect(), 10);
    check("branches", BRANCHES.iter().map(|p| p.1).collect(), 12);
    check("truc", TRUC.iter().map(|p| p.1).collect(), 12);
    check("gods", GODS.iter().map(|p| p.1).collect(), 12);
    assert_eq!(GODS.iter().filter(|g| g.2).count(), 6);
    check("directions", DIRECTIONS.iter().map(|p| p.1).collect(), 8);
    check("activities", ACTIVITIES.iter().map(|p| p.2).collect(), 26);
    check("nap am", NAP_AM.iter().map(|n| n.key).collect(), 30);
    // Every nạp âm name ends with its element.
    for n in NAP_AM {
        let word = match n.element {
            Element::Kim => "Kim",
            Element::Moc => "Mộc",
            Element::Thuy => "Thủy",
            Element::Hoa => "Hỏa",
            Element::Tho => "Thổ",
        };
        assert!(n.vi.ends_with(word), "{}", n.vi);
    }
}

// --- Cross-check -----------------------------------------------------------

#[test]
fn cross_check_agrees_on_the_fixtures_and_reports_differences() {
    let off = 7 * 60;
    assert_eq!(cross_check(&dec(&fixture("ok.json")).unwrap(), off), []);
    let old = decode(&fixture("old.json"), day("2026-12-16"), Zone::VIETNAM).unwrap();
    assert_eq!(cross_check(&old, off), []);
    let next = decode(&next_day(), day("2026-12-18"), Zone::VIETNAM).unwrap();
    assert_eq!(cross_check(&next, off), []);

    let a = dec(&ok_with("/lunar/day", json!(10))).unwrap();
    let m = cross_check(&a, off);
    assert_eq!(m.len(), 1);
    assert_eq!(
        (m[0].field, m[0].qmystic.as_str(), m[0].computed.as_str()),
        ("lunar", "10/11/2026", "9/11/2026")
    );
    assert_eq!(
        m[0].to_string(),
        "lunar: QMystic 10/11/2026, qplat-astro 9/11/2026"
    );
}

#[test]
fn month_and_year_can_chi_follow_the_solar_terms() {
    // The month changes at each sectional term and the year at Lập xuân
    // (4/2/2027), not at the lunar new year (6/2/2027).
    let base = dec(&fixture("ok.json")).unwrap();
    let at = |date: &str, month: &str, year: &str| {
        let mut a = base.clone();
        a.date = day(date);
        a.can_chi.month = month.into();
        a.can_chi.year = year.into();
        cross_check(&a, 7 * 60)
            .into_iter()
            .filter(|m| m.field == "can_chi.month" || m.field == "can_chi.year")
            .collect::<Vec<_>>()
    };
    assert_eq!(at("2027-01-02", "canh-ty", "binh-ngo"), []);
    assert_eq!(at("2027-01-10", "tan-suu", "binh-ngo"), []);
    assert_eq!(at("2027-02-05", "nham-dan", "dinh-mui"), []);
    let wrong = at("2027-02-05", "tan-suu", "binh-ngo");
    assert_eq!(wrong.len(), 2, "{wrong:?}");
}

// --- The job ---------------------------------------------------------------

/// What the test server answers.
#[derive(Clone)]
enum Answer {
    /// 200 with this body and [`TAG`]; 304 when the request carries it.
    Body(Vec<u8>),
    /// 200 with this body and no `ETag`, ignoring `If-None-Match`.
    Untagged(Vec<u8>),
    /// This status and body.
    Status(u16, Vec<u8>),
}

struct Server {
    url: String,
    answer: Arc<Mutex<Answer>>,
    seen: Arc<Mutex<Vec<String>>>,
}

impl Server {
    async fn start(first: Answer) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!(
            "http://{}/khk/api/lich-ngay",
            listener.local_addr().unwrap()
        );
        let answer = Arc::new(Mutex::new(first));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (a, log) = (answer.clone(), seen.clone());
        tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    return;
                };
                let (a, log) = (a.clone(), log.clone());
                tokio::spawn(async move {
                    let mut buf = Vec::new();
                    let mut chunk = [0u8; 1024];
                    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                        match sock.read(&mut chunk).await {
                            Ok(0) | Err(_) => return,
                            Ok(n) => buf.extend_from_slice(&chunk[..n]),
                        }
                    }
                    let head = String::from_utf8_lossy(&buf).to_lowercase();
                    let answer = a.lock().unwrap().clone();
                    let (status, etag, body) = match answer {
                        Answer::Body(_) if head.contains(&format!("if-none-match: {TAG}")) => {
                            (304, true, Vec::new())
                        }
                        Answer::Body(b) => (200, true, b),
                        Answer::Untagged(b) => (200, false, b),
                        Answer::Status(s, b) => (s, false, b),
                    };
                    log.lock().unwrap().push(head);
                    let mut out = format!(
                        "HTTP/1.1 {status} X\r\ncontent-length: {}\r\nconnection: close\r\n\
                         content-type: application/json; charset=utf-8\r\n",
                        body.len()
                    );
                    if etag {
                        out.push_str(&format!(
                            "etag: {TAG}\r\ncache-control: public, max-age=300\r\n"
                        ));
                    }
                    out.push_str("\r\n");
                    let _ = sock.write_all(out.as_bytes()).await;
                    let _ = sock.write_all(&body).await;
                    let _ = sock.shutdown().await;
                });
            }
        });
        Self { url, answer, seen }
    }

    fn set(&self, a: Answer) {
        *self.answer.lock().unwrap() = a;
    }

    fn requests(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }

    fn count(&self) -> usize {
        self.seen.lock().unwrap().len()
    }
}

/// The example config with only the almanac in `[sources]`.
fn config() -> Config {
    let example = std::fs::read_to_string(repo().join("config/example/qdash.toml")).unwrap();
    let head = &example[..example.find("[sources]").unwrap()];
    let apps =
        "# ---------------------------------------------------------------------------\n# Apps";
    let tail = &example[example.find(apps).unwrap()..];
    let text = format!(
        "{head}[sources]\nalmanac = {{ mode = \"native\", url = \"https://qhome.cloud/khk/api/lich-ngay\" }}\n\n{tail}"
    );
    qdash_config::load_str(&text, "t.toml")
        .unwrap_or_else(|p| panic!("{}", p.iter().map(|p| format!("{p}\n")).collect::<String>()))
        .config
}

struct Rig {
    clock: Arc<FakeClock>,
    _hub: Hub,
    slot: SlotHandle<Almanac>,
    server: Server,
}

async fn rig(first: Answer) -> Rig {
    let server = Server::start(first).await;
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
        urls: vec![(almanac::ID.into(), server.url.clone())],
        never: Vec::new(),
    };
    let slot = sources::apply(&hub, &config(), &overrides)
        .almanac
        .expect("almanac slot");
    let r = Rig {
        clock,
        _hub: hub,
        slot,
        server,
    };
    r.settle(1).await;
    r
}

impl Rig {
    /// Waits until `requests` were made, the attempt at the current clock
    /// time is recorded and the job sleeps.
    async fn settle(&self, requests: usize) {
        for _ in 0..3000 {
            let s = self.slot.snapshot();
            if self.server.count() >= requests
                && s.checked_at == Some(self.clock.now())
                && self.clock.sleepers() >= 1
            {
                tokio::task::yield_now().await;
                return;
            }
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        panic!(
            "job did not settle: {} requests, checked {:?}, now {}",
            self.server.count(),
            self.slot.snapshot().checked_at,
            self.clock.now()
        );
    }

    /// Asserts nothing happens before `wait`, then that one attempt is made at it.
    async fn next_after(&self, wait: Duration, label: &str) {
        let before = self.server.count();
        self.clock.advance(wait - Duration::from_secs(1));
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert_eq!(self.server.count(), before, "{label}: too early");
        self.clock.advance(Duration::from_secs(1));
        self.settle(before + 1).await;
    }

    fn date(&self) -> Option<Date> {
        self.slot.snapshot().value.map(|v| v.value.date)
    }
}

fn mins(n: u64) -> Duration {
    Duration::from_secs(n * MIN)
}

#[tokio::test]
async fn accepted_answer_expires_at_local_midnight_and_is_revalidated() {
    let r = rig(Answer::Body(fixture("ok.json"))).await;
    let s = r.slot.snapshot();
    assert_eq!(s.state, State::Fresh);
    assert_eq!(s.error, None);
    let held = s.value.unwrap();
    assert_eq!(held.value.date, day(TODAY));
    assert_eq!(held.as_of, ts(NOW));
    assert_eq!(held.expires_at, Some(ts("2026-12-17T17:00:00Z")));
    assert_eq!(held.etag.as_deref(), Some(TAG));
    assert!(!r.server.requests()[0].contains("if-none-match"));

    // The first complete answer of the day is confirmed one step later with
    // its ETag (304), then the check is hourly.
    r.next_after(mins(1), "confirm").await;
    assert!(r.server.requests()[1].contains(&format!("if-none-match: {TAG}")));
    let s = r.slot.snapshot();
    assert_eq!((s.state, s.error), (State::Fresh, None));
    assert_eq!(s.checked_at, Some(r.clock.now()));
    assert_eq!(s.as_of, Some(ts(NOW)), "a 304 keeps the value and its time");
    r.next_after(mins(60), "hourly").await;
    assert!(r.server.requests()[2].contains("if-none-match"));

    // Hourly until 23:13 local, then 00:00:05 wins over the hour.
    for _ in 0..12 {
        r.next_after(mins(60), "hourly").await;
    }
    assert_eq!(r.clock.now(), ts("2026-12-17T16:13:00Z"));
    let s = r.slot.snapshot_at(ts("2026-12-17T16:59:59Z"));
    assert_eq!(s.state, State::Fresh);
    // At 00:00 local yesterday's almanac is withheld, before any fetch.
    let s = r.slot.snapshot_at(ts("2026-12-17T17:00:00Z"));
    assert_eq!(s.state, State::Expired);
    assert!(s.value.is_none());

    // 00:00:05: QMystic still answers yesterday's day: rejected, never shown;
    // a plain GET (yesterday's ETag is not sent).
    r.next_after(mins(47) + Duration::from_secs(5), "00:00:05")
        .await;
    assert_eq!(r.clock.now(), ts("2026-12-17T17:00:05Z"));
    assert!(
        !r.server
            .requests()
            .last()
            .unwrap()
            .contains("if-none-match")
    );
    let s = r.slot.snapshot();
    assert_eq!(
        (s.state, s.error),
        (State::Expired, Some(ErrorKind::Invalid))
    );
    assert!(s.value.is_none());

    // One minute later today's answer arrives.
    r.server.set(Answer::Body(next_day()));
    r.next_after(mins(1), "retry 1").await;
    let s = r.slot.snapshot();
    assert_eq!((s.state, s.error), (State::Fresh, None));
    assert_eq!(r.date(), Some(day("2026-12-18")));
    assert_eq!(
        s.value.unwrap().expires_at,
        Some(ts("2026-12-18T17:00:00Z"))
    );
}

#[tokio::test]
async fn failures_retry_after_1_2_5_then_10_minutes() {
    let r = rig(Answer::Status(500, b"{\"ok\":false}".to_vec())).await;
    let s = r.slot.snapshot();
    assert_eq!((s.state, s.error), (State::Empty, Some(ErrorKind::Http)));
    for (wait, label) in [(1, "1"), (2, "2"), (5, "5"), (10, "10"), (10, "10 again")] {
        r.next_after(mins(wait), label).await;
    }
    assert_eq!(r.slot.snapshot().state, State::Empty);
    r.server.set(Answer::Body(fixture("ok.json")));
    r.next_after(mins(10), "recovered").await;
    assert_eq!(r.slot.snapshot().state, State::Fresh);

    // With today's answer held, failures use the same steps and keep it.
    r.next_after(mins(10), "confirm").await;
    r.server.set(Answer::Status(
        429,
        fixture("empty.json"), // QMystic's RATE_LIMIT body
    ));
    r.next_after(mins(60), "hourly").await;
    for wait in [1, 2, 5, 10] {
        r.next_after(mins(wait), "retry").await;
        let s = r.slot.snapshot();
        assert_eq!((s.state, s.error), (State::Fresh, Some(ErrorKind::Http)));
        assert_eq!(r.date(), Some(day(TODAY)));
    }
}

#[tokio::test]
async fn bad_answers_keep_the_old_value() {
    let r = rig(Answer::Body(fixture("ok.json"))).await;
    r.next_after(mins(1), "confirm").await;
    for (answer, kind) in [
        (Answer::Untagged(fixture("bad.json")), ErrorKind::Invalid),
        (Answer::Untagged(fixture("old.json")), ErrorKind::Invalid),
        (Answer::Untagged(fixture("empty.json")), ErrorKind::Http),
        (Answer::Untagged(b"not json".to_vec()), ErrorKind::Parse),
    ] {
        r.server.set(answer);
        // Past the wait, whatever it is (hourly, or a retry step).
        let before = r.server.count();
        r.clock.advance(mins(60));
        r.settle(before + 1).await;
        let s = r.slot.snapshot();
        assert_eq!((s.state, s.error), (State::Fresh, Some(kind)));
        assert_eq!(r.date(), Some(day(TODAY)));
        assert_eq!(s.as_of, Some(ts(NOW)));
    }
}

#[tokio::test]
async fn yesterday_alone_leaves_the_card_empty() {
    let r = rig(Answer::Body(fixture("old.json"))).await;
    let s = r.slot.snapshot();
    assert_eq!((s.state, s.error), (State::Empty, Some(ErrorKind::Invalid)));
    assert!(s.value.is_none());
    // A 304 to a request without If-None-Match confirms nothing.
    r.server.set(Answer::Status(304, Vec::new()));
    r.next_after(mins(1), "retry").await;
    let s = r.slot.snapshot();
    assert_eq!((s.state, s.error), (State::Empty, Some(ErrorKind::Http)));
}

#[tokio::test]
async fn partial_answer_is_shown_and_retried_on_the_short_steps() {
    let r = rig(Answer::Body(fixture("partial.json"))).await;
    let s = r.slot.snapshot();
    assert_eq!((s.state, s.error), (State::Fresh, None));
    assert!(s.value.unwrap().value.is_partial());
    // Partial again and again: 1, 2, 5, 10, 10 minutes (QMystic does not
    // keep a partial answer, so a plain GET each time is fine too).
    for wait in [1, 2, 5, 10, 10] {
        r.next_after(mins(wait), "partial").await;
        assert!(r.slot.snapshot().value.unwrap().value.is_partial());
    }
    // Then the full answer replaces it.
    r.server.set(Answer::Untagged(fixture("ok.json")));
    r.next_after(mins(10), "full").await;
    let v = r.slot.snapshot().value.unwrap();
    assert!(!v.value.is_partial());
    assert_eq!(v.value.good_for.as_ref().unwrap().len(), 5);
    // A partial answer never replaces today's complete one.
    r.server.set(Answer::Untagged(fixture("partial.json")));
    r.next_after(mins(10), "confirm").await;
    let s = r.slot.snapshot();
    assert_eq!(s.error, None);
    assert!(!s.value.unwrap().value.is_partial());
    // Settled: back to the hourly check.
    r.next_after(mins(60), "hourly").await;
}

#[tokio::test]
async fn qmystic_wins_over_the_cross_check() {
    let r = rig(Answer::Body(ok_with("/lunar/day", json!(10)))).await;
    let s = r.slot.snapshot();
    assert_eq!((s.state, s.error), (State::Fresh, None));
    assert_eq!(s.value.unwrap().value.lunar.day, 10);
}
