// CSP (ARCHITECTURE-D0 § 9): a context that does NOT bypass the policy. Any
// securitypolicyviolation event, console error, uncaught exception, failed
// feature or request outside the test server fails, through load, 3 s idle
// and every overlay, the theme menu, the effects switch and the language link.

import { expect, test } from "@playwright/test";

import { NOW, PAGES, THEMES } from "../lib/fixture.mjs";
import { visitAll } from "../lib/measure.mjs";
import { R2_STATES, openState, startServers, stopServers } from "../lib/r2-states.mjs";
import { startQdash } from "../lib/seed.mjs";
import { guardOrigin } from "../lib/states.mjs";
import { closePopovers, guard, label, nextFrames, open, openPopover, popoverIds, settle } from "../lib/page.mjs";

/** TradingView's widget pages, the world prices frames (1.1.1). */
const TRADINGVIEW = /^https:\/\/www\.tradingview-widget\.com\/embed-widget\//;

function watch(page) {
  const problems = [];
  page.on("console", (msg) => {
    if (msg.type() === "error") problems.push(`console error: ${msg.text()} (${msg.location().url})`);
  });
  page.on("pageerror", (err) => {
    // Playwright's own service-worker block (serviceWorkers: "block") reads
    // navigator.serviceWorker in every frame, which throws in the sandboxed
    // ticker frame (no allow-same-origin, 1.1.0). Not the page's code: a
    // context that allows service workers shows nothing (checked by hand).
    if (err.message.startsWith("Failed to read the 'serviceWorker' property from 'Navigator'")) return;
    problems.push(`uncaught: ${err.message}`);
  });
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
      // The header's theme steps (the sheet's on a phone): the other theme,
      // then the stored one again.
      const other = theme === "light" ? "dark" : "light";
      for (const choice of [other, theme]) {
        const step = page.locator(`.hdr [data-theme-set="${choice}"]`);
        if (!(await step.isVisible())) await openPopover(page, "qd-controls");
        await page.locator(`${(await step.isVisible()) ? ".hdr" : "#qd-controls"} [data-theme-set="${choice}"]`).click();
        await expect(page.locator("html")).toHaveAttribute("data-theme", choice);
        await closePopovers(page);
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

      // The language link leads to the other page, which must be clean too: from
      // the header's menu, or from the sheet where the header has no room.
      const menu = page.locator(".chip--lang");
      const inMenu = await menu.isVisible();
      if (inMenu) await menu.click();
      else await openPopover(page, "qd-controls");
      await page.locator(`${inMenu ? "#qd-lang" : "#qd-controls"} [data-qd="lang"]:not([aria-current])`).click();
      await page.waitForLoadState("load");
      await settle(page);
      expect(await violations(page), "securitypolicyviolation events after the language switch").toEqual([]);

      expect(problems, "console errors, exceptions, failed requests").toEqual([]);
      expect(outside, "requests outside the test server").toEqual([]);
    });
  }
}

// The example config with seeded data, every section and every kind of
// interaction: a scroll through the whole page (the lazy features, the rain
// map and ticker frames), the search with hits, the group headers, the Today
// details, a news fold, the next calendar month (a /api/calendar read), the
// refresh action (all /api/* again) and the donate box. No policy violation,
// no console error, no failed feature; the only requests that leave the origin
// are the Windy and TradingView frames and the two donate pictures.
let seeded;
test.beforeAll(async () => {
  seeded = await startQdash({ seed: "fresh", configFile: "config/example/qdash.toml" });
});
test.afterAll(async () => {
  await seeded?.stop();
});

