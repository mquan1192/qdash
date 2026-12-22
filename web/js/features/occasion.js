// Occasion effect (R2-PLAN § 2.4, tasks R2-11, R2-11b). On a day whose
// occasion has an effect (<html data-fx>: mai, spark, star, petal, lantern,
// snow, carp, balloon, bat) the server prints the layer .scene__fx and one particle box in
// <template id="qd-fx">; this module is that layer's feature, so an
// ordinary day never loads it. Once the page is up it draws the particle
// once into a sprite (Path2D, the theme's colours, sharp at the device's
// pixel ratio) and moves 12 to 24 copies on one <canvas>, one draw per
// animation frame, all of it ended within 3 s; then the canvas goes: 0
// nodes, 0 animations. One canvas is one layer and rasters nothing (a box
// per particle moved by the Web Animations API was a layer each: +16
// layers, 3 to 14 ms of raster per run in specs/gpu.spec.mjs). It covers
// only the band the particles cross; a frame clears only what the last
// one drew. The layer lies over the page, takes no pointer and paints
// nothing while empty (css/occasion.css).
//
// It plays once per browser, day and occasion (qdash:fx = "<day>:<id>",
// written when it starts), only under full motion (not reduced, not off,
// not idle), on a visible tab, with no dialog or popover open, on the fresh
// page (data-shell is not "old"), after the entrance, and never with a
// scene actor in the air (core/motion.js free(); the scene waits for it too). A
// rule that may pass soon (the entrance, an actor, an overlay) is tried
// again for a few seconds and a hidden tab until it shows; otherwise the
// effect waits for the next load. A change of motion, a hidden tab or an
// overlay ends it at once.
//
// An effect that lasts (<html data-fx-lasts>, config effect_lasts; owner,
// 22/12/2026: snow for the two weeks of Christmas) falls on instead: 12 to
// 28 small, slow, see-through particles at 30 frames per second, at most two
// canvas pixels per CSS pixel, on every load, with no claim on the sky
// (free()). It stands still under an open dialog or popover, and is gone
// under reduced motion, effects off, idle mode and in a hidden tab; each
// time it comes back by itself. A new theme or window size draws it anew.
//
// "Xem lại hiệu ứng" (the control sheet's row, also in the palette) plays
// it again under the same rules.
//
// <html data-test-fx> (set by the specs only): every decision is announced
// as a "qd:fx" event on document ({ played, why, n, ms }: n particles, the
// last one done after ms, null when it lasts) and the end as { ended: true }.

import { allows, free, subscribe } from "../core/motion.js";
import { get, set } from "../core/store.js";

const root = document.documentElement;
const MAX_MS = 2900;
const START_MS = 400;
const RETRY_MS = 600;
const TRIES = 15;
const SOON = new Set(["entrance", "busy", "overlay"]);
const LASTS = "fxLasts" in root.dataset;
const FRAME_MS = 31; // 30 frames per second on a 60 or 120 Hz screen
const FADE_MS = 900;

const between = (a, b) => a + Math.random() * (b - a);
const ease = (t) => 1 - (1 - t) * (1 - t);

// One particle's path: at(t) gives x, y (px, top left of the box), r (deg),
// s (scale) and sx (sideways squeeze, a petal turning) for t in 0..1.
function falling(spin, sway, turn) {
  return (i, n, w, h) => {
    const ms = between(1900, 2500);
    const x0 = ((i + Math.random()) / n) * w;
    const y0 = -between(24, 24 + h * 0.08);
    const dx = between(-0.06, 0.06) * w;
    const dy = h * between(0.42, 0.72);
    const r0 = between(0, 360);
    const r = between(-1, 1) * spin;
    const sw = sway * between(0.5, 1);
    const ph = between(0, 6.3);
    const s = between(0.7, 1.15);
    return {
      ms,
      delay: between(0, MAX_MS - ms),
      easing: "linear",
      op: [0, 0.1, 0.75, 1],
      at: (t) => ({
        x: x0 + dx * t + sw * Math.sin(ph + t * 7),
        y: y0 + dy * t,
        r: r0 + r * t,
        s,
        sx: turn ? 0.45 + 0.55 * Math.abs(Math.cos(ph + t * 5)) : 1,
      }),
    };
  };
}

