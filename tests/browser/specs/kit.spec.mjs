// The card kit (R1-02): the six states of R1-PLAN § 5 on the kit's test
// cards (views::kit::Demo, a private server with QDASH_TEST_KIT=1), the
// same box in every state, the state rule shared by script and server
// (lib/states.mjs STATE_TABLE), live changes through core/live.js, the
// offline banner, "Thử lại", the about popover (A16), the sandboxed embed,
// the group header (A15) with and without script, and rest (no animation,
// glass budget). Words come from the island, never from this file.

import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { measureView, ratio, describe as say } from "../lib/contrast.mjs";
import { BUDGETS, NOW, PAGES, THEMES } from "../lib/fixture.mjs";
import { baseUrl, guard, island, nextFrames, open, openPopover, popoverIds, settle, shot } from "../lib/page.mjs";
import { assetUrl, startQdash } from "../lib/seed.mjs";
import { CASES, STATE_TABLE, box, boxDiff, envelope, fill, guardOrigin } from "../lib/states.mjs";

const require = createRequire(import.meta.url);
const AXE = require.resolve("axe-core/axe.min.js");
const FRAME = "https://www.tradingview-widget.com/embed-widget/ticker-tape/";
const SANDBOX = "allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox";
const BLANK = { status: 200, contentType: "text/html", body: "<!doctype html><title>frame</title><p>frame" };
// the demo frame's origin joins frame-src (the fixture config has no embed);
// a widget page needs settings, here none
const EMBED = `[[embeds]]
id = "kit"
title = { vi = "Khung mẫu", en = "Sample frame" }
src = "${FRAME}#{}"
href = "https://www.tradingview.com/"
`;

let kit;
test.beforeAll(async () => {
  kit = await startQdash({ env: { QDASH_TEST_KIT: "1" }, config: EMBED });
});
test.afterAll(async () => {
  await kit?.stop();
});

const card = (page, c) => page.locator(`[data-demo="${c}"]`);

/** Opens the kit page; the frame is answered locally. */
async function openKit(page, p, opts = {}) {
  const outside = await guardOrigin(page, new URL(kit.base).origin);
  await page.route(FRAME, (route) => route.fulfill(BLANK));
  await open(page, new URL(p.path, kit.base).href, opts);
  return outside;
}

/** The kit's words (island `states`). */
const words = async (page) => (await island(page)).states;

