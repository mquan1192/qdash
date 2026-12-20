// Timings (RQ-07 D4): LCP, CLS and INP on the release build (no test hooks),
// one worker, no retry, a fresh context and an empty cache per run, every
// request outside the server aborted. Runs only as the `vitals` project
// (QDASH_VITALS=1, see run.sh). Timings gate on the median of 5 runs after
// one warm-up; CLS is a ratio and must pass every run. One JSON line per
// test goes to target/budget/browser.jsonl for the job summary.
//
// Tripwires (not owner budgets): the phone LCP median also stays under
// `lcp_phone_reserve_ms` (R2-PLAN § 2.2: room for the R2 art), and every run
// finishes at most `first_load_requests` requests by load + 1 s (RQ-07:
// counted from `Network.loadingFinished`, the document included).
//
// INP note (RQ-07 Risks): CI has no GPU, so an event's duration includes
// SwiftShader paint time. The gate uses the full duration; the processing
// time is reported beside it.
//
// Two more fixtures (R2-PLAN § 4.2), phone and `/` only, both themes, gated
// like the rows above (see DAYS): an occasion day (Tết, the largest page,
// its effect pending) and night. The release build has no clock hook, so
// the config moves to the real clock instead: each starts its own release
// server from a copy of its config.

import fs from "node:fs";
import path from "node:path";

import { expect, test } from "@playwright/test";

import { BUDGETS, METHOD, PAGES, THEMES, TRIPWIRES } from "../lib/fixture.mjs";
import { baseUrl } from "../lib/page.mjs";
import { startQdash } from "../lib/seed.mjs";
import { ROOT, vitalsConfig } from "../lib/server.mjs";
import { guardOrigin } from "../lib/states.mjs";

test.describe.configure({ retries: 0 });

const RUNS = METHOD.runs;

const median = (xs) => {
  const s = [...xs].sort((a, b) => a - b);
  return s.length % 2 ? s[(s.length - 1) / 2] : (s[s.length / 2 - 1] + s[s.length / 2]) / 2;
};

function observers() {
  const v = { lcp: null, lcpEl: null, shifts: [], events: [] };
  window.__qdVitals = v;
  const name = (el) =>
    el ? `${el.tagName.toLowerCase()}${el.className && typeof el.className === "string" ? `.${el.className.split(" ")[0]}` : ""}` : null;
  new PerformanceObserver((list) => {
    for (const e of list.getEntries()) {
      v.lcp = e.startTime;
      v.lcpEl = name(e.element);
    }
  }).observe({ type: "largest-contentful-paint", buffered: true });
  new PerformanceObserver((list) => {
    for (const e of list.getEntries()) {
      if (e.hadRecentInput) continue;
      // Which boxes moved, so a failing run names its cause.
      const nodes = (e.sources || []).map((s) => {
        const el = s.node && s.node.nodeType === 1 ? s.node : s.node && s.node.parentElement;
        const id = el && el.closest("[id]");
        return `${name(el)}${id ? `@#${id.id}` : ""} ${Math.round(s.previousRect.y)}→${Math.round(s.currentRect.y)}`;
      });
      v.shifts.push({ value: e.value, at: e.startTime, nodes });
    }
  }).observe({ type: "layout-shift", buffered: true });
  new PerformanceObserver((list) => {
    for (const e of list.getEntries()) {
      if (e.interactionId) {
        v.events.push({ id: e.interactionId, name: e.name, duration: e.duration, processing: e.processingEnd - e.startTime, at: e.startTime });
      }
    }
  }).observe({ type: "event", durationThreshold: 16, buffered: true });
}

