// Accessibility (ARCHITECTURE-D0 § 9): axe-core, 0 serious or critical
// violations, on the page at rest and with each kind of overlay open. axe
// injects a script, so this context bypasses the CSP (RQ-06 Risk 5); the CSP
// itself is tested in csp.spec.mjs without the bypass.

import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { NOW, PAGES, THEMES } from "../lib/fixture.mjs";
import { scrollStops, visitAll } from "../lib/measure.mjs";
import { R2_STATES, openState, startServers, stopServers } from "../lib/r2-states.mjs";
import { startQdash } from "../lib/seed.mjs";
import { guardOrigin } from "../lib/states.mjs";
import { closePopovers, guard, label, nextFrames, open, openPopover, popoverIds, settle } from "../lib/page.mjs";

const require = createRequire(import.meta.url);
const AXE = require.resolve("axe-core/axe.min.js");
const TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa", "best-practice"];
const BLOCKING = new Set(["serious", "critical"]);

test.use({ bypassCSP: true });

async function audit(page, testInfo, scope) {
  if (!(await page.evaluate(() => "axe" in window))) await page.addScriptTag({ path: AXE });
  const result = await page.evaluate(
    async ({ tags, scope }) => {
      const r = await window.axe.run(scope ? document.querySelector(scope) : document, {
        runOnly: { type: "tag", values: tags },
        resultTypes: ["violations"],
      });
      return r.violations.map((v) => ({
        id: v.id,
        impact: v.impact,
        help: v.help,
        nodes: v.nodes.slice(0, 6).map((n) => `${n.target.join(" ")}: ${n.failureSummary.replace(/\s+/g, " ")}`),
      }));
    },
    { tags: TAGS, scope },
  );
  const minor = result.filter((v) => !BLOCKING.has(v.impact));
  if (minor.length) {
    testInfo.annotations.push({
      type: "axe minor",
      description: minor.map((v) => `${v.impact} ${v.id} (${v.nodes.length})`).join("; "),
    });
  }
  return result.filter((v) => BLOCKING.has(v.impact));
}

for (const p of PAGES) {
  for (const theme of THEMES) {
    test(`axe ${label(p, theme)}`, async ({ page }, testInfo) => {
      await guard(page);
      await open(page, p.path, { theme });
      await settle(page);
      expect(await audit(page, testInfo, null), "serious or critical axe violations at rest").toEqual([]);

      // One of each overlay kind: the theme menu, the controls sheet, the door's
      // about box (app list) and an app's about box.
      const firstAbout = await page.evaluate(
        () => document.querySelector('.tile [popover], [id^="about-"][popover]')?.id,
      );
      for (const id of ["qd-theme", "qd-controls", "about-door", firstAbout]) {
        if (!id || !(await openPopover(page, id))) continue;
        expect(await audit(page, testInfo, null), `serious or critical axe violations with #${id} open`).toEqual([]);
        await closePopovers(page);
      }
    });
  }
}

// The same page with the example config and seeded data (every card holds
// values, so the axe run sees the real text, badges and charts): every
// section with its features started, at the top and bottom, each
// popover on its own, the search with hits and the opened states.
let seeded;
test.beforeAll(async () => {
  seeded = await startQdash({ seed: "fresh", configFile: "config/example/qdash.toml" });
});
test.afterAll(async () => {
  await seeded?.stop();
});

