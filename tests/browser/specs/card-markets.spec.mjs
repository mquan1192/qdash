// The markets page (R1-12; layout v3, owner 18/12/2026; contract B4, B6,
// B7, B8, B8a; R1-PLAN § 5): the price strip on the overview (three equal
// centred cells, a symbol and a change arrow each, ≤ 52 px, inside
// 1440 × 900, directly under the Today card at 390), one state per price
// row (fresh, loading, stale, error, empty, offline) with the same box in
// each, "—" on an expired row, which still opens its chart, the money
// format, the Đu đỉnh card (markets page) and zone (overview) with "for
// reference only" and one pulse per new video id (none with effects off), the ticker frame only
// near the viewport, the brokers' links in the Shortcut zone, no image or
// request off the origin. Since 1.11.0 (owner, 02/01/2027) the prices stand
// first and a compact Đu đỉnh under them; each row has its 30-day line with
// the percent since the line's first day and opens the large chart, where
// the day's change, the source link and the row's own age are; one line at
// the card's foot says when the prices were read; a clear layer lies over
// the loaded frame, so the wheel turns the page. R2-15: every card box of the page (prices, Đu
// đỉnh card and zone, ticker, strip) equal across states ± 1 px; the key
// numbers large over a small source line; the strip's symbols and the
// card's share one look; the drawn Đu đỉnh panel fills the card (no empty
// band); the page inside its
// snapport from 1360 × 820 to 2560 × 1440. R2-M2 (owner 19/12/2026): the
// left column is the prices and the Đu đỉnh card, the right column the
// ticker, one column in that order below 900 px; the ticker frame is at
// least 420 px (chart and four symbols) and a ready frame leaves the "Mở
// TradingView" link in a strip under it. 1.1.1 (owner, 21/12/2026 23:52 VN,
// option A): the frame is TradingView's own widget page (since 1.1.2 one
// chart over the four symbols) on the theme's surface, its address carrying
// the language and the theme and changing with it; its origin is
// TradingView's (answered locally here), never the page's. Owner, 21/12/2026 20:30 VN (replacing change 7's 60 %): from
// 1024 px the ticker and the left column take half the width each. Private
// servers with seeded data and a moved clock; words come from the island
// and the rendered page, not from here.

import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { measureView, describe as say } from "../lib/contrast.mjs";
import { BUDGETS, NOW, PAGES } from "../lib/fixture.mjs";
import { island, nextFrames, open, settle, shot } from "../lib/page.mjs";
import { startQdash } from "../lib/seed.mjs";
import { box, boxDiff, fill, guardOrigin } from "../lib/states.mjs";

