//! The Today card (A1, A2, B1, B2, B2a; task R1-09): clock, dates, the
//! computed lunar date and can chi, the day's quality from QMystic
//! (`almanac`), weather now and air (`weather`), the sun arc, the moon,
//! the solar term and season (computed by `qplat-astro`), and the coming
//! days with Tết always counted down (`holidays` and config occasions).
//! Templates: `components/today*.html`; strings: `today.ftl` (the
//! almanac's closed words come from `calendar.ftl`); API:
//! `routes/api/today.rs`.
//!
//! Each source is its own sub-block with its own state (`data-qd-src`,
//! `core/live.js`): a source that is down hides only its own numbers. The
//! clock, the dates, the lunar date, the can chi line and the sun times
//! never depend on a source.

use jiff::Timestamp;
use jiff::civil::Date;
use qdash_config::{Config, Lang};
use qdash_data::hub::{Envelope, Part, to_json};
use qdash_data::source::State;
use qdash_data::sources::almanac::{Almanac, Quality};
use qdash_data::sources::holidays::{self, Countdown, Holidays, Name, Upcoming};
use qdash_data::sources::occasions::{self, OccasionDay};
use qdash_data::sources::weather::{self, Air, AqiCategory, Sky, Weather};
use qplat_astro::terms::{SolarTerm, solar_term_date, solar_term_of};
use qplat_astro::{MoonPhase, SolarDate, month_stem_branch, moon_phase, year_stem_branch};
use qplat_web::fmt as qfmt;
use serde::Serialize;
use serde_json::json;

use super::kit::{self, Cx, Live};
use super::{Inputs, Moment, Num, Text, args, hm, locale, placeholders, tag};

/// How many days the countdown lists.
pub const UPCOMING: usize = 3;

/// Hours of the card's rain columns, from the current one on.
pub const HOURS: usize = 6;

/// A sub-block of the card fed by one source (or part): its state for
/// `core/live.js` and its `data-qd-text` strings at render (the same map
/// `/api/today?lang=` answers).
pub struct Block {
    pub live: Live,
    pub text: kit::Text,
    /// The block's own stale badge, `{time}` for the age (the AQI's
    /// "AQI cũ · {time}"); `None`: the kit's "Cũ · {time}". `core/live.js`
    /// fills it as the age grows.
    pub badge_fmt: Option<String>,
    /// The air block only: weather and air are both stale with the same
    /// age, so the weather's badge stands for both (`data-same-age`; kept
    /// current by `core/live.js` through `data-qd-twin`).
    pub same_age: bool,
}

impl Block {
    /// The string of `data-qd-text="key"` ("" when the value is not shown).
    pub fn tx(&self, key: &str) -> &str {
        self.text.get(key).map_or("", String::as_str)
    }

    /// A value is shown (fresh or stale).
    pub fn shown(&self) -> bool {
        matches!(self.live.state, "fresh" | "stale")
    }
}

/// The sun arc (B2a): a circle arc from sunrise to sunset, drawn in a
/// 200 × 64 box; `progress` 0–100 along it, the sun's dot at `x`, `y`.
pub struct Arc {
    pub progress: String,
    pub x: String,
    pub y: String,
    /// Between sunrise and sunset (the dot is drawn).
    pub up: bool,
    pub rise: String,
    pub set: String,
    /// The next event, `rise`, `set` or `tomorrow` (`data-next`, kept
    /// current by `features/today.js`): its sentence is the one in bold.
    pub next: &'static str,
    /// "Mọc lúc 06:12", "Lặn lúc 17:34", "Mai mọc lúc 06:12".
    pub words: [String; 3],
    /// `computed` or `feed` (the feed's times win while it is fresh).
    pub from: &'static str,
}

/// One of the two days beside the countdown to Tết.
pub struct Coming {
    pub name: String,
    /// The name is the Vietnamese one on the English page (`lang="vi"`).
    pub vi_only: bool,
    /// "2027-12-22", for the command palette.
    pub iso: String,
    pub date: String,
    pub left: String,
}

/// The countdown to Tết (owner, 02/01/2027): "35", "ngày nữa đến Tết",
/// "Mùng 1 là 06/02"; no number on the day itself.
pub struct Tet {
    pub name: String,
    pub vi_only: bool,
    pub iso: String,
    pub days: String,
    pub words: String,
    pub date: String,
}

/// One column of the rain chart: the `data-qd-text` keys of its value
/// (`hr_vN`, "0,4", empty for a dry hour), its hour (`hr_hN`, "11h", "Bây
/// giờ" for the current one) and its height level (`hr_lN`, 0–10, mirrored
/// into `data-l` by `features/today.js`), and the level at render.
pub struct HourCell {
    pub v: &'static str,
    pub h: &'static str,
    pub l: &'static str,
    pub level: u8,
}

/// The Today card.
pub struct Today {
    pub greeting: String,
    pub hm: String,
    pub s: String,
    pub iso: String,
    pub offset_s: i32,
    pub date_long: String,
    /// The phone's date: the weekday, its short form for a narrow screen
    /// (Vietnamese only; English is short already) and the day.
    pub weekday: &'static str,
    pub weekday_abbr: Option<String>,
    pub day_month: String,
    pub lunar: String,
    pub lunar_short: String,
    pub lunar_year: String,
    /// "Ngày Ất Sửu · tháng Canh Tý · năm Bính Ngọ" (computed).
    pub can_chi: String,
    /// "Tiết Đại tuyết".
    pub term: String,
    pub sun_label: String,
    /// Share of the daylight already gone, 0–100.
    pub day_progress: u8,
    pub arc: Arc,
    /// Moon phase key, words and the lit part's SVG path.
    pub moon_key: &'static str,
    pub moon: String,
    pub moon_path: String,
    /// The moon beside the date (owner, 20/12/2026): the button's name and
    /// its tooltip's lines, the phase, the lit share and the next full moon.
    pub moon_label: String,
    pub moon_name: String,
    pub moon_lit: String,
    pub moon_full: String,
    pub season: String,
    pub almanac: Block,
    /// Seconds from render to the next local midnight: the almanac
    /// expires then (`features/today.js`).
    pub until_midnight_s: i64,
    /// "Trực Trừ · Bảo Quang" (the about popover), empty without an almanac.
    pub god: String,
    /// Hợp and Kỵ (QMystic's Vietnamese), empty without an almanac.
    pub good_for: String,
    pub avoid: String,
    /// "Chưa có danh sách việc hợp, kỵ." for a partial answer.
    pub yiji_note: String,
    pub weather: Block,
    pub air: Block,
    pub holidays: Block,
    pub tet: Option<Tet>,
    pub coming: Vec<Coming>,
    pub countdown_label: String,
    /// "Dữ liệu thời tiết: Open-Meteo.com" (B2), in the about box.
    pub weather_source: Option<kit::Link>,
    /// "Nguồn: Open-Meteo.com": the icon credit beside the numbers (owner
    /// change 3 of 21/12/2026, components/credit.html).
    pub weather_credit: Option<kit::Link>,
    pub almanac_source: Option<kit::Link>,
    pub about: kit::About,
    pub more: String,
    /// The six auspicious double hours of the day ("Dần (3–5h)"), for the
    /// about popover's "Giờ hoàng đạo" group (owner, 21/12/2026 20:30).
    pub lucky_hours: Vec<String>,
    pub uv: String,
    pub pm: String,
    /// The rain chart (owner, 21/12/2026 20:30, item 6): one column per
    /// hour for the next six hours, its mm above it. It stands under the
    /// rain sentence and only when rain worth a chart is coming
    /// ([`strip_text`], `strip_dry`; owner, 02/01/2027).
    pub hours: Vec<HourCell>,
}

