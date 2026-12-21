// Today card (B1, B2, B2a; R1-09): keeps the source blocks current through
// core/live.js (/api/today, one envelope per block), mirrors keys of the
// answer's `text` into attributes (weather glyph, day mark, AQI dot, the
// rain columns' heights, the wettest column and the dry mark),
// opens the phone's details, shows the moon's tooltip on a tap, moves the
// sun arc once a minute, and at local
// midnight reloads the page (the almanac and the dates change) or, offline,
// marks the almanac expired. Nothing animates: attributes change in place.

import { isReachable } from "../core/api.js";
import { SHELL_S, apply, watch } from "../core/live.js";
import { all, fill, island, one, root, text } from "../core/dom.js";

const PARTS = { almanac: "almanac", weather: "weather", air: "air", holidays: "holidays" };
const minutes = (hm) => {
  const [h, m] = String(hm).split(":").map(Number);
  return h * 60 + m;
};

export function init({ nodes }) {
  const card = nodes[0];
  const words = island().today || {};
  const lang = root.lang === "en" ? "en" : "vi";
  // scope: the whole page, so the rain summary (R1-11, data-qd-src="weather"
  // in the calendar) and the day details share this one poller (core/api.js
  // keeps one job per URL)
  const stops = [watch(`/api/today?lang=${lang}`, words.every || 300, PARTS, document)];

  // text → attribute: <span hidden data-qd-text="q" data-qd-set="q">
  const mirror = () => {
    for (const el of all("[data-qd-set]", card)) {
      const v = el.textContent.trim();
      const block = el.closest("[data-qd-src]");
      const set = el.dataset.qdSet;
      // the wettest column may be none (a dry chart): "" clears it
      if ((!v && set !== "top") || !block) continue;
      if (set === "glyph") one("[data-qd-glyph]", block)?.setAttribute("href", `#tg-${v}`);
      // a rain column: its height level on its own cell
      else if (set === "l") {
        if (el.parentElement.dataset.l !== v) el.parentElement.dataset.l = v;
      } else if (block.dataset[set] !== v) block.dataset[set] = v;
    }
  };
  const mo = new MutationObserver(mirror);
  for (const el of all("[data-qd-set]", card)) mo.observe(el, { childList: true, characterData: true, subtree: true });

  // phone: the chevron opens and closes the details
  const more = one("[data-qd-more]", card);
  const toggle = () => {
    const open = more.getAttribute("aria-expanded") !== "true";
    more.setAttribute("aria-expanded", String(open));
    card.classList.toggle("is-open", open);
  };
  more?.addEventListener("click", toggle);

  // the moon beside the date: CSS shows its tooltip on hover and keyboard
  // focus; a tap shows or hides it (data-tip), Escape hides it until the
  // pointer or focus leaves (data-tip-hide, WCAG 1.4.13)
  const moons = all(".tmoon", card);
  const onMoon = (e) => {
    const m = e.currentTarget;
    const on = !m.hasAttribute("data-tip");
    for (const o of moons) o.removeAttribute("data-tip");
    m.removeAttribute("data-tip-hide");
    if (on && e.pointerType !== "mouse") m.setAttribute("data-tip", "");
  };
  const onMoonKey = (e) => {
    if (e.key !== "Escape") return;
    for (const m of moons) {
      if (m.hasAttribute("data-tip") || m.matches(":hover, :focus-visible")) {
        m.removeAttribute("data-tip");
        m.setAttribute("data-tip-hide", "");
      }
    }
  };
  const onMoonLeave = (e) => e.currentTarget.removeAttribute("data-tip-hide");
  const onAway = (e) => {
    for (const m of moons) if (!m.contains(e.target)) m.removeAttribute("data-tip");
  };
  for (const m of moons) {
    m.addEventListener("click", onMoon);
    m.addEventListener("pointerleave", onMoonLeave);
    m.addEventListener("blur", onMoonLeave);
  }
  document.addEventListener("keydown", onMoonKey);
  document.addEventListener("pointerdown", onAway, true);

  // the sun arc and its sentence, on the server's clock
  const clock = one('[data-qd="clock"]');
  const offset = Number(clock?.dataset.offset || 0);
  const skew = Number(root.dataset.now || 0) * 1000 - Date.now();
  const sky = one("[data-qd-sky]", card);
  const rise = minutes(sky?.dataset.rise);
  const set = minutes(sky?.dataset.set);
  const arc = () => {
    if (!sky || !(set > rise)) return;
    const local = Math.floor(((Date.now() + skew) / 1000 + offset) / 60) % 1440;
    const p = Math.min(1, Math.max(0, (local - rise) / (set - rise)));
    // the arc of views::today::arc: radius 114, chord 180 at y = 58
    const half = Math.asin(90 / 114);
    const phi = -half + 2 * half * p;
    const cy = 58 + Math.sqrt(114 * 114 - 90 * 90);
    one(".arc__fg", sky)?.setAttribute("stroke-dasharray", `${(p * 100).toFixed(1)} 100`);
    const sun = one(".arc__sun", sky);
    sun?.setAttribute("cx", (100 + 114 * Math.sin(phi)).toFixed(1));
    sun?.setAttribute("cy", (cy - 114 * Math.cos(phi)).toFixed(1));
    sun?.classList.toggle("arc__sun--down", local < rise || local >= set);
    const [key, glyph, at] =
      local < rise ? ["rise", "sunrise", sky.dataset.rise] : local < set ? ["set", "sunset", sky.dataset.set] : ["tomorrow", "sunrise", sky.dataset.rise];
    if (words[key]) text(one("[data-qd-sun]", sky), fill(words[key], { time: at }));
    one("[data-qd-sun-glyph]", sky)?.setAttribute("href", `#g-${glyph}`);
  };
  const timer = setInterval(() => document.hidden || arc(), 60_000);

  // local midnight: a new day (dates, lunar date, almanac). A page the
  // service worker stored may already be past it (SHELL_S, core/live.js);
  // it never reloads itself (the stored copy may come back), it expires.
  const until = Number(one("[data-until-s]", card)?.dataset.untilS || 0);
  const midnight =
    until > 0 &&
    setTimeout(() => {
      if (!SHELL_S && navigator.onLine && isReachable()) location.reload();
      else
        for (const node of all('[data-qd-src="almanac"]', card))
          apply(node, { state: "expired", age_s: null, stale_after_s: null, expire_after_s: null, value: null, text: {} });
    }, Math.max(0, until + 5 - SHELL_S) * 1000);

  return () => {
    for (const stop of stops) stop();
    mo.disconnect();
    more?.removeEventListener("click", toggle);
    for (const m of moons) {
      m.removeEventListener("click", onMoon);
      m.removeEventListener("pointerleave", onMoonLeave);
      m.removeEventListener("blur", onMoonLeave);
    }
    document.removeEventListener("keydown", onMoonKey);
    document.removeEventListener("pointerdown", onAway, true);
    clearInterval(timer);
    clearTimeout(midnight);
  };
}
