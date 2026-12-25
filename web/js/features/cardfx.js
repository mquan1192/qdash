// Card effects (layout v3, owner 18/12/2026; owner changes of 20/12 and
// 21/12/2026), one module so that all cost the page one request (R2-PLAN
// § 3.1). All are decorative: they run only under data-motion="full", move
// only opacity and transform (CLS 0), and the content is whole without
// script.
//
// Overview entrance (every page open): css/motion.css plays it on every
// load (boot.js sets <html data-entrance="">): the cards fade in and move
// from the centre of the screen out to their place, row by row, the Today
// card (the clock, the LCP element) never moves. This module waits for its
// animations to end and sets data-entrance="done", at once when none runs
// (motion not full, or this module came late), so the CSS no longer
// matches and a later change of motion never plays it again within the
// same page view. The scene's actors and the occasion effect wait for
// "done".
//
// Page change (owner, 21/12/2026 20:30 and 23:52 VN): change(land) is the
// one way a page turns by the wheel, a key or the jump bar
// (features/jump.js). The cards on screen fade out (0.25 s, no move),
// land() moves the page at once (no scroll travel), then the cards now on
// screen fade in and move out from the centre of the screen to their
// place: each starts 16 px nearer the centre (a card at the centre does
// not move) and at 98 % of its size, 0.6 s. The order is by rows, top to
// bottom, left to right within a row (tops within 24 px are one row), 150
// ms apart (closer when there are many, the last starts by 0.75 s); owner,
// 22/12/2026: each card a little faster, a little longer between them. The
// same both ways. A landing asked for while the old page fades out
// replaces the one waiting, so no input is lost and the page moves once.
// A page that comes into view by the user's own free scroll (a finger, a
// wheel without the pager) fades in the same way, without the fade out.
// Anything else (script, the scroll bar) shows the cards at once. The
// Today card never takes part. Not "full" (reduced motion, effects off,
// idle): no animation, land() runs at once. A new page change, and
// printing, end the one still running; at rest nothing is left running or
// set.

import { allows } from "../core/motion.js";

const OUT_MS = 250;
const IN_MS = 600;
const STEP_MS = 150;
const LAST_MS = 750;
// how far a card starts towards the centre of the screen
const NEAR_PX = 16;
// cards whose tops are this close share a row
const ROW_PX = 24;
const EASE = "cubic-bezier(0.2, 0.8, 0.2, 1)";
const CARDS = "main > .pg :is(.hero__body > :not(.today-wrap, .hcol), .hcol > *, .pg__grid > *)";
// long enough for a fling's momentum and the snap that follows it
const INPUT_MS = 2000;
// what scrolls a page freely: a wheel, a finger, a scroll key
const INPUTS = ["wheel", "touchmove", "keydown"];
const KEYS = new Set(["PageDown", "PageUp", "ArrowDown", "ArrowUp", "Home", "End", " "]);

const running = new Set();
// blocks of cards that have been wholly off screen (they play when back)
const away = new Set();
let next = null; // the landing that waits for the fade out

function track(a) {
  running.add(a);
  const end = () => running.delete(a);
  a.finished.then(end, end);
  return a;
}

function stop() {
  for (const a of running) a.cancel();
  running.clear();
}

/** The cards on screen now, under the header. */
function onScreen() {
  const top = parseFloat(getComputedStyle(document.documentElement).scrollPaddingTop) || 0;
  return Array.from(document.querySelectorAll(CARDS)).filter((el) => {
    const r = el.getBoundingClientRect();
    return r.height > 0 && r.bottom > top && r.top < window.innerHeight;
  });
}

/** The keyframes of a card whose box is `r`: from 16 px nearer the centre of the screen. */
function inFrom(r) {
  const dx = window.innerWidth / 2 - (r.left + r.width / 2);
  const dy = window.innerHeight / 2 - (r.top + r.height / 2);
  const d = Math.hypot(dx, dy);
  // a card at the centre does not move; one near it moves less
  const k = d ? Math.min(NEAR_PX, d) / d : 0;
  const x = Math.round(dx * k * 10) / 10;
  const y = Math.round(dy * k * 10) / 10;
  return [
    { opacity: 0, transform: `translate(${x}px, ${y}px) scale(0.98)` },
    { opacity: 1, transform: "none" },
  ];
}

