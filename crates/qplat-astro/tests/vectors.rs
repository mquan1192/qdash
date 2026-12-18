//! Test vectors for `qplat-astro` (ARCHITECTURE-D0 § 4.5, task R0-08).
//!
//! Every vector names its source. Web pages were read through a search engine
//! on 18/12/2026; the vectors are facts (dates), not copied text or code.

use qplat_astro::canchi::{day_stem_branch, month_stem_branch, year_stem_branch};
use qplat_astro::lunar::{
    LunarDate, SUPPORTED_YEARS, leap_month, lunar_from_solar, lunar_month_days, month_grid,
    solar_from_lunar, tet,
};
use qplat_astro::moon::{PhaseName, Principal, moon_phase, principal_phases_between};
use qplat_astro::sun::{SunTimes, sun_times};
use qplat_astro::terms::{SolarTerm, solar_term_date};
use qplat_astro::{HCMC, SolarDate, VN_OFFSET_MIN};

const VN: i32 = VN_OFFSET_MIN;
/// China's offset, to show the years in which the two calendars differ.
const CN: i32 = 480;

fn d(y: i32, m: u8, day: u8) -> SolarDate {
    SolarDate::new(y, m, day).unwrap()
}

fn l(year: i32, month: u8, day: u8, leap: bool) -> LunarDate {
    LunarDate {
        year,
        month,
        day,
        leap,
    }
}

fn both_ways(solar: SolarDate, lunar: LunarDate) {
    assert_eq!(lunar_from_solar(solar, VN), Some(lunar), "{solar:?}");
    assert_eq!(solar_from_lunar(lunar, VN), Some(solar), "{lunar:?}");
}

// --- Mandatory vectors of ARCHITECTURE-D0 § 4.5 and the R0-08 task --------

#[test]
fn tet_dinh_mui_is_6_february_2027() {
    // § 4.5 and RQ-10: 1 Giêng Đinh Mùi = 6/2/2027 (ICU says 7/2).
    // Sources: vtcnews.vn "Tết Nguyên đán 2027 là ngày nào dương lịch"
    // (26/11/2026); viettelstore.vn "Lịch vạn niên 2027"; owner's ICS.
    both_ways(d(2027, 2, 6), l(2027, 1, 1, false));
    assert_eq!(year_stem_branch(2027).name_vi(), "Đinh Mùi");
    assert_eq!(tet(2027, VN), Some(d(2027, 2, 6)));
    // Giao thừa is 29 Chạp: month 12 of Bính Ngọ has 29 days.
    both_ways(d(2027, 2, 5), l(2026, 12, 29, false));
    assert_eq!(lunar_month_days(2026, 12, false, VN), Some(29));
    // Not a UTC+7 / UTC+8 effect: the new moon is at 15:56 UTC on 6/2/2027,
    // so the Chinese rules at UTC+8 give the same day.
    assert_eq!(tet(2027, CN), Some(d(2027, 2, 6)));
}

#[test]
fn day_9_month_11_binh_ngo_is_17_december_2026() {
    // RQ-10 (hand calculation and ICU agree): 17/12/2026 = 9/11 Bính Ngọ.
    both_ways(d(2026, 12, 17), l(2026, 11, 9, false));
    assert_eq!(day_stem_branch(d(2026, 12, 17)).name_vi(), "Ất Sửu");
    assert_eq!(month_stem_branch(2026, 11).name_vi(), "Canh Tý");
    assert_eq!(year_stem_branch(2026).name_vi(), "Bính Ngọ");
}

#[test]
fn mid_autumn_2026_is_25_september() {
    // 15/8 Bính Ngọ = 25/9/2026 (owner's ICS, "Tết Trung thu").
    both_ways(d(2026, 9, 25), l(2026, 8, 15, false));
}

