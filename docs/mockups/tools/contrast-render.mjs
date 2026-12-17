#!/usr/bin/env node
// Rendered contrast check: measures real pixels, complements the modeled q-design:web receipt.
//
// Usage:  node docs/mockups/tools/contrast-render.mjs <dir> [--cap 250] [--per-element] [--lang vi|en] [--sky] [--root <path>]
//   <dir>           h1 | h2 | h3
//   --cap N         max sampled text elements per page (default 250, distinct colour combinations first)
//   --per-element   hide the text of one element at a time and clip-screenshot its box (slow, literal);
//                   default hides ALL text at once, takes one full-page screenshot and samples every box from it
//   --lang          page language (default vi)
//   --sky           also check every sky slot at 1440 in both themes (always done for h1)
//   --root          folder to serve instead of docs/mockups (testing)
//
// Pages: 390 and 1440 x light and dark (theme forced, entrance=0); h1 adds sky slots dawn..rain at 1440 x light/dark.
// Method per page: walk the DOM for visible elements with direct text (display/visibility/opacity/aria-hidden/overflow
// clipping checked), read the computed text colour (alpha and ancestor opacity resolved against the real background),
// make the text transparent, screenshot, and read the pixels under the text line boxes. Median = pixel at the median
// luminance; worst = 1st percentile (p1) of per-pixel ratios (min is also stored). WCAG 2.x ratio; large text
// (>= 24 px, or >= 18.66 px and weight >= 700) needs 3:1, other text 4.5:1. Pass/fail is decided on the MEDIAN ratio.
// Limits: pseudo-element text (::before content), input placeholders and text inside iframes are not sampled; the page
// must scroll as a normal document (full-page screenshot); elements covered by an overlay are not detected.
// Writes <dir>/contrast/rendered.json and rendered.md.
// Exit code: 1 if any median ratio fails, 2 if a page could not be measured (and nothing failed), else 0.

import fs from 'node:fs';
import path from 'node:path';
import { parseArgs } from 'node:util';
import { DEFAULT_ROOT, loadPlaywright, startServer, pageUrl, settle, makeRunner, ensureDir, withTimeout } from './lib.mjs';

const { values: opts, positionals } = parseArgs({
  allowPositionals: true,
  options: {
    cap: { type: 'string', default: '250' },
    'per-element': { type: 'boolean' },
    lang: { type: 'string', default: 'vi' },
    sky: { type: 'boolean' },
    root: { type: 'string' },
    help: { type: 'boolean', short: 'h' },
  },
});
const dir = positionals[0];
if (opts.help || !dir) {
  console.log('Usage: node docs/mockups/tools/contrast-render.mjs <dir> [--cap 250] [--per-element] [--lang vi|en] [--sky] [--root <path>]');
  process.exit(opts.help ? 0 : 1);
}
const ROOT = path.resolve(opts.root || DEFAULT_ROOT);
if (!fs.existsSync(path.join(ROOT, dir, 'index.html'))) {
  console.error(`Fatal: ${path.join(ROOT, dir, 'index.html')} not found`);
  process.exit(1);
}
const CAP = Math.max(1, parseInt(opts.cap, 10) || 250);
const OUT = path.join(ROOT, dir, 'contrast');
ensureDir(OUT);

const VP = {
  390: { viewport: { width: 390, height: 844 }, deviceScaleFactor: 1, isMobile: true, hasTouch: true },
  1440: { viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1, isMobile: false, hasTouch: false },
};
const SKY_SLOTS = ['dawn', 'day', 'golden', 'dusk', 'night', 'rain'];

const PAGES = [];
for (const w of [390, 1440]) for (const theme of ['light', 'dark']) PAGES.push({ name: `${w}-${theme}`, w, theme, sky: null });
if (dir === 'h1' || opts.sky) {
  for (const slot of SKY_SLOTS) for (const theme of ['light', 'dark']) PAGES.push({ name: `sky-${slot}-${theme}`, w: 1440, theme, sky: slot });
}

// ---------------------------------------------------------------------------------------------
// in-page: collect text elements

