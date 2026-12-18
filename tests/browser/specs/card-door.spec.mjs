// The front door v2 (R1-14; contract C1–C9, B5, A10, A16; owner decisions
// of 18/12/2026): every app, AI link and the Đu đỉnh tile on the first
// screen at 390 × 844 and 1440 × 900 with the Today card and the price strip
// above; short names only, the subtitle in the about popover and the
// tooltip; real logos from /assets/; the status mark in the tile's top-left
// corner and the about button (≥ 24 px) in the top-right one, neither over
// the icon or the name; the whole tile is the link; the incident line names
// every app that is not up and is never cut; group names from door.ftl; the
// legend is one line and its full form opens on hover, keyboard focus and
// tap; the apps' state cells of R1-PLAN § 5 (fresh, loading, stale) with
// the same box. A private server runs the example config (nine apps, five
// AI links, Đu đỉnh) against the mock upstream. Words come from the island,
// the page or the Fluent files, never from this file.

import { spawn } from "node:child_process";
import fs from "node:fs";
import net from "node:net";
import path from "node:path";
import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { NOW, PAGES } from "../lib/fixture.mjs";
import { island, nextFrames, open, settle, shot } from "../lib/page.mjs";
import { ROOT, seedDir } from "../lib/seed.mjs";
import { box, boxDiff, fill, guardOrigin } from "../lib/states.mjs";
import { startUpstream } from "../lib/upstream.mjs";

const require = createRequire(import.meta.url);
const AXE = require.resolve("axe-core/axe.min.js");

/** Health of the example's nine apps (mock upstream); `never` stays unknown. */
const STATES = {
  astrology: "up",
  law: "slow",
  plans: "down",
  stocks: "up",
  passwords: "up",
  files: "up",
  photos: "up",
  music: "unknown",
  films: "up",
};
const APPS = Object.keys(STATES);
/** Contract B5: the five AI hosts. */
const AI_HOSTS = ["chatgpt.com", "gemini.google.com", "copilot.microsoft.com", "claude.ai", "grok.com"];
const phone = (testInfo) => testInfo.project.name === "390";

/** `key = value` lines of locales/<lang>/door.ftl. */
function words(lang) {
  const text = fs.readFileSync(path.join(ROOT, `locales/${lang}/door.ftl`), "utf8");
  return Object.fromEntries(
    text
      .split("\n")
      .map((l) => l.match(/^([a-z][a-z0-9-]*) = (.+)$/))
      .filter(Boolean)
      .map((m) => [m[1], m[2].trim()]),
  );
}

function freePort() {
  return new Promise((resolve, reject) => {
    const s = net.createServer();
    s.once("error", reject);
    s.listen(0, "127.0.0.1", () => {
      const { port } = s.address();
      s.close(() => resolve(port));
    });
  });
}
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/**
 * qdash on the example config (slow limit lowered to the mock's), seeded
 * data that is never fetched, each app checked against the mock upstream
 * (`states`) or never.
 */