const require = createRequire(import.meta.url);
const AXE = require.resolve("axe-core/axe.min.js");
/** TradingView's widget pages; answered by the test (or held), never by the network. */
const TV = "https://www.tradingview-widget.com/embed-widget/";
const TV_ROUTE = `${TV}**`;
const TV_ORIGIN = "https://www.tradingview-widget.com";
const SANDBOX = "allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox";
/** The settings in a widget page's address (JSON after `#`). */
const settingsOf = (src) => JSON.parse(decodeURIComponent(src.split("#")[1]));
/** Any CSS colour of `el`'s style as `rgba(r, g, b, a)` in sRGB, read back from a canvas (in the page). */
const srgbOf = (el, props) => {
  const c = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  const out = {};
  for (const [k, [target, prop]] of Object.entries(props)) {
    c.clearRect(0, 0, 1, 1);
    c.fillStyle = getComputedStyle(target ? el.querySelector(target) : el)[prop];
    c.fillRect(0, 0, 1, 1);
    const [r, g, b, a] = c.getImageData(0, 0, 1, 1).data;
    out[k] = `rgba(${r}, ${g}, ${b}, ${(a / 255).toFixed(3)})`;
  }
  return out;
};
/** Relative luminance of an `rgb(...)` colour. */
const luma = (css) => {
  const [r, g, b] = css.match(/[\d.]+/g).slice(0, 3).map((v) => {
    const c = Number(v) / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const TICKER = `[[embeds]]
id = "ticker"
title = { vi = "Giá thế giới", en = "World prices" }
src = '${TV}market-overview/#{"dateRange":"1M","showChart":true,"isTransparent":true,"showSymbolLogo":true,"showFloatingTooltip":true,"width":"100%","height":"100%","tabs":[{"title":"QHome","symbols":[{"s":"OANDA:XAUUSD","d":"XAU/USD"},{"s":"TVC:USOIL","d":"WTI"},{"s":"CAPITALCOM:DXY","d":"DXY"},{"s":"BITSTAMP:BTCUSD","d":"BTC/USD"}]}]}'
href = "https://www.tradingview.com/"
about = { vi = "Vàng, dầu thô, USD và Bitcoin từ TradingView.", en = "Gold, crude oil, the USD and Bitcoin from TradingView." }
`;
const HOUR = 3_600_000;
const later = (ms) => new Date(Date.parse(NOW) + ms).toISOString().replace(".000Z", "Z");
const ROWS = ["usd", "gold", "fuel"];
/** Contract B6: the broker hosts the fixture config may link. */
const BROKER_HOSTS = ["neoinvest.vpbanks.com.vn", "invest.vcbs.com.vn", "smartone.vps.com.vn"];

/**
 * R1-PLAN § 5 columns → how the server is started and the state of each
 * row (usd, gold, fuel) and of Đu đỉnh at render.
 */
const CASES = {
  fresh: { opts: { seed: "fresh" }, rows: ["fresh", "fresh", "fresh"], dd: "fresh" },
  loading: { opts: { seed: null }, rows: ["pending", "pending", "pending"], dd: "pending" },
  // 7 h on: USD and gold past 6 h, petrol (8 days) still fresh
  stale: { opts: { seed: "fresh", now: later(7 * HOUR) }, rows: ["stale", "stale", "fresh"], dd: "stale" },
  // 4 days on: USD and gold past 72 h; petrol fresh; Đu đỉnh never expires
  error: { opts: { seed: "fresh", now: later(96 * HOUR) }, rows: ["expired", "expired", "fresh"], dd: "stale" },
  // nothing held, every read fails (a closed loopback port)
  empty: {
    opts: {
      seed: null,
      sources: "almanac=never;holidays=never;weather=never;news=never;markets=http://127.0.0.1:9/m.js;dudinh=http://127.0.0.1:9/d.js",
    },
    rows: ["empty", "empty", "empty"],
    dd: "empty",
  },
};

const servers = {};
async function server(name) {
  if (!servers[name]) servers[name] = await startQdash({ ...CASES[name].opts, config: TICKER });
  return servers[name];
}
test.afterAll(async () => {
  for (const s of Object.values(servers)) await s.stop();
});

/** Opens `path` on the private server of `name`; TradingView's pages are answered locally (or held). */
async function openCase(page, name, path = "/", opts = {}) {
  const q = await server(name);
  const outside = await guardOrigin(page, new URL(q.base).origin);
  await page.route(TV_ROUTE, (route) =>
    opts.holdFrame
      ? undefined
      : route.fulfill({ status: 200, contentType: "text/html", body: "<!doctype html><title>tv</title><p>tv</p>" }),
  );
  const at = opts.at === undefined ? CASES[name].opts.now || NOW : opts.at;
  await open(page, new URL(path, q.base).href, { theme: opts.theme ?? "light", at });
  // the empty case: the first failed read may land just after the page
  if (name === "empty" && (await page.locator(".prow").first().getAttribute("data-state")) === "pending") {
    await expect
      .poll(async () => {
        await page.reload();
        return page.locator(".prow").first().getAttribute("data-state");
      })
      .toBe("empty");
  }
  return outside;
}

const strip = (page) => page.locator(".pstrip");
const stripItem = (page, k) => page.locator(`.pstrip__i[data-k="${k}"]`);
const row = (page, k) => page.locator(`.prow[data-k="${k}"]`);
const ddCard = (page) => page.locator(".ddc:not(.ddc--zone)");
const ddZone = (page) => page.locator(".ddc--zone");

async function axe(page, scopes) {
  if (!(await page.evaluate(() => "axe" in window))) await page.addScriptTag({ path: AXE });
  return page.evaluate(async (scopes) => {
    const out = [];
    for (const scope of scopes) {
      const r = await window.axe.run(document.querySelector(scope), {
        runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa", "best-practice"] },
        resultTypes: ["violations"],
      });
      out.push(
        ...r.violations
          .filter((v) => v.impact === "serious" || v.impact === "critical")
          .map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`),
      );
    }
    return out;
  }, scopes);
}

/** Rendered contrast of the strip and the markets group. */
async function contrast(page) {
  const seen = new Set();
  const results = [];
  await page.evaluate(() => window.scrollTo(0, 0));
  await nextFrames(page);
  results.push(...(await measureView(page, ".pstrip", seen)));
  for (const scope of [".ddc--zone", ".ddc:not(.ddc--zone)", ".prices", ".ticker", "#sc-brokers"]) {
    await page.locator(scope).first().scrollIntoViewIfNeeded();
    await nextFrames(page);
    results.push(...(await measureView(page, scope, seen)));
  }
  return results.filter((r) => r.ratio < r.need).map(say);
}

test.describe("first screen", () => {
  for (const lang of ["vi", "en"]) test(`the strip is one line, inside the first screen, under the Today card ${lang}`, async ({ page }, testInfo) => {
    const outside = await openCase(page, "fresh", lang === "vi" ? "/" : "/en/");
    await settle(page);
    const s = strip(page);
    const b = await s.boundingBox();
    expect(b.height, "strip height").toBeLessThanOrEqual(testInfo.project.name === "1440" ? 76 : 52);
    // one line: no item wraps, nothing is cut off
    const tops = await s.locator(".pstrip__i").evaluateAll((items) => items.map((i) => Math.round(i.getBoundingClientRect().top)));
    expect(new Set(tops).size, "items on one line").toBe(1);
    expect(await s.evaluate((el) => el.scrollWidth <= el.clientWidth + 1), "nothing clipped").toBe(true);
    // three equal cells (layout v3), each item whole and centred in its cell
    const fit = await s.evaluate((el) => {
      const items = Array.from(el.querySelectorAll(".pstrip__i"));
      const clipped = items.filter((i) => i.scrollWidth > i.clientWidth + 1).map((i) => i.dataset.k);
      const widths = items.map((i) => i.getBoundingClientRect().width);
      const off = items.map((i) => {
        const r = i.getBoundingClientRect();
        const parts = Array.from(i.children).filter((c) => !c.classList.contains("sr") && c.getBoundingClientRect().width > 0);
        const left = Math.min(...parts.map((c) => c.getBoundingClientRect().left));
        const right = Math.max(...parts.map((c) => c.getBoundingClientRect().right));
        return Math.abs(left - r.left - (r.right - right));
      });
      const symbols = items.filter((i) => i.querySelector(".pstrip__sym")?.getBoundingClientRect().width >= 20).length;
      return { clipped, spread: Math.max(...widths) - Math.min(...widths), off: Math.max(...off), symbols };
    });
    expect(fit.clipped, "items cut off").toEqual([]);
    expect(fit.spread, "equal cells").toBeLessThanOrEqual(1);
    expect(fit.off, "content centred in its cell").toBeLessThanOrEqual(6);
    expect(fit.symbols, "a symbol for each item").toBe(3);
    // the change arrow: up green, down red, by the answer's change text
    const apiArrows = await page.evaluate(async (lang) => (await fetch(`/api/markets?lang=${lang}`)).json(), lang);
    for (const k of ROWS) {
      const t = apiArrows[k].text;
      const want = t.up ? "up" : t.down ? "down" : t.flat ? "flat" : null;
      const arrow = await stripItem(page, k).locator(".pstrip__d").evaluate((el) => {
        const cs = getComputedStyle(el);
        const one = (v) => {
          const probe = document.createElement("i");
          probe.style.setProperty("color", v);
          document.body.append(probe);
          const c = getComputedStyle(probe).color;
          probe.remove();
          return c;
        };
        const tokens = Object.fromEntries(["up", "down"].map((d) => [d, [one(`var(--${d}-lit)`), one(`var(--${d}-shade)`)]]));
        return { shown: cs.display !== "none", paint: getComputedStyle(el, "::after").backgroundImage, points: cs.scale === "1 -1" ? "down" : "up", tokens };
      });
      expect(arrow.shown, `${k} arrow`).toBe(want !== null);
      if (want === "up" || want === "down") {
        expect(arrow.points, `${k} direction`).toBe(want);
        for (const c of arrow.tokens[want]) expect(arrow.paint, `${k} ${want} colour`).toContain(c);
      }
    }
    expect(b.y + b.height, "inside the first screen").toBeLessThanOrEqual(testInfo.project.use.viewport.height);
    const today = await page.locator(".today-wrap").boundingBox();
    if (testInfo.project.name === "390") {
      // directly under the Today card: its next sibling, one gap below it
      expect(await page.evaluate(() => document.querySelector(".today-wrap").nextElementSibling?.classList.contains("pstrip"))).toBe(true);
      expect(b.y - (today.y + today.height), "gap under Today").toBeLessThanOrEqual(16);
      expect(b.y).toBeGreaterThan(today.y + today.height - 1);
    } else {
      // in Today's column, under it; the apps card beside both
      expect(Math.abs(b.x - today.x), "same column as Today").toBeLessThanOrEqual(1);
      expect(b.y).toBeGreaterThan(today.y + today.height - 1);
      const door = await page.locator(".door").boundingBox();
      expect(door.x).toBeGreaterThan(b.x + b.width);
      expect(Math.abs(b.width - today.width), "as wide as Today").toBeLessThanOrEqual(1);
    }
    // B8: USD sell, SJC bar, E10 RON 95-V, money format of the answer
    const api = await page.evaluate(async (lang) => (await fetch(`/api/markets?lang=${lang}`)).json(), lang);
    for (const k of ROWS) await expect(stripItem(page, k).locator('[data-qd-text="strip"]')).toHaveText(api[k].text.strip);
    // the strip drops the unit (the card, the title and the screen-reader words keep it)
    expect(api.usd.text.strip).toBe(lang === "vi" ? "26.290" : "26,290");
    expect(api.usd.text.sr).toContain(lang === "vi" ? "26.290 ₫" : "26,290 VND");
    // the strip leads to the prices card
    await expect(s).toHaveAttribute("href", "#markets");
    await shot(page, `markets-first-screen-${testInfo.project.name}-${lang}`);
    expect(outside, "requests outside the test server").toEqual([]);
  });
});

test.describe("states (R1-PLAN § 5)", () => {
  // axe is injected as a script tag (the page's CSP would refuse it)
  test.use({ bypassCSP: true });
  const runs = [];
  for (const name of Object.keys(CASES)) {
    runs.push({ name, lang: "vi", theme: "light" });
    if (name === "stale" || name === "error") {
      runs.push({ name, lang: "vi", theme: "dark" });
      runs.push({ name, lang: "en", theme: "light" });
    }
  }
  for (const run of runs) {
    test(`${run.name} ${run.lang} ${run.theme}`, async ({ page }, testInfo) => {
      const c = CASES[run.name];
      const path = run.lang === "en" ? "/en/" : "/";
      const outside = await openCase(page, run.name, path, { theme: run.theme });
      await settle(page);
      const w = (await island(page)).states;
      for (const [i, k] of ROWS.entries()) {
        await expect(row(page, k), `card ${k}`).toHaveAttribute("data-state", c.rows[i]);
        await expect(stripItem(page, k), `strip ${k}`).toHaveAttribute("data-state", c.rows[i]);
      }
      await expect(ddCard(page)).toHaveAttribute("data-state", c.dd);
      await expect(ddZone(page)).toHaveAttribute("data-state", c.dd);
      for (const [i, k] of ROWS.entries()) {
        const r = row(page, k);
        const state = c.rows[i];
        const open = r.locator(".prow__val");
        if (state === "pending") {
          await expect(r).toHaveAttribute("aria-busy", "true");
          await expect(r.locator(".prow__skel")).toBeVisible();
          await expect(stripItem(page, k).locator(".pstrip__skel")).toBeVisible();
          await expect(r.locator(".prow__n")).toBeHidden();
          continue;
        }
        if (state === "expired" || state === "empty") {
          await expect(r.locator(".prow__none")).toBeVisible();
          await expect(r.locator(".prow__none [aria-hidden]")).toHaveText("—");
          await expect(r.locator(".prow__n")).toBeHidden();
          await expect(stripItem(page, k).locator(".pstrip__none")).toBeVisible();
        } else {
          await expect(r.locator(".prow__n")).toBeVisible();
          await expect(r.locator(".prow__none")).toBeHidden();
        }
        // every state opens the large chart, which has the source link (B8a)
        await expect(open).toHaveAttribute("popovertarget", `ph-${k}`);
        const src = page.locator(`#ph-${k} .ph__src a`);
        await expect(src).toHaveCount(1);
        expect(await src.getAttribute("href")).toMatch(/^https:\/\//);
        // the update time (A7) in the chart's box; while stale the row's badge
        // says the age; empty has none
        if (state === "fresh" || state === "expired") await expect(r.locator(".ph__src .live__age"), "update time").not.toBeEmpty();
        if (state === "stale") {
          // the badge with the row's own age, from the island's words
          const age = Number(await r.locator("[data-qd-age]").first().getAttribute("data-age-s"));
          const want = fill(w.stale, { time: fill(w.dur.h, { n: Math.floor(age / 3600) }) });
          await expect(r.locator(".live__badge")).toBeVisible();
          await expect(r.locator(".live__badge")).toHaveText(want);
          await expect(stripItem(page, k).locator(".live__badge")).toHaveText(want);
        } else {
          await expect(r.locator(".live__badge")).toBeHidden();
        }
      }
      // the card's foot: when the prices were read, petrol apart; gold only
      // when it is not as old as the dollar (the test of the mixed ages)
      const foot = page.locator(".prices__ago");
      await expect(foot).toHaveCount(3);
      for (const [i, k] of ROWS.entries()) {
        const state = c.rows[i];
        await expect(foot.nth(i)).toHaveAttribute("data-state", state);
        if (k === "gold") await expect(foot.nth(i)).toBeHidden();
        else if (state === "fresh") await expect(foot.nth(i).locator(".live__age")).toBeVisible();
        if (state === "stale") await expect(foot.nth(i).locator(".live__age"), "the row itself says it").toBeHidden();
      }
      // Đu đỉnh: the channel's name is its link in every state; "for
      // reference only" beside the age, the whole sentence in the about box
      const dd = ddCard(page);
      await expect(dd.locator(".ddc__name")).toBeVisible();
      await expect(dd.locator(".ddc__name")).toHaveAttribute("href", /^https:\/\/www\.youtube\.com\//);
      if (c.dd === "fresh" || c.dd === "stale") {
        await expect(dd.locator(".ddc__video")).toBeVisible();
        await expect(dd.locator(".ddc__latest")).not.toBeEmpty();
        // past three days only "Mới nhất · N trước" tells the age
        const chip = dd.locator(".dd__chip");
        if (((await dd.getAttribute("data-age")) || "").startsWith("h")) await expect(chip).toBeVisible();
        else await expect(chip).toBeHidden();
      } else if (c.dd === "empty") {
        await expect(dd.locator(".ddc__empty")).toBeVisible();
      }
      // when the channel was last read is in the about box only (owner,
      // 02/01/2027): "Cũ · 2 giờ" on the card was taken for the video's age
      const read = dd.locator("#about-dudinh-card .pop__read");
      await expect(read).toHaveCount(1);
      await expect(read.locator(".live__badge")).toBeHidden();
      await dd.locator('[popovertarget="about-dudinh-card"]').click();
      await expect(page.locator("#about-dudinh-card")).toBeVisible();
      if (c.dd === "stale") {
        const age = Number(await read.getAttribute("data-age-s"));
        const time = age < 172_800 ? fill(w.dur.h, { n: Math.floor(age / 3600) }) : fill(w.dur.d, { n: Math.floor(age / 86_400) });
        await expect(read.locator(".live__badge")).toBeVisible();
        await expect(read.locator(".live__badge")).toContainText(` ${time} `);
      } else {
        await expect(read.locator(".live__badge")).toBeHidden();
      }
      await page.keyboard.press("Escape");
      await expect(page.locator("#about-dudinh-card")).toBeHidden();
      // the overview's small card (R2-L4): the channel's name is its link,
      // "for reference only" beside the age from 1000 px and as one line of
      // its own under it, "Mới" only while the video is under 24 hours old
      const zone = ddZone(page);
      await expect(zone.locator(".ddz__name")).toHaveAttribute("href", /^https:\/\/www\.youtube\.com\//);
      const desk = page.viewportSize().width >= 1000;
      await expect(zone.locator(".ddz__ref")).toBeVisible({ visible: desk });
      await expect(zone.locator(".ddc__warn")).toBeVisible({ visible: !desk });
      const young = /^h(12|24)$/.test((await zone.getAttribute("data-age")) || "");
      if ((c.dd === "fresh" || c.dd === "stale") && young) await expect(zone.locator(".ddz__new")).toBeVisible();
      else await expect(zone.locator(".ddz__new")).toBeHidden();
      // the zone's name is never cut (R2-art m6): the age gives way first
      const name = await zone.locator("#ddz-h").evaluate((h) => ({ shown: h.getBoundingClientRect().width, full: h.firstElementChild.getBoundingClientRect().width }));
      expect(name.full, `the name whole in ${run.name}: ${JSON.stringify(name)}`).toBeLessThanOrEqual(name.shown + 0.5);
      // the age is the video's in both states with a value
      if (c.dd === "fresh" || c.dd === "stale") await expect(zone.locator(".ddz__ago")).toBeVisible();
      await expect(zone.locator(".live__badge, .live__age")).toHaveCount(0);
      expect(await axe(page, [".pstrip", "#markets"]), "serious or critical axe violations").toEqual([]);
      if (run.name !== "loading") expect(await contrast(page), "rendered contrast").toEqual([]);
      await page.evaluate(() => window.scrollTo(0, 0));
      await shot(page, `states-markets-${run.name}-${testInfo.project.name}-${run.lang}${run.theme === "dark" ? "-dark" : ""}`, {
        locator: page.locator("#markets"),
      });
      await shot(page, `states-markets-strip-${run.name}-${testInfo.project.name}-${run.lang}${run.theme === "dark" ? "-dark" : ""}`);
      expect(outside, "requests outside the test server").toEqual([]);
    });
  }

  for (const path of ["/", "/en/"]) test(`every state keeps the row's box ${path}`, async ({ browser }, testInfo) => {
    const boxes = {};
    for (const name of Object.keys(CASES)) {
      const page = await browser.newPage({ viewport: testInfo.project.use.viewport });
      await openCase(page, name, path);
      await settle(page);
      boxes[name] = {
        rows: await Promise.all(ROWS.map((k) => box(row(page, k)))),
        card: await box(page.locator(".prices")),
        dd: await box(ddCard(page)),
        zone: await box(ddZone(page)),
        ticker: await box(page.locator(".ticker")),
        page: await box(page.locator("#markets")),
        strip: await box(strip(page)),
      };
      await page.close();
    }
    const ref = boxes.fresh;
    for (const [name, b] of Object.entries(boxes)) {
      ROWS.forEach((k, i) => expect(boxDiff(b.rows[i], ref.rows[i]), `${name} ${k}`).toBe(""));
      expect(boxDiff(b.card, ref.card), `${name} prices card`).toBe("");
      expect(boxDiff(b.dd, ref.dd), `${name} Đu đỉnh card`).toBe("");
      expect(boxDiff(b.zone, ref.zone), `${name} Đu đỉnh zone`).toBe("");
      expect(boxDiff(b.ticker, ref.ticker), `${name} ticker card`).toBe("");
      expect(boxDiff(b.page, ref.page), `${name} markets page`).toBe("");
      expect(boxDiff(b.strip, ref.strip), `${name} strip`).toBe("");
    }
  });

  test("offline: rows keep their values and age by their own limits", async ({ page, context }, testInfo) => {
    await page.clock.install({ time: new Date(NOW) });
    const outside = await openCase(page, "fresh", "/", { at: null });
    await page.clock.runFor(3000);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("prices"));
    const ref = await box(row(page, "usd"));
    const refCards = { prices: await box(page.locator(".prices")), dd: await box(ddCard(page)), ticker: await box(page.locator(".ticker")) };
    await context.setOffline(true);
    await page.route("**/api/**", (route) => route.abort("internetdisconnected"));
    // 6 h 30 min on: USD and gold pass 6 h, petrol (8 days) does not
    await page.clock.fastForward(6.5 * HOUR);
    await page.clock.runFor(20_000);
    await expect(page.locator('[data-qd="offline"]')).toBeVisible();
    await expect(row(page, "usd")).toHaveAttribute("data-state", "stale");
    await expect(row(page, "gold")).toHaveAttribute("data-state", "stale");
    await expect(row(page, "fuel")).toHaveAttribute("data-state", "fresh");
    await expect(stripItem(page, "usd")).toHaveAttribute("data-state", "stale");
    await expect(row(page, "usd").locator(".live__badge")).toBeVisible();
    await expect(row(page, "usd").locator(".prow__val")).toBeVisible();
    expect(boxDiff(await box(row(page, "usd")), ref), "offline box").toBe("");
    expect(boxDiff(await box(page.locator(".prices")), refCards.prices), "offline prices card").toBe("");
    expect(boxDiff(await box(ddCard(page)), refCards.dd), "offline Đu đỉnh card").toBe("");
    expect(boxDiff(await box(page.locator(".ticker")), refCards.ticker), "offline ticker card").toBe("");
    await row(page, "usd").scrollIntoViewIfNeeded();
    await shot(page, `states-markets-offline-${testInfo.project.name}-vi`);
    expect(outside).toEqual([]);
  });
});

test.describe("live", () => {
  test("a new answer updates the rows and the Đu đỉnh card", async ({ page }) => {
    await page.clock.install({ time: new Date(NOW) });
    await openCase(page, "fresh", "/", { at: null });
    await page.clock.runFor(3000);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("prices"));
    // Đu đỉnh starts when its zone is seen (below a phone's first screen)
    await page.locator(".ddc--zone").scrollIntoViewIfNeeded();
    await page.clock.runFor(1000);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("dudinh"));
    const real = await page.evaluate(async () => (await fetch("/api/markets?lang=vi")).json());
    const next = structuredClone(real);
    next.usd.text = { ...next.usd.text, sell: "26.320 ₫", strip: "26.320", up: "▲ 60 ₫" };
    next.dudinh.text = { ...next.dudinh.text, vid: "qdTestVid02", title: "Video mới hơn", age_class: "h24" };
    await page.route("**/api/markets*", (route) => route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(next) }));
    // the next read comes after 300 s; a pointer move keeps idle mode (5 min) away
    await page.clock.runFor(200_000);
    await page.mouse.move(10, 10);
    await page.mouse.move(20, 20);
    await page.clock.runFor(110_000);
    await expect(row(page, "usd").locator('[data-qd-text="sell"]')).toHaveText("26.320 ₫");
    await expect(stripItem(page, "usd").locator('[data-qd-text="strip"]')).toHaveText("26.320");
    await expect(ddCard(page).locator('[data-qd-text="title"]')).toHaveText("Video mới hơn");
    await expect(ddCard(page)).toHaveAttribute("data-age", "h24");
    await expect(ddZone(page).locator(".ddz__new"), "Mới: under 24 hours").toBeVisible();
    await expect(ddCard(page).locator(".ddc__video")).toHaveAttribute("href", "https://www.youtube.com/watch?v=qdTestVid02");
    // the overview's zone follows the same answer
    await expect(ddZone(page).locator('[data-qd-text="title"]')).toHaveText("Video mới hơn");
    await expect(ddZone(page).locator(".ddc__video")).toHaveAttribute("href", "https://www.youtube.com/watch?v=qdTestVid02");
    expect(await page.evaluate(() => localStorage.getItem("qdash:dudinh-seen"))).toBe("qdTestVid02");
  });
});

