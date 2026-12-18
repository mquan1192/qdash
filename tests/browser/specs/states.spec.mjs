// States (ARCHITECTURE-D0 § 9). R0 has one live slice, the app health on the
// front-door tiles, the header chip and the door summary. Covered here:
// up, slow, down and unknown from the server (mock upstream, test hooks), a
// live change through /api/status, offline before any answer, and an answer
// that grew older than the stale limit. Screenshots go to shots/ for the
// report. Data cards (pending, stale, expired, empty) are R1 placeholders in
// R0, so nothing here covers them yet.

import { expect, test } from "@playwright/test";

import { NOW, PAGES, STATES, THEMES } from "../lib/fixture.mjs";
import { guard, island, label, open, settle, shot } from "../lib/page.mjs";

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