/// Rain of this much or more per hour fills a column (heavy rain); the
/// height grows with the square root, so a drizzle still shows.
pub const RAIN_FULL_MM: f64 = 5.0;
/// Under this, an hour counts as dry (the feed gives tenths of a mm).
pub const DRY_MM: f64 = 0.05;
/// Under this over the six hours together it "hardly rains": one sentence
/// and no chart (owner, 02/01/2027).
pub const HARDLY_MM: f64 = 0.5;
/// Height levels of a rain column: 0 (dry) to [`LEVELS`] (full).
pub const LEVELS: u8 = 10;

/// The height level of a column for `mm` in an hour: 0 when dry, else 1
/// (a drizzle) to [`LEVELS`] (5 mm or more), on a square-root scale.
pub fn rain_level(mm: f64) -> u8 {
    if mm.is_nan() || mm < DRY_MM {
        return 0;
    }
    let share = (mm.min(RAIN_FULL_MM) / RAIN_FULL_MM).sqrt();
    ((share * f64::from(LEVELS)).round() as u8).clamp(1, LEVELS)
}

/// The `data-qd-text` keys of the rain columns: value, hour, level.
const HOUR_KEYS: [[&str; 3]; HOURS] = [
    ["hr_v0", "hr_h0", "hr_l0"],
    ["hr_v1", "hr_h1", "hr_l1"],
    ["hr_v2", "hr_h2", "hr_l2"],
    ["hr_v3", "hr_h3", "hr_l3"],
    ["hr_v4", "hr_h4", "hr_l4"],
    ["hr_v5", "hr_h5", "hr_l5"],
];

/// The `data-qd-text` keys of the two days beside Tết.
const COMING_KEYS: [[&str; 4]; UPCOMING - 1] = [
    ["c0", "c0_date", "c0_left", "c0_iso"],
    ["c1", "c1_date", "c1_left", "c1_iso"],
];

