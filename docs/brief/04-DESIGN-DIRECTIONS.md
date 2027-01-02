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

## Owner choice at D0 (18/12/2026): H1, revised as "H1 v2"

The owner leans to H1 (over H2) and asked for these changes before R1. They override the H1 text above where the two differ.

1. **Keep every habit, no extra taps.** Opening the page shows every shortcut on the first screen: all apps, the AI links (B5) and Đu đỉnh (B7). At 1440 the Today card and a "Cửa chính" (front door) launcher share the first screen; on a 390 phone the Today card is compact (about two lines) and the launcher follows directly as an icon grid. Groups are open by default; a collapse is remembered only after the user collapses.
2. **Two kinds of apps.** "Nhà làm" (own-built: Tử Vi/QMystic, Luật Việt/QLaw, Kế hoạch/QTask, Chứng khoán) and "Selfhost" (installed from other projects: Mật khẩu, Lưu trữ, Ảnh, Nhạc, Phim). The kind is a config field, so a new app is a config block, not code.
3. **Day = city, soft mint.** Daytime scene is a simple Ho Chi Minh City skyline silhouette; the main colour is a soft mint, never glaring (no pure-white page).
4. **Night = countryside, OLED-friendly.** Rice fields, bamboo, a small house with a warm window, moon and stars. Near-black canvas (not pure #000, to avoid OLED smear), ivory text (not pure white), low-saturation accents; all contrast still passes. The scene follows sunrise and sunset (theme "Tự động theo mặt trời").
5. **Mascot of the year replaces bé Mây.** A cute baby animal of the Vietnamese zodiac year, changing at Tết (lunar new year), not 1 January: Bính Ngọ (horse) until 5/2/2027, Đinh Mùi (goat) from 6/2/2027. The Vietnamese zodiac has the cat (Mão = Mèo). Same jobs as bé Mây: first-visit hints, on/off switch (A13), never in the way.
6. **Seasons and Vietnamese occasions.** Decorations and mascot accessories for Tết Nguyên Đán, Tết Dương lịch, Giỗ Tổ Hùng Vương, 30/4–1/5, Vu Lan, 2/9, Trung thu, 20/10, 20/11, Noel, and light rain in the rainy season. Lunar dates come from the server's lunar function. An effect plays once on load (≤ 3 s) and then stays still; nothing plays with effects off or reduced motion. The occasion list lives in config so the owner can add family days.
7. **Liquid glass on desktop too** (Today card, top bar, palette; at most 3 per view), and a "Mã nguồn qdash" link to `https://github.com/mquan1192/qdash` with the version, in the footer and the about popover.
8. **Real icons** for QMystic and QLaw come from the owner's repositories (see `docs/mockups/shared/icons/SOURCES.md`).

### Owner feedback on mockup H1 v2 (18/12/2026)

The owner likes H1 v2. To build in R1 (layout, data) and R2 (scenes, effects), not as another mockup unless the owner asks:

1. Day background: sparse silhouettes of buildings, bridges and landmarks from around the world (with Vietnamese ones), and now and then a short fun animation (one-shot, a few seconds, effects on only).
2. Countryside: add rice fields and a fish pond (and small life: a fish jump, ducks), not just one house.
3. Night: cards stand out more; more stars; occasional shooting stars.
4. Keep the Windy rain map (B3) and the prices (B8, B4); a compact price line may also sit on the first screen.
5. App tiles show short names only, in the form "Tử Vi, Tra Luật, Chứng Khoán, Kế Hoạch"; descriptions go to the about button and tooltip.
6. Better group names than "Nhà làm" / "Selfhost" (proposal: "QHome" / "Tiện ích"; owner to confirm). More bookmarks exist: show them compact, grouped by category. Keep the Đu đỉnh item as it is (it carries warnings).
7. One page; cards reveal once on scroll (opacity and a small rise, staggered), none with reduced motion.
8. Short wording everywhere.

## QHome identity (all directions)

- **Brand**: the QN mark in gold and silver metal; gold is the brand accent. Each QHome app keeps its own colour, consistent with its icon (QMystic gold/silver yin-yang, QLaw vermilion with a gold magnifier, QTask, stocks).
- **Vietnamese at heart**: the lunar calendar is central; countdown to Tết and family days; greeting by hour and season.
- **Mascot** (was "bé Mây", a small cloud; from H1 v2 the mascot of the zodiac year, see above): first-visit hints, seasonal outfits, never in the way.
- **Font**: Be Vietnam Pro (SIL OFL 1.1, full Vietnamese diacritics) for text; tabular numerals for prices and time. Check the licence file in the font's repository before bundling; self-host, subset, `font-display: swap`.
- **Glass**: the Today card, the control dock, the phone section bar, the search / command palette. Data cards are clear glass without blur (R2-G2, 19/12/2026: see-through fill, top sheen band, light edge; opaque under reduced transparency, more contrast, forced colours and print); the search palette is a solid tint (typing INP). At most 3 blurred glass surfaces per view. Use `q-design:liquid-glass` (path A, plain CSS) with all fallbacks.
- **Dark theme**: separate surfaces clearly from the canvas (see 03 § Lessons 4).

## What every mockup must show

1. 390 px and 1440 px, light and dark, Vietnamese and English.
2. The entrance, a card press, a theme change, a number change, the command palette, effects off.
3. Loading, stale, error and empty states of one data card.
4. Contrast receipt (q-design:web contrast gate) for text, muted text, status colours, focus ring.

### Owner feedback on the R1 preview: layout v3 (18/12/2026)

Answers: broker logos are found and committed to this repository (licence noted per file in `web/icons/SOURCES.md`); the small "i" stays small; the default effect cadence of R2-PLAN § 8 stands.

Pages. The page becomes four full-viewport pages: **Tổng quan / Thị trường / Lịch & Trời / Tin tức** (en: Overview / Markets / Calendar / News). One wheel notch, one swipe or Page Down moves to the next page (scroll snapping); each page fits the viewport at 1440 × 900 and wider. On phones a page taller than the screen scrolls inside the flow and snaps only at page edges, so nothing is cut. The jump bar names the four pages. The layout may use more width (up to about 1600 px). Every card animates in when its page appears (once, off under reduced motion or effects off). Each page may show its own part of the scene (city, river, fields, night sky) with a light parallax between pages.

Overview page.
- Remove the line "Cửa chính · Cả nhà đều ổn · 9/9 đang chạy" and the subtitle "Ứng dụng nhà tự viết"; the QHome group sits at the top of its card.
- Status: no dot and no "i" on tiles. A tile shows a small badge on its icon only when the app is slow (amber) or down (red); the header chip keeps the summary. Hover on a QHome or Tiện ích tile shows a tooltip with the hint of the old site (`description` in qhome-homepage `services.yaml`, for example "Vaultwarden: két mật khẩu"); on touch, a long press shows it. Accessible name and description stay.
- "AI & Đu đỉnh" becomes **Shortcut**: compact logo tiles, no "i", holding the AI links, the three brokers (VPBS, VCBS, VPS, real logos) and the links of the old "Lối tắt" card.
- Đu đỉnh becomes its own zone on the overview (latest video and its warning); the full card stays on Markets.
- Tiện ích must grow: the grid fills by the number of apps in the config, wrapping to new rows; adding an app is one config block.
- Icons: Tử Vi icon with its yin-yang centre (as in the QMystic brand in khao-huyen-kinh); Kế Hoạch uses the dark icon.
- Hoàng đạo / Hắc đạo badge redrawn as a mystical seal, colour by meaning (gold with stars for hoàng đạo, indigo-violet for hắc đạo).
- Price strip USD / SJC / E10: a symbol for each, an up or down arrow with colour (green up, red down, neutral when unchanged), three equal cells, centred.

Later pages: icons for the three domestic prices; remove the brokers card (moved to Shortcut), the Lối tắt card and the footer line "Người duy trì".

Owner follow-up (18/12/2026, 23:41 VN): the old "Lối tắt" links go into Shortcut (not dropped). In Shortcut, AI links and brokers show their names under the logo; tool links (Gmail, Drive, Maps, Translate, News, Perplexity, GitHub…) stay small, icon only, as now. The GitHub link points to the owner's profile `https://github.com/mquan1192`. Đu đỉnh keeps its own zone on the overview. The designer decides the arrangement. Bring back the hover glow on glass (the light that follows the pointer over a glass card, as on the old site and the H1 v2 mockup).

### Owner feedback on the layout v3 preview (19/12/2026)

- Mascot is hidden (half under the header glass): must be fully visible.
- Kế Hoạch (QTask) icon too big: same size and tile frame as the other icons.
- Page order: Tổng quan → Lịch & Thời tiết → Thị trường → Tin tức (the calendar page is renamed "Lịch & Thời tiết").
- The background stays still; scrolling changes only the cards (with the card entrance). No per-page scene parallax (overrides R2-PLAN § 3.1 on per-page regions).
- Hoàng đạo / Hắc đạo seal looks out of place in the Today card: use a small symbol or a light frame.
- Đu đỉnh is too big: about 3–5 app tiles, with a nudge when a new video is out (another person's channel; do not advertise it).
- AI and broker shortcuts more compact. Broker logos from vnlogos (logos stay the companies' trademarks; identification use at modest size).
- Asked for a proposal: overview redesign giving date, time and weather more room and more information (proposal sent 19/12, waiting for the owner's choice).

### Owner feedback on the overview redesign preview (19/12/2026, 23:00 VN)

"Much better." Two asks:
- Thị trường page: left column = the Đu đỉnh channel card, then the three domestic prices (gold, USD, fuel); right column = the TradingView information as on the current site (vertical tickers: XAUUSD, oil, DXY, BTC, about 352 px tall on the old dashboard).
- Cards more "liquid glass". Coordinator plan told to the owner: every card translucent with a rim light and top sheen so the still scene shows through; real backdrop blur on desktop only if the GPU gates pass, a cheap glass look (no blur) on phones.

### Owner choice on revealing the scene (19/12/2026, 23:13 VN)

The cards covered about 90 % of the scene at 1440 px and hid the moon at night. Owner chose A + B:
- A, open sky: the Today block on the overview has no card frame. Clock, date and weather sit on the sky with a soft local scrim for contrast (receipts must pass over the scene); the sun or moon sits beside the clock; the mascot may stand in front of the clock digits for depth. A band of about 120 px at the bottom of every page stays free of cards so the city or the village shows. Other pages keep the top of the sky free.
- B, scenery mode: after about one minute without input, or on a small button, the cards fade out and the whole scene shows; any pointer, key or touch brings them back at once. Off under reduced motion (cards stay), never while a field has focus or a popover is open.
- C (scene in side gutters, wide screens only) was not chosen.

## Owner changes, 20/12/2026 (16:01 and 16:05 VN)

Approved as a 12-item plan, with the sun dropped. This replaces the open-sky Today and scenery mode of 19/12:

1. No "Hôm nay" heading and no greeting line in the Today card.
2. Today is a glass card again (text was hard to read on the sky).
3. The mascot sits in the Today card, top right; a tap shows its tooltip to its left (replaces the hello bubble).
4. The Today "i" button is larger, clearer and next to the clock.
5. No sun anywhere. The moon is shown inside the Today card next to the date; hovering or focusing it shows a moon tooltip (phase, illuminated %, rise and set when known). No sun or moon on the sky.
6. The scene is smaller and lower: the free band drops from about 120 px to about 80 px, landmarks and trees scale down.
7. Day cards stay clear but a little darker (contrast receipts kept).
8. Scenery mode (Ngắm cảnh) is removed: header chip, controls-sheet row and the idle fade.
9. Tile hover: the whole tile highlights more strongly; no pointer-following glow.
10. App hover: a large, complete tooltip like the old qhome.cloud (name, full description, address); keyboard focus shows it too; phones keep the i button.
11. Calendar: large clear day numbers; the lunar date small in a corner of the cell.
12. New page-change and first-open effect: cards appear one after another (fade from soft to sharp, rising slightly); the clock shows at once so loading is not slower; reduced motion gets fades only.
The owner asked for no more demo video for now.

### Addendum, 21:23 VN: three changes to items 7, 11 and 12

1. Item 7, dark theme: the cards are darker and clearer, fill `rgb(30 42 38 / 0.55)` instead of `rgb(48 64 59 / 0.78)`, with a slightly stronger lit edge (0.2 instead of 0.14). Text contrast stays above 4.5:1 on every role (receipt 126 of 126). The one gate that moved: the darkest pixel of a see-through night card against the canvas, 1.35:1 before (measured 1.51), now 1.1:1 (measured 1.12); a darker, more transparent card cannot keep the old step, so the edge carries the separation.
2. Item 11, calendar: the day number is 24 px (was 18 px, 20 px from 760 px) and the lunar day 13 px (was 10.5 px, 11 px from 760 px), still in the bottom right corner of the cell.
3. Item 12, card motion: it plays on every page open and on every page change (wheel, keys, snap), no longer once a day. Each card rises 28 px and grows from 0.96 to 1 while it goes from opacity 0.3 (never 0) to 1, 0.5 s each, 80 ms apart, all done by 0.9 s. The Today card never moves; reduced motion fades only; effects off: nothing; print and find in page show every card. Waking from idle or turning effects back on does not replay it within the same page view.

### Addendum, 21/12/2026 06:57 VN: one icon plate (T-105)

The Shortcut plates, named tiles and icon-only tools alike, are the apps' plates (accent tint over the surface, accent ring, small accent shadow, radius 28 %, same hover), light and dark; the light night plate of R2-art m2 is gone. Marks keep 3:1 on the plate: a black mark is inverted at night (`invert-dark`, now also GitHub), the brokers' wordmarks with dark letters are lightened at night in CSS (`lift-dark`), and Perplexity and VPBS get a step darker by day and lighter at night (`tune`); the icon files are unchanged. `tests/browser/specs/shortcut-plate.spec.mjs` measures every Shortcut mark from pixels.

### Addendum, 21/12/2026 09:01 VN: rich app tooltips, stronger card motion (T-106)

1. Item 10, app tooltip: the large tooltip shows each app's full description as on the old site: a title line ("QTask — không gian kế hoạch riêng") with a small badge on the right ("QHome" for the own apps, "Selfhost" for Tiện ích, from the app's group), a one-line lede, a list whose items start with a bold label ("Sự kiện: lịch trình từng ngày") and an optional muted note ("Chỉ để tham khảo, không phải khuyến nghị đầu tư."); the address and the slow or down status stay under it. The text is the owner's own, per app in `[apps.tip]` of the config, Vietnamese and English. Up to 24 rem wide, one look for every tooltip (the tool tooltips, the moon and the mascot too): an opaque card in the theme's surface colour with a 1 px line and a soft shadow, dark ink by day and ivory at night, a small tan badge, a small gold dot before each item, the label bold in the accent ink, the note muted after a little space, the address small and muted at the end. It opens under the tile, aligned to the tile's left edge (moved left only to stay in the window), and above it only when there is no room below; it may cover the next row of icons (as on the old site; this replaces review R2-1 m10), never the Today card's clock. Desktop: 300 ms after the pointer arrives, at once on keyboard focus; phone: a long press shows the same tooltip, placed the same way. The moon tooltip opens under the date line, off the clock.
2. Item 12, card motion: the cards fly in from outside. On two columns the left column's cards come from the left and the right column's from the right (80 px) when scrolling down, the other way when scrolling up; a card that spans the row (one column, phones, narrow windows) comes from below (60 px) when scrolling down and from above when scrolling up. Each grows from 0.92, 0.6 s, 90 ms apart, all done by 1.05 s. The direction is taken from each card's box when it plays, so it follows any width and a resize. Page changes go from opacity 0; the first open from 0.3 (the LCP rule) with the same directions and the Today card still. Reduced motion fades only; effects off: nothing; print and find in page show every card.


## Owner changes, 21/12/2026 (after v1.0.0, approved 16:53 VN; release 1.1.0)

1. Dark-mode extensions must follow the page: add `<meta name="darkreader-lock">` (Dark Reader); keep `color-scheme: light dark` so Chrome's auto dark mode stays off (it did not in the light theme: repaired in 1.4.1, see the 23/12 changes).
2. Thị trường, world prices: the TradingView frame follows the QHome theme (`?theme=light|dark` on the feeds page, frame reloaded on a theme change) and shows a chart: qdash serves its own small embed page with the `tv-mini-chart` web component (no `theme` attribute, so it follows `color-scheme`; `transparent`), XAUUSD by default, the four-symbol ticker row kept.
3. Source credit links ("Dữ liệu từ …") become a small icon; hover or long press shows the source name; click opens the source.
4. Today card rain: a low area strip (about 32 px) for the next 6 hours with the peak mm at its end; a flat strip with "Không mưa" when dry.
5. Favicon: an SVG favicon with a thin light outline that adapts to the browser's light/dark (`prefers-color-scheme` inside the SVG); `.ico` kept.
6. Donate: the popup shows only the QR, about 240 px on desktop and 200 px on a phone; the beer is removed.
7. Thị trường on desktop: world prices about 60 % of the width, Đu đỉnh and domestic prices about 40 %; phones unchanged (stacked).
8. Light cards a bit clearer and darker: fill from 70 % to about 60 %, a slightly greyer green tint; text contrast stays >= 4.5:1.
9. Page titles (Lịch & Thời tiết, Thị trường, Tin tức): text only, no frame and no drawing on the right. Style A: bold 32 px desktop / 24 px phone, a soft halo (light in the light theme, dark in the dark theme) so the text reads on any scene, and a short 28 px mint bar under it.
10. Tin tức: no highlighted latest item; every item the same size, ordered by time; the small "mới" dot stays.
11. Overview Đu đỉnh card (approved 16:54 VN): highlighted by the video's age class, never larger. Under 12 h: red-orange ring, soft glow pulsing twice when the page opens then still, red "Mới" label. 12–24 h: orange ring, "Mới". 24–48 h: thin amber edge. 48–72 h: a small amber dot beside the channel name. Older: plain. No pulse under reduced motion or effects off.

### Addendum, 21/12/2026 20:30 VN: second batch for 1.1.0 (approved, T-117, T-118)

1. Thị trường from 1024 px: two equal columns (1/2 and 1/2); phones unchanged. Replaces item 7's 60 %.
2. Page change (wheel, keys, snap, dots): the old page's cards fade out fast (~0.25 s), the page changes in place (no visible scroll travel), then the new page's cards fade in from the centre of the viewport outwards (cards nearest the centre first, ~110 ms apart by distance), ~0.8 s each, opacity with a very light scale, no rise or fly-in. Same in both directions and on first open. The page dots still move. Reduced motion or effects off: no animation. Today card stays still as before.
3. Today card, lower row split in half: left the day quality (hoàng đạo / hắc đạo), right the sun times (rise and set).
4. Day quality box framed: hoàng đạo a pale gold edge with a faint gold wash; hắc đạo a deep red-black edge and wash. A small tag in a corner reads "Hoàng đạo" / "Hắc đạo" ("Auspicious" / "Inauspicious" in English); the old seal ornament goes.
5. The season line ("Mùa khô · Tiết Đại tuyết") moves into the Today i tooltip. That tooltip is split into titled groups with short lists: Âm lịch (day, can chi), Mùa và tiết khí, Giờ hoàng đạo, Mặt trăng.
6. Today rain: back to columns, one per hour for the next 6 hours with the mm value, using the height freed by items 3 and 5 (about 56 px). If a phone has no room, the values hide and only the peak shows. Replaces item 4's area strip.
7. Lịch & Thời tiết: the rain column chart in the weather part is removed; the Windy frame grows to fill the space, the page still fits one viewport.
8. After merge: a deploy prompt for the QHome-ALLinONE project (install v1.1.0 on the web LXC per docs/ops/HOST.md); qdash itself deploys nothing. The owner tags only v1.1.0, after this batch.

## Owner changes, 21/12/2026 23:52 VN (release 1.1.1)

1. World prices frame (owner chose A): drop qdash's own `/embed/tv` page (an opaque-origin sandbox made TradingView refuse its WebSocket, 403 ancestor-origin=null, seen on the host). Frame TradingView's own widget page directly, a third-party origin, so `allow-same-origin` is safe there; light/dark through the widget's `colorTheme`, reloaded on a theme change. The URL pattern is checked on the owner's browser first.
2. Light theme: the night sky stays (owner). Light cards clearer and more mint: fill about 50 %, a more saturated mint, no grey; text >= 4.5:1.
3. Dark theme: cards a deeper green and clearer, fill about 45 % (from 55 %).
4. Today: the sunrise drawing centred in its half; the upper part about 12–16 px tighter to give the rain more room.
5. Today rain: keep the mm columns; each column gets a light full-height track so the low and high ends are visible.
6. Page change: the new cards fade in and move slightly (about 16 px) from the screen centre outwards to their place; order always by rows, left before right, top before bottom (replaces the centre-distance order). The old cards still only fade out.
7. Tin tức: the footer is part of the last page, which fits one viewport; no extra scroll.

## Owner changes, 22/12/2026 07:10 VN (release 1.1.2)

1. World prices symbols: `CAPITALCOM:DXY` instead of `TVC:DXY`, which TradingView's widgets give no price for (seen on the host).
2. Light theme: cards a little more opaque, fill 60 % (from 50 %), same mint.
3. All four symbols (gold, WTI, DXY, BTC) must show at every card width; the `tickers` widget shows only as many as fit (3 at 634 px, 1 at 330 px). Owner chose A (22/12 07:19 VN): one `market-overview` frame, the chart over the four symbols; a click on a symbol charts it; the frame at least 420 px tall. Rejected: four single quotes under the gold chart; a table without a chart.

## Owner changes, 22/12/2026 14:57 VN (release 1.2.0)

1. Four more dressed occasions: ông Công ông Táo (23 tháng Chạp: leaping carps, the mandarin hat), 8/3 (flowers, falling petals), 1/6 (balloons, bunting, pinwheels) and Halloween (pumpkins, bats, a witch hat).
2. Big occasions show for several days, small ones for one. Dates proposed by the coordinator, the owner may still move them; each is `from` / `to` in the config: Tết 23 tháng Chạp to mùng 7 (as before), Noel 12 to 25/12, Trung thu 12 to 18 tháng Tám (as before), Halloween 29 to 31/10, 30/4 from 29/4 to 1/5, 2/9 from 1 to 3/9, Tết Dương lịch 31/12 to 1/1 (as before); one day: ông Công ông Táo, 8/3, 1/6, Giỗ Tổ, Vu Lan, 20/10, 20/11. On 23 tháng Chạp ông Táo shows, Tết from the next day (the nearest day wins).
3. It snows for the two weeks of Noel (`effect_lasts = true`): small, slow, see-through flakes instead of one 3 s shot. It is the one exception to "nothing moves at rest", asked for by the owner: 30 frames per second at most, one canvas, still under an open popover, gone with effects off, reduced motion, in a hidden tab and once the page rests (5 minutes without input). Every other effect still plays once, ≤ 3 s.

## Owner changes, 22/12/2026 21:33 VN (release 1.3.0, approved 21:41 VN)

1. Card motion, on first open and on a page change: each card 0.6 s (was 0.8 s), 150 ms between cards (was 110 ms); the last starts by 0.75 s.
2. The mascot never opens its tooltip by itself, on an occasion day neither; it speaks on a click or a tap only, and stays until closed.
3. Titles stand out: group titles of the overview (QHome, Tiện ích, AI, Chứng khoán, Công cụ) and the overview's Đu đỉnh title 16 px, bold, the text colour, as written (were 12 px muted capitals and 13.5 px); card titles (Trong nước, Thế giới, prices, Đu đỉnh, calendar, rain) 19 px, bold (were 15 to 17 px).
4. Footer: the build line goes (`/version` still tells the commit); the source link is the GitHub mark, its words kept as the accessible name and tooltip.
5. Apps: Chứng Khoán opens QStock, Sức Khỏe (QHealth, public health information, no sign-in) joins the QHome group, both with the owner's logos; the tiles keep Vietnamese names, not the app names (owner, 22:09 VN). QMystic, QLaw, QStock and QHealth link to their own subdomains.

## Owner changes, 22/12/2026 23:26 VN (release 1.4.0, start approved 23/12/2026 00:49 VN)

1. Everything the old host still made (weather, domestic prices, news, holidays) is asked for and computed by qdash, in Rust, in one release; no Python anywhere, the drawing tools of this repository included. `/khk`, `/luat` and `/chung-khoan` are gone.
2. Domestic prices: a tap on USD, SJC gold or E10 opens its chart of the last 30 days, drawn by the server; the petrol box also names E10 RON 95-III and E5 RON 92. "Vừa điều chỉnh" shows for 24 hours after a change.
3. News already opened is dimmed (the browser's own visited state, nothing is stored).
4. An open tab reloads itself once when a new build runs, only while it rests or is hidden and never while something is typed.
5. For the operator: `qdash check-sources`, `GET /api/sources`, an own `robots.txt`, an HSTS switch that is off by default ([HOST.md](../ops/HOST.md)).

## Owner changes, 23/12/2026 06:38 VN (release 1.4.1: "Sửa hết báo cáo")

The owner chose to repair every finding of the audit of 23/12. What shows:

1. One type scale of eight steps, 12, 13, 14, 15, 16, 19, 24 and 32 px (`--fs-*` in tokens.css), and one corner scale, 6, 10, 14 and 20 px beside pills and discs (`--r-*`). New CSS takes a step, never a size of its own. Outside the scale on purpose: the clock, the figure of the 404 page, the 40 px temperature of the wide Today card and the 1 to 4 px corners of drawn marks. Nothing under 12 px. The titles of 1.3.0 (16 and 19 px) stay.
2. The search panel keeps its place while the results change; a news card has its final height before the reader reaches it.
3. A phone under 412 px writes the weekday short ("T5, 17/12"), so the dates are never cut.
4. The service chip shows "–/–" on a phone until every app has had its first check.
5. The browser's high contrast mode keeps the price arrows and the rain columns.
6. Wording: "Khả năng mưa 40%", the badge "Tiện ích", "Ủng hộ" in the control sheet too, tip titles with a colon, "và" in place of "&".
7. Forced dark mode (owner, 23/12 08:41 VN: extensions must follow the page's theme; a forced dark mode is answered by the page's own dark theme). `darkreader-lock` keeps Dark Reader's dynamic mode off; `color-scheme: only light` and `only dark` keep the browser from inverting either theme. When the browser forces dark and the theme is Auto, the page takes its own dark theme by day too; a theme the reader chose stays. An extension that ignores the lock cannot be stopped by a page.
8. The Windy map and the world prices load ahead (owner, 23/12 08:51 VN: they took seconds to show once reached): on a computer once the page rests, one after the other; on a phone at the first scroll; with the browser's data saver on, near the viewport only, as before.
9. Light theme, softer but not dull (owner, 23/12 08:51 and 08:57 VN; direction approved 08:58): the sky and the canvas are darker and more saturated (OKLCH lightness 0.89 to 0.79, chroma 0.04 to 0.07), never greyer; the cards stay a clear step lighter than the sky (72 % fill); inks, accent and state colours deeper. The tints of dawn, golden hour and dusk follow. The dark theme is unchanged. The contrast receipts in docs/design are of the earlier values; `tests/browser/specs/contrast.spec.mjs` measures the present ones.

## Owner changes, 25/12/2026 09:32, 09:56 and 10:20 VN (release 1.5.1)

1. Auto follows the sun and nothing else, also when the browser (Chrome's Auto Dark Mode) or an extension wants pages dark (owner: "auto của mình là bố"). This replaces point 7 of 23/12 where it gave Auto the dark theme by day. The question "does the browser force dark?" of 1.4.1 is gone from the bootstrap: in a new tab it had also read Dark Reader's own dark placeholder as a force, so the page opened dark by day and turned light on a reload.
2. What a page can do against the force stays: `color-scheme: only light` / `only dark` and `darkreader-lock`. What it cannot do: a Chrome that ignores "only" (seen in 153 with a light system, not in 159), the inside of other sites' frames (Windy, TradingView), and extensions that ignore the lock.

## Owner changes, 23/12/2026 23:20 VN and 23:39 VN (release 1.5.0)

1. QKit in "Công cụ" as a long card: the square icon and the name "QKit"; its tooltip is the text the AI-skills project sent.
2. The QLaw, QStock and QMystic texts as their own projects sent them.
3. All of it merged at once as one release, then handed to QHome-Network to tag and deploy.

## Owner changes, 23/12/2026 21:45 VN (release 1.4.2, at once: 21:56 VN)

1. The Noel snow falls less and weighs less on the machine (owner: it falls too much and might cost performance): 8 to 14 flakes (were 12 to 28), a little slower, 20 frames per second (was 30), one canvas pixel per CSS pixel (was up to two). The rest of point 3 of 22/12 14:57 stays.

## Owner changes, 25/12/2026 22:40 to 23:33 VN (release 1.6.0)

For a family member who sees poorly and uses 1080p at 150 %. Chosen over mockups; newest wins. From 1000 px only, below it the page is as before (but see points 6 and 7).

1. Every group is its own small card with a tinted title band (QHome, Tiện ích, AI, Chứng khoán, Công cụ); the logos stand without a plate and are larger; the content sits in the middle of its card.
2. Left column: Today, the price strip, then Công cụ. Right: the apps, AI beside the brokers, Đu đỉnh.
3. The brokers are buttons with the logo only (the name stays the accessible name).
4. The price strip's symbols and arrows are larger; no number and no highlight were added.
5. A "Chữ to" switch in the header, kept per device: larger text. Off is the text size of 1.5.2.
6. All cards are less rounded (every width).
7. The tools are their own card at every width; on a narrower screen it comes last.
8. A short window (under 700 px high, mouse) leaves out the rain columns and the holiday countdown of Today, so the overview fits 1280 × 600.

## Owner change, 25/12/2026 19:35 VN (release 1.5.2)

1. A press on any logo (apps, AI, brokers, "Lối tắt" and "Công cụ" links, and the "open" link of an app's about box) opens the site in a new tab, so the dashboard stays where it is. The brand mark, the section bar and the price strip move within the page and stay in the same tab.

## Owner changes, 28/12/2026 09:52 to 14:21 VN (release 1.7.0)

Chosen on a clickable demo; newest wins over every earlier point on colour, motion, spacing and glass.

1. Room: gaps, logos and the page width grow with the window (width up to 1840 px; the logos from 60 to 80 px); from 2200 px the overview has three columns. The apps share their row (five to eight side by side), so new ones fit without a new layout. 1280 × 600 keeps its small gaps and its 50 px logos.
2. Colour, "Sương mai cực quang": a sky from mint over ice blue to a light violet, a warm horizon, an iridescent rim on the cards, a hue per group title. Softer than the first draft, which glared.
3. Motion, speed "Vừa": a page change takes 0.8 to 0.9 s in all. The cards come almost together, 8 px along the scroll, no scaling; prices slide in row by row, news one by one, the icons bounce, past the last page the cards give a little; each page tints the sky. Under the mouse and the finger things answer in less than 0.2 s. This replaces the order from the centre (21 and 22/12). A logo lifts 2 px under the mouse: before, only paint changed.
4. Glass, "Kính nổi": real glass only where something shows or moves behind it. The two header capsules; the drop that marks the page and is drawn out to the next one; a lens that sits on the app under the mouse and slides to the next (it never follows the pointer); the sheets, the menus and the tooltips, which grow out of their button. The mark of the page has a deeper fill and edge and lies under its name at rest, over the names only while it slides (owner, 28/12 18:54 VN; the light that passed behind the header as a page turned is gone, same message). In Chromium the edges bend the picture. The big cards are painted: see-through, with rim and shine, no blur. The budget goes from three glass surfaces per view to five (06 § budgets). The search palette grows out of its button too and has the painted rim, but its fill stays solid as since R2-G2: with a blurred page and soft inner shadows behind the field a key took 0.12 s to show (limit 0.1 s), solid 0.07 to 0.08 s.
5. "Chữ to": nothing slides, bounces or bends, the cards only fade, the glass is painted and denser. A machine that cannot keep up in two page turns in a row gets the painted glass too, until the page is opened again.
6. On a phone the header leaves while the page goes down and comes back as it goes up.
7. Left out: the theme change as a growing circle (it was in the demo; the 100 ms budget of the theme change does not allow it) and a login button (its place in the header is free; the sign-in itself is QHome ID's).
8. Paint that stays cheap: the rim, the side light and the gloss of a card are thin gradient strips, not masks or blurred inner shadows, and the aurora is one layer whose opacity follows the theme. The first version took about 0.5 s of raster work to change the theme (software rendering); this one takes about 0.1 s. On a phone the light sits in two square boxes inside the rounded corners, because a gradient on the card itself is clipped to them (a quarter of the raster work), and every picture is contained (`contain: paint`), so the logos are not drawn again when the page moves under them.
9. Addresses (owner, 28/12/2026 14:21 VN): law, mystic, stock and health.qhome.cloud replace the names with a q in the example config, the tests and the contract. qdash does not follow redirects, so the almanac address must be the new one.

## Owner changes, 28/12/2026 23:11 to 23:17 VN (release 1.8.0)

On 1.7.0 the logos and the rest looked too large on a big screen, and small again would look lost at a high resolution. The owner chose, from two pictures, to gather the page in the middle; this replaces point 1 of 1.7.0.

1. Every page is gathered in the middle, across and down, "but not too small", so that the scene shows at the sides and below at some sizes. From 1000 px the page is 78 % of the window (1360 to 2400 px, `--page-w`) and the cards are at most 72 % of its height (675 to 780 px, to 930 px from 2200 px, `--body-h`). A window too low for that, such as 1536 × 730, is still filled.
2. Logos are 52 px at every desktop width (they grew from 60 to 80 px). From 2200 px the overview is drawn 1.2 times as large, so a logo is about 62 px, and it keeps two columns: the third one of 1.7.0 is gone.
3. "Chữ to" keeps the large logos of 1.7.0 (60 to 72 px). 1280 × 600 and the phone do not change.
4. The mascot is off (`[mascot] show = false`, now the default) with its tooltip and its switch: it is kept for signed-in visitors later. The code and its tests stay.

## Owner changes, 30/12/2026 21:31 and 21:37 VN (release 1.8.2)

The owner accepted every item of the audit of 1.8.1 ("ok toàn bộ audit dashboard, cho sửa luôn") and chose two pictures.

1. Card edges: the two bands of colour at the left and the right are gone. An edge is a line of 1 px with a trace of colour, on the cards, the popovers and the header alike.
2. The Today card on a desktop (from 1280 px wide and 700 px high): the temperature stands at the top right, where the mascot was, and the time of the update ends the AQI row. Narrower and lower windows and the phone keep their layout. A signed-in visitor's pet has 68 px of room in that corner.
3. News are sorted by time over all papers, and a phone shows five headlines per list.
4. Under 1000 px a group still folds; from 1000 px it has its title only (this replaces the toggle on every width).
5. The calendar gives the quality of any day, computed; a day opens in two columns.
6. "Chữ to" makes the text larger on a phone too, with a row in the control sheet.
7. The search finds the pages, the theme and "Chữ to" by other words, with or without Vietnamese marks.
8. Small motion: a popover fades out in 0.13 s, the month slides, the line of a price chart draws itself once. None of it with reduced motion or "Chữ to".
9. Firefox: the wheel over an open sheet no longer turns the pages behind it (found on 31/12, an older fault).

## Sign-in and the pet (owner, 28/12/2026; release 1.9.0)

The owner approved sign-in on every QHome site and, for this page, a personal zodiac pet. Off by default (`[account] enabled = false`); the owner decides when it is installed.

1. A guest sees no pet and no egg. While sign-up is closed the sign-in button is hidden too (`button = false`).
2. After signing in, an egg stands in the corner of the Today card where the mascot was. A press opens the account panel, which asks for the birth year and whether the birthday was before Tết, with that year's date. The year stays in the browser; only the animal and an optional name are stored.
3. Twelve drawings in the style of the two mascots, one per con giáp. The pet keeps the mascot's behaviour: it speaks on a tap only, wears the holiday outfits and has the same switch.
4. The panel also downloads the stored data, deletes it (asked twice) and signs out.
5. The owner accepted the twelve drawings on 30/12/2026. The egg hatches once, then the pet does one of four short tricks now and then: it waves, turns round, yawns and dozes off, or watches a butterfly. The first comes after 15 s, the next ones 1 to 2 minutes apart, at most three per page view; a tap plays one at once. None while somebody types, scrolls or reads its words, and none under reduced motion. From 23:00 to 5:00 it sleeps.

## Owner changes, 01/01/2027 00:00 to 00:10 VN (release 1.9.2)

The owner found the price strip and the tools card too low, and chose the taller of two mock-ups ("cho B").

1. From 1000 px the price strip is 76 px high (it was 52) and the tools card 108 px (72), with larger symbols, prices and tool icons. This replaces "same bar, larger symbols only" of 1.6.0. On a window 780 to 859 px high they are 62 px and about 94 px, from 700 px 56 px and about 84 px, so that the overview stays one page. On a short window (1080p at 150 %) they are 58 px and about 90 px, 85 px with "Chữ to", and the overview still fits one screen. The Today card gives up its spare height first, so at 2194 × 1080 the page is as high as before; at 1920 × 950 it is 32 px higher. Narrower than 1200 px the parts of a price cell are smaller, so that the arrow stays clear of the price.
2. The change arrows are "nicer, futuristic, standing out more": of three drawings the owner chose the double chevron, bright at the tip and fading towards the tail, over a soft glow. It does not move at rest.
3. Fault found on the way: the bright edge of the strip under the mouse was drawn round the whole overview, a line at the left and at the foot. It is round the strip again.

## Shared header of the QHome sites (owner, 01/01/2027; release 1.10.0)

The owner fixed one header for every QHome site: "show the buttons when there is room, fold them into a settings menu when the window gets small", menus that open on hover because a click would be one press more. The contract and the code copied from it are QHome-Network's (`vendor/qhome-header/NGUON.txt`).

1. "Chữ to" is an `A+` button, on every width with room for the cluster.
2. The theme menu behind the sun becomes three steps in the header, Auto, Light, Dark. This replaces the sun and moon rolling in the button (28/12/2026).
3. The language button shows the page's language and opens a menu with Tiếng Việt and English.
4. The account button is shown on every width; a guest's is a person on a phone.
5. The control sheet stays and opens on a press. On a narrow window its head holds the three choices; there is no second settings button.
6. The account panel opens under the mouse like the other header menus (the contract); a click or typing in it keeps it open.
7. The page no longer goes away and comes back to take over a sign-in from another site (`qid-client` 0.3.0): it asks in a hidden frame.

## Owner changes, 02/01/2027 12:28 VN (release 1.10.1)

The owner approved the whole plan made from the audit of 1.10.0 ("đã ok theo đề xuất"). This release is its first part, the defects; the layout changes come with 1.11.0 and 1.12.0.

1. A reload stays on the page that was on screen, at the same place in it. The address names that page while the visitor scrolls, and Back and Forward open the pages they name.
2. "Chữ to" enlarges the calendar, the markets and the news on a desktop too, not the overview alone.
3. Đu đỉnh shows one age, its video's. "Cũ · 1 giờ", the age of the last read, was taken for it; when the channel was last read is in the about box.
4. The service chip opens the list of the apps with their states. This replaces the jump to the Apps group (contract A10), which did nothing to see on the overview.
5. The lunar day stands centred under the day, and a red line at the foot of the cell marks a holiday. This replaces the lunar day in the corner and the underline (20/12/2026); the sizes stay 24 and 13 px.
6. A news row on a phone is 72 px high (64), so that two lines of title and the source keep clear of the lines between the rows.
7. Around 1024 px AI stands over the brokers, each in one row, and a price keeps clear of the dividers.
8. Offline the service chip says that there is no connection (where it has no room for words, "–/–" and the dashed mark), and the search box says that Google cannot be searched. With only the QHome server away, the search box still offers Google.
9. Behind a loaded map no link is left for Tab to find, and "Mở TradingView" stands in the middle.

## Owner changes, 02/01/2027 12:28 VN (release 1.11.0), first part: the overview

The second part of the same plan. Points marked C differ from an earlier choice of the owner and were approved by name.

1. The Today card says the weather in one place, its top right: now, the day's low and high with the feels-like, the age and the source. Four tiles follow: air, UV, humidity, wind. Two lines of small text went.
2. C1. The rain of the next six hours is one sentence ("Có mưa trong 6 giờ tới", "Hầu như không mưa", "Không mưa") with the wettest hour at its end. The six columns of mm (20 and 21/12/2026) stand under it only when the six hours bring 0.5 mm or more.
3. C2. No frame round the day's quality (20/12/2026): the lunar date carries the tag, gold for hoàng đạo and red for hắc đạo, with Hợp and Kỵ in one line each. The sun stands beside them, its next event first.
4. The days to Tết stand in a gold tile with a large number, the next two holidays beside it (one under 1280 px), each with its date. All the names stay whole where the window is 900 px high; lower, one line each with the whole name in the tooltip.
5. C6. The groups of apps are about 142 to 150 px high, and every group's logos have one size.
6. C7. "Tin mới", the three latest domestic headlines, under Đu đỉnh, from 1200 px wide and 700 px high (900 px with "Chữ to"). It follows the same live source as the news page.
7. Đu đỉnh on the overview is one row lower: "chỉ để tham khảo" stands behind the video's age instead of the warning line, which stays on a phone. The whole note is in the about box of the card on the markets page (point 7 of the next part).
8. The control sheet leaves out search, back to top and support from 1000 px, where the header and the footer show them.

Found while building, decided by the agent and told to the owner with the pictures of this release, so not yet a choice of his:

- Under 1180 px the weather stands under the clock, not beside it. From 1180 to 1279 px it is beside it and the clock leaves the seconds out.
- From 1000 to 1279 px one holiday stands beside Tết, not two.
- On a window under 900 px high the rain columns are 44 px high (70), 36 px with "Chữ to", and with "Chữ to" "Tin mới" waits for 900 px, so that the overview keeps to one screen.

## Owner changes, 02/01/2027 12:28 VN (release 1.11.0), second part: calendar and markets

Points K1 to K4 and T1 to T4 of the same plan; C3 and C4 differ from an earlier choice of the owner and were approved by name.

1. K1. The day's details are a card of their own beside the month, always there, in place of the panel that covered it: lunar date, hoàng đạo or hắc đạo, Hợp, Kỵ, good directions, element, good hours, can chi, Trực, tomorrow. A press or an arrow key on a day shows that day. What QMystic says is for today alone, so another day leaves those four lines out.
2. C3, K2. A gold dot marks a hoàng đạo day, and a holiday has its short name under the numbers. In narrow cells (a phone, 1000 to 1279 px) both ran into the next day: there the dot stands beside the lunar day and the red line stays.
3. K3. The legend under the month names exactly the marks in it: the gold dot, "1/11", the red words, and the red line where cells are narrow.
4. K4. One look for links, and "Mở lịch" stands once, on the day's card.
5. T1. Each price has its 30-day line and the change in percent since the line's first day. The whole row opens the large chart, which has the change of the day, the link to the source and the age.
6. T3. One line at the foot of the prices says when they were read, petrol apart, and gold too when its reading has another age than the dollar's.
7. C4, T2. The prices stand over Đu đỉnh (19/12/2026: Đu đỉnh on top). Đu đỉnh is a compact card: name, title, "Mới nhất · N trước · chỉ để tham khảo". The warning sentence moved from the card into its about box.
8. T4. A clear layer lies over the loaded Windy and TradingView frames, so the wheel turns the page there too; a press gives the frame the mouse until the pointer leaves it or the frame leaves the screen. To be dropped if the owner does not like it: `.embed__veil` in `embed.css` and `embed.js`.

Found while building, decided by the agent and told to the owner with the pictures of this release, so not yet a choice of his:

- The month keeps its height while another day is shown, whatever the day's card needs, so that no cell moves under the pointer.
- From 1000 to 1199 px the buttons of the month stand in a row of their own, as on a phone.

## Owner changes, 02/01/2027 11:12 to 13:08 VN (release 1.11.0), third part: the scene

The owner asked for "a more beautiful" landscape at the foot of the page and chose from drawings, one theme at a time. This replaces the city of landmarks and the small house of 18 to 20/12/2026.

1. Light theme: drawing B, "Dọc đất nước", Vietnam along one water: terraced fields, Hạ Long, Hà Nội, Huế, Đà Nẵng, Hội An, the Chăm towers, Sài Gòn. Then "a little calmer too, not busy": colours nearer to the haze, fewer boats.
2. Dark theme: "a dream house in the countryside, a large one, with fields and gardens around it", with a car like a Lexus GX550, a motorcycle like a BMW GS1300, a dog and chickens. No maker's badge or name is drawn. House and car "subtle, not standing out": of two calmer levels he chose the first, "Dịu".
3. Constellations in pale gold that light up "only once in a while": one about every four minutes, for a few seconds, from 1760 px wide; none with reduced motion.

Found while building, decided by the agent and told to the owner with the pictures of this release, so not yet a choice of his:

- A fifth set of colours, for dawn, in the manner of the other four (day, golden hour, dusk, night).
- On a phone the scene is 128 px high, as before.
- On the 404 page the scene stands on the footer, as on the news page.
- `[scene] landmarks` in the configuration is read and does nothing; a host that still has it starts as before.
- The share picture `og.png` shows the new day scene.
