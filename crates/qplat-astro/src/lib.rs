//! Pure calendar and sun arithmetic (ARCHITECTURE-D0 § 4.5): Vietnamese lunar
//! dates, can chi, the 24 solar terms, sunrise and sunset, moon phase. No I/O,
//! no dependencies, table-tested for Gregorian years 1900 to 2100.
//!
//! Clean room: written from published method descriptions and standard
//! astronomical series (Meeus, *Astronomical Algorithms*; Espenak and Meeus
//! for ΔT). The sources are listed in the crate README.

#![forbid(unsafe_code)]

pub mod canchi;
pub mod date;
pub mod lunar;
mod meeus;
pub mod moon;
pub mod sun;
pub mod terms;

pub use canchi::{
    Branch, StemBranch, auspicious_hours, day_stem_branch, month_stem_branch, year_stem_branch,
};
pub use date::{LocalTime, SolarDate, Weekday};
pub use lunar::{LunarDate, lunar_from_solar, month_grid, solar_from_lunar, tet};
pub use moon::{MoonPhase, moon_phase, next_principal_phase};
pub use sun::{SunTimes, sun_times};
pub use terms::SolarTerm;

/// Vietnam's offset from UTC in minutes (UTC+7).
pub const VN_OFFSET_MIN: i32 = 420;

/// Ho Chi Minh City (latitude north, longitude east, degrees).
pub const HCMC: (f64, f64) = (10.7769, 106.7009);
