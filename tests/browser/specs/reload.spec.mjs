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
    expect(Math.abs((await top()) - before), "pixels off the place before the reload").toBeLessThanOrEqual(2);
  } finally {
    await front.stop();
  }
});

const place = (page) => page.evaluate(() => sessionStorage.getItem("qdash:at"));

// A tab that the system ends sends no pagehide, and another page of this tab
// must not take over the place.
test("the place kept for a reload is never older than the address", async ({ page }) => {
  const front = await slowFront({ parts: 1, gapMs: 0 });
  try {
    await guardOrigin(page, front.base);
    await page.goto(`${front.base}/`, { waitUntil: "load" });
    await ready(page);
    await goTo(page, "news");
    await expect.poll(() => hash(page)).toBe("#news");
    await expect.poll(() => place(page), "kept at rest, before any pagehide").toMatch(/^news -?\d+ \/$/);
    await page.goto(`${front.base}/en/`, { waitUntil: "load" });
    await ready(page);
    expect((await place(page)) ?? "", "gone with the next page").not.toMatch(/^news/);
    expect(await marked(page)).toBe("overview");
  } finally {
    await front.stop();
  }
});

test("the other language, reloaded before it has arrived, opens on its overview", async ({ page }) => {
  const front = await slowFront({ parts: 12, gapMs: 250 });
  try {
    await guardOrigin(page, front.base);
    await page.goto(`${front.base}/`, { waitUntil: "load" });
    await ready(page);
    await goTo(page, "markets");
    await expect.poll(() => hash(page)).toBe("#markets");
    await page.goto(`${front.base}/en/`, { waitUntil: "commit" });
    await page.waitForFunction(() => document.getElementById("calendar"));
    expect(await page.evaluate(() => document.readyState), "still arriving").toBe("loading");
    await page.reload({ waitUntil: "load" });
    await ready(page);
    expect([await marked(page), await hash(page)]).toEqual(["overview", ""]);
  } finally {
    await front.stop();
  }
});

test("a name in the bar, pressed while the page arrives, opens its page", async ({ page }) => {
  const front = await slowFront({ parts: 12, gapMs: 250 });
  try {
    await guardOrigin(page, front.base);
    await page.goto(`${front.base}/`, { waitUntil: "load" });
    await ready(page);
    for (const [from, to] of [["overview", "news"], ["news", "calendar"]]) {
      await expect.poll(() => marked(page)).toBe(from);
      await page.waitForTimeout(350);
      await page.reload({ waitUntil: "commit" });
      const name = page.locator(`.jump a[href$="#${to}"]:visible`).first();
      await name.click();
      expect(await page.evaluate(() => document.readyState), "still arriving").toBe("loading");
      await ready(page);
      await nextFrames(page, 4);
      expect([await marked(page), await hash(page)], `${from} to ${to}`).toEqual([to, `#${to}`]);
    }
  } finally {
    await front.stop();
  }
});

test("a visitor who scrolls while the page arrives stays there", async ({ page }, info) => {
  test.skip(info.project.name !== "1440", "Playwright has no finger that scrolls; the wheel stands for it");
  const front = await slowFront({ parts: 12, gapMs: 300 });
  try {
    await guardOrigin(page, front.base);
    await page.goto(`${front.base}/`, { waitUntil: "load" });
    await ready(page);
    await page.reload({ waitUntil: "commit" });
    await page.waitForFunction(() => document.readyState === "loading" && document.getElementById("calendar"));
    await page.mouse.move(700, 500);
    await page.mouse.wheel(0, 800);
    await page.waitForFunction(() => scrollY > 300);
    expect(await page.evaluate(() => document.readyState), "still arriving").toBe("loading");
    await page.waitForFunction(() => !("landing" in document.documentElement.dataset));
    expect(await page.evaluate(() => scrollY), "not taken back to the overview").toBeGreaterThan(300);
  } finally {
    await front.stop();
  }
});

test("a wheel notch right after a click in the bar stands", async ({ browser }, info) => {
  test.skip(info.project.name !== "1440", "the wheel turns pages on a desktop");
  const front = await slowFront({ parts: 1, gapMs: 0 });
  const cx = await browser.newContext({ viewport: { width: 1440, height: 900 }, reducedMotion: "reduce" });
  try {
    const page = await cx.newPage();
    await guardOrigin(page, front.base);
    await page.goto(`${front.base}/`, { waitUntil: "load" });
    await ready(page);
    await page.mouse.move(700, 500);
    await page.evaluate(
      () =>
        new Promise((done) => {
          document.querySelector('.jump a[href$="#calendar"]').click();
          setTimeout(() => {
            document.body.dispatchEvent(new WheelEvent("wheel", { deltaY: 120, bubbles: true, cancelable: true }));
            setTimeout(done, 500);
          }, 60);
        }),
    );
    expect(await marked(page)).toBe("markets");
  } finally {
    await cx.close();
    await front.stop();
  }
});
