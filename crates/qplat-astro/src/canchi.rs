//! Sexagenary cycle (can chi) of the lunar year, the lunar month and the day.

use crate::date::SolarDate;

/// Heavenly stems (can), Giáp first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stem {
    Giap,
    At,
    Binh,
    Dinh,
    Mau,
    Ky,
    Canh,
    Tan,
    Nham,
    Quy,
}

/// Earthly branches (chi), Tý first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Branch {
    Ty,
    Suu,
    Dan,
    Mao,
    Thin,
    Ti,
    Ngo,
    Mui,
    Than,
    Dau,
    Tuat,
    Hoi,
}

impl Stem {
    pub const ALL: [Self; 10] = [
        Self::Giap,
        Self::At,
        Self::Binh,
        Self::Dinh,
        Self::Mau,
        Self::Ky,
        Self::Canh,
        Self::Tan,
        Self::Nham,
        Self::Quy,
    ];

    #[must_use]
    pub const fn name_vi(self) -> &'static str {
        match self {
            Self::Giap => "Giáp",
            Self::At => "Ất",
            Self::Binh => "Bính",
            Self::Dinh => "Đinh",
            Self::Mau => "Mậu",
            Self::Ky => "Kỷ",
            Self::Canh => "Canh",
            Self::Tan => "Tân",
            Self::Nham => "Nhâm",
            Self::Quy => "Quý",
        }
    }

    /// ASCII key, for message catalogues (English glosses of RQ-10).
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Giap => "giap",
            Self::At => "at",
            Self::Binh => "binh",
            Self::Dinh => "dinh",
            Self::Mau => "mau",
            Self::Ky => "ky",
            Self::Canh => "canh",
            Self::Tan => "tan",
            Self::Nham => "nham",
            Self::Quy => "quy",
        }
    }

    const fn from_index(i: i32) -> Self {
        Self::ALL[i.rem_euclid(10) as usize]
    }
}

impl Branch {
    pub const ALL: [Self; 12] = [
        Self::Ty,
        Self::Suu,
        Self::Dan,
        Self::Mao,
        Self::Thin,
        Self::Ti,
        Self::Ngo,
        Self::Mui,
        Self::Than,
        Self::Dau,
        Self::Tuat,
        Self::Hoi,
    ];

    #[must_use]
    pub const fn name_vi(self) -> &'static str {
        match self {
            Self::Ty => "Tý",
            Self::Suu => "Sửu",
            Self::Dan => "Dần",
            Self::Mao => "Mão",
            Self::Thin => "Thìn",
            Self::Ti => "Tỵ",
            Self::Ngo => "Ngọ",
            Self::Mui => "Mùi",
            Self::Than => "Thân",
            Self::Dau => "Dậu",
            Self::Tuat => "Tuất",
            Self::Hoi => "Hợi",
        }
    }

    /// ASCII key, for message catalogues (English glosses of RQ-10).
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Ty => "ty",
            Self::Suu => "suu",
            Self::Dan => "dan",
            Self::Mao => "mao",
            Self::Thin => "thin",
            Self::Ti => "ti",
            Self::Ngo => "ngo",
            Self::Mui => "mui",
            Self::Than => "than",
            Self::Dau => "dau",
            Self::Tuat => "tuat",
            Self::Hoi => "hoi",
        }
    }

    const fn from_index(i: i32) -> Self {
        Self::ALL[i.rem_euclid(12) as usize]
    }
}

/// A stem and a branch, for example Bính Ngọ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StemBranch {
    pub stem: Stem,
    pub branch: Branch,
}

impl StemBranch {
    /// Vietnamese name with its marks, for example "Bính Ngọ".
    #[must_use]
    pub fn name_vi(self) -> String {
        format!("{} {}", self.stem.name_vi(), self.branch.name_vi())
    }
}

/// Can chi of a lunar year (1984 = Giáp Tý, 2026 = Bính Ngọ).
#[must_use]
pub const fn year_stem_branch(lunar_year: i32) -> StemBranch {
    StemBranch {
        stem: Stem::from_index(lunar_year + 6),
        branch: Branch::from_index(lunar_year + 8),
    }
}

/// Can chi of a lunar month as the Vietnamese almanac counts it: month 1 is
/// a Dần month, its stem set by the year stem; a leap month takes the can chi
/// of the month it repeats, so the leap flag is not an input. `lunar_month`
/// is 1–12.
#[must_use]
pub const fn month_stem_branch(lunar_year: i32, lunar_month: u8) -> StemBranch {
    let year_stem = (lunar_year + 6).rem_euclid(10);
    let m = lunar_month as i32;
    StemBranch {
        stem: Stem::from_index(2 * year_stem + m + 1),
        branch: Branch::from_index(m + 1),
    }
}

/// Can chi of a day (17/12/2026 = Ất Sửu). The civil day is meant; the day
/// count does not depend on the time zone.
#[must_use]
pub const fn day_stem_branch(date: SolarDate) -> StemBranch {
    let j = date.jdn();
    StemBranch {
        stem: Stem::from_index(j + 9),
        branch: Branch::from_index(j + 1),
    }
}

