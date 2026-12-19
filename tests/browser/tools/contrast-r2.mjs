// Contrast receipt input of R2-13 (docs/design/contrast-r2.*): the glass
// surfaces measured over the real scenes, the night surface steps and the
// focus ring, as colour roles for the q-design contrast gate. R2-G2 adds the
// cards' clear glass (glass.css): every card in view is measured the same
// way with its content hidden (roles cardLo and cardHi), and the card text
// colours are checked on both.
//
//   node tests/browser/tools/contrast-r2.mjs <qdash binary> [<name>.input.json]
//   python3 <q-design>/skills/web/scripts/contrast_gate.py docs/design/contrast-r2.input.json \
//       --output docs/design/contrast-r2.receipt.json
//   (the same for contrast-r2.night.input.json, the dark surface steps)
//
// The binary is the test-hook build with embedded assets, started as the
// functional run does (lib/server.mjs: fixed clock, mock upstream). For each
// mode (light by day, light at night, dark) and each width (390 × 844 and
// 1440 × 900) the tool opens `/`, visits every page and opens the palette,
// and for each glass surface in view it hides all text and the hover light,
// takes a screenshot and keeps the 1st and 99th percentile of the pixels'
// luminance inside the surface (2 px in from its rounded edge, so the rim
// is left out): the colours that the glass text really sits on, blur and
// tint included. Cards are sampled at 1920 × 1080 too (the moon is behind
// another card there), only where no header or section bar covers them. The darkest and lightest of all views become the roles
// glassLo and glassHi of the mode. Roles from tokens (text colours,
// surfaces) are read from the page's computed custom properties and the
// focus ring from a focused control, so the receipt follows the CSS.

import fs from "node:fs";
import path from "node:path";

import { chromium } from "@playwright/test";

import { NIGHT, NOW } from "../lib/fixture.mjs";
import { decodePng } from "../lib/png.mjs";
import globalSetup, { ROOT } from "../lib/server.mjs";

const [bin, outArg] = process.argv.slice(2);
if (!bin) {
  console.error("usage: contrast-r2.mjs <qdash binary> [out.json]");
  process.exit(2);
}
process.env.QDASH_BIN = path.resolve(bin);
const out = path.resolve(outArg || path.join(ROOT, "docs/design/contrast-r2.input.json"));
if (!out.endsWith(".input.json")) throw new Error("the output name ends in .input.json");

const MODES = [
  { name: "light", theme: "light", at: NOW },
  { name: "lightNight", theme: "light", at: NIGHT },
  { name: "dark", theme: "dark", at: NOW },
];
const VIEWS = [
  { name: "390", viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true },
  { name: "1440", viewport: { width: 1440, height: 900 } },
  { name: "1920", viewport: { width: 1920, height: 1080 } },
];
const SURFACES = [".hdr", ".jump", ".today", "#qd-search"];
const CARDS = ".card, .door, .sc, .pstrip";
// the pane alone: what the card's text sits on (its inner panels are opaque
// and measured by the R1 receipt)
const HIDE_CARD = `:is(${CARDS}) *, .mascot, .mhint { visibility: hidden !important; }`;
// Every role a check below names, read from the root's custom properties.
const TOKENS = {
  canvas: "--canvas",
  surface: "--surface",
  surface2: "--surface-2",
  line: "--line",
  text: "--text",
  muted: "--muted",
  glassSolid: "--glass-solid",
  glassText: "--glass-text",
  glassMuted: "--glass-muted",
  glassAccent: "--glass-accent",
  glassGold: "--glass-gold",
  focus: "--focus",
  focusHalo: "--focus-halo",
  link: "--link",
  accentInk: "--accent-ink",
  goldInk: "--gold-ink",
  up: "--up",
  slow: "--slow",
  down: "--down",
};

const hex = (rgb) => `#${rgb.map((c) => Math.round(c).toString(16).padStart(2, "0")).join("")}`;
const lum = ([r, g, b]) => {
  const f = (c) => {
    const s = c / 255;
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b);
};

/** Runs in the page: the computed colour of a custom property as #rrggbb. */
function readTokens(tokens) {
  const probe = document.createElement("i");
  document.body.append(probe);
  const outMap = {};
  for (const [role, prop] of Object.entries(tokens)) {
    probe.style.color = `var(${prop})`;
    const m = getComputedStyle(probe).color.match(/[\d.]+/g).map(Number);
    outMap[role] = `#${m.slice(0, 3).map((c) => c.toString(16).padStart(2, "0")).join("")}`;
  }
  probe.remove();
  return outMap;
}

