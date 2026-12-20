// States (ARCHITECTURE-D0 § 9). R0 has one live slice, the app health on the
// apps card's tiles (a badge on the icon when slow or down, layout v3), the
// header chip and the rows of the apps card's about box. Covered here:
// up, slow, down and unknown from the server (mock upstream, test hooks), a
// live change through /api/status, offline before any answer, and an answer
// that grew older than the stale limit. Screenshots go to shots/ for the
// report. The data cards have their states in their own specs (card-*.spec,
// kit.spec: R1-PLAN § 5, screenshots states-<card>-<state>-<width>-<lang>);
// R1-18 adds what none of them take: the ticker frame's four states, and the
// cross-card case where every source fails.

import { expect, test } from "@playwright/test";

import { NOW, PAGES, STATES, THEMES } from "../lib/fixture.mjs";
import { guard, island, label, open, settle, shot } from "../lib/page.mjs";
import { R2_STATES, openState, ready, startServers, stopServers } from "../lib/r2-states.mjs";
import { startQdash } from "../lib/seed.mjs";
import { box, boxDiff, guardOrigin } from "../lib/states.mjs";

const ORDER = ["down", "slow", "unknown", "up"];
const worst = (states) => ORDER.find((s) => s !== "up" && states.includes(s)) || "up";

/** States of the tiles, or of the rows in the door's about box (R0-1 M1). */
async function tileStates(page, rows = false) {
  return page.evaluate(
    (selector) =>
      Object.fromEntries(
        Array.from(document.querySelectorAll(selector), (t) => [
          t.dataset.svc,
          { state: t.dataset.state, label: t.querySelector('[data-qd-text="state"]')?.textContent.trim() },
        ]),
      ),
    rows ? "#about-door [data-svc]" : ".tile[data-svc]",
  );
}

async function expectStates(page, expected, why) {
  const strings = (await island(page)).status;
  await expect
    .poll(async () => Object.fromEntries(Object.entries(await tileStates(page)).map(([id, t]) => [id, t.state])), {
      message: `tile states ${why}`,
    })
    .toEqual(expected);
  const tiles = await tileStates(page);
  const rows = await tileStates(page, true);
  for (const [id, state] of Object.entries(expected)) {
    expect(tiles[id].label, `screen-reader word of ${id} (${why})`).toBe(strings.state[state]);
    expect(rows[id], `about-box row of ${id} (${why})`).toEqual({ state, label: strings.state[state] });
  }
  const top = worst(Object.values(expected));
  await expect(page.locator('[data-qd-part="chip"]'), `chip state ${why}`).toHaveAttribute("data-state", top);
  // layout v3 (owner 18/12/2026): no door summary; the chip holds the
  // count, and a tile's badge shows only when its app is slow or down
  const running = Object.values(expected).filter((s) => s === "up" || s === "slow").length;
  await expect(page.locator('[data-qd-part="chip"] [data-qd-text="chip"]'), `chip count ${why}`).toContainText(
    `${running}/${Object.keys(expected).length}`,
  );
  await expect(page.locator(".svc-sum"), "no door summary").toHaveCount(0);
  const badges = await page.evaluate(() =>
    Object.fromEntries(Array.from(document.querySelectorAll(".tile[data-svc]"), (t) => [t.dataset.svc, t.querySelector(".tile__badge").checkVisibility({ visibilityProperty: true })])),
  );
  for (const [id, state] of Object.entries(expected)) {
    expect(badges[id], `badge of ${id} when ${state} (${why})`).toBe(state === "slow" || state === "down");
  }
}

/** A synthetic /api/status body in RQ-08's shape. */
function body(states) {
  const services = Object.entries(states).map(([id, state]) => ({
    id,
    state,
    since: NOW,
    checked_at: NOW,
    age_s: 1,
    latency_ms: state === "up" ? 40 : state === "slow" ? 900 : null,
    latency_median_ms: state === "up" ? 40 : state === "slow" ? 900 : null,
    stale: false,
  }));
  return JSON.stringify({ schema: 1, generated_at: NOW, checker: { state: "ok", interval_s: 60, stale_after_s: 150 }, services });
}

