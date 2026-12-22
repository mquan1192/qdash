//! The computed holidays (against what the old calendar script produced for
//! eleven years), the config's days off, the countdown, the month grid's
//! holiday ids and the source through the hub. No network.

mod common;

use std::collections::BTreeMap;
use std::time::Duration;

use common::{NOW, Rig, fixture, repo, ts};
use jiff::civil::{Date, date};
use qdash_config::Config;
use qdash_data::source::{Policy, State};
use qdash_data::sources::holidays::{self, From, Holidays, Kind, YEARS_AHEAD};
use qdash_data::sources::occasions;
use qdash_data::store::Store;

const TODAY: Date = date(2026, 12, 17);
const OFFSET: i32 = 420;

fn example() -> Config {
    let text = std::fs::read_to_string(repo().join("config/example/qdash.toml")).unwrap();
    qdash_config::load_str(&text, "qdash.toml")
        .unwrap_or_else(|p| panic!("{}", p.iter().map(|p| format!("{p}\n")).collect::<String>()))
        .config
}

/// What the source holds on the test clock's day with the example config.
fn computed() -> Holidays {
    let off = holidays::days_off(&example().days_off);
    holidays::compute(2025..=2026 + YEARS_AHEAD, &off, OFFSET)
}

fn category(kind: Kind) -> &'static str {
    match kind {
        Kind::DayOff => "Nghỉ lễ",
        Kind::Lunar => "Âm lịch",
        Kind::Observance => "Kỷ niệm",
        Kind::Other => "?",
    }
}

#[test]
fn eleven_years_equal_the_old_calendar() {
    let ours: Vec<String> = computed()
        .events
        .iter()
        .map(|e| {
            format!(
                "{}\t{}\t{}\t{}\t{}",
                e.start,
                e.end,
                e.id,
                category(e.kind),
                e.name
            )
        })
        .collect();
    let golden = String::from_utf8(fixture("golden/holidays.tsv")).unwrap();
    let theirs: Vec<&str> = golden.lines().collect();
    assert_eq!(theirs.len(), 281);
    assert_eq!(ours, theirs);
}

#[test]
fn a_year_and_an_offset_without_days_off() {
    let h = holidays::compute(2033..=2033, &[], OFFSET);
    assert!(h.events.iter().all(|e| e.start.year() == 2033));
    assert!(h.events.iter().all(|e| e.start == e.end));
    // One entry a day and name: nothing is listed twice.
    let mut seen = BTreeMap::new();
    for e in &h.events {
        *seen.entry((e.start, e.id.as_str())).or_insert(0) += 1;
    }
    assert!(seen.values().all(|n| *n == 1), "{seen:?}");
    assert!(
        holidays::compute(std::ops::RangeInclusive::new(2033, 2032), &[], OFFSET)
            .events
            .is_empty()
    );
}

// --- names, grid ids, countdown -------------------------------------------

#[test]
fn every_day_has_an_english_name() {
    for e in &computed().events {
        assert!(e.english().is_some(), "{} has no English name", e.id);
    }
    assert_eq!(
        holidays::english("tet-nguyen-dan-mung-1"),
        Some("Tết (Lunar New Year)")
    );
    assert_eq!(holidays::english("quoc-khanh"), Some("National Day"));
    // The days off are named by the config, in both languages.
    assert_eq!(holidays::english("nghi-tet-nguyen-dan"), None);
    let up = holidays::upcoming(Some(&computed()), &[], date(2027, 2, 4), 1);
    assert_eq!(up[0].id, "nghi-tet-nguyen-dan");
    assert_eq!(up[0].name.en.as_deref(), Some("Tết holiday"));
}

#[test]
fn month_grid_ids_prefer_the_specific_day() {
    let h = computed();
    let id = |m, d| h.id_on(date(2027, m, d));
    assert_eq!(id(2, 6), Some("tet-nguyen-dan-mung-1"));
    assert_eq!(id(2, 5), Some("giao-thua"));
    assert_eq!(id(2, 4), Some("nghi-tet-nguyen-dan"));
    assert_eq!(id(2, 10), Some("nghi-tet-nguyen-dan"));
    assert_eq!(id(2, 11), None);
    assert_eq!(id(1, 1), Some("tet-duong-lich"));
    assert_eq!(h.covering(date(2027, 2, 6)).count(), 2);
}

#[test]
fn tet_dinh_mui_is_6_2_2027_and_its_countdown() {
    let config = example();
    let h = computed();
    let offset = 420;
    // The computed days alone, from the test clock's day.
    let all = holidays::upcoming(Some(&h), &[], TODAY, 100);
    let tet = all
        .iter()
        .find(|u| u.id == "tet-nguyen-dan-mung-1")
        .unwrap();
    assert_eq!((tet.date, tet.days_left), (date(2027, 2, 6), 51));
    assert_eq!(tet.from, From::Holiday);
    // With the config occasions of the year, the owner's `tet` stands for
    // the day and the computed Mùng 1 is not listed twice.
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
    // occasion stands for the computed 25/12.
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
    // On 24/12 Noel is in its window: the occasion replaces the computed day.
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

// --- the source ---------------------------------------------------------------

#[tokio::test]
async fn computed_at_start_and_again_after_midnight() {
    let r = Rig::start(
        ("holidays", ""),
        // Never asked: the days are computed.
        "http://127.0.0.1:9".into(),
        Store::in_memory(),
        NOW,
        |s| s.holidays,
    )
    .await;
    let s = r.slot.snapshot();
    assert_eq!((s.state, s.error), (State::Fresh, None));
    assert_eq!(s.policy, Policy::for_source("holidays").unwrap());
    assert_eq!(s.value.unwrap().value, computed());
    // 14 h on, a new local day: computed again.
    r.pass(14 * 60).await;
    assert_eq!(r.slot.snapshot().checked_at, Some(r.now()));
    // Never stale by age.
    let later = ts(NOW) + Duration::from_secs(2 * 365 * 86_400);
    assert_eq!(r.slot.snapshot_at(later).state, State::Fresh);
}
