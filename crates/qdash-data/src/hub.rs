//! `Hub`: one task per source plus named background tasks (the health
//! scheduler of R0-12), one shared [`Http`] client, one [`Clock`], one
//! [`Store`] (ARCHITECTURE-D0 § 4.1).
//!
//! Each source holds one slot: the last good value with its own `as_of`,
//! the last attempt time and the last error kind. Readers take a cheap
//! snapshot; the state is derived at read time. No request starts an
//! upstream call: requests only read slots.
//!
//! On a config reload, [`Hub::run`] keeps a job whose fingerprint did not
//! change, restarts a changed one (keeping its value), and [`Hub::retain`]
//! stops the jobs of removed sources.

use std::any::Any;
use std::collections::BTreeMap;
use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, RwLock};
use std::time::Duration;

use jiff::Timestamp;
use serde::{Serialize, Serializer};
use tokio::task::JoinHandle;

use crate::clock::{SharedClock, Zone, rfc3339, seconds_between};
use crate::http::{ErrorKind, FetchError, Http};
use crate::source::{
    Answer, FetchCx, Held, Parts, Policy, Source, State, Update, check_as_of, state_at,
};
use crate::store::{CACHE_SCHEMA, Saved, Store};

/// The value a slot holds, with its facts.
#[derive(Debug)]
pub struct Value<V> {
    pub value: V,
    /// The same value as JSON, for the API envelope.
    pub json: serde_json::Value,
    pub as_of: Timestamp,
    pub expires_at: Option<Timestamp>,
    pub etag: Option<String>,
    pub empty: bool,
}

#[derive(Debug)]
struct SlotData<V> {
    policy: Policy,
    held: Option<Arc<Value<V>>>,
    /// At least one attempt finished since start.
    attempted: bool,
    failures: u32,
    checked_at: Option<Timestamp>,
    error: Option<ErrorKind>,
    /// When the disk copy was written.
    saved_at: Option<Timestamp>,
    parts: BTreeMap<&'static str, PartStatus>,
}

/// One upstream of a source, for the operator.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PartStatus {
    /// Its last good answer since start (RFC 3339).
    pub ok_at: Option<String>,
    /// Kind of its last failure; cleared by a good answer.
    pub error: Option<&'static str>,
    /// Failed answers in a row.
    pub failures: u32,
}

/// One source, for the operator's monitor (`/api/sources`): its state and
/// ages, never its value.
#[derive(Debug, Clone, Serialize)]
pub struct SourceStatus {
    pub id: &'static str,
    pub state: State,
    pub age_s: Option<i64>,
    pub checked_at: Option<String>,
    /// Failed attempts in a row.
    pub failures: u32,
    pub error: Option<&'static str>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub parts: BTreeMap<&'static str, PartStatus>,
}

/// An unchanged value is written to disk again after this long, so that a
/// restart does not read a copy that looks older than it is.
const RESAVE_AFTER_S: i64 = 3600;

/// One source's slot.
#[derive(Debug)]
pub struct Slot<V> {
    id: &'static str,
    data: RwLock<SlotData<V>>,
}

/// A source's state at one instant, for templates and APIs.
#[derive(Debug)]
pub struct Snapshot<V> {
    pub id: &'static str,
    pub state: State,
    /// `None` when there is no value or it is `expired` (withheld).
    pub value: Option<Arc<Value<V>>>,
    /// `now − as_of` in seconds, when a value is held (even if withheld).
    pub age_s: Option<i64>,
    pub as_of: Option<Timestamp>,
    pub checked_at: Option<Timestamp>,
    /// Kind of the last attempt's failure; cleared by a success.
    pub error: Option<ErrorKind>,
    pub policy: Policy,
}

impl<V: Serialize> Snapshot<V> {
    /// The envelope with the whole value.
    pub fn envelope(&self) -> Envelope {
        self.with_value(self.value.as_ref().map(|v| Arc::new(v.json.clone())))
    }

