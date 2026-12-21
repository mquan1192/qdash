// Chrome tracing for the GPU scenarios (R2-08, R2-PLAN § 4.3). The method of
// docs/research/bench/rq-04/bench.cjs, as functions: record a trace over the
// DevTools protocol, cut the window between two page marks, and turn it into
// the numbers of the report.
//
// Two traps found in RQ-04 and kept here:
//  1. Playwright's deviceScaleFactor alone leaves tiles at 1x in headless
//     Chromium; the project passes --force-device-scale-factor too.
//  2. The CDP LayerTree domain sends nothing in the headless shell; the
//     layer list comes from the trace category
//     `disabled-by-default-devtools.timeline.layers`.
//
// Two kinds of trace, because snapshotting layers costs time on the
// compositor: the TIMING pass (no layer category) gives paint, raster,
// composite, main-thread and frame numbers; the CENSUS pass (layer category,
// a shorter replay of the same scenario) gives the layer counts and the tile
// memory. They are never mixed in one number.

// The window is opened and closed with console.timeStamp(name), which the
// trace records as a "TimeStamp" event of `devtools.timeline` (message =
// name). performance.mark() is not used: Playwright's page.clock replaces it
// and no trace event is written (VERIFIED while building R2-08).
export const TIMING_CATEGORIES = [
  "devtools.timeline",
  "disabled-by-default-devtools.timeline",
  "disabled-by-default-devtools.timeline.frame",
];

export const CENSUS_CATEGORIES = [
  "devtools.timeline",
  "disabled-by-default-devtools.timeline.layers",
];

/** Added on a real-GPU run: the GPU service's own tasks. */
export const GPU_CATEGORIES = ["gpu"];

export const round = (value, digits = 2) => {
  const k = 10 ** digits;
  return Math.round(value * k) / k;
};

/**
 * Starts a trace on a CDP session; `stop()` resolves with every event, and
 * `dataLoss` is then true when Chromium reports that events were dropped
 * (a full buffer, or a process that did not flush in time).
 */
export async function startTrace(session, categories) {
  const events = [];
  const collect = (chunk) => {
    for (const event of chunk.value) events.push(event);
  };
  session.on("Tracing.dataCollected", collect);
  await session.send("Tracing.start", {
    transferMode: "ReportEvents",
    traceConfig: { includedCategories: categories, excludedCategories: ["*"] },
  });
  const trace = {
    dataLoss: false,
    async stop() {
      const complete = new Promise((resolve) => session.once("Tracing.tracingComplete", resolve));
      await session.send("Tracing.end");
      const done = await complete;
      trace.dataLoss = Boolean(done?.dataLossOccurred);
      session.off("Tracing.dataCollected", collect);
      return events;
    },
  };
  return trace;
}

/** Sum of the complete events of one thread that are not nested in another one. */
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

/** The marks the page wrote (`console.timeStamp(name)`): name, time (µs), process. */
export function marks(events, prefix = "gpu-") {
  return events
    .filter((e) => e.name === "TimeStamp" && String(e.args?.data?.message ?? "").startsWith(prefix))
    .sort((a, b) => a.ts - b.ts)
    .map((e) => ({ name: e.args.data.message, ts: e.ts, pid: e.pid }));
}

/**
 * The numbers of one window. All times are milliseconds of thread time
 * inside traced events, summed over threads (so they can exceed the wall
 * time of the window).
 *   paint       PrePaint + Paint + Layerize + Commit, renderer main thread
 *   raster      RasterTask + ImageDecodeTask, raster workers
 *   composite   renderer compositor thread + the GPU process (display compositor)
 *   prc         paint + raster + composite
 *   mainBusy    everything on the renderer main thread (script, style, layout, paint, GC)
 *   gpuProc     every thread of the GPU process (the real-GPU figure)
 *   frames      DrawFrame events of the renderer's compositor (frames drawn)
 *   mainFrames  BeginMainThreadFrame events (main-thread frames)
 */
export function summarize(events, { pid, from, to }) {
  const threadName = {};
  const processName = {};
  for (const e of events) {
    if (e.ph !== "M") continue;
    if (e.name === "thread_name") threadName[`${e.pid}:${e.tid}`] = e.args.name;
    if (e.name === "process_name") processName[e.pid] = e.args.name;
  }
  const named = {};
  const perThread = {};
  const gpuThreads = {};
  let frames = 0;
  let mainFrames = 0;
  for (const e of events) {
    if (e.ts < from || e.ts >= to) continue;
    const inRenderer = e.pid === pid;
    if (inRenderer && e.name === "DrawFrame") frames++;
    if (inRenderer && e.name === "BeginMainThreadFrame") mainFrames++;
    if (e.ph !== "X" || !e.dur) continue;
    const thread = threadName[`${e.pid}:${e.tid}`] || "";
    if (thread.includes("Perfetto") || thread.includes("IOThread")) continue; // tracing and IPC plumbing
    const inGpu = processName[e.pid] === "GPU Process";
    if (!inRenderer && !inGpu) continue;
    if (inRenderer) named[e.name] = (named[e.name] || 0) + e.dur / 1000;
    const group = inGpu ? "viz" : thread === "CrRendererMain" ? "main" : thread === "Compositor" ? "compositor" : "workers";
    const key = `${group}|${e.pid}:${e.tid}`;
    (perThread[key] = perThread[key] || []).push(e);
    if (inGpu) (gpuThreads[key] = gpuThreads[key] || []).push(e);
  }
  const group = { main: 0, compositor: 0, workers: 0, viz: 0 };
  for (const key of Object.keys(perThread)) group[key.split("|")[0]] += topLevelMs(perThread[key]);
  let gpuProc = 0;
  for (const key of Object.keys(gpuThreads)) gpuProc += topLevelMs(gpuThreads[key]);
  const n = (name) => named[name] || 0;
  const paint = n("PrePaint") + n("Paint") + n("Layerize") + n("Commit");
  const raster = n("RasterTask") + n("ImageDecodeTask");
  const composite = group.compositor + group.viz;
  return {
    frames,
    mainFrames,
    paintMs: round(paint),
    rasterMs: round(raster),
    compositeMs: round(composite),
    prcMs: round(paint + raster + composite),
    mainBusyMs: round(group.main),
    gpuProcMs: round(gpuProc),
    cpuMs: round(group.main + group.workers + composite),
  };
}

