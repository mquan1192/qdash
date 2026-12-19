// The zodiac mascot (A13; R1-15, R2-PLAN § 2.4, task R2-11).
//
// Switch: the control sheet's row hides the mascot, remembered as
// qdash:mascot = "off" (no key: shown). boot.js writes <html
// data-mascot="off"> before the first frame; this module keeps the switch,
// the attribute and other tabs in step.
//
// Behaviour of the animal on the Today card (components/mascot.html):
// - one blink after the page is up (scaleY on #eyes, 160 ms);
// - a pointer that comes over it makes it tilt its head once; a tap makes it
//   hop and blink, and shows or hides its bubble;
// - the bubble: on a first visit the year's hello with a search tip, until
//   its close button is pressed (qdash:hint = "seen"); on an occasion day
//   the mascot's data-greeting, once a day (qdash:greet =
//   "<day>:<occasion>"). <html data-hints="off"> (config) shows no bubble.
// Every movement is a short Web Animations one-shot under full motion only;
// a change of motion cancels it. The bubble is not motion: it shows in
// every motion state, never on a page kept from another day (data-shell).

import { root } from "../core/dom.js";
import { allows, subscribe } from "../core/motion.js";
import { get, remove, set } from "../core/store.js";

const on = () => get("mascot") !== "off";
const BLINK_MS = 900;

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
  const hi = hint?.querySelector(".mhint__hi");
  const greet = hint?.querySelector(".mhint__greet");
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
  const say = (line) => {
    if (!hint || root.dataset.shell === "old") return;
    if (greet) {
      greet.textContent = line;
      greet.hidden = !line;
    }
    if (hi) hi.hidden = Boolean(line);
    hint.hidden = false;
  };
  const hide = () => {
    if (hint) hint.hidden = true;
  };

  box.addEventListener("click", () => {
    hop();
    if (!hints) return;
    if (shown()) hide();
    else say(greeting);
  });
  box.addEventListener("pointerenter", (e) => {
    if (e.pointerType === "mouse") tilt();
  });
  hint?.querySelector(".mhint__x")?.addEventListener("click", () => {
    hide();
    set("hint", "seen");
  });

  const stop = subscribe(() => {
    if (!allows("decorative")) for (const a of [...moving]) a.cancel();
  });

  const start = () => {
    if (hints && get("mascot") !== "off") {
      if (greeting && get("greet") !== key) {
        set("greet", key);
        say(greeting);
      } else if (get("hint") !== "seen") {
        say("");
      }
    }
    // a hidden tab or an old page gets no wake-up blink
    if (document.visibilityState === "visible" && document.documentElement.dataset.shell !== "old") blink(BLINK_MS);
  };
  if (document.readyState === "complete") start();
  else window.addEventListener("load", start, { once: true });
  return stop;
}

export function init({ nodes }) {
  switches(nodes.filter((el) => el.tagName === "BUTTON"));
  const box = nodes.find((el) => el.classList.contains("mascot"));
  return box ? behaviour(box) : undefined;
}
