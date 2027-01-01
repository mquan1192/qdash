// Theme: Light / Dark / Auto (A4), remembered as qdash:theme ("light",
// "dark"; no key = Auto). The choice of theme and of "Chữ to" is shared with
// the other QHome sites through the cookie qhome_ui (window.qhomeUi, from the
// bootstrap): a valid cookie wins over the page's own keys, and it is written
// only when the visitor changes something. Auto follows the sun at the
// configured place
// (STATUS-HISTORY assumption A): light from sunrise to sunset, from the instants the
// server wrote on <html>, the system setting when they are missing. boot.js
// chose the first theme before paint; this module handles the three steps, keeps
// Auto and the sky slot right on an open page, and follows other tabs.

import { all, root } from "../core/dom.js";
import { get, remove, set } from "../core/store.js";

const DAY = 86400;
const COLORS = { light: "#b5d6da", dark: "#060c10" };

function sun() {
  const r = Number(root.dataset.sunrise);
  const s = Number(root.dataset.sunset);
  return r && s && s > r ? { r, s } : null;
}

function sinceMod(now, t) {
  return (((now - t) % DAY) + DAY) % DAY;
}

/**
 * Same rule as boot.js and the server's Moment: the sun alone (owner,
 * 25/12/2026). A browser or an extension that wants pages dark does not count;
 * `color-scheme: only light` (css/tokens.css) and darkreader-lock turn both off.
 */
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

const shared = () => window.qhomeUi?.read() || null;

function preference() {
  const p = shared()?.theme ?? get("theme");
  return p === "light" || p === "dark" ? p : "auto";
}

const bigChosen = () => shared()?.big ?? get("big") === "on";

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
  if (root.dataset.theme !== theme) {
    // The new theme gives every app icon a new plate shadow, and the icon's
    // hover transition (door.css) would play it: each icon repainted and
    // rastered for 0.2 s after the switch. data-theme-switch holds that
    // transition off for the frame that draws the new theme.
    root.dataset.themeSwitch = "";
    requestAnimationFrame(() => setTimeout(() => delete root.dataset.themeSwitch));
  }
  root.dataset.theme = theme;
  root.dataset.themePref = preference();
  const meta = document.querySelector("meta[data-qd-theme-color]");
  if (meta) meta.setAttribute("content", COLORS[theme]);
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
      b.setAttribute("aria-pressed", String(on));
    }
  }
}

// The theme changes at once, in every motion state (R2-25b). The view
// transition cross-fade it had rastered the screen about three times (the
// capture of the old page, the new page, the page again after the fade) and
// composited two screen-sized snapshots in every frame of the fade: in the
// GPU scenario "theme switch" (two switches) that was 415 to 470 ms of raster
// against 126 to 160, ten times the compositor work or more, and the new
// theme showed at 137 to 209 ms after the click instead of 54 to 97 ms.
function apply(nodes) {
  const sky = slot();
  paint(current());
  if (root.dataset.sky !== sky) root.dataset.sky = sky;
  sync(nodes);
}

// Paper is always the day theme (R2-25f m1): while the browser prints, or the
// print media is emulated, <html data-theme> reads "light" (so the day tokens,
// marks and plates apply whatever the screen showed) and goes back after.
// css/print.css states the same colours for a page without script.
function paper() {
  let kept = "";
  const toPaper = () => {
    if (kept || root.dataset.theme === "light") return;
    kept = root.dataset.theme;
    root.dataset.theme = "light";
  };
  const fromPaper = () => {
    if (!kept) return;
    root.dataset.theme = kept;
    kept = "";
  };
  const media = window.matchMedia("print");
  const onMedia = (e) => (e.matches ? toPaper() : fromPaper());
  media.addEventListener("change", onMedia);
  window.addEventListener("beforeprint", toPaper);
  window.addEventListener("afterprint", fromPaper);
  if (media.matches) toPaper();
  return () => {
    media.removeEventListener("change", onMedia);
    window.removeEventListener("beforeprint", toPaper);
    window.removeEventListener("afterprint", fromPaper);
    fromPaper();
  };
}

// "Chữ to" (owner, 25/12/2026; the A+ button of the shared header since
// 01/01/2027, and a row of the control sheet where the header has no room):
// bigger text, remembered as qdash:big and in qhome_ui. boot.js sets <html
// data-big> before the first paint; the sizes are in css/desk.css. It lives
// in this module, not in one of its own, to stay inside the request budget of
// the first load.
function bigText() {
  const switches = all("[data-big-switch]", document);
  const show = (on) => {
    root.dataset.big = on ? "on" : "off";
    for (const b of switches) b.setAttribute(b.getAttribute("role") === "switch" ? "aria-checked" : "aria-pressed", String(on));
  };
  for (const b of switches) {
    b.addEventListener("click", () => {
      const on = root.dataset.big !== "on";
      if (on) set("big", "on");
      else remove("big");
      window.qhomeUi?.write({ theme: preference(), big: on });
      // without storage the choice still holds for this page
      show(on);
    });
  }
  window.addEventListener("storage", (event) => {
    if (event.key === "qdash:big") show(bigChosen());
  });
  show(bigChosen());
  // On the way back to the tab only a shared choice is taken: without cookie
  // and storage the press made on this page stays.
  return () => {
    const s = shared();
    if (s) show(s.big);
  };
}

export function init({ nodes }) {
  const big = bigText();
  apply(nodes);
  // another QHome site may have changed the shared choice meanwhile
  const back = () => {
    if (document.hidden) return;
    big();
    apply(nodes);
  };
  document.addEventListener("visibilitychange", back);
  window.addEventListener("pageshow", back);
  const unpaper = paper();
  for (const node of nodes) {
    node.addEventListener("click", (event) => {
      const b = event.target.closest("[data-theme-set]");
      if (!b) return;
      const choice = b.dataset.themeSet;
      if (choice === "auto") remove("theme");
      else set("theme", choice);
      window.qhomeUi?.write({ theme: choice, big: root.dataset.big === "on" });
      // The press is answered in the next frame (the buttons show the
      // choice); the theme changes in the task after it.
      // A theme change repaints the whole screen (without a GPU that frame
      // costs 50 to 90 ms to draw), so it must not be the frame that
      // answers the press (INP).
      sync(nodes);
      requestAnimationFrame(() => setTimeout(() => apply(nodes)));
    });
  }
  window.addEventListener("storage", (event) => {
    if (event.key === "qdash:theme") apply(nodes);
  });
  // Auto and the sky slot change at sunrise, sunset and the slot edges; a
  // check a minute is enough and changes nothing in between.
  const timer = setInterval(() => {
    if (!document.hidden) apply(nodes);
  }, 60000);
  return () => {
    clearInterval(timer);
    document.removeEventListener("visibilitychange", back);
    window.removeEventListener("pageshow", back);
    unpaper();
  };
}
