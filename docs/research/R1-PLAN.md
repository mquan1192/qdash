# R1-PLAN. Every contract item, live data, all states

Tier T1 (Fable 5.2 high), 2026-12-18. Plans phase R1 of [09-PHASES](../brief/09-PHASES.md): every item of [02-CONTRACT](../brief/02-CONTRACT.md) in both languages, the data jobs, all states (loading, stale, error, empty, offline) and the 404 page. Done when the contract checklist is 100 %, axe is clean and REVIEW has no BLOCKING finding.

Builds on [ARCHITECTURE-D0](ARCHITECTURE-D0.md) § 3–8, RQ-03, RQ-06, RQ-08, RQ-12, the decisions in `docs/STATUS.md`, and the owner's H1 v2 feedback ([04-DESIGN-DIRECTIONS](../brief/04-DESIGN-DIRECTIONS.md)). The visual target is `docs/mockups/h1v2/`.

Labels: everything is PROPOSED unless marked. "R0 has" statements are OBSERVED (read in the code on branch `claude/project-thread-fzj5tw`); nothing was run for this plan. R0-16 (review `R0-1.md`) was still running when this was written: its blocking findings are fixed before R1-01 starts, and findings that touch files of R1-01 fold into it.

## 1. What R0 left and what R1 adds

| Area | R0 has (OBSERVED) | R1 adds |
|---|---|---|
| Page | `/`, `/en/`, 404; hero with scene, Today shell (clock, date, lunar date, sun line), front door with live health; "Sắp có" placeholders for markets, calendar, news | Real cards in every section; price strip; bookmarks; search; full controls; footer; head assets |
| Data | `Hub`, `Source` trait, `Feed<V>` adapter, `Policy::for_source` for six ids, disk copy, health checker, `/api/status` | Six source adapters, `/api/today`, `/api/markets`, `/api/news`, `/api/calendar/{yyyy-mm}`, reload of changed sources |
| Front end | `registry.js` with theme, effects, lang, clock, status, idle; `core/api.js`, `motion.js`, `store.js`, `dom.js` | One card-state kit (`core/live.js`), features for groups, embeds, calendar, prices, Đu đỉnh, news, search, jump bar, bookmarks |
| Tests | Rust tests; browser specs axe, contrast, csp, glass, keyboard, motion, states (health only), theme, vitals; mock upstream for health | Mock upstream for every source, seeded cache, state matrix per card, contract spec per row |

Three conventions keep the work parallel (set up by R1-01 and R1-02, then fixed):

1. **One vertical slice per card.** A card task owns one file in each layer: `crates/qdash/src/views/<card>.rs`, `routes/api/<endpoint>.rs` if it has one, `web/templates/components/<card>*.html`, `web/css/<card>.css`, `web/js/features/<card>.js`, `locales/{vi,en}/<card>.ftl`, `tests/browser/specs/card-<card>.spec.mjs`. Shared files (`index.html`, `registry.js`, `order.txt`, `routes/mod.rs`, `state.rs`, `views/mod.rs`, `qdash-data/src/lib.rs`, `sources/mod.rs`, `qdash-config/**`, `config/example/qdash.toml`, `Cargo.toml`) are written once by R1-01 with every slot already present; after that only the coordinator changes them, in a PR of their own.
2. **One way to show a source.** The server renders each card complete, with `data-qd-src="<source>"`, `data-state` and the facts as `data-*` (§ 4.3). `/api/*?lang=` returns the envelope plus a flat `text` map; `core/live.js` writes `text.<key>` into `[data-qd-text="<key>"]`, sets `data-state`, continues ages and wires "Thử lại". Lists use `<template>` cloning. A card needs its own script only for what this cannot do (month navigation, hourly bars, the Đu đỉnh pulse).
3. **UI tasks never wait for the network.** `Store` already loads `<data_dir>/cache/<source>.json` at start, so a browser test seeds a data directory with synthetic values and sets `QDASH_TEST_NOW`. Value types live in `crates/qdash-data/src/sources/<id>.rs`, fully declared by R1-01.

Clarifications recorded with this plan (10-TEAM § 7, no scope change):

- **Search and palette.** A3 and A12 ship in R1 as a search dialog (web search with the engine picker, plus a filter over apps and bookmarks, opened by the header button, the phone "Mở tìm kiếm" button and Ctrl/⌘ K). The full command palette (dates, settings, actions; RQ-14) stays in R2 and replaces the dialog's body.
- **Đu đỉnh age.** Its payload time is the video's publish time, so for this source `as_of` is the last successful read. In feed mode a stopped feed job cannot be seen (RQ-03, accepted).
- **Collapsing** (A15) applies to the front-door groups and to every group below; a collapse is stored only after the user collapses (04 § Owner choice 1).
- **Decorative layers (E)** stay possible: sky and glass exist from R0; shooting stars and the headline marquee are R2. R1 clips long headlines with an ellipsis and the full title in `title`.

## 2. Contract checklist

Verification: **B** = a row test in `tests/browser/specs/contract.spec.mjs`, driven by `tests/contract.json` (row id → what must be present on `/` and `/en/` at 390 and 1440 px), run against the example config and seeded data; **C** = the card's own spec (`card-<card>.spec.mjs`); **R** = a Rust test. A row is ticked only when its checks pass in both languages. R1-18 prints the table to `docs/reports/R1-contract.md` from the test results.

### A. Header and global controls

