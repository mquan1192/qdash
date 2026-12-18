//! `almanac`: QMystic `GET …/khk/api/lich-ngay` (contract B1, B1b), native
//! only. Task R1-03 builds the adapter (R1-PAYLOADS § 2): ETag revalidation,
//! expiry at the next local midnight, a daily cross-check with `qplat-astro`
//! (QMystic wins; a mismatch is logged), stable keys for the closed sets.
//!
//! Accepted only with `ok`, schema [`SCHEMA`] and today's date; a partial
//! answer (`hop` and `ky` null with a `YIJI_UNAVAILABLE` warning) is valid
//! and retried on the short steps. The solar term is not in `lich-ngay`: it
//! comes from `qplat-astro` (`/api/today` `lunar.solar_term`).
//!
//! Keys are the unaccented Vietnamese reading in kebab case, looked up by
//! the Han string (`tru`, `bao-quang`, `hai-trung-kim`, `dong-bac`,
//! `at-suu`); the page words come from Fluent (`calendar.ftl`).

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use super::{NotBuilt, Setup};
use crate::source::Source;

/// The config id.
pub const ID: &str = "almanac";
/// `true` once R1-03 lands the adapter.
pub const BUILT: bool = false;
/// The only `schema` value accepted.
pub const SCHEMA: &str = "KHK_LICH_NGAY_V1";

/// Today's almanac; stored, and the `almanac` envelope value of `/api/today`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Almanac {
    /// The day the answer is for (must be today at the configured offset).
    pub date: Date,
    /// QMystic's lunar date (cross-checked with `qplat-astro`).
    pub lunar: Lunar,
    pub can_chi: CanChi,
    pub quality: Quality,
    /// The day's god (`than`), key: `bao-quang`, `thien-hinh`, …
    pub god: String,
    /// Trực of the day; `null` is allowed by QMystic (never seen).
    pub truc: Option<Truc>,
    /// Nạp âm key (`hai-trung-kim`, …).
    pub nap_am: String,
    /// Ngũ hành of the day (the nạp âm's element).
    pub element: Element,
    /// Hợp: `None` in a partial answer (`YIJI_UNAVAILABLE`).
    pub good_for: Option<Vec<Activity>>,
    /// Kỵ: `None` in a partial answer.
    pub avoid: Option<Vec<Activity>>,
    pub directions: Directions,
    /// Tam Nương, Nguyệt Kỵ.
    pub folk: Vec<Folk>,
    /// The printed-almanac reading on a day a solar term begins.
    pub alt: Option<Alt>,
    pub tomorrow: Tomorrow,
    /// QMystic's source note, Vietnamese only (`lang="vi"` on `/en/`).
    pub note: String,
}

impl Almanac {
    /// Hợp and Kỵ are missing (partial answer).
    pub fn is_partial(&self) -> bool {
        self.good_for.is_none() || self.avoid.is_none()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lunar {
    pub day: u8,
    pub month: u8,
    pub leap: bool,
    /// Lunar year number (`date`'s year or the one before).
    pub year: i32,
}

/// Can chi keys (`at-suu`, `canh-ty`, `binh-ngo`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanChi {
    pub day: String,
    pub month: String,
    pub year: String,
}

/// Hoàng đạo or hắc đạo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Quality {
    HoangDao,
    HacDao,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Truc {
    /// `kien`, `tru`, `man`, … (12).
    pub key: String,
    /// QMystic's `tot`.
    pub good: bool,
}

/// Ngũ hành.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Element {
    Kim,
    Moc,
    Thuy,
    Hoa,
    Tho,
}

/// One activity of Hợp or Kỵ.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Activity {
    /// Key of the 26 known activities (`cung-te`, …); `None`: a phrase
    /// QMystic added later, shown in Vietnamese and logged once.
    pub key: Option<String>,
    /// QMystic's Vietnamese text.
    pub vi: String,
}

/// The three directions; keys `bac`, `dong-bac`, `dong`, … (8 trigrams).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Directions {
    /// Hỷ thần.
    pub joy: String,
    /// Tài thần.
    pub wealth: String,
    /// Phúc thần.
    pub fortune: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Folk {
    TamNuong,
    NguyetKy,
}

/// QMystic's `alt`: the reading with the new month on a solar-term day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alt {
    /// Earthly-branch key of the new month (`ty`, `suu`, …).
    pub month_branch: String,
    /// Trực key.
    pub truc: String,
    /// God key.
    pub god: String,
    pub quality: Quality,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tomorrow {
    pub date: Date,
    pub god: String,
    pub quality: Quality,
}

/// The adapter for `setup` (stub until R1-03).
pub fn adapter(setup: &Setup<'_>) -> impl Source<Value = Almanac> + use<> {
    NotBuilt::new(ID, setup.policy.clone(), is_empty)
}

/// The almanac has no list: never `empty` once held.
pub fn is_empty(_: &Almanac) -> bool {
    false
}
