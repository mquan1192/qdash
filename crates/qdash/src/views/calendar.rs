//! The calendar card (B1a, B1b; owner task R1-10): the current month's grid
//! with lunar days, holidays and solar terms, month navigation and the day
//! details. The grid comes from `qdash_data::calendar::month`, the same
//! function `/api/calendar/{yyyy-mm}` answers with (`routes/api/calendar.rs`);
//! `features/calendar.js` draws other months into the same 6 × 7 cells with
//! the words of [`island`]. The day's card beside it says the computed
//! facts of any day ([`day_facts`]); for today also what only QMystic gives
//! (Hợp, Kỵ, directions, element), from the `almanac` source.
//! Templates: `components/calendar*.html`; strings: `calendar.ftl`.

use std::collections::BTreeMap;

use jiff::Timestamp;
use qdash_config::Lang;
use qdash_data::calendar::{self as grid, Day};
use qdash_data::sources::almanac::{Almanac, Quality};
use qdash_data::sources::holidays::{Holidays, Kind};
use qplat_astro::canchi::{Branch, Stem};
use qplat_astro::terms::{SolarTerm, solar_term_date, solar_term_of};
use qplat_astro::{SolarDate, StemBranch, day_stem_branch, month_stem_branch, year_stem_branch};
use qplat_web::i18n::I18n;
use serde_json::json;

use super::kit::{About, Cx, Group, Link, Live};
use super::{Inputs, Moment, Num, Text, args, tag};

/// The "Lịch" group.
pub struct Calendar {
    pub group: Group,
    /// The month card; `None` only outside the grid's years.
    pub card: Option<Card>,
}

/// The month card.
pub struct Card {
    /// "Tháng 12/2026".
    pub title: String,
    /// `2026-12`: the month shown.
    pub month: String,
    /// `2026-12-17`: today, local.
    pub today: String,
    /// Seconds from the render to the next local midnight.
    pub midnight_s: i64,
    pub prev: String,
    pub next: String,
    pub today_label: String,
    pub weekdays: Vec<Weekday>,
    /// Always 6 weeks of 7 cells: the box never changes between months.
    pub weeks: Vec<Vec<Cell>>,
    pub loading: String,
    pub failed: String,
    pub retry: String,
    pub legend_good: String,
    pub legend_lunar: String,
    /// "Chữ đỏ", printed in red, then "ngày nghỉ," and "ngày lễ".
    pub legend_red: String,
    pub legend_off: String,
    pub legend_holiday: String,
    pub about: About,
    pub day: DayPanel,
}

pub struct Weekday {
    pub short: String,
    pub long: String,
}

/// One cell of the grid; an empty one (`day` = "") lies outside the month.
pub struct Cell {
    pub iso: String,
    pub day: String,
    pub lunar: String,
    /// Space-separated: `is-today`, `is-hol`, `is-off`, `is-m1`.
    pub class: String,
    /// The cell's name is its text: `day`, `mid` (screen readers only),
    /// `lunar`, `tail` (screen readers only): "17| tháng 12, âm lịch |9|/11".
    pub mid: String,
    pub tail: String,
    /// "Tết Tây": a holiday's short name under the numbers; "" on other days.
    pub short: String,
    /// The day's facts, for the details ([`day_facts`]).
    pub text: String,
    /// `0` for the focusable cell (today), `-1` for other days, "" outside.
    pub tab: &'static str,
    pub current: bool,
}

/// The details of the selected day (B1b), today at render, in a card of its
/// own beside the month. The facts that are computed for any day are written
/// by `features/calendar.js` for another day; the rows of QMystic stand for
/// today only, with the kit's states.
pub struct DayPanel {
    pub live: Live,
    /// "Thứ Năm, 17 tháng 12".
    pub head: String,
    /// The day's holiday and solar term: "Lễ Giáng sinh"; "" on most days.
    pub extra: String,
    /// `good`, `bad` or "" (no reading on the first day of a solar month).
    pub tone: String,
    /// [`day_facts`] after the tone, in the order the card prints them.
    pub lunar: String,
    pub quality: String,
    pub hours: String,
    pub can_chi: String,
    pub truc: String,
    pub tomorrow: String,
    /// What a good and a bad day mean; the card shows the one of its tone.
    pub mean_good: String,
    pub mean_bad: String,
    pub label_hours: String,
    pub label_can_chi: String,
    pub label_truc: String,
    pub label_tomorrow: String,
    /// Hợp, Kỵ, the directions, the element and a folk warning: QMystic's,
    /// today only.
    pub rows: Vec<Row>,
    /// "Để tham khảo".
    pub note: String,
    /// "Mở lịch" (QMystic, from the `almanac` credit).
    pub open: Option<Link>,
}