| ID | Ships in | State after R0 | Verified by |
|---|---|---|---|
| A1 | R1-09 | done; R1 keeps it in the full Today card | B: clock ticks with seconds, `<time datetime>`, long date in vi and en; R: date formatter |
| A2 | R1-09, R1-15 | done | B: brand link with QN mark (light and dark file), greeting by hour (4 fixed clocks) |
| A3 | R1-15 | missing | B: form submits `GET` to the configured engine in a new tab; picker lists engines when ≥ 2 (fixture config has 2); R: `form-action` golden string follows the engines |
| A4 | R1-15 | done (menu and sheet) | existing `theme.spec`; B: label "Tự động, theo mặt trời ở TP.HCM" |
| A5 | R1-15 | done | existing `motion.spec`; B: switch state survives reload |
| A6 | R1-15 | script exists; dim and wake not checked | C (`card-chrome`): after the idle delay `data-motion="off"`, page dimmed, `/api/*` polling paused; any input wakes |
| A7 | R1-02 | health only | B: every `[data-qd-src]` card shows an age or update time; a seeded stale value shows the "cũ · N" badge |
| A8 | R1-15 | bottom glass bar exists | B at 390: bar links jump to each group, safe-area padding present, "Mở tìm kiếm" opens the search dialog |
| A9 | R1-17 | brand, maintainer, source link, version | B: "QHome Dashboard · Maintained by … · Build N", version linking to the release notes, GitHub link, donate popover with both images (boxed, lazy) |
| A10 | R1-14 | done | existing `states.spec`; B: chip label lists every app, press jumps to `#apps` |
| A11 | — | done | existing `keyboard.spec` |
| A12 | R1-15 | theme and effects only | C (`card-chrome`): theme, effects, mascot, search (Ctrl K), "Làm mới dữ liệu" (re-reads all `/api/*`, starts no upstream call), "Lên đầu trang", donate; collapsible; keyboard path |
| A13 | R1-15 | mascot image, no switch | B: switch hides the mascot, remembered; R: mascot follows the lunar year (horse until 5/2/2027, goat from 6/2/2027) |
| A14 | R1-15 | links, first item always current | C: Tổng quan, AI, Thị trường, Ứng dụng, Tin; current item follows scroll; smooth scroll only under `data-motion="full"` |
| A15 | R1-02 | missing | C (`kit`): header is a button with `aria-expanded`; open by default; stored only after a collapse; works without script (`<details>` fallback) |
| A16 | R1-02, R1-14 | tiles from 760 px | B: every card and tile has an about control that opens by tap, click and keyboard at 390 and 1440; none depends on hover |
| A17 | R1-17 | favicon SVG, description, robots | R: `/favicon.ico`, `/apple-touch-icon.png`, `/manifest.webmanifest` answer with the right type; B: head has icon, apple-touch icon, manifest, description, `noindex, nofollow` |

### B. Overview

| ID | Ships in | Verified by |
|---|---|---|
| B1 | R1-03, R1-04, R1-09 | C (`card-today`): lunar date, can chi, good or bad day, next holiday and countdown; R: almanac accepted only with `ok`, known schema and today's date; holidays parsed from ICS |
| B1a | R1-10 | C (`card-calendar`): grid with lunar day under the solar day, "1/11" style on a lunar month start, previous / next / "Hôm nay", today marked, "Mở lịch" link; R: `/api/calendar/2027-02` has 6/2 = 1/1, range 1900–2100 else 404 |
| B1b | R1-10 | C: lunar year, can chi of day / month / year, hoàng đạo or hắc đạo, Hợp, Kỵ, meaning, Trực, three directions, ngũ hành and nạp âm, tomorrow, source note; all in the about panel reachable by tap and keyboard |
| B2 | R1-05, R1-09 | C (`card-today`): now, today, sun arc with sunrise and sunset, moon phase, season; link "Dữ liệu thời tiết: Open-Meteo.com" next to the data |
| B2a | R1-09 | C: arc with progress, next event sentence, moon phase and sky, temperature, feels-like, humidity, wind, AQI with category; details by tap and focus |
| B3 | R1-11 | C (`card-rain`): iframe `src` equals the contract URL, four sandbox tokens, `title`, sized placeholder, link to Windy; existing `csp.spec` stays clean |
| B3a | R1-11 | C: six-hour sentence, 3 days with high / low / rain %, hourly bars, one screen-reader sentence, "Mở Windy", "Thử lại" on a failed map |
| B4 | R1-12 | C (`card-markets`): ticker frame from `feeds.qhome.cloud`, "Mở TradingView", "Thử lại" |
| B5 | R1-14 | B: five AI links with the contract hosts, on the first screen |
| B6 | R1-12 | B: VPBS, VCBS, VPS with the contract hosts |
| B7 | R1-07, R1-12 | C: "Mới nhất · N trước", age class, channel link, warning text in the about popover, one pulse on a new video id (stored per browser), none with effects off |
| B8 | R1-06, R1-12 | C: USD sell, SJC bar, E10 RON 95-V in the prices card and in the first-screen strip |
| B8a | R1-12 | C: buy and sell where present, change with arrow and its basis, units, source line, source link, update time; R: money format `26.290 ₫` / `26,290 VND` |

### C. Apps, D. News, E. Layers

| ID | Ships in | Verified by |
|---|---|---|
| C1–C9 | R1-14 (R0 has tiles and health) | B per app: short name, link, icon served from `/assets/`, live status, whole tile clickable, about popover with subtitle and description; R: C7 and C9 use their health URLs; status mark never overlaps the name (box test at 390 and 1440) |
| C icons | R1-17 | R: no icon URL outside `'self'` in the example config; B: no image request leaves the origin except the donate images |
| D1, D2 | R1-08, R1-13 | C (`card-news`): 15 + 15 native headlines, `lang="vi"` on the English page, "Cập nhật lúc HH:MM", source link, "Thử lại"; R: only `http(s)` links, titles escaped, fresh-and-empty rejected |
| E | R0, R1-02 | existing `motion.spec` and `glass.spec` extended to every scroll position: 0 animations at rest, ≤ 3 glass surfaces, everything stops under reduced motion, effects off and idle |
| 404 | R1-17 | R: unknown path → designed 404 in the right language, `no-store`; reserved prefix → plain 404; B: axe, both themes |

## 3. Task table

