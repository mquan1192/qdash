// Sign-in and the personal pet (1.9.0). The page never needs a real sign-in
// service here: `/api/me` and `/api/pet` are answered by the test, the page,
// its scripts and the drawings by qdash with [account] on. What the server
// itself refuses is tested in crates/qdash/tests/account.rs.

import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { describe as say, measureView } from "../lib/contrast.mjs";
import { THEMES } from "../lib/fixture.mjs";
import { closePopovers, nextFrames, settle } from "../lib/page.mjs";
import { assetUrl, startQdash } from "../lib/seed.mjs";
import { guardOrigin } from "../lib/states.mjs";

const AXE = createRequire(import.meta.url).resolve("axe-core/axe.min.js");
const SIGNS = ["ty", "suu", "dan", "mao", "thin", "ti", "ngo", "mui", "than", "dau", "tuat", "hoi"];

let q;
test.beforeAll(async () => {
  q = await startQdash({
    seed: "fresh",
    configFile: "config/example/qdash.toml",
    mascot: false,
    edit: (t) => t.replace("[account]\nenabled = false", "[account]\nenabled = true").replace("\nbutton = false", "\nbutton = true"),
    env: {
      QID_CLIENT_ID: "test",
      QID_CLIENT_SECRET: "test",
      QID_REDIRECT_URL: "https://qhome.test/auth/callback",
      QID_ISSUER: "http://localhost:9/auth/v1/",
    },
  });
});
test.afterAll(() => q?.stop());

/** A visitor: `me` is what /api/me says, `pet` what is stored for them. */
async function visit(page, { path = "/", me = null, pet = null, theme = "light", fail = null, motion = "reduce" } = {}) {
  const state = { pet, sent: [], fail };
  await guardOrigin(page, q.base);
  await page.route("**/api/me", (r) => r.fulfill({ json: me ? { signed_in: true, sections: [], ...me } : { signed_in: false, try_sso: false } }));
  await page.route("**/api/pet", (r) => {
    const request = r.request();
    const method = request.method();
    if (method !== "GET") state.sent.push([method, request.postDataJSON()]);
    if (state.fail) return r.fulfill({ status: state.fail, json: { error: "disk" } });
    if (method === "PUT") state.pet = request.postDataJSON();
    if (method === "DELETE") state.pet = null;
    const art = state.pet && assetUrl(`art/mascot-${state.pet.sign}.svg`);
    return r.fulfill({ json: { schema: 1, pet: state.pet, art, wears: null } });
  });
  await page.emulateMedia({ colorScheme: theme, reducedMotion: motion });
  await page.goto(q.base + path);
  await settle(page);
  // the feature starts when the page is idle; it waits for both answers
  await expect.poll(() => page.evaluate(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("account"))).toBe(true);
  return state;
}
const ANA = { email: "ana@example.com", name: "Ana" };
const pet = (page) => page.locator("button.mascot.pet");
const egg = (page) => page.locator("button.pet-egg");
const panel = (page) => page.locator("#qd-me");
const signIn = (page) => page.locator('a[href^="/auth/login"]:visible');

test("a guest sees a sign-in link and no pet", async ({ page }) => {
  await visit(page);
  await expect(signIn(page)).toHaveCount(1);
  await expect(signIn(page)).toHaveAttribute("href", "/auth/login?next=/");
  await expect(egg(page)).toBeHidden();
  await expect(pet(page)).toBeHidden();
  await expect(page.locator(".chip--me")).toBeHidden();
  expect(await page.evaluate(() => localStorage.getItem("qdash:me"))).toBeNull();
});