/// One labelled line; `vi`: the value is Vietnamese on the English page.
#[derive(Clone)]
pub struct Row {
    pub label: String,
    pub value: String,
    pub vi: bool,
}

/// The `$name` argument of the vocabulary messages (`almanac-*`).
fn named(key: &str) -> qplat_web::i18n::FluentArgs<'static> {
    args(&[("name", Text(key))])
}

/// "Tháng 12/2026" / "December 2026".
fn month_title(i18n: &I18n, lang: Lang, month: u8, year: &str) -> String {
    i18n.t_args(
        tag(lang),
        "cal-month",
        &args(&[("month", Num(f64::from(month))), ("year", Text(year))]),
    )
}

/// "9/11", "1/6 nhuận".
fn lunar_short(i18n: &I18n, lang: Lang, day: &str, month: &str, leap: bool) -> String {
    i18n.t_args(
        tag(lang),
        "cal-lunar",
        &args(&[
            ("day", Text(day)),
            ("month", Text(month)),
            ("leap", Text(if leap { "yes" } else { "no" })),
        ]),
    )
}

/// The names of the holiday slugs in `lang` and whether one is a day off.
/// A slug without an English name shows its Vietnamese one.
fn holiday_names(h: Option<&Holidays>, lang: Lang) -> BTreeMap<String, (String, bool)> {
    let mut out = BTreeMap::new();
    for e in h.map_or(&[][..], |h| &h.events[..]) {
        let name = match lang {
            Lang::En => e.english().map_or_else(|| e.name.clone(), str::to_owned),
            Lang::Vi => e.name.clone(),
        };
        let off = out.get(&e.id).is_some_and(|(_, off): &(String, bool)| *off);
        out.insert(e.id.clone(), (name, off || e.kind == Kind::DayOff));
    }
    out
}

/// A holiday's short name for its cell ("Tết Tây"; "Nghỉ" for a day off of
/// the config).
fn holiday_short(i18n: &I18n, lang: Lang, id: &str) -> String {
    i18n.t_args(tag(lang), "cal-hol-short", &named(id))
}

/// The name pattern of a grid day in `month`: "{day} tháng 12, âm lịch
/// {lunar}" (the island's `cells`).
fn cell_pattern(i18n: &I18n, lang: Lang, month: u8) -> String {
    i18n.t_args(
        tag(lang),
        "cal-cell",
        &args(&[
            ("day", Text("{day}")),
            ("month", Num(f64::from(month))),
            ("label", Text("{lunar}")),
        ]),
    )
}

/// The name of a grid day, in the pieces the cell prints: the solar day
/// (visible), `mid` (screen readers only), the lunar day (visible) and
/// `tail` (screen readers only): "17| tháng 12, âm lịch |9|/11, Lễ Giáng
/// sinh". The cell's name is then its own text. A pattern that does not
/// put the solar day first and the lunar day after it keeps the whole name
/// in `tail`. `features/calendar.js` cuts the same way.
struct Name {
    mid: String,
    tail: String,
    /// The whole name: "17 tháng 12, âm lịch 9/11, Lễ Giáng sinh".
    full: String,
}