/// The Today card at `moment`.
pub fn build(inp: &Inputs<'_>, lang: Lang, moment: &Moment) -> Today {
    let l = tag(lang);
    let i18n = inp.i18n;
    let loc = locale(lang);
    let cx = Cx::of(inp, lang);
    let t = moment.local;
    let date = qfmt::Date::new(t.date.year(), t.date.month(), t.date.day())
        .expect("a calendar date from qplat-astro");
    let period = match t.hour {
        4..=10 => "morning",
        11..=12 => "noon",
        13..=17 => "afternoon",
        _ => "evening",
    };
    let offset_min = moment.offset_s / 60;
    let lunar = qplat_astro::lunar_from_solar(t.date, offset_min);
    let (lunar_line, lunar_short, lunar_year) = match lunar {
        Some(ld) => {
            let a = args(&[
                ("day", Num(f64::from(ld.day))),
                ("month", Num(f64::from(ld.month))),
                ("prefix", Text(if ld.day <= 10 { "mung" } else { "ngay" })),
                ("leap", Text(if ld.leap { "yes" } else { "no" })),
            ]);
            let year = year_stem_branch(ld.year);
            let year_name = year.name_vi();
            (
                i18n.t_args(l, "lunar-date", &a),
                i18n.t_args(l, "lunar-short", &a),
                i18n.t_args(l, "lunar-year", &args(&[("year", Text(&year_name))])),
            )
        }
        None => (String::new(), String::new(), String::new()),
    };
    let now = inp.now;
    let ts = Timestamp::from_second(now).unwrap_or(Timestamp::UNIX_EPOCH);
    let today = civil(t.date);
    let slots = inp.sources;

    // weather and air
    let (weather_env, weather_value, air_env, air_value) = match &slots.weather {
        Some(slot) => {
            let snap = slot.snapshot_at(ts);
            let held = snap.value.clone();
            let env = snap.envelope_of(|w| Some(to_json(&w.weather)));
            let air_env = snap.part(ts, weather::AIR, |w| {
                w.air.as_ref().map(|a| Part::of(a, Some(a.generated_at)))
            });
            let w = held
                .as_ref()
                .filter(|_| env.value.is_some())
                .map(|v| v.value.weather.clone());
            let a = held
                .as_ref()
                .filter(|_| air_env.value.is_some())
                .and_then(|v| v.value.air.clone());
            (env, w, air_env, a)
        }
        None => (Envelope::absent(), None, Envelope::absent(), None),
    };
    let weather_fresh = weather_env.state == State::Fresh;
    let (sunrise, sunset, sun_from) =
        sun_times(moment, weather_value.as_ref().filter(|_| weather_fresh));

    let day_len = (sunset - sunrise).max(1);
    let progress = ((now - sunrise).clamp(0, day_len) * 100 / day_len) as u8;
    let arc = arc(&cx, now, sunrise, sunset, moment.offset_s, sun_from);

    let moon = moon_phase(now, offset_min);
    let moon_key = moon.name.key();
    let moon_line = moon_words(&cx, &moon);
    let moon_full = full_moon_words(&cx, now, offset_min, t.date);

    let weather_src = weather_credit(&cx);
    let mut weather_live = Live::new(
        &cx,
        "weather",
        &weather_env,
        kit::credit(&cx, "weather", Some("weather")),
    );
    weather_live = weather_live.messages(
        i18n.t(l, "today-weather-missing"),
        i18n.t(l, "today-weather-missing"),
    );
    let weather_text = weather_value
        .as_ref()
        .map(|w| weather_text(&cx, w))
        .unwrap_or_default();
    let mut air_live = Live::new(
        &cx,
        "air",
        &air_env,
        kit::credit(&cx, "weather", Some("air")),
    )
    .messages(
        i18n.t(l, "today-air-missing"),
        i18n.t(l, "today-air-missing"),
    );
    // the AQI's badge says what is old; one badge when both ages read the same
    let air_age = kit::duration(i18n, lang, air_env.age_s.unwrap_or(0));
    air_live.badge = i18n.t_args(l, "today-air-stale", &args(&[("time", Text(&air_age))]));
    let air_same_age = weather_env.state == State::Stale
        && air_env.state == State::Stale
        && kit::duration(i18n, lang, weather_env.age_s.unwrap_or(0)) == air_age;
    let air_text_map = air_value
        .as_ref()
        .map(|a| air_text(&cx, a))
        .unwrap_or_default();

    // almanac
    let (almanac_env, almanac_value) = match &slots.almanac {
        Some(slot) => {
            let snap = slot.snapshot_at(ts);
            let env = snap.envelope();
            let v = snap.value.as_ref().map(|v| v.value.clone());
            (env, v)
        }
        None => (Envelope::absent(), None),
    };
    let almanac_source = kit::credit(&cx, "almanac", None);
    let almanac_live = Live::new(
        &cx,
        "almanac",
        &almanac_env,
        kit::credit(&cx, "almanac", None),
    )
    .messages(
        i18n.t(l, "today-almanac-missing"),
        i18n.t(l, "today-almanac-missing"),
    );
    let almanac_text_map = almanac_value
        .as_ref()
        .filter(|_| almanac_env.value.is_some())
        .map(|a| almanac_text(&cx, a))
        .unwrap_or_default();

    // holidays: the feed's days when held, else config occasions and Tết
    let (holidays_env, held_days) = match &slots.holidays {
        Some(slot) => {
            let snap = slot.snapshot_at(ts);
            let env = snap.envelope_of(|_| None);
            (env, snap.value.as_ref().map(|v| v.value.clone()))
        }
        None => (Envelope::absent(), None),
    };
    let coming_list = countdown(inp.config, i18n, held_days.as_ref(), today, offset_min);
    let holidays_live = Live::new(&cx, "holidays", &holidays_env, None);
    let holidays_text_map = holidays_text(&cx, &coming_list);
    let (tet_day, others) = split_tet(&coming_list, today, offset_min);
    let tet = tet_day.map(|u| tet_tile(&cx, u));
    let coming = others.iter().map(|u| coming_line(&cx, u)).collect();

    // can chi, solar term, season (computed)
    let can_chi = can_chi_line(&cx, t.date, offset_min);
    let term_key = solar_term_of(t.date, offset_min).key();
    let term = i18n.t_args(
        l,
        "today-term",
        &args(&[(
            "name",
            Text(&i18n.t_args(l, "almanac-term", &args(&[("name", Text(term_key))]))),
        )]),
    );
    let season = i18n.t_args(
        l,
        "today-season",
        &args(&[("name", Text(season_key(t.date.month())))]),
    );

    let place = inp.config.place.name.get_ref().get(lang);
    let title = i18n.t(l, "today-label");
    let about = kit::About::new(
        &cx,
        "today",
        title.clone(),
        vec![i18n.t_args(l, "today-about", &args(&[("place", Text(place))]))],
    );
    let shown_almanac = almanac_value
        .as_ref()
        .filter(|_| almanac_env.value.is_some());
    let (good_for, avoid, yiji_note) = match shown_almanac {
        Some(a) if a.is_partial() => (
            String::new(),
            String::new(),
            i18n.t(l, "today-yiji-missing"),
        ),
        Some(a) => {
            let (g, v) = yi_ji(a);
            (g, v, String::new())
        }
        None => (String::new(), String::new(), String::new()),
    };
    let (uv, pm) = match &air_value {
        Some(a) => (
            i18n.t_args(
                l,
                "today-uv",
                &args(&[("label", Text(&qfmt::number(loc, round1(a.uv))))]),
            ),
            i18n.t_args(
                l,
                "today-pm",
                &args(&[
                    ("first", Text(&qfmt::number(loc, round1(a.pm25)))),
                    ("second", Text(&qfmt::number(loc, round1(a.pm10)))),
                ]),
            ),
        ),
        None => (String::new(), String::new()),
    };
    let lucky_hours = lucky_hours(&cx, t.date);
    let midnight = next_midnight(now, moment.offset_s);
    let levels: Vec<u8> = weather_value
        .as_ref()
        .map(|w| {
            strip_hours(w, now)
                .iter()
                .map(|h| rain_level(h.mm))
                .collect()
        })
        .unwrap_or_default();
    let hours = HOUR_KEYS
        .iter()
        .enumerate()
        .map(|(i, k)| HourCell {
            v: k[0],
            h: k[1],
            l: k[2],
            level: levels.get(i).copied().unwrap_or(0),
        })
        .collect();

    let weekday = qfmt::weekday_name(loc, date.weekday());
    Today {
        greeting: i18n.t_args(l, "greeting", &args(&[("period", Text(period))])),
        hm: format!("{:02}:{:02}", t.hour, t.minute),
        s: format!("{:02}", t.second),
        iso: qfmt::rfc3339_utc(now),
        offset_s: moment.offset_s,
        date_long: qfmt::date_long(loc, date),
        // the phone's line: English gives the weekday short ("Thu, 17 Dec"),
        // as the long date does, so the month is not cut (R2-2 m16)
        weekday: match lang {
            Lang::Vi => weekday,
            Lang::En => weekday.get(..3).unwrap_or(weekday),
        },
        weekday_abbr: (lang == Lang::Vi).then(|| {
            // cal-wd counts from Sunday
            let day = (date.weekday() as usize + 1) % 7;
            i18n.t_args(l, "cal-wd", &args(&[("day", Num(day as f64))]))
        }),
        day_month: qfmt::day_month(loc, date),
        lunar: lunar_line,
        lunar_short,
        lunar_year,
        can_chi,
        term,
        sun_label: i18n.t(l, "today-sun"),
        day_progress: progress,
        arc,
        moon_key,
        moon: moon_line,
        moon_path: super::sky::moon_path(12.0, 12.0, 10.0, moon.illumination, waxing(&moon)),
        moon_label: i18n.t(l, "today-moon-label"),
        moon_name: i18n.t_args(l, "today-moon", &args(&[("name", Text(moon_key))])),
        moon_lit: i18n.t_args(
            l,
            "today-moon-lit",
            &args(&[("n", Num((moon.illumination * 100.0).round()))]),
        ),
        moon_full,
        season,
        almanac: Block {
            live: almanac_live,
            text: almanac_text_map,
            badge_fmt: None,
            same_age: false,
        },
        until_midnight_s: midnight - now,
        god: shown_almanac.map(|a| god_line(&cx, a)).unwrap_or_default(),
        good_for,
        avoid,
        yiji_note,
        weather: Block {
            live: weather_live,
            text: weather_text,
            badge_fmt: None,
            same_age: false,
        },
        air: Block {
            live: air_live,
            text: air_text_map,
            badge_fmt: Some(i18n.t_args(
                l,
                "today-air-stale",
                &placeholders(&[("time", "{time}")]),
            )),
            same_age: air_same_age,
        },
        holidays: Block {
            live: holidays_live,
            text: holidays_text_map,
            badge_fmt: None,
            same_age: false,
        },
        tet,
        coming,
        countdown_label: i18n.t(l, "today-countdown"),
        weather_source: weather_src,
        weather_credit: kit::credit(&cx, "weather", Some("weather")),
        almanac_source,
        about,
        more: i18n.t(l, "today-more"),
        lucky_hours,
        uv,
        pm,
        hours,
    }
}

/// Script facts of the Today card (island key `today`): seconds between two
/// reads of `/api/today`.
pub fn island() -> Option<serde_json::Value> {
    Some(json!({ "every": 300 }))
}

// ---------------------------------------------------------------------------
// The `text` maps of `/api/today?lang=` (R1-PLAN § 1 convention 2):
// `data-qd-text` key → ready-to-print string, one function per envelope.

/// `quality` ("Hoàng đạo"), `quality_day` ("Ngày hoàng đạo", the day's mark
/// in the almanac row, worded as on the calendar page), `q` (its key, for
/// the tag's colour), `good_for` and `avoid` (QMystic's Vietnamese,
/// `lang="vi"` on the English page: owner decision; empty in a partial
/// answer) and `yiji` (the note of a partial answer, else empty).
pub fn almanac_text(cx: &Cx<'_>, a: &Almanac) -> kit::Text {
    let l = tag(cx.lang);
    let i18n = cx.i18n;
    let q = quality_key(a.quality);
    let (good_for, avoid) = yi_ji(a);
    let mut m = kit::Text::new();
    m.insert(
        "quality",
        i18n.t_args(l, "today-quality", &args(&[("name", Text(q))])),
    );
    m.insert(
        "quality_day",
        i18n.t_args(l, "almanac-quality", &args(&[("name", Text(q))])),
    );
    m.insert("q", q.to_owned());
    m.insert("good_for", good_for);
    m.insert("avoid", avoid);
    m.insert(
        "yiji",
        if a.is_partial() {
            i18n.t(l, "today-yiji-missing")
        } else {
            String::new()
        },
    );
    m
}

