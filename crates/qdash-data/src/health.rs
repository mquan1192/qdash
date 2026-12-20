//! Service health checker (RQ-08, ARCHITECTURE-D0 § 4.2 decision 9).
//!
//! One background scheduler checks every app of the config at its interval
//! (60 s by default, spread over the minute, ±10 % jitter, at most 4 checks
//! at a time) and keeps the result in memory only. A request never starts a
//! check: `/api/status` and the page read [`Health::status`].
//!
//! - [`Tracker`] is the pure state machine with RQ-08's hysteresis: the
//!   first result sets the state; up or slow → down after 2 failures in a
//!   row (the check after a first failure comes after 10 s); down → up after
//!   2 successes in a row (10 s apart); slow when the median of the last 3
//!   latencies is ≥ `slow_ms`, back to up when it is < 80 % of it.
//! - At read time a service whose last check ended more than 2.5 intervals
//!   ago (150 s) is `unknown` with `stale: true`: old data is never shown as
//!   a live state.
//! - [`StatusView`] serialises to RQ-08's `/api/status` exactly. It carries
//!   ids, enum keys, numbers and times, never a check URL or error text.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

use jiff::Timestamp;
use serde::Serialize;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::clock::{SharedClock, rfc3339, seconds_between};
use crate::http::{BodyLimit, Http, Request};
use crate::hub::Hub;

/// Name of the scheduler task in the [`Hub`].
pub const TASK: &str = "health";
/// At most this many checks run at the same time.
pub const PARALLEL: usize = 4;
/// Body read and dropped per check.
pub const BODY_LIMIT: usize = 64 * 1024;
/// Delay of the confirming check after a first failure or a first success
/// while down.
pub const CONFIRM_AFTER: Duration = Duration::from_secs(10);
/// The first round of checks is spread over this time after start.
pub const FIRST_ROUND: Duration = Duration::from_secs(5);
/// Number of latencies in the median.
const WINDOW: usize = 3;

/// One of RQ-08's four states.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Up,
    Slow,
    Down,
    Unknown,
}

impl State {
    /// The stable key (`up`, `slow`, `down`, `unknown`).
    pub fn key(self) -> &'static str {
        match self {
            State::Up => "up",
            State::Slow => "slow",
            State::Down => "down",
            State::Unknown => "unknown",
        }
    }
}

/// What one check found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// An accepted status; time to the response headers.
    Ok { latency_ms: u32 },
    /// RQ-08 `reason`: `timeout`, `connect`, `dns`, `tls` or `status`.
    Fail { reason: &'static str },
}

/// The settings of one service's check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    /// The app id from config.
    pub id: String,
    /// What is fetched (the app link, or its `check.url`).
    pub url: String,
    /// Accepted statuses; `None` = 200–399, 401 and 403.
    pub expect: Option<Vec<u16>>,
    pub interval: Duration,
    /// Total limit to the response headers (the connect limit is the
    /// client's, 3 s).
    pub timeout: Duration,
    /// Median latency from which the service is slow; 0 turns "slow" off.
    pub slow_ms: u32,
    /// `url` is a local address from the operator's environment
    /// (`QHOME_LOCAL_<ID>`): plain `http://` is allowed. Such a URL is never
    /// shown: [`StatusView`] carries ids only.
    pub local: bool,
}

impl Target {
    /// Whether `status` counts as up.
    pub fn accepts(&self, status: u16) -> bool {
        match &self.expect {
            Some(list) => list.contains(&status),
            None => (200..400).contains(&status) || status == 401 || status == 403,
        }
    }

    /// After this long without a finished check the state is unknown.
    pub fn stale_after(&self) -> Duration {
        scale(self.interval, 5, 2)
    }
}

/// `d × num ÷ den`, saturating; `d` itself when `den` is 0.
fn scale(d: Duration, num: u32, den: u32) -> Duration {
    d.saturating_mul(num).checked_div(den).unwrap_or(d)
}

