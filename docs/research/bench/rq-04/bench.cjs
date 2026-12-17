#!/usr/bin/env node
// RQ-04 sky bench: measures the three sky prototypes in headless Chromium.
//
//   node bench.cjs                      all configurations, 5 runs each, writes results.json
//   node bench.cjs --runs 1 --only css  quick check; --only filters by configuration id
//   node bench.cjs --out /tmp/x.json    write somewhere else
//
// Needs Playwright with its Chromium (`require('playwright')`); nothing else.
// Each run starts a fresh browser, so process memory is comparable between runs.
// Phases of one run (each one is its own CDP trace):
//   load   navigate, wait for load + 2 frames + 1 s
//   star   (star configurations only) one shooting-star flight
//   idle   5 s without input
//   theme  light -> dark -> light; numbers are reported per switch
// Linux only for the /proc readings (CPU ticks, PSS); they are skipped elsewhere.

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
const ONLY = arg('only', '');
const OUT = path.resolve(arg('out', path.join(__dirname, 'results.json')));
const IDLE_MS = 5000;

const VIEWPORTS = {
  phone: { viewport: { width: 390, height: 844 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true },
  desktop: { viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2 },
};

const CONFIGS = [];
for (const view of Object.keys(VIEWPORTS)) {
  for (const tech of ['css', 'svg', 'canvas']) {
    for (const slot of ['noon', 'night']) CONFIGS.push({ id: `${tech}-${slot}-${view}`, tech, slot, view, query: '' });
    CONFIGS.push({ id: `${tech}-night-star-${view}`, tech, slot: 'night', view, query: '&star=1', star: true });
  }
  // A canvas whose backing store is capped at 1 device pixel per CSS pixel.
  CONFIGS.push({ id: `canvas-dpr1-night-${view}`, tech: 'canvas', slot: 'night', view, query: '&dpr=1' });
}

const TRACE_CATEGORIES = [
  'devtools.timeline',
  'disabled-by-default-devtools.timeline',
  'disabled-by-default-devtools.timeline.frame',
];

// ---------------------------------------------------------------- static server
const TYPES = { '.html': 'text/html; charset=utf-8', '.css': 'text/css', '.js': 'text/javascript' };
function serve() {
  const server = http.createServer((req, res) => {
    const name = path.basename(new URL(req.url, 'http://x').pathname);
    const file = path.join(__dirname, name);
    if (!TYPES[path.extname(name)] || !fs.existsSync(file)) {
      res.writeHead(404).end();
      return;
    }
    res.writeHead(200, { 'content-type': TYPES[path.extname(name)], 'cache-control': 'no-store' });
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

// Turns one trace into the numbers of the report. All values are milliseconds of
// thread time inside traced events, summed over threads.
//   paint      PrePaint + Paint + Layerize + Commit on the renderer main thread
//   raster     RasterTask (+ image decode) on the raster workers
//   composite  renderer compositor thread + display compositor (viz) and GPU main thread
//   main       everything on the renderer main thread (script, style, layout, paint, GC)
//   cpu        main + raster workers + composite: all rendering-related work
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
  let mainFrames = 0;
  for (const event of events) {
    const inRenderer = event.pid === rendererPid;
    if (inRenderer && event.name === 'DrawFrame') frames++;
    if (inRenderer && event.name === 'BeginMainThreadFrame') mainFrames++;
    if (event.ph !== 'X' || !event.dur) continue;
    const thread = threadName[event.pid + ':' + event.tid] || '';
    if (thread.includes('Perfetto') || thread.includes('IOThread')) continue; // tracing and IPC plumbing
    const inGpu = processName[event.pid] === 'GPU Process';
    if (!inRenderer && !inGpu) continue;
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
  return {
    paint, raster, composite, prc: paint + raster + composite,
    commit: n('Commit'), style: n('UpdateLayoutTree'), layout: n('Layout'),
    main: group.main, cpu: group.main + group.workers + composite,
    frames, mainFrames,
  };
}

function procStat(pid) {
  try {
    const stat = fs.readFileSync(`/proc/${pid}/stat`, 'utf8');
    const fields = stat.slice(stat.lastIndexOf(')') + 2).split(' ');
    const cpuMs = (+fields[11] + +fields[12]) * 10; // utime + stime, 100 Hz ticks
    const rollup = fs.readFileSync(`/proc/${pid}/smaps_rollup`, 'utf8');
    const pssKb = +/^Pss:\s+(\d+)/m.exec(rollup)[1];
    return { cpuMs, pssMb: pssKb / 1024 };
  } catch {
    return { cpuMs: NaN, pssMb: NaN };
  }
}

const twoFrames = () => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));

// ---------------------------------------------------------------- one run
async function runOnce(config, origin) {
  const browser = await chromium.launch();
  try {
    const browserSession = await browser.newBrowserCDPSession();
    const context = await browser.newContext(VIEWPORTS[config.view]);
    const page = await context.newPage();
    const session = await context.newCDPSession(page);
    const errors = [];
    page.on('pageerror', (error) => errors.push(error.message));
    await session.send('Performance.enable');
    let layers = [];
    let peakLayers = 0;
    session.on('LayerTree.layerTreeDidChange', (event) => {
      if (!event.layers) return;
      layers = event.layers;
      peakLayers = Math.max(peakLayers, layers.length);
    });
    await session.send('LayerTree.enable');

    const url = `${origin}/sky-${config.tech}.html?slot=${config.slot}&theme=light${config.query}`;
    const out = {};

    // ---- load
    const load = await traced(session, async () => {
      await page.goto(url, { waitUntil: 'load' });
      await page.evaluate(twoFrames);
      await page.waitForTimeout(1000);
    });
    const rendererPid = (load.events.find((e) => e.name === 'ParseHTML') || {}).pid;
    const gpuPid = ((await browserSession.send('SystemInfo.getProcessInfo')).processInfo.find((p) => p.type === 'GPU') || {}).id;
    Object.assign(out, prefix('load', summarize(load.events, rendererPid)));
    Object.assign(out, await page.evaluate(() => new Promise((resolve) => {
      const paints = Object.fromEntries(performance.getEntriesByType('paint').map((e) => [e.name, e.startTime]));
      new PerformanceObserver((list) => {
        const entries = list.getEntries();
        resolve({ fpMs: paints['first-paint'], fcpMs: paints['first-contentful-paint'], lcpMs: entries[entries.length - 1].startTime });
      }).observe({ type: 'largest-contentful-paint', buffered: true });
    })));
    const metrics = Object.fromEntries((await session.send('Performance.getMetrics')).metrics.map((m) => [m.name, m.value]));
    out.loadScriptMs = metrics.ScriptDuration * 1000;
    out.domNodes = metrics.Nodes;
    out.jsHeapMb = metrics.JSHeapUsedSize / 1048576;
    out.layers = layers.length;
    out.layersDrawing = layers.filter((l) => l.drawsContent).length;
    // Same estimate as the DevTools Layers panel: 4 bytes per pixel of every drawing layer.
    out.layerMemMb = layers.filter((l) => l.drawsContent).reduce((sum, l) => sum + l.width * l.height * 4, 0) / 1048576;
    out.rendererPssMb = procStat(rendererPid).pssMb;
    out.gpuProcPssMb = procStat(gpuPid).pssMb;

    // ---- one shooting-star flight (about 0.9 s), then the page must be quiet again
    if (config.star) {
      peakLayers = 0;
      const star = await traced(session, async () => {
        await page.waitForTimeout(200);
        await page.evaluate(() => window.__sky.fireStar().then(() => undefined));
        await page.waitForTimeout(300);
      });
      Object.assign(out, prefix('star', summarize(star.events, rendererPid)));
      out.starPeakLayers = peakLayers;
      out.starLayersAfter = layers.length;
    }

    // ---- idle
    const cpuBefore = [procStat(rendererPid).cpuMs, procStat(gpuPid).cpuMs];
    const idle = await traced(session, () => page.waitForTimeout(IDLE_MS));
    out.idleProcCpuMs = procStat(rendererPid).cpuMs - cpuBefore[0] + procStat(gpuPid).cpuMs - cpuBefore[1];
    Object.assign(out, prefix('idle', summarize(idle.events, rendererPid)));
    out.idleAnimations = await page.evaluate(() => document.getAnimations().length);

    // ---- theme switch, twice (light -> dark -> light)
    const theme = await traced(session, async () => {
      const times = [];
      for (const next of ['dark', 'light']) {
        times.push(await page.evaluate((value) => new Promise((resolve) => {
          const channel = new MessageChannel();
          const start = performance.now();
          window.__sky.setTheme(value);
          // The message task runs right after the frame that renders the change.
          channel.port1.onmessage = () => resolve(performance.now() - start);
          requestAnimationFrame(() => channel.port2.postMessage(0));
        }), next));
        await page.waitForTimeout(400);
      }
      return times;
    });
    const themeSum = summarize(theme.events, rendererPid);
    for (const key of Object.keys(themeSum)) themeSum[key] /= 2;
    Object.assign(out, prefix('theme', themeSum));
    out.themeToFrameMs = (theme.result[0] + theme.result[1]) / 2;

    if (errors.length) throw new Error(`${config.id}: page errors: ${errors.join('; ')}`);
    return out;
  } finally {
    await browser.close();
  }
}

function prefix(name, values) {
  const result = {};
  for (const [key, value] of Object.entries(values)) result[name + key[0].toUpperCase() + key.slice(1) + (/rames$/.test(key) ? '' : 'Ms')] = value;
  return result;
}

const round = (value) => Math.round(value * 100) / 100;
function median(values) {
  const sorted = values.filter((v) => Number.isFinite(v)).sort((a, b) => a - b);
  if (!sorted.length) return null;
  const mid = sorted.length >> 1;
  return round(sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2);
}

// ---------------------------------------------------------------- main
(async () => {
  const configs = CONFIGS.filter((c) => c.id.includes(ONLY));
  const server = await serve();
  const origin = `http://127.0.0.1:${server.address().port}`;

  const probe = await chromium.launch();
  const info = await (await probe.newBrowserCDPSession()).send('SystemInfo.getInfo');
  const environment = {
    date: new Date().toISOString(),
    chromium: probe.version(),
    headless: true,
    glRenderer: info.gpu.auxAttributes.glRenderer,
    gpuCompositing: info.gpu.featureStatus.gpu_compositing,
    rasterization: info.gpu.featureStatus.rasterization,
    canvas2d: info.gpu.featureStatus['2d_canvas'],
    cpu: os.cpus()[0].model,
    cores: os.cpus().length,
    node: process.version,
    playwright: require('playwright/package.json').version,
  };
  await probe.close();

  // Round-robin over the configurations so drift of the machine hits all of them alike.
  const raw = Object.fromEntries(configs.map((c) => [c.id, []]));
  for (let run = 0; run < RUNS; run++) {
    for (const config of configs) {
      raw[config.id].push(await runOnce(config, origin));
      process.stderr.write(`run ${run + 1}/${RUNS} ${config.id}\n`);
    }
  }
  server.close();

  const results = {};
  for (const config of configs) {
    const keys = Object.keys(raw[config.id][0]);
    results[config.id] = {
      median: Object.fromEntries(keys.map((k) => [k, median(raw[config.id].map((r) => r[k]))])),
      runs: Object.fromEntries(keys.map((k) => [k, raw[config.id].map((r) => round(r[k]))])),
    };
  }
  const document = {
    note: 'RQ-04 sky bench. Times in ms, memory in MiB. median = median of runs. See ../../RQ-04.md.',
    environment,
    protocol: { runs: RUNS, idleMs: IDLE_MS, viewports: VIEWPORTS, traceCategories: TRACE_CATEGORIES },
    results,
  };
  // One line per metric array keeps the file small and diffable.
  const json = JSON.stringify(document, null, 1).replace(/\[\n\s+([^\[\]{}]*?)\n\s+\]/g, (m, body) => '[' + body.replace(/\s*\n\s*/g, ' ') + ']');
  fs.writeFileSync(OUT, json + '\n');
  process.stderr.write(`wrote ${OUT}\n`);
})().catch((error) => {
  console.error(error);
  process.exit(1);
});