/** Runs in the page: boxes of the glass surfaces in view (CSS px). */
function boxes(selectors) {
  const found = [];
  for (const sel of selectors) {
    const el = document.querySelector(sel);
    if (!el || !el.checkVisibility()) continue;
    const lens = el.querySelector(":scope > .lg__lens");
    // the palette is solid since R2-G2 (no filter): still measured as drawn
    const drawn = lens && getComputedStyle(lens).display !== "none" && (getComputedStyle(lens).backdropFilter !== "none" || sel === "#qd-search");
    if (!drawn) continue;
    const r = el.getBoundingClientRect();
    const radius = parseFloat(getComputedStyle(el).borderTopLeftRadius) || 0;
    const box = { sel, left: r.left + 2, top: r.top + 2, right: r.right - 2, bottom: r.bottom - 2, radius: Math.max(0, radius - 2) };
    if (Math.min(innerWidth, box.right) - Math.max(0, box.left) < 8 || Math.min(innerHeight, box.bottom) - Math.max(0, box.top) < 8) continue;
    found.push(box);
  }
  return found;
}

/** Runs in the page: boxes of the see-through cards in view, less what the header and the section bar cover. */
function cardBoxes(selector) {
  const top = ["hdr", "jump"].reduce((y, c) => {
    const el = document.querySelector(`.${c}`);
    if (!el || !el.checkVisibility()) return y;
    const r = el.getBoundingClientRect();
    return r.top < innerHeight / 2 ? Math.max(y, r.bottom) : y;
  }, 0);
  const bottom = ["hdr", "jump"].reduce((y, c) => {
    const el = document.querySelector(`.${c}`);
    if (!el || !el.checkVisibility()) return y;
    const r = el.getBoundingClientRect();
    return r.top >= innerHeight / 2 ? Math.min(y, r.top) : y;
  }, innerHeight);
  const found = [];
  for (const el of document.querySelectorAll(selector)) {
    if (!el.checkVisibility()) continue;
    const a = (getComputedStyle(el).backgroundColor.match(/[\d.]+/g) || []).map(Number);
    if (a.length < 4 || a[3] >= 1) continue;
    const r = el.getBoundingClientRect();
    const radius = parseFloat(getComputedStyle(el).borderTopLeftRadius) || 0;
    const box = { sel: `.${[...el.classList].join(".")}`, left: r.left + 2, top: r.top + 2, right: r.right - 2, bottom: r.bottom - 2, radius: Math.max(0, radius - 2), clipTop: top, clipBottom: bottom };
    if (Math.min(innerWidth, box.right) - Math.max(0, box.left) < 8 || Math.min(bottom, box.bottom) - Math.max(top, box.top) < 8) continue;
    found.push(box);
  }
  return found;
}

async function sample(page, where, acc, selectors = SURFACES, finder = boxes) {
  const found = await page.evaluate(finder, selectors);
  if (!found.length) return;
  const png = decodePng(await page.screenshot());
  const scale = png.width / page.viewportSize().width;
  // inside the rounded box: a corner outside the radius shows what is behind
  const inside = (b, x, y) => {
    const cx = Math.min(Math.max(x, b.left + b.radius), b.right - b.radius);
    const cy = Math.min(Math.max(y, b.top + b.radius), b.bottom - b.radius);
    return (x - cx) ** 2 + (y - cy) ** 2 <= b.radius ** 2;
  };
  for (const b of found) {
    const px = [];
    const y0 = Math.ceil(Math.max(b.clipTop ?? 0, b.top) * scale);
    const y1 = Math.floor(Math.min(b.clipBottom ?? page.viewportSize().height, b.bottom) * scale);
    const x0 = Math.ceil(Math.max(0, b.left) * scale);
    const x1 = Math.floor(Math.min(page.viewportSize().width, b.right) * scale);
    for (let y = y0; y < y1; y++) {
      for (let x = x0; x < x1; x++) {
        if (!inside(b, (x + 0.5) / scale, (y + 0.5) / scale)) continue;
        const i = (y * png.width + x) * 3;
        const c = [png.rgb[i], png.rgb[i + 1], png.rgb[i + 2]];
        px.push({ l: lum(c), c });
      }
    }
    px.sort((a, b) => a.l - b.l);
    // 1st and 99th percentile: a 1 px divider line or an antialiased
    // corner is not what the text sits on
    const lo = px[Math.floor(px.length * 0.01)];
    const hi = px[Math.ceil(px.length * 0.99) - 1];
    acc.push({ where, surface: b.sel, lo: hex(lo.c), hi: hex(hi.c), loL: lo.l, hiL: hi.l });
  }
}

