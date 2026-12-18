// Live app status (A10, C1–C9, RQ-08). The page arrives with the server's
// states; this module re-reads /api/status every 30 s while the tab is
// visible and not idle, and updates the marks, the words and the summaries.
// Old data is never shown as live: when no answer arrived for longer than
// the checker's stale limit, every app reads "unknown".
// Wording comes from the server (the JSON island, from Fluent); this module
// only fills placeholders and formats numbers with the page's language.

import { poll, secondsSince } from "../core/api.js";
import { all, fill, island, one, root, text } from "../core/dom.js";

const ORDER = ["down", "slow", "unknown", "up"];

export function init({ nodes }) {
  const s = island().status;
  if (!s) return;
  const lang = root.lang || "vi";
  const nf = new Intl.NumberFormat(lang);
  const chip = nodes.find((n) => n.dataset.qdPart === "chip");
  const door = nodes.find((n) => n.dataset.qdPart === "door");
  let last = null;

  const setState = (el, state) => {
    if (el && el.dataset.state !== state) el.dataset.state = state;
  };

  const show = (services) => {
    const counts = { up: 0, slow: 0, down: 0, unknown: 0 };
    const names = { slow: [], down: [] };
    for (const svc of services) {
      const state = svc.state in counts ? svc.state : "unknown";
      counts[state] += 1;
      if (names[state]) names[state].push(s.names[svc.id] || svc.id);
      const tile = door && one(`[data-svc="${CSS.escape(svc.id)}"]`, door);
      if (!tile) continue;
      setState(tile, state);
      const label = s.state[state];
      const ms = svc.latency_median_ms;
      const detail =
        (state === "up" || state === "slow") && typeof ms === "number"
          ? fill(s.latency, { label, ms: nf.format(ms) })
          : label;
      text(one('[data-qd-text="state"]', tile), label);
      one(".tile__link", tile)?.setAttribute("title", detail);
      for (const st of all(".pop__st", tile)) setState(st, state);
      text(one('[data-qd-text="detail"]', tile), detail);
    }
    const total = services.length;
    const running = counts.up + counts.slow;
    const worst = ORDER.find((k) => counts[k] > 0 && k !== "up") || "up";
    const numbers = { up: nf.format(running), total: nf.format(total) };
    if (chip) {
      setState(chip, worst);
      const long = fill(s.chip, numbers);
      text(one('[data-qd-text="chip"]', chip), long);
      text(one('[data-qd-text="chip-short"]', chip), fill(s.chip_short, numbers));
      const label = chip.getAttribute("aria-label") || "";
      const rest = label.includes(". ") ? label.slice(label.indexOf(". ")) : "";
      chip.setAttribute("aria-label", long + rest);
    }
    if (door) {
      const sum = one(".svc-sum", door);
      setState(sum, worst);
      const line =
        worst === "down" || worst === "slow"
          ? fill(s.door[worst], { names: names[worst].join(", ") })
          : worst === "unknown"
            ? fill(s.door.unknown, { n: nf.format(counts.unknown) })
            : s.door.up;
      text(one('[data-qd-text="door"]', door), line);
      text(one('[data-qd-text="door-count"]', door), fill(s.count, numbers));
    }
  };

  const onData = (body) => {
    if (!body || !Array.isArray(body.services)) return;
    last = body;
    show(body.services);
  };

  // No answer for too long (offline, server gone): every app is unknown.
  const onError = () => {
    if (!last || secondsSince(s.url) > s.stale_s) {
      const ids = all("[data-svc]", door || document).map((t) => t.dataset.svc);
      show(ids.map((id) => ({ id, state: "unknown" })));
    }
  };

  return poll(s.url, s.every_s, onData, onError, false);
}
