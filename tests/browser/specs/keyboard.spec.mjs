// Keyboard (ARCHITECTURE-D0 § 9): Tab reaches every control on the page, in
// order and each with a visible focus mark, and every action works from the
// keyboard: the skip link, each popover (Enter opens, Escape closes and gives
// focus back), the theme choice, the effects switch, a section link, an app
// link and the language link.

import { expect, test } from "@playwright/test";

import { PAGES, THEMES } from "../lib/fixture.mjs";
import { R2_STATES, openState, ready, startServers, stopServers } from "../lib/r2-states.mjs";
import { startQdash } from "../lib/seed.mjs";
import { guardOrigin } from "../lib/states.mjs";
import { NOW } from "../lib/fixture.mjs";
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
    // "controls" and "palette" start on the first interaction, not on view
    return [...document.querySelectorAll("[data-qd]")]
      .map((el) => el.dataset.qd)
      .every((id) => id === "controls" || id === "palette" || ready.includes(id));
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
    // A toolbar keeps one Tab stop; its other buttons answer the arrow keys.
    if (el.getAttribute("tabindex") === "-1" && el.closest('[role="toolbar"]')) continue;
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

/**
 * Waits until the phone's bottom bar is back after a sheet closed. The bar
 * steps aside (`visibility: hidden`, features/jump.js `data-covered`) while a
 * sheet is open and comes back in the `toggle` event of the closing, which
 * is a task of its own: a popover that reads hidden does not yet mean the
 * bar can take focus, and `focus()` on a hidden element does nothing, so
 * the next Enter went nowhere (the "jump hash" flake at 390 under load, R2-19).
 */
async function barBack(page) {
  await expect(page.locator(".jump")).not.toHaveAttribute("data-covered");
}

