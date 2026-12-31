// Footer, donate popover, head assets and the 404 page (R1-17; contract rows
// A9, A17, "C icons", "404"; owner decisions of 18/12: the version links to
// the README, a visible "Mã nguồn qdash" link, donate in the footer as a
// small button opening a popover). Acceptance: the footer line and links in
// both languages; the donate popover showing only the QR code (240 px on a desktop, 200 px
// on a phone, no title, no text, no beer even when the config still names
// one), requested only when the popover opens, a broken picture leaving its
// words in a box of the same size; the fixed-name icons and the manifest linked from the head and
// served with their type; no image request leaves the origin except the
// donate pictures; unknown paths get the designed 404 in the right language
// with a link home and to each group; axe clean in both themes. The footer
// holds no live data, so the state cells of R1-PLAN § 5 do not apply.
// Words come from the Fluent files, never from this file.

import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";

import { expect, test } from "@playwright/test";

import { PAGES, THEMES } from "../lib/fixture.mjs";
import { nextFrames, open, paneOpen, settle, shot } from "../lib/page.mjs";
import { ROOT, startQdash } from "../lib/seed.mjs";
import { guardOrigin } from "../lib/states.mjs";

const require = createRequire(import.meta.url);
const AXE = require.resolve("axe-core/axe.min.js");

const QR = "https://r2.qhome.cloud/qhome-imgs-QRdonate.jpeg";
const BEER = "https://r2.qhome.cloud/qhome-imgs-beer.png";
/** The donate picture, plus an old config's `beer` key that must stay unused. */
const DONATE = `[site.donate]\nqr = "${QR}"\nbeer = "${BEER}"`;
/** A real PNG to answer for both pictures (the browser decodes by content). */
const PICTURE = fs.readFileSync(path.join(ROOT, "web/static/apple-touch-icon.png"));
const REPO = "https://github.com/mquan1192/qdash";
const VERSION = fs.readFileSync(path.join(ROOT, "Cargo.toml"), "utf8").match(/^version = "([^"]+)"/m)[1];

/** `key = value` lines of locales/<lang>/<file>.ftl, with { -brand } filled. */
function words(lang, file = "footer") {
  const text = fs.readFileSync(path.join(ROOT, `locales/${lang}/${file}.ftl`), "utf8");
  return Object.fromEntries(
    text
      .split("\n")
      .map((l) => l.match(/^([a-z][a-z0-9-]*) = (.+)$/))
      .filter(Boolean)
      .map((m) => [m[1], m[2].trim().replaceAll("{ -brand }", "QHome")]),
  );
}

let q;
test.beforeAll(async () => {
  q = await startQdash({ config: DONATE });
});
test.afterAll(async () => {
  await q?.stop();
});

/**
 * Opens `p` with every request outside the test server aborted and recorded,
 * except the two donate pictures, which are answered locally (or with 404
 * when `broken`) and counted.
 */
async function openPage(page, pathname, { theme = "light", broken = false } = {}) {
  const outside = await guardOrigin(page, new URL(q.base).origin);
  const donate = [];
  await page.route((url) => url.href === QR || url.href === BEER, (route) => {
    donate.push(route.request().url());
    return broken
      ? route.fulfill({ status: 404, contentType: "text/plain", body: "gone" })
      : route.fulfill({ status: 200, contentType: route.request().url().endsWith(".png") ? "image/png" : "image/jpeg", body: PICTURE });
  });
  await page.addInitScript(() => {
    window.__qdCsp = [];
    document.addEventListener("securitypolicyviolation", (e) => window.__qdCsp.push(`${e.violatedDirective} ${e.blockedURI}`));
  });
  const response = await open(page, new URL(pathname, q.base).href, { theme });
  return { outside, donate, response };
}