/// "Trực Trừ · Bảo Quang": the day's Trực and its god.
fn god_line(cx: &Cx<'_>, a: &Almanac) -> String {
    let (i18n, l) = (cx.i18n, tag(cx.lang));
    let god = i18n.t_args(l, "almanac-god", &args(&[("name", Text(&a.god))]));
    match &a.truc {
        Some(truc) => i18n.t_args(
            l,
            "today-day-god",
            &args(&[
                (
                    "first",
                    Text(&i18n.t_args(l, "almanac-truc", &args(&[("name", Text(&truc.key))]))),
                ),
                ("second", Text(&god)),
            ]),
        ),
        None => god,
    }
}

/// `temp`, `sky`, `sky_key` (the glyph, by day or night), `range` (today's
/// low and high and the feels-like: "25° đến 33° · cảm giác 35°"),
/// `humidity`, `wind`, the rain row ([`strip_text`]) and the rain summary.
pub fn weather_text(cx: &Cx<'_>, w: &Weather) -> kit::Text {
    let l = tag(cx.lang);
    let loc = locale(cx.lang);
    let i18n = cx.i18n;
    let moment = Moment::new(cx.config, cx.now);
    let day = (moment.sunrise..moment.sunset).contains(&cx.now);
    let deg = |c: f64| format!("{}°", qfmt::integer(loc, c.round() as i64));
    let feels = deg(w.now.feels_c);
    let humidity = format!("{}%", w.now.humidity);
    let wind = format!("{} km/h", qfmt::integer(loc, w.now.wind_kmh.round() as i64));
    let mut m = kit::Text::new();
    m.insert("temp", deg(w.now.temp_c));
    m.insert(
        "sky",
        i18n.t_args(l, "today-sky", &args(&[("name", Text(sky_key(w.now.sky)))])),
    );
    m.insert("sky_key", glyph_key(w.now.sky, day).to_owned());
    m.insert("humidity", humidity);
    m.insert("wind", wind);
    // today's low and high (the first day of the forecast, when it is today)
    let today = Timestamp::from_second(cx.now)
        .map(|t| qdash_data::clock::Zone::from_minutes(cx.config.utc_offset_minutes()).date(t))
        .unwrap_or_default();
    let range = match w
        .days
        .as_deref()
        .and_then(|d| d.first())
        .filter(|d| d.date == today)
    {
        Some(d) => i18n.t_args(
            l,
            "today-range",
            &args(&[
                ("first", Text(&qfmt::integer(loc, i64::from(d.low_c)))),
                ("second", Text(&qfmt::integer(loc, i64::from(d.high_c)))),
                ("label", Text(&feels)),
            ]),
        ),
        None => i18n.t_args(l, "today-feels", &args(&[("label", Text(&feels))])),
    };
    m.insert("range", range);
    // the rain chart: the current hour and the next ones, never a past hour
    strip_text(cx, &strip_hours(w, cx.now), &mut m);
    // One page-wide poller of /api/today feeds the rain summary too (its
    // keys all start with `rain_`, so they never clash with these).
    m.extend(super::rain::rain_text(cx, w));
    m
}

/// The rain row's keys: the sentence, `strip_say` ("Không mưa", "Hầu như
/// không mưa", "Có mưa") with `strip_in` ("trong 6 giờ tới", as many hours
/// as the feed holds) and `strip_hint` ("nhiều nhất 0,4 mm lúc 15h", empty
/// when no hour is wet); per column `hr_vN` (the mm, "0,4", empty when dry
/// or past the feed), `hr_hN` (the hour, "Bây giờ" for the current one) and
/// `hr_lN` (its height level, [`rain_level`]); `strip_top` (the index of the
/// wettest column, mirrored into `data-top`; empty when dry) and
/// `strip_dry` (`1`: the sentence says it all and the columns hide, under
/// [`HARDLY_MM`] in all; else `0`; mirrored into `data-dry`).
pub fn strip_text(cx: &Cx<'_>, hours: &[&weather::Hour], m: &mut kit::Text) {
    let (i18n, l, loc) = (cx.i18n, tag(cx.lang), locale(cx.lang));
    let top = hours
        .iter()
        .enumerate()
        .fold(None::<(usize, &weather::Hour)>, |best, (i, h)| match best {
            Some((_, b)) if b.mm >= h.mm => best,
            _ => Some((i, *h)),
        })
        .filter(|(_, h)| h.mm >= DRY_MM);
    for (i, keys) in HOUR_KEYS.iter().enumerate() {
        let Some(h) = hours.get(i) else {
            m.insert(keys[0], String::new());
            m.insert(keys[1], String::new());
            m.insert(keys[2], "0".to_owned());
            continue;
        };
        let t = h.t.as_second();
        let label = if t <= cx.now && cx.now < t + 3600 {
            i18n.t(l, "rain-now")
        } else {
            super::rain::hour_label(cx, h.t)
        };
        let value = if h.mm >= DRY_MM {
            qfmt::number(loc, (h.mm * 10.0).round() / 10.0)
        } else {
            String::new()
        };
        m.insert(keys[0], value);
        m.insert(keys[1], label);
        m.insert(keys[2], rain_level(h.mm).to_string());
    }
    let hardly = hours.iter().map(|h| h.mm).sum::<f64>() < HARDLY_MM;
    let say = match top {
        // the feed ran out of hours: nothing to say about the next ones
        None if hours.is_empty() => "missing",
        None => "none",
        Some(_) if hardly => "hardly",
        Some(_) => "rain",
    };
    m.insert(
        "strip_say",
        i18n.t_args(l, "today-rain", &args(&[("name", Text(say))])),
    );
    m.insert(
        "strip_in",
        if hours.is_empty() {
            String::new()
        } else {
            i18n.t_args(l, "today-rain-in", &args(&[("n", Num(hours.len() as f64))]))
        },
    );
    m.insert(
        "strip_hint",
        top.map_or_else(String::new, |(_, p)| {
            let n = qfmt::number(loc, (p.mm * 10.0).round() / 10.0);
            let time = super::rain::hour_label(cx, p.t);
            i18n.t_args(
                l,
                "today-rain-peak",
                &args(&[("n", Text(&n)), ("time", Text(&time))]),
            )
        }),
    );
    m.insert(
        "strip_top",
        top.map_or_else(String::new, |(i, _)| i.to_string()),
    );
    m.insert("strip_dry", if hardly { "1" } else { "0" }.to_owned());
}

/// The rain chart's hours: from the one that holds `now` on, [`HOURS`] at
/// most. The six-hour rows first; when the feed is a few hours old and they
/// run out, the 12-hour chart carries on after them.
fn strip_hours(w: &Weather, now: i64) -> Vec<&weather::Hour> {
    hours_from(&w.rain.next, w.rain.hourly.as_deref(), now)
}

fn hours_from<'a>(
    next: &'a [weather::Hour],
    chart: Option<&'a [weather::Hour]>,
    now: i64,
) -> Vec<&'a weather::Hour> {
    let mut out: Vec<&weather::Hour> = next
        .iter()
        .filter(|h| h.t.as_second() + 3600 > now)
        .take(HOURS)
        .collect();
    let after = out.last().map_or(now - 3600, |h| h.t.as_second());
    if let Some(chart) = chart {
        let more = chart
            .iter()
            .filter(|h| h.t.as_second() > after && h.t.as_second() + 3600 > now);
        out.extend(more.take(HOURS - out.len()));
    }
    out
}

