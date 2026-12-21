// Renders web/static/og.png: the 1200 x 630 Open Graph image of qhome.cloud
// (the day scene of tools/art/day.py, the QN mark of web/icons and the
// name). Own art: nothing here is taken from another project.
// Run once, and again only when the day scene or the mark changes:
//
//   python3 -I tools/art/day.py --svg <tmp dir>
//   node tools/og/render.mjs "$PWD" <tmp dir>
//
// `render.mjs` takes the repository root as an absolute path (Node's
// `createRequire` refuses a relative one) and uses the Chromium of the
// pinned `@playwright/test` in `tests/browser`. Needs Pillow's `pngquant`-
// free path only: the PNG is written by Chromium and shrunk by
// `python3 -I tools/og/pack.py` (palette PNG, no dependency beyond Pillow).
import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";

const [root, tmp] = process.argv.slice(2);
const require = createRequire(path.join(root, "tests/browser/package.json"));
const { chromium } = require("@playwright/test");

const data = (file, type) =>
  `data:${type};base64,${fs.readFileSync(file).toString("base64")}`;
const city = data(path.join(tmp, "scene-day-city.svg"), "image/svg+xml");
const mark = data(path.join(root, "web/icons/qn-mark-light.svg"), "image/svg+xml");
const font = data(path.join(root, "web/fonts/be-vietnam-pro-qdash-var.woff2"), "font/woff2");

// The flat sky colour of css/scene.css above the scene band (day, mint).
const html = `<!doctype html><meta charset="utf-8"><style>
@font-face { font-family: BVP; src: url(${font}) format("woff2"); font-weight: 400 700; }
html, body { margin: 0; width: 1200px; height: 630px; overflow: hidden; }
body { position: relative; font-family: BVP, sans-serif;
  background: #c3e5d6; }
.city { position: absolute; left: 50%; bottom: 0; width: 1800px; height: 300px;
  margin-left: -900px; }
.brand { position: absolute; left: 0; right: 0; top: 78px; text-align: center; color: #12332b; }
.row { display: flex; align-items: center; justify-content: center; gap: 26px; }
.row img { width: 150px; height: 150px; display: block; }
.row b { font-size: 120px; line-height: 1; font-weight: 700; letter-spacing: -2px; }
.brand span { display: block; margin-top: 22px; font-size: 40px; font-weight: 500; color: #36594f; }
</style>
<img class="city" src="${city}" width="1800" height="300" alt="">
<div class="brand"><div class="row"><img src="${mark}" alt=""><b>QHome</b></div><span>Trang chủ của cả nhà</span></div>`;

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1 });
await page.setContent(html);
await page.waitForFunction(() => [...document.images].every((i) => i.complete));
await page.evaluate(() => document.fonts.ready);
await page.screenshot({ path: path.join(tmp, "og-raw.png") });
await browser.close();
