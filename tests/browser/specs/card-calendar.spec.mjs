// Calendar card (R1-10; contract B1a, B1b; R1-PLAN § 3 and § 5): the
// current month in the first HTML (a 6 × 7 role="grid" table, today
// marked, holidays marked, "1/11" on a lunar month start), other months on
// demand in the same box, a failed month with "Thử lại" that leaves the
// shown month intact, arrow-key movement, the selected day's card beside the
// month (since 1.11.0; a panel before): what is computed for any day, with
// what the seeded almanac says for today alone, also without script;
// Hợp and Kỵ in Vietnamese on the English page, and the § 5 cells of the
// grid and of the day details. A five-week month hides the sixth row and
// the other rows share its height: another month never changes the month's
// box, and neither does another day; the rows change with the click or key,
// never later (CLS 0). The day's mark has the overview day pill's colours.
// Words come from the island and the page, never from this file.

import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { PAGES, THEMES } from "../lib/fixture.mjs";
import { island, nextFrames, open, paneOpen, settle, shot } from "../lib/page.mjs";
import { startQdash } from "../lib/seed.mjs";
import { box, boxDiff, fill, guardOrigin } from "../lib/states.mjs";

const require = createRequire(import.meta.url);
const AXE = require.resolve("axe-core/axe.min.js");
/** The day after the seed: its almanac (for 17/12) has expired. */
const NEXT_DAY = "2026-12-18T03:12:00Z";

const servers = {};
test.beforeAll(async () => {
  // fresh: the seeded almanac and holidays; error: the day after (expired);
  // loading: no data, never fetched; empty: no data, the almanac read fails
  [servers.fresh, servers.error, servers.loading, servers.empty] = await Promise.all([
    startQdash({ seed: "fresh" }),
    startQdash({ seed: "fresh", now: NEXT_DAY }),
    startQdash({ seed: null }),
    startQdash({ seed: null, sources: "almanac=http://127.0.0.1:9/;holidays=never;weather=never;markets=never;dudinh=never;news=never" }),
  ]);
  // the failed read leaves `empty` once the first attempt is over
  const until = Date.now() + 15_000;
  for (;;) {
    const t = await (await fetch(`${servers.empty.base}/api/today`)).json();
    if (t.almanac.state === "empty") break;
    if (Date.now() > until) throw new Error(`almanac stays ${t.almanac.state}`);
    await new Promise((r) => setTimeout(r, 200));
  }
});
test.afterAll(async () => {
  await Promise.all(Object.values(servers).map((s) => s?.stop()));
});

const card = (page) => page.locator('[data-qd="calendar"]');
const sheet = (page) => page.locator(".cal__m");
const grid = (page) => page.locator("[data-cal-grid]");
const cell = (page, date) => page.locator(`[data-cal-grid] td[data-date="${date}"]`);
const day = (page) => page.locator(".cal__day");
/** What QMystic says of today (Hợp, Kỵ, directions, element): a live part of the day's card. */
const mystic = (page) => page.locator(".cal__qm");
const width = (testInfo) => testInfo.project.name;

async function openCal(page, server, p, opts = {}) {
  const outside = await guardOrigin(page, new URL(server.base).origin);
  await open(page, new URL(p.path, server.base).href, opts);
  await settle(page);
  await card(page).scrollIntoViewIfNeeded();
  return outside;
}

/** Waits until features/calendar.js runs (it starts when the card is visible). */
async function ready(page) {
  await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("calendar"));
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

const title = (words, month) => {
  const [y, m] = month.split("-");
  return fill(words.months[Number(m) - 1], { year: y });
};