/// `aqi` ("74", its label says AQI), `aqi_word` ("Trung bình") and `aqi_key` (the category,
/// for the dot); `uv` ("6") and `uv_max` ("cao nhất 9", empty when the feed
/// has none).
pub fn air_text(cx: &Cx<'_>, a: &Air) -> kit::Text {
    let l = tag(cx.lang);
    let i18n = cx.i18n;
    let key = aqi_key(a.category);
    let mut m = kit::Text::new();
    m.insert("aqi", a.aqi.to_string());
    m.insert(
        "aqi_word",
        i18n.t_args(l, "today-aqi-level", &args(&[("name", Text(key))])),
    );
    m.insert("aqi_key", key.to_owned());
    let loc = locale(cx.lang);
    m.insert("uv", qfmt::integer(loc, a.uv.round() as i64));
    m.insert(
        "uv_max",
        a.uv_max.map_or_else(String::new, |max| {
            let n = qfmt::integer(loc, max.round() as i64);
            i18n.t_args(l, "today-uv-max", &args(&[("n", Text(&n))]))
        }),
    );
    m
}

/// `tet`, `tet_n` ("35"), `tet_say` ("ngày nữa đến Tết"), `tet_date` ("Mùng
/// 1 là 06/02"), then `c0` and `c1` (name), `cN_date` and `cN_left` ("còn 8
/// ngày") for the two days beside it; `tet_iso` and `cN_iso` are the same
/// days for the command palette ("2027-02-06").
pub fn holidays_text(cx: &Cx<'_>, c: &Countdown) -> kit::Text {
    let today = Timestamp::from_second(cx.now)
        .map(|t| qdash_data::clock::Zone::from_minutes(cx.config.utc_offset_minutes()).date(t))
        .unwrap_or_default();
    let mut m = kit::Text::new();
    let (tet, others) = split_tet(c, today, cx.config.utc_offset_minutes());
    if let Some(t) = tet.map(|u| tet_tile(cx, u)) {
        m.insert("tet", t.name);
        m.insert("tet_n", t.days);
        m.insert("tet_say", t.words);
        m.insert("tet_date", t.date);
        m.insert("tet_iso", t.iso);
    }
    for (u, keys) in others.iter().zip(COMING_KEYS) {
        let line = coming_line(cx, u);
        m.insert(keys[0], line.name);
        m.insert(keys[1], line.date);
        m.insert(keys[2], line.left);
        m.insert(keys[3], line.iso);
    }
    m
}

// ---------------------------------------------------------------------------
// Computed blocks of `/api/today` (`lunar`, `sun`, `moon`, `season`).

/// `lunar`: the computed lunar date of today.
#[derive(Debug, Clone, Serialize)]
pub struct LunarBlock {
    pub day: u8,
    pub month: u8,
    pub leap: bool,
    /// Can chi of the lunar year ("Bính Ngọ"), never translated.
    pub year_name: String,
    /// The solar term in force (`dai-tuyet`).
    pub solar_term: &'static str,
    pub from: &'static str,
}

/// `sun`: today's sunrise and sunset (UTC), the sky slot and Auto theme.
#[derive(Debug, Clone, Serialize)]
pub struct SunBlock {
    pub sunrise: String,
    pub sunset: String,
    pub sky: &'static str,
    pub theme_auto: &'static str,
    /// `feed` while the weather feed is fresh and has today's times, else
    /// `computed`.
    pub from: &'static str,
}

/// `moon`: phase key, lit share (0–1), days since the new moon.
#[derive(Debug, Clone, Serialize)]
pub struct MoonBlock {
    pub phase: &'static str,
    pub illumination: f64,
    pub age_days: f64,
    pub from: &'static str,
}

/// `season`: `dry` (December–April) or `rainy` (May–November), the two
/// seasons of southern Vietnam.
#[derive(Debug, Clone, Serialize)]
pub struct SeasonBlock {
    pub key: &'static str,
    pub from: &'static str,
}

/// The four computed blocks at `now` (`weather`: the feed's value when it
/// is fresh, whose sun times then win).
pub fn computed(
    config: &Config,
    now: i64,
    weather: Option<&Weather>,
) -> (Option<LunarBlock>, SunBlock, MoonBlock, SeasonBlock) {
    let moment = Moment::new(config, now);
    let offset_min = moment.offset_s / 60;
    let date = moment.date();
    let lunar = qplat_astro::lunar_from_solar(date, offset_min).map(|ld| LunarBlock {
        day: ld.day,
        month: ld.month,
        leap: ld.leap,
        year_name: year_stem_branch(ld.year).name_vi(),
        solar_term: solar_term_of(date, offset_min).key(),
        from: "computed",
    });
    let (sunrise, sunset, from) = sun_times(&moment, weather);
    let sun = SunBlock {
        sunrise: qfmt::rfc3339_utc(sunrise),
        sunset: qfmt::rfc3339_utc(sunset),
        sky: moment.slot.key(),
        theme_auto: moment.theme_auto,
        from,
    };
    let m = moon_phase(now, offset_min);
    let moon = MoonBlock {
        phase: m.name.key(),
        illumination: (m.illumination * 100.0).round() / 100.0,
        age_days: (m.age_days * 10.0).round() / 10.0,
        from: "computed",
    };
    let season = SeasonBlock {
        key: season_key(date.month()),
        from: "computed",
    };
    (lunar, sun, moon, season)
}

// ---------------------------------------------------------------------------
// The countdown rule.

/// The coming days of the countdown at `today`, at most [`UPCOMING`].
///
/// Rule (R1-09): the candidates are the config occasions with `countdown`
/// of this and next Gregorian year (`occasions::in_year`, so a day early in
/// next year is never missed), the feed's holidays (ICS: public holidays
/// and observances) when held, and Tết: if no occasion falls on the next
/// Tết (computed by `qplat-astro`), a built-in "Tết Nguyên Đán" occasion is
/// added. They merge by `holidays::upcoming` (an occasion wins its date;
/// on one date a day off comes first); an occasion counts only on its next
/// date. The list is the soonest three days,
/// except that the next Tết always keeps a line: when it is not among the
/// three, it takes the third. So Tết counts down all year, and the next
/// public holiday shows whenever it comes before the third line.
pub fn countdown(
    config: &Config,
    i18n: &qplat_web::i18n::I18n,
    feed: Option<&Holidays>,
    today: Date,
    offset_min: i32,
) -> Countdown {
    let mut occ: Vec<OccasionDay> = occasions::in_year(config, today.year(), offset_min);
    occ.extend(occasions::in_year(
        config,
        today.year().saturating_add(1),
        offset_min,
    ));
    let tet = next_tet(today, offset_min);
    if let Some(tet) = tet
        && !occ.iter().any(|o| o.date == tet)
    {
        occ.push(OccasionDay {
            id: "tet".to_owned(),
            name: Name {
                vi: i18n.t("vi", "today-tet"),
                en: Some(i18n.t("en", "today-tet")),
            },
            date: tet,
            from: tet,
            to: tet,
            effect: None,
            countdown: true,
        });
    }
    let mut all = holidays::upcoming(feed, &occ, today, usize::MAX);
    // An occasion counts once: its next date only (not next year's too).
    let mut seen = std::collections::BTreeSet::new();
    all.retain(|u| u.from != holidays::From::Occasion || seen.insert(u.id.clone()));
    let mut list: Vec<Upcoming> = all.iter().take(UPCOMING).cloned().collect();
    if let Some(tet) = tet
        && !list.iter().any(|u| u.date == tet)
        && let Some(line) = all.iter().find(|u| u.date == tet)
    {
        list.truncate(UPCOMING - 1);
        list.push(line.clone());
    }
    Countdown { upcoming: list }
}

/// The first day of the next lunar year on or after `today`.
fn next_tet(today: Date, offset_min: i32) -> Option<Date> {
    let y = i32::from(today.year());
    [y, y + 1]
        .into_iter()
        .filter_map(|y| qplat_astro::tet(y, offset_min))
        .map(civil)
        .find(|d| *d >= today)
}

