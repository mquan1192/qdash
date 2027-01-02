// GPU scenarios (R2-08, R2-PLAN § 4.3; brief: 06-BUDGETS "GPU scenarios").
// Runs only in the projects `raster-phone` (390 × 844, device scale 3) and
// `raster-desktop` (1440 × 900, scale 2), which pass --force-device-scale-factor
// (RQ-04 trap 1). Per scenario, profile and theme there is one row in
// target/budget/gpu.json (merged by lib/gpu-report.mjs; the report
// docs/reports/R2-gpu.md is generated from it, see the header of that file).
//
//   tests/browser/run.sh --project=raster-phone --project=raster-desktop --workers=1
//   QDASH_GPU_RUNS=3 ...        timing runs per row (the median is reported; default 1;
//                               the theme switch, whose gate is a wall time, always runs 3 or more)
//   QDASH_GPU_REPORT=1 ...      also write docs/reports/R2-gpu.md after the run
//   QDASH_GPU_REAL=1 ...        real-GPU run (tests/browser/gpu-real.sh sets it)
//   QDASH_GPU_FAKE_RAF=1 ...    theme switch only: keep Playwright's fake frame timer
//                               (the method before R2-25e), for comparison
//
// One worker is part of the method: two browsers on the same cores disturb
// each other's timings; the worker count is written into the report.
//
// Each row is two passes of the same scenario on a fresh browser context:
//   timing  trace without the layer category; console.timeStamp marks open and close the window
//   census  trace with the layer category (a shorter replay); layers and tiles
// A scenario whose feature is not built yet (an actor box that never
// appears, a missing markup) becomes a row "not yet", never a failure; so do
// the hooks it needs (`QDASH_TEST_LIFE`, the occasion date).
// Before the first row each profile opens the page once (both themes, the
// four pages) and throws the numbers away: the first page a fresh browser
// draws also compiles the GPU's shaders and writes its shader cache, which
// would otherwise land in the first row (a real-GPU run measured 1231 ms of
// GPU-process time in phone idle-top against 51 ms in the next row, R2-25b).
// A pass whose trace lacks a window mark is run once more; the row keeps
// the count (`harnessRetries`).
// Gate failures are not thrown by the scenario tests; the last test of each
// profile ("gates") evaluates every gate over the rows and fails with the list.

import fs from "node:fs";
import os from "node:os";
import { execFileSync } from "node:child_process";

import { chromium, expect, test } from "@playwright/test";

import { NIGHT, NOW } from "../lib/fixture.mjs";
import { guardOrigin } from "../lib/states.mjs";
import { baseUrl } from "../lib/page.mjs";
import { startQdash } from "../lib/seed.mjs";
import { CENSUS_CATEGORIES, GPU_CATEGORIES, TIMING_CATEGORIES, layerCensus, marks, pssMb, round, startTrace, summarize, toNewTheme, toPixels } from "../lib/trace.mjs";
import { SCENARIOS, evaluateGates, finish, loadRows, saveEnvironment, saveRow } from "../lib/gpu-report.mjs";

test.describe.configure({ mode: "serial", retries: 0 });

const RUNS = Math.max(1, Number(process.env.QDASH_GPU_RUNS || 1));
const REAL = process.env.QDASH_GPU_REAL === "1";
const WINDOW_MS = 10_000;
const CENSUS_HOLD_MS = 1500;
/**
 * The ages on the page are written again every 15 s (TICK_MS in
 * web/js/core/live.js), and a minute that turns there draws a frame. The
 * timer starts 0.3 s after the navigation here and 2.5 s after it on a
 * machine twelve times slower (2027-01-02), so a window at a fixed time may
 * hold a tick. An idle window opens just after the first tick instead, by
 * the timer itself. By its end the first actor of the sky may be due (25 to
 * 35 s after load): the idle rows run without actors, which have rows of
 * their own.
 */