async function fresh(browser, profile, theme, origin) {
  const phone = profile === "phone";
  const m = METHOD[profile];
  const context = await browser.newContext({
    viewport: { width: m.width, height: m.height },
    isMobile: phone,
    hasTouch: phone,
    deviceScaleFactor: 1,
    colorScheme: theme,
  });
  await context.addInitScript((theme) => localStorage.setItem("qdash:theme", theme), theme);
  await context.addInitScript(observers);
  const page = await context.newPage();
  await guardOrigin(page, origin);
  const cdp = await context.newCDPSession(page);
  // Request count: finish times and the load event, on the same CDP clock (s).
  const finished = [];
  let loaded = null;
  cdp.on("Network.loadingFinished", (e) => finished.push(e.timestamp));
  cdp.on("Page.loadEventFired", (e) => {
    loaded ??= e.timestamp;
  });
  await cdp.send("Page.enable");
  await cdp.send("Network.enable");
  await cdp.send("Network.setCacheDisabled", { cacheDisabled: true });
  if (phone) {
    await cdp.send("Emulation.setCPUThrottlingRate", { rate: m.cpu });
    await cdp.send("Network.emulateNetworkConditions", {
      offline: false,
      latency: m.latency_ms,
      downloadThroughput: m.down_bps / 8,
      uploadThroughput: m.up_bps / 8,
    });
  }
  const requests = () => (loaded === null ? Infinity : finished.filter((t) => t <= loaded + 1).length);
  return { context, page, requests };
}

const frames = (page) =>
  page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(r, 200)))));

/** Performs an action with real input and returns its interaction's duration. */
async function interact(page, phone, locator) {
  const before = await page.evaluate(() => window.__qdVitals.events.length);
  const box = await locator.boundingBox();
  if (phone) await page.touchscreen.tap(box.x + box.width / 2, box.y + box.height / 2);
  else await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
  await frames(page);
  const events = await page.evaluate((n) => window.__qdVitals.events.slice(n), before);
  if (!events.length) return { duration: 0, processing: 0 };
  return {
    duration: Math.max(...events.map((e) => e.duration)),
    processing: Math.max(...events.map((e) => e.processing)),
  };
}

const DAY_MS = 86_400_000;
/** `MM-DD` of the instant `ms` at `offsetMin` minutes from UTC. */
const monthDay = (ms, offsetMin) => new Date(ms + offsetMin * 60_000).toISOString().slice(5, 10);

/** Replaces `from` in `text` once, or fails: the spec must follow its config. */
function swap(text, from, to, file) {
  if (!(typeof from === "string" ? text.includes(from) : from.test(text))) {
    throw new Error(`${file}: ${from} not found; update DAYS in vitals.spec.mjs`);
  }
  return text.replace(from, to);
}

/**
 * The extra fixtures, each with its config (built when its server starts)
 * and the marker its page must show on every run.
 *
 * - tet: config/example/qdash.toml (the largest page: every card, the Tết
 *   decoration, outfit and greeting) with Tết on today's solar date in its
 *   time zone (+07:00), the window a day either side so a run across
 *   midnight keeps it. A fresh context has never seen the mai effect, so it
 *   is pending at load and plays inside the measured run.
 * - night: tests/fixtures/qdash.toml with the place moved to the longitude
 *   where it is 01:00 solar time now, and the UTC offset to match: the
 *   server's theme is dark and the sky slot night, so the night scene is
 *   the one drawn in the page (the stored light theme swaps the day one in).
 */