/** Đu đỉnh starts when its zone comes into view (below a phone's first screen). */
async function ddReady(page) {
  await page.locator(".ddc--zone").scrollIntoViewIfNeeded();
  await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("dudinh"));
}

test.describe("Đu đỉnh pulse (B7)", () => {
  const pulsing = (page) =>
    page.evaluate(() =>
      Array.from(document.querySelectorAll('[data-qd="dudinh"]')).some((n) => n.classList.contains("dd--pulse")),
    );

  test("plays once per new video id, stored in this browser", async ({ page }) => {
    await openCase(page, "fresh");
    await ddReady(page);
    expect(await page.evaluate(() => localStorage.getItem("qdash:dudinh-seen"))).toBe("qdTestVid01");
    expect(await pulsing(page), "pulse on the first sight of the video").toBe(true);
    // a ring animation is set on the markets card's dot, and stops: nothing
    // moves at rest. Read from the style: at 390 px the card is off screen
    // and skipped, so it may have no running animation to list, or keep its
    // ended one listed as finished (a skipped page's style is not updated;
    // with the entrance of 1.1.0, which no longer moves the zone, the
    // scroll above ends nearer the top). (Since 1.1.0 the overview's small
    // card shows the age ring instead, tested below.)
    expect(
      await page.evaluate(() =>
        Array.from(document.querySelectorAll('.dd--pulse:not(.ddc--zone) .dd__dot')).map((d) => getComputedStyle(d, "::after").animationName),
      ),
    ).toContain("qd-dd-pulse");
    await page.waitForFunction(() => document.getAnimations().every((a) => a.animationName !== "qd-dd-pulse" || a.playState === "finished"), null, { timeout: 5000 });
    await page.reload();
    await ddReady(page);
    expect(await pulsing(page), "no pulse for a video already seen").toBe(false);
  });

  test("none with effects off; the id is still remembered", async ({ page }) => {
    await page.addInitScript(() => localStorage.setItem("qdash:effects", "off"));
    await openCase(page, "fresh");
    await ddReady(page);
    expect(await pulsing(page)).toBe(false);
    expect(await page.evaluate(() => document.getAnimations().length)).toBe(0);
    expect(await page.evaluate(() => localStorage.getItem("qdash:dudinh-seen"))).toBe("qdTestVid01");
  });

  // owner 19/12/2026 (R2-L4), changed by owner change 11 (1.1.0): the
  // overview's small card no longer pulses its dot on a new video; its age
  // ring does the work (the "by age" tests below). The new video is still
  // marked, and nothing on the small card runs the dot pulse.
  test("the overview's small card: no dot pulse, the new video still marked", async ({ page }) => {
    const inZone = () =>
      page.evaluate(() =>
        document.getAnimations().filter((a) => a.animationName === "qd-dd-pulse" && a.effect?.target?.closest(".ddc--zone")).length,
      );
    await openCase(page, "fresh");
    await ddReady(page);
    expect(await pulsing(page), "the new video is marked").toBe(true);
    expect(await inZone(), "no dot pulse on the small card").toBe(0);
  });

  test("at rest after 3 s: no animation, glass within budget", async ({ page }) => {
    await openCase(page, "fresh");
    await settle(page);
    await page.waitForTimeout(3000);
    expect(await page.evaluate(() => document.getAnimations().filter((a) => a.playState === "running").length)).toBe(0);
    const glass = await page.evaluate(() =>
      Array.from(document.querySelectorAll("*")).filter((el) => {
        const cs = getComputedStyle(el);
        if (cs.display === "none" || cs.backdropFilter === "none") return false;
        const r = el.getBoundingClientRect();
        return r.width > 0 && r.bottom > 0 && r.top < innerHeight;
      }).length,
    );
    expect(glass).toBeLessThanOrEqual(BUDGETS.glass_per_view);
  });
});