/// The countdown's line of Tết, and the others (two at most).
fn split_tet(c: &Countdown, today: Date, offset_min: i32) -> (Option<&Upcoming>, Vec<&Upcoming>) {
    let day = next_tet(today, offset_min);
    let tet = c.upcoming.iter().find(|u| Some(u.date) == day);
    let others = c.upcoming.iter().filter(|u| Some(u.date) != day);
    (tet, others.take(COMING_KEYS.len()).collect())
}

/// The name of a coming day, and whether it is the Vietnamese one on the
/// English page.
fn coming_name(cx: &Cx<'_>, u: &Upcoming) -> (String, bool) {
    match (cx.lang, &u.name.en) {
        (Lang::En, Some(en)) => (en.clone(), false),
        (Lang::En, None) => (u.name.vi.clone(), true),
        (Lang::Vi, _) => (u.name.vi.clone(), false),
    }
}

fn tet_tile(cx: &Cx<'_>, u: &Upcoming) -> Tet {
    let l = tag(cx.lang);
    let (name, vi_only) = coming_name(cx, u);
    Tet {
        name,
        vi_only,
        iso: u.date.to_string(),
        days: if u.days_left == 0 {
            String::new()
        } else {
            u.days_left.to_string()
        },
        words: cx.i18n.t_args(
            l,
            "today-tet-left",
            &args(&[("n", Num(f64::from(u.days_left)))]),
        ),
        date: cx.i18n.t_args(
            l,
            "today-tet-date",
            &args(&[("date", Text(&coming_date(cx, u)))]),
        ),
    }
}

/// "06/02": the days left beside it say which year.
fn coming_date(cx: &Cx<'_>, u: &Upcoming) -> String {
    let loc = locale(cx.lang);
    let d = qfmt::Date::new(
        i32::from(u.date.year()),
        u.date.month() as u8,
        u.date.day() as u8,
    );
    match d {
        Some(d) => qfmt::day_month(loc, d),
        None => String::new(),
    }
}

fn coming_line(cx: &Cx<'_>, u: &Upcoming) -> Coming {
    let (name, vi_only) = coming_name(cx, u);
    Coming {
        name,
        vi_only,
        iso: u.date.to_string(),
        date: coming_date(cx, u),
        left: cx.i18n.t_args(
            tag(cx.lang),
            "today-days-left",
            &args(&[("n", Num(f64::from(u.days_left)))]),
        ),
    }
}

// ---------------------------------------------------------------------------
// Helpers.

fn civil(d: SolarDate) -> Date {
    Date::new(d.year() as i16, d.month() as i8, d.day() as i8).unwrap_or_default()
}

fn quality_key(q: Quality) -> &'static str {
    match q {
        Quality::HoangDao => "hoang-dao",
        Quality::HacDao => "hac-dao",
    }
}

fn sky_key(s: Sky) -> &'static str {
    match s {
        Sky::Clear => "clear",
        Sky::PartlyCloudy => "partly-cloudy",
        Sky::Cloudy => "cloudy",
        Sky::Fog => "fog",
        Sky::Drizzle => "drizzle",
        Sky::Rain => "rain",
        Sky::Showers => "showers",
        Sky::Thunder => "thunder",
        Sky::Unknown => "unknown",
    }
}

/// The weather glyph of `today.html` (`#tg-<key>`).
fn glyph_key(s: Sky, day: bool) -> &'static str {
    match (s, day) {
        (Sky::Clear, true) => "sun",
        (Sky::Clear, false) => "moon",
        (Sky::PartlyCloudy, true) => "partly-day",
        (Sky::PartlyCloudy, false) => "partly-night",
        (Sky::Fog, _) => "fog",
        (Sky::Drizzle | Sky::Rain | Sky::Showers, _) => "rain",
        (Sky::Thunder, _) => "thunder",
        (Sky::Cloudy | Sky::Unknown, _) => "cloud",
    }
}

fn aqi_key(c: AqiCategory) -> &'static str {
    match c {
        AqiCategory::Good => "good",
        AqiCategory::Moderate => "moderate",
        AqiCategory::Sensitive => "sensitive",
        AqiCategory::Unhealthy => "unhealthy",
        AqiCategory::VeryUnhealthy => "very-unhealthy",
        AqiCategory::Hazardous => "hazardous",
    }
}

/// Southern Vietnam: rainy season May–November, dry season December–April.
fn season_key(month: u8) -> &'static str {
    if (5..=11).contains(&month) {
        "rainy"
    } else {
        "dry"
    }
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

/// `HH:MM` of a Unix time at `offset_s`.
fn local_hm(unix: i64, offset_s: i32) -> String {
    hm((unix + i64::from(offset_s)).rem_euclid(86_400))
}

/// The first instant of the next local day.
fn next_midnight(now: i64, offset_s: i32) -> i64 {
    let local = now + i64::from(offset_s);
    local - local.rem_euclid(86_400) + 86_400 - i64::from(offset_s)
}

/// Today's sunrise and sunset: the feed's (`weather`, when given and it
/// holds today's times) or the computed ones of `moment`.
fn sun_times(moment: &Moment, weather: Option<&Weather>) -> (i64, i64, &'static str) {
    let midnight = next_midnight(moment.sunrise, moment.offset_s) - 86_400;
    if let Some(sun) = weather.and_then(|w| w.sun) {
        let (r, s) = (sun.sunrise.as_second(), sun.sunset.as_second());
        if midnight <= r && r < s && s < midnight + 86_400 {
            return (r, s, "feed");
        }
    }
    (moment.sunrise, moment.sunset, "computed")
}

/// Radius and centre of the arc: a chord of 180 from (10, 58) to
/// (190, 58), 44 high.
const ARC_R: f64 = 114.0;
const ARC_CX: f64 = 100.0;
const ARC_CHORD_Y: f64 = 58.0;

fn arc(cx: &Cx<'_>, now: i64, sunrise: i64, sunset: i64, offset_s: i32, from: &'static str) -> Arc {
    let len = (sunset - sunrise).max(1) as f64;
    let p = ((now - sunrise) as f64 / len).clamp(0.0, 1.0);
    let half = (90.0 / ARC_R).asin();
    let cy = ARC_CHORD_Y + (ARC_R * ARC_R - 90.0 * 90.0).sqrt();
    let phi = -half + 2.0 * half * p;
    let x = ARC_CX + ARC_R * phi.sin();
    let y = cy - ARC_R * phi.cos();
    let rise = local_hm(sunrise, offset_s);
    let set = local_hm(sunset, offset_s);
    let (i18n, l) = (cx.i18n, tag(cx.lang));
    let (at_rise, at_set) = (
        args(&[("time", Text(&rise))]),
        args(&[("time", Text(&set))]),
    );
    let words = [
        i18n.t_args(l, "today-sun-rise", &at_rise),
        i18n.t_args(l, "today-sun-set", &at_set),
        i18n.t_args(l, "today-sun-tomorrow", &at_rise),
    ];
    let next = if now < sunrise {
        "rise"
    } else if now < sunset {
        "set"
    } else {
        "tomorrow"
    };
    Arc {
        progress: format!("{:.1}", p * 100.0),
        x: format!("{x:.1}"),
        y: format!("{y:.1}"),
        up: (sunrise..sunset).contains(&now),
        rise,
        set,
        next,
        words,
        from,
    }
}

fn moon_words(cx: &Cx<'_>, m: &MoonPhase) -> String {
    let l = tag(cx.lang);
    let name = cx
        .i18n
        .t_args(l, "today-moon", &args(&[("name", Text(m.name.key()))]));
    let lit = cx.i18n.t_args(
        l,
        "today-moon-lit",
        &args(&[("n", Num((m.illumination * 100.0).round()))]),
    );
    format!("{name} · {lit}")
}

