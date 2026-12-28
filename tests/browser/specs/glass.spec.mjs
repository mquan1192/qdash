// Glass per view (06-BUDGETS, RQ-07 D2): elements and their ::before,
// ::after and ::backdrop whose computed backdrop-filter is not none, that are
// rendered and intersect the viewport, at most glass_per_view (5; owner,
// 28/12/2026, "Kính nổi": two capsules, the drop of the jump bar, the lens
// over an app and what floats over the page; it was 3),
// at the top, middle and bottom of the page and with every popover (the
// theme menu, the controls sheet, each about box) open. R1-18 adds every
// screen of the page from top to bottom, the same page with seeded data, the
// search dialog, the controls sheet, the donate box and an about box open at
// the middle and bottom positions, and the 404 page.
// R2-13 adds: every fallback of RQ-05 Decision 4 (no backdrop-filter,
// reduced transparency, more contrast, forced colours) draws no lens, keeps
// each glass surface opaque and is screenshotted (shots/glass-fallback-*); a
// keyboard focus ring on each glass surface is drawn and not clipped
// (shots/glass-focus-*).
// 28/12/2026: the cards are painted, see-through and never blurred; the
// capsules and what floats (the popovers, the tooltips; not the palette) blur
// what lies behind them; with "Chữ to", and on a machine that cannot keep up
// (<html data-glass="plain">), nothing is blurred; Chromium bends the edges
// of the real glass (--lens-bend, features/glass.js); a lens sits on the app
// under the mouse or the focus and slides to the next; a popover grows out
// of its button; two slow page turns in a row take the glass away.
// R2-19 walks the states R2 added (lib/r2-states.mjs).

import { expect, test } from "@playwright/test";

import { BUDGETS, NOW, PAGES, THEMES } from "../lib/fixture.mjs";
import { glassInView, scrollStops, visitAll } from "../lib/measure.mjs";
import { R2_STATES, openState, startServers, stopServers } from "../lib/r2-states.mjs";
import { startQdash } from "../lib/seed.mjs";
import { guardOrigin } from "../lib/states.mjs";
import { closePopovers, guard, label, nextFrames, open, openPopover, popoverIds, settle, shot } from "../lib/page.mjs";

async function count(page, where) {
  await nextFrames(page);
  const found = await page.evaluate(glassInView);
  expect(found.length, `glass surfaces at ${where}: ${found.join(", ")}`).toBeLessThanOrEqual(BUDGETS.glass_per_view);
  return found;
}

