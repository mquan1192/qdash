// Facts of tests/fixtures/qdash.toml and of the test server, shared by the
// runner and the specs.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";


/** The server's clock starts here (QDASH_TEST_NOW): 10:12 in Ho Chi Minh City, daytime. */
export const NOW = "2026-12-17T03:12:00Z";
/** A night instant for the Auto theme (22:40 local). */
export const NIGHT = "2026-12-17T15:40:00Z";

/** The health state each fixture app must show (the mock upstream decides). */
export const STATES = {
  astrology: "up",
  law: "slow",
  plans: "down",
  stocks: "unknown",
  photos: "up",
  music: "up",
};

export const PAGES = [
  { path: "/", lang: "vi" },
  { path: "/en/", lang: "en" },
];

export const THEMES = ["light", "dark"];

/** The limits of 06-BUDGETS, one file for xtask and the specs (RQ-07 D1). */
const LIMITS = JSON.parse(
  fs.readFileSync(path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../budgets.json"), "utf8"),
);
export const BUDGETS = LIMITS.budgets;
/** Limits that are not owner budgets: they stop silent growth (RQ-07). */
export const TRIPWIRES = LIMITS.tripwires;
/** How timings are taken: runs, phone and desktop profiles. */
export const METHOD = LIMITS.method;
