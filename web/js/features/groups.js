// Group headers (A15). The server prints each group's header as a
// <details> disclosure, which works without script. Here it becomes a
// heading with a button (aria-expanded) of the same look; the section's
// cards hide while it is collapsed (data-closed on the section, cards.css).
// "qdash:groups" lists the collapsed group ids: written only after the user
// collapses a group (an open group leaves no trace), read again on the next
// visit. From 1000 px a page has no collapse (owner, 30/12/2026): the heading
// is its title alone and a remembered collapse waits for a narrow window.

import { get, set } from "../core/store.js";

const KEY = "groups";

function collapsed() {
  try {
    const list = JSON.parse(get(KEY) || "[]");
    return Array.isArray(list) ? list.filter((x) => typeof x === "string") : [];
  } catch {
    return [];
  }
}

function remember(id, open) {
  const now = new Set(collapsed());
  if (open) {
    if (!now.delete(id)) return;
  } else {
    now.add(id);
  }
  set(KEY, JSON.stringify(Array.from(now)));
}

const wide = window.matchMedia("(min-width: 1000px)");

/** <details><summary>chev h2 rule</summary></details> → <div><h2><button>chev title</button></h2> rule</div>; wide: <h2>title</h2> */
function upgrade(fold, open) {
  const summary = fold.querySelector(":scope > summary");
  const h2 = summary?.querySelector("h2");
  if (!h2) return null;
  const head = document.createElement("div");
  head.className = "group__head group__fold";
  head.dataset.group = fold.dataset.group;
  const button = document.createElement("button");
  button.type = "button";
  button.className = "group__toggle";
  button.setAttribute("aria-expanded", String(open));
  const chev = summary.querySelector(".group__chev");
  if (chev) button.append(chev);
  const title = [...h2.childNodes];
  const place = () => {
    if (!wide.matches) button.append(...title);
    h2.replaceChildren(...(wide.matches ? title : [button]));
  };
  place();
  wide.addEventListener("change", place);
  head.append(h2, ...summary.childNodes);
  fold.replaceWith(head);
  return button;
}

export function init({ nodes }) {
  const stored = new Set(collapsed());
  for (const fold of nodes) {
    const id = fold.dataset.group;
    if (!id || fold.tagName !== "DETAILS") continue;
    const section = fold.parentElement;
    const open = fold.open && !stored.has(id);
    const button = upgrade(fold, open);
    if (!button) continue;
    // cards.css hides the section's cards on data-closed
    section?.toggleAttribute("data-closed", !open);
    button.addEventListener("click", () => {
      const next = button.getAttribute("aria-expanded") !== "true";
      button.setAttribute("aria-expanded", String(next));
      section?.toggleAttribute("data-closed", !next);
      remember(id, next);
    });
  }
}