/// Every app of the config as a check target, in config order.
pub fn targets(config: &qdash_config::Config) -> Vec<Target> {
    let defaults = &config.health;
    config
        .apps
        .iter()
        .map(|app| {
            let check = app.check.as_ref();
            let pick = |own: Option<u32>, default: u32| own.unwrap_or(default);
            Target {
                id: app.id.get_ref().clone(),
                url: check
                    .and_then(|c| c.url.as_ref())
                    .unwrap_or(&app.href)
                    .get_ref()
                    .clone(),
                expect: check
                    .and_then(|c| c.expect.as_ref())
                    .map(|e| e.get_ref().clone()),
                interval: Duration::from_secs(u64::from(pick(
                    check
                        .and_then(|c| c.interval_s.as_ref())
                        .map(|v| *v.get_ref()),
                    *defaults.interval_s.get_ref(),
                ))),
                timeout: Duration::from_millis(u64::from(pick(
                    check
                        .and_then(|c| c.timeout_ms.as_ref())
                        .map(|v| *v.get_ref()),
                    *defaults.timeout_ms.get_ref(),
                ))),
                slow_ms: pick(
                    check.and_then(|c| c.slow_ms.as_ref()).map(|v| *v.get_ref()),
                    *defaults.slow_ms.get_ref(),
                ),
                local: false,
            }
        })
        .collect()
}

/// RQ-08's state machine for one service. Pure: time comes in as arguments.
#[derive(Clone, Debug)]
pub struct Tracker {
    state: State,
    since: Option<Timestamp>,
    checked_at: Option<Timestamp>,
    latency_ms: Option<u32>,
    window: VecDeque<u32>,
    fails: u32,
    oks: u32,
    reason: Option<&'static str>,
}

impl Default for Tracker {
    fn default() -> Self {
        Self::new()
    }
}

impl Tracker {
    /// No check yet: `unknown`.
    pub fn new() -> Self {
        Self {
            state: State::Unknown,
            since: None,
            checked_at: None,
            latency_ms: None,
            window: VecDeque::with_capacity(WINDOW),
            fails: 0,
            oks: 0,
            reason: None,
        }
    }

    /// The state after the last check (never "stale"; see [`Tracker::view`]).
    pub fn state(&self) -> State {
        self.state
    }

    /// Median of the last 3 successful latencies. With two, the lower one,
    /// so that a single spike is ignored from the second check on.
    pub fn median(&self) -> Option<u32> {
        let mut v: Vec<u32> = self.window.iter().copied().collect();
        v.sort_unstable();
        match v.len() {
            2 => v.first().copied(),
            n => v.get(n / 2).copied(),
        }
    }

    /// Records a finished check at `at`.
    pub fn record(&mut self, outcome: Outcome, at: Timestamp, slow_ms: u32) {
        self.checked_at = Some(at);
        match outcome {
            Outcome::Ok { latency_ms } => {
                self.fails = 0;
                self.oks = self.oks.saturating_add(1);
                self.latency_ms = Some(latency_ms);
                if self.window.len() == WINDOW {
                    self.window.pop_front();
                }
                self.window.push_back(latency_ms);
                let speed = self.speed(slow_ms);
                match self.state {
                    State::Down if self.oks < 2 => {}
                    _ => self.set(speed, at),
                }
            }
            Outcome::Fail { reason } => {
                self.oks = 0;
                self.fails = self.fails.saturating_add(1);
                self.latency_ms = None;
                match self.state {
                    State::Up | State::Slow if self.fails < 2 => {}
                    _ => {
                        if self.state != State::Down {
                            self.window.clear();
                        }
                        self.reason = Some(reason);
                        self.set(State::Down, at);
                    }
                }
            }
        }
    }

    /// Up or slow from the median, with the 80 % recovery band.
    fn speed(&self, slow_ms: u32) -> State {
        let Some(median) = self.median().filter(|_| slow_ms > 0) else {
            return State::Up;
        };
        if median >= slow_ms {
            State::Slow
        } else if u64::from(median) * 10 < u64::from(slow_ms) * 8 {
            State::Up
        } else if self.state == State::Slow {
            State::Slow
        } else {
            State::Up
        }
    }

    fn set(&mut self, state: State, at: Timestamp) {
        if state != self.state {
            self.state = state;
            self.since = Some(at);
        }
        if state != State::Down {
            self.reason = None;
        }
    }

    /// Wait before the next check: 10 s to confirm a change, else `interval`.
    pub fn next_delay(&self, interval: Duration) -> Duration {
        let confirming = match self.state {
            State::Up | State::Slow => self.fails == 1,
            State::Down => self.oks == 1,
            State::Unknown => false,
        };
        if confirming {
            CONFIRM_AFTER.min(interval)
        } else {
            interval
        }
    }

