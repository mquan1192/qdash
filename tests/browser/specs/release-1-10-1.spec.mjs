// What 1.10.1 mends (owner, 02/01/2027, batch 1 of the audit of 1.10.0):
// "Chữ to" on every page of a desktop, a loaded frame's link out of the way
// of Tab, the narrow desktop, the service chip and the search box offline.
// The place kept over a reload is in reload.spec.mjs, the chip's list in
// contract.spec.mjs (A10), the calendar's numbers in card-calendar.spec.mjs,
// the age of Đu đỉnh in card-markets.spec.mjs.

import { expect, test } from "@playwright/test";

import { island, nextFrames, openPopover, settle } from "../lib/page.mjs";
import { startQdash } from "../lib/seed.mjs";

const BLANK = { status: 200, contentType: "text/html", body: "<!doctype html><title>frame</title>" };
const desktop = (info) => info.project.name === "1440";

let q;
test.beforeAll(async () => {
  q = await startQdash({ seed: "fresh", configFile: "config/example/qdash.toml" });
});
test.afterAll(async () => {
  await q?.stop();
});

/** The page; the frames of Windy and TradingView answer with an empty page. */
async function open(browser, info, { size, big = false, path = "/" } = {}) {
  const use = info.project.use;
  const cx = await browser.newContext({
    viewport: size ? { width: size[0], height: size[1] } : use.viewport,
    isMobile: use.isMobile,
    hasTouch: use.hasTouch,
    reducedMotion: "reduce",
  });
  if (big) await cx.addInitScript(() => localStorage.setItem("qdash:big", "on"));
  const page = await cx.newPage();
  await page.route((u) => u.origin !== new URL(q.base).origin, (r) => (r.request().resourceType() === "document" ? r.fulfill(BLANK) : r.abort()));
  await page.goto(q.base + path, { waitUntil: "load" });
  await settle(page);
  return { cx, page };
}

test("Chữ to makes the words bigger on every page of a desktop", async ({ browser }, info) => {
  test.skip(!desktop(info), "sets its own desktop sizes");
  const words = {
    "a calendar day": ".cal__grid .cal__s",
    "a lunar day": ".cal__grid .cal__l",
    "the reading of the day": ".cal__day .cal__tone",
    "the name of a price": "#markets .prow__name",
    "a headline": "#news .news__t",
    "a source": "#news .news__m",
  };
  const sizes = (page) =>
    page.evaluate((words) => Object.fromEntries(Object.entries(words).map(([k, sel]) => [k, parseFloat(getComputedStyle(document.querySelector(sel)).fontSize)])), words);
  for (const size of [[1440, 900], [1280, 600]]) {
    const a = await open(browser, info, { size });
    const small = await sizes(a.page);
    await a.cx.close();
    const b = await open(browser, info, { size, big: true });
    const large = await sizes(b.page);
    for (const k of Object.keys(words)) expect(large[k], `${size.join("×")}: ${k}, ${small[k]} px without Chữ to`).toBeGreaterThan(small[k]);
    expect(await b.page.evaluate(() => document.documentElement.scrollWidth), "no sideways scroll").toBeLessThanOrEqual(size[0]);
    await b.cx.close();
  }
});

test("Chữ to: every page still fits a full screen window", async ({ browser }, info) => {
  test.skip(!desktop(info), "sets its own desktop sizes");
  for (const size of [[1440, 900], [1920, 1080]]) {
    const { cx, page } = await open(browser, info, { size, big: true });
    const tall = await page.evaluate(() => {
      const room = innerHeight - document.querySelector(".hdr").getBoundingClientRect().bottom;
      return [...document.querySelectorAll(".pg")].map((p) => [p.id, p.getBoundingClientRect().height]).filter(([id, h]) => h > (id === "overview" ? innerHeight : room) + 1).map(([id, h]) => `${id}: ${h} px, room ${room}`);
    });
    expect(tall, size.join("×")).toEqual([]);
    await cx.close();
  }
});

