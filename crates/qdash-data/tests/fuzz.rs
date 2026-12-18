//! Fuzz-style guard (R1-PLAN § 6, R1-21 M1): changed copies of every file
//! of `tests/fixtures/upstream/` go through the parsers and adapters, and
//! none may panic. A bad body is an `Err` or a value without the bad part,
//! never a panic.
//!
//! Deterministic: a fixed-seed generator, no crate. Two kinds of change:
//! bytes (flips, cuts, repeats, inserted tokens, extreme numbers) for the
//! readers, and JSON values (a leaf replaced by an extreme number, date or
//! string, a string cut or given a multi-byte character) for the checks
//! behind them. `QDASH_FUZZ_ROUNDS` sets the copies per file and kind
//! (default 300), `QDASH_FUZZ_SEED` changes the seeds for a longer local
//! run; CI uses the defaults.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use jiff::civil::Date;
use qdash_data::clock::Zone;
use qdash_data::ics;
use qdash_data::source::parse_feed_file;
use qdash_data::sources::{almanac, dudinh, holidays, markets, news, weather};
use serde_json::{Value, json};

/// The fixtures' reference clock (10:12 at +07:00 on 2026-12-17).
const NOW: &str = "2026-12-17T03:12:00Z";
const CHANNEL: &str = "UCqdashFixtureChannel000";

fn now() -> Timestamp {
    NOW.parse().unwrap()
}

fn today() -> Date {
    Date::constant(2026, 12, 17)
}

fn rounds() -> usize {
    std::env::var("QDASH_FUZZ_ROUNDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(300)
}

fn seed(base: u64) -> u64 {
    let extra: u64 = std::env::var("QDASH_FUZZ_SEED")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    base ^ extra.wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

fn fixtures(dir: &str) -> Vec<(String, Vec<u8>)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/upstream")
        .join(dir);
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no fixtures in {}", dir.display());
    files
        .into_iter()
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            (name, std::fs::read(&p).unwrap())
        })
        .collect()
}

/// xorshift64*: small, fixed, good enough to spread changes.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next() % n as u64) as usize
        }
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

/// Text that sits at the edges the parsers have to handle.
const TOKENS: &[&str] = &[
    "é",
    "\u{2028}",
    "\u{FEFF}",
    "\u{10FFFF}",
    "\\",
    "\"",
    "\r\n",
    "\r\n ",
    "\n",
    ";",
    ":",
    ",",
    "=",
    "@",
    "<",
    ">",
    "&",
    "&#x10FFFF;",
    "&#0;",
    "&amp;",
    "&unknown;",
    "<![CDATA[",
    "]]>",
    "<!DOCTYPE x>",
    "<a>",
    "</a>",
    "<entry>",
    "</entry>",
    "{",
    "}",
    "[",
    "]",
    "null",
    "\"\"",
    "0",
    "-0",
    "-1",
    "1e308",
    "-1e308",
    "1e-320",
    "99999999999999999999",
    "9223372036854775807",
    "-9223372036854775808",
    "18446744073709551615",
    "9999-12-31T23:59:59Z",
    "9999-12-30T21:00:00Z",
    "-009999-01-02T01:59:59Z",
    "0000-01-01",
    "2026-02-30",
    "2026-12-17T24:00:00+07:00",
    "+14:00",
    "-25:00",
    "BEGIN:VEVENT\r\n",
    "END:VEVENT\r\n",
    "BEGIN:VALARM\r\n",
    "DURATION:P99999999D\r\n",
    "DURATION:P1é\r\n",
    "DURATION:P9223372036854775807W\r\n",
    "DTSTART;VALUE=DATE:99991231\r\n",
    "DTEND;VALUE=DATE:00000101\r\n",
    "CATEGORIES:",
    "P99999999D",
    "P1é",
    "javascript:",
    "https://vnexpress.net@evil.example/",
];

/// One byte-level change of `src`.
fn mutate_bytes(src: &[u8], rng: &mut Rng) -> Vec<u8> {
    let mut b = src.to_vec();
    let len = b.len().max(1);
    for _ in 0..=rng.below(3) {
        let at = rng.below(b.len().max(1)).min(b.len());
        match rng.below(8) {
            0 => {
                if let Some(x) = b.get_mut(at) {
                    *x ^= 1 << rng.below(8);
                }
            }
            1 => {
                if let Some(x) = b.get_mut(at) {
                    *x = *rng.pick(&[0x00, 0x7f, 0x80, 0xc3, 0xe2, 0xf0, 0xff, b'"', b'\\']);
                }
            }
            2 => {
                let end = (at + rng.below(64)).min(b.len());
                b.drain(at..end);
            }
            3 => {
                let end = (at + rng.below(64)).min(b.len());
                let part = b[at..end].to_vec();
                for _ in 0..=rng.below(4) {
                    b.splice(at..at, part.iter().copied());
                }
            }
            4 | 5 => {
                let t = rng.pick(TOKENS).as_bytes();
                b.splice(at..at, t.iter().copied());
            }
            6 => {
                // A run of digits becomes an extreme number.
                let start = b
                    .iter()
                    .skip(at)
                    .position(u8::is_ascii_digit)
                    .map(|p| p + at);
                if let Some(s) = start {
                    let end = b[s..]
                        .iter()
                        .position(|c| !c.is_ascii_digit())
                        .map_or(b.len(), |p| p + s);
                    let n = rng.pick(&[
                        "99999999999999999999",
                        "9223372036854775807",
                        "0",
                        "00000000",
                        "99999999",
                        "4294967296",
                        "65536",
                        "1e400",
                    ]);
                    b.splice(s..end, n.bytes());
                }
            }
            _ => b.truncate(rng.below(len)),
        }
    }
    b
}

