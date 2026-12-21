#!/usr/bin/env node
// RQ-05 glass bench: measures frosted glass, SVG displacement through
// backdrop-filter and a pre-rendered backdrop on one page (bench.html) in
// headless Chromium. The method follows ../rq-04/bench.cjs.
//
//   node bench.cjs                         all configurations, 5 runs each -> results.json
//   node bench.cjs --runs 1 --only frosted quick check; --only = comma-separated id parts
//   node bench.cjs --out /tmp/x.json
//   node bench.cjs --visual                no timing: how much refraction changes the
//                                          picture (pixel difference) -> visual.json
//   node bench.cjs --visual --shots DIR    also writes the compared PNG clips to DIR
//   node bench.cjs --fallbacks             no timing: with every surface asked to refract,
//                                          emulate each user preference and print what is
//                                          left of the glass
//
// results.json is the first batch (every configuration except refract-today-png, added
// after it). results-batch2.json compares the map forms inside one round-robin:
//   --runs 3 --only solid,frosted-phone,frosted-desktop,refract-today-phone,refract-today-desktop,refract-today-png,refract-today-turb
//
// Needs Playwright with its Chromium (`require('playwright')`; set NODE_PATH to
// tests/browser/node_modules when run from here). Linux for the /proc readings.
//
// Every page is served with the page policy of crates/qplat-web/src/security.rs
// (style-src 'self', img-src 'self', Trusted Types enforced); a run fails on any
// console error, so the measured form is also the CSP-clean form.
//
// Phases of one run (each one is its own CDP trace):
//   load    navigate, wait for load + 2 frames + 800 ms
//   open    (palette configurations) close and open the palette twice; wall time to pixels
//   scroll  60 animation frames, 20 CSS px each, then back to the top
//   hover   pointer over the four tiles inside the Today card (or the palette rows),
//           then over four solid tiles outside any glass
//   idle    2 s without input
//   theme   light -> dark -> light; wall time from the switch to the drawn frame
// One extra untimed pass per configuration reads the compositor's layer list.
//
// The browser is started with --force-device-scale-factor (RQ-04 trap 1).

'use strict';
const fs = require('fs');
const http = require('http');
const os = require('os');
const path = require('path');
const { chromium } = require('playwright');

const args = process.argv.slice(2);
const arg = (name, fallback) => {
  const i = args.indexOf('--' + name);
  return i >= 0 ? args[i + 1] : fallback;
};
const RUNS = +arg('runs', 5);
const ONLY = arg('only', '').split(',');
const VISUAL = args.includes('--visual');
const SHOTS = arg('shots', '');
const FALLBACKS = args.includes('--fallbacks');
const OUT = path.resolve(arg('out', path.join(__dirname, VISUAL ? 'visual.json' : 'results.json')));
const IDLE_MS = 2000;
const SCROLL_STEPS = 60;
const SCROLL_DY = 20;