fn cell_name(
    i18n: &I18n,
    lang: Lang,
    d: &Day,
    visible: (&str, &str),
    names: &BTreeMap<String, (String, bool)>,
) -> Name {
    let lunar = lunar_short(
        i18n,
        lang,
        &d.lunar_day.to_string(),
        &d.lunar_month.to_string(),
        d.leap,
    );
    let mut extra = String::new();
    if let Some((name, _)) = d.holiday.as_ref().and_then(|id| names.get(id)) {
        extra.push_str(", ");
        extra.push_str(name);
    }
    if let Some(term) = d.term {
        extra.push_str(", ");
        extra.push_str(&i18n.t_args(tag(lang), "almanac-term", &named(term)));
    }
    let pattern = cell_pattern(i18n, lang, d.date.month() as u8);
    let full = format!(
        "{}{extra}",
        pattern
            .replace("{day}", visible.0)
            .replace("{lunar}", &lunar)
    );
    let cut = pattern
        .strip_prefix("{day}")
        .and_then(|rest| rest.split_once("{lunar}"))
        .zip(lunar.strip_prefix(visible.1));
    match cut {
        Some(((mid, after), rest)) => Name {
            mid: mid.to_owned(),
            tail: format!("{rest}{after}{extra}"),
            full,
        },
        None => Name {
            mid: String::new(),
            tail: format!(" {full}"),
            full,
        },
    }
}

fn weekday_long(i18n: &I18n, lang: Lang, sunday_zero: usize) -> String {
    i18n.t_args(
        tag(lang),
        "cal-wd-long",
        &args(&[("day", Num(sunday_zero as f64))]),
    )
}

/// The calendar group at `moment` (the month shown is the local one).
pub fn build(inp: &Inputs<'_>, lang: Lang, moment: &Moment) -> Calendar {
    Calendar {
        group: Group::new("calendar", inp.i18n.t(tag(lang), "nav-calendar")),
        card: card(inp, lang, moment),
    }
}

fn now_ts(inp: &Inputs<'_>) -> Timestamp {
    Timestamp::from_second(inp.now).unwrap_or(Timestamp::UNIX_EPOCH)
}

fn card(inp: &Inputs<'_>, lang: Lang, moment: &Moment) -> Option<Card> {
    let i18n = inp.i18n;
    let today = moment.date();
    let offset_min = moment.offset_s / 60;
    let held = inp
        .sources
        .holidays
        .as_ref()
        .and_then(|slot| slot.snapshot_at(now_ts(inp)).value);
    let hol = held.as_deref().map(|v| &v.value);
    let (y, m) = (
        i16::try_from(today.year()).ok()?,
        i8::try_from(today.month()).ok()?,
    );
    let month = grid::month(y, m, offset_min, hol)?;
    let names = holiday_names(hol, lang);
    let first = SolarDate::new(today.year(), today.month(), 1)?;
    let lead = first.weekday() as usize;
    let almanac = inp
        .sources
        .almanac
        .as_ref()
        .and_then(|slot| slot.snapshot_at(now_ts(inp)).value);
    let almanac = almanac.as_deref().map(|v| &v.value);
    let mut cells: Vec<Cell> = (0..42)
        .map(|_| Cell {
            iso: String::new(),
            day: String::new(),
            lunar: String::new(),
            class: String::new(),
            mid: String::new(),
            tail: String::new(),
            short: String::new(),
            text: String::new(),
            tab: "",
            current: false,
        })
        .collect();
    let mut selected = String::new();
    let mut extra = String::new();
    let mut facts = String::new();
    for (i, d) in month.days.iter().enumerate() {
        let is_today = d.date.day() == i8::try_from(today.day()).unwrap_or(0);
        let mut class = Vec::new();
        if is_today {
            class.push("is-today");
        }
        let mut short = String::new();
        if let Some((id, (_, off))) = d.holiday.as_ref().and_then(|id| names.get_key_value(id)) {
            class.push("is-hol");
            if *off {
                class.push("is-off");
            }
            short = holiday_short(i18n, lang, id);
        }
        if d.lunar_day == 1 {
            class.push("is-m1");
        }
        let day = d.date.day().to_string();
        let lunar = if d.lunar_day == 1 {
            format!("1/{}", d.lunar_month)
        } else {
            d.lunar_day.to_string()
        };
        let Name { mid, tail, full } = cell_name(i18n, lang, d, (&day, &lunar), &names);
        let text = day_facts(i18n, lang, d.date, offset_min, almanac);
        if is_today {
            // "17 tháng 12, âm lịch 9/11, Lễ Giáng sinh": the date, the
            // lunar date (the facts say it in words), what the day is
            let mut parts = full.splitn(3, ", ");
            selected = format!(
                "{}, {}",
                weekday_long(i18n, lang, (lead + i) % 7),
                parts.next().unwrap_or_default()
            );
            extra = parts.nth(1).unwrap_or_default().to_owned();
            facts.clone_from(&text);
        }
        cells[lead + i] = Cell {
            iso: d.date.to_string(),
            day,
            lunar,
            class: class.join(" "),
            mid,
            tail,
            short,
            text,
            tab: if is_today { "0" } else { "-1" },
            current: is_today,
        };
    }
    let mut weeks = Vec::with_capacity(6);
    let mut it = cells.into_iter();
    for _ in 0..6 {
        weeks.push(it.by_ref().take(7).collect());
    }
    let cx = Cx::of(inp, lang);
    let local = moment.local;
    let into_day =
        i64::from(local.hour) * 3600 + i64::from(local.minute) * 60 + i64::from(local.second);
    Some(Card {
        title: month_title(i18n, lang, today.month(), &today.year().to_string()),
        month: month.month.clone(),
        today: format!(
            "{:04}-{:02}-{:02}",
            today.year(),
            today.month(),
            today.day()
        ),
        midnight_s: 86_400 - into_day,
        prev: i18n.t(tag(lang), "cal-prev"),
        next: i18n.t(tag(lang), "cal-next"),
        today_label: i18n.t(tag(lang), "cal-today"),
        weekdays: (0..7)
            .map(|d| Weekday {
                short: i18n.t_args(tag(lang), "cal-wd", &args(&[("day", Num(d as f64))])),
                long: weekday_long(i18n, lang, d),
            })
            .collect(),
        weeks,
        loading: i18n.t(tag(lang), "cal-loading"),
        failed: i18n.t(tag(lang), "cal-failed"),
        retry: i18n.t(tag(lang), "retry"),
        legend_good: i18n.t(tag(lang), "cal-legend-good"),
        legend_lunar: i18n.t(tag(lang), "cal-legend-lunar"),
        legend_holiday: i18n.t(tag(lang), "cal-legend-holiday"),
        legend_red: i18n.t(tag(lang), "cal-legend-red"),
        legend_off: i18n.t(tag(lang), "cal-legend-off"),
        about: about(inp, &cx),
        day: day_panel(inp, &cx, moment, selected, extra, &facts),
    })
}

