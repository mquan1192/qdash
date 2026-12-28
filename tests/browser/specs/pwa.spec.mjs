// PWA (R2-PLAN § 2.6, RQ-09, task R2-06). The only spec with service
// workers allowed (project `pwa`). Every case starts its own server from the
// "fresh" seed, so each has its own origin, registration and caches.
//
// - install: the worker controls the page, stores the first-load set and
//   both home pages, drops our other caches (old asset versions, old stored
//   pages); the manifest is installable (Chromium's own check) with its
//   icons and colours
// - offline: with the server gone, / and /en/ open from the store with
//   their ages and the offline banner, every feature started
// - old page: a stored page 10 minutes old never paints a value without its
//   placeholder or its age, in any frame
// - clock behind: the worker's own age of a stored page makes it old when
//   the device clock runs behind the server's
// - install again: with /sw.js warm in the HTTP cache (a 304), a new
//   registration still installs
// - scope guard: /khk/…, /api/*, non-GET, query variants and other paths
//   pass through
// - kill switch: [pwa] enabled = false removes the worker and its caches
//   (ours by exact name, never another app's), and the page stops
//   registering
// - stored pages: only a page of ours is kept, and a stored copy carries
//   the worker's own age (the worker's code in Node)
// - CSP: clean with the worker active
//
// No page.route here: routing turns the HTTP cache off, which a real
// browser has. Requests to other origins are left alone (the fixture page
// has none above the fold) and their console errors are not counted.

import fs from "node:fs";
import path from "node:path";
import vm from "node:vm";

import { expect, test } from "@playwright/test";

import { ROOT, startQdash } from "../lib/seed.mjs";
import { shot } from "../lib/page.mjs";

const MIN = 60_000;

/**
 * Polls `fn` (an async page function) until it returns true. Not
 * page.waitForFunction: that takes the promise an async function returns as
 * a truthy answer at once.
 */
async function until(page, fn, arg = null, timeout = 15_000) {
  await expect.poll(() => page.evaluate(fn, arg), { timeout, intervals: [100] }).toBe(true);
}

/** Waits until a worker controls the page and `pathname` is in qd-pages. */
async function installed(page, pathname) {
  await page.evaluate(() => navigator.serviceWorker.ready);
  await page.waitForFunction(() => Boolean(navigator.serviceWorker.controller));
  await until(page, async (p) => Boolean(await (await caches.open("qd-pages")).match(p)), pathname);
}

/** Waits for the features that show the data to start. */
async function started(page) {
  await page.waitForFunction(() => {
    const ready = (document.documentElement.dataset.qdReady || "").split(" ");
    return ["theme", "clock", "status", "today", "offline", "pwa"].every((id) => ready.includes(id));
  });
}

/** The worker's version and precache list, read from /sw.js. */
async function worker(request, base) {
  const text = await (await request.get(`${base}/sw.js`)).text();
  const version = /const VERSION ?= ?"([^"]+)";/.exec(text)[1];
  const precache = JSON.parse(/const PRECACHE ?= ?(\[[^\n]*\]);/.exec(text)[1]);
  return { text, version, precache };
}

/**
 * `script` (a worker) run in Node with an in-memory Cache Storage, for the
 * rules that need answers no qdash server gives (another program's page).
 * Returns its global scope (the script's functions), the caches as a Map
 * of name → Map of path → Response, and its event listeners.
 */
function sandbox(script, origin = "https://qdash.test") {
  const store = new Map();
  const key = (r) => new URL(typeof r === "string" ? r : r.url, origin).pathname;
  const open = async (name) => {
    if (!store.has(name)) store.set(name, new Map());
    const c = store.get(name);
    return {
      match: async (r) => c.get(key(r))?.clone(),
      put: async (r, res) => void c.set(key(r), res),
      keys: async () => [...c.keys()].map((p) => ({ url: origin + p })),
    };
  };
  const on = {};
  const ctx = {
    self: { location: { origin }, addEventListener: (type, fn) => (on[type] = fn), skipWaiting() {}, registration: { unregister: async () => true } },
    caches: { open, keys: async () => [...store.keys()], delete: async (n) => store.delete(n), has: async (n) => store.has(n) },
    URL,
    Headers,
    Response,
    setTimeout,
    clearTimeout,
  };
  vm.createContext(ctx);
  vm.runInContext(script, ctx);
  return { ctx, store, on };
}