for (const p of PAGES) {
  test(`csp every section ${p.path}`, async ({ page }, testInfo) => {
    const problems = watch(page);
    const outside = await guardOrigin(page, new URL(seeded.base).origin);
    await page.addInitScript(() => {
      window.__qdCsp = [];
      document.addEventListener("securitypolicyviolation", (e) => {
        window.__qdCsp.push(`${e.violatedDirective} blocked ${e.blockedURI || "inline"} at ${e.sourceFile}:${e.lineNumber} ${e.sample || ""}`);
      });
    });
    await page.clock.setFixedTime(new Date(NOW));
    const api = [];
    page.on("request", (r) => {
      if (new URL(r.url()).pathname.startsWith("/api/")) api.push(new URL(r.url()).pathname);
    });
    await page.goto(new URL(p.path, seeded.base).href, { waitUntil: "load" });
    await settle(page);
    await visitAll(page);
    await page.waitForTimeout(500);

    // Search, with a query that has hits.
    await openPopover(page, "qd-search");
    await page.locator("#qd-search input[type=search]").fill("a");
    await nextFrames(page);
    await closePopovers(page);
    // Group headers, the Today details, a news fold.
    for (const toggle of await page.locator(".group__toggle").all()) {
      await toggle.click();
      await toggle.click();
    }
    const more = page.locator(".today__more").filter({ visible: true }).first();
    if (await more.count()) {
      await more.click();
      await more.click();
    }
    const fold = page.locator(".news__more").filter({ visible: true }).first();
    await fold.scrollIntoViewIfNeeded();
    await fold.click();
    // The next calendar month.
    const next = page.locator(".cal__btn--next");
    await next.scrollIntoViewIfNeeded();
    await next.click();
    await expect.poll(() => api.some((u) => u.startsWith("/api/calendar/"))).toBe(true);
    // Refresh all data, from the control sheet.
    const before = api.length;
    await openPopover(page, "qd-controls");
    await page.locator('#qd-controls [data-act="refresh"] button').click();
    await expect.poll(() => api.length, "refresh re-reads the /api/* data").toBeGreaterThan(before);
    await closePopovers(page);
    // Donate box (the QR picture leaves the origin by design).
    await page.locator("button.foot__donate").scrollIntoViewIfNeeded();
    await openPopover(page, "qd-donate");
    await page.waitForTimeout(500);
    await closePopovers(page);
    await page.waitForTimeout(1500);

    expect(await page.evaluate(() => document.documentElement.dataset.qdFailed), "features that failed to start").toBe("");
    expect(await violations(page), "securitypolicyviolation events").toEqual([]);
    // The aborted donate pictures log ERR_BLOCKED_BY_CLIENT: that is this test's own guard.
    expect(problems.filter((m) => !m.includes("ERR_BLOCKED_BY_CLIENT")), "console errors, exceptions, failed requests").toEqual([]);
    const allowed = [/^https:\/\/embed\.windy\.com\//, TRADINGVIEW, /^https:\/\/r2\.qhome\.cloud\/qhome-imgs-(QRdonate\.jpeg|beer\.png)$/];
    const stray = outside.filter((u) => !allowed.some((re) => re.test(u)));
    expect(stray, "requests that leave the origin besides the frames and the donate pictures").toEqual([]);
    testInfo.annotations.push({ type: "api", description: [...new Set(api)].join(" ") });
  });

  // The 404 page sends the same policy and runs the same page script.
  test(`csp 404 ${p.path}`, async ({ page }) => {
    const problems = watch(page);
    const outside = await guard(page);
    await page.addInitScript(() => {
      window.__qdCsp = [];
      document.addEventListener("securitypolicyviolation", (e) => window.__qdCsp.push(`${e.violatedDirective} ${e.blockedURI}`));
    });
    const response = await open(page, `${p.path}no-such-page`.replace("//", "/"), { theme: "dark" });
    expect(response.status()).toBe(404);
    const csp = response.headers()["content-security-policy"] || "";
    expect(csp).toContain("default-src 'none'");
    expect(csp).not.toContain("unsafe-");
    await page.waitForTimeout(1500);
    expect(await violations(page)).toEqual([]);
    // Chromium logs the 404 status of the page itself as a console error.
    expect(problems.filter((m) => !(m.includes("status of 404") && m.endsWith("no-such-page)")))).toEqual([]);
    expect(outside).toEqual([]);
  });
}

// The states R2 added (lib/r2-states.mjs), each in both languages and in the
// theme it uses: the Today card, the pages with their bands, the
// palette, a number mid-roll, the hello bubble and the occasion days (the
// effect canvas and the decorations are what the policy has not seen before).
// Same bars as above.
test.describe("R2 states", () => {
  let servers;
  test.beforeAll(async () => {
    servers = await startServers();
  });
  test.afterAll(async () => {
    await stopServers(servers);
  });

  const allowed = [/^https:\/\/embed\.windy\.com\//, TRADINGVIEW];
  for (const state of R2_STATES) {
    for (const lang of ["vi", "en"]) {
      test(`csp state ${state.id} ${lang}`, async ({ page }) => {
        const problems = watch(page);
        await page.addInitScript(() => {
          window.__qdCsp = [];
          document.addEventListener("securitypolicyviolation", (e) => {
            window.__qdCsp.push(`${e.violatedDirective} blocked ${e.blockedURI || "inline"} at ${e.sourceFile}:${e.lineNumber} ${e.sample || ""}`);
          });
        });
        const { outside } = await openState(page, servers, state, { lang, theme: state.theme ?? (lang === "vi" ? "light" : "dark") });
        await page.waitForTimeout(1500);
        expect(await page.evaluate(() => document.documentElement.dataset.qdFailed), "features that failed to start").toBe("");
        expect(await violations(page), "securitypolicyviolation events").toEqual([]);
        expect(problems.filter((m) => !m.includes("ERR_BLOCKED_BY_CLIENT")), "console errors, exceptions, failed requests").toEqual([]);
        expect(outside.filter((u) => !allowed.some((re) => re.test(u))), "requests that leave the origin besides the Windy and TradingView frames").toEqual([]);
      });
    }
  }
});
