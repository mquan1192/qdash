// Number roll (R2-PLAN § 2.5, task R2-12): a live number that changes on
// screen (a price, the temperature, the count of running apps) rolls its
// changed digits into place. core/dom.js loads this module once the page
// has rested after its load (never in the first load) and calls it from
// change(), which every live value goes through.
//
// The new value is written into the element's own text node at once, so
// screen readers, textContent and every test read the exact value at every
// moment. The text is only painted transparent while a layer of
// aria-hidden boxes, made of attributes and pseudo-elements (no text node),
// draws the same characters at the positions the browser gave the real
// ones (measured once with a Range): unchanged characters stand still,
// each changed digit is a column of the old and the new digit moved by
// one line with transform (MS, a short stagger). The layer is out of flow:
// no box moves (CLS 0). When it ends, the layer goes and the real text
// shows again; no fill, nothing left running.
//
// Only under data-motion="full", on a visible tab, for an element on
// screen and two values of the same form (the same characters around the
// digits). Reduced motion: a 160 ms fade of the new value. Off (effects
// switch or idle): the value just changes, and a change of motion ends a
// running roll at once (core/motion.js cancels every script animation when
// motion goes off; the cancel ends the roll). No import: core/dom.js loads
// this module, and core/motion.js imports core/dom.js; the motion state is
// read from <html data-motion>, which only core/motion.js writes.

const motion = () => document.documentElement.dataset.motion;

const MS = 400;
const STEP_MS = 24;
const STEPS = 4;
const FADE_MS = 160;
const EASE = "cubic-bezier(.22,.8,.24,1)";
const running = new Map(); // element → stop()

const isDigit = (c) => c !== undefined && c >= "0" && c <= "9";
const form = (s) => s.replace(/\d/g, "0");
// one number (digits and the separators inside it) between fixed words
const NUMBER = /^(\D*?)(\d[\d.,\s\u00a0\u202f]*?)(\D*)$/;

/**
 * The characters of `after`, each paired with the character of `before`
 * at the same place, or null when the two are not the same kind of value.
 * Same form: position by position; otherwise one number between the same
 * words, aligned on the right (its units with its units).
 */
export function pairs(before, after) {
  if (before === after || after.length > 24 || !/\d/.test(before) || !/\d/.test(after)) return null;
  const b = [...before];
  const a = [...after];
  if (form(before) === form(after) && b.length === a.length) return a.map((c, i) => [b[i], c]);
  const mb = NUMBER.exec(before);
  const ma = NUMBER.exec(after);
  if (!mb || !ma || mb[1] !== ma[1] || mb[3] !== ma[3]) return null;
  const rb = [...mb[2]];
  const ra = [...ma[2]];
  const out = [];
  for (const c of ma[1]) out.push([c, c]);
  ra.forEach((c, i) => out.push([rb[rb.length - (ra.length - i)], c]));
  for (const c of ma[3]) out.push([c, c]);
  return out;
}

/** +1 when the value grew, -1 when it fell (digits read as one number). */
export function direction(before, after) {
  const n = (s) => Number(s.replace(/\D+/g, "")) * (/^\D*[-−]/.test(s) ? -1 : 1);
  return n(after) >= n(before) ? 1 : -1;
}

function stop(el) {
  running.get(el)?.();
}

function track(el, anims, cleanup) {
  let over = false;
  const end = () => {
    if (over) return;
    over = true;
    running.delete(el);
    for (const a of anims) a.cancel();
    cleanup();
  };
  running.set(el, end);
  Promise.all(anims.map((a) => a.finished)).then(end, end);
}

function onScreen(el) {
  const r = el.getBoundingClientRect();
  return r.width >= 4 && r.height >= 4 && r.bottom > 0 && r.top < window.innerHeight && r.right > 0 && r.left < window.innerWidth;
}

function fade(el) {
  track(el, [el.animate([{ opacity: 0 }, { opacity: 1 }], { duration: FADE_MS, easing: "linear" })], () => {});
}

function columns(el, list, up) {
  const node = el.firstChild;
  if (!node || node.nodeType !== Node.TEXT_NODE || el.childNodes.length !== 1) return;
  const layer = document.createElement("span");
  layer.className = "roll";
  layer.setAttribute("aria-hidden", "true");
  el.append(layer);
  el.classList.add("is-roll");
  const origin = layer.getBoundingClientRect();
  const range = document.createRange();
  const anims = [];
  const px = (v) => `${Math.round(v * 100) / 100}px`;
  let at = 0;
  let moved = 0;
  // the stagger runs from the last digit (the one that changes most often)
  const last = list.reduce((n, [a, b], i) => (a !== b && isDigit(b) ? i : n), 0);
  list.forEach(([a, b], i) => {
    range.setStart(node, at);
    range.setEnd(node, at + b.length);
    at += b.length;
    const r = range.getBoundingClientRect();
    const box = document.createElement("span");
    box.className = "roll__c";
    box.style.setProperty("--x", px(r.left - origin.left));
    box.style.setProperty("--y", px(r.top - origin.top));
    box.style.setProperty("--w", px(r.width));
    box.style.setProperty("--h", px(r.height));
    if (a !== b && isDigit(b)) {
      const strip = document.createElement("span");
      strip.className = "roll__s";
      // the top line shows first when the value grows
      strip.dataset.a = up > 0 ? (a ?? "") : b;
      strip.dataset.b = up > 0 ? b : (a ?? "");
      box.append(strip);
      const frames = [{ transform: "translateY(0)" }, { transform: "translateY(-50%)" }];
      if (up < 0) frames.reverse();
      const delay = Math.min(STEPS, Math.max(0, last - i)) * STEP_MS;
      // "backwards" holds the old digit through the stagger delay; nothing
      // is held after the end
      anims.push(strip.animate(frames, { duration: MS, delay, easing: EASE, fill: "backwards" }));
      moved++;
    } else {
      box.dataset.b = b;
    }
    layer.append(box);
  });
  if (!moved) {
    layer.remove();
    el.classList.remove("is-roll");
    return;
  }
  track(el, anims, () => {
    layer.remove();
    el.classList.remove("is-roll");
  });
}

/**
 * Rolls `el` from the text `before` to the text it holds now (written by
 * core/dom.js change(); its only content is that text).
 */
export function rollFrom(el, before) {
  if (!el) return;
  stop(el);
  const value = el.textContent;
  const m = motion();
  if (before === value || document.hidden || !el.isConnected || m === "off" || !onScreen(el)) return;
  if (m !== "full") {
    fade(el);
    return;
  }
  const list = pairs(before, value);
  if (list) columns(el, list, direction(before, value));
}
