// Renders the QN brand SVGs of web/icons to transparent 512 px PNGs with the
// Chromium build that tests/browser's pinned @playwright/test uses.
// Usage: node render.mjs <repo root> <out dir>
import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";

const [root, out] = process.argv.slice(2);
const require = createRequire(path.join(root, "tests/browser/package.json"));
const { chromium } = require("@playwright/test");

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 512, height: 512 }, deviceScaleFactor: 1 });
for (const name of ["qn-mark-light", "qn-mark-dark"]) {
  const svg = fs.readFileSync(path.join(root, "web/icons", `${name}.svg`), "utf8");
  const src = `data:image/svg+xml;base64,${Buffer.from(svg).toString("base64")}`;
  await page.setContent(`<html><body style="margin:0;background:transparent"><img src="${src}" width="512" height="512" style="display:block"></body></html>`);
  await page.waitForFunction(() => document.images[0].complete);
  await page.screenshot({ path: path.join(out, `${name}-512.png`), omitBackground: true });
}
await browser.close();