function collectInPage() {
  const SKIP = new Set(['SCRIPT', 'STYLE', 'NOSCRIPT', 'TEMPLATE', 'HEAD', 'TITLE', 'META', 'LINK', 'OPTION']);
  const cv = document.createElement('canvas');
  cv.width = cv.height = 1;
  const g = cv.getContext('2d', { willReadFrequently: true });
  const rgba = (str) => {
    g.clearRect(0, 0, 1, 1);
    g.fillStyle = '#000';
    g.fillStyle = str;
    g.fillRect(0, 0, 1, 1);
    const d = g.getImageData(0, 0, 1, 1).data;
    return [d[0], d[1], d[2], d[3] / 255];
  };
  const csCache = new Map();
  const cs = (el) => {
    let v = csCache.get(el);
    if (!v) { v = getComputedStyle(el); csCache.set(el, v); }
    return v;
  };
  const effOpacity = (el) => {
    let o = 1;
    for (let e = el; e; e = e.parentElement) o *= parseFloat(cs(e).opacity);
    return o;
  };
  const pathOf = (el) => {
    const parts = [];
    for (let e = el; e && e.nodeType === 1 && parts.length < 5; e = e.parentElement) {
      let s = e.tagName.toLowerCase();
      if (e.id) { parts.unshift(s + '#' + e.id); break; }
      const cls = [...e.classList].slice(0, 2);
      if (cls.length) s += '.' + cls.join('.');
      const p = e.parentElement;
      if (p) {
        const same = [...p.children].filter((c) => c.tagName === e.tagName);
        if (same.length > 1) s += `:nth-of-type(${same.indexOf(e) + 1})`;
      }
      parts.unshift(s);
    }
    return parts.join(' > ');
  };
  window.__crEls = [];
  const out = [];
  const skipped = { transparentOrGradient: 0, hidden: 0, clipped: 0 };
  const docW = document.documentElement.scrollWidth;
  const docH = document.documentElement.scrollHeight;
  const sx = scrollX, sy = scrollY;
  const all = document.body.querySelectorAll('*');
  for (const el of all) {
    if (SKIP.has(el.tagName)) continue;
    const texts = [...el.childNodes].filter((n) => n.nodeType === 3 && n.textContent.trim());
    if (!texts.length) continue;
    const st = cs(el);
    if (st.display === 'none' || st.visibility === 'hidden' || st.visibility === 'collapse' || st.contentVisibility === 'hidden') { skipped.hidden++; continue; }
    if (el.closest('[aria-hidden="true"],[hidden],[inert]') || el.closest('svg')) { skipped.hidden++; continue; }
    const op = effOpacity(el);
    if (!(op > 0.01)) { skipped.hidden++; continue; }
    // text line boxes (document coordinates)
    let rects = [];
    for (const n of texts) {
      const r = document.createRange();
      r.selectNodeContents(n);
      for (const q of r.getClientRects()) if (q.width >= 2 && q.height >= 2) rects.push([q.left + sx, q.top + sy, q.right + sx, q.bottom + sy]);
    }
    // clip by overflow-hidden ancestors
    for (let a = el; a && a !== document.documentElement && a !== document.body; a = a.parentElement) {
      const as = cs(a);
      if (as.overflowX !== 'visible' || as.overflowY !== 'visible' || as.contain.includes('paint')) {
        const b = a.getBoundingClientRect();
        const clip = [b.left + sx, b.top + sy, b.right + sx, b.bottom + sy];
        rects = rects
          .map((q) => [Math.max(q[0], clip[0]), Math.max(q[1], clip[1]), Math.min(q[2], clip[2]), Math.min(q[3], clip[3])])
          .filter((q) => q[2] - q[0] >= 2 && q[3] - q[1] >= 2);
      }
    }
    rects = rects
      .map((q) => [Math.max(0, q[0]), Math.max(0, q[1]), Math.min(docW, q[2]), Math.min(docH, q[3])])
      .filter((q) => q[2] - q[0] >= 2 && q[3] - q[1] >= 2);
    if (!rects.length) { skipped.clipped++; continue; }
    // text colour: -webkit-text-fill-color wins (resolves to `color` unless overridden)
    const fill = rgba(st.webkitTextFillColor || st.color);
    if (fill[3] === 0) { skipped.transparentOrGradient++; continue; }
    const fontSize = parseFloat(st.fontSize);
    const fontWeight = parseInt(st.fontWeight, 10) || 400;
    const large = fontSize >= 24 || (fontSize >= 18.66 && fontWeight >= 700);
    const idx = window.__crEls.push(el) - 1;
    const text = texts[0].textContent.replace(/\s+/g, ' ').trim().slice(0, 40);
    out.push({
      i: idx, path: pathOf(el), text, fontSize, fontWeight, large, opacity: +op.toFixed(3), fg: fill,
      rects: rects.map((q) => [Math.floor(q[0]), Math.floor(q[1]), Math.ceil(q[2]), Math.ceil(q[3])]),
    });
  }
  return { items: out, skipped, docW, docH, total: all.length };
}

// ---------------------------------------------------------------------------------------------
// in-page (util page): pixel statistics for items over a PNG region