#[test]
fn leap_month_6_of_at_ty_2025() {
    // Nhuận tháng 6 Ất Tỵ: 25/7/2025 to 22/8/2025. Sources: baonghean.vn
    // "Lunar and Solar Calendar, July 25, 2025" (1st day of the 6th month,
    // Ất Mùi day, Quý Mùi month); baohatinh.vn "Lịch âm 04/08/2025" (11/6
    // nhuận) and "18/08/2025" (25/6); vtcnews.vn (25/8/2025 = 3/7).
    assert_eq!(leap_month(2025, VN), Some(6));
    both_ways(d(2025, 6, 25), l(2025, 6, 1, false));
    both_ways(d(2025, 7, 24), l(2025, 6, 30, false));
    both_ways(d(2025, 7, 25), l(2025, 6, 1, true));
    both_ways(d(2025, 8, 4), l(2025, 6, 11, true));
    both_ways(d(2025, 8, 18), l(2025, 6, 25, true));
    both_ways(d(2025, 8, 22), l(2025, 6, 29, true));
    both_ways(d(2025, 8, 23), l(2025, 7, 1, false));
    both_ways(d(2025, 8, 25), l(2025, 7, 3, false));
    assert_eq!(day_stem_branch(d(2025, 7, 25)).name_vi(), "Ất Mùi");
    assert_eq!(month_stem_branch(2025, 6).name_vi(), "Quý Mùi");
    // A leap month that does not exist.
    assert_eq!(solar_from_lunar(l(2025, 5, 1, true), VN), None);
    assert_eq!(solar_from_lunar(l(2026, 6, 1, true), VN), None);
}

#[test]
fn tet_2020_to_2030() {
    // Each date from at least two public sources:
    // 2020 25/1, 2021 12/2, 2022 1/2: twinkl.com "What is Tết?" table;
    //   Google Doodle "Lunar New Year 2022 (Vietnam)" (1/2/2022);
    //   travelchinaguide.com (2020, 2021; same day in China).
    // 2023 22/1: hoanghamobile.com "Mùng 1 Tết 2023"; twinkl.com.
    // 2024 10/2: cellphones.com.vn "Mùng 1 Tết 2024"; fptshop.com.vn; twinkl.com.
    // 2025 29/1: vietnamworks.com "Lịch nghỉ Tết 2025"; twinkl.com; owner's ICS.
    // 2026 17/2: fptshop.com.vn, thuvienphapluat.vn, phongvu.vn; owner's ICS.
    // 2027 6/2: vtcnews.vn, viettelstore.vn, luatminhkhue.vn; owner's ICS.
    // 2028 26/1: thuvienphapluat.vn "Tết 2028 vào ngày nào"; pleine-lune.org.
    // 2029 13/2: careerlink.vn "2029 mệnh gì"; pleine-lune.org.
    // 2030 2/2: ngaydep.com "Lịch âm năm 2030"; pleine-lune.org; twinkl.com.
    let expected = [
        (2020, 1, 25),
        (2021, 2, 12),
        (2022, 2, 1),
        (2023, 1, 22),
        (2024, 2, 10),
        (2025, 1, 29),
        (2026, 2, 17),
        (2027, 2, 6),
        (2028, 1, 26),
        (2029, 2, 13),
        (2030, 2, 2),
    ];
    for (y, m, day) in expected {
        assert_eq!(tet(y, VN), Some(d(y, m, day)), "Tết {y}");
        both_ways(d(y, m, day), l(y, 1, 1, false));
    }
}

