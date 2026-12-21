// Today card and sky strip (R1-09; contract A1, A2, B1, B2, B2a; R1-PLAN
// § 3 and § 5): with every source down the card still shows the clock, the
// dates, the computed lunar date and the sun times; each source block
// (day quality, weather now and details, AQI, countdown) has its own state
// with the same box as fresh; the countdown always reaches Tết; Hợp and Kỵ
// stay Vietnamese on the English page; the phone shows two lines and the
// chevron opens the rest, and the first screen at 390 × 844 still holds the
// whole front door. Words come from the page, the island or /api/today,
// never from this file.

import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { NOW, PAGES } from "../lib/fixture.mjs";
import { island, nextFrames, open, settle, shot } from "../lib/page.mjs";
import { assetUrl, startQdash } from "../lib/seed.mjs";
import { box, boxDiff, fill, guardOrigin } from "../lib/states.mjs";

const require = createRequire(import.meta.url);
const AXE = require.resolve("axe-core/axe.min.js");
const MIN = 60_000;
const HOUR = 3_600_000;
/** Ids that fail at once (port 9): the first attempt ends `empty`. */
const DOWN = "weather=http://127.0.0.1:9/x;almanac=http://127.0.0.1:9/x;holidays=http://127.0.0.1:9/x;markets=never;dudinh=never;news=never";

// The R1-PLAN § 5 columns: the server, its clock, and each block's data-state.
const CASES = {
  loading: { server: "loading", at: NOW, state: { almanac: "pending", weather: "pending", air: "pending", holidays: "pending" } },
  fresh: { server: "fresh", at: NOW, state: { almanac: "fresh", weather: "fresh", air: "fresh", holidays: "fresh" } },
  // 12:20 local: weather and air past their stale limits, the day still fresh
  stale: { server: "stale", at: "2026-12-17T05:20:00Z", state: { almanac: "fresh", weather: "stale", air: "stale", holidays: "fresh" } },
  // 16:30 local: weather and air past their expire limits
  error: { server: "error", at: "2026-12-17T09:30:00Z", state: { almanac: "fresh", weather: "expired", air: "expired", holidays: "fresh" } },
  // 00:30 local the next day: yesterday's almanac has expired
  "error-day": { server: "nextDay", at: "2026-12-17T17:30:00Z", state: { almanac: "expired", weather: "expired", air: "expired", holidays: "fresh" } },
  empty: { server: "empty", at: NOW, state: { almanac: "empty", weather: "empty", air: "empty", holidays: "empty" } },
};

const servers = {};
test.beforeAll(async () => {
  [servers.fresh, servers.stale, servers.error, servers.nextDay, servers.loading, servers.empty] = await Promise.all([
    startQdash({ seed: "fresh" }),
    startQdash({ seed: "fresh", now: CASES.stale.at }),
    startQdash({ seed: "fresh", now: CASES.error.at }),
    startQdash({ seed: "fresh", now: CASES["error-day"].at }),
    startQdash({ seed: null }),
    startQdash({ seed: null, sources: DOWN }),
  ]);
  // the failed reads leave `empty` once the first attempts are over
  const until = Date.now() + 15_000;
  for (;;) {
    const t = await (await fetch(`${servers.empty.base}/api/today`)).json();
    if (["almanac", "weather", "air", "holidays"].every((k) => t[k].state === "empty")) break;
    if (Date.now() > until) throw new Error(`sources stay ${JSON.stringify(t.weather.state)}`);
    await new Promise((r) => setTimeout(r, 200));
  }
});
test.afterAll(async () => {
  await Promise.all(Object.values(servers).map((s) => s?.stop()));
});

const card = (page) => page.locator('[data-qd="today"]');
const blocks = (page, src) => card(page).locator(`[data-qd-src="${src}"]`);
const phone = (testInfo) => testInfo.project.name === "390";
/** The blocks with a box of their own (the weather details sit in the row's grid). */
const BOXES = [".wxnow", ".alm", ".wxrow", ".aqi", ".hours", ".sky", ".count"];

async function openToday(page, server, p, { theme = "light", at = NOW } = {}) {
  const outside = await guardOrigin(page, new URL(server.base).origin);
  await open(page, new URL(p.path, server.base).href, { theme, at });
  await settle(page);
  await ready(page);
  return outside;
}

