// The sky backdrop (R2-PLAN § 2.3, § 3.1, task R2-10): the page in view and
// the occasional actors.
//
// Page: <html data-page> names the page whose box holds the middle of the
// screen (the last one at the very bottom), whatever moved it: wheel and
// pager, jump bar, keys, a phone's own scroll. The sky itself stays still
// on every page (owner 19/12/2026: only the cards change on a scroll);
// data-page only lets a decoration step aside (css/occasion.css).
//
// Life: one scheduler. The first actor comes 25 to 35 s after load, then
// one every gap of <html data-life> ("60 180": seconds, the shortest and
// the longest); no data-life, no life. One actor at a time, each a few
// seconds: a box cloned from <template id="qd-actors-day"> (light theme) or
// "qd-actors-night" (dark) into .scene__life, moved with the Web Animations
// API (transform and opacity, no fill), removed when it ends, so nothing
// is left: 0 nodes, 0 animations. It plays only under full motion (not
// reduced, not off, not idle), on a visible tab, with no dialog or popover
// open, while the page is the fresh one (data-shell is not "old"), never
// while the occasion effect plays (core/motion.js free()), and only where its
// whole track is open sky: every point it crosses is sampled with
// elementFromPoint, and a card, a bar, text or anything but the empty
// boxes of the layout (and the small mascot, tappable since R2-11) hides
// it, so another actor is tried. A change of motion, a hidden tab or an
// overlay ends the flight at once.
// In the dark theme every second turn lights one of the constellations of
// the side gutters instead (owner, 02/01/2027: pale gold, only now and
// then), where the screen is wide enough to show them.
// After 12 actors it waits for the next input.
//
// Test-hook build: <html data-test-life="star@2,fish@5"> plays these actors
// at these seconds after the page started instead (still under the rules
// above), and every decision is announced as a "qd:life" event on document
// ({ actor, played, why }), so the specs need no clock.

import { overlayOpen } from "../core/dom.js";
import { allows, free, subscribe } from "../core/motion.js";

const root = document.documentElement;
const MAX_RUN = 12;
const FIRST_MS = [25000, 35000];
const STEP_PX = 24;
const INPUTS = ["pointerdown", "keydown", "wheel", "touchstart"];
// Layout boxes that paint nothing: a point over one of them shows the sky.
// The mascot's drawing takes taps but hides too little to stop a flight.
const OPEN = "main, .pg, .wrap, .group, .pg__grid, .hero__body, .mascot *";

// The actors: theme and the motion in units of the drawing and ms (the day
// actors have theirs in css/scene-day.css: --dx, --dy, --ms).
const fade = (a, b) => [
  { opacity: 0, offset: 0 },
  { opacity: 1, offset: a },
  { opacity: 1, offset: b },
  { opacity: 0, offset: 1 },
];
const ACTORS = {
  plane: { night: false },
  boat: { night: false },
  birds: { night: false },
  star: {
    night: true,
    parts: [{ name: "star", dx: -94, dy: 30, ms: 900, easing: "cubic-bezier(.4,0,1,1)", opacity: fade(0.12, 0.55) }],
  },
  fish: {
    night: true,
    parts: [
      { name: "fish", path: [[0, 0, -25], [10, -24, 0], [20, 0, 30]], ms: 1200, easing: "ease-in-out", opacity: fade(0.1, 0.8) },
      // where the fish falls back, once it is gone: one moving box at a time
      { name: "ripple", at: [20, 0], scale: [0.3, 1], ms: 900, easing: "ease-out", opacity: fade(0.1, 0.35), after: true },
    ],
  },
  duck: {
    night: true,
    parts: [{ name: "duck", dx: 70, dy: 0, ms: 4000, easing: "linear", opacity: fade(0.15, 0.85) }],
  },
  flies: {
    night: true,
    parts: [{ name: "flies", dx: 0, dy: -6, ms: 3000, easing: "ease-in-out", opacity: fade(0.35, 0.65) }],
  },
  // a constellation of the side gutters, where it is drawn
  stars: { night: true },
};

function night() {
  return root.dataset.theme === "dark";
}

function announce(actor, played, why) {
  if (root.hasAttribute("data-test-life")) {
    document.dispatchEvent(new CustomEvent("qd:life", { detail: { actor, played, why } }));
  }
}

/** Sets <html data-page> from the page under the middle of the screen. */
function pages() {
  const list = Array.from(document.querySelectorAll("main > .pg[id]"));
  if (!list.length || !("IntersectionObserver" in window)) return () => {};
  const inside = new Set();
  const pick = () => {
    const atEnd = window.scrollY + window.innerHeight >= document.documentElement.scrollHeight - 2;
    const page = atEnd ? list[list.length - 1] : list.filter((el) => inside.has(el)).pop();
    if (page && root.dataset.page !== page.id) root.dataset.page = page.id;
  };
  // a band one pixel high in the middle of the screen
  const io = new IntersectionObserver(
    (entries) => {
      for (const e of entries) {
        if (e.isIntersecting) inside.add(e.target);
        else inside.delete(e.target);
      }
      pick();
    },
    { rootMargin: "-50% 0px -50% 0px", threshold: 0 },
  );
  list.forEach((el) => io.observe(el));
  window.addEventListener("scrollend", pick, { passive: true });
  return () => {
    io.disconnect();
    window.removeEventListener("scrollend", pick);
  };
}

