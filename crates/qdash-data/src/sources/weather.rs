//! `weather` and air (contract B2, B2a, B3a), read from Open-Meteo: one
//! forecast request and one air quality request, together.
//!
//! Two envelopes: `weather` ages from the read (stale 60 min, expired 6 h,
//! the source policy) and `air` from its own read ([`AIR`]). When the air
//! request fails the held block stays and the weather still updates. The
//! optional blocks (12 hours, three days, today's sun) are checked alone: a
//! bad one is `None`, the rest stays. Moon and season are computed by
//! `qplat-astro` (`/api/today` `moon`, `season`); Open-Meteo's sunrise and
//! sunset win over the computed ones while they are fresh.

use std::time::Duration;

use bytes::Bytes;
use jiff::Timestamp;
use jiff::civil::{Date, DateTime, Time};
use jiff::tz::Offset;
use serde::{Deserialize, Serialize};

use super::Setup;
use crate::http::{ErrorKind, FetchError, Http, Request};
use crate::hub::Limits;
use crate::source::{FetchCx, Fetched, Policy, Source, Update};

/// The config id.
pub const ID: &str = "weather";
/// `true`: the adapter is built (R1-05).
pub const BUILT: bool = true;
/// Age limits of the air block (from its own read).
pub const AIR: Limits = Limits {
    stale_after: Some(Duration::from_secs(90 * 60)),
    expire_after: Some(Duration::from_secs(6 * 3600)),
};

/// Both answers as held: weather and the air block; stored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeatherFile {
    pub weather: Weather,
    pub air: Option<Air>,
}

/// The `weather` envelope value of `/api/today`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Weather {
    /// Open-Meteo's observation time; `None` only in a copy kept by an
    /// earlier version.
    pub observed_at: Option<Timestamp>,
    pub now: Now,
    pub rain: Rain,
    /// The 3-day forecast from today (B3a); `None` when absent or invalid.
    pub days: Option<Vec<Day>>,
    /// Today's sunrise and sunset from Open-Meteo.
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
    /// The six-hour sentence, from `next`.
    pub next_6h: Outlook,
    /// The next six hours (exactly 6).
    pub next: Vec<Hour>,
    /// The 12 hourly bars; `None` when absent or invalid.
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

/// The forecast request: current conditions, hourly rain and three days.
fn forecast_url((lat, lon): (f64, f64)) -> String {
    format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}\
         &current=weather_code,temperature_2m,apparent_temperature,relative_humidity_2m,\
         precipitation,wind_speed_10m\
         &hourly=precipitation_probability,precipitation\
         &daily=sunrise,sunset,weather_code,temperature_2m_max,temperature_2m_min,\
         precipitation_probability_max,precipitation_sum\
         &forecast_days=3&temperature_unit=celsius&wind_speed_unit=kmh&precipitation_unit=mm\
         &timezone=Asia%2FHo_Chi_Minh"
    )
}

/// The air quality request (CAMS model, a cell of about 11 km).
fn air_url((lat, lon): (f64, f64)) -> String {
    format!(
        "https://air-quality-api.open-meteo.com/v1/air-quality?latitude={lat}&longitude={lon}\
         &current=us_aqi,pm2_5,pm10,uv_index&hourly=uv_index&forecast_days=1\
         &timezone=Asia%2FHo_Chi_Minh"
    )
}

/// The offset of an answer that does not name its own (UTC+7).
const LOCAL: i32 = 7 * 3600;
/// The observation may trail the read by this much, or lead it by 15 min.
const OBSERVED_BEHIND: i64 = 3 * 3600;
const OBSERVED_AHEAD: i64 = 15 * 60;

/// The adapter for `setup`.
pub fn adapter(setup: &Setup<'_>) -> impl Source<Value = WeatherFile> + use<> {
    Adapter {
        forecast: setup.url("forecast", &forecast_url(setup.place)),
        air: setup.url("air", &air_url(setup.place)),
        agent: setup.agent(),
        policy: setup.policy.clone(),
    }
}

struct Adapter {
    forecast: String,
    air: String,
    agent: String,
    policy: Policy,
}

impl Adapter {
    async fn get(&self, http: &Http, url: &str) -> Result<Bytes, FetchError> {
        let req = Request::get(url).user_agent(&self.agent);
        Ok(http.send(req).await?.ok()?.body)
    }
}

impl Source for Adapter {
    type Value = WeatherFile;