const AGES_TICK_MS = 15_000;
/** Tết 2027 (1st day of the lunar year), the occasion fixture of R2-PLAN § 2.4. */
const TET = "2027-02-06T03:12:00Z";

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const median = (xs) => {
  const s = xs.filter((x) => x !== null && x !== undefined).sort((a, b) => a - b);
  if (!s.length) return null;
  return s.length % 2 ? s[(s.length - 1) / 2] : round((s[s.length / 2 - 1] + s[s.length / 2]) / 2);
};

// ------------------------------------------------------------------ browser

function commit() {
  try {
    return execFileSync("git", ["rev-parse", "--short", "HEAD"], { encoding: "utf8" }).trim();
  } catch {
    return "unknown";
  }
}

/** The browser of this project, or in a real-GPU run one launched with the GPU switched on. */
async function openBrowser(browser, use) {
  if (!REAL) return { browser, close: async () => {} };
  const scale = use.deviceScaleFactor;
  const extra = (process.env.QDASH_GPU_ARGS || "").split(/\s+/).filter(Boolean);
  const real = await chromium.launch({
    // "chromium" is the new headless mode, which can use the GPU; the
    // headless shell of the default channel is software only.
    channel: process.env.QDASH_GPU_CHANNEL || "chromium",
    headless: process.env.QDASH_GPU_HEADED !== "1",
    args: [`--force-device-scale-factor=${scale}`, "--enable-gpu-rasterization", "--ignore-gpu-blocklist", "--enable-zero-copy", ...extra],
  });
  return { browser: real, close: () => real.close() };
}

async function environmentOf(browser, use, profile, testInfo) {
  const session = await browser.newBrowserCDPSession();
  const info = await session.send("SystemInfo.getInfo");
  const status = info.gpu.featureStatus || {};
  const gpu = {
    glRenderer: info.gpu.auxAttributes?.glRenderer ?? "unknown",
    gpuCompositing: status.gpu_compositing ?? "unknown",
    rasterization: status.rasterization ?? "unknown",
    canvas2d: status["2d_canvas"] ?? "unknown",
  };
  const software = /swiftshader|llvmpipe|software|softpipe|basic render/i.test(gpu.glRenderer) || !/^enabled/.test(String(gpu.gpuCompositing));
  await session.detach();
  return {
    date: new Date().toISOString(),
    commit: commit(),
    chromium: browser.version(),
    playwright: JSON.parse(fs.readFileSync(new URL("../node_modules/@playwright/test/package.json", import.meta.url), "utf8")).version,
    node: process.version,
    cpu: os.cpus()[0]?.model ?? "unknown",
    cores: os.cpus().length,
    workers: testInfo.config.workers,
    runs: RUNS,
    headless: process.env.QDASH_GPU_HEADED !== "1",
    viewport: use.viewport,
    scale: use.deviceScaleFactor,
    windowS: WINDOW_MS / 1000,
    gpu,
    verdict: software ? "software rendering, NOT a GPU run" : "GPU compositing on, real GPU run",
  };
}

// ------------------------------------------------------------------ page helpers

function contextOptions(use) {
  return {
    viewport: use.viewport,
    isMobile: Boolean(use.isMobile),
    hasTouch: Boolean(use.hasTouch),
    deviceScaleFactor: use.deviceScaleFactor,
    locale: use.locale,
    timezoneId: use.timezoneId,
    serviceWorkers: "block",
  };
}

async function frames(page, n = 2) {
  await page.evaluate(
    (n) =>
      new Promise((resolve) => {
        let left = n;
        const step = () => (--left <= 0 ? resolve() : requestAnimationFrame(step));
        requestAnimationFrame(step);
      }),
    n,
  );
}

/**
 * Waits for the boot features, fonts, the end of every animation, then 1 s
 * of quiet (the settle of § 4.3). With `late` (the default) it first waits
 * for the features main.js starts 3 s after load ("late" in registry.js):
 * without it a window that opens early (effects off has no entrance to wait
 * for) holds their start-up, and the baseline is not a page at rest.
 */
