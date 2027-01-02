// The custom checks of the R2 rows of tests/contract.json (R2-19): the sky by
// the real time, the seasonal touches, the shooting star, the glass, the
// layers that stop, the Today card, the markets page, the
// section bands, the number roll, the command palette, the mascot's tooltip,
// idle mode and the effects switch through the palette. contract.spec.mjs
// merges them into its CUSTOM table; each returns the failures of the row's
// check (an empty array: passed).
//
// What the checks read: the page, the Fluent files (lib/fluent.mjs) and the
// example config (config/example/qdash.toml). The wording of the page is
// never typed here, so R2-18's rewording of the hints, greetings and palette
// lines cannot break them.

import { BUDGETS } from "./fixture.mjs";
import { fluent } from "./fluent.mjs";
import { glassInView } from "./measure.mjs";
import { nextFrames } from "./page.mjs";
import { OCCASIONS, pageIn, rainSeed, ready, rollIn } from "./r2-states.mjs";

/** The instant of the rain test: June, a Tuesday evening in Ho Chi Minh City. */
const RAIN_AT = "2027-06-15T13:00:00Z";

/** Runs in the page: each card in view, its fill's alpha and its backdrop filter. */
function cardsInView(selector) {
  const alpha = (c) => {
    const m = (c.match(/[\d.]+/g) || []).map(Number);
    return m.length > 3 ? m[3] : m.length === 3 ? 1 : 0;
  };
  return Array.from(document.querySelectorAll(selector))
    .filter((el) => {
      const r = el.getBoundingClientRect();
      // a card has an edge; from 1000 px .door and .sc only wrap the group cards
      return el.checkVisibility() && r.bottom > 0 && r.top < innerHeight && r.width >= 40 && getComputedStyle(el).borderTopWidth !== "0px";
    })
    .map((el) => {
      const cs = getComputedStyle(el);
      return { sel: `.${[...el.classList].join(".")}`, alpha: alpha(cs.backgroundColor), blur: cs.backdropFilter };
    });
}

/** Runs in the page: what the Today block paints of its own. */
function todayPaint() {
  const m = (document.querySelector(".today") && getComputedStyle(document.querySelector(".today")).backgroundColor.match(/[\d.]+/g)) || [];
  const cs = getComputedStyle(document.querySelector(".today"));
  const nums = m.map(Number);
  return {
    alpha: nums.length > 3 ? nums[3] : nums.length === 3 ? 1 : 0,
    image: cs.backgroundImage,
    blur: cs.backdropFilter,
    shadow: cs.boxShadow,
    border: cs.borderTopWidth,
  };
}

/** Rows of the palette on screen: group word, name, selection. */
const paletteRows = (page) =>
  page.evaluate(() =>
    Array.from(document.querySelectorAll('#qd-pal [role="option"]'), (o) => ({
      group: document.getElementById(o.closest('[role="group"]').getAttribute("aria-labelledby"))?.textContent,
      name: o.querySelector("b")?.textContent,
      selected: o.getAttribute("aria-selected") === "true",
    })),
  );

async function openPalette(page) {
  await page.keyboard.press("Control+k");
  await page.waitForFunction(() => document.getElementById("qd-search").matches(":popover-open"));
  await ready(page, "palette");
}

async function typeInPalette(page, q) {
  const input = page.locator("#qd-search input[type=search]");
  await input.fill("");
  await input.pressSequentially(q);
  await page.waitForFunction(() => document.querySelector('#qd-pal [role="option"]') !== null);
}

/** The names of the commands the control sheet offers, as the palette builds them. */
const sheetCommands = (page) =>
  page.evaluate(() => {
    const sheet = document.getElementById("qd-controls");
    const own = (b) => b.querySelector(".row__t")?.firstChild?.textContent;
    return [
      ...Array.from(sheet.querySelectorAll("[data-theme-set]"), (b) => b.textContent),
      ...Array.from(sheet.querySelectorAll('[data-qd="effects"], [data-qd="mascot"], .sheet__acts .row--act:not([data-act="search"])'), own),
    ]
      .map((t) => String(t ?? "").trim())
      .filter(Boolean);
  });

