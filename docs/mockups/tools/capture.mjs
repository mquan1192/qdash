#!/usr/bin/env node
// Screenshots, motion clips and runtime metrics for one D0 mockup.
//
// Usage:  node docs/mockups/tools/capture.mjs <dir> [--only shots|clips] [--sky] [--root <path>]
//   <dir>   h1 | h2 | h3 (a folder inside docs/mockups; must contain index.html)
//   --only  shots: screenshots + metrics.json;  clips: mp4 + webp clips (default: both)
//   --sky   also capture the sky slots (always done for h1)
//   --root  folder to serve instead of docs/mockups (for testing against a fake page)
//
// Writes into <root>/<dir>/shots/ (png, webp, INDEX.md, metrics.json) and <root>/<dir>/clips/ (mp4, webp).
// Needs: Playwright (resolved through require), ffmpeg on PATH; oxipng is used if installed.
// Every step is isolated: a missing feature is logged as [FAIL] and the run goes on.
// Exit code: 0 all steps ok, 2 some steps failed (outputs of the other steps are still written), 1 fatal.
// The demo contract (URL params, window.demo, data-demo attributes) is in docs/mockups/README.md.

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { parseArgs } from 'node:util';
import {
  DEFAULT_ROOT, loadPlaywright, startServer, pageUrl, settle, callDemo, makeRunner,
  ensureDir, run, have, kb,
} from './lib.mjs';

const { values: opts, positionals } = parseArgs({
  allowPositionals: true,
  options: {
    only: { type: 'string' },
    sky: { type: 'boolean' },
    root: { type: 'string' },
    help: { type: 'boolean', short: 'h' },
  },
});
const dir = positionals[0];
if (opts.help || !dir || (opts.only && !['shots', 'clips'].includes(opts.only))) {
  console.log('Usage: node docs/mockups/tools/capture.mjs <dir> [--only shots|clips] [--sky] [--root <path>]');
  process.exit(opts.help ? 0 : 1);
}
const ROOT = path.resolve(opts.root || DEFAULT_ROOT);
const OUT_DIR = path.join(ROOT, dir);
if (!fs.existsSync(path.join(OUT_DIR, 'index.html'))) {
  console.error(`Fatal: ${path.join(OUT_DIR, 'index.html')} not found`);
  process.exit(1);
}
if (!have('ffmpeg')) {
  console.error('Fatal: ffmpeg not found on PATH');
  process.exit(1);
}
const SHOTS = path.join(OUT_DIR, 'shots');
const CLIPS = path.join(OUT_DIR, 'clips');
ensureDir(SHOTS);
ensureDir(CLIPS);
const TMP = fs.mkdtempSync(path.join(os.tmpdir(), 'qd-capture-'));

const VP = {
  390: { width: 390, height: 844, deviceScaleFactor: 2, isMobile: true, hasTouch: true },
  1440: { width: 1440, height: 900, deviceScaleFactor: 1, isMobile: false, hasTouch: false },
};
const ctxOpts = (vp) => ({
  viewport: { width: vp.width, height: vp.height },
  deviceScaleFactor: vp.deviceScaleFactor,
  isMobile: vp.isMobile,
  hasTouch: vp.hasTouch,
});
const THEMES = ['light', 'dark'];
const LANGS = ['vi', 'en'];
const SKY_SLOTS = ['dawn', 'day', 'golden', 'dusk', 'night', 'rain'];
const STATES = ['ok', 'loading', 'stale', 'error', 'empty', 'offline'];
const HAS_OXIPNG = have('oxipng');

const pw = loadPlaywright();
const { step, failures } = makeRunner();

// ---------------------------------------------------------------------------------------------
// helpers

async function openPage(browser, server, vpKey, file, params, extra = {}) {
  const vp = VP[vpKey];
  const ctx = await browser.newContext({ ...ctxOpts(vp), ...extra.context });
  if (extra.init) await ctx.addInitScript(extra.init);
  const page = await ctx.newPage();
  const errors = [];
  page.on('console', (m) => m.type() === 'error' && errors.push('console: ' + m.text()));
  page.on('pageerror', (e) => errors.push('pageerror: ' + e.message));
  page.on('requestfailed', (r) => errors.push(`requestfailed: ${r.url()} ${r.failure()?.errorText || ''}`));
  const url = pageUrl(server.base, dir, file, params);
  const resp = await page.goto(url, { waitUntil: extra.waitUntil || 'load', timeout: 30000 });
  // 404.html is served with 200 by static servers; a missing file is reported as an error here
  if (resp && resp.status() >= 400) {
    await ctx.close();
    throw new Error(`HTTP ${resp.status()} for ${file}`);
  }
  if (!extra.noSettle) await settle(page, 300);
  return { ctx, page, errors, url };
}

