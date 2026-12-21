//! The rain card (B3, B3a; owner task R1-11): a native summary from the
//! `weather` source (the six-hour sentence, three days with high, low and
//! rain chance, hourly bars, one screen-reader sentence) above the sandboxed
//! Windy frame (config `[[embeds]]` id `rain-map`, `kit::Embed`). The two
//! fail independently: the summary has the kit's states, the frame its own
//! placeholder, timeout and "Thử lại". Template: `components/rain.html`;
//! strings: `rain.ftl`; script: `features/rain.js` (bar heights after a live
//! update). It sits in the calendar group until the coordinator moves it.
//!
//! Live updates: [`rain_text`] is the `text` map of the `weather` envelope
//! for this card (keys `rain_*`); the summary is `data-qd-src="weather"`.

use jiff::Timestamp;
use qdash_config::Lang;
use qdash_data::hub::{Envelope, to_json};
use qdash_data::source::State;
use qdash_data::sources::weather::{Hour, Outlook, Weather};
use qplat_web::fmt as qfmt;
use serde_json::json;

use super::kit::{self, About, Cx, Embed, Link, Live};
use super::{Inputs, Num, Text, args, locale, tag};

/// The config `[[embeds]]` id of the Windy frame.
pub const MAP_ID: &str = "rain-map";
/// Most hourly bars (`rainChartHours`).
pub const BARS: usize = 12;
/// Days in the forecast row.
pub const DAYS: usize = 3;
/// How often the script re-reads `/api/today` when no other card does.
pub const EVERY_S: u32 = 300;

/// `text` keys of the hourly bars: chance (`rain_pN`) and hour (`rain_hN`).
const BAR_P: [&str; BARS] = [
    "rain_p0", "rain_p1", "rain_p2", "rain_p3", "rain_p4", "rain_p5", "rain_p6", "rain_p7",
    "rain_p8", "rain_p9", "rain_p10", "rain_p11",
];
const BAR_H: [&str; BARS] = [
    "rain_h0", "rain_h1", "rain_h2", "rain_h3", "rain_h4", "rain_h5", "rain_h6", "rain_h7",
    "rain_h8", "rain_h9", "rain_h10", "rain_h11",
];
/// `text` keys of a day: name, "32° / 24°", "Mưa 30%".
const DAY_KEYS: [[&str; 3]; DAYS] = [
    ["rain_d0", "rain_d0_t", "rain_d0_p"],
    ["rain_d1", "rain_d1_t", "rain_d1_p"],
    ["rain_d2", "rain_d2_t", "rain_d2_p"],
];

/// The rain card; nothing is printed when `shown` is `false` (no weather
/// source and no `rain-map` frame in the config).
pub struct Rain {
    pub shown: bool,
    /// "Dự báo mưa TP.HCM".
    pub title: String,
    pub about: Option<About>,
    pub sum: Option<Summary>,
    pub embed: Option<Embed>,
    /// "Mở Windy" (the frame's `href`).
    pub open: Option<Link>,
    /// "Nguồn: Open-Meteo.com" (the weather credit; CC BY 4.0).
    pub credit: Option<Link>,
}

/// The native summary: one live node on the `weather` source.
pub struct Summary {
    pub live: Live,
    /// The `rain_*` strings at render ([`rain_text`]); empty without a value.
    pub text: kit::Text,
    pub days: Vec<DayCell>,
    pub bars: Vec<Bar>,
    /// "Khả năng mưa theo giờ, %".
    pub caption: String,
    /// "Bây giờ": the label of the current hour's bar.
    pub now: String,
}

impl Summary {
    /// The string of `key` at render ("" when not shown).
    pub fn val(&self, key: &str) -> &str {
        self.text.get(key).map_or("", String::as_str)
    }
}

pub struct DayCell {
    pub name: &'static str,
    pub temp: &'static str,
    pub pct: &'static str,
}

pub struct Bar {
    pub pk: &'static str,
    pub hk: &'static str,
    /// `data-p`: the chance rounded to 5 % (rain.css maps it to a height).
    pub p: u8,
    /// The bar of the current hour (its hour label reads "Bây giờ").
    pub now: bool,
}

