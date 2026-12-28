// Liquid glass, the part CSS cannot do (owner, 28/12/2026, "Kính nổi": real
// glass only where something shows or moves behind it; the big cards are
// painted, css/glass.css). The page is whole without this module.
//
// 1. The edges bend the picture, as a lens does: a pane gets an SVG
//    displacement filter of its own size (--lens-bend on it), drawn from
//    two gradients in the page itself (no image, so the policy's img-src
//    stays as it is). Only Chromium takes an SVG filter in backdrop-filter;
//    elsewhere a pane blurs, and the small drops are clear with a rim.
//    Bent: the header's capsules, what floats over the page, the drop of
//    the jump bar while it slides (features/jump.js) and the lens of 2.
// 2. A lens over the app under the mouse or the keyboard focus: it sits on
//    that logo and slides on to the next one like a drop of water. It never
//    follows the pointer (owner, 20/12/2026).
// 3. A popover grows out of the button that opened it (its
//    transform-origin; the animation is css/motion.css).
// 4. As a page turns, a light passes behind the header's glass, the way the
//    pages go (not on a phone, css/scene.css). The cards themselves only
//    move 8 px (features/cardfx.js).
// 5. A machine that cannot keep up: while a page turns (<html
//    data-turning>) the frames are timed; when one in ten takes longer than
//    SLOW_MS twice in a row, <html data-glass="plain"> (painted glass; only
//    the header keeps a plain blur) until the page is opened again.
//
// "Chữ to", "plain", reduced transparency, more contrast and forced colours
// have none of 1 and 2; motion that is not "full" has no 4, and its lens
// does not slide.

import { all, one, root } from "../core/dom.js";
import { allows } from "../core/motion.js";

const NS = "http://www.w3.org/2000/svg";
const SLOW_MS = 34;
const GLIDE = "cubic-bezier(0.4, 0.1, 0.25, 1)";
// px of edge that bend, how far they pull, the magnification, what follows
const CAP = [18, 42, 1, "blur(3px) saturate(1.6)"];
const FLOAT = [20, 26, 1, "blur(9px) saturate(1.7)"];
const DROP = [13, 24, 1.22, "saturate(1.35)"];
const LENS = [12, 22, 1, "saturate(1.35)"];
const APPS = "main :is(.tile__link, .sc__a)";
const PAD = 9;

const chromium = navigator.userAgentData?.brands.some((b) => b.brand === "Chromium");
const solid = window.matchMedia("(prefers-reduced-transparency: reduce), (prefers-contrast: more), (forced-colors: active)");
const real = () => root.dataset.big !== "on" && root.dataset.glass !== "plain" && !solid.matches;

const maps = new Map(); // pane → { svg, id, size }

function node(tag, set, parent) {
  const el = document.createElementNS(NS, tag);
  for (const k in set) el.setAttribute(k, set[k]);
  parent.append(el);
  return el;
}

/** Bends what lies behind `el`: red pulls sideways, green up and down, half is still. */
function bend(el, [edge, push, zoom, then]) {
  const w = el.offsetWidth;
  const h = el.offsetHeight;
  if (!chromium || !real() || !w) return el.style.removeProperty("--lens-bend");
  let m = maps.get(el);
  if (!m) {
    m = { id: `lens${maps.size}`, svg: node("svg", { class: "lens-map" }, document.body) };
    maps.set(el, m);
  }
  const { svg, id } = m;
  if (m.size !== `${w},${h}`) {
    m.size = `${w},${h}`;
    svg.replaceChildren();
    const pull = 1 - 1 / zoom;
    const most = push + (Math.max(w, h) / 2) * pull;
    const map = node("g", { id: `${id}m` }, svg);
    for (const [axis, size] of [["x", w], ["y", h]]) {
      const band = Math.min(edge, size * 0.35) / size;
      const g = node("linearGradient", { id: id + axis, x2: axis === "x" ? 1 : 0, y2: axis === "x" ? 0 : 1 }, svg);
      const stop = (at, t) => {
        const v = Math.round(127.5 + (127.5 * (push * t ** 3 + (0.5 - at) * size * pull)) / most);
        node("stop", { offset: at, "stop-color": axis === "x" ? `rgb(${v},0,0)` : `rgb(0,${v},0)` }, g);
      };
      const steps = [1, 0.75, 0.5, 0.25, 0];
      for (const t of steps) stop((1 - t) * band, t);
      for (const t of steps.reverse()) stop(1 - (1 - t) * band, -t);
      node("rect", { width: w, height: h, fill: `url(#${id}${axis})` }, map).style.mixBlendMode = "screen";
    }
    const f = node("filter", { id, filterUnits: "userSpaceOnUse", x: 0, y: 0, width: w, height: h, "color-interpolation-filters": "sRGB" }, svg);
    node("feImage", { href: `#${id}m`, result: "m" }, f);
    node("feDisplacementMap", { in: "SourceGraphic", in2: "m", scale: 2 * most, xChannelSelector: "R", yChannelSelector: "G" }, f);
  }
  el.style.setProperty("--lens-bend", `url(#${id}) ${then}`);
}

