//! Number, money, date and relative-time formatting for the two page
//! languages (RQ-10 decision 3): vi `1.234,5 ₫`, en `1,234.5 VND`. Also the
//! Fluent number formatter ([`fluent_vi`], [`fluent_en`]) that the i18n
//! facade installs, so `{ $n }` in a `.ftl` file prints the same digits.
//!
//! Own code, two locales only, no ICU. The output matches what the browser's
//! `Intl` gives for `vi` and `en-GB` on the same values (checked against
//! Node 22, ICU 78), so a script that updates a value live prints the same
//! text as the server (RQ-10 decision 6).
//!
//! Dates are plain civil dates: the caller applies the configured UTC offset
//! ([`DateTime::from_unix`]); there is no time-zone database.

use fluent_bundle::FluentValue;
use fluent_bundle::types::{FluentNumberOptions, FluentNumberStyle};

/// The two languages this formatter knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Locale {
    /// Vietnamese: `.` groups, `,` decimal, dates `dd/mm/yyyy`.
    Vi,
    /// English (British conventions, like the glossary): `,` groups, `.`
    /// decimal, dates `18 Dec 2026`.
    En,
}

impl Locale {
    /// `vi` → [`Locale::Vi`]; `en` → [`Locale::En`]; a region is ignored
    /// (`en-GB`). Any other tag → `None`.
    pub fn from_tag(tag: &str) -> Option<Self> {
        let primary = tag.split(['-', '_']).next().unwrap_or("");
        if primary.eq_ignore_ascii_case("vi") {
            Some(Self::Vi)
        } else if primary.eq_ignore_ascii_case("en") {
            Some(Self::En)
        } else {
            None
        }
    }

    /// The language tag: `vi` or `en`.
    pub fn tag(self) -> &'static str {
        match self {
            Self::Vi => "vi",
            Self::En => "en",
        }
    }

    fn separators(self) -> (char, char) {
        match self {
            Self::Vi => ('.', ','),
            Self::En => (',', '.'),
        }
    }
}

/// Fraction digits printed when the caller does not say (the `Intl` default).
const DEFAULT_MAX_FRACTION: usize = 3;
/// Rust prints at most this many fraction digits exactly; more is noise.
const FRACTION_CAP: usize = 20;
/// Printed for NaN and infinities, which no data source should produce.
const NOT_A_NUMBER: &str = "—";

/// A number with up to three fraction digits, trailing zeros dropped:
/// vi `1.234,5`, en `1,234.5`.
pub fn number(loc: Locale, value: f64) -> String {
    decimal(loc, value, 0, DEFAULT_MAX_FRACTION, true)
}

/// A number with exactly `digits` fraction digits: vi `1.234,50`.
pub fn fixed(loc: Locale, value: f64, digits: usize) -> String {
    decimal(loc, value, digits, digits, true)
}

/// A whole number: vi `26.420`, en `26,420`.
pub fn integer(loc: Locale, value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let grouped = group(&digits, loc.separators().0);
    if value < 0 {
        format!("-{grouped}")
    } else {
        grouped
    }
}

/// An amount in Vietnamese đồng: vi `1.234,5 ₫`, en `1,234.5 VND`
/// (05-ARCHITECTURE § i18n). Fraction digits as in [`number`].
pub fn money_vnd(loc: Locale, value: f64) -> String {
    with_currency(loc, number(loc, value))
}

/// A share as a percentage, `fraction` 0.015 → vi `1,5%`, en `1.5%`, with
/// at most `max_digits` fraction digits (like `Intl` `style: "percent"`).
pub fn percent(loc: Locale, fraction: f64, max_digits: usize) -> String {
    format!("{}%", decimal(loc, fraction * 100.0, 0, max_digits, true))
}

fn with_currency(loc: Locale, amount: String) -> String {
    match loc {
        Locale::Vi => format!("{amount} ₫"),
        Locale::En => format!("{amount} VND"),
    }
}