/** core/live.js of this build, imported in the page as window.__live. */
async function loadLive(page) {
  const url = assetUrl("js/core/live.js");
  await page.evaluate(async (url) => {
    window.__live = await import(url);
  }, url);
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

test.describe("server-rendered states", () => {
  test.use({ bypassCSP: true });
  for (const p of PAGES) {
    for (const theme of THEMES) {
      test(`six states ${p.path} ${theme}`, async ({ page }, testInfo) => {
        const outside = await openKit(page, p, { theme });
        await settle(page);
        const w = await words(page);
        // every case in its state, with its words
        for (const [c, state] of Object.entries(CASES)) await expect(card(page, c)).toHaveAttribute("data-state", state);
        await expect(card(page, "loading").locator(".live__age")).toHaveText(w.loading);
        await expect(card(page, "loading")).toHaveAttribute("aria-busy", "true");
        await expect(card(page, "loading").locator(".live__skel")).toBeVisible();
        await expect(card(page, "loading").locator(".live__value")).toBeHidden();
        const twoHours = fill(w.stale, { time: fill(w.dur.h, { n: 2 }) });
        await expect(card(page, "stale").locator(".live__badge")).toBeVisible();
        await expect(card(page, "stale").locator(".live__badge")).toHaveText(twoHours);
        await expect(card(page, "fresh").locator(".live__badge")).toBeHidden();
        for (const c of ["error", "empty"]) {
          const m = card(page, c).locator(".live__msg");
          await expect(m).toBeVisible();
          await expect(m.locator(`[data-m="${CASES[c]}"]`)).toBeVisible();
          await expect(m.getByRole("button")).toBeVisible();
          await expect(m.getByRole("link")).toBeVisible();
          await expect(card(page, c).locator(".live__value")).toBeHidden();
        }
        // every fresh or stale card shows an age (A7)
        for (const c of ["fresh", "offline"]) await expect(card(page, c).locator(".live__age")).not.toBeEmpty();
        // no layout shift between states: one box, ± 1 px
        const ref = await box(card(page, "fresh"));
        for (const c of Object.keys(CASES)) expect(boxDiff(await box(card(page, c)), ref), `${c} box`).toBe("");
        // night cards stand out: the card surface against the page >= 1.25:1 (owner, H1 v2 point 3)
        if (theme === "dark") {
          const [cardBg, pageBg] = await card(page, "fresh").evaluate((el) => [
            getComputedStyle(el).backgroundColor,
            getComputedStyle(document.body).backgroundColor,
          ]);
          const rgb = (c) => c.match(/\d+(\.\d+)?/g).slice(0, 3).map(Number);
          expect(ratio(rgb(cardBg), rgb(pageBg)), `${cardBg} on ${pageBg}`).toBeGreaterThanOrEqual(1.25);
        }
        // accessibility and rendered contrast of every state
        expect(await axe(page, ".kit-demo"), "serious or critical axe violations").toEqual([]);
        const seen = new Set();
        const results = [];
        for (const c of Object.keys(CASES)) {
          await card(page, c).scrollIntoViewIfNeeded();
          await nextFrames(page);
          results.push(...(await measureView(page, `[data-demo="${c}"]`, seen)));
        }
        const texts = results.filter((r) => r.kind === "text");
        expect(texts.length, "text pieces measured").toBeGreaterThan(20);
        expect(results.filter((r) => r.ratio < r.need).map(say), "rendered contrast").toEqual([]);
        await page.evaluate(() => window.scrollTo(0, 0));
        await shot(page, `states-kit-${testInfo.project.name}-${p.lang}-${theme}`, { locator: page.locator(".kit-demo") });
        expect(outside, "requests outside the test server").toEqual([]);
      });
    }
  }
});

test("script and server share the state rule", async ({ page }) => {
  await openKit(page, PAGES[0]);
  await settle(page);
  await loadLive(page);
  const got = await page.evaluate(
    (rows) =>
      rows.map((r) => {
        const env = {
          state: !r.held ? (r.attempted ? "empty" : "pending") : r.empty ? "empty" : "fresh",
          age_s: r.held ? 0 : null,
          stale_after_s: r.stale,
          expire_after_s: r.expire,
        };
        return [window.__live.stateAt(r), window.__live.advance(env, r.held ? r.age : 0)];
      }),
    STATE_TABLE,
  );
  got.forEach(([rule, advanced], i) => {
    const row = STATE_TABLE[i];
    expect(rule, `stateAt ${JSON.stringify(row)}`).toBe(row.expect);
    // an envelope that ages in the browser reaches the same state (a fresh
    // empty value turns stale by age like any other)
    if (row.age >= 0) expect(advanced, `advance ${JSON.stringify(row)}`).toBe(row.expect);
  });
  // the script re-renders the server's cards with the same state and words
  const before = await page.evaluate(() =>
    Array.from(document.querySelectorAll("[data-demo]"), (c) => [c.dataset.state, c.querySelector(".live__foot").textContent]),
  );
  await page.route("**/api/kit*", (route) => route.fulfill({ status: 503, body: "" }));
  await page.evaluate(() => window.__live.watch("/api/kit?lang=vi", 600, { demo: "demo" }, document.querySelector(".kit-demo")));
  const after = await page.evaluate(() =>
    Array.from(document.querySelectorAll("[data-demo]"), (c) => [c.dataset.state, c.querySelector(".live__foot").textContent]),
  );
  expect(after).toEqual(before);
});

test("live changes keep the box; Thử lại re-reads", async ({ page }) => {
  await page.clock.install({ time: new Date(NOW) });
  const answers = [];
  let reads = 0;
  await openKit(page, PAGES[0], { at: null });
  await page.route("**/api/kit*", (route) => {
    reads += 1;
    const next = answers.shift();
    return next ? route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify({ demo: next }) }) : route.fulfill({ status: 503, body: "" });
  });
  await page.clock.runFor(3000);
  await loadLive(page);
  const w = await words(page);
  const c = card(page, "fresh");
  const ref = await box(c);
  await page.evaluate(() => window.__live.watch("/api/kit?lang=vi", 60, { demo: "demo" }, document.querySelector('[data-demo="fresh"]')));
  const value = c.locator('[data-qd-text="value"]');
  const step = async (why) => {
    await page.clock.runFor(15_000);
    expect(boxDiff(await box(c), ref), `box ${why}`).toBe("");
  };

  answers.push(envelope("fresh", { age_s: 0, text: { value: "1" } }));
  await page.clock.runFor(60_000);
  await expect(value).toHaveText("1");
  await expect(c).toHaveAttribute("data-state", "fresh");
  await step("fresh");
  // no new answer: the age grows from the moment the answer arrived
  await page.clock.fastForward(3_600_000);
  await step("stale");
  await expect(c).toHaveAttribute("data-state", "stale");
  await expect(c.locator(".live__badge")).toHaveText(fill(w.stale, { time: fill(w.dur.h, { n: 1 }) }));
  await page.clock.fastForward(18_000_000);
  await step("expired");
  await expect(c).toHaveAttribute("data-state", "expired");
  await expect(c.locator(".live__msg")).toBeVisible();
  // "Thử lại" reads at once and the value comes back
  answers.push(envelope("fresh", { age_s: 30, text: { value: "2" } }));
  const before = reads;
  // a real press: it also wakes the page from idle mode (A6), which pauses polling
  await c.locator(".live__msg").getByRole("button").click({ force: true });
  await expect(value).toHaveText("2");
  await expect(c).toHaveAttribute("data-state", "fresh");
  expect(reads).toBe(before + 1);
  await step("fresh again");
  answers.push(envelope("empty"));
  await page.clock.runFor(60_000);
  await expect(c).toHaveAttribute("data-state", "empty");
  await step("empty");
  answers.push(envelope("pending"));
  await page.clock.runFor(60_000);
  await expect(c).toHaveAttribute("data-state", "pending");
  await expect(c.locator(".live__age")).toHaveText(w.loading);
  await step("pending");
});

