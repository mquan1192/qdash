//! Moon phase at an instant, and the instants of the principal phases
//! (Meeus ch. 48 and 49).

use crate::date::{jd_to_unix, local_day, unix_to_jd};
use crate::meeus::{Quarter, lunation_near, moon_illuminated_fraction, moon_phase_ut, ut_to_tt};

/// The four principal phases.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Principal {
    NewMoon,
    FirstQuarter,
    FullMoon,
    LastQuarter,
}

/// Eight phase names: a principal name on the local day of that phase,
/// otherwise the crescent or gibbous name between two principal phases.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PhaseName {
    NewMoon,
    WaxingCrescent,
    FirstQuarter,
    WaxingGibbous,
    FullMoon,
    WaningGibbous,
    LastQuarter,
    WaningCrescent,
}

impl PhaseName {
    /// Stable ASCII key, for message catalogues.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::NewMoon => "new-moon",
            Self::WaxingCrescent => "waxing-crescent",
            Self::FirstQuarter => "first-quarter",
            Self::WaxingGibbous => "waxing-gibbous",
            Self::FullMoon => "full-moon",
            Self::WaningGibbous => "waning-gibbous",
            Self::LastQuarter => "last-quarter",
            Self::WaningCrescent => "waning-crescent",
        }
    }
}

/// A principal phase and its instant, Unix seconds (UTC).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhaseEvent {
    pub kind: Principal,
    pub unix: i64,
}

/// State of the Moon at an instant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoonPhase {
    /// Days since the last new moon.
    pub age_days: f64,
    /// Illuminated fraction of the disk, 0 to 1.
    pub illumination: f64,
    pub name: PhaseName,
}

const QUARTERS: [(Quarter, Principal); 4] = [
    (Quarter::New, Principal::NewMoon),
    (Quarter::First, Principal::FirstQuarter),
    (Quarter::Full, Principal::FullMoon),
    (Quarter::Last, Principal::LastQuarter),
];

/// Principal phases of lunations `k - 1` to `k + 1`, in time order, as UT
/// Julian dates.
fn events_around(jd: f64) -> Vec<(f64, Principal)> {
    let k = lunation_near(jd);
    let mut out = Vec::with_capacity(12);
    for n in k - 1..=k + 1 {
        for (q, p) in QUARTERS {
            out.push((moon_phase_ut(n, q), p));
        }
    }
    out
}

/// Phase of the Moon at `unix` seconds; the principal names are used for the
/// whole local day (at `offset_min` minutes east of UTC) on which they occur.
#[must_use]
pub fn moon_phase(unix: i64, offset_min: i32) -> MoonPhase {
    let jd = unix_to_jd(unix);
    let events = events_around(jd);
    let today = local_day(jd, offset_min);
    let same_day = events
        .iter()
        .find(|(t, _)| local_day(*t, offset_min) == today)
        .map(|&(_, p)| p);
    let prev = events
        .iter()
        .rev()
        .find(|(t, _)| *t <= jd)
        .map_or(Principal::LastQuarter, |&(_, p)| p);
    let name = match (same_day, prev) {
        (Some(Principal::NewMoon), _) => PhaseName::NewMoon,
        (Some(Principal::FirstQuarter), _) => PhaseName::FirstQuarter,
        (Some(Principal::FullMoon), _) => PhaseName::FullMoon,
        (Some(Principal::LastQuarter), _) => PhaseName::LastQuarter,
        (None, Principal::NewMoon) => PhaseName::WaxingCrescent,
        (None, Principal::FirstQuarter) => PhaseName::WaxingGibbous,
        (None, Principal::FullMoon) => PhaseName::WaningGibbous,
        (None, Principal::LastQuarter) => PhaseName::WaningCrescent,
    };
    let last_new = events
        .iter()
        .rev()
        .find(|(t, p)| *t <= jd && *p == Principal::NewMoon)
        .map_or(jd, |&(t, _)| t);
    MoonPhase {
        age_days: jd - last_new,
        illumination: moon_illuminated_fraction(ut_to_tt(jd)),
        name,
    }
}

/// Principal phases with `from <= unix < to` (Unix seconds), in time order.
#[must_use]
pub fn principal_phases_between(from: i64, to: i64) -> Vec<PhaseEvent> {
    let (a, b) = (unix_to_jd(from), unix_to_jd(to));
    let mut out = Vec::new();
    for k in lunation_near(a) - 1..=lunation_near(b) + 1 {
        for (q, kind) in QUARTERS {
            let t = moon_phase_ut(k, q);
            if t >= a && t < b {
                out.push(PhaseEvent {
                    kind,
                    unix: jd_to_unix(t),
                });
            }
        }
    }
    out
}

/// The first principal phase strictly after `unix`.
#[must_use]
pub fn next_principal_phase(unix: i64) -> PhaseEvent {
    // A principal phase occurs at least every 8 days.
    principal_phases_between(unix + 1, unix + 9 * 86_400)
        .into_iter()
        .next()
        .unwrap_or(PhaseEvent {
            kind: Principal::NewMoon,
            unix,
        })
}