// A row of news is taller with "Chữ to", so fewer fit: the count follows the
// button, not only the next load.
test("Chữ to pressed on the news shows as many rows as fit", async ({ browser }, info) => {
  test.skip(!desktop(info), "sets its own desktop sizes");
  const rows = (page) =>
    page.locator("#news .news__list").evaluateAll((all) => all.map((l) => [l.querySelectorAll(":scope > li").length && [...l.children].filter((li) => li.offsetParent).length, l.scrollHeight - l.parentElement.clientHeight <= 0 || Math.round(l.getBoundingClientRect().height)]));
  for (const size of [[1366, 768], [1920, 1080]]) {
    const loaded = {};
    for (const big of [false, true]) {
      const o = await open(browser, info, { size, big });
      await o.page.evaluate(() => document.getElementById("news").scrollIntoView({ behavior: "instant" }));
      await nextFrames(o.page, 4);
      loaded[big] = await rows(o.page);
      await o.cx.close();
    }
    const { cx, page } = await open(browser, info, { size });
    await page.evaluate(() => document.getElementById("news").scrollIntoView({ behavior: "instant" }));
    await nextFrames(page, 4);
    for (const big of [true, false]) {
      await page.locator("[data-big-switch]:visible").first().click();
      await nextFrames(page, 4);
      expect(await rows(page), `${size.join("×")}: after the button, ${big ? "on" : "off"}`).toEqual(loaded[big]);
    }
    await cx.close();
  }
});

// The link stood under the loaded map, where only Tab found it.
test("the link behind a loaded frame is out of the tab order", async ({ browser }, info) => {
  const { cx, page } = await open(browser, info);
  const windy = page.locator("#calendar [data-qd=\"embed\"]");
  await windy.evaluate((e) => e.scrollIntoView({ behavior: "instant", block: "center" }));
  await expect(windy).toHaveAttribute("data-state", "ready");
  const link = windy.locator(".embed__ph a");
  await expect(link).toHaveCount(1);
  expect(await link.evaluate((a) => (a.focus(), document.activeElement === a)), "takes focus").toBe(false);
  await cx.close();
});

test("\"Mở TradingView\" stands in the middle of its card", async ({ browser }, info) => {
  const { cx, page } = await open(browser, info);
  const box = page.locator(".ticker [data-qd=\"embed\"]");
  await box.evaluate((e) => e.scrollIntoView({ behavior: "instant", block: "center" }));
  await expect(box).toHaveAttribute("data-state", "ready");
  const off = await box.evaluate((e) => {
    const mid = (x) => x.left + x.width / 2;
    return Math.abs(mid(e.querySelector(".embed__acts a").getBoundingClientRect()) - mid(e.getBoundingClientRect()));
  });
  expect(off).toBeLessThanOrEqual(1);
  await expect(box.locator(".embed__acts a")).toBeVisible();
  await expect(box.locator("[data-qd-embed-retry]")).toBeHidden();
  await cx.close();
});

test("from 1000 px the brokers stand in one row and the prices clear of the dividers", async ({ browser }, info) => {
  test.skip(!desktop(info), "sets its own desktop sizes");
  for (const big of [false, true]) {
    for (const width of [1000, 1024, 1100, 1199, 1280]) {
      const { cx, page } = await open(browser, info, { size: [width, 768], big });
      const at = `${width} px${big ? ", Chữ to" : ""}`;
      const m = await page.evaluate(() => {
        const r = (e) => e.getBoundingClientRect();
        const tiles = [...document.querySelectorAll(".lz--brokers .tile")];
        return {
          rows: new Set(tiles.map((t) => Math.round(r(t).top))).size,
          cut: tiles.filter((t) => r(t.querySelector(".wordmark")).width > r(t.querySelector(".tile__icon")).width + 0.5).length,
          strip: [...document.querySelectorAll(".pstrip__i")].map((i) => {
            const seen = [...i.querySelectorAll("*")].filter((e) => e.checkVisibility({ visibilityProperty: true }) && !e.closest(".sr") && r(e).width > 1);
            return Math.min(r(i).right - Math.max(...seen.map((e) => r(e).right)), Math.min(...seen.map((e) => r(e).left)) - r(i).left);
          }),
        };
      });
      expect(m.rows, `${at}: rows of brokers`).toBe(1);
      expect(m.cut, `${at}: logos wider than their tile`).toBe(0);
      for (const gap of m.strip) expect(gap, `${at}: room beside a price`).toBeGreaterThanOrEqual(0);
      await cx.close();
    }
  }
});

