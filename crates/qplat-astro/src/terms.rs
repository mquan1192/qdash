//! The 24 solar terms (tiết khí): the sun's apparent longitude crossing each
//! multiple of 15°. A term starts on the local day that contains the crossing.

use crate::date::{SolarDate, local_day, local_midnight};
use crate::meeus::{sun_longitude, sun_longitude_crossing, tt_to_ut, ut_to_tt};

/// The 24 solar terms in Gregorian calendar order (Tiểu hàn in early January
/// first). The 12 principal terms (trung khí) are the multiples of 30°.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SolarTerm {
    TieuHan,
    DaiHan,
    LapXuan,
    VuThuy,
    KinhTrap,
    XuanPhan,
    ThanhMinh,
    CocVu,
    LapHa,
    TieuMan,
    MangChung,
    HaChi,
    TieuThu,
    DaiThu,
    LapThu,
    XuThu,
    BachLo,
    ThuPhan,
    HanLo,
    SuongGiang,
    LapDong,
    TieuTuyet,
    DaiTuyet,
    DongChi,
}

impl SolarTerm {
    /// All terms in calendar order.
    pub const ALL: [Self; 24] = [
        Self::TieuHan,
        Self::DaiHan,
        Self::LapXuan,
        Self::VuThuy,
        Self::KinhTrap,
        Self::XuanPhan,
        Self::ThanhMinh,
        Self::CocVu,
        Self::LapHa,
        Self::TieuMan,
        Self::MangChung,
        Self::HaChi,
        Self::TieuThu,
        Self::DaiThu,
        Self::LapThu,
        Self::XuThu,
        Self::BachLo,
        Self::ThuPhan,
        Self::HanLo,
        Self::SuongGiang,
        Self::LapDong,
        Self::TieuTuyet,
        Self::DaiTuyet,
        Self::DongChi,
    ];

    /// Position in calendar order, 0 = Tiểu hàn.
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Sun's apparent longitude at the start of the term, degrees.
    #[must_use]
    pub const fn longitude(self) -> u16 {
        // Tiểu hàn is at 285°; each term adds 15°.
        (285 + 15 * self as u16) % 360
    }

    /// `true` for the 12 principal terms (trung khí).
    #[must_use]
    pub const fn is_principal(self) -> bool {
        self.longitude().is_multiple_of(30)
    }

    /// The term that starts at `longitude` degrees (a multiple of 15).
    const fn from_sector(sector: usize) -> Self {
        // Sector 0 is 0° (Xuân phân, calendar index 5).
        Self::ALL[(sector + 5) % 24]
    }

    /// Stable ASCII key, for message catalogues (for example `dong-chi`).
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::TieuHan => "tieu-han",
            Self::DaiHan => "dai-han",
            Self::LapXuan => "lap-xuan",
            Self::VuThuy => "vu-thuy",
            Self::KinhTrap => "kinh-trap",
            Self::XuanPhan => "xuan-phan",
            Self::ThanhMinh => "thanh-minh",
            Self::CocVu => "coc-vu",
            Self::LapHa => "lap-ha",
            Self::TieuMan => "tieu-man",
            Self::MangChung => "mang-chung",
            Self::HaChi => "ha-chi",
            Self::TieuThu => "tieu-thu",
            Self::DaiThu => "dai-thu",
            Self::LapThu => "lap-thu",
            Self::XuThu => "xu-thu",
            Self::BachLo => "bach-lo",
            Self::ThuPhan => "thu-phan",
            Self::HanLo => "han-lo",
            Self::SuongGiang => "suong-giang",
            Self::LapDong => "lap-dong",
            Self::TieuTuyet => "tieu-tuyet",
            Self::DaiTuyet => "dai-tuyet",
            Self::DongChi => "dong-chi",
        }
    }

    /// Vietnamese name with its marks.
    #[must_use]
    pub const fn name_vi(self) -> &'static str {
        match self {
            Self::TieuHan => "Tiểu hàn",
            Self::DaiHan => "Đại hàn",
            Self::LapXuan => "Lập xuân",
            Self::VuThuy => "Vũ thủy",
            Self::KinhTrap => "Kinh trập",
            Self::XuanPhan => "Xuân phân",
            Self::ThanhMinh => "Thanh minh",
            Self::CocVu => "Cốc vũ",
            Self::LapHa => "Lập hạ",
            Self::TieuMan => "Tiểu mãn",
            Self::MangChung => "Mang chủng",
            Self::HaChi => "Hạ chí",
            Self::TieuThu => "Tiểu thử",
            Self::DaiThu => "Đại thử",
            Self::LapThu => "Lập thu",
            Self::XuThu => "Xử thử",
            Self::BachLo => "Bạch lộ",
            Self::ThuPhan => "Thu phân",
            Self::HanLo => "Hàn lộ",
            Self::SuongGiang => "Sương giáng",
            Self::LapDong => "Lập đông",
            Self::TieuTuyet => "Tiểu tuyết",
            Self::DaiTuyet => "Đại tuyết",
            Self::DongChi => "Đông chí",
        }
    }
}

