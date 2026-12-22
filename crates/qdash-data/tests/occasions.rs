//! R1-04: config occasions on solar and lunar dates, their decoration
//! windows, and the lunar days of 2026–2030 against the R0-08 table (the
//! owner's public ICS, `qplat-astro/tests/vectors.rs`).

use std::path::{Path, PathBuf};
use std::time::Instant;

use jiff::civil::{Date, date};
use qdash_config::Config;
use qdash_config::model::Effect;
use qdash_data::sources::occasions::{self, OccasionDay};

const VN: i32 = 420;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The example config, with its `[[occasions]]` replaced by `extra` when
/// given (they close the file).
fn config(extra: Option<&str>) -> Config {
    let mut text = std::fs::read_to_string(repo().join("config/example/qdash.toml")).unwrap();
    if let Some(extra) = extra {
        text.truncate(text.find("\n[[occasions]]").unwrap());
        text.push('\n');
        text.push_str(extra);
    }
    qdash_config::load_str(&text, "t.toml")
        .unwrap_or_else(|p| panic!("{}", p.iter().map(|p| format!("{p}\n")).collect::<String>()))
        .config
}

fn ymd(n: u32) -> Date {
    date((n / 10_000) as i16, (n / 100 % 100) as i8, (n % 100) as i8)
}

/// The lunar days of the R0-08 table as config occasions.
const LUNAR: &str = r#"
[[occasions]]
id = "ong-tao"
name = "Ông Công Ông Táo"
lunar = "12-23"
[[occasions]]
id = "giao-thua"
name = "Giao thừa"
lunar = "12-30"
[[occasions]]
id = "tet-1"
name = "Mùng 1"
lunar = "01-01"
[[occasions]]
id = "tet-2"
name = "Mùng 2"
lunar = "01-02"
[[occasions]]
id = "tet-3"
name = "Mùng 3"
lunar = "01-03"
[[occasions]]
id = "ram-gieng"
name = "Rằm tháng Giêng"
lunar = "01-15"
[[occasions]]
id = "gio-to"
name = "Giỗ Tổ"
lunar = "03-10"
[[occasions]]
id = "phat-dan"
name = "Phật đản"
lunar = "04-15"
[[occasions]]
id = "doan-ngo"
name = "Đoan ngọ"
lunar = "05-05"
[[occasions]]
id = "vu-lan"
name = "Vu Lan"
lunar = "07-15"
[[occasions]]
id = "trung-thu"
name = "Trung thu"
lunar = "08-15"
"#;

/// R0-08 table (`qplat-astro/tests/vectors.rs`, from the owner's ICS),
/// 2026–2030, in the order of [`LUNAR`].
const TABLE: [[u32; 11]; 5] = [
    [
        20260210, 20260216, 20260217, 20260218, 20260219, 20260303, 20260426, 20260531, 20260619,
        20260827, 20260925,
    ],
    [
        20270130, 20270205, 20270206, 20270207, 20270208, 20270220, 20270416, 20270520, 20270609,
        20270816, 20270915,
    ],
    [
        20280119, 20280125, 20280126, 20280127, 20280128, 20280209, 20280404, 20280509, 20280528,
        20280903, 20281003,
    ],
    [
        20290206, 20290212, 20290213, 20290214, 20290215, 20290227, 20290423, 20290527, 20290616,
        20290824, 20290922,
    ],
    [
        20300126, 20300201, 20300202, 20300203, 20300204, 20300216, 20300412, 20300516, 20300605,
        20300813, 20300912,
    ],
];

const IDS: [&str; 11] = [
    "ong-tao",
    "giao-thua",
    "tet-1",
    "tet-2",
    "tet-3",
    "ram-gieng",
    "gio-to",
    "phat-dan",
    "doan-ngo",
    "vu-lan",
    "trung-thu",
];

