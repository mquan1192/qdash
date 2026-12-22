//! R1-04: the ICS reader, the `holidays` adapter (checks, never stale by
//! age, the 7-day log line, end to end through the hub over loopback
//! `http://`), the countdown and the month grid's holiday ids. No network.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use jiff::civil::{Date, date};
use qdash_config::Config;
use qdash_data::clock::{Clock, FakeClock, Zone};
use qdash_data::http::{ErrorKind, Http, HttpOptions};
use qdash_data::hub::Hub;
use qdash_data::ics;
use qdash_data::source::{Policy, State};
use qdash_data::sources::holidays::{self, From, Holidays, Kind, QUIET, Watch};
use qdash_data::sources::{self, Overrides, occasions};
use qdash_data::store::Store;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const NOW: &str = "2026-12-17T03:12:00Z";
const TODAY: Date = date(2026, 12, 17);

fn ts(s: &str) -> Timestamp {
    s.parse().unwrap()
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(repo().join("tests/fixtures/upstream/holidays").join(name)).unwrap()
}

fn ok() -> Holidays {
    holidays::decode(&fixture("ok.ics"), TODAY)
        .unwrap()
        .holidays
}

/// A calendar around `events` (CRLF).
fn cal(events: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//t//VI\r\n{}END:VCALENDAR\r\n",
        events.replace('\n', "\r\n")
    )
}

fn event(uid: &str, start: &str, end: &str, summary: &str, category: &str) -> String {
    format!(
        "BEGIN:VEVENT\nUID:{uid}\nDTSTART;VALUE=DATE:{start}\nDTEND;VALUE=DATE:{end}\nSUMMARY:{summary}\nCATEGORIES:{category}\nEND:VEVENT\n"
    )
}

// --- ICS reader -------------------------------------------------------------

#[test]
fn ok_fixture_reads_every_event_with_unfolding_and_escapes() {
    let d = holidays::decode(&fixture("ok.ics"), TODAY).unwrap();
    assert_eq!(d.dropped, 0);
    assert!(d.unknown_categories.is_empty());
    let ev = &d.holidays.events;
    assert_eq!(ev.len(), 14);
    assert!(ev.windows(2).all(|w| w[0].start <= w[1].start), "by start");
    let tet = ev.iter().find(|e| e.id == "tet-nguyen-dan-mung-1").unwrap();
    assert_eq!((tet.start, tet.end), (date(2027, 2, 6), date(2027, 2, 6)));
    assert_eq!(tet.kind, Kind::DayOff);
    assert_eq!(tet.name, "Tết Nguyên Đán (Mùng 1)");
    // The 7-day range: DTEND is exclusive, `end` inclusive.
    let off = ev.iter().find(|e| e.id == "nghi-tet-nguyen-dan").unwrap();
    assert_eq!((off.start, off.end), (date(2027, 2, 4), date(2027, 2, 10)));
    // Folded over two lines, with `\,` and `\;`.
    let long = ev
        .iter()
        .find(|e| e.id == "nghi-bu-mau-thu-dong-dai")
        .unwrap();
    assert_eq!(
        long.name,
        "Nghỉ bù (mẫu thử): dòng tiêu đề rất dài, có dấu phẩy, dấu chấm phẩy; để kiểm tra việc nối dòng gập"
    );
    let kinds = |k| ev.iter().filter(|e| e.kind == k).count();
    assert_eq!(kinds(Kind::Lunar), 3);
    assert_eq!(kinds(Kind::Other), 0);
}

#[test]
fn lf_lines_and_folds_inside_a_character_read_the_same() {
    let crlf = fixture("ok.ics");
    let lf = String::from_utf8(crlf.clone())
        .unwrap()
        .replace("\r\n", "\n");
    assert_eq!(
        ics::parse(&crlf).unwrap(),
        ics::parse(lf.as_bytes()).unwrap()
    );
    // RFC 5545 folds at octets: a fold may split a UTF-8 character.
    let summary = "Tết";
    let bytes = summary.as_bytes();
    let mut body = cal(&event(
        "20270101-x@h",
        "20270101",
        "20270102",
        "@@",
        "Nghỉ lễ",
    ))
    .into_bytes();
    let at = body.windows(2).position(|w| w == b"@@").unwrap();
    let mut folded = bytes[..2].to_vec(); // "T" and the first byte of "ế"
    folded.extend_from_slice(b"\r\n ");
    folded.extend_from_slice(&bytes[2..]);
    body.splice(at..at + 2, folded);
    let c = ics::parse(&body).unwrap();
    assert_eq!(c.events[0].summary, "Tết");
}

