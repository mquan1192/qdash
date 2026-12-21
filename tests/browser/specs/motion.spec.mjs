// Motion at rest (ARCHITECTURE-D0 § 9, RQ-07 D2): after 3 s without input,
// document.getAnimations() is empty. A finished fill-forwards animation stays
// in the list (RQ-07 finding 9), so it fails too. Both motion settings the
// system can ask for are covered; effects off is "nothing at all" by rule.
// R1-18 adds, on the example config with seeded data (every card full): the
// same rest check at the top, the middle and the bottom of the page after a
// walk through every section; interactions (popovers, theme, groups, search)
// that leave nothing running under reduced motion and, at once, under effects
// off; and idle mode (dimmed, motion off, polling paused, woken by input).
// R2-19 adds the states R2 added (lib/r2-states.mjs) at rest, in full motion,
// under reduced motion and with effects off.

import { expect, test } from "@playwright/test";

import { BUDGETS, NOW, PAGES, THEMES } from "../lib/fixture.mjs";
import { animationsNow, scrollStops, visitAll } from "../lib/measure.mjs";
import { closePopovers, guard, label, nextFrames, open, openPopover, settle } from "../lib/page.mjs";
import { R2_STATES, openState, ready, startServers, stopServers } from "../lib/r2-states.mjs";
import { startQdash } from "../lib/seed.mjs";
import { guardOrigin } from "../lib/states.mjs";

for (const reducedMotion of ["no-preference", "reduce"]) {
  test.describe(`motion ${reducedMotion}`, () => {
    test.use({ reducedMotion });
    for (const p of PAGES) {
      for (const theme of THEMES) {
        test(`animations idle ${label(p, theme)}`, async ({ page }) => {
          await guard(page);
          await open(page, p.path, { theme });
          await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("status"));
          // No pointer, key, scroll or wheel from here on.
          await page.waitForTimeout(3000);
          const running = await page.evaluate(() =>
            document.getAnimations().map((a) => {
              const t = a.effect && a.effect.target;
              const name = a.animationName || a.transitionProperty || a.constructor.name;
              const where = t ? `${t.tagName.toLowerCase()}${t.id ? `#${t.id}` : ""}.${String(t.className).split(" ")[0]}` : "?";
              const timing = a.effect ? a.effect.getComputedTiming() : {};
              return `${name} on ${where}${a.effect?.pseudoElement || ""}: ${a.playState}, iterations ${timing.iterations}`;
            }),
          );
          expect(running.length, `animations after 3 s idle:\n${running.join("\n")}`).toBeLessThanOrEqual(
            BUDGETS.animations_idle,
          );
        });
      }
    }
  });
}

let seeded;
test.beforeAll(async () => {
  seeded = await startQdash({ seed: "fresh", configFile: "config/example/qdash.toml" });
});
test.afterAll(async () => {
  await seeded?.stop();
});

async function openSeeded(page, p, { theme = "light", clock = false } = {}) {
  await guardOrigin(page, new URL(seeded.base).origin);
  await page.addInitScript((theme) => localStorage.setItem("qdash:theme", theme), theme);
  if (clock) await page.clock.install({ time: new Date(NOW) });
  else await page.clock.setFixedTime(new Date(NOW));
  await page.goto(new URL(p.path, seeded.base).href, { waitUntil: "load" });
}

/** The animations running after `ms` without input, as a failure message ("" when none). */
async function idleFor(page, ms, where) {
  await page.waitForTimeout(ms);
  const running = await page.evaluate(animationsNow);
  return running.length > BUDGETS.animations_idle ? `${where}: ${running.join("; ")}` : "";
}

for (const reducedMotion of ["no-preference", "reduce"]) {
  test.describe(`motion seeded ${reducedMotion}`, () => {
    test.use({ reducedMotion });
    // One language per mode (the page is the same; the rest above covers the top
    // of both): vi under no-preference, en under reduce.
    for (const p of PAGES.filter((p) => p.lang === (reducedMotion === "reduce" ? "en" : "vi"))) {
      test(`animations idle at the bottom and the middle of the page ${p.path}`, async ({ page }) => {
        await openSeeded(page, p, { theme: p.lang === "vi" ? "light" : "dark" });
        await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("status"));
        // Walk down through every section (no waiting), then rest 3 s at the
        // bottom and 3 s at the middle with no input in between.
        await visitAll(page);
        const stops = await scrollStops(page);
        for (const y of stops) {
          await page.evaluate((y) => window.scrollTo(0, y), y);
          await nextFrames(page);
        }
        const problems = [await idleFor(page, 3000, "bottom after 3 s")];
        await page.evaluate((y) => window.scrollTo(0, y), stops[Math.floor(stops.length / 2)]);
        problems.push(await idleFor(page, 3000, "middle after 3 s"));
        expect(problems.filter(Boolean), "animations still running at rest").toEqual([]);
      });
    }
  });
}

/** Does something on each section and returns what is still animating `settleMs` after each step. */
async function interact(page, settleMs) {
  const left = [];
  const check = async (what) => {
    if (settleMs) await page.waitForTimeout(settleMs);
    else await nextFrames(page);
    const running = await page.evaluate(animationsNow);
    if (running.length) left.push(`${what}: ${running.join("; ")}`);
  };
  for (const id of ["qd-search", "qd-controls", "about-today", "qd-donate"]) {
    if (await openPopover(page, id)) {
      await check(`#${id} open`);
      await closePopovers(page);
      await check(`#${id} closed`);
    }
  }
  const all = await scrollStops(page);
  const stops = [all[0], all[Math.floor(all.length / 2)], all[all.length - 1]];
  for (const y of stops) {
    // Keep the pointer off the page's hover popovers (the door legend): what the
    // pointer opens on its way is not what this step measures.
    await page.mouse.move(0, 0);
    await page.evaluate((y) => window.scrollTo(0, y), y);
    await check(`scroll ${y}`);
  }
  await page.mouse.move(0, 0);
  await page.evaluate(() => window.scrollTo(0, 0));
  const toggle = page.locator(".group__toggle").first();
  await toggle.click();
  await check("group closed");
  await toggle.click();
  await check("group opened");
  const more = page.locator(".today__more").filter({ visible: true }).first();
  if (await more.count()) {
    await more.click();
    await check("Today details open");
    await more.click();
    await check("Today details closed");
  }
  return left;
}

