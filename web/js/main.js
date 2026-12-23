// Starts every feature of registry.js at its time; an entry marked stub
// never starts. Each init runs in its own try: one broken feature cannot
// stop the others (03 Lesson 3); its id is added to <html data-qd-failed>;
// a started one to <html data-qd-ready>. A feature finds its markup by
// data-qd="<id>", never by class name, and may return a dispose function.

import { features } from "./registry.js";

const root = document.documentElement;
const failed = new Set();
const ready = new Set();
const begun = new Set();

function fail(id, error) {
  failed.add(id);
  root.dataset.qdFailed = Array.from(failed).join(" ");
  console.warn(`qdash: feature ${id} failed`, error);
}

async function start(entry) {
  if (begun.has(entry.id)) return;
  begun.add(entry.id);
  try {
    // Markup first: a feature without any on this page is never fetched.
    const nodes = Array.from(document.querySelectorAll(`[data-qd="${entry.id}"]`));
    if (!entry.headless && nodes.length === 0) return;
    const mod = await entry.load();
    await mod.init({ id: entry.id, nodes });
    ready.add(entry.id);
    root.dataset.qdReady = Array.from(ready).join(" ");
  } catch (error) {
    fail(entry.id, error);
  }
}

function whenIdle(fn) {
  if ("requestIdleCallback" in window) window.requestIdleCallback(fn, { timeout: 2000 });
  else setTimeout(fn, 200);
}

// "late": background work that must not compete with the first load (and
// stays out of the first-load request count): 3 s after load, then idle.
function whenLate(fn) {
  const go = () => setTimeout(() => whenIdle(fn), 3000);
  if (document.readyState === "complete") go();
  else window.addEventListener("load", go, { once: true });
}

function whenVisible(entry) {
  const nodes = document.querySelectorAll(`[data-qd="${entry.id}"]`);
  if (!nodes.length || !("IntersectionObserver" in window)) {
    start(entry);
    return;
  }
  const io = new IntersectionObserver((seen) => {
    if (seen.some((e) => e.isIntersecting)) {
      io.disconnect();
      start(entry);
    }
  });
  nodes.forEach((n) => io.observe(n));
}

// "ahead": what takes seconds to arrive from other sites is asked for before
// the reader gets there, but never during the first load.
function whenAhead(entry) {
  whenVisible(entry);
  whenLate(() => start(entry));
  window.addEventListener("scroll", () => start(entry), { once: true, passive: true });
}

function onInteraction(entry) {
  const go = () => {
    for (const type of ["pointerdown", "keydown"]) window.removeEventListener(type, go, true);
    start(entry);
  };
  for (const type of ["pointerdown", "keydown"]) window.addEventListener(type, go, true);
}

root.dataset.qdFailed = "";
for (const entry of features) {
  if (entry.stub) continue;
  if (entry.when === "boot") start(entry);
  else if (entry.when === "idle") whenIdle(() => start(entry));
  else if (entry.when === "late") whenLate(() => start(entry));
  else if (entry.when === "visible") whenVisible(entry);
  else if (entry.when === "ahead") whenAhead(entry);
  else if (entry.when === "interaction") onInteraction(entry);
  else fail(entry.id, new Error(`unknown time ${entry.when}`));
}
