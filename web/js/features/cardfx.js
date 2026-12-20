// Card effects of layout v3 (owner 18/12/2026), one module so that all
// cost the page one request (R2-PLAN § 3.1: no reveal.js, glow.js or
// entrance.js). All are decorative: they run only under data-motion="full"
// (the overview's entrance also fades under "reduced"), move only
// transform and opacity (CLS 0), and the content is whole without script.
//
// Overview entrance (R2-12): css/motion.css plays it on the first load of
// the day (boot.js sets <html data-entrance="">); this module waits for
// its animations to end and sets data-entrance="done", at once when none
// runs (motion off, or this module came late), so the CSS no longer
// matches and a later change of motion never plays it again. The scene's
// actors and the occasion effect wait for "done".
//
// Entrance of the other pages: the cards of a page under the overview
// rise into place once, staggered, when the page first appears. A page
// already on screen when this runs is left as it is. The rise follows
// the user's own scrolling (wheel, touch, keys, a press on the jump bar);
// a page brought into view by script, or by dragging the scroll bar,
// shows its cards at once. CSS hides a card
// only while it carries data-rv="wait"; after its rise the attribute and
// the index go, so nothing is left running.
//
// Hover glow: a soft light follows a fine pointer (mouse or pen) over the
// cards of the page (the Today block is open sky since R2-S3, no card). The light is a small layer
// made on the card's first hover (css/motion.css .glow), composited only
// while it shows or fades; the pointer moves it through two custom
// properties set with setProperty on that layer only, once per frame (over
// glass at most every GLASS_MS). The card's box is read on entry and after
// a scroll, never in the move handler.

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

const CARDS = ".door, .sc, .card";
// Over glass a frame of the glow is a frame of the lens's blur (the
// compositor filters the whole lens again), so there the light moves at
// most every GLASS_MS; a solid card follows every frame. A move smaller
// than STEP px draws nothing.
const GLASS_MS = 40;
const STEP = 4;
const FADE_MS = 260;

function glow() {
  const fine = window.matchMedia("(hover: hover) and (pointer: fine)");
  const fading = new WeakMap();
  let wrap = null;
  let layer = null;
  let card = null;
  let rect = null;
  let glass = false;
  let x = 0;
  let y = 0;
  let lx = 0;
  let ly = 0;
  let last = 0;
  let frame = 0;
  let wait = 0;

  const draw = (now) => {
    frame = 0;
    if (!card || !rect) return;
    if (Math.abs(x - lx) < STEP && Math.abs(y - ly) < STEP) return;
    if (glass && now - last < GLASS_MS) {
      if (!wait) {
        wait = setTimeout(() => {
          wait = 0;
          if (!frame) frame = requestAnimationFrame(draw);
        }, GLASS_MS - (now - last));
      }
      return;
    }
    last = now;
    lx = x;
    ly = y;
    layer.style.setProperty("--gx", `${Math.round(x - rect.left)}px`);
    layer.style.setProperty("--gy", `${Math.round(y - rect.top)}px`);
  };
  const leave = () => {
    if (!card) return;
    card.removeAttribute("data-glow");
    // the light keeps its own layer only while it shows or fades
    const w = wrap;
    fading.set(w, setTimeout(() => w.removeAttribute("data-live"), FADE_MS));
    card = null;
    wrap = null;
    rect = null;
  };
  // Each card makes its light once, on its first hover, and keeps it: a
  // light that moved between cards would repaint the card it enters.
  const enter = (el) => {
    leave();
    wrap = el.querySelector(":scope > .glow");
    if (!wrap) {
      wrap = document.createElement("span");
      wrap.className = "glow";
      wrap.setAttribute("aria-hidden", "true");
      wrap.append(document.createElement("span"));
      el.append(wrap);
    }
    clearTimeout(fading.get(wrap));
    wrap.setAttribute("data-live", "");
    layer = wrap.firstElementChild;
    card = el;
    glass = el.classList.contains("lg");
    rect = el.getBoundingClientRect();
    lx = ly = -1e5;
    last = -1e5;
    el.setAttribute("data-glow", "");
  };

  const onOver = (e) => {
    if (e.pointerType === "touch" || !fine.matches || !allows("decorative")) return;
    const el = e.target.closest?.(CARDS);
    if (!el || el === card) return;
    enter(el);
    x = e.clientX;
    y = e.clientY;
    draw(performance.now());
  };
  const onMove = (e) => {
    if (!card) return;
    x = e.clientX;
    y = e.clientY;
    if (!frame && !wait) frame = requestAnimationFrame(draw);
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
    cancelAnimationFrame(frame);
    clearTimeout(wait);
    document.removeEventListener("pointerover", onOver);
    document.removeEventListener("pointermove", onMove);
    document.removeEventListener("pointerout", onOut);
    window.removeEventListener("scroll", onScroll);
  };
}

const ENTRANCE = new Set(["qd-lift", "qd-fade"]);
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
  const stops = [entrance(), reveal(), glow()].filter(Boolean);
  return () => {
    for (const stop of stops) stop();
  };
}