/// "Trăng tròn tiếp theo: 24/12", or "Hôm nay trăng tròn" when the full
/// moon falls on the local `day`.
fn full_moon_words(cx: &Cx<'_>, now: i64, offset_min: i32, day: SolarDate) -> String {
    use qplat_astro::moon::{Principal, principal_phases_between};
    let l = tag(cx.lang);
    let next = principal_phases_between(now - 86_400, now + 32 * 86_400)
        .into_iter()
        .filter(|e| e.kind == Principal::FullMoon)
        .map(|e| qplat_astro::LocalTime::from_unix(e.unix, offset_min).date)
        .find(|d| d.jdn() >= day.jdn());
    match next {
        Some(d) if d == day => cx.i18n.t(l, "today-moon-full-today"),
        Some(d) => {
            let date = qfmt::Date::new(d.year(), d.month(), d.day())
                .expect("a calendar date from qplat-astro");
            cx.i18n.t_args(
                l,
                "today-moon-full",
                &args(&[("date", Text(&qfmt::day_month(locale(cx.lang), date)))]),
            )
        }
        None => String::new(),
    }
}

/// The moon waxes until full: the lit side is then the right one.
fn waxing(m: &MoonPhase) -> bool {
    use qplat_astro::moon::PhaseName;
    matches!(
        m.name,
        PhaseName::NewMoon
            | PhaseName::WaxingCrescent
            | PhaseName::FirstQuarter
            | PhaseName::WaxingGibbous
    ) && m.age_days < 14.77
}

/// "Ngày Ất Sửu · tháng Canh Tý · năm Bính Ngọ": the day's can chi, and the
/// month's and year's counted by solar terms (the month changes at each
/// sectional term, the year at Lập xuân), as QMystic counts them.
fn can_chi_line(cx: &Cx<'_>, date: SolarDate, offset_min: i32) -> String {
    let lap_xuan = solar_term_date(date.year(), SolarTerm::LapXuan, offset_min);
    let term_year = if date >= lap_xuan {
        date.year()
    } else {
        date.year() - 1
    };
    // Lập xuân (index 2) opens month 1 (Dần); every two terms, one month.
    let month = ((solar_term_of(date, offset_min).index() + 22) % 24) / 2 + 1;
    let day = qplat_astro::day_stem_branch(date).name_vi();
    let month = month_stem_branch(term_year, month as u8).name_vi();
    let year = year_stem_branch(term_year).name_vi();
    cx.i18n.t_args(
        tag(cx.lang),
        "today-can-chi",
        &args(&[
            ("first", Text(&day)),
            ("second", Text(&month)),
            ("year", Text(&year)),
        ]),
    )
}

/// The day's six auspicious double hours, from Tý on: "Dần (3–5h)",
/// "Dần (03:00–05:00)" in English (the branch names are never translated).
fn lucky_hours(cx: &Cx<'_>, date: SolarDate) -> Vec<String> {
    let day = qplat_astro::day_stem_branch(date).branch;
    qplat_astro::auspicious_hours(day)
        .iter()
        .map(|b| {
            let (from, to) = b.hours();
            let at = |h: u8| match cx.lang {
                Lang::Vi => h.to_string(),
                Lang::En => format!("{h:02}:00"),
            };
            cx.i18n.t_args(
                tag(cx.lang),
                "today-lucky-hour",
                &args(&[
                    ("name", Text(b.name_vi())),
                    ("first", Text(&at(from))),
                    ("second", Text(&at(to))),
                ]),
            )
        })
        .collect()
}

