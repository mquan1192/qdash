# qdash status
Updated: 2026-12-18 15:50 UTC by Opus 5.5, coordinator
Coordinator: 2026-12-17 16:45 UTC, Opus 5.5 (last update 2026-12-18 09:05 UTC)
Phase: R2 (PR #4, draft). R1 merged (PR #2, 1b1e819): contract 176/176, both reviews PASS WITH FIXES with every major fixed, CI green. R2 plan: docs/research/R2-PLAN.md (T1; 26 tasks R2-00..25 in 7 waves). Wave 0 done (R2-00 glass: frosted, no refraction; R2-01 reserve; R2-21 release tests). Layout v3 (R2-L) merged 81da06c (four snap pages). CI green on 2a43606 (vitals pass after layout v3). R2-02 seams merged 843acd9. Next: wave 1 (R2-03, R2-04, R2-05; R2-06 after R2-L2), new live preview after R2-L2.

## Owner decisions needed
- (answered 19/12/2026: A + B) Scene reveal: A) open sky: the Today block loses its card frame and sits on the sky beside the sun/moon, a ~120 px scene band at the bottom stays free of cards; B) scenery mode: cards fade out after ~1 min idle or on a button, any input brings them back. Task T-085 starts after T-081 and T-084 merge (same CSS).
- (answered 18/12/2026) D0 closed with H1 v2; real build starts (owner chose "Chốt, làm thật luôn"). Feedback goes into R1/R2; a live preview at each milestone.
- (non-blocking, before v1.0.0) Should the GitHub Environment `release` require the owner as reviewer (one click per release)? Recommendation: yes (RQ-11).
- (owner, before v1.0.0) Release setup: six secrets in Environment `release`, tag rule `v*`, R2 lifecycle rule (abort multipart after 1 day); see RQ-11.
- (non-blocking) Group names: "QHome" / "Tiện ích" proposed in place of "Nhà làm" / "Selfhost".
- (answered 18/12/2026, the six R1 questions in docs/reports/R0.md) 1) App tiles show the short name only; long description in the "i" button and a hover tooltip; status dot small and balanced with "i"; the status legend is one small line, full legend on hover/tap (R1-14). 2) Show ALL bookmarks (brokers, AI, tools) as compact logo-only icons, no status dot; the name stays as accessible name and tooltip (R1-16). Đu đỉnh gets its own large card showing the item and its warnings in full (R1-12). 3) Real logos, never letter badges; licence checked per logo, sources in web/icons/SOURCES.md. 4) Footer version links to the README (R1-17). 5) QMystic Hợp/Kỵ stay Vietnamese in English mode (R1-09/R1-10). 6) Search: Google only (R1-15).
- (non-blocking) H3's 30-check service history kept in memory (lost on restart): build it or not.
- (inferred from the owner's day/night scenes, 18/12/2026: A, by the sun; owner may still say otherwise) Theme "Auto": the brief says "follows system", the live page says "Tự động, theo mặt trời" (sunrise/sunset in Ho Chi Minh City). Options: A) by the sun, falling back to the system setting when sun data is missing (recommended: what users know today); B) by the system setting only. Assumption until answered: A.
- (non-blocking, wording) Service status words: the glossary says "Đang hoạt động / Chậm / Ngừng"; the mockups use the warmer "Nhanh / Hơi chậm / Đang ngừng / Chưa rõ" on cards (glossary terms in tooltips). Recommendation: keep the warm words on cards, glossary terms in details; owner confirms.
- (for the home operator, in the D0 report) The config file will be `/etc/qdash/qdash.toml` (RQ-02).
- (for the home operator, in the D0 report) The CSP uses a script hash (RQ-06): Cloudflare features that inject scripts into HTML (JS detections, automatic Web Analytics, Rocket Loader, e-mail obfuscation) must stay off for qhome.cloud, or qdash switches to the tested nonce variant.
- (R1, non-blocking, asked in docs/reports/R1.md) Broker logos (VPBS, VCBS, VPS): no permissively licensed file exists (not in homarr-labs/dashboard-icons or simple-icons); the live site hotlinks each broker's favicon, which the CSP forbids. Options: A) a local icon folder on the server, outside the repo (`<data_dir>/icons/`), where the operator drops the three favicons (recommended: the public repo carries no file of unclear licence); B) owner confirms the files may be committed; C) keep the letter badges. Until answered: badges.
- (R1-14 note) Perplexity and other bookmark logos are looked up through `bookmarks::icon_url`; the door uses `icons::url`, so R1-14 moves the bookmark logo table into `icons.rs` if the door needs them.
- (R0, non-blocking) Real icon files for QMystic, QLaw, the brokers and the QN brand: add them to this repo (recommended, self-hosted) or load by URL.
- (after CI is green in R0) Turn on a `main` ruleset requiring CI.
- (only if needed) QMystic: English fields in `lich-ngay`, or a month endpoint if the clean-room lunar function fails its checks (another repository).
- (non-blocking, outside this repo) Feed jobs in the dashboard repo could also write plain `.json` with a schema number, and a check time in the Đu đỉnh file. qdash works without it (RQ-03). Recommendation: later, after R1.

- (R1, non-blocking, asked in docs/reports/R1.md) Touch targets: keep the 24 px floor for the small "i" and legend (WCAG 2.2 AA), or widen hit areas in R2.
- (R1, recorded) Jump bar: no "Lịch" item (does not fit at 360 px); nothing is marked while the calendar or Lối tắt group is current.

- (R2, non-blocking, defaults run) Nine owner questions in docs/research/R2-PLAN.md § 8 (landmarks, occasion effect frequency, outfits and greetings, scene life frequency, real-GPU/phone check, touch targets, PWA, rain touches, later mascots); asked in the R1 message to the owner.

## Tasks
| ID | Task | Tier | Model used | Files | State | PR |
|---|---|---|---|---|---|---|
| T-001 | Create STATUS.md, plan D0 | T2 | Opus 5.5 | docs/STATUS.md | done | — |
| T-002 | RQ-01 templates, RQ-02 config, RQ-10 i18n, RQ-13 fonts | T1 | Fable 5.2 high | docs/research/RQ-01.md, RQ-02.md, RQ-10.md, RQ-13.md | done | — |
| T-003 | RQ-03 live data, RQ-08 health, RQ-12 routing | T1 | Fable 5.2 high | docs/research/RQ-03.md, RQ-08.md, RQ-12.md | done | — |
| T-004 | RQ-04 sky drawing (measured), RQ-06 CSP | T1 | Fable 5.2 high | docs/research/RQ-04.md, RQ-06.md, docs/research/bench/ | done | — |
| T-005 | ARCHITECTURE-D0.md from the RQ answers | T1 | Fable 5.2 high | docs/research/ARCHITECTURE-D0.md | done (18 R0 tasks in § 12) | — |
| T-006 | Complete 02-CONTRACT from https://qhome.cloud/ | T2 | Opus 5.5 | docs/brief/02-CONTRACT.md | done (13 rows added, 7 made precise) | — |
| T-007 | Shared mockup kit: content (vi/en), icons, fonts, demo contract | T2 | Opus 5.5 | docs/mockups/shared/, docs/mockups/README.md | done | — |
| T-008 | Mockup H1 "Bầu trời nhà mình" | T2 | Opus 5.5 high | docs/mockups/h1/ | done (gate exit 0; rendered contrast 0 failures) | — |
| T-009 | Mockup H2 "Bản tin buổi sáng" | T2 | Opus 5.5 high | docs/mockups/h2/ | done (gate exit 0; rendered contrast 0 failures) | — |
| T-010 | Mockup H3 "Trạm điều khiển" | T2 | Opus 5.5 high | docs/mockups/h3/ | done (gate exit 0; rendered contrast 0 failures) | — |
| T-011a | Capture and rendered-contrast scripts | T3 | Sonnet 5.5 high | docs/mockups/tools/ | done (tested on a fake page) | — |
| T-011b | Run captures and contrast for H1–H3 | T3 → done by coordinator | Opus 5.5 (one script run each; no subagent needed) | docs/mockups/*/shots/, clips/, contrast/ | done: 0 failed steps × 3 | — |
| T-012 | Polish review and scores, fresh context | T1 | Fable 5.2 high | docs/reviews/D0-1.md | done: H1 7.6, H2 6.8, H3 7.2 (none ≥ 8) | — |
| T-013 | Fix review findings until every score ≥ 8 (pass 1: 3 subagents, one per direction) | T2 | Opus 5.5 high | docs/mockups/h1/, h2/, h3/ | pass 1 and pass 2 done, all re-captured (capture checks pass) | — |
| T-013s | Shared fix S1: one variable WOFF2 (26.6 KB, tnum) for all mockups; `svc=mixed` demo state | T2 | Opus 5.5 | docs/mockups/shared/, README | done | — |
| T-015 | Fresh polish re-review after fixes | T1 | Fable 5.2 high | docs/reviews/D0-2.md (done: H1 7.8, H2 8.0, H3 7.6), D0-3.md | done: D0-3 H1 8.3, H2 8.2, H3 8.0, 0 blocking | — |
| T-014 | D0 gate report (Vietnamese) | T2 | Opus 5.5 | docs/reports/D0.md, mockups gallery/ | done | — |
| T-016 | H1 v2 art: day city (mint), night countryside (OLED), zodiac mascots (horse, goat), accessories, occasion decorations | T2 | Opus 5.5 | docs/mockups/h1v2/art/ | done | — |
| T-017 | H1 v2 page: front-door launcher, own/selfhost groups, palettes, occasions, desktop glass, repo link, D0-3 fixes | T2 | Opus 5.5 | docs/mockups/h1v2/ | done (3 fix passes) | — |
| T-018 | Fresh reviews of H1 v2 | T1 | Fable 5.2 high | docs/reviews/D0-4.md (8.2), D0-5.md (8.6), D0-6.md (8.8, last major fixed after it) | done | — |

## Decisions and assumptions
| Date | Decision / Assumption | Why | How to undo |
|---|---|---|---|
| 2026-12-18 | HTTP client hyper + hyper-rustls, rustls with the ring provider (allowed despite the post-quantum deprecation note: public data only), system root store (webpki-roots licence not in deny.toml), `log` facade, `jiff` without tz database | R0-11; avoids C toolchain and OpenSSL licence | Switch provider when ring support ends |
| 2026-12-18 | Data: plain http only to loopback in tests; no redirects followed; state order expired > stale > empty > fresh; almanac expires at local midnight; per-source adapters in R1 | R0-11 | — |
| 2026-12-18 | Assets: CSS joined by order.txt; `<stem>.<16 hex>.<ext>`; br q11 + gzip; immutable for hashed, 86400 for 4 fixed names; release build fails without dist/; debug falls back to disk mode | R0-07 | — |
| 2026-12-18 | Budgets in CI: Playwright only (no Lighthouse); "simulated 4G" = 150 ms per request, 1.6 Mbit/s, CPU 4×; timings gate on the median of 5; limits in tests/budgets.json | RQ-07 | Change the profile in RQ-07 |
| 2026-12-18 | Release: minisign Ed25519 gate, attestation optional; publish job alone in Environment `release`; R2 keeps newest 5 + channel version and its predecessor, aborts if > 3 deletions; host script keeps current + 2 | RQ-11, owner's cleanup request | Change N in the workflow |
| 2026-12-18 | Font check verifies the committed WOFF2 against pinned hashes and reads tnum/HVAR with skrifa; no rebuild (RQ-13 prototype was not committed) | R0-06 | Commit a reproducible build script later |
| 2026-12-18 | Config model uses `[[apps]]` with `kind = own/selfhost`, `[[bookmarks]]` with categories and `section`, `[dudinh]`, `[[embeds]]`, `[[occasions]]` (solar or lunar MM-DD) instead of ARCHITECTURE-D0 § 5 groups/cards | Owner's H1 v2 wishes; § 5's card `kind` clashed | Rename keys before v1.0.0 |
| 2026-12-18 | Six data source ids: almanac, holidays, weather, markets, dudinh, news; Đu đỉnh read in feed mode until the channel id is known | RQ-03 | Native mode when the id is set |
| 2026-12-18 | App short names use the owner's capitalised form ("Mật Khẩu", "Kế Hoạch") | Owner's wording 18/12 | Glossary update |
| 2026-12-18 | CSP: non-page responses get only CSP and nosniff; csp-report rate limits (20 per client then 1/3 s; 200 global then 2/s), logs origin only, no IP or body | RQ-06 | Tune after T1 security review |
| 2026-12-18 | Logging through a `Log` callback until R0-11 picks a crate; trusted_proxies and listen/data_dir changes need a restart | Small R0 surface | Hot reload later |
| 2026-12-18 | qplat-astro has no dependencies; month can chi by lunar month (leap month repeats); dates before 1968 assume UTC+7 | Vietnamese almanac practice; R0-08 report | Add UTC+8 era if ever needed |
| 2026-12-18 | Correction to RQ-10 / § 4.5: ICU's 7/2/2027 for Tết is not a time-zone effect (UTC+8 also gives 6/2); still never use ICU for the lunar calendar | R0-08 measurement | — |
| 2026-12-18 | Page shell: group names "QHome" / "Tiện ích" used until the owner confirms; markets, calendar, news are "Sắp có" placeholders in R0 | R0-09; owner feedback 04 § H1 v2 | Rename in locales |
| 2026-12-18 | Health: of two samples the lower latency counts; checker state stays "starting" while any app has no result | RQ-08, R0-12 | — |
| 2026-12-18 | Test hooks are cargo feature `test-hooks` (QDASH_TEST_CHECKS, QDASH_TEST_NOW); never in release builds | § 9 | — |
| 2026-12-18 | Popovers sit next to their button where CSS anchor positioning exists, else centred; about box is a bottom sheet on phones; about buttons hidden below 760 px (open point for R1) | R0-09 | — |
| 2026-12-18 | Dark surfaces one step lighter than the mockup (owner: night cards stand out more); black brand icons inverted in dark | Owner feedback | — |
| 2026-12-18 | Vitals in the browser job use a glibc release build, budgets use musl; Playwright 1.63.0 pinned to match the local Chromium (Dependabot bumps it) | R0-14 | Upload the musl binary from the budgets job |
| 2026-12-18 | PRs merge with a merge commit (not squash) so the one allowed branch stays valid; the branch is fast-forwarded to main after each merge | Single-branch rule of this session | — |
| 2026-12-18 | Solar term from qplat-astro, not lich-ngay; partial lich-ngay answers accepted; market rows age per kind; parsers accept numeric offsets | R1-PAYLOADS § 9 | — |
| 2026-12-18 | Tile names clamp to two lines; AI tile names one step smaller on phones (about 10 % room) | CI Chromium measured text wider than local | — |
| 2026-12-18 | Weather 6-hour sentence: max hourly rain chance < 20 % unlikely, < 50 % possible, else likely; feed sun times dropped outside 05:00-07:30 / 17:00-19:00 | R1-05 (not in R1-PAYLOADS) | Change thresholds in weather.rs |
| 2026-12-18 | Markets keeps previous rows in memory only: after a restart a bad first row stays empty | FetchCx does not expose the held value | Hub change if it matters |
| 2026-12-18 | Đu đỉnh native: newest entry by published; Shorts links become watch links; m.youtube.com refused | R1-07 | — |
| 2026-12-18 | Almanac keys: unaccented kebab Vietnamese (Tỵ = `ti`, Tý = `ty`); partial answers never replace a complete one | R1-03 | — |
| 2026-12-18 | Occasions count down only inside their decoration window unless the route passes in_year (decide in R1-09: count down Tết all year) | R1-04 | — |
| 2026-12-18 | Release ShellCheck runs at default severity, so info findings (SC2015) fail; scripts use explicit if | CI run on PR #1 | — |
| 2026-12-18 | Workspace lint for unused workspace dependencies is off during R0 (`shortcut:` in Cargo.toml) | Crates add deps as tasks land | Turned on (deny) at the end of R0, 18/12 |
| 2026-12-18 | R0 runs on the same branch `claude/project-thread-fzj5tw` with one PR per phase (not one per task) | The platform session may push only to this branch | Split later if the owner opens other branches |
| 2026-12-18 | Owner: H1, revised as H1 v2 (04 § Owner choice); mockup and review first, R0 waits | Owner's D0 answer | Owner chooses again |
| 2026-12-18 | Owner: QTask (Kế hoạch) is own-built, so it is in "Nhà làm"; its repository stays out of the project (too heavy) | Owner | Config field `kind` |
| 2026-12-18 | Owner: mascot of the zodiac year, must be cute; changes at Tết | Owner | Config |
| 2026-12-18 | QMystic and QLaw icons copied from the owner's repositories (both Apache-2.0) | Real icons, self-hosted | Use stand-ins |
| 2026-12-17 | D0 work goes on one branch `claude/project-thread-fzj5tw` and one PR (D0 is one step) | The platform session may push only to this branch; D0 is docs and mockups only | Split into `d0/...` branches later |
| 2026-12-17 | Mockups are static HTML/CSS/JS under `docs/mockups/`, viewable from a file or any static server, no build | Cheapest to review; no product code before the direction is chosen | Delete the folder after R0 |
| 2026-12-17 | Assumption: theme Auto follows the sun in Ho Chi Minh City, system setting as fallback (as on the live page) | Users know it; brief said "system" | Switch Auto to `prefers-color-scheme` only |
| 2026-12-17 | Mockup icons: real ones for third-party apps (dashboard-icons, Apache-2.0) and the owner's QN kit; drawn stand-ins for QMystic, QLaw and brokers | Those files are on qhome.cloud, unreachable from the container | R1 self-hosts the real files |
| 2026-12-17 | Clarification: contract B2 gets the Open-Meteo attribution, D1 lists the real news sources; glossary adds "Chưa rõ" / Unknown | From RQ-03 / RQ-08 | Revert the lines |
| 2026-12-17 | Clarification: Unicode-3.0 (`unicode-ident`, `tinystr`) counts as permissive under 10-TEAM § 7 | Same terms as MIT-style; needed by every proc-macro | Replace the crates (not practical) |
| 2026-12-17 | Tết Đinh Mùi = 6/2/2027 (Vietnamese calendar, UTC+7); ICU's Chinese calendar says 7/2, so qdash never uses ICU for lunar dates | Checked: thuvienphapluat.vn, vtcnews.vn, cafef.vn (search 2026-12-17) | — |
| 2026-12-17 | Only a gallery is committed (`docs/mockups/hX/gallery/`, ≈ 2.3 MB each: key shots as WebP, 5 clips, metrics.json, made by `tools/gallery.py`); raw `shots/`, `clips/` and `rendered.json` stay ignored and are regenerated by `capture.mjs` | Keep the public repo small (≈ 15 MB per raw capture run) | Commit every raw run |
| 2026-12-17 | Strings the mockups keep locally (about texts, labels) move to Fluent files in R0, not to shared/data.js | The mockups are throw-away | — |
| 2026-12-17 | Clarification: A12 "control dock" may be a top-bar button that opens a control sheet (H2) instead of a floating dock; the contract fixes the controls, not their container | Layout is free (02-CONTRACT intro) | Restore a floating dock |
| 2026-12-17 | Live-site facts come from the public page through a browser on the owner's computer (the cloud container cannot reach qhome.cloud) | Network policy of the container | — |
| T-019 | R0-00a/b RQ-07 budgets in CI, RQ-11 signing and old-build cleanup | T1 | Fable 5.2 high | docs/research/RQ-07.md, RQ-11.md | done | #1 |
| T-020 | R0-01 workspace, CI; R0-02 config; R0-03/04 web security, i18n; R0-08 astro | T2 | Opus 5.5 | Cargo.toml, crates/*, .github/workflows/ci.yml | done | #1 |
| T-021 | R0-06 fonts | T3 | Sonnet 5.5 high | xtask/src/fonts.rs, web/fonts/ | done | #1 |
| T-022 | R0-07 assets, R0-11 data core | T2+ | Opus 5.5 high | xtask/src/assets.rs, crates/qdash-data/ | done | #1 |
| T-023 | R0-15 release workflow, prune scripts | T2 | Opus 5.5 | .github/workflows/release.yml, release/ | done (SC2015 fixed by coordinator) | #1 |
| T-024 | R0-09/10/12 page shell, JS modules, app health | T2 | Opus 5.5 high | crates/qdash, web/, xtask/src/lint.rs | done (172 tests, budgets well under) | #1 |
| T-025 | R0-05 locale content | T3 (+T1 check in R0-16) | Sonnet 5.5 | locales/ | done (13 glossary gaps for the T1 terms check) | #1 |
| T-026 | R0-13 budget gates | T3 high | Sonnet 5.5 high | xtask/src/{budget,loadtest}.rs, ci.yml | done: all gates pass (JS 9.2 KB, CSS 10.6 KB, p95 3.5 ms, RSS 10.8 MB peak) | #1 |
| T-027 | R0-14 browser tests | T2 | Opus 5.5 | tests/browser/, ci.yml | done: 88 + 8 vitals pass, 3 product fixes | #1 |
| T-028 | Security review of R0-03 surface | T1 | Fable 5.2 high | docs/reviews/R0-sec.md | done: 0 blocking, 1 major (no per-connection limits), 5 minor | #1 |
| T-029 | Fix R0-sec M1 and m1..m5 | T2 | Opus 5.5 | crates/qdash/src/serve.rs, qplat-web security.rs, qdash-config | done, each with a test | #1 |
| T-030 | R0-16 review | T1 | Fable 5.2 high | docs/reviews/R0-1.md | done: R0 PASS, 0 blocking, 2 major | #1 |
| T-031 | R1 plan | T1 | Fable 5.2 high | docs/research/R1-PLAN.md | done: 24 tasks, 7 waves | #1 |
| T-032 | R0-1 fixes (M1, M2, terms, licences, CI, layout) | T2 | Opus 5.5 | web/, locales/, NOTICE, CI | done: 209 Rust, 106 browser tests | #2 |
| T-033 | R1-00 payload shapes and fixtures | T2 | Opus 5.5 | docs/research/R1-PAYLOADS.md, tests/fixtures/upstream/ | done | #1 |
| T-034 | R1-01 seams | T2+ | Opus 5.5 high | crates/*, web/, locales/ (split) | done: page unchanged, 222 tests, interfaces in R1-PLAN § 9 | #2 |
| T-035 | R1-02 card kit | T2+ | Opus 5.5 | kit slice (R1-PLAN § 9) | done: six states, 316 Rust and 132 browser tests, contrast 182/0 | #2 |
| T-036 | R1-03 almanac adapter | T2 | Opus 5.5 | sources/almanac.rs | done: 13 tests | #2 |
| T-037 | R1-04 holidays and occasions | T2 | Opus 5.5 | sources/{holidays,occasions}.rs, ics.rs | done: 17 tests | #2 |
| T-038 | R1-05 weather adapter | T3 high | Sonnet 5.5 | sources/weather.rs | done: 11 tests | #2 |
| T-039 | R1-06 markets adapter | T3 high | Sonnet 5.5 | sources/markets.rs | done: 14 tests | #2 |
| T-040 | R1-07 Đu đỉnh adapter | T2 | Opus 5.5 | sources/dudinh.rs | done: 18 tests, fuzzed Atom reader | #2 |
| T-041 | R1-08 news adapter | T3 high | Sonnet 5.5 | sources/news.rs | done: 16 tests | #2 |
| T-042 | R1-09 Today card, /api/today | T2 | Opus 5.5 | views/today.rs, routes/api/today.rs, today* | done: one page-wide /api/today poller also feeds rain summary and day details (shared dependency with R1-11) | #2 |
| T-043 | R1-10 calendar card, /api/calendar | T2 | Opus 5.5 | views/calendar.rs, qdash-data calendar.rs, calendar* | done: 14 Rust, 34 browser tests; notes in commit cd0c2b2 | #2 |
| T-044 | R1-12 markets group, price strip, large Đu đỉnh card | T2 | Opus 5.5 | views/markets.rs, routes/api/markets.rs, prices/strip/ticker/brokers/dudinh | done: large card tops #markets, compact tile on first screen (full card does not fit) | #2 |
| T-045 | R1-16 bookmarks as logo-only icons by category | T2 | Opus 5.5 | views/bookmarks.rs, bookmarks*, web/icons/bookmarks/ | done: 7 Rust, 16 browser tests; 60 links fit 1 screen at 1440 | #2 |
| T-046 | R1-11 rain card | T2 | Opus 5.5 | views/rain.rs, rain* | done: 39 browser tests; weather_text carries the rain text | #2 |
| T-047 | R1-15 header, Google-only search, controls, jump bar, mascot switch | T2 | Opus 5.5 | views/chrome.rs, header/search/controls, overlays.css | done: Google only (first engine), jump bar Tổng quan/Ứng dụng/AI/Thị trường/Tin, 28 browser tests; theme-switch INP not yet measured | #2 |
| T-048 | R1-14 front door v2 (short names, small status dot + i, QHome / Tiện ích, logos) | T2 | Opus 5.5 | views/door.rs, door*, app-card, status.js | done: every app, AI link and Đu đỉnh tile on the first screen at 390 and 1440; 24 browser tests | #2 |
| T-049 | R1-13 news group, /api/news | T2 | Opus 5.5 | views/news.rs, routes/api/news.rs, news* | done: 15 + 15 headlines, 5 shown with a fold; 34 browser runs | #2 |
| T-050 | R1-17 footer, donate, head icons, 404 | T2 | Opus 5.5 | views/footer.rs, footer/404, web/static | done: footer, donate, head icons, 404; 62 tests | #2 |
| T-051 | R1-18 contract.json and suite tests, generated R1-contract.md | T3 high | Sonnet 5.5 | tests/contract.json, specs, docs/reports/R1-contract.md | done: 176/176 contract cells, suites extended to every section and overlay | #2 |
| T-052 | R1-20 integration and budgets; CI vitals (phone LCP ~1.6 s, CLS 0.0004), door legend clip, kit flakes, strip spacing | T2+ | Opus 5.5 | any product file (not R1-18 specs, not locales) | done: all gates green (phone LCP 832-924 ms median, thin margin: R2 risk; option A = no font preload, 730-800 ms with load CLS 0.001); first-load requests 37 by load+1 s vs tripwire 30 (icon sprite or new value in R2) | #2 |
| T-053 | R1-19 language pass + T1 tone check | T3 (T1 check) | Sonnet 5.5 + Fable 5.2 | locales/**, 08-GLOSSARY | done: calendar names stay Vietnamese in en, 13 glossary rows; T1 check PASS WITH FIXES (0 blocking, 2 major + 11 minor; major and most minor applied in 911c082; kept: \"Cả nhà đều ổn\", \"QHome Dashboard\" brand line, mixed end stops) | #2 |
| T-054 | R1-21 security review | T1 | Fable 5.2 | docs/reviews/R1-sec.md | done: PASS WITH FIXES; 0 blocking, M1 a panic in a feed parser stops the source for good (4 inputs), m1 unbounded log-once sets, m2 news link userinfo/backslash, m3 embed port bypass, m4 / not cached | #2 |
| T-057 | R1-23 security fixes of R1-sec | T2 | Opus 5.5 | qdash-data (hub, ics, weather, news), embed check, lints | done (merged 477032c): panicking fetch = failed attempt, 4 parser panics fixed, fuzz-style test, no-panic lints in qdash-data, bounded log-once, news links without userinfo/backslash, origin compare drops :443, / and /en/ cached per second and data generation; 397 Rust tests. Kept http:// news links and no host allow list (contract D1, RQ-03) | #2 |
| T-058 | R2 plan | T1 | Fable 5.2 | docs/research/R2-PLAN.md | done: 26 tasks in 7 waves, 9 owner questions with defaults | #4 |
| T-059 | R2-00 RQ-05 glass refraction (measured), RQ-09, RQ-14 | T1 | Fable 5.2 | docs/research/RQ-05/09/14, bench/rq-05 | done: frosted glass on header, Today, palette in v1.0, no refraction (invisible over the soft sky, 2-3x compositing cost); palette on desktop may refract later after a real-GPU run; CSP forms checked 16/16 | #4 |
| T-060 | R2-01 performance reserve (phone LCP ≤ 850 ms, requests ≤ 30) | T2+ | Opus 5.5 | product files (alone), tests/budgets.json | done (merged 175cd72): phone LCP median 720-764 ms local (CSS minify 26.8 -> 18.4 KB, no font preload with metric-matched fallback faces, icon sprite); requests 27-28; CLS 0; tripwire 850 ms + request count in vitals spec; pixel-identical | #4 |
| T-061 | R2-21 release cleanup gap (tests, CI job, README) | T3 | Sonnet 5.5 | release/**, ci.yml (one job) | done (d288e8e): two prune cases each (old channel kept with its previous; host after rollback), release-scripts CI job on every PR, operator paragraph; dash and bash --posix pass, ShellCheck clean | #4 |
| T-062 | R2-L layout v3 (owner feedback on the R1 preview: 4 pages with snapping, Shortcut, Đu đỉnh zone, no dot/i, hints, price arrows, icons, seal, reveal, hover glow) | T2+ | Opus 5.5 | all product files (alone), tests | done 81da06c: 523 functional + 10 vitals pass locally; phone LCP cpu4 624–660 ms, cpu8 824–872 ms (borderline vs 850 reserve); CSS 19.1 KB, JS 10.7 KB, requests 27–29, CLS 0. No broker logo found (letter badges kept, web/icons/SOURCES.md). Not done: per-page parallax | #4 |
| T-063 | R2-L2 one notch, one page: wheel paging on mandatory-snap screens (overview overflowed the snapport, a 120 px notch snapped back), pages fit the viewport, Today card empty band | T2 | Opus 5.5 | pages.css, jump.js or a pager feature, motion spec | done 5a048d1: pager in jump.js (one page per wheel gesture on mandatory-snap screens; zoom, horizontal, nested scroll, popovers left alone), pages fit the snapport 1360×820..2560×1440, Today sky box fills spare height; 530 functional pass, vitals pass alone (phone LCP 696–740 ms). UNKNOWN: real Mac trackpad / Windows mouse, owner to check | #4 |
| T-064 | R2-02 seams (R2-PLAN § 3 row + § 3.1 amendment): scene/fx slots, config keys of § 2.4, registry stubs, CSS files, /sw.js stub, Playwright projects, QDASH_TEST_LIFE, tools/art split | T2+ | Opus 5.5 | shared files of R2-PLAN § 3 | done 843acd9: 0 px diff at 390/1440 both themes; 419 Rust + 523 browser pass; JS first load +118 B, CSS +0; phone LCP 692–724 ms. Choices: life_gap_s two numbers 30–3600 ascending; idle.after_min ≤ 1440; greeting ≤ 60 chars; duplicate landmark is an error; example gives every occasion its outfit and decoration, only Tết a greeting (rest R2-18). data-shell still to do in R2-06 (CSP hash) | #4 |
| T-065 | R2-03 day scene v2 (world landmarks, river, sky slots, per-page regions) | T2+ | Opus 5.5 | tools/art/day.py, scene-day, actors-day, scene-day.css, sky.rs | done: five SVG boxes (shared sky + regions overview city/landmarks, markets riverside, calendar city edge + paddies, news kites) chosen by `<html data-page>`; 7 landmarks placed by sky::place from [scene] landmarks; slot tints; plane/boat/birds actors; scene 6.25 KB gz, actors 0.5 KB; phone LCP within noise of base. Open: scene barely visible (390: none on first screen; 1440: bottom ~110 px) until R2-10 makes `.scene` a fixed backdrop; night uses its own region names, align on `data-page` in R2-10; actor unit --u = max(h/360, w/1440) | #4 |
| T-066 | R2-04 night scene v2 (fields, pond, bridge, ducks, stars, moon phases, per-page regions) | T2+ | Opus 5.5 | tools/art/night.py, scene-night, actors-night, scene-night.css | done: three layers with four page parts (village+pond, river, paddies, Milky Way), ~130 stars, moon_glow from phase (no glow at new moon), phase test at 4 real instants, Trung thu ring slot `#trungthu-ring` (R2-05 must print it); scene 5.3 KB gz, actors 0.7 KB; phone LCP 740–800 ms vs base 792–844. Open: scene mostly hidden behind cards until R2-10 makes it a page backdrop; unused --scene-* night vars in scene.css (cleanup R2-20); h1v2 art README outdated (NOTES.md is the reference) | #4 |
| T-067 | R2-05 occasions and mascot server side (goat from Tết 2027, outfits, decorations) | T2 | Opus 5.5 | occasions.rs, views/{occasion,mascot}.rs, mascot/deco partials, web/art, decos.py | done: occasions::current (nearest dressed day wins, ties by config order; countdown-only days never dress), rain look (May–Nov, fresh rain codes, no dressed occasion), horse→goat at 2027-02-05T17:00Z, 10 outfits merged into #acc, decorations hang (<1100 px) / corner (≥1100 px), co-do for 30/4 and 2/9 (shared config change accepted), page-cache key has the local day; ordinary day +16 B gz; phone LCP ≈708 vs base ≈734 ms. Open: deco placement to revisit with the R2-10 backdrop; moon ring file web/art/deco-moon-ring.svg (#trungthu-ring) must be printed by the night scene on Trung thu; mascot half under header glass at 1440 | #4 |
| T-068 | R2-06 PWA (§ 2.6): worker, manifest, icons, precache, data-shell (boot.js change authorised by the coordinator) | T2 | Opus 5.5 | web/sw.js, features/pwa.js, manifest, routes/sw.rs, xtask assets precache, boot.js data-shell, pwa.spec | done fc5d6ce: worker 2.45 KB gz (network-first pages 3 s, cache-first assets, /api passes), manifest + icons (installability test), kill switch via [pwa] enabled=false, R0-sec n3, data-shell="old" after 120 s (boot hash changed, golden unchanged); first-load JS +28 B; 535 browser pass (card-rain 'beside the calendar' 1440 flaky, predates). Coordinator follow-up: new registry phase "late" (load + 3 s, then idle) for pwa so the request tripwire keeps room. Open: worker size gate in budgets; en cookie offline gets the vi page; R2-11 must skip effects under data-shell=old | #4 |
| T-069 | R2-10 scene as a still page backdrop (owner 19/12: no region change, no parallax) + scene life (actors, scheduler) | T2+ | Opus 5.5 | scene.css, scene.js, life.css, today.css, occasion.css, scene.spec | done: `.scene` fixed behind all pages, one still sky (page regions/parallax removed), data-page kept for the phone garland; actors via WAAPI one at a time, first 25–35 s, skipped when covered/off/reduced/idle/hidden/old shell; mascot 64 px clears the header (y 68 at 1440); Trung thu ring printed; budgets 6/6, phone LCP side by side 792/724 vs base 752/744 ms. Open: other three day regions still in HTML (display:none, drop in R2-01b); 390 raster per flight 6–19 ms cause unknown; on 1440 overview most actors skipped (cards cover tracks) | #4 |
| T-070 | R2-07 command palette | T2 | Opus 5.5 | palette/search js, palette.css, search.html, card-palette.spec | done: palette in the search popover (Ctrl/⌘K, /, roles combobox/listbox, Tab trap, focus return), folded vi search over apps+hints, Shortcut links, sections, days ("6/2/2027" opens the calendar day), commands from the control sheet, Google row last; axe clean; palette.js 5.2 KB gz; phone INP open 48–56 / typing 72 ms; desktop typing 64–104 ms under software rendering (blur redraw). Coordinator decisions: keep popover + script-made modality instead of native modal dialog (no-script path and contract); desktop typing INP revisited in R2-13 (lighter blur) or on a GPU run. Flaky: motion.spec trackpad burst at 1440 | #4 |
| T-071 | R2-08 GPU scenario harness | T3 high | Sonnet 5.5 | gpu.spec, lib/{trace,gpu-report}, gpu-real.sh, R2-gpu.md | done: 13 scenarios × 390/1440 × themes, CDP tracing + separate layer census, gpu.json → docs/reports/R2-gpu.md, gpu-real.sh (exits 3 on software GPU); idle gates pass (0 frames, layers = effects-off, 0 animations, theme→pixels < 100 ms); stable across 2 runs except active thread times (≤ 2×; compare builds with QDASH_GPU_RUNS≥3). Coordinator decision: idle ±5 % gate is structural at 0 frames (zero raster both, equal layers), as written when frames are drawn. Findings for R2-12: desktop hover glow costly in software (≈500 frames, raster 0.5–1 s per 10 s, peak 17–19 layers); idle overlay leaves a 9th layer. Real GPU NOT CHECKED | #4 |
| T-072 | R2-01b LCP reserve after the art: CI phone LCP 864–876 ms vs 850 tripwire on f21a2f9 (passes 1000 budget). Plan: only the active theme's scene in the first HTML, the other loaded on theme change; art after first paint; re-measure | T2+ | Opus 5.5 | day.py, scene templates, theme switch | done: day drawing is sky + city only (6.3 → 3.5 KB gz); only the active theme's scene in the first HTML, the other in <template id=qd-scene-alt> swapped in before paint (boot.js) and on toggle/auto switch (theme.js), every frame tested (128/128); HTML / gz 28.9 → 26.1 KB. Phone raster fixed: two whole-document restyles (body:has(popover) in header.css, :root[data-page] … :first-child in occasion.css) re-rastered the fixed sky; actor raster 15/4.5/13 → 0.12/0/0.15 ms. Art-after-LCP not done (no gain: LCP is CSS arrival + first layout). Open: phone LCP margin vs base unproven under load (CI to confirm); occasion layers → R2-11b; theme-switch gate borderline under load (PROPOSED: swap the other drawing at idle) | #4 |
| T-073 | R2-13 glass and surfaces (+ cheaper hover glow, palette typing INP) | T2+ | Opus 5.5 | glass/tokens/cards/header css, glass.spec, contrast-r2 | done: frosted glass with rim light and static sheen (header, Today, palette), flat palette lens, night surfaces a step up (night receipt 6/6 PASS, surface vs canvas 1.39), focus rings ≥ 2 px on glass, ≤ 3 glass surfaces incl. palette open, 4 fallbacks screenshotted; contrast receipt 30/30 PASS, re-measured by the coordinator over the R2-10 fixed backdrop (PASS); CSS +123 B gz. Hover glow throttled over glass (frames −10–14%, raster not lower). Coordinator decision: palette stays frosted (owner asked for glass; bench typing 56–64 ms < 100 ms budget; CI typing INP 104–120 ms is load-sensitive, watch in R2-20; a solid palette types at 40–48 ms if CI keeps failing). Accepted edits to cardfx.js/motion.css (R2-12 files). Open: hover peak layers from door.css tile lifts (R2-17); Safari has no reduced-transparency query | #4 |
| T-074 | R2-15 markets page polish | T2 | Opus 5.5 | markets.css, prices/dudinh/ticker partials, views/markets.rs, card-markets.spec | done: markets.css only, +632 B gz CSS; key numbers 20–30 px, strip/card symbols match, drawn CSS Đu đỉnh thumbnail (no image), dark ticker panel in both themes, card boxes equal across states ±1 px at 390–2560, markets page fits the snapport (top row grows to 620 px cap). Open: real TradingView ticker height UNKNOWN (feed page min-height 10rem vs our 76 px; old dashboard 352 px) needs a live browser check; ticker dark colours are literals until a shared dark token set; scene hook test moved to the news page at 1440 (markets cards now cover the dark actors' tracks) | #4 |
| T-075 | R2-16 rain and calendar polish (+ flaky card-rain test) | T2 | Opus 5.5 | rain/calendar css+js+partials, their specs | done: rain bars span the chart on one baseline with a "Bây giờ"/"Now" bar, dark Windy placeholder; 5/4-week months hide spare rows at the same box (CLS 0 on month change), month fills the card ≥1000 px, hoàng/hắc đạo marks match the overview colours; flaky "beside the calendar" fixed (30/30); CSS +380 B gz. Open: dark placeholder could move to embed.css and be shared with the ticker; palette lazy goto may shift rows >500 ms after input (not measured); 2560×1440 empty space under cards (same as base) | #4 |
| T-076 | R2-L3 owner fixes 19/12: QTask tile size/frame, broker logos (vnlogos), page order Overview → Lịch & Thời tiết → Markets → News, Hoàng đạo symbol instead of seal | T2 | Opus 5.5 | index.html (authorised), jump bar, icons, today partial/css, specs | done: Kế Hoạch icon on the same plate and size as the other apps; VPBS/VCBS/VPS logos from vnlogos (identification use, SOURCES.md); pages Tổng quan → Lịch & Thời tiết → Thị trường → Tin tức (ids kept, contract A14/A15 dated); star/crescent day pill beside the lunar date replaces the seal (coordinator aligned the calendar mark, 515425c). Open: icon sprite +11.4 KB gz with the logos, phone LCP +40–60 ms in A/B (INFERRED cause) → R2-L4 decides; en phone bar cuts labels at 320 px | #4 |
| T-077 | R2-L4 overview redesign (owner chose 19/12, option B): Today column ~45% with 6-hour strip (from weather hourly), sun and moon, UV only if the feed has it; right column QHome + Tiện ích, compact Shortcut (AI + brokers one block, tools icons), Đu đỉnh small card (3–4 tiles) UNDER Shortcut with a 'Mới' nudge for a video < 24 h; phone order Today, apps, Shortcut, Đu đỉnh | T2+ | Opus 5.5 | after R2-L3 and R2-15 merge | done: Today column with clock, lunar date + day pill, weather, 6-hour rain strip with high/low, UV now/max, sun times, moon (night-scene code), countdown, price strip; right column QHome + Tiện ích, one Shortcut block (AI + Chứng Khoán named tiles side by side, Công cụ icons), small Đu đỉnh card (≤ 420 px) under it with a 'Mới' mark (< 24 h, 3 pulses under full motion only); phone order Today, prices, apps, Shortcut, Đu đỉnh; equal Today boxes at 320–760 px (fixes the CI card-today 390 failure); broker logos in their own sprite after load (tile sprite 27.8 → 17.8 KB br); contract 176/176. Coordinator: dudinh feature moved from 'visible' to 'idle' so it stays off the phone's first paint. Open: phone LCP vs main −28…+56 ms under load (CI to confirm); phone requests at 30 (no spare) | #4 |
| T-078 | R2-11 occasion effects and mascot behaviour (§ 2.4) | T2+ | Opus 5.5 | features/{occasion,mascot}.js, occasion/mascot css, occasion.spec | done: six WAAPI particle effects (mai, spark, star, petal, lantern, snow) ≤ 2.9 s leaving 0 nodes/animations, rain clears the sun/moon, once a day per occasion (qdash:fx) with a replay row in controls/palette, shared free() check in core/stage.js so effects and scene actors never overlap, none under off/reduced/idle/hidden/overlay/old shell; mascot hop/tilt/blink, first-visit hint remembered (qdash:hint); occasion.js 3.9 KB gz only on effect days, budgets 6/6. Open: GPU gates fail during an effect (phone raster 19.4 ms, +16 layers; desktop 3.55 ms) → R2-11b after R2-01b finds the phone raster cause; long greeting can wrap toward the moon on phones; hint not reopenable by keyboard; data-mascot-default ignored (pre-existing) | #4 |
| T-079 | R2-12 rest (overview load entrance, number roll, popover entrance) + R2-14 (idle, effects switch) + motion.spec trackpad flake | T2+ | Opus 5.5 | cardfx.js, entrance.js, core/roll, idle.js, effects.js, motion.css, motion.spec | running (wt26) | #4 |
| T-080 | R2-11b occasion effect GPU gates: particles as few layers (raster ≤ 2 ms, ≤ +2 layers) | T2 | Opus 5.5 | occasion.js, occasion.css, fx.html, gpu.spec occasion row | running (wt27) | #4 |
| T-081 | R2-17 lower sections C, ≥ 40 px targets, overview right-column balance | T3 high | Sonnet 5.5 (effort high) | sections/news/door css, group-head/news templates, targets spec | running (wt28) | #4 |
| T-082 | R2-09 independent art and visual review (read-only) | T1 | Fable 5.2 | docs/reviews/R2-art.md | running | #4 |
| T-083 | R2-M2 markets page: left Đu đỉnh + 3 domestic prices, right TradingView vertical tickers (XAUUSD, oil, DXY, BTC) | T3 high | Sonnet 5.5 (effort high) | markets template/css, markets specs | running | #4 |
| T-084 | R2-G2 see-through liquid glass cards (rim light, sheen; real blur desktop only if GPU gates pass) | T2 high | Opus 5.5 (effort high) | glass tokens/css, contrast receipts, gpu.spec | running | #4 |
| T-085 | R2-S3 scene reveal: open-sky Today, free scene band, scenery mode (owner choice A+B) | T2 high | Opus 5.5 (effort high) | overview/scene css, scenery.js, specs | queued after T-081, T-084 | #4 |
| T-055 | R1-22 gate review | T1 | Fable 5.2 | docs/reviews/R1-1.md | done: PASS WITH FIXES, polish 7.4; 0 blocking, M1 day-details popover off screen, M2 stale badge covers credit at 1440, M3 en rain hour labels collide; 11 minor | #2 |
| T-056 | R1-23 fixes of R1-1 (M1-M3, m1-m3, m5, m7-m10, weekday case) | T2 | Opus 5.5 | overlays, today, rain, controls, door, jump bar, tests | done (merged f8bc179): popovers inside the window, stale AQI badge own line, en rain labels thinned, donate row, jump bar marks nothing for unlisted groups, about boxes for brokers and Lối tắt, source link in door about, short en date, steady Today height, 360 px fits, even tile rows, Đu đỉnh dot as badge, weekday case | #2 |

Owner, 19/12/2026 (23:54 VN): the coordinator may pick Fable, Opus, Sonnet or Haiku and the reasoning effort per task to fit it (Haiku/low lookups and repetitive work, Sonnet/medium routine code, Opus/high design, hard debugging and reviews, Fable large architecture).

## Model log
| Date | Task | Tier chosen | Why |
|---|---|---|---|
| 2026-12-17 | T-002..T-005 research | T1 | 07-RESEARCH D0 questions; choices costly to reverse |
| 2026-12-17 | T-006 contract | T2 | Needs judgement on the live page; coordinator work |
| 2026-12-17 | T-007..T-010 mockups | T2 | CSS, motion, design craft (default tier) |
| 2026-12-17 | T-011a capture scripts | T3 (high, touches code) | Fully specified; tested against a fake page |
| 2026-12-17 | T-011b capture runs | T3 | Mechanical runs of a checked script |
| 2026-12-17 | T-011b capture runs | T2 (coordinator) | Three script runs; a subagent would cost more than the run |
| 2026-12-17 | T-012 polish scores | T1 | Gate review, fresh context, never same tier as the builder |
| 2026-12-17 | T-013 fix passes 1 and 2 | T2 | Design and code fixes from review findings, one subagent per direction |
| 2026-12-17 | T-015 reviews D0-2, D0-3 | T1 | Fresh-context gate re-review, different tier from the fixers |
| 2026-12-18 | T-019 RQ-07, RQ-11 | T1 | Research before R0 (§ 3: research is T1) |
| 2026-12-18 | T-020 core crates | T2 | Default tier; specs in ARCHITECTURE-D0 § 12 |
| 2026-12-18 | T-021 fonts | T3 | Fully specified pin-and-check task |
| 2026-12-18 | T-022 assets, data core | T2+ (high) | Core code every later step builds on |
| 2026-12-18 | T-023 release | T2 | Security-sensitive scripts, needs judgement |
| 2026-12-18 | T-024 page shell | T2 (high) | Design craft plus code |
| 2026-12-18 | T-025 locale content, T-026 budgets | T3 | Specified by § 6 and RQ-07; T1 checks in R0-16 |
| 2026-12-18 | T-027 browser tests | T2 | Many judgement calls on flaky-free checks |
| 2026-12-18 | T-028 security review | T1 | Review in fresh context, different tier from the T2 builders |
| 2026-12-18 | T-029 security fixes | T2 | Code fixes from a T1 review; fixer differs from reviewer |
| 2026-12-18 | T-030 R0-16 review | T1 | Gate review in fresh context (§ 12) |
| 2026-12-18 | T-031 R1 plan | T1 | Architecture (§ 3) |
| 2026-12-18 | T-032 R0-1 fixes | T2 | Product code and design fixes from a T1 review |
| 2026-12-18 | T-033 R1-00 | T2 | Reading two private-to-us repos for shapes needs judgement on what may become public |
| 2026-12-18 | T-034 R1-01 | T2+ | Core seams every R1 task builds on |
| 2026-12-18 | T-039..T-041 adapters started early | T3 / T2 / T3 | Independent of the kit; markets and news fully specified, Atom parsing is security-sensitive |
| 2026-12-18 | T-035..T-038 wave 1 | T2+ / T2 / T2 / T3 | Per R1-PLAN rows: kit is core; almanac and holidays need judgement (partial answers, lunar dates); weather is fully specified |
| 2026-12-18 | T-042..T-045 R1-09, R1-10, R1-12, R1-16 | T2 | UI cards on the new kit with owner decisions to apply; one slice each, 10-TEAM § 3 default |
| 2026-12-18 | T-046, T-047 R1-11, R1-15 | T2 | Same: card slices with design judgement (plan rows say T2) |
| 2026-12-18 | T-048, T-049 R1-14, R1-13 | T2 | Plan rows say T2; door carries most owner decisions |
| 2026-12-18 | T-050 R1-17 | T2 | Plan row says T2 (icon export is a scripted one-off) |
| 2026-12-18 | T-051 R1-18 | T3 high | Plan row: well-specified test work; started beside R1-17 (disjoint files) |
| 2026-12-18 | T-052 R1-20 | T2+ | Cross-cutting performance and flake work needs judgement |
| 2026-12-18 | T-053 R1-19 | T3, T1 check | Plan row; Fable reviews Vietnamese tone in fresh context |
| 2026-12-18 | T-054, T-055 R1-21, R1-22 | T1 | Reviews in fresh context (10-TEAM § 3, R1-PLAN rows) |
| 2026-12-18 | T-056 R1-23 fixes | T2 | Small CSS/template fixes with tests across cards; default tier |
| 2026-12-18 | T-062 R2-L | T2+ | Cross-cutting layout and design change; owner-visible quality |
| 2026-12-18 | T-063 R2-L2 | T2 | Interaction change with input edge cases (trackpad, zoom, nested scroll) and budget risk; not routine |
| 2026-12-18 | T-064 R2-02 | T2+ | Shared seams every later R2 task builds on; mistakes multiply |
| 2026-12-18 | T-065 R2-03 | T2+ | Owner-visible art with size caps and a byte-exact generator |
| 2026-12-18 | T-066 R2-04 | T2+ | Owner-visible art on OLED, moon-phase correctness |
| 2026-12-18 | T-067 R2-05 | T2 | Specified server logic and tests; art in an existing style |
| 2026-12-19 | T-068 R2-06 | T2 | Specified by § 2.6 and RQ-09; CSP-sensitive but bounded |
| 2026-12-19 | T-069 R2-10 | T2+ | Owner-visible motion with paint/raster gates; cross-cuts both scenes |
| 2026-12-19 | T-072 R2-01b | T2+ | Measured perf work across art, templates and theme switching; needs side-by-side vitals judgement |
| 2026-12-19 | T-078 R2-11 | T2+ | Owner-visible motion with once-a-day rules and coordination with scene life; GPU and budget gates |
| 2026-12-19 | T-077 R2-L4 | T2+ | Owner-approved layout redesign of the first screen with data, budgets and LCP at stake |
| 2026-12-19 | T-079 R2-12+14 | T2+ | Motion with CLS/LCP gates; R2-14 (T3 in plan) folded in because it is serial on the same files and spec |
| 2026-12-19 | T-080 R2-11b | T2 | Bounded perf fix in one feature with a measured gate |
| 2026-12-19 | T-081 R2-17 | T3 high | CSS polish with clear specs; owner (19/12) lets the coordinator pick model and effort per task |
| 2026-12-19 | T-082 R2-09 | T1 | Fresh-context design review of owner-visible art (10-TEAM § 3: reviews on T1) |
| 2026-12-19 | T-070 R2-07 | T2 | Specified by § 2.7 and RQ-14; accessibility-heavy |
| 2026-12-19 | T-071 R2-08 | T3 high | Specified measurement harness, no product code |
| 2026-12-19 | T-073 R2-13 | T2+ | Owner-visible glass and night contrast with GPU/INP measurements |
| 2026-12-19 | T-074 R2-15 | T2 | Specified page polish with state-box assertions |
| 2026-12-19 | T-075 R2-16 | T2 | Specified page polish plus a flaky-test root cause |
| 2026-12-18 | T-059 R2-00 | T1 | Research with measurements (10-TEAM § 3) |
| 2026-12-18 | T-060 R2-01 | T2+ | Performance tuning across product files; default tier at higher effort |
| 2026-12-18 | T-061 R2-21 | T3 | Specified shell tests and docs |
| 2026-12-18 | T-058 R2 plan | T1 | Architecture and planning of the art, motion, PWA phase (10-TEAM § 3) |
| 2026-12-18 | T-057 R1-23 security fixes | T2 | Rust parser hardening and panic isolation; default tier, findings already precise |
| 2026-12-19 | T-083 R2-M2 markets layout | T3, effort high | Layout of existing cards, fully specified; owner lets the coordinator pick model and effort |
| 2026-12-19 | T-084 R2-G2 glass cards | T2, effort high | Visual craft with GPU and contrast budgets at stake |

## Gate results
- D0: **closed 18/12/2026 with H1 v2** (owner). Earlier: all three directions ≥ 8 with no blocking finding (D0-3: H1 8.3, H2 8.2, H3 8.0). Owner (18/12/2026): H1, revised as H1 v2 (04 § Owner choice); build H1 v2 and review it before anything else.
