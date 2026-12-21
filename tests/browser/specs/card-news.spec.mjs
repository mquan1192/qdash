// The news group (R1-13; contract D1, D2; R1-PLAN § 5 "News, each list"):
// two live cards (Trong nước / Thế giới) of 15 native headlines each, five
// shown and "Xem thêm" for the rest; the `</script>` headline as text;
// headlines lang="vi" on /en/; "Cập nhật lúc HH:MM", the source link and
// "Thử lại"; the same box in every state (five bars while loading); the
// badge past 90 min (also offline); http(s) links only. Private servers with
// seeded data and a moved clock; words come from /api/news and the island.

import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { measureView, describe as say } from "../lib/contrast.mjs";
import { NOW } from "../lib/fixture.mjs";
import { island, nextFrames, open, settle, shot } from "../lib/page.mjs";
import { startQdash } from "../lib/seed.mjs";
import { box, boxDiff, fill, guardOrigin } from "../lib/states.mjs";

const require = createRequire(import.meta.url);
const AXE = require.resolve("axe-core/axe.min.js");
const MIN = 60_000;
const later = (ms) => new Date(Date.parse(NOW) + ms).toISOString().replace(".000Z", "Z");
const LISTS = ["domestic", "world"];
const SHOWN = 5;

/** R1-PLAN § 5 columns → how the server starts and the cards' state at render. */
const CASES = {
  fresh: { opts: { seed: "fresh" }, state: "fresh" },
  loading: { opts: { seed: null }, state: "pending" },
  // 2 h on: past 90 min, not 24 h
  stale: { opts: { seed: "fresh", now: later(120 * MIN) }, state: "stale" },
  // 25 h on: past 24 h
  error: { opts: { seed: "fresh", now: later(25 * 60 * MIN) }, state: "expired" },
  // nothing held, every read fails (a closed loopback port)
  empty: {
    opts: { seed: null, sources: "almanac=never;holidays=never;weather=never;markets=never;dudinh=never;news=http://127.0.0.1:9/n.js" },
    state: "empty",
  },
};

const servers = {};
async function server(name) {
  if (!servers[name]) servers[name] = await startQdash(CASES[name].opts);
  return servers[name];
}
// fullyParallel: a worker may run this hook and then more tests of this
// file, so a stopped server leaves the cache
test.afterAll(async () => {
  for (const [name, s] of Object.entries(servers)) {
    delete servers[name];
    await s.stop();
  }
});

async function openCase(page, name, path = "/", opts = {}) {
  const q = await server(name);
  const outside = await guardOrigin(page, new URL(q.base).origin);
  const at = opts.at === undefined ? CASES[name].opts.now || NOW : opts.at;
  await open(page, new URL(path, q.base).href, { theme: opts.theme ?? "light", at });
  // the empty case: the first failed read may land just after the page
  if (name === "empty" && (await card(page, "domestic").getAttribute("data-state")) === "pending") {
    await expect
      .poll(async () => {
        await page.reload();
        return card(page, "domestic").getAttribute("data-state");
      })
      .toBe("empty");
  }
  return outside;
}

const card = (page, k) => page.locator(`.news[data-k="${k}"]`);
const rows = (page, k) => card(page, k).locator(".news__list > li");
const api = (page, lang = "vi") => page.evaluate(async (lang) => (await fetch(`/api/news?lang=${lang}`)).json(), lang);
const ready = (page) => page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("news"));