/// Hợp and Kỵ as QMystic writes them (Vietnamese on both pages); both empty
/// in a partial answer.
fn yi_ji(a: &Almanac) -> (String, String) {
    let join = |list: &[qdash_data::sources::almanac::Activity]| {
        list.iter()
            .map(|x| x.vi.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    match (&a.good_for, &a.avoid) {
        (Some(g), Some(v)) => (join(g), join(v)),
        _ => (String::new(), String::new()),
    }
}

/// "Dữ liệu thời tiết: Open-Meteo.com" (contract B2): the config credit of
/// the weather part.
fn weather_credit(cx: &Cx<'_>) -> Option<kit::Link> {
    let (_, cfg) = cx.config.sources.iter().find(|(k, _)| *k == "weather")?;
    let c = cfg.credit(Some("weather"))?;
    Some(kit::Link {
        href: c.href.get_ref().clone(),
        label: cx.i18n.t_args(
            tag(cx.lang),
            "today-weather-source",
            &args(&[("name", Text(c.name.get_ref().get(cx.lang)))]),
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_midnight_is_local() {
        // 2026-12-17T03:12:00Z = 10:12 at +07:00 → 2026-12-17T17:00:00Z.
        assert_eq!(next_midnight(1_797_477_120, 25_200), 1_797_526_800);
        // 23:59:59 local → one second later.
        assert_eq!(next_midnight(1_797_526_799, 25_200), 1_797_526_800);
        assert_eq!(next_midnight(1_797_526_800, 25_200), 1_797_613_200);
    }

    #[test]
    fn seasons_of_the_south() {
        assert_eq!(season_key(12), "dry");
        assert_eq!(season_key(4), "dry");
        assert_eq!(season_key(5), "rainy");
        assert_eq!(season_key(11), "rainy");
    }

    #[test]
    fn the_card_moon_waxes_on_the_right() {
        use qplat_astro::moon::PhaseName;
        let m = |illumination, age_days, name| MoonPhase {
            age_days,
            illumination,
            name,
        };
        // first quarter: the right half, a straight terminator
        let q = m(0.5, 7.4, PhaseName::FirstQuarter);
        assert!(waxing(&q));
        assert_eq!(
            super::super::sky::moon_path(12.0, 12.0, 10.0, q.illumination, waxing(&q)),
            "M12 2A10 10 0 0 1 12 22A0 10 0 0 1 12 2z"
        );
        // waning gibbous: lit on the left
        assert!(!waxing(&m(0.75, 20.0, PhaseName::WaningGibbous)));
    }

    /// The four principal phases of December 2026 to January 2027, at the
    /// instants qplat-astro computes, drawn on the card's moon (it took
    /// over this check from the night scene's moon, owner 20/12/2026).
    #[test]
    fn the_card_moon_is_drawn_at_its_real_phase() {
        use qplat_astro::moon::Principal;
        let (cx, cy, r) = (12.0_f64, 12.0_f64, 10.0_f64);
        let draw = |t: i64| {
            let p = moon_phase(t, 7 * 60);
            super::super::sky::moon_path(cx, cy, r, p.illumination, waxing(&p))
        };
        let top = format!("M{cx} {}", cy - r);
        let bottom = cy + r;
        // rx of the terminator: the second arc's first number
        let terminator_rx = |p: &str| -> f64 {
            let arc = p.split('A').nth(2).expect("two arcs");
            arc.split(' ').next().unwrap().parse().unwrap()
        };
        let mut seen = Vec::new();
        // 2026-12-17 00:00 +07:00, two weeks back
        let mut t = 1_797_440_400 - 14 * 86_400;
        while seen.len() < 4 {
            let event = qplat_astro::next_principal_phase(t);
            t = event.unix;
            if seen.iter().any(|(k, _)| *k == event.kind) {
                continue;
            }
            let p = draw(event.unix);
            match event.kind {
                Principal::NewMoon => assert_eq!(p, "", "new moon"),
                Principal::FirstQuarter => {
                    assert!(
                        p.starts_with(&format!("{top}A{r} {r} 0 0 1 {cx} {bottom}A")),
                        "{p}"
                    );
                    assert!(terminator_rx(&p) <= 1.0, "{p}");
                }
                Principal::FullMoon => {
                    assert!(p.starts_with(&format!("{top}a{r} {r} 0 1 1 0 20")), "{p}");
                }
                Principal::LastQuarter => {
                    assert!(
                        p.starts_with(&format!("{top}A{r} {r} 0 0 0 {cx} {bottom}A")),
                        "{p}"
                    );
                    assert!(terminator_rx(&p) <= 1.0, "{p}");
                }
            }
            seen.push((event.kind, event.unix));
        }
        // a waxing crescent three days after new moon: a thin right sliver
        let new = seen
            .iter()
            .find(|(k, _)| *k == Principal::NewMoon)
            .unwrap()
            .1;
        let crescent = draw(new + 3 * 86_400);
        assert!(crescent.contains(" 0 0 1 "), "{crescent}");
    }

    #[test]
    fn the_strip_starts_at_the_current_hour_and_never_shows_a_past_one() {
        let h = |hour: i64, pct| weather::Hour {
            t: Timestamp::from_second(hour * 3600).unwrap(),
            pct,
            mm: 0.0,
        };
        let next: Vec<_> = (10..16).map(|i| h(i, 0)).collect();
        let chart: Vec<_> = (10..22).map(|i| h(i, 50)).collect();
        let hours = |c, now| {
            hours_from(&next, c, now)
                .iter()
                .map(|x| (x.t.as_second() / 3600, x.pct))
                .collect::<Vec<_>>()
        };
        // fresh (10:12): the six rows as they are
        let at = |hm: f64| (hm * 3600.0) as i64;
        assert_eq!(
            hours(Some(&chart), at(10.2)),
            (10..16).map(|i| (i, 0)).collect::<Vec<_>>()
        );
        // two hours old (12:20): from 12h, the chart carries on after 15h
        assert_eq!(
            hours(Some(&chart), at(12.33)),
            [(12, 0), (13, 0), (14, 0), (15, 0), (16, 50), (17, 50)]
        );
        // without the chart the strip is shorter, never earlier
        assert_eq!(hours(None, at(12.33)), [(12, 0), (13, 0), (14, 0), (15, 0)]);
        assert!(hours(None, at(16.0)).is_empty());
    }

    #[test]
    fn rain_words_when_dry_and_wet() {
        let i18n = crate::state::i18n().expect("locales");
        let text = include_str!("../../../../config/example/qdash.toml");
        let config = qdash_config::load_str(text, "qdash.toml")
            .expect("example")
            .config;
        let t0: Timestamp = "2026-12-17T03:00:00Z".parse().expect("ts");
        let hour = |i: i64, mm: f64| weather::Hour {
            t: Timestamp::from_second(t0.as_second() + i * 3600).expect("ts"),
            pct: 0,
            mm,
        };
        for (lang, [dry, hardly, rain], peak, now, h11) in [
            (
                Lang::Vi,
                ["Không mưa", "Hầu như không mưa", "Có mưa"],
                "1,3",
                "Bây giờ",
                "11h",
            ),
            (
                Lang::En,
                ["No rain", "Hardly any rain", "Rain"],
                "1.3",
                "Now",
                "11:00",
            ),
        ] {
            let cx = Cx {
                i18n: &i18n,
                lang,
                config: &config,
                now: t0.as_second(),
            };
            let hours: Vec<weather::Hour> = (0..6).map(|i| hour(i, 0.0)).collect();
            let mut m = kit::Text::new();
            strip_text(&cx, &hours.iter().collect::<Vec<_>>(), &mut m);
            assert_eq!(m["strip_say"], dry);
            assert_eq!(m["strip_hint"], "");
            assert_eq!(m["strip_dry"], "1");
            assert_eq!(m["strip_top"], "");
            for i in 0..HOURS {
                assert_eq!(m[HOUR_KEYS[i][0]], "", "a dry hour has no value");
                assert_eq!(m[HOUR_KEYS[i][2]], "0");
            }
            // the current hour reads "now", the next ones their hour
            assert_eq!(m["hr_h0"], now);
            assert_eq!(m["hr_h1"], h11);
            // under half a millimetre in all: the sentence alone
            let hours: Vec<weather::Hour> = [0.0, 0.1, 0.3, 0.0, 0.0, 0.0]
                .iter()
                .enumerate()
                .map(|(i, mm)| hour(i as i64, *mm))
                .collect();
            let mut m = kit::Text::new();
            strip_text(&cx, &hours.iter().collect::<Vec<_>>(), &mut m);
            assert_eq!(m["strip_say"], hardly);
            assert_eq!(m["strip_dry"], "1");
            assert!(!m["strip_hint"].is_empty());
            // the first of two equal peaks, rounded to a tenth
            let hours: Vec<weather::Hour> = [0.0, 1.26, 0.4, 1.26, 0.0, 0.0]
                .iter()
                .enumerate()
                .map(|(i, mm)| hour(i as i64, *mm))
                .collect();
            let mut m = kit::Text::new();
            strip_text(&cx, &hours.iter().collect::<Vec<_>>(), &mut m);
            assert_eq!(m["strip_say"], rain);
            assert_eq!(m["strip_dry"], "0");
            assert_eq!(m["strip_top"], "1");
            assert_eq!(m["hr_v1"], peak);
            assert_eq!(m["hr_v2"], if lang == Lang::Vi { "0,4" } else { "0.4" });
            assert_eq!(m["hr_v4"], "");
            assert_eq!(m["hr_l1"], rain_level(1.26).to_string());
            assert!(m["strip_hint"].contains(peak), "{}", m["strip_hint"]);
            assert!(m["strip_hint"].contains(h11));
            // fewer hours than columns: the rest stay empty
            let mut m = kit::Text::new();
            strip_text(&cx, &hours.iter().take(2).collect::<Vec<_>>(), &mut m);
            assert_eq!(m["hr_h2"], "");
            assert_eq!(m["hr_l5"], "0");
        }
    }

    #[test]
    fn rain_levels_grow_with_the_square_root() {
        assert_eq!(rain_level(0.0), 0);
        assert_eq!(rain_level(0.04), 0);
        assert_eq!(rain_level(f64::NAN), 0);
        // a drizzle still shows
        assert_eq!(rain_level(0.05), 1);
        assert_eq!(rain_level(0.1), 1);
        assert_eq!(rain_level(0.4), 3);
        assert_eq!(rain_level(1.25), 5);
        assert_eq!(rain_level(5.0), LEVELS);
        assert_eq!(rain_level(50.0), LEVELS);
    }

    #[test]
    fn lucky_hours_of_the_day() {
        let i18n = crate::state::i18n().expect("locales");
        let text = include_str!("../../../../config/example/qdash.toml");
        let config = qdash_config::load_str(text, "qdash.toml")
            .expect("example")
            .config;
        let date = SolarDate::new(2026, 12, 17).expect("date");
        for (lang, first, last) in [
            (Lang::Vi, "Dần (3–5h)", "Hợi (21–23h)"),
            (Lang::En, "Dần (03:00–05:00)", "Hợi (21:00–23:00)"),
        ] {
            let cx = Cx {
                i18n: &i18n,
                lang,
                config: &config,
                now: 0,
            };
            let hours = lucky_hours(&cx, date);
            assert_eq!(hours.len(), 6);
            assert_eq!(hours[0], first);
            assert_eq!(hours[5], last);
        }
    }
}