One PR each (the branch rule of STATUS applies: one phase PR if the platform allows only this branch; then "PR" means one reviewed commit series). Tiers per 10-TEAM § 3: T2 default, T2+ for core, T3 (high) for specified routine work. T1 is the main tier for 2 of 24 tasks and checks 2 more.

| ID | Task | Files | Done when | Tier |
|---|---|---|---|---|
| R1-00 | Live probes and fixtures: field names, types and ranges of the six payloads and of `lich-ngay` (same read-only evidence as RQ-03; names and types only); Đu đỉnh channel id from the public channel page; Windy and ticker frames under the sandbox from a browser with internet (RQ-06 INFERRED) | `docs/research/R1-PAYLOADS.md`, `tests/fixtures/upstream/<source>/{ok,old,empty,bad}.*` | every field an adapter reads is listed with its validation range; fixtures are synthetic (invented headlines and numbers, no host outside § 4); each probe labelled VERIFIED or UNKNOWN | T2 (T4 scouts) |
| R1-01 | Seams: split `views/mod.rs` by card; every route, include, registry entry, CSS file, locale file and source module of R1 present as a stub with its final interface; value types of § 4.3; `sources::apply` on start and reload (unchanged ids keep state); hook `QDASH_TEST_SOURCES`; workspace dependencies (Atom parser after a T4 licence check) | `crates/qdash/src/{state,hooks,serve}.rs`, `views/**`, `routes/**`, `crates/qdash-data/src/{lib,hub}.rs`, `sources/**` (stubs), `crates/qdash-config/**`, `config/example/qdash.toml`, `web/templates/{base,index}.html` and component stubs, `web/css/order.txt`, `web/js/registry.js`, feature stubs, `locales/**` (split), `Cargo.toml`, `xtask/src/lint.rs` | page output unchanged except the new empty slots; all R0 tests and budgets green; the four new `/api/*` routes answer `pending` envelopes; a reload restarts only changed sources (test) | T2+ |
| R1-02 | Card kit: state partials (placeholder of final size, "cũ · N" badge, error with source link and "Thử lại", empty), offline banner, group header (A15), about popover for cards (A16), sandboxed embed with sized placeholder and failure state, `core/live.js` and the `/api/*` scheduler, age text (A7); night cards lifted (rim light, surface vs canvas ≥ 1.25:1 in dark); mock upstream and seed helpers | `web/templates/components/{card-state,group-head,about,embed,offline}.html`, `web/css/{tokens,base,sections,cards,embed}.css`, `web/js/core/{api,live}.js`, `web/js/features/{groups,embed,offline}.js`, `crates/qdash/src/views/kit.rs`, `locales/*/states.ftl`, `tests/browser/lib/{upstream,seed,states}.mjs`, `tests/browser/specs/kit.spec.mjs`, `docs/design/contrast-r1.*` | a demo card under `test-hooks` shows all six states of § 5 at 390 and 1440; no layout shift between states (box equal ± 1 px); contrast receipt passes for badge, error and muted text in both themes; script and server apply the same state rule (table test on both sides) | T2+ |
| R1-03 | Almanac adapter (QMystic `lich-ngay`): ETag revalidation, expiry at local midnight, daily cross-check with `qplat-astro` (log a mismatch, QMystic wins); stable keys for the closed vocabularies | `crates/qdash-data/src/sources/almanac.rs`, `crates/qdash-data/tests/almanac.rs` | fake-clock tests: accepted only with `ok`, schema and today's date; yesterday's value never served after 00:00 +07:00; retry steps 1, 2, 5, 10 min; `bad` fixtures keep the old value | T2 |
| R1-04 | Holidays (ICS feed) and occasions: ICS reader (unfolding, all-day events), upcoming list and countdown, config occasions on solar or lunar dates, windows for decorations, holiday ids for the month grid | `crates/qdash-data/src/sources/{holidays,occasions}.rs`, `crates/qdash-data/src/ics.rs`, tests | Tết Đinh Mùi = 6/2/2027 and its countdown; lunar occasions for 2026–2030 match the table of R0-08; never stale by age; one log line after 7 days without a fetch | T2 |
| R1-05 | Weather and air adapter (feed) | `crates/qdash-data/src/sources/weather.rs`, tests | `ok`, `old`, `bad`, `empty` fixtures give fresh, stale (60 min; air 90 min), kept-old and empty; out-of-range numbers and future timestamps rejected | T3 (high) |
| R1-06 | Markets adapter (feed, one file, three rows with their own limits) | `crates/qdash-data/src/sources/markets.rs`, tests | USD and gold stale at 6 h, expired at 72 h; petrol 8 days and 30 days; one bad row does not touch the other two; `quoted_at` kept apart from `as_of` | T3 (high) |
| R1-07 | Đu đỉnh adapter: feed mode and native Atom mode returning the same value; age class at read time | `crates/qdash-data/src/sources/dudinh.rs`, tests | both modes pass the same value tests; an empty or 404 feed keeps the last video; stale after 90 min without a good read; never expires | T2 |
| R1-08 | News adapter (feed): two lists, category mapping, link and title checks | `crates/qdash-data/src/sources/news.rs`, tests | fewer than 3 items in a category = failed update; non-`http(s)` links dropped; stale at 90 min, expired at 24 h; unknown category logged once | T3 (high) |
| R1-09 | Today card and sky strip (A1, A2, B1, B2, B2a): lunar date and can chi, day quality, weather now, sun arc, moon, season, AQI, next holiday countdown; compact two-line form at 390; `/api/today` | `crates/qdash/src/views/today.rs`, `routes/api/today.rs`, `web/templates/components/today*.html`, `web/css/today.css`, `web/js/features/today.js`, `locales/*/today.ftl`, `specs/card-today.spec.mjs` | `/api/today` equals § 4.3 (schema test); with every source down the card still shows clock, dates, computed lunar date and sun times; each sub-block has its own state; first screen at 390 × 844 still holds the whole front door | T2 |
| R1-10 | Calendar card (B1a, B1b) and `/api/calendar/{yyyy-mm}` | `crates/qdash/src/views/calendar.rs`, `routes/api/calendar.rs`, `crates/qdash-data/src/calendar.rs`, `web/templates/components/calendar*.html`, `web/css/calendar.css`, `web/js/features/calendar.js`, `locales/*/calendar.ftl`, `specs/card-calendar.spec.mjs` | current month in the first HTML; other months load on demand with a kept grid size; a failed month shows "Thử lại" and leaves the shown month intact; grid has `role="grid"` and arrow-key movement; details usable without script | T2 |
| R1-11 | Rain card (B3, B3a): native summary above the Windy frame | `crates/qdash/src/views/rain.rs`, `web/templates/components/rain.html`, `web/css/rain.css`, `web/js/features/rain.js`, `locales/*/rain.ftl`, `specs/card-rain.spec.mjs` | summary and frame fail independently; frame loads only when near the viewport; no request to Windy before that; screen-reader sentence present in both languages | T2 |
| R1-12 | Markets group (B4, B6, B7, B8, B8a): compact prices card, one-line price strip on the first screen, ticker frame, brokers, Đu đỉnh tile content with its warning; `/api/markets` | `crates/qdash/src/views/markets.rs`, `routes/api/markets.rs`, `web/templates/components/{prices,price-strip,ticker,brokers,dudinh}.html`, `web/css/markets.css`, `web/js/features/{prices,dudinh}.js`, `locales/*/markets.ftl`, `specs/card-markets.spec.mjs` | strip is one line (≤ 40 px) inside the first screen at 1440 × 900 and directly under the Today card at 390; each price row has its own state; an expired row shows "—" and the source link; pulse plays once per new video id | T2 |
| R1-13 | News group (D1, D2); `/api/news` | `crates/qdash/src/views/news.rs`, `routes/api/news.rs`, `web/templates/components/news.html`, `web/css/news.css`, `web/js/features/news.js`, `locales/*/news.ftl`, `specs/card-news.spec.mjs` | the `</script>` headline fixture renders as text; list height fixed between states; headlines `lang="vi"` on `/en/` | T2 |
| R1-14 | Front door v2 (C1–C9, B5, A10, A16): short names only, group names from locales, about reachable by tap at 390, incident line when an app is not up, first-screen fit | `crates/qdash/src/views/door.rs`, `web/templates/components/{door,app-card}.html`, `web/css/door.css`, `web/js/features/status.js`, `locales/*/door.ftl`, `specs/card-door.spec.mjs` | every app, AI link and Đu đỉnh tile inside the viewport at 1440 × 900 and 390 × 844 without scrolling; about target ≥ 24 px and never over the link; R0 health tests unchanged | T2 |
| R1-15 | Header and controls (A3–A6, A8, A12–A14): search dialog, engine picker, complete control sheet, mascot switch, refresh, back to top, jump bar with current section and smooth scroll | `crates/qdash/src/views/chrome.rs`, `web/templates/components/{header,search,controls}.html`, `web/css/{header,overlays}.css`, `web/js/features/{search,controls,jump,idle,mascot}.js`, `locales/*/chrome.ftl`, `specs/card-chrome.spec.mjs` | full keyboard path; focus returns to the opener; search works without script (plain form); ≤ 3 glass surfaces with the dialog open; INP < 100 ms for open and theme switch | T2 |
| R1-16 | Bookmarks: many links, compact rows, category chips that filter; all categories shown without script; sample categories in the example config | `crates/qdash/src/views/bookmarks.rs`, `web/templates/components/bookmarks.html`, `web/css/bookmarks.css`, `web/js/features/bookmarks.js`, `locales/*/bookmarks.ftl`, `specs/card-bookmarks.spec.mjs` (example links arrive through a coordinator PR to `config/example/qdash.toml`) | 60 links in 8 categories (fixture config) stay under 2 screens at 390 and 1 at 1440; chips are a labelled toolbar with `aria-pressed`; a link without an icon shows its initial | T2 |
| R1-17 | Footer, donate popover, head assets, 404 (A9, A17, C icons): fixed-name icons and manifest, final 404 in both languages | `crates/qdash/src/views/footer.rs`, `web/templates/components/footer.html`, `web/templates/404.html`, `web/css/{footer,not-found}.css`, `web/static/**`, `web/icons/**`, `locales/*/footer.ftl`, `specs/card-footer.spec.mjs`; one hand-over edit of `base.html` head lines | fixed names served with 86400 s; manifest valid; donate images only load when the popover opens; 404 links to home and each section | T2 (icon export T3) |
| R1-18 | Contract and suite tests: `contract.json` and its spec; axe, keyboard, csp, glass, motion, vitals extended to every section and scroll position; state screenshots of § 5 | `tests/contract.json`, `tests/browser/specs/{contract,axe,keyboard,csp,glass,motion,vitals,states}.spec.mjs`, `tests/browser/shots/**`, `docs/reports/R1-contract.md` | every row of § 2 has at least one assertion per language; the report table is generated, not typed; suite time ≤ 10 min in CI | T3 (high) |
| R1-19 | Language pass: every R1 string in vi and en against 08-GLOSSARY, short wording (owner point 8), English complete; glossary rows for new terms | `locales/**`, `docs/brief/08-GLOSSARY.md` (clarification) | Fluent parity tests green; no `⟦key⟧` on any page or state; T1 check of Vietnamese tone and terms recorded in the PR | T3, T1 check |
| R1-20 | Integration and budgets: all cards together; HTML, CSS, JS, RSS, p95, LCP, CLS, INP; first-load request count; fix what the suites find | any product file (runs alone) | every gate of `tests/budgets.json` green; internal reserve kept for R2: CSS ≤ 28 KB, first-load JS ≤ 30 KB, HTML ≤ 40 KB compressed; CLS 0 with seeded data and with every source `pending` | T2+ |
| R1-21 | Security review of the new input surface: feed, ICS and Atom parsing, news links, `text` in JSON, embeds, search form, storage keys | `docs/reviews/R1-sec.md` | findings by severity; fresh context; no edits to product code | T1 |
| R1-22 | Gate review: contract checklist, states, axe, polish notes for R2 | `docs/reviews/R1-1.md` | no BLOCKING finding open | T1 |
| R1-23 | Fix findings; Vietnamese report with screenshots (390 and 1440, light and dark, vi and en), measurements, what was not checked | product files named by the findings; `docs/reports/R1.md` | reviews re-checked; STATUS updated; live preview for the owner | T2 fixes, T3 report |

