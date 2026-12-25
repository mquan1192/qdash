// One icon plate (owner, 21/12/2026, T-105): the Shortcut plates, named
// tiles and icon-only tools alike, are the plates of the apps' tiles (same
// background, ring, shadow, radius ratio), light and dark; and every mark
// that Shortcut can show keeps at least 3:1 against that plate (a
// non-text graphic). The page shows few marks, so a probe row is built from
// the real icon files under web/icons, with the classes the server gives
// them (icons.rs: invert-dark, wordmark), and measured from pixels: each
// plate is shot with the mark hidden (the plate alone) and shown; a pixel
// the mark changed is an ink pixel, and its luminance is compared with the
// plate's luminance at that pixel.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { expect, test } from "@playwright/test";

import { ratio } from "../lib/contrast.mjs";
import { THEMES } from "../lib/fixture.mjs";
import { decodePng } from "../lib/png.mjs";
import { guard, open, settle } from "../lib/page.mjs";

test.use({ bypassCSP: true });

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");
const ICONS = path.join(ROOT, "web/icons");
const RS = fs.readFileSync(path.join(ROOT, "crates/qdash/src/views/icons.rs"), "utf8");
const list = (name) => RS.match(new RegExp(`const ${name}: &\\[&str\\] = &\\[([^\\]]*)\\]`))[1].match(/"([^"]+)"/g).map((s) => s.slice(1, -1));
const INVERT = list("INVERT_IN_DARK");
const WORDMARK = list("WORDMARK");
const LIFT = list("LIFT_IN_DARK");
const TUNE = list("TUNE");
// the same classes as icons::class
const klass = (n) =>
  INVERT.includes(n) ? "invert-dark" : WORDMARK.includes(n) ? (LIFT.includes(n) ? "wordmark lift-dark" : TUNE.includes(n) ? "wordmark tune" : "wordmark") : TUNE.includes(n) ? "tune" : "";

// every mark the Shortcut band can carry: AI, brokers and the tool links
const MARKS = [
  "openai", "claude-ai", "google-gemini", "grok", "microsoft-copilot", "perplexity",
  "vpbs", "vcbs", "vps",
  "gmail", "google-drive", "google-maps", "google-news", "google-translate", "github",
].map((name) => {
  const file = [`${name}.svg`, `bookmarks/${name}.svg`].map((f) => path.join(ICONS, f)).find((f) => fs.existsSync(f));
  return { name, url: `data:image/svg+xml;base64,${fs.readFileSync(file).toString("base64")}`, cls: klass(name) };
});

