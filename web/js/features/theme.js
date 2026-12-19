// Theme: Light / Dark / Auto (A4), remembered as qdash:theme ("light",
// "dark"; no key = Auto). Auto follows the sun at the configured place
// (STATUS assumption A): light from sunrise to sunset, from the instants the
// server wrote on <html>, the system setting when they are missing. boot.js
// chose the first theme before paint; this module handles the menu, keeps
// Auto and the sky slot right on an open page, and follows other tabs.

import { all, root } from "../core/dom.js";
import { allows } from "../core/motion.js";
import { get, remove, set } from "../core/store.js";

const DAY = 86400;
const COLORS = { light: "#eef6f2", dark: "#070a09" };

function sun() {
  const r = Number(root.dataset.sunrise);
  const s = Number(root.dataset.sunset);
  return r && s && s > r ? { r, s } : null;
}

function sinceMod(now, t) {
  return (((now - t) % DAY) + DAY) % DAY;
}

/** Same rule as boot.js and the server's Moment. */
export function autoTheme(now = Date.now() / 1000) {
  const t = sun();
  if (!t) return window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  return sinceMod(now, t.r) < t.s - t.r ? "light" : "dark";
}

/** Same slots as views::sky::Slot (dawn, day, golden, dusk, night). */
export function slot(now = Date.now() / 1000) {
  const t = sun();
  if (!t) return root.dataset.sky || "day";
  const min = 60;
  const sinceRise = sinceMod(now, t.r);
  const sinceSet = sinceMod(now, t.s);
  const untilRise = sinceMod(t.r, now);
  const untilSet = sinceMod(t.s, now);
  const daylight = t.s - t.r;
  if (untilRise <= 30 * min || sinceRise < 45 * min) return "dawn";
  if (sinceSet < 40 * min) return "dusk";
  if (untilSet <= 75 * min && sinceRise < daylight) return "golden";
  if (sinceRise < daylight) return "day";
  return "night";
}

function preference() {
  const p = get("theme");
  return p === "light" || p === "dark" ? p : "auto";
}

// The first HTML draws the sky of the server's theme only (data-theme-auto);
// the other drawing waits in <template id="qd-scene-alt"> (components/
// scene.html; boot.js already took it when the first theme needed it). It
// joins the sky in the same task as the theme that needs it, so no frame
// shows an empty sky, and stays for later switches.
function drawing(theme) {
  const alt = document.getElementById("qd-scene-alt");
  if (alt && theme !== root.dataset.themeAuto) alt.replaceWith(alt.content);
}

function paint(theme) {
  drawing(theme);
  root.dataset.theme = theme;
  root.dataset.themePref = preference();
  const meta = document.querySelector("meta[data-qd-theme-color]");
  if (meta) meta.setAttribute("content", COLORS[theme]);
  const icon = document.querySelector("link[data-qd-icon]");
  if (icon) icon.setAttribute("href", theme === "dark" ? icon.dataset.dark : icon.dataset.light);
}

function current() {
  const p = preference();
  return p === "auto" ? autoTheme() : p;
}

function sync(nodes) {
  const p = preference();
  for (const node of nodes) {
    for (const b of all("[data-theme-set]", node)) {
      const on = b.dataset.themeSet === p;
      if (b.getAttribute("role") === "menuitemradio") b.setAttribute("aria-checked", String(on));
      else b.setAttribute("aria-pressed", String(on));
    }
  }
}

function apply(nodes, animate) {
  const next = current();
  const sky = slot();
  const change = () => {
    paint(next);
    if (root.dataset.sky !== sky) root.dataset.sky = sky;
    sync(nodes);
  };
  if (animate && next !== root.dataset.theme && document.startViewTransition && allows("fade")) {
    document.startViewTransition(change);
  } else {
    change();
  }
}

export function init({ nodes }) {
  apply(nodes, false);
  for (const node of nodes) {
    node.addEventListener("click", (event) => {
      const b = event.target.closest("[data-theme-set]");
      if (!b) return;
      const choice = b.dataset.themeSet;
      if (choice === "auto") remove("theme");
      else set("theme", choice);
      // The press is answered in the next frame (the menu closes, the
      // buttons show the choice); the theme changes in the task after it.
      // A theme change repaints the whole screen, and without a GPU the
      // view transition's first frame costs about 60 ms to draw, so it must
      // not be the frame that answers the press (INP).
      sync(nodes);
      if (node.matches("[popover]") && node.hidePopover) node.hidePopover();
      requestAnimationFrame(() => setTimeout(() => apply(nodes, true)));
    });
  }
  window.addEventListener("storage", (event) => {
    if (event.key === "qdash:theme") apply(nodes, true);
  });
  // Auto and the sky slot change at sunrise, sunset and the slot edges; a
  // check a minute is enough and changes nothing in between.
  const timer = setInterval(() => {
    if (!document.hidden) apply(nodes, true);
  }, 60000);
  return () => clearInterval(timer);
}
