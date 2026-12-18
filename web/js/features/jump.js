// Jump bar (A8, A14; layout v3, owner 18/12/2026): the bar names the four
// pages (Tổng quan, Thị trường, Lịch & Trời, Tin tức) and marks the one on
// screen: the last page whose top has passed the middle of the viewport
// (at the very bottom, the last page). The mark is colour and fill only
// (css/header.css), so no item changes width. A click scrolls smoothly only
// under data-motion="full" (css/pages.css sets scroll-behavior the same
// way); a keyboard press keeps the browser's own jump, so focus moves on to
// the page as without script.

import { allows } from "../core/motion.js";

export function init({ nodes }) {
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
