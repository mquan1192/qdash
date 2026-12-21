// The zodiac mascot (A13; R1-15, R2-PLAN § 2.4, task R2-11).
//
// Switch: the control sheet's row hides the mascot, remembered as
// qdash:mascot = "off" (no key: shown). boot.js writes <html
// data-mascot="off"> before the first frame; this module keeps the switch,
// the attribute and other tabs in step.
//
// Behaviour of the animal in the Today card's corner (components/
// mascot.html; owner, 20/12/2026):
// - one blink after the page is up (scaleY on #eyes, 160 ms);
// - a pointer that comes over it makes it tilt its head once; a tap or a
//   click (it is a button) makes it hop and blink, and opens or closes its
//   tooltip: the day's greeting, the occasion's line, the year's hello and
//   a search tip. It stands on the mascot's left where the card leaves it
//   room beside the clock, else under the clock's row (place());
// - an occasion day opens it once a day by itself (qdash:greet =
//   "<day>:<occasion>"); an ordinary day only on a tap (owner, 20/12/2026:
//   the R2-11 hello of a first visit is gone). <html data-hints="off">
//   (config) opens nothing by itself; a tap still does;
//   The one that opened by itself closes by itself after 6 s (kept open
//   while the pointer or focus is in it) and at the first tap or scroll
//   anywhere (R2-25f m4); one a tap opened stays until closed. On a phone it
//   stands under the price strip, never over it;
// - Escape, a press outside the card's corner or the close button closes
//   it; Escape gives focus back to the animal when it was in the tooltip.
// Every movement is a short Web Animations one-shot under full motion only;
// a change of motion cancels it. The tooltip is not motion: it shows in
// every motion state, never on a page kept from another day (data-shell).

import { root } from "../core/dom.js";
import { allows, subscribe } from "../core/motion.js";
import { get, remove, set } from "../core/store.js";

const on = () => get("mascot") !== "off";
const BLINK_MS = 900;
// how long the tooltip that opened by itself stays
const AUTO_CLOSE_MS = 6000;

function switches(buttons) {
  const show = () => {
    if (on()) delete root.dataset.mascot;
    else root.dataset.mascot = "off";
    for (const b of buttons) b.setAttribute("aria-pressed", String(on()));
  };
  for (const b of buttons) {
    b.addEventListener("click", () => {
      if (on()) set("mascot", "off");
      else remove("mascot");
      show();
    });
  }
  window.addEventListener("storage", (event) => {
    if (event.key === "qdash:mascot") show();
  });
  show();
}