test("offline: banner, data kept and ageing", async ({ page, context }, testInfo) => {
  await page.clock.install({ time: new Date(NOW) });
  await openKit(page, PAGES[0], { at: null, theme: "dark" });
  let tries = 0;
  await page.route("**/api/kit*", (route) => {
    tries += 1;
    return route.abort("internetdisconnected");
  });
  await page.clock.runFor(3000);
  await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("offline"));
  await loadLive(page);
  const w = await words(page);
  const c = card(page, "offline");
  const ref = await box(c);
  const banner = page.locator('[data-qd="offline"]');
  await expect(banner).toBeHidden();
  await page.evaluate(() => window.__live.watch("/api/kit?lang=vi", 60, { demo: "demo" }, document.querySelector('[data-demo="offline"]')));
  // a read that gets no answer at all: the banner, the value stays
  await page.clock.runFor(60_000);
  await expect(banner).toBeVisible();
  await expect(page.locator("html")).toHaveAttribute("data-offline", "");
  await expect(c).toHaveAttribute("data-state", "fresh");
  await expect(c.locator('[data-qd-text="value"]')).not.toBeEmpty();
  // the browser goes offline too; the age passes the stale limit (1 h)
  await context.setOffline(true);
  await page.clock.fastForward(600_000);
  await page.clock.runFor(15_000);
  await expect(c).toHaveAttribute("data-state", "stale");
  await expect(c.locator(".live__badge")).toBeVisible();
  await expect(c.locator(".live__badge")).toHaveText(fill(w.stale, { time: fill(w.dur.h, { n: 1 }) }));
  expect(boxDiff(await box(c), ref), "offline box").toBe("");
  // the banner moves nothing and is not glass
  const bannerStyle = await banner.evaluate((b) => [getComputedStyle(b).position, getComputedStyle(b).backdropFilter]);
  expect(bannerStyle).toEqual(["fixed", "none"]);
  await c.scrollIntoViewIfNeeded();
  await shot(page, `states-kit-offline-${testInfo.project.name}-vi`);
  // "Thử kết nối lại" reads at once; still no answer, so the banner stays
  const before = tries;
  await banner.getByRole("button").click({ force: true });
  await expect.poll(() => tries).toBeGreaterThan(before);
  await expect(banner).toBeVisible();
  // back online: the browser's event re-reads, the answer hides the banner
  await page.unroute("**/api/kit*");
  await page.route("**/api/kit*", (route) =>
    route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify({ demo: envelope("fresh", { age_s: 0 }) }) }),
  );
  await context.setOffline(false);
  await expect(banner).toBeHidden();
  await expect(c).toHaveAttribute("data-state", "fresh");
});

