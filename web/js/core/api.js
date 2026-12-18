// The only code that calls /api/* (ARCHITECTURE-D0 § 7): one scheduler per
// endpoint, paused while the tab is hidden or the page is idle, re-read at
// once on return. Ages are continued from the moment the answer arrived,
// never from the browser's own clock against server times. It also knows
// whether /api/* can be reached at all (the offline banner): a request that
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

async function run(job) {
  clearTimeout(job.timer);
  job.timer = 0;
  // one read at a time per endpoint (a wake and "Thử lại" may coincide)
  if (document.hidden || isIdle() || job.busy) return;
  job.busy = true;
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
  schedule(job);
}

function schedule(job) {
  clearTimeout(job.timer);
  if (!document.hidden && !isIdle()) {
    job.timer = setTimeout(() => run(job), job.everyMs);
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
  const job = { url, everyMs: everySeconds * 1000, onData, onError, timer: 0, receivedAt: 0, busy: false };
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
  run(job);
  return true;
}

/** Re-reads every endpoint now ("Làm mới dữ liệu", reconnect). */
export function readAll() {
  for (const job of jobs.values()) run(job);
  return jobs.size;
}

function wake() {
  for (const job of jobs.values()) {
    if (document.hidden || isIdle()) clearTimeout(job.timer);
    else run(job);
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