/** A fetched answer as the worker sees it (type basic, not redirected). */
function answer(body, type = "text/html; charset=utf-8", status = 200) {
  const res = new Response(body, { status, headers: { "content-type": type, "content-encoding": "br" } });
  Object.defineProperty(res, "type", { value: "basic" });
  Object.defineProperty(res, "redirected", { value: false });
  return res;
}

const TEMPLATE = fs.readFileSync(path.join(ROOT, "web/sw.js"), "utf8");

let q = null;
test.afterEach(async () => {
  if (q) await q.stop();
  q = null;
});

test("install: the worker controls the page, stores the first-load set and the page; the manifest is installable", async ({ page }) => {
  q = await startQdash({ seed: "fresh" });
  // An asset cache and a stored page of an older release, there before the worker.
  await page.goto(`${q.base}/healthz`);
  await page.evaluate(async () => {
    await (await caches.open("qd-assets-0000000000000000")).put("/x", new Response("old"));
    await (await caches.open("qd-pages")).put("/en/", new Response("old"));
  });

  const first = await page.goto(`${q.base}/`);
  expect(first.fromServiceWorker()).toBe(false);
  await installed(page, "/");
  const reg = await page.evaluate(async () => {
    const r = await navigator.serviceWorker.getRegistration();
    return { scope: r.scope, script: r.active.scriptURL };
  });
  expect(reg).toEqual({ scope: `${q.base}/`, script: `${q.base}/sw.js` });

  const sw = await worker(page.request, q.base);
  expect(sw.version).toMatch(/^[0-9a-f]{16}$/);
  const stored = await page.evaluate(async (name) => {
    const keys = await caches.keys();
    const assets = await (await caches.open(name)).keys();
    return { keys, assets: assets.map((r) => new URL(r.url).pathname) };
  }, `qd-assets-${sw.version}`);
  expect(stored.keys.sort()).toEqual([`qd-assets-${sw.version}`, "qd-pages"]);
  for (const url of sw.precache) expect(stored.assets, url).toContain(url);
  // Both home pages are stored by the new worker, the old copy of /en/
  // (not open) replaced (R2-sec m3).
  const lang = (p) =>
    page.evaluate(async (p) => {
      const hit = await (await caches.open("qd-pages")).match(p);
      return hit ? (/<html lang="(\w+)"/.exec(await hit.text()) || [null, "old"])[1] : null;
    }, p);
  await expect.poll(() => lang("/en/")).toBe("en");
  expect(await lang("/")).toBe("vi");
  // the first-load set is the page's: stylesheet, main.js, every modulepreload
  const own = await page.evaluate(() =>
    [
      ...document.querySelectorAll('link[rel="stylesheet"], link[rel="modulepreload"], script[type="module"]'),
    ].map((el) => new URL(el.href || el.src).pathname),
  );
  for (const url of own) expect(sw.precache, url).toContain(url);

  // /sw.js: a script under the worker's own policy, revalidated, scope not widened
  const head = (await page.request.get(`${q.base}/sw.js`)).headers();
  expect(head["content-type"]).toBe("text/javascript; charset=utf-8");
  expect(head["cache-control"]).toBe("no-cache");
  expect(head["content-security-policy"]).toBe("default-src 'none'; connect-src 'self'; frame-ancestors 'none'");
  expect(head["service-worker-allowed"]).toBeUndefined();

  // A second visit is answered by the worker.
  const again = await page.reload();
  expect(again.fromServiceWorker()).toBe(true);
  await started(page);

  // Installability: Chromium's own check and the manifest it parsed.
  const cdp = await page.context().newCDPSession(page);
  const { installabilityErrors } = await cdp.send("Page.getInstallabilityErrors");
  expect(installabilityErrors).toEqual([]);
  const { errors, data } = await cdp.send("Page.getAppManifest");
  expect(errors).toEqual([]);
  const m = JSON.parse(data);
  expect(m).toMatchObject({ start_url: "/", scope: "/", id: "/", display: "standalone" });
  const icons = m.icons.map((i) => `${i.sizes} ${i.purpose || "any"} ${i.type}`);
  for (const want of ["192x192 any image/png", "512x512 any image/png", "512x512 maskable image/png"]) {
    expect(icons).toContain(want);
  }
  for (const icon of m.icons) {
    const res = await page.request.get(new URL(icon.src, q.base).href);
    expect(res.status(), icon.src).toBe(200);
  }
  // Colours: the manifest's is the light page's; dark pages set their own.
  for (const [theme, colour] of [
    ["light", m.theme_color],
    ["dark", "#060c10"],
  ]) {
    await page.evaluate((t) => localStorage.setItem("qdash:theme", t), theme);
    await page.reload();
    await started(page);
    await expect(page.locator('meta[name="theme-color"]')).toHaveAttribute("content", colour);
  }
  expect(m.theme_color).toBe("#b5d6da");
  expect(m.background_color).toBe("#b5d6da");
});