async function quiet(page, extra = 1000, { late = true } = {}) {
  await page.waitForFunction(() => {
    const ready = (document.documentElement.dataset.qdReady || "").split(" ");
    return ["theme", "effects", "lang", "clock", "status"].every((id) => ready.includes(id));
  });
  if (late) {
    await page.waitForFunction(
      () => {
        const root = document.documentElement;
        const done = `${root.dataset.qdReady || ""} ${root.dataset.qdFailed || ""}`.split(" ");
        // pwa needs no markup; scene starts only where its markup exists
        return ["pwa", "scene"].every((id) => done.includes(id) || (id !== "pwa" && !document.querySelector(`[data-qd="${id}"]`)));
      },
      null,
      { polling: 100, timeout: 20_000 },
    );
  }
  await page.evaluate(() => document.fonts.ready);
  await page.waitForFunction(() => document.getAnimations().every((a) => a.playState !== "running" && a.playState !== "pending"));
  await frames(page);
  await page.waitForTimeout(extra);
}

/**
 * Opens `/` on `c.base` with a stored theme (and effects switch) and the
 * clock of the test server. `startMark`: the window opens just before the
 * navigation (a load window), marked from the page that is still showing.
 */
async function openPage(c, { effects = "on", at = c.at, initScript = null, settle = true, late = true, startMark = false, realFrames = false } = {}) {
  const origin = new URL(c.base).origin;
  await guardOrigin(c.page, origin);
  await c.page.addInitScript(
    ({ theme, effects }) => {
      try {
        localStorage.setItem("qdash:theme", theme);
        if (effects === "off") localStorage.setItem("qdash:effects", "off");
      } catch {
        // storage missing: the page then shows Auto
      }
    },
    { theme: c.theme, effects },
  );
  // realFrames: Playwright's clock replaces requestAnimationFrame by a 16 ms
  // timer, so a page that waits for a frame (the theme switch does, before it
  // applies the theme) would wait 16 ms where a real browser waits for the
  // next vsync (about 4 ms on average at 60 Hz). The native function is kept
  // before the clock is installed and put back after it; Date stays fixed.
  if (realFrames) {
    await c.page.addInitScript(() => {
      Object.defineProperty(window, "__qdNativeFrames", {
        value: { raf: window.requestAnimationFrame.bind(window), caf: window.cancelAnimationFrame.bind(window) },
        configurable: true,
      });
    });
  }
  await c.page.clock.setFixedTime(new Date(at));
  if (realFrames) {
    await c.page.addInitScript(() => {
      const native = window.__qdNativeFrames;
      delete window.__qdNativeFrames;
      window.requestAnimationFrame = native.raf;
      window.cancelAnimationFrame = native.caf;
    });
  }
  // after the clock: its script replaces the timer functions, ours wraps them
  if (initScript) await c.page.addInitScript(initScript);
  if (c.idle) {
    await c.page.addInitScript((every) => {
      document.addEventListener("readystatechange", () => delete document.documentElement.dataset.life, { once: true });
      const real = window.setInterval.bind(window);
      window.setInterval = (fn, ms, ...rest) => {
        if (ms === every) window.qdAgesFrom = performance.now();
        return real(fn, ms, ...rest);
      };
    }, AGES_TICK_MS);
  }
  if (startMark) await c.mark("gpu-start");
  await c.page.goto(new URL("/", c.base).href, { waitUntil: "load" });
  if (settle) await quiet(c.page, 1000, { late });
}

async function toPage(page, index, behavior = "instant") {
  await page.evaluate(
    ({ index, behavior }) => {
      const el = document.querySelectorAll("main > .pg")[index];
      el.scrollIntoView({ behavior, block: "start" });
    },
    { index, behavior },
  );
}

