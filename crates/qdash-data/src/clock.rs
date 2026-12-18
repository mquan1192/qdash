//! `trait Clock`: wall clock for ages and display, monotonic time and sleeping
//! for schedules; [`Zone`]: the fixed UTC offset from config (no time-zone
//! database; Vietnam has no daylight saving time).
//!
//! Every job sleeps through its clock, so a [`FakeClock`] drives the whole
//! data layer in tests without real waiting.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::{Duration, Instant};

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::Offset;
use tokio::sync::watch;

/// A boxed sleep future.
pub type Sleep = Pin<Box<dyn Future<Output = ()> + Send + 'static>>;

/// Time as the data layer sees it.
pub trait Clock: Send + Sync + 'static {
    /// The wall clock, UTC. Ages are `now() − as_of`.
    fn now(&self) -> Timestamp;
    /// Monotonic time since the clock was made; intervals and latencies.
    fn monotonic(&self) -> Duration;
    /// Waits `d` on this clock.
    fn sleep(&self, d: Duration) -> Sleep;
}

/// Shared handle to a clock.
pub type SharedClock = Arc<dyn Clock>;

/// The real clock: `Timestamp::now()`, `Instant`, `tokio::time::sleep`.
#[derive(Debug)]
pub struct SystemClock {
    start: Instant,
}

impl SystemClock {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }

    /// The real clock as a shared handle.
    pub fn shared() -> SharedClock {
        Arc::new(Self::new())
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        Timestamp::now()
    }

    fn monotonic(&self) -> Duration {
        self.start.elapsed()
    }

    fn sleep(&self, d: Duration) -> Sleep {
        Box::pin(tokio::time::sleep(d))
    }
}

/// A clock that moves only when told to (tests and the `test-hooks` build).
///
/// Sleepers wake when [`FakeClock::advance`] moves the clock past their
/// deadline. The wall clock is the start time plus the monotonic time, so
/// both move together.
#[derive(Debug)]
pub struct FakeClock {
    start_wall: Timestamp,
    elapsed: watch::Sender<Duration>,
}

impl FakeClock {
    /// A clock that reads `start` until it is advanced.
    pub fn new(start: Timestamp) -> Arc<Self> {
        Arc::new(Self {
            start_wall: start,
            elapsed: watch::Sender::new(Duration::ZERO),
        })
    }

    /// Moves the clock forward and wakes every sleeper whose deadline passed.
    pub fn advance(&self, d: Duration) {
        self.elapsed.send_modify(|e| *e = e.saturating_add(d));
    }