const VIEWPORTS = {
  phone: { viewport: { width: 390, height: 844 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true },
  desktop: { viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2 },
};

// Glass surfaces at rest: header + Today (2). Palette configurations add the third.
const MODES = [
  ['solid', 'mode=solid'], // no backdrop-filter at all: the "effects off" reference
  ['frosted', 'mode=frosted'], // (a) what web/css/glass.css does today
  ['refract-today', 'mode=refract&refract=today&map=asset'], // (b) Today refracts, header frosted
  ['refract-today-png', 'mode=refract&refract=today&map=png'], // (b) one bitmap map of the card's desktop size (batch 2 only)
  ['refract-today-turb', 'mode=refract&refract=today&map=turb'], // (b) map from feTurbulence, no asset
  ['refract-today-svgchain', 'mode=refract&refract=today&map=svgchain'], // (b) blur and saturate inside the SVG filter
  ['refract-hdr', 'mode=refract&refract=hdr&map=asset'], // (b) header refracts, Today frosted
  ['refract-both', 'mode=refract&refract=today,hdr&map=asset'], // (b) two refracting surfaces
  ['prerender', 'mode=prerender'], // (c) Today: second scene instance + filter: blur(); header frosted
  ['prerender-lens', 'mode=prerender&map=asset'], // (c) the same with the displacement filter in `filter`
  ['frosted-pal', 'mode=frosted&palette=open', true], // (a) three surfaces
  ['refract-pal', 'mode=refract&refract=pal&map=asset&palette=open', true], // (b) palette refracts
];
const CONFIGS = [];
for (const view of Object.keys(VIEWPORTS)) {
  for (const [name, query, palette] of MODES) CONFIGS.push({ id: `${name}-${view}`, view, query, palette: !!palette });
}

const TRACE_CATEGORIES = [
  'devtools.timeline',
  'disabled-by-default-devtools.timeline',
  'disabled-by-default-devtools.timeline.frame',
  'blink.user_timing', // performance.mark() at a theme switch or palette toggle
  'viz', // the display compositor's own draw (Display::DrawAndSwap): backdrop filters run there
];

// ---------------------------------------------------------------- static server
// The page policy of qdash (crates/qplat-web/src/security.rs), without the
// config-driven origins and the report endpoints. 'self' only: the bench page has
// no inline script, so no hash is needed.
const PAGE_CSP = [
  "default-src 'none'", "script-src 'self'", "style-src 'self'", "img-src 'self'", "font-src 'self'",
  "connect-src 'self'", "frame-src 'none'", "worker-src 'self'", "manifest-src 'self'", "form-action 'self'",
  "base-uri 'none'", "frame-ancestors 'none'", "require-trusted-types-for 'script'", 'trusted-types qdash-sw',
].join('; ');
const OTHER_CSP = "default-src 'none'; frame-ancestors 'none'";
const TYPES = { '.html': 'text/html; charset=utf-8', '.css': 'text/css', '.js': 'text/javascript', '.svg': 'image/svg+xml', '.png': 'image/png' };
function serve() {
  const server = http.createServer((req, res) => {
    const name = path.basename(new URL(req.url, 'http://x').pathname);
    const file = path.join(__dirname, name);
    const ext = path.extname(name);
    if (!TYPES[ext] || !fs.existsSync(file)) {
      res.writeHead(404).end();
      return;
    }
    res.writeHead(200, {
      'content-type': TYPES[ext],
      'cache-control': 'no-store',
      'content-security-policy': ext === '.html' ? PAGE_CSP : OTHER_CSP,
      'x-content-type-options': 'nosniff',
    });
    res.end(fs.readFileSync(file));
  });
  return new Promise((resolve) => server.listen(0, '127.0.0.1', () => resolve(server)));
}

// ---------------------------------------------------------------- trace helpers
async function traced(session, work) {
  const events = [];
  const collect = (chunk) => { for (const event of chunk.value) events.push(event); };
  session.on('Tracing.dataCollected', collect);
  await session.send('Tracing.start', {
    transferMode: 'ReportEvents',
    traceConfig: { includedCategories: TRACE_CATEGORIES, excludedCategories: ['*'] },
  });
  const result = await work();
  const complete = new Promise((resolve) => session.once('Tracing.tracingComplete', resolve));
  await session.send('Tracing.end');
  await complete;
  session.off('Tracing.dataCollected', collect);
  return { events, result };
}

// Sum of the complete events on one thread that are not nested in another one.
function topLevelMs(list) {
  list.sort((a, b) => a.ts - b.ts);
  let end = -1;
  let total = 0;
  for (const event of list) {
    if (event.ts >= end) {
      total += event.dur;
      end = event.ts + event.dur;
    }
  }
  return total / 1000;
}

// One trace -> the numbers of the report, in ms of thread time inside traced events.
//   paint      PrePaint + Paint + Layerize + Commit on the renderer main thread
//   raster     RasterTask (+ image decode) on the raster workers
//   composite  renderer compositor thread + display compositor (viz). Without a GPU
//              the display compositor applies backdrop filters on the CPU, once per
//              drawn frame that touches them: this column is where glass costs.
//   main       everything on the renderer main thread
//   cpu        main + raster workers + composite
//   draw       Display::DrawAndSwap in the display compositor: count and total ms
function summarize(events, rendererPid) {
  const threadName = {};
  const processName = {};
  for (const event of events) {
    if (event.ph !== 'M') continue;
    if (event.name === 'thread_name') threadName[event.pid + ':' + event.tid] = event.args.name;
    if (event.name === 'process_name') processName[event.pid] = event.args.name;
  }
  const named = {};
  const perThread = {};
  let frames = 0;
  let draws = 0;
  let draw = 0;
  for (const event of events) {
    const inRenderer = event.pid === rendererPid;
    if (inRenderer && event.name === 'DrawFrame') frames++;
    if (event.ph !== 'X' || !event.dur) continue;
    const thread = threadName[event.pid + ':' + event.tid] || '';
    if (thread.includes('Perfetto') || thread.includes('IOThread')) continue;
    const inGpu = processName[event.pid] === 'GPU Process';
    if (!inRenderer && !inGpu) continue;
    if (inGpu && event.name === 'Display::DrawAndSwap') { draws++; draw += event.dur / 1000; }
    if (inRenderer) named[event.name] = (named[event.name] || 0) + event.dur / 1000;
    const group = inGpu ? 'viz'
      : thread === 'CrRendererMain' ? 'main'
      : thread === 'Compositor' ? 'compositor'
      : 'workers';
    const key = group + '|' + event.pid + ':' + event.tid;
    (perThread[key] = perThread[key] || []).push(event);
  }
  const group = { main: 0, compositor: 0, workers: 0, viz: 0 };
  for (const key of Object.keys(perThread)) group[key.split('|')[0]] += topLevelMs(perThread[key]);
  const n = (name) => named[name] || 0;
  const paint = n('PrePaint') + n('Paint') + n('Layerize') + n('Commit');
  const raster = n('RasterTask') + n('ImageDecodeTask');
  const composite = group.compositor + group.viz;
  return { paint, raster, composite, main: group.main, cpu: group.main + group.workers + composite, draw, frames, draws };
}

// Wall time from each performance.mark(name) to the end of the display compositor's
// draw of the frame that shows the change: mark -> next tree activation in the
// renderer -> next DrawFrame -> end of the next Display::DrawAndSwap.
function toPixels(events, rendererPid, name) {
  const timeline = events.filter((e) => e.pid === rendererPid).sort((a, b) => a.ts - b.ts);
  const swaps = events.filter((e) => e.name === 'Display::DrawAndSwap' && e.ph === 'X').sort((a, b) => a.ts - b.ts);
  const out = [];
  timeline.forEach((event, index) => {
    if (event.name !== name) return;
    const activated = timeline.findIndex((e, i) => i > index && e.name === 'ActivateLayerTree');
    const drawn = timeline.find((e, i) => activated > 0 && i > activated && e.name === 'DrawFrame');
    const swap = drawn && swaps.find((e) => e.ts >= drawn.ts);
    if (swap) out.push((swap.ts + swap.dur - event.ts) / 1000);
  });
  return out;
}

const round = (value) => Math.round(value * 100) / 100;
const mean = (list) => (list.length ? list.reduce((a, b) => a + b, 0) / list.length : NaN);
const twoFrames = () => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));