test.describe("ticker (B4) and brokers (B6, in Shortcut since layout v3)", () => {
  test("ticker frames (data saver on: near the viewport only), sandboxed, with their link", async ({ page }) => {
    await page.addInitScript(() => Object.defineProperty(Navigator.prototype, "connection", { get: () => ({ saveData: true }) }));
    const outside = await openCase(page, "fresh");
    await settle(page);
    const embed = page.locator('.ticker [data-qd="embed"]');
    const srcs = (await embed.getAttribute("data-src")).split(" ");
    expect(srcs.map((s) => s.split("#")[0])).toEqual([`${TV}market-overview/?locale=vi_VN`]);
    const settings = settingsOf(srcs[0]);
    expect(settings).toMatchObject({ colorTheme: "light", isTransparent: true, locale: "vi_VN" });
    expect(settings.tabs[0].symbols.map((x) => x.s)).toEqual(["OANDA:XAUUSD", "TVC:USOIL", "CAPITALCOM:DXY", "BITSTAMP:BTCUSD"]);
    // the frames come only near the viewport (embed.js: 300 px margin)
    const far = await embed.evaluate((el) => el.getBoundingClientRect().top > innerHeight + 320);
    if (far) expect(await embed.locator("iframe").count(), "no frame far below the viewport").toBe(0);
    const open = embed.getByRole("link");
    await expect(open).toHaveAttribute("href", "https://www.tradingview.com/");
    await embed.scrollIntoViewIfNeeded();
    await expect(embed).toHaveAttribute("data-state", "ready");
    const frames = embed.locator("iframe");
    await expect(frames).toHaveCount(1);
    for (const [i, frame] of (await frames.all()).entries()) {
      await expect(frame).toHaveAttribute("sandbox", SANDBOX);
      await expect(frame).toHaveAttribute("src", srcs[i]);
      await expect(frame).toHaveAttribute("title", (await embed.getAttribute("data-title")) || "");
      // TradingView sees the page as the frame's ancestor (1.1.0's opaque origin made it refuse)
      expect(await frame.evaluate((f) => f.referrerPolicy)).toBe("strict-origin-when-cross-origin");
    }
    expect(outside).toEqual([]);
  });

  test("the frames follow the theme: their address, TradingView's origin, a reload only on a real change", async ({ page }) => {
    const outside = await openCase(page, "fresh", "/en/", { theme: "dark" });
    await settle(page);
    const embed = page.locator('.ticker [data-qd="embed"]');
    const light = (await embed.getAttribute("data-src")).split(" ");
    const dark = (await embed.getAttribute("data-src-dark")).split(" ");
    expect(light.map((s) => s.split("#")[0])).toEqual([`${TV}market-overview/?locale=en`]);
    expect(dark.map((s) => settingsOf(s))).toMatchObject([{ colorTheme: "dark", locale: "en" }]);
    await embed.scrollIntoViewIfNeeded();
    await expect(embed).toHaveAttribute("data-state", "ready");
    const frames = embed.locator("iframe");
    await expect(frames).toHaveCount(1);
    for (const [i, frame] of (await frames.all()).entries()) await expect(frame).toHaveAttribute("src", dark[i]);
    // TradingView's own origin, which cannot reach the page; the frame
    // element keeps the light scheme, so a page that declares none is
    // painted on a transparent canvas
    const f = await (await frames.first().elementHandle()).contentFrame();
    await f.waitForLoadState();
    const got = await f.evaluate(() => {
      let reach = true;
      try {
        void parent.document.title;
      } catch {
        reach = false;
      }
      return { origin, reach };
    });
    expect(got).toEqual({ origin: TV_ORIGIN, reach: false });
    expect(await frames.first().evaluate((el) => getComputedStyle(el).colorScheme)).toBe("light only");
    // a switch to light loads the frame again with the new theme
    const loads = [];
    page.on("request", (r) => r.url().startsWith(TV) && loads.push(r.url()));
    const step = page.locator('.hdr [data-theme-set="light"]');
    if (await step.isVisible()) {
      await step.click();
    } else {
      await page.evaluate(() => (document.documentElement.dataset.theme = "light"));
    }
    for (const [i, frame] of (await frames.all()).entries()) await expect(frame).toHaveAttribute("src", light[i]);
    await expect(embed).toHaveAttribute("data-state", "ready");
    // the same theme again: no reload
    await page.evaluate(() => (document.documentElement.dataset.theme = "light"));
    await nextFrames(page);
    expect(loads.length, `one reload: ${loads.join(", ")}`).toBe(1);
    // the box is the theme's own surface (no dark panel in the light theme)
    const { panel } = await embed.evaluate(srgbOf, { panel: [null, "backgroundColor"] });
    expect(luma(panel), "light panel").toBeGreaterThan(0.5);
    expect(outside).toEqual([]);
  });

  test("a frame that never loads: message, link and Thử lại", async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "the embed kit runs at both widths in kit.spec; once here");
    test.setTimeout(60_000);
    await openCase(page, "fresh", "/", { holdFrame: true });
    await settle(page);
    const embed = page.locator('.ticker [data-qd="embed"]');
    const ref = await box(embed);
    await embed.scrollIntoViewIfNeeded();
    await expect(embed).toHaveAttribute("data-state", "error", { timeout: 20_000 });
    await expect(embed.getByRole("button")).toBeVisible();
    await expect(embed.getByRole("link")).toBeVisible();
    expect(boxDiff(await box(embed), ref)).toBe("");
  });

  test("brokers: contract hosts, an embedded logo and the name each, nothing off the origin", async ({ page }) => {
    const outside = await openCase(page, "fresh");
    await settle(page);
    // the markets page has no brokers card any more (owner 18/12/2026)
    await expect(page.locator("#markets .brokers, #markets .links")).toHaveCount(0);
    const links = page.locator("#sc-brokers a");
    expect(await links.count()).toBeGreaterThan(0);
    for (const a of await links.all()) {
      const url = new URL(await a.getAttribute("href"));
      expect(BROKER_HOSTS).toContain(url.host);
      const img = a.locator("img");
      await expect(img).toHaveCount(1);
      expect(new URL(await img.getAttribute("src"), page.url()).origin).toBe(new URL(page.url()).origin);
      await expect(a.locator(".tile__name")).not.toBeEmpty();
      const b = await a.boundingBox();
      expect(Math.min(b.width, b.height), "target size").toBeGreaterThanOrEqual(44);
    }
    await page.locator("#sc-brokers").scrollIntoViewIfNeeded();
    await page.waitForLoadState("networkidle");
    expect(outside).toEqual([]);
  });
});