test("the egg hatches, and the birth year stays in the browser", async ({ page }) => {
  const state = await visit(page, { me: ANA });
  await expect(pet(page)).toBeHidden();
  await egg(page).click();
  await expect(panel(page)).toContainText("ana@example.com");
  await expect(panel(page).locator("[data-me=change]")).toBeHidden();
  const year = panel(page).locator("[name=year]");
  const is = panel(page).locator("[data-me=is]");
  await year.fill("1990");
  await expect(panel(page).locator("[data-me=tet]")).toHaveText("Tết 1990 là ngày 27/1/1990.");
  await panel(page).getByRole("radio", { name: "Trước Tết" }).check();
  await expect(is).toHaveText("Tuổi Tỵ (rắn)");
  await panel(page).getByRole("radio", { name: "Từ Tết trở đi" }).check();
  await expect(is).toHaveText("Tuổi Ngọ (ngựa)");
  await panel(page).locator("[name=name]").fill("Cà Rốt");
  await panel(page).locator("[data-me=save]").click();
  await expect(pet(page)).toBeVisible();
  await expect(panel(page)).toBeHidden();
  expect(state.sent).toEqual([["PUT", { sign: "ngo", name: "Cà Rốt" }]]);
  await pet(page).click();
  await expect(page.locator("#mhint")).toContainText("Em là Cà Rốt đây!");
});

test("a year outside the table is refused", async ({ page }) => {
  const state = await visit(page, { me: ANA });
  await egg(page).click();
  for (const bad of ["1899", "2027", "19"]) {
    await panel(page).locator("[name=year]").fill(bad);
    await panel(page).locator("[data-me=save]").click();
    expect(await panel(page).locator("[name=year]").evaluate((el) => el.validity.valid), bad).toBe(false);
    await expect(panel(page).locator("[data-me=before]")).toBeHidden();
  }
  expect(state.sent).toEqual([]);
});

test("rename, change the animal, delete", async ({ page }) => {
  const state = await visit(page, { path: "/en/", me: ANA, pet: { sign: "mao", name: "" } });
  await expect(pet(page)).toHaveAttribute("aria-label", /Cat/);
  const box = panel(page);
  await page.evaluate(() => document.getElementById("qd-me").showPopover());
  await expect(box.locator("[name=year]")).toBeHidden();
  await box.locator("[name=name]").fill("Miu");
  await box.locator("[data-me=save]").click();
  await expect(box.locator("[data-me=status]")).toHaveText("Saved.");
  await box.locator("[data-me=change]").click();
  await box.locator("[name=year]").fill("1984");
  await expect(box.locator("[data-me=tet]")).toContainText("2 February 1984");
  await box.locator('[name=before][value="0"]').check();
  await box.locator("[data-me=save]").click();
  await expect(pet(page)).toHaveAttribute("aria-label", /Miu/);
  await box.locator("[data-me=delete]").click();
  expect(state.sent.map((s) => s[0]), "one press deletes nothing").toEqual(["PUT", "PUT"]);
  await box.locator("[data-me=yes]").click();
  await expect(egg(page)).toBeVisible();
  await expect(pet(page)).toBeHidden();
  expect(state.sent).toEqual([
    ["PUT", { sign: "mao", name: "Miu" }],
    ["PUT", { sign: "ty", name: "Miu" }],
    ["DELETE", null],
  ]);
});

test("a failed save says so and keeps what was typed; a failed read hides the form", async ({ page }) => {
  const state = await visit(page, { me: ANA, pet: { sign: "dau", name: "Tía" } });
  await expect(pet(page)).toBeVisible();
  await page.evaluate(() => document.getElementById("qd-me").showPopover());
  state.fail = 500;
  await panel(page).locator("[name=name]").fill("Gáy");
  await panel(page).locator("[data-me=save]").click();
  await expect(panel(page).locator("[data-me=status]")).toHaveText(/^Chưa thực hiện được/);
  await expect(panel(page).locator("[name=name]")).toHaveValue("Gáy");
  await page.reload();
  await settle(page);
  await page.evaluate(() => document.getElementById("qd-me").showPopover());
  await expect(panel(page).locator("[data-me=status]")).toHaveText(/^Chưa đọc được/);
  await expect(panel(page).locator("[data-me=form]")).toBeHidden();
});

