// The "Chữ to" switch of the header (owner, 25/12/2026): bigger text on this
// device only, remembered as qdash:big. boot.js sets <html data-big> before
// the first paint; the sizes are in css/desk.css. Without script the
// attribute is missing and the switch is not shown.

import { root } from "../core/dom.js";
import { get, remove, set } from "../core/store.js";

export function init({ nodes }) {
  const show = () => {
    const on = get("big") === "on";
    root.dataset.big = on ? "on" : "off";
    for (const b of nodes) b.setAttribute("aria-checked", String(on));
  };
  for (const b of nodes) {
    b.addEventListener("click", () => {
      if (b.getAttribute("aria-checked") === "true") remove("big");
      else set("big", "on");
      // without storage the choice still holds for this page
      const on = b.getAttribute("aria-checked") !== "true";
      root.dataset.big = on ? "on" : "off";
      for (const n of nodes) n.setAttribute("aria-checked", String(on));
    });
  }
  window.addEventListener("storage", (event) => {
    if (event.key === "qdash:big") show();
  });
  show();
}
