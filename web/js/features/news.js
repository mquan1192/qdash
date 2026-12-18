// News group (D1, D2; R1-13): two live cards (data-qd-src="news.domestic",
// "news.world"). The server renders every row slot; core/live.js reads
// /api/news?lang= (one poller for both cards), writes each slot's text
// (title, link, publisher, time) and keeps the state and the "Cũ" badge.
// This module
//  - hides a slot without a headline and moves each link into its href,
//    only when it is an http(s) URL (the server checks the same);
//  - folds each list to its first rows with the "Xem thêm" button (the
//    fold itself is news.css; the button opens and closes it).

import { all, island, one, text } from "../core/dom.js";
import { watch } from "../core/live.js";

/** data-qd-src → the answer's envelope. */
export const PARTS = { "news.domestic": "domestic", "news.world": "world" };
/** Rows shown while folded (views::news::SHOWN; news.css). */
const SHOWN = 5;

/** The link if it is an absolute http(s) URL, else null. */
export function webUrl(value) {
  try {
    const u = new URL(String(value).trim());
    return u.protocol === "http:" || u.protocol === "https:" ? u.href : null;
  } catch {
    return null;
  }
}

function sync(card) {
  let count = 0;
  for (const li of all(".news__list > li", card)) {
    const title = (one(".news__t", li)?.textContent || "").trim();
    const href = webUrl(one(".news__u", li)?.textContent || "");
    const a = one(".news__a", li);
    if (href && a.getAttribute("href") !== href) a.setAttribute("href", href);
    else if (!href) a.removeAttribute("href");
    const shown = Boolean(title && href);
    if (li.hidden === shown) li.hidden = !shown;
    if (shown) count += 1;
  }
  const more = one(".news__more", card);
  if (more) more.hidden = count <= SHOWN;
}

function setOpen(card, open, words) {
  const list = one(".news__list", card);
  const more = one(".news__more", card);
  if (!list || !more) return;
  list.toggleAttribute("data-open", open);
  more.setAttribute("aria-expanded", String(open));
  text(one("span", more), open ? words.less : words.more);
  // focus inside a row that folds away returns to the button
  if (!open && list.contains(document.activeElement) && document.activeElement.closest("li")?.matches(`:nth-child(n+${SHOWN + 1})`)) {
    more.focus();
  }
}

export function init({ nodes }) {
  if (!nodes.length) return undefined;
  const words = island().news || {};
  const observer = new MutationObserver((records) => {
    const cards = new Set(records.map((r) => r.target.parentElement?.closest('[data-qd="news"]')).filter(Boolean));
    cards.forEach(sync);
  });
  const clicks = [];
  for (const card of nodes) {
    sync(card);
    const list = one(".news__list", card);
    if (list) observer.observe(list, { childList: true, characterData: true, subtree: true });
    const more = one(".news__more", card);
    if (more) {
      const onClick = () => setOpen(card, more.getAttribute("aria-expanded") !== "true", words);
      more.addEventListener("click", onClick);
      clicks.push(() => more.removeEventListener("click", onClick));
    }
  }
  const stop = words.url ? watch(words.url, words.every_s || 300, PARTS, document) : null;
  return () => {
    observer.disconnect();
    for (const off of clicks) off();
    stop?.();
  };
}