/// Extreme JSON values for a leaf.
fn odd_value(rng: &mut Rng) -> Value {
    match rng.below(24) {
        0 => Value::Null,
        1 => json!(true),
        2 => json!(""),
        3 => json!("é"),
        4 => json!("9999-12-30T21:00:00Z"),
        5 => json!("-009999-01-02T01:59:59Z"),
        6 => json!("2026-12-17T10:00:00+07:00"),
        7 => json!("2026-02-30"),
        8 => json!(i64::MAX),
        9 => json!(i64::MIN),
        10 => json!(u64::MAX),
        11 => json!(-1),
        12 => json!(0),
        13 => json!(1e308),
        14 => json!(-1e308),
        15 => json!(0.5),
        16 => json!("x".repeat(5000)),
        17 => json!("é".repeat(3000)),
        18 => json!([]),
        19 => json!({}),
        20 => json!("https://vnexpress.net@evil.example/a"),
        21 => json!("9999-12-31"),
        22 => json!(f64::MIN_POSITIVE),
        _ => json!(rng.pick(TOKENS)),
    }
}

/// A changed copy of a string: a multi-byte character inside, a cut on a
/// character boundary, digits pushed to the edge.
fn odd_string(s: &str, rng: &mut Rng) -> String {
    let chars: Vec<char> = s.chars().collect();
    let at = rng.below(chars.len() + 1);
    match rng.below(5) {
        0 => {
            let mut c = chars.clone();
            c.insert(at, *rng.pick(&['é', 'ệ', '😀', '\u{0}', '\\']));
            c.into_iter().collect()
        }
        1 => {
            let mut c = chars.clone();
            if at < c.len() {
                c[at] = 'é';
            }
            c.into_iter().collect()
        }
        2 => chars[..at].iter().collect(),
        3 => s.replace(|c: char| c.is_ascii_digit(), "9"),
        _ => s.replace(|c: char| c.is_ascii_digit(), "0"),
    }
}

fn count(v: &Value) -> usize {
    1 + match v {
        Value::Array(a) => a.iter().map(count).sum(),
        Value::Object(o) => o.values().map(count).sum(),
        _ => 0,
    }
}

/// Changes the `n`-th node (pre-order) of `v`; returns the nodes still to skip.
fn change_nth(v: &mut Value, n: usize, rng: &mut Rng) -> usize {
    if n == 0 {
        *v = match v {
            Value::String(s) if rng.below(2) == 0 => Value::String(odd_string(s, rng)),
            Value::Array(a) if !a.is_empty() && rng.below(3) == 0 => {
                let mut a = a.clone();
                match rng.below(3) {
                    0 => {
                        a.remove(rng.below(a.len()));
                    }
                    1 => {
                        let x = a[rng.below(a.len())].clone();
                        a.push(x);
                    }
                    _ => a.reverse(),
                }
                Value::Array(a)
            }
            Value::Object(o) if !o.is_empty() && rng.below(3) == 0 => {
                let mut o = o.clone();
                let key = o.keys().nth(rng.below(o.len())).cloned().unwrap();
                o.remove(&key);
                Value::Object(o)
            }
            _ => odd_value(rng),
        };
        return usize::MAX;
    }
    let mut left = n - 1;
    let children: Vec<&mut Value> = match v {
        Value::Array(a) => a.iter_mut().collect(),
        Value::Object(o) => o.values_mut().collect(),
        _ => return left,
    };
    for c in children {
        let size = count(c);
        if left < size {
            change_nth(c, left, rng);
            return usize::MAX;
        }
        left -= size;
    }
    left
}

fn mutate_value(v: &Value, rng: &mut Rng) -> Value {
    let mut out = v.clone();
    for _ in 0..=rng.below(2) {
        let n = rng.below(count(&out));
        change_nth(&mut out, n, rng);
    }
    out
}

/// Runs `f` and returns the panic message, if any.
fn panics(f: impl FnOnce()) -> Option<String> {
    catch_unwind(AssertUnwindSafe(f)).err().map(|p| {
        p.downcast_ref::<&str>()
            .map(|s| (*s).to_owned())
            .or_else(|| p.downcast_ref::<String>().cloned())
            .unwrap_or_default()
    })
}

fn preview(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).chars().take(160).collect()
}

