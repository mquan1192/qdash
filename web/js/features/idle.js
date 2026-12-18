// Idle mode (A6): after 5 minutes without input, motion stops (data-motion
// "off" through core/motion.js), live data pauses (core/api.js) and the page
// dims; any input wakes it. Headless: it has no markup of its own.

import { isIdle, setIdle } from "../core/motion.js";

const AFTER_MS = 5 * 60 * 1000;
const EVENTS = ["pointerdown", "pointermove", "keydown", "wheel", "touchstart", "scroll"];

export function init() {
  let timer = 0;
  const arm = () => {
    if (isIdle()) setIdle(false);
    clearTimeout(timer);
    timer = setTimeout(() => setIdle(true), AFTER_MS);
  };
  for (const type of EVENTS) window.addEventListener(type, arm, { passive: true, capture: true });
  arm();
  return () => {
    clearTimeout(timer);
    for (const type of EVENTS) window.removeEventListener(type, arm, { capture: true });
  };
}