/**
 * Wall time from each `gpu-theme-N` mark to the frame that shows the change:
 * the first DrawFrame after the first ActivateLayerTree after the mark (the
 * definition of RQ-04). Null for a mark without such a frame.
 */
export function toPixels(events, pid, names) {
  const line = events.filter((e) => e.pid === pid).sort((a, b) => a.ts - b.ts);
  return names.map((name) => {
    const at = line.findIndex((e) => e.name === "TimeStamp" && e.args?.data?.message === name);
    if (at < 0) return null;
    const activated = line.findIndex((e, i) => i > at && e.name === "ActivateLayerTree");
    if (activated < 0) return null;
    const drawn = line.find((e, i) => i > activated && e.name === "DrawFrame");
    return drawn ? round((drawn.ts - line[at].ts) / 1000, 1) : null;
  });
}

/**
 * Wall time from each mark to the first frame drawn with the new theme: the
 * page writes `<name>-applied` when <html data-theme> changes; the frame is
 * the first main-thread frame that begins after that write, counted when its
 * layer tree is activated and drawn. With a view transition, the frames
 * between the mark and this one show the old page (the capture of the old
 * state), so toPixels() alone would count the capture.
 */
export function toNewTheme(events, pid, names) {
  const line = events.filter((e) => e.pid === pid).sort((a, b) => a.ts - b.ts);
  return names.map((name) => {
    const at = line.findIndex((e) => e.name === "TimeStamp" && e.args?.data?.message === name);
    const applied = line.findIndex((e) => e.name === "TimeStamp" && e.args?.data?.message === `${name}-applied`);
    if (at < 0 || applied < 0) return null;
    const begin = line.find((e, i) => i > applied && e.name === "BeginMainThreadFrame");
    if (!begin) return null;
    const frameId = begin.args?.data?.frameId;
    const activated = line.findIndex((e) => e.ts > begin.ts && e.name === "ActivateLayerTree" && e.args?.frameId >= frameId);
    if (activated < 0) return null;
    const drawn = line.find((e, i) => i > activated && e.name === "DrawFrame");
    return drawn ? round((drawn.ts - line[at].ts) / 1000, 1) : null;
  });
}

/**
 * Layer census from the compositor's own snapshots (active tree): drawing
 * layers (`draws_content`) before the window ("rest"), the most inside it
 * ("peak") and in the last snapshot of the trace ("after"), plus cc's
 * account of tile memory per layer (an estimate of GPU memory; a canvas
 * would keep its pixels outside of it).
 */
export function layerCensus(events, { pid, from, to }) {
  const snaps = events
    .filter((e) => e.pid === pid && e.name && e.name.startsWith("LayerTreeHostImpl") && e.args?.snapshot?.active_tree?.layers)
    .sort((a, b) => a.ts - b.ts)
    .map((e) => ({ ts: e.ts, layers: e.args.snapshot.active_tree.layers }));
  if (!snaps.length) return null;
  const drawing = (layers) => layers.filter((l) => l.draws_content);
  const count = (s) => drawing(s.layers).length;
  const mem = (s) => s.layers.reduce((sum, l) => sum + (l.gpu_memory_usage || 0), 0) / 1048576;
  const before = snaps.filter((s) => s.ts < from);
  const inside = snaps.filter((s) => s.ts >= from && s.ts <= to);
  const restSnap = before.length ? before[before.length - 1] : snaps[0];
  const afterSnap = snaps[snaps.length - 1];
  const peak = Math.max(count(restSnap), ...inside.map(count));
  const describe = (s) =>
    drawing(s.layers).map(
      (l) => `${String(l.layer_name).replace(/^Layout\w+ (\([^)]*\) )?/, "")} ${l.bounds.width}x${l.bounds.height}`,
    );
  return {
    rest: count(restSnap),
    peak,
    after: count(afterSnap),
    tileMemMb: round(mem(afterSnap)),
    tileMemPeakMb: round(Math.max(mem(restSnap), ...inside.map(mem))),
    snapshots: inside.length,
    list: describe(afterSnap).slice(0, 40),
    peakList: inside.length ? describe(inside.reduce((a, b) => (count(b) > count(a) ? b : a))).slice(0, 40) : [],
  };
}

/** Resident memory (PSS, MiB) of a process on Linux; null elsewhere. */
export async function pssMb(pid, fs) {
  try {
    const rollup = fs.readFileSync(`/proc/${pid}/smaps_rollup`, "utf8");
    return round(Number(/^Pss:\s+(\d+)/m.exec(rollup)[1]) / 1024, 1);
  } catch {
    return null;
  }
}