// axe is injected as a script tag: CSP (Trusted Types) is bypassed only in
// the tests that run it
test.describe("first HTML", () => {
  test.use({ bypassCSP: true });
  for (const p of PAGES) {
    for (const theme of THEMES) {
      test(`grid, today and details ${p.path} ${theme}`, async ({ page }, testInfo) => {
        const outside = await openCal(page, servers.fresh, p, { theme });
        await ready(page);
        const words = (await island(page)).calendar;
        await expect(card(page)).toHaveAttribute("data-month", "2026-12");
        await expect(page.locator("#cal-h")).toHaveText(title(words, "2026-12"));
        await expect(grid(page)).toHaveAttribute("role", "grid");
        await expect(grid(page).locator("tbody td")).toHaveCount(42);
        await expect(grid(page).locator("tbody tr")).toHaveCount(6);
        // December 2026 spans five weeks: the sixth row is hidden, the five
        // others share the table's height (no empty band)
        await expect(grid(page).locator("tbody tr[hidden]")).toHaveCount(1);
        const rows = await grid(page).locator("tbody tr:not([hidden])").evaluateAll((trs) => trs.map((tr) => tr.getBoundingClientRect().height));
        expect(rows).toHaveLength(5);
        // (a table hands out whole pixels, over cells of a broken height)
        expect(Math.max(...rows) - Math.min(...rows), "equal rows").toBeLessThanOrEqual(1.1);
        // today: current, the only cell in the tab order, lunar 9/11
        const today = cell(page, "2026-12-17");
        await expect(today).toHaveAttribute("aria-current", "date");
        await expect(today).toHaveClass(/is-today/);
        await expect(grid(page).locator('td[tabindex="0"]')).toHaveCount(1);
        await expect(today.locator(".cal__l")).toHaveText("9");
        // a day's name is its own text: both numbers and the words between
        expect(await today.textContent()).toContain(fill(words.lunar, { d: 9, m: 11 }));
        // 9/12 opens lunar month 11; 25/12 is a holiday with its name
        await expect(cell(page, "2026-12-09").locator(".cal__l")).toHaveText("1/11");
        // numbers (owner, 20/12/2026 21:23 VN): the day 24 px, the lunar day
        // 13 px; centred under the day since 02/01/2027 (1.10.1). Every
        // glyph inside its cell and the two never touch, in the widest case
        // ("1/11"), today and on a holiday: at 1440 px its short name stands
        // under both (1.11.0), on a phone a red line runs along the cell's
        // foot, clear of both
        const sizes = await page.evaluate(() => {
          const px = (el) => getComputedStyle(el).fontSize;
          const td = document.querySelector('[data-cal-grid] td[data-date="2026-12-09"]');
          return [px(td.querySelector(".cal__s")), px(td.querySelector(".cal__l"))];
        });
        expect(sizes, "day and lunar day font sizes").toEqual(["24px", "13px"]);
        const fit = await page.evaluate(() => {
          const text = (el) => {
            const r = document.createRange();
            r.selectNodeContents(el);
            return r.getBoundingClientRect();
          };
          const out = [];
          for (const date of ["2026-12-09", "2026-12-17", "2026-12-25", "2026-12-31"]) {
            const td = document.querySelector(`[data-cal-grid] td[data-date="${date}"]`);
            const c = td.getBoundingClientRect();
            const s = text(td.querySelector(".cal__s"));
            const l = text(td.querySelector(".cal__l"));
            const inside = (r) => r.left >= c.left - 0.5 && r.right <= c.right + 0.5 && r.top >= c.top - 0.5 && r.bottom <= c.bottom + 0.5;
            // (the boxes are the fonts' loose line boxes: a few px of overlap is empty ascender space)
            const dy = Math.round((s.bottom - l.top) * 10) / 10;
            const mid = (r) => r.left + r.width / 2;
            const n = td.querySelector(".cal__n");
            const name = n?.textContent && getComputedStyle(n).display !== "none" ? text(n) : null;
            const line = td.classList.contains("is-hol") && !name ? c.bottom - 2 : c.bottom;
            out.push({
              date,
              inside: inside(s) && inside(l),
              under: Math.abs(mid(l) - mid(s)) <= 1 && l.top > s.top,
              apart: dy <= 7,
              dy,
              foot: line - (l.bottom - 2),
              name: name && { words: n.textContent, under: l.bottom - name.top, foot: c.bottom - name.bottom, mid: Math.abs(mid(name) - mid(s)) },
              drawn: getComputedStyle(td, "::after").content !== "none",
            });
          }
          return out;
        });
        for (const f of fit) {
          expect(f.inside, `${f.date}: both numbers inside the cell`).toBe(true);
          expect(f.under, `${f.date}: the lunar day centred under the day`).toBe(true);
          expect(f.foot, `${f.date}: the lunar day clear of the holiday line`).toBeGreaterThanOrEqual(0);
          expect(f.apart, `${f.date}: the two numbers do not touch (overlap ${f.dy} px)`).toBe(true);
        }
        const xmas = fit.find((f) => f.date === "2026-12-25");
        if (width(testInfo) === "1440") {
          expect(xmas.name.words, "the holiday's short name").toBe(words.hol["le-giang-sinh"][2]);
          expect(xmas.name.under, "under the lunar day").toBeLessThanOrEqual(5);
          expect(xmas.name.foot, "inside the cell").toBeGreaterThanOrEqual(-1);
          expect(xmas.name.mid, "centred").toBeLessThanOrEqual(1);
        } else expect(xmas.name, "no room for a name on a phone").toBeNull();
        expect(xmas.drawn, "the red line where there is no name").toBe(width(testInfo) !== "1440");
        // a gold dot on each auspicious day, 3:1 on the card, and none else:
        // at the day's shoulder, on a phone beside the lunar day
        const dots = await grid(page).locator("td[data-date]").evaluateAll((tds) =>
          tds.map((td) => {
            const [s, l] = [".cal__s", ".cal__l"].map((q) => getComputedStyle(td.querySelector(q), "::after").content !== "none");
            return { good: td.dataset.x.startsWith("good|"), dot: innerWidth < 760 ? l && !s : s && !l };
          }),
        );
        expect(dots.filter((d) => d.good !== d.dot), "gold dots against the days' facts").toEqual([]);
        expect(dots.filter((d) => d.dot).length, "auspicious days in the month").toBeGreaterThanOrEqual(10);
        await expect(sheet(page).locator(".cal__legend")).toBeVisible();
        // the legend shows the red line where the month has one
        expect(await sheet(page).locator(".cal__kh").isVisible(), "the line in the legend").toBe(xmas.drawn);
        expect(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth), "no horizontal overflow").toBe(true);
        await expect(cell(page, "2026-12-25")).toHaveClass(/is-hol/);
        expect(await cell(page, "2026-12-25").textContent()).toContain(words.hol["le-giang-sinh"][0]);
        // the day's card: today's date, its mark, what the almanac says, what
        // is computed, the "Mở lịch" link
        await expect(mystic(page)).toHaveAttribute("data-state", "fresh");
        await expect(day(page)).toHaveAttribute("data-tone", "good");
        await expect(day(page).locator(".cal__tone")).toBeVisible();
        // the mark wears the ink of the overview day tag (gold for hoàng đạo)
        const inks = await page.evaluate(() =>
          [".alm__tag", ".cal__tone"].map((q) => getComputedStyle(document.querySelector(q)).color),
        );
        expect(inks[1], "tag ink").toBe(inks[0]);
        await expect(page.locator(".cal__foot a")).toHaveAttribute("href", "https://qhome.cloud/khk/");
        // Hợp and Kỵ stay Vietnamese on the English page (owner, 18/12)
        const acts = mystic(page).locator(".live__value dd");
        await expect(acts).toHaveCount(4);
        for (const [i, a] of (await acts.all()).entries()) {
          if (p.lang === "en" && i < 2) await expect(a).toHaveAttribute("lang", "vi");
          else expect(await a.getAttribute("lang")).toBeNull();
        }
        // good hours, can chi, trực, tomorrow: words in each
        const facts = day(page).locator(":scope > .cal__dl dd");
        await expect(facts).toHaveCount(4);
        for (const f of await facts.all()) await expect(f).not.toBeEmpty();
        expect(await axe(page, '[data-qd="calendar"]'), "serious or critical axe violations").toEqual([]);
        await shot(page, `card-calendar-${width(testInfo)}-${p.lang}-${theme}`, { locator: card(page) });
        expect(outside, "requests outside the test server").toEqual([]);
      });
    }
  }
});