/// The six auspicious double hours (giờ hoàng đạo) of a day with branch
/// `day`, from Tý on. The twelve double hours follow the cycle of twelve
/// day gods; six are auspicious, at steps 0, 1, 4, 5, 7 and 10 of the cycle.
/// The cycle starts at Thân on Tý and Ngọ days and two branches later for
/// each next pair (Sửu and Mùi: Tuất, Dần and Thân: Tý, and so on).
#[must_use]
pub fn auspicious_hours(day: Branch) -> [Branch; 6] {
    const STEPS: [i32; 6] = [0, 1, 4, 5, 7, 10];
    let start = 8 + 2 * (day as i32 % 6);
    let mut out = STEPS.map(|s| Branch::from_index(start + s));
    out.sort_by_key(|b| *b as i32);
    out
}

impl Branch {
    /// The double hour of the branch as local clock hours, start and end
    /// (Tý: 23 to 1, Sửu: 1 to 3, … Hợi: 21 to 23).
    #[must_use]
    pub const fn hours(self) -> (u8, u8) {
        let start = (self as i32 * 2 + 23) % 24;
        (start as u8, ((start + 2) % 24) as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn years() {
        assert_eq!(year_stem_branch(1984).name_vi(), "Giáp Tý");
        assert_eq!(year_stem_branch(2025).name_vi(), "Ất Tỵ");
        assert_eq!(year_stem_branch(2026).name_vi(), "Bính Ngọ");
        assert_eq!(year_stem_branch(2027).name_vi(), "Đinh Mùi");
        assert_eq!(year_stem_branch(1900).name_vi(), "Canh Tý");
        assert_eq!(year_stem_branch(2100).name_vi(), "Canh Thân");
    }

    #[test]
    fn months_follow_the_year_stem() {
        // Month 1 of Giáp/Kỷ years is Bính Dần, Ất/Canh Mậu Dần, Bính/Tân
        // Canh Dần, Đinh/Nhâm Nhâm Dần, Mậu/Quý Giáp Dần.
        assert_eq!(month_stem_branch(2024, 1).name_vi(), "Bính Dần");
        assert_eq!(month_stem_branch(2025, 1).name_vi(), "Mậu Dần");
        assert_eq!(month_stem_branch(2026, 1).name_vi(), "Canh Dần");
        assert_eq!(month_stem_branch(2027, 1).name_vi(), "Nhâm Dần");
        assert_eq!(month_stem_branch(2028, 1).name_vi(), "Giáp Dần");
        // Month 6 (and leap 6) of Ất Tỵ 2025: Quý Mùi.
        assert_eq!(month_stem_branch(2025, 6).name_vi(), "Quý Mùi");
        // Month 11 of Bính Ngọ: Canh Tý; month 12: Tân Sửu.
        assert_eq!(month_stem_branch(2026, 11).name_vi(), "Canh Tý");
        assert_eq!(month_stem_branch(2026, 12).name_vi(), "Tân Sửu");
    }

    #[test]
    fn days() {
        let d = |y, m, day| day_stem_branch(SolarDate::new(y, m, day).unwrap()).name_vi();
        assert_eq!(d(2026, 12, 17), "Ất Sửu");
        assert_eq!(d(2026, 12, 18), "Bính Dần");
        // Sixty days later the cycle repeats.
        assert_eq!(d(2027, 2, 15), "Ất Sửu");
    }

    #[test]
    fn auspicious_hours_by_day_branch() {
        use Branch::*;
        assert_eq!(auspicious_hours(Ty), [Ty, Suu, Mao, Ngo, Than, Dau]);
        assert_eq!(auspicious_hours(Ngo), auspicious_hours(Ty));
        assert_eq!(auspicious_hours(Suu), [Dan, Mao, Ti, Than, Tuat, Hoi]);
        assert_eq!(auspicious_hours(Dan), [Ty, Suu, Thin, Ti, Mui, Tuat]);
        assert_eq!(auspicious_hours(Mao), [Ty, Dan, Mao, Ngo, Mui, Dau]);
        assert_eq!(auspicious_hours(Thin), [Dan, Thin, Ti, Than, Dau, Hoi]);
        assert_eq!(auspicious_hours(Ti), [Suu, Thin, Ngo, Mui, Tuat, Hoi]);
        assert_eq!(auspicious_hours(Hoi), auspicious_hours(Ti));
        // 17/12/2026 is an Ất Sửu day
        let day = day_stem_branch(SolarDate::new(2026, 12, 17).unwrap()).branch;
        assert_eq!(auspicious_hours(day), [Dan, Mao, Ti, Than, Tuat, Hoi]);
    }

    #[test]
    fn double_hours_on_the_clock() {
        assert_eq!(Branch::Ty.hours(), (23, 1));
        assert_eq!(Branch::Suu.hours(), (1, 3));
        assert_eq!(Branch::Ngo.hours(), (11, 13));
        assert_eq!(Branch::Hoi.hours(), (21, 23));
    }
}