const DAYS = {
  tet: {
    config() {
      const file = "config/example/qdash.toml";
      const now = Date.now();
      return vitalsConfig(file, (text) => {
        text = swap(text, /^utc_offset = "\+07:00"/m, 'utc_offset = "+07:00"', file);
        const day = (d) => monthDay(now + d * DAY_MS, 420);
        return swap(
          text,
          'lunar = "01-01"\nfrom = "12-23"\nto = "01-07"\n',
          `solar = "${day(0)}"\nfrom = "${day(-1)}"\nto = "${day(1)}"\n`,
          file,
        );
      });
    },
    async check(page) {
      const html = page.locator("html");
      await expect(html, "the occasion of the day").toHaveAttribute("data-occasion", "tet");
      await expect(html).toHaveAttribute("data-fx", "mai");
      await expect(page.locator(".deco--tet"), "the Tết decoration").toHaveCount(1);
      // The effect was pending and played in this load; then it is gone.
      await page.waitForFunction(() => (localStorage.getItem("qdash:fx") || "").endsWith(":tet"), null, { timeout: 15_000 });
      await page.waitForFunction(() => !document.querySelector(".scene__fx")?.childElementCount, null, { timeout: 15_000 });
    },
  },
  night: {
    config() {
      const file = "tests/fixtures/qdash.toml";
      const utcHour = (Date.now() / 3_600_000) % 24;
      let hours = (((1 - utcHour) % 24) + 24) % 24; // solar time 01:00
      if (hours >= 12) hours -= 24;
      const h = Math.round(hours);
      const offset = `${h < 0 ? "-" : "+"}${String(Math.abs(h)).padStart(2, "0")}:00`;
      return vitalsConfig(file, (text) => {
        text = swap(text, /^utc_offset = .*$/m, `utc_offset = "${offset}"`, file);
        return swap(text, /lat = 10\.7769, lon = 106\.7009/, `lat = 10.7769, lon = ${(hours * 15).toFixed(4)}`, file);
      });
    },
    async check(page, theme) {
      const html = page.locator("html");
      await expect(html, "the server's sky").toHaveAttribute("data-sky", "night");
      await expect(html).toHaveAttribute("data-theme-auto", "dark");
      const art = page.locator(".scene__art--night").first();
      await expect(art, "the night scene in the page").toBeAttached();
      if (theme === "dark") await expect(art).toBeVisible();
    },
  },
};

// one release server per extra fixture, started by its first test
const servers = new Map();
function dayServer(day) {
  if (!servers.has(day)) servers.set(day, startQdash({ configFile: DAYS[day].config() }));
  return servers.get(day);
}
test.afterAll(async () => {
  for (const s of servers.values()) await (await s).stop();
  servers.clear();
});

const ROWS = [];
for (const profile of ["phone", "desktop"]) {
  for (const p of PAGES) for (const theme of THEMES) ROWS.push({ profile, path: p.path, theme, day: null });
}
for (const day of Object.keys(DAYS)) {
  for (const theme of THEMES) ROWS.push({ profile: "phone", path: "/", theme, day });
}

