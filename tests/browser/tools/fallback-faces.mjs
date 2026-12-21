// Generates the fallback @font-face block of web/css/fonts.css (R2-01).
//
// The font is not preloaded, so the first paint uses Arial (or Liberation
// Sans, same metrics) and Be Vietnam Pro swaps in later. For the swap to move
// nothing, the fallback must lay each line out at BVP's width. One
// size-adjust cannot do that (per character, BVP / Arial runs from 0.7 for
// "1" to 1.9 for "/"), so the characters are put in groups whose ratio is
// about the same and each group gets its own face with its own size-adjust.
//
// Method: the release build serves `/` and `/en/` with the vitals config
// (every source failing, as the vitals spec sees them); the visible text at
// 390 and 1440 px gives how often each character is used at each weight.
// Chromium (the pinned build) measures the advance of every code point of
// BVP's unicode-range in BVP at 400, 500, 600, 700 and in Liberation Sans
// regular and bold. Per weight range (400-500 on the regular face, 600-700
// on the bold one) the ratios are grouped by a weighted 1-D k-means on their
// logarithm (outliers below 0.78 and above 1.5 apart), and each group's
// size-adjust is its usage-weighted mean, times a small bias (kerning makes
// BVP a little narrower than the sum of its advances). The overrides keep
// ascent 1.0 and descent 0.265 (BVP's) after size-adjust. Tabular digits get
// their own family ("BVP Fallback T").
//
//   cargo xtask assets && cargo build --release --locked -p qdash
//   node tests/browser/tools/fallback-faces.mjs           print the block
//   node tests/browser/tools/fallback-faces.mjs --write   replace it in fonts.css
//
// The block changes a little with the day's text (clock, dates); the check
// that matters is the vitals spec: load CLS 0 in every run.

import fs from "node:fs";
import path from "node:path";

import { chromium } from "@playwright/test";

import { ROOT } from "../lib/server.mjs";

const K = 7; // groups per weight range, outliers apart
const BIAS = 0.995;
const LOW = Math.log(0.78);
const HIGH = Math.log(1.5);
const FONTS_CSS = path.join(ROOT, "web/css/fonts.css");
const BEGIN = "   BEGIN fallback faces */\n";
const END = "/* END fallback faces */";
const SOURCES = {
  regular: 'local("Arial"), local("Liberation Sans"), local("Arimo")',
  bold: 'local("Arial Bold"), local("Liberation Sans Bold")',
};

process.env.QDASH_VITALS = "1";
process.env.QDASH_BIN ||= path.join(ROOT, "target/test-hooks/release/qdash");
const setup = (await import("../lib/server.mjs")).default;
const teardown = await setup();
const base = process.env.QDASH_BASE_URL;

/** Code points of BVP's unicode-range, without controls and combining marks. */
function codePoints() {
  const css = fs.readFileSync(FONTS_CSS, "utf8");
  const face = css.match(/@font-face\s*\{[^}]*"Be Vietnam Pro"[^}]*\}/)[0];
  const range = face.match(/unicode-range:\s*([^;]+);/)[1];
  const out = [];
  for (const part of range.split(",")) {
    const [a, b] = part.trim().slice(2).split("-");
    for (let c = parseInt(a, 16); c <= parseInt(b || a, 16); c++) {
      if (c >= 0x20 && !(c >= 0x7f && c <= 0xa0) && !(c >= 0x300 && c <= 0x36f)) out.push(c);
    }
  }
  return out;
}