#[test]
fn lunar_occasions_2026_to_2030_match_the_r0_08_table() {
    let cfg = config(Some(LUNAR));
    for (row, year) in TABLE.iter().zip(2026..=2030) {
        let days = occasions::in_year(&cfg, year, VN);
        assert_eq!(days.len(), 11, "{year}: one of each");
        for (id, want) in IDS.iter().zip(row) {
            let got: Vec<Date> = days
                .iter()
                .filter(|d| d.id == *id)
                .map(|d| d.date)
                .collect();
            assert_eq!(got, [ymd(*want)], "{id} {year}");
        }
        // No window: the day itself.
        assert!(days.iter().all(|d| d.from == d.date && d.to == d.date));
    }
}

#[test]
fn tet_dinh_mui_and_its_window() {
    let cfg = config(None);
    let days = occasions::in_year(&cfg, 2027, VN);
    let tet = days.iter().find(|d| d.id == "tet").unwrap();
    assert_eq!(tet.date, date(2027, 2, 6));
    // 23 tháng Chạp Bính Ngọ to mùng 7 Đinh Mùi.
    assert_eq!((tet.from, tet.to), (date(2027, 1, 30), date(2027, 2, 12)));
    assert_eq!(tet.effect, Some(Effect::Mai));
    assert!(tet.countdown);
    assert_eq!(tet.name.vi, "Tết Nguyên Đán");
    assert_eq!(tet.name.en.as_deref(), Some("Tết (Lunar New Year)"));
}

#[test]
fn example_occasions_of_2027_with_their_windows() {
    let cfg = config(None);
    let days = occasions::in_year(&cfg, 2027, VN);
    let got: Vec<(&str, Date, Date, Date)> = days
        .iter()
        .map(|d| (d.id.as_str(), d.date, d.from, d.to))
        .collect();
    assert_eq!(
        got,
        [
            // Window from 31/12 of the year before.
            (
                "tet-duong-lich",
                date(2027, 1, 1),
                date(2026, 12, 31),
                date(2027, 1, 1)
            ),
            (
                "ong-tao",
                date(2027, 1, 30),
                date(2027, 1, 30),
                date(2027, 1, 30)
            ),
            (
                "tet",
                date(2027, 2, 6),
                date(2027, 1, 30),
                date(2027, 2, 12)
            ),
            (
                "quoc-te-phu-nu",
                date(2027, 3, 8),
                date(2027, 3, 8),
                date(2027, 3, 8)
            ),
            (
                "gio-to-hung-vuong",
                date(2027, 4, 16),
                date(2027, 4, 16),
                date(2027, 4, 16)
            ),
            (
                "thong-nhat",
                date(2027, 4, 30),
                date(2027, 4, 29),
                date(2027, 5, 1)
            ),
            (
                "thieu-nhi",
                date(2027, 6, 1),
                date(2027, 6, 1),
                date(2027, 6, 1)
            ),
            (
                "vu-lan",
                date(2027, 8, 16),
                date(2027, 8, 16),
                date(2027, 8, 16)
            ),
            (
                "quoc-khanh",
                date(2027, 9, 2),
                date(2027, 9, 1),
                date(2027, 9, 3)
            ),
            // Lunar 12–18 tháng Tám.
            (
                "trung-thu",
                date(2027, 9, 15),
                date(2027, 9, 12),
                date(2027, 9, 18)
            ),
            (
                "phu-nu-viet-nam",
                date(2027, 10, 20),
                date(2027, 10, 20),
                date(2027, 10, 20)
            ),
            (
                "halloween",
                date(2027, 10, 31),
                date(2027, 10, 29),
                date(2027, 10, 31)
            ),
            (
                "nha-giao",
                date(2027, 11, 20),
                date(2027, 11, 20),
                date(2027, 11, 20)
            ),
            (
                "noel",
                date(2027, 12, 25),
                date(2027, 12, 12),
                date(2027, 12, 25)
            ),
        ]
    );
    // A plain-string name is the same in both languages.
    let vu_lan = days.iter().find(|d| d.id == "vu-lan").unwrap();
    assert_eq!(
        (vu_lan.name.vi.as_str(), vu_lan.name.en.as_deref()),
        ("Vu Lan", Some("Vu Lan"))
    );
}

