// The contract (R1-PLAN § 2, R1-18). tests/contract.json maps every row id
// (A1 to A17, B1 to B8a, C1 to C9, C icons, D1, D2, E, 404) and of the R2
// states (E1 to E5, F1 to F6, R2-19) to what must be
// present on `/` and `/en/` at 390 and 1440 px. The page is the example config
// (config/example/qdash.toml) with seeded data (tests/fixtures/seed/fresh) on a
// private qdash, nothing fetched. One test per language and width loads the
// page once, runs every row on it (a row that fails does not stop the next)
// and stores the result for lib/contract-report.mjs, which writes
// docs/reports/R2-contract.md when all four cells have run. Declarative checks
// are run by lib/contract-engine.mjs; the behaviour checks are CUSTOM below
// and in lib/contract-r2.mjs (the R2 rows). QDASH_CONTRACT_ROWS=E1,F2 runs
// only these rows and writes no report (to work on a row).

import fs from "node:fs";
import path from "node:path";

import { expect, test } from "@playwright/test";

import { applies, localize, runCheck } from "../lib/contract-engine.mjs";
import { r2Checks } from "../lib/contract-r2.mjs";
import { writeIfComplete, saveCell } from "../lib/contract-report.mjs";
import { BUDGETS, NOW, PAGES } from "../lib/fixture.mjs";
import { animationsNow, glassInView, scrollStops } from "../lib/measure.mjs";
import { nextFrames, settle } from "../lib/page.mjs";
import { DAYS } from "../lib/r2-states.mjs";
import { ROOT, startQdash } from "../lib/seed.mjs";
import { startUpstream } from "../lib/upstream.mjs";
import { guardOrigin } from "../lib/states.mjs";

const CONTRACT = JSON.parse(fs.readFileSync(path.join(ROOT, "tests/contract.json"), "utf8"));
const EXAMPLE = fs.readFileSync(path.join(ROOT, CONTRACT.config), "utf8");
const ONLY = process.env.QDASH_CONTRACT_ROWS ? new Set(process.env.QDASH_CONTRACT_ROWS.split(",")) : null;
const DONATE = {
  qr: /qr = "([^"]+)"/.exec(EXAMPLE)?.[1],
};

test.use({ locale: "vi-VN", timezoneId: "Asia/Ho_Chi_Minh" });

// ---------------------------------------------------------------- helpers

const popoverOpen = (page, id) =>
  page.waitForFunction((id) => document.getElementById(id)?.matches(":popover-open"), id, { timeout: 5000 });
const popoverClosed = (page, id) =>
  page.waitForFunction((id) => !document.getElementById(id)?.matches(":popover-open"), id, { timeout: 5000 });

/** The first visible invoker of a popover, as a user would press it. */
function invoker(page, id) {
  return page.locator(`[popovertarget="${id}"]:not([popovertargetaction="hide"])`).filter({ visible: true }).first();
}

async function press(ctx, locator) {
  await locator.scrollIntoViewIfNeeded();
  if (ctx.phone) await locator.tap();
  else await locator.click();
}

async function ready(page, ...names) {
  await page.waitForFunction(
    (names) => {
      const have = (document.documentElement.dataset.qdReady || "").split(" ");
      return names.every((n) => have.includes(n));
    },
    names,
    { timeout: 10_000, polling: 100 },
  );
}

/** Opens the control sheet (header button or phone bar) and waits for it. */
async function openControls(ctx, page) {
  await press(ctx, invoker(page, "qd-controls"));
  await popoverOpen(page, "qd-controls");
}

// ---------------------------------------------------------------- custom checks