#[test]
fn years_in_which_vietnam_and_china_differ() {
    // § 4.5: 1985 and 2030 (and 1968, 2007), confirmed by search:
    // 1985: Vietnam 21/1, China 20/2; Vietnam has a leap month 2 from 21/3 to
    // 19/4/1985 (Wikipedia "Vietnamese calendar"; informatik.uni-leipzig.de
    // calrules_en; baonghean.vn: 1/1/1985 = 11/12 Giáp Tý).
    assert_eq!(tet(1985, VN), Some(d(1985, 1, 21)));
    assert_eq!(tet(1985, CN), Some(d(1985, 2, 20)));
    assert_eq!(leap_month(1985, VN), Some(2));
    both_ways(d(1985, 1, 1), l(1984, 12, 11, false));
    both_ways(d(1985, 3, 21), l(1985, 2, 1, true));
    both_ways(d(1985, 4, 19), l(1985, 2, 30, true));
    // 2030: Vietnam 2/2, foreign calendars 3/2 (ngaydep.com / search note).
    assert_eq!(tet(2030, CN), Some(d(2030, 2, 3)));
    // 1968: 29/1 at UTC+7, 30/1 at UTC+8 (the year of the Tết offensive).
    assert_eq!(tet(1968, VN), Some(d(1968, 1, 29)));
    assert_eq!(tet(1968, CN), Some(d(1968, 1, 30)));
    // 2007: 17/2 in Vietnam, 18/2 in China.
    assert_eq!(tet(2007, VN), Some(d(2007, 2, 17)));
    assert_eq!(tet(2007, CN), Some(d(2007, 2, 18)));
}

/// Lunar holidays of the owner's public ICS (`qhome-holidays.ics`,
/// 2025–2035, read 18/12/2026), as `(yyyymmdd, kind)`.
const ICS: &[(u32, Holiday)] = {
    use Holiday::*;
    &[
        (20250122, OngTao),
        (20250128, GiaoThua),
        (20250129, Tet1),
        (20250130, Tet2),
        (20250131, Tet3),
        (20250212, RamGieng),
        (20250407, GioTo),
        (20250512, PhatDan),
        (20250531, DoanNgo),
        (20250906, VuLan),
        (20251006, TrungThu),
        (20260210, OngTao),
        (20260216, GiaoThua),
        (20260217, Tet1),
        (20260218, Tet2),
        (20260219, Tet3),
        (20260303, RamGieng),
        (20260426, GioTo),
        (20260531, PhatDan),
        (20260619, DoanNgo),
        (20260827, VuLan),
        (20260925, TrungThu),
        (20270130, OngTao),
        (20270205, GiaoThua),
        (20270206, Tet1),
        (20270207, Tet2),
        (20270208, Tet3),
        (20270220, RamGieng),
        (20270416, GioTo),
        (20270520, PhatDan),
        (20270609, DoanNgo),
        (20270816, VuLan),
        (20270915, TrungThu),
        (20280119, OngTao),
        (20280125, GiaoThua),
        (20280126, Tet1),
        (20280127, Tet2),
        (20280128, Tet3),
        (20280209, RamGieng),
        (20280404, GioTo),
        (20280509, PhatDan),
        (20280528, DoanNgo),
        (20280903, VuLan),
        (20281003, TrungThu),
        (20290206, OngTao),
        (20290212, GiaoThua),
        (20290213, Tet1),
        (20290214, Tet2),
        (20290215, Tet3),
        (20290227, RamGieng),
        (20290423, GioTo),
        (20290527, PhatDan),
        (20290616, DoanNgo),
        (20290824, VuLan),
        (20290922, TrungThu),
        (20300126, OngTao),
        (20300201, GiaoThua),
        (20300202, Tet1),
        (20300203, Tet2),
        (20300204, Tet3),
        (20300216, RamGieng),
        (20300412, GioTo),
        (20300516, PhatDan),
        (20300605, DoanNgo),
        (20300813, VuLan),
        (20300912, TrungThu),
        (20310116, OngTao),
        (20310122, GiaoThua),
        (20310123, Tet1),
        (20310124, Tet2),
        (20310125, Tet3),
        (20310206, RamGieng),
        (20310401, GioTo),
        (20310604, PhatDan),
        (20310624, DoanNgo),
        (20310901, VuLan),
        (20311001, TrungThu),
        (20320204, OngTao),
        (20320210, GiaoThua),
        (20320211, Tet1),
        (20320212, Tet2),
        (20320213, Tet3),
        (20320225, RamGieng),
        (20320419, GioTo),
        (20320523, PhatDan),
        (20320612, DoanNgo),
        (20320820, VuLan),
        (20320919, TrungThu),
        (20330123, OngTao),
        (20330130, GiaoThua),
        (20330131, Tet1),
        (20330201, Tet2),
        (20330202, Tet3),
        (20330214, RamGieng),
        (20330409, GioTo),
        (20330513, PhatDan),
        (20330601, DoanNgo),
        (20330809, VuLan),
        (20330908, TrungThu),
        (20340211, OngTao),
        (20340218, GiaoThua),
        (20340219, Tet1),
        (20340220, Tet2),
        (20340221, Tet3),
        (20340305, RamGieng),
        (20340428, GioTo),
        (20340601, PhatDan),
        (20340620, DoanNgo),
        (20340828, VuLan),
        (20340926, TrungThu),
        (20350131, OngTao),
        (20350207, GiaoThua),
        (20350208, Tet1),
        (20350209, Tet2),
        (20350210, Tet3),
        (20350222, RamGieng),
        (20350417, GioTo),
        (20350522, PhatDan),
        (20350610, DoanNgo),
        (20350818, VuLan),
        (20350916, TrungThu),
    ]
};

