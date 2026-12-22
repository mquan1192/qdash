//! Test hooks, compiled only with the `test-hooks` feature (ARCHITECTURE-D0
//! § 9): the release binary never contains them. They let browser tests and
//! screenshots show every health state against a local server.
//!
//! - `QDASH_TEST_CHECKS="astrology=http://127.0.0.1:9101/fast;plans=never"`:
//!   replace an app's check URL (plain `http://` to a loopback address is
//!   then allowed) or never check it (it stays `unknown`); `*=never` checks
//!   no app.
//! - `QDASH_TEST_NOW=2026-12-17T10:12:00Z`: the clock starts there and runs.
//! - `QDASH_TEST_SOURCES="data=tests/fixtures/seed/fresh;weather=http://127.0.0.1:9101/weather;news=never"`:
//!   `data=<dir>` replaces the config's `data_dir` (a seeded one: its
//!   `cache/<source>.json` files are loaded at start); `<id>=<url>` reads a
//!   source from that URL, or `<url>/<name>` for one with several addresses
//!   (plain `http://` to loopback is then allowed);
//!   `<id>=never` (or `*=never`) never fetches it: the seeded value ages by
//!   the clock, a source without one stays `pending`.
//! - `QDASH_TEST_LIFE="star@2,fish@5"`: the page plays this fixed sequence
//!   of scene actors at these seconds after load instead of random ones
//!   (`<html data-test-life>`, read by `features/scene.js`; R2-PLAN § 2.3).
//!   Parts that are not `<actor>@<seconds>` are dropped.

use std::time::{Duration, Instant};

use jiff::Timestamp;
use qdash_data::clock::{Clock, Sleep, add};

use crate::state::Hooks;

/// Parses `QDASH_TEST_CHECKS`.
pub fn parse_checks(spec: &str) -> Hooks {
    let mut hooks = Hooks::default();
    for part in spec.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        if let Some((id, target)) = part.split_once('=') {
            if target == "never" {
                hooks.never.push(id.trim().to_owned());
            } else {
                hooks
                    .checks
                    .push((id.trim().to_owned(), target.trim().to_owned()));
            }
        }
    }
    hooks
}

/// Parses `QDASH_TEST_SOURCES` into `hooks`.
pub fn parse_sources(spec: &str, hooks: &mut Hooks) {
    for part in spec.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        let Some((key, value)) = part.split_once('=') else {
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        match (key, value) {
            ("data", dir) => hooks.data_dir = Some(dir.into()),
            (id, "never") => hooks.sources.never.push(id.to_owned()),
            (id, url) => hooks.sources.urls.push((id.to_owned(), url.to_owned())),
        }
    }
}

/// Parses `QDASH_TEST_LIFE`: `<actor>@<seconds>` parts separated by commas,
/// an actor id in lower case letters and `-`, seconds a whole or decimal
/// number. Returns the valid parts joined again, or `None` when none is
/// left, so the page never prints anything that did not parse.
pub fn parse_life(spec: &str) -> Option<String> {
    let valid = |part: &&str| {
        let Some((actor, at)) = part.split_once('@') else {
            return false;
        };
        let actor_ok =
            !actor.is_empty() && actor.bytes().all(|b| b.is_ascii_lowercase() || b == b'-');
        let (whole, frac) = at.split_once('.').unwrap_or((at, "0"));
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        actor_ok && digits(whole) && digits(frac) && whole.len() <= 4
    };
    let parts: Vec<&str> = spec
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .filter(valid)
        .collect();
    (!parts.is_empty()).then(|| parts.join(","))
}

/// The system clock moved to start at a given instant.
#[derive(Debug)]
pub struct ShiftedClock {
    start: Timestamp,
    began: Instant,
}

impl ShiftedClock {
    pub fn new(start: Timestamp) -> Self {
        Self {
            start,
            began: Instant::now(),
        }
    }
}

impl Clock for ShiftedClock {
    fn now(&self) -> Timestamp {
        add(self.start, self.began.elapsed())
    }

    fn monotonic(&self) -> Duration {
        self.began.elapsed()
    }

    fn sleep(&self, d: Duration) -> Sleep {
        Box::pin(tokio::time::sleep(d))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_targets_and_never() {
        let h = parse_checks("a=http://127.0.0.1:1/x; b=never;;c=https://x.test/");
        assert_eq!(
            h.checks,
            vec![
                ("a".to_owned(), "http://127.0.0.1:1/x".to_owned()),
                ("c".to_owned(), "https://x.test/".to_owned())
            ]
        );
        assert_eq!(h.never, vec!["b".to_owned()]);
    }

    #[test]
    fn parses_life() {
        assert_eq!(
            parse_life(" star@2, fish@5.5 ,,duck@12").as_deref(),
            Some("star@2,fish@5.5,duck@12")
        );
        assert_eq!(
            parse_life(
                "plane@1,Boat@2,bird@,@3,x@-1,fish@1e3,y@\"2\",boat@99999,shooting-star@0.9"
            )
            .as_deref(),
            Some("plane@1,shooting-star@0.9")
        );
        assert_eq!(parse_life(""), None);
        assert_eq!(parse_life("<b>@1"), None);
    }

    #[test]
    fn parses_sources() {
        let mut h = Hooks::default();
        parse_sources(
            "data=tests/fixtures/seed/fresh; weather=http://127.0.0.1:1/w;*=never;;x",
            &mut h,
        );
        assert_eq!(
            h.data_dir.as_deref(),
            Some(std::path::Path::new("tests/fixtures/seed/fresh"))
        );
        assert_eq!(
            h.sources.urls,
            vec![("weather".to_owned(), "http://127.0.0.1:1/w".to_owned())]
        );
        assert_eq!(h.sources.never, vec!["*".to_owned()]);
        assert!(h.loopback());
    }
}