test("the day's card shows the day pressed; what is for today alone leaves with another day", async ({ page }, testInfo) => {
  await openCal(page, servers.fresh, PAGES[0]);
  await ready(page);
  const words = (await island(page)).calendar;
  const head = page.locator("[data-cal-sel]");
  const shown = () => day(page).evaluate((d) => [d.dataset.tone, ...[...d.querySelectorAll("[data-cal-v]")].map((v) => v.textContent)].join("|"));
  const facts = (date) => cell(page, date).getAttribute("data-x");
  const first = { head: await head.textContent(), all: await shown() };
  expect(first.all, "today as the server wrote it").toBe(await facts("2026-12-17"));
  const ref = await box(sheet(page));
  for (const date of ["2026-12-25", "2026-12-07", "2026-12-22"]) {
    await cell(page, date).click();
    await expect(cell(page, date)).toHaveAttribute("aria-selected", "true");
    await expect(head).toHaveText(`${words.wd[new Date(date).getUTCDay()]}, ${(await cell(page, date).textContent()).split(",")[0]}`);
    expect(await shown(), date).toBe(await facts(date));
    await expect(mystic(page), "QMystic speaks of today only").toBeHidden();
    await expect(day(page).locator(":scope > .cal__dl")).toBeVisible();
    expect(boxDiff(await box(sheet(page)), ref), `${date}: the month stays where it is`).toBe("");
  }
  // 22/12: a day to remember and a solar term; 25/12: a holiday, named in full
  await expect(page.locator("[data-cal-extra]")).toHaveText(`${words.hol["ngay-thanh-lap-quan-doi-nhan-dan-viet-nam"][0]}, ${words.terms["dong-chi"]}`);
  await cell(page, "2026-12-25").click();
  await expect(page.locator("[data-cal-extra]")).toHaveText(words.hol["le-giang-sinh"][0]);
  await shot(page, `card-calendar-day-${width(testInfo)}-vi`, { locator: card(page) });
  // 7/12 begins a solar month: no mark, no trực, and no empty line for them
  await cell(page, "2026-12-07").click();
  await expect(day(page).locator(".cal__tone")).toBeHidden();
  const rows = await day(page).locator(":scope > .cal__dl > div").evaluateAll((all) => all.map((x) => [x.lastElementChild.textContent !== "", x.getBoundingClientRect().height > 0]));
  for (const [full, seen] of rows) expect(seen, "a line is shown when it has words").toBe(full);
  // back to today: as it was
  await page.locator('[data-cal-go="0"]').click();
  await expect(head).toHaveText(first.head);
  expect(await shown()).toBe(first.all);
  await expect(mystic(page)).toBeVisible();
  expect(boxDiff(await box(sheet(page)), ref), "today again").toBe("");
  // a day of another month has its facts too (from /api/calendar)
  await page.locator('[data-cal-go="1"]').click();
  await expect(page.locator("#cal-h")).toHaveText(title(words, "2027-01"));
  expect(await shown(), "1 January").toBe(await facts("2027-01-01"));
  expect((await facts("2027-01-01")).split("|")).toHaveLength(7);
  expect(boxDiff(await box(sheet(page)), ref), "another month").toBe("");
});

