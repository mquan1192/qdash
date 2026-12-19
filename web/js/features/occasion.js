// Occasion effect (R2-PLAN § 2.4, task R2-11). On a day whose occasion has
// an effect (<html data-fx>: mai, spark, star, petal, lantern, snow) the
// server prints the layer .scene__fx and one particle box in
// <template id="qd-fx">; this module is that layer's feature, so an
// ordinary day never loads it. Once the page is up it clones the particle
// 12 to 24 times into the layer and moves each box with the Web Animations
// API (transform and opacity, no fill), all of it ended within 3 s; then
// the boxes go: 0 nodes, 0 animations. The layer lies over the page (the
// cards cover most of the sky), takes no pointer and paints nothing while
// empty (css/occasion.css).
//
// It plays once per browser, day and occasion (qdash:fx = "<day>:<id>",
// written when it starts), only under full motion (not reduced, not off,
// not idle), on a visible tab, with no dialog or popover open, on the fresh
// page (data-shell is not "old"), after the entrance, and never with a
// scene actor in the air (core/stage.js; the scene waits for it too). A
// rule that may pass soon (the entrance, an actor, an overlay) is tried
// again for a few seconds and a hidden tab until it shows; otherwise the
// effect waits for the next load. A change of motion, a hidden tab or an
// overlay ends it at once.
// "Xem lại hiệu ứng" (the control sheet's row, also in the palette) plays
// it again under the same rules.
//
// <html data-test-fx> (set by the specs only): every decision is announced
// as a "qd:fx" event on document ({ played, why, n }) and the end as
// { ended: true }.

import { allows, subscribe } from "../core/motion.js";
import { free } from "../core/stage.js";
import { get, set } from "../core/store.js";

const root = document.documentElement;
const MAX_MS = 2900;
const START_MS = 400;
const RETRY_MS = 600;
const TRIES = 15;
const SOON = new Set(["entrance", "busy", "overlay"]);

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

const KINDS = {
  mai: { n: 16, path: falling(260, 26, false) },
  petal: { n: 16, path: falling(200, 30, true) },
  snow: { n: 20, path: falling(90, 18, false) },
  lantern: {
    n: 12,
    path: (i, n, w, h) => {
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
        at: (t) => ({ x: x0 + 10 * Math.sin(ph + t * 4), y: y0 + dy * t, r: 6 * Math.sin(ph + t * 5), s, sx: 1 }),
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

const OFFSETS = [0, 0.1, 0.25, 0.4, 0.55, 0.7, 0.85, 1];

/** Keyframes of one particle of size `size` (px), drawn `k` times larger. */
function frames(p, size, k) {
  const [o0, o1, o2, o3] = p.op;
  const opacity = (t) => (t <= o1 ? (t - o0) / (o1 - o0) : t <= o2 ? 1 : Math.max(0, 1 - (t - o2) / (o3 - o2)));
  return OFFSETS.map((t) => {
    const q = p.at(t);
    const tx = (q.x - size / 2).toFixed(1);
    const ty = (q.y - size / 2).toFixed(1);
    const out = q.out ? ` translateY(${(-q.out).toFixed(1)}px)` : "";
    return {
      offset: t,
      transform: `translate(${tx}px, ${ty}px) rotate(${q.r.toFixed(1)}deg)${out} scale(${(k * q.s * q.sx).toFixed(3)}, ${(k * q.s).toFixed(3)})`,
      opacity: Number(opacity(t).toFixed(3)),
    };
  });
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
  let run = null; // { anims }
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
    for (const a of r.anims) a.cancel();
    layer.replaceChildren();
    announce({ ended: true });
  };

  const play = () => {
    set("fx", key);
    const w = layer.clientWidth || window.innerWidth;
    const h = layer.clientHeight || window.innerHeight;
    const boxes = [];
    for (let i = 0; i < kind.n; i++) boxes.push(src.cloneNode(true));
    layer.append(...boxes);
    const size = boxes[0].getBoundingClientRect().width || 20;
    // larger on a wide screen: 1 at a phone's width, 1.4 from 1400 px
    const k = Math.min(1.4, Math.max(1, w / 1000));
    const r = { anims: [] };
    run = r;
    boxes.forEach((el, i) => {
      const p = kind.path(i, kind.n, w, h);
      r.anims.push(el.animate(frames(p, size, k), { duration: p.ms, delay: p.delay, easing: p.easing }));
    });
    announce({ played: true, why: "", n: kind.n });
    const end = () => {
      if (run === r) stop();
    };
    Promise.all(r.anims.map((a) => a.finished)).then(end, end);
  };

  // again: the replay row; otherwise once per day and occasion
  const attempt = (again) => {
    timer = 0;
    if (run) return;
    if (!again && get("fx") === key) {
      announce({ played: false, why: "seen" });
      return;
    }
    const reason = why();
    if (!reason) {
      play();
    } else if (SOON.has(reason) && ++tries < TRIES) {
      timer = setTimeout(() => attempt(again), RETRY_MS);
    } else if (reason === "hidden") {
      pending = again;
    } else {
      announce({ played: false, why: reason });
    }
  };

  const onMotion = () => {
    if (!allows("decorative")) stop();
  };
  const onVisible = () => {
    if (document.visibilityState !== "visible") {
      stop();
    } else if (pending !== null) {
      const again = pending;
      pending = null;
      tries = 0;
      attempt(again);
    }
  };
  const onToggle = (e) => {
    if (e.newState === "open") stop();
  };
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
    for (const b of replays) b.removeEventListener("click", onReplay);
    clearTimeout(timer);
    stop();
  };
}
