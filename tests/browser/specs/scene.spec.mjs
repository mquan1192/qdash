// The sky backdrop and its life (R2-PLAN § 2.3, § 3.1, task R2-10).
//
// Page: <html data-page> follows the page in view, however it moved (a
// scroll, the jump bar, a key); the sky stays still (owner 19/12/2026):
// nothing in .scene moves, is transformed differently or swaps its
// drawing on a page change.
// Life: the fixed sequence of data-test-life (set here before the modules
// start, as the test-hook build prints it) plays each actor once, one at a
// time, and leaves 0 nodes and 0 animations; nothing plays under effects
// off, reduced motion, idle, a hidden tab or an old page; an actor whose
// track lies behind a card is skipped; a change of motion ends a flight at
// once. Without the hook nothing runs 3 s after load, and the first actor
// comes 25 to 35 s after it (fake clock).
// Disc (R2-S3, R2-art M2): the sun or the moon is either whole in view or
// whole under a card on every page at 390, 1440 and 1920 (never a cut
// stub), and on the overview it stands in the open sky, clear of every
// word. Life on the 1440 overview (R2-art M3): at least one day actor and
// one night actor play there.
// Drawing (R2-01b): the first HTML draws the server's theme only; the other
// drawing waits in <template id="qd-scene-alt">. The first frame shows the
// theme's own drawing whichever side chose the theme (server, stored choice,
// Auto in the browser, an old stored page), and a switch, Auto at sunset or
// no script never shows an empty or a wrong sky.

import { expect, test } from "@playwright/test";

import { NIGHT, NOW } from "../lib/fixture.mjs";
import { baseUrl, guard, open, settle } from "../lib/page.mjs";
import { startQdash } from "../lib/seed.mjs";

const PAGE_IDS = ["overview", "markets", "calendar", "news"];

/** Sets data-test-life before the modules read it and records every decision. */
async function withLife(page, spec, { effects = "on", hidden = false, shell = "" } = {}) {
  await page.addInitScript(
    ({ spec, effects, hidden, shell }) => {
      window.__life = [];
      window.__most = 0;
      window.__hidden = hidden;
      if (effects === "off") localStorage.setItem("qdash:effects", "off");
      // the mascot's first-visit hello covers a corner of the phone sky
      // (an actor then skips it, R2-11); these runs are past it
      localStorage.setItem("qdash:hint", "seen");
      Object.defineProperty(document, "visibilityState", { get: () => (window.__hidden ? "hidden" : "visible") });
      document.addEventListener("qd:life", (e) => window.__life.push(e.detail));
      document.addEventListener("readystatechange", () => {
        if (document.readyState !== "interactive") return;
        document.documentElement.dataset.testLife = spec;
        if (shell) document.documentElement.dataset.shell = shell;
        const life = document.querySelector(".scene__life");
        if (!life) return;
        new MutationObserver(() => {
          const actors = new Set(Array.from(life.children, (el) => el.getAttribute("class").split(" ")[1]));
          // a fish takes its ripple along: one actor
          actors.delete("na--ripple");
          window.__most = Math.max(window.__most, actors.size);
        }).observe(life, { childList: true });
      });
    },
    { spec, effects, hidden, shell },
  );
}

const lifeLog = (page) => page.evaluate(() => window.__life);
const rest = (page) =>
  page.evaluate(() => ({
    nodes: document.querySelectorAll(".scene__life > *").length,
    animations: document.getAnimations().length,
  }));

async function goTo(page, id) {
  await page.evaluate((id) => document.getElementById(id).scrollIntoView({ behavior: "instant", block: "start" }), id);
  await expect(page.locator("html")).toHaveAttribute("data-page", id);
}

async function waitDecisions(page, n, timeout = 20_000) {
  await page.waitForFunction((n) => window.__life.length >= n, n, { timeout });
}

test("nothing runs 3 s after load, the scene module is on", async ({ page }) => {
  await guard(page);
  await open(page, "/", { theme: "light" });
  await settle(page);
  await expect(page.locator("html")).toHaveAttribute("data-qd-ready", /\bscene\b/);
  await page.waitForTimeout(3000);
  expect(await rest(page)).toEqual({ nodes: 0, animations: 0 });
  expect(await page.evaluate(() => document.documentElement.dataset.qdFailed)).toBe("");
});

