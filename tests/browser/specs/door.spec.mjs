// The apps card on every width (R0-1 M1, m5, m6; layout v3, owner
// 18/12/2026): a touch screen reaches each app's description and status
// word through the card's about box (one row per app, each opening that
// app's own about box); an app that is down or slow carries a badge on its
// icon and says so in its accessible name, the others carry none; no tile
// name is cut.

import { expect, test } from "@playwright/test";

import { PAGES, STATES, THEMES } from "../lib/fixture.mjs";
import { guard, island, label, open, openPopover, settle, shot } from "../lib/page.mjs";

for (const p of PAGES) {
  for (const theme of THEMES) {
    test(`door about box lists every app ${label(p, theme)}`, async ({ page }, testInfo) => {
      await guard(page);
      await open(page, p.path, { theme });
      await settle(page);
      const strings = (await island(page)).status;

      // the card's one small "i" (top right) is visible and a 44 px target on a phone
      const button = page.locator('#apps .about--corner[popovertarget="about-door"]');
      await expect(button).toBeVisible();
      if (testInfo.project.name !== "1440") {
        const box = await button.boundingBox();
        expect(Math.min(box.width, box.height), "door about button size").toBeGreaterThanOrEqual(44);
      }
      expect(await openPopover(page, "about-door")).toBe(true);
      const rows = page.locator("#about-door [data-svc]");
      await expect(rows).toHaveCount(Object.keys(STATES).length);
      for (const [id, state] of Object.entries(STATES)) {
        const row = page.locator(`#about-door [data-svc="${id}"]`);
        await expect(row).toHaveAttribute("data-state", state);
        await expect(row.locator('[data-qd-text="state"]')).toHaveText(strings.state[state]);
        const name = (await page.locator(`#apps .tile[data-svc="${id}"] .tile__name`).textContent()).trim();
        await expect(row.locator("b")).toHaveText(name);
      }
      await shot(page, `door-about-${testInfo.project.name}-${p.lang}-${theme}`);

      // a row opens the app's own about box on top (description, status, link)
      await page.locator('#about-door [popovertarget="about-law"]').click();
      await page.waitForFunction(() => document.getElementById("about-law").matches(":popover-open"));
      const law = page.locator("#about-law");
      await expect(law.locator(".pop__sub")).toBeVisible();
      await expect(law.locator(".pop__st")).toHaveAttribute("data-state", "slow");
      await expect(law.locator('[data-qd-text="detail"]')).toContainText(strings.state.slow);
      expect(
        await page.evaluate(() => document.getElementById("about-door").matches(":popover-open")),
        "the door's about box stays open under the app's",
      ).toBe(true);
      await shot(page, `door-about-law-${testInfo.project.name}-${p.lang}-${theme}`);
    });
  }

  test(`down and slow apps carry a badge, no tile name is cut ${p.path}`, async ({ page }, testInfo) => {
    await guard(page);
    await open(page, p.path, { theme: "light" });
    await settle(page);
    const strings = (await island(page)).status;
    for (const [id, state] of Object.entries(STATES)) {
      const tile = page.locator(`#apps .tile[data-svc="${id}"]`);
      const badge = tile.locator(".tile__badge");
      if (state === "down" || state === "slow") await expect(badge, `${id} badge`).toBeVisible();
      else await expect(badge, `${id} no badge`).toBeHidden();
      await expect(tile.locator(".tile__link")).toHaveAccessibleName(new RegExp(strings.state[state]));
    }
    const cut = await page.evaluate(() =>
      Array.from(document.querySelectorAll(".tile__name"))
        // a broker's name on a desktop is there for screen readers only (1.6.0)
        .filter((e) => e.checkVisibility() && e.clientWidth > 1 && e.scrollWidth > e.clientWidth + 0.5)
        .map((e) => e.textContent),
    );
    expect(cut, `tile names cut at ${testInfo.project.name} px`).toEqual([]);
  });
}
