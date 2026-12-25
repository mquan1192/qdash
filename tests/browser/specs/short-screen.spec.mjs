// A short desktop window (a 1080p screen at 150 %, about 1280 × 600 CSS px):
// the whole overview fits it, and a taller window is drawn at full size
// (web/css/short.css).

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

async function overview(browser, width, height) {
  const cx = await browser.newContext({ viewport: { width, height } });
  const page = await cx.newPage();
  await page.route((u) => u.origin !== new URL(q.base).origin, (r) => r.abort());
  await page.goto(`${q.base}/`, { waitUntil: "load" });
  await settle(page);
  const m = await page.evaluate(() => {
    const body = document.querySelector(".hero__body");
    return { foot: body.getBoundingClientRect().bottom + scrollY, zoom: getComputedStyle(body).zoom };
  });
  await cx.close();
  return m;
}

test("the overview fits a short desktop window, taller ones keep full size", async ({ browser }, info) => {
  test.skip(info.project.name !== "1440", "sets its own desktop sizes");
  for (const [w, h] of [[1280, 560], [1280, 600], [1280, 650], [1366, 657]]) {
    const m = await overview(browser, w, h);
    expect(m.foot, `${w}×${h}: the overview's foot`).toBeLessThanOrEqual(h);
  }
  for (const [w, h] of [[1280, 700], [1440, 900], [1920, 960]]) {
    expect((await overview(browser, w, h)).zoom, `${w}×${h}`).toBe("1");
  }
});
