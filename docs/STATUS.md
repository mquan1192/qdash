# qdash status

Updated: 2027-01-01, project thread.

| Item | Now |
|---|---|
| On the host | 1.9.4, installed 01/01/2027 10:42 VN, sign-in on since 00:02 (reported by QHome-Network) |
| Waiting to be installed | 1.10.0 (the shared header, sign-in without leaving the page) |
| Next | tag `v1.10.0`, then the owner calls the install of the header release of every QHome site together (deploy file `dashboard-v1.10.0` at QHome-Network, config unchanged) |

Values in force: [DESIGN.md](DESIGN.md). Tasks, decisions and model log up to 1.8.1, tasks up to 1.9.1: [STATUS-HISTORY.md](STATUS-HISTORY.md).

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
| T-140 | 1.9.2, owner 01/01/2027 00:10 VN: taller price strip and tools card, new change arrows, the strip's bright edge round the strip only (04 § release 1.9.2) | web/css desk, markets, tokens; specs, docs | merged (PR #35), not installed |
| T-141 | 1.9.3, owner 01/01/2027 (relayed by QHome-Network): the one-piece Q logo set of qhome-network `logo/` on the head icons, the header, the five QHome tiles, og.png and the README pictures | web/static, web/icons, docs/anh | merged (PR #36), not installed |
| T-143 | 1.10.0, owner 01/01/2027 (relayed by QHome-Network): the header shared by the QHome sites, and a sign-in from another site taken over in a hidden frame (`qid-client` 0.3.0), the account panel opening under the mouse | web/templates, web/css, web/js, vendor, qplat-web/security | done, not installed |
| T-142 | 1.9.4, owner 01/01/2027 ("every icon new, then one install"): the new QKit logo | web/icons, docs/anh | done |

## Decisions and assumptions

| Date | Decision / Assumption | Why | How to undo |
|---|---|---|---|
| 2026-12-30 | 1.9.0: sign-in off by default; the birth year is turned into a con giáp in the browser (Tết table from qplat-astro in the HTML) and never sent; one HTML for everyone; pets as one file per account plus seven daily copies; the yearly mascot is not printed while sign-in is on | Owner 28/12 (sign-in, pet), site contract 15b | `[account] enabled = false` |
| 2027-01-01 | `frame-src` gets `'self'` and the sign-in server while sign-in is on, and `/auth/silent-done` keeps the library's own policy (framed by this site only) | `qid-client` 0.3.0 asks in a hidden frame; without it the browser blocks the frame and the page goes away and back as before | `QID_SILENT=off` on the host |
| 2026-12-30 | `qid-client`, 0.3.0 since 1.10.0 (`vendor/qid-client/NGUON.txt`), copied into `vendor/` instead of a git dependency: the `qid` repository is private and this one is public | Reproducible public build | Publish the crate |
| 2026-12-30 | The calendar computes hoàng đạo, hắc đạo and Trực for any day; none on the 12 days a year when a solar month begins. Hợp and Kỵ stay QMystic's, for today only | the rule gives QMystic's own words on the five days compared (16, 17, 18, 30 and 31/12/2026); almanacs differ on the first day of a solar month | `text` in `/api/calendar`, `reading()` in `qdash-data/src/calendar.rs` |
| 2026-12-30 | "Mở VnExpress" stays under the domestic list though it has five papers | it is the source link of the config, also shown when the feed fails; every headline opens its own paper | `credit` of `[sources.news]` |
| 2026-12-30 | The tripwire on all scripts goes from 50 to 60 KB (owner, 30/12 22:09 VN: "Ok nâng trần, lên 60 chắc cũng đc"); 1.8.2 has 50.4 KB, 1.9.0 needs 55 | the first load stays at 8.5 KB of 60 | `js_total_bytes` in `tests/budgets.json`, two tests in `xtask` |
| 2026-12-30 | The limit of the theme change in the GPU scenario goes from 100 to 150 ms (owner, 30/12 23:14 VN: "phần đổi sáng tối bỏ qua, lâu tí ko sao") | 1.8.1 was at the old limit as well; runs of the same code passed and failed | `theme_pixels_ms` in `tests/browser/lib/gpu-report.mjs`, note in 06-BUDGETS |
