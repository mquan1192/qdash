// Accessibility (ARCHITECTURE-D0 § 9): axe-core, 0 serious or critical
// violations, on the page at rest and with each kind of overlay open. axe
// injects a script, so this context bypasses the CSP (RQ-06 Risk 5); the CSP
// itself is tested in csp.spec.mjs without the bypass.

import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { PAGES, THEMES } from "../lib/fixture.mjs";
import { closePopovers, guard, label, open, openPopover, settle } from "../lib/page.mjs";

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