/** Fades the cards in, row by row (top to bottom, left to right), each from nearer the centre. */
function show(list) {
  // every box is read before the first animation starts
  const boxes = list.map((el) => [el, el.getBoundingClientRect()]).sort((a, b) => a[1].top - b[1].top);
  const rows = [];
  for (const b of boxes) {
    const row = rows[rows.length - 1];
    if (row && b[1].top - row[0][1].top <= ROW_PX) row.push(b);
    else rows.push([b]);
  }
  const order = rows.flatMap((row) => row.sort((a, b) => a[1].left - b[1].left));
  const step = Math.min(STEP_MS, LAST_MS / Math.max(1, order.length - 1));
  return order.map(([el, r], i) => track(el.animate(inFrom(r), { duration: IN_MS, delay: Math.round(i * step), easing: EASE, fill: "backwards" })));
}

/** Turns the page: the cards fade out, land() moves it at once, the new cards fade in. */
export function change(land) {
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
  const from = list.map((el) => getComputedStyle(el).opacity);
  stop();
  const out = list.map((el, i) => track(el.animate([{ opacity: from[i] }, { opacity: 0 }], { duration: OUT_MS, easing: "ease-in", fill: "forwards" })));
  setTimeout(
    () => {
      const go = next;
      next = null;
      if (!go) return;
      go();
      const now = allows("decorative") ? onScreen() : [];
      // the observer leaves these blocks to this change
      for (const el of now) away.delete(el.parentElement);
      for (const a of out) if (now.includes(a.effect.target)) a.cancel();
      // the old cards stay faded (under the header's glass) until the new ones are in
      Promise.allSettled(show(now).map((a) => a.finished)).then(() => {
        for (const a of out) a.cancel();
      });
    },
    list.length ? OUT_MS : 0,
  );
}

function freeScroll() {
  if (!("IntersectionObserver" in window) || !("animate" in Element.prototype)) return undefined;
  const blocks = Array.from(document.querySelectorAll("main > .pg :is(.hero__body, .pg__grid)"));
  if (!blocks.length) return undefined;
  let input = -Infinity;
  const onInput = (e) => {
    if (e.type !== "keydown" || KEYS.has(e.key)) input = performance.now();
  };
  for (const type of INPUTS) window.addEventListener(type, onInput, { capture: true, passive: true });
  window.addEventListener("beforeprint", stop);

  // the screen and a 24 px rim below it: a block starts as its edge is
  // about to come in, so no card is seen before it plays; at the top the
  // header's glass covers the edge, so the overview's cards, which end
  // under the header on the next page, count as gone and play on the way
  // back up. Nothing waits hidden off screen (print, find in page and a
  // script's scroll see every card)
  const io = new IntersectionObserver(
    (entries) => {
      const due = [];
      for (const e of entries) {
        if (!e.isIntersecting) away.add(e.target);
        else if (away.delete(e.target)) due.push(e.target);
      }
      if (!due.length || next || performance.now() - input > INPUT_MS || !allows("decorative")) return;
      stop();
      show(due.flatMap((b) => Array.from(b.querySelectorAll(CARDS))));
    },
    { rootMargin: "0px 0px 24px" },
  );
  for (const block of blocks) io.observe(block);
  return () => {
    for (const type of INPUTS) window.removeEventListener(type, onInput, { capture: true });
    io.disconnect();
    window.removeEventListener("beforeprint", stop);
    stop();
    away.clear();
  };
}

const ENTRANCE_MAX_MS = 2000;

function entrance() {
  const root = document.documentElement;
  if (root.dataset.entrance !== "") return undefined;
  const anims = document.getAnimations().filter((a) => a.animationName === "qd-card-in");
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