    /// The envelope with a view of the value as JSON (`None` from `view`:
    /// no value shown; see [`to_json`]). State, ages and error are the
    /// source's.
    pub fn envelope_of(&self, view: impl FnOnce(&V) -> Option<serde_json::Value>) -> Envelope {
        let value = self
            .value
            .as_ref()
            .and_then(|v| view(&v.value))
            .map(Arc::new);
        self.with_value(value)
    }

    fn with_value(&self, value: Option<Arc<serde_json::Value>>) -> Envelope {
        Envelope {
            state: self.state,
            as_of: self.as_of.map(rfc3339),
            age_s: self.age_s,
            checked_at: self.checked_at.map(rfc3339),
            stale_after_s: self.policy.stale_after.map(|d| d.as_secs()),
            expire_after_s: self.policy.expire_after.map(|d| d.as_secs()),
            error: self.error.map(ErrorKind::key),
            value,
        }
    }

    /// The envelope of one part of the value that ages on its own: the air
    /// block (its own `generatedAt`), each market row (its own `fetchedAt`
    /// and limits), each news list. `pick` returns the part, or `None` when
    /// the value has no such part (then the part is `empty`).
    ///
    /// Rule: no value yet → the source's state (`pending` or `empty`); the
    /// source `expired` → `expired`; otherwise the state is derived from the
    /// part's own time (the source's `as_of` when it has none) and `limits`.
    /// `checked_at` and `error` are the source's.
    pub fn part(
        &self,
        now: Timestamp,
        limits: Limits,
        pick: impl FnOnce(&V) -> Option<Part>,
    ) -> Envelope {
        let base = Envelope {
            state: self.state,
            as_of: None,
            age_s: None,
            checked_at: self.checked_at.map(rfc3339),
            stale_after_s: limits.stale_after.map(|d| d.as_secs()),
            expire_after_s: limits.expire_after.map(|d| d.as_secs()),
            error: self.error.map(ErrorKind::key),
            value: None,
        };
        let Some(held) = self.value.as_ref() else {
            return base;
        };
        let Some(part) = pick(&held.value) else {
            return Envelope {
                state: State::Empty,
                ..base
            };
        };
        let as_of = part.as_of.unwrap_or(held.as_of);
        let policy = Policy {
            stale_after: limits.stale_after,
            expire_after: limits.expire_after,
            ..self.policy.clone()
        };
        let state = crate::source::state_at(
            &policy,
            Some(Held {
                as_of,
                expires_at: held.expires_at,
                empty: part.empty,
            }),
            true,
            now,
        );
        Envelope {
            state,
            as_of: Some(rfc3339(as_of)),
            age_s: Some(seconds_between(as_of, now).max(0)),
            value: (state != State::Expired).then(|| Arc::new(part.value)),
            ..base
        }
    }
}

/// Age limits of a part (see [`Snapshot::part`]); `None`: never by age.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Limits {
    pub stale_after: Option<Duration>,
    pub expire_after: Option<Duration>,
}

impl Limits {
    /// The source's own limits.
    pub fn of(policy: &Policy) -> Self {
        Self {
            stale_after: policy.stale_after,
            expire_after: policy.expire_after,
        }
    }
}

/// One part of a value, as [`Snapshot::part`] needs it.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    /// The part as the envelope's `value`.
    pub value: serde_json::Value,
    /// The part's own time; `None`: the source's `as_of`.
    pub as_of: Option<Timestamp>,
    /// A valid, legitimately empty part (an empty list).
    pub empty: bool,
}

impl Part {
    /// `value` as JSON, with its own time (`None`: the source's).
    pub fn of<T: Serialize + ?Sized>(value: &T, as_of: Option<Timestamp>) -> Self {
        Self {
            value: to_json(value),
            as_of,
            empty: false,
        }
    }

    /// Marks the part as legitimately empty.
    pub fn empty(mut self, empty: bool) -> Self {
        self.empty = empty;
        self
    }
}

/// A value as JSON for an envelope (`null` if it cannot be written, which
/// the value types here never do).
pub fn to_json<T: Serialize + ?Sized>(value: &T) -> serde_json::Value {
    serde_json::to_value(value).unwrap_or(serde_json::Value::Null)
}

