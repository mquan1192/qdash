// Helpers of the demo clips (R2-22): a data folder rebased to a clip's
// instant, a server per clip, a recorder with captions, and the human
// movements (move, tap, press, swipe, wheel, type).

import fs from "node:fs";
import os from "node:os";
import path from "node:path";

import { ROOT, startQdash } from "../lib/seed.mjs";
import { POINTER_SCRIPT } from "./pointer.mjs";

export const EXAMPLE = "config/example/qdash.toml";
export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const HOUR = 3_600_000;
const SEED_AT = Date.parse("2026-12-17T03:12:00Z");

/**
 * A copy of the "fresh" seed whose instants moved forward by a whole number
 * of hours so that they sit just before `at`: the data is as fresh at the
 * clip's day as the seed is at its own. `older` moves one source further
 * back by that many minutes (a stale badge, R2-PLAN § 6 clip 2). Returns the
 * name for startQdash (a folder under tests/fixtures/seed/).
 */
export function rebasedSeed(at, older = {}) {
  const delta = Math.floor((Date.parse(at) - SEED_AT) / HOUR) * HOUR;
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "qdash-demo-seed-"));
  fs.cpSync(path.join(ROOT, "tests/fixtures/seed/fresh"), dir, { recursive: true });
  const stamp = /^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(\.\d+)?Z$/;
  const shift = (v, ms) => {
    if (typeof v === "string" && stamp.test(v)) return new Date(Date.parse(v) + ms).toISOString().replace(".000Z", "Z");
    if (Array.isArray(v)) return v.map((x) => shift(x, ms));
    if (v && typeof v === "object") return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, shift(x, ms)]));
    return v;
  };
  const cache = path.join(dir, "cache");
  for (const f of fs.readdirSync(cache)) {
    const id = f.replace(/\.json$/, "");
    // almanac keeps its own day: the page prints the lunar date it computes itself
    const ms = id === "almanac" ? 0 : delta - (older[id] ?? 0) * 60_000;
    const doc = JSON.parse(fs.readFileSync(path.join(cache, f), "utf8"));
    fs.writeFileSync(path.join(cache, f), JSON.stringify(shift(doc, ms)));
  }
  return path.relative(path.join(ROOT, "tests/fixtures/seed"), dir);
}

/**
 * The server of one clip: the example config, the seeded data moved to the
 * clip's instant, every app answering from the mock upstream (all up, one
 * slow), the server clock starting at `at`.
 */
export async function clipServer({ at, life = "", older = {}, upstream }) {
  const ids = ["astrology", "law", "plans", "stocks", "passwords", "files", "photos", "music", "films"];
  const checks = ids.map((id) => `${id}=${upstream.origin}/${id === "films" ? "slow" : "up"}`).join(";");
  const seed = rebasedSeed(at, older);
  const q = await startQdash({ seed, configFile: EXAMPLE, now: at, env: { QDASH_TEST_CHECKS: checks, ...(life ? { QDASH_TEST_LIFE: life } : {}) } });
  const stop = q.stop;
  q.stop = async () => {
    await stop();
    fs.rmSync(path.join(ROOT, "tests/fixtures/seed", seed), { recursive: true, force: true });
  };
  return q;
}

/**
 * Records one clip. `spec`: id, file, viewport, scale, mobile, theme, size
 * (video), worker (service worker allowed). `run(c)` gets a controller:
 * c.page, c.cue(text), c.still(name), c.hold(ms) and the movements below.
 * Returns { file, seconds, cues, stills }.
 */
export async function record(browser, spec, outDir, run, before = null) {
  const stills = path.join(outDir, "stills");
  fs.mkdirSync(stills, { recursive: true });
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "qdash-demo-video-"));
  const context = await browser.newContext({
    viewport: spec.viewport,
    deviceScaleFactor: spec.scale,
    isMobile: Boolean(spec.mobile),
    hasTouch: Boolean(spec.mobile),
    locale: "vi-VN",
    timezoneId: "Asia/Ho_Chi_Minh",
    serviceWorkers: spec.worker ? "allow" : "block",
    recordVideo: { dir: tmp, size: spec.size },
  });
  await context.addInitScript(POINTER_SCRIPT);
  await context.addInitScript(
    ({ theme }) => {
      // every frame runs this; a sandboxed embed has no storage
      if (window !== window.top) return;
      try {
        // the first page only: a later page keeps the reader's choice
        if (!localStorage.getItem("qdash:theme")) localStorage.setItem("qdash:theme", theme);
      } catch {
        // no storage: Auto
      }
    },
    { theme: spec.theme },
  );
  await context.addInitScript(() => {
    // what the scene decided for each actor of the test sequence (qd:life)
    window.__life = [];
    document.addEventListener("qd:life", (e) => window.__life.push(e.detail));
  });
  // work done before the recorded page exists (its video starts at its creation)
  if (before) await before(context);
  const page = await context.newPage();
  const t0 = Date.now();
  const cues = [];
  const shots = [];
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  page.on("console", (m) => m.type() === "error" && !/Failed to load resource/.test(m.text()) && errors.push(m.text()));
  const c = {
    page,
    context,
    spec,
    errors,
    lifeSeen: [],
    /** Keeps what the scene decided so far (a page change clears it). */
    async keepLife() {
      c.lifeSeen.push(...(await page.evaluate(() => window.__life).catch(() => [])));
    },
    seconds: () => (Date.now() - t0) / 1000,
    // the recorder's first frame comes a little after the page is made
    cue(text) {
      cues.push({ t: Math.max(0, Math.round((c.seconds() - 0.4) * 10) / 10), text });
    },
    hold: (ms) => sleep(ms),
    async still(name) {
      const file = path.join(stills, `${spec.id}-${name}.png`);
      await page.screenshot({ path: file, animations: "allow" });
      shots.push(file);
    },
    ...movements(page, spec),
  };
  // the first caption says where the clip is; a clip's own first caption within a second takes its place
  c.cue(spec.title);
  try {
    await run(c);
  } finally {
    if (cues.length > 1 && cues[1].t < 1.2) cues.shift();
    const seconds = c.seconds();
    c.life = [...c.lifeSeen, ...(await page.evaluate(() => window.__life).catch(() => []))];
    await context.close();
    const file = path.join(outDir, spec.file);
    await page.video().saveAs(file);
    fs.rmSync(tmp, { recursive: true, force: true });
    c.result = { file, seconds, cues, stills: shots, errors, life: c.life };
  }
  return c.result;
}

