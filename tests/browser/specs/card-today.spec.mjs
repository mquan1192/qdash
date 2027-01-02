// Today card (R1-09; contract A1, A2, B1, B2, B2a; R1-PLAN § 3 and § 5):
// with every source down the card still shows the clock, the dates, the
// computed lunar date and the sun times; each source block (day quality,
// weather now and its details, air, countdown) has its own state with the
// same box as fresh; the countdown always reaches Tết; Hợp and Kỵ stay
// Vietnamese on the English page; the phone shows two lines and the chevron
// opens the rest, and the first screen at 390 × 844 still holds the whole
// front door. Owner, 02/01/2027 (plan of the 1.10.0 audit): the weather
// stands in one place with its range, age and source, then four tiles, the
// rain as one sentence with six columns of mm only when they say something,
// the lunar date with its tag and no frame beside the sun, and Tết in a
// tile. Words come from the page, the island or /api/today, never from this
// file.

import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { ratio } from "../lib/contrast.mjs";
import { NOW, PAGES } from "../lib/fixture.mjs";
import { decodePng } from "../lib/png.mjs";
import { nextFrames, open, paneOpen, settle, shot } from "../lib/page.mjs";
import { assetUrl, startQdash } from "../lib/seed.mjs";
import { box, boxDiff, guardOrigin } from "../lib/states.mjs";

const require = createRequire(import.meta.url);
const AXE = require.resolve("axe-core/axe.min.js");
const MIN = 60_000;
const HOUR = 3_600_000;
/** Ids that fail at once (port 9): the first attempt ends `empty`. The holidays are computed: they have no address and cannot fail. */
const DOWN = "weather=http://127.0.0.1:9/x;almanac=http://127.0.0.1:9/x;markets=never;dudinh=never;news=never";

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
  empty: { server: "empty", at: NOW, state: { almanac: "empty", weather: "empty", air: "empty", holidays: "fresh" } },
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
    const states = Object.fromEntries(Object.keys(CASES.empty.state).map((k) => [k, t[k].state]));
    if (Object.entries(CASES.empty.state).every(([k, s]) => states[k] === s)) break;
    if (Date.now() > until) throw new Error(`sources stay ${JSON.stringify(states)}`);
    await new Promise((r) => setTimeout(r, 200));
  }
});
test.afterAll(async () => {
  await Promise.all(Object.values(servers).map((s) => s?.stop()));
});

const card = (page) => page.locator('[data-qd="today"]');
const blocks = (page, src) => card(page).locator(`[data-qd-src="${src}"]`);
const phone = (testInfo) => testInfo.project.name === "390";
/** The parts with a box of their own (.aqi, .wxmore and .alm lay their parts out in the row's grid). */
const BOXES = [".wxnow", ".wxsub", ".stats", ".stat--air", ".hours", ".tday", ".sky", ".count"];
/** What the sky says of the sun, as shown: the next event first. */
const sunSays = (page) =>
  card(page)
    .locator(".sky__t")
    .evaluateAll((ps) => ps.filter((p) => p.checkVisibility()).sort((a, b) => a.getBoundingClientRect().top - b.getBoundingClientRect().top).map((p) => p.textContent.trim()));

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
  await paneOpen(page);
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

/**
 * The boxes of the card and its parts. The rain's columns stand only while
 * there is rain to draw (owner, 02/01/2027), so the rain row, and a phone's
 * card, are measured without them. On a desktop the card is as tall as the
 * overview's row and its lower rows share what is left (desk.css, today.css):
 * `room` is the height the columns take there.
 */
async function boxes(page) {
  const out = { card: await box(card(page)) };
  for (const sel of BOXES) out[sel] = await box(card(page).locator(sel));
  const chart = await card(page)
    .locator(".hours")
    .evaluate((h) => {
      const c = h.querySelector(".hours__c");
      return c.checkVisibility() ? c.getBoundingClientRect().height + parseFloat(getComputedStyle(h).rowGap) : 0;
    });
  out[".hours"].height -= chart;
  if (page.viewportSize().width < 760) out.card.height -= chart;
  else out.card.room = chart;
  return out;
}

/**
 * Before the first calculation the countdown names the config's occasions,
 * and a name of more lines makes its row taller: leaves that height out (a
 * phone's card is as tall as its content, so there too), not the row's place.
 */