test("the heading row stays inside the card, and the month keeps its box for every day and month", async ({ browser }, testInfo) => {
  test.skip(width(testInfo) !== "1440", "desktop sizes, once");
  test.setTimeout(120_000);
  for (const p of PAGES) for (const [w, h, big] of [[1000, 768, 0], [1000, 768, 1], [1024, 768, 1], [1200, 800, 1], [1280, 600, 0], [1366, 768, 1]]) {
    const ctx = await browser.newContext({ viewport: { width: w, height: h }, reducedMotion: "reduce" });
    await ctx.addCookies([{ name: "qhome_ui", value: `l${big}`, url: servers.fresh.base }]);
    const page = await ctx.newPage();
    await openCal(page, servers.fresh, p);
    await ready(page);
    const at = `${p.path} ${w}×${h}${big ? " A+" : ""}`;
    // the days share a tall card's height, not their names (Firefox gives it
    // to a row without a height of its own)
    const [names, ...weeks] = await grid(page).locator("tr:not([hidden])").evaluateAll((trs) => trs.map((tr) => tr.getBoundingClientRect().height));
    expect(names, `${at}: the row of the days' names`).toBeLessThan(Math.min(...weeks));
    // a label of the day's card stays out of its value's column
    const over = await day(page).locator(".cal__dl > div").evaluateAll((all) =>
      all.flatMap((x) => {
        const [dt, dd] = [...x.children].map((e) => {
          const r = document.createRange();
          r.selectNodeContents(e);
          return [...r.getClientRects()];
        });
        const inside = dd.every((r) => r.right <= x.getBoundingClientRect().right + 1);
        return inside && !dt.some((a) => dd.some((b) => a.right > b.left && a.left < b.right && a.bottom > b.top + 2 && a.top < b.bottom - 2)) ? [] : [x.textContent];
      }),
    );
    expect(over, `${at}: labels and values of the day's card`).toEqual([]);
    const row = await page.evaluate(() => {
      const r = (q) => document.querySelector(q).getBoundingClientRect();
      const text = document.createRange();
      text.selectNodeContents(document.querySelector(".cal__h"));
      const lines = new Set([...text.getClientRects()].map((x) => Math.round(x.top))).size;
      return { card: r(".cal__m").right, about: r(".cal__head .about").right, title: text.getBoundingClientRect().right, nav: r(".cal__nav").left, same: r(".cal__nav").top < r(".cal__h").bottom, lines };
    });
    expect(row.about, `${at}: the "i" inside the card`).toBeLessThanOrEqual(row.card - 8);
    expect(row.lines, `${at}: the title in one line`).toBe(1);
    if (row.same) expect(row.title, `${at}: the title clear of the buttons`).toBeLessThanOrEqual(row.nav);
    const heights = await page.evaluate(async () => {
      const sheet = document.querySelector(".cal__m");
      const title = document.getElementById("cal-h");
      const seen = new Set();
      for (let m = 0; m < 4; m++) {
        for (const td of document.querySelectorAll("[data-cal-grid] td[data-date]")) {
          td.click();
          seen.add(Math.round(sheet.getBoundingClientRect().height));
        }
        const was = title.textContent;
        document.querySelector('[data-cal-go="1"]').click();
        for (let i = 0; i < 300 && title.textContent === was; i++) await new Promise((ok) => setTimeout(ok, 10));
      }
      return [...seen];
    });
    expect(Math.max(...heights) - Math.min(...heights), `${at}: the month's height over four months of days (${heights})`).toBeLessThanOrEqual(1);
    await ctx.close();
  }
});