/** How often each character is used at each weight (unique text runs). */
async function usage(browser) {
  const freq = {};
  for (const [p, width] of [["/", 390], ["/en/", 390], ["/", 1440], ["/en/", 1440]]) {
    const page = await browser.newPage({ viewport: { width, height: 900 } });
    await page.goto(new URL(p, base).href, { waitUntil: "load" });
    const runs = await page.evaluate(() => {
      const seen = new Set();
      const out = [];
      const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
      for (let n = walk.nextNode(); n; n = walk.nextNode()) {
        const el = n.parentElement;
        const text = n.data.replace(/\s+/g, " ").trim();
        if (!text || !el || el.closest("svg,script,style,template,[popover],dialog")) continue;
        if (!el.getBoundingClientRect().width) continue;
        const cs = getComputedStyle(el);
        const t = cs.textTransform === "uppercase" ? text.toUpperCase() : text;
        const key = `${t}|${cs.fontWeight}|${cs.fontSize}|${cs.fontVariantNumeric}`;
        if (seen.has(key)) continue;
        seen.add(key);
        out.push([t, cs.fontWeight]);
      }
      return out;
    });
    for (const [t, w] of runs) for (const ch of t) ((freq[w] ||= {})[ch] = (freq[w][ch] || 0) + 1);
    await page.close();
  }
  return freq;
}

/** Advances (em) of each code point: BVP at 400..700, Liberation Sans regular and bold. */
async function advances(browser, cps) {
  const page = await browser.newPage();
  await page.goto(new URL("/", base).href, { waitUntil: "load" });
  const adv = await page.evaluate(async (cps) => {
    await document.fonts.ready;
    // FontFace objects: the page's CSP refuses an inline <style>.
    for (const [src, weight] of [['local("Liberation Sans")', "100 549"], ['local("Liberation Sans Bold")', "550 900"]]) {
      const f = new FontFace("Liberation Probe", src, { weight });
      await f.load();
      document.fonts.add(f);
    }
    const host = document.createElement("div");
    host.style.cssText = "position:absolute;left:0;top:0;visibility:hidden;white-space:pre;letter-spacing:0";
    document.body.append(host);
    const em = (ch, weight, family) => {
      const s = document.createElement("span");
      s.textContent = ch.repeat(10);
      s.style.cssText = `font-family:${family};font-weight:${weight};font-size:1000px;font-kerning:none`;
      host.append(s);
      const x = s.getBoundingClientRect().width / 10000;
      s.remove();
      return x;
    };
    const out = {};
    for (const c of cps) {
      const ch = String.fromCodePoint(c);
      out[c] = {
        b400: em(ch, 400, '"Be Vietnam Pro"'),
        b500: em(ch, 500, '"Be Vietnam Pro"'),
        b600: em(ch, 600, '"Be Vietnam Pro"'),
        b700: em(ch, 700, '"Be Vietnam Pro"'),
        regular: em(ch, 400, '"Liberation Probe"'),
        bold: em(ch, 700, '"Liberation Probe"'),
      };
    }
    host.remove();
    return out;
  }, cps);
  await page.close();
  return adv;
}

/** Weighted 1-D k-means; points are [x, weight, codePoint]. */
function kmeans(points, k) {
  const pts = [...points].sort((a, b) => a[0] - b[0]);
  const total = pts.reduce((s, p) => s + p[1], 0);
  let centres = [];
  let acc = 0;
  for (const p of pts) {
    acc += p[1];
    while (centres.length < k && acc >= (total * (centres.length + 0.5)) / k) centres.push(p[0]);
  }
  while (centres.length < k) centres.push(pts[pts.length - 1][0]);
  let groups = [];
  for (let i = 0; i < 100; i++) {
    groups = centres.map(() => []);
    for (const p of pts) {
      let best = 0;
      for (let j = 1; j < centres.length; j++) if (Math.abs(p[0] - centres[j]) < Math.abs(p[0] - centres[best])) best = j;
      groups[best].push(p);
    }
    const next = groups.map((g, j) => (g.length ? g.reduce((s, p) => s + p[0] * p[1], 0) / g.reduce((s, p) => s + p[1], 0) : centres[j]));
    if (next.every((c, j) => c === centres[j])) break;
    centres = next;
  }
  return groups.map((g, j) => ({ centre: centres[j], points: g })).filter((g) => g.points.length);
}

const hex = (c) => `U+${c.toString(16).toUpperCase().padStart(4, "0")}`;