function optimisePng(file) {
  if (!HAS_OXIPNG) return;
  run('oxipng', ['-o', '2', '--strip', 'safe', '-q', file]);
}

function pngSize(file) {
  const b = fs.readFileSync(file);
  return { w: b.readUInt32BE(16), h: b.readUInt32BE(20) };
}

// PNG -> lossy WebP via ffmpeg; shrink (scale, then quality) until under maxBytes.
function pngToWebp(src, dest, maxBytes = 600 * 1024) {
  const { w, h } = pngSize(src);
  const cap = Math.min(1, 16000 / Math.max(w, h)); // WebP limit 16383 px
  const tries = [[1, 82], [0.85, 82], [0.7, 80], [0.6, 75], [0.5, 70], [0.4, 65], [0.3, 60]];
  for (const [s, q] of tries) {
    const f = Math.min(cap, s);
    const r = run('ffmpeg', [
      '-y', '-v', 'error', '-i', src,
      '-vf', `scale=trunc(iw*${f}/2)*2:-2:flags=lanczos`,
      '-frames:v', '1', '-c:v', 'libwebp', '-quality', String(q), '-compression_level', '5', dest,
    ]);
    if (!r.ok) throw new Error('ffmpeg webp failed: ' + (r.stderr || '').trim().split('\n').pop());
    if (fs.statSync(dest).size <= maxBytes) return { scale: f, quality: q };
  }
  return { scale: 0.3, quality: 60, overBudget: true };
}

const outShot = (name) => path.join(SHOTS, name);

// ---------------------------------------------------------------------------------------------
// screenshots

async function shotsRun(browser, server) {
  // 1) viewport + full-page per width x theme x lang
  for (const w of [390, 1440]) {
    for (const theme of THEMES) {
      for (const lang of LANGS) {
        const base = `${w}-${theme}-${lang}`;
        await step(`shot ${base}`, async () => {
          const { ctx, page } = await openPage(browser, server, w, 'index.html', { lang, theme, entrance: 0 });
          try {
            const png = outShot(base + '.png');
            await page.screenshot({ path: png, caret: 'hide' });
            optimisePng(png);
            const full = path.join(TMP, base + '-full.png');
            await page.screenshot({ path: full, fullPage: true, caret: 'hide' });
            const r = pngToWebp(full, outShot(base + '-full.webp'));
            if (r.overBudget) console.log(`       warn: ${base}-full.webp still over 600 KB at scale ${r.scale}`);
            fs.rmSync(full, { force: true });
          } finally {
            await ctx.close();
          }
        });
      }
    }
  }

  // 2) sky slots (H1 only, or with --sky): theme=auto, 1440, vi
  if (dir === 'h1' || opts.sky) {
    for (const slot of SKY_SLOTS) {
      await step(`sky ${slot}`, async () => {
        const { ctx, page } = await openPage(browser, server, 1440, 'index.html', {
          lang: 'vi', theme: 'auto', sky: slot, entrance: 0,
        });
        try {
          const png = outShot(`sky-${slot}-1440.png`);
          await page.screenshot({ path: png, caret: 'hide' });
          optimisePng(png);
        } finally {
          await ctx.close();
        }
      });
    }
  }

  // 3) states of the price card at 1440, light + dark; one viewport shot of offline
  for (const state of STATES) {
    for (const theme of THEMES) {
      await step(`state ${state} ${theme}`, async () => {
        const { ctx, page } = await openPage(browser, server, 1440, 'index.html', {
          lang: 'vi', theme, state, entrance: 0,
        });
        try {
          const card = page.locator('[data-demo="price-card"]').first();
          if ((await card.count()) === 0) throw new Error('[data-demo="price-card"] not found');
          const png = outShot(`state-${state}-${theme}.png`);
          await card.screenshot({ path: png, caret: 'hide', timeout: 10000 });
          optimisePng(png);
          if (state === 'offline' && theme === 'light') {
            const p2 = outShot('state-offline-page-1440-light.png');
            await page.evaluate(() => window.scrollTo(0, 0));
            await page.screenshot({ path: p2, caret: 'hide' });
            optimisePng(p2);
          }
        } finally {
          await ctx.close();
        }
      });
    }
  }

  // 4) 404 page
  for (const w of [390, 1440]) {
    for (const theme of THEMES) {
      await step(`404 ${w} ${theme}`, async () => {
        const { ctx, page } = await openPage(browser, server, w, '404.html', { lang: 'vi', theme, entrance: 0 });
        try {
          const png = outShot(`404-${w}-${theme}.png`);
          await page.screenshot({ path: png, caret: 'hide' });
          optimisePng(png);
        } finally {
          await ctx.close();
        }
      });
    }
  }

  // 5) effects off
  await step('fx off 1440 dark vi', async () => {
    const { ctx, page } = await openPage(browser, server, 1440, 'index.html', {
      lang: 'vi', theme: 'dark', fx: 'off', entrance: 0,
    });
    try {
      const png = outShot('1440-dark-vi-fx-off.png');
      await page.screenshot({ path: png, caret: 'hide' });
      optimisePng(png);
    } finally {
      await ctx.close();
    }
  });

  // 6) services mixed (slow / down / unknown), viewport scrolled to the apps
  for (const w of [390, 1440]) {
    for (const theme of ['light', 'dark']) {
      await step(`svc mixed ${w} ${theme}`, async () => {
        const { ctx, page } = await openPage(browser, server, w, 'index.html', {
          lang: 'vi', theme, svc: 'mixed', entrance: 0,
        });
        try {
          await page.evaluate(() => {
            const el = document.querySelector('[data-demo="press"]');
            if (el) el.scrollIntoView({ block: 'center' });
          });
          await page.waitForTimeout(400);
          const png = outShot(`svc-mixed-${w}-${theme}.png`);
          await page.screenshot({ path: png, caret: 'hide' });
          optimisePng(png);
        } finally {
          await ctx.close();
        }
      });
    }
  }
}

