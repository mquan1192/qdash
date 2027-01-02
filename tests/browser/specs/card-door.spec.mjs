// The apps card and the Shortcut zone (R1-14; layout v3, owner 18/12/2026;
// contract C1–C9, B5, B6, A10, A16): every app on the first screen at
// 390 × 844, and with Shortcut and Đu đỉnh at 1440 × 900, the Today card
// and the price strip above or beside; short names only, the old site's
// hint as the tooltip (hover, keyboard focus, long press) and the link's
// description, the subtitle in the about box; real logos from /assets/;
// no dot and no "i" on a tile: a badge on the icon only for slow (diamond)
// and down (dot with a cross); the whole tile is the link; group names
// from door.ftl; no summary line in the card (the header chip has it) and
// the legend in the card's about box; the apps' state cells of R1-PLAN § 5
// (fresh, loading, stale) with the same box. A private server runs the
// example config (ten apps, five AI links, three brokers, eight tools,
// Đu đỉnh) against the mock upstream. Words come from the island, the
// page, the example config or the Fluent files, never from this file.

import { spawn } from "node:child_process";
import fs from "node:fs";
import net from "node:net";
import path from "node:path";
import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { NOW, PAGES } from "../lib/fixture.mjs";
import { island, nextFrames, open, settle, shot } from "../lib/page.mjs";
import { ROOT, configAt, seedDir } from "../lib/seed.mjs";
import { box, boxDiff, guardOrigin } from "../lib/states.mjs";
import { startUpstream } from "../lib/upstream.mjs";

const require = createRequire(import.meta.url);
const AXE = require.resolve("axe-core/axe.min.js");

/** Health of the example's ten apps (mock upstream); `never` stays unknown. */
const STATES = {
  astrology: "up",
  law: "slow",
  plans: "down",
  stocks: "up",
  health: "up",
  passwords: "up",
  files: "up",
  photos: "up",
  music: "unknown",
  films: "up",
};
const APPS = Object.keys(STATES);
/** Contract B5: the five AI hosts. */
const AI_HOSTS = ["chatgpt.com", "gemini.google.com", "copilot.microsoft.com", "claude.ai", "grok.com"];
/** Contract B6 (in Shortcut since layout v3): the three brokers. */
const BROKERS = ["VPBS", "VCBS", "VPS"];
/** The old "Lối tắt" tools, logo-only in Shortcut (owner 18/12/2026). */
const TOOLS = 9;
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

