// The states R2 added to the page, one list for the suites of R2-19 (axe,
// keyboard, csp, glass, motion, states): each spec walks the same list, so a
// state is covered by every suite or by none, and a new state is one more
// entry here.
//
//   today        the overview at rest: the Today glass card with the mascot
//                and the moon (owner, 20/12/2026)
//   calendar     page 2 with its section band
//   markets      page 3: the two-column markets page and its band
//   news         page 4 with its band
//   palette      the search dialog open and typed in: a solid, flat tint
//   roll         a number rolling into its new value (paused mid-roll)
//   hello        the mascot's tooltip, opened from the keyboard
//   tet, trung-thu, noel
//                an occasion day through the test clock: decoration, outfit,
//                greeting, the effect mid-play
//
// Servers: `startServers()` starts one qdash per instant these need (the
// example config with the seeded data, as the contract spec has it), and
// `openState()` opens a page on one of them in a language and a theme and
// brings it to the state. The words the page shows are never typed here.

import fs from "node:fs";
import os from "node:os";
import path from "node:path";

import { NOW } from "./fixture.mjs";
import { nextFrames, settle } from "./page.mjs";
import { ROOT, startQdash } from "./seed.mjs";
import { guardOrigin } from "./states.mjs";

export const EXAMPLE = "config/example/qdash.toml";

/** The instants of the servers: an ordinary day, and one occasion day each (10:12 or 20:12 in Ho Chi Minh City). */
export const DAYS = {
  plain: NOW,
  tet: "2027-02-06T03:12:00Z",
  "trung-thu": "2027-09-15T13:12:00Z",
  noel: "2026-12-24T13:12:00Z",
};

/** The fixed occasion of each occasion server (config/example/qdash.toml). */
export const OCCASIONS = {
  // every example occasion has a greeting; only Tết's is waited for here
  // (the state opens the bubble; it stays open until closed, features/mascot.js)
  tet: { occasion: "tet", fx: "mai", deco: "tet", outfit: "tet", theme: "light", greeting: true },
  "trung-thu": { occasion: "trung-thu", fx: "lantern", deco: "trung-thu", outfit: "trung-thu", theme: "dark", greeting: false },
  noel: { occasion: "noel", fx: "snow", deco: "noel", outfit: "noel", theme: "dark", greeting: false, lasts: true },
};

export const ready = (page, ...ids) =>
  page.waitForFunction(
    (ids) => {
      const have = (document.documentElement.dataset.qdReady || "").split(" ");
      return ids.every((id) => have.includes(id));
    },
    ids,
    { timeout: 15_000, polling: 100 },
  );

export const pageIn = (page, id) =>
  page.evaluate((id) => document.getElementById(id).scrollIntoView({ block: "start", behavior: "instant" }), id).then(async () => {
    await page.waitForFunction((id) => document.documentElement.dataset.page === id, id, { timeout: 5000 });
    await nextFrames(page, 3);
  });

/**
 * A new USD value comes in and its digits roll (core/roll.js, 3 s after
 * load); returns when the digits are mid-roll and held there. Returns the
 * old and the new text and the selector of the value.
 */
export async function rollIn(page) {
  // the prices poller is in by then
  await ready(page, "prices", "offline");
  // core/dom.js fetches the roll 3 s after it started itself, which is late on a
  // slow machine; a value that comes in before that changes without a roll. An
  // observer sees the file: a page with a set clock has no performance entries
  await page.evaluate(
    () =>
      new Promise((resolve, reject) => {
        const watch = new PerformanceObserver((list) => {
          const file = list.getEntries().find((e) => /\/js\/core\/roll\.[^/]*js$/.test(e.name));
          if (!file) return;
          watch.disconnect();
          import(file.name).then(() => resolve(), reject);
        });
        watch.observe({ type: "resource", buffered: true });
        setTimeout(() => reject(new Error("core/roll.js did not load in 15 s")), 15_000);
      }),
  );
  const strip = '.pstrip__i[data-k="usd"] [data-qd-text="strip"]';
  const real = await page.evaluate(async () => (await fetch("/api/markets?lang=vi")).json());
  const next = structuredClone(real);
  const before = real.usd.text.strip;
  const after = before.replace(/(\d)(\d)(\D*)$/, (m, a, b, rest) => `${(Number(a) + 3) % 10}${(Number(b) + 7) % 10}${rest}`);
  next.usd.text = { ...next.usd.text, strip: after };
  await page.route("**/api/markets*", (route) => route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(next) }));
  await page.evaluate(() => window.dispatchEvent(new Event("online")));
  await page.waitForFunction((sel) => Boolean(document.querySelector(`${sel} .roll`)), strip, { timeout: 5000 });
  // hold it mid-roll: the digits are where a measurement can see them
  await page.evaluate((sel) => document.querySelector(sel).getAnimations({ subtree: true }).forEach((a) => a.pause()), strip);
  return { before, after, strip };
}

/** A copy of the fresh seed whose weather is fresh rain at `at` (an ISO instant); the seed name for startQdash. */
export function rainSeed(at) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "qdash-rain-"));
  fs.cpSync(path.join(ROOT, "tests/fixtures/seed/fresh"), dir, { recursive: true });
  const file = path.join(dir, "cache/weather.json");
  const w = JSON.parse(fs.readFileSync(file, "utf8"));
  const t = Date.parse(at);
  w.as_of = new Date(t - 5 * 60_000).toISOString();
  w.saved_at = new Date(t - 2 * 60_000).toISOString();
  w.value.weather.observed_at = new Date(t - 15 * 60_000).toISOString();
  Object.assign(w.value.weather.now, { code: 61, sky: "rain" });
  fs.writeFileSync(file, JSON.stringify(w));
  // startQdash takes a folder under tests/fixtures/seed/
  return path.relative(path.join(ROOT, "tests/fixtures/seed"), dir);
}

