// Motion at rest (ARCHITECTURE-D0 § 9, RQ-07 D2): after 3 s without input,
// document.getAnimations() is empty. A finished fill-forwards animation stays
// in the list (RQ-07 finding 9), so it fails too. Both motion settings the
// system can ask for are covered; effects off is "nothing at all" by rule.
// R1-18 adds, on the example config with seeded data (every card full): the
// same rest check at the top, the middle and the bottom of the page after a
// walk through every section; interactions (popovers, theme, groups, search)
// that leave nothing running under reduced motion and, at once, under effects
// off; and idle mode (dimmed, motion off, polling paused, woken by input).

import { expect, test } from "@playwright/test";

import { BUDGETS, NOW, PAGES, THEMES } from "../lib/fixture.mjs";
import { animationsNow, scrollStops, visitAll } from "../lib/measure.mjs";
import { closePopovers, guard, label, nextFrames, open, openPopover, settle } from "../lib/page.mjs";
import { startQdash } from "../lib/seed.mjs";
import { guardOrigin } from "../lib/states.mjs";

for (const reducedMotion of ["no-preference", "reduce"]) {
  test.describe(`motion ${reducedMotion}`, () => {
    test.use({ reducedMotion });
    for (const p of PAGES) {
      for (const theme of THEMES) {
        test(`animations idle ${label(p, theme)}`, async ({ page }) => {
          await guard(page);
          await open(page, p.path, { theme });
          await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("status"));
          // No pointer, key, scroll or wheel from here on.
          await page.waitForTimeout(3000);
          const running = await page.evaluate(() =>
            document.getAnimations().map((a) => {
              const t = a.effect && a.effect.target;
              const name = a.animationName || a.transitionProperty || a.constructor.name;
              const where = t ? `${t.tagName.toLowerCase()}${t.id ? `#${t.id}` : ""}.${String(t.className).split(" ")[0]}` : "?";
              const timing = a.effect ? a.effect.getComputedTiming() : {};
              return `${name} on ${where}${a.effect?.pseudoElement || ""}: ${a.playState}, iterations ${timing.iterations}`;
            }),
          );
          expect(running.length, `animations after 3 s idle:\n${running.join("\n")}`).toBeLessThanOrEqual(
            BUDGETS.animations_idle,
          );
        });
      }
    }
  });
}

let seeded;
test.beforeAll(async () => {
  seeded = await startQdash({ seed: "fresh", configFile: "config/example/qdash.toml" });
});
test.afterAll(async () => {
  await seeded?.stop();
});

async function openSeeded(page, p, { theme = "light", clock = false } = {}) {
  await guardOrigin(page, new URL(seeded.base).origin);
  await page.addInitScript((theme) => localStorage.setItem("qdash:theme", theme), theme);
  if (clock) await page.clock.install({ time: new Date(NOW) });
  else await page.clock.setFixedTime(new Date(NOW));
  await page.goto(new URL(p.path, seeded.base).href, { waitUntil: "load" });
}

/** The animations running after `ms` without input, as a failure message ("" when none). */
async function idleFor(page, ms, where) {
  await page.waitForTimeout(ms);
  const running = await page.evaluate(animationsNow);
  return running.length > BUDGETS.animations_idle ? `${where}: ${running.join("; ")}` : "";
}

for (const reducedMotion of ["no-preference", "reduce"]) {
  test.describe(`motion seeded ${reducedMotion}`, () => {
    test.use({ reducedMotion });
    // One language per mode (the page is the same; the rest above covers the top
    // of both): vi under no-preference, en under reduce.
    for (const p of PAGES.filter((p) => p.lang === (reducedMotion === "reduce" ? "en" : "vi"))) {
      test(`animations idle at the bottom and the middle of the page ${p.path}`, async ({ page }) => {
        await openSeeded(page, p, { theme: p.lang === "vi" ? "light" : "dark" });
        await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("status"));
        // Walk down through every section (no waiting), then rest 3 s at the
        // bottom and 3 s at the middle with no input in between.
        await visitAll(page);
        const stops = await scrollStops(page);
        for (const y of stops) {
          await page.evaluate((y) => window.scrollTo(0, y), y);
          await nextFrames(page);
        }
        const problems = [await idleFor(page, 3000, "bottom after 3 s")];
        await page.evaluate((y) => window.scrollTo(0, y), stops[Math.floor(stops.length / 2)]);
        problems.push(await idleFor(page, 3000, "middle after 3 s"));
        expect(problems.filter(Boolean), "animations still running at rest").toEqual([]);
      });
    }
  });
}

