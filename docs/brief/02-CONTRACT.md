# 02. Feature contract

Everything here must exist in qdash v1.0, in both languages. Layout and look are free. At D0, BUILD opens the live page `https://qhome.cloud/` (public) at 390 and 1440 px, completes this list with anything missing, and keeps it as the checklist for R1. A missing item blocks v1.0.

Completed at D0 on 17/12/2026 from the live page (Homepage 2.7.0, build 335): rows A10–A17, B1a, B1b, B2a, B3a, B8a and the notes under C and D were added; A3, A4, A8, A9, B3, B4, B7 were made precise. Group order on the live page: Tổng quan (with AI), Thị trường, Ứng dụng, Tin tức.

Owner change 18/12/2026 (layout v3, [04-DESIGN-DIRECTIONS](04-DESIGN-DIRECTIONS.md) § Owner feedback on the R1 preview and § Owner follow-up): the page is four full-viewport pages, Tổng quan, Thị trường, Lịch & Trời, Tin tức. Owner change 19/12/2026: the order is Tổng quan, Lịch & Thời tiết, Thị trường, Tin tức (en Overview, Calendar & Weather, Markets, News); the ids `#overview`, `#calendar`, `#markets`, `#news` stay. Rows A9, A10, A14, A16, B5, B6, B7 and the notes under C carry a dated note where they changed. The "Lối tắt" bookmark card is gone: its links (Gmail, Drive, Maps, Translate, News, Perplexity, YouTube, GitHub) are small logo-only links in the Shortcut zone of the overview. The front door's summary line ("Cửa chính · Cả nhà đều ổn · 9/9") and the "Ứng dụng nhà tự viết" subtitle are gone; the header chip keeps the summary.

Names in quotes are the current Vietnamese labels; the English label comes from [08-GLOSSARY](08-GLOSSARY.md).

## A. Header and global controls