/** One full Tab cycle from the top of the document: every control, in order, each with a focus mark. */
async function checkTabCycle(page) {
  const controls = await page.evaluate(markTabbables);
  expect(controls.length).toBeGreaterThan(10);
  const order = [];
  const noMark = [];
  let inFrame = 0;
  for (let i = 0; i < controls.length + 20; i++) {
    await page.keyboard.press("Tab");
    const f = await page.evaluate(focusState);
    if (f.kb === null) break;
    // A third-party frame (the rain map, the ticker) takes focus as one stop;
    // Tab goes on through it and out the other side.
    if (f.kb.startsWith("untracked iframe") && inFrame < 4) {
      inFrame += 1;
      continue;
    }
    inFrame = 0;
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
  return controls.length;
}

for (const p of PAGES) {
  for (const theme of THEMES) {
    test(`keyboard ${label(p, theme)}`, async ({ page }) => {
      const outside = await guard(page);
      await open(page, p.path, { theme });
      await settle(page);
      await loadAll(page);
      await checkTabCycle(page);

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
        await barBack(page);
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
      await barBack(page);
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

// The example config with seeded data: every card holds values, so the Tab
// cycle crosses the headlines, price rows, calendar cells and shortcuts, and
// each section's own keyboard path works (jump links, group headers, search
// from anywhere, the Today details, a news fold).
let seeded;
test.beforeAll(async () => {
  seeded = await startQdash({ seed: "fresh", configFile: "config/example/qdash.toml" });
});
test.afterAll(async () => {
  await seeded?.stop();
});

for (const p of PAGES) {
  test(`keyboard sections ${p.path}`, async ({ page }) => {
    await guardOrigin(page, new URL(seeded.base).origin);
    await page.clock.setFixedTime(new Date(NOW));
    await page.goto(new URL(p.path, seeded.base).href, { waitUntil: "load" });
    await settle(page);
    await loadAll(page);
    const count = await checkTabCycle(page);
    expect(count, "controls on the seeded page").toBeGreaterThan(60);

    // Each jump link by Enter: the hash changes and the section is on screen.
    const hashes = await page.evaluate(() => [...document.querySelectorAll(".jump a")].map((a) => new URL(a.href).hash));
    // the four pages of layout v3 (owner 18/12/2026), in the order of 19/12/2026
    expect(hashes).toEqual(["#overview", "#calendar", "#markets", "#news"]);
    for (const hash of hashes) {
      await page.locator(`.jump a[href$="${hash}"]`).focus();
      await page.keyboard.press("Enter");
      await expect.poll(() => page.evaluate(() => location.hash)).toBe(hash);
      await expect
        .poll(() =>
          page.evaluate((hash) => {
            const r = document.querySelector(hash)?.getBoundingClientRect();
            return Boolean(r) && r.top < window.innerHeight && r.bottom > 0;
          }, hash),
        )
        .toBe(true);
    }

    // Each group header: Enter closes, Space opens, focus stays on the header.
    for (const toggle of await page.locator(".group__toggle").all()) {
      await toggle.focus();
      await page.keyboard.press("Enter");
      await expect(toggle).toHaveAttribute("aria-expanded", "false");
      await page.keyboard.press("Space");
      await expect(toggle).toHaveAttribute("aria-expanded", "true");
      expect(await toggle.evaluate((el) => el === document.activeElement), "focus stays on the group header").toBe(true);
    }

    // The Shortcut zone (layout v3, owner 18/12/2026; it replaced the
    // bookmark card and its chip toolbar): every logo link is one Tab stop
    // in reading order, and focus shows its name in a tooltip.
    const icons = page.locator("#shortcuts .sc__a");
    {
      await icons.first().scrollIntoViewIfNeeded();
      await icons.first().focus();
      await expect(page.locator("#shortcuts .sc__i").first().locator(".tip")).toBeVisible();
      await page.keyboard.press("Tab");
      expect(await icons.nth(1).evaluate((el) => el === document.activeElement), "Tab moves to the next shortcut").toBe(true);
      await expect(page.locator("#shortcuts .sc__i").nth(1).locator(".tip")).toBeVisible();
      await page.keyboard.press("Shift+Tab");
    }

    // Search from anywhere: Ctrl K opens, Escape closes and gives focus back.
    await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
    const before = page.locator(".group__toggle").last();
    await before.focus();
    await page.keyboard.press("Control+K");
    await expect(page.locator("#qd-search")).toBeVisible();
    expect(await page.evaluate(() => document.activeElement?.getAttribute("name")), "search field has focus").toBe("q");
    await page.keyboard.press("Escape");
    await expect(page.locator("#qd-search")).toBeHidden();
    expect(await before.evaluate((el) => el === document.activeElement), "focus back where it was").toBe(true);

    // Today details and a news fold open and close from the keyboard.
    for (const [sel, attr] of [[".today__more", "aria-expanded"], [".news__more", "aria-expanded"]]) {
      const button = page.locator(sel).filter({ visible: true }).first();
      if (!(await button.count())) continue;
      await button.scrollIntoViewIfNeeded();
      await button.focus();
      await page.keyboard.press("Enter");
      await expect(button, `${sel} opens with Enter`).toHaveAttribute(attr, "true");
      await page.keyboard.press("Enter");
      await expect(button, `${sel} closes with Enter`).toHaveAttribute(attr, "false");
    }
  });
}

// ---------------------------------------------------------------------------
// The states R2 added (lib/r2-states.mjs), from the keyboard alone: the
// scenery chip (Enter and Space press it, focus stays, any key brings the
// cards back), the hello bubble's close button, and a full Tab cycle on a
// day with decorations, an outfit, a greeting and an effect (Tết) and on
// the open sky.

test.describe("R2 states", () => {
  test.describe.configure({ timeout: 120_000 });
  let servers;
  test.beforeAll(async () => {
    servers = await startServers(["plain", "tet"]);
  });
  test.afterAll(async () => {
    await stopServers(servers);
  });
  const state = (id) => R2_STATES.find((s) => s.id === id);

  for (const lang of ["vi", "en"]) {
    test(`scenery chip from the keyboard ${lang}`, async ({ page }) => {
      await openState(page, servers, state("open-sky"), { lang, theme: "light" });
      await ready(page, "scenery");
      const chip = page.locator('[data-qd="scenery"]').filter({ visible: true }).first();
      const root = page.locator("html");
      const onChip = () => chip.evaluate((el) => el === document.activeElement);
      await chip.focus();
      expect(await chip.evaluate((el) => el.matches(":focus-visible")), "the chip shows its focus mark").toBe(true);
      expect(await chip.getAttribute("aria-label"), "the chip has a name").toBeTruthy();

      await page.keyboard.press("Enter");
      await expect(chip).toHaveAttribute("aria-pressed", "true");
      await expect(root).toHaveAttribute("data-scenery", "");
      expect(await onChip(), "focus stays on the chip after Enter").toBe(true);
      // the cards are out of reach: they take no pointer and their links
      // are not tabbed into while they are faded (the first key wakes them)
      await page.keyboard.press("Space");
      await expect(chip).toHaveAttribute("aria-pressed", "false");
      await expect(root).not.toHaveAttribute("data-scenery");
      expect(await onChip(), "focus stays on the chip after Space").toBe(true);

      // any key brings the cards back, and the key does its own work: Tab
      // moves on to the next control
      await page.keyboard.press("Enter");
      await expect(root).toHaveAttribute("data-scenery", "");
      await page.keyboard.press("Tab");
      await expect(root).not.toHaveAttribute("data-scenery");
      await expect(chip).toHaveAttribute("aria-pressed", "false");
      expect(await onChip(), "Tab moved focus off the chip").toBe(false);
      expect(await page.evaluate(() => document.activeElement && document.activeElement !== document.body), "focus is on a control").toBe(true);
    });

    test(`hello bubble from the keyboard ${lang}`, async ({ page }) => {
      await openState(page, servers, state("hello"), { lang, theme: "light" });
      const close = page.locator(".mhint .mhint__x");
      await expect(close).toBeVisible();
      await close.focus();
      expect(await close.evaluate((el) => el.matches(":focus-visible")), "the close button shows its focus mark").toBe(true);
      await page.keyboard.press("Enter");
      await expect(page.locator(".mhint")).toBeHidden();
      expect(await page.evaluate(() => localStorage.getItem("qdash:hint")), "the bubble stays closed on the next visit").toBe("seen");
      // focus is not left on a hidden control: Tab goes on from the top of the page or the mascot
      await page.keyboard.press("Tab");
      const f = await page.evaluate(focusState);
      expect(f.kb === null ? "body" : "control", "Tab reaches a control after the bubble closed").toBe("control");
    });

    // (one cycle walks every page, so the pages need no cycle of their own)
    for (const id of ["tet", "open-sky"]) {
      test(`tab cycle in the state ${id} ${lang}`, async ({ page }) => {
        await openState(page, servers, state(id), { lang, theme: state(id).theme ?? "light" });
        await loadAll(page);
        // the page of the state first, then the whole cycle: the decorations,
        // the effect and the outfit hold no control
        const inside = await page.evaluate(() => document.querySelectorAll(".scene a, .scene button, .deco a, .deco button, .scene [tabindex]:not([tabindex='-1'])").length);
        expect(inside, "no control inside the scene or the decorations").toBe(0);
        await checkTabCycle(page);
      });
    }
  }
});
