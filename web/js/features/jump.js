// Jump bar (A8, A14; layout v3, owner 18/12/2026): the bar names the four
// pages (Tổng quan, Lịch & Thời tiết, Thị trường, Tin tức; order: owner,
// 19/12/2026) and marks the one on
// screen: the last page whose top has passed the middle of the viewport
// (at the very bottom, the last page). The mark is colour and fill only
// (css/header.css), so no item changes width. Under data-motion="full" a
// click or Enter turns the page through features/cardfx.js (the cards fade
// out, the page moves at once, the new cards fade in) and the landing is
// the link's own fragment navigation, so focus moves on to the page as
// without script; otherwise the browser's own jump, at once.
//
// The address follows the page on screen (1.10.1), however it was reached.
// <html data-page> names it for the styles: the page's tint, the scene that
// stands on the footer of the last page (css/scene.css), a decoration that
// steps aside (css/occasion.css).
//
// Pager (owner 18/12/2026: one wheel notch, the next page). Where the snap
// is mandatory (the query of css/pages.css), one wheel gesture moves exactly
// one page, to the page's snap position: a mouse notch of any size (pixels,
// lines or pages) or a trackpad swipe of many small deltas. The browser's
// own snap goes to the stop nearest to where the wheel would have scrolled,
// so a notch of 100 px went back to the page it came from.
// A gesture ends when no wheel event came for QUIET_MS and the move it made
// has ended (scrollend, or MOVE_MS at most); trackpad momentum events come
// every frame until they stop, so one swipe never turns two pages. Left to
// the browser: zoom (Ctrl or ⌘ + wheel), a mostly horizontal wheel, a wheel
// over a box that can still scroll that way, an open popover or dialog (an
// iframe keeps its own wheel), and every screen where the snap is only
// proximity (a phone scrolls as always): the listeners are active only
// while the query matches. The scroll keys (Page Down and Up, Space, the
// arrows, Home, End) turn the page the same way, to the same positions as
// the browser's own snap, unless a form field, a button (Space), a box
// that still scrolls or an open popover has them. The page always moves at
// once: under data-motion="full" through features/cardfx.js (the cards
// fade out, then in); a gesture or key that comes while the old page fades
// out goes on from the page it will land on, so nothing is lost and
// nothing turns twice; past the first or the last page the cards only give
// a little (bump). This module is
// idle-loaded; at 1440 × 900 it runs within about 50 ms of load, before a
// hand can turn the wheel (a notch earlier would fall to the CSS snap).
// Nothing is measured until a wheel event or a key.

import { overlayOpen, root } from "../core/dom.js";
import { allows } from "../core/motion.js";
import { bump, change } from "./cardfx.js";

const SNAP = "(min-width: 1360px) and (min-height: 820px)";
const QUIET_MS = 240;
const MIN_PX = 24; // a resting finger on a trackpad turns no page
const REST_MS = 200; // no scroll event for this long: the page stands
// a key's step: one page down or up, or to the first or last stop
const STEPS = { PageDown: 1, PageUp: -1, ArrowDown: 1, ArrowUp: -1, Home: -9, End: 9 };

// where the page will land while a change waits for its fade out
let pop = 0; // the check after Back or Forward; a turn calls it off
let aim = null;

/** Turns the page through the card effects; every landing clears `aim`. */
function move(land, dir) {
  change(() => {
    aim = null;
    land();
  }, dir);
}

/** Can a box between the target and the page still scroll that way? */
function scrolls(el, down) {
  for (; el && el !== document.body && el !== document.documentElement; el = el.parentElement) {
    if (el.matches("[popover], dialog")) return true;
    if (el.scrollHeight > el.clientHeight + 1 && /auto|scroll/.test(getComputedStyle(el).overflowY)) {
      if (down ? el.scrollTop + el.clientHeight < el.scrollHeight - 1 : el.scrollTop > 0) return true;
    }
  }
  return false;
}

/** Is the target on a pane that keeps the wheel, with no box left to scroll? */
function holds(el, down) {
  for (; el && el !== document.body && el !== document.documentElement; el = el.parentElement) {
    const style = getComputedStyle(el);
    if (el.scrollHeight > el.clientHeight + 1 && /auto|scroll/.test(style.overflowY)) {
      if (down ? el.scrollTop + el.clientHeight < el.scrollHeight - 1 : el.scrollTop > 0) return false;
    }
    if (el.matches("[popover], dialog")) return style.overscrollBehaviorY === "contain";
  }
  return false;
}

/** Where a move may stop, top to bottom: each page's snap position (and its
 *  foot when it is taller than the screen, so nothing is skipped), then the
 *  end of the document (the footer). A page top keeps its element. */
