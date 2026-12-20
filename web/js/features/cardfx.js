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
// scrolling (wheel, touch, keys, a press on the jump bar), its cards appear
// one after another (80 ms apart, 500 ms each: soft (opacity 0.3) to
// sharp, rising 28 px while growing from 0.96; under "reduced" one 180 ms
// fade), with Web Animations, as the
// page's block of cards is about to come in after it had been wholly off
// screen. A page brought into view by script, or by dragging the scroll
// bar, shows its cards at once. Nothing waits hidden, nothing is left
// running or set after a card's animation. The Today card never
// takes part. The R2 hover glow is gone (owner, 20/12/2026: the tile's own
// hover highlight is stronger instead, css/door.css).

import { allows } from "../core/motion.js";

const STEP_MS = 80;
const CARD_MS = 500;
const FADE_MS = 180;
// the last step that still adds delay: 5 x 80 + 500 = 900 ms in all
const STAGGER_MAX = 5;
// long enough for a fling's momentum and the snap that follows a wheel
const INPUT_MS = 2000;
// what scrolls a page: a wheel, a finger, a scroll key, a press on a link
// to a page (the header, the jump bar); a press on anything else is not
const INPUTS = ["wheel", "touchmove", "keydown", "pointerdown"];
const KEYS = new Set(["PageDown", "PageUp", "ArrowDown", "ArrowUp", "Home", "End", " "]);
const FULL = [
  { opacity: 0.3, transform: "translateY(28px) scale(0.96)" },
  { opacity: 1, transform: "none" },
];
// never from 0: a card that is the LCP element must count at its first paint
const FADE = [{ opacity: 0.3 }, { opacity: 1 }];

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
  const away = new Set();
  const running = new Set();
  let input = -Infinity;
  const onInput = (e) => {
    const link = Boolean(e.target.closest?.('a[href*="#"]'));
    if (e.type === "keydown" && !KEYS.has(e.key) && !(e.key === "Enter" && link)) return;
    if (e.type === "pointerdown" && !link) return;
    input = performance.now();
  };
  for (const type of INPUTS) window.addEventListener(type, onInput, { capture: true, passive: true });

  const play = (block) => {
    const recent = performance.now() - input < INPUT_MS;
    if (!recent || !moving()) return;
    // reduced motion: one short fade together, ended within 300 ms
    const full = allows("decorative");
    cards(block).forEach((el, i) => {
      const a = el.animate(full ? FULL : FADE, {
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

  // the screen and a 24 px rim: a block starts as its edge is about to
  // come in, so no card is seen before it plays; nothing waits hidden off
  // screen (print, find in page and a script's scroll see every card)
  const io = new IntersectionObserver(
    (entries) => {
      for (const e of entries) {
        if (!e.isIntersecting) away.add(e.target);
        else if (away.delete(e.target)) play(e.target);
      }
    },
    { rootMargin: "24px 0px" },
  );
  for (const block of blocks) io.observe(block);
  return () => {
    for (const type of INPUTS) window.removeEventListener(type, onInput, { capture: true });
    io.disconnect();
    for (const a of running) a.cancel();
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