    /// The public view at `now`; `unknown` + `stale` when the last check
    /// ended more than `stale_after` ago.
    pub fn view(&self, id: &str, now: Timestamp, stale_after: Duration) -> ServiceView {
        let age = self.checked_at.map(|at| seconds_between(at, now).max(0));
        let stale = age.is_some_and(|a| a as u64 > stale_after.as_secs());
        let state = if stale { State::Unknown } else { self.state };
        let live_latency =
            |v: Option<u32>| v.filter(|_| state == State::Up || state == State::Slow);
        ServiceView {
            id: id.to_owned(),
            state,
            reason: if state == State::Down {
                self.reason
            } else {
                None
            },
            since: self.since.map(rfc3339),
            checked_at: self.checked_at.map(rfc3339),
            age_s: age,
            latency_ms: live_latency(self.latency_ms),
            latency_median_ms: live_latency(self.median()),
            stale,
            last_state: if stale { Some(self.state) } else { None },
        }
    }
}

/// One service in `/api/status`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ServiceView {
    pub id: String,
    pub state: State,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
    pub since: Option<String>,
    pub checked_at: Option<String>,
    pub age_s: Option<i64>,
    pub latency_ms: Option<u32>,
    pub latency_median_ms: Option<u32>,
    pub stale: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_state: Option<State>,
}

/// `checker` in `/api/status`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CheckerView {
    /// `ok`, `starting` (a service has no first result yet) or `stale`
    /// (every service is stale).
    pub state: &'static str,
    pub interval_s: u64,
    pub stale_after_s: u64,
}

/// `summary` in `/api/status`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SummaryView {
    pub total: usize,
    pub up: usize,
    pub slow: usize,
    pub down: usize,
    pub unknown: usize,
}

/// The whole `/api/status` answer (RQ-08).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StatusView {
    pub schema: u32,
    pub generated_at: String,
    pub checker: CheckerView,
    pub summary: SummaryView,
    pub services: Vec<ServiceView>,
}

impl StatusView {
    /// The view of a service by id.
    pub fn service(&self, id: &str) -> Option<&ServiceView> {
        self.services.iter().find(|s| s.id == id)
    }
}

struct Entry {
    target: Target,
    tracker: Mutex<Tracker>,
}

struct Inner {
    clock: SharedClock,
    http: Http,
    entries: RwLock<Vec<Arc<Entry>>>,
    /// The `[health]` interval, for `checker.interval_s`.
    interval: RwLock<Duration>,
    /// Counts recorded checks and target changes: see [`Health::changes`].
    changes: Arc<AtomicU64>,
}

/// The checker: owns the trackers; the scheduler runs as a [`Hub`] task.
/// Cheap to clone.
#[derive(Clone)]
pub struct Health {
    inner: Arc<Inner>,
}

