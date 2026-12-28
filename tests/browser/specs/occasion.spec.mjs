// Occasion effects, decorations and mascot behaviour (R2-PLAN § 2.4, task
// R2-11).
//
// Each built-in effect (mai, spark, star, petal, lantern, snow, carp,
// balloon, bat) plays on its
// day from config/example/qdash.toml: 12 to 24 particles drawn on one
// canvas of the device's pixel ratio (one layer, R2-11b), the last one done
// within 3 s, then 0 nodes and 0 animations; once per browser, day and
// occasion; never under effects off, reduced motion, an old page or a hidden
// tab, and a change of motion or an opened popover ends it at once; it never
// flies with a scene actor. An effect that lasts (effect_lasts, the
// Christmas snow) falls on instead, on every load; it stands still under a
// popover and goes and comes back with motion and the tab. The rain look has no effect and no module. The
// decorations of a phone keep clear of the Today card. The
// mascot (owner, 20/12/2026): its tooltip opens on a tap (it hops), beside
// it and never over the clock; Escape or its close button closes it; an
// tooltip never opens by itself, on an occasion day neither (owner,
// 22/12/2026); the occasion's greeting is in it.
//
// The server of each case runs at the day's instant (QDASH_TEST_NOW); the
// browser keeps its real clock, so the page is never "old" (data-rendered is
// the real render time). <html data-test-fx> makes features/occasion.js
// announce its decisions (qd:fx events).

import fs from "node:fs";
import os from "node:os";
import path from "node:path";

import { expect, test } from "@playwright/test";

import { NOW } from "../lib/fixture.mjs";
import { ROOT, startQdash } from "../lib/seed.mjs";
import { guardOrigin } from "../lib/states.mjs";

const EXAMPLE = "config/example/qdash.toml";
/** One day per effect (and decoration), 10:12 or 20:12 local time. */
const DAYS = {
  mai: { at: "2027-02-06T03:12:00Z", occasion: "tet", deco: "tet" },
  spark: { at: "2027-01-01T03:12:00Z", occasion: "tet-duong-lich" },
  star: { at: "2027-04-30T13:12:00Z", occasion: "thong-nhat", deco: "co-do" },
  petal: { at: "2027-10-20T03:12:00Z", occasion: "phu-nu-viet-nam" },
  lantern: { at: "2027-09-15T13:12:00Z", occasion: "trung-thu", deco: "trung-thu" },
  // the example's snow falls on (below); here it plays once
  snow: { at: "2026-12-24T13:12:00Z", occasion: "noel", deco: "noel", edit: (text) => text.replace("effect_lasts = true\n", "") },
  carp: { at: "2027-01-30T03:12:00Z", occasion: "ong-tao", deco: "ong-tao" },
  balloon: { at: "2027-06-01T03:12:00Z", occasion: "thieu-nhi", deco: "thieu-nhi" },
  bat: { at: "2027-10-31T13:12:00Z", occasion: "halloween", deco: "halloween" },
};
const RAIN_AT = "2027-06-15T13:00:00Z";
const SHOTS = process.env.QDASH_FX_SHOTS || path.join(ROOT, "tests/browser/shots");

// one private server per day and worker, stopped after the file
const servers = new Map();
function server(key, start) {
  if (!servers.has(key)) servers.set(key, start());
  return servers.get(key);
}
const dayServer = (fx) => server(fx, () => startQdash({ seed: "fresh", configFile: EXAMPLE, now: DAYS[fx].at, edit: DAYS[fx].edit }));
const snowServer = () => server("lasting", () => startQdash({ seed: "fresh", configFile: EXAMPLE, now: DAYS.snow.at }));
test.afterAll(async () => {
  for (const s of servers.values()) await (await s).stop();
  servers.clear();
});

/** A copy of the fresh seed whose weather is fresh rain at RAIN_AT. */
function rainSeed() {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "qdash-rain-"));
  fs.cpSync(path.join(ROOT, "tests/fixtures/seed/fresh"), dir, { recursive: true });
  const file = path.join(dir, "cache/weather.json");
  const w = JSON.parse(fs.readFileSync(file, "utf8"));
  const at = Date.parse(RAIN_AT);
  w.as_of = new Date(at - 5 * 60_000).toISOString();
  w.saved_at = new Date(at - 2 * 60_000).toISOString();
  w.value.weather.observed_at = new Date(at - 15 * 60_000).toISOString();
  Object.assign(w.value.weather.now, { code: 61, sky: "rain" });
  fs.writeFileSync(file, JSON.stringify(w));
  // startQdash takes a folder under tests/fixtures/seed/
  return path.relative(path.join(ROOT, "tests/fixtures/seed"), dir);
}