/** Waits until features/today.js runs (it starts when the card is visible). */
async function ready(page) {
  await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("today"));
}

/** On a phone, opens the details with the chevron. */
async function expand(page, testInfo) {
  if (!phone(testInfo)) return;
  await page.locator("[data-qd-more]").click();
  await expect(card(page)).toHaveClass(/is-open/);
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

/** "HH:MM" local (+07:00) of an RFC 3339 instant. */
const hm = (iso) => new Date(Date.parse(iso) + 7 * HOUR).toISOString().slice(11, 16);

async function boxes(page) {
  const out = { card: await box(card(page)) };
  for (const sel of BOXES) out[sel] = await box(card(page).locator(sel));
  return out;
}

/**
 * Pairs of visible parts of the weather row that cover each other (the
 * badges, the AQI value, the details and the credit link), as text.
 */
async function overlaps(page) {
  return card(page).evaluate((root) => {
    const parts = [".wxmore__l", ".wxmore .live__badge", ".wxmore .live__age", ".wxmore__src .cred__a", ".aqi .tb__v", ".aqi .live__badge"]
      .map((sel) => [sel, root.querySelector(sel)])
      .filter(([, el]) => el && el.checkVisibility({ visibilityProperty: true }) && el.getBoundingClientRect().width > 0)
      .map(([sel, el]) => [sel, el.getBoundingClientRect()]);
    const out = [];
    for (let i = 0; i < parts.length; i++) {
      for (let j = i + 1; j < parts.length; j++) {
        const [a, ra] = parts[i];
        const [b, rb] = parts[j];
        const w = Math.min(ra.right, rb.right) - Math.max(ra.left, rb.left);
        const h = Math.min(ra.bottom, rb.bottom) - Math.max(ra.top, rb.top);
        if (w > 0.5 && h > 0.5) out.push(`${a} × ${b}: ${Math.round(w)} × ${Math.round(h)} px`);
      }
    }
    return out;
  });
}

test.describe("first HTML", () => {
  test.use({ bypassCSP: true });
  for (const p of PAGES) {
    test(`clock, dates, lunar date, sun, sources ${p.path}`, async ({ page }, testInfo) => {
      const outside = await openToday(page, servers.fresh, p);
      const api = await page.evaluate(async (l) => (await fetch(`/api/today?lang=${l}`)).json(), p.lang);
      await expect(card(page).locator('[data-qd="clock"]')).not.toBeEmpty();
      await expect(card(page).locator(".date")).not.toBeEmpty();
      await expand(page, testInfo);
      for (const [src, state] of Object.entries(CASES.fresh.state)) {
        for (const node of await blocks(page, src).all()) await expect(node).toHaveAttribute("data-state", state);
      }
      // the block's words are the answer's words
      await expect(card(page).locator('.wxnow [data-qd-text="temp"]')).toHaveText(api.weather.text.temp);
      await expect(card(page).locator('.alm [data-qd-text="quality_day"]')).toHaveText(api.almanac.text.quality_day);
      await expect(card(page).locator('.aqi [data-qd-text="aqi"]')).toHaveText(api.air.text.aqi);
      await expect(card(page).locator(".alm")).toHaveAttribute("data-q", api.almanac.text.q);
      await expect(card(page).locator(".aqi")).toHaveAttribute("data-aqi", api.air.text.aqi_key);
      await expect(card(page).locator("[data-qd-glyph]")).toHaveAttribute("href", `#tg-${api.weather.text.sky_key}`);
      // the feed's sun times (fresh) on the arc
      await expect(card(page).locator(".sky__times")).toContainText(hm(api.sun.sunrise));
      await expect(card(page).locator(".sky__times")).toContainText(hm(api.sun.sunset));
      // countdown: the answer's rows, Tết last and marked
      const rows = card(page).locator(".count__l li");
      await expect(rows).toHaveCount(api.holidays.value.upcoming.length);
      await expect(rows.last()).toHaveClass(/count__tet/);
      await expect(rows.last().locator('[data-qd-text="c2_left"]')).toHaveText(api.holidays.text.c2_left);
      expect(await axe(page, '[data-qd="today"]'), "serious or critical axe violations").toEqual([]);
      await shot(page, `card-today-${testInfo.project.name}-${p.lang}`, { locator: card(page) });
      expect(outside, "requests outside the test server").toEqual([]);
    });
  }

  test("about: tap, keyboard, Hợp and Kỵ in Vietnamese on the English page", async ({ page }, testInfo) => {
    await openToday(page, servers.fresh, PAGES[1]);
    const api = await page.evaluate(async () => (await fetch("/api/today?lang=en")).json());
    const button = card(page).locator('.today__clock [popovertarget="about-today"]');
    const pop = page.locator("#about-today");
    const b = await button.boundingBox();
    expect(Math.min(b.width, b.height), "about target").toBeGreaterThanOrEqual(phone(testInfo) ? 44 : 24);
    await button.click();
    await expect(pop).toBeVisible();
    const vi = pop.locator('span[lang="vi"]');
    await expect(vi).toHaveCount(2);
    await expect(vi.first()).toHaveText(api.almanac.text.good_for);
    await expect(vi.last()).toHaveText(api.almanac.text.avoid);
    expect(await axe(page, "#about-today"), "about axe").toEqual([]);
    await shot(page, `card-today-about-${testInfo.project.name}-en`);
    await page.keyboard.press("Escape");
    await expect(pop).toBeHidden();
    await button.focus();
    await page.keyboard.press("Enter");
    await expect(pop).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(button).toBeFocused();
  });
});

test("every source down: clock, dates, computed lunar date and sun times stay", async ({ page }, testInfo) => {
  const outside = await openToday(page, servers.empty, PAGES[0]);
  const api = await page.evaluate(async () => (await fetch("/api/today?lang=vi")).json());
  expect(api.sun.from).toBe("computed");
  await expect(card(page).locator('[data-qd="clock"]')).not.toBeEmpty();
  // the dates: one long line on a desktop, the short line on a phone
  await expect(card(page).locator(phone(testInfo) ? ".today__line" : ".date")).toBeVisible();
  await expand(page, testInfo);
  await expect(card(page).locator(".lunar__d")).toBeVisible();
  await expect(card(page).locator(".lunar__d")).toContainText(String(api.lunar.day));
  await expect(card(page).locator(".lunar__c")).toContainText(api.lunar.year_name);
  await expect(card(page).locator(".sky__times")).toContainText(hm(api.sun.sunrise));
  await expect(card(page).locator(".sky__times")).toContainText(hm(api.sun.sunset));
  await expect(card(page).locator("[data-qd-sun]")).not.toBeEmpty();
  // the countdown still counts down to Tết from the config occasions
  await expect(card(page).locator(".count__tet")).toBeVisible();
  expect(outside).toEqual([]);
});

// R1-PLAN § 5: every cell at 390 and 1440 in Vietnamese, light; stale and
// error also dark and English. Each asserts the blocks' data-state, the
// designed words, the same boxes as fresh (± 1 px) and axe.
test.describe("states", () => {
  test.use({ bypassCSP: true });
  for (const [name, c] of Object.entries(CASES)) {
    if (name === "fresh") continue;
    const twice = name === "stale" || name === "error";
    const variants = twice ? [["vi", "light"], ["vi", "dark"], ["en", "light"], ["en", "dark"]] : [["vi", "light"]];
    for (const [lang, theme] of variants) {
      test(`${name} ${lang} ${theme}`, async ({ page, browser }, testInfo) => {
        const p = PAGES.find((x) => x.lang === lang);
        // the reference: fresh at the same width, theme and language
        const ctx = await browser.newContext({ viewport: page.viewportSize(), isMobile: phone(testInfo), hasTouch: phone(testInfo) });
        const fresh = await ctx.newPage();
        await openToday(fresh, servers.fresh, p, { theme });
        await expand(fresh, testInfo);
        const ref = await boxes(fresh);
        await ctx.close();

        const outside = await openToday(page, servers[c.server], p, { theme, at: c.at });
        await expand(page, testInfo);
        for (const [src, state] of Object.entries(c.state)) {
          for (const node of await blocks(page, src).all()) await expect(node, src).toHaveAttribute("data-state", state);
        }
        const got = await boxes(page);
        for (const k of Object.keys(ref)) expect(boxDiff(got[k], ref[k]), `${name} ${k} box`).toBe("");
        const wx = card(page).locator(".wxmore");
        const alm = card(page).locator(".alm");
        const st = c.state;
        if (st.weather === "pending") {
          await expect(card(page).locator(".wxnow")).toHaveAttribute("aria-busy", "true");
          await expect(card(page).locator(".wxnow .tb__skel")).toBeVisible();
          await expect(wx.locator(".tb__skel")).toBeVisible();
        } else if (st.weather === "stale") {
          // values stay, with "cũ · N" on the weather and on the AQI
          await expect(card(page).locator(".wxnow .tb__v")).toBeVisible();
          await expect(wx.locator(".tb__v")).toBeVisible();
          await expect(wx.locator(".live__badge")).toBeVisible();
          // the AQI's own badge, or none when the ages read the same (R1-1 M2)
          const same = await card(page).locator(".aqi").evaluate((n) => n.hasAttribute("data-same-age"));
          if (same) await expect(card(page).locator(".aqi .live__badge")).toBeHidden();
          else await expect(card(page).locator(".aqi .live__badge")).toBeVisible();
          expect(await overlaps(page), "stale cell: parts that cover each other").toEqual([]);
        } else if (st.weather === "expired" || st.weather === "empty") {
          // numbers hidden, the message with "Thử lại" and the source link
          await expect(card(page).locator(".wxnow .tb__v")).toBeHidden();
          await expect(card(page).locator(".wxnow .tb__dash")).toBeVisible();
          await expect(wx.locator(".tb__msg")).toBeVisible();
          await expect(wx.locator(".tb__msg").getByRole("button")).toBeVisible();
          await expect(wx.locator(".wxmore__src a")).toHaveAttribute("href", "https://open-meteo.com/");
          await expect(card(page).locator(".aqi .tb__msg")).toBeVisible();
        }
        if (st.almanac === "pending") {
          await expect(alm.locator(".alm__skel")).toBeVisible();
        } else if (st.almanac === "expired" || st.almanac === "empty") {
          await expect(alm.locator(".tb__msg")).toBeVisible();
          await expect(alm.locator(".tb__msg a")).toHaveAttribute("href", "https://qhome.cloud/khk/");
          await expect(alm.locator(".alm__god")).toBeHidden();
        } else {
          await expect(alm.locator(".alm__god")).toBeVisible();
        }
        // computed: whatever the sources do
        await expect(alm.locator(".lunar__d")).toBeVisible();
        await expect(card(page).locator(".sky__times")).toBeVisible();
        await expect(card(page).locator(".count__tet")).toBeVisible();
        expect(await axe(page, '[data-qd="today"]'), "axe").toEqual([]);
        await nextFrames(page);
        await shot(page, `states-today-${name}-${testInfo.project.name}-${lang}${theme === "dark" ? "-dark" : ""}`, {
          locator: card(page),
        });
        expect(outside).toEqual([]);
      });
    }
  }
});

// R1-1 M2: weather and air stale with different ages: the AQI keeps its own
// badge, worded "AQI cũ · N", on its own line; nothing covers the credit.
for (const p of PAGES) {
  test(`stale with different ages: the AQI's own badge ${p.path}`, async ({ page }, testInfo) => {
    const outside = await openToday(page, servers.stale, p, { at: CASES.stale.at });
    await expand(page, testInfo);
    const aqi = card(page).locator(".aqi");
    await expect(aqi).toHaveAttribute("data-same-age", "");
    const api = await page.evaluate(async (l) => (await fetch(`/api/today?lang=${l}`)).json(), p.lang);
    const env = { ...api.air, age_s: api.air.age_s + 3_600 };
    expect(env.age_s, "still stale, not expired").toBeLessThan(env.expire_after_s);
    const url = assetUrl("js/core/live.js");
    await page.evaluate(
      async ({ url, env }) => {
        const live = await import(url);
        live.apply(document.querySelector('.aqi[data-qd-src="air"]'), env);
      },
      { url, env },
    );
    await expect(aqi).not.toHaveAttribute("data-same-age", "");
    const badge = aqi.locator(".live__badge");
    await expect(badge).toBeVisible();
    const fmt = await badge.getAttribute("data-qd-badge");
    expect(fmt).toMatch(/^AQI .+\{time\}$/);
    await expect(badge).toHaveText(new RegExp(`^${fmt.split("{time}")[0]}\\S`));
    await expect(card(page).locator(".wxmore .live__badge")).toBeVisible();
    expect(await overlaps(page), "parts that cover each other").toEqual([]);
    await shot(page, `states-today-stale-ages-${testInfo.project.name}-${p.lang}`, { locator: card(page) });
    expect(outside).toEqual([]);
  });
}

test("offline: values kept, weather badge past 60 min, the day expires at midnight", async ({ page, context }, testInfo) => {
  await page.clock.install({ time: new Date(NOW) });
  const outside = await guardOrigin(page, new URL(servers.fresh.base).origin);
  await open(page, new URL("/", servers.fresh.base).href, { theme: "light", at: null });
  await page.clock.runFor(3000);
  await ready(page);
  await expand(page, testInfo);
  const ref = await boxes(page);
  await context.setOffline(true);
  await page.route("**/api/**", (route) => route.abort("internetdisconnected"));
  // 65 minutes on: the weather (60 min) is stale, its values stay
  await page.clock.fastForward(65 * MIN);
  await page.clock.runFor(20_000);
  await expect(page.locator('[data-qd="offline"]')).toBeVisible();
  await expect(card(page).locator(".wxnow")).toHaveAttribute("data-state", "stale");
  await expect(card(page).locator(".wxnow .tb__v")).toBeVisible();
  await expect(card(page).locator(".wxmore .live__badge")).toBeVisible();
  await expect(card(page).locator(".alm")).toHaveAttribute("data-state", "fresh");
  const got = await boxes(page);
  for (const k of Object.keys(ref)) expect(boxDiff(got[k], ref[k]), `offline ${k} box`).toBe("");
  await shot(page, `states-today-offline-${testInfo.project.name}-vi`, { locator: card(page) });
  // past local midnight, still offline: the day's quality gives way to the message
  await page.clock.fastForward(13 * HOUR);
  await page.clock.runFor(20_000);
  for (const node of await blocks(page, "almanac").all()) await expect(node).toHaveAttribute("data-state", "expired");
  await expect(card(page).locator(".alm .tb__msg")).toBeVisible();
  await expect(card(page).locator(".lunar__d")).toBeVisible();
  expect(outside).toEqual([]);
});

test("the sun arc and sentence follow the clock", async ({ page }) => {
  await page.clock.install({ time: new Date(NOW) });
  await open(page, new URL("/", servers.fresh.base).href, { theme: "light", at: null });
  await page.clock.runFor(3000);
  await ready(page);
  const words = (await island(page)).today;
  const sky = card(page).locator("[data-qd-sky]");
  const set = await sky.getAttribute("data-set");
  const rise = await sky.getAttribute("data-rise");
  await expect(sky.locator("[data-qd-sun]")).toHaveText(fill(words.set, { time: set }));
  const before = Number(await sky.locator(".arc__sun").getAttribute("cx"));
  // 10:12 → 18:12 local: past sunset, the sentence names tomorrow's sunrise
  await page.clock.fastForward(8 * HOUR);
  await page.clock.runFor(2 * MIN);
  await expect(sky.locator("[data-qd-sun]")).toHaveText(fill(words.tomorrow, { time: rise }));
  await expect(sky.locator(".arc__sun")).toHaveClass(/arc__sun--down/);
  expect(Number(await sky.locator(".arc__sun").getAttribute("cx"))).toBeGreaterThan(before);
});

test.describe("phone", () => {
  test("two lines; the chevron opens the rest by tap and keyboard; the front door fits 390 × 844", async ({ page }, testInfo) => {
    test.skip(!phone(testInfo), "phone layout");
    await openToday(page, servers.fresh, PAGES[0]);
    const more = page.locator("[data-qd-more]");
    await expect(more).toHaveAttribute("aria-expanded", "false");
    await expect(card(page).locator(".today__full")).toBeHidden();
    await expect(card(page).locator(".tbq .tb__v")).toBeVisible();
    const b = await more.boundingBox();
    expect(Math.min(b.width, b.height), "chevron target").toBeGreaterThanOrEqual(44);
    // the first screen: every tile of the apps card (layout v3, owner
    // 18/12/2026: Đu đỉnh is its own zone of the overview page, under it)
    const fit = await page.evaluate(() => {
      const bar = document.querySelector(".jump");
      const r = bar?.getBoundingClientRect();
      const fixed = bar && getComputedStyle(bar).position === "fixed" && r.top > innerHeight / 2;
      const limit = fixed ? r.top : innerHeight;
      const tiles = [...document.querySelectorAll("#apps .lz__grid > li")];
      const low = Math.max(...tiles.map((t) => t.getBoundingClientRect().bottom));
      const today = document.querySelector('[data-qd="today"]').getBoundingClientRect();
      return { tiles: tiles.length, low: Math.round(low), limit: Math.round(limit), today: Math.round(today.height), dd: Boolean(document.querySelector('#overview .ddc--zone[data-qd="dudinh"]')) };
    });
    testInfo.annotations.push({ type: "first screen", description: JSON.stringify(fit) });
    expect(fit.tiles).toBeGreaterThan(0);
    expect(fit.dd, "Đu đỉnh zone on the overview page").toBe(true);
    expect(fit.low, `front door bottom ${fit.low} within ${fit.limit}`).toBeLessThanOrEqual(fit.limit);
    await shot(page, `card-today-first-screen-390-vi`);
    // tap opens, tap closes; the keyboard does the same
    await more.click();
    await expect(more).toHaveAttribute("aria-expanded", "true");
    await expect(card(page).locator(".today__full")).toBeVisible();
    await more.click();
    await expect(card(page).locator(".today__full")).toBeHidden();
    await more.focus();
    await page.keyboard.press("Enter");
    await expect(more).toHaveAttribute("aria-expanded", "true");
    await page.keyboard.press("Space");
    await expect(more).toHaveAttribute("aria-expanded", "false");
  });

  // CI on 99c56ca: with its fonts the lunar date wrapped beside the day's
  // mark in the fresh state only (571 vs 590.5 px at 390). Narrow phones
  // and English make every such line longer, so each width from 320 to the
  // tablet step compares loading with fresh, open, in both languages.
  test("narrow phones: loading keeps the open card's boxes in vi and en", async ({ browser }, testInfo) => {
    test.skip(!phone(testInfo), "phone layout");
    const parts = ["", ".today__line", ".alm", ".hours", ".wxrow", ".sky", ".count"];
    const measure = async (server, p, width) => {
      const ctx = await browser.newContext({ viewport: { width, height: 844 }, isMobile: true, hasTouch: true });
      const page = await ctx.newPage();
      await openToday(page, server, p);
      await page.locator("[data-qd-more]").click();
      await expect(card(page)).toHaveClass(/is-open/);
      await nextFrames(page);
      const out = {};
      for (const sel of parts) out[sel || "card"] = await box(sel ? card(page).locator(sel) : card(page));
      await ctx.close();
      return out;
    };
    const diffs = [];
    for (const width of [320, 360, 480, 759]) {
      for (const p of PAGES) {
        const ref = await measure(servers.fresh, p, width);
        const got = await measure(servers.loading, p, width);
        for (const k of Object.keys(ref)) {
          const d = boxDiff(got[k], ref[k]);
          if (d) diffs.push(`${width} ${p.lang} ${k}: ${d}`);
        }
      }
    }
    expect(diffs, "loading vs fresh").toEqual([]);
  });

  test("without script the whole card shows", async ({ browser }) => {
    const ctx = await browser.newContext({ javaScriptEnabled: false, viewport: { width: 390, height: 844 }, isMobile: true });
    const page = await ctx.newPage();
    await page.goto(new URL("/", servers.fresh.base).href);
    await expect(card(page).locator(".today__full")).toBeVisible();
    await expect(page.locator("[data-qd-more]")).toBeHidden();
    await ctx.close();
  });
});

test("nothing moves at rest", async ({ page }) => {
  await openToday(page, servers.fresh, PAGES[0]);
  await page.waitForTimeout(300);
  const running = await page.evaluate(
    () =>
      document
        .getAnimations()
        .filter((a) => a.playState === "running" && document.querySelector('[data-qd="today"]').contains(a.effect?.target)).length,
  );
  expect(running).toBe(0);
});
