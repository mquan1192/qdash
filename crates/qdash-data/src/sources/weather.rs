//! `weather` and air: `https://feeds.qhome.cloud/qhome-weather.js`
//! (contract B2, B2a, B3a), feed only. Task R1-05 builds the adapter
//! (R1-PAYLOADS § 4).
//!
//! One file, two envelopes: `weather` ages from `generatedAt` (stale 60 min,
//! expired 6 h, the source policy) and `air` from its own `generatedAt`
//! ([`AIR`]). The optional blocks (`dailyForecast`, `rainChartHours`, `air`)
//! are validated alone: a missing or bad one is `None`, the rest stays.
//! `observedAt` may be `""` (then `None`). Sun, moon and season are
//! computed by `qplat-astro` (`/api/today` `sun`, `moon`, `season`); the
//! feed's sunrise and sunset win while it is fresh.

use std::time::Duration;

use jiff::Timestamp;
use jiff::civil::{Date, Time};
use jiff::tz::Offset;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::Setup;
use crate::http::{ErrorKind, FetchError};
use crate::hub::Limits;
use crate::source::{Feed, Fetched, Source, check_as_of, parse_time};

/// The config id.
pub const ID: &str = "weather";
/// `true`: the adapter is built (R1-05).
pub const BUILT: bool = true;
/// The feed file's global name.
pub const GLOBAL: &str = "__QHOME_WEATHER__";
/// Age limits of the air block (from its own `generatedAt`).
pub const AIR: Limits = Limits {
    stale_after: Some(Duration::from_secs(90 * 60)),
    expire_after: Some(Duration::from_secs(6 * 3600)),
};

/// The whole file as held: weather and the air block; stored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeatherFile {
    pub weather: Weather,
    pub air: Option<Air>,
}

/// The `weather` envelope value of `/api/today`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Weather {
    /// Open-Meteo's observation time; `None` when the feed had `""`.
    pub observed_at: Option<Timestamp>,
    pub now: Now,
    pub rain: Rain,
    /// The 3-day forecast from today (B3a); `None` when absent or invalid.
    pub days: Option<Vec<Day>>,
    /// Today's sunrise and sunset from the feed.
    pub sun: Option<Sun>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Now {
    pub temp_c: f64,
    pub feels_c: f64,
    /// Relative humidity, %.
    pub humidity: u8,
    pub wind_kmh: f64,
    pub precip_mm: f64,
    /// WMO weather code, 0–99.
    pub code: u8,
    pub sky: Sky,
}

/// The sky word of a WMO code; a code outside the list is `unknown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Sky {
    Clear,
    PartlyCloudy,
    Cloudy,
    Fog,
    Drizzle,
    Rain,
    Showers,
    Thunder,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rain {
    /// The six-hour sentence, from `rainForecastHours`.
    pub next_6h: Outlook,
    /// The next six hours (`rainForecastHours`, exactly 6).
    pub next: Vec<Hour>,
    /// The 12 hourly bars (`rainChartHours`); `None` when absent or invalid.
    pub hourly: Option<Vec<Hour>>,
}

/// Rain in the next six hours, by the highest hourly probability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outlook {
    Unlikely,
    Possible,
    Likely,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hour {
    pub t: Timestamp,
    /// Probability of precipitation, %.
    pub pct: u8,
    pub mm: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Day {
    pub date: Date,
    pub code: u8,
    pub sky: Sky,
    pub high_c: i16,
    pub low_c: i16,
    pub rain_pct: u8,
    pub rain_mm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sun {
    pub sunrise: Timestamp,
    pub sunset: Timestamp,
}

/// The `air` envelope value of `/api/today`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Air {
    /// The block's own time: the `as_of` of the `air` envelope.
    pub generated_at: Timestamp,
    pub observed_at: Option<Timestamp>,
    /// US AQI, 0–999.
    pub aqi: u16,
    /// From the US EPA breakpoints, computed by qdash.
    pub category: AqiCategory,
    pub uv: f64,
    pub uv_max: Option<f64>,
    /// µg/m³ (details only).
    pub pm25: f64,
    pub pm10: f64,
}

/// US EPA AQI categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AqiCategory {
    Good,
    Moderate,
    Sensitive,
    Unhealthy,
    VeryUnhealthy,
    Hazardous,
}

