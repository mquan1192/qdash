// Bookmarks (R1-16; owner decisions of 18/12): every bookmark as a logo
// only (no visible name, no status dot), the name as accessible name and as
// a tooltip on hover and keyboard focus, a link without a logo showing its
// initial, grouped by category, with chips that filter (a labelled toolbar,
// aria-pressed) and every category shown without script. Acceptance: 60
// links in 8 categories (tests/fixtures/bookmarks.toml, appended to the
// fixture config) stay under 2 screens at 390 px and 1 at 1440 px; targets
// >= 44 px on phones and >= 32 px on desktops; no image request leaves the
// origin; axe clean and rendered contrast in both themes and languages.
// Bookmarks hold no live data, so the state cells of R1-PLAN § 5 do not
// apply. Words come from the Fluent files, never from this file.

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
const card = (page) => page.locator('#shortcuts [data-qd="bookmarks"]');

async function openPage(page, p, opts = {}) {
  const outside = await guardOrigin(page, new URL(q.base).origin);
  await open(page, new URL(p.path, q.base).href, opts);
  return outside;
}

/** Scrolls to the group and waits until features/bookmarks.js has started. */
async function reach(page) {
  await card(page).scrollIntoViewIfNeeded();
  await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("bookmarks"));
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
    Array.from(root.querySelectorAll(".bm__a"), (a) => {
      const r = a.getBoundingClientRect();
      const img = a.querySelector("img");
      return {
        w: r.width,
        h: r.height,
        label: a.getAttribute("aria-label"),
        tip: a.querySelector(".bm__tip")?.textContent,
        visible: a.innerText.trim(),
        initial: a.querySelector(".bm__initial")?.textContent ?? null,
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
        // the chips' place is kept before the script runs: no shift when they appear
        const before = await card(page).evaluate((el) => el.querySelector(".bm__cats").offsetTop);
        await reach(page);
        expect(await card(page).evaluate((el) => el.querySelector(".bm__cats").offsetTop)).toBe(before);

        // 60 links in 8 categories (plus the fixture's one): under 2 screens at 390, 1 at 1440
        const vh = page.viewportSize().height;
        const height = (await group(page).boundingBox()).height;
        testInfo.annotations.push({ type: "bookmarks height", description: `${Math.round(height)} px, viewport ${vh} px` });
        expect(height).toBeLessThan(phone ? 2 * vh : vh);

        // logo only: no visible name; the name is the accessible name and the tooltip
        const all = await links(page);
        expect(all).toHaveLength(LINKS);
        const min = phone ? 44 : 32;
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

        // chips: a labelled toolbar, one pressed, one tab stop
        const bar = card(page).getByRole("toolbar");
        await expect(bar).toBeVisible();
        await expect(bar).toHaveAttribute("aria-label", w["shortcuts-chips"]);
        const chips = bar.getByRole("button");
        await expect(chips).toHaveCount(CATEGORIES + 1);
        await expect(chips.first()).toHaveText(w["shortcuts-all"]);
        await expect(bar.locator('[aria-pressed="true"]')).toHaveCount(1);
        await expect(bar.locator('[tabindex="0"]')).toHaveCount(1);
        for (const box of await chips.evaluateAll((bs) => bs.map((b) => b.getBoundingClientRect().height))) {
          expect(box).toBeGreaterThanOrEqual(phone ? 44 : 24);
        }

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

        // logos stand on a light plate in both themes (dark marks stay readable at night)
        const plate = await card(page).locator(".bm__a").first().evaluate((a) => getComputedStyle(a).backgroundColor);
        const [r, g, b] = plate.match(/\d+/g).map(Number);
        expect(0.2126 * r + 0.7152 * g + 0.0722 * b, `plate ${plate}`).toBeGreaterThan(200);

        await group(page).scrollIntoViewIfNeeded();
        await groupShot(page, `bookmarks-${testInfo.project.name}-${p.lang}-${theme}`, group(page));
      });
    }
  }

  test("chips filter by category, by pointer and by keyboard", async ({ page }) => {
    const w = words("vi");
    await openPage(page, PAGES[0]);
    await settle(page);
    await reach(page);
    const bar = card(page).getByRole("toolbar");
    const cats = card(page).locator(".bm__cat");
    await expect(cats).toHaveCount(CATEGORIES);
    // one category
    await bar.locator('[data-cat="bm-news"]').click();
    await expect(bar.locator('[data-cat="bm-news"]')).toHaveAttribute("aria-pressed", "true");
    await expect(bar.locator('[aria-pressed="true"]')).toHaveCount(1);
    await expect(cats.filter({ visible: true })).toHaveCount(1);
    await expect(card(page).locator('.bm__cat[data-cat="bm-news"]')).toBeVisible();
    // all again
    await bar.getByRole("button", { name: w["shortcuts-all"] }).click();
    await expect(cats.filter({ visible: true })).toHaveCount(CATEGORIES);
    // keyboard: one tab stop, arrows move, Home and End jump, Enter presses
    const pressed = bar.locator('[aria-pressed="true"]');
    await pressed.focus();
    await page.keyboard.press("ArrowRight");
    await expect(bar.locator(":focus")).toHaveAttribute("data-cat", "family");
    await page.keyboard.press("End");
    await expect(bar.locator(":focus")).toHaveAttribute("data-cat", "bm-media");
    await page.keyboard.press("Enter");
    await expect(bar.locator('[data-cat="bm-media"]')).toHaveAttribute("aria-pressed", "true");
    await expect(cats.filter({ visible: true })).toHaveCount(1);
    await expect(bar.locator('[tabindex="0"]')).toHaveAttribute("data-cat", "bm-media");
    await page.keyboard.press("Home");
    await expect(bar.locator(":focus")).toHaveText(w["shortcuts-all"]);
    await page.keyboard.press(" ");
    await expect(cats.filter({ visible: true })).toHaveCount(CATEGORIES);
    // Tab leaves the toolbar for the card's about button (A16), then the
    // first link, whose tooltip shows its name
    await page.keyboard.press("Tab");
    await expect(card(page).locator('.bm__top [popovertarget="about-shortcuts"]')).toBeFocused();
    await page.keyboard.press("Tab");
    const first = card(page).locator(".bm__a").first();
    await expect(first).toBeFocused();
    const tip = first.locator(".bm__tip");
    await expect(tip).toBeVisible();
    await expect(tip).toHaveText((await first.getAttribute("aria-label")) || "");
    await page.keyboard.press("Tab");
    await expect(tip).toBeHidden();
    await expect(card(page).locator(".bm__a").nth(1).locator(".bm__tip")).toBeVisible();
  });

  test("the tooltip shows the name inside the card", async ({ page }, testInfo) => {
    await openPage(page, PAGES[0]);
    await settle(page);
    await reach(page);
    const box = await card(page).boundingBox();
    const all = card(page).locator(".bm__a");
    // the right-most link of the card, then the left-most
    const xs = await all.evaluateAll((as) => as.map((a) => a.getBoundingClientRect().right));
    const right = xs.indexOf(Math.max(...xs));
    for (const i of [right, 0]) {
      const link = all.nth(i);
      await link.scrollIntoViewIfNeeded();
      if (testInfo.project.name === "1440") await link.hover();
      else await link.focus();
      const tip = link.locator(".bm__tip");
      await expect(tip).toBeVisible();
      await expect(tip).toHaveText((await link.getAttribute("aria-label")) || "");
      await nextFrames(page, 3);
      const t = await tip.boundingBox();
      expect(t.x, "tooltip left").toBeGreaterThanOrEqual(box.x);
      expect(t.x + t.width, "tooltip right").toBeLessThanOrEqual(box.x + box.width);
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

  test("every category shows and the chips stay hidden", async ({ page }) => {
    const outside = await guardOrigin(page, new URL(q.base).origin);
    await page.goto(new URL("/", q.base).href);
    await card(page).scrollIntoViewIfNeeded();
    await expect(card(page).getByRole("toolbar")).toBeHidden();
    await expect(card(page).locator(".bm__cat").filter({ visible: true })).toHaveCount(CATEGORIES);
    await expect(card(page).locator(".bm__a").filter({ visible: true })).toHaveCount(LINKS);
    expect(outside).toEqual([]);
  });
});