// The seed's holidays are five; the real list (computed, no fetch) has four
// names side by side at Tết.
test("the holidays' short names never run into each other, Tết included", async ({ browser }, testInfo) => {
  test.skip(width(testInfo) !== "1440", "sets its own windows, once");
  test.setTimeout(120_000);
  const q = await startQdash({ seed: "fresh", sources: "almanac=never;markets=never;news=never;weather=never;dudinh=never", configFile: "config/example/qdash.toml" });
  try {
    for (const p of PAGES) for (const big of [0, 1]) for (const [w, h] of [[760, 1024], [1280, 800], [1366, 768], [1440, 900]]) {
      const ctx = await browser.newContext({ viewport: { width: w, height: h }, reducedMotion: "reduce" });
      await ctx.addCookies([{ name: "qhome_ui", value: `l${big}`, url: q.base }]);
      const page = await ctx.newPage();
      await openCal(page, q, p);
      await ready(page);
      for (const month of ["2027-02", "2028-01", "2026-05"]) {
        await card(page).evaluate((c, d) => {
          c.dataset.calGoto = d;
          c.dispatchEvent(new Event("qd:cal-goto"));
        }, `${month}-10`);
        await expect(card(page)).toHaveAttribute("data-month", month);
        const seen = await sheet(page).evaluate((m) => {
          const edge = m.getBoundingClientRect();
          const names = [...m.querySelectorAll("td.is-hol")].map((td) => {
            const n = td.querySelector(".cal__n");
            const r = document.createRange();
            r.selectNodeContents(n);
            const { left, right, top } = r.getBoundingClientRect();
            return { words: n.textContent, left, right, top: Math.round(top) };
          });
          const bad = names.filter((n) => !n.words || n.left < edge.left || n.right > edge.right).map((n) => `${n.words || "a day without a name"}: outside`);
          names.forEach((a, i) => names.slice(i + 1).forEach((b) => a.top === b.top && a.right > b.left - 1 && bad.push(`${a.words} / ${b.words}: ${(a.right - b.left).toFixed(1)} px`)));
          return { count: names.length, bad };
        });
        expect(seen.count, `${month}: holidays`).toBeGreaterThanOrEqual(2);
        expect(seen.bad, `${p.path} ${w}×${h}${big ? " A+" : ""} ${month}`).toEqual([]);
      }
      await ctx.close();
    }
  } finally {
    await q.stop();
  }
});

test("another day chosen, then a window of another size: the month fits the new one", async ({ page }, testInfo) => {
  test.skip(width(testInfo) !== "1440", "sets its own windows, once");
  await page.setViewportSize({ width: 1920, height: 1080 });
  await openCal(page, servers.fresh, PAGES[0]);
  await ready(page);
  await cell(page, "2026-12-18").click();
  for (const [w, h] of [[1280, 640], [390, 844], [1920, 1080]]) {
    await page.setViewportSize({ width: w, height: h });
    await nextFrames(page);
    const other = (await box(sheet(page))).height;
    const fresh = await page.context().newPage();
    await fresh.setViewportSize({ width: w, height: h });
    await openCal(fresh, servers.fresh, PAGES[0]);
    await ready(fresh);
    expect(Math.abs(other - (await box(sheet(fresh))).height), `${w}×${h}: as beside today`).toBeLessThanOrEqual(2);
    await fresh.close();
  }
});

test("a month that takes its time moves nothing under the day's card when it comes", async ({ page }, testInfo) => {
  test.skip(width(testInfo) === "1440", "the cards stand side by side there");
  let answer;
  const asked = new Promise((ok) => page.route("**/api/calendar/**", (r) => ((answer = () => r.continue()), ok())));
  await openCal(page, servers.fresh, PAGES[0]);
  await ready(page);
  const foot = () => day(page).evaluate((d) => Math.round(d.getBoundingClientRect().bottom + scrollY));
  await page.locator('[data-cal-go="1"]').click();
  await asked;
  await nextFrames(page);
  const waiting = await foot();
  answer();
  await expect(card(page)).toHaveAttribute("data-month", "2027-01");
  await nextFrames(page);
  expect(Math.abs((await foot()) - waiting), "the foot of the day's card").toBeLessThanOrEqual(1);
  // the next press lets it take its own height
  await cell(page, "2027-01-12").click();
  expect(await foot()).toBeLessThan(waiting);
});

