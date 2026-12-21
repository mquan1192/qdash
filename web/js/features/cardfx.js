// Card effects (layout v3, owner 18/12/2026; owner changes of
// 20/12/2026), one module so that all cost the page one request (R2-PLAN
// § 3.1). All are decorative: they run only under data-motion="full" or
// "reduced" (fades only), move only transform and opacity (CLS 0), and the
// content is whole without script.
//
// Overview entrance (R2-12; every page open since 20/12/2026 21:23 VN):
// css/motion.css plays it on every load (boot.js sets <html
// data-entrance="">): the cards appear one after another, the Today card
// (the clock, the LCP element) never moves. This
// module waits for its animations to end and sets data-entrance="done",
// at once when none runs (motion off, or this module came late), so the
// CSS no longer matches and a later change of motion never plays it
// again within the same page view. The scene's actors and the occasion effect wait for "done".
//
// Page change: each time a page comes into view after the user's own
// scrolling (wheel, touch, keys, a press on the jump bar), its cards fly in
// from outside and fade in, one after another, with Web Animations, as the
// page's block of cards is about to come in after it had been wholly off
// screen (owner, 21/12/2026, 09:01 VN: stronger than the 28 px rise of
// 20/12). Each card's direction is decided when it plays, from its box: a
// card that spans its block's row (one column, any width) comes from below
// on the way down and from above on the way up (60 px); on two columns a
// card left of the block's centre comes from the left on the way down and
// from the right on the way up, a card right of it the other way (80 px).
// Each grows from 0.92 and goes from transparent to opaque, 0.6 s, 90 ms
// apart, all within 1.05 s; under "reduced" one 180 ms fade. A new page
// change cancels the one still running (one animation per card at most),
// and so does printing. A page brought into view by script, or by dragging
// the scroll bar, shows its cards at once. Nothing waits hidden, nothing
// is left running or set after a card's animation. The Today card never
// takes part. The R2 hover glow is gone (owner, 20/12/2026: the tile's own
// hover highlight is stronger instead, css/door.css).

import { allows } from "../core/motion.js";

const STEP_MS = 90;
const CARD_MS = 600;
const FADE_MS = 180;
// the last step that still adds delay: 5 x 90 + 600 = 1050 ms in all
const STAGGER_MAX = 5;
// how far a card starts: from its side on two columns, from below or above on one
const SIDE_PX = 80;
const RISE_PX = 60;
// long enough for a fling's momentum and the snap that follows a wheel
const INPUT_MS = 2000;
// what scrolls a page: a wheel, a finger, a scroll key, a press on a link
// to a page (the header, the jump bar); a press on anything else is not
const INPUTS = ["wheel", "touchmove", "keydown", "pointerdown"];
const KEYS = new Set(["PageDown", "PageUp", "ArrowDown", "ArrowUp", "Home", "End", " "]);
// reduced motion: a fade, never from 0 (a card that is the LCP element must count at its first paint)
const FADE = [{ opacity: 0.3 }, { opacity: 1 }];

/** The keyframes of a card: from its side, or from below or above, by its box in its block. */
function flight(el, box, down) {
  const r = el.getBoundingClientRect();
  let x = 0;
  let y = 0;
  if (r.width >= box.width - 2) y = down ? RISE_PX : -RISE_PX;
  else x = (r.left + r.width / 2 < box.left + box.width / 2 ? -SIDE_PX : SIDE_PX) * (down ? 1 : -1);
  return [
    { opacity: 0, transform: `translate(${x}px, ${y}px) scale(0.92)` },
    { opacity: 1, transform: "none" },
  ];
}

/** The cards of a page's block: the overview's body (not the Today card) or a page's grid. */
function cards(block) {
  const list = block.classList.contains("hero__body") ? block.querySelectorAll(":scope > :not(.today-wrap)") : block.children;
  return Array.from(list);
}

function moving() {
  return allows("decorative") || document.documentElement.dataset.motion === "reduced";
}

function pageChange() {
  if (!("IntersectionObserver" in window) || !("animate" in Element.prototype)) return undefined;
  // each page's block of cards (its heading band plays no part)
  const blocks = Array.from(document.querySelectorAll("main > .pg"))
    .map((pg) => pg.querySelector(".hero__body, .pg__grid"))
    .filter(Boolean);
  if (!blocks.length) return undefined;
  // a block that has been wholly off screen plays when it comes back
  const away = new Map();
  const running = new Set();
  let input = -Infinity;
  const onInput = (e) => {
    const link = Boolean(e.target.closest?.('a[href*="#"]'));
    if (e.type === "keydown" && !KEYS.has(e.key) && !(e.key === "Enter" && link)) return;
    if (e.type === "pointerdown" && !link) return;
    input = performance.now();
  };
  for (const type of INPUTS) window.addEventListener(type, onInput, { capture: true, passive: true });

  const stop = () => {
    for (const a of running) a.cancel();
    running.clear();
  };
  const play = (block, down) => {
    // reduced motion: one short fade together, ended within 300 ms
    const full = allows("decorative");
    const box = block.getBoundingClientRect();
    // every box is read before the first animation starts
    const list = cards(block).map((el) => [el, full ? flight(el, box, down) : FADE]);
    list.forEach(([el, frames], i) => {
      const a = el.animate(frames, {
        duration: full ? CARD_MS : FADE_MS,
        delay: full ? Math.min(i, STAGGER_MAX) * STEP_MS : 0,
        easing: "cubic-bezier(0.2, 0.8, 0.2, 1)",
        fill: "backwards",
      });
      running.add(a);
      const end = () => running.delete(a);
      a.finished.then(end, end);
    });
  };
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
        // where it went: below the screen or above it
        if (!e.isIntersecting) away.set(e.target, e.boundingClientRect.top > 0);
        // back from below: the user went down (a jump lands it whole in view)
        else if (away.has(e.target)) {
          due.push([e.target, away.get(e.target)]);
          away.delete(e.target);
        }
      }
      const recent = performance.now() - input < INPUT_MS;
      if (!due.length || !recent || !moving()) return;
      stop();
      for (const [block, down] of due) play(block, down);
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

const ENTRANCE = new Set(["qd-card-in", "qd-card-soft"]);
const ENTRANCE_MAX_MS = 1500;

function entrance() {
  const root = document.documentElement;
  if (root.dataset.entrance !== "") return undefined;
  const hero = document.querySelector(".hero__body");
  const anims = hero
    ? document.getAnimations().filter((a) => ENTRANCE.has(a.animationName) && hero.contains(a.effect?.target ?? null))
    : [];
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
  const stops = [entrance(), pageChange()].filter(Boolean);
  return () => {
    for (const stop of stops) stop();
  };
}