fn ids(days: &[OccasionDay]) -> Vec<(&str, Date)> {
    days.iter().map(|d| (d.id.as_str(), d.date)).collect()
}

#[test]
fn active_windows_cross_the_year_end() {
    let cfg = config(None);
    let at = |d| occasions::active(&cfg, d, VN);
    assert!(at(date(2026, 12, 11)).is_empty());
    assert_eq!(ids(&at(date(2026, 12, 12))), [("noel", date(2026, 12, 25))]);
    assert_eq!(ids(&at(date(2026, 12, 24))), [("noel", date(2026, 12, 25))]);
    assert_eq!(
        ids(&at(date(2026, 12, 31))),
        [("tet-duong-lich", date(2027, 1, 1))]
    );
    assert_eq!(
        ids(&at(date(2027, 1, 1))),
        [("tet-duong-lich", date(2027, 1, 1))]
    );
    assert!(at(date(2027, 1, 29)).is_empty());
    // 23 tháng Chạp is in both windows; `current` picks ông Táo.
    assert_eq!(
        ids(&at(date(2027, 1, 30))),
        [("ong-tao", date(2027, 1, 30)), ("tet", date(2027, 2, 6))]
    );
    for d in [date(2027, 1, 31), date(2027, 2, 6), date(2027, 2, 12)] {
        assert_eq!(ids(&at(d)), [("tet", date(2027, 2, 6))], "{d}");
    }
    assert!(at(date(2027, 2, 13)).is_empty());
    assert_eq!(
        ids(&at(date(2027, 5, 1))),
        [("thong-nhat", date(2027, 4, 30))]
    );
}

#[test]
fn edge_dates_leap_day_month_end_and_countdown_flag() {
    let cfg = config(Some(
        r#"
[[occasions]]
id = "leap"
name = "Ngày nhuận"
solar = "02-29"
from = "02-20"
[[occasions]]
id = "quiet"
name = "Không đếm"
solar = "06-01"
countdown = false
[[occasions]]
id = "chap"
name = "Tháng Chạp"
lunar = "11-25"
"#,
    ));
    let leap = |y| {
        occasions::in_year(&cfg, y, VN)
            .into_iter()
            .filter(|d| d.id == "leap")
            .map(|d| (d.date, d.from))
            .collect::<Vec<_>>()
    };
    assert!(leap(2027).is_empty(), "no 29/2 in 2027");
    assert_eq!(leap(2028), [(date(2028, 2, 29), date(2028, 2, 20))]);
    let quiet = occasions::in_year(&cfg, 2027, VN);
    assert!(!quiet.iter().find(|d| d.id == "quiet").unwrap().countdown);
    // 25 tháng Mười Một falls in December or January: some Gregorian years
    // have it twice, some not at all, and every lunar year has it once.
    let chap: Vec<Date> = (1901..=2099)
        .flat_map(|y| occasions::in_year(&cfg, y, VN))
        .filter(|d| d.id == "chap")
        .map(|d| d.date)
        .collect();
    let counts: Vec<usize> = (1901..=2099)
        .map(|y| chap.iter().filter(|d| d.year() == y).count())
        .collect();
    assert!(counts.contains(&0) && counts.contains(&2));
    for w in chap.windows(2) {
        let gap = w[0].until(w[1]).unwrap().get_days();
        assert!((353..=385).contains(&gap), "{} → {}", w[0], w[1]);
    }
}

#[test]
fn active_is_cheap_enough_for_every_request() {
    let cfg = config(None);
    let start = Instant::now();
    for d in 0..30 {
        let day = date(2027, 1, 1)
            .checked_add(jiff::Span::new().days(d))
            .unwrap();
        occasions::active(&cfg, day, VN);
    }
    let per_call = start.elapsed() / 30;
    // Generous for a debug build; a release build is far faster.
    assert!(per_call.as_millis() < 250, "active() took {per_call:?}");
}

