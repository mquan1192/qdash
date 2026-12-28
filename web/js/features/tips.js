// Tooltips of the apps card and the Shortcut zone (layout v3, owner
// 18/12/2026). CSS shows a tile's tooltip on mouse hover and keyboard focus
// without script; this module adds the rest:
// - a long press on touch shows it (data-tip on the item) until the finger
//   lifts plus a moment, and the press does not follow the link;
// - Escape hides it until the pointer or focus leaves (WCAG 1.4.13);
// - the tooltip is moved sideways so it stays inside the viewport;
// - a tile (an app, a named link) gets one large tooltip for the whole page
//   instead (owner, 20/12/2026): 300 ms after a mouse comes over it, at
//   once on keyboard focus and on a long press, with the tile's name, its
//   full description, its address, "needs sign-in" when its site asks for
//   one and, when slow or down, its status. An app with a full description
//   (owner, 21/12/2026: title line with the group's badge, lede, list with
//   bold labels, muted note; rendered by the server in the tile's own
//   tooltip) shows a copy of it in place of the name and the hint. It is
//   built once, filled with textContent or a clone of server markup (never
//   innerHTML), and read for its size only when it shows. It opens under
//   the tile, aligned to its left edge, and above it only when there is no
//   room below (coordinator, 21/12/2026, after the owner's pictures; it may
//   cover the next row of icons, never the Today card's clock), always
//   inside the window and under the header. The tile's own tooltip stays for screen
//   readers (aria-describedby) and without script; <html data-tipx> hides
//   it.
// Layout is read once when a tooltip shows, never in a move handler.
// It also lets the brokers' wordmarks in (R2-L4): their sprite is asked for
// only once the page has loaded and its fonts are in, so the first paint
// and its font never share the line with it (door.css hides them until
// <html data-logos>).

const HOLD_MS = 450;
const KEEP_MS = 1600;
const EDGE = 6;
const ITEM = ".tile, .sc__i, .cred";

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
let bigItem = null;
let bigTimer = 0;

function bigBox() {
  if (big) return big;
  big = document.createElement("div");
  big.className = "tipx";
  big.setAttribute("aria-hidden", "true");
  big.hidden = true;
  for (const [tag, cls] of [
    ["div", "tipx__rich"],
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

/**
 * Where the large tooltip goes (as on the old site): under the tile, its
 * left edge on the tile's (moved left only to stay in the window); above
 * it only when there is no room below. It may cover the next row of
 * icons, never the header or the Today card's clock.
 */
function spot(item, b) {
  const r = item.getBoundingClientRect();
  const vw = document.documentElement.clientWidth;
  const vh = document.documentElement.clientHeight;
  const top = Math.max(0, document.querySelector(".hdr")?.getBoundingClientRect().bottom ?? 0) + EDGE;
  const x = Math.max(EDGE, Math.min(r.left, vw - b.width - EDGE));
  const below = r.bottom + GAP;
  if (below + b.height <= vh - EDGE) return [x, below, "below"];
  let ceil = top;
  for (const c of document.querySelectorAll(".today .clock")) {
    const k = c.getBoundingClientRect();
    if (k.width && k.bottom <= r.top && k.right > x && k.left < x + b.width) ceil = Math.max(ceil, k.bottom + EDGE);
  }
  const above = r.top - GAP - b.height;
  if (above >= ceil) return [x, above, "above"];
  // room on neither side: the larger one, inside the window
  if (vh - below >= r.top - ceil) return [x, Math.max(top, vh - b.height - EDGE), "below"];
  return [x, ceil, "above"];
}

function showBig(item) {
  clearTimeout(bigTimer);
  bigTimer = 0;
  const box = bigBox();
  const [rich, h, d, u, a, st] = box.children;
  const line = (el, text) => {
    el.textContent = text;
    el.hidden = !text;
  };
  const full = item.querySelector(":scope > .tip > .tip__rich");
  rich.replaceChildren(...(full ? full.cloneNode(true).childNodes : []));
  rich.hidden = !full;
  box.toggleAttribute("data-rich", Boolean(full));
  line(h, full ? "" : item.querySelector(".tile__name")?.textContent.trim() || "");
  line(d, full ? "" : item.querySelector(".tip__t")?.textContent.trim() || "");
  line(u, address(item.querySelector("a")?.href || ""));
  line(a, item.querySelector(".tip__a")?.textContent.trim() || "");
  const down = item.matches('[data-state="slow"], [data-state="down"]');
  line(st, down ? item.querySelector(".tip__st")?.textContent.trim() || "" : "");
  box.dataset.for = item.dataset.svc || "";
  bigItem = item;
  box.hidden = false;
  // its own size: the box on screen is still growing (css/motion.css)
  const [x, y, where] = spot(item, { width: box.offsetWidth, height: box.offsetHeight });
  box.dataset.at = where;
  box.style.setProperty("--tx", `${Math.round(x)}px`);
  box.style.setProperty("--ty", `${Math.round(y)}px`);
}

function hideBig() {
  clearTimeout(bigTimer);
  bigTimer = 0;
  bigItem = null;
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
    // a finger leaves on lifting: a long press hides it later (wire)
    if (e.pointerType !== "mouse") return;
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
    if (!item) return;
    item.removeAttribute("data-tip");
    if (item === bigItem) hideBig();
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
      // a tile: the large tooltip, as for a mouse (one look, R2-1 n1)
      if (item.matches(TILE)) showBig(item);
      else place(item);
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
    for (const item of document.querySelectorAll(":is(.tile, .sc__i, .cred):is(:hover, :focus-within, [data-tip])")) {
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
