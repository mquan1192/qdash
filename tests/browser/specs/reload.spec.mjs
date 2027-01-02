// A reload keeps the reader's place (1.10.1, audit L1). The scroll snap
// pulled the page back to the overview while the document was still arriving,
// after the browser had put the scroll back; from loopback the document
// arrives whole and the fault never shows, so this page comes through
// lib/slow.mjs. The address names the page on screen, so a reload, a copied
// link and a bookmark all open it.

import { expect, test } from "@playwright/test";

import { nextFrames } from "../lib/page.mjs";
import { slowFront } from "../lib/slow.mjs";
import { guardOrigin } from "../lib/states.mjs";

const PAGES = ["calendar", "markets", "news"];

const ready = (page) =>
  page.waitForFunction(
    () => !("landing" in document.documentElement.dataset) && (document.documentElement.dataset.qdReady || "").split(" ").includes("jump"),
  );
const hash = (page) => page.evaluate(() => location.hash);
const marked = (page) => page.evaluate(() => new URL(document.querySelector('.jump a[aria-current="true"]').href).hash.slice(1));
/** Scrolls as a finger does: no fragment, no click. */
const goTo = (page, id) =>
  page.evaluate((id) => {
    document.getElementById(id).scrollIntoView({ behavior: "instant" });
  }, id);

test("a reload on a slow line stays on the page on screen", async ({ page }) => {
  const front = await slowFront();
  try {
    await guardOrigin(page, front.base);
    await page.goto(`${front.base}/`, { waitUntil: "load" });
    await ready(page);
    expect(await hash(page), "the overview has the bare address").toBe("");
    for (const id of PAGES) {
      await goTo(page, id);
      await expect.poll(() => hash(page), `${id} is in the address`).toBe(`#${id}`);
      await page.reload({ waitUntil: "load" });
      await ready(page);
      await nextFrames(page, 4);
      expect(await marked(page), `after the reload of ${id}`).toBe(id);
      const r = await page.evaluate((id) => {
        const b = document.getElementById(id).getBoundingClientRect();
        return { top: b.top, bottom: b.bottom, middle: window.innerHeight / 2 };
      }, id);
      expect(r.top, `${id} covers the middle of the screen`).toBeLessThanOrEqual(r.middle);
      expect(r.bottom, `${id} covers the middle of the screen`).toBeGreaterThan(r.middle);
      expect(await hash(page)).toBe(`#${id}`);
    }
  } finally {
    await front.stop();
  }
});

test("the address follows the page on screen and adds no history entry", async ({ page }) => {
  const front = await slowFront({ parts: 1, gapMs: 0 });
  try {
    await guardOrigin(page, front.base);
    await page.goto(`${front.base}/?q=1`, { waitUntil: "load" });
    await ready(page);
    const before = await page.evaluate(() => {
      history.replaceState({ build: "x" }, "");
      return history.length;
    });
    await goTo(page, "markets");
    await expect.poll(() => hash(page)).toBe("#markets");
    expect(await page.evaluate(() => [history.length, history.state?.build, location.search])).toEqual([before, "x", "?q=1"]);
    await page.evaluate(() => window.scrollTo({ top: 0, behavior: "instant" }));
    await expect.poll(() => page.evaluate(() => location.href)).toBe(`${front.base}/?q=1`);
  } finally {
    await front.stop();
  }
});

test("a link to a page opens that page on a slow line", async ({ page }) => {
  const front = await slowFront();
  try {
    await guardOrigin(page, front.base);
    await page.goto(`${front.base}/#news`, { waitUntil: "load" });
    await ready(page);
    await expect.poll(() => marked(page)).toBe("news");
  } finally {
    await front.stop();
  }
});

// Chromium gives an entry its scroll back, then snaps to the page it came
// from; that page was then written into the entries passed on the way.
test("Back and Forward open the pages they name", async ({ page }) => {
  const front = await slowFront({ parts: 1, gapMs: 0 });
  try {
    await guardOrigin(page, front.base);
    await page.goto(`${front.base}/`, { waitUntil: "load" });
    await ready(page);
    const at = async (id, how) => {
      await expect.poll(() => marked(page), `${how}: the page on screen`).toBe(id);
      // past the rest after which the address follows the page
      await page.waitForTimeout(350);
      expect([await marked(page), await hash(page)], how).toEqual([id, id === "overview" ? "" : `#${id}`]);
    };
    for (const id of PAGES) {
      await page.locator(`.jump a[href$="#${id}"]:visible`).first().click();
      await at(id, `click ${id}`);
    }
    for (const id of ["markets", "calendar", "overview"]) {
      await page.evaluate(() => history.back());
      await at(id, `Back to ${id}`);
    }
    for (const id of PAGES) {
      await page.evaluate(() => history.forward());
      await at(id, `Forward to ${id}`);
    }
  } finally {
    await front.stop();
  }
});

test("a reload on a phone finds the same place in the page", async ({ page }, info) => {
  test.skip(info.project.name === "1440", "a page of a desktop is one screen");
  const front = await slowFront();
  try {
    await guardOrigin(page, front.base);
    await page.addInitScript(() => localStorage.setItem("qdash:big", "on"));
    await page.goto(`${front.base}/`, { waitUntil: "load" });
    await ready(page);
    const top = () => page.evaluate(() => document.getElementById("news").getBoundingClientRect().top);
    await goTo(page, "news");
    await expect.poll(() => hash(page)).toBe("#news");
    await page.evaluate(() => window.scrollBy({ top: 150, behavior: "instant" }));
    await nextFrames(page, 20);
    const before = await top();
    await page.reload({ waitUntil: "load" });
    await ready(page);
    await nextFrames(page, 4);
    expect(Math.abs((await top()) - before), "pixels off the place before the reload").toBeLessThanOrEqual(24);
  } finally {
    await front.stop();
  }
});