// ---------------------------------------------------------------------------------------------
// metrics

const DEMO_SEQUENCE = (theme) => {
  const other = theme === 'dark' ? 'light' : 'dark';
  return [
    ['entrance', []], ['press', []], ['setTheme', [other]], ['setTheme', [theme]],
    ['tick', []], ['tick', []], ['palette', [true]], ['palette', [false]],
    ['setState', ['loading']], ['setState', ['ok']], ['effects', [false]], ['effects', [true]],
    ['idle', [true]], ['idle', [false]],
  ];
};

function typeOf(cdpType) {
  switch (cdpType) {
    case 'Document': return 'html';
    case 'Stylesheet': return 'css';
    case 'Script': return 'js';
    case 'Font': return 'font';
    case 'Image': return 'image';
    default: return 'other';
  }
}

async function measure(browser, server, w, theme) {
  const vp = VP[w];
  const ctx = await browser.newContext(ctxOpts(vp));
  const page = await ctx.newPage();
  const errors = [];
  page.on('console', (m) => m.type() === 'error' && errors.push('console: ' + m.text()));
  page.on('pageerror', (e) => errors.push('pageerror: ' + e.message));
  page.on('requestfailed', (r) => errors.push(`requestfailed: ${r.url()} ${r.failure()?.errorText || ''}`));
  page.on('response', (r) => r.status() >= 400 && errors.push(`http ${r.status()}: ${r.url()}`));

  // Network bytes through CDP: encodedDataLength is what crossed the wire (compressed).
  const cdp = await ctx.newCDPSession(page);
  await cdp.send('Network.enable');
  const reqs = new Map();
  cdp.on('Network.responseReceived', (e) => {
    const r = reqs.get(e.requestId) || {};
    reqs.set(e.requestId, { ...r, type: typeOf(e.type), url: e.response.url });
  });
  cdp.on('Network.dataReceived', (e) => {
    const r = reqs.get(e.requestId) || {};
    reqs.set(e.requestId, { ...r, decoded: (r.decoded || 0) + e.dataLength });
  });
  cdp.on('Network.loadingFinished', (e) => {
    const r = reqs.get(e.requestId) || {};
    reqs.set(e.requestId, { ...r, encoded: e.encodedDataLength });
  });

  const url = pageUrl(server.base, dir, 'index.html', { lang: 'vi', theme, entrance: 0 });
  await page.goto(url, { waitUntil: 'load', timeout: 30000 });
  await settle(page, 300);
  await page.waitForTimeout(3000); // 3 s idle, no interaction

  const dom = await page.evaluate(() => {
    const path = (el) => {
      const parts = [];
      for (let e = el; e && e.nodeType === 1 && parts.length < 4; e = e.parentElement) {
        let s = e.tagName.toLowerCase();
        if (e.id) { s += '#' + e.id; parts.unshift(s); break; }
        if (e.classList.length) s += '.' + [...e.classList].slice(0, 2).join('.');
        parts.unshift(s);
      }
      return parts.join(' > ');
    };
    const de = document.documentElement;
    const anims = document.getAnimations();
    const items = anims.slice(0, 12).map((a) => {
      let timing = {};
      try { timing = a.effect.getComputedTiming(); } catch (e) { /* ignore */ }
      return {
        kind: a.constructor.name,
        name: a.animationName || a.transitionProperty || '',
        state: a.playState,
        infinite: timing.iterations === Infinity,
        target: a.effect && a.effect.target ? path(a.effect.target) : '',
      };
    });
    const vw = innerWidth, vh = innerHeight;
    const glass = [];
    for (const el of document.querySelectorAll('*')) {
      const cs = getComputedStyle(el);
      const bf = cs.backdropFilter || cs.webkitBackdropFilter;
      if (!bf || bf === 'none') continue;
      if (cs.display === 'none' || cs.visibility === 'hidden') continue;
      const r = el.getBoundingClientRect();
      if (r.width > 0 && r.height > 0 && r.bottom > 0 && r.right > 0 && r.top < vh && r.left < vw) glass.push(path(el));
    }
    return {
      overflow: {
        horizontal: de.scrollWidth > de.clientWidth || document.body.scrollWidth > document.body.clientWidth,
        scrollWidth: de.scrollWidth, clientWidth: de.clientWidth,
      },
      animations: {
        total: anims.length,
        running: anims.filter((a) => a.playState === 'running').length,
        infinite: items.filter((i) => i.infinite).length,
        items,
      },
      backdropFilterInViewport: { count: glass.length, elements: glass.slice(0, 12) },
      documentHeight: de.scrollHeight,
    };
  });

  // Assertions added after review D0-2: tabular digits, real group collapse, touch target size.
  const checks = await page.evaluate(async () => {
    const out = {};
    // 1) tabular numerals on the live number: "1111" and "0000" must have the same width.
    const num = document.querySelector('[data-demo="number"]');
    if (num) {
      const probe = num.cloneNode(false);
      probe.removeAttribute('id');
      probe.style.cssText += ';position:absolute;visibility:hidden;white-space:nowrap;display:inline-block';
      num.parentElement.appendChild(probe);
      probe.textContent = '1111'; const w1 = probe.getBoundingClientRect().width;
      probe.textContent = '0000'; const w0 = probe.getBoundingClientRect().width;
      probe.remove();
      out.tabularDigits = { w1111: Math.round(w1 * 10) / 10, w0000: Math.round(w0 * 10) / 10, pass: Math.abs(w1 - w0) < 0.5 };
    } else out.tabularDigits = { pass: false, note: 'no [data-demo="number"]' };
    // 2) collapsing a group must shrink the page or the group itself.
    const toggles = [...document.querySelectorAll('button[aria-expanded="true"][aria-controls]')].filter((b) => {
      const t = document.getElementById(b.getAttribute('aria-controls'));
      return t && t.getBoundingClientRect().height > 120 && !b.closest('dialog,[role=dialog],[popover]');
    });
    if (toggles.length) {
      const b = toggles[0];
      // The group is the nearest section holding both the toggle and its body. A sticky side rail
      // can shrink without shortening the page, so the group's own height counts too.
      const body = document.getElementById(b.getAttribute('aria-controls'));
      let group = b.parentElement;
      while (group && !group.contains(body)) group = group.parentElement;
      group = (group && group.closest('section,aside,[data-group]')) || group;
      const before = document.documentElement.scrollHeight;
      const gBefore = group ? Math.round(group.getBoundingClientRect().height) : 0;
      b.click();
      await new Promise((r) => setTimeout(r, 450));
      const after = document.documentElement.scrollHeight;
      const gAfter = group ? Math.round(group.getBoundingClientRect().height) : 0;
      b.click();
      await new Promise((r) => setTimeout(r, 450));
      out.collapse = { toggle: b.getAttribute('aria-controls'), before, after, groupBefore: gBefore, groupAfter: gAfter,
        pass: after < before - 50 || gAfter < gBefore - 50 };
    } else out.collapse = { pass: false, note: 'no group toggle with aria-controls found' };
    // 3) touch targets (reported at every width; judged at phone widths).
    const small = [];
    let total = 0;
    for (const el of document.querySelectorAll('a[href],button,[role=button],input,select,summary')) {
      const r = el.getBoundingClientRect();
      const cs = getComputedStyle(el);
      if (!r.width || !r.height || cs.visibility === 'hidden' || el.closest('[hidden],[inert]')) continue;
      if (el.closest('p,li') && cs.display === 'inline') continue; // inline links in prose are exempt
      total += 1;
      if (r.width < 44 || r.height < 44) small.push(`${el.tagName.toLowerCase()}${el.id ? '#' + el.id : ''} ${Math.round(r.width)}x${Math.round(r.height)} "${(el.getAttribute('aria-label') || el.textContent || '').trim().slice(0, 24)}"`);
    }
    out.touchTargets = { total, under44: small.length, examples: small.slice(0, 15) };
    return out;
  });

  const weight = { html: 0, css: 0, js: 0, font: 0, image: 0, other: 0, total: 0, requests: 0 };
  const decoded = { html: 0, css: 0, js: 0, font: 0, image: 0, other: 0, total: 0 };
  for (const r of reqs.values()) {
    if (!r.type) continue;
    weight[r.type] += r.encoded || 0;
    weight.total += r.encoded || 0;
    weight.requests += 1;
    decoded[r.type] += r.decoded || 0;
    decoded.total += r.decoded || 0;
  }

  const demoMs = [];
  for (const [name, args] of DEMO_SEQUENCE(theme)) {
    const label = `${name}(${args.map((a) => JSON.stringify(a)).join(',')})`;
    try {
      const ms = await callDemo(page, name, args, 10000);
      demoMs.push({ call: label, ms: Math.round(ms) });
    } catch (e) {
      demoMs.push({ call: label, error: String(e.message).split('\n')[0] });
    }
  }
  await ctx.close();

  return {
    consoleErrors: { count: errors.length, messages: errors.slice(0, 10) },
    ...dom,
    checks,
    transferredBytes: weight,
    decodedBytes: decoded,
    demoCalls: demoMs,
  };
}

