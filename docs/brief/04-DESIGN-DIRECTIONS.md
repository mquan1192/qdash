# 04. Design directions

The owner chooses one direction at gate D0 from three mockups (or asks to combine). Whatever wins must meet [01-VISION](01-VISION.md) § Quality bar and [06-BUDGETS](06-BUDGETS.md).

## H1. "Bầu trời nhà mình" (Our sky) — recommended

- The top of the page is a sky that matches the real sun position and weather in Ho Chi Minh City: dawn, noon, golden hour, dusk, night, rain. Drawn once per time slot (static gradient + sun/moon), not animated continuously.
- On the sky floats the **"Hôm nay" (Today) card**, the one hero glass surface: time, solar and lunar date, can chi, good/bad day from QMystic, weather now, the next event or holiday countdown.
- Below: apps as a launcher grid (large icons, short names, status dot), then markets (prices, ticker, brokers, Đu đỉnh), then news.
- Night: stars, an occasional shooting star (effects on only). Seasons: Tết, mid-autumn, Christmas touches, small and tasteful.
- Risk: a large sky image or gradient can be heavy; keep it CSS/SVG, measure GPU.

## H2. "Bản tin buổi sáng" (Morning paper)

- Editorial layout: large headline date, key numbers (gold, USD, VN-Index) set large with tabular numerals, news as readable columns, apps in a side rail.
- Strong typography, little glass.
- Risk: apps lose prominence; less "home" feeling.

## H3. "Trạm điều khiển" (Control room)

- Dense, status-first: every service with health and latency, numbers in tables, dark canvas.
- Risk: cold, less family-friendly; wow comes only from data density.

## QHome identity (all directions)

- **Brand**: the QN mark in gold and silver metal; gold is the brand accent. Each QHome app keeps its own colour, consistent with its icon (QMystic gold/silver yin-yang, QLaw vermilion with a gold magnifier, QTask, stocks).
- **Vietnamese at heart**: the lunar calendar is central; countdown to Tết and family days; greeting by hour and season.
- **Mascot "bé Mây"** (a small cloud): first-visit hints, seasonal outfits, never in the way.
- **Font**: Be Vietnam Pro (SIL OFL 1.1, full Vietnamese diacritics) for text; tabular numerals for prices and time. Check the licence file in the font's repository before bundling; self-host, subset, `font-display: swap`.
- **Glass**: the Today card, the control dock, the phone section bar, the search / command palette. Data cards are solid. At most 3 glass surfaces per view. Use `q-design:liquid-glass` (path A, plain CSS) with all fallbacks.
- **Dark theme**: separate surfaces clearly from the canvas (see 03 § Lessons 4).

## What every mockup must show

1. 390 px and 1440 px, light and dark, Vietnamese and English.
2. The entrance, a card press, a theme change, a number change, the command palette, effects off.
3. Loading, stale, error and empty states of one data card.
4. Contrast receipt (q-design:web contrast gate) for text, muted text, status colours, focus ring.