async function startExample(states) {
  const upstream = await startUpstream();
  const data = seedDir("fresh");
  const config = path.join(data, "qdash.toml");
  const example = fs.readFileSync(path.join(ROOT, "config/example/qdash.toml"), "utf8");
  fs.writeFileSync(config, example.replace(/slow_ms = \d+/, "slow_ms = 600"));
  const port = await freePort();
  const logPath = path.join(data, "qdash.log");
  const log = fs.openSync(logPath, "w");
  const checks = Object.entries(states)
    .map(([id, s]) => `${id}=${s === "unknown" ? "never" : `${upstream.origin}/${s}`}`)
    .join(";");
  const child = spawn(path.resolve(ROOT, process.env.QDASH_BIN || "target/test-hooks/debug/qdash"), ["serve", "--config", config], {
    cwd: ROOT,
    env: {
      PATH: process.env.PATH,
      QDASH_LISTEN: `127.0.0.1:${port}`,
      QDASH_TEST_NOW: NOW,
      QDASH_TEST_CHECKS: checks,
      QDASH_TEST_SOURCES: `data=${data};*=never`,
    },
    stdio: ["ignore", log, log],
  });
  let exited = null;
  child.on("exit", (code, signal) => {
    exited = { code, signal };
  });
  const base = `http://127.0.0.1:${port}`;
  const stop = async () => {
    if (!exited) {
      child.kill("SIGTERM");
      for (let i = 0; i < 50 && !exited; i++) await sleep(100);
      if (!exited) child.kill("SIGKILL");
    }
    await upstream.close();
    fs.rmSync(data, { recursive: true, force: true });
  };
  const until = Date.now() + 25_000;
  for (;;) {
    if (exited) throw new Error(`qdash exited ${JSON.stringify(exited)}: ${fs.readFileSync(logPath, "utf8").slice(-2000)}`);
    try {
      const body = await (await fetch(`${base}/api/status`)).json();
      if (body.services.every((s) => s.state === states[s.id])) break;
    } catch {
      // not listening yet
    }
    if (Date.now() > until) {
      await stop();
      throw new Error("the example's apps did not reach their states in 25 s");
    }
    await sleep(200);
  }
  return { base, stop };
}

const servers = {};
async function server(name) {
  if (!servers[name]) {
    const states = name === "loading" ? Object.fromEntries(APPS.map((id) => [id, "unknown"])) : STATES;
    servers[name] = await startExample(states);
  }
  return servers[name];
}
test.afterAll(async () => {
  for (const s of Object.values(servers)) await s.stop();
});

async function openDoor(page, name, p = PAGES[0], opts = {}) {
  const q = await server(name);
  const outside = await guardOrigin(page, new URL(q.base).origin);
  await open(page, new URL(p.path, q.base).href, { theme: opts.theme ?? "light", at: opts.at === undefined ? NOW : opts.at });
  return outside;
}

const door = (page) => page.locator("#apps");

