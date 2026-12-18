// States (ARCHITECTURE-D0 § 9). R0 has one live slice, the app health on the
// front-door tiles, the header chip and the door summary. Covered here:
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
  await expect(page.locator(".svc-sum"), `door summary state ${why}`).toHaveAttribute("data-state", top);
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
      const strings = (await island(page)).status;
      await expect(page.locator('[data-qd-text="door"]')).toContainText(strings.names.plans);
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
    const strings = (await island(page)).status;
    await expect(page.locator('[data-qd-text="door"]')).toHaveText(strings.door.up);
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
      await page.clock.install({ time: new Date(NOW) });
      await page.goto(new URL(lang === "vi" ? "/" : "/en/", q.base).href, { waitUntil: "load" });
      await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("status"), null, { polling: 100 });
      const embed = page.locator('.ticker [data-qd="embed"]');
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
// feature, and the front door is complete. (The 20 ms render limit is measured on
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
      // The front door: nine apps, five AI links, Đu đỉnh, the five jump links, the clock.
      expect(await page.locator("li.tile--app a.tile__link").count()).toBe(9);
      expect(await page.locator(".tile--ai a.tile__link").count()).toBe(5);
      expect(await page.locator(".tile--dd a.tile__link").count()).toBe(1);
      expect(await page.locator(".jump a").count()).toBe(5);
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