for (const { profile, path: pagePath, theme, day } of ROWS) {
  const phone = profile === "phone";
  test(`vitals ${profile} ${pagePath} ${theme}${day ? ` ${day}` : ""}`, async ({ browser }, testInfo) => {
    const base = day ? (await dayServer(day)).base : baseUrl();
    const lcp = [];
    const lcpEls = new Set();
    const requests = [];
    const cls = [];
    const clsNodes = new Set();
    const after = [];
    const afterNodes = new Set();
    const inp = { theme: [], press: [], search: [], typing: [], jump: [], scenery: [], group: [], more: [], calendar: [] };
    const procs = { theme: [], press: [], search: [], typing: [], jump: [], scenery: [], group: [], more: [], calendar: [] };
    for (let run = 0; run <= RUNS; run++) {
      const { context, page, requests: count } = await fresh(browser, profile, theme, new URL(base).origin);
      try {
        await page.goto(new URL(pagePath, base).href, { waitUntil: "load" });
        await page.waitForTimeout(3000);
        const v = await page.evaluate(() => window.__qdVitals);
        if (day) await DAYS[day].check(page, theme);
        if (run === 0) continue; // warm-up
        lcp.push(v.lcp);
        lcpEls.add(v.lcpEl);
        requests.push(count());
        cls.push(v.shifts.reduce((s, e) => s + e.value, 0));
        for (const e of v.shifts) for (const n of e.nodes) clsNodes.add(`${n} @${Math.round(e.at)}ms`);

        // After the entrance: scroll, theme switch, overlays, back; no shift at all.
        await page.waitForFunction(() => document.getAnimations().length === 0);
        const mark = await page.evaluate(() => window.__qdVitals.shifts.length);
        // Every screen from the top to the bottom (the lazy features start on the
        // way), then back: no shift at any scroll position.
        const stops = await page.evaluate(() => {
          const max = Math.max(0, document.documentElement.scrollHeight - window.innerHeight);
          const step = Math.max(1, Math.round(window.innerHeight * 0.9));
          const out = [];
          for (let y = 0; y < max; y += step) out.push(y);
          out.push(max);
          return out;
        });
        for (const y of [...stops, ...[...stops].reverse()]) {
          await page.evaluate((y) => window.scrollTo(0, y), y);
          await frames(page);
        }

        // INP: theme switch (menu from 760 px, sheet on a phone), then a card press.
        const other = theme === "light" ? "dark" : "light";
        const opener = page.locator(phone ? '[popovertarget="qd-controls"]' : '[popovertarget="qd-theme"]').first();
        await interact(page, phone, opener);
        const choice = page.locator(`${phone ? "#qd-controls" : "#qd-theme"} [data-theme-set="${other}"]`);
        const t = await interact(page, phone, choice);
        inp.theme.push(t.duration);
        procs.theme.push(t.processing);
        await page.keyboard.press("Escape");
        await frames(page);
        const about = page.locator("button.about:visible").first();
        await about.scrollIntoViewIfNeeded();
        const a = await interact(page, phone, about);
        inp.press.push(a.duration);
        procs.press.push(a.processing);
        await page.keyboard.press("Escape");
        await frames(page);

        // The other interactions of the page: the search dialog, a jump link,
        // a group header, the Today details, the next calendar month.
        const record = async (key, locator) => {
          await locator.scrollIntoViewIfNeeded();
          const r = await interact(page, phone, locator);
          inp[key].push(r.duration);
          procs[key].push(r.processing);
        };
        await page.evaluate(() => window.scrollTo(0, 0));
        await record("search", page.locator(phone ? ".jump__search" : ".hdr__end .chip--search"));
        // Typing in the command palette (R2-07): a key at a time, the slowest key counts.
        const typed = { duration: 0, processing: 0 };
        for (const key of "tet") {
          const n = await page.evaluate(() => window.__qdVitals.events.length);
          await page.keyboard.press(key);
          await frames(page);
          for (const e of await page.evaluate((n) => window.__qdVitals.events.slice(n), n)) {
            typed.duration = Math.max(typed.duration, e.duration);
            typed.processing = Math.max(typed.processing, e.processing);
          }
        }
        inp.typing.push(typed.duration);
        procs.typing.push(typed.processing);
        await page.keyboard.press("Escape");
        await frames(page);
        // Scenery mode (R2-S3): the header chip fades every card out, and a second press brings them back.
        await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("scenery"));
        await page.evaluate(() => window.scrollTo(0, 0));
        const chip = page.locator('[data-qd="scenery"]').filter({ visible: true }).first();
        await record("scenery", chip);
        await record("scenery", chip);
        await expect(page.locator("html")).not.toHaveAttribute("data-scenery");
        await record("jump", page.locator(".jump a").nth(2));
        await frames(page);
        const toggle = page.locator("#markets .group__toggle");
        await record("group", toggle);
        await record("group", toggle); // and open again: the page is as it was
        const more = page.locator(".today__more").filter({ visible: true }).first();
        if (await more.count()) {
          await record("more", more);
          await record("more", more);
        } else {
          inp.more.push(0);
          procs.more.push(0);
        }
        await record("calendar", page.locator(".cal__btn--next"));
        await frames(page);
        const later = await page.evaluate((n) => window.__qdVitals.shifts.slice(n), mark);
        after.push(later.reduce((s, e) => s + e.value, 0));
        for (const e of later) for (const n of e.nodes) afterNodes.add(n);
      } finally {
        await context.close();
      }
    }
    const limit = phone ? BUDGETS.lcp_phone_ms : BUDGETS.lcp_desktop_ms;
    const reserve = phone ? TRIPWIRES.lcp_phone_reserve_ms : null;
    const row = {
      profile,
      path: pagePath,
      theme,
      ...(day ? { day } : {}),
      lcp_ms: { median: median(lcp), runs: lcp.map(Math.round), element: [...lcpEls], limit, reserve },
      requests: { max: Math.max(...requests), runs: requests, limit: TRIPWIRES.first_load_requests },
      cls_load: { max: Math.max(...cls), runs: cls, limit: BUDGETS.cls_load, sources: [...clsNodes] },
      cls_after_entrance: { max: Math.max(...after), runs: after, limit: BUDGETS.cls_after_entrance, sources: [...afterNodes] },
      inp_ms: Object.fromEntries(
        Object.keys(inp).map((k) => [k, { median: median(inp[k]), runs: inp[k], processing_median: median(procs[k]), limit: BUDGETS.inp_ms }]),
      ),
    };
    const out = path.join(ROOT, "target/budget/browser.jsonl");
    fs.mkdirSync(path.dirname(out), { recursive: true });
    fs.appendFileSync(out, `${JSON.stringify(row)}\n`);
    testInfo.annotations.push({ type: "vitals", description: JSON.stringify(row) });
    expect.soft(row.lcp_ms.median, `LCP median, runs ${lcp.map(Math.round).join(" ")}`).toBeLessThan(limit);
    if (reserve !== null) {
      expect.soft(row.lcp_ms.median, `LCP median within the reserve tripwire, runs ${lcp.map(Math.round).join(" ")}`).toBeLessThanOrEqual(reserve);
    }
    expect.soft(row.requests.max, `requests by load + 1 s, every run: ${requests.join(" ")}`).toBeLessThanOrEqual(TRIPWIRES.first_load_requests);
    expect.soft(row.cls_load.max, `CLS to load + 3 s, every run; moved: ${row.cls_load.sources.join(", ")}`).toBeLessThan(BUDGETS.cls_load);
    expect.soft(row.cls_after_entrance.max, `CLS after the entrance, every run; moved: ${row.cls_after_entrance.sources.join(", ")}`).toBeLessThanOrEqual(BUDGETS.cls_after_entrance);
    for (const k of Object.keys(inp)) {
      expect.soft(row.inp_ms[k].median, `INP median of ${k}, runs ${inp[k].join(" ")}`).toBeLessThan(BUDGETS.inp_ms);
    }
  });
}

