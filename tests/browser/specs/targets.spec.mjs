// Small targets (R2-17; R1-1 m6): every interactive target on the page and in
// every popover, at 390 and 1440 px, in both languages, has a hit area of at
// least 40 × 40 CSS px, or is listed in JUSTIFIED below with its reason. The
// hit area is what a pointer finds, not the box: the spec walks outward from
// the centre of each target with elementFromPoint, so a padding or a
// pseudo-element that extends the area counts, and a neighbour that covers
// part of it (a tile link under a source link, R1-1 m6) shrinks it. A target
// that is covered at its centre has no hit area at all. The list of failures
// is printed in full; a JUSTIFIED entry that matches nothing fails too, so the
// list cannot go stale. Words never come from this file except the
// accessible names it prints.

import { expect, test } from "@playwright/test";

import { PAGES } from "../lib/fixture.mjs";
import { nextFrames, open, paneOpen, popoverIds, settle } from "../lib/page.mjs";
import { startQdash } from "../lib/seed.mjs";
import { guardOrigin } from "../lib/states.mjs";

/**
 * The floor: 40 px in both directions (R2-PLAN § 3.1; WCAG 2.5.8 asks 24).
 * The probe walks in whole pixels from a rounded centre, so one pixel of
 * measuring error is allowed (a 40 px target may read 39).
 */
const MIN = 40;

/**
 * Targets that stay under the floor, each with the reason. `match` is tested
 * against `tag.class "accessible name"`; `project` limits it to one viewport.
 * Add a line only with a reason a reviewer can check; the owner's rule is
 * that the list stays empty unless the size is part of the design.
 */
const JUSTIFIED = [
  // Example (kept as a template, does not match anything on purpose):
  // { match: /^a\.some-class /, project: "1440", why: "inline link inside a sentence (WCAG 2.5.8 inline exception)" },
  // WCAG 2.5.8 asks for 24 px; css/news.css gives 44 px where the pointer is a finger
  { match: /^a\.news__a\.tnews__a /, project: "1440", why: "“Tin mới” on the overview: a row 34 px high and over 400 px wide, for a mouse; taller rows push the scene off a 900 px window" },
];

const SELECTOR = 'a[href], button:not([disabled]), summary, input:not([disabled]):not([type="hidden"]), select, textarea, [role="button"], [role="link"], [role="menuitem"], [role="option"], [tabindex]:not([tabindex="-1"])';

/** Scrolls through the page so every lazy feature has started and shown its controls. */
async function loadAll(page) {
  const h = await page.evaluate(() => document.documentElement.scrollHeight);
  for (let y = 0; y < h; y += 600) {
    await page.evaluate((y) => window.scrollTo(0, y), y);
    await nextFrames(page);
  }
  await page.waitForFunction(() => {
    const ready = (document.documentElement.dataset.qdReady || "").split(" ");
    return [...document.querySelectorAll("[data-qd]")]
      .map((el) => el.dataset.qd)
      .every((id) => id === "controls" || id === "palette" || ready.includes(id));
  });
  await page.evaluate(() => window.scrollTo(0, 0));
  await settle(page);
}

/**
 * Runs in the page: the hit area of every rendered target under `root`.
 * Returns how many it measured and `{ label, w, h }` for those under the floor.
 */
