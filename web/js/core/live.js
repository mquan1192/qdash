// Live cards (R1-PLAN § 1 convention 2; R1-02): the server renders each card
// complete with data-qd-src="<source>", data-state and its facts; this
// module polls /api/*?lang= through core/api.js, writes text.<key> into
// [data-qd-text="<key>"] (a number that changed on screen rolls into
// place, core/roll.js), sets data-state, continues ages (A7) and wires
// "Thử lại". The state rule is the server's (qdash_data::source::state_at):
// both sides run the table of tests/browser/lib/states.mjs. Ages count from
// the moment an answer arrived (the page itself is the first answer), never
// from the browser's clock against server times. Words come from the
// island's `states` key (Fluent); relative times are Intl.RelativeTimeFormat,
// as qplat_web::fmt::relative on the server.

import { poll, readNow } from "./api.js";
import { change, fill, island, root, text } from "./dom.js";

const TICK_MS = 15_000;
// A page the service worker stored and showed later: <html data-shell="old">
// (R2-PLAN § 2.6), set by the worker when it kept the page more than 120 s
// (data-stored-s, measured by this device's clock alone, R2-sec m1) or by
// boot.js when the page is more than 120 s past data-rendered; the CSS
// shows every block as loading. Its ages are as old as the page, so each
// block adds the page's age (the larger of the two: the worker's holds
// when the device clock runs behind the server's), gets its state from the
// rule, is marked data-qd-aged (the CSS then shows that state) and is read
// again at once.
const OLD = root.dataset.shell === "old";
const RENDERED = Number(root.dataset.rendered) || 0;
const CLOCK_S = RENDERED ? (Date.now() - performance.now()) / 1000 - RENDERED : 0;
export const SHELL_S = OLD ? Math.max(0, Number(root.dataset.storedS) || 0, CLOCK_S) : 0;
/** node → { env, at (performance.now() of the answer), url } */
const cards = new Map();
let ticker = 0;

/**
 * The state rule: `held` a value, `attempted` a fetch, `empty` value,
 * `age` seconds, `stale` / `expire` limits in seconds (null: never).
 */
export function stateAt(row) {
  if (!row.held) return row.attempted ? "empty" : "pending";
  const age = Math.max(0, row.age);
  const past = (limit) => limit !== null && limit !== undefined && age > limit;
  if (past(row.expire)) return "expired";
  if (past(row.stale)) return "stale";
  return row.empty ? "empty" : "fresh";
}

/** The state of `env` (an /api/* envelope) `elapsed` seconds after it arrived. */
export function advance(env, elapsed = 0) {
  // expiry by a fixed instant (the almanac's midnight) is final
  if (env.state === "expired") return "expired";
  const held = typeof env.age_s === "number";
  return stateAt({
    held,
    attempted: env.state !== "pending",
    empty: env.state === "empty",
    age: held ? env.age_s + elapsed : 0,
    stale: env.stale_after_s ?? null,
    expire: env.expire_after_s ?? null,
  });
}

const rtf = new Map();
/** "5 phút trước" / "5 minutes ago": the buckets of qplat_web::fmt::relative. */
export function relative(lang, seconds) {
  const s = Math.max(0, Math.floor(seconds));
  const [n, unit] =
    s < 60
      ? [s, "second"]
      : s < 3_600
        ? [Math.floor(s / 60), "minute"]
        : s < 86_400
          ? [Math.floor(s / 3_600), "hour"]
          : s < 2_592_000
            ? [Math.floor(s / 86_400), "day"]
            : s < 31_536_000
              ? [Math.floor(s / 2_592_000), "month"]
              : [Math.floor(s / 31_536_000), "year"];
  const tag = lang === "en" ? "en-GB" : "vi";
  if (!rtf.has(tag)) rtf.set(tag, new Intl.RelativeTimeFormat(tag, { numeric: "always" }));
  return rtf.get(tag).format(-n, unit);
}

/** "2 giờ": the buckets of views::kit::duration. */
export function duration(lang, seconds, words) {
  const s = Math.max(0, Math.floor(seconds));
  const [n, key] = s < 3_600 ? [Math.floor(s / 60), "m"] : s < 172_800 ? [Math.floor(s / 3_600), "h"] : [Math.floor(s / 86_400), "d"];
  return fill(words[key], { n: new Intl.NumberFormat(lang === "en" ? "en-GB" : "vi").format(n) });
}

/** The first match of `selector` that belongs to `node` (not to a card inside it). */
function own(node, selector) {
  for (const el of node.querySelectorAll(selector)) if (el.closest("[data-qd-src]") === node) return el;
  return null;
}

/** The envelope the server rendered into the card. */
function fromMarkup(node) {
  const foot = own(node, "[data-qd-age]");
  const num = (v) => (v === undefined || v === "" ? null : Number(v));
  const age = num(foot?.dataset.ageS);
  return {
    state: node.dataset.state || "pending",
    age_s: age === null ? null : age + SHELL_S,
    stale_after_s: num(foot?.dataset.staleS),
    expire_after_s: num(foot?.dataset.expireS),
  };
}