    fn id(&self) -> &'static str {
        ID
    }

    fn policy(&self) -> Policy {
        self.policy.clone()
    }

    async fn fetch(&self, cx: &FetchCx<WeatherFile>) -> Result<Update<WeatherFile>, FetchError> {
        let (forecast, air) = tokio::join!(
            self.get(&cx.http, &self.forecast),
            self.get(&cx.http, &self.air)
        );
        let now = cx.now();
        let weather = forecast.and_then(|b| decode(&b, now));
        let air = air.and_then(|b| decode_air(&b, now));
        cx.parts.report(
            "forecast",
            weather
                .as_ref()
                .map(|w| format!("{} °C, code {}", w.now.temp_c, w.now.code))
                .map_err(Clone::clone),
        );
        cx.parts.report(
            "air",
            air.as_ref()
                .map(|a| format!("AQI {}, UV {}", a.aqi, a.uv))
                .map_err(Clone::clone),
        );
        let air = match air {
            Ok(a) => Some(a),
            // The held block keeps its own time, so it ages on its own.
            Err(e) => {
                log::warn!(
                    "weather: air not read, the held block stays: {}",
                    e.detail()
                );
                cx.held().and_then(|h| h.air.clone())
            }
        };
        let weather = weather?;
        Ok(Update::New(Fetched::new(WeatherFile { weather, air }, now)))
    }

    fn is_empty(&self, value: &WeatherFile) -> bool {
        is_empty(value)
    }

    fn same(&self, old: &WeatherFile, new: &WeatherFile) -> bool {
        let known = |a: &Option<Air>| {
            a.clone().map(|a| Air {
                generated_at: Timestamp::UNIX_EPOCH,
                ..a
            })
        };
        old.weather == new.weather && known(&old.air) == known(&new.air)
    }
}

/// Weather has no list: never `empty` once held.
pub fn is_empty(_: &WeatherFile) -> bool {
    false
}

/// One line for `qdash check-sources`.
pub fn describe(v: &WeatherFile) -> String {
    format!(
        "{} °C, {} days, air {}",
        v.weather.now.temp_c,
        v.weather.days.as_ref().map_or(0, Vec::len),
        if v.air.is_some() { "yes" } else { "no" }
    )
}

/// An Open-Meteo forecast answer. Times are local, without an offset.
#[derive(Deserialize)]
struct Forecast {
    utc_offset_seconds: Option<i32>,
    current: Current,
    hourly: Hourly,
    /// Read apart: a bad daily block costs only the days and the sun.
    #[serde(default)]
    daily: serde_json::Value,
}

#[derive(Deserialize)]
struct Current {
    time: String,
    weather_code: f64,
    temperature_2m: f64,
    apparent_temperature: f64,
    relative_humidity_2m: f64,
    precipitation: f64,
    wind_speed_10m: f64,
}

#[derive(Deserialize)]
struct Hourly {
    time: Vec<String>,
    precipitation_probability: Vec<Option<f64>>,
    precipitation: Vec<Option<f64>>,
}

#[derive(Deserialize)]
struct Daily {
    time: Vec<String>,
    weather_code: Vec<Option<f64>>,
    temperature_2m_max: Vec<Option<f64>>,
    temperature_2m_min: Vec<Option<f64>>,
    precipitation_probability_max: Vec<Option<f64>>,
    precipitation_sum: Vec<Option<f64>>,
}

#[derive(Deserialize)]
struct Suns {
    time: Vec<String>,
    sunrise: Vec<String>,
    sunset: Vec<String>,
}

#[derive(Deserialize)]
struct AirAnswer {
    utc_offset_seconds: Option<i32>,
    current: AirNow,
    hourly: AirHours,
}

#[derive(Deserialize)]
struct AirNow {
    time: String,
    us_aqi: f64,
    pm2_5: f64,
    pm10: f64,
    uv_index: f64,
}

#[derive(Deserialize)]
struct AirHours {
    time: Vec<String>,
    uv_index: Vec<Option<f64>>,
}

/// Checks a forecast answer read at `now`. The current conditions and the
/// next six hours must be valid or the whole answer is refused; the 12
/// hours, the three days and today's sun are each checked alone and become
/// `None` when bad.
pub fn decode(body: &[u8], now: Timestamp) -> Result<Weather, FetchError> {
    let f: Forecast = json(body)?;
    let offset = offset(f.utc_offset_seconds)?;
    let observed = instant("current.time", &f.current.time, offset)?;
    let lag = now.as_second().saturating_sub(observed.as_second());
    if !(-OBSERVED_AHEAD..=OBSERVED_BEHIND).contains(&lag) {
        return Err(bad("`current.time` is far from the time of the read"));
    }
    let today = offset.to_datetime(observed).date();
    let c = &f.current;
    let code = code("weather_code", c.weather_code)?;
    let next = hours(&f.hourly, offset, observed, 6)?;
    let daily = &f.daily;
    Ok(Weather {
        observed_at: Some(observed),
        now: Now {
            temp_c: tenth("temperature_2m", c.temperature_2m, -20.0, 60.0)?,
            feels_c: tenth("apparent_temperature", c.apparent_temperature, -20.0, 60.0)?,
            humidity: percent("relative_humidity_2m", c.relative_humidity_2m)?,
            wind_kmh: tenth("wind_speed_10m", c.wind_speed_10m, 0.0, 300.0)?,
            precip_mm: tenth("precipitation", c.precipitation, 0.0, 500.0)?,
            code,
            sky: sky(code),
        },
        rain: Rain {
            next_6h: outlook(&next),
            next,
            hourly: optional("12 hours", hours(&f.hourly, offset, observed, 12)),
        },
        days: optional("days", days(daily, today)),
        sun: optional("sun", sun(daily, today, offset)),
    })
}

