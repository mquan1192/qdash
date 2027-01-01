// The header cluster shared by the QHome sites (01/01/2027): "Chữ to", the
// theme in three steps, the language menu and the account, collapsed together
// where there is no room, and the choice shared through the cookie qhome_ui.
// Rules: the contract of qhome-network (contracts/header.md); the files
// copied from it are in vendor/qhome-header/.

import { expect, test } from "@playwright/test";

import { nextFrames, settle } from "../lib/page.mjs";
import { startQdash } from "../lib/seed.mjs";
import { guardOrigin } from "../lib/states.mjs";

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

async function visit(page, { path = "/", width = 1440 } = {}) {
  await guardOrigin(page, q.base);
  await page.route("**/api/me", (r) => r.fulfill({ json: { signed_in: false, try_sso: false } }));
  await page.setViewportSize({ width, height: 900 });
  await page.goto(q.base + path);
  await settle(page);
  // the menu's script comes with the language feature, where the menu shows
  if (width >= 820) await expect.poll(() => page.evaluate(() => document.documentElement.classList.contains("qh-js"))).toBe(true);
}

const root = (page) => page.locator("html");
const cookie = async (page) => (await page.context().cookies()).find((c) => c.name === "qhome_ui")?.value;
const big = (page) => page.locator(".chip--big");
const themeStep = (page, key) => page.locator(`.hdr [data-theme-set="${key}"]`);
const langButton = (page) => page.locator(".chip--lang");
const langMenu = (page) => page.locator("#qd-lang");

test("the cluster stands in the shared order, the account last", async ({ page }) => {
  await visit(page);
  const order = await page.evaluate(() =>
    [...document.querySelectorAll(".hdr__end > *")]
      .filter((e) => e.getClientRects().length)
      .map((e) => ["chip--search", "chip--svc", "chip--big", "hseg", "qh-m", "chip--in", "chip--icon"].find((c) => e.classList.contains(c))),
  );
  expect(order).toEqual(["chip--search", "chip--svc", "chip--icon", "chip--big", "hseg", "qh-m", "chip--in"]);
  expect(await page.locator(".hdr [data-theme-set]").evaluateAll((all) => all.map((b) => b.dataset.themeSet))).toEqual(["auto", "light", "dark"]);
});

test("nothing is written until the visitor changes something", async ({ page }) => {
  await visit(page);
  expect(await cookie(page)).toBeUndefined();
  await themeStep(page, "dark").click();
  await expect(root(page)).toHaveAttribute("data-theme", "dark");
  expect(await cookie(page)).toBe("d0");
  await big(page).click();
  await expect(big(page)).toHaveAttribute("aria-pressed", "true");
  expect(await cookie(page)).toBe("d1");
  await themeStep(page, "auto").click();
  expect(await cookie(page)).toBe("a1");
});

test("a valid shared cookie wins over the page's own keys", async ({ page, context }) => {
  await context.addInitScript(() => localStorage.setItem("qdash:theme", "light"));
  await context.addCookies([{ name: "qhome_ui", value: "d1", url: q.base }]);
  await visit(page);
  await expect(root(page)).toHaveAttribute("data-theme", "dark");
  await expect(root(page)).toHaveAttribute("data-big", "on");
  await expect(themeStep(page, "dark")).toHaveAttribute("aria-pressed", "true");
});

test("a broken cookie is ignored", async ({ page, context }) => {
  await context.addInitScript(() => localStorage.setItem("qdash:theme", "dark"));
  await context.addCookies([{ name: "qhome_ui", value: "x9", url: q.base }]);
  await visit(page);
  await expect(root(page)).toHaveAttribute("data-theme", "dark");
  await expect(root(page)).toHaveAttribute("data-big", "off");
});

test("another site's change shows when the tab comes back", async ({ page, context }) => {
  await visit(page);
  await context.addCookies([{ name: "qhome_ui", value: "d1", url: q.base }]);
  await page.evaluate(() => window.dispatchEvent(new PageTransitionEvent("pageshow")));
  await expect(root(page)).toHaveAttribute("data-theme", "dark");
  await expect(big(page)).toHaveAttribute("aria-pressed", "true");
});