async function metricsRun(browser, server) {
  const out = { dir, generated: new Date().toISOString(), note: 'entrance=0, lang=vi; transferred = compressed bytes on the wire (brotli)', results: {} };
  for (const w of [390, 1440]) {
    for (const theme of THEMES) {
      await step(`metrics ${w}-${theme}`, async () => {
        out.results[`${w}-${theme}`] = await measure(browser, server, w, theme);
      });
    }
  }
  fs.writeFileSync(path.join(SHOTS, 'metrics.json'), JSON.stringify(out, null, 2) + '\n');
}

// ---------------------------------------------------------------------------------------------
// clips

// A visible cursor ring (recordVideo does not draw the pointer).
const CURSOR_INIT = `(() => {
  const mk = () => {
    if (document.getElementById('__qd_cursor')) return;
    const d = document.createElement('div');
    d.id = '__qd_cursor';
    d.style.cssText = 'position:fixed;left:0;top:0;width:18px;height:18px;margin:-9px 0 0 -9px;border-radius:50%;' +
      'border:2px solid #fff;background:rgba(255,70,70,.55);box-shadow:0 0 0 1px rgba(0,0,0,.6);pointer-events:none;' +
      'z-index:2147483647;display:none';
    document.documentElement.appendChild(d);
    addEventListener('mousemove', (e) => { d.style.display = 'block'; d.style.transform = 'translate(' + e.clientX + 'px,' + e.clientY + 'px)'; }, true);
    addEventListener('mousedown', () => { d.style.width = d.style.height = '28px'; d.style.margin = '-14px 0 0 -14px'; }, true);
    addEventListener('mouseup', () => { d.style.width = d.style.height = '18px'; d.style.margin = '-9px 0 0 -9px'; }, true);
  };
  document.readyState === 'loading' ? document.addEventListener('DOMContentLoaded', mk) : mk();
})();`;