const HIDE = `*, *::before, *::after { color: transparent !important; -webkit-text-fill-color: transparent !important;
  text-shadow: none !important; caret-color: transparent !important; }
  .glow, img, svg.ico, .mark, .tile__icon, .pal__i, .srch__go, .live__skel, .tb__skel, .seal, .today__sky, kbd { visibility: hidden !important; }
  input::placeholder { color: transparent !important; }
  :focus, :focus-visible { outline: none !important; box-shadow: none !important; }`;

const teardown = await globalSetup();
const base = process.env.QDASH_BASE_URL;
const browser = await chromium.launch();
const modes = {};
const samples = {};
for (const mode of MODES) {
  const acc = [];
  const cards = [];
  let tokens = null;
  for (const view of VIEWS) {
    const context = await browser.newContext({
      viewport: view.viewport,
      isMobile: Boolean(view.isMobile),
      hasTouch: Boolean(view.hasTouch),
      locale: "vi-VN",
      timezoneId: "Asia/Ho_Chi_Minh",
      serviceWorkers: "block",
      bypassCSP: true,
    });
    const page = await context.newPage();
    await page.addInitScript((t) => localStorage.setItem("qdash:theme", t), mode.theme);
    await page.clock.setFixedTime(new Date(mode.at));
    await page.goto(`${base}/`, { waitUntil: "load" });
    await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("status"));
    await page.evaluate(() => document.fonts.ready);
    await page.waitForTimeout(800);
    if (!tokens) {
      tokens = await page.evaluate(readTokens, TOKENS);
      // the outer ring of :focus-visible (base.css), as drawn on a control of the Today card
      for (let i = 0; i < 60; i++) {
        await page.keyboard.press("Tab");
        if (await page.evaluate(() => Boolean(document.activeElement?.closest(".today")))) break;
      }
      tokens.focusRing = await page.evaluate(() => {
        const m = getComputedStyle(document.activeElement).outlineColor.match(/[\d.]+/g).map(Number);
        return `#${m.slice(0, 3).map((c) => c.toString(16).padStart(2, "0")).join("")}`;
      });
      await page.evaluate(() => document.activeElement.blur());
    }
    const pages = await page.evaluate(() => document.querySelectorAll("main > .pg").length);
    // reveal every card first (the entrance of pages 2-4 runs once)
    for (let i = 0; i < pages; i++) {
      await page.evaluate((i) => document.querySelectorAll("main > .pg")[i].scrollIntoView({ block: "start" }), i);
      await page.waitForTimeout(250);
    }
    await page.addStyleTag({ content: HIDE });
    for (let i = 0; i < pages; i++) {
      await page.evaluate((i) => document.querySelectorAll("main > .pg")[i].scrollIntoView({ block: "start" }), i);
      await page.waitForTimeout(300);
      if (view.name !== "1920") await sample(page, `${view.name} page ${i + 1}`, acc);
      const hide = await page.addStyleTag({ content: HIDE_CARD });
      await sample(page, `${view.name} page ${i + 1}`, cards, CARDS, cardBoxes);
      await hide.evaluate((el) => el.remove());
    }
    if (view.name === "1920") {
      await context.close();
      continue;
    }
    await page.evaluate(() => window.scrollTo(0, 0));
    await page.waitForTimeout(200);
    await page.evaluate(() => document.getElementById("qd-search").showPopover());
    await page.waitForTimeout(300);
    await page.evaluate(() => document.activeElement?.blur());
    // the glass under the palette's dimmed backdrop is inert: only the palette counts
    await sample(page, `${view.name} palette open`, acc, ["#qd-search"]);
    await context.close();
  }
  const lo = acc.reduce((a, b) => (b.loL < a.loL ? b : a));
  const hi = acc.reduce((a, b) => (b.hiL > a.hiL ? b : a));
  const cLo = cards.reduce((a, b) => (b.loL < a.loL ? b : a));
  const cHi = cards.reduce((a, b) => (b.hiL > a.hiL ? b : a));
  modes[mode.name] = { ...tokens, glassLo: lo.lo, glassHi: hi.hi, cardLo: cLo.lo, cardHi: cHi.hi };
  samples[mode.name] = [...acc, ...cards].map(({ where, surface, lo: l, hi: h }) => `${where} ${surface}: ${l} .. ${h}`);
}
await browser.close();
await teardown?.();