/** Each app of config/example/qdash.toml: name, subtitle and hint in both languages. */
function exampleApps() {
  const text = fs.readFileSync(path.join(ROOT, "config/example/qdash.toml"), "utf8");
  const field = (block, key) => {
    const same = block.match(new RegExp(`^${key} = "([^"]*)"`, "m"));
    if (same) return { vi: same[1], en: same[1] };
    const m = block.match(new RegExp(`^${key} = \\{ vi = "([^"]*)", en = "([^"]*)" \\}`, "m"));
    return m ? { vi: m[1], en: m[2] } : null;
  };
  const out = {};
  for (const part of text.split("[[apps]]").slice(1)) {
    // the last app ends where the next table of another kind begins
    const block = part.split(/^\[+(?!\[|apps\.)/m)[0];
    const id = block.match(/^id = "([^"]+)"/m)[1];
    const items = [...block.matchAll(/^label = (?:\{ vi = "([^"]*)", en = "([^"]*)" \}|"([^"]*)")$/gm)].map((m) => ({ vi: m[1] ?? m[3], en: m[2] ?? m[3] }));
    out[id] = {
      name: field(block, "name"),
      subtitle: field(block, "subtitle"),
      hint: field(block, "hint"),
      kind: block.match(/^kind = "([^"]+)"/m)[1],
      // [apps.tip]: the large tooltip's full description (owner, 21/12/2026)
      tip: field(block, "title") && { title: field(block, "title"), lede: field(block, "lede"), note: field(block, "note"), labels: items },
    };
  }
  return out;
}
const EXAMPLE = exampleApps();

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
  fs.writeFileSync(config, configAt(example, NOW).replace(/slow_ms = \d+/, "slow_ms = 600"));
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

/** Runs in the page: the boxes of every apps-card tile and their parts. */
function tileBoxes() {
  const r = (el) => {
    if (!el) return null;
    const b = el.getBoundingClientRect();
    if (!b.width || getComputedStyle(el).visibility === "hidden") return null;
    return { x: b.x, y: b.y, w: b.width, h: b.height, r: b.right, b: b.bottom };
  };
  return Array.from(document.querySelectorAll("#apps .tile, #shortcuts .tile"), (t) => ({
    id: t.dataset.svc || t.querySelector("a").getAttribute("href"),
    state: t.dataset.state || null,
    kind: [...t.classList].find((c) => c.startsWith("tile--")),
    tile: r(t),
    link: r(t.querySelector(".tile__link")),
    icon: r(t.querySelector(".tile__icon")),
    name: r(t.querySelector(".tile__name")),
    badge: r(t.querySelector(".tile__badge")),
    dot: Boolean(t.querySelector(".tile__link > .mark, .tile__about, .about")),
  }));
}

const meets = (a, b) => a && b && a.x < b.r - 0.5 && b.x < a.r - 0.5 && a.y < b.b - 0.5 && b.y < a.b - 0.5;

/** Shows a tile's tooltip: hover with a mouse, a long press on touch. */
/**
 * Where the large tooltip sits against its tile (coordinator, 21/12/2026,
 * after the owner's pictures): under the tile with a small gap, its left
 * edge on the tile's unless the window's edge moves it left; above the
 * tile only when there is no room below; never over the header or the
 * Today card's clock. Returns what is wrong ([] when right).
 */
async function tipPlace(page, tile) {
  return tile.evaluate(async (li) => {
    const bad = [];
    const t = li.getBoundingClientRect();
    const box = document.querySelector(".tipx");
    // it grows to its size first
    await Promise.allSettled(box.getAnimations({ subtree: true }).map((x) => x.finished));
    const b = box.getBoundingClientRect();
    const vw = document.documentElement.clientWidth;
    const vh = document.documentElement.clientHeight;
    const roomBelow = vh - t.bottom - 8 - 6 >= b.height;
    if (roomBelow && box.dataset.at !== "below") bad.push(`room below, opened ${box.dataset.at}`);
    if (box.dataset.at === "below" && (b.top < t.bottom || b.top - t.bottom > 12)) bad.push(`not just under the tile: ${b.top - t.bottom}`);
    if (box.dataset.at === "above" && (b.bottom > t.top || t.top - b.bottom > 12)) bad.push(`not just above the tile: ${t.top - b.bottom}`);
    const left = Math.min(t.left, vw - 6 - b.width);
    if (Math.abs(b.left - Math.max(6, left)) > 1.5) bad.push(`left edge ${b.left}, tile ${t.left}`);
    const hdr = document.querySelector(".hdr")?.getBoundingClientRect();
    if (hdr && b.top < hdr.bottom) bad.push("over the header");
    for (const c of document.querySelectorAll(".today .clock")) {
      const k = c.getBoundingClientRect();
      if (k.width && k.left < b.right && k.right > b.left && k.top < b.bottom && k.bottom > b.top) bad.push("over the clock");
    }
    return bad;
  });
}

/** WCAG ratios of every text of the large tooltip against its opaque fill, as "class: ratio" below `min`. */
async function tipContrast(page, min = 4.5) {
  return page.locator(".tipx").evaluate((box, min) => {
    const c = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
    const rgb = (css) => {
      c.clearRect(0, 0, 1, 1);
      c.fillStyle = css;
      c.fillRect(0, 0, 1, 1);
      return [...c.getImageData(0, 0, 1, 1).data.slice(0, 3)];
    };
    const lum = ([r, g, b]) => {
      const f = (v) => ((v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
      return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b);
    };
    const ratio = (a, b) => {
      const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p);
      return (x + 0.05) / (y + 0.05);
    };
    const fill = rgb(getComputedStyle(box).backgroundColor);
    const out = [];
    for (const el of box.querySelectorAll("*")) {
      if (!el.offsetWidth || ![...el.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim())) continue;
      let bg = fill;
      for (let e = el; e !== box; e = e.parentElement) {
        const own = getComputedStyle(e).backgroundColor;
        if (own !== "rgba(0, 0, 0, 0)") {
          bg = rgb(own);
          break;
        }
      }
      const r = ratio(rgb(getComputedStyle(el).color), bg);
      if (r < min) out.push(`${el.className || el.tagName}: ${r.toFixed(2)}`);
    }
    return out;
  }, min);
}

async function showTip(page, item, touch) {
  if (!touch) {
    await item.hover();
    return;
  }
  const at = await item.locator("a").first().boundingBox();
  const init = { pointerType: "touch", isPrimary: true, bubbles: true, clientX: at.x + at.width / 2, clientY: at.y + at.height / 2 };
  await item.locator("a").first().dispatchEvent("pointerdown", init);
  await page.waitForTimeout(650);
  await item.locator("a").first().dispatchEvent("pointerup", init);
}

test.describe("first screen", () => {
  for (const p of PAGES) {
    test(`every app without scrolling, Shortcut and Đu đỉnh too from 1440 px ${p.lang}`, async ({ page }, testInfo) => {
      await openDoor(page, "fresh", p);
      await settle(page);
      const fit = await page.evaluate(() => {
        const bar = document.querySelector(".jump");
        const br = bar?.getBoundingClientRect();
        const fixed = bar && getComputedStyle(bar).position === "fixed" && br.top > innerHeight / 2;
        const limit = fixed ? br.top : innerHeight;
        const low = (sel) => Math.max(...[...document.querySelectorAll(sel)].map((t) => t.getBoundingClientRect().bottom));
        const rect = (s) => document.querySelector(s)?.getBoundingClientRect();
        return {
          scrollY,
          apps: document.querySelectorAll("#apps .tile--app").length,
          ai: document.querySelectorAll("#sc-ai .tile").length,
          brokers: [...document.querySelectorAll("#sc-brokers .tile__name")].map((n) => n.textContent.trim()),
          tools: document.querySelectorAll("#tools .sc__a").length,
          top: Math.min(...[...document.querySelectorAll("#apps .tile")].map((t) => t.getBoundingClientRect().top)),
          appsLow: low("#apps .tile"),
          scLow: low("#shortcuts .tile, #tools .sc__a"),
          dd: rect(".ddc--zone"),
          limit,
          today: rect(".today-wrap"),
          strip: rect(".pstrip"),
          door: rect("#apps"),
          sc: rect("#shortcuts"),
          aiBox: rect("#sc-ai"),
          bkBox: rect("#sc-brokers"),
          tile: rect("#apps .tile"),
          // no summary line and no legend line in the card (owner 18/12/2026)
          summary: document.querySelectorAll("#apps .svc-sum, #apps .svc-legend").length,
          subtitle: document.querySelectorAll("#apps .lz__note").length,
        };
      });
      testInfo.annotations.push({ type: "first screen", description: JSON.stringify({ apps: Math.round(fit.appsLow), sc: Math.round(fit.scLow), limit: Math.round(fit.limit) }) });
      expect(fit.scrollY).toBe(0);
      expect(fit.apps, "ten apps").toBe(APPS.length);
      expect(fit.ai, "five AI links").toBe(AI_HOSTS.length);
      expect(fit.brokers, "three brokers, named").toEqual(BROKERS);
      expect(fit.tools, "the tools, logo-only").toBe(TOOLS);
      expect(fit.summary + fit.subtitle, "no status line, legend line or group subtitle").toBe(0);
      expect(fit.top).toBeGreaterThan(0);
      expect(fit.appsLow, `last app bottom ${fit.appsLow} within ${fit.limit}`).toBeLessThanOrEqual(fit.limit);
      // the Today card and the price strip stay above (390) or beside (1440)
      expect(fit.today && fit.strip, "Today and the strip").toBeTruthy();
      if (phone(testInfo)) {
        expect(fit.door.top).toBeGreaterThanOrEqual(fit.strip.bottom);
        expect(fit.strip.top).toBeGreaterThanOrEqual(fit.today.bottom);
        expect(fit.sc.top).toBeGreaterThanOrEqual(fit.door.bottom);
        // R2-L4 (owner 19/12/2026): Đu đỉnh last, under Shortcut
        expect(fit.dd.top).toBeGreaterThanOrEqual(fit.sc.bottom);
      } else {
        // R2-L4 (owner 19/12/2026): the right column is the apps, then one
        // Shortcut block (AI and Chứng Khoán side by side), then a small
        // Đu đỉnh card of about three or four app tiles
        expect(fit.sc.top, "Shortcut under the apps").toBeGreaterThanOrEqual(fit.door.bottom);
        expect(fit.dd.top, "Đu đỉnh under Shortcut").toBeGreaterThanOrEqual(fit.sc.bottom);
        expect(fit.dd.left, "Đu đỉnh in the right column").toBeGreaterThan(fit.today.right);
        expect(Math.abs(fit.aiBox.top - fit.bkBox.top), "AI and Chứng Khoán on one row").toBeLessThanOrEqual(2);
        // the card spans the column (owner, 25/12/2026) and stays low
        expect(Math.abs(fit.dd.width - fit.door.width), "Đu đỉnh as wide as the apps").toBeLessThanOrEqual(1);
        expect(fit.dd.height, "Đu đỉnh under two tiles high").toBeLessThanOrEqual(2 * fit.tile.height);
        expect(fit.door.left).toBeGreaterThan(fit.today.right);
        expect(fit.door.left).toBeGreaterThan(fit.strip.right);
        // the whole overview on one screen
        expect(fit.scLow, "Shortcut on the first screen").toBeLessThanOrEqual(fit.limit);
        expect(fit.dd.bottom, "Đu đỉnh on the first screen").toBeLessThanOrEqual(fit.limit);
        expect(fit.strip.bottom, "the strip on the first screen").toBeLessThanOrEqual(fit.limit);
      }
      await shot(page, `card-door-first-${testInfo.project.name}-${p.lang}`);
    });
  }
});

test.describe("tiles", () => {
  test("C1–C10: short name, link, logo, live status, hint tooltip, about with subtitle", async ({ page }, testInfo) => {
    await openDoor(page, "fresh");
    await settle(page);
    const strings = (await island(page)).status;
    const touch = phone(testInfo);
    for (const id of APPS) {
      const app = EXAMPLE[id];
      const tile = page.locator(`#apps .tile[data-svc="${id}"]`);
      const link = tile.locator(".tile__link");
      await expect(tile).toHaveAttribute("data-state", STATES[id]);
      // short name only: the subtitle and the hint are not in the tile's visible text
      await expect(tile.locator(".tile__name")).toHaveText(app.name.vi);
      // the visible text of the link, without the status word kept for screen readers
      expect(
        await link.evaluate((a) => {
          const c = a.cloneNode(true);
          c.querySelectorAll(".sr, .tip").forEach((n) => n.remove());
          return c.textContent.replace(/\s+/g, " ").trim();
        }),
      ).toBe(app.name.vi);
      expect(await link.getAttribute("href")).toMatch(/^https:\/\/([a-z0-9-]+\.)?qhome\.cloud(\/|$)/);
      // a real logo from the page's own origin, never a letter badge
      await expect(tile.locator(".tile__initial")).toHaveCount(0);
      expect(await tile.locator(".tile__icon img").getAttribute("src")).toMatch(/^\/assets\/icons\//);
      // the accessible name carries the status word, the description the
      // full description (or the hint without one)
      const esc = (t) => t.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
      await expect(link).toHaveAccessibleName(new RegExp(`${app.name.vi}.*${strings.state[STATES[id]]}`));
      await expect(link).toHaveAccessibleDescription(new RegExp(esc(app.tip ? app.tip.title.vi : app.hint.vi)));
      if (app.tip?.lede) await expect(link).toHaveAccessibleDescription(new RegExp(esc(app.tip.lede.vi)));
      expect(await link.getAttribute("title"), "no native title").toBeNull();
      // the tooltip: hidden at rest, the hint on hover or long press
      const tip = tile.locator(".tip");
      await expect(tip).toBeHidden();
      if (id === "law" || id === "photos") {
        await showTip(page, tile, touch);
        // the page's one large tooltip (owner, 20/12/2026), on a mouse
        // hover and on a long press alike (one look, R2-1 n1): the app's
        // full description (owner, 21/12/2026: title line with the
        // group's badge, lede, list with bold labels, note), the address
        // and the status when slow or down; the tile's own tooltip stays
        // hidden (it is the link's description)
        const shown = page.locator(".tipx");
        await expect(shown).toBeVisible();
        await expect(tip).toBeHidden();
        await expect(shown).toHaveAttribute("data-rich", "");
        await expect(shown.locator(".tipx__h"), "the title line replaces the name").toBeHidden();
        await expect(shown.locator(".tipx__d"), "the full description replaces the hint").toBeHidden();
        await expect(shown.locator(".tip__title")).toHaveText(app.tip.title.vi);
        await expect(shown.locator(".tip__badge")).toHaveText(words("vi")[`tip-badge-${app.kind}`]);
        await expect(shown.locator(".tip__lede")).toHaveText(app.tip.lede.vi);
        const labels = await shown.locator(".tip__list li b").allTextContents();
        expect(labels, "each item starts with its bold label").toEqual(app.tip.labels.map((l) => `${l.vi}:`));
        if (app.tip.note) await expect(shown.locator(".tip__note")).toHaveText(app.tip.note.vi);
        else await expect(shown.locator(".tip__note")).toHaveCount(0);
        const href = new URL(await link.getAttribute("href"));
        await expect(shown.locator(".tipx__u")).toHaveText(href.host + (href.pathname === "/" ? "" : href.pathname));
        await expect(shown.locator(".tipx__a"), "no sign-in line without the site list").toBeHidden();
        if (STATES[id] === "slow") await expect(shown.locator(".tipx__st")).toContainText(strings.state.slow);
        else await expect(shown.locator(".tipx__st")).toBeHidden();
        const look = await shown.evaluate((el) => {
          const cs = getComputedStyle(el);
          return { mw: parseFloat(cs.maxWidth) / parseFloat(getComputedStyle(document.documentElement).fontSize), bg: cs.backgroundColor, blur: cs.backdropFilter };
        });
        if (!touch) expect(look.mw, "about 24 rem wide at most").toBeCloseTo(24, 0);
        // glass since 28/12/2026 (an opaque fill before, R2-1 m2): the page behind it is blurred
        expect(Number(look.bg.match(/[\d.]+(?=\)$)/)[0]), `a dense fill: ${look.bg}`).toBeGreaterThanOrEqual(0.6);
        expect(look.blur).toContain("blur(");
        expect(await tipPlace(page, tile)).toEqual([]);
        // inside the window
        const tb = await shown.boundingBox();
        expect(tb.x).toBeGreaterThanOrEqual(0);
        expect(tb.x + tb.width).toBeLessThanOrEqual(testInfo.project.use.viewport.width);
        // Escape hides it (WCAG 1.4.13)
        await page.keyboard.press("Escape");
        await expect(shown).toBeHidden();
        if (!touch) await page.mouse.move(2, 2);
        if (id === "law") await shot(page, `card-door-tip-${testInfo.project.name}-vi`);
      }
    }
    // the about boxes (A16): from the card's about box, every app's own box
    const corner = page.locator("#apps .about--corner");
    if (touch) await corner.tap();
    else await corner.click();
    const box = page.locator("#about-door");
    await expect(box).toBeVisible();
    for (const id of ["astrology", "plans"]) {
      const row = box.locator(`[popovertarget="about-${id}"]`);
      if (touch) await row.tap();
      else await row.click();
      const pop = page.locator(`#about-${id}`);
      await expect(pop).toBeVisible();
      await expect(pop.locator("h3")).toHaveText(EXAMPLE[id].name.vi);
      await expect(pop.locator(".pop__sub")).toHaveText(EXAMPLE[id].subtitle.vi);
      await expect(pop.locator(".pop__st")).toHaveAttribute("data-state", STATES[id]);
      await expect(pop.locator('[data-qd-text="detail"]')).toContainText(strings.state[STATES[id]]);
      if (id === "astrology") {
        await expect(pop.locator("p:not(.pop__sub, .pop__st)").first(), "the description").not.toBeEmpty();
        await shot(page, `card-door-about-${testInfo.project.name}-vi`);
      }
      await page.keyboard.press("Escape");
      await expect(pop).toBeHidden();
    }
    await page.keyboard.press("Escape");
    await expect(box).toBeHidden();
    // the keyboard: Enter on the about button opens, Escape closes and returns focus
    await corner.focus();
    await page.keyboard.press("Enter");
    await expect(box).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(box).toBeHidden();
    expect(await corner.evaluate((el) => el === document.activeElement)).toBe(true);
    // a site behind a sign-in (site list `access`, T-102): the tile's
    // tooltip has the line the server writes, and the large one repeats it
    await page.locator('#apps .tile[data-svc="law"] .tip__rich').evaluate((t) => {
      const line = document.createElement("span");
      line.className = "tip__a";
      line.textContent = "Cần đăng nhập";
      t.after(line);
    });
    // keyboard focus on a tile shows its large tooltip (owner, 20/12/2026)
    await page.locator('#apps .tile[data-svc="astrology"] .tile__link').focus();
    await page.keyboard.press("Tab");
    await expect(page.locator(".tipx")).toBeVisible();
    await expect(page.locator(".tipx")).toHaveAttribute("data-for", "law");
    await expect(page.locator(".tipx .tipx__a")).toHaveText("Cần đăng nhập");
  });

});

// One tooltip on keyboard focus (R2-2 M4): a real Tab onto an app tile and
// onto a named Shortcut tile shows the large tooltip alone; the tile's own
// small tooltip stays hidden. Desktop only (a phone has no Tab path to test).
test.describe("one tooltip on Tab", () => {
  test.use({ bypassCSP: true });
  for (const p of PAGES) {
    test(`Tab onto an app tile and a named Shortcut tile shows one tooltip (${p.lang})`, async ({ page }, testInfo) => {
      test.skip(phone(testInfo), "keyboard path, desktop profile");
      await openDoor(page, "fresh", p, { theme: "light" });
      await settle(page);
      const visibleTips = () =>
        page.evaluate(() =>
          [...document.querySelectorAll(".tip, .tipx")].filter((e) => {
            const cs = getComputedStyle(e);
            const r = e.getBoundingClientRect();
            return !e.hidden && cs.display !== "none" && cs.visibility !== "hidden" && r.width > 0 && r.height > 0;
          }).map((e) => e.className),
        );
      for (const sel of ["#apps .tile .tile__link", "#shortcuts .sc__named .tile .tile__link"]) {
        const link = page.locator(sel).first();
        await page.locator("body").focus();
        await link.focus();
        await page.keyboard.press("Shift+Tab");
        await page.keyboard.press("Tab");
        await expect(link, `${sel} has the focus`).toBeFocused();
        await expect(page.locator(".tipx")).toBeVisible();
        await page.waitForTimeout(400);
        const shown = await visibleTips();
        expect(shown, `${sel}: exactly one tooltip`).toHaveLength(1);
        expect(shown[0]).toContain("tipx");
        await page.keyboard.press("Escape");
        await expect(page.locator(".tipx")).toBeHidden();
      }
    });
  }
});

// The rich tooltip in both languages (owner, 21/12/2026): every app of
// the example has its full description; keyboard focus shows it at
// once, a mouse after 300 ms, a long press on a phone; Escape hides it;
// the card stays axe clean with it open.
test.describe("rich tooltip", () => {
  test.use({ bypassCSP: true });
  for (const p of PAGES) {
    test(`rich tooltip ${p.lang}: title, badge, lede, labelled list, note; focus, hover, long press; Escape; axe`, async ({ page }, testInfo) => {
      // Vietnamese on the light card, English on the dark one
      await openDoor(page, "fresh", p, { theme: p.lang === "en" ? "dark" : "light" });
      await settle(page);
      const touch = phone(testInfo);
      const w = words(p.lang);
      for (const id of APPS) {
        const tip = page.locator(`#apps .tile[data-svc="${id}"] > .tip--rich`);
        await expect(tip.locator(".tip__title"), `${id}: the server writes the full description`).toHaveText(EXAMPLE[id].tip.title[p.lang]);
      }
      const shown = page.locator(".tipx");
      for (const id of ["plans", "stocks", "films"]) {
        const app = EXAMPLE[id];
        const tile = page.locator(`#apps .tile[data-svc="${id}"]`);
        if (touch) await showTip(page, tile, true);
        else {
          // keyboard focus: at once
          await tile.locator(".tile__link").focus();
          await page.keyboard.press("Shift+Tab");
          await page.keyboard.press("Tab");
        }
        await expect(shown).toBeVisible();
        await expect(shown).toHaveAttribute("data-for", id);
        await expect(shown.locator(".tip__title")).toHaveText(app.tip.title[p.lang]);
        await expect(shown.locator(".tip__badge")).toHaveText(w[`tip-badge-${app.kind}`]);
        await expect(shown.locator(".tip__lede")).toHaveText(app.tip.lede[p.lang]);
        expect(await shown.locator(".tip__list li b").allTextContents()).toEqual(app.tip.labels.map((l) => `${l[p.lang]}:`));
        if (app.tip.note) await expect(shown.locator(".tip__note")).toHaveText(app.tip.note[p.lang]);
        // inside the window and under the header
        const b = await shown.boundingBox();
        const vp = page.viewportSize();
        const hdr = await page.locator(".hdr").boundingBox();
        expect(b.x).toBeGreaterThanOrEqual(0);
        expect(b.x + b.width).toBeLessThanOrEqual(vp.width);
        expect(b.y).toBeGreaterThanOrEqual(Math.floor(hdr.y + hdr.height));
        expect(b.y + b.height).toBeLessThanOrEqual(vp.height);
        expect(await tipPlace(page, tile), `${id}: placement`).toEqual([]);
        expect(await tipContrast(page), `${id}: text on the tooltip >= 4.5:1`).toEqual([]);
        if (id === "plans") {
          expect(await axe(page, ["#apps"]), "axe with the tooltip open").toEqual([]);
          await shot(page, `card-door-rich-${testInfo.project.name}-${p.lang}`);
        }
        await page.keyboard.press("Escape");
        await expect(shown).toBeHidden();
      }
      if (!touch) {
        // a mouse: after a moment, not at once
        await page.locator("body").focus();
        const link = page.locator('#apps .tile[data-svc="astrology"] .tile__link');
        const lb = await link.boundingBox();
        await page.mouse.move(lb.x + lb.width / 2, lb.y + lb.height / 2);
        await page.waitForTimeout(100);
        await expect(shown).toBeHidden();
        await expect(shown).toBeVisible();
        await expect(shown).toHaveAttribute("data-for", "astrology");
        await page.mouse.move(2, 2);
        await expect(shown).toBeHidden();
      }
    });
  }
});

test.describe("tiles", () => {
  test("B5, B6: Shortcut has the five AI links and the brokers named, the tools logo-only", async ({ page }, testInfo) => {
    await openDoor(page, "fresh");
    await settle(page);
    const ai = page.locator("#sc-ai .tile__link");
    await expect(ai).toHaveCount(AI_HOSTS.length);
    const hosts = await ai.evaluateAll((as) => as.map((a) => new URL(a.href).host));
    expect(hosts).toEqual(AI_HOSTS);
    await expect(page.locator("#sc-ai .tile__initial")).toHaveCount(0);
    for (const src of await page.locator("#shortcuts img, #tools img").evaluateAll((i) => i.map((e) => e.getAttribute("src")))) {
      expect(src).toMatch(/^\/assets\/icons\//);
    }
    // names under the AI logos; the brokers show the logo only from 1000 px
    // and keep the name for screen readers (desk.spec.mjs)
    for (const n of await page.locator("#sc-ai .tile__name").all()) await expect(n).toBeVisible();
    await expect(page.locator("#sc-brokers .tile__name")).toHaveText(BROKERS);
    // tools: logo-only, the name as the accessible name and the tooltip
    const tools = page.locator("#tools .sc__a");
    await expect(tools).toHaveCount(TOOLS);
    for (const a of await tools.all()) {
      const name = await a.getAttribute("aria-label");
      expect(name, "a name").toBeTruthy();
      // only a long card (`wide`, QKit) shows its name beside the logo
      const wide = await a.evaluate((e) => e.classList.contains("sc__a--wide"));
      expect((await a.innerText()).trim(), "visible name").toBe(wide ? name : "");
      await expect(a.locator("xpath=following-sibling::span[contains(@class,'tip')]")).toHaveText(wide ? /^Q Kit 4\.0\.0: / : name);
      const b = await a.boundingBox();
      expect(Math.min(b.width, b.height), "target size").toBeGreaterThanOrEqual(phone(testInfo) ? 44 : 40);
    }
    await expect(page.locator('#tools .sc__a[href="https://github.com/mquan1192"]')).toHaveCount(1);
    await expect(page.locator("#tools .sc__a--wide")).toHaveText(["QKit"]);
    if (!phone(testInfo)) {
      const gmail = page.locator("#tools .sc__i").first();
      await gmail.hover();
      await expect(gmail.locator(".tip")).toBeVisible();
    }
    // no status and no "i" in Shortcut; no AI group in the apps card
    await expect(page.locator(":is(#shortcuts, #tools) :is([data-state], .about, .mark)")).toHaveCount(0);
    await expect(page.locator("#apps .lz--links, #apps .tile--link")).toHaveCount(0);
  });

  test("geometry: whole tile is the link; no dot or \"i\"; a badge on the icon only when slow or down", async ({ page }, testInfo) => {
    await openDoor(page, "fresh");
    await settle(page);
    const tiles = await page.evaluate(tileBoxes);
    expect(tiles.length).toBe(APPS.length + AI_HOSTS.length + BROKERS.length);
    const bad = [];
    for (const t of tiles) {
      if (t.dot) bad.push(`${t.id}: a dot or an about button on the tile`);
      const shows = t.state === "slow" || t.state === "down";
      if (shows && !t.badge) bad.push(`${t.id}: no badge while ${t.state}`);
      if (!shows && t.badge) bad.push(`${t.id}: a badge while ${t.state}`);
      if (t.badge) {
        // on the icon's top-right corner, clear of the name
        if (!meets(t.badge, t.icon)) bad.push(`${t.id}: badge off the icon`);
        if (meets(t.badge, t.name)) bad.push(`${t.id}: badge over the name`);
        if (t.badge.x + t.badge.w / 2 < t.icon.x + t.icon.w / 2 || t.badge.y + t.badge.h / 2 > t.icon.y + t.icon.h / 2) bad.push(`${t.id}: badge not at the top-right corner`);
      }
      // the link covers the tile
      if (Math.abs(t.link.w - t.tile.w) > 1 || Math.abs(t.link.h - t.tile.h) > 1) bad.push(`${t.id}: link ${t.link.w}×${t.link.h} in tile ${t.tile.w}×${t.tile.h}`);
    }
    expect(bad, `at ${testInfo.project.name} px`).toEqual([]);
    // the badge's shape by state: a diamond (slow), a dot with a cross (down)
    const shapes = await page.evaluate(() =>
      Object.fromEntries(
        ["law", "plans"].map((id) => {
          const cs = getComputedStyle(document.querySelector(`#apps .tile[data-svc="${id}"] .tile__badge`));
          return [id, { radius: cs.borderTopLeftRadius, transform: cs.transform, image: cs.backgroundImage }];
        }),
      ),
    );
    expect(shapes.law.transform, "slow: a diamond").not.toBe("none");
    expect(shapes.plans.image, "down: a cross").toContain("gradient");
    // hit tests: every point of the tile opens the link (each tile in the
    // middle of the window, clear of the sticky header and the phone bar)
    const hits = await page.evaluate(() =>
      Array.from(document.querySelectorAll("#apps .tile, #shortcuts .tile"), (t) => {
        t.scrollIntoView({ block: "center", behavior: "instant" });
        const b = t.getBoundingClientRect();
        const link = t.querySelector(".tile__link");
        const pts = [
          [b.left + 6, b.top + 6],
          [b.left + b.width / 2, b.top + 3],
          [b.left + b.width / 2, b.top + b.height / 2],
          [b.left + 6, b.bottom - 6],
          [b.right - 6, b.bottom - 6],
          [b.right - 6, b.top + 6],
        ];
        const miss = pts.filter(([x, y]) => !link.contains(document.elementFromPoint(x, y)));
        return { id: link.getAttribute("href"), miss: miss.length };
      }),
    );
    expect(hits.filter((h) => h.miss)).toEqual([]);
  });
});

test.describe("status", () => {
  for (const p of PAGES) {
    test(`group names, the header chip's summary and the legend in the about box ${p.lang}`, async ({ page }, testInfo) => {
      await openDoor(page, "fresh", p);
      await settle(page);
      const strings = (await island(page)).status;
      const w = words(p.lang);
      // group names from door.ftl; QHome first
      await expect(page.locator("#apps .lz__t")).toHaveText([w["group-own"], w["group-selfhost"]]);
      // the summary is the header chip's (A10): the worst state, the count
      const chip = page.locator(".chip--svc");
      await expect(chip).toHaveAttribute("data-state", "down");
      // the seed leaves one app (music) without a first check: the chip says
      // that checking is under way and gives no count (R2-2 m17)
      await expect(chip).toHaveAccessibleName(new RegExp(strings.chip_checking.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")));
      await expect(chip).not.toHaveAccessibleName(/\d\/\d/);
      // the legend lives in the card's about box: four states and how often
      const corner = page.locator("#apps .about--corner");
      const b = await corner.boundingBox();
      expect(Math.min(b.width, b.height), "about target").toBeGreaterThanOrEqual(phone(testInfo) ? 44 : 24);
      if (phone(testInfo)) await corner.tap();
      else await corner.click();
      const full = page.locator("#about-door");
      await expect(full).toBeVisible();
      // the apps first (the header's service chip opens this box for them,
      // 1.10.1), then what the marks mean
      await expect(full.locator(".pop__h")).toHaveText([w["door-apps"], w["legend-title"]]);
      await expect(full.locator(".pop__legend li")).toHaveCount(4);
      for (const k of ["up", "slow", "down", "unknown"]) {
        await expect(full.locator(`.pop__legend li[data-state="${k}"] b`)).toHaveText(strings.state[k]);
        await expect(full.locator(`.pop__legend li[data-state="${k}"] .mark`)).toBeVisible();
      }
      await expect(full.locator(".pop__every")).not.toBeEmpty();
      // every app with its status word
      await expect(full.locator(".pop__apps li")).toHaveCount(APPS.length);
      for (const [id, st] of Object.entries(STATES)) await expect(full.locator(`.pop__apps li[data-svc="${id}"] [data-qd-text="state"]`)).toHaveText(strings.state[st]);
      await shot(page, `card-door-legend-${testInfo.project.name}-${p.lang}`);
      await page.keyboard.press("Escape");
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
    // no badge while unknown; the header chip says so
    await expect(page.locator("#apps .tile__badge").filter({ visible: true })).toHaveCount(0);
    await expect(page.locator(".chip--svc")).toHaveAttribute("data-state", "unknown");
    await expect(page.locator('#apps .tile[data-svc="law"] .tile__link')).toHaveAccessibleName(new RegExp(strings.state.unknown));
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
      await expect(page.locator("#apps .tile__badge").filter({ visible: true })).toHaveCount(0);
      await expect(page.locator(".chip--svc")).toHaveAttribute("data-state", "unknown");
      await expect(page.locator('#apps .tile[data-svc="plans"] .tile__link')).toHaveAccessibleName(new RegExp(strings.state.unknown));
      await page.clock.runFor(2_000);
      await nextFrames(page);
      if (p.lang === "vi") expect(boxDiff(await box(door(page)), want), "same box as fresh").toBe("");
      expect(await axe(page, ["#apps"])).toEqual([]);
      await shot(page, `states-door-stale-${testInfo.project.name}-${p.lang}${theme === "dark" ? "-dark" : ""}`, { locator: door(page) });
    });
  }
});