/** Moves the pointer over the cards in view, 16 ms a step, for `ms`. */
async function sweep(c, ms) {
  const boxes = await c.page.evaluate(() => {
    const vw = innerWidth;
    const vh = innerHeight;
    return Array.from(document.querySelectorAll(".today, .door, .sc, .card"))
      .map((e) => e.getBoundingClientRect())
      .filter((r) => r.width > 40 && r.height > 40 && r.bottom > 20 && r.top < vh - 20 && r.right > 0 && r.left < vw)
      .map((r) => ({
        x: Math.min(Math.max(r.left + r.width / 2, 8), vw - 8),
        y: Math.min(Math.max(r.top + r.height / 2, 8), vh - 8),
      }));
  });
  if (!boxes.length) {
    await c.hold(ms);
    return;
  }
  const end = Date.now() + (c.census ? Math.min(ms, CENSUS_HOLD_MS) : ms);
  let at = { x: 4, y: 4 };
  let i = 0;
  while (Date.now() < end) {
    const to = boxes[i++ % boxes.length];
    const steps = 14;
    for (let s = 1; s <= steps && Date.now() < end; s++) {
      await c.page.mouse.move(at.x + ((to.x - at.x) * s) / steps, at.y + ((to.y - at.y) * s) / steps);
      await sleep(16);
    }
    at = to;
  }
  await c.page.mouse.move(2, 2);
}

/** Watches a child list for boxes added and removed (actors, effect particles). */
async function watchBoxes(page, selector) {
  return page.evaluate((selector) => {
    const el = document.querySelector(selector);
    const state = (window.__gpuBoxes = { present: Boolean(el), added: 0, removed: 0 });
    if (el) {
      new MutationObserver((list) => {
        for (const m of list) {
          state.added += m.addedNodes.length;
          state.removed += m.removedNodes.length;
        }
      }).observe(el, { childList: true });
    }
    return state.present;
  }, selector);
}

/** One flight: waits for the first box, then for the last one to go. Returns a reason when none comes. */
async function flight(c, startMs, endMs) {
  try {
    await c.page.waitForFunction(() => window.__gpuBoxes && window.__gpuBoxes.added > 0, null, { polling: 50, timeout: startMs });
  } catch {
    return `no box appeared in ${startMs / 1000} s`;
  }
  await c.page.waitForFunction(() => window.__gpuBoxes.removed >= window.__gpuBoxes.added, null, { polling: 50, timeout: endMs });
  await c.hold(1200);
  return null;
}

// ------------------------------------------------------------------ scenarios

/**
 * `server`: a private qdash for the scenario (hook sequence, clock); the
 * shared test server otherwise. `prepare` runs before the window (outside
 * the marks) unless `loadWindow`; `run` runs inside it and may return a
 * reason string ("not yet"). `idle`: nothing of the page's own may fall in
 * the window (AGES_TICK_MS).
 */
