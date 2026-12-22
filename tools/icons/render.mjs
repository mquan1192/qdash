// Draws the head icons of web/static from the QN marks of web/icons, each at
// its own size, with the Chromium build that tests/browser's pinned
// @playwright/test uses: favicon.ico (16, 32, 48 px, transparent, the mark for
// light backgrounds), apple-touch-icon.png and the web app icons of
// manifest.webmanifest (opaque, the mark for dark backgrounds on the night
// canvas; the maskable one keeps the mark inside the safe circle of radius
// 40 %: at 384 px its farthest pixel, the Q's tail, lies 196 px from the
// centre, inside 204.8).
// Usage: node tools/icons/render.mjs "$PWD" <out dir>
import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";

const [root, out] = process.argv.slice(2);
const require = createRequire(path.join(root, "tests/browser/package.json"));
const { chromium } = require("@playwright/test");

const TILE = "#0f1a16";
const browser = await chromium.launch();
const page = await browser.newPage({ deviceScaleFactor: 1 });

/** The mark at `inner` px, centred on a `size` px square of colour `tile`. */
async function draw(name, size, inner, tile) {
  const svg = fs.readFileSync(path.join(root, "web/icons", `${name}.svg`)).toString("base64");
  await page.setViewportSize({ width: size, height: size });
  await page.setContent(
    `<body style="margin:0;height:100vh;display:grid;place-items:center;background:${tile}">` +
      `<img src="data:image/svg+xml;base64,${svg}" width="${inner}" height="${inner}">`,
  );
  await page.waitForFunction(() => document.images[0].complete);
  return page.screenshot({ omitBackground: tile === "transparent" });
}

for (const [file, size, inner] of [
  ["apple-touch-icon.png", 180, 132], // iOS rounds the corners
  ["icon-192.png", 192, 140],
  ["icon-512.png", 512, 376],
  ["icon-maskable-512.png", 512, 384],
]) {
  fs.writeFileSync(path.join(out, file), await draw("qn-mark-dark", size, inner, TILE));
}

// An .ico file: a header, one 16-byte entry per picture, then the PNGs.
const sizes = [16, 32, 48];
const pictures = [];
for (const size of sizes) pictures.push(await draw("qn-mark-light", size, size, "transparent"));
const head = Buffer.alloc(6 + 16 * sizes.length);
head.writeUInt16LE(1, 2); // an icon
head.writeUInt16LE(sizes.length, 4);
let offset = head.length;
sizes.forEach((size, i) => {
  const at = 6 + 16 * i;
  head.writeUInt8(size, at);
  head.writeUInt8(size, at + 1);
  head.writeUInt16LE(1, at + 4); // colour planes
  head.writeUInt16LE(32, at + 6); // bits per pixel
  head.writeUInt32LE(pictures[i].length, at + 8);
  head.writeUInt32LE(offset, at + 12);
  offset += pictures[i].length;
});
fs.writeFileSync(path.join(out, "favicon.ico"), Buffer.concat([head, ...pictures]));
await browser.close();