/// The per-source JSON envelope of ARCHITECTURE-D0 § 4.3, without the
/// `source` attribution and `text` (the API layer adds those).
#[derive(Debug, Clone, Serialize)]
pub struct Envelope {
    pub state: State,
    pub as_of: Option<String>,
    pub age_s: Option<i64>,
    pub checked_at: Option<String>,
    pub stale_after_s: Option<u64>,
    pub expire_after_s: Option<u64>,
    /// Only after a failed attempt: `timeout`, `connect`, `http`, `parse`, `invalid`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<&'static str>,
    #[serde(serialize_with = "shared_json")]
    pub value: Option<Arc<serde_json::Value>>,
}

impl Envelope {
    /// A source that is not in the config: `empty`, nothing else.
    pub fn absent() -> Self {
        Self {
            state: State::Empty,
            as_of: None,
            age_s: None,
            checked_at: None,
            stale_after_s: None,
            expire_after_s: None,
            error: None,
            value: None,
        }
    }
}

fn shared_json<S: Serializer>(v: &Option<Arc<serde_json::Value>>, s: S) -> Result<S::Ok, S::Error> {
    match v {
        Some(v) => v.as_ref().serialize(s),
        None => s.serialize_none(),
    }
}

fn read<T>(lock: &RwLock<T>) -> std::sync::RwLockReadGuard<'_, T> {
    lock.read().unwrap_or_else(|e| e.into_inner())
}