/** Brings the group into view (news.js loads when it is visible) and waits for it. */
async function reach(page) {
  await page.locator("#news").scrollIntoViewIfNeeded();
  await ready(page);
  await nextFrames(page);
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

async function contrast(page) {
  const seen = new Set();
  const out = [];
  for (const k of LISTS) {
    await card(page, k).scrollIntoViewIfNeeded();
    await nextFrames(page);
    out.push(...(await measureView(page, `.news[data-k="${k}"]`, seen)));
  }
  return out.filter((r) => r.ratio < r.need).map(say);
}

/**
 * Rows a folded card shows: as many as fit the screen above the footer
 * (news.css --news-fit, a whole number of rows; features/news.js). Owner
 * 21/12 23:52: Tin tức and the footer fit one screen, so a short screen
 * shows fewer than five (two at 390 × 844), a tall one more (R2-25f m9):
 * side by side from 900 px three to fifteen, stacked one to five.
 */
async function foldedOk(page, k, n) {
  const fit = await card(page, k).evaluate((el) => {
    const cs = getComputedStyle(el);
    return Math.round(parseFloat(cs.getPropertyValue("--news-fit")) / parseFloat(cs.getPropertyValue("--nrow")));
  });
  const [lo, hi] = page.viewportSize().width >= 900 ? [3, 15] : [1, SHOWN];
  return fit >= lo && fit <= hi && n === fit;
}

/** How many rows are shown (not hidden, not folded). */
const visibleRows = (page, k) => rows(page, k).evaluateAll((els) => els.filter((li) => li.getClientRects().length > 0).length);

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
      const want = CASES[run.name].state;
      const path = run.lang === "en" ? "/en/" : "/";
      const outside = await openCase(page, run.name, path, { theme: run.theme });
      await settle(page);
      await reach(page);
      const w = (await island(page)).states;
      const a = await api(page, run.lang);
      for (const k of LISTS) {
        const c = card(page, k);
        await expect(c, k).toHaveAttribute("data-state", want);
        expect(await rows(page, k).count(), `${k}: every slot printed`).toBe(15);
        if (want === "pending") {
          await expect(c).toHaveAttribute("aria-busy", "true");
          await expect(c.locator(".news__skel")).toBeVisible();
          expect(await c.locator(".news__skel > i").count(), "five bars, as many shown as rows fit").toBe(SHOWN);
          for (const i of await c.locator(".news__skel > i").all()) await expect(i).toBeVisible();
          await expect(c.locator(".live__value")).toBeHidden();
          continue;
        }
        if (want === "fresh" || want === "stale") {
          expect(await foldedOk(page, k, await visibleRows(page, k)), `${k}: rows shown`).toBe(true);
          await expect(c.locator(".news__t").first()).toHaveText(a[k].text.t0);
          await expect(c.locator(".news__at")).toHaveText(a[k].text.at);
          const open = c.locator(".news__open");
          await expect(open).toBeVisible();
          expect(await open.getAttribute("href")).toBe(a[k].source.url);
          await expect(c.locator(".news__more")).toBeVisible();
          await expect(c.locator(".live__msg")).toBeHidden();
        } else {
          // expired or empty: the message, the source link, "Thử lại"
          await expect(c.locator(".live__value")).toBeHidden();
          await expect(c.locator(`.live__msg [data-m="${want}"]`)).toBeVisible();
          const link = c.locator(".live__acts a");
          await expect(link).toBeVisible();
          expect(await link.getAttribute("href")).toBe(a[k].source.url);
          await expect(c.locator(".live__acts button")).toBeVisible();
          await expect(c.locator(".news__at")).toBeHidden();
        }
        if (want === "stale") {
          const age = Number(await c.locator("[data-qd-age]").getAttribute("data-age-s"));
          const badge = fill(w.stale, { time: fill(w.dur.h, { n: Math.floor(age / 3600) }) });
          await expect(c.locator(".live__badge")).toBeVisible();
          await expect(c.locator(".live__badge")).toHaveText(badge);
        } else {
          await expect(c.locator(".live__badge")).toBeHidden();
        }
      }
      expect(await axe(page, "#news"), "serious or critical axe violations").toEqual([]);
      if (want !== "pending") expect(await contrast(page), "rendered contrast").toEqual([]);
      await page.locator("#news").scrollIntoViewIfNeeded();
      await shot(page, `states-news-${run.name}-${testInfo.project.name}-${run.lang}${run.theme === "dark" ? "-dark" : ""}`, {
        locator: page.locator("#news"),
      });
      expect(outside, "requests outside the test server").toEqual([]);
    });
  }

  test("every state keeps the list's box", async ({ browser }, testInfo) => {
    const boxes = {};
    for (const name of Object.keys(CASES)) {
      const page = await browser.newPage({ viewport: testInfo.project.use.viewport });
      await openCase(page, name);
      await settle(page);
      await reach(page);
      boxes[name] = await Promise.all(LISTS.map((k) => box(card(page, k))));
      await page.close();
    }
    for (const [name, b] of Object.entries(boxes)) {
      LISTS.forEach((k, i) => expect(boxDiff(b[i], boxes.fresh[i]), `${name} ${k}`).toBe(""));
    }
  });

  test("offline: the list stays; the badge comes past 90 min", async ({ page, context }, testInfo) => {
    await page.clock.install({ time: new Date(NOW) });
    const outside = await openCase(page, "fresh", "/", { at: null });
    await page.clock.runFor(3000);
    await reach(page);
    const ref = await box(card(page, "domestic"));
    await context.setOffline(true);
    await page.route("**/api/**", (route) => route.abort("internetdisconnected"));
    // the feed was 11 min old at render: 80 min more passes 90 min
    await page.clock.fastForward(80 * MIN);
    await page.clock.runFor(20_000);
    await expect(page.locator('[data-qd="offline"]')).toBeVisible();
    for (const k of LISTS) {
      await expect(card(page, k)).toHaveAttribute("data-state", "stale");
      await expect(card(page, k).locator(".live__badge")).toBeVisible();
      expect(await foldedOk(page, k, await visibleRows(page, k))).toBe(true);
    }
    expect(boxDiff(await box(card(page, "domestic")), ref), "offline box").toBe("");
    await page.locator("#news").scrollIntoViewIfNeeded();
    await shot(page, `states-news-offline-${testInfo.project.name}-vi`, { locator: page.locator("#news") });
    expect(outside).toEqual([]);
  });
});