function ranges(cps) {
  const s = [...cps].sort((a, b) => a - b);
  const out = [];
  for (let i = 0; i < s.length; ) {
    let j = i;
    while (j + 1 < s.length && s[j + 1] === s[j] + 1) j++;
    out.push(i === j ? hex(s[i]) : `${hex(s[i])}-${s[j].toString(16).toUpperCase().padStart(4, "0")}`);
    i = j + 1;
  }
  return out.join(", ");
}

function face(family, src, weight, sizeAdjust, range) {
  const pct = (x) => `${x.toFixed(2)}%`;
  return [
    "@font-face {",
    `  font-family: "${family}";`,
    `  src: ${src};`,
    `  font-weight: ${weight};`,
    ...(range ? [`  unicode-range: ${range};`] : []),
    `  size-adjust: ${pct(sizeAdjust)};`,
    `  ascent-override: ${pct(10000 / sizeAdjust)};`,
    `  descent-override: ${pct(2650 / sizeAdjust)};`,
    "  line-gap-override: 0%;",
    "}",
    "",
  ].join("\n");
}

function block(freq, adv) {
  let css = "";
  const plan = [
    { name: "regular", weight: "400 500", used: ["400", "500"], mix: { b400: 0.55, b500: 0.45 } },
    { name: "bold", weight: "600 700", used: ["600", "650", "700", "800"], mix: { b600: 0.65, b700: 0.35 } },
  ];
  for (const g of plan) {
    const lib = g.name;
    const ratio = (a) => Object.entries(g.mix).reduce((s, [k, m]) => s + (a[k] / a[lib]) * m, 0);
    const points = [];
    for (const [c, a] of Object.entries(adv)) {
      if (!(a[lib] > 0) || Object.keys(g.mix).every((k) => !(a[k] > 0))) continue;
      const ch = String.fromCodePoint(Number(c));
      const n = g.used.reduce((s, w) => s + ((freq[w] || {})[ch] || 0), 0);
      points.push([Math.log(ratio(a)), n + 0.3, Number(c)]);
    }
    const groups = kmeans(points.filter((p) => p[0] >= LOW && p[0] <= HIGH), K);
    for (const outside of [points.filter((p) => p[0] > HIGH), points.filter((p) => p[0] < LOW)]) {
      if (outside.length) groups.push({ centre: outside.reduce((s, p) => s + p[0] * p[1], 0) / outside.reduce((s, p) => s + p[1], 0), points: outside });
    }
    // The most used group is the face without unicode-range (it also covers
    // whatever BVP lacks); the others follow it, so they win for their range.
    groups.sort((a, b) => b.points.reduce((s, p) => s + p[1], 0) - a.points.reduce((s, p) => s + p[1], 0));
    groups.forEach((gr, i) => {
      css += face("BVP Fallback A", SOURCES[lib], g.weight, Math.exp(gr.centre) * 100 * BIAS, i ? ranges(gr.points.map((p) => p[2])) : null);
    });
    css += face("BVP Fallback T", SOURCES[lib], g.weight, ratio(adv[0x30]) * 100, "U+0030-0039");
  }
  return css;
}

const browser = await chromium.launch();
try {
  // The first round of app checks is spread over 5 s: wait for the page's final text.
  await new Promise((r) => setTimeout(r, 7000));
  const css = block(await usage(browser), await advances(browser, codePoints()));
  if (process.argv.includes("--write")) {
    const text = fs.readFileSync(FONTS_CSS, "utf8");
    const a = text.indexOf(BEGIN);
    const b = text.indexOf(END);
    if (a < 0 || b < a) throw new Error(`${FONTS_CSS}: BEGIN/END fallback faces markers missing`);
    fs.writeFileSync(FONTS_CSS, text.slice(0, a + BEGIN.length) + css + text.slice(b));
    console.log(`wrote ${FONTS_CSS}`);
  } else {
    process.stdout.write(css);
  }
} finally {
  await browser.close();
  await teardown();
}
