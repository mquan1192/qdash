# Design in force

The look of qdash 1.11.0, in one page. The files named here are the source: when a value differs, the file is right and this page needs a fix. Why each choice was made: [04-DESIGN-DIRECTIONS](brief/04-DESIGN-DIRECTIONS.md), where the newest owner change wins.

## Character

"Sương mai cực quang" (dawn mist and aurora) on "Bầu trời nhà mình" (our sky). By day a sky from mint to light violet over Vietnam, from the terraced fields of the north-west to Sài Gòn; by night a house in a near-black countryside under a faint aurora. Both drawings are a quiet background, close to the haze or the dark around them. The cards are painted glass, "Kính nổi": see-through, a 1 px edge with a trace of colour, no blur. Real glass is only where something shows or moves behind it, at most five surfaces per view.

## Colours (`web/css/tokens.css`)

| Role | Light | Dark |
|---|---|---|
| Page, `--canvas` | `#b5d6da` | `#060c10` |
| Card fill, `--card-fill` | `rgb(211 232 233 / 0.7)` | `rgb(28 61 70 / 0.44)` |
| Text, `--text` | `#06191c` | `#ece6d6` |
| Second text, `--muted` | `#243a3e` | `#c4d0d2` |
| Accent, `--accent` | `#007d72` | `#68c4b7` |
| Link and accent text, `--accent-ink` | `#004f4c` | `#95ded3` |
| Gold text, `--gold-ink` | `#6b3e04` | `#e0c27e` |
| Up, slow, down (text) | `#005c2d`, `#6e4500`, `#9e1614` | `#86c9a4`, `#e0b86a`, `#ef9a8e` |

- A colour used in a rule is a token; a literal stays in the art of the scene only.
- Text has 4.5:1 or more on what lies behind it. Receipts: `docs/design/contrast-*.receipt.json`.
- Light theme at night (`data-sky="night"`): the cards let less through, and what stands straight on the sky uses `--ink`.
- State is never shown by colour alone.

## Type

One family, with Vietnamese and tabular figures. Scale: 12, 13, 14, 15, 16, 19, 24, 32 px (`--fs-xs` to `--fs-h`). The clock and the 404 figure have sizes of their own. "Chữ to" raises the scale on every width and every page; 12 px is the floor.

In the month grid the day is 24 px and the lunar day 13 px, centred under it. A 6 px gold dot (`--cal-dot`) marks a hoàng đạo day, at the shoulder of the day; a holiday has its short name in red, 12 px, under the numbers. Where the cells are narrow (a phone, 1000 to 1279 px) the dot stands beside the lunar day, and a red line at the foot of the cell takes the name's place; the legend shows that line there. Short names are at most 10 letters, and shorter where holidays follow each other (Tết: "Mùng 1", "Mùng 2"). A link is `.lnk` everywhere, with its arrow.

## Shape and room

| What | Value |
|---|---|
| Corners | 6 px a mark or a row, 8 px a control, 10 px a tile or a card, 999 px a pill |
| Page width, from 1000 px | 78 % of the window, 1360 to 2400 px (`--page-w`) |
| Card height, from 1000 px | 72 % of the window, 675 to 780 px, to 930 px from 2200 px (`--body-h`) |
| Groups of apps, from 1000 px | 150 px high from 1000 px of height, 142 px under it; the brokers and the AI group 128 and 122 px |
| Logos | 52 px on a desktop; 60 to 72 px with "Chữ to"; 46 px when a group has more than eight apps and the window is under 1000 px high |
| Price strip, tools card, from 1000 px | 76 px and 108 px high; 62 px and about 94 px on a window 780 to 859 px high, 56 px and about 84 px from 700 px; 54 px and about 86 px on a short window. The lens over a tool stays inside its card |
| Change arrow of the price strip | two chevrons, bright at the tip and fading towards the tail, over a soft glow (`--up-lit`, `--up-shade`, `--up-glow`, the same for `--down-*`), 22 px, 14 px on a phone |
| Tap target on touch | 44 px |