/**
 * Opens `/` of `q` with a stored theme, records the effect's decisions and
 * the most boxes at once; `init` runs first in the page (storage, hooks).
 */
async function openDay(page, q, { theme = "light", effects = "on", hidden = false, shell = "", life = "", hash = "", init = null, arg = null } = {}) {
  await guardOrigin(page, new URL(q.base).origin);
  await page.addInitScript(
    ({ theme, effects, hidden, shell, life }) => {
      window.__fx = [];
      window.__most = 0;
      window.__both = 0;
      window.__life = [];
      window.__hidden = hidden;
      localStorage.setItem("qdash:theme", theme);
      if (effects === "off") localStorage.setItem("qdash:effects", "off");
      Object.defineProperty(document, "visibilityState", { get: () => (window.__hidden ? "hidden" : "visible") });
      document.addEventListener("qd:fx", (e) => window.__fx.push({ ...e.detail, t: performance.now() }));
      document.addEventListener("qd:life", (e) => window.__life.push(e.detail));
      document.addEventListener("readystatechange", () => {
        if (document.readyState !== "interactive") return;
        const html = document.documentElement;
        html.dataset.testFx = "";
        if (life) html.dataset.testLife = life;
        if (shell) html.dataset.shell = shell;
        const fx = document.querySelector(".scene__fx");
        const actors = document.querySelector(".scene__life");
        const watch = () => {
          const n = fx ? fx.childElementCount : 0;
          window.__most = Math.max(window.__most, n);
          const flying = actors ? actors.querySelectorAll(":scope > :not(.is-probe)").length : 0;
          if (n && flying) window.__both++;
        };
        for (const el of [fx, actors]) if (el) new MutationObserver(watch).observe(el, { childList: true, subtree: true, attributes: true });
      });
    },
    { theme, effects, hidden, shell, life },
  );
  if (init) await page.addInitScript(init, arg);
  await page.goto(`${q.base}/${hash}`, { waitUntil: "load" });
}

const fxLog = (page) => page.evaluate(() => window.__fx);
/** Waits for the `count`-th decision whose fields equal those of `match`. */
const waitFx = (page, match, timeout = 15_000, count = 1) =>
  page.waitForFunction(
    ({ match, count }) => window.__fx.filter((d) => Object.entries(match).every(([k, v]) => d[k] === v)).length >= count,
    { match, count },
    { timeout },
  );
const rest = (page) =>
  page.evaluate(() => ({
    nodes: document.querySelector(".scene__fx")?.childElementCount ?? 0,
    animations: document.getAnimations().length,
  }));
/** Animations of the boxes inside `sel` only (the effect's, the mascot's). */
const ours = (page, sel) => page.evaluate((sel) => document.getAnimations().filter((a) => a.effect?.target?.closest?.(sel)).length, sel);