const glassText = ["glassText", "glassMuted", "glassAccent", "glassGold"];
const glassChecks = [];
for (const fg of glassText) {
  for (const bg of ["glassLo", "glassHi"]) {
    glassChecks.push({ id: `${fg} on glass (${bg})`, foreground: fg, background: bg, minimum: 4.5 });
  }
}
for (const bg of ["glassLo", "glassHi"]) {
  glassChecks.push({ id: `focus ring (outline of :focus-visible) on glass (${bg})`, foreground: "focusRing", background: bg, minimum: 3 });
}
const cardText = ["text", "muted", "link", "accentInk", "goldInk", "up", "slow", "down"];
for (const fg of cardText) {
  for (const bg of ["cardLo", "cardHi"]) {
    glassChecks.push({ id: `${fg} on a see-through card (${bg})`, foreground: fg, background: bg, minimum: 4.5 });
  }
}
for (const bg of ["cardLo", "cardHi"]) {
  glassChecks.push({ id: `focus ring (outline of :focus-visible) on a see-through card (${bg})`, foreground: "focusRing", background: bg, minimum: 3 });
}
const tool = "tests/browser/tools/contrast-r2.mjs";
const glass = {
  name: "qdash R2 glass over the real scenes (R2-13, R2-G2)",
  scope:
    `Generated by ${tool}. cardLo and cardHi are the same percentiles inside every see-through card in view (.card, .door, .sc, .pstrip; R2-G2) with the card's content and the mascot hidden and the parts under the header or the section bar left out, on every page at 390 x 844, 1440 x 900 and 1920 x 1080; every card text colour is checked on both. glassLo and glassHi are the 1st and 99th percentile of the luminance of the pixels inside every drawn glass surface (header from 760 px, phone section bar, Today card, palette) with all text, icons and placeholders hidden, on every page from the overview to the news at 390 x 844 and 1440 x 900, and the palette alone when it is open (what lies under its dimmed backdrop is inert): what the glass text sits on as rendered, blur, tint, sheen and scene included. Modes: light by day (10:12), light at night (22:40), dark. Measured over the scene as the fixed page backdrop (R2-10). focusRing is the outline colour of :focus-visible on a control of the Today card.`,
  source: { tool, samples },
  requiredRoles: ["glassLo", "glassHi", ...glassText, "focusRing", "cardLo", "cardHi", ...cardText],
  modes,
  checks: glassChecks,
};
const night = {
  name: "qdash R2 night surfaces stand out (R2-13, R2-G2, owner H1 v2 point 3)",
  scope:
    `Dark theme only, generated by ${tool} from the computed tokens and the rendered glass. A night card must read as a raised surface: the card surface >= 1.35:1 against the near-black canvas (as an opaque fallback, --surface, and as drawn see-through over the scene, its darkest pixel cardLo), the inner panel (surface2) a step above it, the darkest pixel of the night glass at the card step too. The rim light (--card-rim, --glass-rim) adds to it and is not counted. Light cards are lifted by their shadow and are not part of this gate.`,
  source: { tool },
  requiredRoles: ["canvas", "surface", "surface2", "glassLo", "cardLo"],
  modes: { dark: modes.dark },
  checks: [
    { id: "night card surface vs canvas", foreground: "surface", background: "canvas", minimum: 1.35 },
    { id: "night inner panel (surface2) vs canvas", foreground: "surface2", background: "canvas", minimum: 1.5 },
    { id: "night inner panel a step above the card", foreground: "surface2", background: "surface", minimum: 1.1 },
    { id: "night glass, darkest pixel, vs canvas", foreground: "glassLo", background: "canvas", minimum: 1.35 },
    { id: "night see-through card, darkest pixel, vs canvas", foreground: "cardLo", background: "canvas", minimum: 1.35 },
    { id: "text on the night card", foreground: "text", background: "surface", minimum: 4.5 },
    { id: "muted text on the night inner panel", foreground: "muted", background: "surface2", minimum: 4.5 },
  ],
};
const dir = path.dirname(out);
fs.writeFileSync(out, `${JSON.stringify(glass, null, 1)}\n`);
const nightOut = path.join(dir, path.basename(out).replace(".input.json", ".night.input.json"));
fs.writeFileSync(nightOut, `${JSON.stringify(night, null, 1)}\n`);
console.log(`wrote ${path.relative(ROOT, out)} and ${path.relative(ROOT, nightOut)}`);