| Width | Layout |
|---|---|
| under 760 px | one column, the section bar at the foot; five headlines per list |
| 760 to 999 px | two columns, the page scrolls |
| from 1000 px | pages side by side, one screen each (the limits of each page are in its row); groups do not fold. From 1180 px wide the overview is one screen from 768 px of height; from 700 to 767 px it can be up to 55 px higher than the window (61 with "Chữ to"). From 1000 to 1179 px wide it is one screen from 1000 px of height (about 1060 with "Chữ to"); between 768 and 999 px it scrolls by up to 100 px (175 with "Chữ to") |
| from 1000 px | the Today card has the weather under the clock and the tiles two by two; from 1180 px the weather stands beside the clock (without the seconds up to 1279 px) and the tiles in one row |
| from 1280 px | the next two holidays beside Tết; narrower, the next one |
| from 1000 px, the calendar page | three cards in a row: the month, the day, the rain (1.36 : 1.2 : 1.08). Under 900 px of height, and with "Chữ to", the day's lines stand closer; under 700 px each card keeps its own height. On an ordinary day it is one screen from 1200 px wide and 768 px high; with "Chữ to", in English or with long lists of Hợp and Kỵ it is up to 300 px higher and scrolls. From 1000 to 1199 px it is 740 to 1040 px high (1260 with long lists and "Chữ to") |
| from 900 px, the markets page | the prices over the compact Đu đỉnh on the left, TradingView on the right, half and half from 1024 px; narrower, one column in that order. One screen from 768 px of height; with "Chữ to" up to 110 px higher from 1000 to 1199 px |
| from 1200 px and 700 px high (900 px with "Chữ to") | "Tin mới", three headlines, under Đu đỉnh |
| from 1000 px and under 900 px high | the Today card's rows give back their air, a holiday's name takes one line, the rain columns are 44 px high (70; 36 with "Chữ to"); under 700 px no rain columns |
| from 2200 px | the overview is drawn 1.2 times as large |

## Header (`web/css/header.css`; shared by the QHome sites since 01/01/2027)

The right end has one order on every QHome site: the page's own buttons (search, service chip, control sheet), "Chữ to" (`A+`, pressed is filled), the theme in three steps (auto, light, dark; drawings only), the language menu (its code, `VI`), the account, always last and never hidden. From 820 px all are in the header; narrower, "Chữ to", theme and language are at the head of the control sheet, all three together. The pages' names show from 1180 px, the search label from 1280, the long service line from 1440 (1920 with "Chữ to"). A menu opens after 80 ms under the mouse and closes 250 ms after it leaves; a click pins it; tap and keyboard open it too. The account panel is one of those menus from 760 px (`web/js/account/hover.js`): a click, or anything done inside it, keeps it open until a click outside, Esc or its close button, and it has no scrim when the mouse opened it. The control sheet opens on a press only. Offline, a guest gets no sign-in button. The service chip opens the about box of the apps, where every app stands with its state; while the page cannot reach the server it says so instead of a count ("–/–" and the dashed mark where there is no room for words). The choice of theme and "Chữ to" is shared between the sites in the cookie `qhome_ui`, written only when the visitor changes something.

A sign-in from another QHome site is taken over without leaving the page: `qid-client` asks the sign-in server in a hidden frame, and the button's place is held until the answer. The page's policy therefore lets it frame itself and the sign-in server, and nothing else beyond the configured embeds.

## Scene (`web/css/scene.css`, drawn by `xtask/src/art/`)

One drawing per theme, 2160 × 420 units, as wide as the screen and standing on its foot: 280 px high at 1440 px, 373 px at 1920 px, 128 px on a phone, above the section bar there. Under the cards about 150 units over the foot are free, so what is tall stands at the sides. By day its colours (`--sc-*`, `scene-day.css`) follow the hour; the night has one palette. On the last page and the 404 page the scene rises by the footer's height. From 1760 px four constellations stand faint in the side gutters, and every three to five minutes one lights up in pale gold for a few seconds. What each part shows: [tools/art/NOTES.md](../tools/art/NOTES.md).

## Motion (`web/css/motion.css`, `web/js/features/cardfx.js`)

| What | Time |
|---|---|
| Press | 0.09 s |
| Answer to the mouse or the finger | under 0.2 s |
| Popover: opens, goes | 0.34 s, 0.13 s |
| Price line of the large chart draws itself | 0.4 s |
| Page change, whole | 0.8 to 0.9 s |
| Theme change | at once, no fade; about 0.1 s to paint without a graphics card (limit 0.15 s) |

Only `transform` and `opacity` move, and nothing runs at rest. Over a loaded Windy or TradingView frame lies a clear layer: the wheel turns the page there too, a press gives the frame the mouse until the pointer leaves it (`web/css/embed.css`). "Chữ to" and reduced motion keep the fades at most.

## Chosen by the owner, do not bring back

- Glass name plates under the logos, large price cards, broker names under their logos, "Ngắm cảnh", the streak of light behind the header, bands of colour at the card edges.
- The skyline with landmarks of the world and the small house with a pond (until 1.10), replaced by the two scenes above.
- Gradients over a whole card, masks and blurred inner shadows: too slow to paint.
- The mascot for visitors: off (`[mascot] show = false`), a signed-in visitor has a zodiac pet in the corner of the Today card instead (1.9.0, sign-in off by default).