/** name → async (ctx, check) → array of failure messages. */
const CUSTOM = {
  async "clock-ticks"(ctx) {
    const { page } = await ctx.isolated({ clock: true });
    await ready(page, "clock");
    const read = async () => Number(await page.locator('[data-qd="clock"] [data-qd-part="s"]').textContent());
    const a = await read();
    await page.clock.runFor(3000);
    const b = await read();
    return (b - a + 60) % 60 === 3 ? [] : [`seconds went ${a} → ${b} in 3 s`];
  },

  async greeting(ctx, check) {
    const out = [];
    const servers = await Promise.all(
      check.hours.map((h) => startQdash({ seed: null, configFile: CONTRACT.config, now: h.at })),
    );
    try {
      for (const [i, h] of check.hours.entries()) {
        const html = await (await fetch(new URL(ctx.pathname, servers[i].base))).text();
        const got = /class="mhint__day">([^<]+)</.exec(html)?.[1];
        const want = localize(h.text, ctx.lang);
        if (got !== want) out.push(`greeting at ${h.local}: "${got}", expected "${want}"`);
      }
    } finally {
      await Promise.all(servers.map((s) => s.stop()));
    }
    return out;
  },

  async "search-opens"(ctx) {
    const { page } = ctx;
    await press(ctx, invoker(page, "qd-search"));
    await popoverOpen(page, "qd-search");
    const out = [];
    const focus = await page.evaluate(() => document.activeElement?.getAttribute("name"));
    if (focus !== "q") out.push(`search field not focused on open (focus on "${focus}")`);
    await page.keyboard.press("Escape");
    await popoverClosed(page, "qd-search");
    return out;
  },

  async "effects-persist"(ctx) {
    const { page } = await ctx.isolated();
    await ready(page, "effects");
    const out = [];
    await openControls(ctx, page);
    await page.locator('#qd-controls [data-qd="effects"]').click();
    await expect(page.locator("html")).toHaveAttribute("data-motion", "off");
    await expect(page.locator('[data-qd="effects"]')).toHaveAttribute("aria-pressed", "false");
    await page.reload({ waitUntil: "load" });
    await ready(page, "effects");
    const kept = await page.locator("html").getAttribute("data-motion");
    if (kept !== "off") out.push(`after a reload data-motion is "${kept}", expected "off"`);
    await openControls(ctx, page);
    await page.locator('#qd-controls [data-qd="effects"]').click();
    await expect(page.locator("html")).toHaveAttribute("data-motion", "full");
    return out;
  },

  async ages(ctx) {
    return ctx.page.evaluate(() => {
      const out = [];
      const seen = new Set();
      for (const el of document.querySelectorAll("[data-qd-src]")) {
        const key = el.dataset.qdSrc;
        const age = el.matches("[data-qd-age]") ? el : el.querySelector("[data-qd-age]");
        if (!age) {
          out.push(`${key}: no [data-qd-age] inside`);
          continue;
        }
        seen.add(key);
        if (!/^\d+$/.test(age.dataset.ageS || "")) out.push(`${key}: data-age-s is "${age.dataset.ageS}"`);
        const text = (age.querySelector(".live__age, .news__at, .live__badge")?.textContent || age.textContent).trim();
        if (!text) out.push(`${key}: age text is empty`);
      }
      for (const key of ["almanac", "weather", "air", "holidays", "markets.usd", "markets.gold", "markets.fuel", "dudinh", "news.domestic", "news.world"]) {
        if (!seen.has(key)) out.push(`${key}: no card shows its age`);
      }
      return out;
    });
  },

  async "stale-badge"(ctx) {
    // Three hours on: weather (stale after 1 h), news (90 min) and the day
    // quality's neighbours are past their limit, the seeded values stay.
    const later = await startQdash({ seed: CONTRACT.seed, configFile: CONTRACT.config, now: "2026-12-17T06:12:00Z" });
    try {
      const { page } = await ctx.isolated({ q: later });
      await ready(page, "status");
      const out = [];
      for (const sel of [".rain__sum", "article.news"]) {
        const badge = page.locator(`${sel}[data-state="stale"] .live__badge`).first();
        if (!(await badge.count())) {
          out.push(`${sel}: no stale card three hours on`);
          continue;
        }
        await badge.scrollIntoViewIfNeeded();
        const text = ((await badge.textContent()) || "").trim();
        const re = ctx.lang === "vi" ? /^Cũ · \d+/ : /^Stale · \d+/;
        if (!re.test(text)) out.push(`${sel}: badge says "${text}", expected ${re}`);
        if (!(await badge.isVisible())) out.push(`${sel}: the stale badge is not visible`);
      }
      return out;
    } finally {
      await later.stop();
    }
  },

  async "bottom-bar"(ctx) {
    const { page } = ctx;
    const out = [];
    const bar = await page.evaluate(async () => {
      const j = document.querySelector(".jump");
      const cs = getComputedStyle(j);
      const b = j.getBoundingClientRect();
      const css = (
        await Promise.all([...document.querySelectorAll('link[rel="stylesheet"]')].map((l) => fetch(l.href).then((r) => r.text())))
      ).join("\n");
      return {
        position: cs.position,
        gap: Math.round(window.innerHeight - b.bottom),
        inside: b.left >= 0 && b.right <= window.innerWidth,
        // the bar's rule reads the safe-area token, which is env(safe-area-inset-bottom)
        safe:
          /\.jump[^{}]*\{[^{}]*(safe-area-inset-bottom|var\(--safe-b)/.test(css) &&
          /--safe-b:\s*env\(safe-area-inset-bottom/.test(css),
        targets: [...j.querySelectorAll("a")].map((a) => Boolean(document.querySelector(new URL(a.href).hash))),
      };
    });
    if (bar.position !== "fixed") out.push(`bar is ${bar.position}, expected fixed`);
    if (bar.gap < 0 || bar.gap > 24) out.push(`bar bottom is ${bar.gap} px from the viewport bottom`);
    if (!bar.inside) out.push("bar sticks out of the viewport sideways");
    if (!bar.safe) out.push("no safe-area-inset-bottom in the bar's rule");
    if (bar.targets.includes(false)) out.push(`a bar link has no target: ${JSON.stringify(bar.targets)}`);
    const hashes = await page.evaluate(() => [...document.querySelectorAll(".jump a")].map((a) => new URL(a.href).hash));
    for (const hash of hashes.slice(1)) {
      await page.locator(`.jump a[href$="${hash}"]`).tap();
      await page.waitForFunction(
        (hash) => {
          const r = document.querySelector(hash)?.getBoundingClientRect();
          return location.hash === hash && r && r.top < window.innerHeight && r.bottom > 0;
        },
        hash,
        { timeout: 5000 },
      );
    }
    await page.evaluate(() => window.scrollTo(0, 0));
    await page.locator(".jump__search").tap();
    await popoverOpen(page, "qd-search");
    await page.keyboard.press("Escape");
    await popoverClosed(page, "qd-search");
    return out;
  },

  async "donate-popover"(ctx) {
    const { page } = ctx;
    const out = [];
    await press(ctx, page.locator("button.foot__donate"));
    await popoverOpen(page, "qd-donate");
    const imgs = await page.evaluate(() =>
      [...document.querySelectorAll("#qd-donate [data-qd-donate-img]")].map((i) => {
        const r = i.getBoundingClientRect();
        return {
          kind: i.dataset.qdDonateImg,
          src: i.getAttribute("src"),
          loading: i.getAttribute("loading"),
          w: i.getAttribute("width"),
          h: i.getAttribute("height"),
          referrer: i.getAttribute("referrerpolicy"),
          box: [Math.round(r.width), Math.round(r.height)],
        };
      }),
    );
    if (imgs.length !== 1) out.push(`donate popover has ${imgs.length} images, expected only the QR code`);
    for (const i of imgs) {
      if (i.src !== DONATE[i.kind]) out.push(`${i.kind}: src ${i.src}, expected ${DONATE[i.kind]}`);
      if (i.loading !== "lazy") out.push(`${i.kind}: loading="${i.loading}", expected lazy`);
      if (!i.w || !i.h) out.push(`${i.kind}: no width and height attributes`);
      if (i.referrer !== "no-referrer") out.push(`${i.kind}: referrerpolicy ${i.referrer}`);
      if (i.box[0] < 8 || i.box[1] < 8) out.push(`${i.kind}: box ${i.box.join("×")} px (not boxed)`);
    }
    await page.keyboard.press("Escape");
    await popoverClosed(page, "qd-donate");
    return out;
  },

  async "chip-opens"(ctx) {
    const { page } = ctx;
    const out = [];
    const chip = page.locator('[data-qd-part="chip"]');
    await press(ctx, chip);
    await popoverOpen(page, "about-door");
    await page.waitForFunction(() => document.getAnimations().every((a) => a.playState !== "running"));
    // the apps come first, so a phone shows them without scrolling
    const rows = page.locator("#about-door .pop__apps li");
    if ((await rows.count()) !== 10) out.push(`${await rows.count()} apps in the list, expected 10`);
    const seen = await rows.first().evaluate((li) => li.getBoundingClientRect().bottom <= innerHeight);
    if (!seen) out.push("the first app of the list is below the screen");
    // a phone has no Escape and little room beside the box: its own button
    const close = page.locator("#about-door .pop__head button");
    const size = await close.boundingBox();
    if (Math.min(size.width, size.height) < 44) out.push(`the close button is ${size.width}×${size.height} px`);
    await press(ctx, close);
    await popoverClosed(page, "about-door");
    if (!(await chip.evaluate((c) => c === document.activeElement))) out.push("focus did not return to the chip");
    return out;
  },

  async "controls-open"(ctx) {
    const { page } = ctx;
    const out = [];
    const button = invoker(page, "qd-controls");
    await press(ctx, button);
    await popoverOpen(page, "qd-controls");
    for (const sel of ['[data-qd="effects"]', '[data-qd="mascot"]', '[data-act="refresh"] button']) {
      if (!(await page.locator(`#qd-controls ${sel}`).first().isVisible())) out.push(`#qd-controls ${sel} is not visible`);
    }
    // from 1000 px the header and the footer show these three (owner,
    // 02/01/2027, P1 of the plan)
    const desk = page.viewportSize().width >= 1000;
    for (const sel of ['[data-act="search"]', '[data-act="top"]', '[data-act="donate"]']) {
      if ((await page.locator(`#qd-controls ${sel}`).first().isVisible()) === desk) out.push(`#qd-controls ${sel}: expected ${desk ? "hidden" : "shown"}`);
    }
    // the theme is in one place: the header where it has room, else the sheet
    const wide = await page.locator(".hdr .hseg").isVisible();
    const inSheet = await page.locator("#qd-controls [data-theme-set]").first().isVisible();
    if (inSheet === wide) out.push(`theme choice in the sheet: expected ${wide ? "hidden" : "shown"}`);
    // the donate row opens the donate popover; Escape closes it, then the sheet
    if (!desk) {
      await press(ctx, page.locator('#qd-controls [data-act="donate"]'));
      await popoverOpen(page, "qd-donate");
      await page.keyboard.press("Escape");
      await popoverClosed(page, "qd-donate");
    }
    if (await page.locator("#qd-controls").evaluate((p) => p.matches(":popover-open"))) await page.keyboard.press("Escape");
    await page.keyboard.press("Escape");
    await popoverClosed(page, "qd-controls");
    if (!(await button.evaluate((b) => b === document.activeElement))) out.push("focus did not return to the opener");
    return out;
  },

  async "mascot-switch"(ctx) {
    const { page } = await ctx.isolated();
    await ready(page, "mascot");
    const out = [];
    const shown = () => page.locator(".mascot").isVisible();
    if (!(await shown())) out.push("mascot not visible at the start");
    await openControls(ctx, page);
    await page.locator('#qd-controls [data-qd="mascot"]').click();
    await expect(page.locator(".mascot")).toBeHidden();
    await page.reload({ waitUntil: "load" });
    await ready(page, "mascot");
    if (await shown()) out.push("the mascot is back after a reload");
    await openControls(ctx, page);
    await page.locator('#qd-controls [data-qd="mascot"]').click();
    await expect(page.locator(".mascot")).toBeVisible();
    return out;
  },

  async "jump-follows"(ctx) {
    const { page } = ctx;
    const out = [];
    const current = () =>
      page.evaluate(() => [...document.querySelectorAll(".jump a")].findIndex((a) => a.getAttribute("aria-current") === "true"));
    // the four pages of layout v3 (owner 18/12/2026), in the order of 19/12/2026
    for (const [id, index] of [["news", 3], ["markets", 2], ["calendar", 1], ["overview", 0]]) {
      await page.evaluate((id) => document.getElementById(id).scrollIntoView({ block: "start", behavior: "instant" }), id);
      const ok = await page
        .waitForFunction(
          (index) => [...document.querySelectorAll(".jump a")].findIndex((a) => a.getAttribute("aria-current") === "true") === index,
          index,
          { timeout: 4000 },
        )
        .then(() => true, () => false);
      if (!ok) out.push(`at #${id} the current item is ${await current()}, expected ${index}`);
    }
    return out;
  },

  async "group-collapse"(ctx) {
    const { page } = await ctx.isolated();
    await ready(page, "groups");
    const out = [];
    const toggle = page.locator("#news .group__toggle");
    const body = page.locator("#news article.news").first();
    if (!(await body.isVisible())) out.push("news group is closed at the start");
    await toggle.click();
    await expect(toggle).toHaveAttribute("aria-expanded", "false");
    await expect(body).toBeHidden();
    await page.reload({ waitUntil: "load" });
    await ready(page, "groups");
    if ((await page.locator("#news .group__toggle").getAttribute("aria-expanded")) !== "false") out.push("the collapse is not remembered after a reload");
    if ((await page.locator("#markets .group__toggle").getAttribute("aria-expanded")) !== "true") out.push("another group was closed too");
    await page.locator("#news .group__toggle").click();
    await expect(page.locator("#news .group__toggle")).toHaveAttribute("aria-expanded", "true");
    await expect(page.locator("#news article.news").first()).toBeVisible();
    return out;
  },

  async "about-controls"(ctx) {
    // Layout v3 (owner 18/12/2026): a tile has no "i" any more. Every card
    // has its about control; an app's about box opens from its row in the
    // apps card's about box (nested), and the AI and broker tiles of the
    // Shortcut zone have none.
    const { page } = ctx;
    const out = [];
    const facts = await page.evaluate(() => {
      const sel = '[popovertarget^="about-"], [popovertarget="cal-day"]';
      const missing = [...document.querySelectorAll(".today, .door, article.card")]
        .filter((c) => !c.querySelector(sel))
        .map((c) => `${c.tagName.toLowerCase()}.${c.className.split(" ").slice(0, 2).join(".")}`);
      const tiles = [...document.querySelectorAll("li.tile[data-svc]")];
      const orphans = tiles
        .map((t) => t.dataset.svc)
        .filter((id) => !document.querySelector(`#about-door [popovertarget="about-${id}"]`) || !document.getElementById(`about-${id}`));
      const dots = [...document.querySelectorAll(".tile .about, .tile__about")].length;
      const all = [...document.querySelectorAll(sel)];
      const ids = [...new Set(all.map((b) => b.getAttribute("popovertarget")))];
      // Some popovers have more than one invoker (the calendar's day
      // button); a nested one opens from inside its parent. One invoker
      // must be named and at least 24 px, and visible once its parent is
      // open.
      const good = (b) => {
        const parent = b.parentElement.closest("[popover]");
        if (parent) parent.showPopover();
        // (its own size: the pane it is in is still growing)
        const ok = Boolean(b.getAttribute("aria-label") || b.textContent.trim()) && b.offsetWidth >= 24 && b.offsetHeight >= 24 && b.checkVisibility({ visibilityProperty: true });
        if (parent) parent.hidePopover();
        return ok;
      };
      const bad = ids.filter((id) => !all.filter((b) => b.getAttribute("popovertarget") === id).some(good));
      const lost = ids.filter((id) => !document.getElementById(id)?.hasAttribute("popover"));
      return { missing, orphans, dots, ids, bad, lost, apps: tiles.length };
    });
    if (facts.missing.length) out.push(`without an about control: ${facts.missing.join(", ")}`);
    if (facts.orphans.length) out.push(`apps without an about box reached from the apps card: ${facts.orphans.join(", ")}`);
    if (facts.dots) out.push(`${facts.dots} tiles still have an "i"`);
    if (facts.bad.length) out.push(`about controls hidden, unnamed or under 24 px: ${facts.bad.join(", ")}`);
    if (facts.lost.length) out.push(`about controls without a popover: ${facts.lost.join(", ")}`);
    // 18 since layout v3: the brokers and bookmark cards are gone
    if (facts.ids.length < 18) out.push(`only ${facts.ids.length} about controls`);
    for (const id of facts.ids) {
      const button = page.locator(`[popovertarget="${id}"]:not([popovertargetaction="hide"])`).first();
      const parent = await button.evaluate((b) => b.parentElement.closest("[popover]")?.id || null);
      const opener = parent ? page.locator(`[popovertarget="${parent}"]:not([popovertargetaction="hide"])`).first() : null;
      try {
        // tap or click
        if (opener) {
          await press(ctx, opener);
          await popoverOpen(page, parent);
        }
        await press(ctx, button);
        await popoverOpen(page, id);
        await page.keyboard.press("Escape");
        await popoverClosed(page, id);
        if (opener) {
          await page.keyboard.press("Escape");
          await popoverClosed(page, parent);
        }
        // keyboard
        if (opener) {
          await opener.focus();
          await page.keyboard.press("Enter");
          await popoverOpen(page, parent);
        }
        await button.focus();
        await page.keyboard.press("Enter");
        await popoverOpen(page, id);
        await page.keyboard.press("Escape");
        await popoverClosed(page, id);
        if (opener) {
          await page.keyboard.press("Escape");
          await popoverClosed(page, parent);
        }
      } catch (e) {
        out.push(`#${id}: does not open or close by ${ctx.phone ? "tap" : "click"} and keyboard (${e.message.split("\n")[0]})`);
        await page.evaluate(() => document.querySelectorAll("[popover]:popover-open").forEach((p) => p.hidePopover()));
      }
    }
    return out;
  },

  async "popover-opens"(ctx, check) {
    const { page } = ctx;
    const out = [];
    const button = page.locator(`[popovertarget="${check.id}"]:not([popovertargetaction="hide"])`).first();
    await press(ctx, button);
    await popoverOpen(page, check.id);
    if (!(await page.locator(`#${check.id} dd`).first().isVisible())) out.push(`#${check.id} opens but its text is not visible`);
    await page.keyboard.press("Escape");
    await popoverClosed(page, check.id);
    await button.focus();
    await page.keyboard.press("Enter");
    await popoverOpen(page, check.id);
    await page.keyboard.press("Escape");
    await popoverClosed(page, check.id);
    return out;
  },

  async "head-assets"(ctx) {
    const out = [];
    const get = (p) => ctx.context.request.get(new URL(p, ctx.base).href);
    const want = [
      ["/favicon.ico", /^image\/(x-icon|vnd\.microsoft\.icon)/],
      ["/apple-touch-icon.png", /^image\/png/],
      ["/manifest.webmanifest", /^application\/(manifest\+json|json)/],
    ];
    for (const [p, type] of want) {
      const r = await get(p);
      const got = r.headers()["content-type"] || "";
      if (r.status() !== 200) out.push(`${p}: status ${r.status()}`);
      else if (!type.test(got)) out.push(`${p}: content-type "${got}"`);
    }
    const manifest = await (await get("/manifest.webmanifest")).json().catch(() => null);
    if (!manifest?.name || !Array.isArray(manifest.icons) || !manifest.icons.length) out.push("manifest has no name or icons");
    return out;
  },

  async "rain-frame"(ctx) {
    const { page } = ctx;
    const out = [];
    const embed = page.locator('.embed[data-size="map"]');
    await embed.scrollIntoViewIfNeeded();
    const box = await embed.boundingBox();
    if (!box || box.height < 100) out.push(`the frame box is ${box ? Math.round(box.height) : 0} px high before it loads`);
    const frame = embed.locator("iframe");
    await frame.waitFor({ state: "attached", timeout: 8000 });
    const f = await frame.evaluate((i) => ({ src: i.getAttribute("src"), sandbox: i.getAttribute("sandbox"), title: i.getAttribute("title") }));
    const want = await embed.evaluate((e) => ({ src: e.dataset.src, sandbox: e.dataset.sandbox }));
    if (f.src !== want.src) out.push(`iframe src ${f.src}`);
    if ((f.sandbox || "").split(" ").filter(Boolean).length !== 4) out.push(`iframe sandbox "${f.sandbox}", expected four tokens`);
    if (!f.title) out.push("iframe has no title");
    return out;
  },

  async tile(ctx, check) {
    const { page } = ctx;
    // in the middle of the window, clear of the sticky header and the phone bar
    await page.evaluate((svc) => document.querySelector(`li.tile[data-svc="${svc}"]`).scrollIntoView({ block: "center", behavior: "instant" }), check.svc);
    await nextFrames(page);
    const r = await page.evaluate((svc) => {
      const li = document.querySelector(`li.tile[data-svc="${svc}"]`);
      const link = li.querySelector("a.tile__link");
      const box = (e) => e.getBoundingClientRect();
      const t = box(li);
      const l = box(link);
      const parts = Object.fromEntries([".tile__name", ".tile__icon"].map((s) => [s, box(li.querySelector(s))]));
      // layout v3: the status shows as a badge on the icon, only when slow or down
      const badge = li.querySelector(".tile__badge");
      const shownBadge = badge && badge.checkVisibility({ visibilityProperty: true }) ? box(badge) : null;
      const inside = (a, b) => a.left >= b.left - 1 && a.right <= b.right + 1 && a.top >= b.top - 1 && a.bottom <= b.bottom + 1;
      const overlap = (a, b) => a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;
      const hit = (r) => {
        const e = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
        return Boolean(e) && link.contains(e);
      };
      return {
        covers: (l.width * l.height) / (t.width * t.height),
        partsInLink: Object.entries(parts).filter(([, p]) => !inside(p, l)).map(([k]) => k),
        hits: { name: hit(parts[".tile__name"]), icon: hit(parts[".tile__icon"]), tile: hit({ left: t.left, top: t.top, width: t.width * 0.5, height: t.height }) },
        markOverName: Boolean(shownBadge) && overlap(shownBadge, parts[".tile__name"]),
      };
    }, check.svc);
    const out = [];
    if (r.covers < 0.8) out.push(`${check.svc}: the link covers ${Math.round(r.covers * 100)} % of the tile`);
    if (r.partsInLink.length) out.push(`${check.svc}: ${r.partsInLink.join(", ")} outside the link`);
    for (const [k, v] of Object.entries(r.hits)) if (!v) out.push(`${check.svc}: a press on the ${k} does not reach the link`);
    if (r.markOverName) out.push(`${check.svc}: the status badge overlaps the name`);
    return out;
  },

  async "external-images"(ctx) {
    const { page } = ctx;
    const out = [];
    for (const y of await scrollStops(page)) {
      await page.evaluate((y) => window.scrollTo(0, y), y);
      await nextFrames(page);
    }
    await page.locator("button.foot__donate").scrollIntoViewIfNeeded();
    await press(ctx, page.locator("button.foot__donate"));
    await popoverOpen(page, "qd-donate");
    await page.waitForTimeout(300);
    const dom = await page.evaluate(() =>
      [...document.querySelectorAll("img[src], link[rel~='icon'][href], link[rel='apple-touch-icon'][href]")]
        .filter((e) => !e.hasAttribute("data-qd-donate-img"))
        .map((e) => e.getAttribute("src") || e.getAttribute("href"))
        .filter((u) => !(u.startsWith("/") && !u.startsWith("//")) && !u.startsWith("data:")),
    );
    if (dom.length) out.push(`image or icon URLs outside the origin: ${dom.join(", ")}`);
    const allowed = new Set([DONATE.qr]);
    const stray = ctx.images.filter((u) => !allowed.has(u));
    if (stray.length) out.push(`image requests that leave the origin: ${stray.join(", ")}`);
    if (!ctx.images.length) out.push("no donate image was requested after the popover opened");
    const bad = [...EXAMPLE.matchAll(/^\s*icon = "([^"]*)"/gm)].map((m) => m[1]).filter((v) => /[:/]/.test(v));
    if (bad.length) out.push(`example config icons that are URLs or paths: ${bad.join(", ")}`);
    await page.keyboard.press("Escape");
    return out;
  },

  async layers(ctx) {
    const { page } = await ctx.isolated();
    await settle(page);
    await page.waitForTimeout(3000);
    const out = [];
    const running = await page.evaluate(animationsNow);
    if (running.length > BUDGETS.animations_idle) out.push(`animations after 3 s at rest: ${running.join("; ")}`);
    const glass = await page.evaluate(glassInView);
    if (glass.length > BUDGETS.glass_per_view) out.push(`glass surfaces at the top: ${glass.join(", ")}`);
    return out;
  },

  async "not-found"(ctx) {
    const out = [];
    const prefix = ctx.lang === "en" ? "/en" : "";
    const get = (p) => ctx.context.request.get(new URL(p, ctx.base).href);
    const r = await get(`${prefix}/no-such-page`);
    const body = await r.text();
    if (r.status() !== 404) out.push(`unknown path: status ${r.status()}`);
    if (!(r.headers()["cache-control"] || "").includes("no-store")) out.push(`unknown path: cache-control "${r.headers()["cache-control"]}"`);
    if (!body.includes('class="nf__h"')) out.push("unknown path: not the designed page");
    if (!body.includes(`<html lang="${ctx.lang}"`)) out.push(`unknown path: page language is not ${ctx.lang}`);
    // the example config reserves no prefix (its commented line shows how)
    const other = await startQdash({
      seed: null,
      configFile: CONTRACT.config,
      edit: (text) => text.replace("# reserved_prefixes", "reserved_prefixes"),
    });
    try {
      const reserved = await ctx.context.request.get(new URL("/other/no-such-page", other.base).href);
      const plain = await reserved.text();
      if (reserved.status() !== 404) out.push(`reserved prefix: status ${reserved.status()}`);
      if (plain.includes("nf__h") || plain.includes("<main")) out.push("reserved prefix: the designed page was sent, expected a plain 404");
    } finally {
      await other.stop();
    }
    const { page } = await ctx.isolated({ path: `${prefix}/no-such-page`, expect404: true });
    const heading = ((await page.locator("h1.nf__h").textContent()) || "").trim();
    const want = ctx.lang === "vi" ? "Không tìm thấy trang" : "Page not found";
    if (heading !== want) out.push(`heading "${heading}", expected "${want}"`);
    const links = await page.locator(".nf__list a").evaluateAll((as) => as.map((a) => a.getAttribute("href")));
    if (links.length < 4) out.push(`only ${links.length} section links`);
    const home = await page.locator("a.btn").first().getAttribute("href");
    if (home !== (ctx.lang === "vi" ? "/" : "/en/")) out.push(`home link ${home}`);
    return out;
  },
};

// ---------------------------------------------------------------- the test

Object.assign(CUSTOM, r2Checks({ press, EXAMPLE }));

for (const p of PAGES) {
  test(`contract ${p.path}`, async ({ browser }, testInfo) => {
    test.setTimeout(300_000);
    const use = testInfo.project.use;
    const width = use.viewport.width;
    // every app answers its check (mock upstream): the chip of A10 gives a
    // count only once every app has had its first check (R2-2 m17); before
    // that it says "checking", which states.spec covers
    const upstream = await startUpstream();
    const appIds = [...EXAMPLE.matchAll(/\[\[apps\]\]\s*\nid = "([^"]+)"/g)].map((m) => m[1]);
    const q = await startQdash({
      seed: CONTRACT.seed,
      configFile: CONTRACT.config,
      env: { QDASH_TEST_CHECKS: appIds.map((id) => `${id}=${upstream.origin}/up`).join(";") },
    });
    const origin = new URL(q.base).origin;
    const contexts = [];
    const ctx = {
      lang: p.lang,
      pathname: p.path,
      width,
      phone: width < 760,
      base: q.base,
      images: [],
    };

    /**
     * A new page on a new context (own storage), the project's viewport.
     * Clock: `clock` installs a fake one at `at`; otherwise the browser's
     * clock is fixed at `at` (NOW; `null` leaves it alone, for a page that
     * must not look old). `theme`, `hint` ("seen"), `effects` ("off") store
     * the choice before the page starts, `reduced` asks for reduced motion,
     * `init` runs in the page first.
     */
    async function open({ clock = false, q: server = q, path: target = p.path, expect404 = false, at = NOW, theme = null, hint = null, effects = null, reduced = false, init = null } = {}) {
      const context = await browser.newContext({
        viewport: use.viewport,
        isMobile: Boolean(use.isMobile),
        hasTouch: Boolean(use.hasTouch),
        deviceScaleFactor: 1,
        locale: "vi-VN",
        timezoneId: "Asia/Ho_Chi_Minh",
        reducedMotion: reduced ? "reduce" : "no-preference",
      });
      contexts.push(context);
      const page = await context.newPage();
      await guardOrigin(page, new URL(server.base).origin);
      await page.addInitScript(
        ({ theme, hint, effects }) => {
          if (theme) localStorage.setItem("qdash:theme", theme);
          if (hint) localStorage.setItem("qdash:hint", hint);
          if (effects) localStorage.setItem("qdash:effects", effects);
        },
        { theme, hint, effects },
      );
      if (init) await page.addInitScript(init);
      if (clock) await page.clock.install({ time: new Date(at ?? NOW) });
      else if (at) await page.clock.setFixedTime(new Date(at));
      const response = await page.goto(new URL(target, server.base).href, { waitUntil: "load" });
      if (!expect404 && !response.ok()) throw new Error(`${target}: status ${response.status()}`);
      return { page, context };
    }

    /** A private server for a row, started once per key and stopped with the cell. */
    const servers = new Map();
    ctx.days = DAYS;
    ctx.server = ({ key, now = NOW, env, seed = CONTRACT.seed }) => {
      if (!servers.has(key)) servers.set(key, startQdash({ seed, configFile: CONTRACT.config, now, env }));
      return servers.get(key);
    };

    try {
      const main = await open();
      ctx.page = main.page;
      ctx.context = main.context;
      main.page.on("request", (r) => {
        if (r.resourceType() === "image" && new URL(r.url()).origin !== origin) ctx.images.push(r.url());
      });
      // The first page's requests before the listener: reload once so image requests are seen.
      await main.page.reload({ waitUntil: "load" });
      await settle(main.page);
      ctx.isolated = (options) => open(options);
      ctx.reset = async () => {
        await main.page.evaluate(() => {
          document.querySelectorAll("[popover]:popover-open").forEach((el) => el.hidePopover());
          history.replaceState(null, "", location.pathname);
          window.scrollTo(0, 0);
        });
        await nextFrames(main.page);
      };

      const rows = {};
      for (const row of CONTRACT.rows.filter((r) => !r.removed && (!ONLY || ONLY.has(r.id)))) {
        const failures = [];
        let checks = 0;
        for (const check of row.checks) {
          if (!applies(check, p.lang, width)) continue;
          checks += 1;
          const t0 = Date.now();
          try {
            const found = check.custom ? await CUSTOM[check.custom](ctx, check) : await runCheck(main.page, check, p.lang);
            failures.push(...found.map((m) => (check.custom ? `[${check.custom}] ${m}` : m)));
          } catch (e) {
            failures.push(`${check.custom ? `[${check.custom}]` : check.sel}: ${String(e.message).split("\n")[0]}`);
          }
          if (check.custom) await ctx.reset().catch(() => {});
          if (ONLY && check.custom) console.log(`${row.id} ${check.custom}${check.kind ? ` ${check.kind}` : ""}: ${Date.now() - t0} ms`);
        }
        rows[row.id] = { ok: failures.length === 0 && checks > 0, checks, failures };
        if (ONLY) console.log(`${row.id} ${rows[row.id].ok ? "ok" : "FAIL"} (${checks})${failures.length ? `\n  ${failures.join("\n  ")}` : ""}`);
      }

      if (!ONLY) {
        saveCell(width, p.lang, { width, lang: p.lang, now: NOW, rows });
        writeIfComplete();
      }
      const failed = Object.entries(rows).filter(([, r]) => !r.ok);
      testInfo.annotations.push({ type: "contract", description: `${Object.keys(rows).length - failed.length} of ${Object.keys(rows).length} rows pass` });
      expect(
        failed.map(([id, r]) => `${id}: ${r.failures.slice(0, 3).join(" | ") || "no check ran"}`),
        `contract rows that fail at ${width} px, ${p.lang}`,
      ).toEqual([]);
    } finally {
      await Promise.all(contexts.map((c) => c.close().catch(() => {})));
      await Promise.all([...servers.values()].map(async (s) => (await s.catch(() => null))?.stop()));
      await q.stop();
      await upstream.close();
    }
  });
}