/** What the sky shows: the transform and the box of every drawing in it. */
const sky = (page) =>
  page.evaluate(() =>
    Array.from(document.querySelectorAll(".scene > :is(svg, .scene__art)"), (el) => {
      const r = el.getBoundingClientRect();
      return [el.getAttribute("class"), el.dataset.reg || "", getComputedStyle(el).display, getComputedStyle(el).transform, Math.round(r.x), Math.round(r.y), Math.round(r.width), Math.round(r.height)].join(" ");
    }),
  );

for (const theme of ["light", "dark"]) {
  test(`data-page follows the page, the sky stays still (${theme})`, async ({ page }, testInfo) => {
    await guard(page);
    await open(page, "/", { theme });
    await settle(page);
    await expect(page.locator("html")).toHaveAttribute("data-page", "overview");
    const still = await sky(page);
    expect(still.length).toBeGreaterThan(0);
    // the day drawing is the sky and the city, nothing else
    if (theme === "light") {
      const shown = await page.evaluate(() =>
        Array.from(document.querySelectorAll(".scene__art--day"))
          .filter((el) => getComputedStyle(el).display !== "none")
          .map((el) => el.getAttribute("class").split(" ").pop()),
      );
      expect(shown).toEqual(["scene__sky", "scene__city"]);
    }
    const ids = await page.evaluate((all) => all.filter((id) => document.getElementById(id)), PAGE_IDS);
    for (const id of [...ids.slice(1), "overview"]) {
      await goTo(page, id);
      // the cards may make their entrance; nothing in the sky moves
      const inSky = await page.evaluate(() => document.getAnimations().filter((x) => x.effect?.target?.closest(".scene")).length);
      expect(inSky, `animations in the sky on ${id}`).toBe(0);
      expect(await sky(page), `the sky on ${id}`).toEqual(still);
    }
    // the page a key or the jump bar brings follows too
    if (testInfo.project.name === "1440") {
      await page.locator('.hdr a[href$="#calendar"]').first().click();
      await expect(page.locator("html")).toHaveAttribute("data-page", "calendar");
      await page.keyboard.press("Home");
      await expect(page.locator("html")).toHaveAttribute("data-page", "overview");
    } else {
      await page.locator('.jump a[href$="#markets"]').click();
      await expect(page.locator("html")).toHaveAttribute("data-page", "markets");
      await page.evaluate(() => window.scrollTo(0, 0));
      await expect(page.locator("html")).toHaveAttribute("data-page", "overview");
    }
  });
}

for (const theme of ["light", "dark"]) {
  test(`the hook sequence plays each actor once, one at a time, and leaves nothing (${theme})`, async ({ page }, testInfo) => {
    const phone = testInfo.project.name === "390";
    // a phone shows the sky only between the header and the Today card;
    // a wide screen shows the drawing under the cards of Tin tức (the
    // markets cards grow into the spare height since R2-15)
    const where = phone ? "overview" : "news";
    const actors = theme === "light" ? (phone ? ["plane", "birds"] : ["plane", "boat", "birds"]) : phone ? ["star"] : ["star", "fish", "duck", "flies"];
    // each due 0.5 s after the last: they queue, never overlap; the page
    // opens on its section, so a slow start cannot leave the first actor
    // over the overview's cards
    const spec = actors.map((a, i) => `${a}@${4 + i * 0.5}`).join(",");
    await guard(page);
    await withLife(page, spec);
    await open(page, where === "overview" ? "/" : `/#${where}`, { theme });
    await settle(page);
    await expect(page.locator("html")).toHaveAttribute("data-page", where);
    await waitDecisions(page, actors.length);
    const log = await lifeLog(page);
    expect(log.map((d) => d.actor)).toEqual(actors);
    expect(log.filter((d) => !d.played), "skipped").toEqual([]);
    await expect.poll(() => rest(page), { timeout: 8000 }).toEqual({ nodes: 0, animations: 0 });
    expect(await page.evaluate(() => window.__most), "actors at once").toBe(1);
  });
}