for (const p of PAGES) {
  for (const theme of THEMES) {
    test(`axe seeded ${label(p, theme)}`, async ({ page }, testInfo) => {
      await guardOrigin(page, new URL(seeded.base).origin);
      await page.addInitScript((theme) => localStorage.setItem("qdash:theme", theme), theme);
      await page.clock.setFixedTime(new Date(NOW));
      await page.goto(new URL(p.path, seeded.base).href, { waitUntil: "load" });
      await settle(page);
      await visitAll(page);
      await settle(page);
      const stops = await scrollStops(page);
      for (const [where, y] of [
        ["top", 0],
        ["bottom", stops[stops.length - 1]],
      ]) {
        await page.evaluate((y) => window.scrollTo(0, y), y);
        await nextFrames(page);
        expect(await audit(page, testInfo, null), `serious or critical axe violations, every section loaded, scrolled to the ${where}`).toEqual([]);
      }
      await page.evaluate(() => window.scrollTo(0, 0));

      // The about boxes and popovers of the page, each audited on its own. The
      // ten app tiles and the five AI tiles share one markup: the first and the
      // last of each run stand for the rest (the contract spec opens every one).
      const checked = [];
      const same = new Set(["about-law", "about-plans", "about-stocks", "about-health", "about-passwords", "about-files", "about-photos", "about-music", "about-gemini", "about-copilot", "about-claude"]);
      const ids = (await popoverIds(page)).filter((id) => !same.has(id));
      for (const id of ids) {
        if (!(await openPopover(page, id))) continue;
        expect(await audit(page, testInfo, `#${id}`), `serious or critical axe violations inside #${id}`).toEqual([]);
        checked.push(id);
        await closePopovers(page);
      }
      expect(checked.length, "popovers audited").toBeGreaterThanOrEqual(10);

      // The search dialog with hits, then the card states a user can open.
      if (await openPopover(page, "qd-search")) {
        await page.locator("#qd-search input[type=search]").fill("a");
        await page.locator("#qd-search .srch__hits:not([hidden])").waitFor({ timeout: 5000 }).catch(() => {});
        expect(await audit(page, testInfo, null), "serious or critical axe violations with search hits").toEqual([]);
        await closePopovers(page);
      }
      const more = page.locator(".today__more").filter({ visible: true }).first();
      if (await more.count()) {
        await more.click();
        await expect(more).toHaveAttribute("aria-expanded", "true");
        expect(await audit(page, testInfo, null), "serious or critical axe violations with the Today details open").toEqual([]);
      }
      for (const toggle of await page.locator(".group__toggle").all()) await toggle.click();
      // back to the top: the shorter page leaves the scroll wherever the last
      // click left it, and axe counts a tile's "i" that has scrolled under the
      // sticky header as an obscured target
      await page.evaluate(() => window.scrollTo(0, 0));
      await nextFrames(page);
      expect(await audit(page, testInfo, null), "serious or critical axe violations with every group collapsed").toEqual([]);
    });
  }
}

// The designed 404 page (R1-17), in both languages and themes.
for (const p of PAGES) {
  for (const theme of THEMES) {
    test(`axe 404 ${label(p, theme)}`, async ({ page }, testInfo) => {
      await guard(page);
      const response = await open(page, `${p.path}no-such-page`.replace("//", "/"), { theme });
      expect(response.status()).toBe(404);
      await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("theme"));
      await page.evaluate(() => document.fonts.ready);
      await nextFrames(page);
      expect(await audit(page, testInfo, null), "serious or critical axe violations on the 404 page").toEqual([]);
    });
  }
}

// The states R2 added (lib/r2-states.mjs): the Today card, the
// three other pages with their bands, the palette, a number mid-roll, the
// hello bubble and the three occasion days. One light Vietnamese and one dark
// English run each; the occasion days keep their own theme.
test.describe("R2 states", () => {
  let servers;
  test.beforeAll(async () => {
    servers = await startServers();
  });
  test.afterAll(async () => {
    await stopServers(servers);
  });

  for (const state of R2_STATES) {
    // an occasion day keeps its own theme in both languages
    const cells = state.theme
      ? [["vi", state.theme], ["en", state.theme]]
      : [["vi", "light"], ["en", "dark"]];
    for (const [lang, theme] of cells) {
      test(`axe state ${state.id} ${lang} ${theme}`, async ({ page }, testInfo) => {
        await openState(page, servers, state, { lang, theme });
        expect(await audit(page, testInfo, null), `serious or critical axe violations in the state ${state.id}`).toEqual([]);
      });
    }
  }
});