fn write<T>(lock: &RwLock<T>) -> std::sync::RwLockWriteGuard<'_, T> {
    lock.write().unwrap_or_else(|e| e.into_inner())
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl<V: Serialize> Slot<V> {
    fn new(
        id: &'static str,
        policy: Policy,
        held: Option<Value<V>>,
        saved_at: Option<Timestamp>,
    ) -> Self {
        Self {
            id,
            data: RwLock::new(SlotData {
                policy,
                held: held.map(Arc::new),
                attempted: false,
                failures: 0,
                checked_at: None,
                error: None,
                saved_at,
                parts: BTreeMap::new(),
            }),
        }
    }

    /// The state and value at `now`.
    pub fn snapshot(&self, now: Timestamp) -> Snapshot<V> {
        let d = read(&self.data);
        let held = d.held.as_ref().map(|h| Held {
            as_of: h.as_of,
            expires_at: h.expires_at,
            empty: h.empty,
        });
        let state = state_at(&d.policy, held, d.attempted, now);
        Snapshot {
            id: self.id,
            state,
            value: d.held.clone().filter(|_| state != State::Expired),
            age_s: d
                .held
                .as_ref()
                .map(|h| seconds_between(h.as_of, now).max(0)),
            as_of: d.held.as_ref().map(|h| h.as_of),
            checked_at: d.checked_at,
            error: d.error,
            policy: d.policy.clone(),
        }
    }

    /// The API envelope at `now`.
    pub fn envelope(&self, now: Timestamp) -> Envelope {
        self.snapshot(now).envelope()
    }

    fn held(&self) -> Option<Arc<Value<V>>> {
        read(&self.data).held.clone()
    }

    fn status(&self, now: Timestamp) -> SourceStatus {
        let snap = self.snapshot(now);
        let d = read(&self.data);
        SourceStatus {
            id: self.id,
            state: snap.state,
            age_s: snap.age_s,
            checked_at: snap.checked_at.map(rfc3339),
            failures: d.failures,
            error: snap.error.map(ErrorKind::key),
            parts: d.parts.clone(),
        }
    }

    /// Notes how each upstream answered; logs a failure when it starts and
    /// its end, not every repeat.
    fn note(&self, answers: Vec<(&'static str, Answer)>, now: Timestamp) {
        let mut d = write(&self.data);
        for (name, answer) in answers {
            let part = d.parts.entry(name).or_default();
            match answer {
                Ok(_) => {
                    if part.error.is_some() {
                        log::info!("source {}: `{name}` answers again", self.id);
                    }
                    part.ok_at = Some(rfc3339(now));
                    part.error = None;
                    part.failures = 0;
                }
                Err(e) => {
                    if part.error != Some(e.kind().key()) {
                        log::warn!("source {}: `{name}` failed: {e}", self.id);
                    }
                    part.error = Some(e.kind().key());
                    part.failures = part.failures.saturating_add(1);
                }
            }
        }
    }

    /// The disk copy was not written: the next answer writes it, unchanged,
    /// "not modified" or new.
    fn unsaved(&self) {
        write(&self.data).saved_at = None;
    }

    fn failures(&self) -> u32 {
        read(&self.data).failures
    }

    fn set_policy(&self, policy: Policy) {
        write(&self.data).policy = policy;
    }

    fn to_disk(&self, held: &Value<V>, now: Timestamp) -> Saved<serde_json::Value> {
        Saved {
            schema: CACHE_SCHEMA,
            id: self.id.to_owned(),
            as_of: held.as_of,
            expires_at: held.expires_at,
            etag: held.etag.clone(),
            saved_at: now,
            value: held.json.clone(),
        }
    }

    /// Records one finished attempt; returns what to write to disk, if anything.
    fn record<S>(
        &self,
        source: &S,
        result: Result<Update<V>, FetchError>,
        now: Timestamp,
    ) -> Option<Saved<serde_json::Value>>
    where
        S: Source<Value = V>,
    {
        let accepted = result.and_then(|update| match update {
            Update::NotModified => Ok(None),
            Update::New(f) => {
                check_as_of(f.as_of, now)?;
                let json = serde_json::to_value(&f.value)
                    .map_err(|e| FetchError::new(ErrorKind::Invalid, format!("serialise: {e}")))?;
                Ok(Some(Value {
                    empty: source.is_empty(&f.value),
                    value: f.value,
                    json,
                    as_of: f.as_of,
                    expires_at: f.expires_at,
                    etag: f.etag,
                }))
            }
        });
        let mut d = write(&self.data);
        d.attempted = true;
        d.checked_at = Some(now);
        match accepted {
            Ok(new) => {
                d.failures = 0;
                d.error = None;
                let newer = new.filter(|new| {
                    // An older copy (an edge cache, a feed job that went back)
                    // loses to the value we hold; but a held time in the
                    // future comes from a clock that was wrong for a while,
                    // and must not block every new answer.
                    let older = d
                        .held
                        .as_ref()
                        .is_some_and(|h| new.as_of < h.as_of && check_as_of(h.as_of, now).is_ok());
                    if older {
                        log::info!("source {}: answer older than the held value, kept", self.id);
                    }
                    !older
                });
                let Some(new) = newer else {
                    // The held value stays. After a failed write it is not on
                    // disk yet: try again.
                    if d.saved_at.is_some() {
                        return None;
                    }
                    let saved = self.to_disk(d.held.as_deref()?, now);
                    d.saved_at = Some(now);
                    return Some(saved);
                };
                let same = d
                    .held
                    .as_ref()
                    .is_some_and(|h| h.etag == new.etag && source.same(&h.value, &new.value));
                let recent = d
                    .saved_at
                    .is_some_and(|t| (0..RESAVE_AFTER_S).contains(&seconds_between(t, now)));
                if same && recent {
                    d.held = Some(Arc::new(new));
                    return None;
                }
                d.saved_at = Some(now);
                let saved = self.to_disk(&new, now);
                d.held = Some(Arc::new(new));
                Some(saved)
            }
            Err(e) => {
                d.failures = d.failures.saturating_add(1);
                d.error = Some(e.kind());
                log::warn!(
                    "source {}: update failed ({} in a row): {e}",
                    self.id,
                    d.failures
                );
                None
            }
        }
    }
}

/// Typed access to one source's slot.
pub struct SlotHandle<V> {
    slot: Arc<Slot<V>>,
    clock: SharedClock,
}

impl<V> Clone for SlotHandle<V> {
    fn clone(&self) -> Self {
        Self {
            slot: self.slot.clone(),
            clock: self.clock.clone(),
        }
    }
}

impl<V: Serialize> SlotHandle<V> {
    pub fn snapshot(&self) -> Snapshot<V> {
        self.slot.snapshot(self.clock.now())
    }

    /// The snapshot at a given instant (one render uses one `now`).
    pub fn snapshot_at(&self, now: Timestamp) -> Snapshot<V> {
        self.slot.snapshot(now)
    }

    pub fn envelope(&self) -> Envelope {
        self.slot.envelope(self.clock.now())
    }
}

trait AnySlot: Send + Sync {
    fn envelope(&self, now: Timestamp) -> Envelope;
    fn status(&self, now: Timestamp) -> SourceStatus;
    fn into_any(self: Arc<Self>) -> Arc<dyn Any + Send + Sync>;
}

impl<V: Serialize + Send + Sync + 'static> AnySlot for Slot<V> {
    fn envelope(&self, now: Timestamp) -> Envelope {
        Slot::envelope(self, now)
    }

    fn status(&self, now: Timestamp) -> SourceStatus {
        Slot::status(self, now)
    }

    fn into_any(self: Arc<Self>) -> Arc<dyn Any + Send + Sync> {
        self
    }
}