for (const p of PAGES) {
  for (const theme of THEMES) {
    test(`glass ${label(p, theme)}`, async ({ page }, testInfo) => {
      await guard(page);
      await open(page, p.path, { theme });
      await settle(page);
      const seen = [];
      const height = await page.evaluate(() => document.documentElement.scrollHeight - window.innerHeight);
      for (const [where, y] of [
        ["top", 0],
        ["middle", Math.round(height / 2)],
        ["bottom", height],
      ]) {
        await page.evaluate((y) => window.scrollTo(0, y), y);
        seen.push(`${where}: ${(await count(page, where)).length}`);
      }
      await page.evaluate(() => window.scrollTo(0, 0));
      for (const id of await popoverIds(page)) {
        if (!(await openPopover(page, id))) continue;
        seen.push(`#${id}: ${(await count(page, `#${id} open`)).length}`);
        await closePopovers(page);
      }
      testInfo.annotations.push({ type: "glass", description: seen.join("; ") });
    });
  }
}

// The example config with seeded data: every screen of the page, then the
// overlays that float over the middle and the bottom of it.
let seeded;
test.beforeAll(async () => {
  seeded = await startQdash({ seed: "fresh", configFile: "config/example/qdash.toml" });
});
test.afterAll(async () => {
  await seeded?.stop();
});

for (const p of PAGES) {
  // vi in the light theme, en in the dark one: the page is the same, the glass is not theme-bound.
  for (const theme of THEMES.filter((t) => t === (p.lang === "vi" ? "light" : "dark"))) {
    test(`glass seeded ${label(p, theme)}`, async ({ page }, testInfo) => {
      await guardOrigin(page, new URL(seeded.base).origin);
      await page.addInitScript((theme) => localStorage.setItem("qdash:theme", theme), theme);
      await page.clock.setFixedTime(new Date(NOW));
      await page.goto(new URL(p.path, seeded.base).href, { waitUntil: "load" });
      await settle(page);
      await visitAll(page);
      await settle(page);
      const seen = [];
      const stops = await scrollStops(page);
      for (const y of stops) {
        await page.evaluate((y) => window.scrollTo(0, y), y);
        seen.push(`${y}: ${(await count(page, `scroll ${y}`)).length}`);
      }
      // Overlays at the middle and the bottom of the page.
      const middle = stops[Math.floor(stops.length / 2)];
      for (const [where, y] of [["middle", middle], ["bottom", stops[stops.length - 1]]]) {
        for (const id of ["qd-search", "qd-controls", "qd-donate", "about-today", "about-prices"]) {
          await page.evaluate((y) => window.scrollTo(0, y), y);
          await nextFrames(page);
          if (!(await openPopover(page, id))) continue;
          seen.push(`${where} #${id}: ${(await count(page, `#${id} open at the ${where}`)).length}`);
          await closePopovers(page);
        }
      }
      // The Today details, taller than the closed card.
      await page.evaluate(() => window.scrollTo(0, 0));
      const more = page.locator(".today__more").filter({ visible: true }).first();
      if (await more.count()) {
        await more.click();
        seen.push(`details: ${(await count(page, "Today details open")).length}`);
      }
      testInfo.annotations.push({ type: "glass", description: seen.join("; ") });
    });
  }
}

// The designed 404 page.
for (const p of PAGES) {
  test(`glass 404 ${p.path}`, async ({ page }) => {
    await guard(page);
    const response = await open(page, `${p.path}no-such-page`.replace("//", "/"), { theme: "dark" });
    expect(response.status()).toBe(404);
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("theme"));
    await count(page, "404 top");
  });
}

// ------------------------------------------------------------------ R2-13

/** Runs in the page: the glass surfaces of this width and how each is painted.
 * The Today block is open sky since R2-S3 (no surface), so it is not one. */
function surfaces() {
  const alpha = (c) => {
    const m = (c.match(/[\d.]+/g) || []).map(Number);
    return m.length > 3 ? m[3] : m.length === 3 ? 1 : 0;
  };
  const out = [];
  for (const sel of innerWidth >= 760 ? [".cap--start", ".cap--end", "#qd-search"] : [".jump", "#qd-search"]) {
    const el = document.querySelector(sel);
    if (!el || !el.checkVisibility()) continue;
    const lens = el.querySelector(":scope > .lg__lens");
    const shown = lens && getComputedStyle(lens).display !== "none";
    const own = getComputedStyle(el).backgroundColor;
    const under = shown ? getComputedStyle(lens).backgroundColor : "none";
    // the palette is a pane itself, its lens only the fallback's solid
    const blur = sel === "#qd-search" ? getComputedStyle(el).backdropFilter : shown ? getComputedStyle(lens).backdropFilter : "none";
    out.push({ sel, blur, opaque: alpha(own) === 1 || (shown && alpha(under) === 1), paint: `${own} / lens ${under}` });
  }
  return out;
}

const CARDS = ".card, .door, .sc, .hcol .lz, .pstrip, .today";

/** Runs in the page: each card in view, its fill's alpha and its backdrop filter. */
function cardsInView(selector) {
  const alpha = (c) => {
    const m = (c.match(/[\d.]+/g) || []).map(Number);
    return m.length > 3 ? m[3] : m.length === 3 ? 1 : 0;
  };
  const out = [];
  for (const el of document.querySelectorAll(selector)) {
    if (!el.checkVisibility()) continue;
    const r = el.getBoundingClientRect();
    if (r.bottom <= 0 || r.top >= innerHeight || r.width < 40) continue;
    // from 1000 px the apps card and Shortcut are bare wrappers of group cards
    if (getComputedStyle(el).borderTopWidth === "0px") continue;
    const cs = getComputedStyle(el);
    out.push({ sel: `.${[...el.classList].join(".")}`, alpha: alpha(cs.backgroundColor), blur: cs.backdropFilter, bg: cs.backgroundColor });
  }
  return out;
}

/** Every card of every page, one page after the other. */
async function everyCard(page) {
  const n = await page.evaluate(() => document.querySelectorAll("main > .pg").length);
  const all = [];
  for (let i = 0; i < n; i++) {
    await page.evaluate((i) => document.querySelectorAll("main > .pg")[i].scrollIntoView({ block: "start" }), i);
    await nextFrames(page);
    all.push(...(await page.evaluate(cardsInView, CARDS)));
  }
  await page.evaluate(() => window.scrollTo(0, 0));
  return all;
}

// An engine without backdrop-filter: the stylesheet is served with its
// @supports test rewritten to one that fails (Chromium cannot switch the
// property off). Returns how many tests were rewritten.
async function withoutBackdropFilter(page) {
  const seen = { n: 0 };
  await page.route(/\/assets\/css\/[^/]+\.css$/, async (route) => {
    const response = await route.fetch();
    const re = /\(\s*backdrop-filter\s*:\s*blur\(1px\)\s*\)\s*or\s*\(\s*-webkit-backdrop-filter\s*:\s*blur\(1px\)\s*\)/g;
    const body = (await response.text()).replace(re, () => {
      seen.n++;
      return "(qd-no-such-property: 1)";
    });
    const headers = { ...response.headers() };
    delete headers["content-encoding"];
    delete headers["content-length"];
    await route.fulfill({ response, body, headers });
  });
  return seen;
}

test.describe("R2-13 glass", () => {
  for (const theme of THEMES) {
    test(`the capsules blur what lies behind, the palette is solid, ${theme}`, async ({ page }) => {
      await guard(page);
      await open(page, "/", { theme });
      await settle(page);
      for (const s of await page.evaluate(surfaces)) expect(s.blur, `${s.sel} is frosted`).toContain("blur(");
      expect(await openPopover(page, "qd-search")).toBe(true);
      await page.keyboard.type("t");
      await nextFrames(page, 3);
      const found = await page.evaluate(glassInView);
      expect(found.length, `glass with the palette open: ${found.join(", ")}`).toBeLessThanOrEqual(BUDGETS.glass_per_view);
      expect(found.filter((f) => f.includes("qd-search")), "nothing is blurred behind the field (typing INP)").toEqual([]);
      const palette = (await page.evaluate(surfaces)).find((s) => s.sel === "#qd-search");
      expect(palette.opaque, `the palette is solid: ${palette.paint}`).toBe(true);
    });

    test(`a focus ring on each glass surface is drawn and not clipped, ${theme}`, async ({ page }) => {
      await guard(page);
      await open(page, "/", { theme });
      await settle(page);
      const wide = page.viewportSize().width >= 760;
      const targets = [
        [wide ? ".cap--end" : ".jump", wide ? ".hdr .chip--search" : ".jump a"],
        [".today", ".today .about"],
      ];
      for (const [surface, control] of targets) {
        // keyboard focus, so :focus-visible applies
        await page.locator(control).first().evaluate((el) => {
          el.blur();
        });
        let inside = false;
        for (let i = 0; i < 80 && !inside; i++) {
          await page.keyboard.press("Tab");
          inside = await page.evaluate((sel) => Boolean(document.activeElement?.closest(sel)), surface);
        }
        expect(inside, `Tab reaches a control in ${surface}`).toBe(true);
        const ring = await page.evaluate((sel) => {
          const el = document.activeElement;
          const cs = getComputedStyle(el);
          const r = el.getBoundingClientRect();
          const width = parseFloat(cs.outlineWidth) + Math.max(0, parseFloat(cs.outlineOffset));
          // nothing between the control and the surface clips the ring
          let clipped = null;
          for (let e = el.parentElement; e && e !== document.querySelector(sel).parentElement; e = e.parentElement) {
            const o = getComputedStyle(e);
            if (o.overflowX !== "visible" || o.overflowY !== "visible") {
              const c = e.getBoundingClientRect();
              if (r.left - width < c.left || r.top - width < c.top || r.right + width > c.right || r.bottom + width > c.bottom) clipped = e.className || e.tagName;
            }
          }
          return {
            style: cs.outlineStyle,
            width: parseFloat(cs.outlineWidth),
            inView: r.top - width >= 0 && r.left - width >= 0 && r.right + width <= innerWidth,
            clipped,
          };
        }, surface);
        expect(ring.style, `${surface}: outline style`).not.toBe("none");
        expect(ring.width, `${surface}: outline width`).toBeGreaterThanOrEqual(2);
        expect(ring.clipped, `${surface}: clipped by`).toBeNull();
        expect(ring.inView, `${surface}: ring inside the viewport`).toBe(true);
        await shot(page, `glass-focus-${surface.replace(/\W/g, "")}-${page.viewportSize().width}-${theme}`);
      }
      // the palette's field takes focus when it opens
      expect(await openPopover(page, "qd-search")).toBe(true);
      const field = await page.evaluate(() => {
        const cs = getComputedStyle(document.activeElement);
        return { id: document.activeElement.className, style: cs.outlineStyle, width: parseFloat(cs.outlineWidth) };
      });
      expect(field.id).toContain("srch__q");
      expect(field.style).not.toBe("none");
      expect(field.width).toBeGreaterThanOrEqual(2);
      await shot(page, `glass-focus-palette-${page.viewportSize().width}-${theme}`);
    });
  }

  for (const theme of THEMES) {
    test(`every card is clear glass: see-through, never blurred, ${theme}`, async ({ page }) => {
      await guard(page);
      await open(page, "/", { theme });
      await settle(page);
      const cards = await everyCard(page);
      expect(cards.length, "cards found on the four pages").toBeGreaterThanOrEqual(6);
      for (const c of cards) {
        expect(c.alpha, `${c.sel} see-through: ${c.bg}`).toBeLessThan(1);
        expect(c.alpha, `${c.sel} still carries its text (contrast.spec.mjs holds the text): ${c.bg}`).toBeGreaterThanOrEqual(theme === "light" ? 0.6 : 0.44);
        expect(c.blur, `${c.sel} is painted, not blurred`).toBe("none");
      }
      for (const [key, value] of [
        ["big", "on"],
        ["glass", "plain"],
      ]) {
        await page.evaluate(([key, value]) => (document.documentElement.dataset[key] = value), [key, value]);
        for (const c of await everyCard(page)) expect(c.alpha, `data-${key}="${value}": ${c.sel} is denser`).toBeGreaterThanOrEqual(0.6);
        await page.evaluate((key) => delete document.documentElement.dataset[key], key);
      }
    });
  }

  /** glass.js has run (it loads late). */
  const ready = (page) => page.waitForFunction(() => /\bglass\b/.test(document.documentElement.dataset.qdReady || ""), null, { timeout: 15_000 });
  /** Runs in the page: how far the map of `el`'s bent edge is from its size; null when not bent. */
  const mapOf = (el) => {
    const id = /url\("#(\w+)"\)/.exec(getComputedStyle(el).backdropFilter)?.[1];
    const f = id && document.getElementById(id);
    return f ? [Number(f.getAttribute("width")) - el.offsetWidth, Number(f.getAttribute("height")) - el.offsetHeight] : null;
  };

  test("Chromium bends the edges of the capsules and of what floats, with a map of the pane's own size; no blur and no bend with \"Chữ to\" or plain glass", async ({ page }) => {
    await guard(page);
    await open(page, "/", { theme: "light" });
    await ready(page);
    const wide = page.viewportSize().width >= 760;
    const caps = () => page.locator(".cap > .lg__lens").evaluateAll((all, fn) => all.filter((el) => el.offsetWidth).map(new Function(`return ${fn}`)()), mapOf.toString());
    if (wide) await expect.poll(caps).toEqual([[0, 0], [0, 0]]);
    expect(await openPopover(page, "qd-controls")).toBe(true);
    const pane = page.locator("#qd-controls");
    await expect.poll(() => pane.evaluate(mapOf), "the control panel").toEqual([0, 0]);
    for (const [key, value] of [
      ["big", "on"],
      ["glass", "plain"],
    ]) {
      await page.evaluate(([key, value]) => (document.documentElement.dataset[key] = value), [key, value]);
      await expect.poll(() => pane.evaluate((el) => getComputedStyle(el).backdropFilter), `data-${key}="${value}"`).toBe("none");
      if (wide) expect((await caps()).filter(Boolean), `data-${key}="${value}"`).toEqual([]);
      await page.evaluate((key) => delete document.documentElement.dataset[key], key);
      await expect.poll(() => pane.evaluate(mapOf)).toEqual([0, 0]);
    }
  });

  test("the lens sits on the app under the mouse, slides to the next, goes with the mouse; the focus has it too; none with \"Chữ to\"", async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "a mouse");
    await guard(page);
    await open(page, "/", { theme: "light" });
    await settle(page);
    await ready(page);
    const lens = page.locator(".loupe");
    /** How far the lens' centre is from the logo's, across. */
    const off = (n) =>
      page.evaluate((n) => {
        const [a, b] = [document.querySelector(".loupe"), document.querySelectorAll("main .tile__link .tile__icon")[n]].map((el) => el.getBoundingClientRect());
        return Math.round(Math.abs(a.left + a.width / 2 - b.left - b.width / 2));
      }, n);
    const apps = page.locator("main .tile__link");
    await expect(lens).toBeHidden();
    await apps.nth(0).hover();
    await expect(lens).toBeVisible();
    await expect.poll(() => off(0)).toBeLessThanOrEqual(2);
    await expect.poll(() => lens.evaluate(mapOf)).toEqual([0, 0]);
    await apps.nth(1).hover();
    await expect.poll(() => off(1)).toBeLessThanOrEqual(2);
    // the lens never takes a click, and it does not follow the pointer
    const box = await apps.nth(1).boundingBox();
    await page.mouse.move(box.x + 4, box.y + 4);
    await nextFrames(page, 3);
    expect(await off(1)).toBeLessThanOrEqual(2);
    expect(await page.evaluate(([x, y]) => Boolean(document.elementFromPoint(x, y)?.closest(".tile__link")), [box.x + box.width / 2, box.y + box.height / 2])).toBe(true);
    await count(page, "the lens and the tooltip");
    await page.mouse.move(2, 2);
    await expect(lens).toBeHidden();
    await apps.nth(0).focus();
    await page.keyboard.press("Tab");
    await expect(lens).toBeVisible();
    await page.evaluate(() => (document.documentElement.dataset.big = "on"));
    await expect(lens).toBeHidden();
    await apps.nth(2).hover();
    await nextFrames(page, 3);
    await expect(lens).toBeHidden();
  });

  test("a popover grows out of the button that opened it", async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "a phone has sheets");
    await guard(page);
    await open(page, "/", { theme: "light" });
    await settle(page);
    await ready(page);
    const button = page.locator('.hdr [popovertarget="qd-controls"]').filter({ visible: true }).first();
    const at = await button.boundingBox();
    await button.click();
    const pane = page.locator("#qd-controls");
    await expect
      .poll(() =>
        pane.evaluate((el) => {
          const [x, y] = el.style.transformOrigin.split(" ").map(parseFloat);
          return [Math.round(el.offsetLeft + x), Math.round(el.offsetTop + y)];
        }),
      )
      .toEqual([Math.round(at.x + at.width / 2), Math.round(at.y + at.height / 2)]);
  });

  test("a machine that cannot keep up: painted glass after two slow page turns in a row, not after one", async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "1440", "the pager of a desktop");
    await guard(page);
    await open(page, "/", { theme: "light" });
    await ready(page);
    const turn = async (busy) => {
      await page.evaluate(async (busy) => {
        const root = document.documentElement;
        root.dataset.turning = "";
        for (let i = 0; i < 12; i++) {
          await new Promise(requestAnimationFrame);
          const t = performance.now();
          while (busy && performance.now() - t < 50);
        }
        delete root.dataset.turning;
        await new Promise((done) => setTimeout(done, 0));
      }, busy);
      return page.evaluate(() => document.documentElement.dataset.glass ?? "full");
    };
    expect(await turn(true), "one slow turn").toBe("full");
    expect(await turn(true), "a second in a row").toBe("plain");
    expect((await page.evaluate(glassInView)).filter((f) => !f.includes("cap") && !f.includes("lens")), "no drop is glass any more").toEqual([]);
  });

  test("print: every card is opaque", async ({ page }) => {
    await guard(page);
    await open(page, "/", { theme: "dark" });
    await settle(page);
    await page.emulateMedia({ media: "print" });
    const cards = await everyCard(page);
    expect(cards.length).toBeGreaterThanOrEqual(6);
    for (const c of cards) expect(c.alpha, `${c.sel} opaque in print: ${c.bg}`).toBe(1);
  });

  const FALLBACKS = [
    { name: "no-backdrop-filter", css: true },
    { name: "reduced-transparency", media: [{ name: "prefers-reduced-transparency", value: "reduce" }] },
    { name: "more-contrast", media: [{ name: "prefers-contrast", value: "more" }] },
    { name: "forced-colours", media: [{ name: "forced-colors", value: "active" }] },
  ];
  for (const fb of FALLBACKS) {
    for (const theme of THEMES) {
      test(`fallback ${fb.name}: no lens, every surface opaque, ${theme}`, async ({ page }) => {
        await guard(page);
        const rewrite = fb.css ? await withoutBackdropFilter(page) : null;
        if (fb.media) {
          const cdp = await page.context().newCDPSession(page);
          await cdp.send("Emulation.setEmulatedMedia", { features: fb.media });
        }
        await open(page, "/", { theme });
        await settle(page);
        if (rewrite) expect(rewrite.n, "@supports tests rewritten").toBeGreaterThan(0);
        const width = page.viewportSize().width;
        const check = async (where) => {
          await nextFrames(page);
          expect(await page.evaluate(glassInView), `drawn glass, ${where}`).toEqual([]);
          const list = await page.evaluate(surfaces);
          expect(list.length, `glass surfaces found, ${where}`).toBeGreaterThanOrEqual(where === "palette open" ? 2 : 1);
          for (const s of list) expect(s.opaque, `${s.sel} opaque, ${where}: ${s.paint}`).toBe(true);
        };
        // the cards: opaque under a preference, their clear look without backdrop-filter
        for (const c of await everyCard(page)) {
          if (fb.css) expect(c.alpha, `${c.sel} stays clear glass without backdrop-filter: ${c.bg}`).toBeLessThan(1);
          else expect(c.alpha, `${c.sel} opaque under ${fb.name}: ${c.bg}`).toBe(1);
        }
        await check("top");
        await shot(page, `glass-fallback-${fb.name}-${width}-${theme}`);
        expect(await openPopover(page, "qd-search")).toBe(true);
        await page.keyboard.type("tet");
        await check("palette open");
        await shot(page, `glass-fallback-${fb.name}-${width}-${theme}-palette`);
      });
    }
  }
});

// The states R2 added: the Today card, the other pages, the palette,
// a number mid-roll, the hello bubble and the occasion days.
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
    for (const [lang, theme] of state.theme
      ? [["vi", state.theme]]
      : [
          ["vi", "light"],
          ["en", "dark"],
        ]) {
      test(`glass state ${state.id} ${lang} ${theme}`, async ({ page }) => {
        await openState(page, servers, state, { lang, theme });
        const found = await count(page, `the state ${state.id}`);
        // the cards of the screen: painted, see-through, never blurred
        const cards = await page.evaluate(cardsInView, CARDS);
        for (const c of cards) {
          expect(c.alpha, `${c.sel} see-through: ${c.bg}`).toBeLessThan(1);
          expect(c.blur, `${c.sel} not blurred`).toBe("none");
        }
        if (state.id === "palette") {
          const dialog = await page.evaluate(() => {
            const cs = getComputedStyle(document.getElementById("qd-search"));
            return { filter: cs.backdropFilter, bg: cs.backgroundColor };
          });
          expect(dialog.filter, "nothing is blurred behind the field").toBe("none");
          expect(found.length, "glass surfaces with the palette open").toBeLessThanOrEqual(BUDGETS.glass_per_view);
        }
      });
    }
  }
});