for (const p of PAGES) {
  for (const theme of THEMES) {
    test(`server states ${label(p, theme)}`, async ({ page }, testInfo) => {
      await guard(page);
      await open(page, p.path, { theme });
      await settle(page);
      await expectStates(page, STATES, "from the server");
      // the down app's tooltip and about box say so (the door line is gone)
      const strings = (await island(page)).status;
      await expect(page.locator('#tip-plans [data-qd-text="detail"]')).toHaveText(strings.state.down);
      const tag = `${testInfo.project.name}-${p.lang}-${theme}`;
      await page.locator("#apps").scrollIntoViewIfNeeded();
      await shot(page, `states-door-${tag}`, { locator: page.locator("#apps") });
    });
  }
}

for (const p of PAGES) {
  test(`live change and offline ${p.path}`, async ({ page }, testInfo) => {
    await guard(page);
    await page.clock.install({ time: new Date(NOW) });
    let mode = "live";
    const allUp = Object.fromEntries(Object.keys(STATES).map((id) => [id, "up"]));
    await page.route("**/api/status", (route) =>
      mode === "live"
        ? route.fulfill({ status: 200, contentType: "application/json", body: body(allUp) })
        : route.abort("internetdisconnected"),
    );
    await open(page, p.path, { theme: "light", at: null });
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("status"), null, {
      polling: 100,
    });
    await expectStates(page, STATES, "before the first poll");

    // The next poll (30 s) brings a change: every app is up.
    await page.clock.runFor(31_000);
    await expectStates(page, allUp, "after a live answer");
    await expect(page.locator(".tile__badge").filter({ visible: true }), "no badge when every app is up").toHaveCount(0);
    await shot(page, `states-live-up-${testInfo.project.name}-${p.lang}`, { locator: page.locator("#apps") });

    // Offline: answers stop. Within the stale limit the last answer stays...
    mode = "offline";
    await page.clock.runFor(60_000);
    await expectStates(page, allUp, "offline, last answer 60 s old");
    // ...past it (150 s), nothing is shown as live: every app is unknown.
    await page.clock.runFor(150_000);
    const unknown = Object.fromEntries(Object.keys(STATES).map((id) => [id, "unknown"]));
    await expectStates(page, unknown, "offline past the stale limit");
    await shot(page, `states-offline-${testInfo.project.name}-${p.lang}`, { locator: page.locator("#apps") });
  });

  // The server-rendered states are an answer received at page load (R0-1
  // m4): a failed poll keeps them until the stale limit, then every app is
  // unknown.
  test(`offline from the start ${p.path}`, async ({ page }) => {
    await guard(page);
    await page.clock.install({ time: new Date(NOW) });
    await page.route("**/api/status", (route) => route.abort("internetdisconnected"));
    await open(page, p.path, { theme: "dark", at: null });
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("status"), null, {
      polling: 100,
    });
    await page.clock.runFor(31_000);
    await expectStates(page, STATES, "first poll failed, page 31 s old");
    // the first poll after the stale limit (150 s from page load) gives up
    await page.clock.runFor(150_000);
    const unknown = Object.fromEntries(Object.keys(STATES).map((id) => [id, "unknown"]));
    await expectStates(page, unknown, "no answer for longer than the stale limit since the page loaded");
  });
}

// ---------------------------------------------------------------------------
// The ticker frame (B4), R1-PLAN § 5 rows "Ticker frame": loading = a sized
// placeholder, fresh = the frame is in, error = message, "Mở TradingView" and
// "Thử lại" after the frame's timeout, offline = the placeholder with its link.
// The box keeps its size in every state (± 1 px). The words are the page's.

const TICKER = "https://feeds.qhome.cloud/tradingview-ticker-lite.html";

