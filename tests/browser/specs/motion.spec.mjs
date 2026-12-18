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
