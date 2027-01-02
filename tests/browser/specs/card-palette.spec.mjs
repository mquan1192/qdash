// Command palette (R2-07; R2-PLAN § 2.7, RQ-14). The search dialog with
// features/palette.js: Ctrl/⌘ K, "/" and the header chip open it; the field
// is a combobox over a listbox of labelled groups (aria-activedescendant,
// focus stays in the field); ↑ ↓ wrap, Home / End, Enter runs, Tab stays in
// the dialog, Esc closes and focus goes back to the opener. Folded search:
// "tu vi" finds Tử Vi, "tet" finds Tết, "6/2/2027" finds the day and the
// countdown line, app hints and the Shortcut links are searchable, unmatched
// text offers the Google row. axe with it open in both themes, at most three
// glass surfaces, the handler time of opening and of typing with the CPU
// slowed four times (vitals.spec gates the full event time), and the plain
// form without script. Words come from the
// page and the island, never typed here, except the owner's fixed labels and
// names of the test config (tests/fixtures/qdash.toml).

import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { BUDGETS, PAGES, THEMES } from "../lib/fixture.mjs";
import { baseUrl, guard, island, nextFrames, open, paneOpen, settle, shot } from "../lib/page.mjs";

const require = createRequire(import.meta.url);
const AXE = require.resolve("axe-core/axe.min.js");

/** Names of the test config and the owner's labels, per page language. */
const WORDS = {
  vi: { app: ["tu vi", "Tử Vi"], hint: ["immich", "Ảnh"], link: ["truong", "Trường học", "Gia đình"], tet: "Tết Nguyên Đán", day: "06/02/2027", dark: "toi", section: ["lich", "Lịch & Thời tiết"] },
  en: { app: ["astro", "Astrology"], hint: ["immich", "Photos"], link: ["school", "School", "Family"], tet: "Tết (Lunar New Year)", day: "6 Feb 2027", dark: "dark", section: ["calen", "Calendar & Weather"] },
};

const wide = (page) => page.viewportSize().width >= 760;
const opener = (page) => page.locator(wide(page) ? ".hdr__end .chip--search" : ".jump__search");

async function ready(page, ...ids) {
  await page.waitForFunction((ids) => {
    const have = (document.documentElement.dataset.qdReady || "").split(" ");
    return ids.every((id) => have.includes(id));
  }, ids);
}

/** The rows on screen: group word, option name and detail, selection. */
function rows(page) {
  return page.evaluate(() =>
    Array.from(document.querySelectorAll('#qd-pal [role="option"]'), (o) => ({
      id: o.id,
      group: document.getElementById(o.closest('[role="group"]').getAttribute("aria-labelledby"))?.textContent,
      name: o.querySelector("b")?.textContent,
      sub: o.querySelector("small")?.textContent || "",
      selected: o.getAttribute("aria-selected") === "true",
    })),
  );
}