| ID | Item | Today |
|---|---|---|
| A1 | Clock (seconds) and full date, Vietnamese locale. Change 02/01/2027: no seconds in a window 1180 to 1279 px wide, where the weather stands beside the clock | two datetime widgets |
| A2 | Greeting / brand "QHome" with the QN logo (gold and silver). Owner change 20/12/2026: the greeting leaves the Today card for the mascot's tooltip. Since 1.8.0 the mascot is off (`[mascot] show = false`), so no greeting shows | greeting widget + brand layer |
| A3 | Web search (Google, new tab); the live widget also has a search-engine picker ("Công cụ tìm kiếm") | search widget |
| A4 | Theme: Light / Dark / Auto, remembered. Clarification: on the live page Auto is labelled "Tự động, theo mặt trời" and follows sunrise/sunset in Ho Chi Minh City, not the system setting (see STATUS § Owner decisions). Owner change 01/01/2027 (shared header of the QHome sites): the header shows the three steps side by side, Auto, Light, Dark, in place of the menu; a narrow header keeps them in the control sheet. The choice, and "Chữ to", is shared with the other sites in the cookie `qhome_ui` | control dock |
| A5 | "Hiệu ứng" switch: all decorative motion on/off, remembered | control dock |
| A6 | Idle mode: after inactivity, motion stops and the page dims; any input wakes it | `initIdle` |
| A7 | Freshness: every live number shows its age; stale data is marked. Owner change 02/01/2027 (1.10.1): Đu đỉnh shows the age of its video alone; when the channel was last read is in the about box | `initFreshness` |
| A8 | Phone: section navigation bar (jump to groups), safe areas respected; search opens from a "Mở tìm kiếm" button | mobile nav |
| A9 | Footer: "QHome Dashboard · Maintained by mquan1192 · Build N", engine version linking to its release notes, version and build info, GitHub link, support QR / "beer" images (`https://r2.qhome.cloud/qhome-imgs-QRdonate.jpeg`, `https://r2.qhome.cloud/qhome-imgs-beer.png`). Owner change 18/12/2026: no "Người duy trì" (maintainer) line. Owner change 22/12/2026: no build line, the source link is the GitHub mark alone | footer |
| A10 | Service summary chip in the header: "Dịch vụ: 9/9 đang chạy" with the per-app list in its label; press jumps to the Apps group. Owner change 18/12/2026: the chip is the only status summary (the door's summary line is gone); the status legend is in the apps card's about box. Owner change 02/01/2027 (1.10.1): a press opens that about box, with the list of every app and its state first; the jump to the Apps group did nothing to see on the overview, where the group already is | `qhome-service-status` |
| A11 | Skip link "Bỏ qua tới nội dung" to the first group | skip link |
| A12 | Control dock (floating, collapsible "Thu gọn điều khiển"): theme (A4), effects (A5), bé Mây on/off (A13), search / palette "Tìm kiếm · Ctrl K", "Làm mới dữ liệu" (refresh all live data now), "Lên đầu trang" (back to top), donate popover "Ủng hộ" (A9). Owner change 02/01/2027: from 1000 px the sheet leaves out search, back to top and the donate row, which the header and the footer show; they stay commands of the palette | `qhome-control-dock` |
| A13 | Mascot switch, remembered (live page: "bé Mây"; from H1 v2 the mascot of the zodiac year, 04-DESIGN-DIRECTIONS § Owner choice). Owner change 22/12/2026: its tooltip opens on a click or a tap only, never by itself | dock `may` on/off |
| A14 | Section jump bar on desktop too: Tổng quan, AI, Thị trường, Ứng dụng, Tin (A8 is its phone form). Owner change 18/12/2026: it names the four pages, Tổng quan, Thị trường, Lịch & Trời, Tin tức (en Overview, Markets, Calendar, News), and marks the current one without changing any item's width. Owner change 19/12/2026: order Tổng quan, Lịch & Thời tiết, Thị trường, Tin tức (en Overview, Calendar & Weather, Markets, News) | `qhome-jump` |
| A15 | Under 1000 px, group headers are buttons that collapse / expand their group. From 1000 px a page has its title only and shows its cards, also after a collapse on a narrow window (owner change 30/12/2026) | group header |
| A16 | Every card has an "about" button ("Giới thiệu …") that opens a popover with the card's description; must work by tap and keyboard, not hover only. Owner change 18/12/2026: app tiles have no "i"; an app's about box opens from its row in the apps card's about box, and the tile shows the old site's hint as a tooltip on hover, keyboard focus and long press. Owner change 20/12/2026: on hover (after 300 ms) and keyboard focus the tooltip is large and complete, as on the old site: the app's name, its full description and its address in dark smoked glass; a long press on a phone keeps the small tooltip | `qhome-card-tooltip` |
| A17 | Head: favicon and apple-touch icon (QN mark), web app manifest, `description`; today the page sends `robots: noindex, nofollow` (keep unless the owner says otherwise) | `<head>` |

## B. Overview ("Tổng quan")

| ID | Item | Source (public) |
|---|---|---|
| B1 | "Lịch": lunar date, can chi, good/bad day, Vietnamese public holidays, upcoming events. Owner change 19/12/2026: on the Today card the good/bad day is a small mark beside the lunar date, a gold star "Ngày hoàng đạo" or an indigo crescent "Ngày hắc đạo", instead of the seal. Owner change 02/01/2027: no frame; the lunar date carries the tag "Hoàng đạo" or "Hắc đạo", under it the can chi, Hợp and Kỵ; the days to Tết in a tile with the next two holidays and their dates beside it (the next one only, 1000 to 1279 px wide) | `https://qhome.cloud/khk/api/lich-ngay` (QMystic), holiday ICS from the feed server |
| B1a | Month grid: solar date with the lunar day under it ("1/11" on the first of a lunar month; owner change 20/12/2026: the solar day large and clear, the lunar day small in the cell's corner; owner change 02/01/2027 (1.10.1): the lunar day small and centred under the solar day), previous / next month, "Hôm nay" button, today highlighted, "Mở lịch" link. Owner change 02/01/2027 (1.11.0): a gold dot marks a hoàng đạo day, a holiday has its short name under the numbers (a red line where the cells are narrow: a phone, 1000 to 1279 px), and the legend names the three marks; "Mở lịch" stands once, on the day's card | calendar widget |
| B1b | Day details: lunar year, can chi of day / month / year (by solar term), hoàng đạo / hắc đạo, "Hợp" and "Kỵ" activities, meaning, "Trực" of the day, directions (Hỷ thần, Tài thần, Phúc thần), ngũ hành and nạp âm, tomorrow's good/bad day, and the source note ("Thông tin tổng hợp từ KHK … chỉ để tham khảo văn hóa"). Owner change 02/01/2027 (1.11.0): a card of its own beside the month, always there, in place of the panel that opened over it. A press or an arrow key on a day shows that day: lunar date, hoàng đạo or hắc đạo, good hours, can chi, Trực and the next day, computed here for any day; Hợp, Kỵ, the directions and the element come from QMystic and stand there for today only | QMystic API |
| B2 | Weather for Ho Chi Minh City: now, today, sun arc with sunrise/sunset, moon phase (owner change 20/12/2026: a small moon beside the date, its tooltip with the phase, the lit share and the next full moon), season. Owner change 19/12/2026: the Today card also shows the chance of rain for the next six hours (a bar and the percentage under each hour), the day's high and low, and UV now and today's maximum beside the AQI. Owner change 02/01/2027: the rain of the next six hours is one sentence with its wettest hour; the column of mm per hour stands under it only from 0.5 mm in all; the low and the high, with the feels-like, stand under the weather now | generated weather feed (see RQ-03); show the attribution link "Dữ liệu thời tiết: Open-Meteo.com" (CC BY 4.0 duty) |
| B2a | Header sky strip ("celestial strip"): sun or moon on a day arc with progress; next event ("Mặt trời lặn 17:34" / "Mặt trời mọc ngày mai 06:04"); moon phase and sky ("Trăng thượng huyền · Nhiều mây"); TP.HCM temperature, feels-like, humidity, wind; AQI with category ("AQI 74 Trung bình"); details on tap/focus. Owner change 02/01/2027: the air, the UV, the humidity and the wind are four tiles of the Today card | celestial strip |
| B3 | "Dự báo mưa TP.HCM": Windy rain map (ECMWF). Owner change 02/01/2027 (1.11.0): over the loaded frame lies a clear layer, so the wheel turns the page; a press gives the frame the mouse until the pointer leaves it, and Tab reaches the frame directly | iframe `https://embed.windy.com/embed2.html?lat=10.7769&lon=106.7009&zoom=8&level=surface&overlay=rain&product=ecmwf&metricWind=km%2Fh&metricTemp=%C2%B0C`, link `https://www.windy.com/10.7769/106.7009` |
| B3a | Native rain summary above the map: next-6-hours sentence ("Ít khả năng mưa trong 6 giờ tới"), 3 days with high / low / rain %, hourly rain bars, a screen-reader sentence for the whole forecast, "Mở Windy" link, "Thử lại" when the map fails | weather feed |
| B4 | TradingView ticker: gold, crude oil, USD, Bitcoin; "Mở TradingView" link (`https://www.tradingview.com/`), "Thử lại" on failure. Owner change 19/12/2026: on the markets page it is the right column, as on the old site: the frame is 352 px tall at every width (four rows of about 88 px: XAUUSD, OILUSD, DXY, BTCUSD, so no symbol is cut), lazy as before, on the dark panel in both themes, with the "Mở TradingView" link in a strip under the frame once it has loaded (the loading words are hidden then). Owner change 22/12/2026 (1.1.2): one TradingView `market-overview` frame, a chart over the four symbols (XAUUSD, USOIL, `CAPITALCOM:DXY`, BTCUSD), at least 420 px tall at every width, transparent, in the page's theme. Owner change 02/01/2027 (1.11.0): the clear layer of B3 lies over this frame too | `https://feeds.qhome.cloud/tradingview-ticker-lite.html` |
| B5 | "AI" links: ChatGPT, Gemini, Copilot, Claude, Grok. Owner change 18/12/2026: in the Shortcut zone of the overview, the name under the logo. Owner change 19/12/2026: one compact Shortcut block under the apps, the AI links and the brokers (B6) side by side, the tools as icons only | `chatgpt.com`, `gemini.google.com`, `copilot.microsoft.com`, `claude.ai`, `grok.com` |
| B6 | "Thị trường": broker links VPBS, VCBS, VPS. Owner change 18/12/2026: in the Shortcut zone of the overview with their names under the logos; the brokers card of the markets page is gone. Owner change 19/12/2026: the brokers' own logos (source: vnlogos, `web/icons/SOURCES.md`) instead of letter badges | `neoinvest.vpbanks.com.vn`, `invest.vcbs.com.vn`, `smartone.vps.com.vn` |
| B7 | "Đu đỉnh": latest video status of the YouTube channel ("Mới nhất · 8 ngày trước"); pulses once when a new video appears (remembered per browser). Owner change 18/12/2026: its own zone on the overview (latest video and warning) besides the card of the markets page. Owner change 19/12/2026: on the overview a small card under Shortcut (about three or four app tiles: the video panel, the channel's name as its link, a "Mới" mark while the latest video is younger than 24 hours, which pulses a few times under full motion and then stays still, the title, one warning line); the full card stays on the markets page. Owner change 19/12/2026 (markets page): the full card is the top of the left column, its video panel beside the title, with the prices (B8) under it. Owner change 02/01/2027: from 1000 px the overview's card says "chỉ để tham khảo" behind the video's age instead of the warning line. Owner change 02/01/2027 (1.11.0, markets page): a compact card under the prices: the channel's name as its link, the video's title, "Mới nhất · N trước · chỉ để tham khảo"; the whole warning sentence is in its about box | generated feed; link `https://www.youtube.com/@autuchungkhoan-uinhbanay9798/videos` |
| B8 | "Giá trong nước": USD sell rate, SJC gold bar, E10 RON 95-V petrol. Owner change 19/12/2026: on the markets page the left column, under the Đu đỉnh card (B7); the right column is the ticker (B4); below 900 px one column in the order Đu đỉnh, prices, ticker; from 1360 × 820 the three cards fill the page's snapport. Owner change 02/01/2027 (1.11.0): the prices first, Đu đỉnh under them, and the same order below 900 px; each row has its 30-day line with the change in percent since the line's first day, and the whole row opens the large chart | generated feed (see RQ-03) |
| B8a | Per price: buy and sell where they exist, change with arrow (USD and gold vs start of day; petrol vs the previous price adjustment, with its date), unit ("đ", "tr" per lượng, "đ/lít"), a source line (Vietcombank cash rate; SJC bar listed by PNJ; Petrolimex Region 1), a link to the source page, and the update time of the card. Owner change 02/01/2027 (1.11.0): the row keeps the buy price, the name of the source and the percent of 30 days; the change of the day, the link to the source page and the row's own age are in the large chart, and one line at the foot of the card says when the prices were read (petrol apart, gold too when one of the two was not read). A stale row says its own age | `vietcombank.com.vn` rate page, `pnj.com.vn/site/gia-vang`, `giaxanghomnay.com` |

## C. Apps ("Ứng dụng")

Each card: icon, name, one-line description, link, live status (up / slow / down), whole card clickable. Vietnamese name on top, app name in the subtitle (owner's rule since 17/12/2026).

| ID | Name | Subtitle | Link | Health check |
|---|---|---|---|---|
| C1 | Mật khẩu | Vaultwarden: két mật khẩu | `https://luupass.qhome.cloud` | the link |
| C2 | Lưu trữ | SFTPGo: tệp và chia sẻ | `https://luutru.qhome.cloud` | the link |
| C3 | Ảnh | Immich: album gia đình | `https://photo.qhome.cloud` | the link |
| C4 | Nhạc | Navidrome: thư viện nhạc | `https://nhac.qhome.cloud/` | the link |
| C5 | Phim | Jellyfin: phim tại nhà | `https://media.qhome.cloud/` | the link |
| C6 | Kế hoạch | QTask: sự kiện & công việc | `https://wd.qhome.cloud/` | the link |
| C7 | Tử Vi | QMystic: lá số, chọn ngày | `https://mystic.qhome.cloud/` (since 1.3.0) | `/healthz` |
| C8 | Chứng Khoán | QStock: dự báo giá đóng cửa | `https://stock.qhome.cloud/` | `/healthz` |
| C9 | Luật Việt | QLaw: tra cứu luật Việt Nam | `https://law.qhome.cloud/` (since 1.3.0) | `/healthz` |
| C10 | Sức Khỏe (new in 1.3.0) | QHealth: thông tin sức khỏe | `https://health.qhome.cloud/` | `/healthz` |

Every app card also has the "about" popover (A16) with a short description list (for example QMystic: chart, choosing days, divination, feng shui, prayers, dictionary). The status dot must never collide with the subtitle (03 § Lesson 6).

Owner change 18/12/2026: a tile shows the logo and the short name only, no dot and no "i"; a small badge on the icon marks an app that is slow (amber) or down (red), nothing when up or unknown; the status words stay in the link's accessible name. The hint of the old site (`hint`, vi and en, in the config) is the tile's tooltip and accessible description. Kế hoạch uses the dark QTask icon; the QMystic icon has its yin-yang core.

Icons: QMystic `https://qhome.cloud/khk/yinyang.svg` (its yin-yang core turns on hover when effects are on), QLaw `https://qhome.cloud/luat/static/icons/favicon.svg` (static; the animated `logo.svg` must not be used on the card, it cost 15 % CPU), others from homarr-labs/dashboard-icons or the app's own icon. Live icons on 17/12/2026: Mật khẩu `https://qhome.cloud/khk/assets/icons/bitwarden.svg`, Ảnh `https://qhome.cloud/khk/assets/icons/immich.svg`, Kế hoạch `https://wd.qhome.cloud/icon.svg`, Chứng khoán `https://qhome.cloud/khk/assets/icons/chung-khoan.svg`, brand `https://qhome.cloud/khk/assets/brand/qn-dock-96.png` and `favicon-180.png`; Lưu trữ, Nhạc, Phim and the AI / Đu đỉnh links from dashboard-icons. qdash self-hosts every icon (no runtime CDN).

## D. News ("Tin tức")

| ID | Item | Source |
|---|---|---|
| D1 | "Tin Trong Nước" (headlines from VnExpress, Thanh Niên, Tuổi Trẻ, Dân trí and CafeF via a Google News search; see RQ-03). Owner change 02/01/2027: the three latest also on the overview ("Tin mới"), from 1200 px wide and 700 px high (900 with "Chữ to") | `https://feeds.qhome.cloud/news_domestic.html` (generated); since 1.4.0 the newspapers' own RSS, CafeF through Google News |
| D2 | "Tin Thế Giới" (Google News headlines) | `https://feeds.qhome.cloud/news_world.html` (generated); since 1.4.0 the newspapers' own RSS |

Each news card shows "Cập nhật lúc HH:MM", a source link ("Mở VnExpress" `https://vnexpress.net/`, "Mở Google News" `https://news.google.com/`) and "Thử lại" on failure.

In qdash, headlines should be rendered natively from the feed data (JSON), not in an iframe, if the feed job can emit JSON (decide in R0).

## E. Decorative layers (must remain possible, may be redesigned)

On the live page: a sky / celestial layer by real time (sun rays, moon), seasonal touches, an occasional shooting star at night, a text marquee for long headlines, liquid-glass surfaces on floating controls (dock, phone section bar). All of them stop under reduced motion, effects off and idle mode. Added in R2 (20/12/2026): the rows below, as `tests/contract.json` checks them.

| ID | Item | Today |
|---|---|---|
| E | At rest the sky and the glass are drawn, effects are on, nothing animates, at most five glass surfaces are in view (three until 1.6.0) | sky layer, dock glass |
| E1 | Sky by the real time: dawn, day, golden hour, dusk and night draw the day or the night scene; Auto follows the sun (A4). Owner change 20/12/2026: no sun or moon on the sky (the moon of the day is on the Today card, B2), and a smaller scene, low at the foot of the page | celestial layer |
| E2 | Seasonal touches: an ordinary day has none; Tết, Trung thu and Noel bring a decoration, the mascot's outfit, a greeting and one effect (since 22/12/2026 the Noel snow falls on, light, while the page is in use; the other days dress the same way: [04-DESIGN-DIRECTIONS](04-DESIGN-DIRECTIONS.md) § Owner changes, 22/12/2026 14:57); the rain look has the straw hat and no effect | seasonal touches |
| E3 | Shooting star: in the night sky only, once, 0.9 s, leaving no node and no animation; not by day, not with effects off | shooting star |
| E4 | Glass: frosted header capsules or phone bar, painted see-through cards, a solid search palette with a painted rim; at most five glass surfaces on every page and with the palette open (owner choice 28/12/2026, "Kính nổi"; before: 19/12/2026) | liquid-glass dock and phone bar |
| E5 | The layers stop under effects off and reduced motion: no animation, no actor, no effect; the still decoration stays | stop under reduced motion, effects off, idle |

The text marquee for long headlines has no row in `tests/contract.json` yet: long headlines end with an ellipsis and keep the full title in `title` (R1-PLAN, D1, D2).

## F. Scene and page states (R2)

New in qdash: the owner's choices of 19/12/2026 ([04-DESIGN-DIRECTIONS](04-DESIGN-DIRECTIONS.md) § Owner choice on revealing the scene and § Owner feedback on the overview redesign preview) and the R2 motion. Added 20/12/2026, as `tests/contract.json` checks them.

| ID | Item | Decided |
|---|---|---|
| F1 | Today card: a clear glass card of the cards' family (no blur), no heading or greeting; the mascot in its top right corner, its tooltip on a tap (off since 1.8.0, `[mascot] show = false`; on a desktop the weather now stands in that corner since 1.8.2); the moon beside the date, its tooltip on hover or focus; no sun or moon on the sky (replaces the open-sky Today of owner choice A, 19/12/2026) | owner changes, 20/12/2026 |
| F2 | ~~Scenery mode "Ngắm cảnh"~~: removed by the owner on 20/12/2026 ([04-DESIGN-DIRECTIONS](04-DESIGN-DIRECTIONS.md) § Owner changes, 20/12/2026, item 8): no header button, no control-sheet row, no idle fade; idle mode (A6) is unchanged | owner choice B, 19/12/2026; removed 20/12/2026 |
| F3 | Markets page: two columns from 900 px (Đu đỉnh and the prices on the left, the ticker on the right), one column on a phone, the ticker frame at least 420 px (B4, B7, B8) | owner, 19/12/2026, 22/12/2026 |
| F4 | Section bands: the heading of each lower page is a tinted band, with a collapse toggle of at least 40 px under 1000 px (A15) | R2-17 |
| F5 | Number roll: a new value rolls in by transform only; its text is the new value; the rolling boxes are hidden from screen readers and gone afterwards | R2-12 |
| F6 | Command palette: Ctrl K (⌘K on Apple platforms) or the header chip opens a combobox over a listbox of labelled groups; Google is the last row (not there while the browser has no connection, 1.10.1); Escape gives focus back (A3, A12) | R2-07 |