// Seconds (from `from`) of the first frame that differs from the first one: skips blank leading frames.
function firstChange(webm, from) {
  const W = 64, H = 36, FPS = 25;
  const r = run('ffmpeg', [
    '-v', 'error', '-ss', String(Math.max(0, from)), '-i', webm, '-an',
    '-vf', `fps=${FPS},scale=${W}:${H},format=gray`, '-f', 'rawvideo', '-pix_fmt', 'gray', '-',
  ], { encoding: 'buffer' });
  const buf = r.stdout;
  if (!buf || buf.length < W * H * 2) return from;
  const n = Math.floor(buf.length / (W * H));
  for (let i = 1; i < n; i++) {
    let sum = 0;
    for (let p = 0; p < W * H; p++) sum += Math.abs(buf[i * W * H + p] - buf[p]);
    if (sum / (W * H) > 1.5) return from + Math.max(0, i - 2) / FPS;
  }
  return from;
}

function encodeClip(webm, name, w, start) {
  const mp4 = path.join(CLIPS, `${name}-${w}.mp4`);
  const webp = path.join(CLIPS, `${name}-${w}.webp`);
  const ss = ['-ss', start.toFixed(2)];
  let r = run('ffmpeg', [
    '-y', '-v', 'error', ...ss, '-i', webm, '-an',
    '-c:v', 'libx264', '-crf', '28', '-preset', 'medium', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', mp4,
  ]);
  if (!r.ok) throw new Error('ffmpeg mp4 failed: ' + (r.stderr || '').trim().split('\n').pop());
  const srcW = VP[w].width;
  const tries = [[640, 12, 70], [560, 10, 60], [480, 10, 50], [400, 8, 45], [320, 8, 40]];
  let size = 0;
  for (const [tw, fps, q] of tries) {
    const width = Math.min(tw, srcW);
    r = run('ffmpeg', [
      '-y', '-v', 'error', ...ss, '-i', webm, '-an',
      '-vf', `fps=${fps},scale=${width}:-2:flags=lanczos`,
      '-c:v', 'libwebp_anim', '-quality', String(q), '-compression_level', '4', '-loop', '0', webp,
    ]);
    if (!r.ok) throw new Error('ffmpeg webp failed: ' + (r.stderr || '').trim().split('\n').pop());
    size = fs.statSync(webp).size;
    if (size <= 800 * 1024) break;
  }
  if (size > 800 * 1024) console.log(`       warn: ${name}-${w}.webp is ${kb(size)} (> 800 KB)`);
  return { mp4: fs.statSync(mp4).size, webp: size };
}