/// A copy of a link (`kit::Link` is not `Clone`).
fn dup(link: Option<&Link>) -> Option<Link> {
    link.map(|l| Link {
        href: l.href.clone(),
        label: l.label.clone(),
    })
}

/// The chance rounded to the nearest 5 % (the bar heights of `rain.css`).
pub fn step(pct: u8) -> u8 {
    let p = pct.min(100);
    (p + 2) / 5 * 5
}

pub(crate) fn hour_label(cx: &Cx<'_>, t: Timestamp) -> String {
    let offset_s = cx.config.utc_offset_minutes() * 60;
    let local = qfmt::DateTime::from_unix(t.as_second(), offset_s);
    cx.i18n.t_args(
        tag(cx.lang),
        "rain-hour",
        &args(&[("n", Num(f64::from(local.hour)))]),
    )
}

/// The first hour with the highest chance.
fn peak(hours: &[Hour]) -> Option<&Hour> {
    hours
        .iter()
        .fold(None, |best: Option<&Hour>, h| match best {
            Some(b) if b.pct >= h.pct => Some(b),
            _ => Some(h),
        })
}

fn pct(cx: &Cx<'_>, n: u8) -> String {
    cx.i18n
        .t_args(tag(cx.lang), "rain-pct", &args(&[("n", Num(f64::from(n)))]))
}

/// The index of the bar whose hour holds `now` (seconds), if any.
pub fn now_bar(hours: &[Hour], now: i64) -> Option<usize> {
    hours.iter().position(|h| {
        let t = h.t.as_second();
        t <= now && now < t + 3600
    })
}

/// The bars' hours: the 12-hour chart, or the six-hour rows without it.
fn bar_hours(w: &Weather) -> &[Hour] {
    let hours = w.rain.hourly.as_deref().unwrap_or(&w.rain.next);
    &hours[..hours.len().min(BARS)]
}

