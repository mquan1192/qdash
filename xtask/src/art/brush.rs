//! What both scenes are drawn with: shapes, hills, plants, boats, water and
//! light. A drawing is text; `$name` in it is a colour, which the scene fills
//! in at the end (`day.rs`, `night.rs`). Units: the drawing is 2160 wide
//! (x from -360 to 1800) and 420 high, y goes down.

use std::f64::consts::PI;

/// The waterline of the day scene.
pub const W: f64 = 372.0;
/// The left and right edge of a scene, and its foot.
pub const X0: f64 = -360.0;
pub const X1: f64 = 1800.0;
pub const FOOT: f64 = 420.0;

/// A number of a path: one decimal at most.
pub fn n(v: f64) -> String {
    num((v * 10.0 + 0.5).floor() / 10.0)
}

/// A number of an attribute, as short as it goes: ".95", "-4", "1.5".
pub fn num(v: f64) -> String {
    let s = format!("{v:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    match s.strip_prefix("0.") {
        Some(part) => format!(".{part}"),
        None if s == "-0" => "0".to_owned(),
        None => s.replacen("-0.", "-.", 1),
    }
}

/// `format!` for paths: every value is a number, written by [`n`].
macro_rules! d {
    ($text:literal $(, $v:expr)* $(,)?) => {
        format!($text $(, $crate::art::brush::n(f64::from($v)))*)
    };
}
pub(super) use d;

/// A small generator of even numbers in [0, 1) (mulberry32): the same seed
/// draws the same shape.
pub struct Rnd(u32);

impl Rnd {
    pub fn new(seed: u32) -> Self {
        Self(seed)
    }

    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let a = self.0;
        let t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        let t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }

    /// In [0, `k`).
    pub fn of(&mut self, k: f64) -> f64 {
        k * self.next()
    }
}

// ---------------------------------------------------------------- elements