#[test]
fn not_a_calendar_is_a_parse_error() {
    for (name, body) in [
        ("bad.ics", fixture("bad.ics")),
        ("empty body", Vec::new()),
        ("json", b"{\"events\":[]}".to_vec()),
        (
            "cut short",
            b"BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:a".to_vec(),
        ),
        (
            "version 1",
            b"BEGIN:VCALENDAR\r\nVERSION:1.0\r\nEND:VCALENDAR\r\n".to_vec(),
        ),
        (
            "unbalanced",
            b"BEGIN:VCALENDAR\r\nVERSION:2.0\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n".to_vec(),
        ),
        ("not utf-8", b"BEGIN:VCALENDAR\r\nX:\xff\r\n".to_vec()),
    ] {
        let err = holidays::decode(&body, TODAY).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Parse, "{name}: {err}");
    }
}

#[test]
fn timed_events_are_skipped_and_all_day_forms_read() {
    let body = cal(concat!(
        "BEGIN:VEVENT\nUID:20270102-timed@h\nDTSTART:20270102T090000Z\nDTEND:20270102T100000Z\nSUMMARY:Họp\nEND:VEVENT\n",
        "BEGIN:VEVENT\nUID:20270103-no-end@h\nDTSTART;VALUE=DATE:20270103\nSUMMARY:Một ngày\nCATEGORIES:Kỷ niệm\n",
        "BEGIN:VALARM\nSUMMARY:not the event's\nEND:VALARM\nEND:VEVENT\n",
        "BEGIN:VEVENT\nUID:20270104-duration@h\nDTSTART;VALUE=DATE:20270104\nDURATION:P3D\nSUMMARY:Ba ngày\nCATEGORIES:Nghỉ lễ,Khác\nEND:VEVENT\n",
        "BEGIN:VEVENT\nUID:20270105-no-summary@h\nDTSTART;VALUE=DATE:20270105\nEND:VEVENT\n",
    ));
    let c = ics::parse(body.as_bytes()).unwrap();
    assert_eq!(c.skipped, 2, "timed and summary-less events");
    assert_eq!(c.events.len(), 2);
    assert_eq!(c.events[0].summary, "Một ngày");
    assert_eq!(c.events[0].end, date(2027, 1, 4));
    assert_eq!(c.events[1].end, date(2027, 1, 7));
    assert_eq!(c.events[1].categories, ["Nghỉ lễ", "Khác"]);
    let h = holidays::decode(body.as_bytes(), TODAY).unwrap();
    assert_eq!(h.dropped, 2);
    assert_eq!(h.holidays.events[1].kind, Kind::DayOff);
    assert_eq!(h.holidays.events[1].end, date(2027, 1, 6));
}

#[test]
fn checks_drop_bad_events_and_keep_unknown_categories_as_other() {
    let long = "x".repeat(201);
    let body = cal(&[
        event(
            "20270101-tet-duong-lich@h",
            "20270101",
            "20270102",
            "Tết Dương lịch",
            "Nghỉ lễ",
        ),
        // Same UID again.
        event(
            "20270101-tet-duong-lich@h",
            "20270101",
            "20270102",
            "Lần hai",
            "Nghỉ lễ",
        ),
        event(
            "20270102-Bad_Slug@h",
            "20270102",
            "20270103",
            "x",
            "Nghỉ lễ",
        ),
        event("no-date-prefix@h", "20270102", "20270103", "x", "Nghỉ lễ"),
        event("20270103-no-host", "20270103", "20270104", "x", "Nghỉ lễ"),
        event(
            "20270104-too-long@h",
            "20270104",
            "20270120",
            "x",
            "Nghỉ lễ",
        ),
        event(
            "20270105-backwards@h",
            "20270105",
            "20270105",
            "x",
            "Nghỉ lễ",
        ),
        event("19990105-old@h", "19990105", "19990106", "x", "Nghỉ lễ"),
        event("20270106-blank@h", "20270106", "20270107", "  ", "Nghỉ lễ"),
        event("20270107-wordy@h", "20270107", "20270108", &long, "Nghỉ lễ"),
        event(
            "20270108-odd@h",
            "20270108",
            "20270123",
            "Lạ  thường",
            "Lễ hội",
        ),
    ]
    .concat());
    let d = holidays::decode(body.as_bytes(), TODAY).unwrap();
    let ids: Vec<&str> = d.holidays.events.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["tet-duong-lich", "odd"]);
    assert_eq!(d.holidays.events[0].name, "Tết Dương lịch");
    assert_eq!(d.dropped, 9);
    // 15 days is the longest span accepted.
    assert_eq!(d.holidays.events[1].end, date(2027, 1, 22));
    assert_eq!(d.holidays.events[1].kind, Kind::Other);
    assert_eq!(d.holidays.events[1].name, "Lạ thường");
    assert_eq!(d.unknown_categories, ["Lễ hội"]);
}