for (const theme of THEMES) {
  test(`shortcut plates match the app plates, marks keep 3:1 (${theme})`, async ({ page }) => {
    await guard(page);
    // the plates are drawn under 1000 px; from there the logos stand bare
    // on their cards (owner, 25/12/2026, css/desk.css)
    await page.setViewportSize({ width: 390, height: 844 });
    await open(page, "/", { theme });
    await settle(page);

    // same plate: the first app tile's icon against a probe of each kind
    const probe = await page.evaluate((marks) => {
      const box = document.createElement("div");
      box.id = "plate-probe";
      box.className = "sc";
      box.style.cssText = "position:absolute;left:8px;top:8px;z-index:99;display:flex;flex-wrap:wrap;gap:8px;width:calc(100vw - 16px);max-width:820px;background:transparent";
      let i = 0;
      for (const m of marks) {
        const named = document.createElement("span");
        named.className = "tile__icon";
        named.dataset.mark = m.name;
        named.dataset.kind = "named";
        named.innerHTML = `<img class="${m.cls}" src="${m.url}" width="32" height="32" alt="">`;
        if (m.cls.startsWith("wordmark")) {
          box.append(named);
          continue;
        }
        const tool = document.createElement("span");
        tool.className = "sc__a";
        tool.dataset.mark = m.name;
        tool.dataset.kind = "tool";
        tool.innerHTML = `<img class="${m.cls}" src="${m.url}" width="22" height="22" alt="">`;
        box.append(named, tool);
        i++;
      }
      document.body.append(box);
      const cs = (el) => {
        const s = getComputedStyle(el);
        return { bg: s.backgroundImage, shadow: s.boxShadow, radius: s.borderTopLeftRadius.endsWith("%") ? parseFloat(s.borderTopLeftRadius) / 100 : parseFloat(s.borderTopLeftRadius) / el.getBoundingClientRect().width };
      };
      const app = document.querySelector(".door .tile__icon");
      return {
        app: cs(app),
        named: cs(box.querySelector('[data-kind="named"]')),
        tool: cs(box.querySelector('[data-kind="tool"]')),
        sc: [...document.querySelectorAll("#shortcuts .tile__icon, #shortcuts .sc__a")].map(cs),
      };
    }, MARKS);
    for (const p of [probe.named, probe.tool, ...probe.sc]) {
      expect(p.bg, "plate background").toBe(probe.app.bg);
      expect(p.shadow, "plate ring and shadow").toBe(probe.app.shadow);
      expect(p.radius, "plate radius ratio").toBeCloseTo(0.28, 2);
    }
    expect(probe.sc.length, "Shortcut plates on the page").toBeGreaterThan(2);

    await page.evaluate(() => Promise.all([...document.querySelectorAll("#plate-probe img")].map((i) => i.decode().catch(() => {}))));
    if (process.env.QDASH_PLATE_SHOT) await page.locator("#plate-probe").screenshot({ path: `${process.env.QDASH_PLATE_SHOT}-${theme}.png` });
    const rows = [];
    for (const kind of ["named", "tool"]) {
      for (const m of MARKS) {
        // the brokers' wordmarks are named tiles only
        if (kind === "tool" && m.cls.startsWith("wordmark")) continue;
        const plate = page.locator(`#plate-probe [data-kind="${kind}"][data-mark="${m.name}"]`);
        const img = plate.locator("img");
        await img.evaluate((e) => (e.style.visibility = "hidden"));
        const bare = decodePng(await plate.screenshot({ animations: "disabled" }));
        await img.evaluate((e) => (e.style.visibility = ""));
        const full = decodePng(await plate.screenshot({ animations: "disabled" }));
        // the plate's own corners are outside its rounded edge: leave them out
        const ratios = [];
        const w = full.width;
        for (let y = 0; y < full.height; y++) {
          for (let x = 0; x < w; x++) {
            const o = (y * w + x) * 3;
            const d = Math.max(Math.abs(full.rgb[o] - bare.rgb[o]), Math.abs(full.rgb[o + 1] - bare.rgb[o + 1]), Math.abs(full.rgb[o + 2] - bare.rgb[o + 2]));
            if (d < 48) continue;
            ratios.push(ratio([full.rgb[o], full.rgb[o + 1], full.rgb[o + 2]], [bare.rgb[o], bare.rgb[o + 1], bare.rgb[o + 2]]));
          }
        }
        ratios.sort((a, b) => a - b);
        const n = ratios.length;
        rows.push({
          name: `${m.name}/${kind}`,
          ink: n,
          median: ratios[n >> 1] ?? 0,
          core: ratios[Math.floor(n * 0.75)] ?? 0,
          share: n ? ratios.filter((r) => r >= 3).length / n : 0,
        });
      }
    }
    if (process.env.QDASH_PLATE_REPORT) {
      for (const r of rows) console.log(`${theme} ${r.name.padEnd(28)} ink ${String(r.ink).padStart(5)} median ${r.median.toFixed(2)} core ${r.core.toFixed(2)} share>=3 ${(r.share * 100).toFixed(0)}%`);
    }
    // a mark that is not there is a broken probe, not a pass
    for (const r of rows) expect(r.ink, `${r.name} drew no pixels`).toBeGreaterThan(40);
    // The ink is the pixels the mark changed, edges included, so a thin
    // stroke has many blended pixels: the gate is the 75th percentile
    // (the solid ink), and the median must still not sink (2:1).
    expect(rows.filter((r) => r.core < 3 || r.median < 2).map((r) => `${r.name} core ${r.core.toFixed(2)} median ${r.median.toFixed(2)}`), `${theme}: marks under 3:1`).toEqual([]);
  });
}
