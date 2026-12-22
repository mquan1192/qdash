//! `cargo xtask art [--check] [--svg DIR]`: the drawings of the page, made for
//! qdash (Apache-2.0; what each one shows is described in tools/art/NOTES.md).
//!
//! Writes the scene and actor partials of `web/templates/components/` and the
//! occasion decorations of `web/art/`. `--check` writes nothing and fails when
//! a committed file differs; `--svg DIR` also writes the two scenes as
//! standalone previews. Edit the modules here, never their output, then
//! regenerate and re-measure.
//!
//! The drawings were first made by three Python scripts (until 1.4.0): the
//! random numbers and the rounding below are Python's, so every shape stays
//! where it was.
//!
//! In a drawing `$name` is a colour: `var(--<prefix>-name, #fallback)`, from
//! the table of its module.

use std::fs;
use std::path::Path;

mod day;
mod decos;
mod night;

pub fn run(args: &[String]) -> Result<(), String> {
    let (check, svg) = match args {
        [] => (false, None),
        [a] if a == "--check" => (true, None),
        [a, dir] if a == "--svg" => (false, Some(Path::new(dir))),
        _ => return Err("usage: cargo xtask art [--check | --svg DIR]".to_owned()),
    };
    let root = crate::harness::root();
    let mut differ = Vec::new();
    for (path, text) in files() {
        let full = root.join(&path);
        if !check {
            fs::write(&full, text).map_err(|e| format!("{path}: {e}"))?;
        } else if fs::read_to_string(&full).ok().as_deref() != Some(text.as_str()) {
            differ.push(path);
        }
    }
    if !differ.is_empty() {
        return Err(format!(
            "differs from what the generators draw (run `cargo xtask art`): {}",
            differ.join(", ")
        ));
    }
    if let Some(dir) = svg {
        for (name, text) in [
            ("scene-day-city.svg", day::standalone()),
            ("scene-night-country.svg", night::standalone()),
        ] {
            fs::write(dir.join(name), text).map_err(|e| format!("{name}: {e}"))?;
        }
    }
    println!(
        "xtask art: {}",
        if check {
            "every drawing is as committed"
        } else {
            "written"
        }
    );
    Ok(())
}

/// Every generated file: its path in the repository and its text.
fn files() -> Vec<(String, String)> {
    let part = |name: &str| format!("web/templates/components/{name}.html");
    let mut out = vec![
        (part("scene-day"), day::partial()),
        (part("actors-day"), day::actors()),
        (part("scene-night"), night::partial()),
        (part("actors-night"), night::actors()),
    ];
    for (name, text) in decos::all() {
        out.push((format!("web/art/deco-{name}.svg"), text));
    }
    out
}

// ---------------------------------------------------------------- numbers

/// A coordinate: one decimal, no trailing zero, never "-0".
fn f(v: f64) -> String {
    let s = format!("{v:.1}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".to_owned()
    } else {
        s.to_owned()
    }
}

/// `text` with each `~` replaced by the next number ([`f`]).
fn p(text: &str, numbers: &[f64]) -> String {
    let mut parts = text.split('~');
    let mut out = parts.next().unwrap_or_default().to_owned();
    let mut numbers = numbers.iter();
    for part in parts {
        out.push_str(&f(*numbers.next().expect("a number for each ~")));
        out.push_str(part);
    }
    assert!(numbers.next().is_none(), "more numbers than ~ in {text}");
    out
}

/// `text` with every `$name` replaced by its colour property and fallback.
fn colours(text: &str, prefix: &str, table: &[(&str, &str)]) -> String {
    let mut parts = text.split('$');
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let end = part
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .unwrap_or(part.len());
        let (name, rest) = part.split_at(end);
        let hex = table
            .iter()
            .find(|(n, _)| *n == name)
            .unwrap_or_else(|| panic!("no colour ${name}"))
            .1;
        out.push_str(&format!("var(--{prefix}-{name}, {hex}){rest}"));
    }
    out
}

// ---------------------------------------------------------------- shapes

fn rect(x: f64, y: f64, w: f64, h: f64) -> String {
    p("M~ ~h~v~h~z", &[x, y, w, h, -w])
}