/// The core: round to `max_frac`, keep at least `min_frac`, group the
/// integer part.
fn decimal(loc: Locale, value: f64, min_frac: usize, max_frac: usize, grouping: bool) -> String {
    if !value.is_finite() {
        return NOT_A_NUMBER.to_owned();
    }
    let max_frac = max_frac.clamp(min_frac, FRACTION_CAP);
    let min_frac = min_frac.min(max_frac);
    let text = format!("{:.*}", max_frac, value.abs());
    let (int_part, frac_part) = match text.split_once('.') {
        Some((i, f)) => (i, f),
        None => (text.as_str(), ""),
    };
    let mut frac = frac_part.trim_end_matches('0');
    if frac.len() < min_frac {
        frac = &frac_part[..min_frac];
    }
    let (group_sep, dec_sep) = loc.separators();
    let mut out = String::with_capacity(text.len() + text.len() / 3 + 2);
    let is_zero = int_part.bytes().all(|b| b == b'0') && frac.bytes().all(|b| b == b'0');
    if value.is_sign_negative() && !is_zero {
        out.push('-');
    }
    if grouping {
        out.push_str(&group(int_part, group_sep));
    } else {
        out.push_str(int_part);
    }
    if !frac.is_empty() {
        out.push(dec_sep);
        out.push_str(frac);
    }
    out
}

fn group(digits: &str, sep: char) -> String {
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

/// Fluent number formatter for a Vietnamese bundle (`set_formatter`).
pub fn fluent_vi<M>(value: &FluentValue<'_>, _memoizer: &M) -> Option<String> {
    fluent_number(Locale::Vi, value)
}

/// Fluent number formatter for an English bundle (`set_formatter`).
pub fn fluent_en<M>(value: &FluentValue<'_>, _memoizer: &M) -> Option<String> {
    fluent_number(Locale::En, value)
}

/// Formats a Fluent number with the options `NUMBER()` may set:
/// `minimumFractionDigits`, `maximumFractionDigits`, `useGrouping`,
/// `style: "percent"` and `style: "currency"` with `currency: "VND"`.
/// Other values (strings) are left to Fluent.
fn fluent_number(loc: Locale, value: &FluentValue<'_>) -> Option<String> {
    let FluentValue::Number(n) = value else {
        return None;
    };
    let FluentNumberOptions {
        style,
        currency,
        use_grouping,
        minimum_fraction_digits,
        maximum_fraction_digits,
        ..
    } = &n.options;
    let min = minimum_fraction_digits.unwrap_or(0);
    let max = maximum_fraction_digits.unwrap_or(DEFAULT_MAX_FRACTION.max(min));
    Some(match style {
        FluentNumberStyle::Percent => {
            format!(
                "{}%",
                decimal(loc, n.value * 100.0, min, max, *use_grouping)
            )
        }
        FluentNumberStyle::Currency if currency.as_deref() == Some("VND") => {
            with_currency(loc, decimal(loc, n.value, min, max, *use_grouping))
        }
        // shortcut: only VND is a currency on the page; another code prints
        // as `1.234,5 USD`. Add a symbol table if a page ever needs one.
        FluentNumberStyle::Currency => match currency {
            Some(code) => format!("{} {code}", decimal(loc, n.value, min, max, *use_grouping)),
            None => decimal(loc, n.value, min, max, *use_grouping),
        },
        FluentNumberStyle::Decimal => decimal(loc, n.value, min, max, *use_grouping),
    })
}

/// Day of the week.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl Weekday {
    const ALL: [Self; 7] = [
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
        Self::Sunday,
    ];
}

/// A civil (proleptic Gregorian) date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

impl Date {
    /// A valid date, or `None` (month 1–12, day within the month).
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    pub fn year(self) -> i32 {
        self.year
    }

    pub fn month(self) -> u8 {
        self.month
    }

    pub fn day(self) -> u8 {
        self.day
    }

    /// The date `days` days after 1970-01-01.
    pub fn from_days_since_epoch(days: i64) -> Self {
        // Civil-from-days over 400-year eras of 146,097 days, with years
        // starting on 1 March so the leap day is the last day of a year.
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + i64::from(month <= 2);
        Self {
            // A u32 day count cannot leave the i32 year range; saturate anyway.
            year: i32::try_from(year).unwrap_or(if year < 0 { i32::MIN } else { i32::MAX }),
            month: month as u8,
            day: day as u8,
        }
    }