### Order and parallel plan (3–4 workers)

| Wave | Tasks in parallel | Starts when |
|---|---|---|
| 0 | R1-00 ∥ R1-01 | R0-1 has no open BLOCKING finding |
| 1 | R1-02 ∥ R1-03 ∥ R1-04 ∥ R1-05 | R1-01 merged (adapters also need R1-00) |
| 2 | R1-06 ∥ R1-07 ∥ R1-08 ∥ R1-09 | R1-09 needs R1-02, 03, 04, 05 |
| 3 | R1-10 ∥ R1-11 ∥ R1-12 ∥ R1-16 | R1-02; R1-12 needs R1-06 and R1-07 |
| 4 | R1-13 ∥ R1-14 ∥ R1-15 ∥ R1-17 | R1-13 needs R1-08; R1-14 after R1-12 (it includes the Đu đỉnh partial) |
| 5 | R1-18 ∥ R1-19, then R1-20 alone | all card tasks merged |
| 6 | R1-21 ∥ R1-22, then R1-23 | R1-20 merged |

Rules for the waves: file sets inside a wave are disjoint by the slice convention; a task that needs a change in a shared file asks the coordinator, who lands it as a separate small PR between merges. A UI task may start against seeded data before its adapter merges; it may not merge before it. If only three workers run, the T3 task of the wave (R1-05, then R1-06 or R1-08) goes to a subagent of the coordinator. R1-03 is the one adapter with an UNKNOWN input (the fields of `lich-ngay`): if R1-00 cannot record them, R1-03 ships the transport and validation, and R1-09 and R1-10 show the computed date with the designed "Chưa có dữ liệu ngày hôm nay" state until the fields are known.

