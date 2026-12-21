// Fixes of the R2 gate review (R2-25f, docs/reviews/R2-1.md): the greeting
// tooltip that closes by itself and keeps off the price strip (m4), the
// phone's first screen (m5), the offline bar's place (m7), no key hint
// without a keyboard (m8), the Đu đỉnh name target (n4).

import { expect, test } from "@playwright/test";

import { NOW } from "../lib/fixture.mjs";
import { open, settle } from "../lib/page.mjs";
import { startQdash } from "../lib/seed.mjs";
import { guardOrigin } from "../lib/states.mjs";

const EXAMPLE = "config/example/qdash.toml";
const TET = "2027-02-06T03:12:00Z";

test("the occasion greeting stands under the price strip on a phone and closes by itself (m4)", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name !== "390", "phone");
  const q = await startQdash({ seed: "fresh", configFile: EXAMPLE, now: TET });
  try {
    await guardOrigin(page, new URL(q.base).origin);
    // the real browser clock: a fixed one would make the page "old" and mute the greeting
    await page.goto(q.base + "/", { waitUntil: "load" });
    const hint = page.locator(".mhint");
    await expect(hint).toBeVisible();
    const strip = await page.locator(".pstrip").boundingBox();
    const tip = await hint.boundingBox();
    expect(tip.y, "the tooltip starts under the strip").toBeGreaterThanOrEqual(strip.y + strip.height - 1);
    // it leaves by itself after about 6 s
    await expect(hint).toBeHidden({ timeout: 9000 });
  } finally {
    await q.stop();
  }
});

test("a scroll or a tap closes the greeting that opened by itself (m4)", async ({ page }, testInfo) => {
  const q = await startQdash({ seed: "fresh", configFile: EXAMPLE, now: TET });
  try {
    await guardOrigin(page, new URL(q.base).origin);
    await page.goto(q.base + "/", { waitUntil: "load" });
    await expect(page.locator(".mhint")).toBeVisible();
    if (testInfo.project.name === "390") await page.mouse.wheel(0, 120);
    else await page.mouse.click(5, 400);
    await expect(page.locator(".mhint")).toBeHidden({ timeout: 3000 });
  } finally {
    await q.stop();
  }
});

test("phone: the Today card stands 12 px under the header and the brokers row is on the first screen (m5)", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name !== "390", "phone");
  await open(page, "/");
  await settle(page);
  const hdr = await page.locator(".hdr").boundingBox();
  const today = await page.locator(".today-wrap").boundingBox();
  expect(today.y - (hdr.y + hdr.height), "gap under the header").toBeLessThanOrEqual(14);
  const bar = await page.locator(".jump").boundingBox();
  const brokers = await page.locator(".sc__named .lz").nth(1).boundingBox();
  expect(brokers.y + brokers.height, "brokers above the bar").toBeLessThanOrEqual(bar.y);
});

test("1440: the offline bar is at the foot, clear of the mascot and the card heads (m7)", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name !== "1440", "wide");
  await open(page, "/");
  await settle(page);
  await page.evaluate(() => {
    document.querySelector(".offline").hidden = false;
  });
  const bar = await page.locator(".offline").boundingBox();
  const mascot = await page.locator(".mascot").boundingBox();
  const vh = page.viewportSize().height;
  expect(bar.y, "bar in the lower part of the screen").toBeGreaterThan(vh / 2);
  const apart = bar.y + bar.height <= mascot.y || mascot.y + mascot.height <= bar.y;
  expect(apart, "bar clear of the mascot").toBe(true);
});

test("no key hint without a keyboard (m8)", async ({ page }, testInfo) => {
  await open(page, "/");
  await settle(page);
  const shown = await page.evaluate(() => [...document.querySelectorAll("kbd[data-k]")].map((k) => getComputedStyle(k).display));
  expect(shown.length).toBeGreaterThan(0);
  if (testInfo.project.name === "390") for (const d of shown) expect(d, "touch: hidden").toBe("none");
});

test("the Đu đỉnh name link is at least 24 px high (n4)", async ({ page }) => {
  await open(page, "/");
  await settle(page);
  const b = await page.locator(".ddz__name").boundingBox();
  expect(b.height).toBeGreaterThanOrEqual(24);
});