// One particle that rises from the lower part of the screen.
function rising(sway, tilt) {
  return (i, n, w, h) => {
    const ms = between(2300, 2800);
    const x0 = ((i + Math.random()) / n) * w;
    const y0 = h * between(0.7, 0.98);
    const dy = -h * between(0.3, 0.5);
    const ph = between(0, 6.3);
    const s = between(0.75, 1.15);
    return {
      ms,
      delay: between(0, MAX_MS - ms),
      easing: "ease-out",
      op: [0, 0.18, 0.7, 1],
      at: (t) => ({ x: x0 + sway * Math.sin(ph + t * 4), y: y0 + dy * t, r: tilt * Math.sin(ph + t * 5), s, sx: 1 }),
    };
  };
}

// One particle of an effect that lasts: it falls down the whole screen
// again and again, each time at another place. at(ms) as above, plus alpha.
function drifting(i, n, w, h, size) {
  const ms = (h / between(38, 72)) * 1000;
  const from = Math.random();
  const x0 = (i + Math.random()) / n;
  const sway = between(10, 26);
  const turns = between(1, 2.2) * 6.3;
  const spin = between(-1, 1) * 200;
  const s = between(0.5, 0.95);
  const alpha = between(0.55, 0.9);
  return {
    at: (now) => {
      const lap = Math.floor(now / ms + from);
      const t = now / ms + from - lap;
      return {
        x: ((x0 + lap * 0.618) % 1) * w + sway * Math.sin(turns * t),
        y: -size + (h + 2 * size) * t,
        r: spin * t,
        s,
        sx: 1,
        alpha: alpha * Math.min(1, now / FADE_MS),
      };
    },
  };
}

const KINDS = {
  mai: { n: 16, path: falling(260, 26, false) },
  petal: { n: 16, path: falling(200, 30, true) },
  snow: { n: 20, path: falling(90, 18, false) },
  lantern: { n: 12, path: rising(10, 6) },
  balloon: { n: 14, path: rising(14, 8) },
  carp: {
    // a leap to the right out of the lower half, nose along its arc
    n: 12,
    path: (i, n, w, h) => {
      const ms = between(1500, 2000);
      const x0 = ((i + Math.random()) / n) * w * 0.9 - 0.05 * w;
      const y0 = h * between(0.72, 0.96);
      const dx = between(130, 230);
      const up = h * between(0.24, 0.42);
      const s = between(0.75, 1.2);
      return {
        ms,
        delay: between(0, MAX_MS - ms),
        easing: "linear",
        op: [0, 0.12, 0.82, 1],
        at: (t) => ({ x: x0 + dx * t, y: y0 - 4 * up * t * (1 - t), r: (Math.atan2(-4 * up * (1 - 2 * t), dx) * 180) / Math.PI, s, sx: 1 }),
      };
    },
  },
  bat: {
    // across the upper half, to either side, the wings beating
    n: 12,
    path: (i, n, w, h) => {
      const ms = between(2100, 2700);
      const dir = i % 2 ? 1 : -1;
      const x0 = ((i + Math.random()) / n) * w - dir * w * 0.15;
      const y0 = h * between(0.12, 0.6);
      const dx = dir * w * between(0.2, 0.4);
      const ph = between(0, 6.3);
      const s = between(0.6, 1.2);
      return {
        ms,
        delay: between(0, MAX_MS - ms),
        easing: "linear",
        op: [0, 0.12, 0.8, 1],
        at: (t) => ({ x: x0 + dx * t, y: y0 - h * 0.08 * t + 16 * Math.sin(ph + t * 9), r: 8 * dir * Math.cos(ph + t * 9), s, sx: 0.62 + 0.38 * Math.abs(Math.cos(ph + t * 22)) }),
      };
    },
  },
  star: {
    n: 14,
    path: (i, n, w, h) => {
      const ms = between(1000, 1500);
      const x0 = ((i + Math.random()) / n) * w;
      const y0 = h * between(0.08, 0.6);
      const s = between(0.8, 1.3);
      const r = between(-70, 70);
      return {
        ms,
        delay: between(0, MAX_MS - ms),
        easing: "ease-out",
        op: [0, 0.25, 0.7, 1],
        at: (t) => ({ x: x0, y: y0 - 18 * t, r: r * t, s: s * (t < 0.3 ? 0.3 + (t / 0.3) * 0.85 : 1.15 - (t - 0.3) * 1.1), sx: 1 }),
      };
    },
  },
  spark: {
    n: 24,
    path: (i, n, w, h) => {
      // three bursts of eight, the next one 650 ms after the last
      const burst = Math.floor(i / 8);
      const seed = burst * 7.3;
      const cx = w * (0.2 + ((Math.sin(seed) + 1) / 2) * 0.6);
      const cy = h * (0.16 + ((Math.cos(seed * 1.7) + 1) / 2) * 0.28);
      const a = ((i % 8) / 8) * 360 + between(-12, 12);
      const d = between(55, 95) * Math.min(1.3, Math.max(0.7, Math.min(w, h) / 700));
      const ms = between(1100, 1300);
      return {
        ms,
        delay: burst * 650,
        easing: "linear",
        op: [0, 0.08, 0.5, 1],
        // the box turns to its direction and flies out along its own axis
        at: (t) => ({ x: cx, y: cy + 26 * t * t, r: a, s: 0.5 + 0.6 * ease(t), sx: 1, out: d * ease(t) }),
      };
    },
  },
};