/** Does something on each section and returns what is still animating `settleMs` after each step. */
async function interact(page, settleMs) {
  const left = [];
  const check = async (what) => {
    if (settleMs) await page.waitForTimeout(settleMs);
    else await nextFrames(page);
    const running = await page.evaluate(animationsNow);
    if (running.length) left.push(`${what}: ${running.join("; ")}`);
  };
  for (const id of ["qd-search", "qd-controls", "about-today", "qd-donate"]) {
    if (await openPopover(page, id)) {
      await check(`#${id} open`);
      await closePopovers(page);
      await check(`#${id} closed`);
    }
  }
  const all = await scrollStops(page);
  const stops = [all[0], all[Math.floor(all.length / 2)], all[all.length - 1]];
  for (const y of stops) {
    // Keep the pointer off the page's hover popovers (the door legend): what the
    // pointer opens on its way is not what this step measures.
    await page.mouse.move(0, 0);
    await page.evaluate((y) => window.scrollTo(0, y), y);
    await check(`scroll ${y}`);
  }
  await page.mouse.move(0, 0);
  await page.evaluate(() => window.scrollTo(0, 0));
  const toggle = page.locator(".group__toggle").first();
  await toggle.click();
  await check("group closed");
  await toggle.click();
  await check("group opened");
  const more = page.locator(".today__more").filter({ visible: true }).first();
  if (await more.count()) {
    await more.click();
    await check("Today details open");
    await more.click();
    await check("Today details closed");
  }
  return left;
}

for (const p of PAGES.filter((p) => p.lang === "vi")) {
  // Reduced motion allows a short fade; a moment later nothing may run.
  test.describe("motion seeded reduced interactions", () => {
    test.use({ reducedMotion: "reduce" });
    test(`reduced motion: nothing runs after each interaction ${p.path}`, async ({ page }) => {
      await openSeeded(page, p);
      await settle(page);
      await visitAll(page);
      await page.evaluate(() => window.scrollTo(0, 0));
      expect(await page.evaluate(() => document.documentElement.dataset.motion)).toBe("reduced");
      expect(await interact(page, 300), "animations left after interactions under reduced motion").toEqual([]);
    });
  });

  // Effects off is nothing at all: not even for a frame after the action.
  test(`effects off: nothing runs, not even after an interaction ${p.path}`, async ({ page }) => {
    await openSeeded(page, p, { theme: "dark" });
    await settle(page);
    await visitAll(page);
    expect(await openPopover(page, "qd-controls")).toBe(true);
    await page.locator('#qd-controls [data-qd="effects"]').click();
    await expect(page.locator("html")).toHaveAttribute("data-motion", "off");
    await closePopovers(page);
    await nextFrames(page);
    expect(await page.evaluate(animationsNow), "animations the moment effects went off").toEqual([]);
    expect(await interact(page, 0), "animations running right after an interaction with effects off").toEqual([]);
    // and it holds through a theme change
    await page.evaluate(() => document.querySelector('#qd-theme [data-theme-set="light"], #qd-controls [data-theme-set="light"]')?.click());
    await nextFrames(page);
    expect(await page.evaluate(animationsNow), "animations after a theme change with effects off").toEqual([]);
  });

  // Idle (A6): after five minutes without input the page dims, motion is off
  // and polling stops; any input wakes it.
  test(`idle (vi): dimmed, motion off, nothing runs, any input wakes ${p.path}`, async ({ page }) => {
    const api = [];
    page.on("request", (r) => {
      if (new URL(r.url()).pathname.startsWith("/api/")) api.push(Date.now());
    });
    await openSeeded(page, p, { clock: true });
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("idle"), null, { polling: 100 });
    await expect(page.locator("html")).toHaveAttribute("data-motion", "full");
    await page.clock.runFor(5 * 60 * 1000 + 2000);
    await expect(page.locator("html")).toHaveAttribute("data-motion", "off");
    await expect(page.locator("html")).toHaveAttribute("data-idle", /.*/);
    await nextFrames(page);
    expect(await page.evaluate(animationsNow), "animations while idle").toEqual([]);
    // Polling is paused: a further hour of page time asks the server for nothing.
    const polled = api.length;
    await page.clock.runFor(60 * 60 * 1000);
    expect(api.length - polled, "/api/* requests while idle").toBe(0);
    // Any input wakes it.
    await page.mouse.move(40, 40);
    await expect(page.locator("html")).toHaveAttribute("data-motion", "full");
    await expect(page.locator("html")).not.toHaveAttribute("data-idle", /.*/);
  });
}

