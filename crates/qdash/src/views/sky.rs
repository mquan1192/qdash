//! The sky of the hero (RQ-04): the time slot that tints the day scene, the
//! theme colours for `<meta name="theme-color">`, and the moon of the night
//! scene drawn from the real phase as SVG path data, and the places of the
//! day scene's landmarks (per-request geometry goes into attributes, never
//! into inline style).

use qdash_config::model::{Landmark, Scene as SceneConfig};
use qplat_astro::moon::PhaseName;

/// `<meta name="theme-color">` of the light theme (the mint canvas).
pub const THEME_COLOR_LIGHT: &str = "#eef6f2";
/// `<meta name="theme-color">` of the dark theme (near-black, never #000).
pub const THEME_COLOR_DARK: &str = "#070a09";

/// Time slot of the sky (`data-sky`), from sunrise and sunset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Dawn,
    Day,
    Golden,
    Dusk,
    Night,
}

impl Slot {
    /// Dawn from 30 min before to 45 min after sunrise; golden hour the
    /// 75 min before sunset; dusk the 40 min after it.
    pub fn at(now: i64, sunrise: i64, sunset: i64) -> Self {
        const MIN: i64 = 60;
        // Compare times of day, so a page rendered on another day still works.
        let day = 86_400;
        let since_rise = (now - sunrise).rem_euclid(day);
        let since_set = (now - sunset).rem_euclid(day);
        let until_rise = (sunrise - now).rem_euclid(day);
        let until_set = (sunset - now).rem_euclid(day);
        let daylight = (sunset - sunrise).rem_euclid(day);
        if until_rise <= 30 * MIN || since_rise < 45 * MIN {
            Slot::Dawn
        } else if since_set < 40 * MIN {
            Slot::Dusk
        } else if until_set <= 75 * MIN && since_rise < daylight {
            Slot::Golden
        } else if since_rise < daylight {
            Slot::Day
        } else {
            Slot::Night
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Slot::Dawn => "dawn",
            Slot::Day => "day",
            Slot::Golden => "golden",
            Slot::Dusk => "dusk",
            Slot::Night => "night",
        }
    }
}

/// The night scene's moon (tools/art/night.py `MX`, `MY`, `MR`): centre and
/// radius in art units of its sky layer.
pub const MOON: (f64, f64, f64) = (860.0, 82.0, 25.0);

/// What the scene partials print.
pub struct Scene {
    /// Lit part of the moon disc at [`MOON`] in the night scene.
    pub moon_path: String,
    /// Opacity of the moon's glow, its dark disc and its light on the water:
    /// 0 at new moon, up to 1 at full moon.
    pub moon_glow: String,
    /// The day scene's landmarks, left to right (`[scene] landmarks`).
    pub landmarks: Vec<PlacedLandmark>,
}

impl Scene {
    /// `config` is `[scene]`: the day scene's landmarks come from it.
    pub fn new(now: i64, moment: &super::Moment, config: &SceneConfig) -> Self {
        let landmarks: Vec<Landmark> = config.landmarks.iter().map(|l| *l.get_ref()).collect();
        Self {
            landmarks: place(&landmarks),
            ..Self::at(now, moment.offset_s / 60)
        }
    }

    /// The night sky at `now` for a place `offset_min` minutes from UTC
    /// (no landmarks).
    pub fn at(now: i64, offset_min: i32) -> Self {
        let phase = qplat_astro::moon_phase(now, offset_min);
        let waxing = matches!(
            phase.name,
            PhaseName::NewMoon
                | PhaseName::WaxingCrescent
                | PhaseName::FirstQuarter
                | PhaseName::WaxingGibbous
        ) && phase.age_days < 14.77;
        let (cx, cy, r) = MOON;
        let path = moon_path(cx, cy, r, phase.illumination, waxing);
        Self {
            moon_glow: moon_glow(phase.illumination, path.is_empty()),
            moon_path: path,
            landmarks: Vec::new(),
        }
    }
}

/// The glow follows the lit fraction; none when nothing is lit.
fn moon_glow(illumination: f64, dark: bool) -> String {
    if dark {
        return "0".to_owned();
    }
    format!("{:.2}", 0.3 + 0.7 * illumination.clamp(0.0, 1.0))
}

/// A landmark of the day scene where the page draws it: `id` picks the
/// drawing in `components/scene-day.html`, `x` is the centre of its base in
/// art units (the bank is y 330).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacedLandmark {
    pub id: &'static str,
    pub x: i32,
}

/// Width of a landmark's drawing in art units; the `lm:` comments of
/// `components/scene-day.html` (tools/art/day.py) say the same.
pub fn width(landmark: Landmark) -> i32 {
    match landmark {
        Landmark::GoldenGate => 232,
        Landmark::BigBen => 32,
        Landmark::Eiffel => 96,
        Landmark::Landmark81 => 60,
        Landmark::CauRong => 208,
        Landmark::TokyoTower => 64,
        Landmark::SydneyOpera => 152,
    }
}