/** Progress through cubic-bezier(0, 0, 0.58, 1), CSS "ease-out". */
function easeOut(t) {
  let lo = 0;
  let hi = 1;
  let u = t;
  for (let i = 0; i < 18; i++) {
    if (1.74 * u * u - 0.74 * u * u * u < t) lo = u;
    else hi = u;
    u = (lo + hi) / 2;
  }
  return 3 * u * u - 2 * u * u * u;
}

const num = (el, name) => Number(el.getAttribute(name)) || 0;

/** The outline of one shape of a particle's drawing (they use these four). */
function outline(el) {
  const p = new Path2D();
  switch (el.localName) {
    case "path":
      return new Path2D(el.getAttribute("d") || "");
    case "circle":
      p.arc(num(el, "cx"), num(el, "cy"), num(el, "r"), 0, 2 * Math.PI);
      return p;
    case "ellipse":
      p.ellipse(num(el, "cx"), num(el, "cy"), num(el, "rx"), num(el, "ry"), 0, 0, 2 * Math.PI);
      return p;
    case "rect": {
      const [x, y, w, h, rx] = ["x", "y", "width", "height", "rx"].map((a) => num(el, a));
      if (rx && p.roundRect) p.roundRect(x, y, w, h, rx);
      else p.rect(x, y, w, h);
      return p;
    }
    default:
      return null;
  }
}

/**
 * Draws one particle box (a clone of the template's, in the layer, so its
 * size and the colours of its --fx-* properties come from the CSS of the
 * theme) once into a small canvas, `scale` device pixels per CSS pixel.
 */