async function typeQuery(page, q) {
  const input = page.locator("#qd-search input");
  await input.fill("");
  await input.pressSequentially(q);
  await expect.poll(() => page.evaluate(() => document.querySelector('#qd-pal [role="option"]') !== null)).toBe(true);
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

/** Runs in the page: glass surfaces (backdrop-filter) rendered in view. */
function glassInView() {
  const found = [];
  for (const el of document.querySelectorAll("*")) {
    if (getComputedStyle(el).display === "none") continue;
    if ((getComputedStyle(el).backdropFilter || "none") === "none") continue;
    if (!el.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
    const r = el.getBoundingClientRect();
    if (r.width < 1 || r.height < 1 || r.bottom <= 0 || r.top >= innerHeight) continue;
    found.push(`${el.tagName.toLowerCase()}.${el.className}`);
  }
  return found;
}

/** Google answers empty (recorded); anything else outside the test server is aborted. */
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

/** Event Timing entries from now on (the INP source). */
async function recordEvents(page) {
  await page.evaluate(() => {
    window.__qdEvents = [];
    new PerformanceObserver((list) => {
      for (const e of list.getEntries()) {
        window.__qdEvents.push({ name: e.name, duration: e.duration, processing: e.processingEnd - e.processingStart });
      }
    }).observe({ type: "event", durationThreshold: 16, buffered: false });
  });
}

async function slowest(page, what) {
  await nextFrames(page, 3);
  await page.waitForTimeout(150);
  return page.evaluate((what) => Math.max(0, ...window.__qdEvents.map((e) => e[what])), what);
}

const median = (list) => [...list].sort((a, b) => a - b)[Math.floor(list.length / 2)];

for (const p of PAGES) {
  const w = WORDS[p.lang];

  test.describe(`palette ${p.path}`, () => {
    test.use({ bypassCSP: true });

    test(`keyboard path and roles ${p.path}`, async ({ page }) => {
      await guard(page);
      await open(page, p.path, { theme: "light" });
      await settle(page);
      await ready(page, "search");
      const dialog = page.locator("#qd-search");
      const input = dialog.locator("input");
      const list = page.locator("#qd-pal");
      const strings = (await island(page)).chrome;

      // before any use: no listbox in the markup (contract A3), a plain field
      await expect(page.locator("#qd-search [role=listbox]")).toHaveCount(0);

      // Ctrl K from a focused link: the dialog, the field focused
      const brand = page.locator(".brand");
      await brand.focus();
      await page.keyboard.press("Control+k");
      await expect(dialog).toBeVisible();
      await expect(input).toBeFocused();
      await ready(page, "palette");
      await expect(dialog).toHaveAttribute("role", "dialog");
      await expect(dialog).toHaveAttribute("aria-modal", "true");
      await expect(input).toHaveAttribute("role", "combobox");
      await expect(input).toHaveAttribute("aria-autocomplete", "list");
      await expect(input).toHaveAttribute("aria-controls", "qd-pal");
      await expect(input).toHaveAttribute("aria-expanded", "true");
      await expect(list).toHaveAttribute("role", "listbox");
      // empty query: apps and commands, nothing chosen yet
      let r = await rows(page);
      expect([...new Set(r.map((x) => x.group))]).toEqual([strings.apps, strings.commands]);
      expect(r.length).toBeLessThanOrEqual(12);
      expect(r.some((x) => x.selected)).toBe(false);
      await expect(input).not.toHaveAttribute("aria-activedescendant", /./);
      // every group is labelled by its word
      for (const g of await list.locator('[role="group"]').all()) {
        const id = await g.getAttribute("aria-labelledby");
        await expect(page.locator(`#${id}`)).not.toBeEmpty();
      }

      // typing: the first row is chosen, focus stays in the field
      await typeQuery(page, w.app[0]);
      r = await rows(page);
      expect(r[0].name).toBe(w.app[1]);
      expect(r[0].selected).toBe(true);
      await expect(input).toHaveAttribute("aria-activedescendant", r[0].id);
      expect(r.at(-1).group, "the Google row is last").toBe(strings.web);
      const last = r.length - 1;
      // ↓ ↑ move and wrap; Home and End once in the list
      const chosen = () => input.getAttribute("aria-activedescendant");
      await page.keyboard.press("ArrowUp");
      expect(await chosen()).toBe(r[last].id);
      await page.keyboard.press("ArrowDown");
      expect(await chosen()).toBe(r[0].id);
      if (r.length > 1) {
        await page.keyboard.press("ArrowDown");
        expect(await chosen()).toBe(r[1].id);
      }
      await page.keyboard.press("End");
      expect(await chosen()).toBe(r[last].id);
      await page.keyboard.press("Home");
      expect(await chosen()).toBe(r[0].id);
      await expect(page.locator(`#${r[0].id}`)).toHaveAttribute("aria-selected", "true");
      await expect(input).toBeFocused();
      // the count is said after a short rest
      const n = r.filter((x) => x.group !== strings.web).length;
      const said = n === 1 ? strings.one : strings.count.replace("{n}", String(n));
      await expect(page.locator("[data-pal-say]")).toHaveText(said);
      await expect(page.locator("[data-pal-say]")).toHaveAttribute("aria-live", "polite");

      // Tab stays in the dialog: field → button → close → field, and back
      // (the close button: owner, 21/12/2026)
      await page.keyboard.press("Tab");
      await expect(dialog.locator("button[type=submit]")).toBeFocused();
      await page.keyboard.press("Tab");
      await expect(dialog.locator(".srch__x")).toBeFocused();
      await page.keyboard.press("Tab");
      await expect(input).toBeFocused();
      await page.keyboard.press("Shift+Tab");
      await expect(dialog.locator(".srch__x")).toBeFocused();
      await page.keyboard.press("Shift+Tab");
      await expect(dialog.locator("button[type=submit]")).toBeFocused();
      await page.keyboard.press("Shift+Tab");
      await expect(input).toBeFocused();

      // Esc closes (also with text in the field); focus back on the opener
      await page.keyboard.press("Escape");
      await expect(dialog).toBeHidden();
      await expect(brand).toBeFocused();
      await expect(page.locator("#qd-search [role=listbox]")).toHaveCount(0);
      await expect(input).toHaveAttribute("aria-expanded", "false");

      // "/" outside a text field opens it; Ctrl K closes it again
      await page.keyboard.press("/");
      await expect(dialog).toBeVisible();
      await expect(input).toBeFocused();
      await page.keyboard.press("Control+k");
      await expect(dialog).toBeHidden();
      await expect(brand).toBeFocused();
      // ⌘ K too; the header button or the phone bar's button, then Esc
      await page.keyboard.press("Meta+k");
      await expect(dialog).toBeVisible();
      await page.keyboard.press("Escape");
      const button = opener(page);
      await button.click();
      await expect(dialog).toBeVisible();
      await expect(input).toBeFocused();
      await page.keyboard.press("Escape");
      await expect(dialog).toBeHidden();
      await expect(button).toBeFocused();
    });

    test(`folded search, dates, hints, shortcuts, commands, Google ${p.path}`, async ({ page, context }) => {
      const google = await catchGoogle(context);
      await open(page, p.path, { theme: "light" });
      await settle(page);
      await ready(page, "search");
      const strings = (await island(page)).chrome;
      const dialog = page.locator("#qd-search");
      await page.keyboard.press("Control+k");
      await ready(page, "palette");

      const find = async (q) => {
        await typeQuery(page, q);
        return rows(page);
      };
      // "tu vi" / "astro": the app, first
      let r = await find(w.app[0]);
      expect(r[0]).toMatchObject({ group: strings.apps, name: w.app[1] });
      // a hint of the config (the app's subtitle) finds the app
      r = await find(w.hint[0]);
      expect(r.find((x) => x.name === w.hint[1])?.group).toBe(strings.apps);
      // the Shortcut links, with their category
      r = await find(w.link[0]);
      expect(r.find((x) => x.name === w.link[1])).toMatchObject({ group: strings.links, sub: w.link[2] });
      // "tet": Tết in the dates group, with its date
      r = await find("tet");
      const tet = r.find((x) => x.name === w.tet);
      expect(tet, `rows for "tet": ${JSON.stringify(r)}`).toMatchObject({ group: strings.days });
      expect(tet.sub).toContain(w.day);
      // "6/2/2027": the day itself first, then the countdown line of that day
      r = await find("6/2/2027");
      const days = r.filter((x) => x.group === strings.days);
      expect(days[0].name).toContain(w.day);
      expect(days[0].sub).toBe(strings.day);
      expect(days.map((x) => x.name)).toContain(w.tet);
      // a section of the jump bar
      r = await find(w.section[0]);
      expect(r.find((x) => x.name === w.section[1])?.group).toBe(strings.sections);

      // Enter on the day: the calendar shows February 2027 with the 6th focused
      await find("6/2/2027");
      await page.keyboard.press("Enter");
      await expect(dialog).toBeHidden();
      await expect(page.locator('td[data-date="2027-02-06"]')).toBeFocused();
      await expect(page.locator('td[data-date="2027-02-06"]')).toHaveAttribute("aria-selected", "true");

      // a command: the theme turns dark, as from the control sheet
      await page.keyboard.press("Control+k");
      r = await find(w.dark);
      expect(r[0].group).toBe(strings.commands);
      await page.keyboard.press("Enter");
      await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
      await expect(dialog).toBeHidden();

      // unmatched text: only the Google row, which searches in a new tab
      await page.keyboard.press("Control+k");
      r = await find("qhome xyzzy lịch");
      expect(r).toHaveLength(1);
      expect(r[0]).toMatchObject({ group: strings.web, name: await page.locator("#qd-search-h").textContent(), sub: "qhome xyzzy lịch", selected: true });
      expect(r[0].name).toBe(p.lang === "vi" ? "Tìm trên Google" : "Search Google");
      // the fragment may still follow the page on screen (features/jump.js)
      const here = page.url().split("#")[0];
      const tab = context.waitForEvent("page");
      await page.keyboard.press("Enter");
      await tab;
      await expect.poll(() => google.length).toBeGreaterThan(0);
      expect(page.url().split("#")[0]).toBe(here);
      const url = new URL(google[0]);
      expect(url.origin + url.pathname).toBe("https://www.google.com/search");
      expect(url.searchParams.get("q")).toBe("qhome xyzzy lịch");
      await expect(dialog).toBeHidden();
    });

    for (const theme of THEMES) {
      test(`axe, glass and screenshots with it open, ${theme} ${p.path}`, async ({ page }) => {
        await guard(page);
        await open(page, p.path, { theme });
        await settle(page);
        await ready(page, "search");
        await opener(page).click();
        await ready(page, "palette");
        await expect(page.locator('#qd-pal [role="option"]').first()).toBeVisible();
        const size = `${page.viewportSize().width}-${p.lang}-${theme}`;
        await axe(page, `palette open, empty query, ${theme}`);
        await shot(page, `palette-${size}-empty`);
        await typeQuery(page, "t");
        await page.keyboard.press("ArrowDown");
        await nextFrames(page);
        await axe(page, `palette open with results, ${theme}`);
        const glass = await page.evaluate(glassInView);
        expect(glass.length, `glass with the palette open: ${glass.join(", ")}`).toBeLessThanOrEqual(BUDGETS.glass_per_view);
        // rows are pointer targets of 44 px at least
        for (const o of await page.locator('#qd-pal [role="option"]').all()) {
          expect((await o.boundingBox()).height).toBeGreaterThanOrEqual(44);
        }
        await shot(page, `palette-${size}-results`);
        await typeQuery(page, "tet");
        await shot(page, `palette-${size}-tet`);
      });
    }

    test(`event time of opening and typing, CPU slowed 4 times ${p.path}`, async ({ page }) => {
      await guard(page);
      await open(page, p.path, { theme: "light" });
      await settle(page);
      await ready(page, "search");
      const cdp = await page.context().newCDPSession(page);
      await cdp.send("Emulation.setCPUThrottlingRate", { rate: 4 });
      const dialog = page.locator("#qd-search");
      const button = opener(page);
      const open_ = { processing: [], full: [] };
      const typing = { processing: [], full: [] };
      for (let i = 0; i < 3; i++) {
        await recordEvents(page);
        await button.click();
        await expect(dialog).toBeVisible();
        // the first open also loads the module and builds the index
        await ready(page, "palette");
        open_.processing.push(await slowest(page, "processing"));
        open_.full.push(await slowest(page, "duration"));
        await recordEvents(page);
        await page.keyboard.type("tet", { delay: 120 });
        await expect(page.locator('#qd-pal [role="option"]').first()).toBeVisible();
        typing.processing.push(await slowest(page, "processing"));
        typing.full.push(await slowest(page, "duration"));
        await page.keyboard.press("Escape");
        await expect(dialog).toBeHidden();
        await page.evaluate(() => {
          document.querySelector("#qd-search input").value = "";
        });
      }
      await cdp.send("Emulation.setCPUThrottlingRate", { rate: 1 });
      const note = `open processing ${open_.processing.join(" ")}, full ${open_.full.join(" ")}; typing processing ${typing.processing.join(" ")}, full ${typing.full.join(" ")}`;
      test.info().annotations.push({ type: "palette, ms (cpu 4)", description: note });
      console.log(`palette ${page.viewportSize().width} ${p.path} cpu 4: ${note}`);
      // the handlers' own time (processingStart to processingEnd) gates
      // here: input delay and paint depend on the parallel workers of a
      // functional run; the full event time is noted beside it and gated
      // by vitals.spec on the release build, one worker ("search", "typing")
      expect(median(open_.processing), `processing of opening: ${note}`).toBeLessThan(BUDGETS.inp_ms);
      expect(median(typing.processing), `processing of typing: ${note}`).toBeLessThan(BUDGETS.inp_ms);
    });

    test(`without script: the plain form ${p.path}`, async ({ browser }) => {
      const context = await browser.newContext({ javaScriptEnabled: false, viewport: { width: 390, height: 844 } });
      const google = await catchGoogle(context);
      const page = await context.newPage();
      await page.goto(new URL(p.path, baseUrl()).href);
      await page.locator(".jump__search").click();
      const input = page.locator("#qd-search input");
      await expect(input).toBeFocused();
      await expect(input).not.toHaveAttribute("role", /./);
      await expect(page.locator("#qd-pal")).toBeHidden();
      await input.fill("qdash tết");
      const popup = context.waitForEvent("page");
      await page.keyboard.press("Enter");
      await popup;
      await expect.poll(() => google.length).toBeGreaterThan(0);
      expect(new URL(google[0]).searchParams.get("q")).toBe("qdash tết");
      await context.close();
    });
  });
}