test.describe("headlines", () => {
  test("the </script> headline is text; links are http(s); lang=vi on /en/", async ({ page }) => {
    for (const path of ["/", "/en/"]) {
      await openCase(page, "fresh", path);
      await settle(page);
      await reach(page);
      const a = await api(page, path === "/" ? "vi" : "en");
      const tricky = a.domestic.value.items.find((it) => it.title.includes("</script>"));
      expect(tricky, "the fixture headline").toBeTruthy();
      const el = card(page, "domestic").locator(".news__t", { hasText: "</script>" });
      await expect(el).toHaveCount(1);
      expect(await el.textContent()).toBe(tricky.title);
      expect(await card(page, "domestic").locator(".news__list b, .news__list script").count()).toBe(0);
      for (const k of LISTS) {
        const c = card(page, k);
        // every headline reads as Vietnamese, also on /en/
        const langs = await c.locator(".news__t").evaluateAll((els) => els.map((e) => e.closest("[lang]").getAttribute("lang")));
        expect(new Set(langs)).toEqual(new Set(["vi"]));
        const hrefs = await c.locator(".news__a[href]").evaluateAll((els) => els.map((e) => e.getAttribute("href")));
        expect(hrefs.length).toBe(15);
        for (const h of hrefs) expect(h).toMatch(/^https?:\/\//);
        await expect(c.locator(".news__a").first()).toHaveAttribute("target", "_blank");
        await expect(c.locator(".news__a").first()).toHaveAttribute("rel", /noopener/);
        // the titles come from the answer, in feed order
        const titles = await c.locator(".news__t").allTextContents();
        expect(titles).toEqual(a[k].value.items.map((it) => it.title));
      }
    }
  });

  test("Xem thêm opens the rest and closes it, by mouse and keyboard", async ({ page }) => {
    await openCase(page, "fresh");
    await settle(page);
    await reach(page);
    const words = (await island(page)).news;
    const c = card(page, "domestic");
    const more = c.locator(".news__more");
    await expect(more).toHaveText(words.more);
    await expect(more).toHaveAttribute("aria-expanded", "false");
    const folded = await box(c);
    const foldedRows = await visibleRows(page, "domestic");
    await more.click();
    await expect(more).toHaveAttribute("aria-expanded", "true");
    await expect(more).toHaveText(words.less);
    expect(await visibleRows(page, "domestic")).toBe(15);
    expect((await box(c)).height).toBeGreaterThan(folded.height);
    // the other list stays folded
    expect(await foldedOk(page, "world", await visibleRows(page, "world"))).toBe(true);
    // keyboard: the button is a real button
    await more.focus();
    await page.keyboard.press("Enter");
    await expect(more).toHaveAttribute("aria-expanded", "false");
    expect(await visibleRows(page, "domestic")).toBe(foldedRows);
    expect(boxDiff(await box(c), folded)).toBe("");
    const b = await more.boundingBox();
    expect(b.height, "target size").toBeGreaterThanOrEqual(24);
  });

  test("a new answer updates the rows; a bad link never becomes an href", async ({ page }) => {
    await page.clock.install({ time: new Date(NOW) });
    await openCase(page, "fresh", "/", { at: null });
    await page.clock.runFor(3000);
    await reach(page);
    const real = await api(page);
    const next = structuredClone(real);
    const t = next.domestic.text;
    for (let i = 0; i < 15; i += 1) {
      for (const key of ["t", "u", "s", "h"]) t[`${key}${i}`] = "";
    }
    Object.assign(t, {
      t0: "Tin mới hơn số 1",
      u0: "https://vnexpress.net/tin-moi-1",
      s0: "VnExpress",
      h0: "10:20",
      t1: "Tin có liên kết xấu",
      u1: "javascript:alert(1)",
      s1: "X",
      t2: "Tin mới hơn số 3",
      u2: "https://news.google.com/tin-moi-3",
      s2: "CafeF",
      at: "Cập nhật lúc 10:20",
    });
    await page.route("**/api/news*", (route) => route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(next) }));
    // the next read comes after 300 s; a pointer move keeps idle mode away
    await page.clock.runFor(200_000);
    await page.mouse.move(10, 10);
    await page.mouse.move(20, 20);
    await page.clock.runFor(110_000);
    const c = card(page, "domestic");
    await expect(c.locator(".news__at")).toHaveText("Cập nhật lúc 10:20");
    await expect(c.locator(".news__t").first()).toHaveText("Tin mới hơn số 1");
    expect(await visibleRows(page, "domestic")).toBe(2);
    await expect(rows(page, "domestic").nth(1)).toBeHidden();
    expect(await rows(page, "domestic").nth(1).locator("a").getAttribute("href")).toBeNull();
    await expect(rows(page, "domestic").nth(2).locator("a")).toHaveAttribute("href", "https://news.google.com/tin-moi-3");
    // two headlines: nothing to fold
    await expect(c.locator(".news__more")).toBeHidden();
    // the box stays
    expect(await c.evaluate((el) => el.dataset.state)).toBe("fresh");
  });

  test("about boxes open by keyboard (A16)", async ({ page }) => {
    await openCase(page, "fresh");
    await settle(page);
    for (const id of ["about-news-domestic", "about-news-world"]) {
      const button = page.locator(`[popovertarget="${id}"]`);
      await button.scrollIntoViewIfNeeded();
      await button.focus();
      await page.keyboard.press("Enter");
      await expect(page.locator(`#${id}`)).toBeVisible();
      await page.keyboard.press("Escape");
      await expect(page.locator(`#${id}`)).toBeHidden();
    }
  });

  test("layout: side by side on a wide screen, stacked on a phone", async ({ page }, testInfo) => {
    await openCase(page, "fresh");
    await settle(page);
    await reach(page);
    const d = await card(page, "domestic").boundingBox();
    const w = await card(page, "world").boundingBox();
    if (testInfo.project.name === "1440") {
      expect(Math.abs(d.y - w.y), "same row").toBeLessThanOrEqual(1);
      expect(w.x).toBeGreaterThan(d.x + d.width);
    } else {
      expect(w.y).toBeGreaterThan(d.y + d.height);
      expect(Math.abs(d.x - w.x)).toBeLessThanOrEqual(1);
    }
    await shot(page, `news-${testInfo.project.name}-vi`, { locator: page.locator("#news") });
  });
});