for (const path of ["/", "/en/"]) {
  test(`offline: the service chip and the search box say so ${path}`, async ({ browser }, info) => {
    const { cx, page } = await open(browser, info, { path });
    await expect(page.locator("html")).toHaveAttribute("data-qd-ready", /\bstatus\b.*\bsearch\b|\bsearch\b.*\bstatus\b/);
    const chip = page.locator('[data-qd-part="chip"]');
    const long = chip.locator('[data-qd-text="chip"]');
    const before = [await chip.getAttribute("data-state"), await long.textContent(), await chip.getAttribute("aria-label")];
    const tiles = () => page.locator("#apps .tile[data-svc]").evaluateAll((all) => all.map((t) => t.dataset.state));
    const states = await tiles();
    const words = (await island(page)).status;
    // the list comes with the first use of the page
    await page.mouse.move(5, 5);
    await page.keyboard.press("Shift");
    await expect(page.locator("html")).toHaveAttribute("data-qd-ready", /\bpalette\b/);

    await cx.setOffline(true);
    await expect(long).toHaveText(words.chip_offline);
    await expect(chip).toHaveAttribute("data-state", "unknown");
    await expect(chip).toHaveAccessibleName(new RegExp(`^${words.chip_offline}\\. `));
    await expect(chip.locator('[data-qd-text="chip-short"]')).not.toHaveText(/\d/);
    // the last answer of each app stays until the stale limit (A10, states.spec)
    expect(await tiles()).toEqual(states);

    // the dialog: a hint in place of "results open in a new tab", no Google
    // row, still the page's own rows
    await expect(page.locator("html")).toHaveAttribute("data-offline", "");
    await openPopover(page, "qd-search");
    await expect(page.locator(".srch__off")).toBeVisible();
    await expect(page.locator(".srch__on")).toBeHidden();
    const input = page.locator(".srch__q");
    await input.pressSequentially("claude");
    await expect(page.locator("#qd-pal [role=option]").first()).toBeVisible();
    const google = page.locator('#qd-pal [role="group"][data-g="5"]');
    await expect(google).toHaveCount(0);
    await input.fill("zzqx");
    await expect(page.locator("#qd-pal")).toBeHidden();
    await expect(page.locator(".srch__off")).toBeVisible();
    await page.keyboard.press("Escape");

    await cx.setOffline(false);
    await expect(page.locator("html")).not.toHaveAttribute("data-offline");
    await expect(long).not.toHaveText(words.chip_offline);
    await nextFrames(page);
    expect([await chip.getAttribute("data-state"), await long.textContent(), await chip.getAttribute("aria-label")]).toEqual(before);
    await openPopover(page, "qd-search");
    await expect(page.locator(".srch__on")).toBeVisible();
    await input.fill("zzqx");
    await expect(google).toHaveCount(1);
    // the connection goes and comes while the words stand there
    await cx.setOffline(true);
    await expect(google).toHaveCount(0);
    await cx.setOffline(false);
    await expect(google).toHaveCount(1);
    await cx.close();
  });
}

test("a headline of two lines keeps clear of the lines between the rows", async ({ browser }, info) => {
  for (const big of [false, true]) {
    const { cx, page } = await open(browser, info, { big });
    const room = await page.evaluate(() =>
      [...document.querySelectorAll("#news .news__list > li")]
        .filter((li) => li.checkVisibility())
        .map((li) => {
          const r = (e) => e.getBoundingClientRect();
          const [t, m, row] = [r(li.querySelector(".news__t")), r(li.querySelector(".news__m")), r(li)];
          return { lines: Math.round(t.height / parseFloat(getComputedStyle(li.querySelector(".news__t")).lineHeight)), room: Math.min(t.top - row.top, row.bottom - m.bottom) };
        }),
    );
    expect(room.length).toBeGreaterThan(0);
    if (!desktop(info)) expect(room.some((r) => r.lines === 2), "a title of two lines on a phone").toBe(true);
    for (const r of room) expect(r.room, `big=${big}: ${JSON.stringify(room)}`).toBeGreaterThanOrEqual(4);
    await cx.close();
  }
});

test("with only the QHome server away the search box still offers Google", async ({ browser }, info) => {
  const { cx, page } = await open(browser, info);
  await expect(page.locator("html")).toHaveAttribute("data-qd-ready", /\boffline\b/);
  await page.route("**/api/**", (r) => r.abort());
  await page.evaluate(() => window.dispatchEvent(new Event("online"))); // reads every endpoint again
  await expect(page.locator("html")).toHaveAttribute("data-offline", "");
  await openPopover(page, "qd-search");
  await expect(page.locator(".srch__on")).toBeVisible();
  await expect(page.locator(".srch__off")).toBeHidden();
  await page.locator(".srch__q").pressSequentially("zzqx");
  await expect(page.locator('#qd-pal [role="group"][data-g="5"]')).toHaveCount(1);
  await cx.close();
});