test("install again: with /sw.js warm in the HTTP cache, a new registration still installs (R2-sec M1)", async ({ page }) => {
  q = await startQdash({ seed: "fresh" });
  await page.goto(`${q.base}/`);
  await installed(page, "/");
  const sw = await worker(page.request, q.base);
  // The registration goes (by hand, or the browser's storage cleanup) while
  // the browser keeps /sw.js: the next register() revalidates it (304), and
  // the browser installs from its stored copy with the 304's headers merged
  // in. Before the fix that copy carried the policy of ordinary answers,
  // the install's addAll was refused and the registration was dropped.
  await page.evaluate(async () => {
    await (await navigator.serviceWorker.getRegistration()).unregister();
    for (const name of await caches.keys()) await caches.delete(name);
  });
  await page.reload();
  await until(
    page,
    async ({ name, want }) => {
      const reg = await navigator.serviceWorker.getRegistration();
      if (!reg?.active || !(await caches.has(name))) return false;
      const have = (await (await caches.open(name)).keys()).map((r) => new URL(r.url).pathname);
      return want.every((url) => have.includes(url));
    },
    { name: `qd-assets-${sw.version}`, want: sw.precache },
  );
});

test("offline: / and /en/ open from the store with their ages and the offline banner", async ({ page }) => {
  q = await startQdash({ seed: "fresh" });
  const origin = q.base;
  for (const p of ["/", "/en/"]) {
    await page.goto(`${origin}${p}`);
    await installed(page, p);
    await started(page);
  }
  // The device goes offline and the server is gone too.
  await q.stop();
  q = null;
  await page.context().setOffline(true);

  for (const [p, lang] of [
    ["/", "vi"],
    ["/en/", "en"],
  ]) {
    const res = await page.goto(`${origin}${p}`);
    expect(res.fromServiceWorker(), p).toBe(true);
    await expect(page.locator("html")).toHaveAttribute("lang", lang);
    await started(page);
    expect(await page.evaluate(() => document.documentElement.dataset.shell), "a page seconds old is not old").toBeUndefined();
    await expect(page.locator('[data-qd="offline"]'), p).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.dataset.qdFailed), p).toBe("");
    // the weather block: its value and its age line, as stored
    const wx = page.locator('.wxnow[data-qd-src="weather"]');
    await expect(wx).toHaveAttribute("data-state", /fresh|stale/);
    await expect(wx.locator("[data-qd-text=temp]")).toBeVisible();
    await expect(wx.locator("[data-qd-text=temp]")).not.toHaveText("");
    await expect(wx.locator(".live__age")).not.toHaveText("");
  }
  await page.context().setOffline(false);
});

