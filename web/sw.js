// The qdash service worker (R2-PLAN § 2.6), at /sw.js with scope "/".
// `cargo xtask assets` writes the release version and the precache list
// (the first-load set) over the two markers; disk mode: "dev", none.
//
// Scope guard: the origin also serves other apps (/khk, /luat, …), so
// respondWith() runs only for a navigation to exactly / or /en/ and a GET
// without a query of /assets/* or a fixed name. Everything else, /api/*
// included, passes through untouched.

const VERSION = "__QD_VERSION__";
const PRECACHE = ["__QD_PRECACHE__"];
const ASSETS = "qd-assets-" + VERSION;
const PAGES = "qd-pages";
const HOME = ["/", "/en/"];
const FIXED = ["/favicon.ico", "/apple-touch-icon.png", "/manifest.webmanifest"];
const PAGE_WAIT_MS = 3000;
// Our caches, by exact name: the other apps share Cache Storage (R2-sec n4).
const OURS = /^qd-(pages|assets-([0-9a-f]{16}|dev))$/;

/** What this worker answers for `request`: "page", "asset", "fixed" or "". */
function route(request) {
  if (request.method !== "GET") return "";
  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return "";
  if (request.mode === "navigate") return HOME.includes(url.pathname) ? "page" : "";
  // Files are kept by their whole URL; no query variants (R2-sec n1).
  if (url.search) return "";
  if (url.pathname.startsWith("/assets/")) return "asset";
  return FIXED.includes(url.pathname) ? "fixed" : "";
}

// A whole 200 from this origin, not redirected.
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
      // A release takes over at once. Our other caches go: old files, and
      // stored pages that name them under an old policy (R2-sec m3); both
      // home pages are stored again, so the first visit opens offline.
      for (const name of await caches.keys()) if (OURS.test(name) && name !== ASSETS) await caches.delete(name);
      await self.clients.claim();
      for (const path of HOME) {
        try {
          await store(path, await fetch(path));
        } catch {}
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

/** Network first; after 3 s or on failure, the stored copy (kept()). */
function page(event) {
  const path = new URL(event.request.url).pathname;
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
    const timer = setTimeout(() => kept(path).then((hit) => hit && answer(hit)), PAGE_WAIT_MS);
    net.then(
      (res) => {
        clearTimeout(timer);
        answer(res);
      },
      async (error) => {
        clearTimeout(timer);
        const hit = await kept(path);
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
 * Keeps `res` as the offline copy of `path` if it is a page of ours: HTML
 * whose <html> has data-pwa, never another program's page (R2-sec n4).
 */
async function store(path, res) {
  if (!good(res) || !/^text\/html/i.test(res.headers.get("content-type"))) return;
  const body = await res.text();
  if (!/\sdata-pwa[\s>]/.test(/<html\b[^>]*>/i.exec(body)?.[0])) return;
  const headers = new Headers(res.headers);
  headers.delete("content-encoding");
  headers.delete("content-length");
  headers.set("x-qd-stored", Date.now());
  await (await caches.open(PAGES)).put(path, new Response(body, { headers }));
}

/**
 * The stored copy, marked (R2-sec m1): data-stored-s is its age by this
 * device's clock alone; past 120 s, or unknown, data-shell="old" too.
 */
async function kept(path) {
  const hit = await (await caches.open(PAGES)).match(path, { ignoreSearch: true, ignoreVary: true });
  if (!hit) return hit;
  const at = +hit.headers.get("x-qd-stored");
  const s = Math.round((Date.now() - at) / 1000);
  const mark = at && s >= 0 ? ` data-stored-s="${s}"${s > 120 ? ' data-shell="old"' : ""}` : ' data-shell="old"';
  return new Response((await hit.text()).replace(/<html\b/i, "$&" + mark), { headers: hit.headers });
}

/** Cache first: hashed names never change; lazy modules kept on first use. */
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
