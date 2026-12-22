//! `holidays` (contract B1): Vietnam's holidays and the days people mark,
//! computed. The fixed days and the lunar ones come from the tables below
//! and `qplat-astro`; the days off the Government sets each year come from
//! `[[days_off]]` in the config. [`upcoming`] merges them with the config
//! occasions.
//!
//! Nothing is fetched: the list covers [`YEARS_AHEAD`] years and is made
//! again after each midnight, so it never ages and never fails.

use std::collections::BTreeSet;

use jiff::civil::Date;
use qdash_config::model::{DayOff, YearDay};
use qplat_astro::{LunarDate, SolarDate, solar_from_lunar, tet};
use serde::{Deserialize, Serialize};

use super::Setup;
use super::occasions::{OccasionDay, jdn};
use crate::http::FetchError;
use crate::source::{FetchCx, Fetched, Policy, Source, Update};

/// The config id.
pub const ID: &str = "holidays";
/// `true`: R1-04 landed the adapter.
pub const BUILT: bool = true;

/// Years computed after this one; one before it, for the month grid.
pub const YEARS_AHEAD: i16 = 9;

/// Every event, by start date; stored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Holidays {
    pub events: Vec<Holiday>,
}

/// One event (all-day, possibly several days).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holiday {
    /// The slug of the name (`tet-nguyen-dan-mung-1`): the month grid's
    /// holiday id and the key of its English name ([`english`]).
    pub id: String,
    pub start: Date,
    /// Last day, inclusive.
    pub end: Date,
    pub kind: Kind,
    /// Vietnamese.
    pub name: String,
    /// The English name of a config day off. Without one it is shown in
    /// Vietnamese with `lang="vi"`.
    #[serde(default)]
    pub en: Option<String>,
}

/// A public day off, a day people mark, a day of the lunar calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    DayOff,
    Observance,
    Lunar,
    /// Only in a copy kept by a version before 1.4.0.
    Other,
}

impl Kind {
    /// Which of several events on one day the grid names first.
    fn rank(self) -> u8 {
        match self {
            Self::DayOff => 0,
            Self::Lunar => 1,
            Self::Observance => 2,
            Self::Other => 3,
        }
    }
}

impl Holiday {
    /// The English name, when it has one.
    pub fn english(&self) -> Option<&str> {
        self.en.as_deref().or_else(|| english(&self.id))
    }

    fn span(&self) -> i32 {
        jdn(self.end).saturating_sub(jdn(self.start))
    }
}

impl Holidays {
    /// The events that cover `date`, in list order.
    pub fn covering(&self, date: Date) -> impl Iterator<Item = &Holiday> {
        self.events
            .iter()
            .filter(move |e| e.start <= date && date <= e.end)
    }

    /// The month grid's holiday id for `date`: of the events covering it,
    /// the shortest (Tết Mùng 1 before the week of days off around it), then
    /// a day off before a lunar day before an observance.
    pub fn id_on(&self, date: Date) -> Option<&str> {
        self.covering(date)
            .min_by_key(|e| (e.span(), e.kind.rank()))
            .map(|e| e.id.as_str())
    }
}

/// The `holidays` envelope value of `/api/today`: the next days to count
/// down to, holidays and config occasions merged, soonest first.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Countdown {
    pub upcoming: Vec<Upcoming>,
}

/// One day in the countdown.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Upcoming {
    /// Holiday slug or occasion id.
    pub id: String,
    pub date: Date,
    /// Whole local days from today (0 = today).
    pub days_left: i32,
    pub name: Name,
    pub from: From,
}

/// A name in both languages; `en: None` shows `vi` with `lang="vi"`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Name {
    pub vi: String,
    pub en: Option<String>,
}

/// Where a countdown day comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum From {
    Holiday,
    Occasion,
}

/// Days of the solar calendar: month, day, name, kind.
#[rustfmt::skip]
const SOLAR_DAYS: [(u8, u8, &str, Kind); 14] = [
    (1, 1, "Tết Dương lịch", Kind::DayOff),
    (2, 3, "Ngày thành lập Đảng Cộng sản Việt Nam", Kind::Observance),
    (2, 14, "Lễ Tình nhân", Kind::Observance),
    (3, 8, "Quốc tế Phụ nữ", Kind::Observance),
    (4, 30, "Ngày Giải phóng miền Nam", Kind::DayOff),
    (5, 1, "Quốc tế Lao động", Kind::DayOff),
    (6, 1, "Quốc tế Thiếu nhi", Kind::Observance),
    (9, 2, "Quốc khánh", Kind::DayOff),
    (10, 20, "Ngày Phụ nữ Việt Nam", Kind::Observance),
    (11, 20, "Ngày Nhà giáo Việt Nam", Kind::Observance),
    (11, 24, "Ngày Văn hoá Việt Nam", Kind::DayOff),
    (12, 22, "Ngày thành lập Quân đội nhân dân Việt Nam", Kind::Observance),
    (12, 24, "Đêm Giáng sinh", Kind::Observance),
    (12, 25, "Lễ Giáng sinh", Kind::Observance),
];