struct Job {
    fingerprint: String,
    /// Unique per start; see [`Hub::generation`].
    generation: u64,
    task: JoinHandle<()>,
    slot: Arc<dyn AnySlot>,
}

struct Inner {
    clock: SharedClock,
    http: Http,
    zone: Zone,
    store: Arc<Store>,
    jobs: Mutex<BTreeMap<&'static str, Job>>,
    tasks: Mutex<BTreeMap<&'static str, JoinHandle<()>>>,
    started: AtomicU64,
    /// Counts recorded attempts and (re)started jobs: see [`Hub::changes`].
    changes: Arc<AtomicU64>,
}

impl Drop for Inner {
    fn drop(&mut self) {
        for job in lock(&self.jobs).values() {
            job.task.abort();
        }
        for task in lock(&self.tasks).values() {
            task.abort();
        }
    }
}

/// Owner of every data job. Cheap to clone; the jobs stop when the last
/// clone is dropped or on [`Hub::shutdown`]. Must be used inside a Tokio runtime.
#[derive(Clone)]
pub struct Hub {
    inner: Arc<Inner>,
}

impl Hub {
    pub fn new(clock: SharedClock, http: Http, store: Store, zone: Zone) -> Self {
        Self {
            inner: Arc::new(Inner {
                clock,
                http,
                zone,
                store: Arc::new(store),
                jobs: Mutex::new(BTreeMap::new()),
                tasks: Mutex::new(BTreeMap::new()),
                started: AtomicU64::new(0),
                changes: Arc::new(AtomicU64::new(0)),
            }),
        }
    }

    /// A number that grows each time a slot may have changed (an attempt
    /// recorded, a job started). A page cache keyed on it, the clock's
    /// second and the config never serves data older than the slots
    /// (R1-21 m4).
    pub fn changes(&self) -> u64 {
        self.inner.changes.load(Ordering::SeqCst)
    }

    pub fn clock(&self) -> &SharedClock {
        &self.inner.clock
    }

    pub fn http(&self) -> &Http {
        &self.inner.http
    }

    pub fn zone(&self) -> Zone {
        self.inner.zone
    }

    /// Starts the job of `source`, or keeps the running one.
    ///
    /// `fingerprint` names the source's settings (see
    /// [`crate::source::fingerprint`]). Same id and fingerprint: the running
    /// job stays and its handle is returned. Otherwise the old job stops and
    /// a new one starts at once, keeping the held value when its type is the
    /// same, or else loading the disk copy.
    pub fn run<S: Source>(
        &self,
        source: S,
        fingerprint: impl Into<String>,
    ) -> SlotHandle<S::Value> {
        self.start(source, fingerprint.into(), true)
    }

