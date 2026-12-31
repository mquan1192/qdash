// What a signed-in visitor's pet does by itself (owner, 28/12/2026; release
// 1.9.0): it hatches once, then now and then one of four short tricks: it
// waves, turns round, yawns and dozes off, or watches a butterfly. Late at
// night it sleeps.
//
// The first trick comes after 15 s, the next ones 1 to 2 minutes apart, at
// most three per page view, each under 3 s; a tap plays one at once. None
// while a field has the focus, a panel or the pet's words are open, the page
// scrolls, the card is off the screen or the tab is hidden. All of it is
// decorative motion: "reduced" and "off" keep the pet still, and nothing
// runs between two tricks but two timers (the next trick, 5:00 or 23:00). box.dataset.trick names the trick.

import { one, overlayOpen, root } from "../core/dom.js";
import { allows, subscribe } from "../core/motion.js";

const FIRST_MS = 15000;
const RETRY_MS = 10000;
const MOST = 3;
const SVG = "http://www.w3.org/2000/svg";
const OUT = "cubic-bezier(.3,.7,.4,1)";

const rest = "none";
const at = (offset, transform) => ({ offset, transform });

/** A drawn thing that lives for one trick, in front of the animal. */
function prop(svg, paths) {
  const g = document.createElementNS(SVG, "g");
  for (const [d, fill, stroke] of paths) {
    const p = document.createElementNS(SVG, "path");
    p.setAttribute("d", d);
    p.setAttribute("fill", fill);
    if (stroke) {
      p.setAttribute("stroke", stroke);
      p.setAttribute("stroke-width", "3");
      p.setAttribute("stroke-linecap", "round");
      p.setAttribute("stroke-linejoin", "round");
    }
    g.append(p);
  }
  svg.append(g);
  return g;
}