function stops(pages) {
  const doc = document.documentElement;
  const cs = getComputedStyle(doc);
  const padTop = parseFloat(cs.scrollPaddingTop) || 0;
  const port = window.innerHeight - padTop - (parseFloat(cs.scrollPaddingBottom) || 0);
  const max = doc.scrollHeight - window.innerHeight;
  const out = [];
  for (const el of pages) {
    const margin = parseFloat(getComputedStyle(el).scrollMarginTop) || 0;
    const r = el.getBoundingClientRect();
    const y = window.scrollY + r.top + margin - padTop;
    out.push({ y, el });
    if (r.height - margin > port + 1) out.push({ y: y + r.height - margin - port });
  }
  out.push({ y: max });
  for (const s of out) s.y = Math.round(Math.min(Math.max(s.y, 0), max));
  return out;
}

function pager() {
  const pages = Array.from(document.querySelectorAll("main > .pg"));
  if (!pages.length) return undefined;
  const mq = window.matchMedia(SNAP);
  let last = -Infinity; // the previous wheel event
  let sum = 0; // the gesture's delta so far, in pixels
  let turned = false; // the gesture has moved its page

  /** One step down (1) or up (-1), or to the first (-9) or last (9) stop. */
  const turn = (dir) => {
    clearTimeout(pop);
    const y = aim ?? Math.round(window.scrollY);
    const list = stops(pages);
    const to = dir > 1 ? list.at(-1) : dir < -1 ? list[0] : dir > 0 ? list.find((s) => s.y > y + 1) : list.reverse().find((s) => s.y < y - 1);
    if (!to || to.y === y) return bump(Math.sign(dir));
    aim = to.y;
    // a page top through its element: the browser's snap rule places it
    move(() => (to.el ? to.el.scrollIntoView({ behavior: "instant", block: "start" }) : window.scrollTo({ top: to.y, behavior: "instant" })), Math.sign(dir));
  };
  const onWheel = (e) => {
    const dy = e.deltaY;
    if (e.ctrlKey || e.metaKey || e.defaultPrevented || !dy || Math.abs(e.deltaX) > Math.abs(dy)) return;
    if (scrolls(e.target, dy > 0) || overlayOpen()) {
      // Firefox turns the page under a pane with nothing to scroll, although
      // it says overscroll-behavior: contain
      if (holds(e.target, dy > 0)) e.preventDefault();
      return;
    }
    e.preventDefault();
    const now = e.timeStamp;
    if (now - last > QUIET_MS) {
      sum = 0;
      turned = false;
    }
    last = now;
    if (turned) return;
    sum += dy * (e.deltaMode === 1 ? 40 : e.deltaMode === 2 ? window.innerHeight : 1);
    if (Math.abs(sum) < MIN_PX) return;
    turned = true;
    turn(sum > 0 ? 1 : -1);
  };
  const onKey = (e) => {
    const t = e.target;
    const dir = e.key === " " ? (e.shiftKey ? -1 : 1) : STEPS[e.key];
    if (!dir || e.defaultPrevented || e.ctrlKey || e.metaKey || e.altKey) return;
    if (t.closest?.("input, textarea, select, [contenteditable]") || (e.key === " " && t.closest?.("button, summary"))) return;
    if (scrolls(t, dir > 0) || overlayOpen()) return;
    e.preventDefault();
    turn(dir);
  };
  const sync = () => {
    const how = mq.matches ? "addEventListener" : "removeEventListener";
    window[how]("wheel", onWheel, { passive: false });
    window[how]("keydown", onKey);
  };
  mq.addEventListener("change", sync);
  sync();
  return () => {
    mq.removeEventListener("change", sync);
    window.removeEventListener("wheel", onWheel);
    window.removeEventListener("keydown", onKey);
  };
}