function prefix(name, values) {
  const result = {};
  for (const [key, value] of Object.entries(values)) {
    result[name + key[0].toUpperCase() + key.slice(1) + (/^(frames|draws)$/.test(key) ? '' : 'Ms')] = value;
  }
  return result;
}

function procPssMb(pid) {
  try {
    return +/^Pss:\s+(\d+)/m.exec(fs.readFileSync(`/proc/${pid}/smaps_rollup`, 'utf8'))[1] / 1024;
  } catch {
    return NaN;
  }
}

// ---------------------------------------------------------------- one run
const launch = (view) => chromium.launch({
  args: ['--force-device-scale-factor=' + VIEWPORTS[view].deviceScaleFactor],
});

async function open(browser, config, origin, theme = 'light') {
  const context = await browser.newContext(VIEWPORTS[config.view]);
  const page = await context.newPage();
  const session = await context.newCDPSession(page);
  const errors = [];
  page.on('pageerror', (error) => errors.push(error.message));
  page.on('console', (message) => { if (message.type() === 'error') errors.push(message.text()); });
  const url = `${origin}/bench.html?${config.query}&theme=${theme}`;
  return { page, session, errors, url };
}

const centres = (page, selector, count) => page.evaluate(([sel, n]) =>
  [...document.querySelectorAll(sel)].slice(0, n).map((el) => {
    const r = el.getBoundingClientRect();
    return [r.left + r.width / 2, r.top + r.height / 2];
  }), [selector, count]);