#[derive(Clone, Copy, Debug)]
enum Holiday {
    /// 23 tháng Chạp.
    OngTao,
    /// Last day of tháng Chạp (29 or 30).
    GiaoThua,
    Tet1,
    Tet2,
    Tet3,
    /// 15 Giêng.
    RamGieng,
    /// 10/3.
    GioTo,
    /// 15/4.
    PhatDan,
    /// 5/5.
    DoanNgo,
    /// 15/7.
    VuLan,
    /// 15/8.
    TrungThu,
}

#[test]
fn owner_ics_lunar_holidays_2025_to_2035() {
    // § 4.5 check (1): every lunar holiday of the owner's ICS.
    assert_eq!(ICS.len(), 11 * 11);
    for &(ymd, kind) in ICS {
        let solar = d(
            (ymd / 10_000) as i32,
            (ymd / 100 % 100) as u8,
            (ymd % 100) as u8,
        );
        let y = solar.year();
        let (year, month, day) = match kind {
            Holiday::OngTao => (y - 1, 12, 23),
            Holiday::GiaoThua => (y - 1, 12, lunar_month_days(y - 1, 12, false, VN).unwrap()),
            Holiday::Tet1 => (y, 1, 1),
            Holiday::Tet2 => (y, 1, 2),
            Holiday::Tet3 => (y, 1, 3),
            Holiday::RamGieng => (y, 1, 15),
            Holiday::GioTo => (y, 3, 10),
            Holiday::PhatDan => (y, 4, 15),
            Holiday::DoanNgo => (y, 5, 5),
            Holiday::VuLan => (y, 7, 15),
            Holiday::TrungThu => (y, 8, 15),
        };
        both_ways(solar, l(year, month, day, false));
    }
}

#[test]
fn known_leap_months() {
    // Leap months 2001–2033 (Vietnam, UTC+7). The 2033 leap 11 is the case
    // that troubles many converters. Each agrees with an independent
    // computation of the same rules from PyEphem (see README).
    let expected = [
        (2001, Some(4)),
        (2002, None),
        (2004, Some(2)),
        (2006, Some(7)),
        (2009, Some(5)),
        (2012, Some(4)),
        (2014, Some(9)),
        (2017, Some(6)),
        (2020, Some(4)),
        (2023, Some(2)),
        (2025, Some(6)),
        (2026, None),
        (2027, None),
        (2028, Some(5)),
        (2031, Some(3)),
        (2033, Some(11)),
    ];
    for (y, leap) in expected {
        assert_eq!(leap_month(y, VN), leap, "{y}");
    }
    assert_eq!(tet(2033, VN), Some(d(2033, 1, 31)));
    assert_eq!(tet(2034, VN), Some(d(2034, 2, 19)));
}

