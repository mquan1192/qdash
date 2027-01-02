// Calendar cards (B1a, B1b): month navigation, arrow keys, the selected day's
// details and the day change at local midnight. The server renders the current
// month into a 6 × 7 table (role="grid"); other months come from
// /api/calendar/{yyyy-mm} (through core/api.js) and are written into the
// same cells as text, so the card's box never changes. A week without a day
// of the month is hidden and the other rows share its height (calendar.css);
// the rows of the month asked for are set at once, in the click or key
// press, so the grid's shape never changes later on its own (CLS 0). While a month loads
// the cells show still placeholders; a failed month shows "Thử lại" and the
// month on screen stays as it was. Words come from the island's `calendar`
// key (Fluent); dates are computed in UTC from the server's local date, never
// from the browser's clock.

import { poll } from "../core/api.js";
import { apply } from "../core/live.js";
import { fill, island, root, text } from "../core/dom.js";
import { allows } from "../core/motion.js";

const FIRST = "1900-01";
const LAST = "2100-12";

const pad = (n) => String(n).padStart(2, "0");
const iso = (d) => `${d.getUTCFullYear()}-${pad(d.getUTCMonth() + 1)}-${pad(d.getUTCDate())}`;
const parse = (s) => {
  const [y, m, d = 1] = s.split("-").map(Number);
  return new Date(Date.UTC(y, m - 1, d));
};
const monthOf = (date) => date.slice(0, 7);
const addDays = (date, n) => {
  const d = parse(date);
  d.setUTCDate(d.getUTCDate() + n);
  return iso(d);
};
/** The same day `n` months later, clamped to the month's last day. */
function addMonths(date, n) {
  const d = parse(date);
  const day = d.getUTCDate();
  const t = new Date(Date.UTC(d.getUTCFullYear(), d.getUTCMonth() + n, 1));
  const last = new Date(Date.UTC(t.getUTCFullYear(), t.getUTCMonth() + 1, 0)).getUTCDate();
  t.setUTCDate(Math.min(day, last));
  return iso(t);
}

/** Weeks a month spans in a Sunday-first grid (4 to 6). */
function weeksOf(month) {
  const first = parse(month);
  const days = new Date(Date.UTC(first.getUTCFullYear(), first.getUTCMonth() + 1, 0)).getUTCDate();
  return Math.ceil((first.getUTCDay() + days) / 7);
}

/** 42 cell models of a month from its /api/calendar answer; null if malformed. */
function fromApi(month, days, words) {
  if (!Array.isArray(days) || !days.length) return null;
  const first = parse(month);
  const lead = first.getUTCDay();
  const m = first.getUTCMonth() + 1;
  const cells = Array.from({ length: 42 }, () => null);
  for (const [i, d] of days.entries()) {
    if (!d || typeof d.date !== "string" || monthOf(d.date) !== month) return null;
    const lunar = fill(d.leap ? words.leap : words.lunar, { d: d.lunar_day, m: d.lunar_month });
    const s = String(i + 1);
    const l = d.lunar_day === 1 ? `1/${d.lunar_month}` : String(d.lunar_day);
    let extra = "";
    let n = "";
    const cls = [];
    if (d.holiday) {
      const hol = words.hol?.[d.holiday];
      cls.push("is-hol");
      if (hol?.[1]) cls.push("is-off");
      if (hol?.[0]) extra += `, ${hol[0]}`;
      n = hol?.[2] || "";
    }
    if (d.term && words.terms?.[d.term]) extra += `, ${words.terms[d.term]}`;
    if (d.lunar_day === 1) cls.push("is-m1");
    if (lead + i >= 42) return null;
    cells[lead + i] = { date: d.date, s, l, n, cls, x: d.text || "", ...cut(words.cells[m - 1], s, l, lunar, extra) };
  }
  return cells;
}

/**
 * A day's name in the pieces its cell prints (views/calendar.rs cell_name):
 * the solar day `s` (visible), `mid` (screen readers), the lunar day `l`
 * (visible), `tail` (screen readers). The cell's name is its own text.
 */
