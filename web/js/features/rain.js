// Rain card (B3, B3a; R1-11). The server renders the summary complete (a
// live node on the weather source, data-qd-src="weather") and the Windy
// placeholder; features/embed.js loads the frame near the viewport. This
// module keeps what text alone cannot: each bar's height (data-p, 5 %
// steps, from the bar's chance), the drop's level (data-level) and the
// "Bây giờ" label on the current hour's bar (data-now, from `rain_now`) in
// step with the `rain_*` text core/live.js writes. /api/today has one poller per
// page (core/api.js): the Today card's module reads it and feeds every
// weather node; without a Today card this module reads it itself.

import { all, island, one } from "../core/dom.js";
import { watch } from "../core/live.js";

const LEVELS = new Set(["unlikely", "possible", "likely"]);

/** The chance rounded to 5 % (views::rain::step). */
export function step(pct) {
  const n = Math.min(100, Math.max(0, Math.round(Number(pct) || 0)));
  return Math.floor((n + 2) / 5) * 5;
}

function sync(sum) {
  const ol = one(".rain__bars ol", sum);
  const hour = (one('[data-qd-text="rain_now"]', sum)?.textContent || "").trim();
  for (const [i, li] of all(".rain__bars li", sum).entries()) {
    const p = String(step(one(".rain__bp", li)?.textContent.replace(/\D+/g, "")));
    if (li.dataset.p !== p) li.dataset.p = p;
    const h = one(".rain__bh", li);
    if (!h) continue;
    if (hour !== "" && Number(hour) === i) {
      if (h.dataset.now !== ol?.dataset.nowLabel) h.dataset.now = ol?.dataset.nowLabel || "";
    } else if ("now" in h.dataset) delete h.dataset.now;
  }
  const level = (one('[data-qd-text="rain_level"]', sum)?.textContent || "").trim();
  const now = one(".rain__now", sum);
  if (now && LEVELS.has(level) && now.dataset.level !== level) now.dataset.level = level;
}

export function init({ nodes }) {
  const stops = [];
  for (const card of nodes) {
    const sum = one('.rain__sum[data-qd-src="weather"]', card);
    if (!sum) continue;
    sync(sum);
    const mo = new MutationObserver(() => sync(sum));
    for (const el of all("[data-qd-text]", sum)) mo.observe(el, { childList: true, characterData: true, subtree: true });
    stops.push(() => mo.disconnect());
    const m = island().rain;
    if (m?.url && !one('[data-qd="today"]')) stops.push(watch(m.url, m.every_s || 300, { weather: "weather" }, sum));
  }
  return () => stops.forEach((stop) => stop());
}
