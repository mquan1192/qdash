// Glass per view (06-BUDGETS, RQ-07 D2): elements and their ::before,
// ::after and ::backdrop whose computed backdrop-filter is not none, that are
// rendered and intersect the viewport, at most 3, at the top, middle and
// bottom of the page and with every popover (the theme menu, the controls
// sheet, each about box) open.

import { expect, test } from "@playwright/test";

import { BUDGETS, PAGES, THEMES } from "../lib/fixture.mjs";
import { closePopovers, guard, label, nextFrames, open, openPopover, popoverIds, settle } from "../lib/page.mjs";

/** Runs in the page: the glass surfaces that intersect the viewport. */
function glassInView() {
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  const found = [];
  const name = (el) =>
    `${el.tagName.toLowerCase()}${el.id ? `#${el.id}` : ""}${el.classList.length ? `.${Array.from(el.classList).join(".")}` : ""}`;
  for (const el of document.querySelectorAll("*")) {
    const own = getComputedStyle(el);
    if (own.display === "none") continue;
    for (const pseudo of [null, "::before", "::after", "::backdrop"]) {
      const cs = pseudo ? getComputedStyle(el, pseudo) : own;
      const filter = cs.backdropFilter || cs.webkitBackdropFilter || "none";
      if (filter === "none") continue;
      if (pseudo === "::backdrop") {
        if (!el.matches(":popover-open, dialog[open]")) continue;
        found.push(`${name(el)}::backdrop`);
        continue;
      }
      if (pseudo && (cs.content === "none" || cs.content === "normal" || cs.display === "none")) continue;
      if (cs.visibility === "hidden" || Number(cs.opacity) === 0) continue;
      if (!el.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
      const r = el.getBoundingClientRect();
      if (r.width < 1 || r.height < 1) continue;
      if (r.bottom <= 0 || r.top >= vh || r.right <= 0 || r.left >= vw) continue;
      found.push(`${name(el)}${pseudo || ""}`);
    }
  }
  return found;
}

async function count(page, where) {
  await nextFrames(page);
  const found = await page.evaluate(glassInView);
  expect(found.length, `glass surfaces at ${where}: ${found.join(", ")}`).toBeLessThanOrEqual(BUDGETS.glass_per_view);
  return found;
}

for (const p of PAGES) {
  for (const theme of THEMES) {
    test(`glass ${label(p, theme)}`, async ({ page }, testInfo) => {
      await guard(page);
      await open(page, p.path, { theme });
      await settle(page);
      const seen = [];
      const height = await page.evaluate(() => document.documentElement.scrollHeight - window.innerHeight);
      for (const [where, y] of [
        ["top", 0],
        ["middle", Math.round(height / 2)],
        ["bottom", height],
      ]) {
        await page.evaluate((y) => window.scrollTo(0, y), y);
        seen.push(`${where}: ${(await count(page, where)).length}`);
      }
      await page.evaluate(() => window.scrollTo(0, 0));
      for (const id of await popoverIds(page)) {
        if (!(await openPopover(page, id))) continue;
        seen.push(`#${id}: ${(await count(page, `#${id} open`)).length}`);
        await closePopovers(page);
      }
      testInfo.annotations.push({ type: "glass", description: seen.join("; ") });
    });
  }
}