/** One art unit in px, as css/scene.css computes it (registered --u). */
function unit(life) {
  return parseFloat(getComputedStyle(life).getPropertyValue("--u")) || Math.max(128 / 420, life.clientWidth / 2160);
}

/** Is every point the box crosses open sky (and some of it on screen)? */
function open(box, moves) {
  const w = window.innerWidth;
  const h = window.innerHeight;
  let seen = 0;
  for (const [mx, my] of moves) {
    const steps = Math.max(1, Math.ceil(Math.hypot(mx, my) / STEP_PX));
    for (let i = 0; i <= steps; i++) {
      const t = i / steps;
      for (const [fx, fy] of [
        [0.15, 0.2],
        [0.5, 0.5],
        [0.85, 0.8],
      ]) {
        const x = box.left + box.width * fx + mx * t;
        const y = box.top + box.height * fy + my * t;
        if (x < 0 || y < 0 || x >= w || y >= h) continue;
        const hit = document.elementFromPoint(x, y);
        if (hit && hit !== root && hit !== document.body && !hit.matches(OPEN)) return false;
        seen++;
      }
    }
  }
  return seen > 0;
}

/** The keyframes and timing of one part, in px. */
function motion(part, u) {
  const n = (v) => `${(v * u).toFixed(2)}px`;
  let frames;
  if (part.path) {
    frames = part.path.map(([x, y, r], i, all) => ({
      transform: `translate(${n(x)}, ${n(y)}) rotate(${r}deg)`,
      offset: i / (all.length - 1),
    }));
  } else if (part.scale) {
    const [x, y] = part.at || [0, 0];
    frames = part.scale.map((s, i) => ({ transform: `translate(${n(x)}, ${n(y)}) scale(${s})`, offset: i }));
  } else {
    frames = [
      { transform: "translate(0px, 0px)", offset: 0 },
      { transform: `translate(${n(part.dx)}, ${n(part.dy)})`, offset: 1 },
    ];
  }
  // opacity rides on its own keyframes; WAAPI merges them by offset
  const keyframes = [...frames, ...part.opacity].sort((a, b) => a.offset - b.offset);
  return { keyframes, options: { duration: part.ms, easing: part.easing || "linear" } };
}

/** The moves (px) a part's box makes, for the open-sky check. */
function moves(part, u) {
  if (part.path) {
    return part.path.slice(1).map(([x, y]) => [x * u, y * u]);
  }
  if (part.scale) return [(part.at || [0, 0]).map((v) => v * u)];
  return [[part.dx * u, part.dy * u]];
}

