// The markets page (R1-12; layout v3, owner 18/12/2026; contract B4, B6,
// B7, B8, B8a; R1-PLAN § 5): the price strip on the overview (three equal
// centred cells, a symbol and a change arrow each, ≤ 52 px, inside
// 1440 × 900, directly under the Today card at 390), one state per price
// row (fresh, loading, stale, error, empty, offline) with the same box in
// each, "—" and the source link on an expired row, the money format, the
// Đu đỉnh card (markets page) and zone (overview) with the warning and one
// pulse per new video id (none with effects off), the ticker frame only
// near the viewport, the brokers' links in the Shortcut zone, no image or
// request off the origin. Private servers with seeded data and a moved
// clock; words come from the island and the rendered page, not from here.

import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { measureView, describe as say } from "../lib/contrast.mjs";
import { BUDGETS, NOW, PAGES } from "../lib/fixture.mjs";
import { island, nextFrames, open, settle, shot } from "../lib/page.mjs";
import { startQdash } from "../lib/seed.mjs";
import { box, boxDiff, fill, guardOrigin } from "../lib/states.mjs";

const require = createRequire(import.meta.url);
const AXE = require.resolve("axe-core/axe.min.js");
const FRAME = "https://feeds.qhome.cloud/tradingview-ticker-lite.html";
const SANDBOX = "allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox";
const BLANK = { status: 200, contentType: "text/html", body: "<!doctype html><title>ticker</title><p>ticker" };
const TICKER = `[[embeds]]
id = "ticker"
title = { vi = "Giá thế giới", en = "World prices" }
src = "${FRAME}"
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

/** Opens `path` on the private server of `name`; the ticker frame is answered locally. */
async function openCase(page, name, path = "/", opts = {}) {
  const q = await server(name);
  const outside = await guardOrigin(page, new URL(q.base).origin);
  await page.route(FRAME, (route) => (opts.holdFrame ? undefined : route.fulfill(BLANK)));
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
  for (const scope of [".ddc--zone", ".ddc:not(.ddc--zone)", ".prices", "#sc-brokers"]) {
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
    expect(b.height, "strip height").toBeLessThanOrEqual(52);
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
        return { shown: cs.display !== "none", color: cs.backgroundColor, clip: cs.clipPath };
      });
      expect(arrow.shown, `${k} arrow`).toBe(want !== null);
      if (want === "up" || want === "down") {
        const token = await page.evaluate((v) => {
          const probe = document.createElement("i");
          probe.style.setProperty("color", `var(--${v})`);
          document.body.append(probe);
          const c = getComputedStyle(probe).color;
          probe.remove();
          return c;
        }, want);
        expect(arrow.color, `${k} ${want} colour`).toBe(token);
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
        const link = r.locator(".prow__src a");
        if (state === "pending") {
          await expect(r).toHaveAttribute("aria-busy", "true");
          await expect(r.locator(".prow__skel")).toBeVisible();
          await expect(stripItem(page, k).locator(".pstrip__skel")).toBeVisible();
          await expect(r.locator(".prow__val")).toBeHidden();
          continue;
        }
        // every other state keeps the source link (B8a)
        await expect(link).toBeVisible();
        expect(await link.getAttribute("href")).toMatch(/^https:\/\//);
        if (state === "expired" || state === "empty") {
          await expect(r.locator(".prow__none")).toBeVisible();
          await expect(r.locator(".prow__none [aria-hidden]")).toHaveText("—");
          await expect(r.locator(".prow__val")).toBeHidden();
          await expect(stripItem(page, k).locator(".pstrip__none")).toBeVisible();
        } else {
          await expect(r.locator(".prow__val")).toBeVisible();
          await expect(r.locator(".prow__none")).toBeHidden();
        }
        // the update time (A7); while stale the badge says the age; empty has none
        if (state === "fresh" || state === "expired") await expect(r.locator(".live__age"), "update time").not.toBeEmpty();
        if (state === "stale") {
          // the badge with the row's own age, from the island's words
          const age = Number(await r.locator("[data-qd-age]").getAttribute("data-age-s"));
          const want = fill(w.stale, { time: fill(w.dur.h, { n: Math.floor(age / 3600) }) });
          await expect(r.locator(".live__badge")).toBeVisible();
          await expect(r.locator(".live__badge")).toHaveText(want);
          await expect(stripItem(page, k).locator(".live__badge")).toHaveText(want);
        } else {
          await expect(r.locator(".live__badge")).toBeHidden();
        }
      }
      // Đu đỉnh: the warning in full in every state, the channel link
      const dd = ddCard(page);
      await expect(dd.locator(".ddc__warn")).toBeVisible();
      await expect(dd.locator(".ddc__foot a")).toBeVisible();
      if (c.dd === "fresh" || c.dd === "stale") {
        await expect(dd.locator(".ddc__video")).toBeVisible();
        await expect(dd.locator(".ddc__latest")).not.toBeEmpty();
        await expect(dd.locator(".dd__chip")).toBeVisible();
      } else if (c.dd === "empty") {
        await expect(dd.locator(".ddc__empty")).toBeVisible();
      }
      if (c.dd === "stale") await expect(dd.locator(".live__badge")).toBeVisible();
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

  test("every state keeps the row's box", async ({ browser }, testInfo) => {
    const boxes = {};
    for (const name of Object.keys(CASES)) {
      const page = await browser.newPage({ viewport: testInfo.project.use.viewport });
      await openCase(page, name);
      await settle(page);
      boxes[name] = {
        rows: await Promise.all(ROWS.map((k) => box(row(page, k)))),
        card: await box(page.locator(".prices")),
        dd: await box(ddCard(page)),
        strip: await box(strip(page)),
      };
      await page.close();
    }
    const ref = boxes.fresh;
    for (const [name, b] of Object.entries(boxes)) {
      ROWS.forEach((k, i) => expect(boxDiff(b.rows[i], ref.rows[i]), `${name} ${k}`).toBe(""));
      expect(boxDiff(b.card, ref.card), `${name} prices card`).toBe("");
      expect(boxDiff(b.dd, ref.dd), `${name} Đu đỉnh card`).toBe("");
      expect(Math.abs(b.strip.height - ref.strip.height), `${name} strip height`).toBeLessThanOrEqual(1);
    }
  });

  test("offline: rows keep their values and age by their own limits", async ({ page, context }, testInfo) => {
    await page.clock.install({ time: new Date(NOW) });
    const outside = await openCase(page, "fresh", "/", { at: null });
    await page.clock.runFor(3000);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("prices"));
    const ref = await box(row(page, "usd"));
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
    // a ring animation runs on the dot, and stops: nothing moves at rest
    expect(
      await page.evaluate(() => document.getAnimations().some((a) => a.animationName === "qd-dd-pulse")),
    ).toBe(true);
    await page.waitForFunction(() => document.getAnimations().every((a) => a.animationName !== "qd-dd-pulse"), null, { timeout: 5000 });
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
  test("ticker frame near the viewport only, sandboxed, with its link", async ({ page }) => {
    const outside = await openCase(page, "fresh");
    await settle(page);
    const embed = page.locator('.ticker [data-qd="embed"]');
    await expect(embed).toHaveAttribute("data-src", FRAME);
    // the frame comes only near the viewport (embed.js: 300 px margin)
    const far = await embed.evaluate((el) => el.getBoundingClientRect().top > innerHeight + 320);
    if (far) expect(await embed.locator("iframe").count(), "no frame far below the viewport").toBe(0);
    const open = embed.getByRole("link");
    await expect(open).toHaveAttribute("href", "https://www.tradingview.com/");
    await embed.scrollIntoViewIfNeeded();
    await expect(embed).toHaveAttribute("data-state", "ready");
    const frame = embed.locator("iframe");
    await expect(frame).toHaveAttribute("sandbox", SANDBOX);
    await expect(frame).toHaveAttribute("src", FRAME);
    await expect(frame).toHaveAttribute("title", (await embed.getAttribute("data-title")) || "");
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
  // the Đu đỉnh warning is also in its about box
  const warning = (await ddCard(page).locator(".ddc__warn span").textContent()).trim();
  await expect(page.locator("#about-dudinh-card")).toContainText(warning);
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