for (const [name, lang, theme] of [
  ["loading", "vi", "light"],
  ["ready", "vi", "light"],
  ["error", "vi", "light"],
  ["error", "vi", "dark"],
  ["error", "en", "light"],
  ["offline", "vi", "light"],
]) {
  test(`ticker frame ${name} ${lang} ${theme}`, async ({ page, context }, testInfo) => {
    test.setTimeout(60_000);
    const q = await startQdash({ seed: "fresh", configFile: "config/example/qdash.toml" });
    try {
      await guardOrigin(page, new URL(q.base).origin);
      // after the guard: the frame's own URL is answered here, or held for ever
      if (name === "ready") {
        await page.route(TICKER, (route) =>
          route.fulfill({ status: 200, contentType: "text/html", body: "<!doctype html><title>ticker</title><p>ticker</p>" }),
        );
      } else {
        await page.route(TICKER, () => {});
      }
      await page.addInitScript((theme) => localStorage.setItem("qdash:theme", theme), theme);
      // layout shifts inside the ticker card (R2-20b: the frame turning ready moved nothing)
      await page.addInitScript(() => {
        window.__tickerShifts = [];
        new PerformanceObserver((list) => {
          for (const e of list.getEntries()) {
            const inside = (e.sources || []).filter((s) => s.node && (s.node.nodeType === 1 ? s.node : s.node.parentElement)?.closest(".ticker"));
            if (!e.hadRecentInput && inside.length) window.__tickerShifts.push(e.value);
          }
        }).observe({ type: "layout-shift", buffered: true });
      });
      await page.clock.install({ time: new Date(NOW) });
      await page.goto(new URL(lang === "vi" ? "/" : "/en/", q.base).href, { waitUntil: "load" });
      await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("status"), null, { polling: 100 });
      const embed = page.locator('.ticker [data-qd="embed"]');
      // to the markets page first, as a reader goes (page 3 since 19/12/2026):
      // a jump straight into a page that has not been drawn yet
      // (content-visibility) is snapped back to the page's top once it is
      await page.locator("#markets").evaluate((el) => el.scrollIntoView({ block: "start" }));
      await embed.scrollIntoViewIfNeeded();
      const ref = await box(embed);
      // the frame is added when the placeholder nears the viewport; its timer starts then
      if (name !== "loading") await expect(embed.locator("iframe")).toHaveCount(1);
      const wait = (state) => expect(embed, `ticker frame is ${state}`).toHaveAttribute("data-state", state);
      if (name === "loading") {
        await wait("pending");
        await expect(embed.locator('[data-m="pending"]')).toBeVisible();
        await expect(embed.getByRole("link")).toBeVisible();
      } else if (name === "ready") {
        await page.clock.runFor(1000);
        await wait("ready");
        await expect(embed.locator("iframe")).toHaveAttribute("src", TICKER);
        // the shift entries of the frames painted since the state changed
        await page.waitForTimeout(500);
        expect(await page.evaluate(() => window.__tickerShifts), "no layout shift in the ticker card when its frame turns ready").toEqual([]);
      } else if (name === "error") {
        await wait("pending");
        await page.clock.runFor(13_000);
        await wait("error");
        await expect(embed.locator('[data-m="error"]')).toBeVisible();
        await expect(embed.getByRole("link")).toBeVisible();
        await expect(embed.getByRole("button")).toBeVisible();
      } else {
        // the frame fails, then the network goes: "Thử lại" leaves the placeholder
        await wait("pending");
        await page.clock.runFor(13_000);
        await wait("error");
        await context.setOffline(true);
        await embed.getByRole("button").click();
        await wait("pending");
        await expect(embed.getByRole("link"), "the link stays while offline").toBeVisible();
        await expect(embed.locator("iframe")).toHaveCount(0);
      }
      expect(boxDiff(await box(embed), ref), "the frame box keeps its size in every state").toBe("");
      await shot(page, `states-ticker-${name}-${testInfo.project.name}-${lang}${theme === "dark" ? "-dark" : ""}`, { locator: page.locator(".ticker") });
    } finally {
      await q.stop();
    }
  });
}

// ---------------------------------------------------------------------------
// Cross-card case (R1-PLAN § 5, last line): with every source failing and no
// value anywhere, the page still renders, throws no console error, starts every
// feature, and the overview is complete (layout v3: the apps card, the
// Shortcut zone and the Đu đỉnh zone). (The 20 ms render limit is measured on
// the release build in vitals.spec.)

