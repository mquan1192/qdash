// Jump bar (A8, A14; layout v3, owner 18/12/2026): the bar names the four
// pages (Tổng quan, Lịch & Thời tiết, Thị trường, Tin tức; order: owner,
// 19/12/2026) and marks the one on
// screen: the last page whose top has passed the middle of the viewport
// (at the very bottom, the last page). The mark is colour and fill only
// (css/header.css), so no item changes width. A click scrolls smoothly only
// under data-motion="full" (css/pages.css sets scroll-behavior the same
// way); a keyboard press keeps the browser's own jump, so focus moves on to
// the page as without script.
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
// proximity (a phone scrolls as always): the listener is not passive only
// while the query matches. Keys (Page Down, Space, arrows) and the jump bar
// keep the browser's own snap, which lands on the same positions. The move
// is smooth under data-motion="full", instant otherwise. This module is
// idle-loaded; at 1440 × 900 it runs within about 50 ms of load, before a
// hand can turn the wheel (a notch earlier would fall to the CSS snap).
// Nothing is measured until a wheel event.

import { allows } from "../core/motion.js";

const SNAP = "(min-width: 1360px) and (min-height: 820px)";
const QUIET_MS = 240;
const MOVE_MS = 1000;
const MIN_PX = 24; // a resting finger on a trackpad turns no page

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

function overlayOpen() {
  try {
    return Boolean(document.querySelector("dialog[open], :popover-open"));
  } catch {
    return Boolean(document.querySelector("dialog[open]"));
  }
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
  let until = 0; // a smooth move holds the next gesture until then
  let sum = 0; // the gesture's delta so far, in pixels
  let turned = false; // the gesture has moved its page

  const onWheel = (e) => {
    const dy = e.deltaY;
    if (e.ctrlKey || e.metaKey || e.defaultPrevented || !dy || Math.abs(e.deltaX) > Math.abs(dy)) return;
    if (scrolls(e.target, dy > 0) || overlayOpen()) return;
    e.preventDefault();
    const now = e.timeStamp;
    if (now - last > QUIET_MS && now >= until) {
      sum = 0;
      turned = false;
    }
    last = now;
    if (turned) return;
    sum += dy * (e.deltaMode === 1 ? 40 : e.deltaMode === 2 ? window.innerHeight : 1);
    if (Math.abs(sum) < MIN_PX) return;
    turned = true;
    const y = window.scrollY;
    const list = stops(pages);
    const to = sum > 0 ? list.find((s) => s.y > y + 1) : list.reverse().find((s) => s.y < y - 1);
    if (!to) return;
    const smooth = allows("decorative");
    const behavior = smooth ? "smooth" : "instant";
    until = smooth ? now + MOVE_MS : 0;
    // a page top through its element: the browser's snap rule places it
    if (to.el) to.el.scrollIntoView({ behavior, block: "start" });
    else window.scrollTo({ top: to.y, behavior });
  };
  const onEnd = () => {
    until = 0;
  };
  const sync = () => {
    if (mq.matches) window.addEventListener("wheel", onWheel, { passive: false });
    else window.removeEventListener("wheel", onWheel);
  };
  mq.addEventListener("change", sync);
  window.addEventListener("scrollend", onEnd, { passive: true });
  sync();
  return () => {
    mq.removeEventListener("change", sync);
    window.removeEventListener("wheel", onWheel);
    window.removeEventListener("scrollend", onEnd);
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
  };
  const onScroll = () => {
    if (!frame) frame = requestAnimationFrame(update);
  };
  window.addEventListener("scroll", onScroll, { passive: true });
  window.addEventListener("resize", onScroll, { passive: true });

  for (const it of items) {
    it.a.addEventListener("click", (event) => {
      // detail 0: Enter on the link; modifier: a new tab or window
      if (event.detail === 0 || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      if (!allows("decorative")) return;
      event.preventDefault();
      it.el.scrollIntoView({ behavior: "smooth", block: "start" });
      history.pushState(null, "", it.a.hash);
      mark(it.a);
    });
  }
  update();
  return () => {
    window.removeEventListener("scroll", onScroll);
    window.removeEventListener("resize", onScroll);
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
  const anyOpen = () => {
    try {
      return Boolean(document.querySelector(`${SHEET}:popover-open`));
    } catch {
      return false;
    }
  };
  const before = (e) => {
    if (e.newState === "open" && e.target instanceof Element && e.target.matches(SHEET)) mark(true);
  };
  const after = () => mark(anyOpen());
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
