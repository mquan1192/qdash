// Card effects of layout v3 (owner 18/12/2026), one module so that both
// cost the page one request. Both are decorative: they run only under
// data-motion="full", move only transform and opacity (CLS 0), and the
// content is whole without script.
//
// Entrance: the cards of a page under the overview rise into place once,
// staggered, when the page first appears (the overview has the daily
// entrance of css/motion.css). A page already on screen when this runs is
// left as it is. The rise follows the user's own scrolling (wheel, touch,
// keys, a press on the jump bar); a page brought into view by script, or
// by dragging the scroll bar, shows its cards at once. CSS hides a card
// only while it carries data-rv="wait"; after its rise the attribute and
// the index go, so nothing is left running.
//
// Hover glow: a soft light follows a fine pointer (mouse or pen) over the
// glass Today card and the cards of the page. The light is a small layer
// made on the card's first hover (css/motion.css .glow); the pointer moves
// it through two custom properties set with setProperty on that layer
// only, once per frame. The card's box is read on entry and after a
// scroll, never in the move handler.

import { allows } from "../core/motion.js";

const STAGGER_MAX = 6;
const INPUT_MS = 1500;
const INPUTS = ["wheel", "touchstart", "touchmove", "keydown", "pointerdown"];

function cards(page) {
  return Array.from(page.querySelectorAll(".pg__grid > *"));
}

function settle(el) {
  el.removeAttribute("data-rv");
  el.style.removeProperty("--rv-i");
}

function reveal() {
  if (!allows("decorative") || !("IntersectionObserver" in window)) return undefined;
  const pages = Array.from(document.querySelectorAll("main > .pg:not(.pg--home)"));
  if (!pages.length) return undefined;
  const waiting = new Set();
  const seen = new Set();
  let input = -Infinity;
  const onInput = () => {
    input = performance.now();
  };
  for (const type of INPUTS) window.addEventListener(type, onInput, { capture: true, passive: true });

  const io = new IntersectionObserver(
    (entries) => {
      for (const e of entries) {
        const page = e.target;
        if (!seen.has(page)) {
          seen.add(page);
          // on screen at once: no rise for it
          if (e.isIntersecting || !allows("decorative")) {
            io.unobserve(page);
            continue;
          }
          cards(page).forEach((el, i) => {
            el.style.setProperty("--rv-i", String(Math.min(i, STAGGER_MAX)));
            el.setAttribute("data-rv", "wait");
          });
          waiting.add(page);
          continue;
        }
        if (!e.isIntersecting || !waiting.has(page)) continue;
        waiting.delete(page);
        io.unobserve(page);
        const rise = allows("decorative") && performance.now() - input < INPUT_MS;
        for (const el of cards(page)) {
          if (el.getAttribute("data-rv") !== "wait") continue;
          if (!rise) {
            settle(el);
            continue;
          }
          const done = (ev) => {
            if (ev.target !== el || ev.propertyName !== "transform") return;
            el.removeEventListener("transitionend", done);
            settle(el);
          };
          el.addEventListener("transitionend", done);
          // a safety net if no transition runs (motion changed meanwhile)
          setTimeout(() => settle(el), 1600);
          el.setAttribute("data-rv", "in");
        }
      }
    },
    { threshold: 0.12 },
  );
  for (const page of pages) io.observe(page);
  return () => {
    for (const type of INPUTS) window.removeEventListener(type, onInput, { capture: true });
    io.disconnect();
    for (const page of waiting) for (const el of cards(page)) settle(el);
  };
}


const CARDS = ".today, .door, .sc, .card";

function glow() {
  const fine = window.matchMedia("(hover: hover) and (pointer: fine)");
  let card = null;
  let layer = null;
  let rect = null;
  let x = 0;
  let y = 0;
  let frame = 0;

  const draw = () => {
    frame = 0;
    if (!layer || !rect) return;
    layer.style.setProperty("--gx", `${Math.round(x - rect.left)}px`);
    layer.style.setProperty("--gy", `${Math.round(y - rect.top)}px`);
  };
  const leave = () => {
    if (card) card.removeAttribute("data-glow");
    card = null;
    layer = null;
    rect = null;
  };
  const enter = (el) => {
    leave();
    let wrap = el.querySelector(":scope > .glow");
    if (!wrap) {
      wrap = document.createElement("span");
      wrap.className = "glow";
      wrap.setAttribute("aria-hidden", "true");
      wrap.append(document.createElement("span"));
      el.append(wrap);
    }
    card = el;
    layer = wrap.firstElementChild;
    rect = el.getBoundingClientRect();
    el.setAttribute("data-glow", "");
  };

  const onOver = (e) => {
    if (e.pointerType === "touch" || !fine.matches || !allows("decorative")) return;
    const el = e.target.closest?.(CARDS);
    if (!el || el === card) return;
    enter(el);
    x = e.clientX;
    y = e.clientY;
    draw();
  };
  const onMove = (e) => {
    if (!card) return;
    x = e.clientX;
    y = e.clientY;
    if (!frame) frame = requestAnimationFrame(draw);
  };
  const onOut = (e) => {
    if (card && !card.contains(e.relatedTarget)) leave();
  };
  const onScroll = () => {
    if (card) rect = card.getBoundingClientRect();
  };

  document.addEventListener("pointerover", onOver, { passive: true });
  document.addEventListener("pointermove", onMove, { passive: true });
  document.addEventListener("pointerout", onOut, { passive: true });
  window.addEventListener("scroll", onScroll, { passive: true });
  return () => {
    leave();
    document.removeEventListener("pointerover", onOver);
    document.removeEventListener("pointermove", onMove);
    document.removeEventListener("pointerout", onOut);
    window.removeEventListener("scroll", onScroll);
  };
}

export function init() {
  const stops = [reveal(), glow()].filter(Boolean);
  return () => {
    for (const stop of stops) stop();
  };
}
