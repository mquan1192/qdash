// Scenery mode (R2-S3, owner choice B 19/12/2026; features/scenery.js): the
// header button "Ngắm cảnh" / "Scenery" or a minute without input fades the
// cards out so the whole scene shows; the header stays; any input brings
// them back within 150 ms. Never by itself while a field has focus, a
// popover is open, the tab is hidden or motion is reduced; under reduced
// motion the button works at once, without the fade. Opacity and
// pointer-events only: nothing moves.

import { expect, test } from "@playwright/test";

import { NOW } from "../lib/fixture.mjs";
import { baseUrl, guard, openPopover } from "../lib/page.mjs";

const MINUTE = 60 * 1000;
const FADED = ".hero__body, main > .pg > .group";

/** Opens / with the clock installed at the server's instant and waits for the module. */
async function openClocked(page, { path = "/" } = {}) {
  await guard(page);
  await page.addInitScript(() => localStorage.setItem("qdash:theme", "light"));
  await page.clock.install({ time: new Date(NOW) });
  await page.goto(new URL(path, baseUrl()).href, { waitUntil: "load" });
  const chip = page.locator('[data-qd="scenery"]').filter({ visible: true }).first();
  // drawn from the first paint, before the module (it loads late: no
  // first-load request), so its arrival repaints nothing
  await expect(chip).toBeVisible();
  await page.clock.runFor(4000);
  await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("scenery"));
  return chip;
}

/** The faded parts in view: their opacity, pointer-events and box. */
function faded(sel) {
  return Array.from(document.querySelectorAll(sel))
    .filter((el) => el.checkVisibility())
    .map((el) => {
      const r = el.getBoundingClientRect();
      const cs = getComputedStyle(el);
      const inView = r.bottom > 0 && r.top < innerHeight;
      return { opacity: Number(cs.opacity), events: cs.pointerEvents, inView, box: [r.x, r.y, r.width, r.height].map(Math.round).join(",") };
    });
}

const scenery = (page) => page.evaluate(() => document.documentElement.hasAttribute("data-scenery"));

