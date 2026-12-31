// The desktop overview of 25/12/2026 (web/css/desk.css): group cards, the
// "Chữ to" switch kept per device, and the whole overview on a short window
// (a 1080p screen at 150 %, about 1280 × 600 CSS px).

import { expect, test } from "@playwright/test";

import { settle } from "../lib/page.mjs";
import { startQdash } from "../lib/seed.mjs";

let q;
test.beforeAll(async () => {
  q = await startQdash({ seed: "fresh", configFile: "config/example/qdash.toml" });
});
test.afterAll(async () => {
  await q?.stop();
});
test.beforeEach(({}, info) => {
  test.skip(info.project.name !== "1440", "sets its own desktop sizes");
});

async function open(browser, width, height, big) {
  const cx = await browser.newContext({ viewport: { width, height } });
  if (big) await cx.addInitScript(() => localStorage.setItem("qdash:big", "on"));
  const page = await cx.newPage();
  await page.route((u) => u.origin !== new URL(q.base).origin, (r) => r.abort());
  await page.goto(`${q.base}/`, { waitUntil: "load" });
  await settle(page);
  return { cx, page };
}

test("the overview fits a short desktop window", async ({ browser }) => {
  for (const [w, h, big] of [
    [1280, 560, false],
    [1280, 600, false],
    [1280, 600, true],
    [1280, 650, true],
    [1366, 657, true],
  ]) {
    const { cx, page } = await open(browser, w, h, big);
    const m = await page.evaluate(() => ({
      foot: document.querySelector(".hero__body").getBoundingClientRect().bottom + scrollY,
      wide: document.documentElement.scrollWidth,
    }));
    expect(m.foot, `${w}×${h} big=${big}: the overview's foot`).toBeLessThanOrEqual(h);
    expect(m.wide).toBeLessThanOrEqual(w);
    await cx.close();
  }
});

test("the header holds the switch from 1000 px", async ({ browser }) => {
  for (const w of [1000, 1024, 1100, 1240, 1360]) {
    for (const big of [false, true]) {
      const { cx, page } = await open(browser, w, 700, big);
      await expect(page.locator(".chip--big")).toBeVisible();
      expect(await page.evaluate(() => document.documentElement.scrollWidth), `${w} big=${big}`).toBeLessThanOrEqual(w);
      await cx.close();
    }
  }
});

test("Chữ to makes the text bigger and is remembered", async ({ browser }) => {
  const { cx, page } = await open(browser, 1280, 600, false);
  const button = page.getByRole("switch", { name: "Chữ to" });
  const size = () => page.locator("#apps .tile__name").first().evaluate((e) => parseFloat(getComputedStyle(e).fontSize));
  await expect(button).toHaveAttribute("aria-checked", "false");
  const before = await size();
  await button.click();
  await expect(button).toHaveAttribute("aria-checked", "true");
  expect(await size()).toBeGreaterThan(before);
  await page.reload({ waitUntil: "load" });
  await expect(page.locator("html")).toHaveAttribute("data-big", "on");
  await button.click();
  await expect(page.locator("html")).toHaveAttribute("data-big", "off");
  expect(await size()).toBe(before);
  await cx.close();
});

test("brokers show the logo only and keep their names for screen readers", async ({ browser }) => {
  const { cx, page } = await open(browser, 1440, 900, false);
  const tile = page.locator(".lz--brokers .tile").first();
  await expect(tile.locator(".tile__link")).toHaveAccessibleName(/\S/);
  expect((await tile.locator(".tile__name").boundingBox()).width).toBeLessThanOrEqual(1);
  await cx.close();
});

