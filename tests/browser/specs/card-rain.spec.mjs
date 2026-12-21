// Rain card (R1-11; contract B3, B3a; R1-PLAN § 3 and § 5): the native
// summary from the seeded weather value (six-hour sentence, peak hour,
// three days with high / low / rain %, hourly bars, one screen-reader
// sentence; the bars on one baseline across the card, the current hour's
// bar marked "Bây giờ") and the sandboxed Windy frame over a dark
// placeholder in both themes: no request to Windy before the
// frame nears the viewport, then an iframe whose src is the contract URL,
// four sandbox tokens and a title over a sized placeholder; "Mở Windy";
// "Thử lại" when the map does not load in 12 s. The summary and the frame
// fail independently. The § 5 cells of the summary (loading, stale, error,
// empty, offline) keep the fresh box. Words come from the rendered page;
// the contract's own words ("Mở Windy") are the contract's.

import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { NOW, PAGES } from "../lib/fixture.mjs";
import { decodePng } from "../lib/png.mjs";
import { nextFrames, open, settle, shot } from "../lib/page.mjs";
import { startQdash } from "../lib/seed.mjs";
import { box, boxDiff, guardOrigin } from "../lib/states.mjs";

const require = createRequire(import.meta.url);
const AXE = require.resolve("axe-core/axe.min.js");
/** Contract B3. */
const WINDY =
  "https://embed.windy.com/embed2.html?lat=10.7769&lon=106.7009&zoom=8&level=surface&overlay=rain&product=ecmwf&metricWind=km%2Fh&metricTemp=%C2%B0C";
const WINDY_LINK = "https://www.windy.com/10.7769/106.7009";
const SANDBOX = "allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox";
const OPEN = { vi: "Mở Windy", en: "Open Windy" };
const BLANK = { status: 200, contentType: "text/html", body: "<!doctype html><title>map</title><p>map" };
// the fixture config has no frame; the example's, as it is
const MAP = `[[embeds]]
id = "rain-map"
title = { vi = "Dự báo mưa TP.HCM", en = "Rain forecast, Ho Chi Minh City" }
src = "${WINDY}"
href = "${WINDY_LINK}"
`;
const HOUR = 3_600_000;
const later = (ms) => new Date(Date.parse(NOW) + ms).toISOString().replace(".000Z", "Z");
const OTHERS = "almanac=never;holidays=never;markets=never;dudinh=never;news=never";

/** R1-PLAN § 5 columns → the server and the summary's data-state. */
const CASES = {
  fresh: { opts: { seed: "fresh" }, state: "fresh" },
  loading: { opts: { seed: null }, state: "pending" },
  // weather: stale after 60 min, expired after 6 h
  stale: { opts: { seed: "fresh", now: later(2 * HOUR) }, state: "stale" },
  error: { opts: { seed: "fresh", now: later(7 * HOUR) }, state: "expired" },
  empty: { opts: { seed: null, sources: `${OTHERS};weather=http://127.0.0.1:9/w.js` }, state: "empty" },
};

const servers = {};
async function server(name) {
  if (!servers[name]) {
    servers[name] = await startQdash({ ...CASES[name].opts, config: MAP });
    if (name === "empty") {
      // the failed read leaves `empty` once the first attempt is over
      const until = Date.now() + 15_000;
      for (;;) {
        const t = await (await fetch(`${servers.empty.base}/api/today`)).json();
        if (t.weather.state === "empty") break;
        if (Date.now() > until) throw new Error(`weather stays ${t.weather.state}`);
        await new Promise((r) => setTimeout(r, 200));
      }
    }
  }
  return servers[name];
}
test.afterAll(async () => {
  for (const s of Object.values(servers)) await s.stop();
});

const card = (page) => page.locator('[data-qd="rain"]');
const sum = (page) => page.locator(".rain__sum");
const embed = (page) => page.locator('.rain [data-qd="embed"]');
const width = (testInfo) => testInfo.project.name;

/**
 * Opens `p` on the server of `name`. Requests to Windy are recorded; the
 * frame is answered with a blank page, or never (`holdFrame`).
 */