async function axe(page, scope) {
  await paneOpen(page);
  if (!(await page.evaluate(() => "axe" in window))) await page.addScriptTag({ path: AXE });
  return page.evaluate(async (scope) => {
    const r = await window.axe.run(scope ? document.querySelector(scope) : document, {
      runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa", "best-practice"] },
      resultTypes: ["violations"],
    });
    return r.violations
      .filter((v) => v.impact === "serious" || v.impact === "critical")
      .map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`);
  }, scope);
}

/** Box of a selector, rounded to 0.5 px. */
const box = (page, sel) =>
  page.locator(sel).evaluate((el) => {
    const r = el.getBoundingClientRect();
    return { w: Math.round(r.width * 2) / 2, h: Math.round(r.height * 2) / 2 };
  });

const foot = (page) => page.locator("footer.foot");

async function toFooter(page) {
  await foot(page).scrollIntoViewIfNeeded();
  await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
  await nextFrames(page, 3);
}

/** Like settle(), for the 404 page, which has no clock and no status card. */
async function settle404(page) {
  await page.waitForFunction(() => {
    const ready = (document.documentElement.dataset.qdReady || "").split(" ");
    return ["theme", "effects", "lang"].every((id) => ready.includes(id));
  });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForFunction(() =>
    document.getAnimations().every((a) => a.playState !== "running" && a.playState !== "pending"),
  );
  await nextFrames(page);
}

async function openDonate(page) {
  const button = page.locator('.foot__donate[popovertarget="qd-donate"]');
  await button.click();
  await page.waitForFunction(() => document.getElementById("qd-donate").matches(":popover-open"));
  await page.waitForFunction(() => document.getAnimations().every((a) => a.playState !== "running"));
}

for (const p of PAGES) {
  test(`footer line, links and targets ${p.path}`, async ({ page }, testInfo) => {
    const phone = testInfo.project.name === "390";
    const w = words(p.lang);
    const { outside } = await openPage(page, p.path);
    await settle(page);
    await toFooter(page);

    const f = foot(page);
    await expect(f.locator(".foot__brand")).toHaveText(w["footer-brand"]);
    // no maintainer line since layout v3 (owner 18/12/2026)
    await expect(f.locator(".foot__line")).not.toContainText("mquan1192");
    // no build line either (owner 22/12/2026): the brand is all there is
    await expect(f.locator(".foot__line")).toHaveText(w["footer-brand"]);

    const source = f.getByRole("link", { name: w["footer-source"] });
    await expect(source).toHaveAttribute("href", REPO);
    await expect(source).toBeVisible();
    // the GitHub mark alone: drawn filled, no visible words (its name is the label)
    expect((await source.textContent()).trim()).toBe("");
    expect(await source.locator("svg").evaluate((el) => getComputedStyle(el).fill === getComputedStyle(el).color)).toBe(true);
    const version = f.getByRole("link", { name: `v${VERSION}` });
    await expect(version).toHaveAttribute("href", `${REPO}#readme`);
    await expect(version).toHaveAttribute("title", w["footer-version"].replace("{ $version }", VERSION));
    const donate = f.getByRole("button", { name: w["footer-donate"] });
    await expect(donate).toBeVisible();

    // targets: 44 px on a phone, at least 24 px (here 32) on a desktop
    for (const target of [source, version, donate]) {
      const b = await target.boundingBox();
      expect(b.height, await target.textContent()).toBeGreaterThanOrEqual(phone ? 44 : 32);
      expect(b.width).toBeGreaterThanOrEqual(24);
    }
    // the footer stays inside the viewport's width
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(phone ? 390 : 1440);
    expect(outside, "requests outside the test server").toEqual([]);
    await shot(page, `footer-${testInfo.project.name}-${p.lang}`, { locator: f });
  });

  for (const theme of THEMES) {
    test(`donate pictures load only when the popover opens ${p.path} ${theme}`, async ({ page }, testInfo) => {
      const w = words(p.lang);
      const { outside, donate } = await openPage(page, p.path, { theme });
      await settle(page);
      await toFooter(page);
      await page.waitForTimeout(600);
      expect(donate, "no donate request before the popover opens").toEqual([]);

      await openDonate(page);
      const pop = page.locator("#qd-donate");
      await expect(pop).toHaveAttribute("aria-label", w["donate-title"]);
      expect(await pop.locator("h3, p, .dn__beer").count(), "only the QR code, no title, text or beer").toBe(0);
      await page.waitForFunction(() =>
        Array.from(document.querySelectorAll("#qd-donate img")).every((i) => i.complete && i.naturalWidth > 0),
      );
      expect([...donate], "the beer is never requested").toEqual([QR]);
      // the picture itself is 240 px on a desktop and 200 px on a phone,
      // drawn at its own size (no scaling blur), inside a 6 px white frame
      const side = page.viewportSize().width < 760 ? 200 : 240;
      expect(await box(page, ".dn__qr img")).toEqual({ w: side, h: side });
      expect(await box(page, ".dn__qr")).toEqual({ w: side + 14, h: side + 14 });
      // the popover stays inside the viewport
      const r = await pop.boundingBox();
      const vp = page.viewportSize();
      expect(r.x).toBeGreaterThanOrEqual(0);
      expect(r.y).toBeGreaterThanOrEqual(0);
      expect(r.x + r.width).toBeLessThanOrEqual(vp.width);
      expect(r.y + r.height).toBeLessThanOrEqual(vp.height);

      expect(await page.evaluate(() => window.__qdCsp), "CSP violations").toEqual([]);
      expect(outside, "image requests outside the origin, donate aside").toEqual([]);
      await shot(page, `footer-donate-${testInfo.project.name}-${p.lang}-${theme}`);

      // Esc closes it and gives the focus back to the button
      await page.keyboard.press("Escape");
      await expect(pop).not.toBeVisible();
    });
  }

  test(`a broken donate picture leaves its words ${p.path}`, async ({ page }, testInfo) => {
    const w = words(p.lang);
    const { donate } = await openPage(page, p.path, { theme: "dark", broken: true });
    await settle(page);
    await toFooter(page);
    await openDonate(page);
    await page.waitForFunction(() => Array.from(document.querySelectorAll("#qd-donate img")).every((i) => i.complete));
    expect(donate).toEqual([QR]);
    const side = page.viewportSize().width < 760 ? 200 : 240;
    expect(await box(page, ".dn__qr")).toEqual({ w: side + 14, h: side + 14 });
    // the QR code's words stand in its box: its alt text, drawn by
    // img::after, which a browser paints only for a failed image
    const qr = page.locator(".dn__qr img");
    await expect(qr).toHaveAttribute("alt", w["donate-qr"]);
    const failed = await page.evaluate(() =>
      Array.from(document.querySelectorAll("#qd-donate img"), (i) => ({
        painted: i.naturalWidth > 0,
        after: getComputedStyle(i, "::after").content,
      })),
    );
    expect(failed.map((f) => f.painted)).toEqual([false]);
    expect(failed[0].after).not.toBe("none");
    await shot(page, `footer-donate-broken-${testInfo.project.name}-${p.lang}`, { locator: page.locator("#qd-donate") });
  });

  test(`donate by keyboard ${p.path}`, async ({ page }) => {
    await openPage(page, p.path);
    await settle(page);
    await toFooter(page);
    const button = page.locator(".foot__donate");
    await button.focus();
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => document.getElementById("qd-donate").matches(":popover-open"));
    // the close button is reachable and closes it
    const close = page.locator("#qd-donate .dn__x");
    await close.focus();
    await page.keyboard.press("Enter");
    await expect(page.locator("#qd-donate")).not.toBeVisible();
    await page.keyboard.press("Space");
    await expect(page.locator("#qd-donate")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.locator("#qd-donate")).not.toBeVisible();
    await expect(button).toBeFocused();
  });

  test(`head links the icons and the manifest ${p.path}`, async ({ page, request }) => {
    const { outside } = await openPage(page, p.path);
    await settle(page);
    const head = await page.evaluate(() => ({
      icons: Array.from(document.querySelectorAll('link[rel="icon"]'), (l) => [l.getAttribute("href"), l.getAttribute("type"), l.getAttribute("sizes")]),
      touch: document.querySelector('link[rel="apple-touch-icon"]')?.getAttribute("href"),
      manifest: document.querySelector('link[rel="manifest"]')?.getAttribute("href"),
      description: document.querySelector('meta[name="description"]')?.content,
      robots: document.querySelector('meta[name="robots"]')?.content,
    }));
    const versioned = (name) => new RegExp(`^/${name.replaceAll(".", "\\.")}\\?v=[0-9a-f]{8}$`);
    expect(head.icons[0]).toEqual([expect.stringMatching(versioned("favicon.ico")), null, "32x32"]);
    expect(head.icons[1]).toEqual([expect.stringMatching(versioned("favicon.svg")), "image/svg+xml", null]);
    expect(await page.locator('meta[name="darkreader-lock"]').count()).toBe(1);
    expect(head.touch).toMatch(versioned("apple-touch-icon.png"));
    expect(head.manifest).toBe("/manifest.webmanifest");
    expect(head.description).toBe(words(p.lang, "main")["site-description"]);
    expect(head.robots).toBe("noindex, nofollow");
    for (const [href, type] of [
      ["/favicon.ico", "image/x-icon"],
      ["/favicon.svg", "image/svg+xml"],
      ["/apple-touch-icon.png", "image/png"],
      ["/manifest.webmanifest", "application/manifest+json"],
    ]) {
      const r = await request.get(new URL(href, q.base).href);
      expect(r.status(), href).toBe(200);
      expect(r.headers()["content-type"], href).toBe(type);
      expect(r.headers()["cache-control"], href).toBe("public, max-age=86400");
    }
    const manifest = await (await request.get(new URL("/manifest.webmanifest", q.base).href)).json();
    expect(manifest.start_url).toBe("/");
    for (const icon of manifest.icons) {
      const r = await request.get(new URL(icon.src, q.base).href);
      expect(r.status(), icon.src).toBe(200);
      expect(r.headers()["content-type"]).toBe(icon.type);
    }
    // the browser itself reads the manifest without a CSP complaint
    expect(await page.evaluate(() => window.__qdCsp)).toEqual([]);
    expect(outside).toEqual([]);
  });

  test(`no image leaves the origin on the whole page ${p.path}`, async ({ page }) => {
    const { outside, donate } = await openPage(page, p.path);
    await settle(page);
    // scroll through the page so every lazy image is asked for
    const height = await page.evaluate(() => document.documentElement.scrollHeight);
    const step = page.viewportSize().height;
    for (let y = 0; y <= height; y += step) {
      await page.evaluate((y) => window.scrollTo(0, y), y);
      await nextFrames(page);
    }
    await page.waitForTimeout(500);
    const images = await page.evaluate(() =>
      Array.from(document.images, (i) => i.currentSrc || i.src).filter((s) => s && new URL(s).origin !== location.origin),
    );
    expect(images.every((s) => s === QR || s === BEER), images.join(", ")).toBe(true);
    expect(donate, "donate pictures only on open").toEqual([]);
    expect(outside, "requests outside the test server").toEqual([]);
  });
}

