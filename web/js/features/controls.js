// Control sheet (A12; owner task R1-15): "Làm mới dữ liệu" re-reads every
// /api/* endpoint the page polls (core/api.js readAll; qdash answers from
// memory, so no upstream call starts) and "Lên đầu trang" scrolls up,
// smoothly only under data-motion="full". Theme, effects, mascot and search
// have their own modules. Without script both are a plain form and link.

import { readAll } from "../core/api.js";
import { island, one, text } from "../core/dom.js";
import { allows } from "../core/motion.js";

export function init({ nodes }) {
  for (const sheet of nodes) {
    const status = one('[data-act="status"]', sheet);
    one('form[data-act="refresh"]', sheet)?.addEventListener("submit", (event) => {
      event.preventDefault();
      readAll();
      text(status, island().chrome?.refreshed || "");
    });
    one('[data-act="top"]', sheet)?.addEventListener("click", (event) => {
      event.preventDefault();
      if (sheet.matches(":popover-open")) sheet.hidePopover();
      window.scrollTo({ top: 0, behavior: allows("decorative") ? "smooth" : "instant" });
      if (window.location.hash) history.replaceState(null, "", window.location.pathname + window.location.search);
    });
    sheet.addEventListener("toggle", (event) => {
      if (event.newState === "closed") text(status, "");
    });
  }
}