function measure({ root, min, selector }) {
  const scope = root ? document.getElementById(root) : document;
  const out = [];
  let scanned = 0;
  const seen = new Set();
  const hit = (x, y, el) => {
    const top = document.elementFromPoint(x, y);
    return Boolean(top) && (top === el || el.contains(top));
  };
  // how far the hit area reaches from (x, y) along one axis, up to 80 px each way
  const reach = (el, x, y, dx, dy) => {
    let n = 0;
    while (n < 80 && hit(x + dx * (n + 1), y + dy * (n + 1), el)) n += 1;
    return n;
  };
  for (const el of scope.querySelectorAll(selector)) {
    if (!el.checkVisibility({ visibilityProperty: true })) continue;
    if (el.closest("[inert]") || (el.closest("[popover]") && !root && !el.closest("[popover]").matches(":popover-open"))) continue;
    const rects = [...el.getClientRects()].filter((r) => r.width > 0 && r.height > 0);
    if (!rects.length) continue;
    // the skip link and other off-screen controls are not targets until focused
    if (rects[0].right < 0 || rects[0].bottom < 0 && !root) continue;
    scanned += 1;
    seen.add(el.classList[0] || el.tagName.toLowerCase());
    el.scrollIntoView({ block: "center", inline: "center", behavior: "instant" });
    const r = rects.map((_, i) => el.getClientRects()[i]).find((q) => q && q.width > 0) || rects[0];
    const x = Math.round(r.left + r.width / 2);
    const y = Math.round(r.top + r.height / 2);
    let w = 0;
    let h = 0;
    if (x >= 0 && y >= 0 && x < innerWidth && y < innerHeight && hit(x, y, el)) {
      w = 1 + reach(el, x, y, -1, 0) + reach(el, x, y, 1, 0);
      h = 1 + reach(el, x, y, 0, -1) + reach(el, x, y, 0, 1);
    }
    // a wide or tall target is measured to its own box beyond the 80 px probe
    w = Math.max(w, w >= 161 ? Math.round(r.width) : 0);
    h = Math.max(h, h >= 161 ? Math.round(r.height) : 0);
    if (w < min - 1 || h < min - 1) {
      const name = (el.getAttribute("aria-label") || el.textContent || "").replace(/\s+/g, " ").trim().slice(0, 40);
      out.push({ label: `${el.tagName.toLowerCase()}.${typeof el.className === "string" ? el.className.trim().split(/\s+/).join(".") : ""} "${name}"`, w, h });
    }
  }
  return { scanned, seen: [...seen], out };
}

// seeded, fresh data (news, prices, weather, Đu đỉnh): the lists have links
let server;
test.beforeAll(async () => {
  server = await startQdash({ seed: "fresh" });
});
test.afterAll(async () => {
  await server?.stop();
});

for (const p of PAGES) {
  test(`targets: every target is at least ${MIN} px in both directions (${p.lang})`, async ({ page }, testInfo) => {
    test.setTimeout(180_000);
    const project = testInfo.project.name;
    await guardOrigin(page, new URL(server.base).origin);
    await open(page, new URL(p.path, server.base).href, { theme: "light" });
    await settle(page);
    await loadAll(page);
    // snap would move the page under the probe
    await page.evaluate(() => {
      document.documentElement.style.scrollSnapType = "none";
      document.documentElement.style.scrollBehavior = "auto";
    });

    const first = await page.evaluate(measure, { root: null, min: MIN, selector: SELECTOR });
    const found = first.out;
    let scanned = first.scanned;
    const seen = new Set(first.seen);
    for (const id of await popoverIds(page)) {
      await page.evaluate((id) => document.getElementById(id).showPopover(), id);
      await nextFrames(page);
      // the pane has grown to its size (css/motion.css)
      await paneOpen(page);
      const second = await page.evaluate(measure, { root: id, min: MIN, selector: SELECTOR });
      scanned += second.scanned;
      second.seen.forEach((c) => seen.add(c));
      found.push(...second.out.map((f) => ({ ...f, label: `${f.label} in #${id}` })));
      await page.evaluate((id) => document.getElementById(id).hidePopover(), id);
    }

    // the walk must really see the page: tiles, tools, toggles, controls, popover links
    expect(scanned, "targets scanned").toBeGreaterThan(60);
    // the group toggles are under 1000 px only (owner, 30/12/2026)
    for (const cls of ["tile__link", "sc__a", ...(project === "1440" ? [] : ["group__toggle"]), "about", "lnk", "news__a", "cal__btn", "pop__app"]) {
      expect(seen.has(cls), `the walk met a .${cls}`).toBe(true);
    }
    const justified = JUSTIFIED.filter((j) => !j.project || j.project === project);
    const used = new Set();
    const open_ = found.filter((f) => {
      const j = justified.find((j) => j.match.test(f.label));
      if (j) used.add(j);
      return !j;
    });
    const stale = justified.filter((j) => !used.has(j)).map((j) => String(j.match));
    const lines = open_.map((f) => `${f.w}×${f.h}  ${f.label}`);
    expect(lines, `targets under ${MIN} px (${project}, ${p.lang}); fix the hit area or justify each in JUSTIFIED`).toEqual([]);
    expect(stale, "JUSTIFIED entries that match no target").toEqual([]);
  });
}