test("an ended session changes nothing, says so and offers to sign in", async ({ page }) => {
  const state = await visit(page, { me: ANA, pet: { sign: "dau", name: "Tía" } });
  await expect(pet(page)).toBeVisible();
  await page.evaluate(() => document.getElementById("qd-me").showPopover());
  const again = panel(page).locator("[data-me=again]");
  await expect(again).toBeHidden();
  await page.route("**/api/me", (r) => r.fulfill({ json: { signed_in: false, try_sso: false } }));
  await panel(page).locator("[name=name]").fill("Gáy");
  await panel(page).locator("[data-me=save]").click();
  await expect(panel(page).locator("[data-me=status]")).toHaveText(/^Phiên đăng nhập đã hết/);
  await expect(again).toBeVisible();
  await expect(panel(page).locator("[name=name]")).toHaveValue("Gáy");
  await panel(page).locator("[data-me=delete]").click();
  await panel(page).locator("[data-me=yes]").click();
  await expect(panel(page).locator("[data-me=status]")).toHaveText(/^Phiên đăng nhập đã hết/);
  expect(state.sent).toEqual([]);
});

test("another tab: a rename keeps the animal chosen there, another account stops the change", async ({ page }) => {
  const state = await visit(page, { me: ANA, pet: { sign: "dau", name: "" } });
  await expect(pet(page)).toBeVisible();
  await page.evaluate(() => document.getElementById("qd-me").showPopover());
  state.pet = { sign: "thin", name: "" };
  await panel(page).locator("[name=name]").fill("Bay");
  await panel(page).locator("[data-me=save]").click();
  await expect(panel(page).locator("[data-me=status]")).toHaveText("Đã lưu.");
  expect(state.sent).toEqual([["PUT", { sign: "thin", name: "Bay" }]]);
  await page.route("**/api/me", (r) => r.fulfill({ json: { signed_in: true, sections: [], email: "bo@example.com", name: "Bo" } }));
  await panel(page).locator("[name=name]").fill("Lạ");
  await Promise.all([page.waitForEvent("load"), panel(page).locator("[data-me=save]").click()]);
  await expect(panel(page).locator("[data-me=who]")).toHaveText("Bo");
  expect(state.sent).toHaveLength(1);
});

test("a pet that is stored but not drawn is not an egg", async ({ page }) => {
  await visit(page, { me: ANA });
  await expect(egg(page)).toBeVisible();
  await page.route("**/art/mascot-*", (r) => r.abort());
  await egg(page).click();
  await panel(page).locator("[name=year]").fill("1990");
  await panel(page).locator('[name=before][value="0"]').check();
  await panel(page).locator("[data-me=save]").click();
  await expect(panel(page).locator("[data-me=status]")).toHaveText("Đã lưu.");
  await expect(egg(page)).toBeHidden();
});

test("the search offers a guest no pet; hatching shows one that was switched off", async ({ page }) => {
  const find = async () => {
    await page.keyboard.press("Control+k");
    await page.locator("#qd-search input[type=search]").fill("linh thú");
    await nextFrames(page, 3);
    return page.locator('#qd-pal [role="option"]').filter({ hasText: "Con giáp theo năm sinh" }).count();
  };
  await visit(page);
  await page.waitForFunction(() => document.documentElement.dataset.qid === "out");
  expect(await find()).toBe(0);
  await page.evaluate(() => localStorage.setItem("qdash:mascot", "off"));
  await page.unrouteAll();
  await visit(page, { me: ANA });
  await expect.poll(() => page.evaluate(() => document.documentElement.dataset.pet)).toBe("egg");
  expect(await find()).toBe(1);
  await page.keyboard.press("Escape");
  await page.evaluate(() => document.getElementById("qd-me").showPopover());
  await panel(page).locator("[name=year]").fill("1990");
  await panel(page).locator('[name=before][value="0"]').check();
  await panel(page).locator("[data-me=save]").click();
  await expect(pet(page)).toBeVisible();
});

test("a server that does not answer holds nothing else back, and offline is not signed out", async ({ page }) => {
  await guardOrigin(page, q.base);
  await page.route("**/auth/qid.js", () => {});
  await page.goto(q.base, { waitUntil: "commit" });
  await expect.poll(() => page.evaluate(() => document.documentElement.dataset.qdReady || "")).toContain("clock");
  await page.unrouteAll();
  await visit(page, { me: ANA, pet: { sign: "suu", name: "" } });
  await expect(pet(page)).toBeVisible();
  await page.unrouteAll();
  await page.route("**/api/me", (r) => r.abort());
  await page.reload();
  await expect.poll(() => page.evaluate(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("account"))).toBe(true);
  expect(await page.evaluate(() => localStorage.getItem("qdash:me"))).toBe("1");
  await expect(signIn(page)).toHaveCount(0);
});