function bar(nodes) {
  const items = [];
  for (const nav of nodes) {
    for (const a of nav.querySelectorAll('a[href*="#"]')) {
      const el = document.getElementById(decodeURIComponent(a.hash.slice(1)));
      if (el) items.push({ a, el });
    }
  }
  if (!items.length) return undefined;

  let current; // undefined until the first mark
  const mark = (a) => {
    if (a === current) return;
    // the drop of glass over the marked page is drawn out to the new one,
    // then round again (features/glass.js bends the names it passes); it
    // lies on the names only while it moves
    if (current && allows("decorative") && root.dataset.big !== "on") {
      const [p, q] = [current, a].map((el) => el.getBoundingClientRect());
      const left = Math.min(p.left, q.left);
      const span = Math.max(p.right, q.right) - left;
      const at = (x, w, k) => `translateX(${Math.round(x - q.left)}px) scale(${w / q.width}, ${k})`;
      const frames = [
        { transform: at(p.left, p.width, 1), zIndex: 1 },
        { transform: at(q.left > p.left ? left + span * 0.14 : left, span * 0.86, 0.8), offset: 0.4 },
        { transform: at(q.left - 2, q.width + 4, 1.05), offset: 0.78 },
        { transform: "none", zIndex: 1 },
      ];
      a.animate(frames, { id: "drop", duration: 420, easing: "cubic-bezier(0.4, 0.1, 0.25, 1)", pseudoElement: "::before" });
    }
    current = a;
    for (const it of items) {
      if (it.a === a) it.a.setAttribute("aria-current", "true");
      else it.a.removeAttribute("aria-current");
    }
  };
  let frame = 0;
  const update = () => {
    frame = 0;
    const doc = document.documentElement;
    const h = window.innerHeight;
    const end = window.scrollY + h >= doc.scrollHeight - 2;
    let best = items[0];
    if (end) best = items[items.length - 1];
    else {
      for (const it of items) {
        if (it.el.getBoundingClientRect().top <= h / 2) best = it;
      }
    }
    mark(best.a);
    if (root.dataset.page !== best.el.id) root.dataset.page = best.el.id;
  };
  // once the scroll rests, the address names the page on screen, so a reload
  // (boot.js), a copied link and a bookmark open it; the overview has the
  // bare address, and a fragment inside the page (#apps) stays. No history
  // entry is added.
  const target = (hash) => (hash ? document.getElementById(hash.slice(1)) : items[0].el);
  const name = () => {
    const page = items.find((it) => it.a === current);
    const { hash, pathname, search } = window.location;
    const first = page === items[0];
    if (page.el.contains(target(hash))) return;
    history.replaceState(history.state, "", first ? pathname + search : page.a.hash);
  };
  // the place for a reload (boot.js): the page on screen and its top. With a
  // fragment in the address Safari would go to the top of that page. Kept at
  // each rest too: a tab that the system ends sends no pagehide.
  const keep = () => {
    update();
    const { el } = items.find((it) => it.a === current);
    try {
      sessionStorage.setItem("qdash:at", `${el.id} ${Math.round(el.getBoundingClientRect().top)} ${window.location.pathname}`);
    } catch { /* no storage: the address still names the page */ }
  };
  let rest = 0;
  const onScroll = () => {
    if (!frame) frame = requestAnimationFrame(update);
    clearTimeout(rest);
    rest = setTimeout(() => {
      name();
      keep();
    }, REST_MS);
  };
  // Back and Forward: Chromium gives the entry its scroll back, then snaps to
  // the page it came from (about 60 ms later). The entry's page comes up, or
  // name() would write the page on screen into that entry.
  const onPop = () => {
    clearTimeout(rest); // it may still stand for the page just left
    clearTimeout(pop);
    pop = setTimeout(() => {
      update();
      const el = target(window.location.hash);
      if (el && !items.find((it) => it.a === current).el.contains(el)) el.scrollIntoView({ behavior: "instant", block: "start" });
    }, REST_MS - 50);
  };
  window.addEventListener("scroll", onScroll, { passive: true });
  window.addEventListener("resize", onScroll, { passive: true });
  window.addEventListener("popstate", onPop);
  window.addEventListener("pagehide", keep);

  for (const it of items) {
    it.a.addEventListener("click", (event) => {
      // a modifier: a new tab or window
      if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      if (!allows("decorative")) return;
      event.preventDefault();
      const dir = Math.sign(it.el.getBoundingClientRect().top) || 1;
      mark(it.a);
      // the fragment navigation moves the focus start as the browser's own
      // jump does; the scroll after it makes sure the landing is instant
      move(() => {
        location.hash = it.a.hash;
        it.el.scrollIntoView({ behavior: "instant", block: "start" });
      }, dir);
    });
  }
  update();
  return () => {
    clearTimeout(rest);
    clearTimeout(pop);
    window.removeEventListener("scroll", onScroll);
    window.removeEventListener("resize", onScroll);
    window.removeEventListener("popstate", onPop);
    window.removeEventListener("pagehide", keep);
  };
}

// A bottom sheet (any popover but the search dialog) covers the bar's place
// on a phone: the bar steps aside while one is open (css/header.css,
// data-covered). Set before the sheet opens, cleared once none is open.
const SHEET = ".pop:not(.srch)";

function sheets(nodes) {
  const mark = (on) => {
    for (const n of nodes) n.toggleAttribute("data-covered", on);
  };
  const before = (e) => {
    if (e.newState === "open" && e.target instanceof Element && e.target.matches(SHEET)) mark(true);
  };
  const after = () => mark(overlayOpen(`${SHEET}:popover-open`));
  document.addEventListener("beforetoggle", before, true);
  document.addEventListener("toggle", after, true);
  return () => {
    document.removeEventListener("beforetoggle", before, true);
    document.removeEventListener("toggle", after, true);
  };
}

export function init({ nodes }) {
  const stopAll = [bar(nodes), pager(), sheets(nodes)].filter(Boolean);
  return () => {
    for (const stop of stopAll) stop();
  };
}