function render(node, rec) {
  const words = island().states;
  if (!words) return;
  const elapsed = Math.max(0, (performance.now() - rec.at) / 1000);
  const state = advance(rec.env, elapsed);
  if (node.dataset.state !== state) node.dataset.state = state;
  if (state === "pending") node.setAttribute("aria-busy", "true");
  else node.removeAttribute("aria-busy");
  const lang = root.lang || "vi";
  const held = typeof rec.env.age_s === "number";
  const age = held ? rec.env.age_s + elapsed : 0;
  const line = own(node, ".live__age");
  // a line may have words of its own ("xăng {ago}")
  const foot =
    state === "pending" ? words.loading : state === "stale" || !held ? "" : fill(line?.dataset.qdFoot || words.updated, { ago: relative(lang, age) });
  text(line, foot);
  const badge = own(node, ".live__badge");
  const time = duration(lang, age, words.dur);
  // a block may word its own badge ("AQI cũ · {time}")
  text(badge, fill(badge?.dataset.qdBadge || words.stale, { time }));
  // data-qd-twin: one age for both when the twin source is in the same state and as old
  const twin = node.dataset.qdTwin && document.querySelector(`[data-qd-src="${node.dataset.qdTwin}"]`);
  if (twin) node.toggleAttribute("data-same-age", ageOf(twin, lang, words) === state + time);
}

/** The state of `node` and its age in words; null without an age. */
function ageOf(node, lang, words) {
  const rec = cards.get(node);
  if (!rec || typeof rec.env.age_s !== "number") return null;
  const elapsed = Math.max(0, (performance.now() - rec.at) / 1000);
  return advance(rec.env, elapsed) + duration(lang, rec.env.age_s + elapsed, words.dur);
}

function tick() {
  if (document.hidden) return;
  for (const [node, rec] of cards) {
    if (!node.isConnected) cards.delete(node);
    else render(node, rec);
  }
  if (!cards.size) {
    clearInterval(ticker);
    ticker = 0;
  }
}

function track(node, env, at, url) {
  const rec = { env, at, url: url ?? cards.get(node)?.url ?? null };
  cards.set(node, rec);
  render(node, rec);
  if (OLD) node.dataset.qdAged = "";
  if (!ticker) ticker = setInterval(tick, TICK_MS);
}

/** Applies one envelope (state, age, `text`) to the card `node`. */
export function apply(node, envelope, url) {
  if (!node || !envelope || typeof envelope !== "object") return;
  const words = envelope.text || {};
  for (const el of node.querySelectorAll("[data-qd-text]")) {
    if (el.closest("[data-qd-src]") !== node) continue;
    const key = el.dataset.qdText;
    if (Object.hasOwn(words, key)) change(el, String(words[key]));
  }
  track(node, envelope, performance.now(), url);
}

function pick(body, path) {
  let v = body;
  for (const k of String(path).split(".")) v = v && typeof v === "object" ? v[k] : undefined;
  return v;
}

/**
 * Keeps every `[data-qd-src]` card of `root` that one `/api/*` answer
 * feeds up to date: `url` is the endpoint with `?lang=`, `parts` maps
 * a `data-qd-src` value to the answer's envelope key (a dotted path for a
 * nested one). The rendered page counts as the first answer. Returns a
 * dispose function.
 */
export function watch(url, everySeconds, parts, scope = document) {
  const nodes = () =>
    [...(scope.matches?.("[data-qd-src]") ? [scope] : []), ...scope.querySelectorAll("[data-qd-src]")].filter((n) =>
      Object.hasOwn(parts, n.dataset.qdSrc),
    );
  for (const n of nodes()) {
    if (cards.has(n)) cards.get(n).url = url;
    else track(n, fromMarkup(n), 0, url);
  }
  const stop = poll(
    url,
    everySeconds,
    (body) => {
      for (const n of nodes()) apply(n, pick(body, parts[n.dataset.qdSrc]), url);
    },
    null,
    OLD,
    !OLD,
  );
  return () => {
    stop();
    for (const n of nodes()) cards.delete(n);
  };
}

/** Re-renders every card now (after the page wakes up). */
export function refresh() {
  tick();
}

// "Thử lại": re-read the card's endpoint; without a poller (or without
// script) the form reloads the page, which renders from the server's memory.
document.addEventListener("submit", (event) => {
  const form = event.target;
  if (!(form instanceof HTMLFormElement) || !form.hasAttribute("data-qd-retry")) return;
  const node = form.closest("[data-qd-src]");
  const url = node && cards.get(node)?.url;
  if (url && readNow(url)) event.preventDefault();
});
document.addEventListener("visibilitychange", tick);