test("the language menu opens on hover, stays on the way to its last row, closes after leaving", async ({ page }, info) => {
  test.skip(info.project.name !== "1440", "a mouse");
  await visit(page);
  await expect(langMenu(page)).toBeHidden();
  await langButton(page).hover();
  await expect(langMenu(page)).toBeVisible();
  await expect(langButton(page)).toHaveAttribute("aria-expanded", "true");
  const last = await langMenu(page).locator("a").last().boundingBox();
  await page.mouse.move(last.x + 4, last.y + last.height / 2, { steps: 12 });
  await page.waitForTimeout(400);
  await expect(langMenu(page)).toBeVisible();
  await page.mouse.move(200, 500, { steps: 4 });
  await expect(langMenu(page)).toBeHidden();
  // a click on an open menu pins it
  await langButton(page).hover();
  await expect(langMenu(page)).toBeVisible();
  await langButton(page).click();
  await page.mouse.move(200, 500, { steps: 4 });
  await page.waitForTimeout(400);
  await expect(langMenu(page)).toBeVisible();
  await page.mouse.click(200, 500);
  await expect(langMenu(page)).toBeHidden();
});

test("the language menu works from the keyboard", async ({ page }) => {
  await visit(page);
  await langButton(page).focus();
  await page.keyboard.press("Enter");
  await expect(langMenu(page)).toBeVisible();
  await page.keyboard.press("Tab");
  await expect(langMenu(page).locator("a").first()).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(langMenu(page)).toBeHidden();
  await expect(langButton(page)).toBeFocused();
  await page.keyboard.press("Space");
  await langMenu(page).getByRole("link", { name: "English" }).click();
  await expect(page).toHaveURL(`${q.base}/en/`);
});

test("a tap opens the language menu and a tap outside closes it", async ({ browser }, info) => {
  test.skip(info.project.name !== "1440", "one touch context is enough");
  const context = await browser.newContext({ viewport: { width: 1024, height: 768 }, hasTouch: true });
  const page = await context.newPage();
  await visit(page, { width: 1024 });
  await langButton(page).tap();
  await expect(langMenu(page)).toBeVisible();
  await page.touchscreen.tap(200, 500);
  await expect(langMenu(page)).toBeHidden();
  await context.close();
});

test("all three move to the control sheet together", async ({ page }) => {
  await visit(page, { width: 820 });
  await expect(big(page)).toBeVisible();
  await expect(page.locator(".hseg")).toBeVisible();
  await expect(langButton(page)).toBeVisible();
  await page.locator('.chip[popovertarget="qd-controls"]').click();
  await expect(page.locator("#qd-controls .sheet__common > *").first()).toBeHidden();
  await page.keyboard.press("Escape");

  await page.setViewportSize({ width: 819, height: 900 });
  await nextFrames(page);
  await expect(big(page)).toBeHidden();
  await expect(page.locator(".hseg")).toBeHidden();
  await expect(langButton(page)).toBeHidden();
  await page.locator('.chip[popovertarget="qd-controls"]').click();
  const sheet = page.locator("#qd-controls");
  await expect(sheet.getByRole("switch", { name: "Chữ to" })).toBeVisible();
  await expect(sheet.locator('[data-theme-set="auto"]')).toBeVisible();
  await expect(sheet.getByRole("link", { name: "English" })).toBeVisible();
});