// Cross-card case of R1-PLAN § 5: with every source failing (the release build
// of this run has no test hooks and no network, so every read fails and every
// app is down) each page is still rendered in under the p95 budget (20 ms).
for (const p of PAGES) {
  test(`render time with every source failing ${p.path}`, async ({}, testInfo) => {
    const url = new URL(p.path, baseUrl()).href;
    for (let i = 0; i < 10; i++) await (await fetch(url)).text(); // warm-up
    const times = [];
    for (let i = 0; i < 60; i++) {
      const t = performance.now();
      const r = await fetch(url);
      await r.text();
      times.push(performance.now() - t);
      expect(r.status).toBe(200);
    }
    times.sort((a, b) => a - b);
    const p95 = times[Math.floor(times.length * 0.95) - 1];
    testInfo.annotations.push({ type: "render", description: `p50 ${times[30].toFixed(1)} ms, p95 ${p95.toFixed(1)} ms` });
    // its own file: the CI job summary reads browser.jsonl row by row (timings only)
    fs.mkdirSync(path.join(ROOT, "target/budget"), { recursive: true });
    fs.appendFileSync(
      path.join(ROOT, "target/budget/render.jsonl"),
      `${JSON.stringify({ render: p.path, p50_ms: times[30], p95_ms: p95, limit: BUDGETS.p95_ms })}\n`,
    );
    expect(p95, `render time p95 (ms), runs ${times.slice(0, 5).map((t) => t.toFixed(1)).join(" ")}...`).toBeLessThan(BUDGETS.p95_ms);
  });
}
