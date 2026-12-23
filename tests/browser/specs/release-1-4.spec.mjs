// What 1.4.0 adds for the reader: the 30-day chart behind each domestic
// price (a popover, no script needed), and the reload of a resting tab when
// a new build runs on the server.

import { expect, test } from "@playwright/test";

import { open, settle } from "../lib/page.mjs";
import { startQdash } from "../lib/seed.mjs";
import { guardOrigin } from "../lib/states.mjs";

const EXAMPLE = "config/example/qdash.toml";

let q;
test.beforeAll(async () => {
  q = await startQdash({ seed: "fresh", configFile: EXAMPLE });
});
test.afterAll(async () => {
  await q?.stop();
});

test("a price opens its chart by pointer and keyboard, also without script", async ({ browser }) => {
  for (const javaScriptEnabled of [true, false]) {
    const cx = await browser.newContext({ javaScriptEnabled, viewport: { width: 1440, height: 900 } });
    const page = await cx.newPage();
    await page.route((u) => u.origin !== new URL(q.base).origin, (r) => r.abort());
    await page.goto(`${q.base}/`, { waitUntil: "load" });
    const box = page.locator("#ph-usd");
    const price = page.locator('[popovertarget="ph-usd"]');
    await expect(box).toBeHidden();
    await price.click();
    await expect(box).toBeVisible();
    await expect(box.locator("polyline")).toHaveAttribute("points", /^6,/);
    // each day tells its own price
    await expect(box.locator("rect title").last()).toHaveText(/^17\/12: 26\.290/);
    await page.keyboard.press("Escape");
    await expect(box).toBeHidden();
    await price.focus();
    await page.keyboard.press("Enter");
    await expect(box).toBeVisible();
    await cx.close();
  }
});

test("a resting tab reloads once for a new build, never while a text is typed", async ({ page }) => {
  await guardOrigin(page, new URL(q.base).origin);
  let loads = 0;
  page.on("load", () => loads++);
  // the server says it runs another build than the one that drew the page
  await page.route("**/api/status*", async (route) => {
    const answer = await route.fetch();
    await route.fulfill({ response: answer, json: { ...(await answer.json()), build: "9.9.9-new" } });
  });
  await page.addInitScript(() => {
    window.hide = (hidden) => {
      Object.defineProperty(document, "hidden", { configurable: true, get: () => hidden });
      document.dispatchEvent(new Event("visibilitychange"));
    };
  });
  await open(page, `${q.base}/`);
  await settle(page);
  const answered = page.waitForResponse("**/api/status*");
  await page.evaluate(() => window.dispatchEvent(new Event("online")));
  await answered;
  await page.waitForTimeout(200);
  expect(loads, "a tab in use stays").toBe(1);

  await page.evaluate(() => {
    const field = document.createElement("input");
    field.value = "xăng";
    document.body.append(field);
    field.focus();
    window.hide(true);
  });
  await page.waitForTimeout(500);
  expect(loads, "a text is being typed").toBe(1);

  await page.evaluate(() => {
    document.activeElement.remove();
    document.getElementById("ph-usd").showPopover();
    window.hide(true);
  });
  await page.waitForTimeout(500);
  expect(loads, "a panel is open").toBe(1);

  await page.evaluate(() => {
    document.getElementById("ph-usd").hidePopover();
    window.hide(true);
  });
  await expect.poll(() => loads).toBe(2);
  // the build is still another one: no second reload
  await settle(page);
  const again = page.waitForResponse("**/api/status*");
  await page.evaluate(() => window.dispatchEvent(new Event("online")));
  await again;
  await page.waitForTimeout(200);
  await page.evaluate(() => window.hide(true));
  await page.waitForTimeout(800);
  expect(loads, "one reload for one build").toBe(2);
});