    /// Days since 1970-01-01 (negative before).
    pub fn days_since_epoch(self) -> i64 {
        let month = i64::from(self.month);
        let year = i64::from(self.year) - i64::from(month <= 2);
        let era = year.div_euclid(400);
        let yoe = year.rem_euclid(400);
        let mp = if month > 2 { month - 3 } else { month + 9 };
        let doy = (153 * mp + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    pub fn weekday(self) -> Weekday {
        // 1970-01-01 was a Thursday (index 3 from Monday).
        Weekday::ALL[(self.days_since_epoch() + 3).rem_euclid(7) as usize]
    }
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => 31,
    }
}

/// A civil date and time of day, already shifted to the wanted offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime {
    pub date: Date,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl DateTime {
    /// The civil time at `unix_secs` seen at a fixed `utc_offset_secs`
    /// (`25_200` for UTC+7).
    pub fn from_unix(unix_secs: i64, utc_offset_secs: i32) -> Self {
        let local = unix_secs.saturating_add(i64::from(utc_offset_secs));
        let secs = local.rem_euclid(86_400);
        Self {
            date: Date::from_days_since_epoch(local.div_euclid(86_400)),
            hour: (secs / 3_600) as u8,
            minute: (secs % 3_600 / 60) as u8,
            second: (secs % 60) as u8,
        }
    }
}

const VI_WEEKDAYS: [&str; 7] = [
    "Thứ Hai",
    "Thứ Ba",
    "Thứ Tư",
    "Thứ Năm",
    "Thứ Sáu",
    "Thứ Bảy",
    "Chủ Nhật",
];
const EN_WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
const EN_MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// The name of a weekday: vi `Thứ Sáu`, `Chủ Nhật`; en `Friday`.
pub fn weekday_name(loc: Locale, day: Weekday) -> &'static str {
    let i = day as usize;
    match loc {
        Locale::Vi => VI_WEEKDAYS[i],
        Locale::En => EN_WEEKDAYS[i],
    }
}

/// A short date: vi `18/12/2026`, en `18 Dec 2026`.
pub fn date(loc: Locale, d: Date) -> String {
    match loc {
        Locale::Vi => format!("{:02}/{:02}/{}", d.day, d.month, d.year),
        Locale::En => format!(
            "{} {} {}",
            d.day,
            &EN_MONTHS[usize::from(d.month) - 1][..3],
            d.year
        ),
    }
}

/// Day and month only: vi `18/12`, en `18 Dec`.
pub fn day_month(loc: Locale, d: Date) -> String {
    match loc {
        Locale::Vi => format!("{:02}/{:02}", d.day, d.month),
        Locale::En => format!("{} {}", d.day, &EN_MONTHS[usize::from(d.month) - 1][..3]),
    }
}

/// A full date with the weekday: vi `Thứ Sáu, 18 tháng 12, 2026` (the
/// CLDR "full" pattern), en `Fri, 18 December 2026` (the weekday short, so
/// the line fits beside the clock).
pub fn date_long(loc: Locale, d: Date) -> String {
    let weekday = weekday_name(loc, d.weekday());
    match loc {
        Locale::Vi => format!("{weekday}, {} tháng {}, {}", d.day, d.month, d.year),
        Locale::En => format!(
            "{}, {} {} {}",
            &weekday[..3],
            d.day,
            EN_MONTHS[usize::from(d.month) - 1],
            d.year
        ),
    }
}

/// Time of day on a 24-hour clock, both languages: `07:05`.
pub fn time(t: DateTime) -> String {
    format!("{:02}:{:02}", t.hour, t.minute)
}

/// UTC timestamp in RFC 3339 form, `2026-12-18T03:04:05Z` (for `/version`
/// and JSON, never shown as page text).
pub fn rfc3339_utc(unix_secs: i64) -> String {
    let t = DateTime::from_unix(unix_secs, 0);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        t.date.year, t.date.month, t.date.day, t.hour, t.minute, t.second
    )
}

#[derive(Clone, Copy)]
enum Unit {
    Second,
    Minute,
    Hour,
    Day,
    Month,
    Year,
}

impl Unit {
    fn vi(self) -> &'static str {
        match self {
            Self::Second => "giây",
            Self::Minute => "phút",
            Self::Hour => "giờ",
            Self::Day => "ngày",
            Self::Month => "tháng",
            Self::Year => "năm",
        }
    }

    fn en(self, count: u64) -> &'static str {
        let one = count == 1;
        match self {
            Self::Second if one => "second",
            Self::Second => "seconds",
            Self::Minute if one => "minute",
            Self::Minute => "minutes",
            Self::Hour if one => "hour",
            Self::Hour => "hours",
            Self::Day if one => "day",
            Self::Day => "days",
            Self::Month if one => "month",
            Self::Month => "months",
            Self::Year if one => "year",
            Self::Year => "years",
        }
    }
}