test("about popover of a card opens by click, tap and keyboard (A16)", async ({ page }, testInfo) => {
  await openKit(page, PAGES[0]);
  await settle(page);
  const button = card(page, "fresh").locator(".about");
  const pop = page.locator("#about-kit-fresh");
  const size = await button.boundingBox();
  expect(Math.min(size.width, size.height), "about target").toBeGreaterThanOrEqual(testInfo.project.name === "1440" ? 24 : 44);
  expect(await openPopover(page, "about-kit-fresh")).toBe(true);
  await page.keyboard.press("Escape");
  await expect(pop).toBeHidden();
  await expect(button).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(pop).toBeVisible();
  await page.keyboard.press("Escape");
  if (testInfo.project.use.hasTouch) {
    await button.tap();
    await expect(pop).toBeVisible();
  }
});

// R1-1 M1: wherever its button is, a popover opens inside the window (next
// to the button when a side has room, else centred, never taller than the
// window). Every popover of the page, its button scrolled to the top, the
// middle and the bottom of a 1440 × 760 and a 390 × 844 window. The seeded
// data fill the day details, the tallest popover.
test.describe("popovers stay inside the window", () => {
  let seeded;
  test.beforeAll(async () => {
    seeded = await startQdash({ seed: "fresh" });
  });
  test.afterAll(async () => {
    await seeded?.stop();
  });
  for (const p of PAGES) {
    test(`every popover, its button at the top, middle and bottom ${p.path}`, async ({ page }, testInfo) => {
      if (testInfo.project.name === "1440") await page.setViewportSize({ width: 1440, height: 760 });
      await guardOrigin(page, new URL(seeded.base).origin);
      await open(page, new URL(p.path, seeded.base).href, { theme: "light" });
      await settle(page);
      const out = [];
      let opened = 0;
      for (const id of await popoverIds(page)) {
        for (const at of [0.15, 0.5, 0.85]) {
          const r = await page.evaluate(
            async ({ id, at }) => {
              const frames = () => new Promise((res) => requestAnimationFrame(() => requestAnimationFrame(res)));
              const pop = document.getElementById(id);
              const button = [...document.querySelectorAll(`[popovertarget="${id}"]:not([popovertargetaction="hide"])`)].find((b) =>
                b.checkVisibility({ visibilityProperty: true }),
              );
              if (!button) return null;
              // the button's centre at `at` of the window's height, as near as the page scrolls
              const b = button.getBoundingClientRect();
              window.scrollBy({ top: b.top + b.height / 2 - innerHeight * at, behavior: "instant" });
              await frames();
              // the pages snap (layout v3): a button the scroll cannot bring
              // into the window is not one a user can press there
              const seen = button.getBoundingClientRect();
              if (seen.bottom <= 0 || seen.top >= innerHeight) return { skipped: true };
              button.click();
              await frames();
              await Promise.all(document.getAnimations().map((a) => a.finished.catch(() => null)));
              const box = pop.getBoundingClientRect();
              const y = button.getBoundingClientRect();
              const open = pop.matches(":popover-open");
              pop.hidePopover();
              await frames();
              return {
                open,
                button: Math.round(y.top + y.height / 2),
                box: [box.left, box.top, box.right, box.bottom].map(Math.round),
                inside: box.left >= -0.5 && box.top >= -0.5 && box.right <= innerWidth + 0.5 && box.bottom <= innerHeight + 0.5,
                size: [innerWidth, innerHeight],
              };
            },
            { id, at },
          );
          if (!r || r.skipped) continue;
          opened += 1;
          if (!r.open) out.push(`#${id} (button at y ${r.button}) did not open`);
          else if (!r.inside) out.push(`#${id} (button at y ${r.button}): box ${r.box.join(", ")} outside ${r.size.join(" × ")}`);
        }
      }
      // layout v3: an app's about box opens from inside the apps card's
      // about box (contract A16), so fewer buttons are on the page itself
      expect(opened, "popovers opened").toBeGreaterThanOrEqual(24);
      expect(out).toEqual([]);
    });
  }
});