#[test]
fn every_day_1900_to_2100_round_trips() {
    // Structure checks over the whole range: lunar → solar inverts solar →
    // lunar, days run 1..=29 or 30 without gaps, each lunar year has 12 or 13
    // months, and Tết falls between 21/1 and 20/2.
    let first = d(*SUPPORTED_YEARS.start(), 1, 1);
    let last = d(*SUPPORTED_YEARS.end(), 12, 31);
    let mut prev = lunar_from_solar(first, VN).unwrap();
    let mut months_in_year = 0;
    let mut day = first.add_days(1);
    while day <= last {
        let lunar = lunar_from_solar(day, VN).unwrap();
        assert_eq!(solar_from_lunar(lunar, VN), Some(day), "{day:?}");
        if lunar.day == 1 {
            assert!(prev.day == 29 || prev.day == 30, "{day:?} {prev:?}");
            months_in_year += 1;
            if lunar.month == 1 && !lunar.leap {
                assert_eq!(lunar.year, prev.year + 1);
                assert!(
                    (d(day.year(), 1, 21)..=d(day.year(), 2, 20)).contains(&day),
                    "{day:?}"
                );
                if day.year() > 1900 {
                    assert!(months_in_year == 12 || months_in_year == 13, "{day:?}");
                }
                months_in_year = 0;
            }
        } else {
            assert_eq!(lunar.day, prev.day + 1, "{day:?}");
            assert_eq!((lunar.month, lunar.leap), (prev.month, prev.leap));
        }
        prev = lunar;
        day = day.add_days(1);
    }
    assert_eq!(lunar_from_solar(d(1899, 12, 31), VN), None);
    assert_eq!(lunar_from_solar(d(2101, 1, 1), VN), None);
}

#[test]
fn month_grid_of_december_2026() {
    let grid = month_grid(2026, 12, VN).unwrap();
    assert_eq!(grid.len(), 31);
    assert_eq!(grid[16].solar, d(2026, 12, 17));
    assert_eq!(grid[16].lunar, l(2026, 11, 9, false));
    // New moon of 9/12/2026 (00:51 UTC): 1/11 Bính Ngọ.
    assert_eq!(grid[8].lunar, l(2026, 11, 1, false));
    assert_eq!(grid[21].term, Some(SolarTerm::DongChi));
    assert_eq!(grid[6].term, Some(SolarTerm::DaiTuyet));
    assert_eq!(grid.iter().filter(|g| g.term.is_some()).count(), 2);
    assert!(month_grid(2026, 13, VN).is_none());
}

#[test]
fn solar_terms_2027() {
    // Lập xuân 4/2/2027, Đông chí 22/12/2027 at UTC+7 (PyEphem gives the
    // same days).
    assert_eq!(solar_term_date(2027, SolarTerm::LapXuan, VN), d(2027, 2, 4));
    assert_eq!(
        solar_term_date(2027, SolarTerm::DongChi, VN),
        d(2027, 12, 22)
    );
}

// --- Sun and Moon for Ho Chi Minh City -------------------------------------

fn hm(seconds: Option<i32>) -> (u8, u8) {
    SunTimes::hm(seconds.unwrap())
}

fn minutes_apart(a: (u8, u8), b: (u8, u8)) -> i32 {
    let m = |x: (u8, u8)| i32::from(x.0) * 60 + i32::from(x.1);
    (m(a) - m(b)).abs()
}

