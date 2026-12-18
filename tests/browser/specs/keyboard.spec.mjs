// Keyboard (ARCHITECTURE-D0 § 9): Tab reaches every control on the page, in
// order and each with a visible focus mark, and every action works from the
// keyboard: the skip link, each popover (Enter opens, Escape closes and gives
// focus back), the theme choice, the effects switch, a section link, an app
// link and the language link.

import { expect, test } from "@playwright/test";

import { PAGES, THEMES } from "../lib/fixture.mjs";
import { guard, label, nextFrames, open, popoverIds, settle } from "../lib/page.mjs";

/**
 * Features load when their card comes into view, and some show controls only
 * once they run (the calendar's month buttons). Scroll through the page and
 * wait until every feature with markup has started, so the list of controls
 * below is the final one.
 */
async function loadAll(page) {
  const h = await page.evaluate(() => document.documentElement.scrollHeight);
  for (let y = 0; y < h; y += 600) {
    await page.evaluate((y) => window.scrollTo(0, y), y);
    await nextFrames(page);
  }
  await page.waitForFunction(() => {
    const ready = (document.documentElement.dataset.qdReady || "").split(" ");
    // "controls" starts on the first interaction, not on view
    return [...document.querySelectorAll("[data-qd]")]
      .map((el) => el.dataset.qd)
      .every((id) => id === "controls" || ready.includes(id));
  });
  await page.evaluate(() => window.scrollTo(0, 0));
  await settle(page);
}

/** Runs in the page: marks every tabbable, rendered control with data-kb. */
function markTabbables() {
  const sel = 'a[href], button:not([disabled]), input:not([disabled]), select, textarea, [tabindex]:not([tabindex="-1"])';
  const list = [];
  for (const el of document.querySelectorAll(sel)) {
    if (!el.checkVisibility({ visibilityProperty: true })) continue;
    const r = el.getBoundingClientRect();
    if (r.width < 1 || r.height < 1) continue;
    el.dataset.kb = String(list.length);
    list.push(`${el.tagName.toLowerCase()}.${el.className || ""} "${(el.getAttribute("aria-label") || el.textContent).trim().slice(0, 30)}"`);
  }
  return list;
}

/** Runs in the page: the focused control and whether its focus is visible. */
function focusState() {
  const el = document.activeElement;
  if (!el || el === document.body) return { kb: null };
  const cs = getComputedStyle(el);
  const outline = cs.outlineStyle !== "none" && parseFloat(cs.outlineWidth) > 0;
  const ring = cs.boxShadow !== "none";
  return {
    kb: el.dataset.kb ?? `untracked ${el.tagName.toLowerCase()}.${el.className}`,
    visible: el.matches(":focus-visible") && (outline || ring),
  };
}

async function focused(page) {
  return page.evaluate(() => {
    const el = document.activeElement;
    return el ? { id: el.id, kb: el.dataset.kb, tag: el.tagName.toLowerCase(), theme: el.dataset.themeSet, qd: el.dataset.qd } : null;
  });
}

