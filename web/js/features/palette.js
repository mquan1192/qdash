// Command palette (R2-PLAN § 2.7, RQ-14; task R2-07). Loaded at the first
// interaction; fills the list under the search form (components/search.html)
// and turns the field into a combobox: role="combobox" with
// aria-activedescendant, the list a listbox of labelled groups. Focus stays
// in the field: ↑ ↓ move (and wrap), Home / End once in the list, Enter runs
// the row, Esc closes, Tab stays in the dialog; search.js gives focus back
// to the opener. A polite live region reads the count after 300 ms of rest.
//
// The index is built once from the page (no endpoint): apps, AI links and
// Đu đỉnh; shortcuts with their category; sections; coming days (the Today
// countdown and this month's holidays) and a typed d/m or d/m/yyyy; the
// control sheet's commands and the language; "Tìm trên Google" always last.
// Lower case and Vietnamese folded (tone marks off, đ → d): "tu vi" finds
// "Tử Vi", "tet" finds "Tết". Rank: prefix of the name, word start,
// substring, then the hint or category; 8 rows a group, 12 in all. Rows are
// built with createElement and textContent (Trusted Types).

import { all, fill, island, one, root, text } from "../core/dom.js";
import { allows } from "../core/motion.js";

const PER_GROUP = 8;
const MAX = 12;
const SAY_MS = 300;
const MON = "janfebmaraprmayjunjulaugsepoctnovdec";
const WEB = 5;
const KEYS = ["apps", "links", "sections", "days", "commands", "web"];

export function fold(s) {
  return String(s ?? "")
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .replace(/đ/gi, "d")
    .toLowerCase()
    .replace(/\s+/g, " ")
    .trim();
}

const pad = (n) => String(n).padStart(2, "0");

/** yyyy-mm-dd of a real day from 1900 to 2100, else null. */
function day(y, m, d) {
  const t = new Date(Date.UTC(y, m - 1, d));
  if (y < 1900 || y > 2100 || t.getUTCMonth() !== m - 1 || t.getUTCDate() !== d) return null;
  return `${y}-${pad(m)}-${pad(d)}`;
}

/** The day of a countdown line as printed: "06/02/2027", "24/12", "6 Feb 2027", "24 Dec". */
function printed(s, year) {
  let m = /(\d{1,2})\/(\d{1,2})(?:\/(\d{4}))?/.exec(s);
  if (m) return day(Number(m[3] || year), Number(m[2]), Number(m[1]));
  m = /(\d{1,2}) ([a-z]{3})[a-z]*(?: (\d{4}))?/i.exec(s);
  const i = m ? MON.indexOf(m[2].toLowerCase()) : -1;
  return i % 3 === 0 ? day(Number(m[3] || year), i / 3 + 1, Number(m[1])) : null;
}

/** A typed d/m or d/m/yyyy ("/", "." or "-"); without a year, the next such day. */
export function typed(q, today) {
  const m = /^(\d{1,2}) ?[/.-] ?(\d{1,2})(?: ?[/.-] ?(\d{4}))?$/.exec(q);
  if (!m || !today) return null;
  const y = Number(today.slice(0, 4));
  const iso = day(Number(m[3] || y), Number(m[2]), Number(m[1]));
  return iso && !m[3] && iso < today ? day(y + 1, Number(m[2]), Number(m[1])) : iso;
}

/** 0 prefix, 1 word start, 2 inside the name, 3 in the hint or group; -1 none. */
export function rank(e, q) {
  const i = e.key.indexOf(q);
  if (i === 0) return 0;
  if (i > 0) return e.key.includes(` ${q}`) ? 1 : 2;
  return e.more.includes(q) ? 3 : -1;
}

function el(tag, cls, words) {
  const x = document.createElement(tag);
  if (cls) x.className = cls;
  if (words) x.textContent = words;
  return x;
}

