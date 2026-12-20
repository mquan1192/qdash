// Tooltips of the apps card and the Shortcut zone (layout v3, owner
// 18/12/2026). CSS shows a tile's tooltip on mouse hover and keyboard focus
// without script; this module adds the rest:
// - a long press on touch shows it (data-tip on the tile) until the finger
//   lifts plus a moment, and the press does not follow the link;
// - Escape hides it until the pointer or focus leaves (WCAG 1.4.13);
// - the tooltip is moved sideways so it stays inside the viewport;
// - a tile (an app, a named link) gets one large tooltip for the whole page
//   instead (owner, 20/12/2026): 300 ms after a mouse comes over it, at
//   once on keyboard focus, with the tile's name, its full description,
//   its address, "needs sign-in" when its site asks for one and, when slow
//   or down, its status, placed above the tile
//   (below when there is no room) and inside the window. It is built once,
//   filled with textContent, and read for its size only when it shows. The
//   tile's own small tooltip stays for a long press and for screen readers
//   (aria-describedby); <html data-tipx> hides it on hover and focus.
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

const BIG_MS = 300;
const GAP = 8;
const TILE = ".tile";

let big = null;
let bigTimer = 0;

function bigBox() {
  if (big) return big;
  big = document.createElement("div");
  big.className = "tipx";
  big.setAttribute("aria-hidden", "true");
  big.hidden = true;
  for (const [tag, cls] of [
    ["b", "tipx__h"],
    ["span", "tipx__d"],
    ["span", "tipx__u"],
    ["span", "tipx__a"],
    ["span", "tipx__st"],
  ]) {
    const el = document.createElement(tag);
    el.className = cls;
    big.append(el);
  }
  document.body.append(big);
  return big;
}

function address(href) {
  try {
    const u = new URL(href);
    return u.host + (u.pathname === "/" ? "" : u.pathname);
  } catch {
    return "";
  }
}

function showBig(item) {
  clearTimeout(bigTimer);
  bigTimer = 0;
  const box = bigBox();
  const [h, d, u, a, st] = box.children;
  const line = (el, text) => {
    el.textContent = text;
    el.hidden = !text;
  };
  line(h, item.querySelector(".tile__name")?.textContent.trim() || "");
  line(d, item.querySelector(".tip__t")?.textContent.trim() || "");
  line(u, address(item.querySelector("a")?.href || ""));
  line(a, item.querySelector(".tip__a")?.textContent.trim() || "");
  const down = item.matches('[data-state="slow"], [data-state="down"]');
  line(st, down ? item.querySelector(".tip__st")?.textContent.trim() || "" : "");
  box.dataset.for = item.dataset.svc || "";
  box.hidden = false;
  const r = item.getBoundingClientRect();
  const b = box.getBoundingClientRect();
  const vw = document.documentElement.clientWidth;
  const top = document.querySelector(".hdr")?.getBoundingClientRect().bottom ?? 0;
  const x = Math.min(Math.max(EDGE, r.left + r.width / 2 - b.width / 2), vw - b.width - EDGE);
  let y = r.top - b.height - GAP;
  if (y < top + EDGE) y = r.bottom + GAP;
  box.style.setProperty("--tx", `${Math.round(x)}px`);
  box.style.setProperty("--ty", `${Math.round(y)}px`);
}

function hideBig() {
  clearTimeout(bigTimer);
  bigTimer = 0;
  if (big) big.hidden = true;
}

function wireBig(zone) {
  const fine = window.matchMedia("(hover: hover) and (pointer: fine)");
  zone.addEventListener("pointerover", (e) => {
    if (e.pointerType !== "mouse" || !fine.matches) return;
    const item = e.target.closest(TILE);
    if (!item || item.contains(e.relatedTarget)) return;
    hideBig();
    bigTimer = setTimeout(() => showBig(item), BIG_MS);
  });
  zone.addEventListener("pointerout", (e) => {
    const item = e.target.closest(TILE);
    if (item && !item.contains(e.relatedTarget)) hideBig();
  });
  zone.addEventListener("focusin", (e) => {
    const item = e.target.closest(TILE);
    if (item && e.target.matches(":focus-visible")) showBig(item);
  });
  zone.addEventListener("focusout", (e) => {
    const item = e.target.closest(TILE);
    if (item && !item.contains(e.relatedTarget)) hideBig();
  });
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
  for (const zone of nodes) {
    wire(zone);
    wireBig(zone);
  }
  document.documentElement.dataset.tipx = "";
  window.addEventListener("scroll", hideBig, { passive: true });
  // Escape: hide whatever tooltip shows, without closing anything else
  const onKey = (e) => {
    if (e.key !== "Escape") return;
    hideBig();
    for (const item of document.querySelectorAll(":is(.tile, .sc__i):is(:hover, :focus-within, [data-tip])")) {
      if (!item.querySelector(":scope > .tip")) continue;
      item.setAttribute("data-tip-hide", "");
      item.removeAttribute("data-tip");
    }
  };
  document.addEventListener("keydown", onKey);
  return () => {
    document.removeEventListener("keydown", onKey);
    window.removeEventListener("scroll", hideBig);
    hideBig();
    delete document.documentElement.dataset.tipx;
  };
}
