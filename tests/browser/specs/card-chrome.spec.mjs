// Header and controls (R1-15; contract A3–A6, A8, A12–A14). Search is Google
// only (owner, 18/12/2026): the A3 row's "picker when ≥ 2 engines" is
// superseded, so this checks one plain GET form in a new tab, with and
// without script, Ctrl K, focus back to the opener and the command
// palette's rows for the page's apps (R2-07; its own spec is
// card-palette.spec). Then the control sheet (theme label, mascot
// switch remembered, "Làm mới dữ liệu" re-reading /api/* only, "Lên đầu
// trang"), the jump bar (the four pages of layout v3, owner 18/12/2026;
// current item follows the scroll, smooth
// scroll only under data-motion="full", phone bar with safe area and "Mở tìm
// kiếm"), idle mode (dims, pauses /api/*, wakes on input), at most three
// glass surfaces with the dialog open, axe, and the event time of opening the
// dialog and switching the theme (INP budget). Words come from the page and
// the island, never typed here, except the owner's fixed labels.

import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { BUDGETS, NOW, PAGES } from "../lib/fixture.mjs";
import { baseUrl, guard, island, nextFrames, open, paneOpen, settle, shot } from "../lib/page.mjs";

const require = createRequire(import.meta.url);
const AXE = require.resolve("axe-core/axe.min.js");

const WORDS = {
  vi: {
    auto: "Tự động, theo mặt trời ở TP.HCM",
    open: "Mở tìm kiếm",
    jump: ["Tổng quan", "Lịch & Thời tiết", "Thị trường", "Tin tức"],
    refresh: "Làm mới dữ liệu",
    top: "Lên đầu trang",
    mascot: "Linh vật",
    find: "tu vi",
    found: "Tử Vi",
  },
  en: {
    auto: "Auto, by the sun in Ho Chi Minh City",
    open: "Open search",
    jump: ["Overview", "Calendar & Weather", "Markets", "News"],
    refresh: "Refresh data",
    top: "Back to top",
    mascot: "Mascot",
    find: "astro",
    found: "Astrology",
  },
};

const wide = (page) => page.viewportSize().width >= 760;
/** The header's search chip and the footer's support and top buttons stand on the page. */
const desk = (page) => page.viewportSize().width >= 1000;

/** The visible search opener of this width: the header chip or the phone bar's button. */
function opener(page) {
  return page.locator(wide(page) ? ".hdr__end .chip--search" : ".jump__search");
}