function sprite(box, scale) {
  const svg = box.querySelector("svg");
  const r = box.getBoundingClientRect();
  const w = r.width || 20;
  const h = r.height || 20;
  const vb = svg.viewBox.baseVal;
  const img = document.createElement("canvas");
  img.width = Math.ceil(w * scale);
  img.height = Math.ceil(h * scale);
  const g = img.getContext("2d");
  // preserveAspectRatio xMidYMid meet, as the <svg> in its box
  const fit = vb && vb.width ? Math.min(w / vb.width, h / vb.height) : 1;
  g.scale(scale, scale);
  if (vb && vb.width) {
    g.translate((w - vb.width * fit) / 2, (h - vb.height * fit) / 2);
    g.scale(fit, fit);
    g.translate(-vb.x, -vb.y);
  }
  for (const el of svg.querySelectorAll("path, circle, ellipse, rect")) {
    const shape = outline(el);
    if (!shape) continue;
    const cs = getComputedStyle(el);
    g.globalAlpha = Number(cs.opacity);
    if (cs.fill && cs.fill !== "none") {
      g.fillStyle = cs.fill;
      g.fill(shape, cs.fillRule === "evenodd" ? "evenodd" : "nonzero");
    }
    const lw = parseFloat(cs.strokeWidth);
    if (cs.stroke && cs.stroke !== "none" && lw > 0) {
      g.strokeStyle = cs.stroke;
      g.lineWidth = lw;
      g.lineCap = cs.strokeLinecap;
      g.lineJoin = cs.strokeLinejoin;
      g.stroke(shape);
    }
  }
  return { img, w, h };
}

/**
 * Where particle `p` (drawn from sprite `s`) is at `t` (0..1 of its own
 * time, before its easing): the centre x, y (CSS px), the turn a (rad), the
 * scale mx, my, the opacity, and half the side of a square that holds it.
 * For an effect that lasts, `t` is the time since it began (ms).
 */
function pose(p, s, t, size, k) {
  if (LASTS) {
    const q = p.at(t);
    const m = k * q.s;
    return { x: q.x, y: q.y, a: (q.r * Math.PI) / 180, mx: m, my: m, alpha: q.alpha, half: (Math.hypot(s.w, s.h) / 2) * m + 2 };
  }
  const e = p.easing === "ease-out" ? easeOut(t) : t;
  const [o0, o1, o2, o3] = p.op;
  const alpha = e <= o1 ? (e - o0) / (o1 - o0) : e <= o2 ? 1 : Math.max(0, 1 - (e - o2) / (o3 - o2));
  const q = p.at(e);
  const a = (q.r * Math.PI) / 180;
  const out = q.out || 0;
  const m = k * q.s;
  return {
    // the box was placed by its top left, size/2 back on both axes; a
    // spark flies `out` along its own turned axis
    x: q.x + Math.sin(a) * out,
    y: q.y - size / 2 + s.h / 2 - Math.cos(a) * out,
    a,
    mx: m * q.sx,
    my: m,
    alpha: Math.min(1, alpha),
    half: (Math.hypot(s.w, s.h) / 2) * m + 2,
  };
}

function overlayOpen() {
  try {
    return Boolean(document.querySelector("dialog[open], :popover-open"));
  } catch {
    return Boolean(document.querySelector("dialog[open]"));
  }
}

function announce(detail) {
  if (root.hasAttribute("data-test-fx")) document.dispatchEvent(new CustomEvent("qd:fx", { detail }));
}

