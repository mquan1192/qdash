// The one motion state (ARCHITECTURE-D0 § 7): <html data-motion> is
// "full", "reduced" or "off", from three inputs: the effects switch
// (qdash:effects), idle mode and prefers-reduced-motion.
//   off      if effects are off or the page is idle;
//   reduced  else if the system asks for reduced motion;
//   full     otherwise.
// boot.js writes the first value with the same rule (no decorative frame
// before the modules load); after that only this module writes it. CSS
// allows decorative animation only under [data-motion="full"], fades under
// "reduced", nothing under "off". Modules ask allows() and subscribe().
// Entering "off" (effects switch or idle) ends every animation at once:
// CSS ones by the rule of css/motion.css, script ones (scene actors,
// occasion particles, the mascot, a number roll) by their own modules,
// which also remove their boxes, and then by this module for anything
// left (R2-PLAN § 2.8).

import { root } from "./dom.js";
import { get, set } from "./store.js";

const media = window.matchMedia("(prefers-reduced-motion: reduce)");
const listeners = new Set();
let idle = false;

export function rule(effectsOn, isIdle, reducedMotion) {
  if (!effectsOn || isIdle) return "off";
  return reducedMotion ? "reduced" : "full";
}

export function effectsOn() {
  return get("effects") !== "off";
}

export function state() {
  return rule(effectsOn(), idle, media.matches);
}

// `woke`: idle mode began or ended, which its listeners must hear even when
// the motion stays "off" (effects switched off)
function apply(woke = false) {
  const next = state();
  if (woke || root.dataset.motion !== next) {
    root.dataset.motion = next;
    for (const fn of listeners) {
      try {
        fn(next);
      } catch {
        // One listener cannot stop the others.
      }
    }
    if (next === "off") stopScripted();
  }
}

/** Cancels every running Web Animations API animation (not CSS ones). */
function stopScripted() {
  if (!document.getAnimations) return;
  for (const a of document.getAnimations()) {
    if (a.constructor === Animation) a.cancel();
  }
}

/** "decorative" motion needs "full"; "fade" needs anything but "off". */
export function allows(kind) {
  const s = state();
  return kind === "fade" ? s !== "off" : s === "full";
}

export function subscribe(fn) {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

export function setEffects(on) {
  set("effects", on ? "on" : "off");
  apply();
}

export function setIdle(value) {
  const was = idle;
  idle = Boolean(value);
  root.toggleAttribute("data-idle", idle);
  apply(was !== idle);
}

export function isIdle() {
  return idle;
}

media.addEventListener("change", () => apply());
apply();

// One moving thing over the sky at a time (R2-PLAN § 2.3, § 2.4; task
// R2-11): a scene actor (features/scene.js, .scene__life) or the occasion
// effect (features/occasion.js, .scene__fx). Each asks free() before it
// starts; the boxes it clones are its claim and leave with it, so there is
// nothing to release and no second timer; a lit constellation, drawn where it
// stands, has the class is-lit meanwhile. A scene probe (measured, not yet
// flying) does not count. Kept here, in a first-load module, so that
// neither costs a request of its own (R2-20b: first-load requests ≤ 30).
// An effect that lasts (data-lasts, the Christmas snow) claims nothing: the
// actors fly behind it, or none would for two weeks.
export function free() {
  return !document.querySelector(".scene__life > :not(.is-probe), .is-lit, .scene__fx > :not([data-lasts])");
}