/** Runs in the page: glass surfaces (backdrop-filter) that are rendered in view. */
function glassInView() {
  const found = [];
  for (const el of document.querySelectorAll("*")) {
    const own = getComputedStyle(el);
    if (own.display === "none") continue;
    for (const pseudo of [null, "::before", "::after", "::backdrop"]) {
      const cs = pseudo ? getComputedStyle(el, pseudo) : own;
      if ((cs.backdropFilter || "none") === "none") continue;
      if (pseudo === "::backdrop") {
        if (el.matches(":popover-open")) found.push(`${el.id}::backdrop`);
        continue;
      }
      if (pseudo && (cs.content === "none" || cs.content === "normal")) continue;
      if (!el.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
      const r = el.getBoundingClientRect();
      if (r.width < 1 || r.height < 1 || r.bottom <= 0 || r.top >= innerHeight) continue;
      found.push(`${el.tagName.toLowerCase()}.${el.className}${pseudo || ""}`);
    }
  }
  return found;
}

/** Starts recording event timings (Event Timing API, the INP source). */
async function recordEvents(page) {
  await page.evaluate(() => {
    window.__qdEvents = [];
    new PerformanceObserver((list) => {
      for (const e of list.getEntries()) {
        window.__qdEvents.push({ name: e.name, duration: e.duration, processing: e.processingEnd - e.startTime });
      }
    }).observe({ type: "event", durationThreshold: 16, buffered: false });
  });
}

function median(list) {
  const s = [...list].sort((a, b) => a - b);
  return s[Math.floor(s.length / 2)];
}

async function slowestEvent(page, what = "duration") {
  await nextFrames(page, 3);
  await page.waitForTimeout(100);
  return page.evaluate((what) => Math.max(0, ...window.__qdEvents.map((e) => e[what])), what);
}

async function axe(page, label) {
  await paneOpen(page);
  if (!(await page.evaluate(() => "axe" in window))) await page.addScriptTag({ path: AXE });
  const bad = await page.evaluate(async () => {
    const r = await window.axe.run(document, {
      runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"] },
      resultTypes: ["violations"],
    });
    return r.violations
      .filter((v) => v.impact === "serious" || v.impact === "critical")
      .map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`);
  });
  expect(bad, `axe serious/critical ${label}`).toEqual([]);
}

/**
 * Every request that leaves the test server, in the page and its new tabs:
 * Google gets an empty answer (recorded), anything else is aborted.
 */
async function catchGoogle(context) {
  const seen = [];
  const origin = new URL(baseUrl()).origin;
  await context.route(
    (url) => url.origin !== origin && url.protocol.startsWith("http"),
    (route) => {
      const url = new URL(route.request().url());
      if (url.hostname !== "www.google.com") return route.abort("blockedbyclient");
      seen.push(url.href);
      return route.fulfill({ status: 200, contentType: "text/plain", body: "" });
    },
  );
  return seen;
}

for (const p of PAGES) {
  const w = WORDS[p.lang];

  test.describe(`chrome ${p.path}`, () => {
    test.use({ bypassCSP: true });

    test(`search dialog: one Google form, focus back, filter, glass, axe ${p.path}`, async ({ page, context }) => {
      // the context route is the network guard here: a page route would stop
      // the new tab's request before the tab opens
      const google = await catchGoogle(context);
      await open(page, p.path, { theme: "light" });
      await settle(page);
      await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("search"));
      const dialog = page.locator("#qd-search");
      await expect(page.locator('form[role="search"]')).toHaveCount(1);
      const form = dialog.locator("form");
      await expect(form).toHaveAttribute("method", "get");
      await expect(form).toHaveAttribute("target", "_blank");
      await expect(form).toHaveAttribute("action", "https://www.google.com/search");
      await expect(dialog.locator('input[name="q"]')).toHaveCount(1);
      await expect(page.locator("select, [role=listbox], [role=radiogroup]").filter({ visible: true })).toHaveCount(0);

      // open from the visible opener: focus in the field, Esc: focus back
      const button = opener(page);
      await expect(button).toBeVisible();
      await expect(button).toHaveAccessibleName(new RegExp(`^${w.open}`));
      // opening (INP budget): the handler's own time gates here (median of
      // three); the full event time, paint included, is noted beside it
      const times = [];
      const full = [];
      for (let i = 0; i < 3; i++) {
        await recordEvents(page);
        await button.click();
        await expect(dialog).toBeVisible();
        times.push(await slowestEvent(page, "processing"));
        full.push(await slowestEvent(page));
        if (i < 2) {
          await page.keyboard.press("Escape");
          await expect(dialog).toBeHidden();
        }
      }
      test.info().annotations.push({ type: "search open, ms", description: `processing ${times.join(" ")}; full ${full.join(" ")}` });
      console.log(`search open ${page.viewportSize().width} ${p.path}: processing ${times.join(" ")}; full ${full.join(" ")}`);
      expect(median(times), `processing time of opening search, runs ${times.join(" ")}`).toBeLessThan(BUDGETS.inp_ms);
      await expect(dialog.locator("input")).toBeFocused();
      const glass = await page.evaluate(glassInView);
      expect(glass.length, `glass with the dialog open: ${glass.join(", ")}`).toBeLessThanOrEqual(BUDGETS.glass_per_view);
      await axe(page, "search open, light");
      await shot(page, `chrome-search-${page.viewportSize().width}-${p.lang}`);
      await page.keyboard.press("Escape");
      await expect(dialog).toBeHidden();
      await expect(button).toBeFocused();

      // Ctrl K from a focused link; Esc gives focus back to it
      const brand = page.locator(".brand");
      await brand.focus();
      await page.keyboard.press("Control+k");
      await expect(dialog).toBeVisible();
      await expect(dialog.locator("input")).toBeFocused();
      await page.keyboard.press("Control+k");
      await expect(dialog).toBeHidden();
      await expect(brand).toBeFocused();
      await page.keyboard.press("Meta+k");
      await expect(dialog).toBeVisible();

      // the command palette lists the page's apps; ↓ moves the chosen row,
      // focus stays in the field (the full path: card-palette.spec)
      await page.keyboard.type(w.find);
      const hit = dialog.locator('[role="option"]', { hasText: w.found });
      await expect(hit).toBeVisible();
      await page.keyboard.press("ArrowDown");
      await page.keyboard.press("ArrowUp");
      await expect(dialog.locator("input")).toBeFocused();
      await expect(dialog.locator("input")).toHaveAttribute("aria-activedescendant", (await hit.getAttribute("id")) || "");

      // Enter searches Google in a new tab; this page stays
      const here = page.url();
      await page.keyboard.press("Control+a");
      await page.keyboard.type("qhome lịch");
      const tab = context.waitForEvent("page");
      await page.keyboard.press("Enter");
      await tab;
      await expect.poll(() => google.length).toBeGreaterThan(0);
      expect(page.url()).toBe(here);
      const url = new URL(google[0]);
      expect(url.origin + url.pathname).toBe("https://www.google.com/search");
      expect(url.searchParams.get("q")).toBe("qhome lịch");
      await expect(dialog).toBeHidden();
    });

    test(`search works without script ${p.path}`, async ({ browser }) => {
      const context = await browser.newContext({ javaScriptEnabled: false, viewport: { width: 390, height: 844 } });
      const google = await catchGoogle(context);
      const page = await context.newPage();
      // no page guard here: it would stop the new tab before it opens; the
      // context route above answers Google without the network
      await page.goto(new URL(p.path, baseUrl()).href);
      await page.locator(".jump__search").click();
      const input = page.locator("#qd-search input");
      await expect(input).toBeVisible();
      await expect(input).toBeFocused();
      await input.fill("qdash");
      const popup = context.waitForEvent("page");
      await page.keyboard.press("Enter");
      await popup;
      await expect.poll(() => google.length).toBeGreaterThan(0);
      expect(new URL(google[0]).searchParams.get("q")).toBe("qdash");
      await context.close();
    });

    test(`control sheet: theme label, mascot, refresh, back to top, search ${p.path}`, async ({ page }) => {
      await guard(page);
      await open(page, p.path, { theme: "dark" });
      await settle(page);
      const sliders = page.locator('.hdr__end [popovertarget="qd-controls"]');
      const sheet = page.locator("#qd-controls");

      // theme: the Auto choice reads as the owner's label, in the header and in
      // the sheet of a narrow window
      if (wide(page)) {
        await expect(page.locator('.hdr [data-theme-set="auto"]')).toHaveAccessibleName(w.auto);
        // the switch: the handler's own time gates here (median of four);
        // the full event time includes the theme's repaint, which
        // vitals.spec gates on the release build without parallel tests
        const times = [];
        const full = [];
        for (const t of ["light", "dark", "light", "dark"]) {
          await recordEvents(page);
          await page.locator(`.hdr [data-theme-set="${t}"]`).click();
          await expect(page.locator("html")).toHaveAttribute("data-theme", t);
          times.push(await slowestEvent(page, "processing"));
          full.push(await slowestEvent(page));
        }
        test.info().annotations.push({ type: "theme switch, ms", description: `processing ${times.join(" ")}; full ${full.join(" ")}` });
        console.log(`theme switch ${p.path}: processing ${times.join(" ")}; full ${full.join(" ")}`);
        expect(median(times), `processing time of the theme switch, runs ${times.join(" ")}`).toBeLessThan(BUDGETS.inp_ms);
      }
      await sliders.click();
      await expect(sheet).toBeVisible();
      if (!wide(page)) await expect(sheet.locator('[data-theme-set="auto"]')).toHaveAccessibleName(w.auto);
      await expect(sheet.getByRole("button", { name: w.refresh })).toBeVisible();
      await expect(sheet.getByRole("link", { name: w.top })).toBeVisible({ visible: !desk(page) });
      await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("mascot"));
      await shot(page, `chrome-sheet-${page.viewportSize().width}-${p.lang}-dark`);

      // mascot: off, remembered over a reload before any module runs
      const sw = sheet.locator('[data-qd="mascot"]');
      await expect(sw).toHaveAccessibleName(new RegExp(`^${w.mascot}`));
      await expect(sw).toHaveAttribute("aria-pressed", "true");
      await sw.click();
      await expect(sw).toHaveAttribute("aria-pressed", "false");
      await expect(page.locator("html")).toHaveAttribute("data-mascot", "off");
      await expect(page.locator(".mascot")).toBeHidden();
      // before any module runs (they run at idle), only boot.js can have set it
      await page.addInitScript(() => {
        document.addEventListener("DOMContentLoaded", () => {
          window.__qdMascotFirst = document.documentElement.dataset.mascot || "on";
        });
      });
      await page.reload();
      await settle(page);
      expect(await page.evaluate(() => window.__qdMascotFirst), "mascot state set by boot.js").toBe("off");
      await expect(page.locator(".mascot")).toBeHidden();
      await sliders.click();
      await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("mascot"));
      await expect(sw).toHaveAttribute("aria-pressed", "false");
      await sw.click();
      await expect(page.locator("html")).not.toHaveAttribute("data-mascot", "off");
      if (await page.locator(".mascot").count()) await expect(page.locator(".mascot")).toBeVisible();

      // refresh: re-reads /api/* only, says so
      await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("controls"));
      const after = [];
      page.on("request", (r) => after.push(new URL(r.url()).pathname));
      await sheet.getByRole("button", { name: w.refresh }).click();
      await expect(sheet.locator('[role="status"]')).toHaveText((await island(page)).chrome.refreshed);
      await expect.poll(() => after.filter((u) => u.startsWith("/api/")).length).toBeGreaterThan(0);
      expect(after.filter((u) => !u.startsWith("/api/")), "only /api/* is read").toEqual([]);
      expect(page.url(), "no reload").not.toContain("?");
      await page.keyboard.press("Escape");
      await expect(sheet).toBeHidden();

      // back to top, search and the support row stand in the sheet only
      // where the header and the footer do not show them (owner, 02/01/2027)
      if (desk(page)) {
        await sliders.click();
        for (const act of ["top", "search", "donate"]) await expect(sheet.locator(`[data-act="${act}"]`)).toBeHidden();
        await page.keyboard.press("Escape");
        return;
      }

      // back to top: sheet closes, page at the top
      await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
      await sliders.click();
      await sheet.getByRole("link", { name: w.top }).click();
      await expect(sheet).toBeHidden();
      await expect.poll(() => page.evaluate(() => window.scrollY)).toBe(0);

      // search from the sheet: the sheet closes, Esc gives focus to its button
      await sliders.click();
      await sheet.locator('[data-act="search"]').click();
      await expect(sheet).toBeHidden();
      await expect(page.locator("#qd-search")).toBeVisible();
      await page.keyboard.press("Escape");
      await expect(sliders).toBeFocused();
    });

    test(`control sheet keyboard path ${p.path}`, async ({ page }) => {
      await guard(page);
      await open(page, p.path, { theme: "light" });
      await settle(page);
      const sliders = page.locator('.hdr__end [popovertarget="qd-controls"]');
      await sliders.focus();
      await page.keyboard.press("Enter");
      const sheet = page.locator("#qd-controls");
      await expect(sheet).toBeVisible();
      // the theme is in the sheet only where the header has no room for it;
      // search, back to top and the support row only under 1000 px, where
      // the header and the footer do not show them (owner, 02/01/2027)
      const wants = [...(wide(page) ? [] : ["light", "dark", "auto"]), "effects", "mascot", "row row--act", ...(desk(page) ? [] : ["search", "top"])];
      const seen = [];
      for (let i = 0; i < 14; i++) {
        await page.keyboard.press("Tab");
        const name = await page.evaluate(() => {
          const el = document.activeElement;
          return el.closest("#qd-controls") ? (el.dataset.qd || el.dataset.act || el.dataset.themeSet || el.className) : null;
        });
        if (name === null) break;
        seen.push(name);
        if (wants.every((w) => seen.includes(w))) break;
      }
      for (const want of wants) expect(seen, `Tab reaches ${want} in the sheet`).toContain(want);
      if (desk(page)) for (const no of ["search", "top", "donate"]) expect(seen, `${no} is not in the sheet`).not.toContain(no);
      await page.keyboard.press("Escape");
      await expect(sheet).toBeHidden();
      await expect(sliders).toBeFocused();
    });

    test(`jump bar: items, current section, smooth only under full motion ${p.path}`, async ({ page }) => {
      await guard(page);
      await open(page, p.path, { theme: "light" });
      await settle(page);
      await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("jump"));
      const links = page.locator('[data-qd="jump"] > a');
      await expect(links).toHaveText(w.jump);
      await expect(links.first()).toHaveAttribute("aria-current", "true");

      // current item follows the scroll, one item per page (layout v3)
      await page.evaluate(() => document.getElementById("news").scrollIntoView({ block: "start" }));
      await expect(links.nth(3)).toHaveAttribute("aria-current", "true");
      // page order of 19/12/2026: Lịch & Thời tiết, then Thị trường
      await page.evaluate(() => document.getElementById("markets").scrollIntoView({ block: "start" }));
      await expect(links.nth(2)).toHaveAttribute("aria-current", "true");
      await expect(page.locator('[data-qd="jump"] > a[aria-current]')).toHaveCount(1);
      await page.evaluate(() => document.getElementById("calendar").scrollIntoView({ block: "start" }));
      await expect(links.nth(1)).toHaveAttribute("aria-current", "true");
      await expect(page.locator('[data-qd="jump"] > a[aria-current]')).toHaveCount(1);
      await page.evaluate(() => window.scrollTo(0, 0));
      await expect(links.first()).toHaveAttribute("aria-current", "true");
      // the mark changes colour and fill only: no item changes width
      const widths = () => links.evaluateAll((as) => as.map((a) => a.getBoundingClientRect().width));
      const before = await widths();
      await page.evaluate(() => document.getElementById("news").scrollIntoView({ block: "start" }));
      await expect(links.nth(3)).toHaveAttribute("aria-current", "true");
      expect(await widths(), "item widths unchanged by the mark").toEqual(before);
      await page.evaluate(() => window.scrollTo(0, 0));
      await expect(links.first()).toHaveAttribute("aria-current", "true");

      // a pointer click: smooth under "full" (still near the top right after
      // the click), an instant jump when effects are off
      const clickNews = () =>
        page.evaluate(() => {
          const a = document.querySelectorAll('[data-qd="jump"] > a')[3];
          a.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, detail: 1, button: 0 }));
          return { y: window.scrollY, target: document.getElementById("news").getBoundingClientRect().top + window.scrollY };
        });
      await expect(page.locator("html")).toHaveAttribute("data-motion", "full");
      const smooth = await clickNews();
      expect(smooth.y, "smooth: not there yet").toBeLessThan(smooth.target / 2);
      await expect.poll(() => page.evaluate(() => location.hash)).toBe("#news");
      await expect(links.nth(3)).toHaveAttribute("aria-current", "true");
      await page.evaluate(() => {
        window.scrollTo({ top: 0, behavior: "instant" });
        localStorage.setItem("qdash:effects", "off");
        window.dispatchEvent(new StorageEvent("storage", { key: "qdash:effects" }));
      });
      await expect(page.locator("html")).toHaveAttribute("data-motion", "off");
      const instant = await clickNews();
      expect(instant.y, "effects off: the jump is instant").toBeGreaterThan(instant.target / 2);
    });

    test(`phone bar or desktop header ${p.path}`, async ({ page }) => {
      await guard(page);
      await open(page, p.path, { theme: "light" });
      await settle(page);
      const bar = page.locator('[data-qd="jump"]');
      if (wide(page)) {
        // the jump bar sits in the sticky glass header; search is its chip
        await expect(page.locator(".jump__search")).toBeHidden();
        await expect(page.locator(".hdr__end .chip--search")).toBeVisible();
        await shot(page, `chrome-header-1440-${p.lang}`, { locator: page.locator(".hdr") });
        return;
      }
      const box = await bar.boundingBox();
      expect(box.y + box.height, "bar at the bottom").toBeGreaterThan(844 - 40);
      expect(await bar.evaluate((el) => getComputedStyle(el).position)).toBe("fixed");
      // the bar's bottom offset adds the safe area (env() reads 0 here, so read the rule)
      const safe = await page.evaluate(() => {
        for (const sheet of document.styleSheets) {
          for (const rule of sheet.cssRules) {
            if (rule.selectorText === ".jump" && /safe-b|safe-area-inset-bottom/.test(rule.style.bottom)) return rule.style.bottom;
          }
        }
        return null;
      });
      expect(safe, "safe-area padding on the bar").not.toBeNull();
      // every target of the bar is at least 44 px; labels are not cut
      for (const el of await bar.locator("a, button").all()) {
        const b = await el.boundingBox();
        expect(b.height).toBeGreaterThanOrEqual(44);
        expect(b.width).toBeGreaterThanOrEqual(44);
      }
      const cut = await bar.evaluate((nav) =>
        Array.from(nav.querySelectorAll("a span, button span")).filter((s) => s.scrollWidth > s.clientWidth + 1).map((s) => s.textContent),
      );
      expect(cut, "labels cut in the phone bar").toEqual([]);
      // the search dialog opens at the top and keeps the bar; a bottom sheet
      // covers its place, so the bar steps aside until the sheet closes
      await expect(page.locator("html")).toHaveAttribute("data-qd-ready", /\bjump\b/);
      await page.locator(".jump__search").click();
      await expect(page.locator("#qd-search")).toBeVisible();
      await expect(bar).toBeVisible();
      // a touch screen has no Escape: the dialog's own close button, at
      // least 44 x 44 px, closes it (owner, 21/12/2026)
      const close = page.locator("#qd-search .srch__x");
      await expect(close).toBeVisible();
      await expect(close).toHaveAccessibleName(p.lang === "en" ? "Close" : "Đóng");
      await settle(page); // the pane has grown to its size
      const xBox = await close.boundingBox();
      expect(xBox.width >= 44 && xBox.height >= 44, `close button ${xBox.width} x ${xBox.height}`).toBe(true);
      await close.click();
      await expect(page.locator("#qd-search")).toBeHidden();
      await page.locator(".jump__search").click();
      await expect(page.locator("#qd-search")).toBeVisible();
      await page.keyboard.press("Escape");
      await page.locator('.hdr__end [popovertarget="qd-controls"]').click();
      await expect(page.locator("#qd-controls")).toBeVisible();
      await expect(bar).toBeHidden();
      await page.keyboard.press("Escape");
      await expect(page.locator("#qd-controls")).toBeHidden();
      await expect(bar).toBeVisible();
      await shot(page, `chrome-bar-390-${p.lang}`, { locator: bar });
    });

    test(`idle: dims, pauses /api/*, any input wakes ${p.path}`, async ({ page }) => {
      await guard(page);
      await page.clock.install({ time: new Date(NOW) });
      await page.goto(new URL(p.path, baseUrl()).href);
      // fake timers: move the clock until the idle module has started
      for (let i = 0; i < 100; i++) {
        const ready = await page.evaluate(() => (document.documentElement.dataset.qdReady || "").split(" "));
        if (ready.includes("idle") && ready.includes("status")) break;
        await page.clock.runFor(200);
      }
      await page.clock.fastForward("05:05");
      await page.clock.runFor(1000);
      const html = page.locator("html");
      await expect(html).toHaveAttribute("data-idle", "");
      await expect(html).toHaveAttribute("data-motion", "off");
      const dim = await page.evaluate(() => getComputedStyle(document.body, "::after").backgroundColor);
      expect(dim, "page dimmed").toMatch(/rgba\(0, 0, 0, 0\.\d+\)/);
      const api = [];
      page.on("request", (r) => {
        if (new URL(r.url()).pathname.startsWith("/api/")) api.push(r.url());
      });
      await page.clock.runFor(10 * 60 * 1000);
      expect(api, "no /api/* read while idle").toEqual([]);
      await page.mouse.move(40, 300);
      await expect(html).not.toHaveAttribute("data-idle", "");
      await expect(html).toHaveAttribute("data-motion", /full|reduced/);
      await page.clock.runFor(500);
      await expect.poll(() => api.length, "a wake reads /api/* again").toBeGreaterThan(0);
    });
  });
}

// The search key hint (header chip from 1240 px, the control sheet's row,
// the mascot's tip on a keyboard screen): "Ctrl K", and "⌘K" on Apple
// platforms. The bootstrap decides it before the first paint
// (<html data-keys="mac">), so the hint never changes on screen.
for (const platform of ["Win32", "MacIntel", "iPhone"]) {
  test(`search key hint on ${platform}`, async ({ page }, testInfo) => {
    await page.addInitScript((pf) => Object.defineProperty(Navigator.prototype, "platform", { get: () => pf }), platform);
    await guard(page);
    await open(page, "/", { theme: "light" });
    const mac = platform !== "Win32";
    const keys = await page.evaluate(() => document.documentElement.dataset.keys ?? null);
    expect(keys).toBe(mac ? "mac" : null);
    const hints = await page.evaluate(() => Array.from(document.querySelectorAll("kbd[data-k]"), (k) => getComputedStyle(k, "::after").content));
    expect(hints).toEqual([mac ? '"⌘K"' : '"Ctrl K"', mac ? '"⌘K"' : '"Ctrl K"']);
    if (testInfo.project.name === "1440") {
      // the mascot's tooltip (a tap opens it) with its keyboard tip
      await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("mascot"));
      await page.locator(".mascot").click();
      await page.locator(".mhint").waitFor({ state: "visible" });
      const tips = await page.locator(".mhint__tip").evaluateAll((els) => els.filter((el) => el.checkVisibility()).map((el) => el.textContent.trim()));
      const ctrl = await page.evaluate(() => document.querySelector(".mhint__tip--key").textContent.trim());
      expect(tips).toHaveLength(1);
      if (mac) expect(tips[0]).toContain("⌘K");
      else expect(tips[0]).toBe(ctrl);
    }
  });
}
