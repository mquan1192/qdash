// Rendered contrast in both themes (ARCHITECTURE-D0 § 9): every piece of
// visible text >= 4.5:1 (large text >= 3:1) and every status mark >= 3:1
// against the pixels really behind it, through the whole page and inside the
// theme menu, the controls sheet and an about box. The modelled token pairs
// are checked separately (docs/design/contrast-r0.*). The text is hidden
// with an injected style, so this context bypasses the CSP like axe does.

import { expect, test } from "@playwright/test";

import { describe as say, measureView } from "../lib/contrast.mjs";
import { PAGES, THEMES } from "../lib/fixture.mjs";
import { closePopovers, guard, label, nextFrames, open, openPopover, settle } from "../lib/page.mjs";

test.use({ bypassCSP: true });

for (const p of PAGES) {
  for (const theme of THEMES) {
    test(`contrast ${label(p, theme)}`, async ({ page }, testInfo) => {
      await guard(page);
      await open(page, p.path, { theme });
      await settle(page);
      const seen = new Set();
      const results = [];
      const { height, vh } = await page.evaluate(() => ({
        height: document.documentElement.scrollHeight,
        vh: window.innerHeight,
      }));
      const step = Math.max(200, Math.floor(vh * 0.6));
      for (let y = 0; ; y += step) {
        await page.evaluate((y) => window.scrollTo(0, y), y);
        await nextFrames(page);
        results.push(...(await measureView(page, null, seen)));
        if (y + vh >= height) break;
      }
      await page.evaluate(() => window.scrollTo(0, 0));
      const about = await page.evaluate(() => document.querySelector('.tile [popover]')?.id);
      for (const id of ["qd-theme", "qd-controls", "about-door", about]) {
        if (!id || !(await openPopover(page, id))) continue;
        results.push(...(await measureView(page, `#${id}`, new Set())));
        await closePopovers(page);
      }
      const texts = results.filter((r) => r.kind === "text");
      const lowest = results.reduce((a, r) => (r.ratio / r.need < a.ratio / a.need ? r : a), results[0]);
      testInfo.annotations.push({
        type: "contrast",
        description: `${texts.length} text pieces, ${results.length - texts.length} marks; closest to its limit: ${lowest ? say(lowest).replace(" < ", " vs ") : "none"}`,
      });
      expect(texts.length, "text pieces measured").toBeGreaterThan(20);
      const failing = results.filter((r) => r.ratio < r.need).map(say);
      expect(failing, "rendered contrast below the limit").toEqual([]);
    });
  }
}