/// The only time zone the feed may name.
const TIMEZONE: &str = "Asia/Ho_Chi_Minh";
/// The feed's local offset (UTC+7, no daylight saving).
const LOCAL: i32 = 7 * 3600;
/// `observedAt` may trail `generatedAt` by this much, or lead it by 15 min.
const OBSERVED_BEHIND: i64 = 3 * 3600;
const OBSERVED_AHEAD: i64 = 15 * 60;

/// The adapter for `setup`: the feed file, read every refresh.
pub fn adapter(setup: &Setup<'_>) -> impl Source<Value = WeatherFile> + use<> {
    Feed::new(ID, setup.url.clone(), GLOBAL, setup.policy.clone(), decode).with_empty(is_empty)
}

/// Weather has no list: never `empty` once held.
pub fn is_empty(_: &WeatherFile) -> bool {
    false
}

/// Checks the JSON of the feed file at `now`. The core (`generatedAt`,
/// `timezone`, current conditions, `rainForecastHours`) must be valid or the
/// whole file is rejected and the held value stays. `dailyForecast`,
/// `rainChartHours`, today's `solarDays` entry and `air` are each validated
/// alone: a bad or missing one becomes `None` and the rest is kept.
/// `calendarDays`, `moon` and `location` are ignored. `as_of` is
/// `generatedAt`; the air block carries its own.
pub fn decode(json: Value, now: Timestamp) -> Result<Fetched<WeatherFile>, FetchError> {
    let root = json
        .as_object()
        .ok_or_else(|| bad("the file is not an object"))?;
    let generated = time(root, "generatedAt")?;
    check_as_of(generated, now)?;
    if text(root, "timezone")? != TIMEZONE {
        return Err(bad("`timezone` is not Asia/Ho_Chi_Minh"));
    }
    let observed = match text(root, "observedAt")? {
        "" => None,
        s => {
            let t = parse_time("observedAt", s)?;
            let lag = generated.as_second().saturating_sub(t.as_second());
            if !(-OBSERVED_AHEAD..=OBSERVED_BEHIND).contains(&lag) {
                return Err(bad("`observedAt` is far from `generatedAt`"));
            }
            Some(t)
        }
    };
    let code = int(root, "code", 0, 99)?;
    let now_block = Now {
        temp_c: num(root, "temperatureC", -20.0, 60.0)?,
        feels_c: num(root, "apparentTemperatureC", -20.0, 60.0)?,
        humidity: int(root, "humidityPct", 0, 100)? as u8,
        wind_kmh: num(root, "windKmh", 0.0, 300.0)?,
        precip_mm: num(root, "precipitationMm", 0.0, 500.0)?,
        code: code as u8,
        sky: sky(code as u8),
    };
    let next = hours(root, "rainForecastHours", 6, true)?;
    if let (Some(obs), Some(first)) = (observed, next.first()) {
        let hour = obs.as_second().div_euclid(3600).saturating_mul(3600);
        if first.0.t.as_second() < hour {
            return Err(bad("`rainForecastHours` starts before `observedAt`"));
        }
    }
    let next: Vec<Hour> = next.into_iter().map(|(h, _)| h).collect();
    let today = local_date(generated);
    let weather = Weather {
        observed_at: observed,
        now: now_block,
        rain: Rain {
            next_6h: outlook(&next),
            next,
            hourly: optional(
                "rainChartHours",
                || {
                    Ok(hours(root, "rainChartHours", 12, false)?
                        .into_iter()
                        .map(|(h, _)| h)
                        .collect())
                },
                root,
            ),
        },
        days: optional("dailyForecast", || days(root, today), root),
        sun: optional("solarDays", || sun(root, today), root),
    };
    let air = optional("air", || air(root, now), root);
    Ok(Fetched::new(WeatherFile { weather, air }, generated))
}

fn bad(detail: impl Into<String>) -> FetchError {
    FetchError::new(ErrorKind::Invalid, detail)
}

/// An optional block: absent is `None` quietly, invalid is `None` with a
/// log line, the rest of the file stays.
fn optional<T>(
    key: &str,
    read: impl FnOnce() -> Result<T, FetchError>,
    root: &Map<String, Value>,
) -> Option<T> {
    if root.get(key).is_none_or(Value::is_null) {
        return None;
    }
    match read() {
        Ok(v) => Some(v),
        Err(e) => {
            log::warn!("weather: block `{key}` dropped: {}", e.detail());
            None
        }
    }
}