// Layout v3 (owner 18/12/2026; features/cardfx.js): the cards of a page rise
// once when the user scrolls the page into view, transform and opacity only
// (no layout shift), and leave nothing behind; a soft glow follows a fine
// pointer over the glass cards. Neither runs under reduced motion; without
// script every card is simply there.
test.describe("card effects (layout v3)", () => {
  /** Layout shifts from now on (the page's own, not after input). */
  const watchShifts = (page) =>
    page.evaluate(() => {
      window.__qdShifts = [];
      new PerformanceObserver((list) => {
        for (const e of list.getEntries()) if (!e.hadRecentInput) window.__qdShifts.push(e.value);
      }).observe({ type: "layout-shift" });
    });

  test("entrance: the markets cards rise once on a wheel scroll, then nothing is left", async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "a wheel scroll on a desktop");
    await openSeeded(page, PAGES[0]);
    await settle(page);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("cardfx"));
    const cards = page.locator("#markets .pg__grid > *");
    const n = await cards.count();
    expect(n).toBeGreaterThan(1);
    // off screen: waiting, transparent and a little lower
    for (let i = 0; i < n; i++) await expect(cards.nth(i)).toHaveAttribute("data-rv", "wait");
    expect(await cards.first().evaluate((el) => getComputedStyle(el).opacity)).toBe("0");
    await watchShifts(page);
    await page.mouse.move(700, 450);
    await page.mouse.wheel(0, 400);
    await expect(cards.first()).toHaveAttribute("data-rv", "in");
    // staggered: a later card starts later
    const delays = await cards.evaluateAll((els) => els.map((el) => getComputedStyle(el).transitionDelay));
    expect(delays[1], "staggered").not.toBe(delays[0]);
    // done: no attribute, no index, nothing running, no shift
    for (let i = 0; i < n; i++) await expect(cards.nth(i)).not.toHaveAttribute("data-rv", /.*/, { timeout: 4000 });
    expect(await cards.first().evaluate((el) => el.style.getPropertyValue("--rv-i"))).toBe("");
    expect(await page.evaluate(animationsNow), "animations after the entrance").toEqual([]);
    expect(await page.evaluate(() => window.__qdShifts.reduce((a, b) => a + b, 0)), "layout shift of the entrance").toBe(0);
  });

  test("entrance: none under reduced motion, none without script", async ({ page, browser }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "one width is enough");
    await page.emulateMedia({ reducedMotion: "reduce" });
    await openSeeded(page, PAGES[0]);
    await settle(page);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("cardfx"));
    expect(await page.locator("[data-rv]").count(), "nothing waits under reduced motion").toBe(0);
    const context = await browser.newContext({ javaScriptEnabled: false, viewport: { width: 1440, height: 900 } });
    const bare = await context.newPage();
    await bare.goto(new URL("/", seeded.base).href);
    const hidden = await bare.locator("#markets .pg__grid > *").evaluateAll((els) => els.filter((el) => getComputedStyle(el).opacity !== "1").length);
    expect(hidden, "every card visible without script").toBe(0);
    await context.close();
  });

  test("glow: follows a mouse over a glass card, off under reduced motion and on touch", async ({ page }, testInfo) => {
    await openSeeded(page, PAGES[0]);
    await settle(page);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("cardfx"));
    const today = page.locator(".today");
    const b = await today.boundingBox();
    if (testInfo.project.name === "390") {
      // touch: no glow layer at all
      await today.tap({ position: { x: 20, y: 20 } }).catch(() => {});
      expect(await page.locator(".glow").count(), "no glow on touch").toBe(0);
      return;
    }
    await page.mouse.move(b.x + 40, b.y + 40);
    await page.mouse.move(b.x + 60, b.y + 50);
    const layer = today.locator(":scope > .glow > span");
    await expect(layer).toHaveCount(1);
    const at = () => layer.evaluate((el) => [el.style.getPropertyValue("--gx"), el.style.getPropertyValue("--gy")]);
    await expect.poll(at).toEqual(["60px", "50px"]);
    await page.mouse.move(b.x + 160, b.y + 90);
    await expect.poll(at).toEqual(["160px", "90px"]);
    expect(await today.evaluate((el) => getComputedStyle(el.querySelector(":scope > .glow")).opacity)).not.toBe("0");
    // the layer moves nothing: the card keeps its box
    const after = await today.boundingBox();
    expect([after.x, after.y, after.width, after.height]).toEqual([b.x, b.y, b.width, b.height]);
    // reduced motion: the glow goes
    await page.mouse.move(0, 0);
    await page.emulateMedia({ reducedMotion: "reduce" });
    await expect(page.locator("html")).toHaveAttribute("data-motion", "reduced");
    await page.mouse.move(b.x + 40, b.y + 40);
    await page.waitForTimeout(400);
    const glow = today.locator(":scope > .glow");
    expect(await glow.evaluate((el) => getComputedStyle(el).opacity), "no glow under reduced motion").toBe("0");
  });
});
