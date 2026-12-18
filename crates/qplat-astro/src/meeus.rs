//! Astronomical series from Meeus, *Astronomical Algorithms* (2nd ed.), and
//! ΔT from Espenak and Meeus. Julian dates are `f64`; `_tt` marks dynamical
//! time, `_ut` universal time. Angles are degrees unless the name says rad.

use core::f64::consts::PI;

/// J2000.0 as a Julian date.
pub(crate) const J2000: f64 = 2_451_545.0;

pub(crate) fn sin_d(deg: f64) -> f64 {
    (deg * PI / 180.0).sin()
}

pub(crate) fn cos_d(deg: f64) -> f64 {
    (deg * PI / 180.0).cos()
}

/// Angle reduced to `[0, 360)`.
pub(crate) fn norm360(deg: f64) -> f64 {
    deg.rem_euclid(360.0)
}

/// Angle reduced to `[-180, 180)`.
pub(crate) fn norm180(deg: f64) -> f64 {
    (deg + 180.0).rem_euclid(360.0) - 180.0
}

/// ΔT = TT − UT in seconds, for a decimal year (Espenak and Meeus
/// polynomials; the 2005–2050 branch is an extrapolation that is a few
/// seconds high after 2015, well under the minute this crate resolves).
pub(crate) fn delta_t_seconds(year: f64) -> f64 {
    let y = year;
    if y < 1900.0 {
        let t = y - 1860.0;
        7.62 + 0.5737 * t - 0.251_754 * t.powi(2) + 0.016_806_68 * t.powi(3)
            - 0.000_447_362_4 * t.powi(4)
            + t.powi(5) / 233_174.0
    } else if y < 1920.0 {
        let t = y - 1900.0;
        -2.79 + 1.494_119 * t - 0.059_893_9 * t.powi(2) + 0.006_196_6 * t.powi(3)
            - 0.000_197 * t.powi(4)
    } else if y < 1941.0 {
        let t = y - 1920.0;
        21.20 + 0.844_93 * t - 0.076_100 * t.powi(2) + 0.002_093_6 * t.powi(3)
    } else if y < 1961.0 {
        let t = y - 1950.0;
        29.07 + 0.407 * t - t.powi(2) / 233.0 + t.powi(3) / 2547.0
    } else if y < 1986.0 {
        let t = y - 1975.0;
        45.45 + 1.067 * t - t.powi(2) / 260.0 - t.powi(3) / 718.0
    } else if y < 2005.0 {
        let t = y - 2000.0;
        63.86 + 0.3345 * t - 0.060_374 * t.powi(2)
            + 0.001_727_5 * t.powi(3)
            + 0.000_651_814 * t.powi(4)
            + 0.000_023_735_99 * t.powi(5)
    } else if y < 2050.0 {
        let t = y - 2000.0;
        62.92 + 0.322_17 * t + 0.005_589 * t.powi(2)
    } else {
        let u = (y - 1820.0) / 100.0;
        -20.0 + 32.0 * u * u - 0.5628 * (2150.0 - y)
    }
}

fn decimal_year(jd: f64) -> f64 {
    2000.0 + (jd - J2000) / 365.25
}

pub(crate) fn tt_to_ut(jd_tt: f64) -> f64 {
    jd_tt - delta_t_seconds(decimal_year(jd_tt)) / 86_400.0
}

pub(crate) fn ut_to_tt(jd_ut: f64) -> f64 {
    jd_ut + delta_t_seconds(decimal_year(jd_ut)) / 86_400.0
}

/// Julian centuries of dynamical time since J2000.0.
fn centuries(jd_tt: f64) -> f64 {
    (jd_tt - J2000) / 36_525.0
}

/// Sun's apparent geometric longitude and the longitude of the Moon's
/// ascending node, both in degrees (Meeus ch. 25, lower accuracy).
fn sun_apparent_longitude_and_node(jd_tt: f64) -> (f64, f64) {
    let t = centuries(jd_tt);
    let l0 = 280.466_46 + 36_000.769_83 * t + 0.000_303_2 * t * t;
    let m = 357.529_11 + 35_999.050_29 * t - 0.000_153_7 * t * t;
    let c = (1.914_602 - 0.004_817 * t - 0.000_014 * t * t) * sin_d(m)
        + (0.019_993 - 0.000_101 * t) * sin_d(2.0 * m)
        + 0.000_289 * sin_d(3.0 * m);
    let omega = 125.04 - 1934.136 * t;
    let lambda = l0 + c - 0.005_69 - 0.004_78 * sin_d(omega);
    (norm360(lambda), omega)
}