// Owner 21/12 23:52, item 7: the footer is part of the last page; Tin tức
// with its footer fits one screen, with no scroll step after it, at the
// test widths and at 1024 × 768 and 1920 × 1080. A list shows the rows that
// fit (fewer on a short screen), the rest behind "Xem thêm".
test.describe("Tin tức and the footer, one screen", () => {
  const SIZES = [
    { width: 390, height: 844, phone: true },
    { width: 1024, height: 768 },
    { width: 1440, height: 900 },
    { width: 1920, height: 1080 },
  ];
  for (const size of SIZES) {
    test(`${size.width} × ${size.height}`, async ({ browser }, testInfo) => {
      test.skip(Boolean(size.phone) !== (testInfo.project.name === "390"), "one project per size");
      const ctx = await browser.newContext({ viewport: { width: size.width, height: size.height }, isMobile: Boolean(size.phone), hasTouch: Boolean(size.phone) });
      const page = await ctx.newPage();
      await openCase(page, "fresh");
      await settle(page);
      await reach(page);
      await page.evaluate(() => document.getElementById("news").scrollIntoView({ block: "start" }));
      await nextFrames(page, 3);
      const m = await page.evaluate(() => {
        const pg = document.getElementById("news");
        const foot = document.querySelector("footer.foot").getBoundingClientRect();
        const cards = [...pg.querySelectorAll(".news")].map((c) => c.getBoundingClientRect().bottom);
        const shown = [...pg.querySelectorAll(".news__list")].map((l) => [...l.children].filter((li) => li.checkVisibility()).length);
        return {
          y: Math.round(scrollY),
          max: Math.round(document.documentElement.scrollHeight - innerHeight),
          footTop: Math.round(foot.top),
          footBottom: Math.round(foot.bottom),
          cards: Math.round(Math.max(...cards)),
          vh: innerHeight,
          shown,
        };
      });
      testInfo.annotations.push({ type: "fit", description: JSON.stringify(m) });
      expect(m.max - m.y, "no scroll step after the news page").toBeLessThanOrEqual(1);
      expect(Math.abs(m.footBottom - m.vh), "the footer ends the screen").toBeLessThanOrEqual(1);
      expect(m.cards, "the cards end above the footer").toBeLessThanOrEqual(m.footTop);
      for (const n of m.shown) expect(n, "rows shown").toBeGreaterThanOrEqual(size.phone ? 2 : 5);
      await shot(page, `news-footer-${size.width}x${size.height}`);
      await ctx.close();
    });
  }
});

test.describe("without script", () => {
  test.use({ javaScriptEnabled: false });
  test("every headline shows, no fold button", async ({ page }) => {
    const q = await server("fresh");
    await page.goto(new URL("/", q.base).href);
    for (const k of LISTS) {
      expect(await visibleRows(page, k)).toBe(15);
      await expect(card(page, k).locator(".news__more")).toBeHidden();
      await expect(card(page, k).locator(".news__open")).toBeVisible();
    }
  });
});