// Run `action` in a recording context; `action` gets {page, mark(name)}; marks are seconds since page creation.
async function recordClip(browser, server, name, w, action, { trim = 'mark' } = {}) {
  const vp = VP[w];
  const vdir = fs.mkdtempSync(path.join(TMP, 'vid-'));
  const ctx = await browser.newContext({
    viewport: { width: vp.width, height: vp.height },
    deviceScaleFactor: 1,
    isMobile: vp.isMobile,
    hasTouch: vp.hasTouch,
    recordVideo: { dir: vdir, size: { width: vp.width, height: vp.height } },
  });
  await ctx.addInitScript(CURSOR_INIT);
  const page = await ctx.newPage();
  const t0 = Date.now();
  const marks = {};
  const mark = (k) => { marks[k] = (Date.now() - t0) / 1000; };
  const video = page.video();
  try {
    await action({ page, mark, vp });
  } finally {
    await ctx.close();
  }
  const webm = await video.path();
  let start;
  if (trim === 'firstChange') start = firstChange(webm, marks.nav ?? 0);
  else start = Math.max(0, (marks.action ?? 0) - 0.4);
  return encodeClip(webm, name, w, start);
}

async function load(page, server, params, waitUntil = 'load') {
  await page.goto(pageUrl(server.base, dir, 'index.html', params), { waitUntil, timeout: 30000 });
}

async function demo(page, name, ...args) {
  return callDemo(page, name, args, 10000);
}

