# 02. Feature contract

Everything here must exist in qdash v1.0, in both languages. Layout and look are free. At D0, BUILD opens the live page `https://qhome.cloud/` (public) at 390 and 1440 px, completes this list with anything missing, and keeps it as the checklist for R1. A missing item blocks v1.0.

Names in quotes are the current Vietnamese labels; the English label comes from [08-GLOSSARY](08-GLOSSARY.md).

## A. Header and global controls

| ID | Item | Today |
|---|---|---|
| A1 | Clock (seconds) and full date, Vietnamese locale | two datetime widgets |
| A2 | Greeting / brand "QHome" with the QN logo (gold and silver) | greeting widget + brand layer |
| A3 | Web search (Google, new tab) | search widget |
| A4 | Theme: Light / Dark / Auto (follows system), remembered | control dock |
| A5 | "Hiệu ứng" switch: all decorative motion on/off, remembered | control dock |
| A6 | Idle mode: after inactivity, motion stops and the page dims; any input wakes it | `initIdle` |
| A7 | Freshness: every live number shows its age; stale data is marked | `initFreshness` |
| A8 | Phone: section navigation bar (jump to groups), safe areas respected | mobile nav |
| A9 | Footer: version and build info, GitHub link, support QR / "beer" images (`https://r2.qhome.cloud/qhome-imgs-QRdonate.jpeg`, `https://r2.qhome.cloud/qhome-imgs-beer.png`) | footer |

## B. Overview ("Tổng quan")

| ID | Item | Source (public) |
|---|---|---|
| B1 | "Lịch": lunar date, can chi, good/bad day, Vietnamese public holidays, upcoming events | `https://qhome.cloud/khk/api/lich-ngay` (QMystic), holiday ICS from the feed server |
| B2 | Weather for Ho Chi Minh City: now, today, sun arc with sunrise/sunset, moon phase, season | generated weather feed (see RQ-03) |
| B3 | "Dự báo mưa TP.HCM": Windy rain map (ECMWF) | iframe `https://www.windy.com/10.7769/106.7009` |
| B4 | TradingView ticker: gold, crude oil, USD, Bitcoin | `https://feeds.qhome.cloud/tradingview-ticker-lite.html` |
| B5 | "AI" links: ChatGPT, Gemini, Copilot, Claude, Grok | `chatgpt.com`, `gemini.google.com`, `copilot.microsoft.com`, `claude.ai`, `grok.com` |
| B6 | "Thị trường": broker links VPBS, VCBS, VPS | `neoinvest.vpbanks.com.vn`, `invest.vcbs.com.vn`, `smartone.vps.com.vn` |
| B7 | "Đu đỉnh": latest video status of the YouTube channel | generated feed; link `https://www.youtube.com/@autuchungkhoan-uinhbanay9798/videos` |
| B8 | "Giá trong nước": USD sell rate, SJC gold bar, E10 RON 95-V petrol | generated feed (see RQ-03) |

## C. Apps ("Ứng dụng")

Each card: icon, name, one-line description, link, live status (up / slow / down), whole card clickable. Vietnamese name on top, app name in the subtitle (owner's rule since 17/12/2026).

| ID | Name | Subtitle | Link | Health check |
|---|---|---|---|---|
| C1 | Mật khẩu | Vaultwarden: két mật khẩu | `https://luupass.qhome.cloud` | the link |
| C2 | Lưu trữ | SFTPGo: tệp & chia sẻ | `https://luutru.qhome.cloud` | the link |
| C3 | Ảnh | Immich: album gia đình | `https://photo.qhome.cloud` | the link |
| C4 | Nhạc | Navidrome: thư viện nhạc | `https://nhac.qhome.cloud/` | the link |
| C5 | Phim | Jellyfin: phim tại nhà | `https://media.qhome.cloud/` | the link |
| C6 | Kế hoạch | QTask: sự kiện & công việc | `https://wd.qhome.cloud/` | the link |
| C7 | Tử Vi | QMystic: lá số, chọn ngày | `https://qhome.cloud/khk/` | `/khk/api/health` |
| C8 | Chứng khoán | Báo cáo hằng ngày | `https://qhome.cloud/chung-khoan/` | the link |
| C9 | Luật Việt | QLaw: tra cứu luật Việt Nam | `https://qhome.cloud/luat/` | `/luat/healthz` |

Icons: QMystic `https://qhome.cloud/khk/yinyang.svg` (its yin-yang core turns on hover when effects are on), QLaw `https://qhome.cloud/luat/static/icons/favicon.svg` (static; the animated `logo.svg` must not be used on the card, it cost 15 % CPU), others from homarr-labs/dashboard-icons or the app's own icon.

## D. News ("Tin tức")

| ID | Item | Source |
|---|---|---|
| D1 | "Tin Trong Nước" (VnExpress headlines) | `https://feeds.qhome.cloud/news_domestic.html` (generated) |
| D2 | "Tin Thế Giới" (Google News headlines) | `https://feeds.qhome.cloud/news_world.html` (generated) |

In qdash, headlines should be rendered natively from the feed data (JSON), not in an iframe, if the feed job can emit JSON (decide in R0).

## E. Decorative layers (must remain possible, may be redesigned)

- Sky / celestial layer by real time (sun rays, moon), seasonal touches, occasional shooting star at night.
- Text marquee for long headlines.
- Liquid-glass surfaces on floating controls (dock, phone section bar).

All of them stop under reduced motion, effects off and idle mode.
