// Tooltips of the apps card and the Shortcut zone (layout v3, owner
// 18/12/2026). CSS shows a tile's tooltip on mouse hover and keyboard focus
// without script; this module adds the rest:
// - a long press on touch shows it (data-tip on the tile) until the finger
//   lifts plus a moment, and the press does not follow the link;
// - Escape hides it until the pointer or focus leaves (WCAG 1.4.13);
// - the tooltip is moved sideways so it stays inside the viewport.
// Layout is read once when a tooltip shows, never in a move handler.
// It also lets the brokers' wordmarks in (R2-L4): their sprite is asked for
// only once the page has loaded and its fonts are in, so the first paint
// and its font never share the line with it (door.css hides them until
// <html data-logos>).

const HOLD_MS = 450;
const KEEP_MS = 1600;
const EDGE = 6;
const ITEM = ".tile, .sc__i";

function place(item) {
  const tip = item.querySelector(":scope > .tip");
  if (!tip) return;
  tip.style.setProperty("--tip-x", "0px");
  const r = tip.getBoundingClientRect();
  if (!r.width) return;
  const max = document.documentElement.clientWidth - EDGE;
  let shift = 0;
  if (r.left < EDGE) shift = EDGE - r.left;
  else if (r.right > max) shift = max - r.right;
  if (shift) tip.style.setProperty("--tip-x", `${Math.round(shift)}px`);
}

function wire(zone) {
  let timer = 0;
  let held = null;
  let hideTimer = 0;

  const clear = () => {
    clearTimeout(timer);
    timer = 0;
  };
  const hide = (item) => {
    if (item) item.removeAttribute("data-tip");
  };

  zone.addEventListener("pointerdown", (e) => {
    if (e.pointerType === "mouse") return;
    const item = e.target.closest(ITEM);
    if (!item || !zone.contains(item)) return;
    clear();
    timer = setTimeout(() => {
      timer = 0;
      if (held && held !== item) hide(held);
      held = item;
      item.setAttribute("data-tip", "");
      place(item);
    }, HOLD_MS);
  });
  const end = () => {
    clear();
    if (!held) return;
    const item = held;
    clearTimeout(hideTimer);
    hideTimer = setTimeout(() => {
      hide(item);
      if (held === item) held = null;
    }, KEEP_MS);
  };
  zone.addEventListener("pointerup", end);
  zone.addEventListener("pointercancel", end);
  // a press that showed the tooltip does not open the link
  zone.addEventListener(
    "click",
    (e) => {
      const item = e.target.closest(ITEM);
      if (item && item.hasAttribute("data-tip") && item === held) {
        e.preventDefault();
        e.stopPropagation();
      }
    },
    true,
  );
  zone.addEventListener("contextmenu", (e) => {
    if (e.target.closest(ITEM) && held) e.preventDefault();
  });

  // hover and focus: keep the tooltip inside the viewport
  zone.addEventListener("pointerover", (e) => {
    if (e.pointerType !== "mouse") return;
    const item = e.target.closest(ITEM);
    if (item && !item.contains(e.relatedTarget)) {
      item.removeAttribute("data-tip-hide");
      place(item);
    }
  });
  zone.addEventListener("pointerout", (e) => {
    const item = e.target.closest(ITEM);
    if (item && !item.contains(e.relatedTarget)) item.removeAttribute("data-tip-hide");
  });
  zone.addEventListener("focusin", (e) => {
    const item = e.target.closest(ITEM);
    if (item) {
      item.removeAttribute("data-tip-hide");
      place(item);
    }
  });
  zone.addEventListener("focusout", (e) => {
    const item = e.target.closest(ITEM);
    if (item && !item.contains(e.relatedTarget)) item.removeAttribute("data-tip-hide");
  });
}

function logosAfterLoad() {
  const root = document.documentElement;
  if ("logos" in root.dataset) return;
  const show = () => {
    root.dataset.logos = "";
  };
  const go = () => {
    const fonts = document.fonts ? document.fonts.ready : Promise.resolve();
    fonts.then(() => requestAnimationFrame(show), show);
  };
  if (document.readyState === "complete") go();
  else window.addEventListener("load", go, { once: true });
}

export function init({ nodes }) {
  logosAfterLoad();
  for (const zone of nodes) wire(zone);
  // Escape: hide whatever tooltip shows, without closing anything else
  const onKey = (e) => {
    if (e.key !== "Escape") return;
    for (const item of document.querySelectorAll(":is(.tile, .sc__i):is(:hover, :focus-within, [data-tip])")) {
      if (!item.querySelector(":scope > .tip")) continue;
      item.setAttribute("data-tip-hide", "");
      item.removeAttribute("data-tip");
    }
  };
  document.addEventListener("keydown", onKey);
  return () => document.removeEventListener("keydown", onKey);
}