## 4. Data-source plan

All URLs are the public ones of `config/example/qdash.toml`; the operator may override any of them in the private config. Every source uses the shared client (10 s, no redirects, 1 MiB, `User-Agent: qdash/<version>`). Age is counted from the payload's own time unless noted. Fixtures are synthetic and live in `tests/fixtures/upstream/<source>/`.

| Source (contract) | URL | Mode | Refresh | Stale after | Expired after | Reject and keep the old value when | Fixtures |
|---|---|---|---|---|---|---|---|
| `health` (C1–C9, A10) | each app link; `https://qhome.cloud/khk/api/health`; `https://qhome.cloud/luat/healthz` | native (R0) | 60 s | 150 s → unknown | — | — | mock `/up`, `/slow`, `/down` (R0) |
| `almanac` (B1, B1b) | `https://qhome.cloud/khk/api/lich-ngay` | native | start, 00:00:05 +07:00, hourly with ETag; retry 1, 2, 5, 10 min | no stale state | the moment `date` ≠ today | `ok` not true, unknown schema, wrong date, missing field | `ok.json`, `yesterday.json`, `bad.json`, 304 case |
| calendar (B1a) | none: `qplat-astro` | computed | — | — | — | cannot fail; other months come from `/api/calendar/{yyyy-mm}` (`max-age=3600`) | Rust vectors (R0-08) |
| sun, moon, season (B2, B2a, A4) | none: `qplat-astro`; the feed's sun times win when fresh | computed | per request | — | — | — | Rust vectors |
| `holidays` (B1) | `https://feeds.qhome.cloud/qhome-holidays.ics` | feed | 24 h | never by age | — | not an ICS calendar, no event in the next 400 days | `ok.ics`, `empty.ics`, `bad.ics` |
| occasions (B1, decorations) | none: `[[occasions]]` in config | computed | at local midnight | — | — | config validation | config fixture |
| `weather`, air (B2, B2a, B3a) | `https://feeds.qhome.cloud/qhome-weather.js` | feed | 10 min | 60 min (air block 90 min from its own time) | 6 h | wrong prefix or JSON, missing field, value out of range, time > 5 min ahead, short hourly array | `ok.js`, `old.js`, `air-old.js`, `bad.js` |
| `markets`: usd, gold (B8) | `https://feeds.qhome.cloud/qhome-vn-markets.js` | feed | 10 min | 6 h per row (`fetchedAt`) | 72 h | per row: missing, buy > sell, out of range | `ok.js`, `usd-old.js`, `gold-bad.js` |
| `markets`: fuel (B8) | same file | feed | 10 min | 8 days | 30 days | per row | `fuel-old.js` |
| `dudinh` (B7) | feed: `https://feeds.qhome.cloud/qhome-du-dinh.js`; native: `https://www.youtube.com/feeds/videos.xml?channel_id=<id>` | feed in the example; native once the id is recorded | 30 min | 90 min since the last good read | never | no entry, link not on `youtube.com`, time ahead | `ok.js`, `ok.xml`, `empty.xml`, 404 case |
| `news` (D1, D2) | `https://feeds.qhome.cloud/qhome-news-index.js` | feed | 10 min | 90 min (`updatedAt`) | 24 h | fewer than 3 items in a category, wrong JSON | `ok.js` (invented headlines, one with `</script>`), `old.js`, `empty.js` |
| Windy map (B3) | `https://embed.windy.com/embed2.html?…` (contract B3), link `https://www.windy.com/10.7769/106.7009` | iframe | on view | — | — | no server state | none; browser tests route the frame to a local blank page |
| Ticker (B4) | `https://feeds.qhome.cloud/tradingview-ticker-lite.html`, link `https://www.tradingview.com/` | iframe | on view | — | — | no server state | same |
| Donate images (A9) | `https://r2.qhome.cloud/qhome-imgs-QRdonate.jpeg`, `…/qhome-imgs-beer.png` | `<img>`, on popover open | — | — | — | broken image → text fallback | routed to a local file |

