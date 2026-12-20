// Bookmarks in the Shortcut zone (R1-16; layout v3, owner 18/12/2026):
// every bookmark of a `bookmarks` category as a logo only (no visible name,
// no status dot), the name as accessible name and as a tooltip on hover
// and keyboard focus, a link without a logo showing its initial, grouped by
// category, every category shown with or without script (no chips any
// more: the owner's Shortcut zone shows every link). Acceptance: 60 links
// in 8 categories (tests/fixtures/bookmarks.toml, appended to the fixture
// config) stay under 2 screens at 390 px and 1 at 1440 px; targets >= 44 px
// on phones and >= 40 px on desktops; no image request leaves the origin;
// axe clean and rendered contrast in both themes and languages. Bookmarks
// hold no live data, so the state cells of R1-PLAN § 5 do not apply. Words
// come from the Fluent files, never from this file.

import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { measureView, describe as say } from "../lib/contrast.mjs";
import { PAGES, THEMES } from "../lib/fixture.mjs";
import { nextFrames, open, settle, shot } from "../lib/page.mjs";
import { ROOT, startQdash } from "../lib/seed.mjs";
import { guardOrigin } from "../lib/states.mjs";

const require = createRequire(import.meta.url);
const AXE = require.resolve("axe-core/axe.min.js");
const FIXTURE = fs.readFileSync(path.join(ROOT, "tests/fixtures/bookmarks.toml"), "utf8");
/** Links: the 60 of the bookmarks fixture and the one of qdash.toml ("family"). */
const LINKS = 61;
const CATEGORIES = 9;

/** `key = value` lines of locales/<lang>/bookmarks.ftl. */
function words(lang) {
  const text = fs.readFileSync(path.join(ROOT, `locales/${lang}/bookmarks.ftl`), "utf8");
  return Object.fromEntries(
    text
      .split("\n")
      .map((l) => l.match(/^([a-z][a-z0-9-]*) = (.+)$/))
      .filter(Boolean)
      .map((m) => [m[1], m[2].trim()]),
  );
}

let q;
test.beforeAll(async () => {
  q = await startQdash({ config: FIXTURE });
});
test.afterAll(async () => {
  await q?.stop();
});

const group = (page) => page.locator("#shortcuts");
const card = (page) => page.locator("#shortcuts");

async function openPage(page, p, opts = {}) {
  const outside = await guardOrigin(page, new URL(q.base).origin);
  await open(page, new URL(p.path, q.base).href, opts);
  return outside;
}

/** Scrolls to the zone and waits until features/tips.js has started. */
async function reach(page) {
  await card(page).scrollIntoViewIfNeeded();
  await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("tips"));
  await nextFrames(page);
}

/** Report screenshot of the group (the off-screen skip link would show at a stitch). */
async function groupShot(page, name, locator) {
  const style = await page.addStyleTag({ content: ".skip{display:none}" });
  await shot(page, name, { locator });
  await style.evaluate((s) => s.remove());
}

/** Where the group is in the viewport, and the page's height. */
const place = (page) =>
  group(page).evaluate((el) => `${Math.round(el.getBoundingClientRect().top)} ${document.documentElement.scrollHeight}`);

/**
 * Rendered contrast of the current view, taken only while the group holds
 * still (cards above it may still settle: a frame or a month loading), so
 * the pixels match the text boxes.
 */
async function measureStill(page, seen) {
  for (let attempt = 0; attempt < 5; attempt++) {
    let last = await place(page);
    for (let i = 0; i < 10; i++) {
      await page.waitForTimeout(100);
      const now = await place(page);
      if (now === last) break;
      last = now;
    }
    const trial = new Set(seen);
    const results = await measureView(page, "#shortcuts", trial);
    if ((await place(page)) === last) {
      for (const k of trial) seen.add(k);
      return results;
    }
  }
  throw new Error("the bookmarks group kept moving");
}