/// Places the landmarks left to right in the order given: the row is
/// centred on x 720 (the middle of the drawing, which a phone keeps), the
/// gaps share the room left in 1300 units (x 70 to 1370), at most 150 each.
/// The same rule as `place` in tools/art/day.py.
pub fn place(landmarks: &[Landmark]) -> Vec<PlacedLandmark> {
    const CENTRE: i32 = 720;
    const SPAN: i32 = 1300;
    const GAP_MAX: i32 = 150;
    let n = landmarks.len() as i32;
    let total: i32 = landmarks.iter().map(|l| width(*l)).sum();
    let gap = if n > 1 {
        ((SPAN - total) / (n - 1)).min(GAP_MAX)
    } else {
        0
    };
    let mut x = CENTRE - (total + gap * (n - 1).max(0)) / 2;
    landmarks
        .iter()
        .map(|l| {
            let w = width(*l);
            let placed = PlacedLandmark {
                id: l.id(),
                x: x + w / 2,
            };
            x += w + gap;
            placed
        })
        .collect()
}

/// SVG path of the lit part of a moon disc centred at (`cx`, `cy`) with
/// radius `r`: the bright limb (a half circle) and the terminator (a half
/// ellipse of width `r·|1 − 2k|`). Waxing lights the right side, as seen
/// from Vietnam's latitude.
pub fn moon_path(cx: f64, cy: f64, r: f64, illumination: f64, waxing: bool) -> String {
    let k = illumination.clamp(0.0, 1.0);
    if k < 0.02 {
        return String::new();
    }
    let (top, bottom) = (cy - r, cy + r);
    if k > 0.98 {
        return format!(
            "M{cx} {top}a{r} {r} 0 1 1 0 {d}a{r} {r} 0 1 1 0 -{d}z",
            d = 2.0 * r
        );
    }
    let rx = (r * (1.0 - 2.0 * k).abs() * 10.0).round() / 10.0;
    // Limb from the top round the lit side to the bottom; terminator back.
    let (limb, term) = match (waxing, k < 0.5) {
        (true, true) => (1, 0),
        (true, false) => (1, 1),
        (false, true) => (0, 1),
        (false, false) => (0, 0),
    };
    format!("M{cx} {top}A{r} {r} 0 0 {limb} {cx} {bottom}A{rx} {r} 0 0 {term} {cx} {top}z")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(h: i64, m: i64) -> i64 {
        // 2026-12-17 00:00 +07:00 = 2026-12-16T17:00:00Z.
        1_797_440_400 + h * 3600 + m * 60
    }

    #[test]
    fn slots_follow_the_sun() {
        let (rise, set) = (at(6, 3), at(17, 34));
        assert_eq!(Slot::at(at(5, 40), rise, set), Slot::Dawn);
        assert_eq!(Slot::at(at(6, 40), rise, set), Slot::Dawn);
        assert_eq!(Slot::at(at(11, 40), rise, set), Slot::Day);
        assert_eq!(Slot::at(at(17, 0), rise, set), Slot::Golden);
        assert_eq!(Slot::at(at(17, 50), rise, set), Slot::Dusk);
        assert_eq!(Slot::at(at(21, 30), rise, set), Slot::Night);
        assert_eq!(Slot::at(at(2, 0), rise, set), Slot::Night);
        // A day later, with yesterday's times: still right by time of day.
        assert_eq!(Slot::at(at(24 + 11, 40), rise, set), Slot::Day);
    }

    /// The four principal phases of December 2026 to January 2027, at the
    /// instants qplat-astro computes, drawn on the scene's moon.
    #[test]
    fn the_moon_is_drawn_at_its_real_phase() {
        use qplat_astro::moon::Principal;
        let (cx, cy, r) = MOON;
        let top = format!("M{cx} {}", cy - r);
        let bottom = cy + r;
        // rx of the terminator: the second arc's first number
        let terminator_rx = |p: &str| -> f64 {
            let arc = p.split('A').nth(2).expect("two arcs");
            arc.split(' ').next().unwrap().parse().unwrap()
        };
        let mut seen = Vec::new();
        let mut t = at(0, 0) - 14 * 86_400;
        while seen.len() < 4 {
            let event = qplat_astro::next_principal_phase(t);
            t = event.unix;
            if seen.iter().any(|(k, _)| *k == event.kind) {
                continue;
            }
            let scene = Scene::at(event.unix, 7 * 60);
            let (p, glow) = (scene.moon_path.as_str(), scene.moon_glow.as_str());
            match event.kind {
                // nothing lit, no glow, no light on the water
                Principal::NewMoon => {
                    assert_eq!(p, "", "new moon");
                    assert_eq!(glow, "0");
                }
                // the right half: limb round the right side, a straight
                // terminator (rx about 0) back up
                Principal::FirstQuarter => {
                    assert!(
                        p.starts_with(&format!("{top}A{r} {r} 0 0 1 {cx} {bottom}A")),
                        "{p}"
                    );
                    let rx = terminator_rx(p);
                    assert!(rx <= 1.0, "first quarter terminator rx {rx}");
                }
                // the whole disc, full glow
                Principal::FullMoon => {
                    assert!(p.starts_with(&format!("{top}a{r} {r} 0 1 1 0 50")), "{p}");
                    assert!(glow.parse::<f64>().unwrap() > 0.98, "{glow}");
                }
                // the left half
                Principal::LastQuarter => {
                    assert!(
                        p.starts_with(&format!("{top}A{r} {r} 0 0 0 {cx} {bottom}A")),
                        "{p}"
                    );
                    let rx = terminator_rx(p);
                    assert!(rx <= 1.0, "last quarter terminator rx {rx}");
                }
            }
            if event.kind != Principal::NewMoon {
                assert!(
                    glow.parse::<f64>().unwrap() >= 0.3,
                    "{:?} {glow}",
                    event.kind
                );
            }
            seen.push((event.kind, event.unix));
        }
        // a waxing crescent three days after new moon: a thin right sliver
        let new = seen
            .iter()
            .find(|(k, _)| *k == Principal::NewMoon)
            .unwrap()
            .1;
        let crescent = Scene::at(new + 3 * 86_400, 7 * 60).moon_path;
        assert!(crescent.contains(" 0 0 1 "), "{crescent}");
    }

    #[test]
    fn moon_paths() {
        assert_eq!(moon_path(0.0, 0.0, 10.0, 0.0, true), "");
        assert!(moon_path(0.0, 0.0, 10.0, 1.0, true).starts_with("M0 -10a10 10"));
        assert_eq!(
            moon_path(0.0, 0.0, 10.0, 0.5, true),
            "M0 -10A10 10 0 0 1 0 10A0 10 0 0 1 0 -10z"
        );
        assert_eq!(
            moon_path(0.0, 0.0, 10.0, 0.25, false),
            "M0 -10A10 10 0 0 0 0 10A5 10 0 0 1 0 -10z"
        );
    }

    #[test]
    fn default_landmarks_are_spread_and_far_apart() {
        let placed = place(&Landmark::ALL);
        let xs: Vec<i32> = placed.iter().map(|p| p.x).collect();
        assert_eq!(xs, [186, 394, 534, 688, 898, 1110, 1294]);
        assert_eq!(placed[3].id, "landmark-81");
        // R2-PLAN § 2.1: at least 90 art units apart; the 390 crop
        // (x 350 to 1090 at the phone's art height) holds the Vietnamese two.
        assert!(xs.windows(2).all(|w| w[1] - w[0] >= 90), "{xs:?}");
        assert!((350..1090).contains(&placed[3].x) && (350..1090).contains(&placed[4].x));
    }

    #[test]
    fn any_choice_of_landmarks_stays_in_the_drawing_without_overlap() {
        // Every subset of the seven in the default order, and the reversed order.
        for mask in 1u32..(1 << 7) {
            let mut pick: Vec<Landmark> = Landmark::ALL
                .iter()
                .enumerate()
                .filter(|(i, _)| mask & (1 << i) != 0)
                .map(|(_, l)| *l)
                .collect();
            for _ in 0..2 {
                let placed = place(&pick);
                assert_eq!(placed.len(), pick.len());
                for (i, (p, l)) in placed.iter().zip(&pick).enumerate() {
                    let half = width(*l) / 2;
                    assert!(p.x - half >= 70 && p.x + half <= 1370, "{pick:?}");
                    if i > 0 {
                        let prev = &placed[i - 1];
                        let prev_half = width(pick[i - 1]) / 2;
                        assert!(prev.x + prev_half < p.x - half, "{pick:?} overlap");
                        assert!(p.x - prev.x >= 90, "{pick:?} too close");
                    }
                }
                pick.reverse();
            }
        }
        assert!(place(&[]).is_empty());
        assert_eq!(place(&[Landmark::CauRong])[0].x, 720);
    }

    #[test]
    fn widths_agree_with_the_drawings() {
        let partial = include_str!("../../../../web/templates/components/scene-day.html");
        for l in Landmark::ALL {
            let mark = format!("lm:{} w={} ", l.id(), width(l));
            assert_eq!(
                partial.matches(&mark).count(),
                1,
                "{mark:?} in scene-day.html"
            );
        }
    }
}