impl std::fmt::Debug for Health {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Health").finish_non_exhaustive()
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Health {
    /// A checker with no services; [`Health::apply`] gives it the targets.
    pub fn new(clock: SharedClock, http: Http) -> Self {
        Self {
            inner: Arc::new(Inner {
                clock,
                http,
                entries: RwLock::new(Vec::new()),
                interval: RwLock::new(Duration::from_secs(60)),
                changes: Arc::new(AtomicU64::new(0)),
            }),
        }
    }

    /// Sets the targets (start and every config reload) and restarts the
    /// scheduler in `hub`. A target whose settings did not change keeps its
    /// state; `skip` names targets that are never checked (test hooks only).
    pub fn apply(&self, hub: &Hub, targets: Vec<Target>, interval: Duration, skip: &[String]) {
        let entries = self.set_targets(targets, interval);
        let scheduled: Vec<Arc<Entry>> = entries
            .into_iter()
            .filter(|e| !skip.contains(&e.target.id))
            .collect();
        self.inner.changes.fetch_add(1, Ordering::SeqCst);
        hub.spawn_task(
            TASK,
            schedule(
                scheduled,
                self.inner.clock.clone(),
                self.inner.http.clone(),
                self.inner.changes.clone(),
            ),
        );
    }

    /// A number that grows each time the status may have changed (a check
    /// recorded, new targets); see [`crate::hub::Hub::changes`].
    pub fn changes(&self) -> u64 {
        self.inner.changes.load(Ordering::SeqCst)
    }

    fn set_targets(&self, targets: Vec<Target>, interval: Duration) -> Vec<Arc<Entry>> {
        let mut entries = self
            .inner
            .entries
            .write()
            .unwrap_or_else(|e| e.into_inner());
        let next: Vec<Arc<Entry>> = targets
            .into_iter()
            .map(|target| {
                entries
                    .iter()
                    .find(|e| e.target == target)
                    .cloned()
                    .unwrap_or_else(|| {
                        Arc::new(Entry {
                            target,
                            tracker: Mutex::new(Tracker::new()),
                        })
                    })
            })
            .collect();
        *entries = next.clone();
        *self
            .inner
            .interval
            .write()
            .unwrap_or_else(|e| e.into_inner()) = interval;
        next
    }

    /// Records an outcome as if a check of `id` had just finished (tests and
    /// fixtures). Returns `false` for an unknown id.
    pub fn record(&self, id: &str, outcome: Outcome) -> bool {
        let entries = self.inner.entries.read().unwrap_or_else(|e| e.into_inner());
        match entries.iter().find(|e| e.target.id == id) {
            Some(entry) => {
                let now = self.inner.clock.now();
                lock(&entry.tracker).record(outcome, now, entry.target.slow_ms);
                self.inner.changes.fetch_add(1, Ordering::SeqCst);
                true
            }
            None => false,
        }
    }

    /// `/api/status` now.
    pub fn status(&self) -> StatusView {
        let now = self.inner.clock.now();
        let entries = self.inner.entries.read().unwrap_or_else(|e| e.into_inner());
        let interval = *self
            .inner
            .interval
            .read()
            .unwrap_or_else(|e| e.into_inner());
        let services: Vec<ServiceView> = entries
            .iter()
            .map(|e| lock(&e.tracker).view(&e.target.id, now, e.target.stale_after()))
            .collect();
        let count = |state| services.iter().filter(|s| s.state == state).count();
        let summary = SummaryView {
            total: services.len(),
            up: count(State::Up),
            slow: count(State::Slow),
            down: count(State::Down),
            unknown: count(State::Unknown),
        };
        let checker = if !services.is_empty() && services.iter().all(|s| s.stale) {
            "stale"
        } else if services.iter().any(|s| s.checked_at.is_none()) {
            "starting"
        } else {
            "ok"
        };
        StatusView {
            schema: 1,
            generated_at: rfc3339(now),
            checker: CheckerView {
                state: checker,
                interval_s: interval.as_secs(),
                stale_after_s: scale(interval, 5, 2).as_secs(),
            },
            summary,
            services,
        }
    }
}

/// One GET of a target: no redirect followed, 64 KiB read and dropped.
pub async fn check(http: &Http, target: &Target) -> Outcome {
    let request = Request::get(&target.url)
        .local(target.local)
        .timeout(target.timeout)
        .body(BodyLimit::Discard(BODY_LIMIT));
    match http.send(request).await {
        Ok(resp) if target.accepts(resp.status) => Outcome::Ok {
            latency_ms: u32::try_from(resp.latency.as_millis()).unwrap_or(u32::MAX),
        },
        Ok(_) => Outcome::Fail { reason: "status" },
        Err(e) => Outcome::Fail {
            reason: e.kind().health_reason(),
        },
    }
}

/// A deterministic spread in `[-10 %, +10 %]` of `d` for a service and round
/// (no random number crate; the spread only has to differ between services).
fn jitter(d: Duration, id: &str, round: u64) -> Duration {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in id.bytes().chain(round.to_le_bytes()) {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    let permille = (h % 201) as i64; // 0..=200
    let permille = permille.saturating_sub(100); // -100..=100 → ±10 %
    let ms = i64::try_from(d.as_millis()).unwrap_or(i64::MAX);
    let spread = ms.saturating_mul(permille) / 1000;
    Duration::from_millis(u64::try_from(ms.saturating_add(spread)).unwrap_or(0))
}

async fn schedule(
    entries: Vec<Arc<Entry>>,
    clock: SharedClock,
    http: Http,
    changes: Arc<AtomicU64>,
) {
    let limit = Arc::new(Semaphore::new(PARALLEL));
    let n = entries.len().max(1) as u32;
    let mut set = JoinSet::new();
    for (i, entry) in entries.into_iter().enumerate() {
        let i = i as u32;
        // First round within 5 s of start; after it each service moves to
        // its own slot of the interval, so checks never come in a burst.
        let first = scale(FIRST_ROUND, i, n);
        let phase = scale(entry.target.interval, i, n).saturating_sub(first);
        set.spawn(service_loop(
            entry,
            first,
            phase,
            clock.clone(),
            http.clone(),
            limit.clone(),
            changes.clone(),
        ));
    }
    while set.join_next().await.is_some() {}
}

async fn service_loop(
    entry: Arc<Entry>,
    first: Duration,
    phase: Duration,
    clock: SharedClock,
    http: Http,
    limit: Arc<Semaphore>,
    changes: Arc<AtomicU64>,
) {
    clock.sleep(first).await;
    let mut round: u64 = 0;
    loop {
        let outcome = {
            let _permit = limit.acquire().await;
            check(&http, &entry.target).await
        };
        let now = clock.now();
        let delay = {
            let mut tracker = lock(&entry.tracker);
            tracker.record(outcome, now, entry.target.slow_ms);
            tracker.next_delay(entry.target.interval)
        };
        changes.fetch_add(1, Ordering::SeqCst);
        let mut wait = jitter(delay, &entry.target.id, round);
        if round == 0 && delay == entry.target.interval {
            wait = wait.saturating_add(phase);
        }
        round = round.wrapping_add(1);
        clock.sleep(wait).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t0() -> Timestamp {
        "2026-12-17T07:00:00Z".parse().unwrap()
    }

    fn at(secs: i64) -> Timestamp {
        t0() + jiff::SignedDuration::from_secs(secs)
    }

    const OK_FAST: Outcome = Outcome::Ok { latency_ms: 120 };
    const FAIL: Outcome = Outcome::Fail { reason: "timeout" };

    fn ok(ms: u32) -> Outcome {
        Outcome::Ok { latency_ms: ms }
    }

    #[test]
    fn first_result_sets_the_state_directly() {
        let mut t = Tracker::new();
        assert_eq!(t.state(), State::Unknown);
        t.record(FAIL, at(0), 1000);
        assert_eq!(t.state(), State::Down);
        let mut t = Tracker::new();
        t.record(ok(1500), at(0), 1000);
        assert_eq!(t.state(), State::Slow);
        let mut t = Tracker::new();
        t.record(OK_FAST, at(0), 1000);
        assert_eq!(t.state(), State::Up);
    }

    #[test]
    fn one_failure_keeps_up_two_in_a_row_turn_down() {
        let mut t = Tracker::new();
        t.record(OK_FAST, at(0), 1000);
        t.record(FAIL, at(60), 1000);
        assert_eq!(
            t.state(),
            State::Up,
            "one lost check never turns a card red"
        );
        assert_eq!(t.next_delay(Duration::from_secs(60)), CONFIRM_AFTER);
        t.record(OK_FAST, at(70), 1000);
        assert_eq!(t.state(), State::Up);
        assert_eq!(
            t.next_delay(Duration::from_secs(60)),
            Duration::from_secs(60)
        );
        t.record(FAIL, at(130), 1000);
        t.record(FAIL, at(140), 1000);
        assert_eq!(t.state(), State::Down);
        let v = t.view("x", at(141), Duration::from_secs(150));
        assert_eq!(v.reason, Some("timeout"));
        assert_eq!(v.since.as_deref(), Some("2026-12-17T07:02:20Z"));
        assert_eq!(v.latency_ms, None);
    }

    #[test]
    fn down_recovers_after_two_successes_ten_seconds_apart() {
        let mut t = Tracker::new();
        t.record(FAIL, at(0), 1000);
        t.record(OK_FAST, at(60), 1000);
        assert_eq!(t.state(), State::Down, "a flapping app stays red");
        assert_eq!(t.next_delay(Duration::from_secs(60)), CONFIRM_AFTER);
        t.record(FAIL, at(70), 1000);
        assert_eq!(t.state(), State::Down);
        assert_eq!(
            t.next_delay(Duration::from_secs(60)),
            Duration::from_secs(60)
        );
        t.record(OK_FAST, at(130), 1000);
        t.record(OK_FAST, at(140), 1000);
        assert_eq!(t.state(), State::Up);
        assert_eq!(t.view("x", at(140), Duration::from_secs(150)).reason, None);
    }

    #[test]
    fn slow_uses_the_median_of_three_with_a_recovery_band() {
        let mut t = Tracker::new();
        t.record(ok(200), at(0), 1000);
        t.record(ok(3000), at(60), 1000);
        assert_eq!(
            t.state(),
            State::Up,
            "with two samples one spike is ignored"
        );
        let mut t = Tracker::new();
        for (i, ms) in [200, 220, 3000].into_iter().enumerate() {
            t.record(ok(ms), at(i as i64 * 60), 1000);
        }
        assert_eq!(t.state(), State::Up, "one spike in three is ignored");
        t.record(ok(1200), at(180), 1000); // window 220, 3000, 1200 → 1200
        assert_eq!(t.state(), State::Slow);
        t.record(ok(900), at(240), 1000); // window 3000, 1200, 900 → 1200
        t.record(ok(900), at(300), 1000); // window 1200, 900, 900 → 900
        assert_eq!(t.state(), State::Slow, "900 ms is inside the 800–1000 band");
        t.record(ok(700), at(360), 1000); // window 900, 900, 700 → 900
        assert_eq!(t.state(), State::Slow);
        t.record(ok(700), at(420), 1000); // window 900, 700, 700 → 700
        assert_eq!(t.state(), State::Up);
        assert_eq!(t.median(), Some(700));
    }

    #[test]
    fn slow_off_when_threshold_is_zero() {
        let mut t = Tracker::new();
        t.record(ok(9000), at(0), 0);
        assert_eq!(t.state(), State::Up);
    }

    #[test]
    fn a_stale_check_reads_unknown_with_its_last_state() {
        let mut t = Tracker::new();
        t.record(OK_FAST, at(0), 1000);
        let stale_after = Duration::from_secs(150);
        let fresh = t.view("films", at(150), stale_after);
        assert_eq!(
            (fresh.state, fresh.stale, fresh.last_state),
            (State::Up, false, None)
        );
        let old = t.view("films", at(151), stale_after);
        assert_eq!(old.state, State::Unknown);
        assert!(old.stale);
        assert_eq!(old.last_state, Some(State::Up));
        assert_eq!(old.latency_ms, None);
        assert_eq!(old.age_s, Some(151));
    }

    #[test]
    fn view_serialises_like_rq08() {
        let mut t = Tracker::new();
        t.record(FAIL, at(0), 1000);
        let v = t.view("law", at(17), Duration::from_secs(150));
        let json = serde_json::to_value(&v).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "id": "law", "state": "down", "reason": "timeout",
                "since": "2026-12-17T07:00:00Z", "checked_at": "2026-12-17T07:00:00Z",
                "age_s": 17, "latency_ms": null, "latency_median_ms": null, "stale": false
            })
        );
        let never = Tracker::new().view("plans", at(0), Duration::from_secs(150));
        let json = serde_json::to_value(&never).unwrap();
        assert_eq!(json["state"], "unknown");
        assert_eq!(json["checked_at"], serde_json::Value::Null);
        assert!(json.get("last_state").is_none());
    }

    #[test]
    fn default_expectation_accepts_login_doors() {
        let t = Target {
            id: "x".into(),
            url: "https://example.org/".into(),
            expect: None,
            interval: Duration::from_secs(60),
            timeout: Duration::from_secs(5),
            slow_ms: 1000,
            local: false,
        };
        for s in [200, 204, 302, 399, 401, 403] {
            assert!(t.accepts(s), "{s}");
        }
        for s in [400, 404, 500, 503] {
            assert!(!t.accepts(s), "{s}");
        }
        let strict = Target {
            expect: Some(vec![200]),
            ..t
        };
        assert!(strict.accepts(200));
        assert!(!strict.accepts(302));
    }

    #[test]
    fn jitter_stays_within_ten_percent() {
        let d = Duration::from_secs(60);
        for round in 0..50 {
            let j = jitter(d, "films", round);
            assert!(
                j >= Duration::from_secs(54) && j <= Duration::from_secs(66),
                "{j:?}"
            );
        }
        assert_ne!(jitter(d, "films", 1), jitter(d, "music", 1));
    }
}
