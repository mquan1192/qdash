// Glass per view (06-BUDGETS, RQ-07 D2): elements and their ::before,
// ::after and ::backdrop whose computed backdrop-filter is not none, that are
// rendered and intersect the viewport, at most 3, at the top, middle and
// bottom of the page and with every popover (the theme menu, the controls
// sheet, each about box) open. R1-18 adds every screen of the page from top
// to bottom, the same page with seeded data (more cards, more rounds of
// scrolling), the search dialog, the controls sheet, the donate box and an
// about box open at the middle and bottom positions, and the 404 page.

import { expect, test } from "@playwright/test";

import { BUDGETS, NOW, PAGES, THEMES } from "../lib/fixture.mjs";
import { glassInView, scrollStops, visitAll } from "../lib/measure.mjs";
import { startQdash } from "../lib/seed.mjs";
import { guardOrigin } from "../lib/states.mjs";
import { closePopovers, guard, label, nextFrames, open, openPopover, popoverIds, settle } from "../lib/page.mjs";

async function count(page, where) {
  await nextFrames(page);
  const found = await page.evaluate(glassInView);
  expect(found.length, `glass surfaces at ${where}: ${found.join(", ")}`).toBeLessThanOrEqual(BUDGETS.glass_per_view);
  return found;
}

for (const p of PAGES) {
  for (const theme of THEMES) {
    test(`glass ${label(p, theme)}`, async ({ page }, testInfo) => {
      await guard(page);
      await open(page, p.path, { theme });
      await settle(page);
      const seen = [];
      const height = await page.evaluate(() => document.documentElement.scrollHeight - window.innerHeight);
      for (const [where, y] of [
        ["top", 0],
        ["middle", Math.round(height / 2)],
        ["bottom", height],
      ]) {
        await page.evaluate((y) => window.scrollTo(0, y), y);
        seen.push(`${where}: ${(await count(page, where)).length}`);
      }
      await page.evaluate(() => window.scrollTo(0, 0));
      for (const id of await popoverIds(page)) {
        if (!(await openPopover(page, id))) continue;
        seen.push(`#${id}: ${(await count(page, `#${id} open`)).length}`);
        await closePopovers(page);
      }
      testInfo.annotations.push({ type: "glass", description: seen.join("; ") });
    });
  }
}

// The example config with seeded data: every screen of the page, then the
// overlays that float over the middle and the bottom of it.
let seeded;
test.beforeAll(async () => {
  seeded = await startQdash({ seed: "fresh", configFile: "config/example/qdash.toml" });
});
test.afterAll(async () => {
  await seeded?.stop();
});

for (const p of PAGES) {
  // vi in the light theme, en in the dark one: the page is the same, the glass is not theme-bound.
  for (const theme of THEMES.filter((t) => t === (p.lang === "vi" ? "light" : "dark"))) {
    test(`glass seeded ${label(p, theme)}`, async ({ page }, testInfo) => {
      await guardOrigin(page, new URL(seeded.base).origin);
      await page.addInitScript((theme) => localStorage.setItem("qdash:theme", theme), theme);
      await page.clock.setFixedTime(new Date(NOW));
      await page.goto(new URL(p.path, seeded.base).href, { waitUntil: "load" });
      await settle(page);
      await visitAll(page);
      await settle(page);
      const seen = [];
      const stops = await scrollStops(page);
      for (const y of stops) {
        await page.evaluate((y) => window.scrollTo(0, y), y);
        seen.push(`${y}: ${(await count(page, `scroll ${y}`)).length}`);
      }
      // Overlays at the middle and the bottom of the page.
      const middle = stops[Math.floor(stops.length / 2)];
      for (const [where, y] of [["middle", middle], ["bottom", stops[stops.length - 1]]]) {
        for (const id of ["qd-search", "qd-controls", "qd-donate", "about-today", "about-prices"]) {
          await page.evaluate((y) => window.scrollTo(0, y), y);
          await nextFrames(page);
          if (!(await openPopover(page, id))) continue;
          seen.push(`${where} #${id}: ${(await count(page, `#${id} open at the ${where}`)).length}`);
          await closePopovers(page);
        }
      }
      // The Today details, taller than the closed card.
      await page.evaluate(() => window.scrollTo(0, 0));
      const more = page.locator(".today__more").filter({ visible: true }).first();
      if (await more.count()) {
        await more.click();
        seen.push(`details: ${(await count(page, "Today details open")).length}`);
      }
      testInfo.annotations.push({ type: "glass", description: seen.join("; ") });
    });
  }
}

// The designed 404 page.
for (const p of PAGES) {
  test(`glass 404 ${p.path}`, async ({ page }) => {
    await guard(page);
    const response = await open(page, `${p.path}no-such-page`.replace("//", "/"), { theme: "dark" });
    expect(response.status()).toBe(404);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("theme"));
    await count(page, "404 top");
  });
}