const TRICKS = {
  wave({ move, svg, part }) {
    const lift = "translate(9px,-20px) rotate(-105deg)";
    move(svg, [at(0, rest), at(0.2, "rotate(-6deg)"), at(0.85, "rotate(-6deg)"), at(1, rest)], 1700);
    move(part("wing-r") || part("leg-r"), part("wing-r") ? [at(0, rest), at(0.2, "rotate(-70deg)"), at(0.36, "rotate(-35deg)"), at(0.52, "rotate(-70deg)"), at(0.68, "rotate(-35deg)"), at(0.84, "rotate(-70deg)"), at(1, rest)] : [at(0, rest), at(0.2, lift), at(0.36, `${lift} rotate(28deg)`), at(0.52, lift), at(0.68, `${lift} rotate(28deg)`), at(0.84, lift), at(1, rest)], 1700);
    move(part("ear-r"), [at(0, rest), at(0.3, "rotate(10deg)"), at(0.5, rest), at(0.7, "rotate(10deg)"), at(1, rest)], 1700);
    move(part("tail"), [at(0, rest), at(0.25, "rotate(12deg)"), at(0.5, "rotate(-8deg)"), at(0.75, "rotate(12deg)"), at(1, rest)], 1700);
  },
  turn({ move, svg }) {
    move(svg, [at(0, rest), at(0.12, "translateY(3px) scaleY(.93)"), at(0.5, "translateY(-9px) rotateY(180deg)"), at(0.86, "rotateY(360deg)"), at(0.93, "translateY(2px) rotateY(360deg) scaleY(.95)"), at(1, "rotateY(360deg)")], 1200);
  },
  doze({ move, svg, part, add }) {
    const m = part("mouth").getBBox();
    const open = (size) => `translate(${m.x + m.width / 2}px,${m.y + m.height / 2 + 1}px) scale(${size})`;
    const yawn = add([["M-4.5 0a4.5 5.5 0 1 0 9 0a4.5 5.5 0 1 0-9 0z", "#8A3B3B", "#6E4630"]]);
    move(yawn, [at(0, open(0)), at(0.12, open(1.15)), at(0.27, open(1)), at(0.36, open(0)), at(1, open(0))], 2900);
    move(part("mouth"), [{ opacity: 1 }, { opacity: 0, offset: 0.04 }, { opacity: 0, offset: 0.34 }, { opacity: 1, offset: 0.4 }, { opacity: 1 }], 2900);
    move(part("eyes"), [at(0, rest), at(0.12, "scaleY(.45)"), at(0.3, "scaleY(.45)"), at(0.42, "scaleY(.1)"), at(0.9, "scaleY(.1)"), at(1, rest)], 2900);
    move(svg, [at(0, rest), at(0.15, "rotate(-4deg)"), at(0.36, rest), at(0.6, "translateY(3px) rotate(7deg)"), at(0.88, "translateY(3px) rotate(7deg)"), at(1, rest)], 2900);
    for (const delay of [1150, 1800]) sleepZ({ move, add }, delay);
  },
  butterfly({ move, svg, part, add }) {
    const fly = add([
      ["M0 0c-3-12-17-13-16-3c0 6 8 8 16 3c-9 1-11 11-5 11c4 0 5-6 5-11z", "#F2A65A"],
      ["M0 0c3-12 17-13 16-3c0 6-8 8-16 3c9 1 11 11 5 11c-4 0-5-6-5-11z", "#F2A65A"],
      ["M0-4v11", "none", "#6E4630"],
    ]);
    const [left, right] = fly.children;
    const flap = Array.from({ length: 15 }, (_, i) => ({ transform: i % 2 ? "scaleX(.25)" : "none" }));
    move(left, flap, 2800, 0, "linear");
    move(right, flap, 2800, 0, "linear");
    move(fly, [
      { ...at(0, "translate(-14px,30px) rotate(20deg)"), opacity: 0 },
      { ...at(0.12, "translate(8px,20px) rotate(14deg)"), opacity: 1 },
      at(0.35, "translate(34px,6px) rotate(18deg)"),
      at(0.55, "translate(62px,2px) rotate(4deg)"),
      at(0.75, "translate(92px,14px) rotate(-14deg)"),
      { ...at(0.9, "translate(112px,2px) rotate(16deg)"), opacity: 1 },
      { ...at(1, "translate(128px,-12px) rotate(20deg)"), opacity: 0 },
    ], 2800);
    move(part("eyes"), [at(0, rest), at(0.15, "translate(-3px,-2px)"), at(0.5, "translate(0,-3px)"), at(0.8, "translate(3px,-2px)"), at(1, rest)], 2800);
    move(svg, [at(0, rest), at(0.15, "rotate(-7deg)"), at(0.5, "translateY(-2px)"), at(0.62, "translateY(-8px) rotate(3deg)"), at(0.74, "rotate(7deg)"), at(0.9, "rotate(7deg)"), at(1, rest)], 2800);
    move(part("tail"), [at(0, rest), at(0.3, "rotate(10deg)"), at(0.6, "rotate(-8deg)"), at(1, rest)], 2800);
  },
  // the night's only trick: it sleeps on, breathing
  sleep({ move, svg, add }) {
    move(svg, [at(0, rest), at(0.5, "translateY(2px) scale(1.02,.97)"), at(1, rest)], 2800);
    for (const delay of [200, 1000]) sleepZ({ move, add }, delay);
  },
};

function sleepZ({ move, add }, delay) {
  const z = add([["M0 0h8l-8 9h8", "none", "currentColor"]]);
  move(z, [{ ...at(0, "translate(88px,34px) scale(.5)"), opacity: 0 }, { ...at(0.3, "translate(94px,22px) scale(.8)"), opacity: 1 }, { ...at(1, "translate(104px,0) scale(1.1)"), opacity: 0 }], 1100, delay, "ease-out");
}

