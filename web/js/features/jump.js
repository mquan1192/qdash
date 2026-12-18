// Jump bar (A8, A14; owner task R1-15): the current item follows the scroll
// (the last section whose top has passed the line under the header;
// "Tổng quan" at the very top; none while a group the bar does not list is
// current, R1-1 m2), and a click scrolls smoothly, only under
// data-motion="full". A keyboard press keeps the browser's own jump, so
// focus moves on to the section as without script.

import { allows } from "../core/motion.js";

export function init({ nodes }) {
  const items = [];
  for (const nav of nodes) {
    for (const a of nav.querySelectorAll('a[href*="#"]')) {
      const el = document.getElementById(decodeURIComponent(a.hash.slice(1)));
      if (el) items.push({ a, el, top: el.id === "top" });
    }
  }
  if (!items.length) return undefined;
  // groups the bar does not list (Lịch, Lối tắt): while one is current, no
  // item is marked, so the bar never names a section that is not on screen
  const listed = new Set(items.map((it) => it.el));
  const others = [...document.querySelectorAll("main section.group[id]")].filter((el) => !listed.has(el));

  let current; // undefined until the first mark: mark(null) still clears the markup's item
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
    const y0 = window.scrollY;
    // a jump puts its section at the scroll padding (under the sticky
    // header); a section counts once its top passes that line, or, at the
    // very bottom, once it is in view at all
    const pad = parseFloat(getComputedStyle(doc).scrollPaddingTop) || 0;
    const end = y0 + window.innerHeight >= doc.scrollHeight - 2;
    const line = y0 + (end ? window.innerHeight - 1 : pad + 8);
    let best = items[0];
    let bestY = -Infinity;
    if (y0 > 0) {
      for (const it of items) {
        const y = it.top ? 0 : it.el.getBoundingClientRect().top + y0;
        if (y <= line && y > bestY) {
          best = it;
          bestY = y;
        }
      }
    }
    // an unlisted group whose top passed the line under the header after the best item's
    const top = y0 + pad + 8;
    const away = y0 > 0 && others.some((el) => {
      const y = el.getBoundingClientRect().top + y0;
      return y <= top && y > bestY;
    });
    mark(away ? null : best.a);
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
      if (it.top) window.scrollTo({ top: 0, behavior: "smooth" });
      else it.el.scrollIntoView({ behavior: "smooth", block: "start" });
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