function cut(pattern, s, l, lunar, extra) {
  const [head, after] = String(pattern).split("{lunar}");
  if (after !== undefined && head.startsWith("{day}") && lunar.startsWith(l)) {
    return { mid: head.slice(5), tail: `${lunar.slice(l.length)}${after}${extra}` };
  }
  return { mid: "", tail: ` ${fill(pattern, { day: s, lunar })}${extra}` };
}

/** The models of the month the server rendered. */
function fromMarkup(tds) {
  return tds.map((td) => {
    if (!td.dataset.date) return null;
    const [s, mid, l, tail, n = ""] = [...td.children].map((x) => x.textContent);
    return { date: td.dataset.date, x: td.dataset.x, s, mid, l, tail, n, cls: [...td.classList].filter((c) => c !== "is-today") };
  });
}

function setup(card) {
  const words = island().calendar;
  const grid = card.querySelector("[data-cal-grid]");
  if (!words || !grid?.tBodies[0]) return () => {};
  const rows = [...grid.tBodies[0].rows];
  const tds = rows.flatMap((r) => [...r.cells]);
  if (tds.length !== 42) return () => {};
  const title = card.querySelector("[data-cal-title]");
  const sel = card.querySelector("[data-cal-sel]");
  const day = card.querySelector("[data-cal-day]");
  const values = [...card.querySelectorAll("[data-cal-v]")];
  const more = card.querySelector("[data-cal-extra]");
  const fail = card.querySelector("[data-cal-fail]");
  const loadingText = card.querySelector("[data-cal-loading]")?.textContent || "";
  const months = new Map();
  let shown = card.dataset.month;
  let today = card.dataset.today;
  let selected = today;
  let want = null; // { month, date, focus, token }
  let stopLoad = null;
  let token = 0;
  months.set(shown, fromMarkup(tds));
  for (const td of tds) {
    // every cell gets its five text slots once, so any month can be written
    for (const k of ["cal__s", "sr", "cal__l", "sr", "cal__n"].slice(td.children.length)) {
      const s = document.createElement("span");
      s.className = k;
      if (k === "cal__n") s.ariaHidden = "true";
      td.append(s);
    }
  }

  const cellOf = (date) => tds.find((td) => td.dataset.date === date) || null;
  /** Shows the weeks of `month`, hides the rest. */
  const shape = (month) => {
    const n = weeksOf(month);
    rows.forEach((r, i) => {
      if (r.hidden !== i >= n) r.hidden = i >= n;
    });
  };

  /** Beside another day the month stays as tall as beside today (calendar.css):
   *  measured with today's lines, and again in a window of another size. */
  function hold() {
    const sheet = day.previousElementSibling;
    const other = day.hasAttribute("data-other");
    sheet.style.minHeight = "";
    if (!other) return;
    day.removeAttribute("data-other");
    const h = sheet.offsetHeight;
    day.setAttribute("data-other", "");
    sheet.style.minHeight = `${h}px`;
  }

  /** The day's card: the facts of the cell (views/calendar.rs day_facts),
   *  today's with what QMystic adds (calendar.css hides that part). */
  function details(td, extra) {
    if (!day) return;
    const other = td.dataset.date !== today;
    if (day.hasAttribute("data-other") !== other) {
      day.toggleAttribute("data-other", other);
      hold();
    }
    const [tone = "", ...facts] = (td.dataset.x || "").split("|");
    day.dataset.tone = tone;
    values.forEach((v, i) => text(v, facts[i] || ""));
    text(more, extra);
  }

  function showSelection() {
    const td = cellOf(selected);
    for (const c of tds) {
      if (c === td) c.setAttribute("aria-selected", "true");
      else c.removeAttribute("aria-selected");
    }
    if (td) {
      const wd = words.wd?.[tds.indexOf(td) % 7] || "";
      const cell = [...td.children];
      // the cell's name: "24 tháng 12, âm lịch 16/11, Đêm Giáng sinh"
      const [date, , ...extra] = cell.slice(0, 4).map((x) => x.textContent).join("").split(", ");
      details(td, extra.join(", "));
      text(sel, (wd ? `${wd}, ` : "") + date);
    }
    // roving focus: one cell in the tab order
    const target = td || cellOf(today) || tds.find((c) => c.dataset.date);
    for (const c of tds) {
      if (!c.dataset.date) c.removeAttribute("tabindex");
      else c.tabIndex = c === target ? 0 : -1;
    }
  }

  function draw(month) {
    const cells = months.get(month);
    // the days come in from the side of their month (owner, 30/12/2026)
    if (shown && root.dataset.big !== "on" && allows("decorative")) {
      grid.tBodies[0].animate({ opacity: [0.2, 1], transform: [`translateX(${month > shown ? 8 : -8}px)`, "none"] }, { duration: 200, easing: "ease-out" });
    }
    for (const [i, td] of tds.entries()) {
      const c = cells[i];
      const slots = [...td.children];
      td.removeAttribute("aria-current");
      if (!c) {
        td.className = "is-out";
        for (const a of ["data-date", "data-x", "tabindex"]) td.removeAttribute(a);
        for (const x of slots) text(x, "");
        continue;
      }
      td.className = [...c.cls, c.date === today ? "is-today" : ""].filter(Boolean).join(" ");
      td.dataset.date = c.date;
      td.dataset.x = c.x;
      if (c.date === today) td.setAttribute("aria-current", "date");
      [c.s, c.mid, c.l, c.tail, c.n].forEach((v, k) => text(slots[k], v));
    }
    shape(month);
    shown = month;
    card.dataset.month = month;
    const [y, m] = month.split("-");
    text(title, fill(words.months[Number(m) - 1], { year: y }));
  }

  /** The day's card keeps its height while a month loads and after it came
   *  (what stands under it must not move on its own), until the next press. */
  function free() {
    if (day && card.dataset.loading === undefined) day.style.minHeight = "";
  }

  function settle(busy) {
    if (busy) {
      if (day) day.style.minHeight ||= `${day.offsetHeight}px`;
      card.dataset.loading = "";
      grid.setAttribute("aria-busy", "true");
    } else {
      delete card.dataset.loading;
      grid.removeAttribute("aria-busy");
    }
  }

  function failed(on) {
    fail.hidden = !on;
  }

  /** Shows `month` with `date` selected; `focus`: move focus to that day. */
  function go(month, date, focus) {
    if (month < FIRST || month > LAST) return;
    stopLoad?.();
    stopLoad = null;
    failed(false);
    if (months.has(month)) {
      // a month still on its way is no longer wanted
      token++;
      settle(false);
      free();
      if (month !== shown) draw(month);
      else shape(month);
      selected = date;
      showSelection();
      if (focus) cellOf(date)?.focus();
      return;
    }
    const mine = ++token;
    want = { month, date, focus };
    shape(month);
    free();
    settle(true);
    text(sel, loadingText);
    const done = (cells) => {
      if (mine !== token) return;
      // core/api.js schedules the next read after this callback returns:
      // stop the job just after, so a month is read once
      const stop = stopLoad;
      stopLoad = null;
      queueMicrotask(() => stop?.());
      settle(false);
      if (!cells) {
        // the month on screen stays; its selection line comes back under the message
        shape(shown);
        failed(true);
        showSelection();
        return;
      }
      months.set(month, cells);
      draw(month);
      selected = date;
      showSelection();
      if (focus) cellOf(date)?.focus();
    };
    stopLoad = poll(
      `/api/calendar/${month}?lang=${document.documentElement.lang}`,
      3600,
      (body) => done(body && body.month === month ? fromApi(month, body.days, words) : null),
      () => done(null),
      true,
    );
  }

  /** The day the buttons and "Hôm nay" select in `month`. */
  const pick = (month) => (monthOf(today) === month ? today : `${month}-01`);

  function onClick(event) {
    const btn = event.target.closest("[data-cal-go]");
    if (btn && card.contains(btn)) {
      const step = Number(btn.dataset.calGo);
      // the next frame answers the press; the month is drawn in the task after
      // it (as in features/theme.js: INP on a phone)
      requestAnimationFrame(() =>
        setTimeout(() => {
          const month = step === 0 ? monthOf(today) : monthOf(addMonths(`${shown}-01`, step));
          go(month, pick(month), false);
        }),
      );
      return;
    }
    if (event.target.closest("[data-cal-retry]") && want) {
      go(want.month, want.date, want.focus);
      return;
    }
    const td = event.target.closest("td[data-date]");
    if (td && grid.contains(td)) {
      selected = td.dataset.date;
      free();
      showSelection();
      td.focus();
    }
  }

  function onKey(event) {
    const td = event.target.closest?.("td[data-date]");
    if (!td || !grid.contains(td)) return;
    // keys pressed while a month loads count from the day on its way
    const date = card.dataset.loading !== undefined && want ? want.date : td.dataset.date;
    const col = parse(date).getUTCDay();
    let next = null;
    switch (event.key) {
      case "ArrowLeft":
        next = addDays(date, -1);
        break;
      case "ArrowRight":
        next = addDays(date, 1);
        break;
      case "ArrowUp":
        next = addDays(date, -7);
        break;
      case "ArrowDown":
        next = addDays(date, 7);
        break;
      case "Home":
        next = addDays(date, -col);
        break;
      case "End":
        next = addDays(date, 6 - col);
        break;
      case "PageUp":
        next = addMonths(date, -1);
        break;
      case "PageDown":
        next = addMonths(date, 1);
        break;
      default:
        return;
    }
    event.preventDefault();
    if (monthOf(next) === shown) {
      selected = next;
      showSelection();
      cellOf(next)?.focus();
    } else {
      go(monthOf(next), next, true);
    }
  }

  function onFocus(event) {
    const td = event.target.closest?.("td[data-date]");
    if (td && grid.contains(td) && td.dataset.date !== selected) {
      selected = td.dataset.date;
      showSelection();
    }
  }

  // Local midnight (from the server's clock): today moves on, and the day
  // details of yesterday turn into the "no data for today" message.
  let midnight = 0;
  const startedAt = performance.now();
  const untilMidnight = Number(card.dataset.midnightS);
  function newDay() {
    today = addDays(today, 1);
    card.dataset.today = today;
    const mystic = card.querySelector(".cal__qm[data-qd-src]");
    if (mystic) apply(mystic, { state: "expired" });
    if (months.has(shown)) draw(shown);
    const moves = selected === addDays(today, -1);
    if (moves && monthOf(today) !== shown) go(monthOf(today), today, false);
    else {
      if (moves) selected = today;
      showSelection();
    }
    midnight = setTimeout(newDay, 86_400_000);
  }
  function armMidnight() {
    clearTimeout(midnight);
    if (!Number.isFinite(untilMidnight) || untilMidnight <= 0) return;
    const left = untilMidnight * 1000 - (performance.now() - startedAt);
    midnight = setTimeout(newDay, Math.max(0, left) + 1000);
  }
  armMidnight();

  // A day asked for by the command palette (features/palette.js): kept in
  // data-cal-goto until this module runs, then shown and focused.
  function goto() {
    const d = card.dataset.calGoto || "";
    delete card.dataset.calGoto;
    if (/^\d{4}-\d{2}-\d{2}$/.test(d)) go(monthOf(d), d, true);
  }
  goto();

  const resized = () => {
    if (!day) return;
    free();
    hold();
  };
  window.addEventListener("resize", resized);
  card.addEventListener("qd:cal-goto", goto);
  card.addEventListener("click", onClick);
  grid.addEventListener("keydown", onKey);
  grid.addEventListener("focusin", onFocus);
  return () => {
    window.removeEventListener("resize", resized);
    card.removeEventListener("qd:cal-goto", goto);
    clearTimeout(midnight);
    stopLoad?.();
    card.removeEventListener("click", onClick);
    grid.removeEventListener("keydown", onKey);
    grid.removeEventListener("focusin", onFocus);
  };
}

export function init({ nodes }) {
  const stops = nodes.map(setup);
  return () => stops.forEach((stop) => stop());
}
