// Liquid glass, the part CSS cannot do (owner, 28/12/2026: glass at its
// maximum). css/glass.css draws the panes and blurs what lies behind them;
// this module adds two things and the page is whole without either.
//
// 1. The edges bend the picture, as a lens does: each pane gets an SVG
//    displacement filter of its own size (--lens-bend on the pane), drawn
//    from two gradients in the page itself (no image, so the policy's
//    img-src stays as it is). Only Chromium takes an SVG filter in
//    backdrop-filter; elsewhere the panes only blur.
// 2. A machine that cannot keep up steps down. While a page turns
//    (<html data-turning>, features/cardfx.js) the frames are timed: when
//    one in ten takes longer than SLOW_MS, <html data-glass="calm"> (the
//    cards stop blurring during a turn), and after two more slow turns in a
//    row "plain" (painted glass, no blur) until the page is opened again.
//
// "Chữ to" and "plain" are painted glass, so they get no filter; reduced
// transparency, more contrast and forced colours turn the blur off in CSS.

import { all, root } from "../core/dom.js";

const NS = "http://www.w3.org/2000/svg";
const PANES = ".cap > .lg__lens, main :is(.card, .door, .sc, .pstrip, .today, .lz)";
const EDGE = 20; // px of edge that bend
const PULL = 74; // the displacement scale, px
const SLOW_MS = 34;

function node(tag, set, parent) {
  const el = document.createElementNS(NS, tag);
  for (const k in set) el.setAttribute(k, set[k]);
  parent.append(el);
  return el;
}

/** The pane's map: red pulls sideways, green up and down, half is still. */
function bend(svg, id, w, h) {
  svg.replaceChildren();
  const map = node("g", { id: `${id}m` }, svg);
  for (const [axis, size] of [["x", w], ["y", h]]) {
    const edge = Math.min(EDGE, size * 0.35) / size;
    const g = node("linearGradient", { id: id + axis, x2: axis === "x" ? 1 : 0, y2: axis === "x" ? 0 : 1 }, svg);
    for (const t of [1, 0.75, 0.5, 0.25, 0, -0.25, -0.5, -0.75, -1]) {
      const v = Math.round(127.5 + 127.5 * t ** 3);
      node("stop", { offset: t > 0 ? (1 - t) * edge : 1 - (1 + t) * edge, "stop-color": axis === "x" ? `rgb(${v},0,0)` : `rgb(0,${v},0)` }, g);
      if (!t) node("stop", { offset: edge, "stop-color": axis === "x" ? "rgb(128,0,0)" : "rgb(0,128,0)" }, g);
    }
    node("rect", { width: w, height: h, fill: `url(#${id}${axis})` }, map).style.mixBlendMode = "screen";
  }
  const f = node("filter", { id, filterUnits: "userSpaceOnUse", primitiveUnits: "userSpaceOnUse", x: 0, y: 0, width: w, height: h, "color-interpolation-filters": "sRGB" }, svg);
  node("feImage", { href: `#${id}m`, x: 0, y: 0, width: w, height: h, result: "m" }, f);
  node("feDisplacementMap", { in: "SourceGraphic", in2: "m", scale: PULL, xChannelSelector: "R", yChannelSelector: "G" }, f);
}

function edges() {
  if (!navigator.userAgentData?.brands.some((b) => b.brand === "Chromium")) return;
  const panes = new Map();
  const draw = () => {
    const painted = root.dataset.big === "on" || root.dataset.glass === "plain";
    for (const [el, p] of panes) {
      const w = el.offsetWidth;
      const h = el.offsetHeight;
      if (painted || !w) {
        el.style.removeProperty("--lens-bend");
        p.size = "";
      } else if (p.size !== `${w},${h}`) {
        p.size = `${w},${h}`;
        bend(p.svg, p.id, w, h);
        el.style.setProperty("--lens-bend", `url(#${p.id}) blur(5px) saturate(1.6)`);
      }
    }
  };
  all(PANES).forEach((el, i) => {
    // the apps card and Shortcut are only the frame of their groups there
    if (getComputedStyle(el).backdropFilter === "none") return;
    const svg = node("svg", { class: "lens-map", width: 0, height: 0, "aria-hidden": "true" }, document.body);
    panes.set(el, { id: `lens${i}`, svg, size: "" });
  });
  const size = new ResizeObserver(draw);
  for (const el of panes.keys()) size.observe(el);
  new MutationObserver(draw).observe(root, { attributeFilter: ["data-big", "data-glass"] });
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
      if (frames || root.dataset.big === "on" || root.dataset.glass === "plain") return;
      frames = [];
      requestAnimationFrame(tick);
      return;
    }
    const d = (frames || []).map((t, i, a) => t - a[i - 1]).slice(1).sort((a, b) => a - b);
    frames = null;
    if (!d.length || document.hidden) return;
    slow = d[Math.floor(d.length * 0.9)] > SLOW_MS ? slow + 1 : 0;
    if (slow === 1 && !root.dataset.glass) {
      slow = 0;
      root.dataset.glass = "calm";
    } else if (slow > 1) root.dataset.glass = "plain";
  }).observe(root, { attributeFilter: ["data-turning"] });
}

export function init() {
  edges();
  pace();
}
