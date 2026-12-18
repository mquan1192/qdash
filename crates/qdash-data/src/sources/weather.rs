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
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use super::{NotBuilt, Setup};
use crate::hub::Limits;
use crate::source::Source;

/// The config id.
pub const ID: &str = "weather";
/// `true` once R1-05 lands the adapter.
pub const BUILT: bool = false;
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

/// The adapter for `setup` (stub until R1-05).
pub fn adapter(setup: &Setup<'_>) -> impl Source<Value = WeatherFile> + use<> {
    NotBuilt::new(ID, setup.policy.clone(), is_empty)
}

/// Weather has no list: never `empty` once held.
pub fn is_empty(_: &WeatherFile) -> bool {
    false
}
