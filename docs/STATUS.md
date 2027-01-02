# qdash status

Updated: 2027-01-02, project thread.

| Item | Now |
|---|---|
| On the host | 1.10.0, installed 01/01/2027 16:48 VN, sign-in on (reported by QHome-Network) |
| Waiting to be installed | 1.11.0 (PR #40, #42, #43, #44), which takes the place of 1.10.1 in the queue of `qhome-network`; no tag yet; waits for the owner's call |
| Next | 1.12.0 (phone, news, search), the last batch of the plan; the plan the owner approved on 02/01/2027 12:28 VN is in the project, its points in [04-DESIGN-DIRECTIONS](brief/04-DESIGN-DIRECTIONS.md) as each release brings them |

Values in force: [DESIGN.md](DESIGN.md). Tasks, decisions and model log up to 1.8.1, tasks up to 1.10.0: [STATUS-HISTORY.md](STATUS-HISTORY.md).

## Owner decisions needed
Answered questions are in 04-DESIGN-DIRECTIONS and in the tables below. Still open, none blocks work:
- Touch targets: the small "i" buttons and the legend keep the 24 px floor of WCAG 2.2 AA; widen their hit areas or not.
- A `main` ruleset on GitHub that requires CI.
- Outside this repo: Cloudflare features that put scripts into the HTML (JS detections, automatic Web Analytics, Rocket Loader, e-mail obfuscation) stay off for qhome.cloud, or the CSP blocks them (RQ-06).

## Tasks

A line stays here until its release runs on the host, then it moves to the history file.

| ID | Task | Files | State |
|---|---|---|---|
| T-144 | 1.10.1, owner 02/01/2027: the defects of the audit of 1.10.0: a reload stays on its page, "Chữ to" on all four pages, one age on Đu đỉnh, the service chip opens its list, the numbers of the phone calendar, the news rows, the layout at 1024 px, offline wording (04 § release 1.10.1) | boot.js, jump.js, status.js, palette.js; pages, desk, calendar, markets, news, embed, overlays css; header, door, about, dudinh, search templates; specs, docs | merged (PR #40), waits for the install |
| T-145 | 1.11.0, first part, the overview: weather in one place, four tiles, rain as a sentence, no frame round the day, Tết in a tile, "Tin mới", lower group cards, shorter control sheet (04 § release 1.11.0) | today.rs, news.rs; today, desk, news, markets, motion, overlays css; today, dudinh-zone, news-top templates; locales; specs, docs | merged 02/01/2027 (PR #42), not installed |
| T-146 | 1.11.0, second part: the day's details beside the month, gold dots and short holiday names, prices first with their 30-day lines, a compact Đu đỉnh, a clear layer over the frames (04 § release 1.11.0, second part) | calendar.rs, markets.rs; calendar, markets, embed, pages, rain css; calendar, embed, live js; calendar, prices, dudinh, price-chart, embed templates; locales; specs, docs | merged 02/01/2027 (PR #43), not installed |
| T-147 | 1.11.0, third part, the scene: two new drawings, constellations, the day's colours for five times of the day, `[scene] landmarks` retired (04 § release 1.11.0, third part; tools/art/NOTES.md) | xtask/src/art; scene, scene-day, scene-night, life css; scene.js; scene and actor partials; qdash-config, views/sky.rs; tools/og, og.png; specs, docs | merged 02/01/2027 (PR #44), not installed |
| T-148 | Upkeep for the release after 1.11.0, owner 03/01/2027: Rust 1.101.0 and the crates, `qid-client` 0.3.1 (asks the sign-in service twice before it says it is away), Playwright 1.66.1, the advisories checked every day, two app descriptions in the sample config | rust-toolchain.toml, Cargo.toml, Cargo.lock, vendor/qid-client, tests/browser, .github/workflows, config/example | in review, not installed |

## Decisions and assumptions

| Date | Decision / Assumption | Why | How to undo |
|---|---|---|---|
| 2027-01-03 | A history of each app's checks over 24 hours, kept in memory, is built (owner, on a card, 00:32 VN 03/01/2027); it comes in a pull request of its own | the open question of this page is answered | leave that pull request out |
| 2027-01-03 | App descriptions name no version of the app (QKit) | the text on the host is changed only at an install, so a number there is soon wrong | the `about` of `qkit` in the config |
| 2027-01-02 | The rain columns hide under 0.5 mm in six hours, and also while there is no data, so the Today card on a phone is shorter then; on a desktop the other rows share the height | a chart of zeros says nothing (C1 of the plan) | `HARDLY_MM` in `views/today.rs` |
| 2027-01-02 | "Tin mới" is a second live card of `news.domestic`, not a source of its own; `news.js` now loads with the first screen from 1200 px | no new request to the feed, the same age rules | `news-top.html`, `.tnews` in `news.css` |
| 2027-01-02 | No scroll snap until the document has arrived (`data-landing` on `<html>`, set and dropped by `boot.js`); the page on screen is written into the address 200 ms after the scroll rests (`replaceState`, no new step in the history); its place is kept for a reload (`sessionStorage`, `qdash:at`), as Safari would go to the top of the page the address names. A visitor who scrolls meanwhile is left alone | On a reload the browser put the scroll back while only the overview was there, and the snap pulled it to the overview | the `data-landing` lines of `boot.js` and `pages.css`, `name()` in `jump.js` |
| 2027-01-02 | With "Chữ to" the English Markets page is up to 65 px taller than its page on a 1360 to 1536 px window; the pager then makes one more stop | the English note takes two lines; the Vietnamese page fits every size tried | the steps in `desk.css` |
| 2026-12-30 | 1.9.0: sign-in off by default; the birth year is turned into a con giáp in the browser (Tết table from qplat-astro in the HTML) and never sent; one HTML for everyone; pets as one file per account plus seven daily copies; the yearly mascot is not printed while sign-in is on | Owner 28/12 (sign-in, pet), site contract 15b | `[account] enabled = false` |
| 2027-01-01 | `frame-src` gets `'self'` and the sign-in server while sign-in is on, and `/auth/silent-done` keeps the library's own policy (framed by this site only) | `qid-client` 0.3.0 asks in a hidden frame; without it the browser blocks the frame and the page goes away and back as before | `QID_SILENT=off` on the host |
| 2026-12-30 | `qid-client`, 0.3.0 in 1.10.0 and 1.11.0, 0.3.1 after them (`vendor/qid-client/NGUON.txt`), copied into `vendor/` instead of a git dependency: the `qid` repository is private and this one is public | Reproducible public build | Publish the crate |
| 2026-12-30 | The calendar computes hoàng đạo, hắc đạo and Trực for any day; none on the 12 days a year when a solar month begins. Hợp and Kỵ stay QMystic's, for today only | the rule gives QMystic's own words on the five days compared (16, 17, 18, 30 and 31/12/2026); almanacs differ on the first day of a solar month | `text` in `/api/calendar`, `reading()` in `qdash-data/src/calendar.rs` |
| 2026-12-30 | "Mở VnExpress" stays under the domestic list though it has five papers | it is the source link of the config, also shown when the feed fails; every headline opens its own paper | `credit` of `[sources.news]` |
| 2026-12-30 | The tripwire on all scripts goes from 50 to 60 KB (owner, 30/12 22:09 VN: "Ok nâng trần, lên 60 chắc cũng đc"); 1.8.2 has 50.4 KB, 1.9.0 needs 55 | the first load stays at 8.5 KB of 60 | `js_total_bytes` in `tests/budgets.json`, two tests in `xtask` |
| 2026-12-30 | The limit of the theme change in the GPU scenario goes from 100 to 150 ms (owner, 30/12 23:14 VN: "phần đổi sáng tối bỏ qua, lâu tí ko sao") | 1.8.1 was at the old limit as well; runs of the same code passed and failed | `theme_pixels_ms` in `tests/browser/lib/gpu-report.mjs`, note in 06-BUDGETS |