/// R1-21 m1: a hostile file cannot make the "log once" names large.
#[test]
fn unknown_categories_are_cut_and_capped() {
    let huge = "é".repeat(100_000);
    let many: Vec<String> = (0..40).map(|i| format!("Loại {i:02}")).collect();
    let mut cats = vec![huge.clone()];
    cats.extend(many);
    let body = cal(&[event(
        "20270101-tet-duong-lich@h",
        "20270101",
        "20270102",
        "Tết Dương lịch",
        &cats.join(","),
    )]
    .concat());
    let d = holidays::decode(body.as_bytes(), TODAY).unwrap();
    assert_eq!(d.unknown_categories.len(), 32);
    assert!(d.unknown_categories.iter().all(|c| c.chars().count() <= 40));
    assert!(d.unknown_categories.contains(&"é".repeat(40)));
}

#[test]
fn old_and_empty_calendars_are_failed_updates() {
    for name in ["old.ics", "empty.ics"] {
        let err = holidays::decode(&fixture(name), TODAY).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Invalid, "{name}");
    }
    // The 400-day horizon: an event 400 days ahead counts, 401 does not.
    let at = |s: &str| cal(&event("20280121-x@h", s, "20280301", "x", "Kỷ niệm"));
    let e400 = TODAY.checked_add(jiff::Span::new().days(400)).unwrap();
    let e401 = e400.tomorrow().unwrap();
    let ymd = |d: Date| d.strftime("%Y%m%d").to_string();
    let body = |d: Date| at(&ymd(d)).replace("20280301", &ymd(d.tomorrow().unwrap()));
    assert!(holidays::decode(body(e400).as_bytes(), TODAY).is_ok());
    assert!(holidays::decode(body(e401).as_bytes(), TODAY).is_err());
    // A range that started yesterday and still runs counts.
    let running = cal(&event(
        "20261216-x@h",
        "20261216",
        "20261219",
        "x",
        "Nghỉ lễ",
    ));
    assert!(holidays::decode(running.as_bytes(), TODAY).is_ok());
}

// --- names, grid ids, countdown -------------------------------------------

#[test]
fn english_names_by_slug_and_vietnamese_fallback() {
    assert_eq!(
        holidays::english("tet-nguyen-dan-mung-1"),
        Some("Tết (Lunar New Year)")
    );
    assert_eq!(holidays::english("quoc-khanh"), Some("National Day"));
    for hand_kept in [
        "nghi-tet-nguyen-dan",
        "nghi-bu-gio-to-hung-vuong",
        "nghi-le-quoc-khanh",
        "nghi-bu-quoc-te-lao-dong",
    ] {
        assert_eq!(holidays::english(hand_kept), None, "{hand_kept}");
    }
    let up = holidays::upcoming(Some(&ok()), &[], date(2027, 2, 4), 1);
    assert_eq!(up[0].id, "nghi-tet-nguyen-dan");
    assert_eq!(up[0].name.en, None);
}

#[test]
fn month_grid_ids_prefer_the_specific_day() {
    let h = ok();
    let id = |m, d| h.id_on(date(2027, m, d));
    assert_eq!(id(2, 6), Some("tet-nguyen-dan-mung-1"));
    assert_eq!(id(2, 5), Some("giao-thua"));
    assert_eq!(id(2, 4), Some("nghi-tet-nguyen-dan"));
    assert_eq!(id(2, 10), Some("nghi-tet-nguyen-dan"));
    assert_eq!(id(2, 11), None);
    assert_eq!(id(1, 1), Some("tet-duong-lich"));
    assert_eq!(h.covering(date(2027, 2, 6)).count(), 2);
}

fn example() -> Config {
    let text = std::fs::read_to_string(repo().join("config/example/qdash.toml")).unwrap();
    qdash_config::load_str(&text, "qdash.toml")
        .unwrap_or_else(|p| panic!("{}", p.iter().map(|p| format!("{p}\n")).collect::<String>()))
        .config
}

