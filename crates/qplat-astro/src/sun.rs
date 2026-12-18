//! Sunrise, solar noon and sunset for a date and place (Meeus ch. 15, solved
//! by iteration on the event time).

use crate::date::SolarDate;
use crate::meeus::{cos_d, gmst, norm180, sin_d, sun_equatorial, ut_to_tt};

/// Sun's centre 0.8333° below the horizon: refraction plus semi-diameter.
const H0: f64 = -0.8333;

/// Times of a day as seconds after local midnight (may be negative or above
/// 86 400 at extreme longitudes and offsets).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SunTimes {
    /// `None` when the sun does not rise or set that day (polar day or night).
    pub sunrise: Option<i32>,
    pub noon: i32,
    pub sunset: Option<i32>,
}

impl SunTimes {
    /// Hour and minute of a time in seconds, rounded to the nearest minute.
    #[must_use]
    pub const fn hm(seconds: i32) -> (u8, u8) {
        let minutes = (seconds + 30).div_euclid(60).rem_euclid(1440);
        ((minutes / 60) as u8, (minutes % 60) as u8)
    }
}

#[derive(Clone, Copy)]
enum Event {
    Rise,
    Noon,
    Set,
}

/// Refine the UT Julian date of `event` from the guess `jd`. `None` if the
/// sun does not reach the altitude `H0`.
fn solve(event: Event, mut jd: f64, lat: f64, lon: f64) -> Option<f64> {
    for _ in 0..10 {
        let (ra, dec) = sun_equatorial(ut_to_tt(jd));
        // Local hour angle now, and the one the event needs.
        let hour_angle = norm180(gmst(jd) + lon - ra);
        let target = match event {
            Event::Noon => 0.0,
            Event::Rise | Event::Set => {
                let cos_h = (sin_d(H0) - sin_d(lat) * sin_d(dec)) / (cos_d(lat) * cos_d(dec));
                if !(-1.0..=1.0).contains(&cos_h) {
                    return None;
                }
                let h = cos_h.acos().to_degrees();
                if matches!(event, Event::Rise) { -h } else { h }
            }
        };
        // The hour angle grows by about 360.9856° per day.
        let step = norm180(target - hour_angle) / 360.985_647;
        jd += step;
        if step.abs() < 1e-7 {
            break;
        }
    }
    Some(jd)
}

/// Sunrise, solar noon and sunset on the local `date` at latitude `lat`
/// (degrees, north positive) and longitude `lon` (degrees, east positive),
/// at `offset_min` minutes east of UTC.
#[must_use]
pub fn sun_times(date: SolarDate, lat: f64, lon: f64, offset_min: i32) -> SunTimes {
    // Julian date (UT) of local midnight; the guesses start from local noon
    // shifted by the longitude.
    let midnight = f64::from(date.jdn()) - 0.5 - f64::from(offset_min) / 1440.0;
    let noon_guess = f64::from(date.jdn()) - lon / 360.0;
    let to_local = |jd: f64| ((jd - midnight) * 86_400.0).round() as i32;
    let noon = solve(Event::Noon, noon_guess, lat, lon).unwrap_or(noon_guess);
    SunTimes {
        sunrise: solve(Event::Rise, noon - 0.25, lat, lon).map(to_local),
        noon: to_local(noon),
        sunset: solve(Event::Set, noon + 0.25, lat, lon).map(to_local),
    }
}
