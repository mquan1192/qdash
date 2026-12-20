// Scenery mode (owner choice B, 19/12/2026; 04-DESIGN-DIRECTIONS § Owner
// choice on revealing the scene): the cards fade out so the whole scene
// shows, and the header stays. It comes after AFTER_MS without pointer,
// key, touch, wheel or scroll, or at once from the header button
// (data-qd="scenery", aria-pressed; under 390 px a row of the control
// sheet, which closes the sheet). Any input brings the cards back at
// once (css/pages.css: 0.1 s back, 0.6 s out); a press of the button again
// does too. A small pointer drift after entering does not count, so a hand
// resting on the mouse keeps the view. The press or tap that brings the
// cards back only does that: its click would land on whatever card is under
// the finger once they take the pointer again, so it is swallowed.
//
// It never starts by itself while a field has focus, a popover or a dialog
// is open, or the tab is hidden, and only under full motion: reduced motion
// and effects off keep the cards (the button still works, without the fade;
// css/pages.css). Only <html data-scenery> changes: opacity and
// pointer-events, no layout. Loaded late (registry.js), so the first load
// makes no request for it; the button is drawn from the first paint (a
// press in the first seconds, before this runs, does nothing).

import { allows, subscribe } from "../core/motion.js";

const root = document.documentElement;
const AFTER_MS = 60000;
// pointer drift (px) from where the mode began that still keeps it
const DRIFT = 24;
const EVENTS = ["pointerdown", "pointermove", "keydown", "wheel", "touchstart", "scroll"];
// the parts that fade (css/pages.css)
const FADED = ".hero__body, main > .pg > .group";
// a little more than the longest fade (0.6 s)
const FADE_DONE_MS = 700;

function overlayOpen() {
  try {
    return Boolean(document.querySelector("dialog[open], :popover-open"));
  } catch {
    return Boolean(document.querySelector("dialog[open]"));
  }
}

function fieldFocused() {
  const el = document.activeElement;
  return Boolean(el && el.matches("input, textarea, select, [contenteditable]:not([contenteditable='false'])"));
}

/** May the page enter the mode by itself now? */
export function mayStart(state) {
  return state.motionFull && !state.hidden && !state.overlay && !state.field;
}

export function init({ nodes }) {
  const buttons = nodes;
  const own = (target) => target instanceof Element && buttons.some((b) => b.contains(target));
  let on = false;
  let timer = 0;
  let from = null; // the pointer where the mode began
  let swallow = 0; // timer while the waking press's click is still to come
  let done = 0; // timer: the fade is over, drop what it left in the animation list

  const set = (value) => {
    if (on === value) return;
    on = value;
    from = null;
    root.toggleAttribute("data-scenery", value);
    for (const b of buttons) if (b.hasAttribute("aria-pressed")) b.setAttribute("aria-pressed", String(value));
    clearTimeout(done);
    done = setTimeout(dropFinished, FADE_DONE_MS);
  };

  // A page that is off screen (content-visibility: auto) skips its style
  // work, so its finished fade is never removed from document.getAnimations()
  // by the engine and stays there for good (motion at rest, ARCHITECTURE-D0
  // § 9); and its fade only starts at the next full style update (any
  // getAnimations() or getComputedStyle), however late. So the style of
  // every faded part is brought up to date here, and a fade that is over or
  // off screen ends: a transition holds its end value in the style, so it
  // can go without a change on screen.
  const dropFinished = () => {
    done = 0;
    for (const el of document.querySelectorAll(FADED)) {
      void getComputedStyle(el).opacity;
      const r = el.getBoundingClientRect();
      const away = r.bottom <= 0 || r.top >= innerHeight;
      for (const a of el.getAnimations()) if (away || a.playState === "finished") a.cancel();
    }
  };

  const auto = () => {
    timer = 0;
    const ok = mayStart({
      motionFull: allows("decorative"),
      hidden: document.hidden,
      overlay: overlayOpen(),
      field: fieldFocused(),
    });
    if (ok) set(true);
    else arm();
  };

  function arm() {
    clearTimeout(timer);
    timer = document.hidden || on ? 0 : setTimeout(auto, AFTER_MS);
  }

  const onInput = (e) => {
    // a button's own press (pointer, Enter, Space) is its click's business
    if (own(e.target)) {
      if (e.type !== "keydown" || e.key === "Enter" || e.key === " ") return;
    }
    if (on && e.type === "pointermove") {
      if (!from) {
        from = [e.clientX, e.clientY];
        return;
      }
      if (Math.hypot(e.clientX - from[0], e.clientY - from[1]) < DRIFT) return;
    }
    if (on) {
      set(false);
      if (e.type === "pointerdown" || e.type === "touchstart") {
        clearTimeout(swallow);
        swallow = setTimeout(() => (swallow = 0), 800);
      }
    }
    arm();
  };

  const onWakeClick = (e) => {
    if (!swallow) return;
    clearTimeout(swallow);
    swallow = 0;
    e.preventDefault();
    e.stopPropagation();
  };

  const onClick = () => {
    set(!on);
    arm();
  };

  // motion stops (idle, effects off, reduced): the fade's transitions end
  // here, a finished one included, so nothing is left in the page's
  // animation list (motion at rest, ARCHITECTURE-D0 § 9)
  const onMotion = () => {
    if (allows("decorative")) return;
    for (const el of document.querySelectorAll(FADED)) {
      for (const a of el.getAnimations()) a.cancel();
    }
  };

  const onVisible = () => {
    if (document.hidden) clearTimeout(timer);
    else arm();
  };

  for (const b of buttons) b.addEventListener("click", onClick);
  window.addEventListener("click", onWakeClick, { capture: true });
  for (const type of EVENTS) window.addEventListener(type, onInput, { passive: true, capture: true });
  document.addEventListener("visibilitychange", onVisible);
  const unsubscribe = subscribe(onMotion);
  arm();

  return () => {
    clearTimeout(timer);
    clearTimeout(swallow);
    unsubscribe();
    set(false);
    clearTimeout(done);
    for (const b of buttons) b.removeEventListener("click", onClick);
    window.removeEventListener("click", onWakeClick, { capture: true });
    for (const type of EVENTS) window.removeEventListener(type, onInput, { capture: true });
    document.removeEventListener("visibilitychange", onVisible);
  };
}