async function clipsRun(browser, server) {
  const base = { lang: 'vi', theme: 'light', entrance: 0 };

  const clip = (name, w, action, trimOpt) =>
    step(`clip ${name}-${w}`, () => recordClip(browser, server, name, w, action, trimOpt));

  for (const w of [1440, 390]) {
    // entrance: real first-visit load, recorded from navigation start
    await clip('entrance', w, async ({ page, mark }) => {
      mark('nav');
      await load(page, server, { lang: 'vi', theme: 'light', entrance: 1 }, 'domcontentloaded');
      await page.waitForTimeout(1500);
    }, { trim: 'firstChange' });

    // palette: Ctrl/Cmd+K (fallback demo.palette), type "tet" slowly, ArrowDown, Escape
    await clip('palette', w, async ({ page, mark }) => {
      await load(page, server, base);
      await settle(page, 300);
      mark('action');
      await page.keyboard.press('Control+k');
      await page.waitForTimeout(500);
      const open = await page.evaluate(() => {
        const p = document.querySelector('[data-demo="palette"]');
        if (!p) return false;
        const r = p.getBoundingClientRect();
        const cs = getComputedStyle(p);
        return r.width > 0 && r.height > 0 && cs.visibility !== 'hidden' && cs.display !== 'none' && +cs.opacity > 0;
      });
      if (!open) await demo(page, 'palette', true);
      await page.evaluate(() => {
        const p = document.querySelector('[data-demo="palette"]');
        const input = p && (p.matches('input') ? p : p.querySelector('input,[contenteditable],[role="combobox"]'));
        if (input && document.activeElement !== input) input.focus();
      });
      await page.waitForTimeout(400);
      await page.keyboard.type('tet', { delay: 220 });
      await page.waitForTimeout(500);
      await page.keyboard.press('ArrowDown');
      await page.waitForTimeout(600);
      await page.keyboard.press('Escape');
      await page.waitForTimeout(700);
    });
    if (w === 390) continue; // the remaining clips are 1440 only

    await clip('press', w, async ({ page, mark }) => {
      await load(page, server, base);
      await settle(page, 300);
      mark('action');
      const el = page.locator('[data-demo="press"]').first();
      const box = (await el.count()) ? await el.boundingBox() : null;
      if (box) {
        await page.mouse.move(40, 40);
        await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 14 });
        await page.waitForTimeout(450);
        await page.mouse.down();
        await page.waitForTimeout(180);
        await page.mouse.up();
        await page.waitForTimeout(700);
      } else {
        console.log('       note: [data-demo="press"] missing, using demo.press()');
        await demo(page, 'press');
        await page.waitForTimeout(500);
      }
    });

    await clip('theme', w, async ({ page, mark }) => {
      await load(page, server, base);
      await settle(page, 300);
      mark('action');
      await demo(page, 'setTheme', 'dark');
      await page.waitForTimeout(700);
      await demo(page, 'setTheme', 'light');
      await page.waitForTimeout(700);
    });

    await clip('number', w, async ({ page, mark }) => {
      await load(page, server, base);
      await settle(page, 300);
      mark('action');
      await page.waitForTimeout(300);
      await demo(page, 'tick');
      await page.waitForTimeout(1000);
      await demo(page, 'tick');
      await page.waitForTimeout(800);
    });

    await clip('fx-off', w, async ({ page, mark }) => {
      await load(page, server, { ...base, fx: 'on' });
      await settle(page, 300);
      mark('action');
      const sweep = async () => {
        // zig-zag over the page in ~1 s so every card on screen gets hovered
        const ys = [260, 420, 600, 320];
        let x = 120;
        for (const y of ys) {
          x = x < 700 ? 1320 : 120;
          await page.mouse.move(x, y, { steps: 10 });
          await page.waitForTimeout(40);
        }
      };
      await page.mouse.move(60, 200);
      await sweep();
      await demo(page, 'effects', false);
      await page.waitForTimeout(300);
      await sweep();
      await page.waitForTimeout(400);
    });

    await clip('reduced', w, async ({ page, mark }) => {
      mark('nav');
      await load(page, server, { lang: 'vi', theme: 'light', entrance: 1, reduced: 1 }, 'domcontentloaded');
      await page.waitForTimeout(1500);
    }, { trim: 'firstChange' });

    await clip('idle', w, async ({ page, mark }) => {
      await load(page, server, base);
      await settle(page, 300);
      mark('action');
      await page.mouse.move(700, 450);
      await page.waitForTimeout(300);
      await demo(page, 'idle', true);
      await page.waitForTimeout(1000);
      await page.mouse.move(760, 470, { steps: 5 });
      await page.mouse.move(820, 500, { steps: 5 });
      await page.waitForTimeout(800);
    });
  }
}

// ---------------------------------------------------------------------------------------------
// INDEX.md (built from the files present, so --only runs keep the other half listed)