fn field<'a>(o: &'a Map<String, Value>, key: &str) -> Result<&'a Value, FetchError> {
    o.get(key).ok_or_else(|| bad(format!("`{key}` is missing")))
}

fn text<'a>(o: &'a Map<String, Value>, key: &str) -> Result<&'a str, FetchError> {
    field(o, key)?
        .as_str()
        .ok_or_else(|| bad(format!("`{key}` is not a string")))
}

fn time(o: &Map<String, Value>, key: &str) -> Result<Timestamp, FetchError> {
    parse_time(key, text(o, key)?)
}

/// A JSON number (never a string) inside `lo..=hi`.
fn num(o: &Map<String, Value>, key: &str, lo: f64, hi: f64) -> Result<f64, FetchError> {
    let v = field(o, key)?
        .as_f64()
        .filter(|v| v.is_finite())
        .ok_or_else(|| bad(format!("`{key}` is not a number")))?;
    if (lo..=hi).contains(&v) {
        Ok(v)
    } else {
        Err(bad(format!("`{key}` {v} is outside {lo}..{hi}")))
    }
}

/// A JSON integer inside `lo..=hi`.
fn int(o: &Map<String, Value>, key: &str, lo: i64, hi: i64) -> Result<i64, FetchError> {
    let v = field(o, key)?
        .as_i64()
        .ok_or_else(|| bad(format!("`{key}` is not an integer")))?;
    if (lo..=hi).contains(&v) {
        Ok(v)
    } else {
        Err(bad(format!("`{key}` {v} is outside {lo}..{hi}")))
    }
}

fn array<'a>(o: &'a Map<String, Value>, key: &str, len: usize) -> Result<&'a [Value], FetchError> {
    let a = field(o, key)?
        .as_array()
        .ok_or_else(|| bad(format!("`{key}` is not an array")))?;
    if a.len() == len {
        Ok(a)
    } else {
        Err(bad(format!("`{key}` has {} entries, not {len}", a.len())))
    }
}

fn entry<'a>(v: &'a Value, key: &str) -> Result<&'a Map<String, Value>, FetchError> {
    v.as_object()
        .ok_or_else(|| bad(format!("an entry of `{key}` is not an object")))
}

/// Hourly rows: exactly `len`, one hour apart. The forecast rows also carry
/// a WMO `code` (checked, not kept).
fn hours(
    root: &Map<String, Value>,
    key: &str,
    len: usize,
    with_code: bool,
) -> Result<Vec<(Hour, u8)>, FetchError> {
    let mut out: Vec<(Hour, u8)> = Vec::with_capacity(len);
    for v in array(root, key, len)? {
        let o = entry(v, key)?;
        let t = time(o, "time")?;
        if let Some((prev, _)) = out.last()
            && t.as_second().saturating_sub(prev.t.as_second()) != 3600
        {
            return Err(bad(format!("`{key}` is not in hourly steps")));
        }
        let code = if with_code {
            int(o, "code", 0, 99)? as u8
        } else {
            0
        };
        out.push((
            Hour {
                t,
                pct: int(o, "probabilityPct", 0, 100)? as u8,
                mm: num(o, "precipitationMm", 0.0, 500.0)?,
            },
            code,
        ));
    }
    Ok(out)
}

/// Rain in the next six hours by the highest hourly probability: under 20 %
/// unlikely, under 50 % possible, else likely (PROPOSED thresholds).
fn outlook(next: &[Hour]) -> Outlook {
    match next.iter().map(|h| h.pct).max().unwrap_or(0) {
        0..20 => Outlook::Unlikely,
        20..50 => Outlook::Possible,
        _ => Outlook::Likely,
    }
}

fn days(root: &Map<String, Value>, today: Date) -> Result<Vec<Day>, FetchError> {
    let mut out: Vec<Day> = Vec::with_capacity(3);
    for v in array(root, "dailyForecast", 3)? {
        let o = entry(v, "dailyForecast")?;
        let date: Date = text(o, "date")?
            .parse()
            .map_err(|_| bad("`date` is not a date"))?;
        let want = match out.last() {
            Some(prev) => prev.date.tomorrow().map_err(|_| bad("`date` overflows"))?,
            None => today,
        };
        if date != want {
            return Err(bad("`dailyForecast` does not run from today by day"));
        }
        let code = int(o, "code", 0, 99)? as u8;
        let high = int(o, "maxC", -20, 60)?;
        let low = int(o, "minC", -20, 60)?;
        if low > high {
            return Err(bad("`minC` is above `maxC`"));
        }
        out.push(Day {
            date,
            code,
            sky: sky(code),
            high_c: high as i16,
            low_c: low as i16,
            rain_pct: int(o, "rainPct", 0, 100)? as u8,
            rain_mm: num(o, "rainMm", 0.0, 500.0)?,
        });
    }
    Ok(out)
}

