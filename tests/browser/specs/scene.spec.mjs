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
// Sky (owner, 20/12/2026; lib/sky.mjs): no sun or moon on any page at 390, 1440 and
// 1920; the scene is small and low and its ground spans the screen. Life on
// the 1440 overview (R2-art M3): at least one day actor and one night actor
// play there.
// Drawing (R2-01b): the first HTML draws the server's theme only; the other
// drawing waits in <template id="qd-scene-alt">. The first frame shows the
// theme's own drawing whichever side chose the theme (server, stored choice,
// Auto in the browser, an old stored page), and a switch, Auto at sunset or
// no script never shows an empty or a wrong sky.

import { expect, test } from "@playwright/test";

import { NIGHT, NOW } from "../lib/fixture.mjs";
import { baseUrl, guard, open, settle } from "../lib/page.mjs";
import { startQdash } from "../lib/seed.mjs";
import { openSky } from "../lib/sky.mjs";

const PAGE_IDS = ["overview", "markets", "calendar", "news"];

/** Sets data-test-life before the modules read it and records every decision. */
async function withLife(page, spec, { effects = "on", hidden = false, shell = "" } = {}) {
  await page.addInitScript(
    ({ spec, effects, hidden, shell }) => {
      window.__life = [];
      window.__most = 0;
      window.__hidden = hidden;
      if (effects === "off") localStorage.setItem("qdash:effects", "off");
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
    // the page's tint may still fade in (a transition, 28/12/2026)
    animations: document.getAnimations().filter((a) => !a.effect?.target?.matches(".scene, .scene__tone")).length,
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
      // from 760 px the whole scene rises by the footer's height on the news
      // page (owner, 30/12/2026): places are read inside the scene
      const top = el.parentElement.getBoundingClientRect().y;
      return [el.getAttribute("class"), el.dataset.reg || "", getComputedStyle(el).display, getComputedStyle(el).transform, Math.round(r.x), Math.round(r.height ? r.y - top : 0), Math.round(r.width), Math.round(r.height)].join(" ");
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
    const ids = await page.evaluate((all) => all.filter((id) => document.getElementById(id)), PAGE_IDS);
    for (const id of [...ids.slice(1), "overview"]) {
      await goTo(page, id);
      // the cards may make their entrance; nothing in the sky moves but the
      // page's tint (a transition) and the light behind the header's glass
      // (owner, 28/12/2026), both over in a second
      const inSky = await page.evaluate(() => document.getAnimations().filter((x) => x.effect?.target?.closest(".scene") && !x.effect.target.matches(".scene, .scene__tone")).length);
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
    // a phone shows the sky only between the header and the Today card. A
    // wide screen shows the sky above the cards of Tin tức, but since owner
    // 21/12 23:52 that page ends with the footer, over the foot of the
    // drawing: the actors of the sky fly there, the ones of the ground (the
    // river, the boat) on Thị trường, whose foot band is open
    const runs = phone
      ? [{ where: "overview", actors: theme === "light" ? ["plane", "birds"] : ["star"] }]
      : theme === "light"
        ? [
            { where: "news", actors: ["plane"] },
            { where: "markets", actors: ["boat", "birds"] },
          ]
        : [
            { where: "news", actors: ["star", "flies"] },
            { where: "markets", actors: ["fish", "duck", "flies"] },
          ];
    for (const [i, { where, actors }] of runs.entries()) {
      const p = i === 0 ? page : await page.context().newPage();
      // each due 0.5 s after the last: they queue, never overlap; the page
      // opens on its section, so a slow start cannot leave the first actor
      // over the overview's cards
      const spec = actors.map((a, i) => `${a}@${4 + i * 0.5}`).join(",");
      await guard(p);
      await withLife(p, spec);
      await open(p, where === "overview" ? "/" : `/#${where}`, { theme });
      await settle(p);
      await expect(p.locator("html")).toHaveAttribute("data-page", where);
      await waitDecisions(p, actors.length);
      const log = await lifeLog(p);
      expect(log.map((d) => d.actor)).toEqual(actors);
      // a phone has no open sky since R2-25f m5 (the Today card stands 12 px
      // under the header): its decisions are all "covered", none may overlap
      if (phone) expect(log.filter((d) => !d.played && d.why !== "covered"), "skipped for another reason").toEqual([]);
      else expect(log.filter((d) => !d.played), `skipped on ${where}`).toEqual([]);
      await expect.poll(() => rest(p), { timeout: 8000 }).toEqual({ nodes: 0, animations: 0 });
      expect(await p.evaluate(() => window.__most), "actors at once").toBeLessThanOrEqual(1);
    }
  });
}

test("an actor whose track lies behind the cards is skipped", async ({ page }, testInfo) => {
  // 1440: the plane's corner right of the Đu đỉnh card lies behind the rain
  // card on the calendar page; 390: the plane's corner lies behind the cards
  // of the overview (the boat's river runs through a gap between two cards
  // since 1.6.0, where it may sail)
  const phone = testInfo.project.name === "390";
  const actor = "plane";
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
  test.skip(phone, "a phone has no open sky for a flight since R2-25f m5");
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
  // the page in view is marked in a frame of its clock, so before it stops
  await goTo(page, "markets");
  // Stop the clock here. After install() it flows with real time, so the
  // 0.5 s between 24.5 s and the earliest actor (25 s) shrank by every
  // stall of a loaded runner, and the actor's moment is a random draw in
  // 25 to 35 s: a stall of a second failed the test one run in ten
  // (the flake of R2-S3, root cause fixed in R2-19). Paused, only runFor
  // moves it.
  await page.clock.pauseAt(new Date((await page.evaluate(() => Date.now())) + 20));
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

// one drawing for each theme (owner, 02/01/2027)
const BOXES = { day: ["day"], night: ["night"] };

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
    // features/scene.js brings the other drawing in 3 s later (28/12/2026)
    rec.waitedAtLoad = Boolean(document.getElementById("qd-scene-alt"));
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
      expect(d.waitedAtLoad, "the other drawing still waits at load").toBe(c.waiting);
    });
  }

  test("a switch brings the other drawing in the same task", async ({ page }) => {
    await openAt(page, baseUrl(), { theme: "light", at: NOW });
    await settle(page);
    expect((await drawing(page)).waitedAtLoad).toBe(true);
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

// Owner, 20/12/2026: no sun or moon on the sky of any page (the moon of
// the day is on the Today card), and a smaller, lower scene that still spans
// the screen: the drawings are 2160 units wide and 420 high (02/01/2027).

const SKY_MODES = [
  { name: "light by day", theme: "light", at: NOW },
  { name: "light at night", theme: "light", at: NIGHT },
  { name: "dark", theme: "dark", at: NOW },
];

for (const mode of SKY_MODES) {
  test(`no sun or moon on the sky of any page; the scene spans the screen, small and low (${mode.name})`, async ({ browser }, testInfo) => {
    const phone = testInfo.project.name === "390";
    // 1920 × 1080 rides along with the desktop project
    const sizes = phone ? [testInfo.project.use] : [testInfo.project.use, { viewport: { width: 1920, height: 1080 } }];
    for (const use of sizes) {
      const context = await browser.newContext({ ...use, viewport: use.viewport, locale: "vi-VN", timezoneId: "Asia/Ho_Chi_Minh", serviceWorkers: "block" });
      const page = await context.newPage();
      try {
        await guard(page);
        await open(page, "/", { theme: mode.theme, at: mode.at });
        await settle(page);
        const size = `${use.viewport.width}`;
        const ids = await page.evaluate((all) => all.filter((id) => document.getElementById(id)), PAGE_IDS);
        for (const id of ids) {
          await page.evaluate((id) => document.getElementById(id).scrollIntoView({ behavior: "instant", block: "start" }), id);
          await page.waitForTimeout(200);
          expect(await page.evaluate(openSky), `${size} ${id}: no sun or moon in the scene`).toEqual([]);
        }
        const art = await page.evaluate(() => {
          const shown = [...document.querySelectorAll(".scene > .scene__art")].find((el) => getComputedStyle(el).display !== "none");
          const r = shown.getBoundingClientRect();
          // the ground's widest shape: the river (day) or the field (night)
          const ground = [...shown.querySelectorAll("path")].map((p) => p.getBoundingClientRect()).reduce((a, b) => (b.width > a.width ? b : a));
          return { h: Math.round(r.height), vh: innerHeight, left: ground.left, right: ground.right, vw: innerWidth };
        });
        const want = phone ? 128 : (use.viewport.width * 420) / 2160;
        expect(Math.abs(art.h - want), `${size}: the art box ${art.h} px, expected about ${want}`).toBeLessThanOrEqual(1);
        expect(art.left <= 0 && art.right >= art.vw, `${size}: the ground spans the screen ${JSON.stringify(art)}`).toBe(true);
        // the Today card's moon instead, beside the date
        await page.evaluate(() => window.scrollTo(0, 0));
        await expect(page.locator(".today .tmoon").filter({ visible: true }).first()).toBeVisible();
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

// Owner, 02/01/2027: constellations in the night sky, faint, pale gold; now
// and then one lights up. They stand beside the cards, from 1760 px.
test("constellations: beside the cards on a wide screen, one lights up and goes dark again", async ({ browser }, testInfo) => {
  test.skip(testInfo.project.name !== "1440", "sets its own windows, once");
  for (const [width, motion, want] of [
    [1920, "no-preference", { shown: 4, played: true }],
    [1760, "no-preference", { shown: 4, played: true }],
    [1740, "no-preference", { shown: 0, played: false }],
    [1920, "reduce", { shown: 4, played: false }],
  ]) {
    const context = await browser.newContext({ viewport: { width, height: 950 }, reducedMotion: motion, locale: "vi-VN", timezoneId: "Asia/Ho_Chi_Minh", serviceWorkers: "block" });
    const page = await context.newPage();
    const at = `${width} ${motion}`;
    try {
      await guard(page);
      await withLife(page, "stars@4");
      await open(page, "/", { theme: "dark" });
      await settle(page);
      const seen = await page.evaluate(() => {
        const box = (el) => el.getBoundingClientRect();
        const cards = [...document.querySelectorAll("#overview .hero__body, .hdr > *")].map(box).filter((c) => c.width);
        const sky = [...document.querySelectorAll(".sao")].map(box).filter((s) => s.width);
        return { shown: sky.length, behind: sky.filter((s) => cards.some((c) => s.left < c.right && s.right > c.left && s.top < c.bottom && s.bottom > c.top)).length };
      });
      expect(seen, at).toEqual({ shown: want.shown, behind: 0 });
      const lit = () => page.evaluate(() => [...document.querySelectorAll(".sao__l")].filter((el) => Number(getComputedStyle(el).opacity) > 0).length);
      expect(await lit(), `${at}: at rest`).toBe(0);
      await waitDecisions(page, 1);
      expect((await lifeLog(page))[0].played, at).toBe(want.played);
      if (want.played) await expect.poll(lit, { message: at }).toBe(1);
      // the occasion effect waits for it (core/motion.js free()), and it leaves no claim
      const claim = () => page.locator(".is-lit").count();
      expect(await claim(), `${at}: its claim on the sky`).toBe(want.played ? 1 : 0);
      await expect.poll(lit, { message: `${at}: dark again`, timeout: 12_000 }).toBe(0);
      await expect.poll(() => rest(page)).toEqual({ nodes: 0, animations: 0 });
      expect(await claim(), `${at}: no claim left`).toBe(0);
    } finally {
      await context.close();
    }
  }
});

test("the 404 page: the whole drawing stands on the footer", async ({ browser }, testInfo) => {
  const sizes = testInfo.project.name === "390" ? [[390, 844], [360, 740]] : [[1440, 900], [1920, 950]];
  for (const [width, height] of sizes) {
    for (const theme of ["light", "dark"]) {
      const context = await browser.newContext({ ...testInfo.project.use, viewport: { width, height }, reducedMotion: "reduce", serviceWorkers: "block" });
      const page = await context.newPage();
      await guard(page);
      await open(page, "/khong-co-trang-nay", { theme });
      await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
      const at = `${width}×${height} ${theme}`;
      const got = await page.evaluate(() => {
        const art = [...document.querySelectorAll(".scene > .scene__art")].find((el) => getComputedStyle(el).display !== "none").getBoundingClientRect();
        return { foot: Math.round(document.querySelector(".foot").getBoundingClientRect().top - art.bottom), high: art.height, want: Math.max(128, (innerWidth * 420) / 2160) };
      });
      expect(got.foot, `${at}: nothing of it lies behind the footer`).toBe(0);
      expect(Math.abs(got.high - got.want), `${at}: as wide as the screen, ${got.high} px high`).toBeLessThanOrEqual(1);
      await context.close();
    }
  }
});
