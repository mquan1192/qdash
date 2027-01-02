// Renders web/static/og.png: the 1200 x 630 Open Graph image of qhome.cloud
// (the day scene of `cargo xtask art` in its colours by day, the QHome mark
// of web/icons and the name). Own art: nothing here is taken from another
// project. Run once, and again only when the day scene or the mark changes:
//
//   node tools/og/render.mjs "$PWD" <tmp dir>      # writes <tmp dir>/og.png
//
// `render.mjs` takes the repository root as an absolute path (Node's
// `createRequire` refuses a relative one) and uses the Chromium of the
// pinned `@playwright/test` in `tests/browser`.
import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";

const [root, tmp] = process.argv.slice(2);
const require = createRequire(path.join(root, "tests/browser/package.json"));
const { chromium } = require("@playwright/test");

const data = (file, type) =>
  `data:${type};base64,${fs.readFileSync(file).toString("base64")}`;
const read = (file) => fs.readFileSync(path.join(root, file), "utf8");
const scene = read("web/templates/components/scene-day.html").replace(/\{#-.*?-#\}/s, "");
// the first `:root { … }` of each file holds the day's colours
const colours = ["scene-day", "scene"].map((f) => /^:root \{[^}]*\}/m.exec(read(`web/css/${f}.css`))[0]).join("\n");
const mark = data(path.join(root, "web/icons/qhome.svg"), "image/svg+xml");
const font = data(path.join(root, "web/fonts/be-vietnam-pro-qdash-var.woff2"), "font/woff2");

const html = `<!doctype html><meta charset="utf-8"><style>
${colours}
@font-face { font-family: BVP; src: url(${font}) format("woff2"); font-weight: 400 700; }
html, body { margin: 0; width: 1200px; height: 630px; overflow: hidden; }
body { position: relative; font-family: BVP, sans-serif;
  background: linear-gradient(180deg, var(--scene-sky-top), var(--scene-sky-mid) 40%, var(--scene-sky-low) 74%, var(--scene-sky-bot)); }
.scene__art { position: absolute; left: -300px; bottom: 0; width: 1800px; height: 350px; }
.sc-nt { display: none; }
.brand { position: absolute; left: 0; right: 0; top: 78px; text-align: center; color: #12332b; }
.row { display: flex; align-items: center; justify-content: center; gap: 26px; }
.row img { width: 150px; height: 150px; display: block; }
.row b { font-size: 120px; line-height: 1; font-weight: 700; letter-spacing: -2px; }
.brand span { display: block; margin-top: 22px; font-size: 40px; font-weight: 500; color: #36594f; }
</style>
${scene}
<div class="brand"><div class="row"><img src="${mark}" alt=""><b>QHome</b></div><span>Trang chủ của cả nhà</span></div>`;

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1 });
await page.setContent(html);
await page.waitForFunction(() => [...document.images].every((i) => i.complete));
await page.evaluate(() => document.fonts.ready);
await page.screenshot({ path: path.join(tmp, "og.png") });
await browser.close();
