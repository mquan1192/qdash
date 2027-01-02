//! The calendar card and `/api/calendar/{yyyy-mm}` (R1-10, contract B1a and
//! B1b): the answer's shape and cache, Tết Đinh Mùi on 6/2/2027, the range,
//! holidays from the seeded `holidays` source, and the card in the first
//! HTML (grid, today, day details from the seeded `almanac`, Hợp and Kỵ in
//! Vietnamese on the English page). Sources never fetch here.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use qdash::state::{AppState, Hooks};
use qdash_config::Config;
use qdash_data::clock::{FakeClock, SharedClock, Zone};
use qdash_data::http::{Http, HttpOptions};
use qdash_data::hub::Hub;
use qdash_data::store::Store;
use qplat_web::ops::LoadTime;
use qplat_web::security::CspReports;
use serde_json::Value;
use tower::ServiceExt;

const EXAMPLE: &str = include_str!("../../../config/example/qdash.toml");

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn app(clock: SharedClock, data_dir: &Path) -> Router {
    let config: Config = qdash_config::load_str(EXAMPLE, "config/example/qdash.toml")
        .expect("example config loads")
        .config;
    let config = Arc::new(config);
    let hub = Hub::new(
        clock,
        Http::new(HttpOptions::default()),
        Store::new(data_dir),
        Zone::from_minutes(config.utc_offset_minutes()),
    );
    let assets = qdash::assets::load().expect("assets");
    let state = AppState::new(config, assets, hub, Hooks::default(), false).expect("state");
    qdash::routes::router(state, LoadTime::default(), CspReports::default())
}

/// The seeded data at the test clock (10:12 on 17/12/2026 in HCMC).
fn seeded(at: &str) -> Router {
    app(
        FakeClock::new(at.parse().expect("instant")),
        &repo().join("tests/fixtures/seed/fresh"),
    )
}

fn empty() -> Router {
    app(
        FakeClock::new("2026-12-17T03:12:00Z".parse().expect("instant")),
        &std::env::temp_dir().join("qdash-calendar-test-no-dir/none"),
    )
}

async fn get(app: &Router, path: &str) -> (StatusCode, Option<String>, String) {
    let response = app
        .clone()
        .oneshot(Request::get(path).body(Body::empty()).expect("request"))
        .await
        .expect("answer");
    let status = response.status();
    let cache = response
        .headers()
        .get("cache-control")
        .map(|v| v.to_str().expect("ascii").to_owned());
    let body = to_bytes(response.into_body(), 1 << 22).await.expect("body");
    (status, cache, String::from_utf8_lossy(&body).into_owned())
}

async fn json(app: &Router, path: &str) -> (StatusCode, Option<String>, Value) {
    let (status, cache, body) = get(app, path).await;
    (
        status,
        cache,
        serde_json::from_str(&body).unwrap_or(Value::Null),
    )
}

/// With `?lang=` each day has its facts in words, seven parts (1.11.0), which
/// `features/calendar.js` cuts into the lines of the day's card.
#[tokio::test]
async fn a_month_in_a_language_has_the_facts_of_each_day() {
    let app = empty();
    for (lang, lunar, quality, can_chi) in [
        (
            "vi",
            "Ngày 14 tháng 11 âm lịch, năm Bính Ngọ",
            "Ngày hoàng đạo",
            "Ngày Canh Ngọ",
        ),
        (
            "en",
            "Day 14 of month 11, lunar year Bính Ngọ",
            "Auspicious day",
            "Canh Ngọ",
        ),
    ] {
        let (status, _, v) = json(&app, &format!("/api/calendar/2026-12?lang={lang}")).await;
        assert_eq!(status, StatusCode::OK);
        let days = v["days"].as_array().expect("days");
        assert_eq!(days.len(), 31);
        for d in days {
            let text = d["text"].as_str().expect("text");
            let parts: Vec<&str> = text.split('|').collect();
            assert_eq!(parts.len(), 7, "{text}");
            // the lunar date, the good hours and the can chi of every day;
            // the others may be empty (the first day of a solar month)
            assert!([1, 3, 4].iter().all(|i| !parts[*i].is_empty()), "{text}");
        }
        let day = days[21]["text"].as_str().expect("text");
        let parts: Vec<&str> = day.split('|').collect();
        assert_eq!((parts[0], parts[1]), ("good", lunar), "{day}");
        assert!(parts[2].starts_with(quality), "{day}");
        assert!(parts[4].contains(can_chi), "{day}");
    }
}