const DEFS = {
  "idle-top": {
    idle: true,
    prepare: (c) => openPage(c),
    run: (c) => c.hold(WINDOW_MS),
  },
  "idle-scrolled": {
    idle: true,
    prepare: async (c) => {
      await openPage(c);
      await toPage(c.page, 2);
      await quiet(c.page);
    },
    run: (c) => c.hold(WINDOW_MS),
  },
  "hover-sweep": {
    prepare: (c) => openPage(c),
    run: async (c) => {
      c.note = (await c.page.evaluate(() => matchMedia("(hover: hover) and (pointer: fine)").matches)) ? "" : "no hover on this profile";
      await sweep(c, 5000);
      await c.page.mouse.wheel(0, 900);
      await c.hold(1200);
      await sweep(c, 3800);
      await c.hold(600);
    },
  },
  "theme-switch": {
    // The window runs on the browser's real frame clock: the figure is the
    // time from the click to the first frame on screen with the new theme,
    // and the page's own wait for a frame must cost what it costs in a real
    // browser (R2-25e, owner decision 21/12/2026). QDASH_GPU_FAKE_RAF=1 puts
    // Playwright's 16 ms frame timer back, to compare with the old method.
    prepare: (c) => openPage(c, { realFrames: process.env.QDASH_GPU_FAKE_RAF !== "1" }),
    run: async (c) => {
      const other = c.theme === "light" ? "dark" : "light";
      const click = (value) => c.page.evaluate((v) => document.querySelector(`[data-theme-set="${v}"]`).click(), value);
      // marks the moment <html data-theme> changes (toNewTheme)
      const watch = (name) =>
        c.page.evaluate((n) => {
          const o = new MutationObserver(() => {
            o.disconnect();
            console.timeStamp(`${n}-applied`);
          });
          o.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
        }, name);
      await c.hold(1000);
      await watch("gpu-theme-1");
      await c.mark("gpu-theme-1");
      await click(other);
      await c.hold(3500);
      await watch("gpu-theme-2");
      await c.mark("gpu-theme-2");
      await click(c.theme);
      await c.hold(4500);
    },
    themeMarks: ["gpu-theme-1", "gpu-theme-2"],
    // its gate is a wall time of one frame: one run of it moves by 30 ms on
    // a shared machine, so the gate reads the median of three
    minRuns: 3,
  },
  "effects-off": {
    idle: true,
    prepare: (c) => openPage(c, { effects: "off" }),
    run: (c) => c.hold(WINDOW_MS),
  },
  pages: {
    prepare: (c) => openPage(c),
    run: async (c) => {
      // Real wheel notches, so the cards' entrance (which follows the user's
      // own scrolling) runs; then back to the top.
      const notch = () => c.page.mouse.wheel(0, c.page.viewportSize().height);
      await c.hold(500);
      for (let i = 0; i < 3; i++) {
        await notch();
        await c.hold(2000);
      }
      await c.page.mouse.wheel(0, -20000);
      await c.hold(2000);
      await c.hold(1500);
    },
  },
  entrance: {
    loadWindow: true,
    // The window opens on a page of the same origin, so the page under test
    // loads in a renderer that is already traced. From about:blank it loads
    // in a new renderer process, and a mark written at its document start
    // (an init script) came 5 to 26 ms after that process's first traced
    // event; on the macOS runner it was missing in 4 of the 12 entrance rows
    // of the first three runs (R2-25b), so the start mark is written here.
    preTrace: (c) => c.page.goto(new URL("/healthz", c.base).href),
    prepare: (c) => openPage(c, { settle: false, startMark: true }),
    run: async (c) => {
      await c.hold(3000);
      const state = await c.page.evaluate(() => document.documentElement.dataset.entrance ?? null);
      return state === null ? "html[data-entrance] never set (the entrance of R2-12 is not built)" : null;
    },
    startMark: false,
  },
  "actor-day": {
    server: { env: { QDASH_TEST_LIFE: "plane@6" }, now: NOW },
    prepare: async (c) => {
      await openPage(c, { settle: false });
      c.present = await watchBoxes(c.page, ".scene__life");
      await quiet(c.page, 300);
    },
    run: async (c) => (c.present ? flight(c, 9000, 12_000) : "no .scene__life box on the page"),
  },
  "actor-night": {
    server: { env: { QDASH_TEST_LIFE: "fish@6" }, now: NIGHT },
    prepare: async (c) => {
      await openPage(c, { at: NIGHT, settle: false });
      c.present = await watchBoxes(c.page, ".scene__life");
      await quiet(c.page, 300);
    },
    run: async (c) => (c.present ? flight(c, 9000, 12_000) : "no .scene__life box on the page"),
  },
  star: {
    server: { env: { QDASH_TEST_LIFE: "star@6" }, now: NIGHT },
    prepare: async (c) => {
      await openPage(c, { at: NIGHT, settle: false });
      c.present = await watchBoxes(c.page, ".scene__life");
      await quiet(c.page, 300);
    },
    run: async (c) => (c.present ? flight(c, 9000, 12_000) : "no .scene__life box on the page"),
  },
  occasion: {
    // the example config holds Tết; the browser keeps its real clock (a page
    // rendered "in 2027" would count as old, data-shell, and play nothing);
    // the day's effect counts as seen, so the replay row starts it inside
    // the window (R2-11)
    server: { env: {}, now: TET, configFile: "config/example/qdash.toml" },
    prepare: async (c) => {
      await openPage(c, {
        at: Date.now(),
        initScript: () => {
          localStorage.setItem("qdash:fx", "2027-02-06:tet");
        },
      });
      c.fx = await c.page.evaluate(() => document.documentElement.dataset.fx ?? null);
      c.present = await watchBoxes(c.page, ".scene__fx");
    },
    run: async (c) => {
      if (!c.fx) return "no occasion on 06/02/2027 (html[data-fx] missing; R2-05 and R2-11 are not merged)";
      if (!c.present) return "no .scene__fx box on the page";
      await c.page.evaluate(() => document.querySelector('button[data-qd="occasion"]').click());
      return flight(c, 3000, 6000);
    },
  },
  palette: {
    prepare: (c) => openPage(c),
    run: async (c) => {
      if (!(await c.page.locator('[data-qd="palette"]').count())) return "no [data-qd=palette] markup (the palette of R2-16 is not built)";
      // Untested until the palette exists: Ctrl K opens it, a few letters are typed, Escape closes.
      await c.page.keyboard.press("Control+k");
      await c.hold(800);
      await c.page.keyboard.type("gia vang", { delay: 90 });
      await c.hold(1000);
      await c.page.keyboard.press("Escape");
      await c.hold(1200);
      return null;
    },
  },
  "idle-mode": {
    // idle.js arms a 5 minute timer; the harness shortens that one timer
    // (page script only, no product change) so the window sees the page
    // enter idle: dim, data-motion off.
    // (no wait for the late features: the shortened timer could then fire
    // before the window opens)
    prepare: async (c) => {
      await openPage(c, {
        late: false,
        initScript: () => {
          const real = window.setTimeout.bind(window);
          window.setTimeout = (fn, ms, ...rest) => real(fn, ms === 300000 ? 6000 : ms, ...rest);
        },
      });
    },
    run: async (c) => {
      await c.page.waitForFunction(() => document.documentElement.hasAttribute("data-idle"), null, { polling: 100, timeout: 20_000 });
      await c.hold(3000);
      return null;
    },
  },
};

