// The card-state rule and the helpers of the state specs (R1-02).
//
// STATE_TABLE is run by both sides of the rule: the server's
// (qdash_data::source::state_at, test views::kit::tests reads the JSON
// between the table marks below, so keep it strict JSON) and the script's
// (core/live.js stateAt, in specs/kit.spec.mjs). A row: `held` a value,
// `attempted` a fetch, `empty` value, `age` seconds, `stale` / `expire`
// limits in seconds (null: never by age), `expect`ed data-state.

import { ownFrame } from "./page.mjs";

export const STATE_TABLE = /* table:begin */ [
  { "held": false, "attempted": false, "empty": false, "age": 0, "stale": 3600, "expire": 21600, "expect": "pending" },
  { "held": false, "attempted": true, "empty": false, "age": 0, "stale": 3600, "expire": 21600, "expect": "empty" },
  { "held": false, "attempted": true, "empty": true, "age": 0, "stale": 3600, "expire": 21600, "expect": "empty" },
  { "held": true, "attempted": true, "empty": false, "age": 0, "stale": 3600, "expire": 21600, "expect": "fresh" },
  { "held": true, "attempted": false, "empty": false, "age": 10, "stale": 3600, "expire": 21600, "expect": "fresh" },
  { "held": true, "attempted": true, "empty": false, "age": -30, "stale": 3600, "expire": 21600, "expect": "fresh" },
  { "held": true, "attempted": true, "empty": false, "age": 3600, "stale": 3600, "expire": 21600, "expect": "fresh" },
  { "held": true, "attempted": true, "empty": false, "age": 3601, "stale": 3600, "expire": 21600, "expect": "stale" },
  { "held": true, "attempted": true, "empty": false, "age": 21600, "stale": 3600, "expire": 21600, "expect": "stale" },
  { "held": true, "attempted": true, "empty": false, "age": 21601, "stale": 3600, "expire": 21600, "expect": "expired" },
  { "held": true, "attempted": true, "empty": true, "age": 10, "stale": 3600, "expire": 21600, "expect": "empty" },
  { "held": true, "attempted": true, "empty": true, "age": 4000, "stale": 3600, "expire": 21600, "expect": "stale" },
  { "held": true, "attempted": true, "empty": true, "age": 30000, "stale": 3600, "expire": 21600, "expect": "expired" },
  { "held": true, "attempted": true, "empty": false, "age": 10000000, "stale": null, "expire": null, "expect": "fresh" },
  { "held": true, "attempted": true, "empty": false, "age": 10000000, "stale": 5400, "expire": null, "expect": "stale" },
  { "held": true, "attempted": true, "empty": false, "age": 101, "stale": null, "expire": 100, "expect": "expired" },
  { "held": true, "attempted": true, "empty": false, "age": 691201, "stale": 691200, "expire": 2592000, "expect": "stale" }
] /* table:end */;

/** The demo cards of views::kit::DEMO: R1-PLAN § 5 column → data-state at render. */
export const CASES = {
  loading: "pending",
  fresh: "fresh",
  stale: "stale",
  error: "expired",
  empty: "empty",
  offline: "fresh",
};

/** Stale and expire limits of the demo (seconds). */
export const DEMO_LIMITS = { stale: 3600, expire: 21600 };

/** An /api/* envelope for a route fulfil. */
export function envelope(state, { age_s = null, text = {}, stale = DEMO_LIMITS.stale, expire = DEMO_LIMITS.expire } = {}) {
  return {
    state,
    as_of: null,
    age_s,
    checked_at: null,
    stale_after_s: stale,
    expire_after_s: expire,
    value: state === "fresh" || state === "stale" ? {} : null,
    text,
  };
}

/** The border box of a locator, rounded to 0.5 px. */
export async function box(locator) {
  const b = await locator.boundingBox();
  if (!b) throw new Error("no box");
  const r = (v) => Math.round(v * 2) / 2;
  return { width: r(b.width), height: r(b.height) };
}

/** Differences above 1 px between two boxes, as text ("" when equal ± 1 px). */
export function boxDiff(a, b) {
  const out = [];
  for (const k of ["width", "height"]) if (Math.abs(a[k] - b[k]) > 1) out.push(`${k} ${a[k]} vs ${b[k]}`);
  return out.join(", ");
}

/**
 * Like page.mjs guard(), for a private server (lib/seed.mjs): every request
 * not to `origin` is aborted and recorded (bar those of qdash's own frame
 * page, see ownFrame). Routes added later win, so a
 * spec routes a frame after this.
 */
export async function guardOrigin(page, origin) {
  const outside = [];
  await page.route(
    (url) => url.origin !== origin && url.protocol !== "data:" && url.protocol !== "blob:",
    (route) => {
      if (!ownFrame(route, origin)) outside.push(route.request().url());
      return route.abort("blockedbyclient");
    },
  );
  return outside;
}

/** Fills `{name}` placeholders, as core/dom.js fill(). */
export function fill(template, values) {
  return String(template).replace(/\{(\w+)\}/g, (m, k) => (k in values ? String(values[k]) : m));
}
