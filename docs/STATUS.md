# qdash status

Updated: 2026-12-30, project thread.

| Item | Now |
|---|---|
| On the host | 1.9.1 (`https://qhome.cloud/version`, seen 01/01/2027); sign-in on since 01/01/2027 00:02 (reported by QHome-Network) |
| Waiting to be installed | 1.9.2 (the one-piece Q logo set) |
| Next | the owner calls the install of 1.9.2 (deploy file `dashboard-v1.9.2` at QHome-Network, sign-in config unchanged) |

Values in force: [DESIGN.md](DESIGN.md). Tasks, decisions and model log up to 1.8.1: [STATUS-HISTORY.md](STATUS-HISTORY.md).

## Owner decisions needed
Answered questions are in 04-DESIGN-DIRECTIONS and in the tables below. Still open, none blocks work:
- Touch targets: the small "i" buttons and the legend keep the 24 px floor of WCAG 2.2 AA; widen their hit areas or not.
- A `main` ruleset on GitHub that requires CI.
- A history of the last checks per service (kept in memory): build it or not.
- Outside this repo: Cloudflare features that put scripts into the HTML (JS detections, automatic Web Analytics, Rocket Loader, e-mail obfuscation) stay off for qhome.cloud, or the CSP blocks them (RQ-06).

## Tasks

A line stays here until its release runs on the host, then it moves to the history file.

| ID | Task | Files | State |
|---|---|---|---|
| T-137 | 1.8.2, owner 30/12 21:31 and 21:37 VN: the whole audit of 1.8.1, card edges without the colour bands, the new Today card on a desktop | web/css, web/js/features, views, news and calendar data, locales, config sample, docs, specs | merged, not installed |
| T-138 | 1.9.0, owner 28/12 and 30/12: sign-in through QHome ID (`vendor/qid-client`), account panel, zodiac pet with hatching and four tricks, off by default | crates/qdash account, crates/qdash-data pets, web/js/account, web/css/account.css, web/art, vendor, docs, specs | merged, not installed |
| T-139 | 1.9.1, owner 31/12: an old logo still shows somewhere; `?v=<content hash>` on the head icons, the manifest icons and og.png | qplat-web assets, xtask assets, views, base.html | done; review by Sonnet, fresh context |
| T-141 | 1.9.2, owner 01/01/2027 (relayed by QHome-Network): the one-piece Q logo set of qhome-network `logo/` on the head icons, the header, the five QHome tiles, og.png and the README pictures | web/static, web/icons, docs/anh | done; review by Sonnet, fresh context |

## Decisions and assumptions

| Date | Decision / Assumption | Why | How to undo |
|---|---|---|---|
| 2026-12-30 | 1.9.0: sign-in off by default; the birth year is turned into a con giáp in the browser (Tết table from qplat-astro in the HTML) and never sent; one HTML for everyone; pets as one file per account plus seven daily copies; the yearly mascot is not printed while sign-in is on | Owner 28/12 (sign-in, pet), site contract 15b | `[account] enabled = false` |
| 2026-12-30 | `qid-client` 0.2.2 (`vendor/qid-client/NGUON.txt`) copied into `vendor/` instead of a git dependency: the `qid` repository is private and this one is public | Reproducible public build | Publish the crate |
| 2026-12-30 | The calendar computes hoàng đạo, hắc đạo and Trực for any day; none on the 12 days a year when a solar month begins. Hợp and Kỵ stay QMystic's, for today only | the rule gives QMystic's own words on the five days compared (16, 17, 18, 30 and 31/12/2026); almanacs differ on the first day of a solar month | `text` in `/api/calendar`, `reading()` in `qdash-data/src/calendar.rs` |
| 2026-12-30 | "Mở VnExpress" stays under the domestic list though it has five papers | it is the source link of the config, also shown when the feed fails; every headline opens its own paper | `credit` of `[sources.news]` |
| 2026-12-30 | The tripwire on all scripts goes from 50 to 60 KB (owner, 30/12 22:09 VN: "Ok nâng trần, lên 60 chắc cũng đc"); 1.8.2 has 50.4 KB, 1.9.0 needs 55 | the first load stays at 8.5 KB of 60 | `js_total_bytes` in `tests/budgets.json`, two tests in `xtask` |
| 2026-12-30 | The limit of the theme change in the GPU scenario goes from 100 to 150 ms (owner, 30/12 23:14 VN: "phần đổi sáng tối bỏ qua, lâu tí ko sao") | 1.8.1 was at the old limit as well; runs of the same code passed and failed | `theme_pixels_ms` in `tests/browser/lib/gpu-report.mjs`, note in 06-BUDGETS |
