// Playwright for qdash (R0-14, RQ-07 D4 and D8). One Chromium build, pinned by
// the @playwright/test version in package-lock.json.
// Functional specs: the test-hook build, two viewports (390 and 1440 px, and
// 360 px for the front door);
// each spec loops over `/`, `/en/` and both themes itself.
// QDASH_VITALS=1: only the `vitals` project (timings), on the release build,
// one worker, no retry (RQ-07 D4); run.sh runs it as a second pass.
// R2 projects (R2-PLAN § 2.6, § 4.3, § 6): `raster-phone` and
// `raster-desktop` run the GPU scenarios (gpu.spec.mjs) at the device scale
// forced on the command line (RQ-04 trap 1); `pwa` runs pwa.spec.mjs, the
// only spec with service workers allowed; QDASH_DEMO=1 runs only `demo`
// (the clips in demo/, workers allowed). Every other project blocks service
// workers, so timings and functional specs never meet one.

import { defineConfig } from "@playwright/test";

const CI = Boolean(process.env.CI);
const VITALS = process.env.QDASH_VITALS === "1";
const DEMO = process.env.QDASH_DEMO === "1";
// Specs that belong to one R2 project only.
const OWN = ["vitals.spec.mjs", "gpu.spec.mjs", "pwa.spec.mjs"];
const PHONE = { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true };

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
    serviceWorkers: "block",
  },
  projects: DEMO
    ? [
        {
          name: "demo",
          testDir: "demo",
          use: { ...PHONE, deviceScaleFactor: 2, serviceWorkers: "allow" },
        },
      ]
    : VITALS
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
          testIgnore: OWN,
          use: PHONE,
        },
        {
          name: "1440",
          testIgnore: OWN,
          use: { viewport: { width: 1440, height: 900 } },
        },
        {
          name: "raster-phone",
          testMatch: "gpu.spec.mjs",
          use: {
            ...PHONE,
            deviceScaleFactor: 3,
            launchOptions: { args: ["--force-device-scale-factor=3"] },
          },
        },
        {
          name: "raster-desktop",
          testMatch: "gpu.spec.mjs",
          use: {
            viewport: { width: 1440, height: 900 },
            deviceScaleFactor: 2,
            launchOptions: { args: ["--force-device-scale-factor=2"] },
          },
        },
        {
          name: "pwa",
          testMatch: "pwa.spec.mjs",
          use: { ...PHONE, serviceWorkers: "allow" },
        },
      ],
});
