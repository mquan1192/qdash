// Helpers shared by the specs: open a page in a known state, keep the run off
// the network, wait for rest, read what the page did.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { NOW } from "./fixture.mjs";

const HERE = path.dirname(fileURLToPath(import.meta.url));

export function baseUrl() {
  const base = process.env.QDASH_BASE_URL;
  if (!base) throw new Error("QDASH_BASE_URL is not set (globalSetup did not run)");
  return base;
}

/**
 * Every request must go to the test server. Anything else is aborted and
 * recorded, so a test never reaches the network and can fail on it.
 */
export async function guard(page) {
  const origin = new URL(baseUrl()).origin;
  const outside = [];
  await page.route(
    (url) => url.origin !== origin && url.protocol !== "data:" && url.protocol !== "blob:",
    (route) => {
      if (!ownFrame(route, origin)) outside.push(route.request().url());
      return route.abort("blockedbyclient");
    },
  );
  return outside;
}

/**
 * True when the request comes from a frame page qdash serves itself
 * (`/embed/…`, 1.1.0): the third-party widget inside it asks for its own
 * scripts. Still aborted, not recorded: the page never asked for them, and
 * that frame has its own policy and sandbox (tests/embed.rs).
 */
export function ownFrame(route, origin) {
  try {
    const at = new URL(route.request().frame().url());
    return at.origin === origin && at.pathname.startsWith("/embed/");
  } catch {
    return false;
  }
}

/**
 * Opens `pathname` with a stored theme preference ("light", "dark" or null
 * for Auto) and the browser clock fixed at `at` (the server's test clock by
 * default), so the sky slot and Auto are the same on both sides.
 */
export async function open(page, pathname, { theme = null, at = NOW } = {}) {
  await page.addInitScript((theme) => {
    try {
      if (theme) localStorage.setItem("qdash:theme", theme);
    } catch {
      // Storage may be missing; the test then sees Auto.
    }
  }, theme);
  if (at) await page.clock.setFixedTime(new Date(at));
  const response = await page.goto(new URL(pathname, baseUrl()).href, { waitUntil: "load" });
  return response;
}

/** Waits until every boot feature started, fonts are in and the entrance has ended. */
export async function settle(page) {
  await page.waitForFunction(() => {
    const ready = (document.documentElement.dataset.qdReady || "").split(" ");
    return ["theme", "effects", "lang", "clock", "status"].every((id) => ready.includes(id));
  });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForFunction(() =>
    document.getAnimations().every((a) => a.playState !== "running" && a.playState !== "pending"),
  );
  await nextFrames(page);
}

export async function nextFrames(page, n = 2) {
  await page.evaluate(
    (n) =>
      new Promise((resolve) => {
        let left = n;
        const step = () => (--left <= 0 ? resolve() : requestAnimationFrame(step));
        requestAnimationFrame(step);
      }),
    n,
  );
}

/** The JSON island the server prints for the modules (wording from Fluent). */
export async function island(page) {
  return page.evaluate(() => JSON.parse(document.getElementById("qd-strings").textContent));
}

/** Ids of every popover on the page, in document order. */
export async function popoverIds(page) {
  return page.evaluate(() => Array.from(document.querySelectorAll("[popover]"), (p) => p.id));
}

/**
 * Opens a popover the way a user does: by its first visible invoker button.
 * Returns false when no invoker is visible at this width.
 */
export async function openPopover(page, id) {
  const invoker = page
    .locator(`[popovertarget="${id}"]:not([popovertargetaction="hide"])`)
    .filter({ visible: true })
    .first();
  if (!(await invoker.count())) return false;
  if (!(await invoker.isVisible())) return false;
  await invoker.scrollIntoViewIfNeeded();
  await invoker.click();
  await page.waitForFunction((id) => document.getElementById(id).matches(":popover-open"), id);
  await page.waitForFunction(() => document.getAnimations().every((a) => a.playState !== "running"));
  return true;
}

export async function closePopovers(page) {
  await page.evaluate(() => {
    for (const p of document.querySelectorAll("[popover]")) if (p.matches(":popover-open")) p.hidePopover();
  });
}

/** Saves a screenshot for the report under tests/browser/shots/ (ignored by git). */
export async function shot(page, name, options = {}) {
  const dir = path.resolve(HERE, "../shots");
  fs.mkdirSync(dir, { recursive: true });
  const file = path.join(dir, `${name.replace(/[^a-z0-9._-]+/gi, "-")}.png`);
  if (options.locator) await options.locator.screenshot({ path: file, animations: "disabled" });
  else await page.screenshot({ path: file, animations: "disabled", fullPage: Boolean(options.fullPage) });
  return file;
}

/** "vi /" style label for test titles. */
export function label(p, theme) {
  return `${p.path} ${theme}`;
}
