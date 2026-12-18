// Playwright for qdash (R0-14, RQ-07 D4 and D8). One Chromium build, pinned by
// the @playwright/test version in package-lock.json.
// Functional specs: the test-hook build, two viewports (390 and 1440 px, and
// 360 px for the front door);
// each spec loops over `/`, `/en/` and both themes itself.
// QDASH_VITALS=1: only the `vitals` project (timings), on the release build,
// one worker, no retry (RQ-07 D4); run.sh runs it as a second pass.

import { defineConfig } from "@playwright/test";

const CI = Boolean(process.env.CI);
const VITALS = process.env.QDASH_VITALS === "1";

export default defineConfig({
  testDir: "specs",
  outputDir: "test-results",
  globalSetup: "./lib/server.mjs",
  fullyParallel: true,
  workers: VITALS ? 1 : CI ? 2 : 3,
  retries: CI && !VITALS ? 1 : 0,
  timeout: VITALS ? 600_000 : 90_000,
  expect: { timeout: 10_000 },
  forbidOnly: CI,
  reporter: CI ? [["list"], ["github"], ["html", { open: "never", outputFolder: "playwright-report" }]] : [["list"]],
  use: {
    // A failure keeps a screenshot (in test-results/, ignored by git) and,
    // on the CI retry, a trace.
    screenshot: "only-on-failure",
    trace: "on-first-retry",
    deviceScaleFactor: 1,
    actionTimeout: 10_000,
    navigationTimeout: 15_000,
    locale: "vi-VN",
    timezoneId: "Asia/Ho_Chi_Minh",
  },
  projects: VITALS
    ? [{ name: "vitals", testMatch: "vitals.spec.mjs" }]
    : [
        // 360 px, the common Android width: the front-door spec only (R0-1 m6)
        {
          name: "360",
          testMatch: "door.spec.mjs",
          use: { viewport: { width: 360, height: 780 }, isMobile: true, hasTouch: true },
        },
        {
          name: "390",
          testIgnore: "vitals.spec.mjs",
          use: { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true },
        },
        {
          name: "1440",
          testIgnore: "vitals.spec.mjs",
          use: { viewport: { width: 1440, height: 900 } },
        },
      ],
});