for (const p of PAGES.filter((p) => p.lang === "vi")) {
  // Reduced motion allows a short fade; a moment later nothing may run.
  test.describe("motion seeded reduced interactions", () => {
    test.use({ reducedMotion: "reduce" });
    test(`reduced motion: nothing runs after each interaction ${p.path}`, async ({ page }) => {
      await openSeeded(page, p);
      await settle(page);
      await visitAll(page);
      await page.evaluate(() => window.scrollTo(0, 0));
      expect(await page.evaluate(() => document.documentElement.dataset.motion)).toBe("reduced");
      expect(await interact(page, 300), "animations left after interactions under reduced motion").toEqual([]);
    });
  });

  // Effects off is nothing at all: not even for a frame after the action.
  test(`effects off: nothing runs, not even after an interaction ${p.path}`, async ({ page }) => {
    await openSeeded(page, p, { theme: "dark" });
    await settle(page);
    await visitAll(page);
    expect(await openPopover(page, "qd-controls")).toBe(true);
    await page.locator('#qd-controls [data-qd="effects"]').click();
    await expect(page.locator("html")).toHaveAttribute("data-motion", "off");
    await closePopovers(page);
    await nextFrames(page);
    expect(await page.evaluate(animationsNow), "animations the moment effects went off").toEqual([]);
    expect(await interact(page, 0), "animations running right after an interaction with effects off").toEqual([]);
    // and it holds through a theme change
    await page.evaluate(() => document.querySelector('#qd-theme [data-theme-set="light"], #qd-controls [data-theme-set="light"]')?.click());
    await nextFrames(page);
    expect(await page.evaluate(animationsNow), "animations after a theme change with effects off").toEqual([]);
  });

  // Idle (A6): after five minutes without input the page dims, motion is off
  // and polling stops; any input wakes it.
  test(`idle (vi): dimmed, motion off, nothing runs, any input wakes ${p.path}`, async ({ page }) => {
    const api = [];
    page.on("request", (r) => {
      if (new URL(r.url()).pathname.startsWith("/api/")) api.push(Date.now());
    });
    await openSeeded(page, p, { clock: true });
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("idle"), null, { polling: 100 });
    await expect(page.locator("html")).toHaveAttribute("data-motion", "full");
    await page.clock.runFor(5 * 60 * 1000 + 2000);
    await expect(page.locator("html")).toHaveAttribute("data-motion", "off");
    await expect(page.locator("html")).toHaveAttribute("data-idle", /.*/);
    await nextFrames(page);
    expect(await page.evaluate(animationsNow), "animations while idle").toEqual([]);
    // Polling is paused: a further hour of page time asks the server for nothing.
    const polled = api.length;
    await page.clock.runFor(60 * 60 * 1000);
    expect(api.length - polled, "/api/* requests while idle").toBe(0);
    // Any input wakes it.
    await page.mouse.move(40, 40);
    await expect(page.locator("html")).toHaveAttribute("data-motion", "full");
    await expect(page.locator("html")).not.toHaveAttribute("data-idle", /.*/);
  });
}