test.describe("without script", () => {
  test.use({ javaScriptEnabled: false });
  test("month and details work; navigation stays out of the way", async ({ page }) => {
    await open(page, new URL("/", servers.fresh.base).href, { at: null });
    await expect(grid(page).locator("tbody td")).toHaveCount(42);
    await expect(cell(page, "2026-12-17")).toHaveAttribute("aria-current", "date");
    await expect(page.locator("[data-cal-nav]")).toBeHidden();
    await expect(day(page).locator(".cal__tone")).toBeVisible();
    await expect(mystic(page).locator(".cal__dl > div").first()).toBeVisible();
    await expect(day(page).locator(":scope > .cal__dl > div").first()).toBeVisible();
  });
});

test("months load on demand in the same box; Hôm nay comes back", async ({ page }) => {
  const outside = await openCal(page, servers.fresh, PAGES[0]);
  await ready(page);
  const words = (await island(page)).calendar;
  const ref = await box(sheet(page));
  const reads = [];
  page.on("request", (r) => {
    if (r.url().includes("/api/calendar/")) reads.push(new URL(r.url()).pathname);
  });
  await page.locator('[data-cal-go="1"]').click();
  await expect(page.locator("#cal-h")).toHaveText(title(words, "2027-01"));
  await expect(cell(page, "2027-01-01")).toHaveClass(/is-hol/);
  expect(boxDiff(await box(sheet(page)), ref), "box").toBe("");
  await page.locator('[data-cal-go="1"]').click();
  await expect(page.locator("#cal-h")).toHaveText(title(words, "2027-02"));
  // Tết Đinh Mùi: 6/2/2027 is lunar 1/1
  await expect(cell(page, "2027-02-06").locator(".cal__l")).toHaveText("1/1");
  expect(boxDiff(await box(sheet(page)), ref), "box").toBe("");
  // back: a month already read is not read again
  await page.locator('[data-cal-go="-1"]').click();
  await expect(page.locator("#cal-h")).toHaveText(title(words, "2027-01"));
  await page.locator('[data-cal-go="0"]').click();
  await expect(page.locator("#cal-h")).toHaveText(title(words, "2026-12"));
  await expect(cell(page, "2026-12-17")).toHaveAttribute("aria-current", "date");
  expect(reads).toEqual(["/api/calendar/2027-01", "/api/calendar/2027-02"]);
  expect(outside).toEqual([]);
});

test("five or four weeks: the sixth row goes, the box stays, no shift after the input", async ({ page }) => {
  await page.addInitScript(() => {
    window.__shifts = [];
    new PerformanceObserver((list) => {
      for (const e of list.getEntries()) {
        const cal = e.sources.some((x) => {
          const el = x.node?.nodeType === 1 ? x.node : x.node?.parentElement;
          return Boolean(el?.closest?.('[data-qd="calendar"]'));
        });
        if (cal) window.__shifts.push({ value: e.value, input: e.hadRecentInput, at: e.startTime });
      }
    }).observe({ type: "layout-shift", buffered: true });
  });
  await openCal(page, servers.fresh, PAGES[0]);
  await ready(page);
  const words = (await island(page)).calendar;
  const ref = await box(sheet(page));
  const gridRef = await box(grid(page));
  const weeks = () => grid(page).locator("tbody tr:not([hidden])").count();
  const same = async (what) => {
    expect(boxDiff(await box(sheet(page)), ref), `${what}: card`).toBe("");
    expect(boxDiff(await box(grid(page)), gridRef), `${what}: grid`).toBe("");
  };
  expect(await weeks()).toBe(5);
  // January 2027 (six weeks), read slowly: the rows change a frame after the
  // click and before the answer, which is held back here and only writes text
  let release;
  const held = new Promise((r) => (release = r));
  await page.route("**/api/calendar/2027-01?lang=*", async (route) => {
    await held;
    await route.continue();
  });
  await page.locator('[data-cal-go="1"]').click();
  await expect.poll(weeks, { message: "six rows before the answer", timeout: 500 }).toBe(6);
  await page.waitForTimeout(700);
  const answer = await page.evaluate(() => performance.now());
  release();
  await expect(page.locator("#cal-h")).toHaveText(title(words, "2027-01"));
  await expect(card(page)).not.toHaveAttribute("data-loading", "");
  await nextFrames(page);
  await same("January");
  const late = await page.evaluate((t) => window.__shifts.filter((x) => x.at >= t), answer);
  expect(late, "shifts when the late month arrived").toEqual([]);
  // February 2027 (five weeks), then back by key and by "Hôm nay"
  await page.locator('[data-cal-go="1"]').click();
  await expect(page.locator("#cal-h")).toHaveText(title(words, "2027-02"));
  expect(await weeks()).toBe(5);
  await same("February");
  await cell(page, "2027-02-08").focus();
  await page.keyboard.press("PageUp");
  await expect(page.locator("#cal-h")).toHaveText(title(words, "2027-01"));
  expect(await weeks()).toBe(6);
  await page.locator('[data-cal-go="0"]').click();
  await expect(page.locator("#cal-h")).toHaveText(title(words, "2026-12"));
  expect(await weeks()).toBe(5);
  await same("December again");
  await nextFrames(page);
  const shifts = await page.evaluate(() => window.__shifts);
  expect(shifts.filter((x) => !x.input), "shifts without a recent input").toEqual([]);
  // February 2026 starts on a Sunday: four weeks, the same box
  await page.evaluate(() => {
    const c = document.querySelector('[data-qd="calendar"]');
    c.dataset.calGoto = "2026-02-10";
    c.dispatchEvent(new Event("qd:cal-goto"));
  });
  await expect(page.locator("#cal-h")).toHaveText(title(words, "2026-02"));
  expect(await weeks()).toBe(4);
  await same("February 2026");
  const rows = await grid(page).locator("tbody tr:not([hidden])").evaluateAll((trs) => trs.map((tr) => tr.getBoundingClientRect().height));
  expect(Math.max(...rows) - Math.min(...rows), "equal rows").toBeLessThanOrEqual(1);
});