test("old page: a stored page 10 minutes old never paints a value without its placeholder or age", async ({ page }) => {
  q = await startQdash({ seed: "fresh" });
  await page.goto(`${q.base}/`);
  await installed(page, "/");
  await started(page);
  const origin = q.base;
  await q.stop();
  q = null;

  // Every frame until 8 s: no live block that has not been aged shows a value.
  await page.addInitScript(() => {
    const rec = (window.__qdPaint = { frames: 0, held: 0, bad: [] });
    const check = () => {
      for (const node of document.querySelectorAll("[data-qd-src]")) {
        if (node.hasAttribute("data-qd-aged")) continue;
        for (const el of node.querySelectorAll("[data-qd-text]")) {
          if (el.closest("[data-qd-src]") !== node || !el.textContent.trim()) continue;
          rec.held += 1;
          if (el.checkVisibility({ visibilityProperty: true }) && el.getClientRects().length)
            rec.bad.push(`${node.dataset.qdSrc} ${el.dataset.qdText}="${el.textContent.trim()}" frame ${rec.frames}`);
        }
      }
    };
    const step = () => {
      if (document.body) {
        rec.frames += 1;
        check();
      }
      if (performance.now() < 8000) requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  });
  await page.clock.setFixedTime(new Date(Date.now() + 10 * MIN));
  const res = await page.goto(`${origin}/`);
  expect(res.fromServiceWorker()).toBe(true);
  await expect(page.locator("html")).toHaveAttribute("data-shell", "old");
  await started(page);
  await page.waitForFunction(() => performance.now() > 8000);
  const paint = await page.evaluate(() => window.__qdPaint);
  expect(paint.frames).toBeGreaterThan(10);
  expect(paint.held, "stored values were checked before ageing").toBeGreaterThan(0);
  expect(paint.bad, "values painted before their age was known").toEqual([]);

  // After ageing: each block's state follows its own data plus the page's 10 minutes.
  const blocks = await page.evaluate(() =>
    [...document.querySelectorAll("[data-qd-src][data-qd-aged]")].map((n) => {
      const foot = [...n.querySelectorAll("[data-qd-age]")].find((f) => f.closest("[data-qd-src]") === n);
      return { src: n.dataset.qdSrc, state: n.dataset.state, age: foot?.dataset.ageS, stale: foot?.dataset.staleS };
    }),
  );
  expect(blocks.length).toBeGreaterThan(3);
  for (const b of blocks) {
    if (b.age && b.stale && Number(b.age) + 600 > Number(b.stale)) expect(b.state, b.src).not.toBe("fresh");
  }
  await expect(page.locator('[data-qd="offline"]')).toBeVisible();
  // the day may have changed: no occasion effect layer (it exists only on an effect day)
  expect(
    await page.evaluate(() => {
      const fx = document.querySelector(".scene__fx");
      return !fx || getComputedStyle(fx).display === "none" || getComputedStyle(fx).visibility === "hidden";
    }),
  ).toBe(true);
  await shot(page, "pwa-old-page-390");
});

test("scope guard: other apps, /api/* and non-GET requests pass through the worker", async ({ page }) => {
  q = await startQdash({ seed: "fresh" });
  await page.goto(`${q.base}/`);
  await installed(page, "/");

  const through = async (url, init = {}) => {
    const [res] = await Promise.all([
      page.waitForResponse((r) => r.url() === new URL(url, q.base).href),
      page.evaluate(([u, i]) => fetch(u, i).then((r) => r.status), [url, init]),
    ]);
    return res.fromServiceWorker();
  };
  expect(await through("/api/status"), "/api/status").toBe(false);
  expect(await through("/api/today?lang=vi"), "/api/today").toBe(false);
  expect(await through("/api/csp-report", { method: "POST", body: "{}" }), "POST").toBe(false);
  expect(await through("/healthz"), "/healthz").toBe(false);
  expect(await through("/khk/app.js"), "/khk/*").toBe(false);
  const css = await page.evaluate(() => new URL(document.querySelector('link[rel="stylesheet"]').href).pathname);
  expect(await through(css), css).toBe(true);
  expect(await through("/manifest.webmanifest"), "fixed name").toBe(true);
  // R2-sec n1: a query variant of a file goes to the network and is not stored.
  const entries = () => page.evaluate(async () => {
    let n = 0;
    for (const name of await caches.keys()) n += (await (await caches.open(name)).keys()).length;
    return n;
  });
  const before = await entries();
  for (let i = 0; i < 3; i++) expect(await through(`${css}?v=${i}`), `${css}?v=${i}`).toBe(false);
  expect(await through("/manifest.webmanifest?x=1"), "fixed name with a query").toBe(false);
  expect(await entries()).toBe(before);

  for (const p of ["/khk/", "/luat/x", "/chung-khoan/", "/no-such-page"]) {
    const res = await page.goto(`${q.base}${p}`);
    expect(res.fromServiceWorker(), p).toBe(false);
  }
  const home = await page.goto(`${q.base}/en/`);
  expect(home.fromServiceWorker()).toBe(true);
});

test("kill switch: [pwa] enabled = false removes the worker and its caches", async ({ page }) => {
  q = await startQdash({ seed: "fresh", config: "[pwa]\nenabled = true" });
  await page.goto(`${q.base}/`);
  await installed(page, "/");
  await started(page);
  // Caches of the origin's other apps, whatever their names (R2-sec n4).
  const foreign = ["qd-khk", "qd-assets-old", "luat"];
  await page.evaluate(async (names) => {
    for (const name of names) await (await caches.open(name)).put("/x", new Response("theirs"));
  }, foreign);
  const ours = (k) => /^qd-(pages|assets-([0-9a-f]{16}|dev))$/.test(k);

  const file = path.join(q.data, "qdash.toml");
  fs.writeFileSync(file, fs.readFileSync(file, "utf8").replace("[pwa]\nenabled = true", "[pwa]\nenabled = false"));
  await expect
    .poll(async () => (await (await fetch(`${q.base}/`)).text()).includes(" data-pwa"), { timeout: 15_000 })
    .toBe(false);
  expect(await (await fetch(`${q.base}/sw.js`)).text()).toContain("self.registration.unregister()");

  // The browser's own update check gets the worker that removes itself.
  await page.evaluate(async () => (await navigator.serviceWorker.getRegistration()).update());
  await until(page, async () => (await navigator.serviceWorker.getRegistrations()).length === 0);
  const left = async () => (await page.evaluate(() => caches.keys())).sort();
  await expect.poll(left).toEqual([...foreign].sort());
  // and the page no longer registers one
  await page.reload();
  await expect(page.locator("html")).not.toHaveAttribute("data-pwa", /.*/);
  await started(page);
  await page.waitForTimeout(1500);
  expect(await page.evaluate(async () => (await navigator.serviceWorker.getRegistrations()).length)).toBe(0);
  // the page's own clean-up (features/pwa.js) leaves them too
  expect(await left()).toEqual([...foreign].sort());
  expect((await left()).some(ours)).toBe(false);
});

test("stored pages: only a page of ours is kept offline (R2-sec n4)", async () => {
  const { ctx, store } = sandbox(TEMPLATE);
  const ours = '<!doctype html>\n<html lang="vi" data-theme="light" data-pwa data-rendered="1"><head>';
  await ctx.store("/", answer(ours));
  const kept = store.get("qd-pages").get("/");
  expect(await kept.text()).toBe(ours);
  expect(kept.headers.get("content-encoding"), "the stored body is decoded").toBeNull();
  // Not ours: another program's page, data-pwa only in the body, not HTML, not 200.
  for (const [what, res] of [
    ["a page of something in front", answer('<!doctype html><html lang="en"><title>Sign in</title>')],
    ["data-pwa outside <html>", answer('<html lang="vi"><body data-pwa><p data-pwa>')],
    ["data-pwa as part of a name", answer('<html data-pwa-x="1">')],
    ["not HTML", answer('<html data-pwa>', "text/plain")],
    ["not a 200", answer('<html data-pwa>', "text/html", 203)],
  ]) {
    await ctx.store("/en/", res);
    expect(store.get("qd-pages").has("/en/"), what).toBe(false);
  }
});

test("stored pages: the worker marks a stored copy with its own age (R2-sec m1)", async () => {
  const { ctx, store } = sandbox(TEMPLATE);
  const html = '<!doctype html>\n<html lang="vi" data-pwa data-rendered="1">';
  await ctx.store("/", answer(html));
  const pages = store.get("qd-pages");
  const at = Number(pages.get("/").headers.get("x-qd-stored"));
  expect(Math.abs(at - Date.now())).toBeLessThan(5_000);
  const tag = async (stamp) => {
    const res = pages.get("/");
    const headers = new Headers(res.headers);
    if (stamp === null) headers.delete("x-qd-stored");
    else headers.set("x-qd-stored", String(stamp));
    pages.set("/", new Response(html, { headers }));
    return /<html[^>]*>/.exec(await (await ctx.kept("/")).text())[0];
  };
  const now = Date.now();
  // seconds old: its age, not old
  expect(await tag(now - 5_000)).toMatch(/^<html data-stored-s="[5-9]" lang="vi" data-pwa/);
  // 10 minutes old by this device's clock, whatever the server's clock said
  expect(await tag(now - 600_000)).toMatch(/^<html data-stored-s="60\d" data-shell="old" lang/);
  // unknown age (no stamp, or the clock went back since): old
  expect(await tag(null)).toBe('<html data-shell="old" lang="vi" data-pwa data-rendered="1">');
  expect(await tag(now + 3_600_000)).toBe('<html data-shell="old" lang="vi" data-pwa data-rendered="1">');
  expect(await ctx.kept("/en/")).toBeUndefined();
});

test("clock behind: a page the worker stored 10 minutes ago is old though the device clock is an hour behind (R2-sec m1)", async ({ page }) => {
  q = await startQdash({ seed: "fresh" });
  await page.goto(`${q.base}/`);
  await installed(page, "/");
  await started(page);
  const origin = q.base;
  await q.stop();
  q = null;
  // Ten minutes pass for this device: the worker's stamp on the stored page
  // moves back by 10 minutes (the worker's own clock is not shifted here).
  await page.evaluate(async (ms) => {
    const cache = await caches.open("qd-pages");
    const res = await cache.match("/");
    const headers = new Headers(res.headers);
    headers.set("x-qd-stored", String(Number(headers.get("x-qd-stored")) - ms));
    await cache.put("/", new Response(await res.text(), { headers }));
  }, 10 * MIN);
  // The page's clock runs 50 minutes behind the time the server rendered it.
  await page.clock.setFixedTime(new Date(Date.now() - 50 * MIN));
  const res = await page.goto(`${origin}/`);
  expect(res.fromServiceWorker()).toBe(true);
  await expect(page.locator("html")).toHaveAttribute("data-shell", "old");
  const storedS = Number(await page.locator("html").getAttribute("data-stored-s"));
  expect(storedS).toBeGreaterThanOrEqual(600);
  expect(storedS).toBeLessThan(700);
  await started(page);
  const blocks = await page.evaluate(() =>
    [...document.querySelectorAll("[data-qd-src][data-qd-aged]")].map((n) => {
      const foot = [...n.querySelectorAll("[data-qd-age]")].find((f) => f.closest("[data-qd-src]") === n);
      return { src: n.dataset.qdSrc, state: n.dataset.state, age: foot?.dataset.ageS, stale: foot?.dataset.staleS };
    }),
  );
  expect(blocks.length).toBeGreaterThan(3);
  for (const b of blocks) {
    if (b.age && b.stale && Number(b.age) + storedS > Number(b.stale)) expect(b.state, b.src).not.toBe("fresh");
  }
  // Ages count from the worker's stamp: the weather block says its stored
  // age plus the 10 minutes, not the age it had when it was stored.
  const wx = page.locator('.wxnow[data-qd-src="weather"]');
  const mins = Math.floor((Number(await wx.locator("[data-qd-age]").first().getAttribute("data-age-s")) + storedS) / 60);
  await expect(wx.locator(".live__age")).toHaveText(new RegExp(`\\b(${mins}|${mins + 1}) phút`));
});

test("csp: clean with the worker active", async ({ page }) => {
  q = await startQdash({ seed: "fresh" });
  const origin = new URL(q.base).origin;
  const problems = [];
  page.on("console", (msg) => {
    const where = msg.location().url || "";
    if (msg.type() === "error" && (!where || where.startsWith(origin))) problems.push(`console error: ${msg.text()} (${where})`);
  });
  page.on("pageerror", (err) => problems.push(`uncaught: ${err.message}`));
  await page.addInitScript(() => {
    window.__qdCsp = [];
    document.addEventListener("securitypolicyviolation", (e) => {
      window.__qdCsp.push(`${e.violatedDirective} blocked ${e.blockedURI || "inline"} at ${e.sourceFile}:${e.lineNumber}`);
    });
  });
  await page.goto(`${q.base}/`);
  await installed(page, "/");
  for (const p of ["/", "/en/"]) {
    const res = await page.goto(`${q.base}${p}`);
    expect(res.fromServiceWorker(), p).toBe(true);
    expect(res.headers()["content-security-policy"]).toContain("trusted-types qdash-sw");
    await started(page);
    await page.waitForTimeout(2000);
    expect(await page.evaluate(() => window.__qdCsp), p).toEqual([]);
    expect(await page.evaluate(() => document.documentElement.dataset.qdFailed), p).toBe("");
  }
  expect(problems).toEqual([]);
});