async function analyseInPage({ b64, ox, oy, items }) {
  const img = new Image();
  img.src = 'data:image/png;base64,' + b64;
  await img.decode();
  const c = document.createElement('canvas');
  c.width = img.width;
  c.height = img.height;
  const g = c.getContext('2d', { willReadFrequently: true });
  g.drawImage(img, 0, 0);
  const lin = (v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); };
  const lum = (r, gg, b) => 0.2126 * lin(r) + 0.7152 * lin(gg) + 0.0722 * lin(b);
  const ratio = (a, b) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
  const fl2 = (v) => Math.floor(v * 100) / 100;
  const res = [];
  for (const it of items) {
    const px = [];
    let area = 0;
    for (const r of it.rects) area += (r[2] - r[0]) * (r[3] - r[1]);
    const stride = Math.max(1, Math.ceil(area / 4000));
    for (const r of it.rects) {
      const x0 = Math.max(0, r[0] - ox), y0 = Math.max(0, r[1] - oy);
      const x1 = Math.min(c.width, r[2] - ox), y1 = Math.min(c.height, r[3] - oy);
      if (x1 - x0 < 1 || y1 - y0 < 1) continue;
      const d = g.getImageData(x0, y0, x1 - x0, y1 - y0).data;
      for (let k = 0; k < d.length / 4; k += stride) {
        // skip half-transparent pixels (page not fully painted): screenshots are opaque, kept for safety
        px.push([d[k * 4], d[k * 4 + 1], d[k * 4 + 2]]);
      }
    }
    if (!px.length) { res.push(null); continue; }
    const withL = px.map((p) => ({ p, l: lum(p[0], p[1], p[2]) }));
    const sorted = withL.slice().sort((a, b) => a.l - b.l);
    const med = sorted[Math.floor(sorted.length / 2)];
    const a = it.fg[3] * it.opacity;
    const over = (bg) => [0, 1, 2].map((k) => it.fg[k] * a + bg[k] * (1 - a));
    const medFg = over(med.p);
    const medRatio = ratio(lum(medFg[0], medFg[1], medFg[2]), med.l);
    const per = withL.map((q) => { const f = over(q.p); return ratio(lum(f[0], f[1], f[2]), q.l); }).sort((x, y) => x - y);
    res.push({
      bg: med.p,
      fgEffective: medFg.map(Math.round),
      ratioMedian: fl2(medRatio),
      ratioWorst: fl2(per[Math.floor(per.length * 0.01)]),
      ratioMin: fl2(per[0]),
      pixels: px.length,
    });
  }
  return res;
}

// ---------------------------------------------------------------------------------------------
// Node side

function selectSamples(items, cap) {
  if (items.length <= cap) return items;
  const groups = new Map();
  for (const it of items) {
    const key = `${it.fg.join(',')}|${it.opacity}|${it.large}`;
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(it);
  }
  const order = (n) => { // spread order: 0, n/2, n/4, 3n/4, ... (bit reversal)
    const m = Math.max(1, Math.ceil(Math.log2(n)));
    const out = [];
    for (let k = 0; k < (1 << m); k++) {
      let r = 0;
      for (let b = 0; b < m; b++) if (k & (1 << b)) r |= 1 << (m - 1 - b);
      if (r < n) out.push(r);
    }
    return out;
  };
  const lists = [...groups.values()]
    .sort((a, b) => a.length - b.length)
    .map((arr) => { const s = arr.slice().sort((a, b) => a.rects[0][1] - b.rects[0][1]); return order(s.length).map((i) => s[i]); });
  const picked = [];
  for (let round = 0; picked.length < cap; round++) {
    let any = false;
    for (const l of lists) {
      if (round < l.length) { picked.push(l[round]); any = true; if (picked.length >= cap) break; }
    }
    if (!any) break;
  }
  return picked.sort((a, b) => a.i - b.i);
}

const HIDE_ALL_CSS = `*,*::before,*::after{color:transparent!important;-webkit-text-fill-color:transparent!important;
text-shadow:none!important;-webkit-text-stroke-color:transparent!important;caret-color:transparent!important;
text-decoration-color:transparent!important}svg text,svg tspan{fill:transparent!important;stroke:transparent!important}`;
const HIDE_ONE_CSS = `[data-cr-hide],[data-cr-hide]::before,[data-cr-hide]::after{color:transparent!important;
-webkit-text-fill-color:transparent!important;text-shadow:none!important;-webkit-text-stroke-color:transparent!important;
text-decoration-color:transparent!important}`;

