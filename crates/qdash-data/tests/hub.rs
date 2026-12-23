//! The state table of ARCHITECTURE-D0 § 4.2 driven through the hub with a
//! fake clock and scripted sources; the disk copy across a restart. No network.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use qdash_data::clock::{Clock, FakeClock, Zone, add};
use qdash_data::http::{ErrorKind, FetchError, Http, HttpOptions};
use qdash_data::hub::{Hub, SlotHandle};
use qdash_data::source::{FetchCx, Fetched, Held, Policy, Source, State, Update, state_at};
use qdash_data::store::Store;
use serde::{Deserialize, Serialize};

const MIN: u64 = 60;

fn ts(s: &str) -> Timestamp {
    s.parse().unwrap()
}

fn mins(n: u64) -> Duration {
    Duration::from_secs(n * MIN)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Items {
    items: Vec<String>,
}

fn items(n: usize) -> Items {
    Items {
        items: (0..n).map(|i| format!("item {i}")).collect(),
    }
}

/// What the next attempt answers.
enum Step {
    /// A value whose `as_of` is this many minutes before the clock.
    ValueAged(u64, Items),
    /// A value with an explicit `as_of` and optional `expires_at`.
    ValueAt(Timestamp, Option<Timestamp>, Items),
    Fail(ErrorKind),
    NotModified,
    /// Never answers (the fetch limit ends it).
    Hang,
    /// A value read now, and how each upstream answered.
    Parts(Vec<(&'static str, Option<ErrorKind>)>, Items),
    /// The adapter panics (a parser bug met by odd bytes).
    Panic,
}

#[derive(Clone)]
struct Scripted {
    id: &'static str,
    policy: Policy,
    steps: Arc<Mutex<VecDeque<Step>>>,
    calls: Arc<AtomicUsize>,
}

impl Scripted {
    fn new(id: &'static str, policy: Policy, steps: Vec<Step>) -> Self {
        Self {
            id,
            policy,
            steps: Arc::new(Mutex::new(steps.into())),
            calls: Arc::new(AtomicUsize::new(0)),
        }
    }

    fn push(&self, step: Step) {
        self.steps.lock().unwrap().push_back(step);
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl Source for Scripted {
    type Value = Items;

    fn id(&self) -> &'static str {
        self.id
    }

    fn policy(&self) -> Policy {
        self.policy.clone()
    }

    async fn fetch(&self, cx: &FetchCx<Items>) -> Result<Update<Items>, FetchError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let step = self.steps.lock().unwrap().pop_front();
        match step {
            Some(Step::ValueAged(age, v)) => {
                let as_of = cx.now().checked_sub(mins(age)).unwrap();
                Ok(Update::New(Fetched::new(v, as_of)))
            }
            Some(Step::ValueAt(as_of, expires, v)) => {
                let f = Fetched::new(v, as_of);
                Ok(Update::New(match expires {
                    Some(e) => f.expires_at(e),
                    None => f,
                }))
            }
            Some(Step::NotModified) => Ok(Update::NotModified),
            Some(Step::Hang) => std::future::pending().await,
            Some(Step::Panic) => panic!("scripted panic in {}", self.id),
            Some(Step::Parts(answers, v)) => {
                for (name, error) in answers {
                    let answer = match error {
                        Some(kind) => Err(FetchError::new(kind, "scripted failure")),
                        None => Ok(String::new()),
                    };
                    cx.parts.report(name, answer);
                }
                Ok(Update::New(Fetched::new(v, cx.now())))
            }
            Some(Step::Fail(kind)) => Err(FetchError::new(kind, "scripted failure")),
            None => Err(FetchError::new(ErrorKind::Connect, "script is empty")),
        }
    }

    fn is_empty(&self, v: &Items) -> bool {
        v.items.is_empty()
    }

    fn same(&self, old: &Items, new: &Items) -> bool {
        old == new
    }
}

/// Weather-like numbers: refresh 10 min, stale after 60 min, expired after 6 h.
fn weather() -> Policy {
    Policy::new(mins(10))
        .stale_after(mins(60))
        .expire_after(mins(360))
}

struct Rig {
    clock: Arc<FakeClock>,
    hub: Hub,
}

fn rig(store: Store) -> Rig {
    let clock = FakeClock::new(ts("2026-12-17T05:00:00Z"));
    let http = Http::with_roots(HttpOptions::default(), rustls::RootCertStore::empty());
    let hub = Hub::new(clock.clone(), http, store, Zone::VIETNAM);
    Rig { clock, hub }
}

impl Rig {
    /// Waits until the source made `calls` attempts and its job is asleep.
    async fn settle(&self, src: &Scripted, calls: usize) {
        for _ in 0..2000 {
            if src.calls() >= calls && self.clock.sleepers() >= 1 {
                // Let the job finish recording before it sleeps.
                tokio::task::yield_now().await;
                if self.clock.sleepers() >= 1 {
                    return;
                }
            }
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        panic!(
            "source did not settle: {} calls, {} sleepers",
            src.calls(),
            self.clock.sleepers()
        );
    }

    /// Advances the clock and waits for the attempt it triggers.
    async fn tick(&self, src: &Scripted, d: Duration) {
        let before = src.calls();
        self.clock.advance(d);
        self.settle(src, before + 1).await;
    }
}

fn state<V: Serialize>(h: &SlotHandle<V>) -> State {
    h.snapshot().state
}

#[tokio::test]
async fn state_table_pending_fresh_stale_expired_with_errors_kept_apart() {
    let r = rig(Store::in_memory());
    let src = Scripted::new("weather", weather(), vec![Step::ValueAged(5, items(3))]);
    let h = r.hub.run(src.clone(), "v1");

    // pending: no value, first attempt not finished (page: loading).
    assert_eq!(state(&h), State::Pending);
    assert!(h.snapshot().value.is_none());

    // fresh: age 5 min ≤ 60 min (page: ok).
    r.settle(&src, 1).await;
    let s = h.snapshot();
    assert_eq!(s.state, State::Fresh);
    assert_eq!(s.age_s, Some(300));
    assert_eq!(s.error, None);
    assert_eq!(s.value.as_ref().unwrap().value, items(3));

    // A failed attempt changes no state by itself; it only sets `error`.
    src.push(Step::Fail(ErrorKind::Timeout));
    r.tick(&src, mins(10)).await;
    let s = h.snapshot();
    assert_eq!((s.state, s.error), (State::Fresh, Some(ErrorKind::Timeout)));
    assert_eq!(s.age_s, Some(15 * 60));

    // stale: age 61 min > 60 min; value still shown with its age.
    src.push(Step::Fail(ErrorKind::Http));
    r.tick(&src, mins(46)).await;
    let s = h.snapshot();
    assert_eq!(s.state, State::Stale);
    assert!(s.value.is_some());
    assert_eq!(s.age_s, Some(61 * 60));
    assert_eq!(s.error, Some(ErrorKind::Http));

    // expired: age > 6 h; value withheld (page: error).
    src.push(Step::Fail(ErrorKind::Parse));
    r.tick(&src, mins(300)).await;
    let s = h.snapshot();
    assert_eq!(s.state, State::Expired);
    assert!(s.value.is_none());
    let env = serde_json::to_value(h.envelope()).unwrap();
    assert_eq!(env["state"], "expired");
    assert_eq!(env["value"], serde_json::Value::Null);
    assert_eq!(env["error"], "parse");
    assert_eq!(env["stale_after_s"], 3600);
    assert_eq!(env["expire_after_s"], 21600);

    // A good value brings it back to fresh and clears the error (third
    // failure in a row: the retry comes after 5 min).
    src.push(Step::ValueAged(0, items(2)));
    r.tick(&src, mins(5)).await;
    let s = h.snapshot();
    assert_eq!((s.state, s.error), (State::Fresh, None));
    let env = serde_json::to_value(h.envelope()).unwrap();
    assert!(env.get("error").is_none(), "no error key after a success");
    assert_eq!(env["value"]["items"][1], "item 1");
    assert_eq!(env["age_s"], 0);
}

#[tokio::test]
async fn empty_when_never_loaded_and_when_legitimately_empty() {
    let r = rig(Store::in_memory());
    let never = Scripted::new("news", weather(), vec![Step::Fail(ErrorKind::Connect)]);
    let h = r.hub.run(never.clone(), "v1");
    assert_eq!(state(&h), State::Pending);
    r.settle(&never, 1).await;
    let s = h.snapshot();
    assert_eq!((s.state, s.error), (State::Empty, Some(ErrorKind::Connect)));
    assert!(s.value.is_none() && s.age_s.is_none());

    let none = Scripted::new("holidays", weather(), vec![Step::ValueAged(1, items(0))]);
    let h = r.hub.run(none.clone(), "v1");
    r.settle(&none, 1).await;
    let s = h.snapshot();
    assert_eq!(s.state, State::Empty);
    assert!(s.value.is_some(), "a valid empty list is still a value");
}

#[tokio::test]
async fn retries_follow_1_2_5_10_minutes() {
    let r = rig(Store::in_memory());
    let src = Scripted::new("weather", weather(), vec![]);
    let _h = r.hub.run(src.clone(), "v1");
    r.settle(&src, 1).await; // failure 1 → retry after 1 min
    for (wait, label) in [
        (1, "after 1"),
        (2, "after 2"),
        (5, "after 5"),
        (10, "after 10"),
    ] {
        let before = src.calls();
        r.clock.advance(mins(wait) - Duration::from_secs(1));
        tokio::time::sleep(Duration::from_millis(5)).await;
        assert_eq!(src.calls(), before, "{label}: too early");
        r.tick(&src, Duration::from_secs(1)).await;
    }
}

#[tokio::test]
async fn almanac_expires_at_local_midnight_and_refetches_at_00_00_05() {
    let r = rig(Store::in_memory());
    let policy = Policy::for_source("almanac").unwrap();
    // 23:30 local (16:30 UTC); the value is good until 17:00 UTC.
    r.clock.advance(Duration::from_secs(11 * 3600 + 30 * 60));
    let now = r.clock.now();
    let midnight = Zone::VIETNAM.next_midnight(now);
    let src = Scripted::new(
        "almanac",
        policy,
        vec![Step::ValueAt(now, Some(midnight), items(1))],
    );
    let h = r.hub.run(src.clone(), "v1");
    r.settle(&src, 1).await;
    assert_eq!(state(&h), State::Fresh);
    // 00:00:05 local is sooner than the hourly refresh.
    src.push(Step::Fail(ErrorKind::Http));
    r.tick(&src, mins(30) + Duration::from_secs(5)).await;
    let s = h.snapshot();
    assert_eq!(
        s.state,
        State::Expired,
        "yesterday's almanac is never today's"
    );
    assert!(s.value.is_none());
}

#[tokio::test]
async fn future_and_older_answers_keep_the_held_value() {
    let r = rig(Store::in_memory());
    let now = r.clock.now();
    let src = Scripted::new(
        "weather",
        weather(),
        vec![
            Step::ValueAt(now, None, items(3)),
            // 6 minutes ahead: a failed update.
            Step::ValueAt(add(now, mins(16)), None, items(9)),
        ],
    );
    let h = r.hub.run(src.clone(), "v1");
    r.settle(&src, 1).await;
    r.tick(&src, mins(10)).await;
    let s = h.snapshot();
    assert_eq!(s.error, Some(ErrorKind::Invalid));
    assert_eq!(s.value.unwrap().value, items(3));

    // An older copy (edge cache): checked, no error, the newer value stays.
    src.push(Step::ValueAt(
        now.checked_sub(mins(30)).unwrap(),
        None,
        items(1),
    ));
    r.tick(&src, mins(1)).await;
    let s = h.snapshot();
    assert_eq!(s.error, None);
    assert_eq!(s.value.unwrap().value, items(3));

    // 304: checked, nothing changes.
    src.push(Step::NotModified);
    r.tick(&src, mins(10)).await;
    let s = h.snapshot();
    assert_eq!((s.state, s.error), (State::Fresh, None));
    assert_eq!(s.checked_at, Some(r.clock.now()));
}

/// The host's clock ran a day ahead for a while (a dead battery, a wrong
/// NTP answer), then came back: the copy of that time is replaced at once.
#[tokio::test]
async fn a_held_value_from_the_future_gives_way() {
    let tmp = TempDir::new("future");
    let file = tmp.path().join("cache/weather.json");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(
        &file,
        br#"{"schema":1,"id":"weather","as_of":"2026-12-18T05:00:00Z","saved_at":"2026-12-18T05:00:00Z","value":{"items":["old"]}}"#,
    )
    .unwrap();
    let r = rig(Store::new(tmp.path()));
    let src = Scripted::new("weather", weather(), vec![Step::ValueAged(0, items(3))]);
    let h = r.hub.run(src.clone(), "v1");
    r.settle(&src, 1).await;
    let s = h.snapshot();
    assert_eq!(s.as_of, Some(r.clock.now()));
    assert_eq!(s.value.unwrap().value, items(3));
}

#[tokio::test]
async fn a_hanging_fetch_ends_at_the_fetch_limit() {
    let r = rig(Store::in_memory());
    let src = Scripted::new("news", weather(), vec![Step::Hang]);
    let h = r.hub.run(src.clone(), "v1");
    for _ in 0..100 {
        if src.calls() == 1 && r.clock.sleepers() == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    r.clock.advance(Duration::from_secs(30));
    for _ in 0..1000 {
        if h.snapshot().error.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    // The timeout was recorded as a failed attempt.
    assert_eq!(h.snapshot().error, Some(ErrorKind::Timeout));
    assert_eq!(h.snapshot().state, State::Empty);
}

#[tokio::test]
async fn a_panicking_fetch_is_a_failed_attempt_and_the_job_lives_on() {
    // R1-21 M1: a panic used to end the job for good, with no log line and
    // the envelope stuck on `pending`.
    let r = rig(Store::in_memory());
    let src = Scripted::new("weather", weather(), vec![Step::Panic, Step::Panic]);
    let h = r.hub.run(src.clone(), "v1");
    r.settle(&src, 1).await;
    let s = h.snapshot();
    assert_eq!((s.state, s.error), (State::Empty, Some(ErrorKind::Parse)));
    assert!(s.checked_at.is_some(), "the attempt is recorded");
    assert_eq!(
        r.hub.generation("weather"),
        Some(1),
        "same job, not restarted"
    );

    // Retries follow the usual steps (1 min, then 2 min), and a good answer
    // after the panics is taken.
    r.tick(&src, mins(1)).await;
    assert_eq!(h.snapshot().error, Some(ErrorKind::Parse));
    src.push(Step::ValueAged(0, items(2)));
    r.tick(&src, mins(2)).await;
    let s = h.snapshot();
    assert_eq!((s.state, s.error), (State::Fresh, None));
    assert_eq!(src.calls(), 3);
}

#[tokio::test]
async fn run_keeps_unchanged_jobs_restarts_changed_ones_and_retain_stops() {
    let r = rig(Store::in_memory());
    let src = Scripted::new("weather", weather(), vec![Step::ValueAged(0, items(3))]);
    let h1 = r.hub.run(src.clone(), "https://a");
    r.settle(&src, 1).await;
    // Same fingerprint: nothing restarts, no new attempt.
    let h2 = r.hub.run(src.clone(), "https://a");
    tokio::time::sleep(Duration::from_millis(5)).await;
    assert_eq!(src.calls(), 1);
    assert_eq!(h2.snapshot().value.unwrap().value, items(3));
    // Changed settings: a new attempt at once, the held value survives.
    let changed = Scripted::new("weather", weather().stale_after(mins(30)), vec![]);
    let h3 = r.hub.run(changed.clone(), "https://b");
    r.settle(&changed, 1).await;
    let s = h3.snapshot();
    assert_eq!(s.value.unwrap().value, items(3));
    assert_eq!(s.policy.stale_after, Some(mins(30)));
    assert_eq!(
        h1.snapshot().policy.stale_after,
        Some(mins(30)),
        "same slot"
    );
    assert_eq!(r.hub.ids(), vec!["weather"]);
    assert!(r.hub.envelope("weather").is_some());
    r.hub.retain(&[]);
    assert!(r.hub.ids().is_empty());
    assert!(r.hub.envelope("weather").is_none());
}

#[test]
fn state_at_boundaries() {
    let p = weather();
    let now = ts("2026-12-17T12:00:00Z");
    let held = |age_min: u64, empty| {
        Some(Held {
            as_of: now.checked_sub(mins(age_min)).unwrap(),
            expires_at: None,
            empty,
        })
    };
    assert_eq!(state_at(&p, None, false, now), State::Pending);
    assert_eq!(state_at(&p, None, true, now), State::Empty);
    assert_eq!(state_at(&p, held(60, false), true, now), State::Fresh);
    assert_eq!(state_at(&p, held(61, false), true, now), State::Stale);
    assert_eq!(state_at(&p, held(360, false), true, now), State::Stale);
    assert_eq!(state_at(&p, held(361, false), true, now), State::Expired);
    assert_eq!(state_at(&p, held(1, true), true, now), State::Empty);
    assert_eq!(state_at(&p, held(61, true), true, now), State::Stale);
    // A value loaded from disk before any attempt is judged by its age.
    assert_eq!(state_at(&p, held(1, false), false, now), State::Fresh);
    // No age limits (holidays): never stale by age.
    let h = Policy::for_source("holidays").unwrap();
    assert_eq!(state_at(&h, held(100_000, false), true, now), State::Fresh);
    // `expires_at` wins over age.
    let at = Some(Held {
        as_of: now,
        expires_at: Some(now),
        empty: false,
    });
    assert_eq!(state_at(&p, at, true, now), State::Expired);
}

// --- disk copy ---------------------------------------------------------

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "qdash-data-{name}-{}-{}",
            std::process::id(),
            Timestamp::now().as_nanosecond()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

async fn wait_for_file(path: &Path) {
    for _ in 0..2000 {
        if path.exists() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    panic!("{} was not written", path.display());
}

#[tokio::test]
async fn disk_copy_survives_a_restart() {
    let tmp = TempDir::new("restart");
    let file = tmp.path().join("cache/weather.json");
    {
        let r = rig(Store::new(tmp.path()));
        let src = Scripted::new("weather", weather(), vec![Step::ValueAged(5, items(4))]);
        let h = r.hub.run(src.clone(), "v1");
        r.settle(&src, 1).await;
        wait_for_file(&file).await;
        assert_eq!(state(&h), State::Fresh);
        r.hub.shutdown();
    }
    assert!(!tmp.path().join("cache/weather.json.tmp").exists());
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!(saved["schema"], 1);
    assert_eq!(saved["id"], "weather");
    assert_eq!(saved["value"]["items"][3], "item 3");

    // A new process: the upstream is down, the page is not blank.
    let r = rig(Store::new(tmp.path()));
    let src = Scripted::new("weather", weather(), vec![Step::Hang]);
    let h = r.hub.run(src.clone(), "v1");
    let s = h.snapshot();
    assert_eq!(s.state, State::Fresh, "judged by the saved as_of");
    assert_eq!(s.age_s, Some(300));
    assert_eq!(s.value.unwrap().value, items(4));
    // And it keeps ageing with no successful fetch.
    r.clock.advance(mins(56));
    assert_eq!(state(&h), State::Stale);
}

#[tokio::test]
async fn an_unchanged_value_is_written_once_an_hour() {
    let tmp = TempDir::new("resave");
    let file = tmp.path().join("cache/weather.json");
    let saved_at = || {
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        v["saved_at"].as_str().unwrap().to_owned()
    };
    let r = rig(Store::new(tmp.path()));
    let src = Scripted::new("weather", weather(), vec![Step::ValueAged(0, items(4))]);
    let h = r.hub.run(src.clone(), "v1");
    r.settle(&src, 1).await;
    wait_for_file(&file).await;
    let first = saved_at();
    // Same content, a later time: the page sees it, the disk does not.
    src.push(Step::ValueAged(0, items(4)));
    r.tick(&src, mins(10)).await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(h.snapshot().as_of, Some(r.clock.now()));
    assert_eq!(saved_at(), first);
    // Other content is written at once, unchanged content after an hour.
    for (wait, n) in [(10, 5), (60, 5)] {
        src.push(Step::ValueAged(0, items(n)));
        r.tick(&src, mins(wait)).await;
        let now = r.clock.now().to_string();
        for _ in 0..2000 {
            if saved_at() == now {
                break;
            }
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        assert_eq!(saved_at(), now, "after {wait} min");
    }
}

#[tokio::test]
async fn the_status_names_each_upstream_and_no_value() {
    let r = rig(Store::in_memory());
    let src = Scripted::new(
        "weather",
        weather(),
        vec![Step::Parts(
            vec![("forecast", None), ("air", Some(ErrorKind::Timeout))],
            items(3),
        )],
    );
    let _h = r.hub.run(src.clone(), "v1");
    r.settle(&src, 1).await;
    let first = r.clock.now().to_string();
    let status = || serde_json::to_value(r.hub.status()).unwrap();
    assert_eq!(
        status(),
        serde_json::json!([{
            "id": "weather", "state": "fresh", "age_s": 0, "checked_at": first,
            "failures": 0, "error": null,
            "parts": {
                "air": { "ok_at": null, "error": "timeout", "failures": 1 },
                "forecast": { "ok_at": first, "error": null, "failures": 0 },
            },
        }])
    );
    // Both fail, then the source as a whole.
    src.push(Step::Fail(ErrorKind::Http));
    r.tick(&src, mins(10)).await;
    let s = status();
    assert_eq!(
        (&s[0]["failures"], &s[0]["error"]),
        (&1.into(), &"http".into())
    );
    assert_eq!(s[0]["parts"]["forecast"]["ok_at"], first);
    // The air answers again: its error goes.
    src.push(Step::Parts(vec![("air", None)], items(3)));
    r.tick(&src, mins(1)).await;
    let s = status();
    assert_eq!(s[0]["failures"], 0);
    assert_eq!(s[0]["parts"]["air"]["error"], serde_json::Value::Null);
    assert_eq!(s[0]["parts"]["air"]["failures"], 0);
}

#[tokio::test]
async fn unreadable_or_foreign_cache_files_are_ignored() {
    let tmp = TempDir::new("corrupt");
    std::fs::create_dir_all(tmp.path().join("cache")).unwrap();
    std::fs::write(tmp.path().join("cache/weather.json"), b"{ not json").unwrap();
    std::fs::write(
        tmp.path().join("cache/news.json"),
        br#"{"schema":1,"id":"other","as_of":"2026-12-17T05:00:00Z","saved_at":"2026-12-17T05:00:00Z","value":{"items":[]}}"#,
    )
    .unwrap();
    let r = rig(Store::new(tmp.path()));
    for id in ["weather", "news"] {
        let h = r
            .hub
            .run(Scripted::new(id, weather(), vec![Step::Hang]), "v1");
        assert_eq!(state(&h), State::Pending, "{id}");
    }
}

#[tokio::test]
async fn an_unwritable_data_dir_keeps_working_in_memory() {
    // The disk is back: the next answer writes the value though it did not
    // change, a "not modified" too.
    unwritable_then_back(Step::ValueAged(0, items(1))).await;
    unwritable_then_back(Step::NotModified).await;
}

async fn unwritable_then_back(next: Step) {
    let tmp = TempDir::new("readonly");
    // A file where the data directory should be: nothing can be created under it.
    let not_a_dir = tmp.path().join("data");
    std::fs::write(&not_a_dir, b"").unwrap();
    let r = rig(Store::new(&not_a_dir));
    let src = Scripted::new("weather", weather(), vec![Step::ValueAged(0, items(1))]);
    let h = r.hub.run(src.clone(), "v1");
    r.settle(&src, 1).await;
    assert_eq!(state(&h), State::Fresh);
    assert_eq!(h.snapshot().value.unwrap().value, items(1));
    assert!(!r.hub.disk_ok());
    std::fs::remove_file(&not_a_dir).unwrap();
    src.push(next);
    r.tick(&src, mins(10)).await;
    wait_for_file(&not_a_dir.join("cache/weather.json")).await;
    for _ in 0..2000 {
        if r.hub.disk_ok() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    panic!("the disk trouble did not end");
}