test.describe("the markets page (R2-15)", () => {
  // the contrast helper hides the text with a style tag (the page's CSP would refuse it)
  test.use({ bypassCSP: true });
  /** Relative luminance of an `rgb(...)` colour. */
  const lum = (css) => {
    const [r, g, b] = css.match(/[\d.]+/g).slice(0, 3).map((v) => {
      const c = Number(v) / 255;
      return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };

  for (const theme of ["light", "dark"]) test(`key numbers, symbols, the drawn Đu đỉnh panel, the ticker box ${theme}`, async ({ page }, testInfo) => {
    const outside = await openCase(page, "fresh", "/", { theme, holdFrame: true });
    await settle(page);
    await page.locator("#markets").scrollIntoViewIfNeeded();
    await nextFrames(page);
    const wide = testInfo.project.name === "1440";
    for (const k of ROWS) {
      // the value large, the line of the source small
      const f = await row(page, k).evaluate((r) => ({
        v: parseFloat(getComputedStyle(r.querySelector(".prow__v")).fontSize),
        src: parseFloat(getComputedStyle(r.querySelector(".prow__sub")).fontSize),
      }));
      // one step of the type scale each (1.11.0): 24 px wide, beside the
      // 30-day line, 19 px on a phone, where the next step up wraps the names
      expect(f.v, `${k} value size`).toBeGreaterThanOrEqual(wide ? 24 : 19);
      expect(f.src, `${k} source size`).toBeLessThanOrEqual(13.5);
      expect(f.v / f.src, `${k} value against source`).toBeGreaterThanOrEqual(wide ? 1.8 : 1.45);
      // the strip and the card draw a row's symbol the same way
      const chip = (loc) => loc.evaluate((el) => [getComputedStyle(el).backgroundColor, getComputedStyle(el).color]);
      expect(await chip(row(page, k).locator(".prow__pi")), `${k} symbol`).toEqual(await chip(stripItem(page, k).locator(".pstrip__sym")));
    }
    // the video panel is drawn (a chart of gradients, no image) and dark
    for (const dd of [ddCard(page), ddZone(page)]) {
      const art = await dd.locator(".ddc__play").evaluate((el) => {
        const cs = getComputedStyle(el);
        return { bg: cs.backgroundImage, w: el.getBoundingClientRect().width };
      });
      expect(art.bg).not.toContain("url(");
      expect((art.bg.match(/linear-gradient/g) || []).length, "drawn candles").toBeGreaterThanOrEqual(20);
      const base = art.bg.match(/linear-gradient\(135deg, (rgb\([^)]*\))/);
      expect(lum(base[1]), "dark panel").toBeLessThan(0.05);
    }
    // the compact card (1.11.0): the panel beside the title, level with it,
    // and no empty band
    const band = await ddCard(page).evaluate((card) => {
      const r = (s) => card.querySelector(s).getBoundingClientRect();
      const body = r(".ddc__body");
      const play = r(".ddc__play");
      const value = r(".ddc__value");
      const words = card.querySelector(".ddc__latest");
      return {
        card: card.getBoundingClientRect().height,
        title: value.left - play.right,
        spare: body.height - Math.max(play.height, value.height),
        whole: words.scrollWidth <= words.clientWidth + 1 && words.scrollHeight <= words.clientHeight + 1,
      };
    });
    expect(band.card, "a compact card").toBeLessThanOrEqual(190);
    expect(band.title, "title beside the panel").toBeGreaterThanOrEqual(8);
    expect(band.spare, "no empty band").toBeLessThanOrEqual(2);
    expect(band.whole, "the age and the note whole").toBe(true);
    // the ticker box before its frame is in: the theme's own surface (R2-25f m6;
    // the dark panel comes with the loaded frame, data-state ready)
    const tick = await page.locator('.ticker [data-qd="embed"]').evaluate((el) => ({ bg: getComputedStyle(el).backgroundColor, state: el.dataset.state }));
    expect(tick.state, "frame held").not.toBe("ready");
    if (theme === "light") expect(lum(tick.bg), "ticker placeholder is light").toBeGreaterThan(0.5);
    else expect(lum(tick.bg), "ticker placeholder is dark").toBeLessThan(0.1);
    expect(await contrast(page), "rendered contrast").toEqual([]);
    await page.locator("#markets").scrollIntoViewIfNeeded();
    await nextFrames(page);
    await shot(page, `markets-page-${testInfo.project.name}-${theme}`);
    expect(outside).toEqual([]);
  });

  test("the page fits its snapport from 1360 × 820 to 2560 × 1440", async ({ browser }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "the pager runs on wide screens");
    for (const name of ["fresh", "loading"]) for (const path of ["/", "/en/"]) {
      const page = await browser.newPage({ viewport: testInfo.project.use.viewport });
      await openCase(page, name, path);
      await settle(page);
      for (const [width, height] of [[1360, 820], [1440, 900], [1920, 1080], [2560, 1440]]) {
        await page.setViewportSize({ width, height });
        await page.locator("#markets").scrollIntoViewIfNeeded();
        await nextFrames(page);
        // layout boxes (offsets): the cards' entrance, a short rise, moves
        // their client boxes while it runs
        const fit = await page.evaluate(() => {
          const pg = document.getElementById("markets");
          const hdr = parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--hdr-h")) || 0;
          const grid = pg.querySelector(".pg__grid");
          let top = 0;
          for (let e = grid; e && e !== pg; e = e.offsetParent) top += e.offsetTop;
          return { page: pg.offsetHeight, snapport: innerHeight - hdr, room: pg.offsetHeight - (top + grid.offsetHeight), top, grid: grid.offsetHeight };
        });
        const at = `${name} ${path} ${width}×${height}`;
        expect(Math.abs(fit.page - fit.snapport), `${at}: page = snapport`).toBeLessThanOrEqual(1);
        expect(fit.room, `${at}: cards inside the page (grid ${fit.top} + ${fit.grid})`).toBeGreaterThanOrEqual(16);
      }
      await page.close();
    }
  });
});

test.describe("the markets page layout (R2-M2, owner 19/12/2026)", () => {
  /** The three cards' boxes in page coordinates, and the frame's. */
  const layout = (page) =>
    page.evaluate(() => {
      const r = (el) => {
        const b = el.getBoundingClientRect();
        return { x: b.x, y: b.y + scrollY, w: b.width, h: b.height, right: b.right, bottom: b.bottom + scrollY };
      };
      const q = (s) => document.querySelector(s);
      return {
        dd: r(q(".ddc:not(.ddc--zone)")),
        prices: r(q(".prices")),
        ticker: r(q(".ticker")),
        embed: r(q(".ticker .embed")),
        // the frames, top to bottom, as one box (the chart over the ticker row)
        frame: (() => {
          const all = [...document.querySelectorAll(".ticker .embed__frame")].map(r);
          if (!all.length) return null;
          return { y: all[0].y, h: all.at(-1).bottom - all[0].y, bottom: all.at(-1).bottom, n: all.length };
        })(),
        grid: r(q(".pg__grid--markets")),
      };
    });

  test("left column the prices over Đu đỉnh, right column the ticker; one column below 900 px", async ({ browser }, testInfo) => {
    const phone = testInfo.project.name !== "1440";
    const sizes = phone ? [[390, 844]] : [[960, 800], [1024, 768], [1360, 820], [1440, 900], [1920, 1080]];
    for (const path of ["/", "/en/"]) {
      const page = await browser.newPage({ viewport: testInfo.project.use.viewport });
      await openCase(page, "fresh", path);
      await settle(page);
      for (const [width, height] of sizes) {
        await page.setViewportSize({ width, height });
        const embed = page.locator('.ticker [data-qd="embed"]');
        await embed.scrollIntoViewIfNeeded();
        await expect(embed).toHaveAttribute("data-state", "ready");
        await nextFrames(page);
        const l = await layout(page);
        const at = `${path} ${width}×${height}`;
        if (width < 900) {
          // phone order: prices, Đu đỉnh, ticker, one column
          expect(Math.abs(l.prices.x - l.dd.x), `${at}: same column`).toBeLessThanOrEqual(1);
          expect(Math.abs(l.ticker.x - l.dd.x), `${at}: same column`).toBeLessThanOrEqual(1);
          expect(l.dd.y, `${at}: Đu đỉnh under the prices`).toBeGreaterThanOrEqual(l.prices.bottom);
          expect(l.ticker.y, `${at}: ticker under Đu đỉnh`).toBeGreaterThanOrEqual(l.dd.bottom);
        } else {
          expect(Math.abs(l.prices.x - l.dd.x), `${at}: left column`).toBeLessThanOrEqual(1);
          expect(Math.abs(l.prices.w - l.dd.w), `${at}: left column width`).toBeLessThanOrEqual(1);
          expect(l.dd.y, `${at}: Đu đỉnh under the prices`).toBeGreaterThanOrEqual(l.prices.bottom + 8);
          // the gap grows with the window (owner, 28/12/2026)
          expect(l.dd.y - l.prices.bottom, `${at}: gap`).toBeLessThanOrEqual(32);
          expect(l.ticker.x, `${at}: ticker right of both`).toBeGreaterThanOrEqual(l.dd.right + 12);
          expect(Math.abs(l.ticker.y - l.prices.y), `${at}: ticker level with the top`).toBeLessThanOrEqual(1);
          if (width >= 1024) {
            // owner, 21/12/2026 20:30 VN (1.1.0): two equal columns
            const share = l.ticker.w / (l.ticker.w + l.dd.w);
            expect(Math.abs(share - 0.5), `${at}: world prices take half (${share.toFixed(3)})`).toBeLessThanOrEqual(0.02);
          } else {
            expect(l.ticker.w, `${at}: a narrow column`).toBeLessThanOrEqual(445);
            expect(l.ticker.w, `${at}: a usable column`).toBeGreaterThanOrEqual(300);
          }
          expect(l.ticker.right, `${at}: ticker inside the page`).toBeLessThanOrEqual(width - 12);
          expect(l.ticker.bottom, `${at}: ticker no lower than the left column`).toBeLessThanOrEqual(l.dd.bottom + 1);
        }
        // the chart and the four symbols fit: one frame of at least 420 px
        expect(l.frame.n, `${at}: one frame`).toBe(1);
        expect(l.frame.h, `${at}: frame height`).toBeGreaterThanOrEqual(420);
        expect(l.frame.bottom, `${at}: frame inside the panel`).toBeLessThanOrEqual(l.embed.bottom);
      }
      await page.close();
    }
  });

  test("a ready frame hides the loading words; the TradingView link sits under it", async ({ page }, testInfo) => {
    await openCase(page, "fresh");
    await settle(page);
    const embed = page.locator('.ticker [data-qd="embed"]');
    await embed.scrollIntoViewIfNeeded();
    await expect(embed).toHaveAttribute("data-state", "ready");
    await nextFrames(page);
    await expect(embed.locator(".embed__msg")).toBeHidden();
    const link = embed.getByRole("link");
    await expect(link).toBeVisible();
    const b = await embed.evaluate((el) => ({
      frame: [...el.querySelectorAll(".embed__frame")].at(-1).getBoundingClientRect().bottom,
      link: el.querySelector(".embed__ph .lnk").getBoundingClientRect(),
      box: el.getBoundingClientRect(),
    }));
    expect(b.link.top, "link under the frame").toBeGreaterThanOrEqual(b.frame - 1);
    expect(b.link.bottom, "link inside the panel").toBeLessThanOrEqual(b.box.bottom);
    expect(b.link.height, "target height").toBeGreaterThanOrEqual(24);
    await shot(page, `markets-ticker-ready-${testInfo.project.name}`, { locator: page.locator(".ticker") });
  });
});

test("about boxes of the group open by keyboard (A16)", async ({ page }) => {
  await openCase(page, "fresh");
  await settle(page);
  for (const id of ["about-prices", "about-dudinh-card", "about-ticker"]) {
    const button = page.locator(`[popovertarget="${id}"]`);
    await button.scrollIntoViewIfNeeded();
    await button.focus();
    await page.keyboard.press("Enter");
    await expect(page.locator(`#${id}`)).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.locator(`#${id}`)).toBeHidden();
  }
  // the owner's whole sentence (the config's `about`) is in the about box;
  // the card says "for reference only" (1.11.0)
  await expect(page.locator("#about-dudinh-card")).toContainText("Video mới nhất của kênh. Chỉ để tham khảo.");
  await expect(ddCard(page).locator(".ddc__latest")).toContainText("chỉ để tham khảo");
});