// Page change (owner 20/12/2026, stronger 21/12/2026 09:01 VN;
// features/cardfx.js): when the user scrolls a page into view its cards
// fly in from outside and fade in, one after another (Web Animations,
// transform and opacity only, no layout shift), and leave nothing behind.
// The direction of each card comes from its box when it plays: on two
// columns the left one from the left and the right one from the right on
// the way down, the other way on the way up (80 px); a card that spans the
// row from below on the way down, from above on the way up (60 px), at any
// width and after a resize. Under reduced motion they only fade; with
// effects off nothing plays; without script every card is simply there.
// The tiles highlight on hover with no layer that follows the pointer (the
// R2 hover glow is gone).
test.describe("card effects", () => {
  /** Layout shifts from now on (the page's own, not after input). */
  const watchShifts = (page) =>
    page.evaluate(() => {
      window.__qdShifts = [];
      new PerformanceObserver((list) => {
        for (const e of list.getEntries()) if (!e.hadRecentInput) window.__qdShifts.push(e.value);
      }).observe({ type: "layout-shift" });
    });
  /** The page change's own animations on the cards of a page (`sel`: its block). */
  const blockAnims = (page, sel) =>
    page.evaluate(
      (sel) =>
        document
          .getAnimations()
          .filter((a) => !a.animationName && !a.transitionProperty && a.effect?.target?.parentElement?.matches?.(sel))
          .map((a) => {
            const from = a.effect.getKeyframes()[0];
            const m = /^translate\((-?\d+)px(?:, (-?\d+)px)?\) scale\(([\d.]+)\)$/.exec(from.transform || "");
            return {
              card: ["cal", "rain", "today-wrap", "pstrip", "door", "sc", "ddc", "prices", "ticker", "news"].find((c) => a.effect.target.classList.contains(c)) || a.effect.target.className,
              delay: a.effect.getTiming().delay,
              end: a.effect.getComputedTiming().endTime,
              moves: Boolean(from.transform && from.transform !== "none"),
              opacity: Number(from.opacity),
              x: m ? Number(m[1]) : 0,
              y: m ? Number(m[2] || 0) : 0,
              scale: m ? Number(m[3]) : 1,
            };
          }),
      sel,
    );
  const cardAnims = (page, id) => blockAnims(page, `#${id} .pg__grid`);
  /** A page change by the user: a wheel notch, then the page brought into view. */
  const changeTo = async (page, id) => {
    await page.mouse.wheel(0, 40);
    await page.evaluate((id) => document.getElementById(id).scrollIntoView({ behavior: "instant" }), id);
  };

  test("page change: the second page's cards (Lịch & Thời tiết) fly in from their sides on a wheel scroll, then nothing is left", async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "a wheel scroll on a desktop");
    await openSeeded(page, PAGES[0]);
    await settle(page);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("cardfx"));
    const cards = page.locator("#calendar .pg__grid > *");
    const n = await cards.count();
    expect(n).toBeGreaterThan(1);
    // off screen nothing waits hidden: no attribute, fully opaque
    expect(await page.locator("[data-rv]").count()).toBe(0);
    expect(await cards.first().evaluate((el) => getComputedStyle(el).opacity)).toBe("1");
    await watchShifts(page);
    await page.mouse.move(700, 450);
    await page.mouse.wheel(0, 400);
    await expect.poll(() => cardAnims(page, "calendar").then((l) => l.length)).toBe(n);
    const anims = await cardAnims(page, "calendar");
    // one after another, 90 ms apart, transparent to opaque while flying in and growing, all within 1.1 s
    const delays = anims.map((a) => a.delay).sort((x, y) => x - y);
    expect(delays[1] - delays[0], "staggered").toBeGreaterThanOrEqual(80);
    expect(delays[1] - delays[0], "staggered").toBeLessThanOrEqual(100);
    for (const a of anims) {
      expect(a.moves && a.opacity === 0 && a.scale === 0.92, `${a.card}: fades in from 0 while it flies in and grows from 0.92`).toBe(true);
      expect(a.end, "ends within 1.1 s").toBeLessThanOrEqual(1100);
      expect(a.end - a.delay, "0.6 s each").toBe(600);
    }
    // two columns on the way down: the month from the left, the rain from the right
    const by = Object.fromEntries(anims.map((a) => [a.card, a]));
    expect([by.cal.x, by.cal.y], "the left column from the left").toEqual([-80, 0]);
    expect([by.rain.x, by.rain.y], "the right column from the right").toEqual([80, 0]);
    // done: nothing running, nothing set, no shift
    await expect.poll(() => cardAnims(page, "calendar").then((l) => l.length), { timeout: 4000 }).toBe(0);
    // (on the cards' page: the Đu đỉnh pulse of the overview, loaded at idle, is its own spec's)
    const left = await page.evaluate(() =>
      document
        .getAnimations()
        .filter((a) => a.effect?.target?.closest?.("#calendar"))
        .map((a) => `${a.animationName || a.transitionProperty || a.constructor.name} on ${a.effect.target.className}`),
    );
    expect(left, "animations after the page change").toEqual([]);
    expect(await cards.evaluateAll((els) => els.filter((el) => el.getAttribute("style")).length), "no style left").toBe(0);
    expect(await page.evaluate(() => window.__qdShifts.reduce((a, b) => a + b, 0)), "layout shift of the page change").toBe(0);
  });

  test("page change: one column (a phone, a narrow window, after a resize) from below on the way down, from above on the way up", async ({ page }, testInfo) => {
    await openSeeded(page, PAGES[0]);
    await settle(page);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("cardfx"));
    if (testInfo.project.name === "1440") await page.setViewportSize({ width: 720, height: 900 });
    await page.mouse.move(200, 400);
    await changeTo(page, "calendar");
    await expect.poll(() => cardAnims(page, "calendar").then((l) => l.length)).toBeGreaterThan(1);
    for (const a of await cardAnims(page, "calendar")) expect([a.card, a.x, a.y], "spans the row: from below").toEqual([a.card, 0, 60]);
    // a new page change while one runs cancels it: one animation per card at most
    await changeTo(page, "markets");
    await expect.poll(() => cardAnims(page, "markets").then((l) => l.length)).toBeGreaterThan(0);
    expect(await cardAnims(page, "calendar"), "the calendar's page change is cancelled").toEqual([]);
    const per = await page.evaluate(() => {
      const count = new Map();
      for (const a of document.getAnimations()) {
        if (a.animationName || a.transitionProperty || !a.effect?.target?.matches?.(".pg__grid > *, .hero__body > *")) continue;
        count.set(a.effect.target, (count.get(a.effect.target) || 0) + 1);
      }
      return Math.max(0, ...count.values());
    });
    expect(per, "Web Animations per card").toBeLessThanOrEqual(1);
    // down to the last page, then up again: the calendar's cards come from above
    await page.waitForTimeout(150);
    await page.evaluate(() => scrollTo(0, document.documentElement.scrollHeight));
    await page.waitForTimeout(1200);
    await changeTo(page, "calendar");
    await expect.poll(() => cardAnims(page, "calendar").then((l) => l.length)).toBeGreaterThan(1);
    for (const a of await cardAnims(page, "calendar")) expect([a.card, a.x, a.y], "spans the row: from above").toEqual([a.card, 0, -60]);
    // the same page back at two columns (a resize): each card from its side again
    if (testInfo.project.name === "1440") {
      await page.setViewportSize({ width: 1440, height: 900 });
      await page.waitForTimeout(1200);
      await page.evaluate(() => scrollTo(0, 0));
      await page.waitForTimeout(300);
      await changeTo(page, "calendar");
      await expect.poll(() => cardAnims(page, "calendar").then((l) => l.length)).toBeGreaterThan(1);
      const by = Object.fromEntries((await cardAnims(page, "calendar")).map((a) => [a.card, a]));
      expect([by.cal.x, by.rain.x], "two columns after the resize").toEqual([-80, 80]);
    }
  });

  test("page change: a key (PageDown) plays it too, and a second visit plays it again", async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "the pager of a desktop");
    await openSeeded(page, PAGES[0]);
    await settle(page);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("cardfx"));
    const n = await page.locator("#calendar .pg__grid > *").count();
    await page.mouse.move(700, 450);
    await page.keyboard.press("PageDown");
    await expect.poll(() => cardAnims(page, "calendar").then((l) => l.length)).toBe(n);
    await expect.poll(() => cardAnims(page, "calendar").then((l) => l.length), { timeout: 4000 }).toBe(0);
    // back to the overview: on the way up its right column comes from the
    // left and the price strip from the right; the Today card stays
    await page.keyboard.press("PageUp");
    await expect.poll(() => blockAnims(page, ".hero__body").then((l) => l.length)).toBeGreaterThan(2);
    const hero = Object.fromEntries((await blockAnims(page, ".hero__body")).map((a) => [a.card, a]));
    expect(hero["today-wrap"], "the Today card never moves").toBeUndefined();
    expect([hero.door.x, hero.sc.x, hero.pstrip.x], "the way up: the other sides").toEqual([-80, -80, 80]);
    await expect.poll(() => page.evaluate(() => Math.round(scrollY)), { timeout: 4000 }).toBe(0);
    await page.waitForTimeout(1200);
    // and down again: it plays again
    await page.keyboard.press("PageDown");
    await expect.poll(() => cardAnims(page, "calendar").then((l) => l.length)).toBe(n);
  });

  test("page change: nothing with effects off; every card whole in print", async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "one width is enough");
    await page.addInitScript(() => localStorage.setItem("qdash:effects", "off"));
    await openSeeded(page, PAGES[0]);
    await settle(page);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("cardfx"));
    await page.mouse.move(700, 450);
    await page.mouse.wheel(0, 400);
    await page.waitForTimeout(400);
    expect(await cardAnims(page, "calendar"), "effects off: no page change").toEqual([]);
    // effects on again, a page change, then print in the middle of it
    await page.evaluate(() => {
      localStorage.setItem("qdash:effects", "on");
      window.dispatchEvent(new StorageEvent("storage", { key: "qdash:effects" }));
    });
    await expect(page.locator("html")).toHaveAttribute("data-motion", "full");
    await page.mouse.wheel(0, 400);
    await expect.poll(() => cardAnims(page, "markets").then((l) => l.length)).toBeGreaterThan(0);
    await page.evaluate(() => window.dispatchEvent(new Event("beforeprint")));
    expect(await cardAnims(page, "markets"), "printing ends the page change").toEqual([]);
    const faint = await page.locator("#markets .pg__grid > *").evaluateAll((els) => els.filter((el) => getComputedStyle(el).opacity !== "1").length);
    expect(faint, "every card whole for print").toBe(0);
  });

  test("page change: only fades under reduced motion; without script every card is there", async ({ page, browser }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "one width is enough");
    await page.emulateMedia({ reducedMotion: "reduce" });
    await openSeeded(page, PAGES[0]);
    await settle(page);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("cardfx"));
    await page.mouse.move(700, 450);
    await page.mouse.wheel(0, 400);
    await expect.poll(() => cardAnims(page, "calendar").then((l) => l.length)).toBeGreaterThan(1);
    for (const a of await cardAnims(page, "calendar")) expect(a.moves, "nothing rises under reduced motion").toBe(false);
    const context = await browser.newContext({ javaScriptEnabled: false, viewport: { width: 1440, height: 900 } });
    const bare = await context.newPage();
    await bare.goto(new URL("/", seeded.base).href);
    const hidden = await bare.locator("#markets .pg__grid > *").evaluateAll((els) => els.filter((el) => getComputedStyle(el).opacity !== "1").length);
    expect(hidden, "every card visible without script").toBe(0);
    await context.close();
  });

  test("hover: an app tile highlights whole, no layer follows the pointer", async ({ page }, testInfo) => {
    test.skip(testInfo.project.name === "390", "a mouse hover");
    await openSeeded(page, PAGES[0]);
    await settle(page);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("cardfx"));
    const link = page.locator(".door .tile__link").first();
    const look = () => link.evaluate((el) => ({ bg: getComputedStyle(el).backgroundColor, ring: getComputedStyle(el).boxShadow, kids: el.closest(".door").querySelectorAll("*").length }));
    const rest = await look();
    const b = await link.boundingBox();
    await page.mouse.move(b.x + 10, b.y + 10);
    await expect.poll(async () => (await look()).bg).not.toBe(rest.bg);
    const hover = await look();
    expect(hover.ring, "an accent ring").not.toBe("none");
    // nothing follows the pointer: no new element in the card, the same look elsewhere on the tile
    expect(hover.kids, "no layer added").toBe(rest.kids);
    await page.mouse.move(b.x + b.width - 10, b.y + b.height - 10);
    expect(await look()).toEqual(hover);
    expect(await page.locator(".glow").count(), "no glow layer").toBe(0);
  });
});