async function runOnce(config, origin) {
  const browser = await launch(config.view);
  try {
    const { page, session, errors, url } = await open(browser, config, origin);
    const out = {};

    // ---- load
    const load = await traced(session, async () => {
      await page.goto(url, { waitUntil: 'load' });
      await page.evaluate(twoFrames);
      await page.waitForTimeout(800);
    });
    const rendererPid = (load.events.find((e) => e.name === 'ParseHTML') || {}).pid;
    Object.assign(out, prefix('load', summarize(load.events, rendererPid)));
    Object.assign(out, await page.evaluate(() => new Promise((resolve) => {
      const paints = Object.fromEntries(performance.getEntriesByType('paint').map((e) => [e.name, e.startTime]));
      new PerformanceObserver((list) => {
        const entries = list.getEntries();
        resolve({ fcpMs: paints['first-contentful-paint'], lcpMs: entries[entries.length - 1].startTime });
      }).observe({ type: 'largest-contentful-paint', buffered: true });
    })));
    out.rendererPssMb = procPssMb(rendererPid);

    // ---- palette: close, open, close, open
    if (config.palette) {
      const toggled = await traced(session, async () => {
        for (const state of [false, true, false, true]) {
          await page.evaluate((value) => {
            performance.mark(value ? 'lg-open' : 'lg-close');
            window.__lg.setPalette(value);
          }, state);
          await page.waitForTimeout(350);
        }
      });
      out.openToPixelsMs = mean(toPixels(toggled.events, rendererPid, 'lg-open'));
    }

    // ---- scroll
    const scroll = await traced(session, async () => {
      const wall = await page.evaluate(([steps, dy]) => new Promise((resolve) => {
        const start = performance.now();
        let i = 0;
        const tick = () => {
          if (i++ >= steps) { resolve(performance.now() - start); return; }
          scrollBy(0, dy);
          requestAnimationFrame(tick);
        };
        requestAnimationFrame(tick);
      }), [SCROLL_STEPS, SCROLL_DY]);
      await page.waitForTimeout(300);
      return wall;
    });
    Object.assign(out, prefix('scroll', summarize(scroll.events, rendererPid)));
    out.scrollWallMs = scroll.result; // 60 frames at 60 Hz = 1000 ms
    await page.evaluate(() => scrollTo(0, 0));
    await page.evaluate(twoFrames);
    await page.waitForTimeout(300);

    // ---- hover: inside the glass, then outside
    const inside = await centres(page, config.palette ? '.pal .row' : '.today .tile', 4);
    const outside = config.palette ? [] : await centres(page, '.tile--solid', 4);
    const hover = await traced(session, async () => {
      for (const [x, y] of [...inside, ...outside]) {
        await page.mouse.move(x, y, { steps: 4 });
        await page.waitForTimeout(80);
      }
      await page.mouse.move(2, VIEWPORTS[config.view].viewport.height - 2);
      await page.waitForTimeout(200);
    });
    Object.assign(out, prefix('hover', summarize(hover.events, rendererPid)));

    // ---- idle
    const idle = await traced(session, () => page.waitForTimeout(IDLE_MS));
    Object.assign(out, prefix('idle', summarize(idle.events, rendererPid)));
    out.idleAnimations = await page.evaluate(() => document.getAnimations().length);

    // ---- theme switch, twice
    const theme = await traced(session, async () => {
      for (const next of ['dark', 'light']) {
        await page.evaluate((value) => {
          performance.mark('lg-theme');
          window.__lg.setTheme(value);
        }, next);
        await page.waitForTimeout(450);
      }
    });
    const themeSum = summarize(theme.events, rendererPid);
    for (const key of Object.keys(themeSum)) themeSum[key] /= 2;
    Object.assign(out, prefix('theme', themeSum));
    out.themeToPixelsMs = mean(toPixels(theme.events, rendererPid, 'lg-theme'));

    if (errors.length) throw new Error(`${config.id}: page errors: ${errors.join('; ')}`);
    return out;
  } finally {
    await browser.close();
  }
}