export function init({ nodes }) {
  const layer = nodes.find((el) => el.classList.contains("scene__fx"));
  const replays = nodes.filter((el) => el !== layer);
  const kind = KINDS[root.dataset.fx];
  const src = document.getElementById("qd-fx")?.content.querySelector(".fx");
  if (!layer || !kind || !src) return undefined;
  const key = `${root.dataset.today || ""}:${root.dataset.occasion || ""}`;
  let run = null; // { frame, canvas, sprites, w, h; lasting: draw, held }
  let timer = 0;
  let tries = 0;
  let pending = null; // what waits for the tab to show

  const why = () => {
    if (!allows("decorative")) return "motion";
    if (root.dataset.shell === "old") return "old";
    if (document.visibilityState !== "visible") return "hidden";
    if (overlayOpen()) return "overlay";
    if (root.dataset.entrance && root.dataset.entrance !== "done") return "entrance";
    if (!free()) return "busy";
    return "";
  };

  // ends the effect at once (a retry that waits goes on)
  const stop = () => {
    if (!run) return;
    const r = run;
    run = null;
    cancelAnimationFrame(r.frame);
    // the bitmaps go now, not at the next collection
    for (const c of [r.canvas, ...r.sprites.map((s) => s.img)]) c.width = 0;
    layer.replaceChildren();
    announce({ ended: true });
  };

  const play = () => {
    set("fx", key);
    const w = layer.clientWidth || window.innerWidth;
    const h = layer.clientHeight || window.innerHeight;
    const dpr = LASTS ? Math.min(2, window.devicePixelRatio || 1) : window.devicePixelRatio || 1;
    // larger on a wide screen: 1 at a phone's width, 1.4 from 1400 px
    const k = Math.min(1.4, Math.max(1, w / 1000));
    // three boxes of the template for their size and colours (a spark's
    // colour depends on its place, :nth-child(3n + …)); each drawn once,
    // sharp up to the largest scale a path asks for (1.5)
    const probes = [0, 1, 2].map(() => src.cloneNode(true));
    layer.append(...probes);
    const sprites = probes.map((b) => sprite(b, dpr * k * 1.5));
    const size = sprites[0].w;
    const parts = [];
    const n = LASTS ? Math.round(Math.min(28, Math.max(12, w / 50))) : kind.n;
    for (let i = 0; i < n; i++) parts.push({ p: LASTS ? drifting(i, n, w, h, size) : kind.path(i, n, w, h), s: sprites[i % 3] });
    const total = LASTS ? Infinity : Math.max(...parts.map(({ p }) => p.delay + p.ms));
    // the canvas covers only the band the particles cross (a burst of
    // sparks needs a third of the screen): fewer pixels to hand over
    // each frame
    const box = LASTS ? [0, 0, w, h] : [w, h, 0, 0];
    for (const { p, s } of LASTS ? [] : parts) {
      for (let i = 0; i <= 32; i++) {
        const q = pose(p, s, i / 32, size, k);
        box[0] = Math.min(box[0], q.x - q.half);
        box[1] = Math.min(box[1], q.y - q.half);
        box[2] = Math.max(box[2], q.x + q.half);
        box[3] = Math.max(box[3], q.y + q.half);
      }
    }
    const left = Math.max(0, Math.floor(box[0]));
    const top = Math.max(0, Math.floor(box[1]));
    const cw = Math.max(1, Math.min(w, Math.ceil(box[2])) - left);
    const ch = Math.max(1, Math.min(h, Math.ceil(box[3])) - top);
    const canvas = document.createElement("canvas");
    if (LASTS) canvas.dataset.lasts = "";
    canvas.width = Math.round(cw * dpr);
    canvas.height = Math.round(ch * dpr);
    Object.assign(canvas.style, { left: `${left}px`, top: `${top}px`, width: `${cw}px`, height: `${ch}px` });
    layer.replaceChildren(canvas);
    const ctx = canvas.getContext("2d");
    const sx = canvas.width / cw;
    const sy = canvas.height / ch;
    const r = { frame: 0, canvas, sprites, w, h, draw: null, held: false };
    run = r;
    let t0 = -1;
    let last = -1; // lasting: when the last frame was drawn
    let drawn = []; // device-pixel squares drawn by the last frame
    const draw = (now) => {
      if (run !== r) return;
      if (t0 < 0) t0 = last = now;
      if (LASTS) {
        const gap = now - last;
        if (gap && gap < FRAME_MS) {
          r.frame = requestAnimationFrame(draw);
          return;
        }
        // it goes on where it stood after a pause
        if (gap > 100) t0 += gap - FRAME_MS;
        last = now;
      }
      const at = now - t0;
      if (at >= total) {
        stop();
        return;
      }
      // clear only what the last frame drew
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      for (const [x, y, d] of drawn) ctx.clearRect(x, y, d, d);
      drawn = [];
      for (const { p, s } of parts) {
        const t = LASTS ? at : (at - p.delay) / p.ms;
        if (t < 0 || (t > 1 && !LASTS)) continue;
        const q = pose(p, s, t, size, k);
        if (q.alpha <= 0) continue;
        ctx.setTransform(sx, 0, 0, sy, (q.x - left) * sx, (q.y - top) * sy);
        ctx.rotate(q.a);
        ctx.scale(q.mx, q.my);
        ctx.globalAlpha = q.alpha;
        ctx.drawImage(s.img, -s.w / 2, -s.h / 2, s.w, s.h);
        drawn.push([Math.floor((q.x - left - q.half) * sx), Math.floor((q.y - top - q.half) * sy), Math.ceil(2 * q.half * Math.max(sx, sy)) + 2]);
      }
      r.frame = requestAnimationFrame(draw);
    };
    r.draw = draw;
    r.frame = requestAnimationFrame(draw);
    announce({ played: true, why: "", n, ms: LASTS ? null : Math.round(total) });
  };

  // again: the replay row; otherwise once per day and occasion
  const attempt = (again) => {
    timer = 0;
    if (run) return;
    if (!again && !LASTS && get("fx") === key) {
      announce({ played: false, why: "seen" });
      return;
    }
    const reason = why();
    if (!reason) {
      play();
    } else if (SOON.has(reason) && (LASTS || ++tries < TRIES)) {
      timer = setTimeout(() => attempt(again), RETRY_MS);
    } else if (reason === "hidden") {
      pending = again;
    } else {
      announce({ played: false, why: reason });
    }
  };

  const restart = () => {
    stop();
    clearTimeout(timer);
    attempt(true);
  };
  const onMotion = () => {
    if (!allows("decorative")) stop();
    else if (LASTS && !run && !timer) attempt(true);
  };
  const onVisible = () => {
    if (document.visibilityState !== "visible") {
      stop();
    } else if (pending !== null || (LASTS && !run && !timer)) {
      const again = Boolean(pending);
      pending = null;
      tries = 0;
      attempt(again);
    }
  };
  const onToggle = (e) => {
    if (!LASTS) {
      if (e.newState === "open") stop();
      return;
    }
    if (!run) return;
    const held = overlayOpen();
    if (held === run.held) return;
    run.held = held;
    if (held) cancelAnimationFrame(run.frame);
    else run.frame = requestAnimationFrame(run.draw);
  };
  // lasting: a new size (not a phone's sliding address bar) or theme
  let sized = 0;
  const onResize = () => {
    clearTimeout(sized);
    sized = setTimeout(() => {
      if (run && (layer.clientWidth !== run.w || Math.abs(layer.clientHeight - run.h) > 0.2 * run.h)) restart();
    }, 300);
  };
  const themed = new MutationObserver(() => run && restart());
  if (LASTS) {
    window.addEventListener("resize", onResize, { passive: true });
    themed.observe(root, { attributes: true, attributeFilter: ["data-theme"] });
  }
  const onReplay = () => {
    const sheet = replays[0]?.closest("[popover]");
    if (sheet && sheet.matches(":popover-open")) sheet.hidePopover();
    stop();
    clearTimeout(timer);
    tries = 0;
    // after the sheet has gone
    requestAnimationFrame(() => attempt(true));
  };
  const unsubscribe = subscribe(onMotion);
  document.addEventListener("visibilitychange", onVisible);
  document.addEventListener("toggle", onToggle, true);
  for (const b of replays) b.addEventListener("click", onReplay);
  // after the load, a moment after the first screen has settled
  const start = () => {
    timer = setTimeout(() => attempt(false), START_MS);
  };
  if (document.readyState === "complete") start();
  else window.addEventListener("load", start, { once: true });

  return () => {
    unsubscribe();
    document.removeEventListener("visibilitychange", onVisible);
    document.removeEventListener("toggle", onToggle, true);
    window.removeEventListener("resize", onResize);
    clearTimeout(sized);
    themed.disconnect();
    for (const b of replays) b.removeEventListener("click", onReplay);
    clearTimeout(timer);
    stop();
  };
}