Source links shown beside the data (plain links, never fetched by qdash): `https://open-meteo.com/`, the Vietcombank rate page, `https://www.pnj.com.vn/site/gia-vang`, `https://giaxanghomnay.com/`, `https://vnexpress.net/`, `https://news.google.com/`.

Feed reads add a query value that changes every 10 minutes (RQ-03). No request from a visitor starts an upstream call. Public answers never contain an upstream URL or error text; `error` is one of `timeout`, `connect`, `http`, `parse`, `invalid`.

## 5. State coverage plan

Six page states per card: the five of § 4.2 (`pending` = loading, `fresh`, `stale`, `expired` = error, `empty`) plus `offline` in the browser. How each is produced in `tests/browser`:

| State | Produced by |
|---|---|
| loading | empty data directory; the mock upstream holds the response open |
| fresh | seeded cache with `as_of` = test clock − 1 min; upstream `ok` |
| stale | seeded cache older than `stale_after`; upstream answers 503 |
| error | seeded cache older than `expire_after`; upstream answers 503 |
| empty | empty data directory; upstream answers 503 (or a valid empty list for holidays) |
| offline | fresh page, then the context goes offline; the page clock moves past `stale_after` |

What each card shows (asserted by its `card-*.spec.mjs`; "—" = the state cannot occur):

| Card (source) | loading | stale | error | empty | offline |
|---|---|---|---|---|---|
| Today: day quality (`almanac`) | bar of the line's size; dates already shown | — | "Chưa có dữ liệu ngày hôm nay", link to QMystic; computed lunar date stays | same as error | value kept until local midnight, then error text |
| Today: weather and AQI (`weather`, air) | sized bars | values + "cũ · N phút" (air has its own badge) | numbers hidden, "Chưa có dữ liệu thời tiết", "Thử lại"; computed sun times stay | same text, source link | banner; badge when past 60 min |
| Today: countdown (`holidays`, occasions) | sized line | — | — | line hidden, no gap (config occasions still count) | unchanged |
| Calendar grid (computed) | — for this month; skeleton grid for another month | — | month fetch failed: "Thử lại", shown month stays | — | this month stays; navigation shows the retry state |
| Day details (`almanac`) | sized list | — | designed message, "Mở lịch" link | same | kept until midnight |
| Rain summary (`weather`) | sized sentence and bars | badge | sentence replaced by message + "Mở Windy" | same | banner; badge |
| Windy frame | sized placeholder | — | frame not loaded after 12 s: message, link, "Thử lại" | — | placeholder with the link |
| Prices card and strip: USD, gold, fuel (`markets`) | sized rows | badge per row with age | row shows "—" and its source link | all rows "—", links | banner; badges per row by their own limits |
| Ticker frame | sized placeholder | — | message, "Mở TradingView", "Thử lại" | — | placeholder with the link |
| Đu đỉnh (`dudinh`) | sized status line | last video + "cũ" on the check | — (never expires) | plain channel link, warning still in the about popover | last video kept |
| News, each list (`news`) | 5 bars, list height fixed | list + badge | empty state with source links, "Thử lại" | same | list kept; badge past 90 min |
| Apps (`health`, R0) | grey marks | unknown after 150 s | — | unknown | unknown after 150 s, banner |

Runs: every cell at 390 and 1440 px in Vietnamese, light theme, with a screenshot named `states-<card>-<state>-<width>-vi.png`; the stale and error columns also in dark and in English. Each cell asserts `data-state`, the visible words from the script island (no hard-coded strings in specs), the box size against the fresh state (± 1 px) and axe. One cross-card test: with every source failing, `/` still renders in < 20 ms, has no console error, and the front door is complete.

## 6. Risks

| Risk | Effect | Handling |
|---|---|---|
| `lich-ngay` fields unknown, and likely Vietnamese-only text for Hợp, Kỵ and meaning | B1b cannot be complete in English from the API alone | R1-00 records the fields. Closed vocabularies (Trực, can chi, solar terms, directions, ngũ hành, nạp âm) map to Fluent keys. Activity phrases map through a table in `calendar.ftl`; an unknown phrase is shown in Vietnamese with `lang="vi"` and logged once. Owner question 5 removes the table |
| Real Windy and TradingView frames never ran under the four sandbox tokens | A frame may stay blank on the real site | R1-00 probe from a browser with internet; the embed's failure state and link cover a blank frame; reported as NOT CHECKED if no such browser is available |
| Feed host down | Weather, prices, news, holidays and Đu đỉnh age together | Per-card limits, disk copy, one log line; the cross-card test above |
| Đu đỉnh in feed mode has no check time | A dead feed job looks like "no new video" | Native mode is built and tested; the example switches when the channel id is recorded (a public id, no secret) |
| First screen at 390 × 844 with Today, strip and every tile | Owner's rule 1 broken by a taller Today card | Fit test in R1-09, R1-12 and R1-14; the strip gives way first (moves under the door) |
| Shared files | Merge conflicts between parallel workers | § 1 conventions; coordinator-only PRs for shared files |
| Budgets with all cards (HTML with 30 headlines, a 42-cell grid, popovers; more CSS) | A gate fails late | Reserve limits in R1-20; card scripts load on `visible` or `interaction`; `first_load_requests` tripwire watched from wave 2 |
| Six adapters parse outside input | Bad data on the page, or a parser panic | Range checks, size cap, no `unwrap` on input (clippy lint), fuzz-style tests with the `bad` fixtures, R1-21 |
| No Safari, Firefox, real phone or real GPU run | Unknown rendering there | Listed as NOT CHECKED in the R1 report; R2 gate needs them |
| Broker logos are trademarks | Cannot be committed to an Apache-2.0 public repository without the right | Letter badges stay (owner question 3) |