test("nothing runs over at any width, in both languages, with Chữ to", async ({ page, context }, info) => {
  test.skip(info.project.name !== "1440", "the widths are set here");
  await context.addCookies([{ name: "qhome_ui", value: "a1", url: q.base }]);
  for (const path of ["/", "/en/"]) {
    await visit(page, { path });
    for (const width of [320, 390, 768, 819, 820, 899, 900, 999, 1000, 1179, 1180, 1279, 1280, 1439, 1440, 1920]) {
      await page.setViewportSize({ width, height: 800 });
      await nextFrames(page);
      const out = await page.evaluate(() => {
        const shown = [...document.querySelectorAll(".brand, .jump > a, .hdr__end > *")].filter((e) => e.getClientRects().length).map((e) => e.getBoundingClientRect());
        const top = shown.filter((r) => r.top < 200);
        const sorted = top.sort((a, b) => a.left - b.left);
        const overlap = sorted.some((r, i) => i && r.left < sorted[i - 1].right - 1);
        const account = [...document.querySelectorAll(".chip--in")].some((e) => e.getClientRects().length);
        return { page: document.documentElement.scrollWidth - innerWidth, over: Math.max(...top.map((r) => r.right)) > innerWidth, overlap, account };
      });
      expect(out, `${path} ${width} px`).toEqual({ page: 0, over: false, overlap: false, account: true });
    }
  }
});

async function signedIn(page, { width = 1440 } = {}) {
  await guardOrigin(page, q.base);
  await page.route("**/api/me", (r) => r.fulfill({ json: { signed_in: true, sections: [], email: "ana@example.com", name: "Ana" } }));
  await page.route("**/api/pet", (r) => r.fulfill({ json: { schema: 1, pet: null, art: null, wears: null } }));
  await page.setViewportSize({ width, height: 900 });
  await page.goto(`${q.base}/`);
  await settle(page);
  // the panel's script is ready once its first answer is on screen
  await expect(page.locator('#qd-me [data-me="form"]')).not.toHaveAttribute("hidden", "");
}

const me = (page) => page.locator(".chip--me");
const panel = (page) => page.locator("#qd-me");

test("the account panel opens under the mouse, stays on the way in, closes after leaving", async ({ page }, info) => {
  test.skip(info.project.name !== "1440", "a mouse");
  await signedIn(page);
  await me(page).hover();
  await expect(panel(page)).toBeVisible();
  // the header is still under the mouse: no scrim takes the pointer
  expect(await page.evaluate(() => document.elementFromPoint(20, 400)?.closest("#qd-me") === null)).toBe(true);
  // slowly down to the last row, across the gap
  const out = panel(page).getByRole("button", { name: "Đăng xuất" });
  const box = await out.boundingBox();
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 12 });
  await page.waitForTimeout(500);
  await expect(panel(page)).toBeVisible();
  await page.mouse.move(100, 600, { steps: 4 });
  await expect(panel(page)).toBeHidden();
});