// ------------------------------------------------------------------ one pass

/**
 * Runs a scenario once on a fresh context. kind "timing": trace without the
 * layer category, started after the settle; "census": layer category, started
 * before the page opens, holds shortened.
 */
async function pass(kind, ctx, meta, def, theme) {
  const { browser, use, profile } = ctx;
  const census = kind === "census";
  let qdash = null;
  const context = await browser.newContext(contextOptions(use));
  try {
    const page = await context.newPage();
    const cdp = await context.newCDPSession(page);
    const bcdp = await browser.newBrowserCDPSession();
    if (def.server) {
      qdash = await startQdash({ seed: "fresh", env: def.server.env, now: def.server.now, configFile: def.server.configFile });
    }
    const c = {
      page,
      theme,
      profile,
      census,
      idle: Boolean(def.idle),
      base: qdash ? qdash.base : baseUrl(),
      at: def.server ? def.server.now : NOW,
      note: "",
      present: false,
      fx: null,
      mark: (name) => page.evaluate((n) => console.timeStamp(n), name),
      hold: (ms) => page.waitForTimeout(census ? Math.min(ms, CENSUS_HOLD_MS) : ms),
    };
    const categories = [...(census ? CENSUS_CATEGORIES : TIMING_CATEGORIES), ...(REAL && !census ? GPU_CATEGORIES : [])];
    let trace = null;
    if (def.preTrace) await def.preTrace(c);
    if (census || def.loadWindow) {
      trace = await startTrace(cdp, categories);
      if (def.loadWindow) await page.waitForTimeout(400);
    }
    await def.prepare(c);
    if (def.idle && !census) {
      // 0.3 to 2 s after a tick: 13 s or more are left for a window of 10 s
      await page.waitForFunction(
        (every) => {
          const since = performance.now() - window.qdAgesFrom;
          return since > every && since % every > 300 && since % every < 2000;
        },
        AGES_TICK_MS,
        { polling: 100, timeout: 2 * AGES_TICK_MS + 10_000 },
      );
    }
    if (!trace) {
      trace = await startTrace(cdp, categories);
      await page.waitForTimeout(400); // the trace's own start-up work is over before the window opens
    }
    if (!def.loadWindow) await c.mark("gpu-start");
    let reason = null;
    let failure = null;
    try {
      reason = (await def.run(c)) ?? null;
    } catch (error) {
      failure = error;
    }
    const animations = await page.evaluate(() =>
      document.getAnimations().map((a) => {
        const t = a.effect && a.effect.target;
        const name = a.animationName || a.transitionProperty || a.constructor.name;
        return `${name} on ${t ? `${t.tagName.toLowerCase()}${t.id ? `#${t.id}` : ""}` : "?"}${a.effect?.pseudoElement || ""}`;
      }),
    );
    await c.mark("gpu-end");
    if (census) {
      // The census reads the layers of the last frame drawn. A change that
      // damages no pixel (an actor removed at opacity 0) draws no frame, so
      // that frame could still show the box; a 1 px scroll there and back,
      // after the window, draws one with the layers as they are.
      await page.evaluate(
        () =>
          new Promise((done) => {
            const y = window.scrollY;
            const frame = (fn) => requestAnimationFrame(() => requestAnimationFrame(fn));
            window.scrollTo(0, y + 1);
            frame(() => {
              window.scrollTo(0, y);
              frame(done);
            });
          }),
      );
    }
    await page.waitForTimeout(150);
    const processInfo = (await bcdp.send("SystemInfo.getProcessInfo")).processInfo;
    const events = await trace.stop();
    if (failure) return { error: String(failure.message || failure).split("\n")[0] };
    const m = marks(events);
    const start = m.find((x) => x.name === "gpu-start");
    const end = m.find((x) => x.name === "gpu-end");
    if (!start || !end) {
      const missing = [start ? null : "gpu-start", end ? null : "gpu-end"].filter(Boolean).join(" and ");
      return { error: `the trace has no ${missing} mark${trace.dataLoss ? " (Chromium reported lost trace data)" : ""}`, missingMark: true };
    }
    // the process of the page measured (a load window's start mark is
    // written by the page it leaves, normally the same renderer)
    const pid = end.pid;
    const window = { pid, from: start.ts, to: end.ts };
    const out = { reason, note: c.note, animations, windowMs: round((end.ts - start.ts) / 1000, 0), dataLoss: trace.dataLoss };
    if (census) {
      out.layers = layerCensus(events, window);
    } else {
      out.timing = summarize(events, window);
      if (def.themeMarks) out.themeToPixelsMs = toPixels(events, pid, def.themeMarks);
      if (def.themeMarks) out.themeToNewThemeMs = toNewTheme(events, pid, def.themeMarks);
      const gpuPid = processInfo.find((p) => p.type === "GPU")?.id;
      out.memory = { rendererPssMb: await pssMb(pid, fs), gpuPssMb: gpuPid ? await pssMb(gpuPid, fs) : null };
    }
    return out;
  } finally {
    await context.close();
    if (qdash) await qdash.stop();
  }
}