test("arrow keys move the day and cross months", async ({ page }) => {
  await openCal(page, servers.fresh, PAGES[0]);
  await ready(page);
  const words = (await island(page)).calendar;
  await cell(page, "2026-12-17").focus();
  await page.keyboard.press("ArrowRight");
  await expect(cell(page, "2026-12-18")).toBeFocused();
  await expect(cell(page, "2026-12-18")).toHaveAttribute("aria-selected", "true");
  await expect(cell(page, "2026-12-18")).toHaveAttribute("tabindex", "0");
  // the selected day is tinted as well as ringed, so it reads in both themes
  expect(await cell(page, "2026-12-18").evaluate((td) => getComputedStyle(td).backgroundColor)).not.toBe("rgba(0, 0, 0, 0)");
  await expect(page.locator("[data-cal-sel]")).toContainText((await cell(page, "2026-12-18").textContent()).split(",")[0]);
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowUp");
  await expect(cell(page, "2026-12-10")).toBeFocused();
  await page.keyboard.press("Home");
  await expect(cell(page, "2026-12-06")).toBeFocused();
  await page.keyboard.press("End");
  await expect(cell(page, "2026-12-12")).toBeFocused();
  // three weeks down from 18/12 leaves December
  await cell(page, "2026-12-18").focus();
  for (let i = 0; i < 3; i++) await page.keyboard.press("ArrowDown");
  await expect(page.locator("#cal-h")).toHaveText(title(words, "2027-01"));
  await expect(cell(page, "2027-01-08")).toBeFocused();
  await page.keyboard.press("PageDown");
  await expect(page.locator("#cal-h")).toHaveText(title(words, "2027-02"));
  await expect(cell(page, "2027-02-08")).toBeFocused();
});

test("grid: loading another month, a failed month, offline", async ({ page, context }, testInfo) => {
  await openCal(page, servers.fresh, PAGES[0]);
  await ready(page);
  const words = (await island(page)).calendar;
  const ref = await box(sheet(page));
  const dec = await grid(page).locator("tbody").innerText();
  // loading: still placeholders in the same cells, the month stays until the answer
  let release;
  const held = new Promise((r) => (release = r));
  await page.route("**/api/calendar/2027-01?lang=*", async (route) => {
    await held;
    await route.fulfill({ status: 503, body: "" });
  });
  await page.locator('[data-cal-go="1"]').click();
  await expect(card(page)).toHaveAttribute("data-loading", "");
  await expect(grid(page)).toHaveAttribute("aria-busy", "true");
  expect(boxDiff(await box(sheet(page)), ref), "box while loading").toBe("");
  await shot(page, `states-calendar-loading-${width(testInfo)}-vi`, { locator: card(page) });
  // error: "Thử lại", December stays as it was
  release();
  const fail = page.locator("[data-cal-fail]");
  await expect(fail).toBeVisible();
  await expect(fail.getByRole("button")).toBeVisible();
  await expect(card(page)).not.toHaveAttribute("data-loading", "");
  await expect(page.locator("#cal-h")).toHaveText(title(words, "2026-12"));
  expect(await grid(page).locator("tbody").innerText()).toBe(dec);
  expect(boxDiff(await box(sheet(page)), ref), "box after a failed month").toBe("");
  await shot(page, `states-calendar-error-${width(testInfo)}-vi`, { locator: card(page) });
  // Thử lại reads the month again
  await page.unroute("**/api/calendar/2027-01?lang=*");
  await fail.getByRole("button").click();
  await expect(page.locator("#cal-h")).toHaveText(title(words, "2027-01"));
  await expect(fail).toBeHidden();
  // offline: this month stays; navigation shows the retry state
  await context.setOffline(true);
  await page.locator('[data-cal-go="1"]').click();
  await expect(fail).toBeVisible();
  await expect(page.locator("#cal-h")).toHaveText(title(words, "2027-01"));
  expect(boxDiff(await box(sheet(page)), ref), "box offline").toBe("");
  await shot(page, `states-calendar-offline-${width(testInfo)}-vi`, { locator: card(page) });
  await context.setOffline(false);
});

