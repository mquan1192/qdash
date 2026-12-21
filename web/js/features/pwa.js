// Service worker registration (R2-PLAN § 2.6, RQ-09): after load, only when
// <html data-pwa> is present, through the Trusted Types policy qdash-sw that
// accepts /sw.js alone (RQ-06 D6). No install prompt of our own.
// Without data-pwa ([pwa] enabled = false) a worker of ours that is still
// installed is removed with its caches; /sw.js then also answers a worker
// that removes itself, for browsers that never open this page again.

import { root } from "../core/dom.js";

const WORKER = "/sw.js";
// Our cache names, exactly (the other apps of the origin share Cache Storage).
const OURS = /^qd-(pages|assets-([0-9a-f]{16}|dev))$/;

function workerUrl() {
  const tt = window.trustedTypes;
  if (!tt) return WORKER;
  const policy = tt.createPolicy("qdash-sw", {
    createScriptURL: (url) => {
      if (url === WORKER) return url;
      throw new TypeError("unexpected worker URL");
    },
  });
  return policy.createScriptURL(WORKER);
}

async function remove(sw) {
  const reg = await sw.getRegistration("/");
  const script = reg && (reg.active || reg.waiting || reg.installing);
  if (script && new URL(script.scriptURL).pathname === WORKER) await reg.unregister();
  if (window.caches) for (const name of await caches.keys()) if (OURS.test(name)) await caches.delete(name);
}

export function init() {
  const sw = navigator.serviceWorker;
  if (!sw) return;
  if (!root.hasAttribute("data-pwa")) {
    remove(sw).catch(() => {});
    return;
  }
  const go = () => sw.register(workerUrl(), { scope: "/" }).catch(() => {});
  if (document.readyState === "complete") go();
  else window.addEventListener("load", go, { once: true });
}