/// Sun's apparent longitude in degrees, `[0, 360)`.
pub(crate) fn sun_longitude(jd_tt: f64) -> f64 {
    sun_apparent_longitude_and_node(jd_tt).0
}

/// Sun's apparent right ascension and declination, degrees.
pub(crate) fn sun_equatorial(jd_tt: f64) -> (f64, f64) {
    let t = centuries(jd_tt);
    let (lambda, omega) = sun_apparent_longitude_and_node(jd_tt);
    // Mean obliquity (Meeus 22.2), corrected for the apparent position.
    let eps0 = 23.0 + 26.0 / 60.0 + 21.448 / 3600.0
        - (46.815 * t + 0.000_59 * t * t - 0.001_813 * t * t * t) / 3600.0;
    let eps = eps0 + 0.002_56 * cos_d(omega);
    let ra = (cos_d(eps) * sin_d(lambda)).atan2(cos_d(lambda)) * 180.0 / PI;
    let dec = (sin_d(eps) * sin_d(lambda)).asin() * 180.0 / PI;
    (norm360(ra), dec)
}

/// Greenwich mean sidereal time in degrees for a UT Julian date (Meeus 12.4).
pub(crate) fn gmst(jd_ut: f64) -> f64 {
    let t = (jd_ut - J2000) / 36_525.0;
    norm360(
        280.460_618_37 + 360.985_647_366_29 * (jd_ut - J2000) + 0.000_387_933 * t * t
            - t * t * t / 38_710_000.0,
    )
}

/// First instant after `jd_tt` (within about 400 days) at which the sun's
/// apparent longitude equals `target` degrees. Returns dynamical time.
pub(crate) fn sun_longitude_crossing(target: f64, jd_tt: f64) -> f64 {
    // The sun moves about 360 / 365.2422 degrees a day.
    const RATE: f64 = 360.0 / 365.242_2;
    let ahead = norm360(target - sun_longitude(jd_tt));
    let mut jd = jd_tt + ahead / RATE;
    for _ in 0..20 {
        let step = norm180(target - sun_longitude(jd)) / RATE;
        jd += step;
        if step.abs() < 1e-7 {
            break;
        }
    }
    jd
}

/// The four principal phases, as a quarter offset of the lunation number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Quarter {
    New,
    First,
    Full,
    Last,
}

impl Quarter {
    fn offset(self) -> f64 {
        match self {
            Self::New => 0.0,
            Self::First => 0.25,
            Self::Full => 0.5,
            Self::Last => 0.75,
        }
    }
}