// Day details: R1-PLAN § 5 row "Day details (almanac)". Every state keeps
// the card's box; what is computed stands in each, and error and empty say
// what is missing in the place of Hợp and Kỵ.
const DAY_CASES = [
  ["loading", "loading", "pending"],
  ["error", "error", "expired"],
  ["empty", "empty", "empty"],
];

test.describe("day details states", () => {
test.use({ bypassCSP: true });
for (const [name, server, state] of DAY_CASES) {
  const variants = name === "error" ? [["vi", "light"], ["vi", "dark"], ["en", "light"], ["en", "dark"]] : [["vi", "light"]];
  for (const [lang, theme] of variants) {
    test(`day details ${name} ${lang} ${theme}`, async ({ page, browser }, testInfo) => {
      const p = PAGES.find((x) => x.lang === lang);
      // the reference box: the fresh summary at the same width, theme, language
      const ctx = await browser.newContext({ viewport: page.viewportSize() });
      const fresh = await ctx.newPage();
      await openCal(fresh, servers.fresh, p, { theme });
      const ref = await box(day(fresh));
      const live = (await box(mystic(fresh))).height;
      await ctx.close();

      await openCal(page, servers[server], p, { theme });
      await expect(mystic(page)).toHaveAttribute("data-state", state);
      // (the day after reads otherwise: its own lines may wrap)
      if (name !== "error") expect(boxDiff(await box(day(page)), ref), `${name} box`).toBe("");
      expect(Math.abs((await box(mystic(page))).height - live), `${name}: the live part's height`).toBeLessThanOrEqual(1);
      await expect(mystic(page).locator(".live__value")).toBeHidden();
      await expect(day(page).locator(".cal__tone")).toBeVisible();
      await expect(day(page).locator(":scope > .cal__dl > div").first()).toBeVisible();
      if (state === "pending") {
        await expect(mystic(page)).toHaveAttribute("aria-busy", "true");
        await expect(mystic(page).locator(".live__skel")).toBeVisible();
      } else {
        const msg = mystic(page).locator(".live__msg");
        await expect(msg).toBeVisible();
        await expect(msg.locator(`[data-m="${state}"]`)).toBeVisible();
        // the message leaves the link to the card's own "Mở lịch" (1.8.2)
        await expect(card(page).locator('a[href="https://qhome.cloud/khk/"]').filter({ visible: true })).toHaveCount(1);
        await expect(msg.getByRole("button")).toBeVisible();
      }
      // the grid is computed: whatever the almanac does, the month is there
      await expect(grid(page).locator("tbody td[data-date]")).toHaveCount(31);
      expect(await axe(page, '[data-qd="calendar"]'), "axe").toEqual([]);
      await nextFrames(page);
      await shot(page, `states-calendar-day-${name}-${width(testInfo)}-${lang}${theme === "dark" ? "-dark" : ""}`, {
        locator: card(page),
      });
    });
  }
}
});

test("day details offline: kept, the grid still works", async ({ page, context }) => {
  await openCal(page, servers.fresh, PAGES[0]);
  await ready(page);
  await context.setOffline(true);
  await page.waitForTimeout(200);
  await expect(mystic(page)).toHaveAttribute("data-state", "fresh");
  await expect(mystic(page).locator(".live__value")).toBeVisible();
  await cell(page, "2026-12-17").focus();
  await page.keyboard.press("ArrowRight");
  await expect(cell(page, "2026-12-18")).toBeFocused();
  await context.setOffline(false);
});

test("nothing moves at rest", async ({ page }) => {
  await openCal(page, servers.fresh, PAGES[0]);
  await ready(page);
  await page.waitForTimeout(300);
  const running = await page.evaluate(() =>
    document
      .getAnimations()
      .filter((a) => a.playState === "running" && document.querySelector('[data-qd="calendar"]').contains(a.effect?.target))
      .length,
  );
  expect(running).toBe(0);
});