#[test]
fn tet_dinh_mui_is_6_2_2027_and_its_countdown() {
    let config = example();
    let h = ok();
    let offset = 420;
    // The holiday feed alone, from the test clock's day.
    let all = holidays::upcoming(Some(&h), &[], TODAY, 100);
    let tet = all
        .iter()
        .find(|u| u.id == "tet-nguyen-dan-mung-1")
        .unwrap();
    assert_eq!((tet.date, tet.days_left), (date(2027, 2, 6), 51));
    assert_eq!(tet.from, From::Holiday);
    // With the config occasions of the year, the owner's `tet` stands for
    // the day and the feed's Mùng 1 is not listed twice.
    let occ = occasions::in_year(&config, 2027, offset);
    let all = holidays::upcoming(Some(&h), &occ, TODAY, 100);
    let on_tet: Vec<_> = all.iter().filter(|u| u.date == date(2027, 2, 6)).collect();
    assert_eq!(on_tet.len(), 1);
    assert_eq!(on_tet[0].id, "tet");
    assert_eq!(on_tet[0].days_left, 51);
    assert_eq!(on_tet[0].from, From::Occasion);
    assert_eq!(on_tet[0].name.vi, "Tết Nguyên Đán");
    assert_eq!(on_tet[0].name.en.as_deref(), Some("Tết (Lunar New Year)"));
    assert!(all.windows(2).all(|w| w[0].date <= w[1].date));

    // As `/api/today` calls it (occasions in their window): the
    // test clock's day lies in the Christmas window (from 12/12), so the
    // occasion stands for the feed's 25/12.
    let next = holidays::upcoming(
        Some(&h),
        &occasions::active(&config, TODAY, offset),
        TODAY,
        3,
    );
    let ids: Vec<&str> = next.iter().map(|u| u.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "ngay-thanh-lap-quan-doi-nhan-dan-viet-nam",
            "dem-giang-sinh",
            "noel"
        ]
    );
    assert_eq!(next[0].days_left, 5);
    assert_eq!(
        next[0].name.en.as_deref(),
        Some("Founding Day of the Vietnam People's Army")
    );
    // On 24/12 Noel is in its window: the occasion replaces the feed's day.
    let eve = date(2026, 12, 24);
    let next = holidays::upcoming(Some(&h), &occasions::active(&config, eve, offset), eve, 3);
    let ids: Vec<(&str, i32)> = next.iter().map(|u| (u.id.as_str(), u.days_left)).collect();
    assert_eq!(
        ids,
        [("dem-giang-sinh", 0), ("noel", 1), ("tet-duong-lich", 8)]
    );
    // Tết's window opens on 23 tháng Chạp (30/1/2027), ông Táo's day:
    // a week to go.
    let window = date(2027, 1, 30);
    let next = holidays::upcoming(None, &occasions::active(&config, window, offset), window, 3);
    let ids: Vec<(&str, i32)> = next.iter().map(|u| (u.id.as_str(), u.days_left)).collect();
    assert_eq!(ids, [("ong-tao", 0), ("tet", 7)]);
    // A limit of zero, and no data at all.
    assert!(holidays::upcoming(Some(&h), &occ, TODAY, 0).is_empty());
    assert!(holidays::upcoming(None, &[], TODAY, 3).is_empty());
}

// --- adapter ------------------------------------------------------------------

#[test]
fn one_log_line_after_seven_days_without_a_good_read() {
    let t0 = ts(NOW);
    let at = |s: u64| t0 + Duration::from_secs(s);
    let week = QUIET.as_secs();
    let mut w = Watch::default();
    assert!(!w.attempt(true, t0));
    assert!(!w.attempt(false, at(3600)));
    assert!(!w.attempt(false, at(week - 1)));
    assert!(w.attempt(false, at(week)), "the line, once");
    assert!(!w.attempt(false, at(week + 600)));
    assert!(!w.attempt(false, at(3 * week)));
    // A good read re-arms it.
    assert!(!w.attempt(true, at(3 * week + 1)));
    assert!(w.attempt(false, at(4 * week + 1)));
    // Never a good read: counted from the first attempt.
    let mut w = Watch::default();
    assert!(!w.attempt(false, t0));
    assert!(w.attempt(false, at(week)));
}

