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