const hex = (c) => '#' + c.slice(0, 3).map((v) => Math.round(v).toString(16).padStart(2, '0')).join('');

async function checkPage(browser, server, util, pg) {
  const ctx = await browser.newContext(VP[pg.w]);
  const page = await ctx.newPage();
  try {
    const params = { lang: opts.lang, theme: pg.theme, entrance: 0 };
    if (pg.sky) params.sky = pg.sky;
    await page.goto(pageUrl(server.base, dir, 'index.html', params), { waitUntil: 'load', timeout: 30000 });
    await settle(page, 500);
    await page.evaluate(() => window.scrollTo(0, 0));
    const col = await withTimeout(page.evaluate(collectInPage), 30000, 'collect text');
    const samples = selectSamples(col.items, CAP);
    let stats;
    if (!opts['per-element']) {
      await page.addStyleTag({ content: HIDE_ALL_CSS });
      await page.waitForTimeout(200);
      const buf = await page.screenshot({ fullPage: true, type: 'png', animations: 'allow', caret: 'hide' });
      stats = await withTimeout(
        util.evaluate(analyseInPage, { b64: buf.toString('base64'), ox: 0, oy: 0, items: samples }),
        60000, 'analyse pixels',
      );
    } else {
      await page.addStyleTag({ content: HIDE_ONE_CSS });
      stats = [];
      for (const s of samples) {
        const x0 = Math.min(...s.rects.map((r) => r[0])), y0 = Math.min(...s.rects.map((r) => r[1]));
        const x1 = Math.max(...s.rects.map((r) => r[2])), y1 = Math.max(...s.rects.map((r) => r[3]));
        await page.evaluate((i) => window.__crEls[i].setAttribute('data-cr-hide', ''), s.i);
        let r = null;
        try {
          const buf = await page.screenshot({ type: 'png', fullPage: true, clip: { x: x0, y: y0, width: x1 - x0, height: y1 - y0 }, caret: 'hide' });
          [r] = await util.evaluate(analyseInPage, { b64: buf.toString('base64'), ox: x0, oy: y0, items: [s] });
        } finally {
          await page.evaluate((i) => window.__crEls[i].removeAttribute('data-cr-hide'), s.i);
        }
        stats.push(r);
      }
    }
    const rows = [];
    samples.forEach((s, k) => {
      const st = stats[k];
      if (!st) return;
      const threshold = s.large ? 3 : 4.5;
      rows.push({
        selector: s.path,
        text: s.text,
        fontSize: +s.fontSize.toFixed(2),
        fontWeight: s.fontWeight,
        large: s.large,
        fg: hex(s.fg) + (s.fg[3] < 1 || s.opacity < 1 ? ` (alpha ${(s.fg[3] * s.opacity).toFixed(2)}, effective ${hex(st.fgEffective)})` : ''),
        bg: hex(st.bg),
        ratioMedian: st.ratioMedian,
        ratioWorst: st.ratioWorst,
        ratioMin: st.ratioMin,
        threshold,
        pass: st.ratioMedian >= threshold,
        worstPass: st.ratioWorst >= threshold,
        box: s.rects[0],
      });
    });
    return {
      name: pg.name, width: pg.w, theme: pg.theme, sky: pg.sky, lang: opts.lang,
      candidates: col.items.length, sampled: rows.length, skipped: col.skipped, domElements: col.total,
      samples: rows,
    };
  } finally {
    await ctx.close();
  }
}