for (const p of PAGES) {
  test(`every source failing: the page and the front door are whole ${p.path}`, async ({ page }, testInfo) => {
    const q = await startQdash({ seed: null, configFile: "config/example/qdash.toml", sources: "*=never" });
    try {
      const errors = [];
      page.on("console", (m) => {
        if (m.type() === "error") errors.push(m.text());
      });
      page.on("pageerror", (e) => errors.push(`uncaught: ${e.message}`));
      await guardOrigin(page, new URL(q.base).origin);
      await page.clock.setFixedTime(new Date(NOW));
      const response = await page.goto(new URL(p.path, q.base).href, { waitUntil: "load" });
      expect(response.status()).toBe(200);
      await settle(page);
      await page.waitForTimeout(1500); // the first /api reads come back empty
      expect(await page.evaluate(() => document.documentElement.dataset.qdFailed), "features that failed to start").toBe("");
      // The overview: nine apps, five AI links and three brokers, the tool
      // links, the Đu đỉnh zone, the four jump links, the clock.
      expect(await page.locator("li.tile--app a.tile__link").count()).toBe(9);
      expect(await page.locator("#sc-ai a.tile__link").count()).toBe(5);
      expect(await page.locator("#sc-brokers a.tile__link").count()).toBe(3);
      expect(await page.locator("#shortcuts a.sc__a").count()).toBeGreaterThanOrEqual(8);
      expect(await page.locator("#overview .ddc--zone").count()).toBe(1);
      expect(await page.locator(".jump a").count()).toBe(4);
      await expect(page.locator('[data-qd="clock"] time')).toBeVisible();
      // No card claims a value it does not have.
      const states = await page.evaluate(() =>
        [...document.querySelectorAll("[data-qd-src]")].map((e) => `${e.dataset.qdSrc}=${e.dataset.state}`),
      );
      const wrong = states.filter((s) => /=(fresh|stale)$/.test(s));
      expect(wrong, `cards that show values with no data: ${states.join(" ")}`).toEqual([]);
      expect(errors, "console errors").toEqual([]);
      const tag = `${testInfo.project.name}-${p.lang}`;
      await shot(page, `states-all-failing-${tag}`, { fullPage: true });
    } finally {
      await q.stop();
    }
  });
}

// ---------------------------------------------------------------------------
// The states R2 added (lib/r2-states.mjs): the open sky, scenery mode, the
// three other pages with their bands, the palette, a number mid-roll, the
// hello bubble and the occasion days. Each is taken at the width of the
// project, in Vietnamese on the light theme and in English on the dark one
// (an occasion day keeps its own theme): shots/states-r2-<state>-<width>-
// <lang>-<theme>.png, for the report and for a reader of the CI artifact. What
// is asserted is what a picture hides: the page holds still, nothing
// overflows sideways, no feature failed, and scenery mode moves nothing.

test.describe("R2 states", () => {
  test.describe.configure({ timeout: 120_000 });
  let servers;
  test.beforeAll(async () => {
    servers = await startServers();
  });
  test.afterAll(async () => {
    await stopServers(servers);
  });

  for (const state of R2_STATES) {
    const cells = state.theme
      ? [["vi", state.theme], ["en", state.theme]]
      : [["vi", "light"], ["en", "dark"]];
    for (const [lang, theme] of cells) {
      test(`state ${state.id} ${lang} ${theme}`, async ({ page }, testInfo) => {
        await openState(page, servers, state, { lang, theme });
        await page.waitForTimeout(300);
        const width = await page.evaluate(() => ({ scroll: document.documentElement.scrollWidth, inner: window.innerWidth }));
        expect(width.scroll, "no sideways overflow").toBeLessThanOrEqual(width.inner);
        expect(await page.evaluate(() => document.documentElement.dataset.qdFailed), "features that failed to start").toBe("");
        expect(await page.evaluate(() => document.documentElement.lang), "the page language").toBe(lang);
        await shot(page, `states-r2-${state.id}-${testInfo.project.name}-${lang}-${theme}`);
      });
    }
  }

  // Scenery mode changes opacity and pointer events only: no box moves, and
  // the open sky (Today with no frame) keeps its place.
  for (const lang of ["vi", "en"]) {
    test(`scenery moves nothing ${lang}`, async ({ page }, testInfo) => {
      const state = R2_STATES.find((s) => s.id === "open-sky");
      await openState(page, servers, state, { lang, theme: "light" });
      const sel = ".today, .hero__body, main > .pg > .group, .jump, header";
      const boxes = () =>
        page.evaluate((sel) => Array.from(document.querySelectorAll(sel), (el) => {
          const r = el.getBoundingClientRect();
          return [el.className.toString().slice(0, 24), Math.round(r.x), Math.round(r.y + scrollY), Math.round(r.width), Math.round(r.height)].join(" ");
        }), sel);
      const before = await boxes();
      const chip = page.locator('[data-qd="scenery"]').filter({ visible: true }).first();
      await ready(page, "scenery");
      await chip.click();
      await expect(chip).toHaveAttribute("aria-pressed", "true");
      await page.waitForTimeout(800);
      expect(await boxes(), "every box stays where it was in scenery mode").toEqual(before);
      await shot(page, `states-r2-scenery-moves-${testInfo.project.name}-${lang}`);
      await chip.click();
      await expect(chip).toHaveAttribute("aria-pressed", "false");
    });
  }
});