// Owner, 01/01/2027: the strip and the tools card have room above and under
// their content, and the strip's bright edge is round the strip, not round
// the overview.
test("the price strip and the tools card have room", async ({ browser }) => {
  for (const [w, h] of [
    [2194, 1080],
    [1440, 900],
    [1280, 600],
  ]) {
    const { cx, page } = await open(browser, w, h, false);
    // features/glass.js listens
    await expect(page.locator("html")).toHaveAttribute("data-loupe", "");
    const m = await page.evaluate(() => {
      const box = (s) => document.querySelector(s).getBoundingClientRect();
      const strip = box(".hero__body > .pstrip");
      return {
        strip: [...document.querySelectorAll(".pstrip__sym")].map((e) => {
          const r = e.getBoundingClientRect();
          return [r.top - strip.top, strip.bottom - r.bottom];
        }),
      };
    });
    for (const [over, under] of m.strip) {
      expect(over, `${w}×${h}: room over a symbol`).toBeGreaterThanOrEqual(8);
      expect(Math.abs(over - under), `${w}×${h}: symbol in the middle`).toBeLessThanOrEqual(1);
    }
    await page.locator(".hero__body > .pstrip").hover();
    const ring = await page.evaluate(() => {
      const el = document.querySelector(".hero__body > .pstrip");
      const cs = getComputedStyle(el, "::before");
      return { w: parseFloat(cs.width) - el.offsetWidth, h: parseFloat(cs.height) - el.offsetHeight };
    });
    expect(Math.abs(ring.w), `${w}×${h}: the edge is as wide as the strip`).toBeLessThanOrEqual(3);
    expect(Math.abs(ring.h), `${w}×${h}: the edge is as high as the strip`).toBeLessThanOrEqual(3);
    await page.locator(".sc--tools .sc__a").first().hover();
    await expect(page.locator(".loupe")).toBeVisible();
    const lens = await page.evaluate(() => {
      const box = (s) => document.querySelector(s).getBoundingClientRect();
      const [l, head, card] = [box(".loupe"), box(".sc--tools .lz__h"), box(".sc--tools")];
      return { over: l.top - head.bottom, under: card.bottom - l.bottom };
    });
    expect(lens.over, `${w}×${h}: the lens is under the title`).toBeGreaterThanOrEqual(0);
    expect(lens.under, `${w}×${h}: the lens is inside the card`).toBeGreaterThanOrEqual(0);
    await cx.close();
  }
});

test("the arrow stays clear of the price at every width", async ({ browser }) => {
  for (const [w, h] of [
    [320, 700],
    [360, 780],
    [1000, 800],
    [1100, 700],
    [1200, 800],
    [1280, 600],
  ]) {
    for (const big of [false, true]) {
      const { cx, page } = await open(browser, w, h, big);
      const gaps = await page.locator(".pstrip__i").evaluateAll((items) =>
        items.map((i) => {
          const text = document.createRange();
          text.selectNodeContents(i.querySelector(".pstrip__v .tnum"));
          return i.querySelector(".pstrip__d").getBoundingClientRect().left - text.getBoundingClientRect().right;
        }),
      );
      expect(Math.min(...gaps), `${w}×${h} big=${big}: ${gaps}`).toBeGreaterThanOrEqual(1);
      await cx.close();
    }
  }
});

// Owner, 28/12/2026 23:17 VN: every page gathered in the middle, across and
// down, with the scene around it.
test("a large window keeps the pages in the middle and shows the scene", async ({ browser }) => {
  for (const [w, h, big, logo, foot] of [
    [1920, 950, false, 52, 810],
    [1920, 950, true, 72, 840],
    [2560, 1300, false, 62.4, 1060],
  ]) {
    const { cx, page } = await open(browser, w, h, big);
    const m = await page.evaluate(() => {
      const box = (el) => el.getBoundingClientRect();
      const body = box(document.querySelector(".hero__body"));
      return {
        left: body.left,
        right: innerWidth - body.right,
        foot: body.bottom + scrollY,
        logo: box(document.querySelector("#apps .tile__icon")).width,
        pages: [...document.querySelectorAll(".pg .wrap")].map((e) => Math.round(box(e).left)),
      };
    });
    const at = `${w}×${h} big=${big}`;
    expect(Math.abs(m.left - m.right), `${at}: centred`).toBeLessThanOrEqual(16);
    expect(m.left, `${at}: scene at the sides`).toBeGreaterThan(w * 0.08);
    expect(m.foot, `${at}: scene below`).toBeLessThanOrEqual(foot);
    expect(m.logo, `${at}: logo`).toBeCloseTo(logo, 0);
    expect(new Set(m.pages).size, `${at}: one left edge for all pages (${m.pages})`).toBe(1);
    await cx.close();
  }
});

test("the example as shipped has no mascot, no tooltip and no switch for it", async ({ browser }) => {
  const shipped = await startQdash({ seed: "fresh", configFile: "config/example/qdash.toml", mascot: false });
  try {
    for (const [width, height] of [[390, 844], [820, 1100], [1440, 900]]) {
      const cx = await browser.newContext({ viewport: { width, height } });
      const page = await cx.newPage();
      const errors = [];
      page.on("pageerror", (e) => errors.push(e.message));
      await page.route((u) => u.origin !== new URL(shipped.base).origin, (r) => r.abort());
      await page.goto(`${shipped.base}/`, { waitUntil: "load" });
      await settle(page);
      await expect(page.locator(".mascot, .mhint, [data-qd='mascot']")).toHaveCount(0);
      await expect(page.locator("[role=switch]", { hasText: /Linh vật/ })).toHaveCount(0);
      expect(errors, `${width}`).toEqual([]);
      await cx.close();
    }
  } finally {
    await shipped.stop();
  }
});
