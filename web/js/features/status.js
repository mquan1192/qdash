// Live app status (A10, C1–C9, RQ-08). The page arrives with the server's
// states; this module re-reads /api/status every 30 s while the tab is
// visible and not idle, and updates the marks, the words and the summaries.
// Old data is never shown as live: when no answer arrived for longer than
// the checker's stale limit, every app reads "unknown". The server-rendered
// states count as an answer received at page load (R0-1 m4): one failed
// poll does not turn a fresh page to "unknown".
// Wording comes from the server (the JSON island, from Fluent); this module
// only fills placeholders and formats numbers with the page's language.
// It also opens the door's full legend on mouse hover and on keyboard focus
// of its one-line button (a tap, a click or Enter open it without script).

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
      if (!door) continue;
      const label = s.state[state];
      const ms = svc.latency_median_ms;
      const detail =
        (state === "up" || state === "slow") && typeof ms === "number"
          ? fill(s.latency, { label, ms: nf.format(ms) })
          : label;
      // the tile and its row in the door's about box
      for (const el of all(`[data-svc="${CSS.escape(svc.id)}"]`, door)) {
        setState(el, state);
        text(one('[data-qd-text="state"]', el), label);
        one(".tile__link", el)?.setAttribute("title", fill(s.tip, { sub: s.subs?.[svc.id] || "", state: detail }));
        for (const st of all(".pop__st", el)) setState(st, state);
        text(one('[data-qd-text="detail"]', el), detail);
      }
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
      // every app that is down or slow is named, down first
      const down = counts.down ? fill(s.door.down, { names: names.down.join(", ") }) : "";
      const slow = counts.slow ? fill(s.door.slow, { names: names.slow.join(", ") }) : "";
      let line = down && slow ? fill(s.door.both, { down, slow }) : down || slow;
      if (!line && worst === "unknown") {
        line = counts.unknown === 1 ? s.door.unknown_one : fill(s.door.unknown, { n: nf.format(counts.unknown) });
      }
      if (!line) line = s.door.up;
      text(one('[data-qd-text="door"]', door), line);
      text(one('[data-qd-text="door-count"]', door), fill(s.count, numbers));
    }
  };

  if (door) legend(door);

  const onData = (body) => {
    if (!body || !Array.isArray(body.services)) return;
    show(body.services);
  };

  // No answer for too long (offline, server gone): every app is unknown.
  const onError = () => {
    if (secondsSince(s.url) > s.stale_s) {
      const ids = new Set(all("[data-svc]", door || document).map((t) => t.dataset.svc));
      show(Array.from(ids, (id) => ({ id, state: "unknown" })));
    }
  };

  return poll(s.url, s.every_s, onData, onError, false, true);
}

// The one-line legend: hover (mouse) and keyboard focus show the full legend
// next to the button; leaving hides it unless a click, tap or Enter pinned
// it open (the browser's popovertarget, action "show"). Esc and a tap
// elsewhere close it (light dismiss).
function legend(door) {
  const button = one(".svc-legend", door);
  const pop = document.getElementById("door-legend");
  if (!button || !pop) return;
  let pinned = false;
  const open = () => pop.matches(":popover-open");
  const show = () => {
    if (open()) return;
    pinned = false;
    try {
      pop.showPopover({ source: button });
    } catch {
      pop.showPopover();
    }
  };
  const hide = () => {
    if (!pinned && open()) pop.hidePopover();
  };
  button.addEventListener("click", () => {
    pinned = true;
  });
  // "beforetoggle" runs at once; "toggle" is queued and coalesced, so a close
  // followed quickly by a reopen could leave `pinned` set (a Tab then kept it)
  pop.addEventListener("beforetoggle", (e) => {
    if (e.newState === "closed") pinned = false;
  });
  button.addEventListener("pointerenter", (e) => {
    if (e.pointerType === "mouse") show();
  });
  button.addEventListener("pointerleave", (e) => {
    if (e.pointerType === "mouse") hide();
  });
  button.addEventListener("focus", () => {
    if (button.matches(":focus-visible")) show();
  });
  button.addEventListener("blur", hide);
}