#[test]
fn sun_times_ho_chi_minh_city() {
    let (lat, lon) = HCMC;
    // Published, to the minute (newkerala.com "Ho Chi Minh City time now",
    // 6/12/2026): sunrise 05:58, sunset 17:29. Sites truncate or round, so
    // one minute of tolerance.
    let s = sun_times(d(2026, 12, 6), lat, lon, VN);
    assert!(minutes_apart(hm(s.sunrise), (5, 58)) <= 1);
    assert!(minutes_apart(hm(s.sunset), (17, 29)) <= 1);
    // Day length: 12 h 46 min on 21/6/2026, 11 h 30 min on 22/12/2026
    // (sunrisesunset.io "Ho Chi Minh City sunrise and sunset times, 2026").
    for (date, minutes) in [
        (d(2026, 6, 21), 12 * 60 + 46),
        (d(2026, 12, 22), 11 * 60 + 30),
    ] {
        let s = sun_times(date, lat, lon, VN);
        let len = (s.sunset.unwrap() - s.sunrise.unwrap()) / 60;
        assert!((len - minutes).abs() <= 1, "{date:?} {len}");
    }
    // To the second against PyEphem 4.2.1 (same 0.8333° horizon); the
    // largest gap over 1900–2100 sampled every 37 days was 5 s.
    let oracle = [
        (
            d(2026, 12, 6),
            5 * 3600 + 58 * 60 + 20,
            17 * 3600 + 29 * 60 + 46,
        ),
        (
            d(2026, 6, 21),
            5 * 3600 + 32 * 60 + 16,
            18 * 3600 + 17 * 60 + 37,
        ),
        (
            d(2026, 3, 20),
            5 * 3600 + 57 * 60 + 36,
            18 * 3600 + 3 * 60 + 59,
        ),
        (
            d(2026, 12, 22),
            6 * 3600 + 6 * 60 + 42,
            17 * 3600 + 36 * 60 + 31,
        ),
    ];
    for (date, rise, set) in oracle {
        let s = sun_times(date, lat, lon, VN);
        assert!((s.sunrise.unwrap() - rise).abs() <= 10, "{date:?} {s:?}");
        assert!((s.sunset.unwrap() - set).abs() <= 10, "{date:?} {s:?}");
        assert!(s.sunrise.unwrap() < s.noon && s.noon < s.sunset.unwrap());
    }
}

#[test]
fn polar_night_has_no_sunrise() {
    let s = sun_times(d(2026, 12, 21), 80.0, 15.0, 60);
    assert_eq!((s.sunrise, s.sunset), (None, None));
}

#[test]
fn moon_phases_2026_against_usno() {
    // US Naval Observatory "Phases of the Moon 2026" and timeanddate.com
    // (via livescience.com, skyatnightmagazine.com), UTC to the minute:
    let published = [
        (Principal::FullMoon, 1_767_434_520), // 3/1/2026 10:02
        (Principal::NewMoon, 1_768_765_920),  // 18/1/2026 19:52
        (Principal::FullMoon, 1_769_983_740), // 1/2/2026 22:09
        (Principal::NewMoon, 1_771_329_660),  // 17/2/2026 12:01
        (Principal::FullMoon, 1_772_537_820), // 3/3/2026 11:37
        (Principal::FullMoon, 1_787_890_680), // 28/8/2026 04:18
        (Principal::FullMoon, 1_798_075_680), // 24/12/2026 01:28
    ];
    for (kind, at) in published {
        let found = principal_phases_between(at - 3 * 3600, at + 3 * 3600);
        assert_eq!(found.len(), 1, "{at}");
        assert_eq!(found[0].kind, kind);
        // The published minute is truncated or rounded: 90 s covers both.
        assert!((found[0].unix - at).abs() <= 90, "{at}: {}", found[0].unix);
    }
}

#[test]
fn moon_phase_names_and_light() {
    // 24/12/2026 08:28 at UTC+7 is the full moon itself.
    let full = moon_phase(1_798_075_680, VN);
    assert_eq!(full.name, PhaseName::FullMoon);
    assert!(full.illumination > 0.99);
    assert!((full.age_days - 15.0).abs() < 1.0);
    // 18/12/2026 noon UTC+7: after the first quarter of 17/12 (05:42 UTC).
    let waxing = moon_phase(1_797_570_000, VN);
    assert_eq!(waxing.name, PhaseName::WaxingGibbous);
    assert!(waxing.illumination > 0.5 && waxing.illumination < 0.8);
    // New moon of 9/12/2026 00:51 UTC: the whole local day is "new moon".
    let new = moon_phase(1_796_774_400, VN); // 9/12/2026 00:00 UTC
    assert_eq!(new.name, PhaseName::NewMoon);
    assert!(new.illumination < 0.01);
}