/** Gives the pet in `box` its tricks. Returns what a tap plays. */
export function tricks(box) {
  const svg = one("svg", box);
  const offset = Number(one("[data-offset]")?.dataset.offset || 0) * 1000;
  const HOUR = 3600e3;
  const ofDay = () => (Date.now() + offset) % (24 * HOUR);
  const night = () => ofDay() >= 23 * HOUR || ofDay() < 5 * HOUR;
  let running = [];
  let last = "";
  let shown = 0;
  let timer = 0;
  let scrolled = 0;
  let clock = 0;

  const asleep = () => {
    box.toggleAttribute("data-asleep", night());
    // and again at the next 5:00 or 23:00
    clearTimeout(clock);
    const next = [5, 23, 29].map((h) => h * HOUR).find((t) => t > ofDay());
    clock = setTimeout(asleep, next - ofDay() + 1000);
  };

  const stop = () => {
    for (const a of running) a.cancel();
  };

  const play = async (name) => {
    if (running.length || !allows("decorative")) return false;
    const extras = [];
    const add = (paths) => {
      const g = prop(svg, paths);
      extras.push(g);
      return g;
    };
    // `easing` holds between two frames, not over the whole trick
    const move = (el, frames, duration, delay = 0, easing = "ease-in-out") => {
      if (el) running.push(el.animate(frames.map((f) => ({ easing, ...f })), { duration, delay, fill: "both" }));
    };
    box.dataset.trick = last = name;
    TRICKS[name]({ move, add, svg, part: (id) => one(`#${id}`, svg) });
    await Promise.allSettled(running.map((a) => a.finished));
    stop(); // a finished one with fill "both" lets go of its element
    running = [];
    for (const g of extras) g.remove();
    delete box.dataset.trick;
    return true;
  };
  const next = () => {
    if (night()) return "sleep";
    const names = Object.keys(TRICKS).filter((n) => n !== "sleep" && n !== last);
    return names[Math.floor(Math.random() * names.length)];
  };

  const quiet = () => {
    if (document.hidden || root.dataset.shell === "old" || Date.now() - scrolled < 1500) return false;
    if (box.getAttribute("aria-expanded") === "true" || overlayOpen() || document.activeElement?.matches("input, textarea, select, iframe")) return false;
    const r = box.getBoundingClientRect();
    return r.width > 0 && r.top >= 0 && r.left >= 0 && r.bottom <= innerHeight && r.right <= innerWidth;
  };
  const plan = (ms) => {
    clearTimeout(timer);
    if (shown < MOST && allows("decorative")) timer = setTimeout(due, ms);
  };
  async function due() {
    asleep();
    if (quiet() && (await play(next()))) {
      shown += 1;
      plan(60000 + Math.random() * 60000);
    } else plan(RETRY_MS);
  }

  document.addEventListener("scroll", () => (scrolled = Date.now()), { capture: true, passive: true });
  subscribe(() => {
    if (allows("decorative")) plan(RETRY_MS);
    else {
      clearTimeout(timer);
      stop();
    }
  });
  // a timer stands still while the computer sleeps
  document.addEventListener("visibilitychange", asleep);
  asleep();
  plan(FIRST_MS);
  // a tap at night wakes it for a moment
  return () => play(night() ? "wave" : next());
}

/**
 * The egg in `egg` cracks and the pet, shown by `reveal`, comes out of it.
 * Without decorative motion the pet is simply there.
 */
export async function hatch(egg, box, reveal) {
  if (!allows("decorative") || document.hidden || !egg.offsetWidth) return reveal();
  const done = (a) => a.finished.catch(() => {});
  const shell = one("svg", egg);
  const tilt = (deg) => ({ transform: `rotate(${deg}deg)` });
  await done(shell.animate([tilt(0), tilt(-9), tilt(9), tilt(0), tilt(0), tilt(-13), tilt(13), tilt(-13), tilt(0)], { duration: 1100, easing: "ease-in-out" }));
  const halves = ["top", "low"].map((half) => {
    const s = shell.cloneNode(true);
    s.classList.add("pet__shell", `pet__shell--${half}`);
    return s;
  });
  reveal();
  box.append(...halves);
  const pop = one("svg", box).animate([{ transform: "translateY(12px) scale(.35)" }, { transform: "translateY(-8px) scale(1.08)", offset: 0.55 }, { transform: "none" }], { duration: 620, easing: OUT });
  const fall = (el, x, y, deg) => el.animate([{ transform: "none", opacity: 1 }, { transform: `translate(${x}px,${y}px) rotate(${deg}deg)`, opacity: 0 }], { duration: 700, easing: "ease-out", fill: "forwards" });
  await Promise.all([done(pop), done(fall(halves[0], 14, -26, 60)), done(fall(halves[1], 0, 12, 0))]);
  for (const s of halves) s.remove();
}