// Untimed pass: the compositor's own layer list at rest (cc snapshots in the trace).
async function census(config, origin) {
  const browser = await launch(config.view);
  try {
    const { page, session, url } = await open(browser, config, origin);
    const events = [];
    session.on('Tracing.dataCollected', (chunk) => { for (const event of chunk.value) events.push(event); });
    await session.send('Tracing.start', {
      transferMode: 'ReportEvents',
      traceConfig: { includedCategories: ['devtools.timeline', 'disabled-by-default-devtools.timeline.layers'], excludedCategories: ['*'] },
    });
    await page.goto(url, { waitUntil: 'load' });
    await page.evaluate(twoFrames);
    await page.waitForTimeout(500);
    await page.evaluate(() => { document.body.dataset.census = '1'; }); // forces one last frame and snapshot
    await page.evaluate(twoFrames);
    const dom = await page.evaluate(() => ({
      nodes: document.querySelectorAll('*').length,
      backdropFilters: [...document.querySelectorAll('*')].filter((el) => {
        const r = el.getBoundingClientRect();
        return getComputedStyle(el).backdropFilter !== 'none' && r.width > 0 && r.bottom > 0 && r.top < innerHeight;
      }).length,
    }));
    const complete = new Promise((resolve) => session.once('Tracing.tracingComplete', resolve));
    await session.send('Tracing.end');
    await complete;
    const rendererPid = events.find((e) => e.name === 'ParseHTML').pid;
    const snapshots = events
      .filter((e) => e.pid === rendererPid && e.name.startsWith('LayerTreeHostImpl') && e.args && e.args.snapshot)
      .sort((a, b) => a.ts - b.ts)
      .map((e) => e.args.snapshot.active_tree.layers);
    const last = snapshots[snapshots.length - 1];
    const drawing = last.filter((l) => l.draws_content);
    return {
      drawingLayers: drawing.length,
      layerList: drawing.map((l) => `${l.layer_name.replace(/^Layout\w+ (\([^)]*\) )?/, '')} ${l.bounds.width}x${l.bounds.height}`),
      tileMemMb: round(last.reduce((sum, l) => sum + (l.gpu_memory_usage || 0), 0) / 1048576),
      backdropFilters: dom.backdropFilters,
      domNodes: dom.nodes,
    };
  } finally {
    await browser.close();
  }
}

function median(values) {
  const sorted = values.filter((v) => Number.isFinite(v)).sort((a, b) => a - b);
  if (!sorted.length) return null;
  const mid = sorted.length >> 1;
  return round(sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2);
}

async function environment() {
  const probe = await launch('desktop');
  const info = await (await probe.newBrowserCDPSession()).send('SystemInfo.getInfo');
  const env = {
    date: new Date().toISOString(),
    chromium: probe.version(),
    headless: true,
    glRenderer: info.gpu.auxAttributes.glRenderer,
    gpuCompositing: info.gpu.featureStatus.gpu_compositing,
    rasterization: info.gpu.featureStatus.rasterization,
    cpu: os.cpus()[0].model,
    cores: os.cpus().length,
    node: process.version,
    playwright: require('playwright/package.json').version,
  };
  await probe.close();
  return env;
}

const compact = (document) => JSON.stringify(document, null, 1)
  .replace(/\[\n\s+([^\[\]{}]*?)\n\s+\]/g, (m, body) => '[' + body.replace(/\s*\n\s*/g, ' ') + ']')
  .replace(/\{\n\s+([^\[\]{}]*?)\n\s+\}/g, (m, body) => '{ ' + body.replace(/\s*\n\s*/g, ' ') + ' }');

