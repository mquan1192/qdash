// Card effects (layout v3, owner 18/12/2026; owner changes of
// 20/12/2026), one module so that all cost the page one request (R2-PLAN
// § 3.1). All are decorative: they run only under data-motion="full" or
// "reduced" (fades only), move only transform and opacity (CLS 0), and the
// content is whole without script.
//
// Overview entrance (R2-12): css/motion.css plays it on the first load of
// the day (boot.js sets <html data-entrance="">): the cards appear one
// after another, the Today card (the clock, the LCP element) at once. This
// module waits for its animations to end and sets data-entrance="done",
// at once when none runs (motion off, or this module came late), so the
// CSS no longer matches and a later change of motion never plays it
// again. The scene's actors and the occasion effect wait for "done".
//
// Page change: each time a page comes into view after the user's own
// scrolling (wheel, touch, keys, a press on the jump bar), its cards appear
// one after another (50 ms apart, 360 ms each: soft to sharp, rising a
// little; under "reduced" one 180 ms fade), with Web Animations. A page that
// leaves the screen whole waits for its next entry (data-rv="wait": CSS
// keeps its cards transparent off screen); a page brought into view by
// script, or by dragging the scroll bar, shows its cards at once. Nothing
// is left running or set after a card's animation. The Today card never
// takes part. The R2 hover glow is gone (owner, 20/12/2026: the tile's own
// hover highlight is stronger instead, css/door.css).

import { allows } from "../core/motion.js";

const STEP_MS = 50;
const CARD_MS = 360;
const FADE_MS = 180;
const STAGGER_MAX = 6;
const INPUT_MS = 1500;
const INPUTS = ["wheel", "touchstart", "touchmove", "keydown", "pointerdown"];
const FULL = [
  { opacity: 0, transform: "translateY(12px)" },
  { opacity: 1, transform: "none" },
];
const FADE = [{ opacity: 0 }, { opacity: 1 }];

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
  // each page's block of cards (its heading band may show while they wait)
  const pages = Array.from(document.querySelectorAll("main > .pg"))
    .map((pg) => pg.querySelector(".hero__body, .pg__grid"))
    .filter(Boolean);
  if (!pages.length) return undefined;
  const waiting = new Set();
  const running = new Set();
  let input = -Infinity;
  const onInput = () => {
    input = performance.now();
  };
  for (const type of INPUTS) window.addEventListener(type, onInput, { capture: true, passive: true });

  const show = (page) => {
    waiting.delete(page);
    const list = cards(page);
    for (const el of list) el.removeAttribute("data-rv");
    const recent = performance.now() - input < INPUT_MS;
    if (!recent || !moving() || document.documentElement.dataset.motion === "off") return;
    // reduced motion: one short fade together, ended within 300 ms
    const full = allows("decorative");
    list.forEach((el, i) => {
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
  const hide = (page) => {
    if (!moving()) return;
    waiting.add(page);
    for (const el of cards(page)) el.setAttribute("data-rv", "wait");
  };

  // gone: a block wholly off screen waits; back: it shows once its top or
  // bottom is 8 % of the screen inside (a tall block need not show much of
  // itself first)
  const gone = new IntersectionObserver((entries) => {
    for (const e of entries) if (!e.isIntersecting && !waiting.has(e.target)) hide(e.target);
  });
  const back = new IntersectionObserver(
    (entries) => {
      for (const e of entries) if (e.isIntersecting && waiting.has(e.target)) show(e.target);
    },
    { rootMargin: "-8% 0px -8% 0px" },
  );
  for (const page of pages) {
    gone.observe(page);
    back.observe(page);
  }
  return () => {
    for (const type of INPUTS) window.removeEventListener(type, onInput, { capture: true });
    gone.disconnect();
    back.disconnect();
    for (const a of running) a.cancel();
    for (const page of waiting) for (const el of cards(page)) el.removeAttribute("data-rv");
    waiting.clear();
  };
}

const ENTRANCE = new Set(["qd-card-in", "qd-fade"]);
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
