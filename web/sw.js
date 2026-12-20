// The qdash service worker (R2-PLAN § 2.6, RQ-09), served at /sw.js with
// scope "/". A template: `cargo xtask assets` writes the release version and
// the precache list (the first-load set) over the two markers below, so the
// bytes change with every release; disk mode serves "dev" and an empty list.
//
// Scope guard: the origin also serves other apps (/khk, /luat, …), so
// respondWith() is called only for a navigation to exactly / or /en/, and a
// GET without a query of /assets/* or of the three fixed names. Every other
// request, every non-GET and every cross-origin request passes through
// untouched; /api/* is never handled (no-store: the stored page already
// carries the last values with their times).

const VERSION = "__QD_VERSION__";
const PRECACHE = ["__QD_PRECACHE__"];
const ASSETS = "qd-assets-" + VERSION;
const PAGES = "qd-pages";
const HOME = ["/", "/en/"];
const FIXED = ["/favicon.ico", "/apple-touch-icon.png", "/manifest.webmanifest"];
const PAGE_WAIT_MS = 3000;
// Our cache names, exactly: Cache Storage is shared with the other apps of
// the origin, which must not use these names (R2-sec n4).
const OURS = /^qd-(pages|assets-([0-9a-f]{16}|dev))$/;

/** What this worker answers for `request`: "page", "asset", "fixed" or "". */
function route(request) {
  if (request.method !== "GET") return "";
  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return "";
  if (request.mode === "navigate") return HOME.includes(url.pathname) ? "page" : "";
  // Files are stored by their whole URL: a query variant would be a new entry.
  if (url.search) return "";
  if (url.pathname.startsWith("/assets/")) return "asset";
  return FIXED.includes(url.pathname) ? "fixed" : "";
}

// A good answer is a whole 200 from this origin that was not redirected.
const good = (res) => res.status === 200 && res.type === "basic" && !res.redirected;

self.addEventListener("install", (event) => {
  event.waitUntil(
    caches
      .open(ASSETS)
      .then((cache) => cache.addAll(PRECACHE))
      .then(() => self.skipWaiting()),
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    (async () => {
      // A new release takes over at once: the asset caches of other
      // versions go, so old and new files never mix.
      for (const name of await caches.keys()) {
        if (OURS.test(name) && name !== PAGES && name !== ASSETS) await caches.delete(name);
      }
      await self.clients.claim();
      // The home page open now was loaded before this worker: store it, so
      // the very first visit already opens offline.
      const open = new Set();
      for (const client of await self.clients.matchAll({ type: "window" })) {
        const url = new URL(client.url);
        if (url.origin === self.location.origin && HOME.includes(url.pathname)) open.add(url.pathname);
      }
      for (const path of open) {
        try {
          await store(path, await fetch(path));
        } catch {
          // offline: the next good navigation stores it
        }
      }
    })(),
  );
});

self.addEventListener("fetch", (event) => {
  const kind = route(event.request);
  if (kind === "page") event.respondWith(page(event));
  else if (kind === "asset") event.respondWith(asset(event));
  else if (kind === "fixed") event.respondWith(fixed(event));
});

/**
 * Network first: a fresh page when the server answers within 3 s; else the
 * stored copy of that language (each good 200 replaces it). The page knows
 * its own render time (<html data-rendered>), so an old copy is never shown
 * as fresh (boot.js, core/live.js).
 */
function page(event) {
  const path = new URL(event.request.url).pathname;
  const stored = () => caches.open(PAGES).then((cache) => cache.match(path, { ignoreSearch: true, ignoreVary: true }));
  let keep = null;
  const net = fetch(event.request).then((res) => {
    keep = store(path, res.clone());
    return res;
  });
  // A late answer (after the stored copy was shown) still replaces it.
  event.waitUntil(net.then(() => keep).catch(() => {}));
  return new Promise((resolve, reject) => {
    let done = false;
    const answer = (res) => {
      if (!done) {
        done = true;
        resolve(res);
      }
    };
    const timer = setTimeout(() => stored().then((hit) => hit && answer(hit)), PAGE_WAIT_MS);
    net.then(
      (res) => {
        clearTimeout(timer);
        answer(res);
      },
      async (error) => {
        clearTimeout(timer);
        const hit = await stored();
        if (hit) answer(hit);
        else if (!done) {
          done = true;
          reject(error);
        }
      },
    );
  });
}

/**
 * Stores `res` as the offline copy of `path` when it is a page of ours: a
 * good HTML answer whose <html> carries data-pwa, so an error or login page
 * of something in front of qdash is never kept (R2-sec n4).
 */
async function store(path, res) {
  if (!good(res) || !/^text\/html/i.test(res.headers.get("content-type"))) return;
  const body = await res.text();
  if (!/\sdata-pwa[\s>]/.test(/<html\b[^>]*>/i.exec(body)?.[0])) return;
  const headers = new Headers(res.headers);
  headers.delete("content-encoding");
  headers.delete("content-length");
  await (await caches.open(PAGES)).put(path, new Response(body, { headers }));
}

/** Cache first: hashed names never change; lazy modules are kept on first use. */
async function asset(event) {
  const cache = await caches.open(ASSETS);
  const hit = await cache.match(event.request);
  if (hit) return hit;
  const res = await fetch(event.request);
  if (good(res)) event.waitUntil(cache.put(event.request, res.clone()));
  return res;
}

/** Stale while revalidate: small files that rarely change. */
async function fixed(event) {
  const cache = await caches.open(ASSETS);
  const hit = await cache.match(event.request);
  const net = fetch(event.request).then((res) => {
    if (good(res)) event.waitUntil(cache.put(event.request, res.clone()));
    return res;
  });
  if (!hit) return net;
  event.waitUntil(net.catch(() => {}));
  return hit;
}