// ---------------------------------------------------------------- visual pass
// How different is a refracting surface from the frosted one? Clips of the same
// surface are compared pixel by pixel in a blank page (no dependency): share of
// pixels whose largest channel difference is above 8/255, and the mean difference.
const DIFF = async ([a, b]) => {
  const load = (src) => new Promise((resolve) => { const img = new Image(); img.onload = () => resolve(img); img.src = src; });
  const [ia, ib] = await Promise.all([load(a), load(b)]);
  const data = (img) => {
    const canvas = new OffscreenCanvas(img.width, img.height);
    const ctx = canvas.getContext('2d');
    ctx.drawImage(img, 0, 0);
    return ctx.getImageData(0, 0, img.width, img.height).data;
  };
  const da = data(ia);
  const db = data(ib);
  let changed = 0;
  let sum = 0;
  for (let i = 0; i < da.length; i += 4) {
    const d = Math.max(Math.abs(da[i] - db[i]), Math.abs(da[i + 1] - db[i + 1]), Math.abs(da[i + 2] - db[i + 2]));
    if (d > 8) changed++;
    sum += d;
  }
  const pixels = da.length / 4;
  return { changedPct: Math.round(changed / pixels * 10000) / 100, meanDiff: Math.round(sum / pixels * 100) / 100 };
};

async function visual(origin) {
  // surface, selector, state of the page, what lies behind it
  const CASES = [
    ['today', '.today', { scroll: 0 }, 'scene'],
    ['hdr', '.hdr', { scroll: 0 }, 'scene'],
    ['hdr', '.hdr', { scrollTo: '.cards', offset: 40 }, 'cards'],
    ['pal', '.pal', { scroll: 0, palette: true }, 'scene and tiles'],
    ['pal', '.pal', { scrollTo: '.cards', offset: 40, palette: true }, 'cards'],
  ];
  const results = [];
  for (const view of Object.keys(VIEWPORTS)) {
    const browser = await launch(view);
    const blank = await (await browser.newContext()).newPage();
    for (const theme of ['light', 'dark']) {
      for (const [surface, selector, state, behind] of CASES) {
        for (const blur of ['18', '6', '0']) {
          const shots = {};
          for (const mode of ['frosted', 'refract']) {
            const query = `mode=${mode}&refract=${surface}&map=asset&blur=${blur}${state.palette ? '&palette=open' : ''}`;
            const { page, errors, url } = await open(browser, { view, query }, origin, theme);
            await page.goto(url, { waitUntil: 'load' });
            if (state.scrollTo) {
              await page.evaluate(([sel, offset]) => scrollTo(0, document.querySelector(sel).offsetTop + offset), [state.scrollTo, state.offset]);
            }
            await page.evaluate(twoFrames);
            await page.waitForTimeout(300);
            const box = await page.locator(selector).boundingBox();
            const png = await page.screenshot({ clip: box });
            if (errors.length) throw new Error(errors.join('; '));
            shots[mode] = png;
            if (SHOTS) fs.writeFileSync(path.join(SHOTS, `${view}-${theme}-${surface}-${behind.split(' ')[0]}-b${blur}-${mode}.png`), png);
            await page.context().close();
          }
          const diff = await blank.evaluate(DIFF, [shots.frosted, shots.refract].map((png) => 'data:image/png;base64,' + png.toString('base64')));
          results.push({ view, theme, surface, behind, blurPx: +blur, ...diff });
          process.stderr.write(`visual ${view} ${theme} ${surface} over ${behind} blur ${blur}: ${diff.changedPct} %\n`);
        }
      }
    }
    await browser.close();
  }
  return results;
}