// One notch, one page (R2-L2, owner 18/12/2026; features/jump.js): where
// the snap is mandatory (1360 × 820 and up), one wheel gesture moves exactly
// one page, to the page's snap position (its top under the header): a mouse
// notch, a trackpad burst of small deltas; up returns. Zoom (Ctrl + wheel),
// a box that can still scroll and an open popover are left to the browser;
// reduced motion pages at once; a phone scrolls as always. Every page fits
// the snapport, so none traps the scroll.
test.describe("pager (one notch, one page)", () => {
  /** The scroll position that puts a page's top under the header. */
  const snapOf = (page, id) =>
    page.evaluate((id) => {
      const el = document.getElementById(id);
      const cs = getComputedStyle(document.documentElement);
      const margin = parseFloat(getComputedStyle(el).scrollMarginTop) || 0;
      return Math.max(0, Math.round(el.getBoundingClientRect().top + window.scrollY + margin - parseFloat(cs.scrollPaddingTop)));
    }, id);
  const scrollY = (page) => page.evaluate(() => Math.round(window.scrollY));
  /** Records whether each wheel event was taken (defaultPrevented), after jump.js saw it. */
  const watchWheel = (page) =>
    page.evaluate(() => {
      window.__qdWheel = [];
      window.addEventListener("wheel", (e) => window.__qdWheel.push(e.defaultPrevented), { passive: true });
    });
  /** Waits until the scroll has rested for 300 ms and returns where. */
  const rest = async (page) => {
    let y = await scrollY(page);
    for (let still = 0; still < 300; ) {
      await page.waitForTimeout(100);
      const next = await scrollY(page);
      still = next === y ? still + 100 : 0;
      y = next;
    }
    return y;
  };
  const ready = async (page) => {
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("jump"));
    await page.mouse.move(700, 450);
  };
  // features/jump.js ends a gesture after this long without a wheel event
  const QUIET_MS = 240;
  /**
   * A trackpad gesture: `n` wheel events of `dy` px at the point under the
   * mouse, all at once or one every 16 ms, dispatched inside the page.
   * Returns the longest gap between two events as the page saw them (their
   * timeStamp, the clock the pager reads).
   *
   * Why not page.mouse.wheel: each event is a CDP round trip and is stamped
   * when it reaches the browser, so on a busy machine the events of one
   * burst arrived up to 600 ms apart (measured), after the page had come to
   * rest, and the pager rightly took the late ones for a second gesture. A
   * trackpad's events carry the time they happened. Inside the page the
   * pace is kept by timers, not frames (a software-rendered frame can be
   * longer than the quiet that ends a gesture), and between two events the
   * page runs its other tasks (the move's scrollend among them).
   */
  const burst = (page, n, dy, paced = false) =>
    page.evaluate(
      ([n, dy, paced]) =>
        new Promise((done) => {
          const target = document.elementFromPoint(700, 450) || document.body;
          const times = [];
          const fire = () => {
            const e = new WheelEvent("wheel", { deltaY: dy, deltaMode: 0, clientX: 700, clientY: 450, bubbles: true, cancelable: true });
            target.dispatchEvent(e);
            times.push(e.timeStamp);
          };
          const end = () => done({ gap: Math.max(0, ...times.slice(1).map((t, i) => t - times[i])) });
          const t0 = performance.now();
          const step = () => {
            fire();
            if (times.length >= n) return end();
            if (!paced) return step();
            const due = t0 + times.length * 16;
            const wait = () => (performance.now() >= due ? step() : setTimeout(wait, 0));
            return wait();
          };
          step();
        }),
      [n, dy, paced],
    );
  /**
   * From the rest position `from`, a burst must turn exactly to `to`. A burst
   * the page itself saw with a gap of QUIET_MS or more (a machine so busy
   * that the page's timers stalled) was not one gesture, so it measures
   * nothing: it is sent again from `from`, three times at most.
   */
  const turnsOnce = async (page, from, n, dy, paced, to, what) => {
    for (let attempt = 1; ; attempt++) {
      await page.evaluate((y) => window.scrollTo({ top: y, behavior: "instant" }), from);
      expect(await rest(page), `${what}: start`).toBe(from);
      const { gap } = await burst(page, n, dy, paced);
      if (gap < QUIET_MS || attempt === 3) {
        expect(gap, `${what}: the events came as one gesture`).toBeLessThan(QUIET_MS);
        expect(await rest(page), what).toBe(to);
        return;
      }
    }
  };

  test("every page fits the snapport at 1440 × 900", async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "a desktop with mandatory snap");
    await openSeeded(page, PAGES[0]);
    await settle(page);
    await visitAll(page);
    const sizes = await page.evaluate(() => {
      const cs = getComputedStyle(document.documentElement);
      const port = window.innerHeight - parseFloat(cs.scrollPaddingTop) - parseFloat(cs.scrollPaddingBottom);
      return [...document.querySelectorAll("main > .pg")].map((el) => ({
        id: el.id,
        area: Math.round(el.getBoundingClientRect().height + (parseFloat(getComputedStyle(el).scrollMarginTop) || 0)),
        port: Math.round(port),
      }));
    });
    expect(sizes.length).toBe(4);
    for (const s of sizes) expect(s.area, `${s.id}: snap area vs snapport`).toBeLessThanOrEqual(s.port);
  });

  // R2-L4 (owner 19/12/2026): the overview's two columns fit one snapport
  // on every desktop pager screen, in both languages, so one notch is one
  // page there too; nothing inside it reaches past its bottom.
  test("the overview fits its snapport at every pager size, vi and en", async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "a desktop with mandatory snap");
    const out = [];
    for (const [width, height] of [[1360, 820], [1440, 900], [1920, 1080], [2560, 1440]]) {
      await page.setViewportSize({ width, height });
      for (const p of PAGES) {
        await openSeeded(page, p);
        await settle(page);
        const fit = await page.evaluate(() => {
          const cs = getComputedStyle(document.documentElement);
          const port = window.innerHeight - parseFloat(cs.scrollPaddingTop) - parseFloat(cs.scrollPaddingBottom);
          const el = document.getElementById("overview");
          const r = el.getBoundingClientRect();
          const area = r.height + (parseFloat(getComputedStyle(el).scrollMarginTop) || 0);
          const low = Math.max(...[...el.querySelectorAll(".hero__body > *")].map((c) => c.getBoundingClientRect().bottom));
          return { area: Math.round(area), port: Math.round(port), spill: Math.round(low - r.bottom) };
        });
        if (fit.area > fit.port) out.push(`${width}×${height} ${p.lang}: area ${fit.area} > snapport ${fit.port}`);
        if (fit.spill > 0) out.push(`${width}×${height} ${p.lang}: a block ends ${fit.spill} px below the page`);
      }
    }
    expect(out).toEqual([]);
  });

  test("a notch turns one page down and one up; keys land on the same stops", async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "a desktop with mandatory snap");
    await openSeeded(page, PAGES[0]);
    await ready(page);
    // page 2 is Lịch & Thời tiết, page 3 Thị trường (owner 19/12/2026)
    const second = await snapOf(page, "calendar");
    const third = await snapOf(page, "markets");
    expect(second).toBeGreaterThan(400);
    await watchWheel(page);
    await page.mouse.wheel(0, 120);
    expect(await rest(page), "one notch from the top").toBe(second);
    await page.mouse.wheel(0, 100);
    expect(await rest(page), "the next notch").toBe(third);
    // since 1.1.0 the world prices frame takes 60 % of the markets page
    // (owner change 7) and lies under the mouse's point; a frame keeps its
    // own wheel (features/jump.js), so the notch up is turned over the
    // left column
    const left = await page.locator(".ddc:not(.ddc--zone)").boundingBox();
    await page.mouse.move(left.x + left.width / 2, Math.min(left.y + left.height / 2, 600));
    await page.mouse.wheel(0, -120);
    expect(await rest(page), "a notch up").toBe(second);
    await page.mouse.wheel(0, -120);
    expect(await rest(page), "back to the overview").toBe(0);
    expect(await page.evaluate(() => window.__qdWheel), "every notch taken").toEqual([true, true, true, true]);
    // the browser's own keys and the jump bar stop at the same positions
    await page.keyboard.press("PageDown");
    expect(await rest(page)).toBe(second);
    await page.keyboard.press("ArrowDown");
    expect(await rest(page)).toBe(third);
    await page.keyboard.press("PageUp");
    expect(await rest(page)).toBe(second);
    await page.locator('.jump a[href$="#markets"]').click();
    expect(await rest(page)).toBe(third);
    await page.locator('.jump a[href$="#overview"]').click();
    expect(await rest(page)).toBe(0);
  });

  test("a trackpad burst turns exactly one page; lines count as a notch", async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "a desktop with mandatory snap");
    await openSeeded(page, PAGES[0]);
    await ready(page);
    const second = await snapOf(page, "calendar");
    await turnsOnce(page, 0, 10, 12, false, second, "ten small deltas: one page");
    // a long swipe with momentum (40 events, one a frame) is one gesture too
    await turnsOnce(page, second, 40, 30, true, await snapOf(page, "markets"), "a long swipe: one page");
    // deltaMode 1 (lines, as Firefox sends): three lines up is one notch
    await page.evaluate(() =>
      document.querySelector("#markets").dispatchEvent(new WheelEvent("wheel", { deltaY: -3, deltaMode: 1, bubbles: true, cancelable: true })),
    );
    expect(await rest(page), "three lines up").toBe(second);
  });

  test("left to the browser: zoom, a box that still scrolls, an open popover", async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "a desktop with mandatory snap");
    await openSeeded(page, PAGES[0]);
    await settle(page);
    await ready(page);
    await watchWheel(page);
    // Ctrl + wheel is zoom: not taken, no page turned
    await page.keyboard.down("Control");
    await page.mouse.wheel(0, 120);
    await page.keyboard.up("Control");
    expect(await rest(page)).toBe(0);
    // a box that can still scroll down keeps the wheel
    await page.evaluate(() => {
      const box = document.createElement("div");
      box.id = "qd-test-box";
      box.style.cssText = "position:fixed;left:600px;top:300px;width:200px;height:120px;overflow:auto;z-index:99;background:#fff";
      const tall = document.createElement("div");
      tall.style.height = "400px";
      box.append(tall);
      document.body.append(box);
    });
    await page.mouse.move(700, 360);
    await page.mouse.wheel(0, 120);
    await expect.poll(() => page.evaluate(() => document.getElementById("qd-test-box").scrollTop)).toBeGreaterThan(0);
    expect(await rest(page), "the page stays while the box scrolls").toBe(0);
    await page.evaluate(() => document.getElementById("qd-test-box").remove());
    // an open popover: the wheel is the browser's
    await page.mouse.move(700, 450);
    expect(await openPopover(page, "qd-controls")).toBe(true);
    await page.mouse.wheel(0, 120);
    await page.waitForTimeout(200);
    await closePopovers(page);
    expect(await page.evaluate(() => window.__qdWheel), "zoom, box and popover not taken").toEqual([false, false, false]);
  });

  test("reduced motion: a notch still turns the page, at once", async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "a desktop with mandatory snap");
    await page.emulateMedia({ reducedMotion: "reduce" });
    await openSeeded(page, PAGES[0]);
    await ready(page);
    await expect(page.locator("html")).toHaveAttribute("data-motion", "reduced");
    const second = await snapOf(page, "calendar");
    await page.evaluate(() => {
      window.__qdYs = [];
      window.addEventListener("scroll", () => window.__qdYs.push(Math.round(window.scrollY)), { passive: true });
    });
    await page.mouse.wheel(0, 120);
    expect(await rest(page)).toBe(second);
    // instant: no position between the two pages
    const between = await page.evaluate((m) => window.__qdYs.filter((y) => y > 0 && y < m), second);
    expect(between, "no smooth steps under reduced motion").toEqual([]);
  });

  test("below the mandatory snap the wheel scrolls as always (phone, short screen)", async ({ page }, testInfo) => {
    await openSeeded(page, PAGES[0]);
    await settle(page);
    await ready(page);
    if (testInfo.project.name === "390") {
      // a phone has no wheel in emulation: a wheel event is simply not taken
      const taken = await page.evaluate(
        () => !document.getElementById("markets").dispatchEvent(new WheelEvent("wheel", { deltaY: 120, bubbles: true, cancelable: true })),
      );
      expect(taken, "a wheel on a phone is not taken").toBe(false);
      expect(await rest(page)).toBe(0);
      return;
    }
    // a desktop window under 820 px tall: proximity snap, a plain scroll
    await page.setViewportSize({ width: 1440, height: 760 });
    await watchWheel(page);
    await page.mouse.move(700, 400);
    await page.mouse.wheel(0, 120);
    const y = await rest(page);
    expect(await page.evaluate(() => window.__qdWheel)).toEqual([false]);
    // the browser's own scroll (proximity may settle it a little): within the overview
    expect(y, "a plain scroll").toBeGreaterThan(0);
    expect(y, "not the next page").toBeLessThan(await snapOf(page, "calendar"));
  });
});