/// A tiny HTTP/1.1 server answering every request with the current reply.
async fn serve(reply: Arc<Mutex<(u16, Vec<u8>)>>, seen: Arc<Mutex<Vec<String>>>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            let reply = reply.clone();
            let seen = seen.clone();
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut chunk = [0u8; 1024];
                while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    match sock.read(&mut chunk).await {
                        Ok(0) | Err(_) => return,
                        Ok(n) => buf.extend_from_slice(&chunk[..n]),
                    }
                }
                seen.lock()
                    .unwrap()
                    .push(String::from_utf8_lossy(&buf).into_owned());
                let (status, body) = reply.lock().unwrap().clone();
                let head = format!(
                    "HTTP/1.1 {status} X\r\ncontent-length: {}\r\netag: \"v1\"\r\nconnection: close\r\n\r\n",
                    body.len()
                );
                let _ = sock.write_all(head.as_bytes()).await;
                let _ = sock.write_all(&body).await;
                let _ = sock.shutdown().await;
            });
        }
    });
    base
}

async fn settle(h: &qdash_data::hub::SlotHandle<Holidays>, at: Timestamp) {
    for _ in 0..3000 {
        if h.snapshot().checked_at == Some(at) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    panic!("no attempt at {at}");
}

#[tokio::test]
async fn adapter_end_to_end_keeps_the_calendar_and_never_ages() {
    const { assert!(holidays::BUILT) };
    let reply = Arc::new(Mutex::new((200, fixture("empty.ics"))));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let base = serve(reply.clone(), seen.clone()).await;
    let clock = FakeClock::new(ts(NOW));
    let http = Http::with_roots(
        HttpOptions {
            allow_loopback_http: true,
            ..HttpOptions::default()
        },
        rustls::RootCertStore::empty(),
    );
    let hub = Hub::new(clock.clone(), http, Store::in_memory(), Zone::VIETNAM);
    let url = format!("{base}/qhome-holidays.ics");
    // The example config; only `holidays` is read, from the loopback server.
    let overrides = Overrides {
        urls: vec![("holidays".into(), url)],
        never: ["almanac", "dudinh", "weather", "markets", "news"]
            .map(String::from)
            .to_vec(),
    };
    let slots = sources::apply(&hub, &example(), &overrides);
    let h = slots.holidays.unwrap();
    assert_eq!(h.snapshot().policy, Policy::for_source("holidays").unwrap());

    // An empty calendar with nothing held: a failed update, state `empty`.
    settle(&h, ts(NOW)).await;
    let s = h.snapshot();
    assert_eq!(s.state, State::Empty);
    assert_eq!(s.error, Some(ErrorKind::Invalid));

    // A good read: fresh, dated when it was read.
    let step = |clock: &Arc<FakeClock>| {
        let clock = clock.clone();
        async move {
            while clock.sleepers() == 0 {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
            // A day wakes the job whether it waits for a retry or the refresh.
            clock.advance(Duration::from_secs(86_400));
            clock.now()
        }
    };
    *reply.lock().unwrap() = (200, fixture("ok.ics"));
    let t = step(&clock).await;
    settle(&h, t).await;
    let s = h.snapshot();
    assert_eq!(s.state, State::Fresh);
    let v = s.value.clone().unwrap();
    assert_eq!(v.as_of, t);
    assert_eq!(v.value.events.len(), 14);

    // Bad answers keep the calendar.
    for (status, body, kind) in [
        (200, fixture("old.ics"), ErrorKind::Invalid),
        (200, fixture("bad.ics"), ErrorKind::Parse),
        (500, Vec::new(), ErrorKind::Http),
    ] {
        *reply.lock().unwrap() = (status, body);
        let t = step(&clock).await;
        settle(&h, t).await;
        let s = h.snapshot();
        assert_eq!(s.error, Some(kind));
        assert_eq!(s.value.as_ref().unwrap().value.events.len(), 14);
        assert_eq!(s.state, State::Fresh);
    }
    // The ETag of the good read goes back to the server.
    let last = seen.lock().unwrap().last().cloned().unwrap();
    assert!(
        last.to_ascii_lowercase().contains("if-none-match: \"v1\""),
        "{last}"
    );
    // 304: still current.
    *reply.lock().unwrap() = (304, Vec::new());
    let t = step(&clock).await;
    settle(&h, t).await;
    assert_eq!(h.snapshot().error, None);

    // Never stale by age: two years on, the held calendar is still fresh.
    let later = ts(NOW) + Duration::from_secs(2 * 365 * 86_400);
    assert_eq!(h.snapshot_at(later).state, State::Fresh);
    hub.shutdown();
}