function glyph(id) {
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  const use = document.createElementNS(ns, "use");
  svg.setAttribute("class", "ico");
  use.setAttribute("href", `#g-${id}`);
  svg.append(use);
  return svg;
}

/** Every row the page can offer, once. `cal`: the calendar card's helpers. */
function build(words, cal) {
  const out = [];
  const seen = new Set();
  const add = (g, name, sub, run, ico, extra = "", iso = "") => {
    const n = (name || "").trim();
    if (!n) return;
    const s = (sub || "").trim();
    out.push({ g, name: n, sub: s, run, ico, iso, key: fold(n), more: fold(`${s} ${extra}`) });
  };
  const link = (g, a, name, sub, extra, ico) => {
    if (!a?.href || seen.has(a.href)) return;
    seen.add(a.href);
    add(g, name, sub, () => a.click(), ico, extra);
  };
  const title = (box) => (box && one(".lz__t", box)?.textContent) || "";
  for (const a of all("#apps a.tile__link, #shortcuts a.tile__link")) {
    const box = a.closest(".lz");
    link(0, a, one(".tile__name", a)?.textContent, one(".tip__t", a.parentElement)?.textContent, title(box), one(".tile__icon > img, .tile__initial", a));
  }
  for (const zone of all('[data-qd="dudinh"]')) {
    link(0, one(".ddc__foot a", zone), one("h2, h3", zone)?.textContent, "", "", one(".ddc__icon img", zone));
  }
  for (const a of all("#tools a.sc__a")) {
    link(1, a, a.getAttribute("aria-label"), title(a.closest(".sc__icons")), "", one("img, .sc__initial", a));
  }
  for (const a of all('.jump a[href*="#"]')) add(2, a.textContent, "", () => a.click(), one("svg", a), a.dataset.kw);
  for (const box of all("#apps, #shortcuts, #tools")) {
    const h = document.getElementById(box.getAttribute("aria-labelledby"));
    add(2, h?.textContent || box.getAttribute("aria-label"), "", () => box.scrollIntoView({ behavior: allows("decorative") ? "smooth" : "instant" }), "grid");
  }
  if (cal) {
    for (const li of all(".count__l li")) {
      const [b, d, left] = li.children;
      const iso = d && printed(d.textContent, cal.today.slice(0, 4));
      if (iso) add(3, b.textContent, `${d.textContent} · ${left?.textContent || ""}`, () => cal.go(iso), "calendar", "", iso);
    }
    const names = Object.values(island().calendar?.hol || {}).map((h) => h[0]);
    for (const td of all("td.is-hol[data-date]", cal.card)) {
      const iso = td.dataset.date;
      for (const n of names) {
        if (n && iso >= cal.today && td.textContent.includes(n) && !out.some((e) => e.iso === iso && e.name === n)) {
          add(3, n, cal.shown(iso), () => cal.go(iso), "calendar", "", iso);
        }
      }
    }
  }
  const sheet = document.getElementById("qd-controls");
  if (sheet) {
    const theme = one("#qd-theme-l", sheet)?.textContent;
    for (const b of all("[data-theme-set]", sheet)) add(4, b.textContent, theme, () => b.click(), one("svg", b), b.dataset.themeSet);
    for (const b of all('[data-qd="effects"], [data-qd="mascot"], [data-big-switch], .sheet__acts .row--act:not([data-act="search"])', sheet)) {
      // a guest has no pet to switch (components/controls.html)
      if (b.matches(".row--me") && !("me" in root.dataset)) continue;
      const t = one(".row__t", b);
      add(4, t?.firstChild?.textContent, one("small", t)?.textContent, () => b.click(), one("svg", b));
    }
  }
  const lang = one('[data-qd="lang"]:not([aria-current])');
  if (lang) add(4, words.lang, lang.textContent, () => lang.click(), "home");
  return out;
}