function sameNames(got, ref, phone) {
  for (const b of [got, ref]) {
    if (phone) b.card.height -= b[".count"].height;
    b[".count"].height = 0;
  }
}

/**
 * The parts of `got` whose box differs from `ref`'s, as text. Where the
 * columns leave a desktop's card, the card may give their height back and
 * the rows that share it may take some, never more than that height.
 */
function moved(got, ref) {
  const out = [];
  const room = (ref.card.room || 0) - (got.card.room || 0);
  for (const k of Object.keys(ref)) {
    const more = got[k].height - ref[k].height;
    const free = k === "card" ? more <= 0 && -more <= room : [".hours", ".tday", ".sky", ".count"].includes(k) && more >= 0 && more <= room;
    if (room > 0 && free && Math.abs(got[k].width - ref[k].width) <= 1) continue;
    const d = boxDiff(got[k], ref[k]);
    if (d) out.push(`${k}: ${d}`);
  }
  return out;
}

/**
 * Pairs of visible parts of the weather that cover each other (the badges,
 * the air's label and value, the range and the credit link), as text.
 */
async function overlaps(page) {
  return card(page).evaluate((root) => {
    const parts = [".wxsub .tb__v", ".wxsub .live__badge", ".wxsub .live__age", ".wxsub .cred__a", ".stat--air .stat__k", ".stat--air .tb__v", ".aqi .live__badge"]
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
      await expect(card(page).locator('.alm__tag [data-qd-text="quality"]')).toHaveText(api.almanac.text.quality);
      await expect(card(page).locator('.wxsub [data-qd-text="range"]')).toHaveText(api.weather.text.range);
      for (const k of ["aqi", "aqi_word", "uv", "uv_max"]) await expect(card(page).locator(`.aqi [data-qd-text="${k}"]`)).toHaveText(api.air.text[k]);
      for (const k of ["humidity", "wind"]) await expect(card(page).locator(`.wxmore [data-qd-text="${k}"]`)).toHaveText(api.weather.text[k]);
      await expect(card(page).locator(".alm")).toHaveAttribute("data-q", api.almanac.text.q);
      await expect(card(page).locator(".aqi")).toHaveAttribute("data-aqi", api.air.text.aqi_key);
      await expect(card(page).locator("[data-qd-glyph]")).toHaveAttribute("href", `#tg-${api.weather.text.sky_key}`);
      // the feed's sun times (fresh) under the arc; in daytime the sunset leads
      expect(await sunSays(page)).toEqual([expect.stringContaining(hm(api.sun.sunset)), expect.stringContaining(hm(api.sun.sunrise))]);
      // countdown: Tết first in its tile, then the next two holidays, each
      // with its name whole (or cut with its title), its date and its days
      const rows = card(page).locator(".count__l li");
      await expect(rows).toHaveCount(3);
      await expect(rows.first()).toHaveClass(/count__tet/);
      for (const k of ["tet_n", "tet_say", "tet_date"]) await expect(rows.first().locator(`[data-qd-text="${k}"]`)).toHaveText(api.holidays.text[k]);
      for (const i of [0, 1]) {
        const row = rows.nth(i + 1);
        await expect(row.locator("b")).toHaveText(api.holidays.text[`c${i}`]);
        await expect(row.locator("b")).toHaveAttribute("title", api.holidays.text[`c${i}`]);
        await expect(row.locator(`[data-qd-text="c${i}_date"]`)).toHaveText(api.holidays.text[`c${i}_date`]);
        await expect(row.locator(`[data-qd-text="c${i}_left"]`)).toHaveText(api.holidays.text[`c${i}_left`]);
      }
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
    // titled groups with short lists (owner, 21/12/2026 20:30): the lunar
    // date, season and solar term, the six auspicious hours, the moon
    const heads = pop.locator(".pop__grp > h4");
    expect(await heads.count()).toBeGreaterThanOrEqual(4);
    for (const g of await pop.locator(".pop__grp").all()) expect(await g.locator("li").count(), "a group lists something").toBeGreaterThan(0);
    await expect(pop.locator(".pop__hours li")).toHaveCount(6);
    await expect(pop.locator(".pop__grp").nth(1).locator("li")).toHaveCount(2);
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
  expect(await sunSays(page)).toEqual([expect.stringContaining(hm(api.sun.sunset)), expect.stringContaining(hm(api.sun.sunrise))]);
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
        if (c.state.holidays === "pending") sameNames(got, ref, phone(testInfo));
        expect(moved(got, ref), `${name} against fresh`).toEqual([]);
        const wx = card(page).locator(".wxsub");
        const tiles = card(page).locator(".wxmore");
        const rain = card(page).locator(".hours");
        const alm = card(page).locator(".alm");
        const st = c.state;
        if (st.weather === "pending") {
          await expect(card(page).locator(".wxnow")).toHaveAttribute("aria-busy", "true");
          await expect(card(page).locator(".wxnow .tb__skel")).toBeVisible();
          await expect(wx.locator(".tb__skel")).toBeVisible();
          await expect(tiles.locator(".tb__skel").first()).toBeVisible();
          await expect(rain.locator(".tb__skel")).toBeVisible();
          await expect(rain.locator(".hours__c")).toBeHidden();
        } else if (st.weather === "stale") {
          // values stay, with "cũ · N" on the weather and on the AQI
          await expect(card(page).locator(".wxnow .tb__v")).toBeVisible();
          await expect(wx.locator(".tb__v")).toBeVisible();
          await expect(tiles.locator(".tb__v").first()).toBeVisible();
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
          await expect(wx.locator(".tb__v")).toBeHidden();
          for (const dash of await card(page).locator(".stats .tb__dash").all()) await expect(dash).toBeVisible();
          await expect(rain.locator(".hours__c")).toBeHidden();
          await expect(rain.locator(".tb__msg")).toBeVisible();
          await expect(rain.locator(".tb__msg").getByRole("button")).toBeVisible();
          await expect(wx.locator(".wxsub__src a")).toHaveAttribute("href", "https://open-meteo.com/");
          await expect(card(page).locator(".aqi .tb__msg")).toBeVisible();
        }
        if (st.almanac === "pending") {
          await expect(alm.locator(".tb__skel")).toBeVisible();
        } else if (st.almanac === "expired" || st.almanac === "empty") {
          await expect(alm.locator(".tb__msg")).toBeVisible();
          await expect(alm.locator(".tb__msg a")).toHaveAttribute("href", "https://qhome.cloud/khk/");
          await expect(alm.locator(".alm__tag")).toBeHidden();
          await expect(alm.locator(".alm__yj")).toBeHidden();
        } else {
          await expect(alm.locator(".alm__tag")).toBeVisible();
          await expect(alm.locator(".alm__yj")).toBeVisible();
        }
        // computed: whatever the sources do
        await expect(alm.locator(".lunar__d")).toBeVisible();
        await expect(card(page).locator(".sky__t").first()).toBeVisible();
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
// badge, worded "AQI cũ · N", in the place of its label; nothing covers the
// credit.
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
    await expect(aqi.locator(".stat--air .stat__k")).toBeHidden();
    await expect(card(page).locator(".wxsub .live__badge")).toBeVisible();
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
  await expect(card(page).locator(".wxsub .live__badge")).toBeVisible();
  await expect(card(page).locator(".alm")).toHaveAttribute("data-state", "fresh");
  const got = await boxes(page);
  expect(moved(got, ref), "offline against fresh").toEqual([]);
  await shot(page, `states-today-offline-${testInfo.project.name}-vi`, { locator: card(page) });
  // past local midnight, still offline: the day's quality gives way to the message
  await page.clock.fastForward(13 * HOUR);
  await page.clock.runFor(20_000);
  for (const node of await blocks(page, "almanac").all()) await expect(node).toHaveAttribute("data-state", "expired");
  await expect(card(page).locator(".alm .tb__msg")).toBeVisible();
  await expect(card(page).locator(".lunar__d")).toBeVisible();
  expect(outside).toEqual([]);
});

test("the sun's arc and its two sentences follow the clock", async ({ page }, testInfo) => {
  await page.clock.install({ time: new Date(NOW) });
  await open(page, new URL("/", servers.fresh.base).href, { theme: "light", at: null });
  await page.clock.runFor(3000);
  await ready(page);
  await expand(page, testInfo);
  const sky = card(page).locator("[data-qd-sky]");
  const [rise, set, tomorrow] = await sky.locator(".sky__t").allTextContents();
  await expect(sky).toHaveAttribute("data-next", "set");
  expect(await sunSays(page)).toEqual([set, rise]);
  const before = Number(await sky.locator(".arc__sun").getAttribute("cx"));
  // 10:12 → 18:12 local: past sunset, tomorrow's sunrise leads
  await page.clock.fastForward(8 * HOUR);
  await page.clock.runFor(2 * MIN);
  await expect(sky).toHaveAttribute("data-next", "tomorrow");
  expect(await sunSays(page)).toEqual([tomorrow, set]);
  await expect(sky.locator(".arc__sun")).toHaveClass(/arc__sun--down/);
  expect(Number(await sky.locator(".arc__sun").getAttribute("cx"))).toBeGreaterThan(before);
});

// Owner, 02/01/2027 (C2 of the plan): no frame round the day; the lunar
// date carries a tag in the day's ink (gold or red) and the sun stands at
// the row's end. Every text of the row 4.5:1 on what is behind it, in both
// themes and for both kinds of day.
test.describe("day row", () => {
  for (const theme of ["light", "dark"]) {
    test(`no frame, the tag beside the lunar date, the sun at the end ${theme}`, async ({ page }, testInfo) => {
      await openToday(page, servers.fresh, PAGES[0], { theme });
      await expand(page, testInfo);
      for (const q of ["hoang-dao", "hac-dao"]) {
        await card(page).locator(".alm").evaluate((el, q) => {
          el.dataset.q = q;
        }, q);
        await card(page).locator(".tday").scrollIntoViewIfNeeded();
        await nextFrames(page);
        const m = await card(page).locator(".tday").evaluate((row) => {
          const rgb = (c) => c.match(/[\d.]+/g).slice(0, 3).map(Number);
          const r = (sel) => {
            const b = row.querySelector(sel).getBoundingClientRect();
            return { left: b.left, right: b.right, top: b.top, bottom: b.bottom };
          };
          return {
            row: row.getBoundingClientRect().right,
            alm: getComputedStyle(row.querySelector(".alm")).display,
            sky: r(".sky"),
            date: r(".lunar__d"),
            tag: r(".alm__tag"),
            yiji: r(".alm__yj"),
            inks: [".alm__tag", ".lunar__d", ".lunar__c", ".alm__yj p", ".alm__yj b", ".sky__t"].map((sel) => [sel, rgb(getComputedStyle(row.querySelector(sel)).color)]),
          };
        });
        expect(m.alm, "no box, so no frame, round the day").toBe("contents");
        expect(Math.abs(m.row - m.sky.right), "the sun ends the row").toBeLessThanOrEqual(1);
        expect(m.tag.right, "the tag keeps clear of the sun").toBeLessThanOrEqual(m.sky.left);
        expect(m.tag.top).toBeGreaterThanOrEqual(m.date.top);
        expect(m.tag.bottom, "the tag stands in the date's lines").toBeLessThanOrEqual(m.date.bottom + 1);
        const png = decodePng(await page.screenshot({ animations: "disabled" }));
        const px = (x, y) => {
          const i = (Math.round(y) * png.width + Math.round(x)) * 3;
          return [png.rgb[i], png.rgb[i + 1], png.rgb[i + 2]];
        };
        // behind the tag's word, and in the gap between the day and the sun
        const inTag = px(m.tag.left + 5, (m.tag.top + m.tag.bottom) / 2);
        const gap = px(m.sky.left - 6, (m.date.top + m.date.bottom) / 2);
        for (const [sel, ink] of m.inks) expect(ratio(ink, sel === ".alm__tag" ? inTag : gap), `${q} ${sel}`).toBeGreaterThanOrEqual(4.5);
        await shot(page, `card-today-day-${q}-${testInfo.project.name}-${theme}`, { locator: card(page).locator(".tday") });
      }
    });
  }
});

// Owner, 02/01/2027 (C1 of the plan): the rain is one sentence; six
// columns, one per hour with the mm above and the hour under it, stand only
// when there is rain to draw; the wettest in the deep ink. One sentence for
// a screen reader, the columns hidden from it.
test("rain: the sentence with its columns, then the sentence alone when it is almost dry", async ({ page }, testInfo) => {
  await openToday(page, servers.fresh, PAGES[0]);
  await expand(page, testInfo);
  const api = await page.evaluate(async () => (await fetch("/api/today?lang=vi")).json());
  const text = api.weather.text;
  const hours = card(page).locator(".hours");
  const cols = hours.locator(".hours__l li");
  for (const k of ["strip_say", "strip_in", "strip_hint"]) await expect(hours.locator(`[data-qd-text="${k}"]`)).toHaveText(text[k]);
  expect(text.strip_dry, "the seed has rain to draw").toBe("0");
  await expect(cols).toHaveCount(6);
  await expect(hours.locator(".hours__l")).toHaveAttribute("aria-hidden", "true");
  await expect(hours).toHaveAttribute("data-top", text.strip_top);
  const got = await cols.evaluateAll((lis) =>
    lis.map((li) => ({
      v: li.querySelector(".hours__v").textContent.trim(),
      h: li.querySelector(".hours__h").textContent.trim(),
      l: Number(li.dataset.l),
      bar: li.querySelector(".hours__bar").getBoundingClientRect().height,
      foot: li.querySelector(".hours__bar").getBoundingClientRect().bottom,
      shown: getComputedStyle(li.querySelector(".hours__v")).visibility === "visible",
    })),
  );
  for (const [i, c] of got.entries()) {
    expect(c.v).toBe(text[`hr_v${i}`]);
    expect(c.h).toBe(text[`hr_h${i}`]);
    expect(String(c.l)).toBe(text[`hr_l${i}`]);
    expect(c.shown, "the value shows at 390 px too").toBe(true);
  }
  expect(Math.max(...got.map((c) => c.foot)) - Math.min(...got.map((c) => c.foot)), "one baseline").toBeLessThanOrEqual(0.5);
  for (let i = 1; i < got.length; i++) if (got[i].l > got[i - 1].l) expect(got[i].bar).toBeGreaterThan(got[i - 1].bar);
  const top = Number(text.strip_top);
  expect(got[top].bar).toBe(Math.max(...got.map((c) => c.bar)));
  expect((await hours.locator(".hours__c").boundingBox()).height, "about 70 px, 62 on a window under 1000 px high").toBeGreaterThanOrEqual(62);
  // an almost dry spell through the live path: the words alone
  const before = await hours.boundingBox();
  const url = assetUrl("js/core/live.js");
  await page.evaluate(
    async ({ url, env }) => {
      const live = await import(url);
      live.apply(document.querySelector(".hours"), { ...env, text: { ...env.text, strip_dry: "1", strip_say: "Hầu như không mưa" } });
    },
    { url, env: api.weather },
  );
  await expect(hours).toHaveAttribute("data-dry", "1");
  await expect(hours.locator(".hours__c")).toBeHidden();
  await expect(hours.locator('[data-qd-text="strip_say"]')).toHaveText("Hầu như không mưa");
  await expect(hours.locator(".hours__hint")).toBeVisible();
  expect((await hours.boundingBox()).height, "the row gives the columns' height back").toBeLessThan(before.height - 40);
  // where the two parts do not fit on one line, both start at the left
  const left = await hours.locator("[data-qd-text=strip_say], .hours__hint").evaluateAll((els) => els.map((e) => e.getBoundingClientRect()).map((r) => [r.left, r.top]));
  if (Math.abs(left[0][1] - left[1][1]) > 10) expect(Math.abs(left[0][0] - left[1][0]), "the second line starts under the first").toBeLessThanOrEqual(1);
  await shot(page, `card-today-rain-dry-${testInfo.project.name}`, { locator: hours });
  // and no rain at all: no hour stands out, the sentence has no second part
  await page.evaluate(
    async ({ url, env }) => {
      const live = await import(url);
      live.apply(document.querySelector(".hours"), { ...env, text: { ...env.text, strip_dry: "1", strip_top: "", strip_say: "Không mưa", strip_hint: "" } });
    },
    { url, env: api.weather },
  );
  await expect(hours).toHaveAttribute("data-top", "");
  await expect(hours.locator('[data-qd-text="strip_say"]')).toHaveText("Không mưa");
  await expect(hours.locator(".hours__hint")).toBeEmpty();
  await expect(hours.locator(".hours__c")).toBeHidden();
});

// Owner 21/12 23:52, item 5: each column stands in a light track of the
// full height (the low and the high end show), subtle but visible against
// the card, and the column clears 3:1 against its track; light by day,
// light under the night sky and dark.
test.describe("rain track", () => {
  for (const mode of [
    { theme: "light", sky: null },
    { theme: "light", sky: "night" },
    { theme: "dark", sky: null },
  ]) {
    test(`full-height tracks, columns 3:1 against them, ${mode.theme}${mode.sky ? ` ${mode.sky} sky` : ""}`, async ({ page }, testInfo) => {
      await openToday(page, servers.fresh, PAGES[0], { theme: mode.theme });
      await expand(page, testInfo);
      if (mode.sky) await page.evaluate((sky) => (document.documentElement.dataset.sky = sky), mode.sky);
      const hours = card(page).locator(".hours");
      await hours.scrollIntoViewIfNeeded();
      await nextFrames(page);
      const cols = await hours.locator(".hours__l li").evaluateAll((lis) =>
        lis.map((li) => {
          const r = li.getBoundingClientRect();
          const bar = li.querySelector(".hours__bar").getBoundingClientRect();
          const track = getComputedStyle(li, "::before");
          const rows = getComputedStyle(li).gridTemplateRows.split(" ").map(parseFloat);
          return {
            x: (bar.left + bar.right) / 2,
            barTop: bar.top,
            barBottom: bar.bottom,
            barH: bar.height,
            trackH: parseFloat(track.height),
            trackW: parseFloat(track.width),
            cell: rows[1],
            cellTop: r.top + rows[0] + parseFloat(getComputedStyle(li).rowGap),
          };
        }),
      );
      const png = decodePng(await page.screenshot({ animations: "disabled" }));
      const px = (x, y) => {
        const i = (Math.round(y) * png.width + Math.round(x)) * 3;
        return [png.rgb[i], png.rgb[i + 1], png.rgb[i + 2]];
      };
      let measured = 0;
      const seen = [];
      for (const [i, c] of cols.entries()) {
        expect(Math.abs(c.trackH - c.cell), `column ${i}: the track is the column's full height`).toBeLessThanOrEqual(0.5);
        const track = px(c.x, c.cellTop + 3);
        const beside = px(c.x + c.trackW / 2 + 4, c.cellTop + 3);
        const t = ratio(track, beside);
        expect(t, `column ${i}: the track shows on the card`).toBeGreaterThanOrEqual(1.1);
        expect(t, `column ${i}: the track stays subtle`).toBeLessThan(2);
        if (c.barH < 6) continue;
        measured += 1;
        const col = px(c.x, (c.barTop + c.barBottom) / 2);
        expect(ratio(col, track), `column ${i} against its track`).toBeGreaterThanOrEqual(3);
        seen.push(`${i}: column ${ratio(col, track).toFixed(2)}, track ${t.toFixed(2)}`);
      }
      testInfo.annotations.push({ type: "rain track", description: seen.join("; ") });
      expect(measured, "columns tall enough to sample").toBeGreaterThan(0);
      await shot(page, `card-today-rain-track-${testInfo.project.name}-${mode.theme}${mode.sky ? `-${mode.sky}` : ""}`, { locator: hours });
    });
  }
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
    const measure = async (server, p, width) => {
      const ctx = await browser.newContext({ viewport: { width, height: 844 }, isMobile: true, hasTouch: true });
      const page = await ctx.newPage();
      await openToday(page, server, p);
      await page.locator("[data-qd-more]").click();
      await expect(card(page)).toHaveClass(/is-open/);
      await nextFrames(page);
      const out = { ...(await boxes(page)), ".today__line": await box(card(page).locator(".today__line")) };
      await ctx.close();
      return out;
    };
    const diffs = [];
    for (const width of [320, 360, 480, 759]) {
      for (const p of PAGES) {
        const ref = await measure(servers.fresh, p, width);
        const got = await measure(servers.loading, p, width);
        sameNames(got, ref, true);
        for (const d of moved(got, ref)) diffs.push(`${width} ${p.lang} ${d}`);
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