// The 404 page: designed, in the right language, never stored, with a way
// home and a link to each group; a reserved prefix gets the plain answer.
for (const [missing, lang, home] of [
  ["/khong-co-trang-nay", "vi", "/"],
  ["/en/no-such-page", "en", "/en/"],
]) {
  for (const theme of THEMES) {
    test(`404 ${missing} ${theme}`, async ({ page, request }, testInfo) => {
      const w = words(lang);
      const { outside, response } = await openPage(page, missing, { theme });
      expect(response.status()).toBe(404);
      expect(response.headers()["cache-control"]).toBe("no-store");
      await settle404(page);
      await expect(page.locator("html")).toHaveAttribute("lang", lang);
      await expect(page.locator("html")).toHaveAttribute("data-theme", theme);
      await expect(page.getByRole("heading", { level: 1 })).toHaveText(w["not-found-title"]);
      await expect(page.locator(".nf__card .btn")).toHaveAttribute("href", home);
      await expect(page.locator("#nf-sec")).toHaveText(w["not-found-sections"]);

      // one link per group, each to a group that exists on the home page
      const links = await page.locator(".nf__a").evaluateAll((as) => as.map((a) => a.getAttribute("href")));
      expect(links.length).toBeGreaterThanOrEqual(4);
      const homeHtml = await (await request.get(new URL(home, q.base).href)).text();
      for (const href of links) {
        expect(href.startsWith(`${home}#`), href).toBe(true);
        expect(homeHtml, href).toContain(`id="${href.split("#")[1]}"`);
      }
      // a link works: it leads home, to the group
      const first = page.locator(".nf__a").first();
      const target = await first.getAttribute("href");
      await first.click();
      await page.waitForURL(new URL(target, q.base).href);
      await expect(page.locator(`#${target.split("#")[1]}`)).toBeAttached();
      await page.goBack();
      await settle404(page);

      const phone = testInfo.project.name === "390";
      for (const a of await page.locator(".nf__a").all()) {
        expect((await a.boundingBox()).height).toBeGreaterThanOrEqual(phone ? 44 : 32);
      }
      expect(await page.evaluate(() => document.documentElement.dataset.qdFailed || "")).toBe("");
      expect(await page.evaluate(() => window.__qdCsp), "CSP violations").toEqual([]);
      expect(outside).toEqual([]);
      await shot(page, `states-404-${testInfo.project.name}-${lang}-${theme}`);
    });
  }
}