test.describe("the rows of the prices card (1.11.0)", () => {
  test("a 30-day line and the percent since its first day; the whole row opens the large chart", async ({ page }, testInfo) => {
    const outside = await openCase(page, "fresh");
    await settle(page);
    await page.locator(".prices").scrollIntoViewIfNeeded();
    const api = await page.evaluate(async () => (await fetch("/api/markets?lang=vi")).json());
    for (const k of ROWS) {
      const r = row(page, k);
      const t = api[k].text;
      await expect(r.locator(".prow__sp polyline"), `${k} line`).toHaveCount(1);
      // one direction at a time, in words with a sign, and the line's first day
      const shown = [t.t_up, t.t_down, t.t_flat].filter(Boolean);
      expect(shown, `${k} direction`).toHaveLength(1);
      expect(shown[0]).toMatch(t.t_flat ? /^Không đổi$/ : /^[▲▼] \d+(,\d)?%$/);
      await expect(r.locator(".prow__tr .chg:not(:empty)")).toHaveText(shown[0]);
      await expect(r.locator('[data-qd-text="t_basis"]')).toHaveText(/^từ \d{1,2}\/\d{1,2}$/);
      // the whole row is the target: a press on the line, far from the value
      const box = page.locator(`#ph-${k}`);
      await expect(box).toBeHidden();
      const b = await r.boundingBox();
      await page.mouse.click(b.x + 18, b.y + b.height / 2);
      await expect(box).toBeVisible();
      await expect(box.locator("h3")).not.toBeEmpty();
      await expect(box.locator(".ph__svg .ph__line")).toBeVisible();
      await expect(box.locator(".ph__day")).toContainText([t.up, t.down, t.flat].find(Boolean));
      await expect(box.locator(".ph__src a")).toBeVisible();
      await expect(box.locator(".ph__src .live__age")).toContainText("trước");
      if (k === "gold") await shot(page, `markets-chart-${testInfo.project.name}-vi`);
      await page.keyboard.press("Escape");
      await expect(box).toBeHidden();
      // and by keyboard
      await r.locator(".prow__val").focus();
      await page.keyboard.press("Enter");
      await expect(box).toBeVisible();
      await page.keyboard.press("Escape");
    }
    expect(outside).toEqual([]);
  });

  test("the names, the lines and the values keep clear of each other from 320 to 2560 px", async ({ browser }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "sets its own windows, once");
    test.setTimeout(90_000);
    for (const path of ["/", "/en/"]) {
      const page = await browser.newPage();
      await openCase(page, "fresh", path);
      for (const big of ["off", "on"]) for (const width of [320, 390, 480, 760, 900, 1000, 1024, 1200, 1280, 1366, 1440, 1920, 2560]) {
        await page.setViewportSize({ width, height: 900 });
        await page.evaluate((v) => (document.documentElement.dataset.big = v), big);
        await page.locator(".prices").scrollIntoViewIfNeeded();
        await nextFrames(page);
        const bad = await page.evaluate(() => {
          const out = [];
          const card = document.querySelector(".prices").getBoundingClientRect();
          const text = (el) => {
            const g = document.createRange();
            g.selectNodeContents(el);
            return g.getBoundingClientRect();
          };
          const hit = (a, b) => a.width && b.width && Math.min(a.right, b.right) - Math.max(a.left, b.left) > 1 && Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > 4;
          for (const r of document.querySelectorAll(".prow")) {
            const clip = r.querySelector(".prow__name").getBoundingClientRect();
            const name = text(r.querySelector(".prow__name"));
            // (the dot before its first word is clipped off: see markets.css)
            const sub = text(r.querySelector(".prow__sub"));
            const lead = parseFloat(getComputedStyle(r.querySelector(".prow__sub")).fontSize);
            const parts = {
              name: new DOMRect(name.x, name.y, Math.min(name.right, clip.right) - name.x, name.height),
              sub: new DOMRect(sub.x + lead, sub.y, sub.width - lead, sub.height),
              line: r.querySelector(".prow__sp").getBoundingClientRect(),
              value: text(r.querySelector(".prow__n")),
              trend: text(r.querySelector(".prow__tr")),
            };
            const keys = Object.keys(parts);
            keys.forEach((a, i) => keys.slice(i + 1).forEach((b) => hit(parts[a], parts[b]) && out.push(`${r.dataset.k}: ${a} over ${b}`)));
            for (const k of keys) if (parts[k].right > card.right - 8 || parts[k].left < card.left + 8) out.push(`${r.dataset.k}: ${k} outside the card`);
          }
          return out;
        });
        expect(bad, `${path} ${width} px, Chữ to ${big}`).toEqual([]);
      }
      await page.close();
    }
  });
});