test("a click or typing keeps the account panel open", async ({ page }, info) => {
  test.skip(info.project.name !== "1440", "a mouse");
  await signedIn(page);
  await me(page).click();
  await expect(panel(page)).toBeVisible();
  await page.mouse.move(100, 600, { steps: 4 });
  await page.waitForTimeout(500);
  await expect(panel(page)).toBeVisible();
  await page.mouse.click(100, 600);
  await expect(panel(page)).toBeHidden();
  // opened by hover, then typed in: it stays while the mouse is away
  await me(page).hover();
  await expect(panel(page)).toBeVisible();
  await panel(page).locator('input[name="year"]').click();
  await page.keyboard.type("1990");
  await page.mouse.move(100, 600, { steps: 4 });
  await page.waitForTimeout(500);
  await expect(panel(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(panel(page)).toBeHidden();
});

test("the account panel from the keyboard, and one menu at a time", async ({ page }, info) => {
  test.skip(info.project.name !== "1440", "a keyboard and a mouse");
  await signedIn(page);
  await me(page).focus();
  await page.keyboard.press("Enter");
  await expect(panel(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(panel(page)).toBeHidden();
  await expect(me(page)).toBeFocused();
  await langButton(page).click();
  await expect(langMenu(page)).toBeVisible();
  await me(page).hover();
  await expect(panel(page)).toBeVisible();
  await expect(langMenu(page)).toBeHidden();
  await langButton(page).hover();
  await expect(langMenu(page)).toBeVisible();
  await expect(panel(page)).toBeHidden();
});

test("a tap opens the account panel, which the mouse rules leave alone", async ({ browser }, info) => {
  test.skip(info.project.name !== "1440", "touch is set here");
  const context = await browser.newContext({ hasTouch: true });
  const page = await context.newPage();
  await signedIn(page, { width: 1024 });
  await me(page).tap();
  await expect(panel(page)).toBeVisible();
  await page.waitForTimeout(500);
  await expect(panel(page)).toBeVisible();
  await page.touchscreen.tap(100, 600);
  await expect(panel(page)).toBeHidden();
  await context.close();
});

test("a narrow window fetches the menu's script only when it gets wide", async ({ page }) => {
  const asked = [];
  page.on("request", (r) => /\/menu\.[^/]*js$/.test(new URL(r.url()).pathname) && asked.push(r.url()));
  await visit(page, { width: 390 });
  await expect.poll(() => page.evaluate(() => (document.documentElement.dataset.qdReady || "").split(" ").includes("lang"))).toBe(true);
  await nextFrames(page);
  expect(asked).toEqual([]);
  await page.setViewportSize({ width: 1440, height: 900 });
  await expect.poll(() => page.evaluate(() => document.documentElement.classList.contains("qh-js"))).toBe(true);
  expect(asked).toHaveLength(1);
});

test("the sign-in button is a finger wide on a phone", async ({ page }) => {
  await visit(page, { width: 360 });
  const box = await page.locator(".chip--in").boundingBox();
  expect(box.width).toBeGreaterThanOrEqual(44);
  expect(box.height).toBeGreaterThanOrEqual(44);
});

// qid-client 0.3.0: a sign-in from another QHome site is asked about in a
// hidden frame of the sign-in server, so the page stays. The real issuer is
// not reachable from a test: its two pages are answered here, the policy of
// the page and of /auth/silent-done are the server's own.
test("a sign-in from another site shows without leaving the page", async ({ page }) => {
  const s = await startQdash({
    seed: "fresh",
    configFile: "config/example/qdash.toml",
    mascot: false,
    edit: (t) => t.replace("[account]\nenabled = false", "[account]\nenabled = true").replace("\nbutton = false", "\nbutton = true"),
    env: { QID_CLIENT_ID: "test", QID_CLIENT_SECRET: "test", QID_REDIRECT_URL: "https://qhome.test/auth/callback" },
  });
  try {
    const issuer = "https://id.qhome.cloud/auth/v1/silent";
    await guardOrigin(page, s.base);
    const go = (to) => ({ contentType: "text/html", body: `<script>location.replace(${JSON.stringify(to)})</script>` });
    const asked = [];
    let signedIn = false;
    await page.route("**/api/me", (r) =>
      r.fulfill({ json: signedIn ? { signed_in: true, sections: [], email: "ana@example.com", name: "Ana" } : { signed_in: false, try_sso: true, frame: true } }),
    );
    await page.route("**/api/pet", (r) => r.fulfill({ json: { schema: 1, pet: null, art: null, wears: null } }));
    await page.route("**/auth/login?im=frame", (r) => r.fulfill(go(issuer)));
    await page.route(issuer, (r) => {
      asked.push(r.request().url());
      signedIn = true;
      return r.fulfill(go(`${s.base}/auth/silent-done`));
    });
    await page.addInitScript(() => {
      window.__blocked = [];
      document.addEventListener("securitypolicyviolation", (e) => window.__blocked.push(e.effectiveDirective));
    });
    await page.goto(`${s.base}/`);
    await page.evaluate(() => (window.__same = true));
    await expect(page.locator("html")).toHaveAttribute("data-qid", "in");
    await expect(page.locator(".chip--me")).toBeVisible();
    await expect(page.locator(".chip--in")).toBeHidden();
    expect(asked).toEqual([issuer]);
    expect(await page.evaluate(() => window.__blocked), "blocked by the page's policy").toEqual([]);
    expect(await page.evaluate(() => window.__same), "the page was not loaded again").toBe(true);
    await expect(page.locator("iframe[src*='im=frame']")).toHaveCount(0);
  } finally {
    await s.stop();
  }
});