function behaviour(box) {
  // the box moves (its drop shadow with it), the eyes inside the drawing
  const art = box;
  const eyes = box.querySelector("#eyes");
  const hint = box.nextElementSibling?.classList.contains("mhint") ? box.nextElementSibling : null;
  const greeting = box.dataset.greeting || "";
  const key = `${root.dataset.today || ""}:${root.dataset.occasion || ""}`;
  const hints = root.dataset.hints !== "off";
  const moving = new Set();

  const play = (el, keyframes, options) => {
    if (!el || !allows("decorative")) return;
    const a = el.animate(keyframes, options);
    moving.add(a);
    const done = () => moving.delete(a);
    a.finished.then(done, done);
  };
  const blink = (delay = 0) =>
    play(eyes, [{ transform: "scaleY(1)" }, { transform: "scaleY(0.1)", offset: 0.5 }, { transform: "scaleY(1)" }], { duration: 160, delay, easing: "ease-in-out" });
  const busy = () => moving.size > 0;
  const hop = () => {
    if (busy()) return;
    play(
      art,
      [
        { transform: "none" },
        { transform: "translateY(-9px) rotate(-6deg)", offset: 0.4 },
        { transform: "translateY(0) rotate(3deg)", offset: 0.75 },
        { transform: "none" },
      ],
      { duration: 480, easing: "cubic-bezier(.3,.7,.4,1)" },
    );
    blink(140);
  };
  const tilt = () => {
    if (busy()) return;
    play(art, [{ transform: "none" }, { transform: "rotate(-7deg)", offset: 0.45 }, { transform: "none" }], { duration: 420, easing: "ease-in-out" });
  };

  const shown = () => Boolean(hint && !hint.hidden);
  // Where the tooltip stands, measured when it opens: on the mascot's left
  // when the room between the about button and the mascot takes a readable
  // width (13 rem), else under the clock's row: from 760 px still left of
  // the mascot, on a phone under the dates and the chevron, right-aligned,
  // its tail pointing up at the mascot.
  // It never covers the clock, its about button or the chevron.
  const place = () => {
    const card = box.parentElement.getBoundingClientRect();
    const m = box.getBoundingClientRect();
    const rem = parseFloat(getComputedStyle(root).fontSize) || 16;
    const about = box.parentElement.querySelector(".today__clock")?.getBoundingClientRect();
    const room = about ? m.left - about.right - 26 : 0;
    const px = (n) => `${Math.round(n)}px`;
    const set = (k, v) => hint.style.setProperty(k, v);
    if (room >= 13 * rem) {
      hint.dataset.place = "left";
      set("--mh-top", px(m.top - card.top));
      set("--mh-right", px(card.right - m.left + 12));
      set("--mh-w", px(Math.min(22 * rem, room)));
      return;
    }
    const below = [box.parentElement.querySelector(".today__time"), box.parentElement.querySelector(".today__line")]
      .map((el) => el?.getBoundingClientRect())
      .filter((r) => r && r.height)
      .reduce((y, r) => Math.max(y, r.bottom), m.bottom);
    set("--mh-top", px(below - card.top + 10));
    if (matchMedia("(min-width: 760px)").matches) {
      // a wide screen: still on the mascot's left, under the clock's row
      hint.dataset.place = "below-left";
      set("--mh-right", px(card.right - m.left + 4));
      set("--mh-w", px(Math.min(22 * rem, m.left - card.left - 24)));
      return;
    }
    // a phone: under the price strip when there is one, so the strip's
    // values stay readable (the tail would point across the strip: none)
    const strip = document.querySelector(".pstrip")?.getBoundingClientRect();
    if (strip && strip.height) {
      hint.dataset.place = "below-strip";
      // it leaves the apps card's about button (44 px, top right) free
      set("--mh-top", px(strip.bottom - card.top + 8));
      set("--mh-right", px(52));
      set("--mh-w", px(Math.min(22 * rem, card.width - 56)));
      return;
    }
    hint.dataset.place = "below";
    set("--mh-right", px(4));
    set("--mh-w", px(Math.min(22 * rem, card.width - 8)));
    set("--mh-tail", px(card.right - (m.left + m.width / 2) - 4 - 5));
  };
  // the tooltip that opened by itself: a timer, and any scroll
  let autoTimer = 0;
  const onScroll = () => close();
  const disarm = () => {
    clearTimeout(autoTimer);
    autoTimer = 0;
    window.removeEventListener("scroll", onScroll, true);
  };
  const arm = () => {
    const tick = () => {
      // a pointer or the keyboard is in it: it stays a while longer
      if (shown() && (hint.matches(":hover") || hint.contains(document.activeElement))) autoTimer = setTimeout(tick, 3000);
      else close();
    };
    autoTimer = setTimeout(tick, AUTO_CLOSE_MS);
    window.addEventListener("scroll", onScroll, { capture: true, passive: true });
  };
  const open = (byItself = false) => {
    if (!hint || root.dataset.shell === "old") return;
    hint.hidden = false;
    place();
    box.setAttribute("aria-expanded", "true");
    // the card stands above the cards after it while the tooltip, which
    // reaches past its foot on a phone, is open (mascot.css)
    box.parentElement.dataset.tip = "";
    disarm();
    if (byItself) arm();
  };
  function close() {
    disarm();
    if (!shown()) return;
    const back = hint.contains(document.activeElement);
    hint.hidden = true;
    box.setAttribute("aria-expanded", "false");
    delete box.parentElement.dataset.tip;
    if (back) box.focus();
  }

  box.addEventListener("click", () => {
    hop();
    if (shown()) close();
    else open();
  });
  box.addEventListener("pointerenter", (e) => {
    if (e.pointerType === "mouse") tilt();
  });
  hint?.querySelector(".mhint__x")?.addEventListener("click", close);
  const onKey = (e) => {
    if (e.key === "Escape" && shown()) close();
  };
  const onResize = () => {
    if (shown()) place();
  };
  window.addEventListener("resize", onResize, { passive: true });
  const onDown = (e) => {
    if (!shown()) return;
    // any press closes the one that opened by itself; a tooltip a tap
    // opened closes on a press outside it
    if (!box.contains(e.target) && (autoTimer || !hint.contains(e.target))) close();
  };
  document.addEventListener("keydown", onKey);
  document.addEventListener("pointerdown", onDown, true);

  const stopMotion = subscribe(() => {
    if (!allows("decorative")) for (const a of [...moving]) a.cancel();
  });
  const stop = () => {
    stopMotion();
    document.removeEventListener("keydown", onKey);
    document.removeEventListener("pointerdown", onDown, true);
    window.removeEventListener("resize", onResize);
    disarm();
  };

  const start = () => {
    // an occasion day: the greeting once a day (an ordinary day opens
    // nothing by itself: a tooltip that opened alone would cover the card)
    if (hints && get("mascot") !== "off" && greeting && get("greet") !== key) {
      set("greet", key);
      open(true);
    }
    // a hidden tab or an old page gets no wake-up blink
    if (document.visibilityState === "visible" && document.documentElement.dataset.shell !== "old") blink(BLINK_MS);
  };
  if (document.readyState === "complete") start();
  else window.addEventListener("load", start, { once: true });
  return stop;
}

export function init({ nodes }) {
  // the control sheet's switch; the animal is a button too, but no switch
  switches(nodes.filter((el) => el.tagName === "BUTTON" && !el.classList.contains("mascot")));
  const box = nodes.find((el) => el.classList.contains("mascot"));
  return box ? behaviour(box) : undefined;
}
