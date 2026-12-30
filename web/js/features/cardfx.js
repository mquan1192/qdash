// Card effects (owner, 28/12/2026; it replaces the order from the centre of
// 21 and 22/12), one module so that all cost the page one request (R2-PLAN
// § 3.1). All are decorative: they run only under data-motion="full", move
// only opacity and transform (CLS 0), and the content is whole without
// script.
//
// Overview entrance (every page open): css/motion.css plays it on every
// load (boot.js sets <html data-entrance="">). This module waits for its
// animations to end and sets data-entrance="done", at once when none runs
// (motion not full, or this module came late), so the CSS no longer
// matches and a later change of motion never plays it again within the
// same page view. The scene's actors and the occasion effect wait for
// "done".
//
// Page change: change(land, dir) is the one way a page turns by the wheel,
// a key or the jump bar (features/jump.js). The cards on screen fade out,
// land() moves the page at once (no scroll travel), then the cards now on
// screen fade in almost together, 8 px along the scroll: from below when
// the page goes down, from above (the lowest first) when it goes up. With
// them the prices slide in row by row, the news one by one and the icons
// bounce. A landing asked for while the old page fades out replaces the
// one waiting, so no input is lost and the page moves once. The Today card
// never takes part. <html data-turning> is there from the first frame to
// the last (features/glass.js times it).
// bump(dir): a scroll past the first or the last page; the cards give 6 px
// and come back.
// A card that comes into view by the user's own free scroll (a finger, a
// wheel without the pager) fades in with a 6 px move. Anything else
// (script, the scroll bar) shows the cards at once.
// On a phone the header comes back when the page scrolls up (<html
// data-bar="on">, "off" while it goes down; css/header.css).
//
// "Chữ to" (<html data-big="on">): only fades, nothing moves. Not "full"
// (reduced motion, effects off, idle): no animation, land() runs at once. A
// new page change, and printing, end the one still running; at rest
// nothing is left running or set.

import { all, root } from "../core/dom.js";
import { allows } from "../core/motion.js";

const OUT_MS = 165;
const IN_MS = 460;
const EASE = "cubic-bezier(0.2, 0.8, 0.2, 1)";
const SPRING = "linear(0, 0.36 9%, 0.79 19%, 1.02 27%, 1.09 35%, 1.075 44%, 1.01 58%, 0.99 70%, 1)";
const CARDS = "main > .pg :is(.hero__body > :not(.today-wrap, .hcol), .hcol > *, .pg__grid > *)";
const ICONS = ":is(.tile__icon, .sc__a) img";
// cards whose tops are this close share a row
const ROW_PX = 24;
// long enough for a fling's momentum and the snap that follows it
const INPUT_MS = 2000;
// what scrolls a page freely: a wheel, a finger, a scroll key
const INPUTS = ["wheel", "touchmove", "keydown"];
const KEYS = new Set(["PageDown", "PageUp", "ArrowDown", "ArrowUp", "Home", "End", " "]);

const running = new Set();
// cards that have been wholly off screen (they play when back)
const away = new Set();
let next = null; // the landing that waits for the fade out
let bumped = 0;

const still = () => root.dataset.big === "on";

function play(el, frames, options) {
  const a = el.animate(frames, { easing: EASE, fill: "backwards", ...options });
  running.add(a);
  const end = () => running.delete(a);
  a.finished.then(end, end);
  return a;
}

function stop() {
  for (const a of running) a.cancel();
  running.clear();
}

/** From `opacity`, `y` px off (not with "Chữ to"), to its place. */
const from = (opacity, y) => [
  { opacity, transform: still() ? "none" : `translateY(${y}px)` },
  { opacity: 1, transform: "none" },
];

/** The cards on screen now, under the header. */
function onScreen() {
  const top = parseFloat(getComputedStyle(root).scrollPaddingTop) || 0;
  return all(CARDS).filter((el) => {
    const r = el.getBoundingClientRect();
    return r.height > 0 && r.bottom > top && r.top < window.innerHeight;
  });
}

/** Plays `els` one after the other, `step` ms apart, the last by `last` ms. */
function each(els, step, last, frames, options) {
  const gap = Math.min(step, last / Math.max(1, els.length - 1));
  return els.map((el, i) => play(el, frames, { duration: 380, ...options, delay: Math.round((options.delay || 0) + i * gap) }));
}

/** Fades the cards in, and what is inside them. */
function show(cards, dir) {
  // every box is read before the first animation starts
  const boxes = cards.map((el) => [el, el.getBoundingClientRect()]);
  const list = boxes.sort(([, a], [, b]) => (Math.abs(a.top - b.top) > ROW_PX ? a.top - b.top : a.left - b.left)).map(([el]) => el);
  if (dir < 0) list.reverse();
  const anims = each(list, still() ? 0 : 45, 180, from(0, dir * 8), { duration: IN_MS });
  if (still()) return anims;
  const inside = (sel) => list.flatMap((c) => all(sel, c));
  const y = (v, unit) => `translateY(${dir * v}${unit})`;
  anims.push(
    ...each(inside(ICONS), 15, 150, [{ transform: `${y(6, "px")} scale(0.92)` }, { transform: "none" }], { duration: 470, delay: 80, easing: SPRING }),
    ...each(inside(".prow__val .tnum"), 75, 240, [{ opacity: 0, transform: y(50, "%") }, { opacity: 1, transform: "none" }], { delay: 80 }),
  );
  for (const ol of inside(".news__list")) {
    const rows = Array.from(ol.children).filter((li) => li.offsetParent);
    anims.push(...each(dir < 0 ? rows.reverse() : rows, 45, 240, from(0, dir * 8), { delay: 80 }));
  }
  return anims;
}