test("an actor whose track lies behind the cards is skipped", async ({ page }, testInfo) => {
  // 1440: the plane's corner right of the Đu đỉnh card lies behind the rain
  // card on the calendar page; 390: the boat's river lies behind the cards
  // of the overview
  const phone = testInfo.project.name === "390";
  const actor = phone ? "boat" : "plane";
  await guard(page);
  await withLife(page, `${actor}@1.5`);
  await open(page, phone ? "/" : "/#calendar", { theme: "light" });
  await settle(page);
  await waitDecisions(page, 1);
  expect(await lifeLog(page)).toEqual([{ actor, played: false, why: "covered" }]);
  expect(await rest(page)).toEqual({ nodes: 0, animations: 0 });
});

for (const [name, opts, reduced] of [
  ["effects off", { effects: "off" }, false],
  ["reduced motion", {}, true],
  ["a hidden tab", { hidden: true }, false],
  ["an old page (data-shell)", { shell: "old" }, false],
]) {
  test(`no actor under ${name}`, async ({ page }) => {
    if (reduced) await page.emulateMedia({ reducedMotion: "reduce" });
    await guard(page);
    await withLife(page, "star@1.5,plane@1.6", opts);
    await open(page, "/", { theme: "dark" });
    await waitDecisions(page, 2);
    const log = await lifeLog(page);
    expect(log.filter((d) => d.played)).toEqual([]);
    expect(log.find((d) => d.actor === "star").why).toBe("rules");
    expect(await rest(page)).toEqual({ nodes: 0, animations: 0 });
  });
}

test("a change of motion ends the flight at once", async ({ page }, testInfo) => {
  const phone = testInfo.project.name === "390";
  await guard(page);
  await withLife(page, phone ? "plane@3" : "duck@3");
  await open(page, phone ? "/" : "/#markets", { theme: phone ? "light" : "dark" });
  await settle(page);
  await waitDecisions(page, 1);
  expect((await lifeLog(page))[0].played).toBe(true);
  expect((await rest(page)).nodes).toBeGreaterThan(0);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect.poll(() => rest(page), { timeout: 2000 }).toEqual({ nodes: 0, animations: 0 });
});

test("idle: no actor, and the first actor of an ordinary day comes 25 to 35 s after load", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name === "390", "the timing is the same at both widths");
  await guard(page);
  await page.addInitScript(() => {
    window.__actors = 0;
    document.addEventListener("readystatechange", () => {
      if (document.readyState !== "interactive") return;
      const life = document.querySelector(".scene__life");
      // a probe that flies has lost its class when the observer runs
      new MutationObserver((list) => {
        for (const m of list) for (const n of m.addedNodes) if (!n.classList.contains("is-probe")) window.__actors++;
      }).observe(life, { childList: true });
    });
  });
  await page.clock.install({ time: new Date("2026-12-17T03:12:00Z") });
  await page.addInitScript(() => localStorage.setItem("qdash:theme", "light"));
  await page.goto(new URL("/", process.env.QDASH_BASE_URL).href, { waitUntil: "load" });
  await expect(page.locator("html")).toHaveAttribute("data-life", /^\d+ \d+$/);
  await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("scene"));
  // Stop the clock here. After install() it flows with real time, so the
  // 0.5 s between 24.5 s and the earliest actor (25 s) shrank by every
  // stall of a loaded runner, and the actor's moment is a random draw in
  // 25 to 35 s: a stall of a second failed the test one run in ten
  // (the flake of R2-S3, root cause fixed in R2-19). Paused, only runFor
  // moves it.
  await page.clock.pauseAt(new Date((await page.evaluate(() => Date.now())) + 20));
  await goTo(page, "markets");
  const seen = () => page.evaluate(() => window.__actors);
  // the page's own clock is past 3 s here (the scene loads late): run it
  // to 24.5 s after load, not 24 s from now: since R2-S3 an actor
  // can fly on the markets page (the scene band)
  const t0 = await page.evaluate(() => performance.now());
  await page.clock.runFor(Math.max(0, Math.round(24_500 - t0)));
  expect(await seen(), "before 25 s").toBe(0);
  await page.clock.runFor(12_000);
  await expect.poll(seen, { timeout: 3000 }).toBeGreaterThan(0);
  // idle after five minutes: the flight ends, no timer brings another
  await page.clock.runFor(5 * 60 * 1000);
  await expect(page.locator("html")).toHaveAttribute("data-motion", "off");
  const before = await seen();
  await page.clock.runFor(10 * 60 * 1000);
  expect(await seen(), "actors while idle").toBe(before);
  expect(await rest(page)).toEqual({ nodes: 0, animations: 0 });
});