## 7. Owner questions (batched; none blocks R1)

Only what 10-TEAM § 7 reserves. Work continues on the default.

1. **Names (changes contract C and the group labels).** Tiles show short names "Tử Vi, Tra Luật, Chứng Khoán, Kế Hoạch, Mật Khẩu, Lưu Trữ, Ảnh, Nhạc, Phim"; subtitles move to the about button and tooltip; groups are "QHome" and "Tiện ích". Default: yes, as in the owner's feedback of 18/12; 02-CONTRACT § C and 08-GLOSSARY get a clarification line.
2. **Bookmarks.** Which links and categories go on the public page? Default: the public example ships sample categories built from links already in the contract (AI, brokers, news sources, price sources, weather); the real list is added in the private config by the operator, with no code change.
3. **Third-party logos** (brokers; new bookmark sites). Default: letter badges and initials, no logo files added; QMystic, QLaw and the QN brand stay as committed.
4. **Footer (contract A9).** "Engine version linking to its release notes" and "Build N" described the old engine. Default: `v<version>` links to the qdash release notes on GitHub and "Build" shows the short commit.
5. **QMystic English (another repository).** Add stable keys or English text to `lich-ngay`? Default: no change there; qdash keeps its own mapping table.
6. **Search engines (A3; each engine adds one origin to `form-action`).** Default: Google only in the example; the picker appears when the config lists two or more.

Still open from STATUS with their defaults unchanged: theme Auto by the sun; warm status words on cards; no 30-check history; `robots: noindex, nofollow` kept.

## 8. R2 carry-over (not built in R1)

- Day scene: sparse silhouettes of world and Vietnamese landmarks, bridges and buildings; a short one-shot animation now and then.
- Night scene: countryside with rice fields, a fish pond, small life (a fish jump, ducks), more stars, occasional shooting stars.
- Zodiac mascot: first-visit hints, accessories and outfits for occasions.
- Decorations and one-shot effects for Vietnamese holidays and the rainy season (the occasion windows are computed in R1-04; R2 draws them).
- Scroll-reveal of cards (opacity and a small rise, staggered, none under reduced motion); the entrance; number roll and status pulse polish.
- Headline marquee; hover light; press physics; refractive glass (RQ-05).
- Full command palette (RQ-14), PWA and service worker (RQ-09), Open Graph image, GPU scenarios on a real GPU, polish score ≥ 8.

## 9. Seams (written by R1-01; the contract for wave 1)

Everything below exists on the branch as a stub with its final interface. The page renders byte for byte as before (asset hashes aside): every new slot prints nothing until its task lands. A worker edits only its own slice; a change to a shared file (§ 1 convention 1) is a coordinator PR.

### Files per slice

| Slice (task) | `crates/qdash/src/views/` | `routes/api/` | `web/templates/components/` | `web/css/` | `web/js/features/` | `locales/{vi,en}/` |
|---|---|---|---|---|---|---|
| kit (R1-02) | `kit.rs` | — | `group-head`, `card-state`, `about`, `embed`, `offline` | `cards.css`, `embed.css` | `groups`, `embed`, `offline` (+ `core/live.js`) | `states.ftl` |
| today (R1-09) | `today.rs` | `today.rs` | `today.html` (+ `today-*.html`) | `today.css` | `today` | `today.ftl` |
| calendar (R1-10) | `calendar.rs` | `calendar.rs` | `calendar.html` (+ `calendar-*.html`) | `calendar.css` | `calendar` | `calendar.ftl` |
| rain (R1-11) | `rain.rs` | — | `rain.html` | `rain.css` | `rain` | `rain.ftl` |
| markets (R1-12) | `markets.rs` | `markets.rs` | `prices`, `price-strip`, `ticker`, `brokers`, `dudinh` | `markets.css` | `prices`, `dudinh` | `markets.ftl` |
| news (R1-13) | `news.rs` | `news.rs` | `news.html` | `news.css` | `news` | `news.ftl` |
| door (R1-14) | `door.rs` | `status.rs` | `door.html`, `app-card.html` | `door.css` | `status` | `door.ftl` |
| chrome (R1-15) | `chrome.rs` | — | `header`, `search`, `controls` | `header.css`, `overlays.css` | `search`, `controls`, `jump`, `mascot`, `idle` | `chrome.ftl` |
| bookmarks (R1-16) | `bookmarks.rs` | — | `bookmarks.html`, `link-row.html` | `bookmarks.css` | `bookmarks` | `bookmarks.ftl` |
| footer (R1-17) | `footer.rs` | — | `footer.html`, `404.html` | `footer.css`, `not-found.css` | — | `footer.ftl` |

Shared, coordinator only: `views/mod.rs` (`Inputs`, `Page`, `IndexPage`, `island`, helpers `args`/`Num`/`Text`/`placeholders`/`hm`/`initial`/`worst`/`locale`), `routes/api/mod.rs`, `routes/mod.rs`, `web/templates/{base,index}.html`, `web/css/order.txt` (cards after `sections.css`, before `overlays.css`), `web/js/{main,registry}.js`, `locales/*/main.ftl` (brand, shared words: `soon`, `about-button`, `open-link`, `close`, `amount-vnd`), `crates/qdash/src/state.rs` (`LOCALE_FILES`). Data adapters (R1-03 to R1-08) own `crates/qdash-data/src/sources/<id>.rs` (and `ics.rs` for R1-04); `sources/mod.rs` is shared.

### Interfaces