/// Feeds `rounds()` byte-level copies of each fixture of `dir` to `run`;
/// returns the failures.
fn bytes_round(dir: &str, seed: u64, run: impl Fn(&[u8])) -> Vec<String> {
    let mut rng = Rng::new(self::seed(seed));
    let mut failed = Vec::new();
    for (name, src) in fixtures(dir) {
        if let Some(msg) = panics(|| run(&src)) {
            failed.push(format!("{dir}/{name} as it is: {msg}"));
        }
        for i in 0..rounds() {
            let input = mutate_bytes(&src, &mut rng);
            if let Some(msg) = panics(|| run(&input)) {
                failed.push(format!(
                    "{dir}/{name} bytes #{i}: {msg}\n    input: {:?}",
                    preview(&input)
                ));
            }
        }
    }
    failed
}

/// Feeds `rounds()` value-level copies of each JSON fixture of `dir` to `run`.
fn values_round(
    dir: &str,
    seed: u64,
    to_json: impl Fn(&[u8]) -> Option<Value>,
    run: impl Fn(Value),
) -> Vec<String> {
    let mut rng = Rng::new(self::seed(seed));
    let mut failed = Vec::new();
    for (name, src) in fixtures(dir) {
        let Some(base) = to_json(&src) else { continue };
        for i in 0..rounds() {
            let v = mutate_value(&base, &mut rng);
            let shown = v.to_string();
            if let Some(msg) = panics(|| run(v)) {
                failed.push(format!(
                    "{dir}/{name} value #{i}: {msg}\n    input: {:?}",
                    preview(shown.as_bytes())
                ));
            }
        }
    }
    failed
}

fn assert_none(failed: Vec<String>) {
    assert!(
        failed.is_empty(),
        "{} input(s) panicked:\n{}",
        failed.len(),
        failed.join("\n")
    );
}

fn feed(global: &'static str) -> impl Fn(&[u8]) -> Option<Value> {
    move |b| parse_feed_file(b, global).ok()
}

#[test]
fn holiday_calendar_never_panics() {
    let mut failed = bytes_round("holidays", 0x1c5, |b| {
        let _ = ics::parse(b);
        let _ = holidays::decode(b, today());
    });
    // The R1-21 inputs, each inside an otherwise good calendar.
    let ok = fixtures("holidays")
        .into_iter()
        .find(|(n, _)| n == "ok.ics")
        .unwrap()
        .1;
    let ok = String::from_utf8(ok).unwrap();
    for dur in ["P1é", "P99999999D", "P9223372036854775807W"] {
        // The first event loses its `DTEND`, so the `DURATION` counts.
        let body = ok.replacen("DTEND", "X-DTEND", 1).replacen(
            "END:VEVENT",
            &format!("DURATION:{dur}\r\nEND:VEVENT"),
            1,
        );
        if let Some(msg) = panics(|| {
            let _ = holidays::decode(body.as_bytes(), today());
        }) {
            failed.push(format!("DURATION:{dur}: {msg}"));
        }
    }
    assert_none(failed);
}

#[test]
fn weather_never_panics() {
    let run = |v: Value| {
        let _ = weather::decode(v, now());
    };
    let mut failed = bytes_round("weather", 0x3ea, |b| {
        if let Ok(v) = parse_feed_file(b, weather::GLOBAL) {
            run(v);
        }
    });
    failed.extend(values_round("weather", 0x3eb, feed(weather::GLOBAL), run));
    assert_none(failed);
}

#[test]
fn markets_never_panic() {
    let run = |v: Value| {
        let _ = markets::decode(v, now());
    };
    let mut failed = bytes_round("markets", 0x4a2, |b| {
        if let Ok(v) = parse_feed_file(b, markets::GLOBAL) {
            run(v);
        }
    });
    failed.extend(values_round("markets", 0x4a3, feed(markets::GLOBAL), run));
    assert_none(failed);
}

#[test]
fn news_never_panics() {
    let run = |v: Value| {
        let _ = news::decode(v, now());
    };
    let mut failed = bytes_round("news", 0x5e5, |b| {
        if let Ok(v) = parse_feed_file(b, news::GLOBAL) {
            run(v);
        }
    });
    failed.extend(values_round("news", 0x5e6, feed(news::GLOBAL), run));
    assert_none(failed);
}

#[test]
fn du_dinh_feed_and_atom_never_panic() {
    let run = |v: Value| {
        let _ = dudinh::decode_feed(v, now());
    };
    let mut failed = bytes_round("dudinh", 0xd0d, |b| {
        let _ = dudinh::xml::parse(b);
        let _ = dudinh::decode_atom(b, CHANNEL, now());
        if let Ok(v) = parse_feed_file(b, dudinh::GLOBAL) {
            run(v);
        }
    });
    failed.extend(values_round("dudinh", 0xd0e, feed(dudinh::GLOBAL), run));
    assert_none(failed);
}

#[test]
fn almanac_never_panics() {
    let run = |b: &[u8]| {
        if let Ok(a) = almanac::decode(b, today(), Zone::VIETNAM) {
            let _ = almanac::cross_check(&a, 7 * 60);
        }
    };
    let mut failed = bytes_round("almanac", 0xa1a, run);
    failed.extend(values_round(
        "almanac",
        0xa1b,
        |b| serde_json::from_slice(b).ok(),
        |v| run(&serde_json::to_vec(&v).unwrap()),
    ));
    assert_none(failed);
}