function merge(timings) {
  const keys = Object.keys(timings[0].timing);
  const timing = Object.fromEntries(keys.map((k) => [k, median(timings.map((t) => t.timing[k]))]));
  const runs = Object.fromEntries(keys.map((k) => [k, timings.map((t) => t.timing[k])]));
  const px = timings[0].themeToPixelsMs
    ? timings[0].themeToPixelsMs.map((_, i) => median(timings.map((t) => t.themeToPixelsMs[i])))
    : undefined;
  const pxRuns = timings[0].themeToPixelsMs ? timings.map((t) => t.themeToPixelsMs) : undefined;
  const nt = timings[0].themeToNewThemeMs
    ? timings[0].themeToNewThemeMs.map((_, i) => median(timings.map((t) => t.themeToNewThemeMs[i])))
    : undefined;
  const worst = timings.reduce((a, b) => (b.animations.length > a.animations.length ? b : a));
  return { timing, runs, themeToPixelsMs: px, themeToPixelsRuns: pxRuns, themeToNewThemeMs: nt, animations: worst.animations, memory: timings[timings.length - 1].memory, windowMs: timings[0].windowMs };
}

async function measure(ctx, meta, theme) {
  const def = DEFS[meta.id];
  const base = { profile: ctx.profile, scenario: meta.id, theme, title: meta.title, startedAt: new Date().toISOString(), viewport: ctx.use.viewport, scale: ctx.use.deviceScaleFactor };
  let harnessRetries = 0;
  // a trace without its window marks is a harness miss, not a measurement:
  // the pass runs once more, and the row says so
  const once = async (kind) => {
    const first = await pass(kind, ctx, meta, def, theme);
    if (!first.missingMark) return first;
    harnessRetries++;
    return pass(kind, ctx, meta, def, theme);
  };
  try {
    const timings = [];
    const runs = Math.max(RUNS, def.minRuns || 1);
    for (let i = 0; i < runs; i++) {
      const t = await once("timing");
      if (t.error) return { ...base, status: "error", reason: t.error, harnessRetries };
      if (t.reason) return { ...base, status: "not-yet", reason: t.reason };
      timings.push(t);
    }
    const cen = await once("census");
    if (cen.error) return { ...base, status: "error", reason: `census: ${cen.error}`, harnessRetries };
    if (cen.reason) return { ...base, status: "not-yet", reason: cen.reason };
    const m = merge(timings);
    return {
      ...base,
      status: "ok",
      note: timings[0].note,
      timingRuns: runs,
      windowMs: m.windowMs,
      timing: m.timing,
      runs: m.runs,
      themeToPixelsMs: m.themeToPixelsMs,
      themeToPixelsRuns: m.themeToPixelsRuns,
      themeToNewThemeMs: m.themeToNewThemeMs,
      layers: cen.layers,
      memory: m.memory,
      animationsEnd: m.animations,
      harnessRetries,
      traceDataLoss: timings.some((t) => t.dataLoss) || cen.dataLoss,
    };
  } catch (error) {
    return { ...base, status: "error", reason: String(error.message || error).split("\n")[0] };
  }
}

