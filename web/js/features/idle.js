// Idle mode (A6; R2-PLAN § 2.8): after `[idle] after_min` minutes without
// input (<html data-idle-min>, 5 when missing; 0: never), motion stops
// (data-motion "off" through core/motion.js, which also ends every running
// animation), live data pauses (core/api.js) and the page dims (one
// non-interactive layer, css/overlays.css); any input wakes it. Waking
// replays nothing (the entrance and the day's occasion effect have run)
// and reads at once only the sources older than their interval. A hidden
// tab is not idle: polling and the scene's life pause (core/api.js,
// features/scene.js) without the dim, and the countdown starts again when
// the tab shows. Headless: it has no markup of its own.

import { isIdle, setIdle } from "../core/motion.js";

const EVENTS = ["pointerdown", "pointermove", "keydown", "wheel", "touchstart", "scroll"];

/** Milliseconds without input before idle; 0 never. */
export function delay(attr) {
  const min = attr === undefined || attr === "" ? 5 : Number(attr);
  return Number.isFinite(min) && min > 0 ? min * 60 * 1000 : 0;
}

export function init() {
  const after = delay(document.documentElement.dataset.idleMin);
  if (!after) return undefined;
  let timer = 0;
  const arm = () => {
    if (isIdle()) setIdle(false);
    clearTimeout(timer);
    timer = document.hidden ? 0 : setTimeout(() => setIdle(true), after);
  };
  // hidden: no countdown; shown again: a fresh one
  const onVisible = () => (document.hidden ? clearTimeout(timer) : arm());
  for (const type of EVENTS) window.addEventListener(type, arm, { passive: true, capture: true });
  document.addEventListener("visibilitychange", onVisible);
  arm();
  return () => {
    clearTimeout(timer);
    for (const type of EVENTS) window.removeEventListener(type, arm, { capture: true });
    document.removeEventListener("visibilitychange", onVisible);
  };
}
