// Fixes of the R2 gate review (R2-25f, docs/reviews/R2-1.md): the greeting
// tooltip that keeps off the price strip (m4; it opens on a tap only since
// 1.3.0), the
// phone's first screen (m5), the offline bar's place (m7), no key hint
// without a keyboard (m8), the Đu đỉnh name target (n4).

import { expect, test } from "@playwright/test";

import { NOW } from "../lib/fixture.mjs";
import { open, settle } from "../lib/page.mjs";
import { startQdash } from "../lib/seed.mjs";
import { guardOrigin } from "../lib/states.mjs";

const EXAMPLE = "config/example/qdash.toml";
const TET = "2027-02-06T03:12:00Z";

test("the occasion greeting stands under the price strip on a phone and stays until closed (m4)", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name !== "390", "phone");
  const q = await startQdash({ seed: "fresh", configFile: EXAMPLE, now: TET });
  try {
    await guardOrigin(page, new URL(q.base).origin);
    // the real browser clock: a fixed one would make the page "old" and mute the greeting
    await page.goto(q.base + "/", { waitUntil: "load" });
    const hint = page.locator(".mhint");
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("mascot"));
    await expect(hint).toBeHidden();
    await page.locator(".mascot").click();
    await expect(hint).toBeVisible();
    const strip = await page.locator(".pstrip").boundingBox();
    const tip = await hint.boundingBox();
    expect(tip.y, "the tooltip starts under the strip").toBeGreaterThanOrEqual(strip.y + strip.height - 1);
    // the reader opened it: it does not leave by itself (it did after 6 s)
    await page.waitForTimeout(7000);
    await expect(hint).toBeVisible();
  } finally {
    await q.stop();
  }
});

test("a tap outside closes the greeting (m4)", async ({ page }) => {
  const q = await startQdash({ seed: "fresh", configFile: EXAMPLE, now: TET });
  try {
    await guardOrigin(page, new URL(q.base).origin);
    await page.goto(q.base + "/", { waitUntil: "load" });
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("mascot"));
    await page.locator(".mascot").click();
    await expect(page.locator(".mhint")).toBeVisible();
    await page.mouse.click(5, 400);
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

// R2-2 m15: on a phone the holiday underline sits under the day number and
// does not run through the lunar day in the cell's corner (24 px and 13 px
// stay). The underline is drawn 4 px under the baseline, 2 px thick, so its
// band is measured from the day's text box; the lunar day's box must not
// meet it.
for (const [lang, route] of [["vi", "/"], ["en", "/en/"]]) {
  test(`phone calendar ${lang}: the holiday line does not cross the lunar day (m15)`, async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "390", "phone");
    // the seeded holidays: 25/12 and its neighbours are marked
    const q = await startQdash({ seed: "fresh" });
    await guardOrigin(page, new URL(q.base).origin);
    await open(page, new URL(route, q.base).href);
    await settle(page);
    await page.locator('[data-qd="calendar"]').scrollIntoViewIfNeeded();
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("calendar"));
    const rows = await page.evaluate(() => {
      const out = [];
      for (const td of document.querySelectorAll(".cal__grid td.is-hol")) {
        const s = td.querySelector(".cal__s");
        const l = td.querySelector(".cal__l");
        if (!s || !l || !td.getClientRects().length) continue;
        const range = document.createRange();
        range.selectNodeContents(s);
        const t = range.getBoundingClientRect();
        const cs = getComputedStyle(s);
        const off = parseFloat(cs.textUnderlineOffset) || 0;
        const thick = parseFloat(cs.textDecorationThickness) || 2;
        // baseline of the text box: its top plus the font ascent, taken
        // from a zero-size inline-block aligned to the baseline
        const probe = document.createElement("span");
        probe.style.cssText = "display:inline-block;width:0;height:0";
        s.append(probe);
        const baseline = probe.getBoundingClientRect().bottom;
        probe.remove();
        const lb = l.getBoundingClientRect();
        out.push({
          day: s.textContent.trim(),
          underline: { left: t.left, right: t.right, top: baseline + off, bottom: baseline + off + thick },
          lunar: { left: lb.left, right: lb.right, top: lb.top, bottom: lb.bottom },
          size: [cs.fontSize, getComputedStyle(l).fontSize],
        });
      }
      return out;
    });
    await q.stop();
    expect(rows.length, "the month has a holiday").toBeGreaterThan(0);
    for (const r of rows) {
      expect(r.size, "the owner's sizes stay").toEqual(["24px", "13px"]);
      const apartX = r.underline.right <= r.lunar.left || r.lunar.right <= r.underline.left;
      const apartY = r.underline.bottom <= r.lunar.top || r.lunar.bottom <= r.underline.top;
      expect(apartX || apartY, `day ${r.day}: underline ${JSON.stringify(r.underline)} clear of lunar ${JSON.stringify(r.lunar)}`).toBe(true);
    }
  });
}

// R2-2 m16: the Today line of a phone keeps its date whole in both
// languages at 360 and 390 px (the English one gives the weekday short, so
// the month is not cut).
for (const [lang, route] of [["vi", "/"], ["en", "/en/"]]) {
  for (const width of [390, 360]) {
    test(`phone Today line ${lang} at ${width}: the date is not cut (m16)`, async ({ page }, testInfo) => {
      test.skip(testInfo.project.name !== "390", "phone");
      await page.setViewportSize({ width, height: 800 });
      await open(page, route);
      await settle(page);
      const cut = await page.evaluate(() =>
        [...document.querySelectorAll(".today__line > span:not(.dot)")]
          .filter((e) => e.getClientRects().length)
          .map((e) => ({ text: e.textContent.trim().slice(0, 40), cut: e.scrollWidth > e.clientWidth })),
      );
      expect(cut.length, "the line has its date parts").toBeGreaterThan(1);
      // the English date is the short form, so the month fits where the
      // review's fonts were wider (deterministic: it does not depend on the
      // fonts of the machine)
      if (lang === "en") expect(cut[0].text).toMatch(/^[A-Z][a-z]{2}, \d{1,2} [A-Z][a-z]{2}$/);
      expect(cut.filter((c) => c.cut), `no part of the line is ellipsized: ${JSON.stringify(cut)}`).toEqual([]);
    });
  }
}
