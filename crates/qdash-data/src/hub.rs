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
use std::sync::{Arc, Mutex, MutexGuard, RwLock};

use jiff::Timestamp;
use serde::{Serialize, Serializer};
use tokio::task::JoinHandle;

use crate::clock::{SharedClock, Zone, rfc3339, seconds_between};
use crate::http::{ErrorKind, FetchError, Http};
use crate::source::{FetchCx, Held, Policy, Source, State, Update, check_as_of, state_at};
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
}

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
    fn new(id: &'static str, policy: Policy, held: Option<Value<V>>) -> Self {
        Self {
            id,
            data: RwLock::new(SlotData {
                policy,
                held: held.map(Arc::new),
                attempted: false,
                failures: 0,
                checked_at: None,
                error: None,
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
        let s = self.snapshot(now);
        Envelope {
            state: s.state,
            as_of: s.as_of.map(rfc3339),
            age_s: s.age_s,
            checked_at: s.checked_at.map(rfc3339),
            stale_after_s: s.policy.stale_after.map(|d| d.as_secs()),
            expire_after_s: s.policy.expire_after.map(|d| d.as_secs()),
            error: s.error.map(ErrorKind::key),
            value: s.value.map(|v| Arc::new(v.json.clone())),
        }
    }

    fn etag(&self) -> Option<String> {
        read(&self.data).held.as_ref().and_then(|h| h.etag.clone())
    }

    fn failures(&self) -> u32 {
        read(&self.data).failures
    }

    fn set_policy(&self, policy: Policy) {
        write(&self.data).policy = policy;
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
                let new = new?;
                if d.held.as_ref().is_some_and(|h| new.as_of < h.as_of) {
                    // An older copy (an edge cache, a feed job that went back):
                    // keep the newer value we hold.
                    log::info!("source {}: answer older than the held value, kept", self.id);
                    return None;
                }
                let saved = Saved {
                    schema: CACHE_SCHEMA,
                    id: self.id.to_owned(),
                    as_of: new.as_of,
                    expires_at: new.expires_at,
                    etag: new.etag.clone(),
                    saved_at: now,
                    value: new.json.clone(),
                };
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

    pub fn envelope(&self) -> Envelope {
        self.slot.envelope(self.clock.now())
    }
}

trait AnySlot: Send + Sync {
    fn envelope(&self, now: Timestamp) -> Envelope;
    fn into_any(self: Arc<Self>) -> Arc<dyn Any + Send + Sync>;
}

impl<V: Serialize + Send + Sync + 'static> AnySlot for Slot<V> {
    fn envelope(&self, now: Timestamp) -> Envelope {
        Slot::envelope(self, now)
    }

    fn into_any(self: Arc<Self>) -> Arc<dyn Any + Send + Sync> {
        self
    }
}

struct Job {
    fingerprint: String,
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
            }),
        }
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
        let fingerprint = fingerprint.into();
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
            None => Arc::new(Slot::new(id, policy, self.load(&source))),
        };
        let task = tokio::spawn(run_job(
            Arc::new(source),
            slot.clone(),
            self.inner.clock.clone(),
            self.inner.http.clone(),
            self.inner.zone,
            self.inner.store.clone(),
        ));
        jobs.insert(
            id,
            Job {
                fingerprint,
                task,
                slot: slot.clone(),
            },
        );
        SlotHandle {
            slot,
            clock: self.inner.clock.clone(),
        }
    }

    fn load<S: Source>(&self, source: &S) -> Option<Value<S::Value>> {
        let saved = self.inner.store.load::<S::Value>(source.id())?;
        let json = serde_json::to_value(&saved.value).ok()?;
        Some(Value {
            empty: source.is_empty(&saved.value),
            value: saved.value,
            json,
            as_of: saved.as_of,
            expires_at: saved.expires_at,
            etag: saved.etag,
        })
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

    /// The envelope of a source, now.
    pub fn envelope(&self, id: &str) -> Option<Envelope> {
        let slot = lock(&self.inner.jobs).get(id)?.slot.clone();
        Some(slot.envelope(self.inner.clock.now()))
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
) {
    loop {
        let policy = source.policy();
        let cx = FetchCx {
            http: http.clone(),
            clock: clock.clone(),
            zone,
            etag: slot.etag(),
        };
        let result = tokio::select! {
            r = source.fetch(&cx) => r,
            () = clock.sleep(policy.fetch_limit) => Err(FetchError::new(
                ErrorKind::Timeout,
                format!("fetch took longer than {} s", policy.fetch_limit.as_secs()),
            )),
        };
        let now = clock.now();
        if let Some(saved) = slot.record(&*source, result, now) {
            let store = store.clone();
            // Small files (≤ 1 MiB); off the async workers all the same.
            let _ = tokio::task::spawn_blocking(move || store.save(&saved)).await;
        }
        let delay = policy.next_delay(slot.failures(), now, zone);
        clock.sleep(delay).await;
    }
}
