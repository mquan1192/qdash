//! What the Today card says (R0-1 m14): greeting period by local hour,
//! lunar date ("Mùng" up to day 10, tháng Giêng / Chạp, leap months), the
//! can chi year and which sentence of the sun is the next one before sunrise,
//! by day and after sunset, in both languages, for fixed instants in the example config's
//! place (Ho Chi Minh City, UTC+07:00).

use qdash::views::{self, Inputs, Moment};
use qdash_config::{Config, Lang};
use qdash_data::health::{CheckerView, StatusView, SummaryView};

const EXAMPLE: &str = include_str!("../../../config/example/qdash.toml");

fn config() -> Config {
    qdash_config::load_str(EXAMPLE, "config/example/qdash.toml")
        .expect("example config loads")
        .config
}

fn status() -> StatusView {
    StatusView {
        schema: 1,
        generated_at: String::new(),
        checker: CheckerView {
            state: "ok",
            interval_s: 60,
            stale_after_s: 150,
        },
        summary: SummaryView::default(),
        services: Vec::new(),
    }
}

/// The card's lines at `at` (RFC 3339) in `lang`: greeting, lunar line,
/// short lunar line, year line, the sun's next sentence and its key.
fn card(at: &str, lang: Lang) -> [String; 6] {
    let config = config();
    let i18n = qdash::state::i18n().expect("locales");
    let assets = qdash::assets::load().expect("assets");
    let status = status();
    let now = at.parse::<jiff::Timestamp>().expect("instant").as_second();
    let inp = Inputs {
        config: &config,
        i18n: &i18n,
        assets: &assets,
        status: &status,
        sources: &Default::default(),
        now,
    };
    let moment = Moment::new(&config, now);
    let t = views::today::build(&inp, lang, &moment);
    let [rise, set, tomorrow] = t.arc.words;
    let next = match t.arc.next {
        "rise" => rise,
        "set" => set,
        _ => tomorrow,
    };
    [
        t.greeting,
        t.lunar,
        t.lunar_short,
        t.lunar_year,
        next,
        t.arc.next.to_owned(),
    ]
}

#[track_caller]
fn check(at: &str, lang: Lang, want: [&str; 6]) {
    let got = card(at, lang);
    assert_eq!(got, want.map(str::to_owned), "{at} {lang:?}");
}

#[test]
fn morning_by_day_with_the_sunset_next() {
    // 10:12 local, 17/12/2026 = lunar 9/11 Bính Ngọ (the browser tests' instant).
    check(
        "2026-12-17T03:12:00Z",
        Lang::Vi,
        [
            "Chào buổi sáng",
            "Mùng 9 tháng 11 âm lịch",
            "9/11 âm",
            "Năm Bính Ngọ",
            "Lặn lúc 17:34",
            "set",
        ],
    );
    check(
        "2026-12-17T03:12:00Z",
        Lang::En,
        [
            "Good morning",
            "Lunar date: day 9, month 11",
            "lunar 9/11",
            "Bính Ngọ year (can chi)",
            "Sunset at 17:34",
            "set",
        ],
    );
}

#[test]
fn greeting_boundaries_follow_the_local_hour() {
    let greeting = |at: &str, lang| card(at, lang)[0].clone();
    // 03:59 and 04:00 local
    assert_eq!(greeting("2026-12-16T20:59:00Z", Lang::Vi), "Chào buổi tối");
    assert_eq!(greeting("2026-12-16T21:00:00Z", Lang::Vi), "Chào buổi sáng");
    // 10:59 and 11:00
    assert_eq!(greeting("2026-12-17T03:59:00Z", Lang::Vi), "Chào buổi sáng");
    assert_eq!(greeting("2026-12-17T04:00:00Z", Lang::En), "Hello");
    // 12:59 and 13:00
    assert_eq!(greeting("2026-12-17T05:59:00Z", Lang::Vi), "Chào buổi trưa");
    assert_eq!(greeting("2026-12-17T05:59:00Z", Lang::En), "Hello");
    assert_eq!(greeting("2026-12-17T06:00:00Z", Lang::En), "Good afternoon");
    // 17:59 and 18:00
    assert_eq!(
        greeting("2026-12-17T10:59:00Z", Lang::Vi),
        "Chào buổi chiều"
    );
    assert_eq!(greeting("2026-12-17T11:00:00Z", Lang::En), "Good evening");
}