function caption(rel) {
  const f = path.basename(rel);
  let m;
  const lt = (t) => (t === 'light' ? 'light' : 'dark');
  if ((m = f.match(/^(\d+)-(light|dark)-(vi|en)-full\.webp$/))) return `Full page, ${m[1]} px, ${lt(m[2])}, ${m[3] === 'vi' ? 'Vietnamese' : 'English'}`;
  if ((m = f.match(/^(\d+)-(light|dark)-(vi|en)-fx-off\.png$/))) return `Viewport, ${m[1]} px, ${lt(m[2])}, ${m[3] === 'vi' ? 'Vietnamese' : 'English'}, effects switched off`;
  if ((m = f.match(/^(\d+)-(light|dark)-(vi|en)\.png$/))) return `Viewport, ${m[1]} px, ${lt(m[2])}, ${m[3] === 'vi' ? 'Vietnamese' : 'English'}`;
  if ((m = f.match(/^svc-mixed-(\d+)-(light|dark)\.png$/))) return `Services: one slow, one down, one unknown, ${m[1]} px, ${lt(m[2])}`;
  if ((m = f.match(/^sky-(\w+)-1440\.png$/))) return `Sky slot "${m[1]}", 1440 px, theme auto`;
  if ((m = f.match(/^state-offline-page-1440-(light|dark)\.png$/))) return `Offline state with the page-level banner, 1440 px, ${m[1]}`;
  if ((m = f.match(/^state-(\w+)-(light|dark)\.png$/))) return `Price card in state "${m[1]}", 1440 px, ${m[2]}`;
  if ((m = f.match(/^404-(\d+)-(light|dark)\.png$/))) return `404 page, ${m[1]} px, ${m[2]}`;
  const clipNames = {
    entrance: 'First-visit entrance', press: 'Card press (real mouse)', theme: 'Theme change light to dark and back',
    number: 'Live number change (two ticks)', palette: 'Command palette: open, type "tet", ArrowDown, Escape',
    'fx-off': 'Hover sweep with effects on, then effects off', reduced: 'Entrance with reduced motion',
    idle: 'Idle mode and wake on mouse move',
  };
  if ((m = f.match(/^([\w-]+?)-(\d+)\.(mp4|webp)$/)) && clipNames[m[1]]) {
    return `${clipNames[m[1]]}, ${m[2]} px, ${m[3] === 'mp4' ? 'H.264 video' : 'animated WebP preview'}`;
  }
  if (f === 'metrics.json') return 'Runtime metrics per width and theme (console errors, overflow, animations, backdrop-filter, weight, demo call times)';
  return '';
}

function writeIndex() {
  const lines = [`# ${dir}: screenshots and clips`, '', 'Generated by `docs/mockups/tools/capture.mjs`. Do not edit by hand.', ''];
  const section = (title, folder, rel) => {
    const files = fs.existsSync(folder) ? fs.readdirSync(folder).filter((f) => !f.startsWith('.') && f !== 'INDEX.md').sort() : [];
    lines.push(`## ${title}`, '');
    if (!files.length) lines.push('(none yet)', '');
    else {
      lines.push('| File | Size | Caption |', '|---|---|---|');
      for (const f of files) {
        const size = fs.statSync(path.join(folder, f)).size;
        lines.push(`| [${f}](${rel}${f}) | ${kb(size)} | ${caption(f)} |`);
      }
      lines.push('');
    }
  };
  section('Screenshots', SHOTS, '');
  section('Clips', CLIPS, '../clips/');
  fs.writeFileSync(path.join(SHOTS, 'INDEX.md'), lines.join('\n'));
}

// ---------------------------------------------------------------------------------------------

const t0 = Date.now();
const server = await startServer(ROOT);
console.log(`Serving ${ROOT} at ${server.base}; capturing ${dir} (${opts.only || 'shots + clips'})`);
const browser = await pw.chromium.launch();
try {
  if (opts.only !== 'clips') {
    await shotsRun(browser, server);
    await metricsRun(browser, server);
  }
  if (opts.only !== 'shots') await clipsRun(browser, server);
} finally {
  await browser.close().catch(() => {});
  await server.close();
  await step('write INDEX.md', async () => writeIndex());
  fs.rmSync(TMP, { recursive: true, force: true });
}
console.log(`Done in ${((Date.now() - t0) / 1000).toFixed(1)} s; ${failures.length} failed step(s).`);
for (const f of failures) console.log(`  - ${f.step}: ${f.error}`);
process.exit(failures.length ? 2 : 0);
