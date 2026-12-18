//! Test hooks, compiled only with the `test-hooks` feature (ARCHITECTURE-D0
//! § 9): the release binary never contains them. They let browser tests and
//! screenshots show every health state against a local server.
//!
//! - `QDASH_TEST_CHECKS="astrology=http://127.0.0.1:9101/fast;plans=never"`:
//!   replace an app's check URL (plain `http://` to a loopback address is
//!   then allowed) or never check it (it stays `unknown`).
//! - `QDASH_TEST_NOW=2026-12-17T10:12:00Z`: the clock starts there and runs.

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
}