for (const [fx, day] of Object.entries(DAYS)) {
  test(`${fx}: plays once on ${day.occasion}, ends within 3 s and leaves nothing`, async ({ page }, testInfo) => {
    const q = await dayServer(fx);
    const theme = day.at.includes("T13") ? "dark" : "light";
    await openDay(page, q, { theme });
    await expect(page.locator("html")).toHaveAttribute("data-fx", fx);
    await expect(page.locator("html")).toHaveAttribute("data-occasion", day.occasion);
    await waitFx(page, { played: true });
    // the plan: particles and the end of the last one (delay plus duration)
    const plan = (await fxLog(page)).find((d) => d.played);
    expect(plan.n).toBeGreaterThanOrEqual(12);
    expect(plan.n).toBeLessThanOrEqual(24);
    expect(plan.ms, "last particle done (ms)").toBeLessThanOrEqual(3000);
    // mid-play, for the report: one canvas, sharp at the device's pixel
    // ratio, inside the layer, with particles on it; no Web Animation
    await page.waitForTimeout(1100);
    const mid = await page.evaluate(() => {
      const layer = document.querySelector(".scene__fx");
      const c = layer.querySelector(":scope > canvas");
      if (!c) return { children: layer.childElementCount };
      const r = c.getBoundingClientRect();
      const l = layer.getBoundingClientRect();
      const px = c.getContext("2d").getImageData(0, 0, c.width, c.height).data;
      let inked = 0;
      for (let i = 3; i < px.length; i += 4) if (px[i]) inked++;
      return {
        children: layer.childElementCount,
        ratio: [c.width / r.width, c.height / r.height].map((x) => Math.round(x * 100) / 100),
        inside: r.left >= l.left - 0.5 && r.top >= l.top - 0.5 && r.right <= l.right + 0.5 && r.bottom <= l.bottom + 0.5,
        inked,
      };
    });
    expect(mid.children, "one canvas in the layer").toBe(1);
    const dpr = await page.evaluate(() => devicePixelRatio);
    for (const x of mid.ratio) expect(Math.abs(x - dpr), `canvas pixels per CSS pixel ${mid.ratio}`).toBeLessThanOrEqual(0.05);
    expect(mid.inside).toBe(true);
    expect(mid.inked, "particles drawn").toBeGreaterThan(0);
    expect(await ours(page, ".scene__fx")).toBe(0);
    fs.mkdirSync(SHOTS, { recursive: true });
    await page.screenshot({ path: path.join(SHOTS, `fx-${fx}-${theme}-${testInfo.project.name}.png`) });
    await waitFx(page, { ended: true }, 6000);
    const log = await fxLog(page);
    const start = log.find((d) => d.played).t;
    const end = log.find((d) => d.ended).t;
    expect(end - start, "wall time of the effect (ms)").toBeLessThanOrEqual(3400);
    await expect.poll(() => rest(page), { timeout: 2000 }).toEqual({ nodes: 0, animations: 0 });
    expect(await page.evaluate(() => window.__most), "never more than the canvas").toBe(1);
    // the layer paints nothing at rest
    expect(await page.evaluate(() => getComputedStyle(document.querySelector(".scene__fx")).display)).toBe("none");
    expect(await page.evaluate(() => localStorage.getItem("qdash:fx"))).toBe(`${await page.evaluate(() => document.documentElement.dataset.today)}:${day.occasion}`);
    expect(await page.evaluate(() => document.documentElement.dataset.qdFailed)).toBe("");
  });
}

test("once per day and occasion; another day or occasion plays again", async ({ page }) => {
  const q = await dayServer("mai");
  await openDay(page, q);
  await waitFx(page, { played: true });
  await waitFx(page, { ended: true }, 6000);
  await page.reload({ waitUntil: "load" });
  await waitFx(page, { why: "seen" });
  await page.waitForTimeout(800);
  expect((await fxLog(page)).filter((d) => d.played)).toEqual([]);
  expect(await rest(page)).toEqual({ nodes: 0, animations: 0 });
  // yesterday's key: it plays again
  await page.evaluate(() => localStorage.setItem("qdash:fx", "2027-02-05:tet"));
  await page.reload({ waitUntil: "load" });
  await waitFx(page, { played: true });
});

test("the replay row plays it again under the same rules", async ({ page }) => {
  const q = await dayServer("snow");
  await openDay(page, q, { theme: "dark", init: () => localStorage.setItem("qdash:fx", "2026-12-24:noel") });
  await waitFx(page, { why: "seen" });
  await page.evaluate(() => document.querySelector('button[data-qd="occasion"]').click());
  await waitFx(page, { played: true });
  await waitFx(page, { ended: true }, 6000);
  await expect.poll(() => rest(page)).toEqual({ nodes: 0, animations: 0 });
});

