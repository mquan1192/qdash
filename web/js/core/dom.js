// DOM helpers. Text only: never innerHTML or any other HTML sink (Trusted
// Types are enforced; `cargo xtask lint` rejects the sinks).

export const root = document.documentElement;

export function all(selector, scope = document) {
  return Array.from(scope.querySelectorAll(selector));
}

export function one(selector, scope = document) {
  return scope.querySelector(selector);
}

export function text(el, value) {
  if (el && el.textContent !== value) el.textContent = value;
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
