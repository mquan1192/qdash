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

import { expect, test } from "@playwright/test";

import { guard, open, settle } from "../lib/page.mjs";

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
    // one region of the day drawing: the overview's
    if (theme === "light") {
      const shown = await page.evaluate(() =>
        Array.from(document.querySelectorAll(".scene__reg"))
          .filter((el) => getComputedStyle(el).display !== "none")
          .map((el) => el.dataset.reg),
      );
      expect(shown).toEqual(["overview"]);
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
  // 1440: the plane crosses the overview's sky behind the cards; 390: the
  // boat's river lies behind the cards of the overview
  const actor = testInfo.project.name === "390" ? "boat" : "plane";
  await guard(page);
  await withLife(page, `${actor}@1.5`);
  await open(page, "/", { theme: "light" });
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
  await goTo(page, "markets");
  const seen = () => page.evaluate(() => window.__actors);
  await page.clock.runFor(24_000);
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
