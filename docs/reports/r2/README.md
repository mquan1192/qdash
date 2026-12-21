# R2 gate pictures (R2-25g, T-108)

Stills of the final R2 page, taken from the commit that carries them. They
replace the earlier stills and highlight clips, which showed features the owner
removed on 20/12/2026 (the sun, the open sky, scenery mode, the hello bubble).
No video: the owner asked for no more video.

How they were made: the test-hooks build with the example configuration
(`config/example/qdash.toml`) and the seeded data of `tests/fixtures/seed/fresh`,
moved to the day of each picture; the mock upstream answers the health checks;
Chromium, locale `vi-VN`, time zone Asia/Ho_Chi_Minh, service worker blocked,
all other network blocked (so the world-prices frame is empty). Phone pictures
are 390 px wide at scale 2 (780 px), desktop pictures 1440 x 900. WebP, quality
76. This folder is 1.2 MB (limit 4 MB).

Clock: the ordinary day is 17/12/2026 10:12 (Ho Chi Minh City), the browser
clock fixed to the server's. The Tết picture uses the server clock set to
06/02/2027 10:12 and the real browser clock: with the browser clock fixed on an
occasion day the page marks itself `data-shell="old"` (a page kept from another
day), so the occasion would not show. The night picture is 17/12/2026 22:40,
theme on automatic.

## Pictures

Vietnamese, the four pages (`overview`, `calendar` = Lịch & Thời tiết,
`markets` = Thị trường, `news` = Tin tức), two widths, two themes:
`390-light-vi-<page>`, `390-dark-vi-<page>`, `1440-light-vi-<page>`,
`1440-dark-vi-<page>` (16 files).

English: `1440-light-en-overview`, `390-dark-en-overview`.

Occasion and night: `390-light-vi-tet-overview` (Tết 06/02/2027 at 390 px, the
mascot's greeting open), `1440-night-vi-overview` (an ordinary night at 1440 px).

Details: `1440-light-vi-rich-tooltip` (the rich tooltip of the first QHome tile,
Tử Vi, hovered), `print-a4-page1` (first page of the print PDF, A4, made from
the dark theme: print uses the light tokens).

| File | Size |
|---|---|
| `1440-dark-vi-calendar.webp` | 46 KB |
| `1440-dark-vi-markets.webp` | 43 KB |
| `1440-dark-vi-news.webp` | 52 KB |
| `1440-dark-vi-overview.webp` | 60 KB |
| `1440-light-en-overview.webp` | 60 KB |
| `1440-light-vi-calendar.webp` | 45 KB |
| `1440-light-vi-markets.webp` | 44 KB |
| `1440-light-vi-news.webp` | 52 KB |
| `1440-light-vi-overview.webp` | 60 KB |
| `1440-light-vi-rich-tooltip.webp` | 71 KB |
| `1440-night-vi-overview.webp` | 62 KB |
| `390-dark-en-overview.webp` | 55 KB |
| `390-dark-vi-calendar.webp` | 49 KB |
| `390-dark-vi-markets.webp` | 62 KB |
| `390-dark-vi-news.webp` | 66 KB |
| `390-dark-vi-overview.webp` | 56 KB |
| `390-light-vi-calendar.webp` | 49 KB |
| `390-light-vi-markets.webp` | 61 KB |
| `390-light-vi-news.webp` | 62 KB |
| `390-light-vi-overview.webp` | 55 KB |
| `390-light-vi-tet-overview.webp` | 56 KB |
| `print-a4-page1.webp` | 25 KB |
