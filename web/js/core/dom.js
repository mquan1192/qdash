// DOM helpers. Text only: never innerHTML or any other HTML sink (Trusted
// Types are enforced; `cargo xtask lint` rejects the sinks).

export const root = document.documentElement;

export function all(selector, scope = document) {
  return Array.from(scope.querySelectorAll(selector));
}

export function one(selector, scope = document) {
  return scope.querySelector(selector);
}

/** Is a dialog or popover open (or just one that matches `selector`)? */
export function overlayOpen(selector = "dialog[open], :popover-open") {
  try {
    return Boolean(one(selector));
  } catch {
    // a browser that does not know :popover-open has none open
    return Boolean(one("dialog[open]"));
  }
}

export function text(el, value) {
  if (el && el.textContent !== value) el.textContent = value;
}

// The number roll (core/roll.js) comes once the page has loaded and
// rested: never a first-load request, and in place long before the first
// poll can change a value. Until then a value simply changes.
let roller = null;
function warm() {
  setTimeout(() => {
    import("./roll.js").then(
      (m) => {
        roller = m;
      },
      () => {},
    );
  }, 3000);
}
if (document.readyState === "complete") warm();
else window.addEventListener("load", warm, { once: true });

/** text() for a live value: a number that changed on screen rolls into place. */
export function change(el, value) {
  if (!el || el.textContent === value) return;
  const before = el.textContent;
  el.textContent = value;
  roller?.rollFrom(el, before);
}

/** Replaces `{name}` placeholders in a server-made string (Fluent wording). */
export function fill(template, values) {
  return String(template).replace(/\{(\w+)\}/g, (m, k) => (k in values ? String(values[k]) : m));
}

/** The JSON island the server rendered (`<script type="application/json">`). */
let strings = null;
export function island() {
  if (strings === null) {
    try {
      strings = JSON.parse(one("#qd-strings")?.textContent || "{}");
    } catch {
      strings = {};
    }
  }
  return strings;
}