/// Checks an air quality answer read at `now`, which becomes its own time.
pub fn decode_air(body: &[u8], now: Timestamp) -> Result<Air, FetchError> {
    let a: AirAnswer = json(body)?;
    let offset = offset(a.utc_offset_seconds)?;
    let observed = instant("current.time", &a.current.time, offset)?;
    let today = offset.to_datetime(observed).date();
    let mut uv_max: Option<f64> = None;
    for (t, uv) in a.hourly.time.iter().zip(&a.hourly.uv_index) {
        let Some(uv) = uv else { continue };
        if civil("hourly.time", t)?.date() == today && uv_max.is_none_or(|m| *uv > m) {
            uv_max = Some(*uv);
        }
    }
    let aqi = ranged("us_aqi", a.current.us_aqi, 0.0, 999.0)?.round_ties_even() as u16;
    Ok(Air {
        generated_at: now,
        observed_at: Some(observed),
        aqi,
        category: category(aqi),
        uv: tenth("uv_index", a.current.uv_index, 0.0, 20.0)?,
        uv_max: uv_max
            .map(|v| tenth("hourly.uv_index", v, 0.0, 20.0))
            .transpose()?,
        pm25: tenth("pm2_5", a.current.pm2_5, 0.0, 1000.0)?,
        pm10: tenth("pm10", a.current.pm10, 0.0, 1000.0)?,
    })
}

fn json<T: serde::de::DeserializeOwned>(body: &[u8]) -> Result<T, FetchError> {
    serde_json::from_slice(body).map_err(|e| {
        let kind = if e.is_data() {
            ErrorKind::Invalid
        } else {
            ErrorKind::Parse
        };
        FetchError::new(kind, format!("Open-Meteo: {e}"))
    })
}

fn bad(detail: impl Into<String>) -> FetchError {
    FetchError::new(ErrorKind::Invalid, detail)
}

/// A block the page can do without: a bad one is `None` with a log line.
fn optional<T>(name: &str, read: Result<T, FetchError>) -> Option<T> {
    read.map_err(|e| log::warn!("weather: {name} dropped: {}", e.detail()))
        .ok()
}

fn offset(seconds: Option<i32>) -> Result<Offset, FetchError> {
    Offset::from_seconds(seconds.unwrap_or(LOCAL))
        .map_err(|_| bad("`utc_offset_seconds` is not an offset"))
}

/// `2026-12-17T10:00`, a local time.
fn civil(name: &str, s: &str) -> Result<DateTime, FetchError> {
    s.parse()
        .map_err(|_| bad(format!("`{name}` is not a time")))
}

fn instant(name: &str, s: &str, offset: Offset) -> Result<Timestamp, FetchError> {
    offset
        .to_timestamp(civil(name, s)?)
        .map_err(|_| bad(format!("`{name}` is out of range")))
}

fn ranged(name: &str, v: f64, lo: f64, hi: f64) -> Result<f64, FetchError> {
    if (lo..=hi).contains(&v) {
        Ok(v)
    } else {
        Err(bad(format!("`{name}` {v} is outside {lo}..{hi}")))
    }
}

/// One decimal, as the page shows it; ties go to the even digit.
fn tenth(name: &str, v: f64, lo: f64, hi: f64) -> Result<f64, FetchError> {
    let v = ranged(name, v, lo, hi)?;
    // Through the decimal text: scaling by ten would move some ties.
    let rounded: f64 = format!("{v:.1}").parse().unwrap_or(v);
    // Never `-0.0`.
    Ok(rounded + 0.0)
}

fn percent(name: &str, v: f64) -> Result<u8, FetchError> {
    Ok(ranged(name, v, 0.0, 100.0)?.round_ties_even() as u8)
}

fn code(name: &str, v: f64) -> Result<u8, FetchError> {
    let v = ranged(name, v, 0.0, 99.0)?;
    if v.fract() == 0.0 {
        Ok(v as u8)
    } else {
        Err(bad(format!("`{name}` {v} is not a WMO code")))
    }
}

