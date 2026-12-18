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

function apply() {
  const next = state();
  if (root.dataset.motion !== next) {
    root.dataset.motion = next;
    for (const fn of listeners) {
      try {
        fn(next);
      } catch {
        // One listener cannot stop the others.
      }
    }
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
  idle = Boolean(value);
  root.toggleAttribute("data-idle", idle);
  apply();
}

export function isIdle() {
  return idle;
}

media.addEventListener("change", apply);
apply();
