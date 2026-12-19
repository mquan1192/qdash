// The only code that calls /api/* (ARCHITECTURE-D0 § 7): one scheduler per
// endpoint, paused while the tab is hidden or the page is idle. On return
// an endpoint whose last read is older than its interval is read at once,
// the others at the end of their interval (R2-PLAN § 2.8). Ages are
// continued from the moment the answer arrived, never from the browser's
// own clock against server times. It also knows whether /api/* can be
// reached at all (the offline banner): a request that
// fails before any answer means "unreachable"; any answer, even an error
// status, means "reachable".

import { isIdle, subscribe } from "./motion.js";

const jobs = new Map();
const reachWatchers = new Set();
let reachable = true;

function setReachable(on) {
  if (on === reachable) return;
  reachable = on;
  for (const fn of reachWatchers) {
    try {
      fn(on);
    } catch (error) {
      console.warn("qdash: reach watcher failed", error);
    }
  }
}

/** True until a request to /api/* fails without an answer. */
export function isReachable() {
  return reachable;
}

/** Calls `fn(reachable)` on every change; returns an unsubscribe function. */
export function onReach(fn) {
  reachWatchers.add(fn);
  return () => reachWatchers.delete(fn);
}

// A press that asks for a read this soon after one started is answered by
// that read (the press that wakes the page from idle mode also starts one).
const JUST_READ_MS = 1000;

/**
 * Reads `job` now. One read at a time per endpoint: a call during a read is
 * answered by it, unless `again` (the browser is back online, so the read
 * under way may be one that cannot succeed): then one more read follows it.
 */
async function run(job, again = false) {
  if (job.busy) {
    if (again) job.again = true;
    return;
  }
  clearTimeout(job.timer);
  job.timer = 0;
  if (document.hidden || isIdle()) return;
  job.busy = true;
  job.again = false;
  job.startedAt = performance.now();
  let res = null;
  try {
    res = await fetch(job.url, { headers: { accept: "application/json" }, cache: "no-store" });
  } catch {
    setReachable(false);
  }
  job.busy = false;
  if (res) setReachable(true);
  if (jobs.get(job.url) !== job) return;
  try {
    if (!res || !res.ok) throw new Error(res ? String(res.status) : "unreachable");
    const body = await res.json();
    job.receivedAt = performance.now();
    job.onData(body, job.receivedAt);
  } catch {
    job.onError?.();
  }
  if (job.again) run(job);
  else schedule(job);
}

function schedule(job, ms = job.everyMs) {
  clearTimeout(job.timer);
  if (!document.hidden && !isIdle()) {
    job.timer = setTimeout(() => run(job), ms);
  }
}

/** Seconds since the last answer of `url` arrived (Infinity before one). */
export function secondsSince(url) {
  const job = jobs.get(url);
  return job && job.receivedAt ? (performance.now() - job.receivedAt) / 1000 : Infinity;
}

/**
 * Polls `url` every `everySeconds` while visible; `now` reads at once.
 * `rendered`: the page arrived with this answer already rendered by the
 * server, so its age counts from now, not from the first poll.
 */
export function poll(url, everySeconds, onData, onError, now = false, rendered = false) {
  const job = { url, everyMs: everySeconds * 1000, onData, onError, timer: 0, receivedAt: 0, busy: false, again: false, startedAt: -Infinity };
  if (rendered) job.receivedAt = performance.now() || Number.MIN_VALUE;
  jobs.set(url, job);
  if (now) run(job);
  else schedule(job);
  return () => {
    clearTimeout(job.timer);
    if (jobs.get(url) === job) jobs.delete(url);
  };
}

/** Re-reads `url` now ("Thử lại"); false when nothing polls it. */
export function readNow(url) {
  const job = jobs.get(url);
  if (!job) return false;
  if (performance.now() - job.startedAt >= JUST_READ_MS) run(job);
  return true;
}

/**
 * Re-reads every endpoint now ("Làm mới dữ liệu", reconnect). `again`: the
 * browser just came back online; a read under way is followed by a new one.
 */
export function readAll(again = false) {
  for (const job of jobs.values()) run(job, again);
  return jobs.size;
}

function wake() {
  for (const job of jobs.values()) {
    if (document.hidden || isIdle()) {
      clearTimeout(job.timer);
      continue;
    }
    // since the last answer (or the last try, when none came)
    const since = performance.now() - Math.max(job.receivedAt, job.startedAt);
    if (job.busy) continue;
    if (since >= job.everyMs) run(job);
    else schedule(job, job.everyMs - since);
  }
}

let wasIdle = isIdle();
document.addEventListener("visibilitychange", wake);
subscribe(() => {
  if (wasIdle !== isIdle()) {
    wasIdle = isIdle();
    wake();
  }
});
