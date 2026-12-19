// Rendered contrast (the idea of docs/mockups/tools/contrast-render.mjs,
// written again for the server-rendered page): read the real pixels behind
// each piece of text instead of the modelled token pairs.
//
// For one view: list the visible text (colour with alpha and ancestor
// opacity, size, weight, line boxes), make all text transparent, take a
// screenshot, and take the median-luminance pixel under each line box as the
// background. WCAG 2.x ratio; large text (>= 24 px, or >= 18.66 px and bold)
// needs 3:1, other text 4.5:1. Status marks are UI graphics: their fill
// against the ring of pixels around them needs 3:1.
// Limits: text in pseudo-elements and iframes is not sampled; text under
// another element (a sticky bar), even in part, is skipped in that view and
// taken in another scroll position.

import { decodePng } from "./png.mjs";

/** Runs in the page: text and marks visible in the viewport, within `scope`. */
export function collect(scope) {
  const root = scope ? document.querySelector(scope) : document.body;
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 1;
  const ctx = canvas.getContext("2d", { willReadFrequently: true });
  const rgba = (css) => {
    ctx.clearRect(0, 0, 1, 1);
    ctx.fillStyle = "#000";
    ctx.fillStyle = css;
    ctx.fillRect(0, 0, 1, 1);
    const d = ctx.getImageData(0, 0, 1, 1).data;
    return [d[0], d[1], d[2], d[3] / 255];
  };
  const opacity = (el) => {
    let o = 1;
    for (let e = el; e; e = e.parentElement) o *= Number(getComputedStyle(e).opacity);
    return o;
  };
  const name = (el) => {
    const parts = [];
    for (let e = el; e && e !== document.body && parts.length < 3; e = e.parentElement) {
      parts.unshift(`${e.tagName.toLowerCase()}${e.id ? `#${e.id}` : ""}${e.classList.length ? `.${Array.from(e.classList).join(".")}` : ""}`);
    }
    return parts.join(" > ");
  };
  const related = (a, b) => a === b || a.contains(b) || b.contains(a);
  // the centre, the top and the bottom of the box must all be free: a
  // fixed bar (the phone jump bar) may cover a line box only in part
  const clear = (el, r) => {
    const x = Math.min(vw - 1, Math.max(0, r.x + r.width / 2));
    const ys = [r.y + r.height / 2, r.y + 1, r.y + r.height - 1].map((y) => Math.min(vh - 1, Math.max(0, y)));
    return ys.every((y) => {
      for (const hit of document.elementsFromPoint(x, y)) {
        if (related(hit, el)) return true;
        const cs = getComputedStyle(hit);
        if (cs.pointerEvents === "none") continue;
        return false;
      }
      return false;
    });
  };
  const inView = (r) => r.width >= 2 && r.height >= 2 && r.top >= 0 && r.bottom <= vh && r.left >= 0 && r.right <= vw;

  const texts = [];
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    const text = node.textContent.replace(/\s+/g, " ").trim();
    if (!text) continue;
    const el = node.parentElement;
    if (!el || el.closest("script, style, template, .sr, svg")) continue;
    if (!el.checkVisibility({ opacityProperty: true, visibilityProperty: true, contentVisibilityAuto: true })) continue;
    const range = document.createRange();
    range.selectNodeContents(node);
    const rects = Array.from(range.getClientRects()).filter((r) => r.width >= 2 && r.height >= 2);
    if (!rects.length || !rects.every(inView) || !rects.every((r) => clear(el, r))) continue;
    const cs = getComputedStyle(el);
    const color = rgba(cs.color);
    color[3] *= opacity(el);
    const size = parseFloat(cs.fontSize);
    const weight = Number(cs.fontWeight) || 400;
    if (!el.dataset.ctx) el.dataset.ctx = String(document.querySelectorAll("[data-ctx]").length);
    texts.push({
      key: `${el.dataset.ctx}:${text.slice(0, 40)}`,
      text: text.slice(0, 60),
      where: name(el),
      color,
      size,
      weight,
      large: size >= 24 || (size >= 18.66 && weight >= 700),
      rects: rects.map((r) => ({ x: r.x, y: r.y, w: r.width, h: r.height })),
    });
  }

  const marks = [];
  for (const el of root.querySelectorAll(".mark")) {
    if (!el.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
    const r = el.getBoundingClientRect();
    if (!inView(r) || !clear(el, r)) continue;
    const cs = getComputedStyle(el);
    // The visible sign is the border when there is one (the dashed ring of
    // "unknown"), else the fill.
    const ring = cs.borderTopStyle !== "none" && parseFloat(cs.borderTopWidth) > 0;
    const fill = ring ? rgba(cs.borderTopColor) : rgba(cs.backgroundColor);
    fill[3] *= opacity(el);
    const state = el.closest("[data-state]")?.dataset.state || "?";
    if (!el.dataset.ctx) el.dataset.ctx = `m${document.querySelectorAll("[data-ctx]").length}`;
    marks.push({ key: `mark:${el.dataset.ctx}`, where: `${name(el)} (${state})`, color: fill, rect: { x: r.x, y: r.y, w: r.width, h: r.height } });
  }
  return { texts, marks };
}

const HIDE_TEXT = `*, *::before, *::after {
  color: transparent !important;
  -webkit-text-fill-color: transparent !important;
  text-shadow: none !important;
  text-decoration-color: transparent !important;
  caret-color: transparent !important;
  transition: none !important;
}`;

function lin(c) {
  const s = c / 255;
  return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
}
const lum = ([r, g, b]) => 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
export function ratio(a, b) {
  const [l1, l2] = [lum(a), lum(b)].sort((x, y) => y - x);
  return (l1 + 0.05) / (l2 + 0.05);
}
const over = (fg, bg) => [0, 1, 2].map((i) => fg[i] * fg[3] + bg[i] * (1 - fg[3]));

function pixels(img, boxes) {
  const out = [];
  for (const { x, y, w, h, hole } of boxes) {
    const x0 = Math.max(0, Math.floor(x));
    const y0 = Math.max(0, Math.floor(y));
    const x1 = Math.min(img.width, Math.ceil(x + w));
    const y1 = Math.min(img.height, Math.ceil(y + h));
    for (let py = y0; py < y1; py++) {
      for (let px = x0; px < x1; px++) {
        if (hole && px >= hole.x && px < hole.x + hole.w && py >= hole.y && py < hole.y + hole.h) continue;
        const i = (py * img.width + px) * 3;
        out.push([img.rgb[i], img.rgb[i + 1], img.rgb[i + 2]]);
      }
    }
  }
  return out;
}

function median(list) {
  if (!list.length) return null;
  const sorted = list.map((p) => [lum(p), p]).sort((a, b) => a[0] - b[0]);
  return sorted[Math.floor(sorted.length / 2)][1];
}

/**
 * Measures the current view. `seen` holds keys measured before (each piece
 * of text is measured once per page state); returns the new results.
 */
export async function measureView(page, scope, seen) {
  const { texts, marks } = await page.evaluate(collect, scope);
  const style = await page.addStyleTag({ content: HIDE_TEXT });
  await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
  const img = decodePng(await page.screenshot({ animations: "disabled", caret: "hide" }));
  await style.evaluate((s) => s.remove());
  const results = [];
  for (const t of texts) {
    if (seen.has(t.key)) continue;
    seen.add(t.key);
    const bg = median(pixels(img, t.rects));
    if (!bg) continue;
    const fg = over(t.color, bg);
    results.push({ kind: "text", where: t.where, text: t.text, ratio: ratio(fg, bg), need: t.large ? 3 : 4.5, fg, bg, size: t.size, weight: t.weight });
  }
  for (const m of marks) {
    if (seen.has(m.key)) continue;
    seen.add(m.key);
    const { x, y, w, h } = m.rect;
    const ring = { x: x - 3, y: y - 3, w: w + 6, h: h + 6, hole: { x: Math.floor(x), y: Math.floor(y), w: Math.ceil(w), h: Math.ceil(h) } };
    const bg = median(pixels(img, [ring]));
    if (!bg) continue;
    const fg = over(m.color, bg);
    results.push({ kind: "mark", where: m.where, text: "", ratio: ratio(fg, bg), need: 3, fg, bg });
  }
  return results;
}

export function describe(r) {
  const hex = (c) => `#${c.map((v) => Math.round(v).toString(16).padStart(2, "0")).join("")}`;
  return `${r.ratio.toFixed(2)} < ${r.need} ${r.kind} "${r.text}" ${hex(r.fg)} on ${hex(r.bg)} at ${r.where}`;
}