function scheduler(life) {
  const range = (root.dataset.life || "")
    .split(/\s+/)
    .map(Number)
    .filter((v) => v > 0);
  const testSpec = root.dataset.testLife || "";
  if (range.length < 2 && !testSpec) return () => {};

  let timer = 0;
  let flight = null; // { actor, anims, nodes }
  let played = 0;
  let waitInput = false;
  const queue = []; // test hook: actors due while one flies

  const land = () => {
    if (!flight) return;
    const f = flight;
    flight = null;
    for (const a of f.anims) a.cancel();
    for (const el of f.nodes) el.remove();
    life.classList.remove("is-live");
    if (queue.length) setTimeout(() => due(queue.shift()), 0);
  };

  const allowed = () =>
    allows("decorative") &&
    document.visibilityState === "visible" &&
    root.dataset.shell !== "old" &&
    (!root.dataset.entrance || root.dataset.entrance === "done") &&
    !overlayOpen() &&
    free();

  /** Clones and places the parts of an actor; null when its track is not open sky. */
  const stage = (name) => {
    const spec = ACTORS[name];
    if (name === "stars") {
      const all = Array.from(document.querySelectorAll(".sao__l")).filter((el) => el.getClientRects().length);
      const el = all[Math.floor(Math.random() * all.length)];
      const part = { dx: 0, dy: 0, ms: 7000, easing: "ease-in-out", opacity: fade(0.2, 0.75) };
      return el ? { plan: [{ el, part }], u: 0, nodes: [] } : null;
    }
    const tpl = document.getElementById(spec.night ? "qd-actors-night" : "qd-actors-day");
    if (!tpl) return null;
    const parts = spec.parts || [{ name, data: true }];
    const nodes = [];
    // the actors get a layer of their own for the flight, so the drawing
    // under them is not painted again (one tile of the night fields costs
    // about 10 ms of raster)
    life.classList.add("is-live");
    for (const part of parts) {
      const src = tpl.content.querySelector(spec.night ? `.na--${part.name}` : `[data-actor="${part.name}"]`);
      if (!src) {
        for (const el of nodes) el.remove();
        life.classList.remove("is-live");
        return null;
      }
      const el = src.cloneNode(true);
      el.classList.add("is-probe");
      life.append(el);
      nodes.push(el);
    }
    const u = unit(life);
    const plan = parts.map((part, i) => {
      const el = nodes[i];
      const own = (k) => Number(getComputedStyle(el).getPropertyValue(`--${k}`));
      const p = part.data ? { dx: own("dx"), dy: own("dy"), ms: own("ms"), opacity: fade(0.08, 0.92) } : part;
      return { el, part: p, box: el.getBoundingClientRect() };
    });
    if (!plan.every(({ part, box }) => open(box, moves(part, u)))) {
      for (const el of nodes) el.remove();
      life.classList.remove("is-live");
      return null;
    }
    return { plan, u, nodes };
  };

  const fly = (name, staged) => {
    const f = { actor: name, anims: [], nodes: staged.nodes };
    flight = f;
    // the parts run one after the other when marked "after", else together
    let chain = Promise.resolve();
    const ends = [];
    for (const { el, part } of staged.plan) {
      const start = () => {
        if (flight !== f) return undefined;
        el.classList.remove("is-probe");
        const { keyframes, options } = motion(part, staged.u);
        const a = el.animate(keyframes, options);
        f.anims.push(a);
        return a.finished;
      };
      const done = part.after ? chain.then(start) : Promise.resolve(start());
      chain = done;
      ends.push(done);
    }
    Promise.all(ends).then(
      () => {
        if (flight === f) land();
      },
      () => {
        if (flight === f) land();
      },
    );
  };

  /** Tries the named actor; true when it flies. */
  const tryActor = (name) => {
    if (!ACTORS[name]) return "unknown";
    if (ACTORS[name].night !== night()) return "theme";
    if (!allowed()) return "rules";
    const staged = stage(name);
    if (!staged) return "covered";
    fly(name, staged);
    return "";
  };

  // test hook: a fixed sequence, each at its second after the page started
  const due = (name) => {
    if (flight) {
      queue.push(name);
      return;
    }
    const why = tryActor(name);
    announce(name, !why, why);
  };

  const gap = () => (range[0] + Math.random() * (range[1] - range[0])) * 1000;
  const arm = (ms) => {
    clearTimeout(timer);
    timer = setTimeout(tick, Math.max(1000, ms));
  };
  const tick = () => {
    timer = 0;
    if (waitInput) return;
    if (!flight && allowed()) {
      const names = Object.keys(ACTORS)
        .filter((n) => n !== "stars" && ACTORS[n].night === night())
        .sort(() => Math.random() - 0.5);
      if (played % 2) names.unshift("stars");
      for (const name of names) {
        if (!tryActor(name)) {
          played++;
          break;
        }
      }
    }
    if (played >= MAX_RUN) waitInput = true;
    else arm(gap());
  };

  const timers = [];
  const start = () => {
    if (testSpec) {
      for (const part of testSpec.split(",")) {
        const [name, at] = part.split("@");
        timers.push(setTimeout(() => due(name), Math.max(0, Number(at) * 1000 - performance.now())));
      }
    } else {
      arm(FIRST_MS[0] + Math.random() * (FIRST_MS[1] - FIRST_MS[0]) - performance.now());
    }
  };

  // anything that stops motion ends the flight and, for the random life,
  // the timer; it starts again with a fresh gap
  const pause = () => {
    queue.length = 0;
    land();
    if (!testSpec) {
      clearTimeout(timer);
      timer = 0;
    }
  };
  const resume = () => {
    if (!testSpec && !timer && !waitInput && allows("decorative") && document.visibilityState === "visible") {
      arm(gap());
    }
  };
  const onMotion = () => {
    if (allows("decorative")) resume();
    else pause();
  };
  const onVisible = () => {
    if (document.visibilityState === "visible") resume();
    else pause();
  };
  const onToggle = (e) => {
    if (e.newState === "open") land();
  };
  const onInput = () => {
    if (!waitInput) return;
    waitInput = false;
    played = 0;
    resume();
  };
  const unsubscribe = subscribe(onMotion);
  document.addEventListener("visibilitychange", onVisible);
  document.addEventListener("toggle", onToggle, true);
  for (const type of INPUTS) window.addEventListener(type, onInput, { capture: true, passive: true });
  start();

  return () => {
    unsubscribe();
    document.removeEventListener("visibilitychange", onVisible);
    document.removeEventListener("toggle", onToggle, true);
    for (const type of INPUTS) window.removeEventListener(type, onInput, { capture: true });
    for (const t of timers) clearTimeout(t);
    clearTimeout(timer);
    queue.length = 0;
    land();
  };
}

export function init({ nodes }) {
  // the other theme's drawing (features/theme.js) joins the sky now, so the
  // first switch has only to paint it
  const alt = document.getElementById("qd-scene-alt");
  alt?.replaceWith(alt.content);
  const scene = nodes[0];
  const stopPages = pages();
  const life = scene && scene.querySelector(".scene__life");
  const stopLife = life ? scheduler(life) : () => {};
  return () => {
    stopLife();
    stopPages();
  };
}