/// Days of the lunar calendar (never in a leap month): month, day, name,
/// kind. Giao thừa, the eve of the first, is added in [`compute`].
#[rustfmt::skip]
const LUNAR_DAYS: [(u8, u8, &str, Kind); 10] = [
    (1, 1, "Tết Nguyên Đán (Mùng 1)", Kind::DayOff),
    (1, 2, "Mùng 2 Tết", Kind::DayOff),
    (1, 3, "Mùng 3 Tết", Kind::DayOff),
    (1, 15, "Rằm tháng Giêng", Kind::Lunar),
    (3, 10, "Giỗ Tổ Hùng Vương", Kind::DayOff),
    (4, 15, "Lễ Phật đản", Kind::Lunar),
    (5, 5, "Tết Đoan ngọ", Kind::Lunar),
    (7, 15, "Lễ Vu Lan", Kind::Lunar),
    (8, 15, "Tết Trung thu", Kind::Lunar),
    (12, 23, "Ông Công Ông Táo", Kind::Lunar),
];

/// English names of the fixed tables, by slug.
const ENGLISH: &[(&str, &str)] = &[
    ("dem-giang-sinh", "Christmas Eve"),
    ("giao-thua", "Lunar New Year's Eve"),
    ("gio-to-hung-vuong", "Hùng Kings' Commemoration Day"),
    ("le-giang-sinh", "Christmas Day"),
    ("le-phat-dan", "Buddha's Birthday"),
    ("le-tinh-nhan", "Valentine's Day"),
    ("le-vu-lan", "Vu Lan Festival"),
    ("mung-2-tet", "Second day of Tết"),
    ("mung-3-tet", "Third day of Tết"),
    ("ngay-giai-phong-mien-nam", "Reunification Day"),
    ("ngay-nha-giao-viet-nam", "Vietnamese Teachers' Day"),
    ("ngay-phu-nu-viet-nam", "Vietnamese Women's Day"),
    (
        "ngay-thanh-lap-dang-cong-san-viet-nam",
        "Founding Day of the Communist Party of Vietnam",
    ),
    (
        "ngay-thanh-lap-quan-doi-nhan-dan-viet-nam",
        "Founding Day of the Vietnam People's Army",
    ),
    ("ngay-van-hoa-viet-nam", "Vietnamese Culture Day"),
    ("ong-cong-ong-tao", "Kitchen Gods' Day"),
    ("quoc-khanh", "National Day"),
    ("quoc-te-lao-dong", "International Labour Day"),
    ("quoc-te-phu-nu", "International Women's Day"),
    ("quoc-te-thieu-nhi", "International Children's Day"),
    ("ram-thang-gieng", "First Full Moon Festival"),
    ("tet-doan-ngo", "Đoan Ngọ Festival"),
    ("tet-duong-lich", "New Year's Day"),
    ("tet-nguyen-dan-mung-1", "Tết (Lunar New Year)"),
    ("tet-trung-thu", "Mid-Autumn Festival"),
];

/// The English name of a holiday slug, when it has one.
pub fn english(id: &str) -> Option<&'static str> {
    ENGLISH.iter().find(|(k, _)| *k == id).map(|(_, v)| *v)
}

/// The next `limit` days from `today`: holidays starting today or later and
/// the occasions given (those with `countdown`, dated today or later), by
/// date. On a date that has an occasion, the occasion stands for the day and
/// the holidays of that date are left out (the owner's name wins, and one
/// day never takes two lines). Several holidays on one date: day off first.
pub fn upcoming(
    holidays: Option<&Holidays>,
    occasions: &[OccasionDay],
    today: Date,
    limit: usize,
) -> Vec<Upcoming> {
    let t = jdn(today);
    let mut out: Vec<(Upcoming, u8)> = Vec::new();
    for o in occasions.iter().filter(|o| o.countdown && o.date >= today) {
        if out.iter().any(|(u, _)| u.id == o.id && u.date == o.date) {
            continue;
        }
        out.push((
            Upcoming {
                id: o.id.clone(),
                date: o.date,
                days_left: jdn(o.date).saturating_sub(t),
                name: o.name.clone(),
                from: From::Occasion,
            },
            0,
        ));
    }
    let taken: BTreeSet<Date> = out.iter().map(|(u, _)| u.date).collect();
    for e in holidays.map_or(&[][..], |h| &h.events[..]) {
        if e.start < today || taken.contains(&e.start) {
            continue;
        }
        out.push((
            Upcoming {
                id: e.id.clone(),
                date: e.start,
                days_left: jdn(e.start).saturating_sub(t),
                name: Name {
                    vi: e.name.clone(),
                    en: e.english().map(str::to_owned),
                },
                from: From::Holiday,
            },
            e.kind.rank().saturating_add(1),
        ));
    }
    // Stable: list order breaks the remaining ties.
    out.sort_by_key(|(u, rank)| (u.date, *rank));
    out.into_iter().take(limit).map(|(u, _)| u).collect()
}

