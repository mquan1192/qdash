// Search dialog (A3, A8, A12; owner task R1-15). Google only (owner,
// 18/12/2026): the form is a plain GET in a new tab and the popover opens
// without script. This adds Ctrl/⌘ K, focus back to whoever opened the
// dialog (also when it came from the control sheet or the key), and a
// filter over the apps and shortcuts already on the page: typing lists the
// matches as links; Enter still searches the web, ↓ moves into the list.

import { all, island, one } from "../core/dom.js";

const MAX_HITS = 6;

/** Lower case without accents, so "tu vi" finds "Tử Vi". */
function fold(s) {
  return String(s)
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .replace(/đ/gi, "d")
    .toLowerCase()
    .trim();
}

/** Every app tile and shortcut of the page, once, with its group's heading. */
function collect() {
  const words = island().chrome || {};
  const seen = new Set();
  const out = [];
  const add = (a, name, group) => {
    const label = (name || "").trim();
    if (!label || !a.href || seen.has(a.href)) return;
    seen.add(a.href);
    out.push({ href: a.href, name: label, group: (group || "").trim(), key: fold(label) });
  };
  // apps (#apps), then the Shortcut zone: named tiles and logo-only links
  for (const a of all("#apps a.tile__link, #shortcuts a.tile__link")) {
    add(a, one(".tile__name", a)?.textContent, a.closest(".lz")?.querySelector(".lz__t")?.textContent || words.apps);
  }
  for (const a of all("#shortcuts a.sc__a")) {
    add(a, a.getAttribute("aria-label"), a.closest(".sc__icons")?.querySelector(".lz__t")?.textContent || words.links);
  }
  return out;
}

function hit(item) {
  const li = document.createElement("li");
  const a = document.createElement("a");
  a.className = "srch__hit";
  a.href = item.href;
  const b = document.createElement("b");
  b.textContent = item.name;
  a.append(b);
  if (item.group) {
    const small = document.createElement("small");
    small.textContent = item.group;
    a.append(small);
  }
  li.append(a);
  return li;
}

function visible(el) {
  return Boolean(el && el.isConnected && el.checkVisibility?.({ visibilityProperty: true }));
}

export function init({ nodes }) {
  const dialog = nodes[0];
  const input = one(".srch__q", dialog);
  const list = one(".srch__hits", dialog);
  const form = one("form", dialog);
  if (!dialog || !input || !list || !form) return undefined;
  let items = null;
  let opener = null;

  let shown = null;
  const filter = () => {
    const q = fold(input.value);
    // same query: keep the list (and a result that has focus)
    if (q === shown) return;
    shown = q;
    const found = [];
    if (q) {
      items ??= collect();
      for (const it of items) {
        if (it.key.includes(q)) found.push(it);
        if (found.length === MAX_HITS) break;
      }
    }
    list.replaceChildren(...found.map(hit));
    list.hidden = found.length === 0;
  };

  const open = (from) => {
    if (dialog.matches(":popover-open")) return;
    opener = from || null;
    dialog.showPopover();
  };

  dialog.addEventListener("beforetoggle", (event) => {
    if (event.newState === "open" && !opener) {
      const a = document.activeElement;
      opener = a && a !== document.body && !dialog.contains(a) ? a : null;
    }
  });
  dialog.addEventListener("toggle", (event) => {
    if (event.newState === "open") {
      // autofocus already put focus in the field; this event comes later
      // and must not take focus back from a result the user moved to
      if (!dialog.contains(document.activeElement)) {
        input.focus();
        input.select();
      }
      filter();
      return;
    }
    const back = opener;
    opener = null;
    const a = document.activeElement;
    if (a && a !== document.body && !dialog.contains(a)) return;
    // The opener may sit in the control sheet, now closed: the sheet's
    // header button stands in for it.
    const target = visible(back)
      ? back
      : all('[popovertarget="qd-controls"]:not([popovertargetaction="hide"])').find(visible);
    target?.focus({ preventScroll: true });
  });

  input.addEventListener("input", filter);
  input.addEventListener("keydown", (event) => {
    if (event.key === "ArrowDown" && !list.hidden) {
      event.preventDefault();
      one("a", list)?.focus();
    }
  });
  list.addEventListener("keydown", (event) => {
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
    const links = all("a", list);
    const i = links.indexOf(document.activeElement);
    if (i < 0) return;
    event.preventDefault();
    const next = event.key === "ArrowDown" ? links[i + 1] : links[i - 1];
    (next || (event.key === "ArrowUp" ? input : links[i])).focus();
  });
  // The results open in a new tab; the dialog closes and forgets the query.
  form.addEventListener("submit", () => {
    setTimeout(() => {
      dialog.hidePopover();
      input.value = "";
      filter();
    }, 0);
  });

  // From the control sheet: close the sheet first, focus goes back to its
  // button afterwards (without script the dialog opens over the sheet).
  for (const b of all('[data-act="search"]')) {
    b.addEventListener("click", (event) => {
      event.preventDefault();
      const sheet = b.closest("[popover]");
      const header = all('[popovertarget="qd-controls"]:not([popovertargetaction="hide"])').find(visible);
      if (sheet?.matches(":popover-open")) sheet.hidePopover();
      open(header || b);
    });
  }

  const onKey = (event) => {
    if (!(event.ctrlKey || event.metaKey) || event.altKey || event.shiftKey) return;
    if (event.key.toLowerCase() !== "k") return;
    event.preventDefault();
    if (dialog.matches(":popover-open")) dialog.hidePopover();
    else {
      const a = document.activeElement;
      open(a && a !== document.body ? a : null);
    }
  };
  document.addEventListener("keydown", onKey);
  return () => document.removeEventListener("keydown", onKey);
}