function movements(page, spec) {
  let at = { x: spec.viewport.width / 2, y: spec.viewport.height / 2 };
  let cdp = null;
  const move = async (x, y, ms = 450) => {
    const steps = Math.max(4, Math.round(ms / 16));
    await page.mouse.move(x, y, { steps });
    at = { x, y };
  };
  const center = async (target) => {
    const loc = typeof target === "string" ? page.locator(target).filter({ visible: true }).first() : target;
    await loc.scrollIntoViewIfNeeded();
    const b = await loc.boundingBox();
    if (!b) throw new Error(`no box for ${target}`);
    return { x: b.x + b.width / 2, y: b.y + b.height / 2 };
  };
  return {
    move,
    async moveTo(target, ms) {
      const p = await center(target);
      await move(p.x, p.y, ms);
    },
    /** A tap or click: the pointer goes there, presses, lets go. */
    async tap(target, { hold = 120, ms = 450 } = {}) {
      const p = await center(target);
      await move(p.x, p.y, ms);
      await page.mouse.down();
      await sleep(hold);
      await page.mouse.up();
    },
    /** A tap at a point of the screen. */
    async tapAt(x, y, { hold = 90, ms = 400 } = {}) {
      await move(x, y, ms);
      await page.mouse.down();
      await sleep(hold);
      await page.mouse.up();
    },
    /** A press held on a target, then let go away from it (no click). */
    async press(target, { hold = 700, ms = 450 } = {}) {
      const p = await center(target);
      await move(p.x, p.y, ms);
      await page.mouse.down();
      await sleep(hold);
      await move(p.x + 110, p.y - 50, 200);
      await page.mouse.up();
    },
    /** A touch swipe by dy px (dy > 0: the page moves up), as a finger: touch events, easing out. */
    async swipe(dy, { x = spec.viewport.width / 2, y = spec.viewport.height * 0.72, ms = 650 } = {}) {
      cdp ??= await page.context().newCDPSession(page);
      const steps = Math.max(12, Math.round(ms / 16));
      await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] });
      for (let i = 1; i <= steps; i++) {
        const k = 1 - (1 - i / steps) ** 2.2;
        await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x, y: y - dy * k }] });
        await sleep(ms / steps);
      }
      await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
      at = { x, y: y - dy };
    },
    /** One wheel notch (a mouse). The pointer first goes to the scene band at the foot, where no card or frame takes the wheel. */
    async notch(dy = 100) {
      await move(spec.viewport.width / 2, spec.viewport.height - 30, 500);
      await page.mouse.wheel(0, dy);
    },
    /** Types like a person. */
    async type(text, delay = 140) {
      await page.keyboard.type(text, { delay });
    },
    pointer: () => at,
  };
}

/** Waits until every boot feature the clips rely on has started. */
export async function ready(page, ...ids) {
  const want = ids.length ? ids : ["theme", "effects", "lang", "clock", "status"];
  await page.waitForFunction(
    (want) => {
      const have = (document.documentElement.dataset.qdReady || "").split(" ");
      return want.every((id) => have.includes(id));
    },
    want,
    { timeout: 15_000, polling: 100 },
  );
}

/**
 * Lets the service worker store the page and its scripts before a clip goes
 * offline (the worker only stores what a page it controls fetched): a
 * visit, a second visit, then the marks "effect played today" and "greeted"
 * are taken off again so the recorded page plays them. Runs on its own page.
 */
export async function warmWorker(context, base, guard) {
  const page = await context.newPage();
  await guard(page, base);
  await page.goto(`${base}/`, { waitUntil: "load" });
  await page.evaluate(() => navigator.serviceWorker.ready);
  await page.waitForFunction(async () => Boolean(await (await caches.open("qd-pages")).match("/")), null, { timeout: 15_000, polling: 250 });
  await page.goto(`${base}/`, { waitUntil: "load" });
  await ready(page, "theme", "clock", "status", "today", "offline", "pwa", "scene", "occasion", "mascot", "jump", "search");
  await sleep(3500);
  await page.evaluate(() => {
    for (const key of ["qdash:fx", "qdash:greet", "qdash:hint"]) localStorage.removeItem(key);
  });
  await page.close();
}
