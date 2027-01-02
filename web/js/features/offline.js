// Offline banner (R1-02): shown while /api/* cannot be reached (a request
// failed without an answer, core/api.js) or the browser says it is
// offline; hidden at the next answer. The cards keep their data and keep
// ageing (core/live.js), so a value past its stale limit gets its badge.
// "Thử kết nối lại" re-reads every endpoint now. <html data-offline> is
// set while the banner shows, <html data-no-net> while the browser itself
// has no connection: with only this server away, Google still answers.

import { isReachable, onReach, readAll } from "../core/api.js";
import { root } from "../core/dom.js";

export function init({ nodes }) {
  const banner = nodes[0];
  if (!banner) return;
  let reach = isReachable();
  const show = () => {
    const off = !reach || !navigator.onLine;
    banner.hidden = !off;
    root.toggleAttribute("data-offline", off);
    root.toggleAttribute("data-no-net", !navigator.onLine);
  };
  const stop = onReach((on) => {
    reach = on;
    show();
  });
  const onLine = () => {
    show();
    if (navigator.onLine) readAll(true);
  };
  window.addEventListener("online", onLine);
  window.addEventListener("offline", show);
  banner.querySelector("[data-qd-reconnect]")?.addEventListener("click", () => {
    if (!readAll()) show();
  });
  show();
  return () => {
    stop();
    window.removeEventListener("online", onLine);
    window.removeEventListener("offline", show);
  };
}