async function axe(page, scopes) {
  if (!(await page.evaluate(() => "axe" in window))) await page.addScriptTag({ path: AXE });
  return page.evaluate(async (scopes) => {
    const out = [];
    for (const scope of scopes) {
      const r = await window.axe.run(document.querySelector(scope), {
        runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa", "best-practice"] },
        resultTypes: ["violations"],
      });
      out.push(
        ...r.violations
          .filter((v) => v.impact === "serious" || v.impact === "critical")
          .map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`),
      );
    }
    return out;
  }, scopes);
}

/** Runs in the page: the boxes of every front-door tile and their parts. */
function tileBoxes() {
  const r = (el) => {
    if (!el) return null;
    const b = el.getBoundingClientRect();
    return { x: b.x, y: b.y, w: b.width, h: b.height, r: b.right, b: b.bottom };
  };
  return Array.from(document.querySelectorAll("#apps .tile"), (t) => ({
    id: t.querySelector(".tile__about")?.getAttribute("popovertarget")?.replace(/^about-/, ""),
    kind: [...t.classList].find((c) => c.startsWith("tile--")),
    tile: r(t),
    link: r(t.querySelector(".tile__link")),
    icon: r(t.querySelector(".tile__icon")),
    name: r(t.querySelector(".tile__name")),
    mark: r(t.querySelector(".tile__link > .mark")),
    about: r(t.querySelector(".tile__about")),
  }));
}

const meets = (a, b) => a && b && a.x < b.r - 0.5 && b.x < a.r - 0.5 && a.y < b.b - 0.5 && b.y < a.b - 0.5;

test.describe("first screen", () => {
  for (const p of PAGES) {
    test(`every app, AI link and Đu đỉnh without scrolling ${p.lang}`, async ({ page }, testInfo) => {
      await openDoor(page, "fresh", p);
      await settle(page);
      const fit = await page.evaluate(() => {
        const bar = document.querySelector(".jump");
        const br = bar?.getBoundingClientRect();
        const fixed = bar && getComputedStyle(bar).position === "fixed" && br.top > innerHeight / 2;
        const limit = fixed ? br.top : innerHeight;
        const tiles = [...document.querySelectorAll("#apps .lz__grid > li")];
        const rects = tiles.map((t) => t.getBoundingClientRect());
        const rect = (s) => document.querySelector(s)?.getBoundingClientRect();
        return {
          scrollY,
          tiles: tiles.length,
          apps: document.querySelectorAll("#apps .tile--app").length,
          ai: document.querySelectorAll("#apps .tile--ai").length,
          dd: document.querySelectorAll('#apps .tile--dd [data-qd="dudinh"]').length,
          top: Math.min(...rects.map((b) => b.top)),
          low: Math.max(...rects.map((b) => b.bottom)),
          legend: rect(".svc-legend").bottom,
          limit,
          today: rect(".today-wrap"),
          strip: rect(".pstrip"),
          door: rect("#apps"),
        };
      });
      testInfo.annotations.push({ type: "first screen", description: JSON.stringify({ low: Math.round(fit.low), legend: Math.round(fit.legend), limit: Math.round(fit.limit) }) });
      expect(fit.scrollY).toBe(0);
      expect(fit.apps, "nine apps").toBe(APPS.length);
      expect(fit.ai, "five AI links").toBe(AI_HOSTS.length);
      expect(fit.dd, "the Đu đỉnh tile").toBe(1);
      expect(fit.top).toBeGreaterThan(0);
      expect(fit.low, `last tile bottom ${fit.low} within ${fit.limit}`).toBeLessThanOrEqual(fit.limit);
      expect(fit.legend, `legend bottom ${fit.legend} within ${fit.limit}`).toBeLessThanOrEqual(fit.limit);
      // the Today card and the price strip stay above (390) or beside (1440)
      expect(fit.today && fit.strip, "Today and the strip").toBeTruthy();
      if (phone(testInfo)) {
        expect(fit.door.top).toBeGreaterThanOrEqual(fit.strip.bottom);
        expect(fit.strip.top).toBeGreaterThanOrEqual(fit.today.bottom);
      } else {
        expect(fit.door.left).toBeGreaterThan(fit.today.right);
        expect(fit.door.left).toBeGreaterThan(fit.strip.right);
      }
      await shot(page, `card-door-first-${testInfo.project.name}-${p.lang}`);
    });
  }
});

test.describe("tiles", () => {
  test("C1–C9: short name, link, logo, live status, tooltip, about with subtitle", async ({ page }, testInfo) => {
    await openDoor(page, "fresh");
    await settle(page);
    const strings = (await island(page)).status;
    for (const id of APPS) {
      const tile = page.locator(`#apps .tile[data-svc="${id}"]`);
      const link = tile.locator(".tile__link");
      await expect(tile).toHaveAttribute("data-state", STATES[id]);
      // short name only: the subtitle is not in the tile's visible text
      await expect(tile.locator(".tile__name")).toHaveText(strings.names[id]);
      expect(await tile.locator(".tile__txt").evaluate((e) => e.innerText.trim())).toBe(strings.names[id]);
      expect(await link.evaluate((a) => a.textContent)).not.toContain(strings.subs[id]);
      expect(await link.getAttribute("href")).toMatch(/^https:\/\/([a-z0-9-]+\.)?qhome\.cloud(\/|$)/);
      // a real logo from the page's own origin, never a letter badge
      await expect(tile.locator(".tile__initial")).toHaveCount(0);
      expect(await tile.locator(".tile__icon img").getAttribute("src")).toMatch(/^\/assets\/icons\//);
      // the accessible name carries the status word; the tooltip the subtitle and the status
      await expect(link).toHaveAccessibleName(new RegExp(`${strings.names[id]}.*${strings.state[STATES[id]]}`));
      const title = await link.getAttribute("title");
      expect(title).toContain(strings.subs[id]);
      expect(title).toContain(strings.state[STATES[id]]);
      // the about popover: by tap on a phone, by click on a desktop
      const about = tile.locator(".tile__about");
      if (phone(testInfo)) await about.tap();
      else await about.click();
      const pop = page.locator(`#about-${id}`);
      await expect(pop).toBeVisible();
      await expect(pop.locator("h3")).toHaveText(strings.names[id]);
      await expect(pop.locator(".pop__sub")).toHaveText(strings.subs[id]);
      await expect(pop.locator(".pop__st")).toHaveAttribute("data-state", STATES[id]);
      await expect(pop.locator('[data-qd-text="detail"]')).toContainText(strings.state[STATES[id]]);
      if (id === "astrology") {
        await expect(pop.locator("p:not(.pop__sub, .pop__st)").first(), "the description").not.toBeEmpty();
        await shot(page, `card-door-about-${testInfo.project.name}-vi`);
      }
      await page.keyboard.press("Escape");
      await expect(pop).toBeHidden();
    }
    // the keyboard: Enter on the about button opens, Escape closes and returns focus
    const about = page.locator('#apps .tile[data-svc="law"] .tile__about');
    await about.focus();
    await page.keyboard.press("Enter");
    await expect(page.locator("#about-law")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.locator("#about-law")).toBeHidden();
    expect(await about.evaluate((el) => el === document.activeElement)).toBe(true);
  });

  test("B5: five AI links with the contract hosts and real logos; Đu đỉnh beside them", async ({ page }) => {
    await openDoor(page, "fresh");
    await settle(page);
    const ai = page.locator("#apps .tile--ai .tile__link");
    await expect(ai).toHaveCount(AI_HOSTS.length);
    const hosts = await ai.evaluateAll((as) => as.map((a) => new URL(a.href).host));
    expect(hosts).toEqual(AI_HOSTS);
    await expect(page.locator("#apps .tile--ai .tile__initial")).toHaveCount(0);
    for (const src of await page.locator("#apps .tile--ai .tile__icon img").evaluateAll((i) => i.map((e) => e.getAttribute("src")))) {
      expect(src).toMatch(/^\/assets\/icons\//);
    }
    const dd = page.locator("#apps .tile--dd");
    await expect(dd).toHaveCount(1);
    await expect(dd.locator("img")).toHaveAttribute("src", /^\/assets\/icons\//);
    // the AI group's anchor for the jump bar (R1-15)
    await expect(page.locator("#apps .lz--links").first()).toHaveAttribute("id", /^door-/);
  });

  test("geometry: whole tile is the link; about ≥ 24 px, mark and about never over the icon or the name", async ({ page }, testInfo) => {
    await openDoor(page, "fresh");
    await settle(page);
    const tiles = await page.evaluate(tileBoxes);
    expect(tiles.length).toBe(APPS.length + AI_HOSTS.length + 1);
    const bad = [];
    for (const t of tiles) {
      if (!t.about) {
        bad.push(`${t.id}: no about button`);
        continue;
      }
      if (Math.min(t.about.w, t.about.h) < 24) bad.push(`${t.id}: about ${t.about.w}×${t.about.h}`);
      if (meets(t.about, t.icon)) bad.push(`${t.id}: about over the icon`);
      if (meets(t.about, t.name)) bad.push(`${t.id}: about over the name`);
      if (t.mark && meets(t.mark, t.name)) bad.push(`${t.id}: status mark over the name`);
      if (t.mark && meets(t.mark, t.icon)) bad.push(`${t.id}: status mark over the icon`);
      if (t.mark && meets(t.mark, t.about)) bad.push(`${t.id}: status mark meets the about button`);
      if (t.kind === "tile--app" && !t.mark) bad.push(`${t.id}: no status mark`);
      // the link covers the tile
      if (Math.abs(t.link.w - t.tile.w) > 1 || Math.abs(t.link.h - t.tile.h) > 1) bad.push(`${t.id}: link ${t.link.w}×${t.link.h} in tile ${t.tile.w}×${t.tile.h}`);
    }
    expect(bad, `at ${testInfo.project.name} px`).toEqual([]);
    // hit tests: every point of the tile opens the link, except the about corner
    const hits = await page.evaluate(() =>
      Array.from(document.querySelectorAll("#apps .tile"), (t) => {
        const b = t.getBoundingClientRect();
        const a = t.querySelector(".tile__about").getBoundingClientRect();
        const link = t.querySelector(".tile__link");
        // 6 px in from each rounded corner: inside the tile's radius
        const pts = [
          [b.left + 6, b.top + 6],
          [b.left + b.width / 2, b.top + 3],
          [b.left + b.width / 2, b.top + b.height / 2],
          [b.left + 6, b.bottom - 6],
          [b.right - 6, b.bottom - 6],
          [b.right - 3, a.bottom + 2],
        ];
        const miss = pts.filter(([x, y]) => !link.contains(document.elementFromPoint(x, y)));
        const top = document.elementFromPoint(a.left + a.width / 2, a.top + a.height / 2);
        return { id: link.getAttribute("href"), miss: miss.length, about: Boolean(top?.closest(".tile__about")) };
      }),
    );
    expect(hits.filter((h) => h.miss || !h.about)).toEqual([]);
  });
});

test.describe("status", () => {
  for (const p of PAGES) {
    test(`incident line, group names and the one-line legend ${p.lang}`, async ({ page }, testInfo) => {
      await openDoor(page, "fresh", p);
      await settle(page);
      const strings = (await island(page)).status;
      const w = words(p.lang);
      // group names from door.ftl
      await expect(page.locator("#apps .lz--own .lz__t")).toHaveText(w["group-own"]);
      await expect(page.locator("#apps .lz--selfhost .lz__t")).toHaveText(w["group-selfhost"]);
      // the incident line: every app not up, by name; wrapped, never cut
      const line = page.locator('#apps [data-qd-text="door"]');
      await expect(line).toContainText(strings.names.plans);
      await expect(line).toContainText(strings.names.law);
      await expect(page.locator("#apps .svc-sum")).toHaveAttribute("data-state", "down");
      expect(await line.evaluate((el) => el.scrollWidth <= el.clientWidth + 1 && getComputedStyle(el).textOverflow !== "ellipsis")).toBe(true);
      // the legend: one line, the four status words, the full legend hidden
      const legend = page.locator("#apps .svc-legend");
      const items = legend.locator(".svc-legend__i");
      await expect(items).toHaveCount(4);
      for (const k of ["up", "slow", "down", "unknown"]) await expect(legend.locator(`[data-state="${k}"]`)).toHaveText(strings.state[k]);
      const tops = await items.evaluateAll((els) => els.map((e) => Math.round(e.getBoundingClientRect().top)));
      expect(new Set(tops).size, "one line").toBe(1);
      expect(await legend.evaluate((el) => el.scrollWidth <= el.clientWidth + 1), "nothing clipped").toBe(true);
      // it fits by a margin, not by luck (other fonts render a little wider)
      const spare = await legend.evaluate((el) => {
        const box = el.parentElement;
        const cs = getComputedStyle(box);
        return box.clientWidth - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight) - el.scrollWidth;
      });
      expect(spare, "room to spare beside the legend").toBeGreaterThanOrEqual(12);
      const lb = await legend.boundingBox();
      expect(lb.height).toBeGreaterThanOrEqual(24);
      expect(lb.height).toBeLessThanOrEqual(30);
      const full = page.locator("#door-legend");
      await expect(full).toBeHidden();
      if (phone(testInfo)) {
        // tap
        await legend.tap();
        await expect(full).toBeVisible();
      } else {
        // hover shows, leaving hides
        await legend.hover();
        await expect(full).toBeVisible();
        await page.mouse.move(2, 2);
        await expect(full).toBeHidden();
        // a click keeps it open after the pointer leaves
        await legend.click();
        await page.mouse.move(2, 2);
        await expect(full).toBeVisible();
      }
      await expect(full.locator(".pop__legend li")).toHaveCount(4);
      await expect(full.locator(".pop__legend li").first()).toBeVisible();
      await expect(full.locator(".pop__every")).not.toBeEmpty();
      await shot(page, `card-door-legend-${testInfo.project.name}-${p.lang}`);
      await page.keyboard.press("Escape");
      await expect(full).toBeHidden();
      // keyboard focus shows it; Tab on hides it
      await page.locator("#apps .tile__about").last().focus();
      await page.keyboard.press("Tab");
      expect(await legend.evaluate((el) => el === document.activeElement)).toBe(true);
      await expect(full).toBeVisible();
      await page.keyboard.press("Tab");
      await expect(full).toBeHidden();
    });
  }
});

/**
 * R1-PLAN § 5, row "Apps": fresh (server states), loading (no check yet:
 * grey marks), stale (no answer past 150 s: every app unknown). Same box in
 * each; words from the island; axe.
 */
test.describe("state cells", () => {
  // axe is injected as a script; the page's Trusted Types would refuse it
  test.use({ bypassCSP: true });
  /** The door's box in the fresh state, from a page of its own. */
  async function freshBox(browser, testInfo) {
    const use = testInfo.project.use;
    const ctx = await browser.newContext({ viewport: use.viewport, isMobile: use.isMobile, hasTouch: use.hasTouch, locale: "vi-VN", timezoneId: "Asia/Ho_Chi_Minh" });
    const page = await ctx.newPage();
    await openDoor(page, "fresh");
    await settle(page);
    const b = await box(door(page));
    await ctx.close();
    return b;
  }

  test("fresh", async ({ page }, testInfo) => {
    await openDoor(page, "fresh");
    await settle(page);
    for (const [id, s] of Object.entries(STATES)) await expect(page.locator(`#apps .tile[data-svc="${id}"]`)).toHaveAttribute("data-state", s);
    expect(await axe(page, ["#apps"])).toEqual([]);
    await shot(page, `states-door-fresh-${testInfo.project.name}-vi`, { locator: door(page) });
  });

  test("loading: grey marks before the first check", async ({ page, browser }, testInfo) => {
    const want = await freshBox(browser, testInfo);
    await openDoor(page, "loading");
    await settle(page);
    const strings = (await island(page)).status;
    await expect(page.locator("#apps .tile[data-state=unknown]")).toHaveCount(APPS.length);
    await expect(page.locator("#apps .svc-sum")).toHaveAttribute("data-state", "unknown");
    await expect(page.locator('#apps [data-qd-text="door"]')).toHaveText(fill(strings.door.unknown, { n: new Intl.NumberFormat("vi").format(APPS.length) }));
    expect(boxDiff(await box(door(page)), want), "same box as fresh").toBe("");
    expect(await axe(page, ["#apps"])).toEqual([]);
    await shot(page, `states-door-loading-${testInfo.project.name}-vi`, { locator: door(page) });
  });

  for (const [p, theme] of [
    [PAGES[0], "light"],
    [PAGES[0], "dark"],
    [PAGES[1], "light"],
  ]) {
    test(`stale: unknown after 150 s without an answer ${p.lang} ${theme}`, async ({ page, browser }, testInfo) => {
      const want = await freshBox(browser, testInfo);
      await page.clock.install({ time: new Date(NOW) });
      await page.route("**/api/status", (route) => route.abort("internetdisconnected"));
      await openDoor(page, "fresh", p, { theme, at: null });
      await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("status"), null, { polling: 100 });
      await page.clock.runFor(181_000);
      await expect(page.locator("#apps .tile[data-state=unknown]")).toHaveCount(APPS.length);
      const strings = (await island(page)).status;
      await expect(page.locator('#apps [data-qd-text="door"]')).toHaveText(fill(strings.door.unknown, { n: new Intl.NumberFormat(p.lang).format(APPS.length) }));
      await page.clock.runFor(2_000);
      await nextFrames(page);
      if (p.lang === "vi") expect(boxDiff(await box(door(page)), want), "same box as fresh").toBe("");
      expect(await axe(page, ["#apps"])).toEqual([]);
      await shot(page, `states-door-stale-${testInfo.project.name}-${p.lang}${theme === "dark" ? "-dark" : ""}`, { locator: door(page) });
    });
  }
});