test("sign-in turned off again: the mark of an old visit changes nothing", async ({ page }) => {
  const off = await startQdash({ seed: "fresh", configFile: "config/example/qdash.toml", mascot: false });
  try {
    await guardOrigin(page, off.base);
    await page.addInitScript(() => localStorage.setItem("qdash:me", "1"));
    await page.goto(off.base);
    expect(await page.evaluate(() => "me" in document.documentElement.dataset)).toBe(false);
  } finally {
    await off.stop();
  }
});

test("every animal is drawn, and the switch hides it", async ({ page }) => {
  for (const sign of SIGNS) {
    await visit(page, { me: ANA, pet: { sign, name: "" } });
    await expect(pet(page), sign).toBeVisible();
    expect(await pet(page).locator("#eyes").count(), sign).toBe(1);
    await page.unrouteAll();
  }
  await page.evaluate(() => document.querySelector(".row--pet").click());
  await expect(pet(page)).toBeHidden();
});

test("the next visit keeps the places free, and signing out clears them", async ({ page }) => {
  await visit(page, { me: ANA, pet: { sign: "suu", name: "" } });
  await expect(pet(page)).toBeVisible();
  await page.unrouteAll();
  // the answer never comes: the mark alone keeps the button's place
  await page.route("**/api/me", () => {});
  await page.reload();
  expect(await page.evaluate(() => "me" in document.documentElement.dataset)).toBe(true);
  await page.unrouteAll();
  await visit(page);
  // the feature starts when the page is idle
  await expect.poll(() => page.evaluate(() => [localStorage.getItem("qdash:me"), "me" in document.documentElement.dataset])).toEqual([null, false]);
});

test("nothing runs over the edge, and the button is never lost", async ({ page }) => {
  for (const me of [null, ANA]) {
    await visit(page, { me, pet: me && { sign: "thin", name: "" } });
    for (const width of [360, 380, 390, 760, 1000, 1100, 1140, 1280, 1440]) {
      await page.setViewportSize({ width, height: 800 });
      await nextFrames(page);
      const out = await page.evaluate(() => {
        const end = document.querySelector(".hdr__end").getBoundingClientRect().right;
        const shown = (s) => [...document.querySelectorAll(s)].some((e) => getComputedStyle(e).display !== "none");
        return { page: document.documentElement.scrollWidth - innerWidth, header: end > innerWidth, me: shown(".chip--me, .row--me:not(.row--pet)"), in: shown(".chip--in, .row--in") };
      });
      expect(out, `${width} px, ${me ? "signed in" : "guest"}`).toEqual({ page: 0, header: false, me: Boolean(me), in: !me });
    }
    await page.unrouteAll();
  }
});