test.describe("the snow that lasts (Noel)", () => {
  const canvases = (page) => page.evaluate(() => document.querySelectorAll(".scene__fx > canvas[data-lasts]").length);
  /** Whether the canvas changes within 400 ms. */
  const moves = (page) =>
    page.evaluate(async () => {
      const c = document.querySelector(".scene__fx > canvas");
      const shot = () => c.toDataURL();
      const a = shot();
      await new Promise((r) => setTimeout(r, 400));
      return shot() !== a;
    });

  test("falls on past 3 s, on every load, on one light canvas, and lets the scene live", async ({ page }) => {
    const q = await snowServer();
    await openDay(page, q, { theme: "dark" });
    await expect(page.locator("html")).toHaveAttribute("data-fx-lasts", "");
    await waitFx(page, { played: true });
    const plan = (await fxLog(page)).find((d) => d.played);
    expect(plan.n).toBeGreaterThanOrEqual(8);
    expect(plan.n).toBeLessThanOrEqual(14);
    expect(plan.ms).toBeNull();
    await page.waitForTimeout(4000);
    expect(await canvases(page)).toBe(1);
    expect(await moves(page)).toBe(true);
    expect(await ours(page, ".scene__fx")).toBe(0);
    // one canvas pixel per CSS pixel, on any screen
    expect(await page.evaluate(() => document.querySelector(".scene__fx > canvas").width - document.querySelector(".scene__fx").clientWidth)).toBe(0);
    // at most 20 frames per second
    const fps = await page.evaluate(async () => {
      const proto = CanvasRenderingContext2D.prototype;
      const real = proto.drawImage;
      const times = new Set();
      proto.drawImage = function (...a) {
        times.add(document.timeline.currentTime);
        return real.apply(this, a);
      };
      await new Promise((r) => setTimeout(r, 2000));
      proto.drawImage = real;
      return times.size / 2;
    });
    expect(fps).toBeGreaterThan(5);
    expect(fps).toBeLessThanOrEqual(22);
    // a tap goes through it
    expect(await page.evaluate(() => document.elementFromPoint(innerWidth / 2, innerHeight / 2)?.closest(".scene__fx") ?? null)).toBeNull();
    // it is no claim on the sky: scene actors fly (core/motion.js free())
    expect(await page.evaluate(() => document.querySelector(".scene__life > :not(.is-probe), .scene__fx > :not([data-lasts])"))).toBeNull();
    // the next load has it again
    await page.reload({ waitUntil: "load" });
    await waitFx(page, { played: true });
    expect(await canvases(page)).toBe(1);
  });

  test("stands still under a popover, goes with motion or the tab and comes back", async ({ page }) => {
    const q = await snowServer();
    await openDay(page, q, { theme: "dark" });
    await waitFx(page, { played: true });
    await page.evaluate(() => document.getElementById("qd-controls").showPopover());
    await page.waitForTimeout(300);
    expect(await canvases(page), "still there").toBe(1);
    expect(await moves(page), "but still").toBe(false);
    await page.evaluate(() => document.getElementById("qd-controls").hidePopover());
    await page.waitForTimeout(300);
    expect(await moves(page)).toBe(true);
    // reduced motion, and back
    await page.emulateMedia({ reducedMotion: "reduce" });
    await expect.poll(() => canvases(page), { timeout: 1000 }).toBe(0);
    await page.emulateMedia({ reducedMotion: "no-preference" });
    await expect.poll(() => canvases(page), { timeout: 3000 }).toBe(1);
    // a hidden tab, and back
    const tab = (hidden) =>
      page.evaluate((hidden) => {
        window.__hidden = hidden;
        document.dispatchEvent(new Event("visibilitychange"));
      }, hidden);
    await tab(true);
    expect(await canvases(page)).toBe(0);
    await tab(false);
    await expect.poll(() => canvases(page), { timeout: 3000 }).toBe(1);
    // another theme draws it anew in that theme's colours
    const played = (await fxLog(page)).filter((d) => d.played).length;
    await page.evaluate(() => (document.documentElement.dataset.theme = "light"));
    await waitFx(page, { played: true }, 5000, played + 1);
    expect(await canvases(page)).toBe(1);
    expect(await moves(page)).toBe(true);
  });

  test("none with effects off, nor when the page rests; it comes back on waking", async ({ page }) => {
    const q = await snowServer();
    await openDay(page, q, { theme: "dark", effects: "off" });
    await waitFx(page, { why: "motion" });
    expect(await canvases(page)).toBe(0);
    const two = await page.context().newPage();
    await openDay(two, q, {
      theme: "dark",
      // the five minutes of idle.js in 2.5 s
      init: () => {
        localStorage.removeItem("qdash:effects");
        const real = window.setTimeout.bind(window);
        window.setTimeout = (fn, ms, ...a) => real(fn, ms === 300_000 ? 2500 : ms, ...a);
      },
    });
    await waitFx(two, { played: true });
    await expect(two.locator("html")).toHaveAttribute("data-idle", "", { timeout: 10_000 });
    expect(await canvases(two)).toBe(0);
    await two.mouse.move(50, 50);
    await two.mouse.move(60, 60);
    await expect.poll(() => canvases(two), { timeout: 3000 }).toBe(1);
  });
});

