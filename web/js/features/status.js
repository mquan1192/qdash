// Live app status (A10, C1–C9, RQ-08). The page arrives with the server's
// states; this module re-reads /api/status every 30 s while the tab is
// visible and not idle, and updates the marks, the words and the summaries.
// Old data is never shown as live: when no answer arrived for longer than
// the checker's stale limit, every app reads "unknown". The server-rendered
// states count as an answer received at page load (R0-1 m4): one failed
// poll does not turn a fresh page to "unknown".
// Offline, the chip says so at once (1.10.1: a count of apps running is not
// known then); the tiles keep their last states until the stale limit.
// Wording comes from the server (the JSON island, from Fluent); this module
// only fills placeholders and formats numbers with the page's language.
// The apps card has no summary line (layout v3, owner 18/12/2026): a tile's
// badge follows its data-state (css/door.css), its words are the link's
// screen-reader text and the tooltip's status line.
// The answer also names the running build: when it is not the one that
// rendered this page, the page reloads once, as soon as nobody uses it
// (hidden or idle), no panel is open and no text is being typed.

import { isReachable, onReach, poll, readNow, secondsSince } from "../core/api.js";
import { all, change, fill, island, one, overlayOpen, root, text } from "../core/dom.js";
import { isIdle, subscribe } from "../core/motion.js";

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

  const long = chip && one('[data-qd-text="chip"]', chip);
  const short = chip && one('[data-qd-text="chip-short"]', chip);
  // state, words and short words of the last answer; the server's at first
  let said = chip && [chip.dataset.state, long.textContent, short.textContent];
  const paint = () => {
    if (!chip) return;
    const off = !isReachable() || !navigator.onLine;
    const [state, words, few] = off ? ["unknown", s.chip_offline, s.chip_checking_short] : said;
    setState(chip, state);
    change(long, words);
    change(short, few);
    const label = chip.getAttribute("aria-label") || "";
    chip.setAttribute("aria-label", words + (label.includes(". ") ? label.slice(label.indexOf(". ")) : ""));
  };

  const show = (services, checking = false) => {
    const counts = { up: 0, slow: 0, down: 0, unknown: 0 };
    for (const svc of services) {
      const state = svc.state in counts ? svc.state : "unknown";
      counts[state] += 1;
      if (!door) continue;
      const label = s.state[state];
      const ms = svc.latency_median_ms;
      const detail =
        (state === "up" || state === "slow") && typeof ms === "number"
          ? fill(s.latency, { label, ms: nf.format(ms) })
          : label;
      // the tile (badge, words, tooltip, about box) and its row in the
      // apps card's about box
      for (const el of all(`[data-svc="${CSS.escape(svc.id)}"]`, door)) {
        setState(el, state);
        text(one('[data-qd-text="state"]', el), label);
        for (const st of all(".pop__st", el)) setState(st, state);
        for (const d of all('[data-qd-text="detail"]', el)) text(d, detail);
      }
    }
    const total = services.length;
    const running = counts.up + counts.slow;
    const worst = ORDER.find((k) => counts[k] > 0 && k !== "up") || "up";
    const numbers = { up: nf.format(running), total: nf.format(total) };
    // before every app has had its first check there is no count to give
    said = checking ? [worst, s.chip_checking, s.chip_checking_short] : [worst, fill(s.chip, numbers), fill(s.chip_short, numbers)];
    paint();
  };

  // history.state outlives the reload: one try per build, never a loop
  let build = "";
  const renew = () => {
    if (!build || !(document.hidden || isIdle()) || overlayOpen() || document.activeElement?.value) return;
    if (history.state?.build === build) return;
    history.replaceState({ build }, "");
    location.reload();
  };

  const onData = (body) => {
    if (!body || !Array.isArray(body.services)) return;
    build = body.build === root.dataset.build ? "" : body.build;
    const checking = body.checker?.state === "starting";
    show(body.services, checking);
    // the first round is a few seconds long: read again soon, not in 30 s
    clearTimeout(soon);
    if (checking) soon = setTimeout(() => readNow(s.url), 3000);
  };
  let soon = 0;

  // No answer for too long (offline, server gone): every app is unknown.
  const onError = () => {
    if (secondsSince(s.url) > s.stale_s) {
      const ids = new Set(all("[data-svc]", door || document).map((t) => t.dataset.svc));
      show(Array.from(ids, (id) => ({ id, state: "unknown" })));
    }
  };

  document.addEventListener("visibilitychange", renew);
  const unsubscribe = subscribe(renew);
  const stop = poll(s.url, s.every_s, onData, onError, false, true);
  const unreach = onReach(paint);
  window.addEventListener("online", paint);
  window.addEventListener("offline", paint);
  if (!navigator.onLine) paint();
  // the page may have been rendered while the first round was under way
  if (said?.[1] === s.chip_checking) soon = setTimeout(() => readNow(s.url), 3000);
  return () => {
    clearTimeout(soon);
    document.removeEventListener("visibilitychange", renew);
    unsubscribe();
    unreach();
    window.removeEventListener("online", paint);
    window.removeEventListener("offline", paint);
    stop();
  };
}