// ------------------------------------------------------------------ drawing

const BOXES = { day: ["day", "day"], night: ["night", "night", "night"] };

/**
 * Records the drawing of every frame until two frames after load (frames that
 * hold a drawing in the sky) and the drawing at each later theme change.
 */
function drawingRecorder() {
  const drawn = () =>
    Array.from(document.querySelectorAll(".scene > .scene__art"))
      .filter((el) => getComputedStyle(el).display !== "none")
      .map((el) => (el.classList.contains("scene__art--night") ? "night" : "day"));
  const rec = (window.__drawing = { frames: [], changes: [], drawn });
  let after = -1; // frames recorded after load
  const frame = () => {
    if (document.querySelector(".scene > .scene__art")) {
      rec.frames.push({ theme: document.documentElement.dataset.theme, drawn: drawn() });
    }
    if (after < 0 || after++ < 2) requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
  window.addEventListener("load", () => {
    after = 0;
    let last = document.documentElement.dataset.theme;
    new MutationObserver(() => {
      const theme = document.documentElement.dataset.theme;
      if (theme === last) return;
      last = theme;
      rec.changes.push({ theme, drawn: drawn() });
    }).observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
  });
}

const drawing = (page) =>
  page.evaluate(() => ({
    ...window.__drawing,
    now: window.__drawing.drawn(),
    waiting: Boolean(document.getElementById("qd-scene-alt")),
    shell: document.documentElement.dataset.shell || "",
  }));

/** Every frame with a drawing in the sky shows some of the theme's own boxes, none of the other. */
function expectFrames(frames, kind) {
  expect(frames.length, "frames with a drawing up to load").toBeGreaterThan(0);
  const bad = frames.filter((f) => !f.drawn.length || f.drawn.some((d) => d !== kind));
  expect(bad, "frames with an empty or a wrong sky").toEqual([]);
}

/** The sun and the render time the server prints on <html>. */
async function sunOf(base) {
  const html = await (await fetch(new URL("/", base))).text();
  const num = (name) => Number(html.match(new RegExp(`data-${name}="(\\d+)"`))[1]);
  return { sunrise: num("sunrise"), sunset: num("sunset"), rendered: num("rendered") };
}

async function openAt(page, base, { theme, at }) {
  await page.addInitScript((theme) => {
    if (theme) localStorage.setItem("qdash:theme", theme);
  }, theme);
  await page.addInitScript(drawingRecorder);
  if (at) await page.clock.setFixedTime(new Date(at));
  await page.goto(new URL("/", base).href, { waitUntil: "load" });
}

test.describe("the drawing of the theme", () => {
  let night = null;
  test.beforeAll(async () => {
    night = await startQdash({ now: NIGHT });
  });
  test.afterAll(async () => {
    if (night) await night.stop();
  });

  for (const c of [
    { server: "day", pref: "light", expected: "day", waiting: true },
    { server: "day", pref: "dark", expected: "night", waiting: false },
    { server: "night", pref: null, expected: "night", waiting: true },
    { server: "night", pref: "light", expected: "day", waiting: false },
  ]) {
    test(`every frame: server ${c.server}, choice ${c.pref || "auto"}`, async ({ page }) => {
      const base = c.server === "day" ? baseUrl() : night.base;
      await openAt(page, base, { theme: c.pref, at: c.server === "day" ? NOW : NIGHT });
      await settle(page);
      const d = await drawing(page);
      expectFrames(d.frames, c.expected);
      expect(d.now, "drawing at rest").toEqual(BOXES[c.expected]);
      // the server's own theme leaves the other drawing inert in its template
      expect(d.waiting, "the other drawing still waits").toBe(c.waiting);
    });
  }

  test("a switch brings the other drawing in the same task", async ({ page }) => {
    await openAt(page, baseUrl(), { theme: "light", at: NOW });
    await settle(page);
    expect((await drawing(page)).waiting).toBe(true);
    for (const t of ["dark", "light", "dark"]) {
      await page.evaluate((t) => document.querySelector(`[data-theme-set="${t}"]`).click(), t);
      await expect(page.locator("html")).toHaveAttribute("data-theme", t);
    }
    const d = await drawing(page);
    expect(d.changes.map((x) => [x.theme, x.drawn])).toEqual([
      ["dark", BOXES.night],
      ["light", BOXES.day],
      ["dark", BOXES.night],
    ]);
    expect(d.waiting).toBe(false);
  });

  test("Auto at sunset: the night drawing comes with the dark theme", async ({ page }) => {
    const sun = await sunOf(baseUrl());
    await page.addInitScript(drawingRecorder);
    await page.clock.install({ time: new Date((sun.sunset - 30) * 1000) });
    await page.goto(new URL("/", baseUrl()).href, { waitUntil: "load" });
    await settle(page);
    expect((await drawing(page)).now).toEqual(BOXES.day);
    await page.clock.runFor(90_000);
    await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
    const d = await drawing(page);
    expect(d.changes, "the theme changes").toEqual([{ theme: "dark", drawn: BOXES.night }]);
  });

  test("an old stored page opened at night shows the night drawing", async ({ page }) => {
    const sun = await sunOf(baseUrl());
    // 10 minutes or more after the render, at night by the page's own sun
    let at = sun.rendered + 600;
    while ((((at - sun.sunrise) % 86400) + 86400) % 86400 < sun.sunset - sun.sunrise + 600) at += 600;
    await openAt(page, baseUrl(), { theme: null, at: at * 1000 });
    await settle(page);
    const d = await drawing(page);
    expect(d.shell).toBe("old");
    expectFrames(d.frames, "night");
    expect(d.now).toEqual(BOXES.night);
  });

  test("without script the server's theme and its drawing", async ({ browser }, testInfo) => {
    const context = await browser.newContext({ viewport: testInfo.project.use.viewport, javaScriptEnabled: false });
    try {
      for (const [base, expected] of [
        [baseUrl(), "day"],
        [night.base, "night"],
      ]) {
        const page = await context.newPage();
        await page.goto(new URL("/", base).href, { waitUntil: "load" });
        const shown = await page.evaluate(() =>
          Array.from(document.querySelectorAll(".scene > .scene__art"))
            .filter((el) => getComputedStyle(el).display !== "none")
            .map((el) => (el.classList.contains("scene__art--night") ? "night" : "day")),
        );
        expect(shown, base).toEqual(BOXES[expected]);
        await page.close();
      }
    } finally {
      await context.close();
    }
  });
});

// ------------------------------------------------------------------ R2-S3

/**
 * Runs in the page: the drawn sun or moon and what lies over it. Points on
 * the disc are "covered" when the element over them (or one of its
 * ancestors up to <main>) paints a background or filters its backdrop: a
 * card, a bar, the header. Text over the disc is listed apart (the open
 * sky block of Today has no background, its words must not touch it).
 */
function discState() {
  const sun = document.querySelector('.scene__sky circle[r="30"]');
  const el = sun && sun.checkVisibility() ? sun : document.querySelector('.sn--sky circle[r="25"]');
  const b = el.getBoundingClientRect();
  const cx = b.left + b.width / 2;
  const cy = b.top + b.height / 2;
  const r = b.width / 2;
  const painted = (node) => {
    for (let e = node; e && e !== document.body && e.tagName !== "MAIN"; e = e.parentElement) {
      const cs = getComputedStyle(e);
      const a = (cs.backgroundColor.match(/[\d.]+/g) || []).map(Number);
      const alpha = a.length > 3 ? a[3] : a.length === 3 ? 1 : 0;
      if (alpha > 0 || cs.backgroundImage !== "none" || cs.backdropFilter !== "none") {
        // the Today block's scrim is a shade on the sky, not a surface
        if (e.classList.contains("today")) continue;
        return e.className || e.tagName;
      }
    }
    return "";
  };
  const points = [[0, 0]];
  for (let i = 0; i < 12; i++) {
    const t = (i / 12) * 2 * Math.PI;
    points.push([Math.cos(t) * r * 0.92, Math.sin(t) * r * 0.92], [Math.cos(t) * r * 0.5, Math.sin(t) * r * 0.5]);
  }
  let open = 0;
  let covered = 0;
  let outside = 0;
  const over = new Set();
  for (const [dx, dy] of points) {
    const x = cx + dx;
    const y = cy + dy;
    if (x < 0 || y < 0 || x >= innerWidth || y >= innerHeight) {
      outside++;
      continue;
    }
    const by = painted(document.elementFromPoint(x, y));
    if (by) {
      covered++;
      over.add(by);
    } else open++;
  }
  // words whose glyph boxes touch the disc's box (with a 4 px margin)
  const words = [];
  if (open) {
    const walker = document.createTreeWalker(document.querySelector("main"), NodeFilter.SHOW_TEXT);
    const range = document.createRange();
    for (let n = walker.nextNode(); n; n = walker.nextNode()) {
      if (!n.textContent.trim() || !n.parentElement.checkVisibility()) continue;
      range.selectNodeContents(n);
      for (const q of range.getClientRects()) {
        if (q.right > b.left - 4 && q.left < b.right + 4 && q.bottom > b.top - 4 && q.top < b.bottom + 4) {
          words.push(n.textContent.trim().slice(0, 30));
          break;
        }
      }
    }
  }
  return { box: [Math.round(b.left), Math.round(b.top), Math.round(b.width)], open, covered, outside, over: [...over], words };
}

const DISC_MODES = [
  { name: "light by day", theme: "light", at: NOW },
  { name: "light at night", theme: "light", at: NIGHT },
  { name: "dark", theme: "dark", at: NOW },
];

for (const mode of DISC_MODES) {
  test(`the sun or the moon is whole or hidden on every page, never cut (${mode.name})`, async ({ browser }, testInfo) => {
    const phone = testInfo.project.name === "390";
    // 1920 × 1080 rides along with the desktop project
    const sizes = phone ? [testInfo.project.use] : [testInfo.project.use, { viewport: { width: 1920, height: 1080 } }];
    for (const use of sizes) {
      const context = await browser.newContext({ ...use, viewport: use.viewport, locale: "vi-VN", timezoneId: "Asia/Ho_Chi_Minh", serviceWorkers: "block" });
      const page = await context.newPage();
      try {
        await guard(page);
        await page.addInitScript(() => localStorage.setItem("qdash:hint", "seen"));
        await open(page, "/", { theme: mode.theme, at: mode.at });
        await settle(page);
        const size = `${use.viewport.width}`;
        const ids = await page.evaluate((all) => all.filter((id) => document.getElementById(id)), PAGE_IDS);
        for (const id of ids) {
          await page.evaluate((id) => document.getElementById(id).scrollIntoView({ behavior: "instant", block: "start" }), id);
          await page.waitForTimeout(300);
          const d = await page.evaluate(discState);
          const where = `${size} ${id}: ${JSON.stringify(d)}`;
          expect(d.open === 0 || d.covered === 0, `whole or hidden, ${where}`).toBe(true);
          if (d.open) expect(d.outside, `not cut by the screen's edge, ${where}`).toBe(0);
          expect(d.words, `no word over the disc, ${where}`).toEqual([]);
          // the overview: in the open sky beside the clock
          if (id === "overview") {
            expect(d.covered, `in view on the overview, ${where}`).toBe(0);
            if (!phone) {
              const clock = await page.locator(".clock").boundingBox();
              expect(d.box[1] < clock.y + clock.height && d.box[1] + d.box[2] > clock.y, `beside the clock, ${where}`).toBe(true);
            }
          }
        }
      } finally {
        await context.close();
      }
    }
  });
}

for (const [theme, actors] of [
  ["light", ["plane", "boat", "birds"]],
  ["dark", ["star", "fish", "duck", "flies"]],
]) {
  test(`the 1440 overview: a ${theme === "light" ? "day" : "night"} actor plays`, async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "the desktop overview (R2-art M3)");
    await guard(page);
    await withLife(page, actors.map((a, i) => `${a}@${4 + i * 0.5}`).join(","));
    await open(page, "/", { theme });
    await settle(page);
    await expect(page.locator("html")).toHaveAttribute("data-page", "overview");
    await waitDecisions(page, actors.length);
    const log = await lifeLog(page);
    expect(log.filter((d) => d.played).length, JSON.stringify(log)).toBeGreaterThan(0);
    await expect.poll(() => rest(page), { timeout: 8000 }).toEqual({ nodes: 0, animations: 0 });
  });
}