function writeReports(result) {
  fs.writeFileSync(path.join(OUT, 'rendered.json'), JSON.stringify(result, null, 2) + '\n');
  const L = [];
  L.push(`# ${dir}: rendered contrast check`, '');
  L.push(`Generated by \`docs/mockups/tools/contrast-render.mjs\` (${result.generated.slice(0, 10)}, lang ${result.lang}, mode ${result.mode}, cap ${result.cap} per page).`, '');
  L.push('Measured from real pixels: the text of each sampled element is made transparent, the pixels under its line boxes are read, and the WCAG 2.x ratio is computed with the real computed text colour (alpha and ancestor opacity applied). It complements the modelled `q-design:web` receipts in this folder.', '');
  L.push('- **median**: ratio against the pixel at the median background luminance. Pass/fail is decided on this value.');
  L.push('- **worst**: 1st percentile of per-pixel ratios (busy backgrounds such as gradients, glass, photos). A worst-case below the threshold is a warning, not a failure.');
  L.push('- Thresholds: 4.5:1 for text, 3:1 for large text (>= 24 px, or >= 18.66 px bold).', '');
  L.push('## Summary', '');
  L.push('| Page | Elements with text | Sampled | Failures (median) | Lowest median | Worst-case warnings |', '|---|---:|---:|---:|---:|---:|');
  for (const p of result.pages) {
    if (p.error) { L.push(`| ${p.name} | | | ERROR: ${p.error} | | |`); continue; }
    const fails = p.samples.filter((s) => !s.pass);
    const warns = p.samples.filter((s) => s.pass && !s.worstPass);
    const low = p.samples.length ? Math.min(...p.samples.map((s) => s.ratioMedian)).toFixed(2) : 'n/a';
    L.push(`| ${p.name} | ${p.candidates} | ${p.sampled} | ${fails.length} | ${low} | ${warns.length} |`);
  }
  L.push('');
  const esc = (s) => String(s).replace(/\|/g, '\\|');
  const table = (rows) => {
    L.push('| Selector | Text | Size / weight | Text colour | Background | Median | Worst | Need |', '|---|---|---|---|---|---:|---:|---:|');
    for (const s of rows) L.push(`| \`${esc(s.selector)}\` | ${esc(s.text)} | ${s.fontSize}px / ${s.fontWeight} | ${s.fg} | ${s.bg} | ${s.ratioMedian.toFixed(2)} | ${s.ratioWorst.toFixed(2)} | ${s.threshold} |`);
    L.push('');
  };
  L.push('## Failures (median below threshold)', '');
  let any = false;
  for (const p of result.pages) {
    if (p.error) continue;
    const fails = p.samples.filter((s) => !s.pass).sort((a, b) => a.ratioMedian - b.ratioMedian);
    if (!fails.length) continue;
    any = true;
    L.push(`### ${p.name}`, '');
    table(fails.slice(0, 60));
    if (fails.length > 60) L.push(`(${fails.length - 60} more in rendered.json)`, '');
  }
  if (!any) L.push('None.', '');
  L.push('## Worst-case warnings (median passes, 1st-percentile pixel fails)', '');
  let anyW = false;
  for (const p of result.pages) {
    if (p.error) continue;
    const w = p.samples.filter((s) => s.pass && !s.worstPass).sort((a, b) => a.ratioWorst - b.ratioWorst);
    if (!w.length) continue;
    anyW = true;
    L.push(`### ${p.name}`, '');
    table(w.slice(0, 25));
    if (w.length > 25) L.push(`(${w.length - 25} more in rendered.json)`, '');
  }
  if (!anyW) L.push('None.', '');
  const skipped = result.pages.filter((p) => !p.error).map((p) => `${p.name}: ${p.candidates - p.sampled > 0 ? p.candidates - p.sampled + ' not sampled (cap), ' : ''}${p.skipped.hidden} hidden, ${p.skipped.clipped} clipped, ${p.skipped.transparentOrGradient} transparent or gradient text`);
  L.push('## Coverage notes', '', ...skipped.map((s) => `- ${s}`), '');
  fs.writeFileSync(path.join(OUT, 'rendered.md'), L.join('\n'));
}

const { step, failures } = makeRunner();
const t0 = Date.now();
const pw = loadPlaywright();
const server = await startServer(ROOT);
const browser = await pw.chromium.launch();
const result = {
  dir, generated: new Date().toISOString(), lang: opts.lang, cap: CAP,
  mode: opts['per-element'] ? 'per-element' : 'all-text-hidden',
  pages: [],
};
try {
  const uctx = await browser.newContext();
  const util = await uctx.newPage();
  await util.goto('about:blank');
  for (const pg of PAGES) {
    await step(`contrast ${pg.name}`, async () => {
      try {
        const r = await checkPage(browser, server, util, pg);
        result.pages.push(r);
        const fails = r.samples.filter((s) => !s.pass).length;
        const low = r.samples.length ? Math.min(...r.samples.map((s) => s.ratioMedian)).toFixed(2) : 'n/a';
        console.log(`       ${r.sampled}/${r.candidates} sampled, ${fails} failure(s), lowest median ${low}`);
      } catch (e) {
        result.pages.push({ name: pg.name, error: String(e.message).split('\n')[0] });
        throw e;
      }
    });
  }
} finally {
  await browser.close().catch(() => {});
  await server.close();
}
writeReports(result);
const failing = result.pages.reduce((n, p) => n + (p.samples ? p.samples.filter((s) => !s.pass).length : 0), 0);
console.log(`Done in ${((Date.now() - t0) / 1000).toFixed(1)} s: ${failing} failing sample(s), ${failures.length} page error(s). Wrote ${path.join(OUT, 'rendered.json')} and rendered.md`);
process.exit(failing ? 1 : failures.length ? 2 : 0);