/// Can chi of the day, of the month and of the year at `date`: the month
/// changes at each sectional solar term and the year at Lập xuân (as
/// QMystic counts them; `qdash_data::sources::almanac::cross_check`).
fn computed_can_chi(date: SolarDate, offset_min: i32) -> [StemBranch; 3] {
    let lap_xuan = solar_term_date(date.year(), SolarTerm::LapXuan, offset_min);
    let year = if date >= lap_xuan {
        date.year()
    } else {
        date.year() - 1
    };
    // Lập xuân (index 2) opens month 1 (Dần); every two terms, one month.
    let month = ((solar_term_of(date, offset_min).index() + 22) % 24) / 2 + 1;
    [
        day_stem_branch(date),
        month_stem_branch(year, month as u8),
        year_stem_branch(year),
    ]
}

/// The facts of any day for the day's card, "tone|lunar date|quality|good
/// hours|can chi|trực|tomorrow": "good|Mùng 9 tháng 11 âm lịch, năm Bính
/// Ngọ|Ngày hoàng đạo (Bảo Quang)|Dần (3–5h), …|Ngày Ất Sửu, …|Trừ: trừ cũ,
/// đón mới|Ngày hắc đạo (Bạch Hổ)". `features/calendar.js` cuts it and
/// writes the parts into the card in this order. Computed
/// (`qdash_data::calendar::reading`); on `almanac`'s own day QMystic's words
/// win. The first day of a solar month has no quality and no trực: those
/// parts are empty, and the card leaves their lines out.
pub fn day_facts(
    i18n: &I18n,
    lang: Lang,
    date: jiff::civil::Date,
    offset_min: i32,
    almanac: Option<&Almanac>,
) -> String {
    let Some(solar) = SolarDate::new(i32::from(date.year()), date.month() as u8, date.day() as u8)
    else {
        return String::new();
    };
    let computed = |d: SolarDate| {
        grid::reading(d, offset_min).map(|r| {
            let quality = if r.good {
                Quality::HoangDao
            } else {
                Quality::HacDao
            };
            (quality, r.god, r.truc)
        })
    };
    let line = |q: Option<(Quality, &str)>| {
        q.map_or_else(String::new, |(q, god)| quality_line(i18n, lang, q, god))
    };
    let held = almanac.filter(|a| a.date == date);
    let today = computed(solar);
    let quality = held.map_or_else(
        || today.map(|(q, god, _)| (q, god)),
        |a| Some((a.quality, a.god.as_str())),
    );
    let truc = held.map_or_else(
        || today.map(|(_, _, t)| t),
        |a| a.truc.as_ref().map(|t| t.key.as_str()),
    );
    let tomorrow = held.map_or_else(
        || computed(solar.add_days(1)).map(|(q, god, _)| (q, god)),
        |a| Some((a.tomorrow.quality, a.tomorrow.god.as_str())),
    );
    let names = held.map_or_else(
        || computed_can_chi(solar, offset_min).map(StemBranch::name_vi),
        |a| [&a.can_chi.day, &a.can_chi.month, &a.can_chi.year].map(|k| can_chi_name(k)),
    );
    [
        quality.map_or("", |(q, _)| tone(q)).to_owned(),
        lunar_line(i18n, lang, solar, offset_min),
        line(quality),
        super::today::lucky_hours(i18n, lang, solar)
            .iter()
            .map(|h| whole(h))
            .collect::<Vec<_>>()
            .join(", "),
        i18n.t_args(
            tag(lang),
            "cal-canchi",
            &args(&[
                ("first", Text(&names[0])),
                ("second", Text(&names[1])),
                ("year", Text(&names[2])),
            ]),
        ),
        truc.map_or_else(String::new, |t| truc_line(i18n, lang, t)),
        line(tomorrow),
    ]
    .join("|")
}

