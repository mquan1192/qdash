// CSP (ARCHITECTURE-D0 § 9): a context that does NOT bypass the policy. Any
// securitypolicyviolation event, console error, uncaught exception, failed
// feature or request outside the test server fails, through load, 3 s idle
// and every overlay, the theme menu, the effects switch and the language link.

import { expect, test } from "@playwright/test";

import { PAGES, THEMES } from "../lib/fixture.mjs";
import { closePopovers, guard, label, open, openPopover, popoverIds, settle } from "../lib/page.mjs";

function watch(page) {
  const problems = [];
  page.on("console", (msg) => {
    if (msg.type() === "error") problems.push(`console error: ${msg.text()}`);
  });
  page.on("pageerror", (err) => problems.push(`uncaught: ${err.message}`));
  page.on("requestfailed", (req) => {
    const why = req.failure()?.errorText || "";
    if (!why.includes("BLOCKED_BY_CLIENT")) problems.push(`request failed: ${req.url()} ${why}`);
  });
  return problems;
}

async function violations(page) {
  return page.evaluate(() => window.__qdCsp || []);
}

for (const p of PAGES) {
  for (const theme of THEMES) {
    test(`csp ${label(p, theme)}`, async ({ page }) => {
      const problems = watch(page);
      const outside = await guard(page);
      await page.addInitScript(() => {
        window.__qdCsp = [];
        document.addEventListener("securitypolicyviolation", (e) => {
          window.__qdCsp.push(`${e.violatedDirective} blocked ${e.blockedURI || "inline"} at ${e.sourceFile}:${e.lineNumber} ${e.sample || ""}`);
        });
      });
      const response = await open(page, p.path, { theme });
      const csp = response.headers()["content-security-policy"] || "";
      expect(csp, "the page sends a CSP").toContain("default-src 'none'");
      expect(csp, "no unsafe-inline anywhere").not.toContain("unsafe-");
      expect(csp).toContain("require-trusted-types-for 'script'");

      await settle(page);
      await page.waitForTimeout(3000);

      for (const id of await popoverIds(page)) {
        if (await openPopover(page, id)) await closePopovers(page);
      }
      // Theme menu: pick the other theme, then the stored one again.
      const other = theme === "light" ? "dark" : "light";
      for (const choice of [other, theme]) {
        if (await openPopover(page, "qd-theme")) {
          await page.locator(`#qd-theme [data-theme-set="${choice}"]`).click();
          await expect(page.locator("html")).toHaveAttribute("data-theme", choice);
        }
      }
      // Effects switch off and on again.
      await openPopover(page, "qd-controls");
      const fx = page.locator('#qd-controls [data-qd="effects"]');
      await fx.click();
      await expect(page.locator("html")).toHaveAttribute("data-motion", "off");
      await fx.click();
      await closePopovers(page);

      const failed = await page.evaluate(() => document.documentElement.dataset.qdFailed);
      expect(failed, "features that failed to start").toBe("");
      expect(await violations(page), "securitypolicyviolation events").toEqual([]);

      // The language link leads to the other page, which must be clean too.
      await page.locator('[data-qd="lang"]').click();
      await page.waitForLoadState("load");
      await settle(page);
      expect(await violations(page), "securitypolicyviolation events after the language switch").toEqual([]);

      expect(problems, "console errors, exceptions, failed requests").toEqual([]);
      expect(outside, "requests outside the test server").toEqual([]);
    });
  }
}