/// Sun's apparent longitude at local midnight that starts the day `jdn`.
pub(crate) fn longitude_at_day_start(jdn: i32, offset_min: i32) -> f64 {
    sun_longitude(ut_to_tt(local_midnight(jdn, offset_min)))
}

/// The term that starts on `date` (local day), if any.
#[must_use]
pub fn solar_term_on(date: SolarDate, offset_min: i32) -> Option<SolarTerm> {
    let j = date.jdn();
    let a = (longitude_at_day_start(j, offset_min) / 15.0).floor() as usize;
    let b = (longitude_at_day_start(j + 1, offset_min) / 15.0).floor() as usize;
    (a != b).then(|| SolarTerm::from_sector(b % 24))
}

/// The term in force on `date`: the last term that started on or before it.
#[must_use]
pub fn solar_term_of(date: SolarDate, offset_min: i32) -> SolarTerm {
    let end = longitude_at_day_start(date.jdn() + 1, offset_min);
    SolarTerm::from_sector((end / 15.0).floor() as usize % 24)
}

/// The local day on which `term` starts in Gregorian `year`.
#[must_use]
pub fn solar_term_date(year: i32, term: SolarTerm, offset_min: i32) -> SolarDate {
    // Search from 1 January local midnight; every term falls once a year,
    // and Tiểu hàn never before 4 January.
    let start = SolarDate::new(year, 1, 1).map_or(0, SolarDate::jdn);
    let jd_tt = ut_to_tt(local_midnight(start, offset_min));
    let hit = sun_longitude_crossing(f64::from(term.longitude()), jd_tt);
    SolarDate::from_jdn(local_day(tt_to_ut(hit), offset_min))
}

/// `true` when the local days `[start, end)` contain the start of a
/// principal term.
pub(crate) fn has_principal_term(start: i32, end: i32, offset_min: i32) -> bool {
    let a = (longitude_at_day_start(start, offset_min) / 30.0).floor();
    let b = (longitude_at_day_start(end, offset_min) / 30.0).floor();
    a != b
}

/// Local day of the December solstice (sun at 270°) of Gregorian `year`.
pub(crate) fn winter_solstice_day(year: i32, offset_min: i32) -> i32 {
    solar_term_date(year, SolarTerm::DongChi, offset_min).jdn()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::VN_OFFSET_MIN;

    fn d(y: i32, m: u8, day: u8) -> SolarDate {
        SolarDate::new(y, m, day).unwrap()
    }

    #[test]
    fn longitudes_and_principal_terms() {
        assert_eq!(SolarTerm::TieuHan.longitude(), 285);
        assert_eq!(SolarTerm::XuanPhan.longitude(), 0);
        assert_eq!(SolarTerm::DongChi.longitude(), 270);
        let principal: Vec<_> = SolarTerm::ALL.iter().filter(|t| t.is_principal()).collect();
        assert_eq!(principal.len(), 12);
        assert!(SolarTerm::DongChi.is_principal());
        assert!(!SolarTerm::LapXuan.is_principal());
    }

    #[test]
    fn terms_of_2026_at_utc7() {
        // Each term falls once in the year and in calendar order.
        let mut prev = d(2026, 1, 1);
        for term in SolarTerm::ALL {
            let day = solar_term_date(2026, term, VN_OFFSET_MIN);
            assert!(day > prev, "{term:?} {day:?}");
            assert_eq!(day.year(), 2026);
            assert_eq!(solar_term_on(day, VN_OFFSET_MIN), Some(term));
            assert_eq!(solar_term_of(day, VN_OFFSET_MIN), term);
            prev = day;
        }
        // 2026: equinox 20/3, solstices 21/6 and 22/12 (UTC+7).
        assert_eq!(
            solar_term_date(2026, SolarTerm::XuanPhan, VN_OFFSET_MIN),
            d(2026, 3, 20)
        );
        assert_eq!(
            solar_term_date(2026, SolarTerm::HaChi, VN_OFFSET_MIN),
            d(2026, 6, 21)
        );
        assert_eq!(
            solar_term_date(2026, SolarTerm::DongChi, VN_OFFSET_MIN),
            d(2026, 12, 22)
        );
        assert_eq!(solar_term_on(d(2026, 12, 21), VN_OFFSET_MIN), None);
        assert_eq!(
            solar_term_of(d(2026, 12, 18), VN_OFFSET_MIN),
            SolarTerm::DaiTuyet
        );
    }
}