for (const p of PAGES) {
  for (const theme of THEMES) {
    test(`keyboard ${label(p, theme)}`, async ({ page }) => {
      const outside = await guard(page);
      await open(page, p.path, { theme });
      await settle(page);
      await loadAll(page);
      const controls = await page.evaluate(markTabbables);
      expect(controls.length).toBeGreaterThan(10);

      // 1. One full Tab cycle from the top of the document.
      const order = [];
      const noMark = [];
      for (let i = 0; i < controls.length + 10; i++) {
        await page.keyboard.press("Tab");
        const f = await page.evaluate(focusState);
        if (f.kb === null) break;
        if (order.includes(f.kb)) break;
        order.push(f.kb);
        if (!f.visible) noMark.push(controls[Number(f.kb)] || f.kb);
      }
      const reached = new Set(order);
      const missed = controls.filter((_, i) => !reached.has(String(i)));
      expect(missed, "controls Tab never reaches").toEqual([]);
      expect(order.filter((k) => k.startsWith("untracked")), "focus on something that is not a rendered control").toEqual([]);
      const ascending = order.map(Number).every((n, i, a) => i === 0 || n > a[i - 1]);
      expect(ascending, `Tab order follows the document: ${order.join(",")}`).toBe(true);
      expect(noMark, "controls without a visible focus mark").toEqual([]);

      // 2. Skip link: the first Tab stop; Enter moves focus to <main>.
      await page.evaluate(() => {
        document.activeElement?.blur();
        window.scrollTo(0, 0);
      });
      await page.keyboard.press("Tab");
      expect((await focused(page)).tag).toBe("a");
      await page.keyboard.press("Enter");
      await expect.poll(async () => (await focused(page))?.id).toBe("main");

      // 3. Every popover: Enter on its invoker opens it, Escape closes it and
      //    returns focus to the invoker.
      for (const id of await popoverIds(page)) {
        const invoker = page.locator(`[popovertarget="${id}"]:not([popovertargetaction="hide"])`).first();
        if (!(await invoker.isVisible())) continue;
        await invoker.focus();
        await page.keyboard.press("Enter");
        await expect(page.locator(`#${id}`), `#${id} opens with Enter`).toBeVisible();
        await page.keyboard.press("Escape");
        await expect(page.locator(`#${id}`), `#${id} closes with Escape`).toBeHidden();
        expect(await invoker.evaluate((el) => el === document.activeElement), `focus back on the invoker of #${id}`).toBe(true);
      }

      // 4. Theme by keyboard: the header menu from 760 px, the controls sheet on a phone.
      const other = theme === "light" ? "dark" : "light";
      const menuButton = page.locator('[popovertarget="qd-theme"]');
      const sheetButton = page.locator('[popovertarget="qd-controls"]').first();
      const via = (await menuButton.isVisible()) ? { button: menuButton, box: "#qd-theme" } : { button: sheetButton, box: "#qd-controls" };
      await via.button.focus();
      await page.keyboard.press("Enter");
      await expect(page.locator(via.box)).toBeVisible();
      let found = false;
      for (let i = 0; i < 20 && !found; i++) {
        await page.keyboard.press("Tab");
        const f = await focused(page);
        found = f?.theme === other && (await page.evaluate((box) => Boolean(document.activeElement.closest(box)), via.box));
      }
      expect(found, `Tab reaches the "${other}" choice in ${via.box}`).toBe(true);
      await page.keyboard.press("Enter");
      await expect(page.locator("html")).toHaveAttribute("data-theme", other);
      await page.keyboard.press("Escape");

      // 5. Effects switch: Space toggles it and the motion state.
      await sheetButton.focus();
      await page.keyboard.press("Enter");
      await expect(page.locator("#qd-controls")).toBeVisible();
      found = false;
      for (let i = 0; i < 20 && !found; i++) {
        await page.keyboard.press("Tab");
        found = (await focused(page))?.qd === "effects";
      }
      expect(found, "Tab reaches the effects switch").toBe(true);
      await page.keyboard.press("Space");
      await expect(page.locator('[data-qd="effects"]')).toHaveAttribute("aria-pressed", "false");
      await expect(page.locator("html")).toHaveAttribute("data-motion", "off");
      await page.keyboard.press("Space");
      await expect(page.locator('[data-qd="effects"]')).toHaveAttribute("aria-pressed", "true");
      await page.keyboard.press("Escape");
      await expect(page.locator("#qd-controls")).toBeHidden();

      // 6. A section link moves to its section.
      const jump = page.locator(".jump a").nth(1);
      const target = new URL((await jump.getAttribute("href")) || "", page.url()).hash;
      await jump.focus();
      await page.keyboard.press("Enter");
      await expect.poll(() => page.evaluate(() => location.hash)).toBe(target);

      // 7. The language link opens the other page.
      const lang = page.locator('[data-qd="lang"]');
      const otherPath = await lang.getAttribute("href");
      await lang.focus();
      await page.keyboard.press("Enter");
      await page.waitForURL((u) => u.pathname === otherPath);

      // 8. An app link starts its navigation (aborted: it leaves the test server).
      await settle(page);
      const app = page.locator(".tile__link").first();
      const href = await app.getAttribute("href");
      await app.focus();
      await page.keyboard.press("Enter");
      await expect.poll(() => outside.some((u) => u.startsWith(href))).toBe(true);
    });
  }
}
