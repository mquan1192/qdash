// Sign-in and the personal pet (1.9.0). The page never needs a real sign-in
// service here: `/api/me` and `/api/pet` are answered by the test, the page,
// its scripts and the drawings by qdash with [account] on. What the server
// itself refuses is tested in crates/qdash/tests/account.rs.

import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { describe as say, measureView } from "../lib/contrast.mjs";
import { THEMES } from "../lib/fixture.mjs";
import { nextFrames, settle } from "../lib/page.mjs";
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
async function visit(page, { path = "/", me = null, pet = null, theme = "light", fail = null } = {}) {
  const state = { pet, sent: [], fail };
  await guardOrigin(page, q.base);
  await page.route("**/api/me", (r) => r.fulfill({ json: me ? { signed_in: true, sections: [], ...me } : { signed_in: false, sso: false } }));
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
  await page.emulateMedia({ colorScheme: theme, reducedMotion: "reduce" });
  await page.goto(q.base + path);
  await settle(page);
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
  await expect(box.locator("[data-me=tet]")).toContainText("February 2, 1984");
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
  await expect(panel(page).locator("[data-me=status]")).toHaveText(/^Chưa lưu được/);
  await expect(panel(page).locator("[name=name]")).toHaveValue("Gáy");
  await page.reload();
  await settle(page);
  await page.evaluate(() => document.getElementById("qd-me").showPopover());
  await expect(panel(page).locator("[data-me=status]")).toHaveText(/^Chưa đọc được/);
  await expect(panel(page).locator("[data-me=form]")).toBeHidden();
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
    for (const width of [360, 380, 390, 760, 1000, 1280, 1440]) {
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