test.describe("tricks", () => {
  const FULL = "no-preference";
  const trick = (page) => pet(page).getAttribute("data-trick");
  const later = async (page, ms) => {
    await page.clock.fastForward(ms);
    await nextFrames(page);
  };
  // 10:12 in Vietnam, then 23:30
  const DAY = new Date("2026-12-17T03:12:00Z");
  const LATE = new Date("2026-12-17T16:30:00Z");

  test("the egg cracks and leaves nothing behind", async ({ page }) => {
    await visit(page, { me: ANA, motion: FULL });
    await egg(page).click();
    await panel(page).locator("[name=year]").fill("1990");
    await panel(page).locator('[name=before][value="0"]').check();
    await panel(page).locator("[data-me=save]").click();
    await expect(page.locator(".pet__shell")).toHaveCount(2);
    await expect(page.locator(".pet__shell")).toHaveCount(0);
    await expect(pet(page)).toBeFocused();
    await expect(egg(page)).toBeHidden();
  });

  test("a tap plays one, which ends by itself", async ({ page }) => {
    await page.clock.install({ time: DAY });
    await visit(page, { me: ANA, pet: { sign: "ti", name: "" }, motion: FULL });
    await expect(pet(page)).toBeVisible();
    const drawn = await pet(page).locator("svg > g").count();
    for (let i = 0; i < 4; i++) {
      await pet(page).click();
      await expect(pet(page)).toHaveAttribute("data-trick", /^(wave|turn|doze|butterfly)$/);
      await expect(pet(page)).not.toHaveAttribute("data-trick", { timeout: 5000 });
      expect(await pet(page).locator("svg > g").count(), "its things leave with it").toBe(drawn);
    }
  });

  test("the first comes after 15 s, three at most, none in the way", async ({ page }) => {
    await page.clock.install({ time: DAY });
    await visit(page, { me: ANA, pet: { sign: "than", name: "" }, motion: FULL });
    await expect(pet(page)).toBeVisible();
    await page.evaluate(() => document.getElementById("qd-me").showPopover());
    await later(page, 16_000);
    expect(await trick(page), "a panel is open").toBeNull();
    await closePopovers(page);
    for (let i = 1; i <= 3; i++) {
      // its own time, or 10 s after a time that did not suit
      await later(page, i === 1 ? 11_000 : 121_000);
      expect(await trick(page), `trick ${i}`).not.toBeNull();
      await expect(pet(page)).not.toHaveAttribute("data-trick", { timeout: 5000 });
      expect(await pet(page).getAttribute("aria-expanded"), "it never speaks by itself").toBe("false");
    }
    await later(page, 121_000);
    expect(await trick(page), "a fourth").toBeNull();
  });

  test("late at night it sleeps, and a tap wakes it", async ({ page }) => {
    await page.clock.install({ time: LATE });
    await visit(page, { me: ANA, pet: { sign: "tuat", name: "" }, motion: FULL });
    await expect(pet(page)).toHaveAttribute("data-asleep", "");
    const lids = () => pet(page).locator("#eyes").evaluate((el) => getComputedStyle(el).transform);
    expect(await lids()).toContain("0.1");
    await pet(page).click();
    await expect(pet(page)).toHaveAttribute("data-trick", "wave");
    expect(await lids()).toBe("none");
  });

  test("it wakes at 5:00 by itself, without a trick", async ({ page }) => {
    await page.clock.install({ time: new Date("2026-12-17T21:58:00Z") }); // 4:58
    await visit(page, { me: ANA, pet: { sign: "ngo", name: "" } });
    await expect(pet(page)).toHaveAttribute("data-asleep", "");
    await later(page, 3 * 60_000);
    await expect(pet(page)).not.toHaveAttribute("data-asleep");
  });

  test("reduced motion: the pet is there at once and stays still", async ({ page }) => {
    await page.clock.install({ time: DAY });
    await visit(page, { me: ANA, pet: { sign: "hoi", name: "" } });
    await expect(pet(page)).toBeVisible();
    await later(page, 30_000);
    expect(await trick(page)).toBeNull();
    await pet(page).click();
    expect(await trick(page)).toBeNull();
    await expect(page.locator("#mhint")).toBeVisible();
  });
});

test.describe("reading", () => {
  test.use({ bypassCSP: true });
  for (const theme of THEMES) {
    test(`axe and contrast of the panel, ${theme}`, async ({ page }) => {
      await visit(page, { me: ANA, theme });
      await page.addScriptTag({ path: AXE });
      const check = async (what) => {
        await nextFrames(page);
        const found = await page.evaluate(async () => {
          const r = await window.axe.run(document, { resultTypes: ["violations"] });
          return r.violations.filter((v) => ["serious", "critical"].includes(v.impact)).map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(" ")}`);
        });
        expect(found, `axe, ${what}`).toEqual([]);
        const low = (await measureView(page, "#qd-me", new Set())).filter((r) => r.ratio < r.need).map(say);
        expect(low, `contrast, ${what}`).toEqual([]);
      };
      await egg(page).click();
      await panel(page).locator("[name=year]").fill("1990");
      await panel(page).locator('[name=before][value="1"]').check();
      await check("the egg's form");
      await panel(page).locator("[data-me=delete]").click();
      await check("the question before deleting");
    });
  }
});