#[tokio::test]
async fn february_2027_has_tet_on_the_sixth_and_is_cached_for_an_hour() {
    let app = empty();
    let (status, cache, v) = json(&app, "/api/calendar/2027-02").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cache.as_deref(), Some("public, max-age=3600"));
    assert_eq!(v["schema"], 1);
    assert_eq!(v["month"], "2027-02");
    let days = v["days"].as_array().expect("days");
    assert_eq!(days.len(), 28);
    let tet = &days[5];
    assert_eq!(tet["date"], "2027-02-06");
    assert_eq!(
        (tet["lunar_day"].as_u64(), tet["lunar_month"].as_u64()),
        (Some(1), Some(1))
    );
    assert_eq!(tet["leap"], false);
    assert_eq!(days[3]["term"], "lap-xuan");
    // the shape of § 9: no other keys
    for d in days {
        for k in d.as_object().expect("object").keys() {
            assert!(
                [
                    "date",
                    "lunar_day",
                    "lunar_month",
                    "leap",
                    "term",
                    "holiday"
                ]
                .contains(&k.as_str()),
                "{k}"
            );
        }
    }
}

#[tokio::test]
async fn only_1900_to_2100_answer() {
    let app = empty();
    for ok in ["1900-01", "2100-12"] {
        let (status, _, v) = json(&app, &format!("/api/calendar/{ok}")).await;
        assert_eq!(status, StatusCode::OK, "{ok}");
        assert!(!v["days"].as_array().expect("days").is_empty(), "{ok}");
    }
    for bad in [
        "1899-12",
        "2101-01",
        "2027-00",
        "2027-13",
        "2027-2",
        "x",
        "2027-02-01",
    ] {
        let (status, cache, _) = get(&app, &format!("/api/calendar/{bad}")).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{bad}");
        assert_eq!(cache.as_deref(), Some("no-store"), "{bad}");
    }
}

#[tokio::test]
async fn holidays_mark_the_grid_days() {
    let app = seeded("2026-12-17T03:12:00Z");
    let (_, _, v) = json(&app, "/api/calendar/2026-12").await;
    let days = v["days"].as_array().expect("days");
    assert_eq!(days[24]["holiday"], "le-giang-sinh");
    assert_eq!(
        days[21]["holiday"],
        "ngay-thanh-lap-quan-doi-nhan-dan-viet-nam"
    );
    assert!(days[16].get("holiday").is_none());
    let (_, _, v) = json(&app, "/api/calendar/2027-02").await;
    // the shortest event wins: Tết itself, not the week of days off
    assert_eq!(v["days"][5]["holiday"], "tet-nguyen-dan");
    assert_eq!(v["days"][4]["holiday"], "nghi-tet-nguyen-dan");
}

/// The markup of the calendar in `body`: the month's card and the day's.
fn card(body: &str) -> &str {
    let start = body.find("<article class=\"cal\"").expect("calendar card");
    let end = start + body[start..].find("</article>").expect("card end");
    &body[start..end]
}