// axe needs its script injected, which the page's Trusted Types refuse:
// these run with the CSP bypassed (the tests above keep it on).
test.describe("axe", () => {
  test.use({ bypassCSP: true });
  for (const p of PAGES) {
    for (const theme of THEMES) {
      test(`axe footer and donate ${p.path} ${theme}`, async ({ page }) => {
        await openPage(page, p.path, { theme });
        await settle(page);
        await toFooter(page);
        expect(await axe(page, "footer.foot"), "axe, footer").toEqual([]);
        await openDonate(page);
        await page.waitForFunction(() => Array.from(document.querySelectorAll("#qd-donate img")).every((i) => i.complete));
        expect(await axe(page, "footer.foot"), "axe, popover open").toEqual([]);
      });
    }
  }
  for (const [missing, lang] of [
    ["/nope", "vi"],
    ["/en/nope", "en"],
  ]) {
    for (const theme of THEMES) {
      test(`axe 404 ${missing} ${theme}`, async ({ page }) => {
        await openPage(page, missing, { theme });
        await settle404(page);
        await expect(page.locator("html")).toHaveAttribute("lang", lang);
        expect(await axe(page, null), "axe on the 404 page").toEqual([]);
      });
    }
  }
  test("axe broken donate pictures", async ({ page }) => {
    await openPage(page, "/", { theme: "dark", broken: true });
    await settle(page);
    await toFooter(page);
    await openDonate(page);
    await page.waitForFunction(() => Array.from(document.querySelectorAll("#qd-donate img")).every((i) => i.complete));
    expect(await axe(page, "#qd-donate"), "axe, broken pictures").toEqual([]);
  });
});

test("reserved prefixes get a plain 404", async ({ request }) => {
  for (const p of ["/khk/anything", "/luat", "/chung-khoan/x", "/api/nope"]) {
    const r = await request.get(new URL(p, q.base).href);
    expect(r.status(), p).toBe(404);
    expect(r.headers()["content-type"], p).toMatch(/^text\/plain/);
    expect(r.headers()["cache-control"], p).toBe("no-store");
    expect(await r.text(), p).not.toContain("<html");
  }
});