/// Today's sunrise and sunset: at least three days, today's entry present,
/// both times on its date, sunrise 05:00 to 07:30 and sunset 17:00 to 19:00
/// local (else the computed times win, so the feed's are dropped).
fn sun(root: &Map<String, Value>, today: Date) -> Result<Sun, FetchError> {
    let list = field(root, "solarDays")?
        .as_array()
        .filter(|a| a.len() >= 3)
        .ok_or_else(|| bad("`solarDays` has fewer than 3 entries"))?;
    for v in list {
        let o = entry(v, "solarDays")?;
        let date: Date = text(o, "date")?
            .parse()
            .map_err(|_| bad("`date` is not a date"))?;
        if date != today {
            continue;
        }
        let (rise, set) = (time(o, "sunrise")?, time(o, "sunset")?);
        let at = local;
        let (r, s) = (at(rise), at(set));
        let t = |h, m| Time::constant(h, m, 0, 0);
        if r.date() != today
            || s.date() != today
            || !(t(5, 0)..=t(7, 30)).contains(&r.time())
            || !(t(17, 0)..=t(19, 0)).contains(&s.time())
        {
            return Err(bad("today's sunrise or sunset is out of range"));
        }
        return Ok(Sun {
            sunrise: rise,
            sunset: set,
        });
    }
    Err(bad("`solarDays` has no entry for today"))
}

fn air(root: &Map<String, Value>, now: Timestamp) -> Result<Air, FetchError> {
    let o = field(root, "air")?
        .as_object()
        .ok_or_else(|| bad("`air` is not an object"))?;
    let generated = time(o, "generatedAt")?;
    check_as_of(generated, now)?;
    let observed = match text(o, "observedAt")? {
        "" => None,
        s => Some(parse_time("observedAt", s)?),
    };
    if let Some(s) = o.get("uvMaxAt").and_then(Value::as_str)
        && !s.is_empty()
    {
        parse_time("uvMaxAt", s)?;
    }
    let aqi = int(o, "usAqi", 0, 999)? as u16;
    Ok(Air {
        generated_at: generated,
        observed_at: observed,
        aqi,
        category: category(aqi),
        uv: num(o, "uvIndex", 0.0, 20.0)?,
        uv_max: match o.get("uvMaxToday") {
            None | Some(Value::Null) => None,
            Some(_) => Some(num(o, "uvMaxToday", 0.0, 20.0)?),
        },
        pm25: num(o, "pm25", 0.0, 1000.0)?,
        pm10: num(o, "pm10", 0.0, 1000.0)?,
    })
}

/// The US EPA breakpoints.
pub fn category(aqi: u16) -> AqiCategory {
    match aqi {
        0..=50 => AqiCategory::Good,
        51..=100 => AqiCategory::Moderate,
        101..=150 => AqiCategory::Sensitive,
        151..=200 => AqiCategory::Unhealthy,
        201..=300 => AqiCategory::VeryUnhealthy,
        _ => AqiCategory::Hazardous,
    }
}

/// The sky word of a WMO code; snow and codes off the list are `unknown`.
pub fn sky(code: u8) -> Sky {
    match code {
        0 | 1 => Sky::Clear,
        2 => Sky::PartlyCloudy,
        3 => Sky::Cloudy,
        45 | 48 => Sky::Fog,
        51 | 53 | 55 | 56 | 57 => Sky::Drizzle,
        61 | 63 | 65 | 66 | 67 => Sky::Rain,
        80..=82 => Sky::Showers,
        95 | 96 | 99 => Sky::Thunder,
        _ => Sky::Unknown,
    }
}

/// `t` on the feed's local clock (UTC+7). Through the offset, which jiff
/// converts for every timestamp, never by adding seven hours to `t` (that
/// overflows near the end of jiff's range: R1-21 M1 (d)).
fn local(t: Timestamp) -> jiff::civil::DateTime {
    Offset::from_seconds(LOCAL)
        .unwrap_or(Offset::UTC)
        .to_datetime(t)
}

fn local_date(t: Timestamp) -> Date {
    local(t).date()
}