/** Turns the page: the cards fade out, land() moves it at once, the new cards fade in. */
export function change(land, dir) {
  if (!allows("decorative")) {
    next = null;
    stop();
    land();
    return;
  }
  const waiting = next;
  next = land;
  if (waiting) return;
  const list = onScreen();
  const seen = list.map((el) => getComputedStyle(el).opacity);
  stop();
  root.dataset.turning = "";
  const out = list.map((el, i) => play(el, [{ opacity: seen[i] }, { opacity: 0 }], { duration: OUT_MS, easing: "ease-in", fill: "forwards" }));
  setTimeout(
    () => {
      const go = next;
      next = null;
      // motion went off meanwhile: that change has already landed
      if (!go) return delete root.dataset.turning;
      go();
      const now = allows("decorative") ? onScreen() : [];
      // the observer leaves these cards to this change
      for (const el of now) away.delete(el);
      for (const a of out) if (now.includes(a.effect.target)) a.cancel();
      // the old cards stay faded (under the header's glass) until the new ones are in
      const ins = show(now, dir);
      Promise.allSettled(ins.map((a) => a.finished)).then(() => {
        for (const a of out) a.cancel();
        // not when the next change already runs
        if (!next && !running.size) delete root.dataset.turning;
      });
    },
    list.length ? OUT_MS : 0,
  );
}

/** Past the first or the last page: the cards give a little and come back. */
export function bump(dir) {
  const now = performance.now();
  if (still() || next || now - bumped < 500 || !allows("decorative")) return;
  bumped = now;
  for (const el of onScreen()) {
    play(el, [{ transform: "none" }, { transform: `translateY(${-dir * 6}px)`, offset: 0.25 }, { transform: "none" }], { duration: 400, easing: "ease-out" });
  }
}

function freeScroll() {
  const phone = window.matchMedia("(max-width: 759.98px)");
  let y = window.scrollY;
  let way = 1;
  let run = 0; // px since the last turn of direction
  let input = -Infinity;
  const onInput = (e) => {
    if (e.type !== "keydown" || KEYS.has(e.key)) input = performance.now();
  };
  const onScroll = () => {
    const d = window.scrollY - y;
    y = window.scrollY;
    if (!d) return;
    if (Math.sign(d) !== way) run = 0;
    way = Math.sign(d);
    run += Math.abs(d);
    if (!phone.matches || y < 90) delete root.dataset.bar;
    // a jump to a page lands on its title: the header stays away
    else if (way > 0 || Math.abs(d) > window.innerHeight / 2) root.dataset.bar = "off";
    else if (run > 28 || !root.dataset.bar) root.dataset.bar = "on";
  };
  for (const type of INPUTS) window.addEventListener(type, onInput, { capture: true, passive: true });
  window.addEventListener("scroll", onScroll, { passive: true });
  window.addEventListener("beforeprint", stop);

  // the screen and a 24 px rim below it: a card starts as its edge is about
  // to come in. Nothing waits hidden off screen (print, find in page and a
  // script's scroll see every card)
  const io = new IntersectionObserver(
    (entries) => {
      const due = [];
      for (const e of entries) {
        if (!e.isIntersecting) away.add(e.target);
        else if (away.delete(e.target)) due.push(e.target);
      }
      if (next || performance.now() - input > INPUT_MS || !allows("decorative")) return;
      for (const el of due) {
        play(el, from(0.4, way * 6), { duration: 400 });
        if (!still()) each(all(ICONS, el), 15, 150, [{ transform: "scale(0.9)" }, { transform: "none" }], { duration: 450, easing: SPRING });
      }
    },
    { rootMargin: "0px 0px 24px" },
  );
  for (const el of all(CARDS)) io.observe(el);
  return () => {
    for (const type of INPUTS) window.removeEventListener(type, onInput, { capture: true });
    window.removeEventListener("scroll", onScroll);
    io.disconnect();
    window.removeEventListener("beforeprint", stop);
    stop();
    away.clear();
  };
}

const ENTRANCE_MAX_MS = 2000;

function entrance() {
  if (root.dataset.entrance !== "") return undefined;
  const anims = document.getAnimations().filter((a) => /^qd-(card|icon)-in$/.test(a.animationName));
  let timer = 0;
  const done = () => {
    clearTimeout(timer);
    if (root.dataset.entrance === "") root.dataset.entrance = "done";
  };
  if (!anims.length) {
    done();
    return undefined;
  }
  // a cancelled animation (motion went off) ends it too; the timer is a
  // safety net
  Promise.allSettled(anims.map((a) => a.finished)).then(done);
  timer = setTimeout(done, ENTRANCE_MAX_MS);
  return () => clearTimeout(timer);
}

export function init() {
  const stops = [entrance(), freeScroll()].filter(Boolean);
  return () => {
    for (const stop of stops) stop();
  };
}
