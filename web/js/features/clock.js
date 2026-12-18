// The Today clock (A1): hours and minutes, seconds beside them, at the
// configured UTC offset. It keeps the server's time (the skew is measured
// once against data-now), ticks on the second while the tab is visible, and
// stops while it is hidden.

import { one, root, text } from "../core/dom.js";

export function init({ nodes }) {
  const clock = nodes[0];
  const hm = one('[data-qd-part="hm"]', clock);
  const sec = one('[data-qd-part="s"]', clock);
  const time = one("time", clock);
  const offsetMs = Number(clock.dataset.offset || 0) * 1000;
  const serverNow = Number(root.dataset.now || 0) * 1000;
  const skew = serverNow ? serverNow - Date.now() : 0;
  let timer = 0;

  const pad = (n) => String(n).padStart(2, "0");
  const tick = () => {
    const now = Date.now() + skew;
    const local = new Date(now + offsetMs);
    text(hm, `${pad(local.getUTCHours())}:${pad(local.getUTCMinutes())}`);
    text(sec, pad(local.getUTCSeconds()));
    if (time) time.setAttribute("datetime", new Date(now).toISOString().replace(/\.\d+Z$/, "Z"));
    clearTimeout(timer);
    if (!document.hidden) timer = setTimeout(tick, 1000 - (now % 1000) + 5);
  };
  document.addEventListener("visibilitychange", tick);
  tick();
  return () => clearTimeout(timer);
}
