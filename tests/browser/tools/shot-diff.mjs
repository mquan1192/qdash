// Screenshot diff: proves that a change meant to move no pixel moved none
// (R2-02 "page pixels unchanged", R2-PLAN § 3). Two steps, so the "before"
// pictures can come from a binary built at the base commit:
//
//   node tests/browser/tools/shot-diff.mjs shoot <qdash binary> <dir>
//       starts the binary as the functional run does (lib/server.mjs: test
//       hooks, mock upstream, fixed clock) and writes full-page screenshots
//       of `/` at 390 × 844 and 1440 × 900, light and dark, into <dir>
//   node tests/browser/tools/shot-diff.mjs diff <before dir> <after dir> [--max 0.1]
//       per screenshot: the share of pixels whose colour differs; exits 1
//       when a pair has another size or more than --max percent (default 0.1)
//
// The binary must be the test-hook build with embedded assets
// (`cargo xtask assets && cargo build -p qdash --features test-hooks`).
// The clock face is masked: the server clock runs, so its seconds differ
// between two runs. Everything else is compared as painted.

import fs from "node:fs";
import path from "node:path";

import { chromium } from "@playwright/test";

import { NOW } from "../lib/fixture.mjs";
import { decodePng } from "../lib/png.mjs";
import globalSetup from "../lib/server.mjs";

const VIEWS = [
  { name: "390", viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true },
  { name: "1440", viewport: { width: 1440, height: 900 } },
];
const THEMES = ["light", "dark"];

async function shoot(bin, dir) {
  delete process.env.QDASH_BASE_URL;
  process.env.QDASH_BIN = path.resolve(bin);
  process.env.QDASH_VITALS = "0";
  const teardown = await globalSetup();
  const base = process.env.QDASH_BASE_URL;
  fs.mkdirSync(dir, { recursive: true });
  const browser = await chromium.launch();
  try {
    for (const view of VIEWS) {
      for (const theme of THEMES) {
        const context = await browser.newContext({
          viewport: view.viewport,
          isMobile: Boolean(view.isMobile),
          hasTouch: Boolean(view.hasTouch),
          deviceScaleFactor: 1,
          locale: "vi-VN",
          timezoneId: "Asia/Ho_Chi_Minh",
          serviceWorkers: "block",
        });
        const page = await context.newPage();
        await page.addInitScript((t) => localStorage.setItem("qdash:theme", t), theme);
        await page.clock.setFixedTime(new Date(NOW));
        await page.goto(`${base}/`, { waitUntil: "load" });
        await page.waitForFunction(() => {
          const ready = (document.documentElement.dataset.qdReady || "").split(" ");
          return ["theme", "effects", "lang", "clock", "status"].every((id) => ready.includes(id));
        });
        await page.evaluate(() => document.fonts.ready);
        await page.waitForFunction(() =>
          document.getAnimations().every((a) => a.playState !== "running" && a.playState !== "pending"),
        );
        const file = path.join(dir, `${view.name}-${theme}-vi.png`);
        await page.screenshot({
          path: file,
          fullPage: true,
          animations: "disabled",
          mask: [page.locator('[data-qd="clock"]')],
        });
        console.log(file);
        await context.close();
      }
    }
  } finally {
    await browser.close();
    await teardown();
  }
}

function diff(before, after, max) {
  let failed = false;
  for (const name of fs.readdirSync(before).filter((n) => n.endsWith(".png")).sort()) {
    const a = decodePng(fs.readFileSync(path.join(before, name)));
    const bPath = path.join(after, name);
    if (!fs.existsSync(bPath)) {
      console.log(`${name}: missing in ${after}`);
      failed = true;
      continue;
    }
    const b = decodePng(fs.readFileSync(bPath));
    if (a.width !== b.width || a.height !== b.height) {
      console.log(`${name}: size ${a.width}×${a.height} → ${b.width}×${b.height}`);
      failed = true;
      continue;
    }
    let changed = 0;
    for (let i = 0; i < a.width * a.height; i++) {
      const j = i * 3;
      if (a.rgb[j] !== b.rgb[j] || a.rgb[j + 1] !== b.rgb[j + 1] || a.rgb[j + 2] !== b.rgb[j + 2]) changed++;
    }
    const share = (100 * changed) / (a.width * a.height);
    const over = share > max;
    failed ||= over;
    console.log(`${name}: ${a.width}×${a.height}, ${changed} pixels differ (${share.toFixed(4)} %)${over ? " > " + max + " %" : ""}`);
  }
  return failed ? 1 : 0;
}

const [command, x, y, ...rest] = process.argv.slice(2);
if (command === "shoot" && x && y) {
  await shoot(x, y);
} else if (command === "diff" && x && y) {
  const i = rest.indexOf("--max");
  process.exitCode = diff(x, y, i >= 0 ? Number(rest[i + 1]) : 0.1);
} else {
  console.error("usage: shot-diff.mjs shoot <qdash binary> <dir> | diff <before dir> <after dir> [--max 0.1]");
  process.exitCode = 2;
}