export function init({ nodes }) {
  const list = nodes[0];
  const dialog = list?.closest("[popover]");
  const input = dialog && one(".srch__q", dialog);
  const form = input?.form;
  if (!input || !form) return undefined;
  const say = one("[data-pal-say]", dialog);
  const words = island().chrome || {};
  const card = one('[data-qd="calendar"][data-today]');
  const en = document.documentElement.lang === "en";
  const cal = card && {
    card,
    today: card.dataset.today,
    shown: (iso) =>
      en
        ? new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "short", year: "numeric", timeZone: "UTC" }).format(new Date(iso))
        : iso.split("-").reverse().join("/"),
    // calendar.js reads the day when it starts, or at once if it runs
    go: (iso) => {
      card.dataset.calGoto = iso;
      card.dispatchEvent(new Event("qd:cal-goto"));
      card.scrollIntoView({ block: "center", behavior: allows("decorative") ? "smooth" : "instant" });
    },
  };
  let index = null;
  let rows = [];
  let active = -1;
  let moved = false;
  let shown = null;
  let timer = 0;

  input.setAttribute("role", "combobox");
  input.setAttribute("aria-autocomplete", "list");
  input.setAttribute("aria-controls", list.id);
  input.setAttribute("aria-expanded", "false");
  dialog.setAttribute("aria-modal", "true");

  const dayRow = (iso) => {
    const wd = island().calendar?.wd?.[new Date(iso).getUTCDay()];
    return { g: 3, name: `${wd ? `${wd}, ` : ""}${cal.shown(iso)}`, sub: words.day, run: () => cal.go(iso), ico: "calendar", iso };
  };

  function find(raw) {
    const q = fold(raw);
    const hits = [];
    const iso = cal && typed(q, cal.today);
    if (iso) hits.push([-1, dayRow(iso)]);
    for (const e of index) {
      const r = !q ? (e.g === 0 || e.g === 4 ? 0 : -1) : iso && e.iso === iso ? 0 : rank(e, q);
      if (r >= 0) hits.push([r, e]);
    }
    // the best matches win the 12 places, then they show in group order
    hits.sort((a, b) => a[0] - b[0] || a[1].g - b[1].g);
    const out = [];
    const per = [0, 0, 0, 0, 0];
    for (const [, e] of hits) {
      if (per[e.g] < PER_GROUP && out.length < MAX - (q ? 1 : 0)) {
        per[e.g]++;
        out.push(e);
      }
    }
    out.sort((a, b) => a.g - b.g);
    // without a connection Google cannot answer (components/search.html says so)
    if (q && navigator.onLine) out.push({ g: WEB, name: one("h2", dialog)?.textContent || "", sub: raw, run: () => form.requestSubmit(), ico: "search" });
    return out;
  }

  function pick(i, scroll) {
    list.querySelector('[aria-selected="true"]')?.setAttribute("aria-selected", "false");
    active = i;
    const o = i >= 0 ? document.getElementById(`qd-pal-${i}`) : null;
    if (!o) {
      input.removeAttribute("aria-activedescendant");
      return;
    }
    o.setAttribute("aria-selected", "true");
    input.setAttribute("aria-activedescendant", o.id);
    if (scroll) o.scrollIntoView({ block: "nearest" });
  }

  function option(e, i) {
    const o = el("div", "pal__o");
    o.id = `qd-pal-${i}`;
    o.dataset.i = i;
    o.setAttribute("role", "option");
    o.setAttribute("aria-selected", "false");
    const ico = el("span", "pal__i");
    ico.setAttribute("aria-hidden", "true");
    if (typeof e.ico === "string") ico.append(glyph(e.ico));
    else if (e.ico) ico.append(e.ico.cloneNode(true));
    const t = el("span", "pal__t");
    t.append(el("b", "", e.name));
    if (e.sub) t.append(el("small", "", e.sub));
    o.append(ico, t);
    return o;
  }

  function render() {
    const raw = input.value.trim();
    if (raw === shown) return;
    shown = raw;
    index ??= build(words, cal);
    rows = find(raw);
    const groups = [];
    let box = null;
    rows.forEach((e, i) => {
      if (!box || Number(box.dataset.g) !== e.g) {
        box = el("div", "pal__g");
        box.dataset.g = e.g;
        box.setAttribute("role", "group");
        box.setAttribute("aria-labelledby", `qd-pal-g${e.g}`);
        const h = el("div", "pal__h", words[KEYS[e.g]]);
        h.id = `qd-pal-g${e.g}`;
        h.setAttribute("role", "presentation");
        box.append(h);
        groups.push(box);
      }
      box.append(option(e, i));
    });
    list.replaceChildren(...groups);
    show(rows.length > 0);
    moved = false;
    pick(raw ? 0 : -1);
    clearTimeout(timer);
    timer = setTimeout(() => {
      const n = rows.filter((e) => e.g !== WEB).length;
      text(say, raw ? (n === 1 ? words.one : fill(words.count || "{n}", { n })) : "");
    }, SAY_MS);
  }

  // the connection comes or goes while the dialog is open: Google's row too
  const renew = () => {
    if (!dialog.matches(":popover-open")) return;
    shown = null;
    render();
  };
  window.addEventListener("online", renew);
  window.addEventListener("offline", renew);

  // The listbox role only while rows show (the contract's A3 row: no picker in the markup).
  function show(on) {
    list.hidden = !on;
    if (on) list.setAttribute("role", "listbox");
    else list.removeAttribute("role");
    input.setAttribute("aria-expanded", String(on));
  }

  function run(e) {
    if (!e) return;
    if (e.g !== WEB) dialog.hidePopover();
    e.run();
  }

  input.addEventListener("input", render);
  input.addEventListener("keydown", (event) => {
    const k = event.key;
    if (k === "Escape") {
      event.preventDefault();
      dialog.hidePopover();
      return;
    }
    if (k === "Enter") {
      if (active >= 0 && !event.isComposing) {
        event.preventDefault();
        run(rows[active]);
      }
      return;
    }
    const n = rows.length;
    let i = -2;
    if (k === "ArrowDown") i = active + 1 < n ? active + 1 : 0;
    else if (k === "ArrowUp") i = active > 0 ? active - 1 : n - 1;
    else if (moved && k === "Home") i = 0;
    else if (moved && k === "End") i = n - 1;
    if (i === -2 || !n) return;
    event.preventDefault();
    moved = true;
    pick(i, true);
  });
  // Tab and Shift+Tab go round the dialog's own controls (the field, the buttons).
  dialog.addEventListener("keydown", (event) => {
    if (event.key !== "Tab") return;
    const stops = all("input, button, a[href]", dialog).filter((x) => x.checkVisibility?.() ?? true);
    const i = stops.indexOf(document.activeElement);
    const next = event.shiftKey ? (i > 0 ? i - 1 : stops.length - 1) : (i + 1) % stops.length;
    event.preventDefault();
    stops[next]?.focus();
  });
  // A row never takes focus: the field keeps it, a click runs the row.
  list.addEventListener("mousedown", (event) => event.preventDefault());
  list.addEventListener("click", (event) => {
    const o = event.target.closest?.('[role="option"]');
    if (o) run(rows[Number(o.dataset.i)]);
  });
  list.addEventListener("pointermove", (event) => {
    const o = event.target.closest?.('[role="option"]');
    if (o && o.getAttribute("aria-selected") !== "true") pick(Number(o.dataset.i));
  });
  dialog.addEventListener("toggle", (event) => {
    // the event may come after the first keys: render() keeps what they showed
    if (event.newState === "open") {
      render();
      return;
    }
    shown = null;
    clearTimeout(timer);
    text(say, "");
    list.replaceChildren();
    show(false);
    input.removeAttribute("aria-activedescendant");
  });
  if (dialog.matches(":popover-open")) render();
  else if ("requestIdleCallback" in window) window.requestIdleCallback(() => (index ??= build(words, cal)));
  return undefined;
}