#[tokio::test]
async fn the_current_month_is_in_the_first_html() {
    let app = seeded("2026-12-17T03:12:00Z");
    let (status, _, body) = get(&app, "/").await;
    assert_eq!(status, StatusCode::OK);
    let c = card(&body);
    assert!(c.contains("data-qd=\"calendar\""));
    assert!(c.contains("data-month=\"2026-12\""));
    assert!(c.contains("Tháng 12/2026"));
    assert!(c.contains("role=\"grid\""));
    assert_eq!(c.matches("role=\"gridcell\"").count(), 42, "6 × 7 cells");
    // December 2026 spans five weeks: the sixth row is printed hidden
    assert_eq!(c.matches("<tr>").count(), 6, "a head row and 5 weeks");
    assert_eq!(c.matches("<tr hidden>").count(), 1, "the empty sixth week");
    // today: focusable, current, its lunar day 9/11
    let today = c
        .split("<td ")
        .find(|t| t.contains("aria-current=\"date\""))
        .expect("today's cell");
    assert!(today.contains("data-date=\"2026-12-17\""));
    assert!(today.contains("tabindex=\"0\""));
    // its name is its text: "17| tháng 12, âm lịch |9|/11"
    assert!(today.contains(
        "<span class=\"cal__s\">17</span><span class=\"sr\"> tháng 12, âm lịch </span><span class=\"cal__l\">9</span><span class=\"sr\">/11</span>"
    ));
    // 9/12/2026 is the first of lunar month 11: "1/11"
    assert!(c.contains("<span class=\"cal__l\">1/11</span>"));
    // Christmas is marked, with its short name in the cell
    let xmas = c
        .split("<td ")
        .find(|t| t.contains("data-date=\"2026-12-25\""))
        .expect("25/12");
    assert!(xmas.contains("is-hol"));
    assert!(xmas.contains("<span class=\"cal__n\" aria-hidden=\"true\">Giáng sinh</span>"));
    assert!(!today.contains("cal__n"), "no holiday, no name");
    // the day's card beside the month: today, its tone and its reading
    assert!(c.contains("data-cal-day data-tone=\"good\""));
    assert!(c.contains("<h3 id=\"cal-day-head\" data-cal-sel>Thứ Năm, 17 tháng 12</h3>"));
    assert!(c.contains("Mùng 9 tháng 11 âm lịch, năm Bính Ngọ"));
    assert!(
        c.contains("Dần\u{a0}(3–\u{2060}5h), Mão\u{a0}(5–\u{2060}7h)"),
        "the good hours"
    );
    assert!(c.contains("Ngày hắc đạo (Thiên Hình)"), "tomorrow");
    // what only QMystic says, from the seeded almanac
    assert!(c.contains("data-qd-src=\"almanac\" data-state=\"fresh\""));
    assert!(c.contains("Ngày hoàng đạo"));
    assert!(c.contains("Bảo Quang"));
    assert!(c.contains("Ngày Ất Sửu, tháng Canh Tý, năm Bính Ngọ"));
    assert!(c.replace("\u{a0}", " ").contains("Hỷ thần Đông Bắc"));
    assert!(c.contains("Kim, nạp âm Hải Trung Kim"));
    assert!(
        !c.contains("id=\"cal-day\" popover"),
        "no panel over the month"
    );
    assert!(c.contains("href=\"https://mystic.qhome.cloud/\""));
}

#[tokio::test]
async fn english_keeps_qmystic_activities_in_vietnamese() {
    let app = seeded("2026-12-17T03:12:00Z");
    let (_, _, body) = get(&app, "/en/").await;
    let c = card(&body);
    assert!(c.contains("December 2026"));
    assert!(c.contains("Auspicious day (Bảo Quang)"));
    assert!(c.contains("<dd lang=\"vi\">Cúng tế, Xuất hành, Nhập học</dd>"));
    assert!(c.contains("<dd lang=\"vi\">Động thổ, An táng</dd>"));
    assert!(
        c.contains("Thursday, 17 December</h3>"),
        "the day's card is headed by the day"
    );
    assert!(c.contains("<span class=\"sr\"> December, lunar </span>"));
    assert!(!c.contains("Tháng 12"));
}

#[tokio::test]
async fn without_an_almanac_the_computed_facts_stay() {
    // the next day: the seeded almanac (for 17/12) is expired
    let app = seeded("2026-12-18T03:12:00Z");
    let (_, _, body) = get(&app, "/").await;
    let c = card(&body);
    assert!(c.contains("data-qd-src=\"almanac\" data-state=\"expired\""));
    assert!(c.contains("Chưa có Hợp và Kỵ của hôm nay."));
    assert!(c.contains("Ngày Bính Dần, tháng Canh Tý, năm Bính Ngọ"));
    // yesterday's reading stays in yesterday's cell (computed), never in the
    // details of today
    let details = c.split_once("data-cal-day").expect("details").1;
    assert!(!details.contains("Bảo Quang"));
    assert!(c.contains(
        "data-x=\"good|Mùng 9 tháng 11 âm lịch, năm Bính Ngọ|Ngày hoàng đạo (Bảo Quang)|"
    ));
    let empty = empty();
    let (_, _, body) = get(&empty, "/").await;
    let c = card(&body);
    assert!(c.contains("data-state=\"pending\""));
    assert!(c.contains("Ngày Ất Sửu, tháng Canh Tý, năm Bính Ngọ"));
}