// One of the two may fail to read while the other goes on: the card's age
// line then says both ages, and a part without words leaves no comma.
test.describe("the age line of the prices card (1.11.0)", () => {
  const H = (h) => new Date(Date.parse(NOW) - h * HOUR).toISOString().replace(".000Z", "Z");
  const aged = (ages) => (json) => {
    for (const [k, h] of Object.entries(ages)) {
      if (h === null) json.value[k] = null;
      else json.value[k].fetched_at = H(h);
    }
  };
  const MIXES = [
    ["both read", { usd: 1, gold: 1, fuel: 2 }, ["Cập nhật 1 giờ trước, xăng 2 giờ trước", "Updated 1 hour ago, petrol 2 hours ago"]],
    ["gold not read for 5 hours", { usd: 1, gold: 5, fuel: 2 }, ["Cập nhật 1 giờ trước, vàng 5 giờ trước, xăng 2 giờ trước", "Updated 1 hour ago, gold 5 hours ago, petrol 2 hours ago"]],
    ["USD stale: its row says it", { usd: 8, gold: 1, fuel: 2 }, ["Vàng 1 giờ trước, xăng 2 giờ trước", "Gold 1 hour ago, petrol 2 hours ago"]],
    ["both stale", { usd: 8, gold: 8, fuel: 2 }, ["Xăng 2 giờ trước", "Petrol 2 hours ago"]],
    ["no USD", { usd: null, gold: 1, fuel: 2 }, ["Vàng 1 giờ trước, xăng 2 giờ trước", "Gold 1 hour ago, petrol 2 hours ago"]],
  ];
  /** The line as it reads: the parts on the page with the commas of the style. */
  const line = (page) =>
    page.locator(".prices__foot > :first-child").evaluate((foot) =>
      [...foot.querySelectorAll(".prices__ago")]
        .filter((x) => getComputedStyle(x).display !== "none")
        .map((x) => {
          const before = getComputedStyle(x, "::before").content;
          const age = x.querySelector(".live__age");
          const upper = getComputedStyle(age, "::first-letter").textTransform === "uppercase";
          const words = age.textContent;
          return (before === "none" ? "" : before.slice(1, -1)) + (upper ? words.charAt(0).toUpperCase() + words.slice(1) : words);
        })
        .join(""),
    );
  for (const [name, ages, [vi, en]] of MIXES) {
    test(name, async ({ browser }, testInfo) => {
      test.skip(testInfo.project.name !== "1440", "words, once");
      const q = await startQdash({ seed: "fresh", held: { "cache/markets.json": aged(ages) } });
      try {
        for (const javaScriptEnabled of [false, true]) {
          for (const [path, want] of [["/", vi], ["/en/", en]]) {
            const page = await browser.newPage({ javaScriptEnabled });
            await open(page, new URL(path, q.base).href, javaScriptEnabled ? {} : { at: null });
            if (javaScriptEnabled) await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("prices"));
            expect(await line(page), `${path} ${javaScriptEnabled ? "live" : "as the server wrote it"}`).toBe(want);
            await page.close();
          }
        }
      } finally {
        await q.stop();
      }
    });
  }

  test("the badge of a stale row is whole", async ({ page }) => {
    await openCase(page, "stale");
    await settle(page);
    for (const k of ["usd", "gold"]) {
      const cut = await row(page, k).locator(".prow__sub").evaluate((sub) => {
        const clip = parseFloat(getComputedStyle(sub).clipPath.match(/([\d.]+)px\)$/)[1]);
        return sub.getBoundingClientRect().left + clip - sub.querySelector(".live__badge").getBoundingClientRect().left;
      });
      expect(cut, `${k}: px of the badge under the clipped edge`).toBeLessThanOrEqual(0.5);
    }
  });
});