    /// How many sleeps are waiting on this clock now (tests wait for a job
    /// to be asleep before they advance the clock).
    pub fn sleepers(&self) -> usize {
        self.elapsed.receiver_count()
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Timestamp {
        let elapsed = *self.elapsed.borrow();
        add(self.start_wall, elapsed)
    }

    fn monotonic(&self) -> Duration {
        *self.elapsed.borrow()
    }

    fn sleep(&self, d: Duration) -> Sleep {
        let deadline = self.elapsed.borrow().saturating_add(d);
        let mut rx = self.elapsed.subscribe();
        Box::pin(async move {
            // The sender lives as long as the clock; if it is gone, never wake.
            if rx.wait_for(|e| *e >= deadline).await.is_err() {
                std::future::pending::<()>().await;
            }
        })
    }
}

/// `t + d`, saturating at the end of jiff's range.
pub fn add(t: Timestamp, d: Duration) -> Timestamp {
    let d = jiff::SignedDuration::try_from(d).unwrap_or(jiff::SignedDuration::MAX);
    t.saturating_add(d).unwrap_or(t)
}

/// Whole seconds from `earlier` to `later`; negative when `later` is earlier.
pub fn seconds_between(earlier: Timestamp, later: Timestamp) -> i64 {
    later.duration_since(earlier).as_secs()
}

/// RFC 3339 in UTC to the second, `2026-12-17T05:40:00Z` (ARCHITECTURE-D0 § 4.3).
pub fn rfc3339(t: Timestamp) -> String {
    t.strftime("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// The fixed offset of every "today" (config `utc_offset`, default +07:00).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Zone {
    offset_s: i32,
}

impl Zone {
    /// Vietnam, UTC+7.
    pub const VIETNAM: Zone = Zone { offset_s: 7 * 3600 };

    /// An offset in minutes east of UTC (`Config::utc_offset_minutes`).
    /// Out-of-range values (beyond ±25 h) are clamped to UTC.
    pub fn from_minutes(minutes: i32) -> Self {
        let offset_s = minutes.saturating_mul(60);
        if Offset::from_seconds(offset_s).is_ok() {
            Self { offset_s }
        } else {
            Self { offset_s: 0 }
        }
    }

    /// Offset in seconds east of UTC.
    pub fn offset_seconds(self) -> i32 {
        self.offset_s
    }

    /// The calendar date at `t` in this zone.
    pub fn date(self, t: Timestamp) -> Date {
        let offset = Offset::from_seconds(self.offset_s).unwrap_or(Offset::UTC);
        offset.to_datetime(t).date()
    }

    /// The first instant of the local day after the one containing `t`.
    pub fn next_midnight(self, t: Timestamp) -> Timestamp {
        // Timestamps hold about ±2.5e11 s, far from i64's limits; saturating
        // all the same, and an instant past jiff's range is `MAX`.
        let offset = i64::from(self.offset_s);
        let local = t.as_second().saturating_add(offset);
        let next = local
            .div_euclid(86_400)
            .saturating_add(1)
            .saturating_mul(86_400)
            .saturating_sub(offset);
        Timestamp::from_second(next).unwrap_or(Timestamp::MAX)
    }
}

impl Default for Zone {
    fn default() -> Self {
        Self::VIETNAM
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ts(s: &str) -> Timestamp {
        s.parse().unwrap()
    }

    #[test]
    fn zone_dates_and_midnights_at_utc_plus_7() {
        let z = Zone::VIETNAM;
        // 16:59:59 UTC is 23:59:59 local; 17:00 UTC is the next local day.
        assert_eq!(z.date(ts("2026-12-17T16:59:59Z")).to_string(), "2026-12-17");
        assert_eq!(z.date(ts("2026-12-17T17:00:00Z")).to_string(), "2026-12-18");
        assert_eq!(
            z.next_midnight(ts("2026-12-17T05:00:00Z")),
            ts("2026-12-17T17:00:00Z")
        );
        assert_eq!(
            z.next_midnight(ts("2026-12-17T17:00:00Z")),
            ts("2026-12-18T17:00:00Z")
        );
        assert_eq!(Zone::from_minutes(420), Zone::VIETNAM);
        assert_eq!(Zone::from_minutes(10_000).offset_seconds(), 0);
    }

    #[test]
    fn rfc3339_drops_fractions() {
        assert_eq!(
            rfc3339(ts("2026-12-17T05:40:00.987+07:00")),
            "2026-12-16T22:40:00Z"
        );
    }

    #[tokio::test]
    async fn fake_clock_wakes_sleepers_only_past_their_deadline() {
        let clock = FakeClock::new(ts("2026-12-17T00:00:00Z"));
        let mut sleep = clock.sleep(Duration::from_secs(60));
        clock.advance(Duration::from_secs(59));
        assert!(
            futures_poll(&mut sleep).is_pending(),
            "woke before the deadline"
        );
        clock.advance(Duration::from_secs(1));
        sleep.await;
        assert_eq!(clock.now(), ts("2026-12-17T00:01:00Z"));
        assert_eq!(clock.monotonic(), Duration::from_secs(60));
    }

    fn futures_poll(f: &mut Sleep) -> std::task::Poll<()> {
        let waker = std::task::Waker::noop();
        let mut cx = std::task::Context::from_waker(waker);
        f.as_mut().poll(&mut cx)
    }
}
