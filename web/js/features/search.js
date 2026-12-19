// Search dialog, the opener (A3, A8, A12; R1-15, R2-07). Google only (owner,
// 18/12/2026): the form is a plain GET in a new tab and the popover opens
// without script. This adds Ctrl/⌘ K and "/" (outside a text field), the
// control sheet's row, focus back to whoever opened the dialog, and closes
// the dialog after a search. The list of the command palette is
// features/palette.js, loaded at the first interaction; without it the
// dialog is the plain form.

import { all, one } from "../core/dom.js";

function visible(el) {
  return Boolean(el && el.isConnected && el.checkVisibility?.({ visibilityProperty: true }));
}

/** A field where "/" is text, not the shortcut. */
function typing(el) {
  return Boolean(el?.closest?.("input, textarea, select, [contenteditable]:not([contenteditable=false])"));
}

export function init({ nodes }) {
  const dialog = nodes[0];
  const input = one(".srch__q", dialog);
  const form = one("form", dialog);
  if (!dialog || !input || !form) return undefined;
  let opener = null;

  const isOpen = () => dialog.matches(":popover-open");
  const open = (from) => {
    if (isOpen()) return;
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
      // (and may come after the first keys: never select what was typed)
      if (!dialog.contains(document.activeElement)) {
        input.focus();
        input.select();
      }
      return;
    }
    const back = opener;
    opener = null;
    const a = document.activeElement;
    // a palette row may have moved focus on purpose (a calendar day)
    if (a && a !== document.body && !dialog.contains(a)) return;
    // The opener may sit in the control sheet, now closed: the sheet's
    // header button stands in for it.
    const target = visible(back)
      ? back
      : all('[popovertarget="qd-controls"]:not([popovertargetaction="hide"])').find(visible);
    target?.focus({ preventScroll: true });
  });

  // The results open in a new tab; the dialog closes and forgets the query.
  form.addEventListener("submit", () => {
    setTimeout(() => {
      dialog.hidePopover();
      input.value = "";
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
    if (event.altKey || event.defaultPrevented) return;
    const a = document.activeElement;
    const from = a && a !== document.body ? a : null;
    if (event.key === "/" && !event.ctrlKey && !event.metaKey && !isOpen() && !typing(event.target)) {
      event.preventDefault();
      open(from);
      return;
    }
    if (!(event.ctrlKey || event.metaKey) || event.shiftKey || event.key.toLowerCase() !== "k") return;
    event.preventDefault();
    if (isOpen()) dialog.hidePopover();
    else open(from);
  };
  document.addEventListener("keydown", onKey);
  return () => document.removeEventListener("keydown", onKey);
}