/// Every holiday that starts in `years`, with the config's days off, by
/// date. Two entries with one name on one day count once.
pub fn compute(
    years: std::ops::RangeInclusive<i16>,
    days_off: &[(YearDay, YearDay, Name)],
    offset_min: i32,
) -> Holidays {
    let mut events = Vec::new();
    let mut add = |start: Option<Date>, end: Option<Date>, name: &str, en: Option<&str>, kind| {
        if let (Some(start), Some(end)) = (start, end) {
            events.push(Holiday {
                id: slug(name),
                start,
                end,
                kind,
                name: name.to_owned(),
                en: en.map(str::to_owned),
            });
        }
    };
    for year in years {
        for (month, day, name, kind) in SOLAR_DAYS {
            let d = date((year, month, day));
            add(d, d, name, None, kind);
        }
        let solar = |d: SolarDate| {
            let d = date((i16::try_from(d.year()).ok()?, d.month(), d.day()))?;
            (d.year() == year).then_some(d)
        };
        // The last days of a lunar year fall in the next solar year.
        let year = i32::from(year);
        for lunar_year in [year.saturating_sub(1), year] {
            for (month, day, name, kind) in LUNAR_DAYS {
                let lunar = LunarDate {
                    year: lunar_year,
                    month,
                    day,
                    leap: false,
                };
                let d = solar_from_lunar(lunar, offset_min).and_then(solar);
                add(d, d, name, None, kind);
            }
            let eve =
                tet(lunar_year.saturating_add(1), offset_min).and_then(|t| solar(t.add_days(-1)));
            add(eve, eve, "Giao thừa", None, Kind::Lunar);
        }
    }
    for (start, end, name) in days_off {
        add(
            date(*start),
            date(*end),
            &name.vi,
            name.en.as_deref(),
            Kind::DayOff,
        );
    }
    events.sort_by(|a, b| (a.start, a.end, &a.name).cmp(&(b.start, b.end, &b.name)));
    let mut seen = BTreeSet::new();
    events.retain(|e| seen.insert((e.start, e.id.clone())));
    Holidays { events }
}

fn date((year, month, day): YearDay) -> Option<Date> {
    Date::new(year, i8::try_from(month).ok()?, i8::try_from(day).ok()?).ok()
}

/// `Tết Nguyên Đán (Mùng 1)` → `tet-nguyen-dan-mung-1`.
fn slug(name: &str) -> String {
    const PLAIN: [(char, &str); 7] = [
        ('a', "àáảãạăằắẳẵặâầấẩẫậ"),
        ('d', "đ"),
        ('e', "èéẻẽẹêềếểễệ"),
        ('i', "ìíỉĩị"),
        ('o', "òóỏõọôồốổỗộơờớởỡợ"),
        ('u', "ùúủũụưừứửữự"),
        ('y', "ỳýỷỹỵ"),
    ];
    let mut out = String::with_capacity(name.len());
    for c in name.chars().flat_map(char::to_lowercase) {
        let c = PLAIN
            .iter()
            .find(|(_, set)| set.contains(c))
            .map_or(c, |(plain, _)| *plain);
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.truncate(out.trim_end_matches('-').len());
    out
}

/// The adapter for `setup`.
pub fn adapter(setup: &Setup<'_>) -> impl Source<Value = Holidays> + use<> {
    Adapter {
        policy: setup.policy.clone(),
        offset_min: setup.offset_min,
        days_off: days_off(setup.days_off),
    }
}

/// `[[days_off]]` as [`compute`] takes it.
pub fn days_off(config: &[DayOff]) -> Vec<(YearDay, YearDay, Name)> {
    config
        .iter()
        .filter_map(|d| {
            let (start, end) = d.dates()?;
            Some((start, end, super::occasions::name(d.name.get_ref())))
        })
        .collect()
}

struct Adapter {
    policy: Policy,
    offset_min: i32,
    days_off: Vec<(YearDay, YearDay, Name)>,
}

impl Source for Adapter {
    type Value = Holidays;

    fn id(&self) -> &'static str {
        ID
    }

    fn policy(&self) -> Policy {
        self.policy.clone()
    }

    async fn fetch(&self, cx: &FetchCx<Holidays>) -> Result<Update<Holidays>, FetchError> {
        let now = cx.now();
        let year = cx.zone.date(now).year();
        let years = year.saturating_sub(1)..=year.saturating_add(YEARS_AHEAD);
        let value = compute(years, &self.days_off, self.offset_min);
        Ok(Update::New(Fetched::new(value, now)))
    }

    fn is_empty(&self, value: &Holidays) -> bool {
        is_empty(value)
    }

    fn same(&self, old: &Holidays, new: &Holidays) -> bool {
        old == new
    }
}

/// One line for `qdash check-sources`.
pub fn describe(v: &Holidays) -> String {
    format!("{} days, computed", v.events.len())
}

/// A calendar without events (only ever held from an old copy).
pub fn is_empty(v: &Holidays) -> bool {
    v.events.is_empty()
}