/// A filled path; `more` are its other attributes.
pub fn fill(colour: &str, more: &str, d: &str) -> String {
    let gap = if more.is_empty() { "" } else { " " };
    format!(r#"<path fill="{colour}"{gap}{more} d="{d}"/>"#)
}

/// A line. Round ends and corners come from the scene's `<svg>`.
pub fn line(colour: &str, width: f64, more: &str, d: &str) -> String {
    let gap = if more.is_empty() { "" } else { " " };
    let width = num(width);
    format!(r#"<path fill="none" stroke="{colour}" stroke-width="{width}"{gap}{more} d="{d}"/>"#)
}

/// `inner` moved to (`x`, `y`) and drawn `s` times as large; a negative `sx`
/// mirrors it.
pub fn put(x: f64, y: f64, (sx, sy): (f64, f64), inner: &str) -> String {
    let scale = if (sx - 1.0).abs() < 1e-9 && (sy - 1.0).abs() < 1e-9 {
        String::new()
    } else if (sx - sy).abs() < 1e-9 {
        format!(" scale({})", num(sx))
    } else {
        format!(" scale({} {})", num(sx), num(sy))
    };
    format!(
        r#"<g transform="translate({} {}){scale}">{inner}</g>"#,
        n(x),
        n(y)
    )
}

pub fn at(x: f64, y: f64, s: f64, inner: &str) -> String {
    put(x, y, (s, s), inner)
}

pub fn ellipse((x, y): (f64, f64), (rx, ry): (f64, f64), paint: &str, more: &str) -> String {
    let gap = if more.is_empty() { "" } else { " " };
    format!(
        r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{paint}"{gap}{more}/>"#,
        n(x),
        n(y),
        n(rx),
        n(ry)
    )
}

/// A bank of haze.
pub fn mist(x: f64, y: f64, rx: f64, ry: f64, opacity: f64) -> String {
    let more = if opacity < 1.0 {
        format!(r#"opacity="{}""#, num(opacity))
    } else {
        String::new()
    };
    ellipse((x, y), (rx, ry), "url(#@m)", &more)
}

/// The soft light round a lamp.
pub fn light(x: f64, y: f64, r: f64) -> String {
    format!(
        r#"<circle cx="{}" cy="{}" r="{}" fill="url(#@lp)"/>"#,
        n(x),
        n(y),
        n(r)
    )
}

/// An upright gradient from `from` at `y1` to `to` at `y2`: colour, opacity.
pub fn upright(id: &str, (y1, y2): (f64, f64), from: (&str, f64), to: (&str, f64)) -> String {
    let stop = |(colour, opacity): (&str, f64), offset: &str| {
        let opacity = if opacity < 1.0 {
            format!(r#" stop-opacity="{}""#, num(opacity))
        } else {
            String::new()
        };
        format!(r#"<stop{offset} stop-color="{colour}"{opacity}/>"#)
    };
    format!(
        r#"<linearGradient id="{id}" gradientUnits="userSpaceOnUse" x1="0" y1="{}" x2="0" y2="{}">{}{}</linearGradient>"#,
        n(y1),
        n(y2),
        stop(from, ""),
        stop(to, r#" offset="1""#)
    )
}

/// The gradients both scenes use: haze (@m), the glow over the horizon (@gl),
/// a lamp (@lp), and two depths of hills (@g0, @g1).
pub fn paints() -> String {
    let round = |id: &str, colour: &str, stops: &[(&str, &str)]| {
        let stops: String = stops
            .iter()
            .map(|(offset, opacity)| {
                let offset = if *offset == "0" {
                    String::new()
                } else {
                    format!(r#" offset="{offset}""#)
                };
                format!(r#"<stop{offset} stop-color="{colour}" stop-opacity="{opacity}"/>"#)
            })
            .collect();
        format!(r#"<radialGradient id="{id}">{stops}</radialGradient>"#)
    };
    let hill = |id, y1, y2, from, to| upright(id, (y1, y2), (from, 1.0), (to, 1.0));
    round("@m", "$mist", &[("0", ".95"), (".55", ".45"), ("1", "0")])
        + &round("@gl", "$glow", &[("0", ".9"), ("1", "0")])
        + &round("@lp", "$lit", &[("0", ".55"), (".4", ".18"), ("1", "0")])
        + &hill("@g0", 150.0, W, "$l0", "$mist")
        + &hill("@g1", 170.0, W, "$l1", "$mist")
}

/// The end of a drawing: every `$name` becomes the colour `colour` gives, and
/// every `@` the start of this drawing's ids (`#@gl`), so that two drawings
/// on one page keep apart.
pub fn finish(text: &str, ids: &str, colour: impl Fn(&str) -> String) -> String {
    let mut parts = text.split('$');
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let end = part
            .find(|c: char| !c.is_ascii_alphanumeric())
            .unwrap_or(part.len());
        out += &colour(&part[..end]);
        out += &part[end..];
    }
    out.replace('@', ids)
}

/// The `<svg>` of a scene, as wide as the screen; css/scene.css places it.
pub fn scene(class: &str, body: &str) -> String {
    format!(
        r#"<svg class="scene__art {class}" viewBox="-360 0 2160 420" preserveAspectRatio="xMidYMax slice" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">{body}</svg>"#
    )
}

// ---------------------------------------------------------------- shapes

pub fn rect(x: f64, y: f64, w: f64, h: f64) -> String {
    d!("M{} {}h{}v{}h{}z", x, y, w, h, -w)
}

pub fn disc(x: f64, y: f64, r: f64) -> String {
    d!(
        "M{} {}a{} {} 0 1 0 {} 0a{} {} 0 1 0 {} 0z",
        x - r,
        y,
        r,
        r,
        2.0 * r,
        r,
        r,
        -2.0 * r
    )
}

/// A dot as wide as the line it is drawn with.
pub fn dot(x: f64, y: f64) -> String {
    d!("M{} {}h0", x, y)
}

/// A soft line through the points.
pub fn smooth(points: &[(f64, f64)]) -> String {
    let (first, last) = (points[0], points[points.len() - 1]);
    let mut out = d!("M{} {}", first.0, first.1);
    for pair in points.windows(2).skip(1) {
        let ((x, y), (a, b)) = (pair[0], pair[1]);
        out += &d!("Q{} {} {} {}", x, y, (x + a) / 2.0, (y + b) / 2.0);
    }
    out + &d!("L{} {}", last.0, last.1)
}

/// The ground under a soft line, down to `base`.
pub fn area(points: &[(f64, f64)], base: f64) -> String {
    smooth(points) + &d!("V{}H{}z", base, points[0].0)
}

/// Even waves without a pattern: a value from 0 to 1 for every x.
pub fn noise(seed: u32) -> impl Fn(f64) -> f64 {
    let mut r = Rnd::new(seed);
    let table: Vec<f64> = (0..512).map(|_| r.next()).collect();
    move |x| {
        let i = x.floor();
        let f = x - i;
        let s = f * f * (3.0 - 2.0 * f);
        let value = |k: f64| table[(k as i64).rem_euclid(512) as usize];
        value(i) + (value(i + 1.0) - value(i)) * s
    }
}

/// A bell of height 1 at `c`, `w` wide.
pub fn bump(x: f64, c: f64, w: f64) -> f64 {
    let t = (x - c) / w;
    (-t * t).exp()
}

/// The line of a range of hills from `x.0` to `x.1`.
pub struct Ridge<H: Fn(f64) -> f64> {
    pub x: (f64, f64),
    pub base: f64,
    pub seed: u32,
    /// How much of the height the hills take away or add.
    pub rough: f64,
    /// The length of one hill.
    pub len: f64,
    /// Pointed tops instead of round ones.
    pub sharp: bool,
    /// The height over `base` at x.
    pub h: H,
}

impl<H: Fn(f64) -> f64> Ridge<H> {
    pub fn points(&self) -> Vec<(f64, f64)> {
        let wave = noise(self.seed);
        let mut out = Vec::new();
        let mut x = self.x.0;
        while x <= self.x.1 {
            let (mut e, mut a, mut s) = (0.0, 1.0, 0.0);
            for o in 0..4 {
                let mut q = wave(x / self.len * f64::from(1 << o) + f64::from(o * 37));
                if self.sharp {
                    q = 1.0 - (q * 2.0 - 1.0).abs();
                }
                e += q * a;
                s += a;
                a *= 0.5;
            }
            e /= s;
            let h = (self.h)(x) * (1.0 - self.rough + self.rough * 2.0 * (e - 0.25));
            out.push((x, self.base - h));
            x += 12.0;
        }
        out
    }
}

// ---------------------------------------------------------------- plants

/// A coconut palm, its foot at 0: one shape.
pub fn palm(h: f64, lean: f64, seed: u32, fronds: usize, long: f64) -> String {
    let mut r = Rnd::new(seed);
    let (tx, ty) = (lean, -h);
    let mut out = d!(
        "M-2.4 0Q{} {} {} {}h2Q{} {} 2.4 0z",
        -1.0 + lean * 0.1,
        -h * 0.55,
        tx - 1.0,
        ty,
        2.0 + lean * 0.25,
        -h * 0.5
    );
    for i in 0..fronds {
        let a = PI * (-0.08 + 1.16 * i as f64 / (fronds - 1) as f64);
        let l = long * (0.85 + r.of(0.3));
        let dx = a.cos() * l;
        let up = a.sin() * l * 0.62;
        let (ex, ey) = (tx + dx, ty - up + dx.abs() * 0.42 + 4.0);
        let (mx, my) = (tx + dx * 0.5, ty - up * 1.15 - 5.0);
        // the leaf goes out along its rib and comes back along its fringe
        out += &d!("M{} {}Q{} {} {} {}", tx, ty, mx, my, ex, ey);
        for j in (1..=5).rev() {
            let t = f64::from(j) / 6.0;
            let q = 1.0 - t;
            let px = q * q * tx + 2.0 * q * t * mx + t * t * ex;
            let py = q * q * ty + 2.0 * q * t * my + t * t * ey;
            out += &d!(
                "L{} {}L{} {}",
                px + dx * 0.02,
                py + 5.0 + 2.5 * (t * 3.1).sin(),
                px,
                py + 1.3
            );
        }
        out.push('z');
    }
    out + &disc(tx - 2.5, ty + 3.0, 2.0) + &disc(tx + 2.2, ty + 3.4, 2.0)
}

/// A clump of bamboo, its foot at 0: the stalks (a line) and the leaves.
pub fn bamboo(seed: u32, h: f64, stalks: usize) -> (String, String) {
    let mut r = Rnd::new(seed);
    let (mut stalk, mut leaf) = (String::new(), String::new());
    for i in 0..stalks {
        let t = (i as f64 / (stalks - 1) as f64 - 0.5) * 2.0;
        let side = if t < 0.0 { -1.0 } else { 1.0 };
        let ht = h * (1.0 - 0.35 * t * t) * (0.9 + r.of(0.15));
        let ex = t * h * 0.42 + (r.next() - 0.5) * 6.0;
        let x0 = t * 5.0;
        let (cx, cy) = (x0 + t * 6.0, -ht * 0.75);
        let (tip_x, tip_y) = (ex + side * h * 0.13, -ht + h * 0.1);
        stalk += &d!(
            "M{} 0Q{} {} {} {}Q{} {} {} {}",
            x0,
            cx,
            cy,
            ex,
            -ht,
            ex + side * h * 0.07,
            -ht,
            tip_x,
            tip_y
        );
        for j in 0..9 {
            let u = 0.42 + 0.58 * f64::from(j) / 8.0;
            let q = 1.0 - u;
            let (px, py) = if j == 8 {
                (tip_x, tip_y)
            } else {
                (
                    q * q * x0 + 2.0 * q * u * cx + u * u * ex,
                    2.0 * q * u * cy - u * u * ht,
                )
            };
            let s = if j % 2 == 1 { 1.0 } else { -1.0 };
            let l = h * (0.07 + r.of(0.05));
            for (a, b) in [(1.0, 0.55), (0.55, 1.0)] {
                let (dx, dy) = (s * l * a, l * b);
                leaf += &d!(
                    "M{} {}q{} {} {} {}q{} {} {} {}z",
                    px,
                    py,
                    dx * 0.6 - dy * 0.18,
                    dy * 0.35,
                    dx,
                    dy,
                    -dx * 0.75,
                    -dy * 0.3,
                    -dx,
                    -dy
                );
            }
        }
    }
    (stalk, leaf)
}

/// The round crown of a tree whose foot is at 0, and its trunk.
pub fn tree(seed: u32, w: f64, h: f64) -> (String, String) {
    tree_at(seed, w, h, (0.0, 0.0))
}

/// [`tree`] with its foot at (`x`, `y`), as part of a larger shape.
pub fn tree_at(seed: u32, w: f64, h: f64, (x, y): (f64, f64)) -> (String, String) {
    let mut r = Rnd::new(seed);
    let mut crown = String::new();
    for i in 0..9 {
        let t = f64::from(i) / 8.0 * 2.0 - 1.0;
        let cx = t * w * 0.38 + (r.next() - 0.5) * w * 0.1;
        let cy = -h * (0.5 + 0.3 * (1.0 - t * t)) + (r.next() - 0.5) * h * 0.1;
        crown += &disc(x + cx, y + cy, w * (0.15 + r.of(0.07)));
    }
    let trunk = d!(
        "M{} {}L{} {}H{}L{} {}z",
        x - w * 0.04,
        y,
        x - w * 0.02,
        y - h * 0.6,
        x + w * 0.02,
        x + w * 0.05,
        y
    );
    (crown, trunk)
}

/// Reeds between two x, their feet on `y`.
pub fn reeds(seed: u32, (x0, x1): (f64, f64), y: f64, h: f64, count: usize) -> String {
    let mut r = Rnd::new(seed);
    let mut out = String::new();
    for _ in 0..count {
        let x = x0 + (x1 - x0) * r.next();
        let l = h * (0.5 + r.of(0.5));
        let b = (r.next() - 0.5) * l * 0.9;
        out += &d!(
            "M{} {}Q{} {} {} {}Q{} {} {} {}z",
            x - 1.3,
            y,
            x,
            y - l * 0.6,
            x + b,
            y - l,
            x + 1.5,
            y - l * 0.5,
            x + 1.5,
            y
        );
    }
    out
}

// ---------------------------------------------------------------- sky

/// Stars over the whole width in three strengths.
pub fn stars(seed: u32) -> String {
    let mut r = Rnd::new(seed);
    let mut sizes = [String::new(), String::new(), String::new()];
    for i in 0..46 {
        let x = -355.0 + r.of(2150.0);
        let y = 4.0 + 250.0 * r.next().powf(1.3);
        let size = match i {
            0..=7 => 0,
            8..=21 => 1,
            _ => 2,
        };
        sizes[size] += &dot(x, y);
    }
    let [large, middle, small] = sizes;
    line("$star", 2.3, r#"opacity=".9""#, &large)
        + &line("$star", 1.7, r#"opacity=".6""#, &middle)
        + &line("$star", 1.2, r#"opacity=".4""#, &small)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_short() {
        for (v, s) in [
            (0.95, "1"),
            (-0.04, "0"),
            (12.0, "12"),
            (-0.5, "-.5"),
            (0.25, ".3"),
            (-0.25, "-.2"),
        ] {
            assert_eq!(n(v), s, "{v}");
        }
        assert_eq!(num(0.95), ".95");
        assert_eq!(num(-1.02), "-1.02");
        assert_eq!(d!("M{} {}", 0.5, 3), "M.5 3");
    }

    #[test]
    fn a_seed_draws_the_same_numbers() {
        let mut r = Rnd::new(21);
        let got: Vec<f64> = (0..3).map(|_| (r.next() * 1e6).round()).collect();
        assert_eq!(got, [432291.0, 447029.0, 283284.0]);
    }
}
