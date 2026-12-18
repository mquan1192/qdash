// Đu đỉnh (B7; R1-12; layout v3): the large card on the markets page and
// the zone of the overview. The server renders both complete; this module
// (started when one of them scrolls into view)
//  - keeps data-age (the age class) and the video link in step with the
//    text core/live.js writes (the id and the class arrive as text);
//  - pulses the nodes once per new video id, remembered in this browser
//    (qdash:dudinh-seen): a ring under data-motion="full", a fade under
//    "reduced", nothing with effects off (the id is still remembered, so
//    turning effects on later does not replay an old video). A video older
//    than three days is never "new".
// The endpoint is read by features/prices.js when the page has prices;
// without them this module reads it itself (one poller per endpoint).

import { island } from "../core/dom.js";
import { watch } from "../core/live.js";
import { allows } from "../core/motion.js";
import { get, set } from "../core/store.js";

const KEY = "dudinh-seen";
const VIDEO_ID = /^[A-Za-z0-9_-]{11}$/;
const PULSE_MS = 2400;

/** The element of `key` that belongs to `node` itself. */
function slot(node, key) {
  for (const el of node.querySelectorAll(`[data-qd-text="${key}"]`)) if (el.closest("[data-qd-src]") === node) return el;
  return null;
}

function read(node) {
  return {
    vid: (slot(node, "vid")?.textContent || "").trim(),
    age: (slot(node, "age_class")?.textContent || "").trim(),
  };
}

function sync(node) {
  const { vid, age } = read(node);
  if (age && node.dataset.age !== age) node.dataset.age = age;
  if (!VIDEO_ID.test(vid)) return;
  const href = `https://www.youtube.com/watch?v=${vid}`;
  for (const link of node.querySelectorAll("[data-dd-video]")) {
    if (link.getAttribute("href") !== href) link.setAttribute("href", href);
  }
}

function pulse(nodes) {
  const shown = nodes.find((n) => n.dataset.state === "fresh" || n.dataset.state === "stale");
  if (!shown) return;
  const { vid, age } = read(shown);
  if (!VIDEO_ID.test(vid) || get(KEY) === vid) return;
  set(KEY, vid);
  if (age === "older" || !allows("fade")) return;
  for (const node of nodes) {
    node.classList.remove("dd--pulse");
    // restart the animation when a second new video arrives while one plays
    void node.offsetWidth;
    node.classList.add("dd--pulse");
    clearTimeout(node._qdPulse);
    node._qdPulse = setTimeout(() => node.classList.remove("dd--pulse"), PULSE_MS);
  }
}

export function init({ nodes }) {
  if (!nodes.length) return undefined;
  const check = () => {
    nodes.forEach(sync);
    pulse(nodes);
  };
  const observer = new MutationObserver(check);
  for (const node of nodes) {
    for (const key of ["vid", "age_class"]) {
      const el = slot(node, key);
      if (el) observer.observe(el, { childList: true, characterData: true, subtree: true });
    }
    observer.observe(node, { attributes: true, attributeFilter: ["data-state"] });
  }
  check();
  let stop = null;
  const m = island().markets;
  if (m && m.url && !document.querySelector('[data-qd="prices"]')) {
    stop = watch(m.url, m.every_s || 300, { dudinh: "dudinh" }, document);
  }
  return () => {
    observer.disconnect();
    stop?.();
  };
}