/// "Mùng 9 tháng 11 âm lịch, năm Bính Ngọ".
fn lunar_line(i18n: &I18n, lang: Lang, date: SolarDate, offset_min: i32) -> String {
    let Some(ld) = qplat_astro::lunar_from_solar(date, offset_min) else {
        return String::new();
    };
    let l = tag(lang);
    let long = i18n.t_args(
        l,
        "cal-lunar-long",
        &args(&[
            ("day", Num(f64::from(ld.day))),
            ("month", Num(f64::from(ld.month))),
            ("prefix", Text(if ld.day <= 10 { "mung" } else { "ngay" })),
            ("leap", Text(if ld.leap { "yes" } else { "no" })),
        ]),
    );
    let year = year_stem_branch(ld.year).name_vi();
    i18n.t_args(
        l,
        "cal-day-lunar-line",
        &args(&[("label", Text(&long)), ("year", Text(&year))]),
    )
}

/// "Mãn: đầy, đầy thì tràn".
fn truc_line(i18n: &I18n, lang: Lang, key: &str) -> String {
    let l = tag(lang);
    i18n.t_args(
        l,
        "cal-truc-line",
        &args(&[
            ("name", Text(&i18n.t_args(l, "almanac-truc", &named(key)))),
            (
                "label",
                Text(&i18n.t_args(l, "almanac-truc-meaning", &named(key))),
            ),
        ]),
    )
}

/// The class of a quality's mark (`cal__tone--…`).
fn tone(q: Quality) -> &'static str {
    match q {
        Quality::HoangDao => "good",
        Quality::HacDao => "bad",
    }
}

/// "Ất Sửu" from the key `at-suu` (can chi names are never translated).
fn can_chi_name(key: &str) -> String {
    let Some((s, b)) = key.split_once('-') else {
        return key.to_owned();
    };
    let stem = Stem::ALL.iter().find(|x| x.key() == s);
    let branch = Branch::ALL.iter().find(|x| x.key() == b);
    match (stem, branch) {
        (Some(s), Some(b)) => format!("{} {}", s.name_vi(), b.name_vi()),
        _ => key.to_owned(),
    }
}

