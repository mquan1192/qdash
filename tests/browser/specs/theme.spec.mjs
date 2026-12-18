// Theme on load (ARCHITECTURE-D0 § 9): for each stored preference the first
// rendered frame already has the final theme. The system colour scheme is set
// to the opposite of the expected theme, so a page that waited for its
// modules, or followed the media query, would show a wrong frame.
//
// Method: an init script (it runs before any page script, also under the
// CSP: RQ-07 finding 8) records every change of <html data-theme>, the theme
// and body colour in the first animation frame, and the first-paint time.

import { expect, test } from "@playwright/test";

import { NIGHT, NOW, PAGES } from "../lib/fixture.mjs";
import { guard, open, settle } from "../lib/page.mjs";

const CASES = [
  { pref: "light", at: NOW, expected: "light" },
  { pref: "dark", at: NOW, expected: "dark" },
  { pref: null, at: NOW, expected: "light", name: "auto, day" },
  { pref: null, at: NIGHT, expected: "dark", name: "auto, night" },
];

function recorder() {
  const rec = { changes: [], first: null };
  window.__qdTheme = rec;
  new MutationObserver((list) => {
    for (const m of list) {
      if (m.target === document.documentElement) {
        rec.changes.push({ value: document.documentElement.dataset.theme, at: performance.now() });
      }
    }
  }).observe(document, { subtree: true, attributes: true, attributeFilter: ["data-theme"] });
  requestAnimationFrame(() => {
    rec.first = {
      theme: document.documentElement.dataset.theme,
      bg: document.body ? getComputedStyle(document.body).backgroundColor : null,
      at: performance.now(),
    };
  });
}

for (const p of PAGES) {
  for (const c of CASES) {
    const name = c.name || c.pref;
    test.describe(`theme ${p.path} ${name}`, () => {
      test.use({ colorScheme: c.expected === "light" ? "dark" : "light" });
      test(`no wrong-theme frame ${p.path} ${name}`, async ({ page }) => {
        await guard(page);
        await page.addInitScript(recorder);
        await open(page, p.path, { theme: c.pref, at: c.at });
        await settle(page);
        await page.waitForTimeout(500);
        const result = await page.evaluate(() => {
          const paint = performance.getEntriesByName("first-paint")[0];
          return {
            ...window.__qdTheme,
            firstPaint: paint ? paint.startTime : null,
            final: document.documentElement.dataset.theme,
            pref: document.documentElement.dataset.themePref,
            bg: getComputedStyle(document.body).backgroundColor,
          };
        });
        test.info().annotations.push({ type: "theme", description: JSON.stringify(result) });
        expect(result.final, "theme at rest").toBe(c.expected);
        expect(result.pref, "data-theme-pref").toBe(c.pref || "auto");
        expect(result.first, "a first frame was recorded").not.toBeNull();
        expect(result.first.theme, "theme of the first frame").toBe(c.expected);
        expect(result.first.bg, "body colour of the first frame").toBe(result.bg);
        const late = result.changes.filter(
          (ch) => ch.at >= result.first.at || (result.firstPaint !== null && ch.at >= result.firstPaint),
        );
        expect(
          late.filter((ch) => ch.value !== c.expected),
          "theme changes after the first frame",
        ).toEqual([]);
      });
    });
  }
}