test.describe("the clear layer over a loaded frame (1.11.0)", () => {
  const ready = async (page) => {
    await openCase(page, "fresh");
    await settle(page);
    const embed = page.locator('.ticker [data-qd="embed"]');
    await embed.scrollIntoViewIfNeeded();
    await expect(embed).toHaveAttribute("data-state", "ready");
    await nextFrames(page);
    return embed;
  };
  /** What a press or the wheel at the middle of the frame would reach. */
  const top = (embed) =>
    embed.evaluate((el) => {
      const b = el.querySelector(".embed__frame").getBoundingClientRect();
      return document.elementFromPoint(b.x + b.width / 2, b.y + b.height / 2).closest(".embed__veil, .embed__frame").className;
    });

  test("the wheel reaches the page until a press; leaving the frame brings the layer back", async ({ page }, testInfo) => {
    const embed = await ready(page);
    const veil = embed.locator(".embed__veil");
    await expect(veil).toBeVisible();
    expect(await top(embed)).toBe("embed__veil");
    // Tab goes straight to the frame: the layer is nothing to reach
    await expect(veil).toHaveAttribute("aria-hidden", "true");
    expect(await veil.evaluate((v) => v.tabIndex)).toBe(-1);
    const b = await embed.boundingBox();
    if (testInfo.project.name === "1440") {
      const at = await page.evaluate(() => scrollY);
      await page.mouse.move(b.x + b.width / 2, b.y + 120);
      await expect(embed.locator(".embed__hint")).toHaveCSS("opacity", "1");
      await page.mouse.wheel(0, 300);
      await expect.poll(() => page.evaluate(() => scrollY), { message: "the wheel turns the page" }).not.toBe(at);
      await embed.scrollIntoViewIfNeeded();
      await page.waitForTimeout(900);
    }
    const c = await embed.boundingBox();
    if (testInfo.project.name === "1440") await page.mouse.click(c.x + c.width / 2, c.y + 120);
    else await page.touchscreen.tap(c.x + c.width / 2, c.y + 120);
    await expect(veil).toBeHidden();
    expect(await top(embed), "the frame has the pointer").toBe("embed__frame");
    // a pointer leaves the frame; a finger leaves it with the page
    if (testInfo.project.name === "1440") await page.mouse.move(c.x - 60, c.y + 60, { steps: 4 });
    else await page.evaluate(() => scrollTo({ top: 0, behavior: "instant" }));
    await expect(veil, "the layer is back").toBeVisible();
  });

  test("the link under the frame stays free of the layer", async ({ page }) => {
    const embed = await ready(page);
    const link = embed.getByRole("link");
    const b = await link.boundingBox();
    expect(await page.evaluate(([x, y]) => !!document.elementFromPoint(x, y)?.closest("a.lnk"), [b.x + b.width / 2, b.y + b.height / 2])).toBe(true);
  });
});

test("both languages name every row", async ({ page }) => {
  for (const p of PAGES) {
    await openCase(page, "fresh", p.path);
    await settle(page);
    const api = await page.evaluate(async (lang) => (await fetch(`/api/markets?lang=${lang}`)).json(), p.lang);
    for (const k of ROWS) await expect(row(page, k).locator('[data-qd-text="sell"]')).toHaveText(api[k].text.sell);
    await expect(ddCard(page).locator('[data-qd-text="latest"]')).toHaveText(api.dudinh.text.latest);
  }
});

/**
 * Owner change 11 of 21/12/2026: the overview's Đu đỉnh card is marked by the
 * video's age (seeded video published 01:30 UTC; the server's clock moved):
 * h12 a 2 px red-orange ring with a glow that pulses twice and stops, and a
 * red "Mới"; h24 a 2 px orange ring and "Mới"; h48 a 1 px amber edge; h72
 * only a small dot by the name; older nothing. The card's box never changes;
 * the ring holds 3:1 against the page, the label 4.5:1.
 */
test.describe("Đu đỉnh zone by age (owner change 11)", () => {
  const AGES = [
    { age: "h12", at: NOW, ring: 2, label: true, mark: false },
    { age: "h24", at: later(12.5 * HOUR), ring: 2, label: true, mark: false },
    { age: "h48", at: later(30 * HOUR), ring: 1, label: false, mark: false },
    { age: "h72", at: later(54 * HOUR), ring: 0, label: false, mark: true },
    { age: "older", at: later(96 * HOUR), ring: 0, label: false, mark: false },
  ];
  const ratio = (a, b) => {
    const [x, y] = [luma(a), luma(b)].sort((p, q) => p - q);
    return (y + 0.05) / (x + 0.05);
  };
  /** An `rgb()`/`rgba()` over an opaque `rgb()`. */
  const over = (top, base) => {
    const t = top.match(/[\d.]+/g).map(Number);
    const b = base.match(/[\d.]+/g).map(Number);
    const a = t.length > 3 ? t[3] : 1;
    return `rgb(${[0, 1, 2].map((i) => Math.round(t[i] * a + b[i] * (1 - a))).join(", ")})`;
  };
  const started = [];
  test.afterAll(async () => {
    for (const s of started) await s.stop();
  });

  for (const theme of ["light", "dark"]) test(`ring, label and dot per age class, ${theme}`, async ({ page }) => {
    test.setTimeout(90_000);
    let ref = null;
    for (const c of AGES) {
      const q = await startQdash({ seed: "fresh", now: c.at, config: TICKER });
      started.push(q);
      // leave the last server's page first: its late requests are not this one's
      await page.goto("about:blank");
      const outside = await guardOrigin(page, new URL(q.base).origin);
      await open(page, new URL("/", q.base).href, { theme, at: c.at });
      await settle(page);
      const zone = ddZone(page);
      await expect(zone, c.age).toHaveAttribute("data-age", c.age);
      const colors = await zone.evaluate(srgbOf, {
        ringColor: [null, "outlineColor"],
        card: [null, "backgroundColor"],
        labelInk: [".ddz__new", "color"],
        labelBg: [".ddz__new", "backgroundColor"],
      });
      const got = await zone.evaluate((el) => {
        const cs = getComputedStyle(el);
        const label = el.querySelector(".ddz__new");
        const mark = el.querySelector(".ddz__mark");
        const r = el.getBoundingClientRect();
        return {
          ring: cs.outlineStyle === "none" ? 0 : parseFloat(cs.outlineWidth),
          label: label.checkVisibility() && label.getBoundingClientRect().width > 0,
          mark: mark.checkVisibility() && mark.getBoundingClientRect().width > 0,
          box: { w: r.width, h: r.height },
          running: document.getAnimations().filter((a) => a.animationName === "qd-ddz-glow" && a.playState === "running").length,
        };
      });
      Object.assign(got, colors);
      expect(got.ring, `${c.age} ring width`).toBe(c.ring);
      expect(got.label, `${c.age} "Mới"`).toBe(c.label);
      expect(got.mark, `${c.age} dot by the name`).toBe(c.mark);
      expect(got.running, `${c.age}: nothing runs at rest`).toBe(0);
      // the page around the card: the theme's canvas (tokens.css --canvas)
      const canvas = theme === "light" ? "rgb(238, 246, 242)" : "rgb(7, 10, 9)";
      if (c.ring) expect(ratio(got.ringColor, canvas), `${c.age} ring against the page`).toBeGreaterThanOrEqual(3);
      // the label on its pill, on the card's fill over the canvas
      if (c.label) expect(ratio(got.labelInk, over(got.labelBg, over(got.card, canvas))), `${c.age} label text`).toBeGreaterThanOrEqual(4.5);
      // the card never grows
      if (!ref) ref = got.box;
      expect(Math.abs(got.box.w - ref.w), `${c.age} width`).toBeLessThanOrEqual(1);
      expect(Math.abs(got.box.h - ref.h), `${c.age} height`).toBeLessThanOrEqual(1);
      expect(outside).toEqual([]);
      await page.unrouteAll({ behavior: "ignoreErrors" });
    }
  });

  test("h12 pulses twice as the page opens, then stays still; never with effects off", async ({ page }) => {
    const q = await startQdash({ seed: "fresh", config: TICKER });
    started.push(q);
    await open(page, new URL("/", q.base).href, { theme: "light" });
    const glow = (p) =>
      ddZone(p).evaluate((el) => {
        const a = getComputedStyle(el, "::after");
        return { name: a.animationName, count: a.animationIterationCount, opacity: a.opacity };
      });
    const first = await glow(page);
    expect({ name: first.name, count: first.count }).toEqual({ name: "qd-ddz-glow", count: "2" });
    await page.waitForFunction(() => !document.getAnimations().some((x) => x.animationName === "qd-ddz-glow" && x.playState === "running"), null, { timeout: 5000 });
    // then still: the glow layer rests unseen, the ring stays
    expect((await glow(page)).opacity, "the glow at rest").toBe("0");
    // effects off: no pulse at all
    const off2 = await page.context().newPage();
    await off2.addInitScript(() => localStorage.setItem("qdash:effects", "off"));
    await open(off2, new URL("/", q.base).href, { theme: "light" });
    await settle(off2);
    expect(await off2.evaluate(() => document.getAnimations().filter((x) => x.animationName === "qd-ddz-glow").length)).toBe(0);
    expect((await glow(off2)).name).toBe("none");
    await expect(ddZone(off2)).toHaveCSS("outline-width", "2px");
    await off2.close();
  });
});