/**
 * The states: `server` is the key of DAYS, `hint` says whether the stored
 * "hello seen" mark is set (the hello bubble needs it unset, an occasion's
 * greeting needs it set), `enter` brings the page to the state and returns
 * when it holds still enough to be measured.
 */
export const R2_STATES = [
  {
    id: "today",
    server: "plain",
    hint: true,
    async enter(page) {
      await page.evaluate(() => window.scrollTo(0, 0));
      await page.locator(".today").waitFor({ state: "visible" });
    },
  },
  { id: "calendar", server: "plain", hint: true, enter: (page) => pageIn(page, "calendar") },
  { id: "markets", server: "plain", hint: true, enter: (page) => pageIn(page, "markets") },
  { id: "news", server: "plain", hint: true, enter: (page) => pageIn(page, "news") },
  {
    id: "palette",
    server: "plain",
    hint: true,
    async enter(page) {
      await page.locator('[popovertarget="qd-search"]').filter({ visible: true }).first().click();
      await page.waitForFunction(() => document.getElementById("qd-search").matches(":popover-open"));
      await ready(page, "palette");
      await page.locator("#qd-search input[type=search]").pressSequentially("t");
      await page.locator('#qd-pal [role="option"]').first().waitFor();
      await nextFrames(page, 3);
    },
  },
  {
    id: "roll",
    server: "plain",
    hint: true,
    enter: (page) => rollIn(page),
  },
  {
    id: "hello",
    server: "plain",
    hint: true,
    async enter(page) {
      // the mascot's tooltip opens on a tap (owner, 20/12/2026)
      await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("mascot"));
      await page.locator(".mascot").focus();
      await page.keyboard.press("Enter");
      await page.locator(".mhint").waitFor({ state: "visible" });
      await page.waitForFunction(() => document.querySelector(".mascot").getAnimations().length === 0 && document.querySelector(".mhint").getAnimations().length === 0);
    },
  },
  ...Object.entries(OCCASIONS).map(([key, o]) => ({
    id: key,
    server: key,
    hint: true,
    theme: o.theme,
    // the Christmas snow falls on (effect_lasts); the others end in 3 s
    lasts: Boolean(o.lasts),
    // the browser keeps its real clock: with the clock fixed at the day,
    // the page (rendered now) would be an "old" one, and an old page plays
    // no effect and says no greeting (features/occasion.js, mascot.js)
    fixed: false,
    async enter(page) {
      if (o.greeting) {
        // the mascot speaks only when tapped (owner, 22/12/2026)
        await page.waitForFunction(() => (document.documentElement.dataset.qdReady || "").includes("mascot"));
        // el.click() opens the bubble without moving where Tab starts, so a
        // Tab cycle of this state still starts from the top of the page
        await page.locator(".mascot").evaluate((el) => el.click());
        await page.locator(".mhint__greet").waitFor({ state: "visible" });
      }
      // the effect is mid-play for about three seconds, once a day
      await page.waitForFunction(() => document.querySelector(".scene__fx")?.childElementCount > 0, null, { timeout: 8000 });
    },
  })),
];

/** One qdash per instant the states need; stop them with `stopServers`. */
export async function startServers(keys = Object.keys(DAYS)) {
  const out = {};
  await Promise.all(keys.map(async (k) => (out[k] = await startQdash({ seed: "fresh", configFile: EXAMPLE, now: DAYS[k] }))));
  return out;
}

export async function stopServers(servers) {
  await Promise.all(Object.values(servers ?? {}).map((s) => s.stop().catch(() => {})));
}

/**
 * Opens `/` (or `/en/`) of the state's server with the theme and the stored
 * marks the state wants, and brings the page to the state. `theme` wins over
 * the state's own; `fixed` keeps the browser clock at the server's instant
 * (the default for an ordinary day). `effects` ("off") stores the effects
 * switch; `enter: false` stops at the loaded page (a mode where the state's
 * own motion does not exist).
 */
export async function openState(page, servers, state, { lang = "vi", theme = state.theme ?? "light", fixed = state.fixed ?? true, effects = null, enter = true } = {}) {
  const q = servers[state.server];
  const origin = new URL(q.base).origin;
  const outside = await guardOrigin(page, origin);
  await page.addInitScript(
    ({ theme, hint, effects }) => {
      // the script runs in every frame, and a sandboxed embed has no storage
      if (window !== window.top) return;
      localStorage.setItem("qdash:theme", theme);
      if (hint) localStorage.setItem("qdash:hint", "seen");
      if (effects) localStorage.setItem("qdash:effects", effects);
    },
    { theme, hint: state.hint, effects },
  );
  if (fixed) await page.clock.setFixedTime(new Date(DAYS[state.server]));
  // A real clock still has to show the server's time of day, or the sky (and
  // the contrast axe reads) depends on when the suite runs. Date.now() goes
  // back, never forward, so the page never counts as an old one.
  else
    await page.addInitScript((at) => {
      const real = Date.now.bind(Date);
      const back = (((real() - at) % 86_400_000) + 86_400_000) % 86_400_000;
      Date.now = () => real() - back;
    }, Date.parse(DAYS[state.server]));
  await page.goto(new URL(lang === "vi" ? "/" : "/en/", q.base).href, { waitUntil: "load" });
  await settle(page);
  if (enter) await state.enter(page);
  return { q, outside };
}
