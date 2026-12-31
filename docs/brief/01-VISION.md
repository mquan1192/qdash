# 01. Vision

## What qdash is

The front door of QHome: the family's self-hosted services (passwords, files, photos, music, films), the QHome apps (QTask, QMystic, QLaw, the daily stock report), and the things a Vietnamese household checks every morning: the lunar date and good or bad days, weather and rain, gold and dollar prices, the stock market, news. Two languages: Vietnamese first, English complete.

It replaces a Homepage (Next.js) install that is fast for users but costs ~200 MB RAM on the server and carries 5,500 lines of JavaScript whose main job is fighting React re-renders (8 MutationObservers, 15 retry loops). qdash renders full HTML on the server, so every effect is built on markup we own.

## Who uses it

- The owner and family, every day, on a phone and on a 1440 px desktop, in light and dark rooms.
- Visitors who open `qhome.cloud` once: they must understand in three seconds that this is a personal, carefully built home, and want to look around.

## Quality bar ("wow")

The owner's words: people must say "wow" when they open the page, and the small details matter. That is a requirement, not decoration. A step is not done until REVIEW scores polish 8/10 or higher.

**First impression**
- Every page open and every page change plays a short card entrance (under 0.9 s since 20/12/2026 21:23 VN, 04-DESIGN-DIRECTIONS addendum): the cards after the "Today" card, staggered 80 ms; the Today card never moves.
- Nothing jumps: placeholders have the final size; fonts do not swap visibly; images have their box.
- The page feels alive without moving all the time: the sky matches the real hour and weather in Ho Chi Minh City; the greeting matches the hour and season.

**Craft**
- Icons sharp at 1×, 2× and 3×; optical alignment of icons and text; tabular numerals for every price and time.
- Every state designed: loading, stale data ("cũ" badge with the age), error, empty, offline. A designed 404 page.
- Focus rings visible and beautiful in both themes; full keyboard path; Ctrl/⌘ K command palette.
- Favicon follows the theme; Open Graph image for sharing; a print style; correct `lang` and `hreflang`.
- Vietnamese typography: full diacritics, no clipped marks, line height tuned for tone marks.

**Touch**
- Press states that feel physical (slight scale and shadow), hover light that follows the pointer, spring-like transitions, numbers that roll when they change, status dots that pulse once on change.
- Reduced motion is still beautiful: transitions become fades, never disappear into a broken layout.
- The "Hiệu ứng" (effects) switch turns every decorative motion off; the page stays complete.

## Must keep

Everything in [02-CONTRACT](02-CONTRACT.md): every link, every data card, every action, theme Light/Dark/Auto, the effects switch, idle mode, search, and text contrast ≥ 4.5:1.

## Free to change

Layout, card shapes, fonts, colours, motion, grouping and order. The old page is a list of features, not a design to copy.

## Not in scope (for v1.0)

- Family photos from Immich on the home page (the page is public; needs login first).
- Logins, per-user settings, editing config from the browser. Changed by the owner on 28/12/2026: from 1.9.0 a visitor can sign in through QHome ID to keep a personal zodiac pet (04, release 1.9.0). Nothing else on the page depends on it.
- Rewriting QMystic, QLaw, QTask or the stock report.
