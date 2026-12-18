// The only code that calls /api/* (ARCHITECTURE-D0 § 7): one scheduler per
// endpoint, paused while the tab is hidden or the page is idle, re-read at
// once on return. Ages are continued from the moment the answer arrived,
// never from the browser's own clock against server times.

import { isIdle, subscribe } from "./motion.js";

const jobs = new Map();

async function run(job) {
  clearTimeout(job.timer);
  job.timer = 0;
  if (document.hidden || isIdle()) return;
  try {
    const res = await fetch(job.url, { headers: { accept: "application/json" }, cache: "no-store" });
    if (!res.ok) throw new Error(String(res.status));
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
  const job = { url, everyMs: everySeconds * 1000, onData, onError, timer: 0, receivedAt: 0 };
  if (rendered) job.receivedAt = performance.now() || Number.MIN_VALUE;
  jobs.set(url, job);
  if (now) run(job);
  else schedule(job);
  return () => {
    clearTimeout(job.timer);
    jobs.delete(url);
  };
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
