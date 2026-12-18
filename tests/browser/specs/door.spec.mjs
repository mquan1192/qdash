// The front door on every width (R0-1 M1, m5, m6): a touch screen reaches
// each app's description and status word through the door's about box (one
// row per app, each opening that app's own about box); the door line names
// every app that is down or slow; no tile name is cut.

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

      // the door's "i" button is visible and a 44 px target on a phone
      const button = page.locator('.door__head [popovertarget="about-door"]');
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
        await expect(row).toContainText(strings.names[id]);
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

  test(`door line names down and slow apps, no tile name is cut ${p.path}`, async ({ page }, testInfo) => {
    await guard(page);
    await open(page, p.path, { theme: "light" });
    await settle(page);
    const strings = (await island(page)).status;
    const line = page.locator('[data-qd-text="door"]');
    await expect(line).toContainText(strings.names.plans);
    await expect(line).toContainText(strings.names.law);
    await expect(line).toContainText(strings.state.down);
    await expect(line).toContainText(strings.state.slow);
    const cut = await page.evaluate(() =>
      Array.from(document.querySelectorAll(".tile__name"))
        .filter((e) => e.checkVisibility() && e.scrollWidth > e.clientWidth + 0.5)
        .map((e) => e.textContent),
    );
    expect(cut, `tile names cut at ${testInfo.project.name} px`).toEqual([]);
  });
}