/// Instant (dynamical time) of the principal phase `q` of lunation `k`, where
/// lunation 0 is the new moon of 6 January 2000 (Meeus ch. 49).
pub(crate) fn moon_phase_tt(k: i32, q: Quarter) -> f64 {
    let k = f64::from(k) + q.offset();
    let t = k / 1236.85;
    let (t2, t3, t4) = (t * t, t * t * t, t * t * t * t);
    let mut jde = 2_451_550.097_66 + 29.530_588_861 * k + 0.000_154_37 * t2 - 0.000_000_150 * t3
        + 0.000_000_000_73 * t4;
    let e = 1.0 - 0.002_516 * t - 0.000_007_4 * t2;
    let m = 2.5534 + 29.105_356_70 * k - 0.000_001_4 * t2 - 0.000_000_11 * t3;
    let mp =
        201.5643 + 385.816_935_28 * k + 0.010_758_2 * t2 + 0.000_012_38 * t3 - 0.000_000_058 * t4;
    let f =
        160.7108 + 390.670_502_84 * k - 0.001_611_8 * t2 - 0.000_002_27 * t3 + 0.000_000_011 * t4;
    let om = 124.7746 - 1.563_755_88 * k + 0.002_067_2 * t2 + 0.000_002_15 * t3;
    let s = |x: f64| sin_d(x);

    // Terms shared by every phase, after the leading group.
    let small = -0.000_17 * s(om) - 0.000_07 * s(mp + 2.0 * m)
        + 0.000_04 * s(2.0 * mp - 2.0 * f)
        + 0.000_04 * s(3.0 * m)
        + 0.000_03 * s(mp + m - 2.0 * f)
        + 0.000_03 * s(2.0 * mp + 2.0 * f)
        - 0.000_03 * s(mp + m + 2.0 * f)
        + 0.000_03 * s(mp - m + 2.0 * f)
        - 0.000_02 * s(mp - m - 2.0 * f)
        - 0.000_02 * s(3.0 * mp + m)
        + 0.000_02 * s(4.0 * mp);

    jde += match q {
        Quarter::New => {
            -0.407_20 * s(mp)
                + 0.172_41 * e * s(m)
                + 0.016_08 * s(2.0 * mp)
                + 0.010_39 * s(2.0 * f)
                + 0.007_39 * e * s(mp - m)
                - 0.005_14 * e * s(mp + m)
                + 0.002_08 * e * e * s(2.0 * m)
                - 0.001_11 * s(mp - 2.0 * f)
                - 0.000_57 * s(mp + 2.0 * f)
                + 0.000_56 * e * s(2.0 * mp + m)
                - 0.000_42 * s(3.0 * mp)
                + 0.000_42 * e * s(m + 2.0 * f)
                + 0.000_38 * e * s(m - 2.0 * f)
                - 0.000_24 * e * s(2.0 * mp - m)
                + small
        }
        Quarter::Full => {
            -0.406_14 * s(mp)
                + 0.173_02 * e * s(m)
                + 0.016_14 * s(2.0 * mp)
                + 0.010_43 * s(2.0 * f)
                + 0.007_34 * e * s(mp - m)
                - 0.005_15 * e * s(mp + m)
                + 0.002_09 * e * e * s(2.0 * m)
                - 0.001_11 * s(mp - 2.0 * f)
                - 0.000_57 * s(mp + 2.0 * f)
                + 0.000_56 * e * s(2.0 * mp + m)
                - 0.000_42 * s(3.0 * mp)
                + 0.000_42 * e * s(m + 2.0 * f)
                + 0.000_38 * e * s(m - 2.0 * f)
                - 0.000_24 * e * s(2.0 * mp - m)
                + small
        }
        Quarter::First | Quarter::Last => {
            let c = |x: f64| cos_d(x);
            let quarter = -0.628_01 * s(mp) + 0.171_72 * e * s(m) - 0.011_83 * e * s(mp + m)
                + 0.008_62 * s(2.0 * mp)
                + 0.008_04 * s(2.0 * f)
                + 0.004_54 * e * s(mp - m)
                + 0.002_04 * e * e * s(2.0 * m)
                - 0.001_80 * s(mp - 2.0 * f)
                - 0.000_70 * s(mp + 2.0 * f)
                - 0.000_40 * s(3.0 * mp)
                - 0.000_34 * e * s(2.0 * mp - m)
                + 0.000_32 * e * s(m + 2.0 * f)
                + 0.000_32 * e * s(m - 2.0 * f)
                - 0.000_28 * e * e * s(mp + 2.0 * m)
                + 0.000_27 * e * s(2.0 * mp + m)
                - 0.000_17 * s(om)
                - 0.000_05 * s(mp - m - 2.0 * f)
                + 0.000_04 * s(2.0 * mp + 2.0 * f)
                - 0.000_04 * s(mp + m + 2.0 * f)
                + 0.000_04 * s(mp - 2.0 * m)
                + 0.000_03 * s(mp + m - 2.0 * f)
                + 0.000_03 * s(3.0 * m)
                + 0.000_02 * s(2.0 * mp - 2.0 * f)
                + 0.000_02 * s(mp - m + 2.0 * f)
                - 0.000_02 * s(3.0 * mp + m);
            let w = 0.003_06 - 0.000_38 * e * c(m) + 0.000_26 * c(mp) - 0.000_02 * c(mp - m)
                + 0.000_02 * c(mp + m)
                + 0.000_02 * c(2.0 * f);
            quarter + if q == Quarter::First { w } else { -w }
        }
    };

    // Planetary arguments, the same for every phase.
    const PLANETARY: [(f64, f64, f64); 13] = [
        (251.88, 0.016_321, 0.000_165),
        (251.83, 26.651_886, 0.000_164),
        (349.42, 36.412_478, 0.000_126),
        (84.66, 18.206_239, 0.000_110),
        (141.74, 53.303_771, 0.000_062),
        (207.14, 2.453_732, 0.000_060),
        (154.84, 7.306_860, 0.000_056),
        (34.52, 27.261_239, 0.000_047),
        (207.19, 0.121_824, 0.000_042),
        (291.34, 1.844_379, 0.000_040),
        (161.72, 24.198_154, 0.000_037),
        (239.56, 25.513_099, 0.000_035),
        (331.55, 3.592_518, 0.000_023),
    ];
    let a1 = 299.77 + 0.107_408 * k - 0.009_173 * t2;
    jde += 0.000_325 * s(a1);
    for (base, rate, coeff) in PLANETARY {
        jde += coeff * s(base + rate * k);
    }
    jde
}