test.describe("embed", () => {
  test("sized placeholder, sandboxed frame near the viewport, failure and Thử lại", async ({ page }) => {
    const csp = [];
    await page.addInitScript(() => Object.defineProperty(Navigator.prototype, "connection", { get: () => ({ saveData: true }) }));
    await guardOrigin(page, new URL(kit.base).origin);
    let mode = "hold";
    await page.route(FRAME, (route) => (mode === "hold" ? undefined : route.fulfill(BLANK)));
    page.on("console", (m) => {
      if (/Content Security Policy/i.test(m.text())) csp.push(m.text());
    });
    await open(page, new URL("/", kit.base).href);
    await settle(page);
    const embed = page.locator('[data-qd="embed"]');
    const ref = await box(embed);
    await expect(embed).toHaveAttribute("data-state", "pending");
    expect(await embed.locator("iframe").count(), "no frame before it nears the viewport").toBe(0);
    // the frame never answers: after data-timeout (3 s in the test card) the failure state
    await embed.scrollIntoViewIfNeeded();
    await expect(embed).toHaveAttribute("data-state", "error", { timeout: 10_000 });
    const retry = embed.getByRole("button");
    await expect(retry).toBeVisible();
    await retry.evaluate((b) => b.scrollIntoView({ block: "center" }));
    await expect(embed.getByRole("link")).toBeVisible();
    expect(boxDiff(await box(embed), ref), "error box").toBe("");
    mode = "answer";
    await retry.click();
    await expect(embed).toHaveAttribute("data-state", "ready");
    const frame = embed.locator("iframe");
    await expect(frame).toHaveAttribute("sandbox", SANDBOX);
    await expect(frame).toHaveAttribute("title", (await embed.getAttribute("data-title")) || "");
    await expect(frame).toHaveAttribute("src", FRAME);
    expect(boxDiff(await box(embed), ref), "ready box").toBe("");
    expect(csp, "CSP reports").toEqual([]);
  });
});

test.describe("group header (A15)", () => {
  for (const p of PAGES) {
    test(`button, stored only after a collapse ${p.path}`, async ({ page }, info) => {
      test.skip(info.project.name === "1440", "the title only from 1000 px (release-1-8-2.spec)");
      await guard(page);
      await open(page, p.path);
      await settle(page);
      await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("groups"));
      const title = (await page.locator("#markets-h").textContent()).trim();
      const button = page.getByRole("button", { name: title, exact: true });
      await expect(button).toHaveAttribute("aria-expanded", "true");
      expect(await page.evaluate(() => localStorage.getItem("qdash:groups")), "nothing stored before a collapse").toBeNull();
      const others = page.locator("#markets > .group > :not(.group__fold)");
      const n = await others.count();
      expect(n).toBeGreaterThan(0);
      await button.click();
      await expect(button).toHaveAttribute("aria-expanded", "false");
      for (let i = 0; i < n; i++) await expect(others.nth(i)).toBeHidden();
      expect(JSON.parse(await page.evaluate(() => localStorage.getItem("qdash:groups")))).toEqual(["markets"]);
      await page.reload();
      await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("groups"));
      await expect(button).toHaveAttribute("aria-expanded", "false");
      for (let i = 0; i < n; i++) await expect(others.nth(i)).toBeHidden();
      // keyboard opens it again; an open group leaves no trace
      await button.focus();
      await page.keyboard.press("Enter");
      await expect(button).toHaveAttribute("aria-expanded", "true");
      await expect(others.first()).toBeVisible();
      expect(JSON.parse(await page.evaluate(() => localStorage.getItem("qdash:groups")))).toEqual([]);
    });
  }

  test("works without script", async ({ browser }, testInfo) => {
    const context = await browser.newContext({ javaScriptEnabled: false, viewport: testInfo.project.use.viewport });
    const page = await context.newPage();
    await page.goto(new URL("/", baseUrl()).href);
    const fold = page.locator("#markets > .group > details.group__fold");
    await expect(fold).toHaveAttribute("open", "");
    // the page's top under the header, where a reader lands (the phone's
    // bottom bar would cover a header scrolled only just into view)
    await page.locator("#markets").evaluate((el) => el.scrollIntoView({ block: "start" }));
    const others = page.locator("#markets > .group > :not(.group__fold)");
    await expect(others.first()).toBeVisible();
    await fold.locator("summary").click();
    await expect(others.first()).toBeHidden();
    await fold.locator("summary").click();
    await expect(others.first()).toBeVisible();
    await context.close();
  });
});

test("at rest: no animation after 3 s, glass within budget", async ({ page }) => {
  await openKit(page, PAGES[0]);
  await settle(page);
  for (const c of Object.keys(CASES)) {
    await card(page, c).scrollIntoViewIfNeeded();
  }
  await page.waitForTimeout(3000);
  expect(await page.evaluate(() => document.getAnimations().length)).toBe(0);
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