async function axe(page, scope) {
  if (!(await page.evaluate(() => "axe" in window))) await page.addScriptTag({ path: AXE });
  return page.evaluate(async (scope) => {
    const r = await window.axe.run(document.querySelector(scope), {
      runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa", "best-practice"] },
      resultTypes: ["violations"],
    });
    return r.violations
      .filter((v) => v.impact === "serious" || v.impact === "critical")
      .map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`);
  }, scope);
}

/** Every link: box, accessible name, tooltip text, visible text, logo or initial. */
function links(page) {
  return card(page).evaluate((root) =>
    Array.from(root.querySelectorAll(".sc__a"), (a) => {
      const r = a.getBoundingClientRect();
      const img = a.querySelector("img");
      return {
        w: r.width,
        h: r.height,
        label: a.getAttribute("aria-label"),
        tip: a.parentElement.querySelector(":scope > .tip")?.textContent,
        visible: a.innerText.trim(),
        initial: a.querySelector(".sc__initial")?.textContent ?? null,
        img: img ? { src: img.getAttribute("src"), alt: img.getAttribute("alt") } : null,
      };
    }),
  );
}

test.describe("with script", () => {
  test.use({ bypassCSP: true });

  for (const p of PAGES) {
    for (const theme of THEMES) {
      test(`fits, reads and stays local ${p.path} ${theme}`, async ({ page }, testInfo) => {
        const phone = testInfo.project.name === "390";
        const w = words(p.lang);
        const outside = await openPage(page, p, { theme });
        await settle(page);
        // the script adds nothing to the zone: no shift when it starts
        const before = await card(page).evaluate((el) => el.offsetHeight);
        await reach(page);
        expect(await card(page).evaluate((el) => el.offsetHeight)).toBe(before);
        // the shortcuts heading for screen readers, the category names visible
        await expect(card(page).locator("h2")).toHaveText(w["shortcuts-title"]);
        await expect(card(page).locator(".sc__icons")).toHaveCount(CATEGORIES);

        // 60 links in 8 categories (plus the fixture's one): under 2 screens at 390, 1 at 1440
        const vh = page.viewportSize().height;
        const height = (await group(page).boundingBox()).height;
        testInfo.annotations.push({ type: "bookmarks height", description: `${Math.round(height)} px, viewport ${vh} px` });
        expect(height).toBeLessThan(phone ? 2 * vh : vh);

        // logo only: no visible name; the name is the accessible name and the tooltip
        const all = await links(page);
        expect(all).toHaveLength(LINKS);
        const min = phone ? 44 : 40;
        for (const l of all) {
          expect(l.label, "accessible name").toBeTruthy();
          expect(l.tip).toBe(l.label);
          expect(l.w, `${l.label} width`).toBeGreaterThanOrEqual(min);
          expect(l.h, `${l.label} height`).toBeGreaterThanOrEqual(min);
          if (l.img) {
            expect(l.img.alt).toBe("");
            expect(l.img.src.startsWith("/assets/icons/")).toBe(true);
            expect(l.visible).toBe("");
          } else {
            expect(l.initial).toBe(l.label.charAt(0).toLocaleUpperCase(p.lang));
            expect(l.visible).toBe(l.initial);
          }
        }
        // a real logo where one exists, the initial where none does
        // (its view in the icon sprite when the assets are embedded, R2-01)
        expect(all.find((l) => l.label === "Perplexity").img.src).toMatch(/^\/assets\/icons\/(bookmarks\/perplexity\.|sprite\.[0-9a-f]{16}\.svg#perplexity$)/);
        expect(all.find((l) => l.label === "DeepSeek").initial).toBe("D");
        // no status dots
        await expect(card(page).locator(".dot, [data-state]")).toHaveCount(0);

        // every logo loads from the page's own origin, and nothing else leaves it
        await card(page).evaluate((el) => el.querySelectorAll("img").forEach((i) => (i.loading = "eager")));
        await page.waitForFunction(() =>
          Array.from(document.querySelectorAll("#shortcuts img")).every((i) => i.complete && i.naturalWidth > 0),
        );
        expect(outside, "requests outside the origin").toEqual([]);

        // accessibility and rendered contrast (headings, chips, initials)
        expect(await axe(page, "#shortcuts"), "serious or critical axe violations").toEqual([]);
        const seen = new Set();
        const results = [];
        const top = await group(page).evaluate((el) => el.getBoundingClientRect().top + window.scrollY);
        for (let y = top - 60; y < top + height; y += vh - 120) {
          await page.evaluate((y) => window.scrollTo(0, y), y);
          results.push(...(await measureStill(page, seen)));
        }
        expect(results.filter((r) => r.kind === "text").length).toBeGreaterThan(20);
        expect(results.filter((r) => r.ratio < r.need).map(say), "rendered contrast").toEqual([]);

        // logos stand on a light plate in both themes (dark marks stay
        // readable at night), one plate for every Shortcut logo; at night it
        // is dimmed to about luminance 0.45 (R2-art m2)
        const plates = await card(page)
          .locator(".sc__a, .tile__icon")
          .evaluateAll((els) => [...new Set(els.map((a) => getComputedStyle(a).backgroundColor))]);
        if (theme === "dark") expect(plates, "one night plate").toHaveLength(1);
        for (const plate of plates) {
          const lum = plate.match(/[\d.]+/g).slice(0, 3).map((v) => {
            const c = Number(v) / 255;
            return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
          });
          const y = 0.2126 * lum[0] + 0.7152 * lum[1] + 0.0722 * lum[2];
          if (theme === "dark") expect(y, `night plate ${plate}`).toBeGreaterThan(0.4);
          if (theme === "dark") expect(y, `night plate ${plate}`).toBeLessThan(0.5);
        }
        const plate = await card(page).locator(".sc__a").first().evaluate((a) => getComputedStyle(a).backgroundColor);
        const [r, g, b] = plate.match(/\d+/g).map(Number);
        expect(0.2126 * r + 0.7152 * g + 0.0722 * b, `plate ${plate}`).toBeGreaterThan(theme === "dark" ? 170 : 200);

        await group(page).scrollIntoViewIfNeeded();
        await groupShot(page, `bookmarks-${testInfo.project.name}-${p.lang}-${theme}`, group(page));
      });
    }
  }

  test("the keyboard reaches every link, and each tooltip shows its name", async ({ page }) => {
    await openPage(page, PAGES[0]);
    await settle(page);
    await reach(page);
    const all = card(page).locator(".sc__a");
    const first = all.first();
    await first.focus();
    const tip = page.locator("#shortcuts .sc__i").first().locator(".tip");
    await expect(tip).toBeVisible();
    await expect(tip).toHaveText((await first.getAttribute("aria-label")) || "");
    await page.keyboard.press("Tab");
    await expect(tip).toBeHidden();
    await expect(all.nth(1)).toBeFocused();
    await expect(page.locator("#shortcuts .sc__i").nth(1).locator(".tip")).toBeVisible();
    // Escape hides it while focus stays (WCAG 1.4.13)
    await page.keyboard.press("Escape");
    await expect(page.locator("#shortcuts .sc__i").nth(1).locator(".tip")).toBeHidden();
    await expect(all.nth(1)).toBeFocused();
  });

  test("the tooltip shows the name inside the window", async ({ page }, testInfo) => {
    await openPage(page, PAGES[0]);
    await settle(page);
    await reach(page);
    const box = { x: 0, width: page.viewportSize().width };
    const all = card(page).locator(".sc__a");
    // the right-most link of the card, then the left-most
    const xs = await all.evaluateAll((as) => as.map((a) => a.getBoundingClientRect().right));
    const right = xs.indexOf(Math.max(...xs));
    for (const i of [right, 0]) {
      const link = all.nth(i);
      await link.scrollIntoViewIfNeeded();
      if (testInfo.project.name === "1440") await link.hover();
      else await link.focus();
      const tip = link.locator("xpath=following-sibling::span[contains(@class,'tip')]");
      await expect(tip).toBeVisible();
      await expect(tip).toHaveText((await link.getAttribute("aria-label")) || "");
      await nextFrames(page, 3);
      const t = await tip.boundingBox();
      expect(t.x, "tooltip left").toBeGreaterThanOrEqual(box.x);
      expect(t.x + t.width, "tooltip right").toBeLessThanOrEqual(box.x + box.width);
      // never over its own link
      const l = await link.boundingBox();
      expect(t.y + t.height, "tooltip above the link").toBeLessThanOrEqual(l.y + 1);
      await groupShot(page, `bookmarks-tip-${testInfo.project.name}-${i === 0 ? "left" : "right"}`, card(page));
      await page.mouse.move(0, 0);
      await page.evaluate(() => document.activeElement?.blur());
    }
  });

  test("nothing animates at rest", async ({ page }) => {
    await openPage(page, PAGES[0]);
    await settle(page);
    await reach(page);
    await page.waitForTimeout(3000);
    expect(await page.evaluate(() => document.getAnimations().filter((a) => a.playState === "running").length)).toBe(0);
  });
});

test.describe("without script", () => {
  test.use({ javaScriptEnabled: false });

  test("every category and every link shows", async ({ page }) => {
    const outside = await guardOrigin(page, new URL(q.base).origin);
    await page.goto(new URL("/", q.base).href);
    await card(page).scrollIntoViewIfNeeded();
    await expect(card(page).locator(".sc__icons").filter({ visible: true })).toHaveCount(CATEGORIES);
    await expect(card(page).locator(".sc__a").filter({ visible: true })).toHaveCount(LINKS);
    expect(outside).toEqual([]);
  });
});