#[test]
fn sun_before_sunrise_and_after_sunset() {
    // 03:59 local: today's sunrise is still ahead.
    let early = card("2026-12-16T20:59:00Z", Lang::Vi);
    assert_eq!(early[4], "Mọc lúc 06:04");
    assert_eq!(early[5], "rise");
    let early = card("2026-12-16T20:59:00Z", Lang::En);
    assert_eq!(early[4], "Sunrise at 06:04");
    // 17:59 local, after sunset (17:34): tomorrow's sunrise.
    let late = card("2026-12-17T10:59:00Z", Lang::Vi);
    assert_eq!(late[4], "Mai mọc lúc 06:04");
    assert_eq!(late[5], "tomorrow");
    let late = card("2026-12-17T10:59:00Z", Lang::En);
    assert_eq!(late[4], "Next sunrise 06:04");
}

#[test]
fn lunar_lines_for_day_11_leap_month_gieng_and_chap() {
    // 20/12/2026 = lunar 12/11: "Ngày" from day 11.
    let d = card("2026-12-20T03:00:00Z", Lang::Vi);
    assert_eq!(d[1], "Ngày 12 tháng 11 âm lịch");
    // 30/07/2025 = lunar 6/6 nhuận, Ất Tỵ (leap month 6).
    check(
        "2025-07-30T03:00:00Z",
        Lang::Vi,
        [
            "Chào buổi sáng",
            "Mùng 6 tháng 6 nhuận âm lịch",
            "6/6 âm",
            "Năm Ất Tỵ",
            "Lặn lúc 18:18",
            "set",
        ],
    );
    let leap = card("2025-07-30T03:00:00Z", Lang::En);
    assert_eq!(leap[1], "Lunar date: day 6, leap month 6");
    assert_eq!(leap[3], "Ất Tỵ year (can chi)");
    // Tết: 06/02/2027 = Mùng 1 tháng Giêng, Đinh Mùi.
    let tet = card("2027-02-06T03:00:00Z", Lang::Vi);
    assert_eq!(tet[1], "Mùng 1 tháng Giêng âm lịch");
    assert_eq!(tet[3], "Năm Đinh Mùi");
    assert_eq!(
        card("2027-02-06T03:00:00Z", Lang::En)[1],
        "Lunar date: day 1, month 1"
    );
    // 05/02/2027 = the last day of tháng Chạp, still Bính Ngọ.
    let chap = card("2027-02-05T03:00:00Z", Lang::Vi);
    assert!(
        chap[1].ends_with("tháng Chạp âm lịch") && chap[1].starts_with("Ngày "),
        "{}",
        chap[1]
    );
    assert_eq!(chap[3], "Năm Bính Ngọ");
}

#[test]
fn the_countdown_to_tet_names_its_year() {
    // 28/01/2028, two days after Tết: the next one, 13/02/2029, is more than
    // a year away, so its day and month alone would say 13/02/2028.
    let config = config();
    let i18n = qdash::state::i18n().expect("locales");
    let assets = qdash::assets::load().expect("assets");
    let status = status();
    let now = "2028-01-28T03:00:00Z"
        .parse::<jiff::Timestamp>()
        .expect("instant")
        .as_second();
    let inp = Inputs {
        config: &config,
        i18n: &i18n,
        assets: &assets,
        status: &status,
        sources: &Default::default(),
        now,
    };
    let t = views::today::build(&inp, Lang::Vi, &Moment::new(&config, now));
    let tet = t.tet.expect("always counted down");
    assert_eq!((tet.iso.as_str(), tet.days.as_str()), ("2029-02-13", "382"));
}
