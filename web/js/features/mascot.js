// Mascot switch (A13; owner task R1-15): hides the zodiac mascot of the
// Today card, remembered as qdash:mascot = "off" (no key: shown). boot.js
// writes <html data-mascot="off"> before the first frame; this module keeps
// the switch, the attribute and other tabs in step.

import { root } from "../core/dom.js";
import { get, remove, set } from "../core/store.js";

const on = () => get("mascot") !== "off";

export function init({ nodes }) {
  const show = () => {
    if (on()) delete root.dataset.mascot;
    else root.dataset.mascot = "off";
    for (const b of nodes) b.setAttribute("aria-pressed", String(on()));
  };
  for (const b of nodes) {
    b.addEventListener("click", () => {
      if (on()) set("mascot", "off");
      else remove("mascot");
      show();
    });
  }
  window.addEventListener("storage", (event) => {
    if (event.key === "qdash:mascot") show();
  });
  show();
}