// ------------------------------------------------------------------
// R2-05: the look of a day (`occasions::current`, R2-PLAN § 2.4).

fn look(cfg: &Config, day: Date, raining: bool) -> Option<String> {
    occasions::current(cfg, day, VN, raining).map(|c| c.id().to_owned())
}

fn shift(d: Date, days: i64) -> Date {
    d.checked_add(jiff::Span::new().days(days)).unwrap()
}

#[test]
fn every_built_in_occasion_dresses_its_whole_window_2026_to_2030() {
    let cfg = config(None);
    let mut seen = 0;
    for year in 2026..=2030 {
        let days = occasions::in_year(&cfg, year, VN);
        for d in &days {
            // The day itself, both window edges and every day between.
            let mut day = d.from;
            while day <= d.to {
                // A day that is another occasion's own is that one's: ông
                // Táo on Tết's first day, Vu Lan on 3/9/2028.
                let own = days.iter().find(|o| o.date == day).unwrap_or(d);
                let want = own.id.as_str();
                assert_eq!(
                    look(&cfg, day, false).as_deref(),
                    Some(want),
                    "{} {day}",
                    d.id
                );
                day = shift(day, 1);
            }
            // The days just outside belong to no occasion of the example.
            for out in [shift(d.from, -1), shift(d.to, 1)] {
                assert_ne!(
                    look(&cfg, out, false).as_deref(),
                    Some(d.id.as_str()),
                    "{} {out}",
                    d.id
                );
            }
            seen += 1;
        }
    }
    assert_eq!(seen, 70, "fourteen occasions a year");
}

#[test]
fn lunar_occasions_land_on_their_days() {
    let cfg = config(None);
    let at = |y, m, d| look(&cfg, date(y, m, d), false);
    // Tết Đinh Mùi: 23 tháng Chạp (30/1) to mùng 7 (12/2/2027).
    assert_eq!(at(2027, 1, 29), None);
    // 23 tháng Chạp is ông Táo's day, Tết from the next.
    assert_eq!(at(2027, 1, 30).as_deref(), Some("ong-tao"));
    assert_eq!(at(2027, 1, 31).as_deref(), Some("tet"));
    assert_eq!(at(2026, 2, 10).as_deref(), Some("ong-tao"));
    assert_eq!(at(2027, 2, 6).as_deref(), Some("tet"));
    assert_eq!(at(2027, 2, 12).as_deref(), Some("tet"));
    assert_eq!(at(2027, 2, 13), None);
    // Trung thu: 12 to 18 tháng Tám; Rằm on 15/9/2027 and 25/9/2026.
    assert_eq!(at(2027, 9, 11), None);
    assert_eq!(at(2027, 9, 12).as_deref(), Some("trung-thu"));
    assert_eq!(at(2027, 9, 18).as_deref(), Some("trung-thu"));
    assert_eq!(at(2026, 9, 25).as_deref(), Some("trung-thu"));
    // Giỗ Tổ (10 tháng Ba) and Vu Lan (Rằm tháng Bảy), one day each.
    assert_eq!(at(2028, 4, 4).as_deref(), Some("gio-to-hung-vuong"));
    assert_eq!(at(2029, 8, 24).as_deref(), Some("vu-lan"));
    // The look carries the occasion's config.
    let tet = occasions::current(&cfg, date(2027, 2, 6), VN, false).unwrap();
    assert_eq!(tet.effect(), Some(Effect::Mai));
    assert_eq!(tet.outfit().map(|o| o.id()), Some("tet"));
    assert_eq!(tet.decoration().map(|d| d.id()), Some("tet"));
    assert_eq!(
        tet.greeting().map(|g| g.get(qdash_config::Lang::Vi)),
        Some("Chúc cả nhà năm mới an khang!")
    );
    let quoc_khanh = occasions::current(&cfg, date(2027, 9, 2), VN, false).unwrap();
    assert_eq!(quoc_khanh.decoration().map(|d| d.id()), Some("co-do"));
}