/// Instant (UT) of the principal phase `q` of lunation `k`.
pub(crate) fn moon_phase_ut(k: i32, q: Quarter) -> f64 {
    tt_to_ut(moon_phase_tt(k, q))
}

/// Lunation number whose new moon is nearest to `jd`.
pub(crate) fn lunation_near(jd: f64) -> i32 {
    ((jd - 2_451_550.097_66) / 29.530_588_861).round() as i32
}

/// Illuminated fraction of the Moon's disk at a dynamical-time instant
/// (Meeus 48.4 phase angle, 48.1 fraction).
pub(crate) fn moon_illuminated_fraction(jd_tt: f64) -> f64 {
    let t = centuries(jd_tt);
    let d = 297.850_192_1 + 445_267.111_403_4 * t - 0.001_881_9 * t * t + t * t * t / 545_868.0
        - t * t * t * t / 113_065_000.0;
    let m = 357.529_109_2 + 35_999.050_290_9 * t - 0.000_153_6 * t * t + t * t * t / 24_490_000.0;
    let mp = 134.963_396_4 + 477_198.867_505_5 * t + 0.008_741_4 * t * t + t * t * t / 69_699.0
        - t * t * t * t / 14_712_000.0;
    let i = 180.0 - norm360(d) - 6.289 * sin_d(mp) + 2.100 * sin_d(m)
        - 1.274 * sin_d(2.0 * d - mp)
        - 0.658 * sin_d(2.0 * d)
        - 0.214 * sin_d(2.0 * mp)
        - 0.110 * sin_d(d);
    (1.0 + cos_d(i)) / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meeus_example_49a_new_moon() {
        // Meeus example 49.a: new moon of February 1977, k = -283,
        // JDE 2443192.65118.
        let jde = moon_phase_tt(-283, Quarter::New);
        assert!((jde - 2_443_192.651_18).abs() < 0.000_01, "{jde}");
    }

    #[test]
    fn meeus_example_25a_sun() {
        // Meeus example 25.a: 1992 October 13.0 TD, apparent longitude
        // 199.90895 degrees (lower-accuracy method), declination -7.78507.
        let jde = 2_448_908.5;
        assert!((sun_longitude(jde) - 199.908_95).abs() < 0.0005);
        let (ra, dec) = sun_equatorial(jde);
        assert!((ra - 198.380_83).abs() < 0.001, "{ra}");
        assert!((dec - -7.785_07).abs() < 0.001, "{dec}");
    }

    #[test]
    fn meeus_example_12a_sidereal_time() {
        // Meeus example 12.a: 1987 April 10, 0h UT, 197.693195 degrees.
        assert!((gmst(2_446_895.5) - 197.693_195).abs() < 0.000_01);
    }

    #[test]
    fn delta_t_is_continuous_enough() {
        for y in 1899..2101 {
            let a = delta_t_seconds(f64::from(y) - 0.000_1);
            let b = delta_t_seconds(f64::from(y) + 0.000_1);
            assert!((a - b).abs() < 3.0, "{y}: {a} {b}");
        }
    }
}