fn circ(cx: f64, cy: f64, r: f64) -> String {
    p(
        "M~ ~a~ ~ 0 1 0 ~ 0a~ ~ 0 1 0 ~ 0z",
        &[cx - r, cy, r, r, 2.0 * r, r, r, -2.0 * r],
    )
}

/// A round-capped segment of no length: a dot as wide as its stroke.
fn dot(x: f64, y: f64) -> String {
    p("M~ ~h0", &[x, y])
}

fn dots(points: &[(f64, f64)]) -> String {
    points.iter().map(|&(x, y)| dot(x, y)).collect()
}

// ---------------------------------------------------------------- random

/// Python's `random.Random(seed)` (MT19937) for a seed under 2^32.
struct Random {
    state: [u32; 624],
    at: usize,
}

impl Random {
    fn new(seed: u32) -> Self {
        let mut s = [0_u32; 624];
        s[0] = 19_650_218;
        for i in 1..624 {
            s[i] = 1_812_433_253_u32
                .wrapping_mul(s[i - 1] ^ (s[i - 1] >> 30))
                .wrapping_add(i as u32);
        }
        // init_by_array with the one-word key [seed]
        let mut i = 1;
        let mix = |s: &[u32; 624], i: usize| s[i - 1] ^ (s[i - 1] >> 30);
        for _ in 0..624 {
            s[i] = (s[i] ^ mix(&s, i).wrapping_mul(1_664_525)).wrapping_add(seed);
            i += 1;
            if i == 624 {
                s[0] = s[623];
                i = 1;
            }
        }
        for _ in 0..623 {
            s[i] = (s[i] ^ mix(&s, i).wrapping_mul(1_566_083_941)).wrapping_sub(i as u32);
            i += 1;
            if i == 624 {
                s[0] = s[623];
                i = 1;
            }
        }
        s[0] = 0x8000_0000;
        Self { state: s, at: 624 }
    }

    fn word(&mut self) -> u32 {
        if self.at == 624 {
            for i in 0..624 {
                let y = (self.state[i] & 0x8000_0000) | (self.state[(i + 1) % 624] & 0x7fff_ffff);
                let odd = if y & 1 == 1 { 0x9908_b0df } else { 0 };
                self.state[i] = self.state[(i + 397) % 624] ^ (y >> 1) ^ odd;
            }
            self.at = 0;
        }
        let mut y = self.state[self.at];
        self.at += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^ (y >> 18)
    }

    /// In [0, 1).
    fn random(&mut self) -> f64 {
        let (a, b) = (self.word() >> 5, self.word() >> 6);
        (f64::from(a) * 67_108_864.0 + f64::from(b)) / 9_007_199_254_740_992.0
    }

    fn uniform(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.random()
    }

    fn below(&mut self, n: u32) -> u32 {
        let bits = 32 - n.leading_zeros();
        loop {
            let r = self.word() >> (32 - bits);
            if r < n {
                return r;
            }
        }
    }

    /// A whole number from `a` to `b`, both included.
    fn int(&mut self, a: u32, b: u32) -> f64 {
        f64::from(a + self.below(b - a + 1))
    }

    fn choice(&mut self, of: &[f64]) -> f64 {
        of[self.below(of.len() as u32) as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Values printed by CPython 3 for the same calls.
    #[test]
    fn numbers_are_pythons() {
        let mut r = Random::new(7);
        assert_eq!(r.random(), 0.323_832_764_833_162_37);
        assert_eq!(r.random(), 0.150_849_173_924_501_92);
        let mut r = Random::new(1975);
        let got: Vec<f64> = (0..6).map(|_| r.int(60, 110)).collect();
        assert_eq!(got, [100.0, 71.0, 62.0, 90.0, 65.0, 75.0]);
        for (v, s) in [
            (0.25, "0.2"),
            (0.75, "0.8"),
            (0.35, "0.3"),
            (-0.04, "0"),
            (12.0, "12"),
            (100.05, "100"),
        ] {
            assert_eq!(f(v), s, "{v}");
        }
    }

    #[test]
    fn the_committed_art_is_what_the_generators_draw() {
        let root = crate::harness::root();
        for (path, text) in files() {
            let committed = fs::read_to_string(root.join(&path)).unwrap();
            assert!(committed == text, "{path}: run `cargo xtask art`");
        }
    }
}