for (const [name, opts, reduced, why] of [
  ["effects off", { effects: "off" }, false, "motion"],
  ["reduced motion", {}, true, "motion"],
  ["an old page (data-shell)", { shell: "old" }, false, "old"],
]) {
  test(`no effect under ${name}, and it stays due`, async ({ page }) => {
    if (reduced) await page.emulateMedia({ reducedMotion: "reduce" });
    const q = await dayServer("petal");
    await openDay(page, q, opts);
    await waitFx(page, { why });
    expect((await fxLog(page)).filter((d) => d.played)).toEqual([]);
    // (an old page shows its loading placeholders, which may pulse)
    expect((await rest(page)).nodes).toBe(0);
    expect(await ours(page, ".scene__fx")).toBe(0);
    // not counted as played: the next load under full motion has it
    expect(await page.evaluate(() => localStorage.getItem("qdash:fx"))).toBeNull();
    // the decoration and the outfit stay (no motion in them)
    expect(await page.locator(".mascot").getAttribute("data-outfit")).toBe("hoa");
  });
}

test("a hidden tab waits; the effect plays when the tab shows", async ({ page }) => {
  const q = await dayServer("star");
  await openDay(page, q, { theme: "dark", hidden: true });
  await page.waitForTimeout(2500);
  expect(await fxLog(page)).toEqual([]);
  expect(await rest(page)).toEqual({ nodes: 0, animations: 0 });
  await page.evaluate(() => {
    window.__hidden = false;
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await waitFx(page, { played: true });
});

test("a change of motion or an opened popover ends the effect at once", async ({ page }) => {
  const q = await dayServer("lantern");
  await openDay(page, q, { theme: "dark" });
  await waitFx(page, { played: true });
  expect((await rest(page)).nodes).toBeGreaterThan(0);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect.poll(async () => ({ nodes: (await rest(page)).nodes, animations: await ours(page, ".scene__fx") }), { timeout: 1000 }).toEqual({ nodes: 0, animations: 0 });
  await waitFx(page, { ended: true }, 1000);
  // replay under full motion, then a popover opens
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await page.evaluate(() => document.querySelector('button[data-qd="occasion"]').click());
  await waitFx(page, { played: true }, 15_000, 2);
  expect((await rest(page)).nodes).toBeGreaterThan(0);
  await page.evaluate(() => document.getElementById("qd-controls").showPopover());
  await expect.poll(() => page.evaluate(() => document.querySelector(".scene__fx").childElementCount), { timeout: 1000 }).toBe(0);
  await waitFx(page, { ended: true }, 1000, 2);
});

test("the effect and a scene actor never fly together", async ({ page }, testInfo) => {
  // the duck's river is open on the 1440 markets page (scene.spec; the news
  // page ends with the footer over it since owner 21/12 23:52)
  test.skip(testInfo.project.name === "390", "the duck's open river is the 1440 markets page (scene.spec)");
  const q = await dayServer("mai");
  // the day's effect is already seen; the replay row starts it at a known time
  const seen = () => localStorage.setItem("qdash:fx", "2027-02-06:tet");
  // 1. an actor in the air: the effect waits for it to land, then plays
  await openDay(page, q, { theme: "dark", life: "duck@3", hash: "#markets", init: seen });
  await page.waitForFunction(() => window.__life.length > 0, null, { timeout: 10_000 });
  expect((await page.evaluate(() => window.__life))[0]).toEqual({ actor: "duck", played: true, why: "" });
  await page.evaluate(() => document.querySelector('button[data-qd="occasion"]').click());
  await waitFx(page, { played: true }, 12_000);
  expect(await page.evaluate(() => document.querySelector(".scene__life").childElementCount), "the duck has landed").toBe(0);
  await waitFx(page, { ended: true }, 6000);
  expect(await page.evaluate(() => window.__both)).toBe(0);
  // 2. the effect in the air: an actor due now is refused
  const two = await page.context().newPage();
  await openDay(two, q, { theme: "dark", life: "duck@4", hash: "#markets", init: seen });
  await two.waitForFunction(() => performance.now() > 3300);
  await two.evaluate(() => document.querySelector('button[data-qd="occasion"]').click());
  await waitFx(two, { played: true });
  await two.waitForFunction(() => window.__life.length > 0, null, { timeout: 10_000 });
  expect((await two.evaluate(() => window.__life))[0]).toEqual({ actor: "duck", played: false, why: "rules" });
  expect(await two.evaluate(() => window.__both)).toBe(0);
});

test("rain: the rain layer and the nón lá, no effect and no effect module", async ({ context }, testInfo) => {
  let page = null;
  const q = await server("rain", () => startQdash({ seed: rainSeed(), configFile: EXAMPLE, now: RAIN_AT }));
  for (const theme of ["dark", "light"]) {
    page = await context.newPage();
    await openDay(page, q, { theme });
    await expect(page.locator("html")).toHaveAttribute("data-occasion", "rain");
    expect(await page.locator("html").getAttribute("data-fx")).toBeNull();
    expect(await page.locator(".mascot").getAttribute("data-outfit")).toBe("non-la");
    await expect(page.locator(".deco--rain")).toHaveCount(1);
    await expect(page.locator(".scene__fx")).toHaveCount(0);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("scene"));
    await page.waitForTimeout(1500);
    expect(await page.evaluate(() => document.documentElement.dataset.qdReady)).not.toMatch(/\boccasion\b/);
    expect(await page.evaluate(() => document.getAnimations().length)).toBe(0);
  }
});

test("phone: each decoration keeps clear of the Today card", async ({ context }, testInfo) => {
  test.skip(testInfo.project.name !== "390", "the garland hangs under 1100 px; the corner pieces stand under the cards");
  for (const fx of ["mai", "star", "lantern", "snow", "carp", "balloon", "bat"]) {
    const q = await dayServer(fx);
    for (const theme of ["dark", "light"]) {
      const page = await context.newPage();
      await openDay(page, q, { theme, effects: "off" });
      const box = await page.evaluate((theme) => {
        const rect = (el) => {
          const r = el.getBoundingClientRect();
          return { x: r.x, y: r.y, right: r.right, bottom: r.bottom };
        };
        const piece = document.querySelector(".deco > svg:first-child");
        return { piece: rect(piece), today: rect(document.querySelector(".today")), text: Array.from(document.querySelectorAll(".today :is(h2, p, b, span)")).filter((el) => el.getClientRects().length).map(rect) };
      }, theme);
      const meets = (a, b) => a.x < b.right && b.x < a.right && a.y < b.bottom && b.y < a.bottom;
      expect(meets(box.piece, box.today), `${fx} ${theme}: behind the Today card`).toBe(false);
      expect(box.text.filter((t) => meets(box.piece, t)), `${fx} ${theme}: over Today's text`).toEqual([]);
      await page.close();
    }
  }
});

test.describe("mascot", () => {
  const ordinary = () => server("plain", () => startQdash({ seed: "fresh", now: NOW }));

  test("an ordinary day: closed; a tap opens the tooltip beside the mascot, toggles it and the mascot hops", async ({ page }, testInfo) => {
    const q = await ordinary();
    await openDay(page, q);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("mascot"));
    const hint = page.locator(".mhint");
    await page.waitForTimeout(500);
    await expect(hint, "nothing opens by itself on an ordinary day (owner, 20/12/2026)").toBeHidden();
    await page.locator(".mascot #body").click();
    await expect(hint).toBeVisible();
    await expect(hint.locator(".mhint__day")).toHaveText("Chào buổi sáng");
    await expect(hint.locator(".mhint__hi")).toBeVisible();
    await expect(hint.locator(".mhint__greet")).toHaveCount(0);
    // the search tip by input kind; none on a phone
    const tips = await hint.locator(".mhint__tip").evaluateAll((els) => els.filter((el) => el.checkVisibility()).map((el) => el.className));
    expect(tips).toEqual(testInfo.project.name === "390" ? [] : ["mhint__tip mhint__tip--key"]);
    // it stays inside the Today card, under the header, and never covers
    // the clock or its about button (owner, 20/12/2026: the mascot's
    // tooltip on its left from 760 px, under it on a phone)
    const geo = await page.evaluate(() => {
      const box = (sel) => document.querySelector(sel).getBoundingClientRect();
      const h = box(".mhint");
      const m = box(".mascot");
      const meets = (a, b) => a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;
      return {
        top: h.top,
        left: h.left,
        right: h.right,
        hdr: box(".hdr").bottom,
        card: [box(".today").left, box(".today").right],
        clock: meets(h, box(".clock")) || meets(h, box(".today__clock .about")),
        leftOf: h.right <= m.left + 1,
        below: h.top >= m.bottom - 1,
        vw: innerWidth,
      };
    });
    expect(geo.top).toBeGreaterThanOrEqual(geo.hdr);
    expect(geo.left).toBeGreaterThanOrEqual(geo.card[0]);
    expect(geo.right).toBeLessThanOrEqual(Math.min(geo.card[1], geo.vw));
    expect(geo.clock, "the tooltip covers the clock").toBe(false);
    expect(testInfo.project.name === "390" ? geo.below : geo.leftOf, `the tooltip beside the mascot: ${JSON.stringify(geo)}`).toBe(true);
    // a tap on the animal hides it, the next one shows it, with a hop
    const animal = page.locator(".mascot #body");
    await animal.click();
    await expect(hint).toBeHidden();
    await animal.click();
    await expect(hint).toBeVisible();
    expect(await page.evaluate(() => document.querySelector(".mascot").getAnimations().length + document.querySelector(".mascot #eyes").getAnimations().length)).toBeGreaterThan(0);
    // its close button and Escape close it; nothing opens it again by itself
    await hint.locator(".mhint__x").click();
    await expect(hint).toBeHidden();
    await animal.click();
    await expect(hint).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(hint).toBeHidden();
    await page.reload({ waitUntil: "load" });
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("mascot"));
    await page.waitForTimeout(500);
    await expect(hint).toBeHidden();
    await expect.poll(() => page.evaluate(() => document.getAnimations().length), { timeout: 4000 }).toBe(0);
  });

  test("reduced motion: the bubble still answers a tap, the mascot does not move", async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    const q = await ordinary();
    await openDay(page, q, { init: () => localStorage.setItem("qdash:hint", "seen") });
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("mascot"));
    const hint = page.locator(".mhint");
    await expect(hint).toBeHidden();
    await page.locator(".mascot #body").click();
    await expect(hint).toBeVisible();
    expect(await ours(page, ".mascot")).toBe(0);
  });

  test("an occasion: nothing opens by itself; a tap says the greeting; the mascot switch hides the bubble too", async ({ page }) => {
    const q = await dayServer("mai");
    await openDay(page, q, { effects: "off", init: () => localStorage.setItem("qdash:hint", "seen") });
    const hint = page.locator(".mhint");
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("mascot"));
    await page.waitForTimeout(500);
    await expect(hint).toBeHidden();
    await page.locator(".mascot #body").click();
    await expect(hint).toBeVisible();
    await expect(hint.locator(".mhint__greet")).toHaveText("Chúc cả nhà năm mới an khang!");
    // the day's greeting first, the year's hello and tip after it (owner, 20/12/2026)
    await expect(hint.locator(".mhint__day")).toHaveText(/^Chào buổi /);
    await expect(hint.locator(".mhint__hi")).toBeVisible();
    await page.evaluate(() => {
      document.documentElement.dataset.mascot = "off";
    });
    await expect(hint).toBeHidden();
    await page.evaluate(() => {
      delete document.documentElement.dataset.mascot;
    });
    await page.reload({ waitUntil: "load" });
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("mascot"));
    await page.waitForTimeout(500);
    await expect(hint).toBeHidden();
  });

  test("hints = false: nothing opens by itself; a tap still does", async ({ page }) => {
    const q = await server("nohints", () => startQdash({ seed: "fresh", now: NOW, edit: (t) => t.replace("[mascot]\n", "[mascot]\nhints = false\n") }));
    await openDay(page, q);
    await expect(page.locator("html")).toHaveAttribute("data-hints", "off");
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("mascot"));
    await page.waitForTimeout(500);
    await expect(page.locator(".mhint")).toBeHidden();
    await page.locator(".mascot #body").click();
    await expect(page.locator(".mhint")).toBeVisible();
  });
});