// ---------------------------------------------------------------- fallbacks pass
async function fallbacks(origin) {
  const browser = await launch('desktop');
  const cases = [
    ['no preference', []],
    ['prefers-reduced-transparency: reduce', [{ name: 'prefers-reduced-transparency', value: 'reduce' }]],
    ['prefers-contrast: more', [{ name: 'prefers-contrast', value: 'more' }]],
    ['forced-colors: active', [{ name: 'forced-colors', value: 'active' }]],
  ];
  let failed = 0;
  for (const [label, features] of cases) {
    const { page, session, url } = await open(browser, { view: 'desktop', query: 'mode=refract&refract=today,hdr,pal&map=asset&palette=open' }, origin);
    await session.send('Emulation.setEmulatedMedia', { features });
    await page.goto(url, { waitUntil: 'load' });
    const state = await page.evaluate(() => {
      const lenses = [...document.querySelectorAll('.lg > .lg__lens')].filter((el) => getComputedStyle(el).display !== 'none');
      const alpha = (colour) => { const m = /rgba?\(([^)]+)\)/.exec(colour)[1].split(/[ ,/]+/); return m.length > 3 ? +m[3] : 1; };
      return {
        lenses: lenses.length,
        refracting: lenses.filter((el) => getComputedStyle(el).backdropFilter.includes('url(')).length,
        opaque: [...document.querySelectorAll('.lg')].filter((el) => alpha(getComputedStyle(el).backgroundColor) === 1).length,
      };
    });
    const ok = features.length ? state.lenses === 0 && state.opaque === 3 : state.refracting === 3;
    if (!ok) failed++;
    console.log(`${ok ? 'PASS' : 'FAIL'} ${label}: lenses drawn ${state.lenses}, of them refracting ${state.refracting}, surfaces with an opaque background ${state.opaque} of 3`);
    await page.context().close();
  }
  await browser.close();
  return failed;
}

// ---------------------------------------------------------------- main
(async () => {
  const server = await serve();
  const origin = `http://127.0.0.1:${server.address().port}`;
  const env = await environment();

  if (FALLBACKS) {
    const failed = await fallbacks(origin);
    server.close();
    process.exit(failed ? 1 : 0);
  }

  if (VISUAL) {
    const results = await visual(origin);
    server.close();
    fs.writeFileSync(OUT, compact({
      note: 'RQ-05 visual pass: refract against frosted on the same surface. changedPct = share of pixels whose largest channel difference is above 8/255; meanDiff in 0..255. See ../../RQ-05.md.',
      environment: env,
      results,
    }) + '\n');
    process.stderr.write(`wrote ${OUT}\n`);
    return;
  }

  const configs = CONFIGS.filter((c) => ONLY.some((part) => c.id.includes(part)));
  // Round-robin over the configurations so drift of the machine hits all of them alike.
  const raw = Object.fromEntries(configs.map((c) => [c.id, []]));
  for (let run = 0; run < RUNS; run++) {
    for (const config of configs) {
      raw[config.id].push(await runOnce(config, origin));
      process.stderr.write(`run ${run + 1}/${RUNS} ${config.id}\n`);
    }
  }
  const layers = {};
  for (const config of configs) layers[config.id] = await census(config, origin);
  server.close();

  const results = {};
  for (const config of configs) {
    const keys = Object.keys(raw[config.id][0]);
    results[config.id] = {
      query: config.query,
      layers: layers[config.id],
      median: Object.fromEntries(keys.map((k) => [k, median(raw[config.id].map((r) => r[k]))])),
      runs: Object.fromEntries(keys.map((k) => [k, raw[config.id].map((r) => round(r[k]))])),
    };
  }
  fs.writeFileSync(OUT, compact({
    note: 'RQ-05 glass bench. Times in ms, memory in MiB. median = median of runs. See ../../RQ-05.md.',
    environment: env,
    protocol: { runs: RUNS, idleMs: IDLE_MS, scrollSteps: SCROLL_STEPS, scrollDyPx: SCROLL_DY, viewports: VIEWPORTS, traceCategories: TRACE_CATEGORIES, pageCsp: PAGE_CSP },
    results,
  }) + '\n');
  process.stderr.write(`wrote ${OUT}\n`);
})().catch((error) => {
  console.error(error);
  process.exit(1);
});