/// How long ago something happened, from the elapsed seconds (negative =
/// in the future): vi `8 ngày trước`, `sau 3 giờ nữa`; en `8 days ago`,
/// `1 minute ago`, `in 3 hours`. The words are those of `Intl.RelativeTimeFormat`
/// with `numeric: "always"`. The unit is the largest whole one: seconds
/// under a minute, then minutes, hours, days (under 30), months of 30 days
/// (under 365 days), years of 365 days; the count is rounded down.
pub fn relative(loc: Locale, elapsed_secs: i64) -> String {
    let past = elapsed_secs >= 0;
    let secs = elapsed_secs.unsigned_abs();
    let (count, unit) = match secs {
        0..60 => (secs, Unit::Second),
        60..3_600 => (secs / 60, Unit::Minute),
        3_600..86_400 => (secs / 3_600, Unit::Hour),
        86_400..2_592_000 => (secs / 86_400, Unit::Day),
        2_592_000..31_536_000 => (secs / 2_592_000, Unit::Month),
        _ => (secs / 31_536_000, Unit::Year),
    };
    let n = integer(loc, i64::try_from(count).unwrap_or(i64::MAX));
    match (loc, past) {
        (Locale::Vi, true) => format!("{n} {} trước", unit.vi()),
        (Locale::Vi, false) => format!("sau {n} {} nữa", unit.vi()),
        (Locale::En, true) => format!("{n} {} ago", unit.en(count)),
        (Locale::En, false) => format!("in {n} {}", unit.en(count)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fluent_bundle::types::FluentNumber;

    use Locale::{En, Vi};

    #[test]
    fn numbers_match_the_brief_and_intl() {
        assert_eq!(number(Vi, 1234.5), "1.234,5");
        assert_eq!(number(En, 1234.5), "1,234.5");
        assert_eq!(number(Vi, -1_234_567.5), "-1.234.567,5");
        assert_eq!(number(En, -1_234_567.5), "-1,234,567.5");
        // Intl default: at most three fraction digits.
        assert_eq!(number(Vi, 1234.5678), "1.234,568");
        assert_eq!(number(Vi, 999.9996), "1.000");
        assert_eq!(number(Vi, 0.0001), "0");
        assert_eq!(number(Vi, -0.0001), "0");
        assert_eq!(number(Vi, 12.0), "12");
        assert_eq!(number(En, 100.0), "100");
        assert_eq!(number(Vi, f64::NAN), "—");
        assert_eq!(fixed(Vi, 1234.5, 2), "1.234,50");
        assert_eq!(fixed(En, 0.5, 0), "0");
        assert_eq!(integer(Vi, 26_420), "26.420");
        assert_eq!(integer(En, -1_000_000), "-1,000,000");
        assert_eq!(integer(Vi, i64::MIN), "-9.223.372.036.854.775.808");
    }

    #[test]
    fn money_and_percent() {
        assert_eq!(money_vnd(Vi, 1234.5), "1.234,5 ₫");
        assert_eq!(money_vnd(En, 1234.5), "1,234.5 VND");
        assert_eq!(money_vnd(Vi, 152_500_000.0), "152.500.000 ₫");
        assert_eq!(percent(Vi, 0.015, 1), "1,5%");
        assert_eq!(percent(En, 0.015, 1), "1.5%");
        assert_eq!(percent(Vi, -0.0123, 2), "-1,23%");
    }

    #[test]
    fn fluent_formatter_honours_number_options() {
        let plain = FluentValue::Number(FluentNumber::from(1234.5));
        assert_eq!(fluent_vi(&plain, &()).as_deref(), Some("1.234,5"));
        assert_eq!(fluent_en(&plain, &()).as_deref(), Some("1,234.5"));

        let mut options = FluentNumberOptions {
            minimum_fraction_digits: Some(2),
            ..FluentNumberOptions::default()
        };
        let two = FluentValue::Number(FluentNumber::new(3.0, options.clone()));
        assert_eq!(fluent_vi(&two, &()).as_deref(), Some("3,00"));

        options.style = FluentNumberStyle::Currency;
        options.currency = Some("VND".to_owned());
        options.minimum_fraction_digits = None;
        let money = FluentValue::Number(FluentNumber::new(1234.5, options.clone()));
        assert_eq!(fluent_vi(&money, &()).as_deref(), Some("1.234,5 ₫"));
        assert_eq!(fluent_en(&money, &()).as_deref(), Some("1,234.5 VND"));

        options.style = FluentNumberStyle::Percent;
        options.use_grouping = false;
        let pct = FluentValue::Number(FluentNumber::new(0.125, options));
        assert_eq!(fluent_vi(&pct, &()).as_deref(), Some("12,5%"));

        assert_eq!(fluent_vi(&FluentValue::from("x"), &()), None);
    }

    #[test]
    fn civil_dates_round_trip() {
        let d = Date::new(2026, 12, 18).unwrap();
        assert_eq!(d.weekday(), Weekday::Friday);
        assert_eq!(Date::from_days_since_epoch(d.days_since_epoch()), d);
        assert_eq!(
            Date::from_days_since_epoch(0),
            Date::new(1970, 1, 1).unwrap()
        );
        assert_eq!(
            Date::from_days_since_epoch(-1),
            Date::new(1969, 12, 31).unwrap()
        );
        assert_eq!(Date::new(2000, 3, 1).unwrap().days_since_epoch(), 11_017);
        assert!(Date::new(2024, 2, 29).is_some());
        assert!(Date::new(2026, 2, 29).is_none());
        assert!(Date::new(1900, 2, 29).is_none());
        assert!(Date::new(2026, 13, 1).is_none());
        for days in -800_000..800_000 {
            let d = Date::from_days_since_epoch(days);
            assert_eq!(d.days_since_epoch(), days);
            assert!(Date::new(d.year(), d.month(), d.day()).is_some());
        }
        // Tết Đinh Mùi, 6/2/2027, is a Saturday.
        assert_eq!(Date::new(2027, 2, 6).unwrap().weekday(), Weekday::Saturday);
    }

    #[test]
    fn date_time_from_unix_applies_the_offset() {
        // 2026-12-17T17:30:00Z is 00:30 on the 18th in UTC+7.
        let t = DateTime::from_unix(1_797_528_600, 7 * 3_600);
        assert_eq!(t.date, Date::new(2026, 12, 18).unwrap());
        assert_eq!(time(t), "00:30");
        assert_eq!(rfc3339_utc(1_797_528_600), "2026-12-17T17:30:00Z");
        assert_eq!(rfc3339_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339_utc(-1), "1969-12-31T23:59:59Z");
    }

    #[test]
    fn date_formats() {
        let d = Date::new(2026, 12, 18).unwrap();
        assert_eq!(date(Vi, d), "18/12/2026");
        assert_eq!(date(En, d), "18 Dec 2026");
        assert_eq!(day_month(Vi, Date::new(2027, 2, 6).unwrap()), "06/02");
        assert_eq!(day_month(En, Date::new(2027, 2, 6).unwrap()), "6 Feb");
        assert_eq!(date_long(Vi, d), "Thứ Sáu, 18 tháng 12, 2026");
        assert_eq!(date_long(En, d), "Fri, 18 December 2026");
        let sunday = Date::new(2026, 12, 20).unwrap();
        assert_eq!(weekday_name(Vi, sunday.weekday()), "Chủ Nhật");
        assert_eq!(weekday_name(En, sunday.weekday()), "Sunday");
    }

    #[test]
    fn relative_time_in_both_languages() {
        const DAY: i64 = 86_400;
        assert_eq!(relative(Vi, 8 * DAY), "8 ngày trước");
        assert_eq!(relative(En, 8 * DAY), "8 days ago");
        assert_eq!(relative(Vi, -8 * DAY), "sau 8 ngày nữa");
        assert_eq!(relative(En, -8 * DAY), "in 8 days");
        assert_eq!(relative(En, DAY), "1 day ago");
        assert_eq!(relative(Vi, 0), "0 giây trước");
        assert_eq!(relative(En, 5), "5 seconds ago");
        assert_eq!(relative(En, 1), "1 second ago");
        assert_eq!(relative(Vi, 59), "59 giây trước");
        assert_eq!(relative(Vi, 60), "1 phút trước");
        assert_eq!(relative(En, 45 * 60), "45 minutes ago");
        assert_eq!(relative(Vi, 3 * 3_600 + 59), "3 giờ trước");
        assert_eq!(relative(En, -3_600), "in 1 hour");
        assert_eq!(relative(Vi, 29 * DAY), "29 ngày trước");
        assert_eq!(relative(Vi, 60 * DAY), "2 tháng trước");
        assert_eq!(relative(En, 30 * DAY), "1 month ago");
        assert_eq!(relative(Vi, 365 * DAY), "1 năm trước");
        assert_eq!(relative(En, 3_000 * DAY), "8 years ago");
        assert_eq!(relative(Vi, i64::MIN), "sau 292.471.208.677 năm nữa");
    }

    #[test]
    fn locale_tags() {
        assert_eq!(Locale::from_tag("vi"), Some(Vi));
        assert_eq!(Locale::from_tag("en-GB"), Some(En));
        assert_eq!(Locale::from_tag("EN"), Some(En));
        assert_eq!(Locale::from_tag("fr"), None);
        assert_eq!(Vi.tag(), "vi");
    }
}
