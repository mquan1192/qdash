// The declarative half of the contract test (R1-18). tests/contract.json
// lists, for each row of R1-PLAN § 2, the checks the home page must pass; this
// file runs one check in the page. A row can also name a `custom` check, which
// the spec implements (behaviour: clicks, clocks, reloads).
//
// A check is an object with `sel` (CSS) and any of:
//   count n | min n      how many elements match (default: at least one)
//   absent true          nothing matches
//   visible true | "all" | false   first / every match rendered, or not
//   inView true          every match lies inside the viewport at scroll 0
//   text s | has s | re s          the first match's text (white space folded)
//   texts [..]                     every match's text, in order
//   textsRe [..]                   every match's text against one regex each, in order
//   attr name + eq | has | re      the first match's attribute
//   attrs name + list [..]         every match's attribute, in order
// Any value may be {vi, en} to differ by language, or {fluent: "key"}: the
// message `key` of locales/<lang>/*.ftl, so a row never holds a copy of
// wording that the locale files own. `widths` limits a check to some
// viewport widths; `langs` to some languages.

import { fluent } from "./fluent.mjs";

/** Replaces every {vi, en} object by the value of `lang`, every {fluent} by its message. */
export function localize(value, lang) {
  if (Array.isArray(value)) return value.map((v) => localize(v, lang));
  if (value && typeof value === "object") {
    const keys = Object.keys(value);
    if (keys.length === 1 && keys[0] === "fluent") return fluent(lang, value.fluent);
    if (keys.length && keys.every((k) => k === "vi" || k === "en")) return value[lang];
    return Object.fromEntries(keys.map((k) => [k, localize(value[k], lang)]));
  }
  return value;
}

/** Whether a check applies at this width and language. */
export function applies(check, lang, width) {
  if (check.widths && !check.widths.includes(width)) return false;
  if (check.langs && !check.langs.includes(lang)) return false;
  return true;
}

/** Runs in the page: the failures of one check (empty array: passed). */
function inPage({ sel, c }) {
  const out = [];
  const norm = (s) => String(s ?? "").replace(/\s+/g, " ").trim();
  let els;
  try {
    els = [...document.querySelectorAll(sel)];
  } catch (e) {
    return [`${sel}: bad selector (${e.message})`];
  }
  if (c.absent) return els.length ? [`${sel}: expected none, found ${els.length}`] : [];
  if (c.count != null) {
    if (els.length !== c.count) out.push(`${sel}: found ${els.length}, expected ${c.count}`);
  } else if (els.length < (c.min ?? 1)) {
    out.push(`${sel}: found ${els.length}, expected at least ${c.min ?? 1}`);
  }
  if (!els.length) return out;
  const shown = (e) => {
    const r = e.getBoundingClientRect();
    return e.checkVisibility({ visibilityProperty: true, opacityProperty: true }) && r.width > 0 && r.height > 0;
  };
  const first = els[0];
  if (c.visible === true && !shown(first)) out.push(`${sel}: not visible`);
  if (c.visible === "all") {
    const hidden = els.filter((e) => !shown(e)).length;
    if (hidden) out.push(`${sel}: ${hidden} of ${els.length} not visible`);
  }
  if (c.visible === false && shown(first)) out.push(`${sel}: expected hidden`);
  if (c.inView) {
    const outside = els.filter((e) => {
      const r = e.getBoundingClientRect();
      return r.top < -1 || r.left < -1 || r.bottom > window.innerHeight + 1 || r.right > window.innerWidth + 1;
    }).length;
    if (outside) out.push(`${sel}: ${outside} of ${els.length} outside the first screen`);
  }
  const text = norm(first.textContent);
  if (c.text != null && text !== c.text) out.push(`${sel}: text "${text}", expected "${c.text}"`);
  if (!c.attr && c.has != null && !text.includes(c.has)) out.push(`${sel}: text "${text}" lacks "${c.has}"`);
  if (!c.attr && c.re != null && !new RegExp(c.re, "u").test(text)) out.push(`${sel}: text "${text}" does not match /${c.re}/`);
  if (c.texts) {
    const got = els.map((e) => norm(e.textContent));
    if (JSON.stringify(got) !== JSON.stringify(c.texts)) out.push(`${sel}: texts ${JSON.stringify(got)}, expected ${JSON.stringify(c.texts)}`);
  }
  if (c.textsRe) {
    const got = els.map((e) => norm(e.textContent));
    const bad = c.textsRe.map((re, i) => (got[i] !== undefined && new RegExp(re, "u").test(got[i]) ? null : `#${i} "${got[i]}" vs /${re}/`)).filter(Boolean);
    if (got.length !== c.textsRe.length) bad.push(`${got.length} matches, expected ${c.textsRe.length}`);
    if (bad.length) out.push(`${sel}: ${bad.join("; ")}`);
  }
  if (c.attr) {
    const v = first.getAttribute(c.attr);
    if (v === null) out.push(`${sel}: no attribute ${c.attr}`);
    else {
      if (c.eq != null && v !== c.eq) out.push(`${sel}[${c.attr}] is "${v}", expected "${c.eq}"`);
      if (c.has != null && !v.includes(c.has)) out.push(`${sel}[${c.attr}] "${v}" lacks "${c.has}"`);
      if (c.re != null && !new RegExp(c.re, "u").test(v)) out.push(`${sel}[${c.attr}] "${v}" does not match /${c.re}/`);
    }
  }
  if (c.attrs) {
    const got = els.map((e) => e.getAttribute(c.attrs));
    if (JSON.stringify(got) !== JSON.stringify(c.list)) out.push(`${sel}[${c.attrs}] ${JSON.stringify(got)}, expected ${JSON.stringify(c.list)}`);
  }
  return out;
}

/** One declarative check on the page, in one language; returns its failures. */
export async function runCheck(page, check, lang) {
  const c = localize(check, lang);
  return page.evaluate(inPage, { sel: c.sel, c });
}