    /// Like [`Hub::run`], but the source is never fetched: the slot holds
    /// its disk copy (or nothing, `pending`) and ages by the clock. For the
    /// `never` test hook. Holding and running are different jobs: switching
    /// between them restarts.
    pub fn hold<S: Source>(
        &self,
        source: S,
        fingerprint: impl Into<String>,
    ) -> SlotHandle<S::Value> {
        self.start(source, format!("hold {}", fingerprint.into()), false)
    }

    fn start<S: Source>(
        &self,
        source: S,
        fingerprint: String,
        fetch: bool,
    ) -> SlotHandle<S::Value> {
        let id = source.id();
        let policy = source.policy();
        let mut jobs = lock(&self.inner.jobs);
        let mut reuse = None;
        if let Some(job) = jobs.get(id) {
            let typed = job
                .slot
                .clone()
                .into_any()
                .downcast::<Slot<S::Value>>()
                .ok();
            let unchanged = job.fingerprint == fingerprint && !job.task.is_finished();
            match typed {
                Some(slot) if unchanged => {
                    return SlotHandle {
                        slot,
                        clock: self.inner.clock.clone(),
                    };
                }
                other => reuse = other,
            }
        }
        if let Some(old) = jobs.remove(id) {
            old.task.abort();
        }
        let slot = match reuse {
            Some(slot) => {
                slot.set_policy(policy);
                slot
            }
            None => {
                let (held, saved_at) = self.load(&source).unzip();
                Arc::new(Slot::new(id, policy, held, saved_at))
            }
        };
        let task = if fetch {
            tokio::spawn(run_job(
                Arc::new(source),
                slot.clone(),
                self.inner.clock.clone(),
                self.inner.http.clone(),
                self.inner.zone,
                self.inner.store.clone(),
                self.inner.changes.clone(),
            ))
        } else {
            tokio::spawn(std::future::pending::<()>())
        };
        let generation = self
            .inner
            .started
            .fetch_add(1, Ordering::Relaxed)
            .wrapping_add(1);
        jobs.insert(
            id,
            Job {
                fingerprint,
                generation,
                task,
                slot: slot.clone(),
            },
        );
        self.inner.changes.fetch_add(1, Ordering::SeqCst);
        SlotHandle {
            slot,
            clock: self.inner.clock.clone(),
        }
    }

    fn load<S: Source>(&self, source: &S) -> Option<(Value<S::Value>, Timestamp)> {
        let saved = self.inner.store.load::<S::Value>(source.id())?;
        let json = serde_json::to_value(&saved.value).ok()?;
        let value = Value {
            empty: source.is_empty(&saved.value),
            value: saved.value,
            json,
            as_of: saved.as_of,
            expires_at: saved.expires_at,
            etag: saved.etag,
        };
        Some((value, saved.saved_at))
    }

    /// Stops a source's job and forgets its slot (its disk copy stays).
    pub fn stop(&self, id: &str) -> bool {
        match lock(&self.inner.jobs).remove(id) {
            Some(job) => {
                job.task.abort();
                true
            }
            None => false,
        }
    }

    /// Stops every source whose id is not in `keep` (config reload).
    pub fn retain(&self, keep: &[&str]) {
        lock(&self.inner.jobs).retain(|id, job| {
            let kept = keep.contains(id);
            if !kept {
                job.task.abort();
            }
            kept
        });
    }