/// The `text` map of the rain card for a `weather` value (keys `rain_*`):
/// `rain_6h` (the six-hour sentence), `rain_level` (`unlikely`, `possible`,
/// `likely`), `rain_peak`, `rain_sr` (the whole forecast in one sentence),
/// `rain_dN`, `rain_dN_t`, `rain_dN_p` per day, `rain_pN`, `rain_hN`
/// per hourly bar and `rain_now` (the index of the current hour's bar, ""
/// when no bar holds it).
pub fn rain_text(cx: &Cx<'_>, w: &Weather) -> kit::Text {
    let l = tag(cx.lang);
    let i18n = cx.i18n;
    let mut m = kit::Text::new();
    let level = match w.rain.next_6h {
        Outlook::Unlikely => "unlikely",
        Outlook::Possible => "possible",
        Outlook::Likely => "likely",
    };
    let now_line = match w.rain.next_6h {
        Outlook::Unlikely => i18n.t(l, "rain-6h-unlikely"),
        Outlook::Possible => i18n.t(l, "rain-6h-possible"),
        Outlook::Likely => i18n.t(l, "rain-6h-likely"),
    };
    m.insert("rain_level", level.to_owned());
    let peak6 = peak(&w.rain.next).map(|h| {
        i18n.t_args(
            l,
            "rain-peak",
            &args(&[
                ("first", Text(&pct(cx, h.pct))),
                ("second", Text(&hour_label(cx, h.t))),
            ]),
        )
    });
    m.insert("rain_peak", peak6.clone().unwrap_or_default());

    // days
    let today = Timestamp::from_second(cx.now)
        .map(|t| qdash_data::clock::Zone::from_minutes(cx.config.utc_offset_minutes()).date(t))
        .unwrap_or_default();
    let mut said_days = Vec::new();
    for (d, keys) in w.days.as_deref().unwrap_or(&[]).iter().zip(DAY_KEYS) {
        let name = match (d.date - today).get_days() {
            0 => i18n.t(l, "rain-today"),
            1 => i18n.t(l, "rain-tomorrow"),
            _ => qfmt::Date::new(
                d.date.year().into(),
                d.date.month() as u8,
                d.date.day() as u8,
            )
            .map(|q| qfmt::weekday_name(locale(cx.lang), q.weekday()).to_owned())
            .unwrap_or_default(),
        };
        let high = qfmt::integer(locale(cx.lang), i64::from(d.high_c));
        let low = qfmt::integer(locale(cx.lang), i64::from(d.low_c));
        let temps = args(&[("first", Text(&high)), ("second", Text(&low))]);
        let chance = pct(cx, d.rain_pct);
        m.insert(keys[1], i18n.t_args(l, "rain-temps", &temps));
        m.insert(
            keys[2],
            i18n.t_args(l, "rain-day-pct", &args(&[("label", Text(&chance))])),
        );
        said_days.push(i18n.t_args(
            l,
            "rain-sr-day",
            &args(&[
                ("name", Text(&name)),
                ("first", Text(&high)),
                ("second", Text(&low)),
                ("label", Text(&chance)),
            ]),
        ));
        m.insert(keys[0], name);
    }

    // hourly bars
    let hours = bar_hours(w);
    for (i, h) in hours.iter().enumerate() {
        m.insert(BAR_P[i], qfmt::integer(locale(cx.lang), i64::from(h.pct)));
        m.insert(BAR_H[i], hour_label(cx, h.t));
    }
    m.insert(
        "rain_now",
        now_bar(hours, cx.now).map_or_else(String::new, |i| i.to_string()),
    );

    // one sentence for screen readers
    let mut parts = vec![now_line.clone()];
    parts.extend(peak6);
    if !said_days.is_empty() {
        parts.push(said_days.join("; "));
    }
    if let (Some(first), Some(top)) = (hours.first(), peak(hours)) {
        parts.push(i18n.t_args(
            l,
            "rain-sr-hours",
            &args(&[
                ("n", Num(hours.len() as f64)),
                ("time", Text(&hour_label(cx, first.t))),
                ("first", Text(&pct(cx, top.pct))),
                ("second", Text(&hour_label(cx, top.t))),
            ]),
        ));
    }
    m.insert("rain_sr", format!("{}.", parts.join(". ")));
    m.insert("rain_6h", now_line);
    m
}