- **View of a slice**: `pub fn build(inp: &Inputs<'_>, lang: Lang, …) -> <Card>` (today and calendar also take `&Moment`; markets adds `strip()` and `dudinh() -> Option<DuDinhTile>`, the tile's content printed by `dudinh.html` inside the Đu đỉnh tile). `pub fn island(inp, lang) -> Option<serde_json::Value>`: the slice's key in the JSON island (`None` adds nothing). Groups below the first screen carry `group: kit::Group { id, title }`; `index.html` prints the section and `group-head.html`, the card's components print the body. A card not built yet keeps `soon: Some(…)` (the R0 placeholder); its task sets it to `None`.
- **Sources in a view**: `inp.sources` (`qdash_data::sources::Slots`): `Option<SlotHandle<V>>` per id; read with `slot.snapshot_at(now)` at the render's instant (`inp.now`, Unix seconds), never by waiting for a fetch.
- **`text` maps** (`?lang=`, convention 2): one function per envelope in the slice's view module, `fn(&kit::Cx<'_>, &V) -> kit::Text` (`Text` = `BTreeMap<&'static str, String>`, key = `data-qd-text`): `today::{almanac_text, weather_text, air_text, holidays_text}`, `markets::{usd_text, gold_text, fuel_text, dudinh_text}`, `news::list_text(cx, &[Item])`. The handlers call them through `Req::sourced(id, part, envelope, value, text)`; `Req::absent(id, part)` answers a source that is not configured (`empty`).
- **Adapters**: `sources/<id>.rs` exports `ID`, `BUILT` (`false` until the task flips it), `adapter(&Setup) -> impl Source<Value = V> + use<>`, `is_empty`. With `BUILT = false`, `sources::apply` *holds* the slot (`Hub::hold`): the disk copy loads and ages, nothing is fetched, no copy → `pending`. `apply` runs at start and after each accepted reload; an unchanged source (same settings and URL) keeps its job and value, a changed one restarts with its value, a removed one stops (test `reload_restarts_only_changed_sources`).
- **Parts with their own age**: `Snapshot::part(now, Limits, pick)` (air: `weather::AIR`, 90 min / 6 h from `air.generated_at`; rows: `markets::USD_GOLD` 6 h / 72 h and `markets::FUEL` 8 d / 30 d from each row's `fetched_at`; news lists). `generated_at` of a feed is never a row's `as_of`.
- **Computed data**: `occasions::{in_year, active}`, `holidays::upcoming(…) -> Vec<Upcoming>`, `calendar::{parse_month, month}` (`qdash-data`, which now depends on `qplat-astro`).
- **Attribution**: `credit = [{ part?, name, href }]` on a `[sources]` entry (validated: `https` link, known part, no duplicate); a part without its own credit uses the source's. Parts: `weather` → `weather`, `air`; `markets` → `usd`, `gold`, `fuel`; `news` → `domestic`, `world`.
- **Script**: registry entries of R1 features are marked `stub: true`; `main.js` never starts a stub and now loads a module only when its markup exists. `cargo xtask lint` refuses a stub that has markup, so the task removes the flag in the same PR as its `data-qd="<id>"`. `core/live.js` exports `watch(url, everySeconds, parts, root)` and `apply(node, envelope)` (R1-02 fills them).

### Test data

`QDASH_TEST_SOURCES` (binary feature `test-hooks` only), `;`-separated: `data=<dir>` replaces `data_dir` (its `cache/<id>.json` files load at start), `<id>=<url>` reads a source from that URL (loopback `http://` allowed), `<id>=never` or `*=never` never fetches. `AppState::new(…, check = false)` (Rust page tests) holds every source. `tests/fixtures/seed/fresh/cache/<id>.json` holds one synthetic value per source in the store's format (`{ schema, id, as_of, expires_at?, etag?, saved_at, value }`), fresh at `QDASH_TEST_NOW=2026-12-17T03:12:00Z`; news includes a `</script>` headline and a headline without time. A test that lets an adapter run must copy the seed directory first (a good read overwrites the copy). `tests/fixtures/qdash.toml` has no `[sources]` yet; each card task adds its source there with `*=never` or a mock URL.

### `/api/*` shapes (ARCHITECTURE-D0 § 4.3 as changed by R1-PAYLOADS § 9)

Envelope as in § 4.3, plus `source` only where the config credits one and `text` only with `?lang=vi|en` (an empty map when no value is shown). Times in answers are UTC with `Z`; upstream times with numeric offsets and microseconds are parsed by the adapters.

- `/api/today`: `{ schema, generated_at, date, utc_offset, almanac, weather, air, holidays }`. `almanac.value` is the stored `Almanac` (no `solar_term`; `good_for` / `avoid` may be `null` for a partial `lich-ngay` answer). `weather.value` is `Weather` (`observed_at` may be `null`; `days`, `rain.hourly`, `sun` optional) and `air` is its own envelope. `holidays.value` is `{ upcoming: [{ id, date, days_left, name: { vi, en? }, from }] }`, computed at read time with the config occasions. R1-09 adds the computed blocks `lunar { day, month, leap, year_name, solar_term, from }`, `sun`, `moon` and `season` (moved out of `almanac` and `weather`).
- `/api/markets`: `{ schema, generated_at, usd, gold, fuel, dudinh }`; each row its own envelope and limits (a `null` row is `empty`); `dudinh.value` adds `age_class` (`h12`, `h24`, `h48`, `h72`, `older`) at read time.
- `/api/news`: `{ schema, generated_at, domestic, world }`, each `{ items: [{ title, url, source, published_at? }] }`.
- `/api/calendar/{yyyy-mm}`: `{ schema, month, days: [{ date, lunar_day, lunar_month, leap, term?, holiday? }] }`; 404 outside 1900–2100 or for a bad month. `no-store` while the grid is a stub; R1-10 switches to `public, max-age=3600`.

### Decided here

- No new workspace dependency: the Atom reader (R1-07) and the ICS reader (R1-04) are small hand parsers in `qdash-data`; `cargo deny` stays as it was. `qdash` now uses the workspace `serde` (derive).
- The example config reads Đu đỉnh in `native` mode (public channel id) and carries the source credits.
- The rain card sits in the calendar group (`#calendar`) until the coordinator moves it.