function panes() {
  const caps = all(".cap > .lg__lens");
  const draw = () => {
    for (const el of caps) bend(el, CAP);
    for (const el of all(".pop:not(.srch):popover-open")) bend(el, FLOAT);
  };
  const size = new ResizeObserver(draw);
  for (const el of caps) size.observe(el);
  new MutationObserver(draw).observe(root, { attributeFilter: ["data-big", "data-glass"] });
  solid.addEventListener("change", draw);

  document.addEventListener(
    "beforetoggle",
    (e) => {
      const el = e.target;
      if (e.newState !== "open" || !el.matches(".pop")) return size.unobserve(el);
      const openers = all(`[popovertarget="${el.id}"]`);
      const by = openers.find((b) => b.matches(":focus")) || openers.find((b) => b.offsetWidth);
      requestAnimationFrame(() => {
        size.observe(el);
        // a phone's sheet comes from the bottom edge (css/fx.css)
        if (!by || getComputedStyle(el).animationName === "qd-sheet") return;
        const r = by.getBoundingClientRect();
        el.style.transformOrigin = `${Math.round(r.left + r.width / 2 - el.offsetLeft)}px ${Math.round(r.top + r.height / 2 - el.offsetTop)}px`;
      });
    },
    true,
  );

  const nav = one(".jump");
  if (!nav) return;
  new MutationObserver(() => {
    const a = one("[aria-current]", nav);
    const run = a ? a.getAnimations({ subtree: true }) : [];
    if (!run.some((x) => x.id === "drop")) return;
    bend(a, DROP);
    Promise.allSettled(run.map((x) => x.finished)).then(() => a.style.removeProperty("--lens-bend"));
  }).observe(nav, { subtree: true, attributeFilter: ["aria-current"] });
}

function lens() {
  const el = document.createElement("div");
  el.className = "loupe";
  el.hidden = true;
  document.body.append(el);
  let on = null; // the link under it
  let at = null; // its box in the page
  let last = null; // the slide that runs
  let timer = 0;
  // it fades in and out in css/glass.css
  const leave = (ms) => {
    clearTimeout(timer);
    timer = setTimeout(() => {
      on = at = null;
      el.hidden = true;
    }, ms);
  };
  const cover = (a) => {
    clearTimeout(timer);
    if (!real()) return leave(0);
    if (a === on) return;
    on = a;
    const icon = one(".tile__icon", a);
    const r = (icon || a).getBoundingClientRect();
    // not over the name below the logo
    const [w, h] = [r.width + PAD * 2, r.height + PAD + (icon ? 5 : PAD)].map(Math.round);
    const [x, y] = [r.left + window.scrollX - PAD, r.top + window.scrollY - PAD];
    el.hidden = false;
    el.style.width = `${w}px`;
    el.style.height = `${h}px`;
    el.style.left = `${x}px`;
    el.style.top = `${y}px`;
    el.style.borderRadius = `${w > h * 1.4 ? h / 2 : Math.min(w, h) * 0.36}px`;
    bend(el, LENS);
    const to = [x, y, w, h];
    last?.cancel();
    if (at && Math.hypot(x - at[0], y - at[1]) < 340 && allows("decorative")) {
      // drawn out towards the next logo, then round again
      const place = ([l, t, a1, b]) => ({ transform: `translate(${l - x + (a1 - w) / 2}px, ${t - y + (b - h) / 2}px) scale(${a1 / w}, ${b / h})` });
      const [l, t] = [Math.min(at[0], x), Math.min(at[1], y)];
      const wide = Math.max(at[0] + at[2], x + w) - l;
      const tall = Math.max(at[1] + at[3], y + h) - t;
      const mid = [l + wide * 0.12, t + tall * 0.07, wide * 0.76, tall * 0.86];
      last = el.animate([place(at), { ...place(mid), offset: 0.42 }, place(to)], { duration: 190, easing: GLIDE });
    }
    at = to;
  };
  const over = (e) => {
    const a = e.target.closest?.(APPS);
    if (a && (e.type === "focusin" ? a.matches(":focus-visible") : e.pointerType === "mouse")) cover(a);
    else if (on) leave(70);
  };
  document.addEventListener("pointerover", over);
  document.addEventListener("focusin", over);
  root.addEventListener("pointerleave", () => on && leave(70));
  // the page moves under it: it lets go at once
  for (const type of ["scroll", "resize", "beforetoggle"]) window.addEventListener(type, () => on && leave(0), { capture: true, passive: true });
  // css/door.css: no plate of its own under the lens
  const mark = () => {
    root.toggleAttribute("data-loupe", real());
    if (!real()) leave(0);
  };
  new MutationObserver(mark).observe(root, { attributeFilter: ["data-big", "data-glass"] });
  solid.addEventListener("change", mark);
  mark();
}

function streak() {
  const light = one(".scene__streak");
  if (!light) return;
  const pages = all("main > .pg").map((p) => p.id);
  let page = pages.indexOf(root.dataset.page);
  new MutationObserver(() => {
    const now = pages.indexOf(root.dataset.page);
    // the first mark of the page is not a turn
    const dir = page < 0 ? 0 : Math.sign(now - page);
    page = now;
    if (!dir || !real() || !allows("decorative")) return;
    const [from, to] = dir > 0 ? [-60, 160] : [160, -60];
    light.animate({ transform: [`translateX(${from}%)`, `translateX(${to}%)`], opacity: [0, 1, 1, 0] }, { duration: 760, easing: GLIDE });
  }).observe(root, { attributeFilter: ["data-page"] });
}

function pace() {
  let slow = 0;
  let frames = null;
  const tick = (t) => {
    if (!frames) return;
    frames.push(t);
    requestAnimationFrame(tick);
  };
  new MutationObserver(() => {
    if ("turning" in root.dataset) {
      if (frames || !real()) return;
      frames = [];
      requestAnimationFrame(tick);
      return;
    }
    const d = (frames || []).map((t, i, a) => t - a[i - 1]).slice(1).sort((a, b) => a - b);
    frames = null;
    if (!d[0] || document.hidden) return;
    slow = d[Math.floor(d.length * 0.9)] > SLOW_MS ? slow + 1 : 0;
    if (slow > 1) root.dataset.glass = "plain";
  }).observe(root, { attributeFilter: ["data-turning"] });
}

export function init() {
  panes();
  lens();
  streak();
  pace();
}
