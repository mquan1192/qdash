//! The Today card (A1, A2, B1, B2, B2a; owner task R1-09): clock, dates,
//! lunar date, sun and, from R1-09, the almanac, weather, air, moon, season
//! and holiday countdown read from `inp.sources` (`almanac`, `weather`,
//! `holidays`). Templates: `components/today*.html`; strings: `today.ftl`;
//! API: `routes/api/today.rs`.

use qdash_config::Lang;
use qdash_data::sources::almanac::Almanac;
use qdash_data::sources::holidays::Countdown;
use qdash_data::sources::weather::{Air, Weather};
use qplat_web::fmt as qfmt;

use super::kit::{self, Cx};
use super::{Inputs, Moment, Num, Text, args, hm, icons, locale, tag};

/// The Today card.
pub struct Today {
    pub greeting: String,
    pub hm: String,
    pub s: String,
    pub iso: String,
    pub offset_s: i32,
    pub date_long: String,
    pub date_short: String,
    pub lunar: String,
    pub lunar_short: String,
    pub lunar_year: String,
    pub sun_line: String,
    pub sun_glyph: &'static str,
    /// Share of the daylight already gone, 0–100 (SVG width).
    pub day_progress: u8,
    pub mascot: Option<String>,
}

/// The Today card at `moment`.
pub fn build(inp: &Inputs<'_>, lang: Lang, moment: &Moment) -> Today {
    let l = tag(lang);
    let i18n = inp.i18n;
    let loc = locale(lang);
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
    let (lunar_line, lunar_short, lunar_year, mascot) = match lunar {
        Some(ld) => {
            let a = args(&[
                ("day", Num(f64::from(ld.day))),
                ("month", Num(f64::from(ld.month))),
                ("prefix", Text(if ld.day <= 10 { "mung" } else { "ngay" })),
                ("leap", Text(if ld.leap { "yes" } else { "no" })),
            ]);
            let year = qplat_astro::year_stem_branch(ld.year);
            let year_name = year.name_vi();
            (
                i18n.t_args(l, "lunar-date", &a),
                i18n.t_args(l, "lunar-short", &a),
                i18n.t_args(l, "lunar-year", &args(&[("year", Text(&year_name))])),
                icons::mascot(year.branch).map(|f| inp.assets.url(f)),
            )
        }
        None => (String::new(), String::new(), String::new(), None),
    };
    let now = inp.now;
    let local_secs = |unix: i64| (unix + i64::from(moment.offset_s)).rem_euclid(86_400);
    let at = |unix: i64| args(&[("time", Text(&hm(local_secs(unix))))]);
    let (sun_line, sun_glyph) = if now < moment.sunrise {
        (i18n.t_args(l, "sun-rise", &at(moment.sunrise)), "sunrise")
    } else if now < moment.sunset {
        (i18n.t_args(l, "sun-set", &at(moment.sunset)), "sunset")
    } else {
        (
            i18n.t_args(l, "sun-rise-tomorrow", &at(moment.sunrise + 86_400)),
            "sunrise",
        )
    };
    let day_len = (moment.sunset - moment.sunrise).max(1);
    let progress = ((now - moment.sunrise).clamp(0, day_len) * 100 / day_len) as u8;
    Today {
        greeting: i18n.t_args(l, "greeting", &args(&[("period", Text(period))])),
        hm: format!("{:02}:{:02}", t.hour, t.minute),
        s: format!("{:02}", t.second),
        iso: qfmt::rfc3339_utc(now),
        offset_s: moment.offset_s,
        date_long: qfmt::date_long(loc, date),
        date_short: format!(
            "{}, {}",
            qfmt::weekday_name(loc, date.weekday()),
            qfmt::day_month(loc, date)
        ),
        lunar: lunar_line,
        lunar_short,
        lunar_year,
        sun_line,
        sun_glyph,
        day_progress: progress,
        mascot,
    }
}

/// Script strings of the Today card; R1-09.
pub fn island(_inp: &Inputs<'_>, _lang: Lang) -> Option<serde_json::Value> {
    None
}

// The `text` maps of `/api/today?lang=` (R1-PLAN § 1 convention 2):
// `data-qd-text` key → ready-to-print string, one function per envelope.
// Empty until R1-09.

pub fn almanac_text(_cx: &Cx<'_>, _value: &Almanac) -> kit::Text {
    kit::Text::new()
}

pub fn weather_text(_cx: &Cx<'_>, _value: &Weather) -> kit::Text {
    kit::Text::new()
}

pub fn air_text(_cx: &Cx<'_>, _value: &Air) -> kit::Text {
    kit::Text::new()
}

pub fn holidays_text(_cx: &Cx<'_>, _value: &Countdown) -> kit::Text {
    kit::Text::new()
}
