// Motion at rest (ARCHITECTURE-D0 § 9, RQ-07 D2): after 3 s without input,
// document.getAnimations() is empty. A finished fill-forwards animation stays
// in the list (RQ-07 finding 9), so it fails too. Both motion settings the
// system can ask for are covered; effects off is "nothing at all" by rule.
// R1-18 adds, on the example config with seeded data (every card full): the
// same rest check at the top, the middle and the bottom of the page after a
// walk through every section; interactions (popovers, theme, groups, search)
// that leave nothing running under reduced motion and, at once, under effects
// off; and idle mode (dimmed, motion off, polling paused, woken by input).

import { expect, test } from "@playwright/test";

import { BUDGETS, NOW, PAGES, THEMES } from "../lib/fixture.mjs";
import { animationsNow, scrollStops, visitAll } from "../lib/measure.mjs";
import { closePopovers, guard, label, nextFrames, open, openPopover, settle } from "../lib/page.mjs";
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

// Layout v3 (owner 18/12/2026; features/cardfx.js): the cards of a page rise
// once when the user scrolls the page into view, transform and opacity only
// (no layout shift), and leave nothing behind; a soft glow follows a fine
// pointer over the glass cards. Neither runs under reduced motion; without
// script every card is simply there.
test.describe("card effects (layout v3)", () => {
  /** Layout shifts from now on (the page's own, not after input). */
  const watchShifts = (page) =>
    page.evaluate(() => {
      window.__qdShifts = [];
      new PerformanceObserver((list) => {
        for (const e of list.getEntries()) if (!e.hadRecentInput) window.__qdShifts.push(e.value);
      }).observe({ type: "layout-shift" });
    });

  test("entrance: the second page's cards (Lịch & Thời tiết, owner 19/12/2026) rise once on a wheel scroll, then nothing is left", async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "a wheel scroll on a desktop");
    await openSeeded(page, PAGES[0]);
    await settle(page);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("cardfx"));
    const cards = page.locator("#calendar .pg__grid > *");
    const n = await cards.count();
    expect(n).toBeGreaterThan(1);
    // off screen: waiting, transparent and a little lower
    for (let i = 0; i < n; i++) await expect(cards.nth(i)).toHaveAttribute("data-rv", "wait");
    expect(await cards.first().evaluate((el) => getComputedStyle(el).opacity)).toBe("0");
    await watchShifts(page);
    await page.mouse.move(700, 450);
    await page.mouse.wheel(0, 400);
    await expect(cards.first()).toHaveAttribute("data-rv", "in");
    // staggered: a later card starts later
    const delays = await cards.evaluateAll((els) => els.map((el) => getComputedStyle(el).transitionDelay));
    expect(delays[1], "staggered").not.toBe(delays[0]);
    // done: no attribute, no index, nothing running, no shift
    for (let i = 0; i < n; i++) await expect(cards.nth(i)).not.toHaveAttribute("data-rv", /.*/, { timeout: 4000 });
    expect(await cards.first().evaluate((el) => el.style.getPropertyValue("--rv-i"))).toBe("");
    expect(await page.evaluate(animationsNow), "animations after the entrance").toEqual([]);
    expect(await page.evaluate(() => window.__qdShifts.reduce((a, b) => a + b, 0)), "layout shift of the entrance").toBe(0);
  });

  test("entrance: none under reduced motion, none without script", async ({ page, browser }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "one width is enough");
    await page.emulateMedia({ reducedMotion: "reduce" });
    await openSeeded(page, PAGES[0]);
    await settle(page);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("cardfx"));
    expect(await page.locator("[data-rv]").count(), "nothing waits under reduced motion").toBe(0);
    const context = await browser.newContext({ javaScriptEnabled: false, viewport: { width: 1440, height: 900 } });
    const bare = await context.newPage();
    await bare.goto(new URL("/", seeded.base).href);
    const hidden = await bare.locator("#markets .pg__grid > *").evaluateAll((els) => els.filter((el) => getComputedStyle(el).opacity !== "1").length);
    expect(hidden, "every card visible without script").toBe(0);
    await context.close();
  });

  test("glow: follows a mouse over a glass card, off under reduced motion and on touch", async ({ page }, testInfo) => {
    await openSeeded(page, PAGES[0]);
    await settle(page);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("cardfx"));
    const today = page.locator(".today");
    const b = await today.boundingBox();
    if (testInfo.project.name === "390") {
      // touch: no glow layer at all
      await today.tap({ position: { x: 20, y: 20 } }).catch(() => {});
      expect(await page.locator(".glow").count(), "no glow on touch").toBe(0);
      return;
    }
    await page.mouse.move(b.x + 40, b.y + 40);
    await page.mouse.move(b.x + 60, b.y + 50);
    const layer = today.locator(":scope > .glow > span");
    await expect(layer).toHaveCount(1);
    const at = () => layer.evaluate((el) => [el.style.getPropertyValue("--gx"), el.style.getPropertyValue("--gy")]);
    await expect.poll(at).toEqual(["60px", "50px"]);
    await page.mouse.move(b.x + 160, b.y + 90);
    await expect.poll(at).toEqual(["160px", "90px"]);
    expect(await today.evaluate((el) => getComputedStyle(el.querySelector(":scope > .glow")).opacity)).not.toBe("0");
    // the layer moves nothing: the card keeps its box
    const after = await today.boundingBox();
    expect([after.x, after.y, after.width, after.height]).toEqual([b.x, b.y, b.width, b.height]);
    // reduced motion: the glow goes
    await page.mouse.move(0, 0);
    await page.emulateMedia({ reducedMotion: "reduce" });
    await expect(page.locator("html")).toHaveAttribute("data-motion", "reduced");
    await page.mouse.move(b.x + 40, b.y + 40);
    await page.waitForTimeout(400);
    const glow = today.locator(":scope > .glow");
    expect(await glow.evaluate((el) => getComputedStyle(el).opacity), "no glow under reduced motion").toBe("0");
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