test.describe("scenery mode", () => {
  test("the button: named, pressed, the cards fade and nothing moves; a key brings them back within 150 ms", async ({ page }) => {
    const chip = await openClocked(page);
    await expect(chip).toBeVisible();
    await expect(chip).toHaveAttribute("aria-label", "Ngắm cảnh");
    await expect(chip).toHaveAttribute("aria-pressed", "false");
    const before = await page.evaluate(faded, FADED);
    expect(before.length, "faded parts found").toBeGreaterThan(0);
    await chip.click();
    await expect(chip).toHaveAttribute("aria-pressed", "true");
    expect(await scenery(page)).toBe(true);
    // CSS transitions run on the real clock, not the installed one
    await page.waitForTimeout(700);
    // in view (a part off screen is not rendered and fades when it comes in)
    const gone = (await page.evaluate(faded, FADED)).filter((g) => g.inView);
    expect(gone.length).toBeGreaterThan(0);
    for (const g of gone) expect(g.opacity, `faded out: ${g.box}`).toBe(0);
    const after = await page.evaluate(faded, FADED);
    for (const a of after) expect(a.events, "the faded cards take no pointer").toBe("none");
    expect(after.map((a) => a.box), "no layout shift").toEqual(before.map((b) => b.box));
    // the header stays
    const hdr = await page.evaluate(() => {
      const el = document.querySelector(".hdr");
      return { opacity: getComputedStyle(el).opacity, shown: el.checkVisibility({ opacityProperty: true }) };
    });
    expect(hdr).toEqual({ opacity: "1", shown: true });
    // any key: back at once
    await page.mouse.move(2, 600);
    await page.keyboard.press("Shift");
    expect(await scenery(page)).toBe(false);
    await expect(chip).toHaveAttribute("aria-pressed", "false");
    await page.waitForTimeout(150);
    const back = (await page.evaluate(faded, FADED)).filter((b) => b.inView);
    for (const b of back) expect(b.opacity, "opaque again within 150 ms").toBe(1);
  });

  test("without script there is no button", async ({ browser }) => {
    const context = await browser.newContext({ javaScriptEnabled: false });
    const bare = await context.newPage();
    // the <noscript> frames and images stay off the network
    await guard(bare);
    await bare.goto(new URL("/", baseUrl()).href);
    await expect(bare.locator(".chip--scenery")).toBeHidden();
    // nor a row in the control sheet (it opens without script)
    await bare.locator('[popovertarget="qd-controls"]').filter({ visible: true }).first().click();
    await expect(bare.locator("#qd-controls")).toBeVisible();
    await expect(bare.locator('[data-qd="scenery"]').filter({ visible: true })).toHaveCount(0);
    await context.close();
  });

  test("a 360 px phone: no room for the button, the header does not overflow; a row of the control sheet starts it", async ({ browser }) => {
    const context = await browser.newContext({ viewport: { width: 360, height: 780 }, isMobile: true, hasTouch: true, locale: "vi-VN" });
    const small = await context.newPage();
    await guard(small);
    await small.goto(new URL("/en/", baseUrl()).href, { waitUntil: "load" });
    await expect(small.locator(".chip--scenery")).toBeHidden();
    expect(await small.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
    await small.waitForFunction(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("scenery"));
    await openPopover(small, "qd-controls");
    const row = small.locator("#qd-controls .row--scenery");
    await expect(row).toBeVisible();
    await expect(row).toHaveText("Scenery");
    expect((await row.boundingBox()).height, "a 40 px target at least").toBeGreaterThanOrEqual(40);
    await row.tap();
    await expect(small.locator("html")).toHaveAttribute("data-scenery", "");
    expect(await small.evaluate(() => document.getElementById("qd-controls").matches(":popover-open")), "the sheet closes").toBe(false);
    // a tap brings the cards back
    await small.touchscreen.tap(180, 400);
    await expect(small.locator("html")).not.toHaveAttribute("data-scenery");
    await context.close();
  });

  test("390 px and wider: the header button, no row in the control sheet", async ({ page }) => {
    await openClocked(page);
    await openPopover(page, "qd-controls");
    await expect(page.locator("#qd-controls .row--scenery")).toBeHidden();
  });

  test("English: the button is named Scenery", async ({ page }) => {
    const chip = await openClocked(page, { path: "/en/" });
    await expect(chip).toHaveAttribute("aria-label", "Scenery");
  });

  test("by itself after a minute without input; a small drift keeps it, a move or a touch brings the cards back", async ({ page }, testInfo) => {
    await openClocked(page);
    await page.clock.runFor(MINUTE - 5000);
    expect(await scenery(page), "not before the minute").toBe(false);
    await page.clock.runFor(6000);
    expect(await scenery(page), "after a minute").toBe(true);
    if (testInfo.project.name === "1440") {
      await page.mouse.move(300, 500);
      await page.mouse.move(310, 505);
      expect(await scenery(page), "a hand resting on the mouse").toBe(true);
      await page.mouse.move(420, 560);
      expect(await scenery(page), "a real move").toBe(false);
    } else {
      // the waking tap only wakes: its click does not follow a link of
      // the card that takes the pointer again under the finger
      const at = await page.evaluate(() => {
        const a = Array.from(document.querySelectorAll(".hero__body a[href]")).find((el) => {
          const r = el.getBoundingClientRect();
          return r.width > 20 && r.top > 80 && r.bottom < innerHeight - 90;
        });
        const r = a.getBoundingClientRect();
        return { x: r.x + r.width / 2, y: r.y + r.height / 2 };
      });
      const url = page.url();
      await page.touchscreen.tap(at.x, at.y);
      expect(await scenery(page), "a touch").toBe(false);
      await page.waitForTimeout(300);
      expect(page.url(), "no link followed").toBe(url);
    }
    // and it re-arms
    await page.clock.runFor(MINUTE + 1000);
    expect(await scenery(page)).toBe(true);
  });

  test("never by itself with a popover open, a field focused or the tab hidden", async ({ page }) => {
    await openClocked(page);
    // a popover
    expect(await openPopover(page, "about-today")).toBe(true);
    await page.clock.runFor(MINUTE + 1000);
    expect(await scenery(page), "popover open").toBe(false);
    await page.keyboard.press("Escape");
    // a focused field (the palette has its own popover too: use a bare field)
    await page.evaluate(() => {
      const input = Object.assign(document.createElement("input"), { id: "qd-test-field" });
      document.querySelector("main").prepend(input);
      input.focus({ preventScroll: true });
    });
    await page.clock.runFor(MINUTE + 1000);
    expect(await scenery(page), "field focused").toBe(false);
    await page.evaluate(() => document.getElementById("qd-test-field").remove());
    // a hidden tab
    await page.keyboard.press("Shift");
    await page.evaluate(() => {
      Object.defineProperty(document, "hidden", { configurable: true, get: () => true });
      document.dispatchEvent(new Event("visibilitychange"));
    });
    await page.clock.runFor(MINUTE + 1000);
    expect(await scenery(page), "tab hidden").toBe(false);
    await page.evaluate(() => {
      Object.defineProperty(document, "hidden", { configurable: true, get: () => false });
      document.dispatchEvent(new Event("visibilitychange"));
    });
    await page.clock.runFor(MINUTE + 1000);
    expect(await scenery(page), "visible again, a minute later").toBe(true);
  });

  test.describe("reduced motion", () => {
    test.use({ reducedMotion: "reduce" });
    test("no fade by itself; the button hides and shows the cards at once", async ({ page }) => {
      const chip = await openClocked(page);
      await expect(page.locator("html")).toHaveAttribute("data-motion", "reduced");
      await page.clock.runFor(2 * MINUTE);
      expect(await scenery(page), "nothing by itself").toBe(false);
      await chip.click();
      expect(await scenery(page)).toBe(true);
      const now = (await page.evaluate(faded, FADED)).filter((n) => n.inView);
      for (const n of now) expect(n.opacity, "hidden at once").toBe(0);
      await chip.click();
      expect(await scenery(page)).toBe(false);
      const back = (await page.evaluate(faded, FADED)).filter((b) => b.inView);
      for (const b of back) expect(b.opacity, "shown at once").toBe(1);
    });
  });
});