// The overview's entrance (R2-12; R2-PLAN § 2.5, css/motion.css,
// features/cardfx.js; owner 20/12/2026, 21:23 VN, stronger 21/12/2026,
// 09:01 VN): on every load the cards of the first screen fly in one after
// another (90 ms apart), going from soft (opacity 0.3) to sharp while they
// grow from 0.92, 0.6 s each: on two columns from their own side (80 px),
// on one column from below (60 px); the Today card (the clock, the LCP
// element) never moves; everything ends within 900 ms, <html data-entrance> becomes "done", the
// LCP element is never animated, nothing is left running, and nothing
// plays again within the page view: not when motion comes back. A second
// load plays it again. Reduced motion: only fades. None with effects off
// or without script.
test.describe("overview entrance", () => {
  // The entrance's own blocks (css/motion.css); a wordmark's fade when its
  // sprite arrives (css/door.css) is not the entrance.
  const ENTRANCE = ".hero__body > *";
  /** Records every animation of the first second: its name, target, end and whether it fades. */
  const recordEntrance = (page) =>
    page.addInitScript(() => {
      window.__qdEnt = new Map();
      window.__qdLcp = null;
      new PerformanceObserver((list) => {
        for (const e of list.getEntries()) window.__qdLcp = e.element;
      }).observe({ type: "largest-contentful-paint", buffered: true });
      const t0 = performance.now();
      const grab = () => {
        for (const a of document.getAnimations()) {
          if (window.__qdEnt.has(a) || !a.animationName) continue;
          window.__qdEnt.set(a, {
            name: a.animationName,
            target: a.effect.target,
            end: a.effect.getComputedTiming().endTime,
            delay: a.effect.getComputedTiming().delay,
            fades: a.effect.getKeyframes().some((k) => "opacity" in k),
            from: a.effect.getKeyframes()[0],
          });
        }
        if (performance.now() - t0 < 1500) requestAnimationFrame(grab);
      };
      requestAnimationFrame(grab);
    });
  const entranceOf = (page) =>
    page.evaluate((ENTRANCE) => {
      const hero = document.querySelector(".hero__body");
      const lcp = window.__qdLcp;
      return [...window.__qdEnt.values()]
        .filter((a) => hero.contains(a.target) && a.target.matches(ENTRANCE) && ["qd-card-in", "qd-card-soft"].includes(a.name))
        .map((a) => ({ name: a.name, card: a.target.classList[0], end: a.end, delay: a.delay, fades: a.fades, from: a.from, holdsLcp: Boolean(lcp && a.target.contains(lcp)), today: a.target.matches(".today-wrap") }));
    }, ENTRANCE);

  test("every load: 90 ms apart, 0.6 s each, < 900 ms, from the sides or below, done, LCP painted at once, nothing left, no replay in the page view", async ({ page }, testInfo) => {
    await recordEntrance(page);
    await openSeeded(page, PAGES[0]);
    await expect(page.locator("html")).toHaveAttribute("data-entrance", "done");
    const anims = await entranceOf(page);
    expect(anims.filter((a) => a.name === "qd-card-in" && a.fades).length, "the cards fade in while they rise").toBeGreaterThan(2);
    // one after another, 90 ms apart, each 0.6 s, soft (never transparent) and small
    const starts = anims.map((a) => a.delay).sort((x, y) => x - y);
    expect(starts[1] - starts[0], "staggered").toBeGreaterThanOrEqual(80);
    expect(starts[1] - starts[0], "staggered").toBeLessThanOrEqual(100);
    // two columns at 1440 (Today and the strip left, the rest right), one at 390
    const wide = testInfo.project.name === "1440";
    for (const a of anims) {
      expect(a.end, `${a.name} ends within 900 ms`).toBeLessThanOrEqual(900);
      expect(a.end - a.delay, `${a.name} lasts 0.6 s`).toBe(600);
      expect(Number(a.from.opacity), "starts at 0.3, never 0").toBe(0.3);
      const from = wide ? `translate(${a.card === "pstrip" ? -80 : 80}px) scale(0.92)` : "translate(0px, 60px) scale(0.92)";
      expect(a.from.transform, `${a.card}: flies in from its side or from below, growing from 0.92`).toBe(from);
    }
    expect(await page.evaluate(() => Boolean(window.__qdLcp)), "an LCP element").toBe(true);
    expect(anims.filter((a) => a.holdsLcp), "the LCP element is painted at once").toEqual([]);
    expect(anims.filter((a) => a.today), "the Today card never moves").toEqual([]);
    await settle(page);
    // (the Đu đỉnh pulse, loaded at idle, may still run: its own spec)
    const left = await page.evaluate(
      (sel) =>
        document
          .getAnimations()
          .filter((a) => a.effect?.target?.matches?.(sel))
          .map((a) => `${a.animationName || a.constructor.name} on ${a.effect.target.className}: ${a.playState}`),
      ENTRANCE,
    );
    expect(left, "nothing of the entrance left").toEqual([]);
    // effects off, then on again (as waking from idle): nothing plays again
    await page.evaluate(() => {
      localStorage.setItem("qdash:effects", "off");
      window.dispatchEvent(new StorageEvent("storage", { key: "qdash:effects" }));
    });
    await expect(page.locator("html")).toHaveAttribute("data-motion", "off");
    await page.evaluate(() => {
      localStorage.setItem("qdash:effects", "on");
      window.dispatchEvent(new StorageEvent("storage", { key: "qdash:effects" }));
    });
    await expect(page.locator("html")).toHaveAttribute("data-motion", "full");
    await nextFrames(page);
    // (the Đu đỉnh pulse of a first visit may still be in its 2.4 s: its own spec)
    const again = await page.evaluate(
      (sel) =>
        document.getAnimations().filter((a) => ["qd-card-in", "qd-card-soft"].includes(a.animationName) && a.effect.target.matches(sel)).length,
      ENTRANCE,
    );
    expect(again, "no replay when motion comes back").toBe(0);
    // another load of the same day plays it again
    await page.reload({ waitUntil: "load" });
    await expect(page.locator("html")).toHaveAttribute("data-entrance", "done");
    const second = await entranceOf(page);
    expect(second.filter((a) => a.name === "qd-card-in").length, "the entrance plays on every load").toBeGreaterThan(2);
    expect(second.filter((a) => a.today), "the Today card never moves").toEqual([]);
  });

  test("reduced motion: the cards fade, nothing rises; done", async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await recordEntrance(page);
    await openSeeded(page, PAGES[0]);
    await expect(page.locator("html")).toHaveAttribute("data-entrance", "done");
    const anims = await entranceOf(page);
    expect(anims.filter((a) => a.name === "qd-card-in"), "nothing rises").toEqual([]);
    expect(anims.filter((a) => a.name === "qd-card-soft").length, "the cards fade").toBeGreaterThan(1);
    for (const a of anims) expect(a.end).toBeLessThan(600);
  });

  test("print: every card whole, no entrance animation on paper", async ({ page }) => {
    await openSeeded(page, PAGES[0]);
    await page.emulateMedia({ media: "print" });
    const live = await page.evaluate(() =>
      [...document.querySelectorAll(".hero__body > *")].filter((el) => getComputedStyle(el).animationName !== "none" || getComputedStyle(el).opacity !== "1").length,
    );
    expect(live, "cards with an animation or less than full opacity in print").toBe(0);
  });

  test("effects off: no entrance, done at once; without script: no attribute, every block in place", async ({ page, browser }, testInfo) => {
    await page.addInitScript(() => localStorage.setItem("qdash:effects", "off"));
    await recordEntrance(page);
    await openSeeded(page, PAGES[0]);
    await expect(page.locator("html")).toHaveAttribute("data-entrance", "done");
    expect(await entranceOf(page)).toEqual([]);
    const context = await browser.newContext({ javaScriptEnabled: false, viewport: page.viewportSize() });
    const bare = await context.newPage();
    await bare.goto(new URL("/", seeded.base).href);
    expect(await bare.evaluate(() => document.documentElement.hasAttribute("data-entrance"))).toBe(false);
    expect(await bare.evaluate(() => document.getAnimations().length), `no animation without script (${testInfo.project.name})`).toBe(0);
    await context.close();
  });
});

