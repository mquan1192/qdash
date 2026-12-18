// Timings (RQ-07 D4): LCP, CLS and INP on the release build (no test hooks),
// one worker, no retry, a fresh context and an empty cache per run, every
// request outside the server aborted. Runs only as the `vitals` project
// (QDASH_VITALS=1, see run.sh). Timings gate on the median of 5 runs after
// one warm-up; CLS is a ratio and must pass every run. One JSON line per
// test goes to target/budget/browser.jsonl for the job summary.
//
// INP note (RQ-07 Risks): CI has no GPU, so an event's duration includes
// SwiftShader paint time. The gate uses the full duration; the processing
// time is reported beside it.

import fs from "node:fs";
import path from "node:path";

import { expect, test } from "@playwright/test";

import { BUDGETS, METHOD, PAGES, THEMES } from "../lib/fixture.mjs";
import { baseUrl, guard } from "../lib/page.mjs";
import { ROOT } from "../lib/server.mjs";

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
    for (const e of list.getEntries()) if (!e.hadRecentInput) v.shifts.push({ value: e.value, at: e.startTime });
  }).observe({ type: "layout-shift", buffered: true });
  new PerformanceObserver((list) => {
    for (const e of list.getEntries()) {
      if (e.interactionId) {
        v.events.push({ id: e.interactionId, name: e.name, duration: e.duration, processing: e.processingEnd - e.startTime, at: e.startTime });
      }
    }
  }).observe({ type: "event", durationThreshold: 16, buffered: true });
}

async function fresh(browser, profile, theme) {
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
  await guard(page);
  const cdp = await context.newCDPSession(page);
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
  return { context, page };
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

for (const profile of ["phone", "desktop"]) {
  const phone = profile === "phone";
  for (const p of PAGES) {
    for (const theme of THEMES) {
      test(`vitals ${profile} ${p.path} ${theme}`, async ({ browser }, testInfo) => {
        const lcp = [];
        const lcpEls = new Set();
        const cls = [];
        const after = [];
        const inp = { theme: [], press: [] };
        const procs = { theme: [], press: [] };
        for (let run = 0; run <= RUNS; run++) {
          const { context, page } = await fresh(browser, profile, theme);
          try {
            await page.goto(new URL(p.path, baseUrl()).href, { waitUntil: "load" });
            await page.waitForTimeout(3000);
            const v = await page.evaluate(() => window.__qdVitals);
            if (run === 0) continue; // warm-up
            lcp.push(v.lcp);
            lcpEls.add(v.lcpEl);
            cls.push(v.shifts.reduce((s, e) => s + e.value, 0));

            // After the entrance: scroll, theme switch, overlays, back; no shift at all.
            await page.waitForFunction(() => document.getAnimations().length === 0);
            const mark = await page.evaluate(() => window.__qdVitals.shifts.length);
            await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
            await frames(page);
            await page.evaluate(() => window.scrollTo(0, 0));
            await frames(page);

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
            const later = await page.evaluate((n) => window.__qdVitals.shifts.slice(n), mark);
            after.push(later.reduce((s, e) => s + e.value, 0));
          } finally {
            await context.close();
          }
        }
        const limit = phone ? BUDGETS.lcp_phone_ms : BUDGETS.lcp_desktop_ms;
        const row = {
          profile,
          path: p.path,
          theme,
          lcp_ms: { median: median(lcp), runs: lcp.map(Math.round), element: [...lcpEls], limit },
          cls_load: { max: Math.max(...cls), runs: cls, limit: BUDGETS.cls_load },
          cls_after_entrance: { max: Math.max(...after), runs: after, limit: BUDGETS.cls_after_entrance },
          inp_ms: Object.fromEntries(
            Object.keys(inp).map((k) => [k, { median: median(inp[k]), runs: inp[k], processing_median: median(procs[k]), limit: BUDGETS.inp_ms }]),
          ),
        };
        const out = path.join(ROOT, "target/budget/browser.jsonl");
        fs.mkdirSync(path.dirname(out), { recursive: true });
        fs.appendFileSync(out, `${JSON.stringify(row)}\n`);
        testInfo.annotations.push({ type: "vitals", description: JSON.stringify(row) });
        expect.soft(row.lcp_ms.median, `LCP median, runs ${lcp.map(Math.round).join(" ")}`).toBeLessThan(limit);
        expect.soft(row.cls_load.max, "CLS to load + 3 s, every run").toBeLessThan(BUDGETS.cls_load);
        expect.soft(row.cls_after_entrance.max, "CLS after the entrance, every run").toBeLessThanOrEqual(BUDGETS.cls_after_entrance);
        for (const k of Object.keys(inp)) {
          expect.soft(row.inp_ms[k].median, `INP median of ${k}, runs ${inp[k].join(" ")}`).toBeLessThan(BUDGETS.inp_ms);
        }
      });
    }
  }
}