/// The rain card.
pub fn build(inp: &Inputs<'_>, lang: Lang) -> Rain {
    let l = tag(lang);
    let i18n = inp.i18n;
    let cx = Cx::of(inp, lang);
    let frame = inp.config.embeds.iter().find(|e| e.id.get_ref() == MAP_ID);
    let slot = inp.sources.weather.as_ref();
    let place = inp.config.place.name.get_ref().get(lang).to_owned();
    let title = i18n.t_args(l, "rain-title", &args(&[("place", Text(&place))]));
    if frame.is_none() && slot.is_none() {
        return Rain {
            shown: false,
            title,
            about: None,
            sum: None,
            embed: None,
            open: None,
            credit: None,
        };
    }

    let open = frame.map(|e| Link {
        href: e.href.get_ref().clone(),
        label: i18n.t_args(l, "open-link", &args(&[("name", Text("Windy"))])),
    });
    let embed = frame.map(|e| {
        let map = i18n.t(l, "rain-map");
        let mut embed = Embed::new(
            i18n,
            lang,
            e.id.get_ref().clone(),
            map,
            e.src.get_ref().clone(),
            e.href.get_ref().clone(),
            "map",
        );
        embed.open = i18n.t_args(l, "open-link", &args(&[("name", Text("Windy"))]));
        embed.loading = i18n.t(l, "rain-map-loading");
        embed.failed = i18n.t(l, "rain-map-failed");
        embed
    });
    let credit = kit::credit(&cx, "weather", Some("weather"));

    // the summary: the weather value while it is shown (fresh or stale)
    let (env, value) = match slot {
        Some(slot) => {
            let ts = Timestamp::from_second(inp.now).unwrap_or(Timestamp::UNIX_EPOCH);
            let snap = slot.snapshot_at(ts);
            let env = snap.envelope_of(|w| Some(to_json(&w.weather)));
            let w = snap.value.as_ref().map(|v| v.value.weather.clone());
            (env, w)
        }
        None => (Envelope::absent(), None),
    };
    let shown = matches!(env.state, State::Fresh | State::Stale);
    let value = value.filter(|_| shown);
    let text = value
        .as_ref()
        .map(|w| rain_text(&cx, w))
        .unwrap_or_default();
    // the message's link: Windy when there is a map, else the data's source
    let live = Live::new(&cx, "weather", &env, dup(open.as_ref().or(credit.as_ref())))
        .messages(i18n.t(l, "rain-expired"), i18n.t(l, "rain-empty"));
    let n_bars = value.as_ref().map_or(BARS, |w| bar_hours(w).len());
    let pcts: Vec<u8> = value
        .as_ref()
        .map(|w| bar_hours(w).iter().map(|h| h.pct).collect())
        .unwrap_or_default();
    let now = value.as_ref().and_then(|w| now_bar(bar_hours(w), inp.now));
    let bars = (0..n_bars)
        .map(|i| Bar {
            pk: BAR_P[i],
            hk: BAR_H[i],
            p: step(pcts.get(i).copied().unwrap_or(0)),
            now: now == Some(i),
        })
        .collect();
    // without a value the three day boxes stay (empty), so every state
    // keeps the fresh box; a value without the 3-day block hides them
    let n_days = match &value {
        Some(w) => w.days.as_ref().map_or(0, |d| d.len().min(DAYS)),
        None => DAYS,
    };
    let days = DAY_KEYS[..n_days]
        .iter()
        .map(|k| DayCell {
            name: k[0],
            temp: k[1],
            pct: k[2],
        })
        .collect();
    let about = About::new(&cx, "rain", title.clone(), vec![i18n.t(l, "rain-about")])
        .source(dup(credit.as_ref()));
    Rain {
        shown: true,
        title,
        about: Some(about),
        sum: Some(Summary {
            live,
            text,
            days,
            bars,
            caption: i18n.t(l, "rain-caption"),
            now: i18n.t(l, "rain-now"),
        }),
        embed,
        open,
        credit,
    }
}

/// Script settings of the rain card: the endpoint it reads when no other
/// card does, and how often.
pub fn island(inp: &Inputs<'_>, lang: Lang) -> Option<serde_json::Value> {
    inp.sources.weather.as_ref()?;
    Some(json!({
        "url": format!("/api/today?lang={}", tag(lang)),
        "every_s": EVERY_S,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_of_five() {
        assert_eq!(step(0), 0);
        assert_eq!(step(2), 0);
        assert_eq!(step(3), 5);
        assert_eq!(step(37), 35);
        assert_eq!(step(38), 40);
        assert_eq!(step(100), 100);
        assert_eq!(step(250), 100);
    }

    #[test]
    fn the_first_highest_hour() {
        let at = |s| Timestamp::from_second(s).unwrap();
        let h = |s, pct| Hour {
            t: at(s),
            pct,
            mm: 0.0,
        };
        let hours = [h(0, 5), h(3600, 40), h(7200, 40), h(10800, 10)];
        assert_eq!(peak(&hours).map(|h| h.t), Some(at(3600)));
        assert!(peak(&[]).is_none());
    }

    #[test]
    fn the_bar_of_the_current_hour() {
        let h = |s| Hour {
            t: Timestamp::from_second(s).unwrap(),
            pct: 0,
            mm: 0.0,
        };
        let hours = [h(7200), h(10800), h(14400)];
        assert_eq!(now_bar(&hours, 7200), Some(0));
        assert_eq!(now_bar(&hours, 10799), Some(0));
        assert_eq!(now_bar(&hours, 10800), Some(1));
        assert_eq!(now_bar(&hours, 17999), Some(2));
        assert_eq!(now_bar(&hours, 18000), None);
        assert_eq!(now_bar(&hours, 7199), None);
        assert_eq!(now_bar(&[], 0), None);
    }
}