// Number roll (R2-12; core/roll.js through core/dom.js change()): a live
// number that changes on screen rolls its changed digits (transform only,
// 400 ms); the element's own text is the new value at every moment (the
// rolling boxes are aria-hidden and hold no text), no box moves, and
// nothing is left. Reduced motion: a 160 ms fade. Effects off: the value
// just changes.
test.describe("number roll", () => {
  const STRIP = '.pstrip__i[data-k="usd"] [data-qd-text="strip"]';

  /** Serves a USD value with its last two digits changed and asks for it; returns old and new. */
  async function newPrice(page, [da, db] = [3, 7]) {
    const real = await page.evaluate(async () => (await fetch("/api/markets?lang=vi")).json());
    const before = real.usd.text.strip;
    const after = before.replace(/(\d)(\d)(\D*)$/, (m, a, b, rest) => `${(Number(a) + da) % 10}${(Number(b) + db) % 10}${rest}`);
    const next = structuredClone(real);
    next.usd.text = { ...next.usd.text, strip: after };
    await page.route("**/api/markets*", (route) => route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(next) }));
    return { before, after };
  }

  /**
   * Opens the overview on a fake clock and runs it until the roll module
   * (core/dom.js loads it 3 s after load) and the prices poller are in.
   */
  async function ready(page) {
    // (the resource timing buffer of the example page is full by then)
    const roll = page.waitForResponse((r) => /\/core\/roll\.[^/]*js$/.test(new URL(r.url()).pathname));
    await openSeeded(page, PAGES[0], { clock: true });
    // load + 3 s of page time, then the module arrives in real time
    await page.clock.runFor(5000);
    await roll;
    await page.waitForFunction(() =>
      ["prices", "offline"].every((id) => (document.documentElement.dataset.qdReady || "").split(" ").includes(id)),
    );
    // the overview's entrance has ended: its boxes stand still
    await page.waitForFunction(() => {
      const hero = document.querySelector(".hero__body");
      return (
        document.documentElement.dataset.entrance !== "" &&
        document.getAnimations().every((a) => a.playState !== "running" || !hero.contains(a.effect?.target ?? null))
      );
    });
    await page.evaluate(() => document.fonts.ready.then(() => true));
  }

  /** Re-reads every endpoint now (features/offline.js on "online") and records what the value does. */
  const refresh = (page) =>
    page.evaluate((sel) => {
      const el = document.querySelector(sel);
      window.__roll = { box: el.getBoundingClientRect().toJSON(), before: el.textContent, seen: [], shifts: 0 };
      new PerformanceObserver((list) => {
        for (const e of list.getEntries()) window.__roll.shifts += e.value;
      }).observe({ type: "layout-shift" });
      new MutationObserver(() => {
        const layer = el.querySelector(".roll");
        window.__roll.seen.push({
          text: el.textContent,
          layer: Boolean(layer),
          hidden: layer?.getAttribute("aria-hidden") ?? null,
          layerText: layer ? layer.textContent : "",
          box: el.getBoundingClientRect().toJSON(),
          anims: el.getAnimations({ subtree: true }).map((a) => ({
            props: [...new Set(a.effect.getKeyframes().flatMap((k) => Object.keys(k).filter((p) => !["offset", "easing", "composite", "computedOffset"].includes(p))))],
            ms: a.effect.getComputedTiming().endTime,
          })),
        });
      }).observe(el, { childList: true, characterData: true, subtree: true });
      window.dispatchEvent(new Event("online"));
    }, STRIP);

  test("a new price rolls into place, exact text, no shift, nothing left", async ({ page }) => {
    await ready(page);
    const { after } = await newPrice(page);
    await refresh(page);
    const value = page.locator(STRIP);
    await expect(value).toHaveText(after);
    await expect.poll(() => page.evaluate(() => window.__roll.seen.some((s) => s.layer))).toBe(true);
    const r = await page.evaluate(() => window.__roll);
    const rolling = r.seen.filter((s) => s.layer);
    for (const s of rolling) {
      expect(s.text, "the accessible text is the new value").toBe(after);
      expect(s.hidden, "the rolling boxes are hidden from screen readers").toBe("true");
      expect(s.layerText, "the rolling boxes hold no text").toBe("");
      // the line does not move; across the row a box may differ by a sub-pixel
      // rounding of the new characters (CI fonts: 55 → 54 px once), never more
      expect({ top: s.box.top, height: s.box.height }, "the value keeps its line").toEqual({ top: r.box.top, height: r.box.height });
      expect(Math.abs(s.box.left - r.box.left), `the value keeps its place (${r.before} → ${s.text})`).toBeLessThanOrEqual(1);
      expect(Math.abs(s.box.width - r.box.width), `the value keeps its width (${r.before} → ${s.text})`).toBeLessThanOrEqual(1);
      for (const a of s.anims) {
        expect(a.props, "transform only").toEqual(["transform"]);
        expect(a.ms).toBeLessThanOrEqual(500);
      }
    }
    expect(rolling.some((s) => s.anims.length > 0), "digits move").toBe(true);
    await expect(value.locator(".roll")).toHaveCount(0, { timeout: 2000 });
    await expect(value).not.toHaveClass(/is-roll/);
    // (the Đu đỉnh pulse and the mascot's blink may play meanwhile: their own specs)
    expect(await value.evaluate((el) => el.getAnimations({ subtree: true }).length), "nothing left after the roll").toBe(0);
    expect(await page.evaluate(() => window.__roll.shifts), "no layout shift").toBe(0);
  });

  test("reduced motion: a short fade; effects off: the value just changes", async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await openSeeded(page, PAGES[0]);
    await ready(page);
    let { after } = await newPrice(page);
    await refresh(page);
    await expect(page.locator(STRIP)).toHaveText(after);
    let r = await page.evaluate(() => window.__roll);
    expect(r.seen.some((s) => s.layer), "no rolling digits under reduced motion").toBe(false);
    const fade = r.seen.flatMap((s) => s.anims);
    expect(fade.length, "a fade").toBeGreaterThan(0);
    for (const a of fade) {
      expect(a.props).toEqual(["opacity"]);
      expect(a.ms).toBeLessThanOrEqual(160);
    }
    // effects off
    await page.evaluate(() => {
      localStorage.setItem("qdash:effects", "off");
      window.dispatchEvent(new StorageEvent("storage", { key: "qdash:effects" }));
    });
    await expect(page.locator("html")).toHaveAttribute("data-motion", "off");
    await page.unroute("**/api/markets*");
    ({ after } = await newPrice(page, [5, 1]));
    await refresh(page);
    await expect(page.locator(STRIP)).toHaveText(after);
    r = await page.evaluate(() => window.__roll);
    expect(r.seen.flatMap((s) => s.anims), "nothing moves with effects off").toEqual([]);
    expect(r.seen.some((s) => s.layer)).toBe(false);
  });
});