#[test]
fn rain_dresses_only_rainy_season_days_without_an_occasion() {
    let cfg = config(None);
    let june = date(2027, 6, 10);
    assert_eq!(look(&cfg, june, false), None, "dry: an ordinary day");
    assert_eq!(look(&cfg, june, true).as_deref(), Some(occasions::RAIN));
    for (m, rainy) in [(4, false), (5, true), (11, true), (12, false), (1, false)] {
        let day = date(2027, m, 10);
        assert_eq!(look(&cfg, day, true).is_some(), rainy, "{day}");
    }
    let rain = occasions::current(&cfg, june, VN, true).unwrap();
    assert_eq!(rain.outfit().map(|o| o.id()), Some("non-la"));
    assert_eq!((rain.effect(), rain.decoration()), (None, None));
    assert!(rain.greeting().is_none());
    // A dated occasion wins over rain (Quốc khánh, Trung thu are in the season).
    assert_eq!(
        look(&cfg, date(2027, 9, 2), true).as_deref(),
        Some("quoc-khanh")
    );
    assert_eq!(
        look(&cfg, date(2027, 9, 15), true).as_deref(),
        Some("trung-thu")
    );
    // `[scene] rain = false` turns the look off.
    let mut off = cfg.clone();
    off.scene.rain = false;
    assert_eq!(look(&off, june, true), None);
    // The weather words that count as rain.
    use qdash_data::sources::weather::{Sky, sky};
    let wet: Vec<u8> = (0..=99).filter(|c| occasions::is_rain(sky(*c))).collect();
    assert_eq!(
        wet,
        [
            51, 53, 55, 56, 57, 61, 63, 65, 66, 67, 80, 81, 82, 95, 96, 99
        ]
    );
    assert!(!occasions::is_rain(Sky::Cloudy) && !occasions::is_rain(Sky::Fog));
}

#[test]
fn overlapping_occasions_nearest_day_first_then_config_order() {
    let cfg = config(Some(
        r#"
[[occasions]]
id = "tet"
name = "Tết"
lunar = "01-01"
from = "12-23"
to = "01-07"
effect = "mai"
outfit = "tet"
decoration = "tet"
[[occasions]]
id = "cuoi"
name = "Đám cưới"
solar = "02-08"
from = "02-07"
to = "02-09"
outfit = "hoa"
[[occasions]]
id = "sinh-nhat"
name = "Sinh nhật"
solar = "02-08"
greeting = "Chúc mừng sinh nhật!"
[[occasions]]
id = "gio"
name = "Giỗ ông"
solar = "02-04"
[[occasions]]
id = "rain-day"
name = "Mưa"
solar = "06-10"
countdown = false
"#,
    ));
    let at = |m, d, wet| look(&cfg, date(2027, m, d), wet);
    // Tết is 6/2/2027. 7/2: Tết is 1 day away, the wedding's day 1 day away:
    // a tie, so config order (Tết first).
    assert_eq!(at(2, 7, false).as_deref(), Some("tet"));
    // 8/2: two occasions on the day itself; the first in config order wins.
    assert_eq!(at(2, 8, false).as_deref(), Some("cuoi"));
    // 9/2: the wedding is 1 day away, Tết 3.
    assert_eq!(at(2, 9, false).as_deref(), Some("cuoi"));
    // 4/2: a countdown-only day never takes the look; Tết stays.
    assert_eq!(at(2, 4, false).as_deref(), Some("tet"));
    // A countdown-only day is no occasion for the rain rule either.
    assert_eq!(at(6, 10, true).as_deref(), Some(occasions::RAIN));
    // The greeting alone dresses the day.
    let mut alone = cfg.clone();
    alone.occasions.retain(|o| o.id.get_ref() != "cuoi");
    assert_eq!(
        look(&alone, date(2027, 2, 8), false).as_deref(),
        Some("sinh-nhat")
    );
}