    /// Ids of the running sources, sorted.
    pub fn ids(&self) -> Vec<&'static str> {
        lock(&self.inner.jobs).keys().copied().collect()
    }

    /// A number that names the current job of `id`; it changes each time
    /// the job is (re)started, so a reload test can tell kept jobs from
    /// restarted ones.
    pub fn generation(&self, id: &str) -> Option<u64> {
        lock(&self.inner.jobs).get(id).map(|j| j.generation)
    }

    /// Every source's state now, by id.
    pub fn status(&self) -> Vec<SourceStatus> {
        let now = self.inner.clock.now();
        let slots: Vec<_> = lock(&self.inner.jobs)
            .values()
            .map(|j| j.slot.clone())
            .collect();
        slots.iter().map(|s| s.status(now)).collect()
    }

    /// The envelope of a source, now.
    pub fn envelope(&self, id: &str) -> Option<Envelope> {
        let slot = lock(&self.inner.jobs).get(id)?.slot.clone();
        Some(slot.envelope(self.inner.clock.now()))
    }

    /// The disk took the last copy of every source.
    pub fn disk_ok(&self) -> bool {
        lock(&self.inner.jobs)
            .keys()
            .all(|id| self.inner.store.writes(id))
    }

    /// Runs a named background task owned by the hub (the health scheduler,
    /// R0-12). A task with the same name is stopped first.
    pub fn spawn_task<F>(&self, name: &'static str, task: F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let handle = tokio::spawn(task);
        if let Some(old) = lock(&self.inner.tasks).insert(name, handle) {
            old.abort();
        }
    }

    /// Stops every job and task now.
    pub fn shutdown(&self) {
        for (_, job) in std::mem::take(&mut *lock(&self.inner.jobs)) {
            job.task.abort();
        }
        for (_, task) in std::mem::take(&mut *lock(&self.inner.tasks)) {
            task.abort();
        }
    }
}

async fn run_job<S: Source>(
    source: Arc<S>,
    slot: Arc<Slot<S::Value>>,
    clock: SharedClock,
    http: Http,
    zone: Zone,
    store: Arc<Store>,
    changes: Arc<AtomicU64>,
) {
    loop {
        let policy = source.policy();
        let parts = Parts::default();
        let cx = FetchCx {
            http: http.clone(),
            clock: clock.clone(),
            zone,
            held: slot.held(),
            parts: parts.clone(),
        };
        let result = attempt(&source, cx, &clock, policy.fetch_limit).await;
        let now = clock.now();
        slot.note(parts.take(), now);
        let saved = slot.record(&*source, result, now);
        // After the write: a reader that sees the new number sees the new data.
        changes.fetch_add(1, Ordering::SeqCst);
        if let Some(saved) = saved {
            let store = store.clone();
            // Small files (≤ 1 MiB); off the async workers all the same.
            let written = tokio::task::spawn_blocking(move || {
                store.save(&saved);
                store.writes(&saved.id)
            });
            if !written.await.unwrap_or(false) {
                slot.unsaved();
            }
        }
        let delay = policy.next_delay(slot.failures(), now, zone);
        clock.sleep(delay).await;
    }
}

/// Aborts a spawned task when dropped, so a fetch never outlives its job
/// (a stopped job, a fetch limit that passed).
struct AbortOnDrop<T>(JoinHandle<T>);

impl<T> Drop for AbortOnDrop<T> {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// One `fetch`, in its own task: a panic in an adapter (a parser bug met by
/// odd feed bytes) ends that attempt only. It is recorded as a `parse`
/// failure, logged with the source id by [`Slot::record`], and retried on
/// the usual steps; the job lives on (R1-21 M1).
pub(crate) async fn attempt<S: Source>(
    source: &Arc<S>,
    cx: FetchCx<S::Value>,
    clock: &SharedClock,
    limit: Duration,
) -> Result<Update<S::Value>, FetchError> {
    let src = source.clone();
    let mut task = AbortOnDrop(tokio::spawn(async move { src.fetch(&cx).await }));
    tokio::select! {
        joined = &mut task.0 => match joined {
            Ok(result) => result,
            Err(e) if e.is_panic() => Err(FetchError::new(
                ErrorKind::Parse,
                format!("fetch panicked: {}", panic_text(e.into_panic().as_ref())),
            )),
            Err(_) => Err(FetchError::new(ErrorKind::Parse, "fetch task was cancelled")),
        },
        () = clock.sleep(limit) => Err(FetchError::new(
            ErrorKind::Timeout,
            format!("fetch took longer than {} s", limit.as_secs()),
        )),
    }
}

/// The message of a panic, cut to 200 characters (a slicing panic quotes
/// the string it met, which may be a whole feed field).
fn panic_text(payload: &(dyn Any + Send)) -> String {
    let text = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("(no message)");
    let mut cut: String = text.chars().take(200).collect();
    if cut.len() < text.len() {
        cut.push('…');
    }
    cut
}