// Idle mode and the effects switch completed (R2-14; R2-PLAN § 2.8). With
// effects off, under reduced motion and in idle mode, at the top, the
// middle and the bottom of the page: no animation, no actor node, and no
// due actor plays in 60 s of page time (the scene's test hook schedules
// one in each window); in idle mode no /api/* request either. A hidden tab
// pauses polling and the scene without dimming, and on return reads only
// the sources older than their interval.
test.describe("idle and effects off (R2-14)", () => {
  let life;
  // seconds after the page started: one actor in each 60 s window of the
  // off and reduced runs, and in each idle window (idle after 5 minutes)
  const LIFE = "plane@30,boat@90,birds@150,plane@330,boat@700,birds@1060";
  test.beforeAll(async () => {
    life = await startQdash({ seed: "fresh", configFile: "config/example/qdash.toml", env: { QDASH_TEST_LIFE: LIFE } });
  });
  test.afterAll(async () => {
    await life?.stop();
  });

  async function openLife(page, { effects = "on" } = {}) {
    await guardOrigin(page, new URL(life.base).origin);
    await page.addInitScript(
      ({ spec, effects }) => {
        localStorage.setItem("qdash:theme", "light");
        localStorage.setItem("qdash:hint", "seen");
        if (effects === "off") localStorage.setItem("qdash:effects", "off");
        window.__life = [];
        window.__added = 0;
        document.addEventListener("qd:life", (e) => window.__life.push({ ...e.detail, at: performance.now() }));
        document.addEventListener("readystatechange", () => {
          if (document.readyState !== "interactive") return;
          document.documentElement.dataset.testLife = spec;
          for (const layer of document.querySelectorAll(".scene__life, .scene__fx")) {
            new MutationObserver((list) => {
              for (const m of list) window.__added += m.addedNodes.length;
            }).observe(layer, { childList: true });
          }
        });
      },
      { spec: LIFE, effects },
    );
    await page.clock.install({ time: new Date(NOW) });
    await page.goto(new URL("/", life.base).href, { waitUntil: "load" });
    // the scene starts late (load + 3 s, then idle)
    for (let i = 0; i < 40; i++) {
      const ready = await page.evaluate(() => (document.documentElement.dataset.qdReady || "").split(" "));
      if (ready.includes("scene") && ready.includes("idle") && ready.includes("status")) break;
      await page.clock.runFor(500);
    }
    expect(await page.evaluate(() => document.documentElement.dataset.qdReady)).toContain("scene");
  }

  const stopsOf = async (page) => {
    const all = await scrollStops(page);
    return [all[0], all[Math.floor(all.length / 2)], all[all.length - 1]];
  };

  for (const mode of ["off", "reduced", "idle"]) {
    test(`${mode}: no animation, no actor, no due actor plays in 60 s at the top, middle and bottom`, async ({ page }) => {
      test.setTimeout(150_000);
      const api = [];
      page.on("request", (r) => {
        if (new URL(r.url()).pathname.startsWith("/api/")) api.push(r.url());
      });
      if (mode === "reduced") await page.emulateMedia({ reducedMotion: "reduce" });
      await openLife(page, { effects: mode === "off" ? "off" : "on" });
      await expect(page.locator("html")).toHaveAttribute("data-motion", mode === "idle" ? "full" : mode);
      const problems = [];
      for (const [i, y] of (await stopsOf(page)).entries()) {
        const where = ["top", "middle", "bottom"][i];
        await page.evaluate((y) => window.scrollTo({ top: y, behavior: "instant" }), y);
        await nextFrames(page);
        if (mode === "idle") {
          // the scroll woke it; five quiet minutes later it rests again
          await page.clock.runFor(5 * 60 * 1000 + 2000);
          await expect(page.locator("html")).toHaveAttribute("data-idle", "");
          await expect(page.locator("html")).toHaveAttribute("data-motion", "off");
          // the dim: one layer that takes no input, filters nothing and says nothing
          const dim = await page.evaluate(() => {
            const cs = getComputedStyle(document.body, "::after");
            return { content: cs.content, events: cs.pointerEvents, filter: cs.filter, backdrop: cs.backdropFilter, position: cs.position };
          });
          expect(dim).toEqual({ content: '""', events: "none", filter: "none", backdrop: "none", position: "fixed" });
        }
        const from = await page.evaluate(() => ({ added: window.__added, life: window.__life.length, at: performance.now() }));
        const polled = api.length;
        await page.clock.runFor(60_000);
        await nextFrames(page);
        const now = await page.evaluate(
          (from) => ({
            nodes: document.querySelectorAll(".scene__life > *, .scene__fx > *").length,
            added: window.__added - from.added,
            due: window.__life.slice(from.life),
            animations: document.getAnimations().map((a) => a.animationName || a.transitionProperty || "script"),
          }),
          from,
        );
        if (now.nodes || now.added) problems.push(`${where}: ${now.nodes} actor nodes, ${now.added} added`);
        if (now.animations.length) problems.push(`${where}: animations ${now.animations.join(", ")}`);
        if (now.due.some((d) => d.played)) problems.push(`${where}: an actor played`);
        if (!now.due.length) problems.push(`${where}: no actor was due in the window (hook timing)`);
        if (mode === "idle" && api.length > polled) problems.push(`${where}: ${api.length - polled} /api/* requests while idle`);
      }
      expect(problems).toEqual([]);
    });
  }

  test("a hidden tab pauses polling and the scene without dimming; on return only old sources are read", async ({ page }) => {
    const api = [];
    page.on("request", (r) => {
      const u = new URL(r.url());
      if (u.pathname.startsWith("/api/")) api.push(u.pathname);
    });
    await page.addInitScript(() => {
      window.__hidden = false;
      Object.defineProperty(document, "hidden", { get: () => window.__hidden });
      Object.defineProperty(document, "visibilityState", { get: () => (window.__hidden ? "hidden" : "visible") });
    });
    await openLife(page);
    const every = await page.evaluate(() => {
      const s = JSON.parse(document.getElementById("qd-strings").textContent);
      return { status: s.status.every_s, markets: s.markets.every_s };
    });
    expect(every.status * 1000 + 5000, "status reads more often than markets").toBeLessThan(every.markets * 1000);
    const show = (hidden) =>
      page.evaluate((hidden) => {
        window.__hidden = hidden;
        document.dispatchEvent(new Event("visibilitychange"));
      }, hidden);
    // away longer than the status interval, shorter than markets'
    await show(true);
    let before = api.length;
    await page.clock.runFor(every.status * 1000 + 5000);
    expect(api.length - before, "no /api/* while hidden").toBe(0);
    await show(false);
    await page.clock.runFor(500);
    await expect.poll(() => api.slice(before)).toContain("/api/status");
    expect(api.slice(before), "markets is younger than its interval: not read on return").not.toContain("/api/markets");
    // away longer than the idle delay: no dim, no actor, nothing read
    await show(true);
    before = api.length;
    await page.clock.runFor(6 * 60 * 1000);
    expect(api.length - before, "no /api/* while hidden").toBe(0);
    expect(await page.evaluate(() => document.documentElement.hasAttribute("data-idle")), "hidden is not idle (no dim)").toBe(false);
    expect(await page.evaluate(() => window.__life.filter((d) => d.played).length), "no actor while hidden").toBe(0);
    await show(false);
    await page.clock.runFor(500);
    expect(await page.evaluate(() => document.documentElement.hasAttribute("data-idle")), "back: not idle").toBe(false);
    await expect.poll(() => api.slice(before)).toContain("/api/markets");
  });
});