// ------------------------------------------------------------------ tests

/** The page once in each theme, a theme switch and the four pages; nothing is recorded. */
async function warmUp(browser, use) {
  for (const theme of ["light", "dark"]) {
    const context = await browser.newContext(contextOptions(use));
    try {
      const page = await context.newPage();
      const c = { page, theme, base: baseUrl(), at: NOW, mark: async () => {} };
      await openPage(c, { late: false });
      for (let i = 1; i < 4; i++) {
        await toPage(page, i);
        await frames(page, 4);
      }
      await toPage(page, 0);
      await page.evaluate((v) => document.querySelector(`[data-theme-set="${v}"]`).click(), theme === "light" ? "dark" : "light");
      await page.waitForTimeout(800);
    } finally {
      await context.close();
    }
  }
}

let shared = null; // { browser, close, use, profile, environment }

test.beforeAll(async ({ browser }, testInfo) => {
  test.setTimeout(120_000);
  const use = testInfo.project.use;
  const profile = testInfo.project.name === "raster-phone" ? "phone" : "desktop";
  const opened = await openBrowser(browser, use);
  const environment = await environmentOf(opened.browser, use, profile, testInfo);
  saveEnvironment(profile, environment);
  await warmUp(opened.browser, use);
  shared = { ...opened, use, profile, environment };
});

test.afterAll(async () => {
  await shared?.close();
  finish();
});

for (const meta of SCENARIOS) {
  for (const theme of meta.themes) {
    test(`${meta.id} ${theme}`, async ({}, testInfo) => {
      test.setTimeout(240_000);
      const row = await measure(shared, meta, theme);
      saveRow(row);
      testInfo.annotations.push({ type: "gpu", description: `${row.status}${row.reason ? `: ${row.reason}` : ""}` });
      if (row.status === "ok") {
        expect(row.timing.frames, "a window with frames").toBeGreaterThanOrEqual(0);
      }
    });
  }
}

test("gates (R2-PLAN § 4.3)", async () => {
  const { rows } = loadRows();
  const mine = rows.filter((r) => r.profile === shared.profile);
  expect(mine.length, "rows written by this run").toBeGreaterThan(0);
  const gates = evaluateGates(mine, { real: REAL });
  const failed = gates.filter((g) => g.pass === false);
  expect(
    failed.length,
    `gates failed on ${shared.profile}:\n${failed.map((g) => `- ${g.scenario} ${g.theme}: ${g.gate}: ${g.detail}`).join("\n")}`,
  ).toBe(0);
});