async function openCase(page, name, p = PAGES[0], opts = {}) {
  const q = await server(name);
  const outside = await guardOrigin(page, new URL(q.base).origin);
  const windy = [];
  await page.route(
    (url) => url.hostname === "embed.windy.com",
    (route) => {
      windy.push(route.request().url());
      return opts.holdFrame ? undefined : route.fulfill(BLANK);
    },
  );
  await open(page, new URL(p.path, q.base).href, { theme: opts.theme ?? "light", at: CASES[name].opts.now || NOW });
  await settle(page);
  return { outside, windy };
}

async function axe(page, scope) {
  if (!(await page.evaluate(() => "axe" in window))) await page.addScriptTag({ path: AXE });
  return page.evaluate(async (scope) => {
    const r = await window.axe.run(document.querySelector(scope), {
      runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa", "best-practice"] },
      resultTypes: ["violations"],
    });
    return r.violations
      .filter((v) => v.impact === "serious" || v.impact === "critical")
      .map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`);
  }, scope);
}

const slot = (page, key) => sum(page).locator(`[data-qd-text="${key}"]`);

test.describe("summary", () => {
  test.use({ bypassCSP: true });
  for (const p of PAGES) {
    test(`six hours, three days, bars, one sentence ${p.lang}`, async ({ page }, testInfo) => {
      const { outside } = await openCase(page, "fresh", p);
      await expect(sum(page)).toHaveAttribute("data-state", "fresh");
      const now = (await slot(page, "rain_6h").textContent()).trim();
      expect(now.length).toBeGreaterThan(10);
      await expect(page.locator(".rain__now")).toHaveAttribute("data-level", /^(unlikely|possible|likely)$/);
      await expect(slot(page, "rain_peak")).toContainText("%");
      // three days: name, high / low, rain %
      const days = sum(page).locator(".rain__days li");
      await expect(days).toHaveCount(3);
      for (let i = 0; i < 3; i++) {
        await expect(slot(page, `rain_d${i}`)).not.toBeEmpty();
        await expect(slot(page, `rain_d${i}_t`)).toHaveText(/^-?\d+° \/ -?\d+°$/);
        await expect(slot(page, `rain_d${i}_p`)).toHaveText(/\d+%/);
      }
      // hourly bars: a chance and an hour each, the height from the chance
      const bars = sum(page).locator(".rain__bars li");
      await expect(bars).toHaveCount(12);
      for (const b of await bars.all()) {
        const pct = Number((await b.locator(".rain__bp").textContent()).trim());
        expect(Number(await b.getAttribute("data-p"))).toBe(Math.floor((pct + 2) / 5) * 5);
        await expect(b.locator(".rain__bh")).not.toBeEmpty();
      }
      // the bars use the chart's width and stand on one baseline
      const chart = await sum(page).locator(".rain__bars ol").evaluate((ol) => {
        const r = ol.getBoundingClientRect();
        const card = ol.closest(".rain__sum").getBoundingClientRect();
        const lis = [...ol.children].map((li) => li.getBoundingClientRect());
        const bars = [...ol.querySelectorAll("i")].map((i) => i.getBoundingClientRect());
        return { left: r.left - card.left, right: card.right - r.right, col: lis[0].width, bar: bars[0].width, feet: bars.map((b) => b.bottom) };
      });
      expect(chart.left, "chart from the card's left edge").toBeLessThanOrEqual(1);
      expect(chart.right, "to its right edge").toBeLessThanOrEqual(1);
      expect(chart.bar / chart.col, "bar against its column").toBeGreaterThanOrEqual(0.6);
      expect(Math.max(...chart.feet) - Math.min(...chart.feet), "one baseline").toBeLessThanOrEqual(0.5);
      // 10:12: the first bar is the current hour's, its label the page's word for "now"
      const nowLabel = await sum(page).locator(".rain__bars ol").getAttribute("data-now-label");
      expect(nowLabel.length).toBeGreaterThan(1);
      await expect(slot(page, "rain_now")).toHaveText("0");
      await expect(bars.locator(".rain__bh[data-now]")).toHaveCount(1);
      await expect(bars.first().locator(".rain__bh")).toHaveAttribute("data-now", nowLabel);
      // the hour labels shown never run into each other (R1-1 M3), "now" included
      const labels = await bars.locator(".rain__bh").evaluateAll((spans) =>
        spans
          .filter((s) => getComputedStyle(s).visibility === "visible")
          .map((s) => {
            const r = s.getBoundingClientRect();
            return { text: s.dataset.now || s.textContent, left: r.left, right: r.right };
          }),
      );
      expect(labels.length, "hour labels shown").toBeGreaterThanOrEqual(4);
      expect(labels[0].text, "now is shown").toBe(nowLabel);
      for (let i = 1; i < labels.length; i++) {
        expect(labels[i].left - labels[i - 1].right, `gap between ${labels[i - 1].text} and ${labels[i].text}`).toBeGreaterThanOrEqual(4);
      }
      const heights = await bars.locator("i").evaluateAll((is) => is.map((i) => i.getBoundingClientRect().height));
      const pcts = await bars.locator(".rain__bp").allTextContents();
      const top = pcts.map(Number).indexOf(Math.max(...pcts.map(Number)));
      expect(Math.max(...heights)).toBe(heights[top]);
      // one sentence for screen readers; the visible parts are hidden from them
      const sr = sum(page).locator("p.sr");
      await expect(sr).toHaveCount(1);
      expect((await sr.textContent()).startsWith(now)).toBe(true);
      await expect(sum(page).locator(".rain__vis")).toHaveAttribute("aria-hidden", "true");
      expect(await sum(page).getByRole("paragraph").count()).toBeGreaterThan(0);
      // "Mở Windy" and the data's credit
      await expect(card(page).locator(".rain__foot").getByRole("link", { name: OPEN[p.lang] })).toHaveAttribute("href", WINDY_LINK);
      await expect(card(page).locator(".rain__foot").getByRole("link", { name: /Open-Meteo/ })).toHaveAttribute("href", "https://open-meteo.com/");
      expect(await axe(page, '[data-qd="rain"]'), "axe").toEqual([]);
      await card(page).scrollIntoViewIfNeeded();
      await nextFrames(page);
      await shot(page, `states-rain-fresh-${width(testInfo)}-${p.lang}`, { locator: card(page) });
      expect(outside).toEqual([]);
    });
  }

  test("the about popover opens by tap and keyboard", async ({ page }) => {
    await openCase(page, "fresh");
    const btn = card(page).locator('[popovertarget="about-rain"]');
    await btn.scrollIntoViewIfNeeded();
    const b = await btn.boundingBox();
    expect(Math.min(b.width, b.height)).toBeGreaterThanOrEqual(24);
    await btn.click();
    await expect(page.locator("#about-rain")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.locator("#about-rain")).toBeHidden();
    await btn.focus();
    await page.keyboard.press("Enter");
    await expect(page.locator("#about-rain")).toBeVisible();
  });

  test("a live update moves the bars and the drop", async ({ page }) => {
    await openCase(page, "fresh");
    await card(page).scrollIntoViewIfNeeded();
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("rain"));
    await page.evaluate(() => {
      document.querySelector('.rain__sum [data-qd-text="rain_p0"]').textContent = "73";
      document.querySelector('.rain__sum [data-qd-text="rain_level"]').textContent = "likely";
      document.querySelector('.rain__sum [data-qd-text="rain_now"]').textContent = "3";
    });
    await expect(sum(page).locator(".rain__bars li").first()).toHaveAttribute("data-p", "75");
    await expect(page.locator(".rain__now")).toHaveAttribute("data-level", "likely");
    // "now" follows rain_now; no bar is marked when no bar holds the hour
    const now = sum(page).locator(".rain__bh[data-now]");
    await expect(now).toHaveCount(1);
    await expect(now).toHaveAttribute("data-qd-text", "rain_h3");
    await page.evaluate(() => {
      document.querySelector('.rain__sum [data-qd-text="rain_now"]').textContent = "";
    });
    await expect(now).toHaveCount(0);
  });
});

/**
 * The least height of the map: 300 px, but 180 px on a pager screen under
 * 960 px high, where the page keeps the scene band under its cards (R2-S3,
 * owner choice A; tokens.css --foot-band) and the month and the rain take
 * what is left (pages.css).
 */
const mapMin = (page) => {
  const { width: w, height: h } = page.viewportSize();
  return w >= 1360 && h >= 820 && h < 960 ? 180 : 300;
};

test.describe("layout", () => {
  test("beside the calendar from 1000 px, under it on phones", async ({ page }, testInfo) => {
    await openCase(page, "fresh");
    await card(page).scrollIntoViewIfNeeded();
    // the page's cards wait for it with a rise offset (cardfx.js) until it
    // is on screen: measure once they have settled, both in one frame
    await expect(page.locator("#calendar [data-rv]")).toHaveCount(0);
    const [cal, rain] = await page.evaluate(() =>
      [".cal", '[data-qd="rain"]'].map((q) => {
        const r = document.querySelector(q).getBoundingClientRect();
        return { x: r.x, y: r.y, width: r.width, height: r.height };
      }),
    );
    if (width(testInfo) === "1440") {
      expect(Math.abs(rain.y - cal.y), "same row").toBeLessThanOrEqual(1);
      expect(rain.x).toBeGreaterThan(cal.x + cal.width);
      // 7 : 5
      expect(cal.width / rain.width).toBeGreaterThan(1.3);
      expect(cal.width / rain.width).toBeLessThan(1.5);
      // the frame takes the height the row leaves
      const e = await embed(page).boundingBox();
      expect(e.height).toBeGreaterThanOrEqual(mapMin(page));
    } else {
      expect(rain.y).toBeGreaterThanOrEqual(cal.y + cal.height);
      expect(rain.width).toBeCloseTo(cal.width, 0);
    }
    // nothing overflows the card
    expect(await card(page).evaluate((el) => el.scrollWidth <= el.clientWidth + 1)).toBe(true);
    await shot(page, `rain-group-${width(testInfo)}`, { locator: page.locator("#calendar") });
  });
});

test.describe("Windy frame", () => {
  test("the placeholder is the theme's surface, its words readable", async ({ context }) => {
    for (const theme of ["light", "dark"]) {
      const page = await context.newPage();
      await openCase(page, "fresh", PAGES[0], { theme, holdFrame: true });
      const look = await embed(page).evaluate((el) => {
        const rgb = (c) => c.match(/[\d.]+/g).slice(0, 3).map(Number);
        const lum = ([r, g, b]) => {
          const f = (v) => ((v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
          return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b);
        };
        const ratio = (a, b) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
        const bg = lum(rgb(getComputedStyle(el).backgroundColor));
        const ink = (q) => ratio(lum(rgb(getComputedStyle(el.querySelector(q)).color)), bg);
        return { bg, msg: ink('[data-m="pending"]'), link: ink(".lnk") };
      });
      // the theme's own surface (R2-25f m6), not a near-black box on the light page
      if (theme === "light") expect(look.bg, "light: light surface").toBeGreaterThan(0.5);
      else expect(look.bg, "dark: dark surface").toBeLessThan(0.1);
      expect(look.msg, `${theme}: message contrast`).toBeGreaterThanOrEqual(4.5);
      expect(look.link, `${theme}: link contrast`).toBeGreaterThanOrEqual(4.5);
      await page.close();
    }
  });

  test("no request before it nears the viewport; contract src, sandbox, title", async ({ page }, testInfo) => {
    const { windy } = await openCase(page, "fresh");
    const e = embed(page);
    const ref = await box(e);
    expect(ref.height, "sized placeholder").toBeGreaterThanOrEqual(mapMin(page));
    await expect(e).toHaveAttribute("data-src", WINDY);
    // at the top of the page the frame is far below: no frame, no request
    await page.evaluate(() => window.scrollTo(0, 0));
    await page.waitForTimeout(500);
    expect(await e.evaluate((el) => el.getBoundingClientRect().top > innerHeight + 300), "far below").toBe(true);
    expect(await e.locator("iframe").count()).toBe(0);
    expect(windy, "no request to Windy yet").toEqual([]);
    await expect(e.getByRole("link", { name: OPEN.vi })).toHaveAttribute("href", WINDY_LINK);
    // near the viewport: the frame
    await e.scrollIntoViewIfNeeded();
    await expect(e).toHaveAttribute("data-state", "ready");
    const frame = e.locator("iframe");
    await expect(frame).toHaveAttribute("src", WINDY);
    await expect(frame).toHaveAttribute("sandbox", SANDBOX);
    expect((await frame.getAttribute("sandbox")).split(" ")).toHaveLength(4);
    await expect(frame).toHaveAttribute("title", (await e.getAttribute("data-title")) || "x");
    expect((await frame.getAttribute("title")).length).toBeGreaterThan(3);
    expect(windy).toEqual([WINDY]);
    expect(boxDiff(await box(e), ref), "the frame moves nothing").toBe("");
    await shot(page, `states-rain-frame-ready-${width(testInfo)}-vi`, { locator: card(page) });
  });

  test("a map that never loads: message, Mở Windy, Thử lại; the summary stays", async ({ page }, testInfo) => {
    test.skip(width(testInfo) !== "1440", "the 12 s wait once; the kit spec runs the embed at both widths");
    test.setTimeout(60_000);
    const { windy } = await openCase(page, "fresh", PAGES[0], { holdFrame: true });
    const e = embed(page);
    const ref = await box(e);
    await e.scrollIntoViewIfNeeded();
    await expect(e).toHaveAttribute("data-state", "pending");
    await expect(e).toHaveAttribute("data-state", "error", { timeout: 16_000 });
    expect(windy.length).toBe(1);
    await expect(e.locator('[data-m="error"]')).toBeVisible();
    await expect(e.getByRole("link", { name: OPEN.vi })).toBeVisible();
    const retry = e.getByRole("button");
    await expect(retry).toBeVisible();
    expect(boxDiff(await box(e), ref)).toBe("");
    // the summary does not care
    await expect(sum(page)).toHaveAttribute("data-state", "fresh");
    await expect(sum(page).locator(".live__value")).toBeVisible();
    await shot(page, `states-rain-frame-error-${width(testInfo)}-vi`, { locator: card(page) });
    // "Thử lại" makes a new frame (answered this time)
    await page.unroute((url) => url.hostname === "embed.windy.com");
    await page.route((url) => url.hostname === "embed.windy.com", (route) => route.fulfill(BLANK));
    await retry.click();
    await expect(e).toHaveAttribute("data-state", "ready");
    await expect(e.locator("iframe")).toHaveCount(1);
  });

  test("a blocked host: the frame shows the theme's panel, never a white box on the dark page (R2-art m7)", async ({ page }) => {
    for (const theme of ["light", "dark"]) {
      await page.unrouteAll({ behavior: "ignoreErrors" });
      const q = await server("fresh");
      await guardOrigin(page, new URL(q.base).origin);
      await page.route((url) => url.hostname === "embed.windy.com", (route) => route.abort("blockedbyclient"));
      await open(page, new URL("/", q.base).href, { theme, at: NOW });
      await settle(page);
      const e = embed(page);
      await e.scrollIntoViewIfNeeded();
      // the error page fires load: the frame counts as ready and covers the placeholder
      await expect(e).toHaveAttribute("data-state", "ready");
      await page.waitForTimeout(500);
      const png = decodePng(await e.screenshot({ animations: "disabled" }));
      let bright = 0;
      for (let i = 0; i < png.rgb.length; i += 3) if (png.rgb[i] + png.rgb[i + 1] + png.rgb[i + 2] > 600) bright++;
      // the dark page must not get a white box; the light page's panel is light by design
      if (theme === "dark") expect(bright / (png.width * png.height), `${theme}: share of near-white pixels in the frame`).toBeLessThan(0.02);
    }
  });

  test("an expired summary keeps the map", async ({ page }) => {
    await openCase(page, "error");
    await expect(sum(page)).toHaveAttribute("data-state", "expired");
    await embed(page).scrollIntoViewIfNeeded();
    await expect(embed(page)).toHaveAttribute("data-state", "ready");
  });
});

// R1-PLAN § 5, "Rain summary": every cell at 390 and 1440 in Vietnamese,
// light; stale and error also dark and English.
test.describe("summary states", () => {
  test.use({ bypassCSP: true });
  for (const name of ["loading", "stale", "error", "empty"]) {
    const variants =
      name === "stale" || name === "error" ? [["vi", "light"], ["vi", "dark"], ["en", "light"], ["en", "dark"]] : [["vi", "light"]];
    for (const [lang, theme] of variants) {
      test(`${name} ${lang} ${theme}`, async ({ page, browser }, testInfo) => {
        const p = PAGES.find((x) => x.lang === lang);
        // the reference box: the fresh summary at the same width, theme, language
        const ctx = await browser.newContext({ viewport: page.viewportSize() });
        const fresh = await ctx.newPage();
        await openCase(fresh, "fresh", p, { theme });
        const ref = await box(sum(fresh));
        await ctx.close();

        const { outside } = await openCase(page, name, p, { theme });
        const s = sum(page);
        await expect(s).toHaveAttribute("data-state", CASES[name].state);
        expect(boxDiff(await box(s), ref), `${name} box`).toBe("");
        if (name === "stale") {
          await expect(s.locator(".live__value")).toBeVisible();
          await expect(s.locator(".live__badge")).toBeVisible();
          await expect(slot(page, "rain_6h")).not.toBeEmpty();
        } else {
          await expect(s.locator(".live__value")).toBeHidden();
          if (name === "loading") {
            await expect(s).toHaveAttribute("aria-busy", "true");
            await expect(s.locator(".live__skel")).toBeVisible();
          } else {
            const msg = s.locator(".live__msg");
            await expect(msg.locator(`[data-m="${CASES[name].state}"]`)).toBeVisible();
            await expect(msg.getByRole("link", { name: OPEN[lang] })).toHaveAttribute("href", WINDY_LINK);
            await expect(msg.getByRole("button")).toBeVisible();
          }
        }
        // the frame is its own part: present whatever the summary does
        await expect(embed(page)).toHaveAttribute("data-src", WINDY);
        expect(await axe(page, '[data-qd="rain"]'), "axe").toEqual([]);
        await card(page).scrollIntoViewIfNeeded();
        await nextFrames(page);
        await shot(page, `states-rain-${name}-${width(testInfo)}-${lang}${theme === "dark" ? "-dark" : ""}`, {
          locator: card(page),
        });
        expect(outside).toEqual([]);
      });
    }
  }

  test("offline: the summary is kept, the map waits with its link", async ({ page, context }, testInfo) => {
    await openCase(page, "fresh");
    const ref = await box(sum(page));
    await context.setOffline(true);
    await embed(page).scrollIntoViewIfNeeded();
    await page.waitForTimeout(300);
    await expect(sum(page)).toHaveAttribute("data-state", "fresh");
    await expect(sum(page).locator(".live__value")).toBeVisible();
    expect(boxDiff(await box(sum(page)), ref)).toBe("");
    await expect(embed(page)).toHaveAttribute("data-state", "pending");
    await expect(embed(page).locator("iframe")).toHaveCount(0);
    await expect(embed(page).getByRole("link", { name: OPEN.vi })).toBeVisible();
    await shot(page, `states-rain-offline-${width(testInfo)}-vi`, { locator: card(page) });
    await context.setOffline(false);
  });
});

test("nothing moves at rest", async ({ page }) => {
  await openCase(page, "fresh");
  await card(page).scrollIntoViewIfNeeded();
  await expect(embed(page)).toHaveAttribute("data-state", "ready");
  await page.waitForTimeout(300);
  const running = await page.evaluate(
    () =>
      document
        .getAnimations()
        .filter((a) => a.playState === "running" && document.querySelector('[data-qd="rain"]').contains(a.effect?.target)).length,
  );
  expect(running).toBe(0);
});