// ---------------------------------------------------------------------------
// The states R2 added at rest: after the state's own motion is over (an
// occasion's effect plays for about three seconds, once) and 3 s without
// input, document.getAnimations() is empty. Under reduced motion and with
// effects off the occasion days play nothing at all (no effect layer, no
// animation). The number roll has its own tests above.

for (const mode of ["full", "reduced", "off"]) {
  test.describe(`R2 states at rest, ${mode} motion`, () => {
    test.describe.configure({ timeout: 120_000 });
    test.use({ reducedMotion: mode === "reduced" ? "reduce" : "no-preference" });
    let servers;
    test.beforeAll(async () => {
      servers = await startServers();
    });
    test.afterAll(async () => {
      await stopServers(servers);
    });

    // animations do not depend on the language: Vietnamese alone
    for (const state of R2_STATES.filter((s) => s.id !== "roll")) {
      test(`${state.id}`, async ({ page }) => {
        const occasion = Boolean(state.theme);
        const quiet = mode !== "full";
        // an occasion's effect does not exist when quiet: enter by hand
        await openState(page, servers, state, { effects: mode === "off" ? "off" : null, enter: !quiet || !occasion });
        if (occasion && !quiet) {
          await expect
            .poll(() => page.evaluate(() => document.querySelector(".scene__fx")?.childElementCount ?? 0), { message: "the effect ends", timeout: 30_000 })
            .toBe(0);
        }
        // no pointer, key, scroll or wheel from here on
        await page.waitForTimeout(3000);
        if (quiet && occasion) {
          expect(await page.evaluate(() => document.querySelector(".scene__fx")?.childElementCount ?? 0), "no effect layer when motion is reduced or off").toBe(0);
        }
        const running = await page.evaluate(animationsNow);
        expect(running.length, `animations at rest in the state ${state.id}:\n${running.join("\n")}`).toBeLessThanOrEqual(BUDGETS.animations_idle);
      });
    }
  });
}