export function r2Checks(h) {
  const { press, EXAMPLE } = h;
  const greeting = (lang) => {
    const m = /greeting = \{ vi = "([^"]+)", en = "([^"]+)" \}/.exec(EXAMPLE);
    return m?.[lang === "vi" ? 1 : 2];
  };

  return {
    // ------------------------------------------------------------ E1 sky
    /** The sky follows the time: slot, theme of Auto, drawing, no disc, theme colour, at five instants of the day. */
    async "sky-slots"(ctx) {
      const html = await (await fetch(new URL(ctx.pathname, ctx.base))).text();
      const num = (n) => Number(new RegExp(`data-${n}="(\\d+)"`).exec(html)[1]);
      const rise = num("sunrise");
      const set = num("sunset");
      const SLOTS = [
        ["dawn", rise + 600, "light"],
        ["day", rise + 5 * 3600, "light"],
        ["golden", set - 1800, "light"],
        ["dusk", set + 900, "dark"],
        ["night", set + 3 * 3600, "dark"],
      ];
      const out = [];
      for (const [slot, t, theme] of SLOTS) {
        const at = new Date(t * 1000).toISOString();
        const q = await ctx.server({ key: `sky-${slot}`, now: at });
        const { page } = await ctx.isolated({ q, at });
        await ready(page, "theme");
        const got = await page.evaluate(() => ({
          sky: document.documentElement.dataset.sky,
          theme: document.documentElement.dataset.theme,
          drawn: Array.from(document.querySelectorAll(".scene > .scene__art"))
            .filter((el) => getComputedStyle(el).display !== "none")
            .map((el) => (el.classList.contains("scene__art--night") ? "night" : "day")),
          discs: Array.from(document.querySelectorAll(".scene :is(circle, ellipse)"), (el) => el.getBoundingClientRect()).filter((r) => r.width > 14 && r.top < innerHeight / 2).length,
          color: document.querySelector('meta[name="theme-color"]').content,
        }));
        const kind = theme === "light" ? "day" : "night";
        if (got.sky !== slot) out.push(`${slot}: data-sky is "${got.sky}"`);
        if (got.theme !== theme) out.push(`${slot}: Auto gives "${got.theme}", expected "${theme}"`);
        if (!got.drawn.length || got.drawn.some((d) => d !== kind)) out.push(`${slot}: the sky draws ${JSON.stringify(got.drawn)}, expected ${kind}`);
        // owner, 20/12/2026: no sun or moon on the sky (the moon of the day is on the Today card)
        if (got.discs) out.push(`${slot}: ${got.discs} sun or moon shapes on the sky`);
        if (!/^#[0-9a-f]{6}$/i.test(got.color)) out.push(`${slot}: theme-color "${got.color}"`);
      }
      return out;
    },

    // ------------------------------------------------------------ E2 touches
    /** An occasion day: decoration, outfit, greeting, the effect once; or the rain look. */
    async "seasonal-touch"(ctx, check) {
      const out = [];
      if (check.kind === "rain") {
        const q = await ctx.server({ key: "rain", now: RAIN_AT, seed: rainSeed(RAIN_AT) });
        const { page } = await ctx.isolated({ q, at: null, theme: "light", hint: "seen" });
        await ready(page, "scene");
        const got = await page.evaluate(() => ({
          occasion: document.documentElement.dataset.occasion,
          fx: document.documentElement.dataset.fx ?? null,
          outfit: document.querySelector(".mascot")?.dataset.outfit,
          layer: document.querySelectorAll(".deco--rain").length,
          effect: document.querySelectorAll(".scene__fx").length,
        }));
        if (got.occasion !== "rain") out.push(`data-occasion is "${got.occasion}", expected rain`);
        if (got.fx !== null) out.push(`the rain look has an effect "${got.fx}"`);
        if (got.outfit !== "non-la") out.push(`the mascot wears "${got.outfit}", expected non-la`);
        if (got.layer !== 1) out.push(`${got.layer} rain layers`);
        if (got.effect) out.push("an effect layer on a rain day");
        return out;
      }
      const o = OCCASIONS[check.kind];
      const q = await ctx.server({ key: check.kind, now: ctx.days[check.kind] });
      const { page } = await ctx.isolated({ q, at: null, theme: o.theme, hint: "seen" });
      await ready(page, "scene", "mascot");
      const got = await page.evaluate(() => ({
        occasion: document.documentElement.dataset.occasion,
        fx: document.documentElement.dataset.fx,
        today: document.documentElement.dataset.today,
        deco: Array.from(document.querySelectorAll(".deco"), (d) => d.className),
        pieces: document.querySelectorAll(".deco > svg").length,
        outfit: document.querySelector(".mascot")?.dataset.outfit,
        greet: document.querySelector(".mascot")?.dataset.greeting ?? null,
        ring: Boolean(document.querySelector("#trungthu-ring")),
      }));
      if (got.occasion !== o.occasion) out.push(`data-occasion "${got.occasion}", expected ${o.occasion}`);
      if (got.fx !== o.fx) out.push(`data-fx "${got.fx}", expected ${o.fx}`);
      if (JSON.stringify(got.deco) !== JSON.stringify([`deco deco--${o.deco}`])) out.push(`decoration ${JSON.stringify(got.deco)}, expected deco--${o.deco}`);
      if (got.pieces < 3) out.push(`the decoration has ${got.pieces} pieces, expected the garland, the corner and its mirror`);
      if (got.outfit !== o.outfit) out.push(`the mascot wears "${got.outfit}", expected ${o.outfit}`);
      if (o.greeting) {
        if (got.greet !== greeting(ctx.lang)) out.push(`greeting "${got.greet}", expected "${greeting(ctx.lang)}"`);
        const shown = await page.locator(".mhint__greet").textContent();
        if (shown.trim() !== greeting(ctx.lang)) out.push(`the bubble says "${shown.trim()}"`);
      }
      if (check.kind === "trung-thu" && !got.ring) out.push("no ring on the Trung thu moon");
      // the effect plays once, ends within three seconds and leaves nothing
      await page.waitForFunction(
        ({ today, occasion }) => localStorage.getItem("qdash:fx") === `${today}:${occasion}`,
        { today: got.today, occasion: o.occasion },
        { timeout: 12_000, polling: 100 },
      ).catch(() => out.push("the occasion effect did not play"));
      // (the Christmas snow falls on: one canvas stays, owner 22/12/2026)
      if (o.lasts) {
        await page.waitForTimeout(4000);
        if ((await page.locator(".scene__fx > canvas[data-lasts]").count()) !== 1) out.push("the snow does not fall on");
      } else {
        await page.waitForFunction(() => document.querySelector(".scene__fx")?.childElementCount === 0, null, { timeout: 6000, polling: 100 }).catch(() => out.push("the effect layer is not empty after the effect"));
      }
      const left = await page.evaluate(() => document.getAnimations().length);
      if (left) out.push(`${left} animations left after the effect`);
      return out;
    },

    // ------------------------------------------------------------ E3 star
    /** The shooting star flies in the night sky (test hook), once, and leaves nothing; not by day, not with effects off. */
    async "shooting-star"(ctx) {
      const out = [];
      const q = await ctx.server({ key: "star", env: { QDASH_TEST_LIFE: "star@2" } });
      const where = ctx.phone ? ctx.pathname : `${ctx.pathname}#news`;
      const watch = () => {
        window.__life = [];
        window.__most = 0;
        document.addEventListener("qd:life", (e) => window.__life.push(e.detail));
        document.addEventListener("readystatechange", () => {
          if (document.readyState !== "interactive") return;
          const life = document.querySelector(".scene__life");
          new MutationObserver(() => {
            window.__most = Math.max(window.__most, life.childElementCount);
          }).observe(life, { childList: true });
        });
      };
      const decided = (page) => page.waitForFunction(() => window.__life.length > 0, null, { timeout: 15_000 });
      for (const [name, opts] of [
        ["at night", { theme: "dark", hint: "seen" }],
        ["by day", { theme: "light", hint: "seen" }],
        ["effects off", { theme: "dark", hint: "seen", effects: "off" }],
      ]) {
        const { page } = await ctx.isolated({ q, path: where, init: watch, ...opts });
        await decided(page);
        const log = await page.evaluate(() => window.__life);
        const played = log.filter((d) => d.actor === "star" && d.played).length;
        if (name === "at night") {
          // a phone has no open sky since R2-25f m5: the decision is "covered"
          const covered = ctx.phone && log.some((d) => d.actor === "star" && !d.played && d.why === "covered");
          if (played !== 1 && !covered) out.push(`${name}: ${JSON.stringify(log)}, expected the star played once`);
          await page.waitForFunction(() => document.querySelectorAll(".scene__life > *").length === 0 && document.getAnimations().length === 0, null, { timeout: 8000 }).catch(() => out.push(`${name}: the star left a node or an animation`));
          const most = await page.evaluate(() => window.__most);
          if (most > 1 || (most !== 1 && !covered)) out.push(`${name}: ${most} boxes at once, expected 1`);
        } else if (played) {
          out.push(`${name}: the star played`);
        }
      }
      return out;
    },

    // ------------------------------------------------------------ E4 glass
    /** Frosted header capsules or bar, painted see-through cards, a solid palette with a rim, the glass budget at every stop and with the palette open (owner, 28/12/2026). */
    async glass(ctx) {
      const out = [];
      const { page } = await ctx.isolated({ theme: "light" });
      await ready(page, "search");
      const bar = await page.evaluate(() => {
        const el = document.querySelector(innerWidth >= 760 ? ".cap--start" : ".jump");
        const lens = el.querySelector(":scope > .lg__lens");
        return { blur: getComputedStyle(lens).backdropFilter, rim: getComputedStyle(lens).boxShadow };
      });
      if (bar.blur === "none") out.push("the header or bar is not frosted");
      const pages = await page.evaluate(() => document.querySelectorAll("main > .pg").length);
      let cards = 0;
      for (let i = 0; i < pages; i++) {
        await page.evaluate((i) => document.querySelectorAll("main > .pg")[i].scrollIntoView({ block: "start", behavior: "instant" }), i);
        await nextFrames(page, 3);
        const found = await page.evaluate(cardsInView, ".card, .door, .sc, .hcol .lz, .pstrip");
        for (const c of found) {
          cards++;
          if (!(c.alpha < 1 && c.alpha >= 0.6)) out.push(`${c.sel}: fill alpha ${c.alpha}, expected clear glass (0.6 up to 1 in the light theme; owner, 28/12/2026)`);
          if (c.blur !== "none") out.push(`${c.sel}: blurred (${c.blur})`);
        }
        const glass = await page.evaluate(glassInView);
        if (glass.length > BUDGETS.glass_per_view) out.push(`page ${i + 1}: ${glass.length} glass surfaces (${glass.join(", ")})`);
      }
      if (cards < 6) out.push(`only ${cards} cards seen on the ${pages} pages`);
      await page.evaluate(() => window.scrollTo(0, 0));
      // the palette: a solid tint with a rim, nothing blurred behind the field
      await openPalette(page);
      await typeInPalette(page, "t");
      const lens = await page.evaluate(() => {
        const el = document.querySelector("#qd-search");
        const cs = getComputedStyle(el);
        return { blur: cs.backdropFilter, color: cs.backgroundColor, rim: cs.boxShadow, inner: getComputedStyle(el.querySelector(":scope > .lg__lens")).backdropFilter };
      });
      if (lens.blur !== "none") out.push(`the palette is blurred (${lens.blur})`);
      if (!/^rgb\(/.test(lens.color)) out.push(`the palette tint is not solid (${lens.color})`);
      if (lens.inner !== "none") out.push(`the palette is two panes (${lens.inner})`);
      if (lens.rim === "none") out.push("the palette has no rim light");
      const open = await page.evaluate(glassInView);
      if (open.length > BUDGETS.glass_per_view) out.push(`with the palette open: ${open.length} surfaces (${open.join(", ")})`);
      return out;
    },

    // ------------------------------------------------------------ E5 stop
    /** Under effects off and reduced motion nothing runs on an occasion day: no animation, no actor, no effect; the effect stays due. */
    async quiet(ctx) {
      const out = [];
      const q = await ctx.server({ key: "tet", now: ctx.days.tet });
      const modes = [
        ["effects off", { effects: "off" }, "off"],
        ["reduced motion", { reduced: true }, "reduced"],
      ];
      const pages = [];
      for (const [name, opts, motion] of modes) {
        pages.push({ name, motion, ...(await ctx.isolated({ q, at: null, theme: "light", hint: "seen", ...opts })) });
      }
      // the effect would start about two seconds after load
      await Promise.all(pages.map((p) => ready(p.page, "scene", "mascot")));
      await pages[0].page.waitForTimeout(3500);
      for (const { name, motion, page } of pages) {
        const facts = await page.evaluate(() => ({
          motion: document.documentElement.dataset.motion,
          animations: document.getAnimations().length,
          actors: document.querySelectorAll(".scene__life > *").length,
          fx: document.querySelector(".scene__fx")?.childElementCount ?? 0,
          due: localStorage.getItem("qdash:fx"),
          outfit: document.querySelector(".mascot")?.dataset.outfit,
          deco: document.querySelectorAll(".deco").length,
        }));
        if (facts.motion !== motion) out.push(`${name}: data-motion "${facts.motion}", expected ${motion}`);
        if (facts.animations) out.push(`${name}: ${facts.animations} animations running`);
        if (facts.actors || facts.fx) out.push(`${name}: ${facts.actors} actors, ${facts.fx} effect nodes`);
        if (facts.due !== null) out.push(`${name}: the effect counts as played (${facts.due})`);
        // the still touches stay: decoration and outfit hold no motion
        if (!facts.outfit || facts.deco !== 1) out.push(`${name}: the still decoration or outfit is gone`);
      }
      return out;
    },

    // ------------------------------------------------------------ A5, A6, A12, A13
    /** The effects switch through the palette: the same command as the sheet's row, both ways. */
    async "effects-palette"(ctx) {
      const out = [];
      const { page } = await ctx.isolated();
      await ready(page, "effects", "search");
      const label = (await page.evaluate(() => document.querySelector('#qd-controls [data-qd="effects"] .row__t').firstChild.textContent)).trim();
      const commands = fluent(ctx.lang, "search-group-commands");
      for (const want of ["off", "full"]) {
        await openPalette(page);
        await typeInPalette(page, label);
        const hit = (await paletteRows(page)).find((r) => r.group === commands && r.name?.trim() === label);
        if (!hit) {
          out.push(`no "${label}" in the ${commands} group`);
          break;
        }
        await page.locator('#qd-pal [role="option"]').filter({ hasText: label }).first().click();
        await page.waitForFunction((want) => document.documentElement.dataset.motion === want, want, { timeout: 3000 }).catch(() => out.push(`after the command data-motion is not "${want}"`));
        const pressed = await page.locator('[data-qd="effects"]').getAttribute("aria-pressed");
        if (pressed !== (want === "off" ? "false" : "true")) out.push(`the sheet's switch says aria-pressed="${pressed}" after "${want}"`);
      }
      return out;
    },

    /** Idle mode: after the idle minutes motion stops, the page dims, nothing flies, polling pauses; any key wakes it. */
    async "idle-wake"(ctx) {
      const out = [];
      const { page } = await ctx.isolated({ clock: true });
      for (let i = 0; i < 100; i++) {
        const have = await page.evaluate(() => (document.documentElement.dataset.qdReady || "").split(" "));
        if (have.includes("idle") && have.includes("status")) break;
        await page.clock.runFor(200);
      }
      const minutes = Number(await page.locator("html").getAttribute("data-idle-min"));
      await page.clock.fastForward(`${String(minutes).padStart(2, "0")}:05`);
      await page.clock.runFor(1000);
      const idle = await page.evaluate(() => ({
        idle: document.documentElement.hasAttribute("data-idle"),
        motion: document.documentElement.dataset.motion,
        dim: getComputedStyle(document.body, "::after").backgroundColor,
        actors: document.querySelectorAll(".scene__life > *").length,
        animations: document.getAnimations().length,
      }));
      if (!idle.idle) out.push(`no data-idle after ${minutes} minutes`);
      if (idle.motion !== "off") out.push(`data-motion "${idle.motion}" while idle`);
      if (!/rgba\(0, 0, 0, 0\.\d+\)/.test(idle.dim)) out.push(`the page is not dimmed (${idle.dim})`);
      if (idle.actors || idle.animations) out.push(`while idle: ${idle.actors} actors, ${idle.animations} animations`);
      const api = [];
      page.on("request", (r) => {
        if (new URL(r.url()).pathname.startsWith("/api/")) api.push(r.url());
      });
      await page.clock.runFor(10 * 60 * 1000);
      if (api.length) out.push(`${api.length} /api/* reads while idle`);
      await page.keyboard.press("Shift");
      await page.waitForFunction(() => !document.documentElement.hasAttribute("data-idle"), null, { timeout: 3000 }).catch(() => out.push("a key does not wake the page"));
      const motion = await page.locator("html").getAttribute("data-motion");
      if (motion !== "full") out.push(`after the wake data-motion is "${motion}"`);
      return out;
    },

    /** Every command of the control sheet is a row of the palette, in the group "Commands". */
    async "palette-commands"(ctx) {
      const out = [];
      const { page } = await ctx.isolated();
      await ready(page, "search");
      const names = await sheetCommands(page);
      if (names.length < 7) out.push(`only ${names.length} commands on the sheet: ${names.join(", ")}`);
      const commands = fluent(ctx.lang, "search-group-commands");
      await openPalette(page);
      for (const name of names) {
        await typeInPalette(page, name);
        const rows = await paletteRows(page);
        if (!rows.some((r) => r.group === commands && r.name?.trim() === name)) out.push(`"${name}" is not in the ${commands} group (${rows.map((r) => `${r.group}: ${r.name}`).join("; ")})`);
      }
      return out;
    },

    /** The mascot's tooltip (owner, 20/12/2026): closed on a first visit; a tap opens it with the day's greeting and the year's hello; its close by keyboard; Escape closes it too. */
    async "mascot-hello"(ctx) {
      const out = [];
      const { page } = await ctx.isolated();
      await ready(page, "mascot");
      const hint = page.locator(".mhint");
      await page.waitForTimeout(600);
      if (await hint.isVisible()) out.push("the tooltip opens by itself on an ordinary day");
      const mascot = page.locator(".mascot");
      if ((await mascot.getAttribute("aria-label")) !== fluent(ctx.lang, "mascot-open")) out.push(`the mascot is named "${await mascot.getAttribute("aria-label")}"`);
      await press(ctx, page.locator(".mascot #body"));
      await hint.waitFor({ state: "visible", timeout: 3000 }).catch(() => out.push("a tap on the animal does not open the tooltip"));
      if (out.length) return out;
      if ((await mascot.getAttribute("aria-expanded")) !== "true") out.push("the open tooltip leaves aria-expanded false");
      const day = (await page.locator(".mhint__day").textContent())?.trim();
      if (!day) out.push("the tooltip has no greeting of the day");
      const art = await mascot.getAttribute("data-art");
      const hi = await page.locator(".mhint__hi").evaluate((el) => Array.from(el.childNodes).filter((n) => n.nodeType === 3).map((n) => n.textContent).join("").trim());
      const want = fluent(ctx.lang, `mascot-hi-${art.replace("mascot-", "")}`);
      if (hi !== want) out.push(`the tooltip says "${hi}", expected "${want}"`);
      const close = page.locator(".mhint__x");
      const label = await close.getAttribute("aria-label");
      if (label !== fluent(ctx.lang, "mascot-hint-close")) out.push(`the close button is named "${label}"`);
      await close.focus();
      await page.keyboard.press("Enter");
      await hint.waitFor({ state: "hidden", timeout: 3000 }).catch(() => out.push("Enter on the close button leaves the tooltip open"));
      await mascot.focus();
      await page.keyboard.press("Enter");
      await hint.waitFor({ state: "visible", timeout: 3000 }).catch(() => out.push("Enter on the mascot does not open the tooltip"));
      await page.keyboard.press("Escape");
      await hint.waitFor({ state: "hidden", timeout: 3000 }).catch(() => out.push("Escape leaves the tooltip open"));
      return out;
    },

    // ------------------------------------------------------------ F rows
    /** The Today card (owner, 20/12/2026): clear glass of the cards' family, no blur, no heading or greeting; the mascot in its top right corner; the moon beside the date. */
    async "today-card"(ctx) {
      const out = [];
      const { page } = await ctx.isolated({ hint: "seen" });
      await ready(page, "mascot");
      await nextFrames(page, 3);
      const t = await page.evaluate(todayPaint);
      const c = await page.evaluate(() => {
        const card = [...document.querySelectorAll("main :is(.card, .door, .hcol .lz):not(.today)")].find((el) => getComputedStyle(el).borderTopWidth !== "0px");
        const cs = getComputedStyle(card);
        return { bg: cs.backgroundColor, border: cs.borderTopWidth };
      });
      const today = await page.evaluate(() => getComputedStyle(document.querySelector(".today")).backgroundColor);
      if (!(t.alpha > 0 && t.alpha < 1)) out.push(`the Today card is not clear glass (fill alpha ${t.alpha})`);
      if (today !== c.bg) out.push(`the Today card's fill ${today} is not the cards' ${c.bg}`);
      if (t.blur !== "none") out.push(`the Today card blurs what lies behind it (${t.blur})`);
      if (t.border !== c.border) out.push(`the Today card's edge ${t.border} is not the cards' ${c.border}`);
      const g = await page.evaluate(() => {
        const box = (el) => el && el.getBoundingClientRect();
        const card = box(document.querySelector(".today"));
        const m = box(document.querySelector(".today > .mascot"));
        const moon = [...document.querySelectorAll(".today .tmoon")].find((el) => el.checkVisibility());
        const date = moon && box(moon.previousElementSibling || moon.nextElementSibling);
        return {
          heading: document.querySelectorAll(".today h2, .today .eyebrow, .today__greet").length,
          card: card && [card.left, card.top, card.right, card.bottom],
          mascot: m && [m.left, m.top, m.right, m.bottom],
          moon: moon && box(moon).height,
          beside: Boolean(moon && date && Math.abs(box(moon).top + box(moon).height / 2 - (date.top + date.height / 2)) < 8),
        };
      });
      if (g.heading) out.push(`the Today card still has a heading or greeting (${g.heading})`);
      if (!g.mascot) out.push("no mascot in the Today card");
      else {
        const [l, tp, r] = g.card;
        if (!(g.mascot[2] <= r && g.mascot[2] >= r - 24 && g.mascot[1] >= tp && g.mascot[1] <= tp + 24 && g.mascot[0] > (l + r) / 2)) out.push(`the mascot ${g.mascot} is not in the card's top right corner ${g.card}`);
      }
      if (!g.moon) out.push("no moon on the Today card");
      else if (!g.beside) out.push("the moon is not beside the date");
      return out;
    },

    /** The markets page: two columns from 900 px (the prices over Đu đỉnh left, the ticker right; owner 02/01/2027, the other way round before), one column below, the ticker frame at least 420 px (four symbols under the chart). */
    async "markets-grid"(ctx) {
      const out = [];
      const { page } = ctx;
      await pageIn(page, "markets");
      const g = await page.evaluate(() => {
        const grid = document.querySelector(".pg__grid--markets");
        const box = (sel) => {
          const r = document.querySelector(sel).getBoundingClientRect();
          return { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) };
        };
        return { cols: getComputedStyle(grid).gridTemplateColumns.split(" ").length, ddc: box(".pg__grid--markets > .ddc"), prices: box(".pg__grid--markets > .prices"), ticker: box(".pg__grid--markets > .ticker"), frame: box('.embed[data-size="ticker"]') };
      });
      const wide = ctx.width >= 900;
      if (g.cols !== (wide ? 2 : 1)) out.push(`${g.cols} columns at ${ctx.width} px, expected ${wide ? 2 : 1}`);
      if (g.frame.h < 420) out.push(`the ticker frame is ${g.frame.h} px high, expected at least 420`);
      if (wide) {
        if (g.ticker.x <= g.ddc.x + g.ddc.w - 1) out.push("the ticker is not in the right column");
        if (g.prices.x !== g.ddc.x || g.ddc.y <= g.prices.y) out.push("the Đu đỉnh card does not sit under the prices card");
        if (g.ticker.y > g.prices.y + 2) out.push("the ticker does not start at the top of its column");
      } else if (!(g.prices.y < g.ddc.y && g.ddc.y < g.ticker.y)) {
        out.push(`the order on a phone is not prices, Đu đỉnh, ticker (y ${g.prices.y}, ${g.ddc.y}, ${g.ticker.y})`);
      }
      return out;
    },

    /**
     * The title of each lower page (owner change 21/12/2026, style A): text
     * only, no frame and no drawing, bold 32 px (24 px on a phone) with a
     * halo, a 28 px bar under it, a toggle of at least 40 px. Replaces the
     * check of the old tinted band.
     */
    async bands(ctx) {
      const out = [];
      const { page } = ctx;
      for (const id of ["calendar", "markets", "news"]) {
        await pageIn(page, id);
        const b = await page.evaluate((id) => {
          const sec = document.getElementById(id);
          const head = sec.querySelector(".group__head");
          const h2 = head.querySelector("h2");
          const cs = getComputedStyle(head);
          const hs = getComputedStyle(h2);
          const bar = getComputedStyle(head, "::after");
          return {
            image: cs.backgroundImage,
            fill: cs.backgroundColor,
            frame: cs.boxShadow,
            radius: cs.borderTopLeftRadius,
            art: head.querySelector(".group__rule") !== null,
            size: parseFloat(hs.fontSize),
            weight: Number(hs.fontWeight),
            shadow: hs.textShadow,
            bar: [bar.width, bar.height, bar.content],
            wide: innerWidth >= 760,
            folds: innerWidth < 1000,
            title: h2.textContent.trim(),
            heading: document.getElementById(`${id}-h`)?.textContent.trim(),
            toggle: head.querySelector(".group__toggle")?.getBoundingClientRect().height ?? 0,
          };
        }, id);
        if (b.image !== "none" || b.fill !== "rgba(0, 0, 0, 0)") out.push(`#${id}: the title has a background (${b.image} ${b.fill})`);
        if (b.frame !== "none") out.push(`#${id}: the title has a frame (${b.frame})`);
        if (b.art) out.push(`#${id}: the drawing on the right is still there`);
        if (b.size !== (b.wide ? 32 : 24)) out.push(`#${id}: title ${b.size} px, expected ${b.wide ? 32 : 24}`);
        if (b.weight < 700) out.push(`#${id}: title weight ${b.weight}, expected bold`);
        if (b.shadow === "none") out.push(`#${id}: the title has no halo`);
        if (b.bar[0] !== "28px" || b.bar[1] !== "3px") out.push(`#${id}: the bar is ${b.bar[0]} x ${b.bar[1]}, expected 28 x 3`);
        if (!b.title || b.title !== b.heading) out.push(`#${id}: the title "${b.title}"`);
        // from 1000 px a page has its title only (A15, owner change 30/12/2026)
        if (!b.folds && b.toggle) out.push(`#${id}: a toggle on a desktop`);
        if (b.folds && b.toggle < 40) out.push(`#${id}: the toggle is ${b.toggle} px high, expected at least 40`);
      }
      return out;
    },

    /** A new price: the digits roll in transform only, the text is the new value, the rolling boxes are hidden from readers, nothing is left. */
    async "number-roll"(ctx) {
      const out = [];
      const { page } = await ctx.isolated();
      const { after, strip } = await rollIn(page);
      const got = await page.evaluate((sel) => {
        const el = document.querySelector(sel);
        const layer = el.querySelector(".roll");
        return {
          text: el.textContent,
          hidden: layer?.getAttribute("aria-hidden"),
          layerText: layer?.textContent,
          props: [...new Set(el.getAnimations({ subtree: true }).flatMap((a) => a.effect.getKeyframes().flatMap((k) => Object.keys(k).filter((p) => !["offset", "easing", "composite", "computedOffset"].includes(p)))))],
        };
      }, strip);
      if (got.text !== after) out.push(`the text is "${got.text}", expected "${after}"`);
      if (got.hidden !== "true" || got.layerText !== "") out.push(`the rolling boxes are not hidden from readers (aria-hidden ${got.hidden}, text "${got.layerText}")`);
      if (JSON.stringify(got.props) !== JSON.stringify(["transform"])) out.push(`the roll animates ${JSON.stringify(got.props)}, expected transform only`);
      await page.evaluate((sel) => document.querySelector(sel).getAnimations({ subtree: true }).forEach((a) => a.play()), strip);
      await page.waitForFunction((sel) => !document.querySelector(`${sel} .roll`) && document.querySelector(sel).getAnimations({ subtree: true }).length === 0, strip, { timeout: 3000 }).catch(() => out.push("the roll leaves its boxes or animations"));
      return out;
    },

    /** The palette's roles and keys: a combobox over a listbox of labelled groups, Google last, Escape gives focus back. */
    async "palette-roles"(ctx) {
      const out = [];
      const { page } = await ctx.isolated();
      await ready(page, "search");
      const opener = page.locator('[popovertarget="qd-search"]:not([popovertargetaction="hide"])').filter({ visible: true }).first();
      await press(ctx, opener);
      await page.waitForFunction(() => document.getElementById("qd-search").matches(":popover-open"));
      await ready(page, "palette");
      const input = page.locator("#qd-search input[type=search]");
      if ((await input.getAttribute("role")) !== "combobox") out.push("the field is not a combobox");
      await typeInPalette(page, "t");
      const roles = await page.evaluate(() => ({
        expanded: document.querySelector("#qd-search input").getAttribute("aria-expanded"),
        list: document.querySelector("#qd-pal [role=listbox]") ? "listbox" : document.getElementById("qd-pal").getAttribute("role"),
        groups: Array.from(document.querySelectorAll('#qd-pal [role="group"]'), (g) => document.getElementById(g.getAttribute("aria-labelledby"))?.textContent),
        active: document.querySelector("#qd-search input").getAttribute("aria-activedescendant"),
        selected: document.querySelector('#qd-pal [role="option"][aria-selected="true"]')?.id ?? null,
        say: document.querySelector("[data-pal-say]").getAttribute("aria-live"),
      }));
      if (roles.expanded !== "true") out.push(`aria-expanded is "${roles.expanded}" with rows`);
      if (roles.list !== "listbox") out.push(`the list has role "${roles.list}"`);
      if (!roles.groups.length || roles.groups.some((g) => !g)) out.push("a group has no label");
      const known = ["apps", "links", "sections", "days", "commands", "web"].map((k) => fluent(ctx.lang, `search-group-${k}`));
      for (const g of roles.groups) if (!known.includes(g)) out.push(`the group "${g}" is not one of the Fluent group names`);
      if (!roles.active || roles.active !== roles.selected) out.push("aria-activedescendant does not name the selected row");
      const rows = await paletteRows(page);
      if (rows[rows.length - 1]?.group !== fluent(ctx.lang, "search-group-web")) out.push(`the last row is in "${rows[rows.length - 1]?.group}", expected the Google row`);
      await page.keyboard.press("ArrowDown");
      const moved = await page.evaluate(() => document.querySelector("#qd-search input").getAttribute("aria-activedescendant"));
      if (moved === roles.active) out.push("ArrowDown does not move the selection");
      await page.keyboard.press("Escape");
      await page.waitForFunction(() => !document.getElementById("qd-search").matches(":popover-open"));
      if (!(await opener.evaluate((b) => b === document.activeElement))) out.push("focus did not return to the opener");
      return out;
    },
  };
}