fn quality_key(q: Quality) -> &'static str {
    match q {
        Quality::HoangDao => "hoang-dao",
        Quality::HacDao => "hac-dao",
    }
}

fn row(label: String, value: String) -> Row {
    Row {
        label,
        value,
        vi: false,
    }
}

fn quality_line(i18n: &I18n, lang: Lang, q: Quality, god: &str) -> String {
    i18n.t_args(
        tag(lang),
        "cal-quality-line",
        &args(&[
            (
                "label",
                Text(&i18n.t_args(tag(lang), "almanac-quality", &named(quality_key(q)))),
            ),
            (
                "name",
                Text(&i18n.t_args(tag(lang), "almanac-god", &named(god))),
            ),
        ]),
    )
}

/// Hợp or Kỵ: QMystic's Vietnamese words, kept in Vietnamese on the English
/// page (owner, 18/12/2026); "Chưa có" in a partial answer, `None` when the
/// day has none (owner, 30/12/2026: no empty row).
fn activities(
    i18n: &I18n,
    lang: Lang,
    label: String,
    list: Option<&[qdash_data::sources::almanac::Activity]>,
) -> Option<Row> {
    match list {
        Some([]) => None,
        Some(items) => Some(Row {
            label,
            value: items
                .iter()
                .map(|a| a.vi.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            vi: lang == Lang::En,
        }),
        None => Some(row(label, i18n.t(tag(lang), "cal-day-none"))),
    }
}

/// The about box of the calendar: what the marks mean and where the day's
/// reading comes from.
fn about(inp: &Inputs<'_>, cx: &Cx<'_>) -> About {
    let i18n = inp.i18n;
    let l = tag(cx.lang);
    About::new(
        cx,
        "calendar",
        i18n.t(l, "cal-title"),
        vec![
            i18n.t(l, "cal-about"),
            i18n.t(l, "cal-about-days"),
            i18n.t(l, "cal-note"),
        ],
    )
    .source(super::kit::credit(cx, "almanac", None))
}

fn day_panel(
    inp: &Inputs<'_>,
    cx: &Cx<'_>,
    moment: &Moment,
    head: String,
    extra: String,
    facts: &str,
) -> DayPanel {
    let (i18n, lang) = (inp.i18n, cx.lang);
    let l = tag(lang);
    let today = moment.date();
    let snap = inp
        .sources
        .almanac
        .as_ref()
        .map(|slot| slot.snapshot_at(now_ts(inp)));
    let env = snap
        .as_ref()
        .map_or_else(qdash_data::hub::Envelope::absent, |s| s.envelope());
    // A value from another day is never shown (the adapter expires it at
    // midnight; this guards a render in the same second).
    let almanac: Option<&Almanac> = snap
        .as_ref()
        .and_then(|s| s.value.as_deref())
        .map(|v| &v.value)
        .filter(|a| {
            i32::from(a.date.year()) == today.year()
                && a.date.month() as u8 == today.month()
                && a.date.day() as u8 == today.day()
        });
    let mut live = Live::new(cx, "almanac", &env, None)
        .messages(i18n.t(l, "cal-day-missing"), i18n.t(l, "cal-day-missing"));
    // the card's foot has the link to QMystic in every state
    live.source = None;
    let mean = |key: &str| i18n.t_args(l, "almanac-meaning", &named(key));
    let mut parts = facts.split('|').map(str::to_owned);
    let mut part = || parts.next().unwrap_or_default();
    DayPanel {
        live,
        head,
        extra,
        tone: part(),
        lunar: part(),
        quality: part(),
        hours: part(),
        can_chi: part(),
        truc: part(),
        tomorrow: part(),
        mean_good: mean("hoang-dao"),
        mean_bad: mean("hac-dao"),
        label_hours: i18n.t(l, "cal-day-hours"),
        label_can_chi: i18n.t(l, "cal-day-canchi"),
        label_truc: i18n.t(l, "cal-day-truc"),
        label_tomorrow: i18n.t(l, "cal-day-tomorrow"),
        rows: almanac.map_or_else(Vec::new, |a| mystic_rows(i18n, lang, a)),
        note: i18n.t(l, "cal-day-note"),
        open: super::kit::credit(cx, "almanac", None).map(|c| Link {
            href: c.href,
            label: i18n.t(l, "cal-open"),
        }),
    }
}

/// A few words that a line never breaks inside: "Dần (3–5h)", "Đông Bắc"
/// (no-break spaces, a word joiner after the dash).
fn whole(s: &str) -> String {
    s.replace(' ', "\u{a0}").replace('–', "–\u{2060}")
}

/// What only QMystic says, for its own day: Hợp, Kỵ, the directions, the
/// element and a folk warning.
fn mystic_rows(i18n: &I18n, lang: Lang, a: &Almanac) -> Vec<Row> {
    use qdash_data::sources::almanac::{Element, Folk};
    let l = tag(lang);
    let mut rows = Vec::new();
    let good = activities(i18n, lang, i18n.t(l, "cal-day-good"), a.good_for.as_deref());
    let avoid = activities(i18n, lang, i18n.t(l, "cal-day-avoid"), a.avoid.as_deref());
    rows.extend([good, avoid].into_iter().flatten());
    let dir = |k: &str| whole(&i18n.t_args(l, "almanac-direction", &named(k)));
    rows.push(row(
        i18n.t(l, "cal-day-dirs"),
        i18n.t_args(
            l,
            "cal-dirs-line",
            &args(&[
                ("first", Text(&dir(&a.directions.joy))),
                ("second", Text(&dir(&a.directions.wealth))),
                ("name", Text(&dir(&a.directions.fortune))),
            ]),
        ),
    ));
    let element = match a.element {
        Element::Kim => "kim",
        Element::Moc => "moc",
        Element::Thuy => "thuy",
        Element::Hoa => "hoa",
        Element::Tho => "tho",
    };
    rows.push(row(
        i18n.t(l, "cal-day-element"),
        i18n.t_args(
            l,
            "cal-element-line",
            &args(&[
                (
                    "first",
                    Text(&i18n.t_args(l, "almanac-element", &named(element))),
                ),
                (
                    "second",
                    Text(&i18n.t_args(l, "almanac-nap-am", &named(&a.nap_am))),
                ),
            ]),
        ),
    ));
    if !a.folk.is_empty() {
        let folk = a
            .folk
            .iter()
            .map(|f| {
                let key = match f {
                    Folk::TamNuong => "tam-nuong",
                    Folk::NguyetKy => "nguyet-ky",
                };
                i18n.t_args(l, "almanac-folk", &named(key))
            })
            .collect::<Vec<_>>()
            .join(", ");
        rows.push(row(i18n.t(l, "cal-day-folk"), folk));
    }
    rows
}

/// Script strings of the calendar (`features/calendar.js`): month titles,
/// the name pattern of a grid day per month (`{day}`, `{lunar}`), the lunar
/// day (`{d}`, `{m}`), weekday names, holiday and solar-term names, and the
/// navigation words.
pub fn island(inp: &Inputs<'_>, lang: Lang) -> Option<serde_json::Value> {
    let i18n = inp.i18n;
    let held = inp
        .sources
        .holidays
        .as_ref()
        .and_then(|slot| slot.snapshot_at(now_ts(inp)).value);
    let hol: BTreeMap<String, serde_json::Value> =
        holiday_names(held.as_deref().map(|v| &v.value), lang)
            .into_iter()
            .map(|(id, (name, off))| {
                let short = holiday_short(i18n, lang, &id);
                (id, json!([name, u8::from(off), short]))
            })
            .collect();
    let months: Vec<String> = (1..=12u8)
        .map(|m| month_title(i18n, lang, m, "{year}"))
        .collect();
    let cells: Vec<String> = (1..=12u8).map(|m| cell_pattern(i18n, lang, m)).collect();
    let terms: BTreeMap<&str, String> = SolarTerm::ALL
        .iter()
        .map(|t| {
            (
                t.key(),
                i18n.t_args(tag(lang), "almanac-term", &named(t.key())),
            )
        })
        .collect();
    Some(json!({
        "months": months,
        "cells": cells,
        "lunar": lunar_short(i18n, lang, "{d}", "{m}", false),
        "leap": lunar_short(i18n, lang, "{d}", "{m}", true),
        "wd": (0..7).map(|d| weekday_long(i18n, lang, d)).collect::<Vec<_>>(),
        "hol": hol,
        "terms": terms,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_chi_names_come_from_keys() {
        assert_eq!(can_chi_name("at-suu"), "Ất Sửu");
        assert_eq!(can_chi_name("binh-ngo"), "Bính Ngọ");
        assert_eq!(can_chi_name("canh-ty"), "Canh Tý");
        assert_eq!(can_chi_name("x"), "x");
    }

    #[test]
    fn every_holiday_has_a_short_name() {
        let held = qdash_data::sources::holidays::compute(2026..=2028, &[], 420);
        let catalog = crate::state::i18n().expect("locales");
        for lang in [Lang::Vi, Lang::En] {
            let day_off = holiday_short(&catalog, lang, "nghi-bu");
            assert!(!day_off.is_empty(), "a day off of the config has a word");
            for id in holiday_names(Some(&held), lang).keys() {
                let short = holiday_short(&catalog, lang, id);
                assert_ne!(short, day_off, "{id}: a name of its own");
                assert!(short.chars().count() <= 10, "{id}: {short:?} is too long");
            }
        }
    }

    #[test]
    fn computed_can_chi_follows_the_terms() {
        // 17/12/2026: Ất Sửu day, Canh Tý month, Bính Ngọ year (the seed).
        let d = SolarDate::new(2026, 12, 17).expect("date");
        let [day, month, year] = computed_can_chi(d, 420).map(StemBranch::name_vi);
        assert_eq!(
            (day.as_str(), month.as_str(), year.as_str()),
            ("Ất Sửu", "Canh Tý", "Bính Ngọ")
        );
        // before Lập xuân 2027 (4/2) the year is still Bính Ngọ
        let d = SolarDate::new(2027, 2, 3).expect("date");
        assert_eq!(computed_can_chi(d, 420)[2].name_vi(), "Bính Ngọ");
        let d = SolarDate::new(2027, 2, 4).expect("date");
        assert_eq!(computed_can_chi(d, 420)[2].name_vi(), "Đinh Mùi");
    }

    #[test]
    fn labels_in_both_languages() {
        let i18n = crate::state::i18n().expect("locales");
        let day = Day {
            date: jiff::civil::date(2026, 12, 22),
            lunar_day: 14,
            lunar_month: 11,
            leap: false,
            term: Some("dong-chi"),
            holiday: Some("qd".to_owned()),
            text: None,
        };
        let mut names = BTreeMap::new();
        names.insert("qd".to_owned(), ("Ngày QĐND".to_owned(), false));
        let vi = cell_name(&i18n, Lang::Vi, &day, ("22", "14"), &names);
        assert_eq!(vi.full, "22 tháng 12, âm lịch 14/11, Ngày QĐND, Đông chí");
        assert_eq!(vi.mid, " tháng 12, âm lịch ");
        assert_eq!(vi.tail, "/11, Ngày QĐND, Đông chí");
        let en = cell_name(&i18n, Lang::En, &day, ("22", "14"), &names);
        assert_eq!(
            en.full,
            "22 December, lunar 14/11, Ngày QĐND, Winter Solstice"
        );
        assert_eq!(format!("22{}14{}", en.mid, en.tail), en.full);
        // a lunar month start shows "1/11" whole; day 1 never matches inside "12"
        let first = Day {
            date: jiff::civil::date(2026, 12, 1),
            lunar_day: 1,
            lunar_month: 11,
            leap: false,
            term: None,
            holiday: None,
            text: None,
        };
        let n = cell_name(&i18n, Lang::Vi, &first, ("1", "1/11"), &BTreeMap::new());
        assert_eq!(
            (n.mid.as_str(), n.tail.as_str()),
            (" tháng 12, âm lịch ", "")
        );
        assert_eq!(lunar_short(&i18n, Lang::Vi, "1", "6", true), "1/6 nhuận");
        assert_eq!(month_title(&i18n, Lang::Vi, 2, "2027"), "Tháng 2/2027");
        assert_eq!(month_title(&i18n, Lang::En, 2, "2027"), "February 2027");
    }
}