/// The value of a column at a row; `null` or a short column is an error.
fn cell(name: &str, column: &[Option<f64>], i: usize) -> Result<f64, FetchError> {
    column
        .get(i)
        .copied()
        .flatten()
        .ok_or_else(|| bad(format!("`{name}` has no value in row {i}")))
}

/// The first `len` hours from `observed` on: exactly `len`, one hour apart.
fn hours(
    h: &Hourly,
    offset: Offset,
    observed: Timestamp,
    len: usize,
) -> Result<Vec<Hour>, FetchError> {
    let mut out: Vec<Hour> = Vec::with_capacity(len);
    for (i, s) in h.time.iter().enumerate() {
        if out.len() == len {
            break;
        }
        let t = instant("hourly.time", s, offset)?;
        if t < observed {
            continue;
        }
        let before = out.last().map_or(observed, |p| p.t);
        let step = t.as_second().saturating_sub(before.as_second());
        if step > 3600 || (step != 3600 && !out.is_empty()) {
            return Err(bad("`hourly.time` is not in hourly steps"));
        }
        let pct = cell("precipitation_probability", &h.precipitation_probability, i)?;
        let mm = cell("precipitation", &h.precipitation, i)?;
        out.push(Hour {
            t,
            pct: percent("precipitation_probability", pct)?,
            mm: tenth("precipitation", mm, 0.0, 500.0)?,
        });
    }
    if out.len() == len {
        Ok(out)
    } else {
        Err(bad(format!(
            "`hourly` covers {} of the next {len} hours",
            out.len()
        )))
    }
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

fn daily<T: serde::de::DeserializeOwned>(v: &serde_json::Value) -> Result<T, FetchError> {
    T::deserialize(v).map_err(|e| bad(format!("`daily`: {e}")))
}

fn date(s: &str) -> Result<Date, FetchError> {
    s.parse().map_err(|_| bad("`daily.time` is not a date"))
}

/// Today and the next two days.
fn days(v: &serde_json::Value, today: Date) -> Result<Vec<Day>, FetchError> {
    let d: Daily = daily(v)?;
    let mut out: Vec<Day> = Vec::with_capacity(3);
    for (i, s) in d.time.iter().enumerate() {
        let day = date(s)?;
        if day < today || out.len() == 3 {
            continue;
        }
        let want = match out.last() {
            Some(prev) => prev.date.tomorrow().map_err(|_| bad("`daily` overflows"))?,
            None => today,
        };
        if day != want {
            return Err(bad("`daily` does not run from today by day"));
        }
        let temp = |name, column| -> Result<i16, FetchError> {
            Ok(ranged(name, cell(name, column, i)?, -20.0, 60.0)?.round_ties_even() as i16)
        };
        let high = temp("temperature_2m_max", &d.temperature_2m_max)?;
        let low = temp("temperature_2m_min", &d.temperature_2m_min)?;
        if low > high {
            return Err(bad("`temperature_2m_min` is above `temperature_2m_max`"));
        }
        let code = code(
            "daily.weather_code",
            cell("daily.weather_code", &d.weather_code, i)?,
        )?;
        let pct = cell(
            "precipitation_probability_max",
            &d.precipitation_probability_max,
            i,
        )?;
        out.push(Day {
            date: day,
            code,
            sky: sky(code),
            high_c: high,
            low_c: low,
            rain_pct: percent("precipitation_probability_max", pct)?,
            rain_mm: tenth(
                "precipitation_sum",
                cell("precipitation_sum", &d.precipitation_sum, i)?,
                0.0,
                500.0,
            )?,
        });
    }
    if out.len() == 3 {
        Ok(out)
    } else {
        Err(bad("`daily` does not cover today and the next two days"))
    }
}

/// Today's sunrise and sunset: both on its date, sunrise 05:00 to 07:30 and
/// sunset 17:00 to 19:00 local (else the computed times win).
fn sun(v: &serde_json::Value, today: Date, offset: Offset) -> Result<Sun, FetchError> {
    let d: Suns = daily(v)?;
    for (s, (rise, set)) in d.time.iter().zip(d.sunrise.iter().zip(&d.sunset)) {
        if date(s)? != today {
            continue;
        }
        let (r, s) = (civil("sunrise", rise)?, civil("sunset", set)?);
        let t = |h, m| Time::constant(h, m, 0, 0);
        if r.date() != today
            || s.date() != today
            || !(t(5, 0)..=t(7, 30)).contains(&r.time())
            || !(t(17, 0)..=t(19, 0)).contains(&s.time())
        {
            return Err(bad("today's sunrise or sunset is out of range"));
        }
        return Ok(Sun {
            sunrise: instant("sunrise", rise, offset)?,
            sunset: instant("sunset", set, offset)?,
        });
    }
    Err(bad("`daily` has no entry for today"))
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
