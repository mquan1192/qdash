# R2-PLAN. Entrance, scenes, glass, palette, PWA, polish

Tier T1 (Fable 5.2), 2026-12-18. Plans phase R2 of [09-PHASES](../brief/09-PHASES.md): entrance, sky and scene, glass, micro-interactions, command palette, PWA, idle mode, effects switch, polish pass. Owner gate at the end: demo video, then v1.0.0.

Builds on [RQ-04](RQ-04.md) (sky, measured), [RQ-06](RQ-06.md) (CSP, Trusted Types), [RQ-07](RQ-07.md) (budgets in CI), [ARCHITECTURE-D0](ARCHITECTURE-D0.md) § 7–9, [R1-PLAN](R1-PLAN.md) § 8, the review [R1-1](../reviews/R1-1.md) § 5 and § 7, `docs/STATUS.md`, and the owner's H1 v2 choice and feedback of 18/12/2026 ([04-DESIGN-DIRECTIONS](../brief/04-DESIGN-DIRECTIONS.md)). The visual reference is `docs/mockups/h1v2/` (art in `art/`, rules in `art/README.md`).

Labels: everything is PROPOSED unless marked. "R1 has" statements are OBSERVED (read in the code at `41c2bbd`); numbers quoted from R1 are OBSERVED in `docs/reports/R1.md` and R1-1. Nothing was run for this plan.

RQ-05 (glass refraction) does not exist yet: task R2-00 answers it with measurements. RQ-09 (PWA) and RQ-14 (palette) are answered by § 2.6 and § 2.7 of this plan; R2-00 copies them into `RQ-09.md` and `RQ-14.md` so 07-RESEARCH is complete.

## 1. Goals and done-when

| Goal | Done when |
|---|---|
| Day scene: mint city with sparse world and Vietnamese landmarks, an occasional short animation | scene and actors as § 2.1–2.3; T1 art check passes |
| Night scene for OLED: rice fields, fish pond, bamboo bridge, ducks, house with a warm window, moon in the real phase, more stars, occasional shooting star; night cards stand out more | same; dark surface against canvas ≥ 1.35:1, contrast receipt `docs/design/contrast-r2.*` passes |
| Zodiac mascot with outfits, occasion decorations and one-shot effects (≤ 3 s), configurable list | § 2.4; Rust tests for every built-in occasion 2026–2030; horse until 5/2/2027, goat from 6/2/2027 |
| Entrance (< 600 ms, once a day), scroll reveal (fade and 12 px rise, staggered, once), micro-interactions | § 2.5; CLS exactly 0 after the entrance in every run |
| Liquid glass on desktop too (header, Today card, search or palette), refraction per RQ-05 | ≤ 3 glass surfaces per view at every scroll position and with each overlay open |
| Command palette, PWA, idle mode, effects switch | § 2.6–2.8; their specs pass |
| Lower sections get the first screen's character; R1-1 minor items m6 and m11; request tripwire | § 3 tasks R2-14..16 and R2-01 |
| Budgets and gate (09-PHASES) | every gate of `tests/budgets.json` green; GPU scenarios recorded (§ 4.3); axe 0 serious or critical; fresh T1 polish score ≥ 8; no BLOCKING finding; demo video recorded (§ 6); Vietnamese report `docs/reports/R2.md` |

Not in R2: Safari and Firefox runs (listed as NOT CHECKED unless a runner is cheap, § 7), mascots after Mùi (Thân is due before Tết 2028), a custom install prompt, push notifications, background sync.

## 2. Architecture decisions

### 2.1 Scene drawing: inline SVG stays; actors are separate boxes

RQ-04 decided on measurements: CSS and SVG cost the same (one drawing layer, 12.5 / 24 MiB of tiles, about 1 ms of main-thread paint, 0 frames at rest); canvas adds two layers, 11 to 20 MiB and three to four times the main-thread work; `filter: blur()` costs 67 to 126 % more raster. R2 keeps that decision and adds three rules.

1. **Static art is inline SVG, server-rendered, no script.** R1 has both scenes inline (`scene-day.html` 18.5 KB raw, `scene-night.html` 28.2 KB raw, together about 12.5 KB of the 30.6 KB gzip page; INFERRED from the gzip sizes of the same art files). R2 redraws them with the same custom properties (`--scene-*`), no `filter`, no mask, no blend mode, no `<style>`, no SMIL. Landmarks, fields, pond, bridge, house and stars are static shapes in these two files.
2. **Nothing inside the scene SVG is ever animated.** A transform on a child of the SVG repaints and re-rasters the whole sky (3 to 5 million pixels, RQ-04 Risk 3). Every moving thing (plane, boat, fish, duck, shooting star, lantern, petal) is an **actor**: its own small `<svg>` box, a direct child of an HTML layer `.scene__life`, moved with the Web Animations API on the box, `transform` and `opacity` only, no `fill: forwards`, removed from the DOM when it ends. This is RQ-04 option D (VERIFIED there: 0.15 ms raster per flight, one extra layer during the flight, nothing left).
3. **Actors are placed in art units.** `.scene__life` has the box of the art (`width: 100%`, `height: var(--art-h)`, bottom-anchored); `--u: calc(var(--art-h) / 360)` is one art unit, so an actor at art point (x, y) sits at `left: calc(50% + (x - 720) * var(--u))`, `bottom: calc((360 - y) * var(--u))`. Per-actor coordinates are classes in the stylesheet, never inline `style` (CSP `style-src 'self'`).

Canvas, video, Lottie, raster images and CSS paint worklets are not used. Art is generated: the generators move from `docs/mockups/h1v2/art/src/` to `tools/art/` (Python, fixed seeds, output committed; no runtime dependency). Clean room: each landmark is first described in words in `tools/art/NOTES.md` (proportions, number of tiers, arches), then drawn from the note; nothing is traced from a photo, an icon set or another project.

**Day scene content.** Mint sky, sun, flat clouds, a low generic skyline, and landmarks from `[scene] landmarks` (default order left to right: Golden Gate, Big Ben, Eiffel, Landmark 81, cầu Rồng, Tokyo Tower, Sydney Opera House). "Sparse" means at most seven at 1440, each ≤ 300 B gzip, at least 90 art units apart; the 390 crop (x ≈ 525–915) holds two or three, the Vietnamese ones in the middle. A thin river band at the foot carries the boat. Unknown landmark ids fail config validation with the list of known ids.

**Night scene content.** Near-black sky (`#070a09`, never `#000`), moon drawn from the real phase (R1 has `views/sky.rs::moon_path`; R2 adds a test at four phases and the Trung thu ring), about 70 stars in three brightness paths (30 today), far hills, rice-field rows with dikes, a fish pond with the moon's reflection, a bamboo bridge (cầu tre), two or three resting ducks, bamboo clumps, the house with one warm window, fireflies. Low saturation; the brightest areas stay the moon and the window.

### 2.2 Loading: static art in the first HTML but after the first screen; everything that moves after LCP

Facts: phone LCP median 860–908 ms against 1000 ms, CI 832–924 ms (R1-1 m11); the LCP element is text in the Today card; SVG shapes are not LCP candidates; under the vitals profile (1.6 Mbit/s shared, 150 ms per request) each extra KB before LCP costs about 5 ms (INFERRED from the profile).

| Tier | What | Where | When |
|---|---|---|---|
| 0 | sky gradient (`.scene` background) | stylesheet | first paint |
| 1 | static art of both themes | inline SVG, moved to be the **last children of `.hero`** (absolutely placed, so DOM order is free): the Today card and front door arrive first in the stream | with the HTML, after the first-screen markup |
| 2 | occasion decoration and the mascot with its outfit | inline, only the active occasion (0 bytes on an ordinary day); the mascot becomes inline SVG with the accessory merged into `#acc` (one request fewer than the `<img>` of R1) | with the HTML |
| 3 | actors, effect particles, mascot hint | inert `<template id="qd-actors-day">`, `<template id="qd-actors-night">`, `<template id="qd-fx">` at the end of `<body>`; cloned by `features/scene.js` and `features/occasion.js` (registry `when: "idle"`), which wait for `load` and the end of the entrance | after LCP by construction |

Both scenes stay in the HTML because the server cannot know a stored theme choice (no theme cookie) and the page must be complete without script. `<template>` plus `cloneNode` needs no `innerHTML`, so Trusted Types stay enforced.

**LCP reserve (R1-1 m11).** Before any art lands, R2-01 brings the phone LCP median to **≤ 850 ms** in CI and records it; a tripwire `lcp_phone_reserve_ms: 850` in `tests/budgets.json` fails the vitals job until R2-19 raises it to 950 with the art in (the owner budget stays 1000). Levers in order, each measured alone (5 runs, median): (1) `loading="lazy"` on every image below the first screen (bookmark logos, broker badges, Đu đỉnh thumbnail), which also answers the request tripwire; (2) scene partials last in `.hero`; (3) a shorter `modulepreload` list; (4) CSS diet; (5) only if still above 850: no font preload (R1-20 measured 730–800 ms with load CLS 0.001; the T1 reviewer judges whether the swap is visible). Fallback if art pushes the median above 950: the scene of the theme the sun does not choose moves into an end-of-body `<template>` and is cloned on a theme mismatch or switch.

**Request tripwire (37 against 30).** Lever 1 and the inline mascot are expected to bring first-load requests to about 20 (INFERRED: 16 bookmark logos and 3 broker badges are below the fold). The tripwire stays 30. An icon sprite is built only if the count is still above 30.

### 2.3 Scheduling of occasional animations ("life")

One scheduler in `features/scene.js`; nothing else starts a scene animation.

- Runs only when all are true: `data-motion="full"`, page visible, not idle, the hero intersects the viewport (IntersectionObserver), no modal overlay open, the entrance is done, `[scene] life = true`.
- First actor 25 to 40 s after load; then a random gap from `[scene] life_gap_s = [60, 180]`; one actor at a time; at most 12 per page view, then it waits for the next user input. Duty cycle ≤ 5 %. So a 10 s idle window has no frame (budget "idle GPU ≈ effects off"), and `document.getAnimations()` is empty 3 s after load.
- Day actors: plane (crosses the upper sky, 5 s), boat (river band, 6 s), a small flock of birds (4 s). Night actors: fish jump with a ripple (1.2 s), a duck paddling across the pond (4 s), shooting star (0.9 s, no more than one per 60 s), fireflies fading in and out once (3 s). Each ≤ 6 s, ≤ 400 B gzip.
- Before a flight the scheduler reads the actor's track rectangle and the rectangles of `.lg` surfaces once; an actor whose track would pass behind glass is skipped (06-BUDGETS: no `backdrop-filter` over moving content).
- A change to `off`, `reduced`, idle or hidden cancels the running animation (`Animation.cancel()`), removes the actor and clears the timer.
- Test hook (cargo feature `test-hooks` only): `QDASH_TEST_LIFE="star@2,fish@5"` plays a fixed sequence at fixed seconds; used by the specs, the GPU scenarios and the demo.

### 2.4 Occasions and mascot: data model and config keys

R1 has `[[occasions]]` (`id`, `name`, `solar` or `lunar`, `from`, `to`, `effect`, `countdown`), `occasions::active`, the effect enum `mai | spark | star | petal | lantern | snow`, and the mascot as an `<img>` chosen by the lunar year (`icons::mascot`). R2 adds (all optional, so existing configs stay valid; `deny_unknown_fields` stays):

```toml
[scene]
landmarks = ["golden-gate", "big-ben", "eiffel", "landmark-81", "cau-rong", "tokyo-tower", "sydney-opera"]
life = true                  # occasional animations
life_gap_s = [60, 180]       # seconds between two of them
rain = true                  # light rain layer and nón lá while the weather source reports rain

[mascot]
show = true                  # default of the switch A13; the browser's stored choice wins
hints = true                 # first-visit hint and occasion greeting

[idle]
after_min = 5                # 0 = never

[pwa]
enabled = true               # false: /sw.js answers a worker that unregisters itself

[[occasions]]
id = "tet"
# ... existing keys ...
effect = "mai"
outfit = "tet"               # built-in accessory: tet, tet-duong-lich, gio-to, khan-do, vu-lan, trung-thu, hoa, sach, noel, non-la
decoration = "tet"           # built-in corner or strip piece: tet, trung-thu, noel
greeting = { vi = "Chúc cả nhà năm mới an khang!", en = "Happy Lunar New Year!" }   # the mascot's line, ≤ 60 characters
```

Defaults in `config/example/qdash.toml`: Tết (mai, tet, tet), Tết Dương lịch (spark, tet-duong-lich), Giỗ Tổ (spark, gio-to), 30/4–1/5 (star, khan-do), Vu Lan (petal, vu-lan), 2/9 (star, khan-do), Trung thu (lantern, trung-thu, trung-thu), 20/10 (petal, hoa), 20/11 (petal, sach), Noel (snow, noel, noel). A family day is one more block; without `outfit` and `effect` it only counts down.

Rules:

- **One occasion at a time.** `occasions::current(config, today, raining)` returns the active occasion whose day is nearest (today first; ties by config order). The built-in rain occasion (`[scene] rain`, outfit `non-la`, layer `deco-rain`, no particles) applies only when no dated occasion is active, the weather value is fresh and its code is rain, and the month is May to November.
- **Server-rendered.** `views/occasion.rs` gives the template the decoration partial, the outfit group and `<html data-occasion="<id>" data-fx="<effect>">`. A change at midnight shows on the next load (the page cache key already includes the data generation; R2-05 adds the local date).
- **Effect.** `features/occasion.js` clones particles from `qd-fx` into `.scene__fx`, 12 to 24 particles drawn on one canvas (sprites, requestAnimationFrame; R2-11b, for the GPU gates), total ≤ 3 s, then removes the canvas. Plays once per browser, day and occasion (`qdash:fx` = `<date>:<id>`), only under `data-motion="full"`. The palette action "Xem lại hiệu ứng" replays it.
- **Mascot.** Inline SVG from `web/art/mascot-<branch>.svg` with the outfit merged server-side into `#acc` (anchors in `art/README.md`). A branch without a drawing shows no mascot. Behaviour (`features/mascot.js`): one blink after the entrance (`scaleY` on `#eyes`, 160 ms), a first-visit hint (dismissible, stored as `qdash:hint`), the occasion greeting once a day, a tap toggles the hint. The mascot box is the animated element for the entrance hop; the blink is the one allowed in-SVG animation because the mascot is a 68 px box, not the scene.
- **Tests.** Rust: every built-in occasion on its dates 2026–2030 (lunar ones through `qplat-astro`), window edges, priority, rain rule, mascot by year. Browser: `occasion.spec.mjs` with `QDASH_TEST_NOW` on Tết (2027-02-06), Trung thu and Noel.

### 2.5 Motion states, entrance, reveal, micro-interactions

R1 has one motion state (`<html data-motion="full | reduced | off">`, `core/motion.js`), the effects switch, idle after 5 minutes, and a partial entrance (`qd-lift` on the Today card and the door).

| Thing | `full` | `reduced` (system setting) | `off` (effects switch or idle) |
|---|---|---|---|
| Static scene, decorations, outfit | shown | shown | shown |
| Entrance | sky art fades in (240 ms), Today lifts (60 ms later), door tiles stagger (20 ms steps); all ended < 600 ms; once per day | door tiles fade 300 ms | none |
| Scroll reveal | opacity 0 → 1 and 12 px rise, 320 ms, 40 ms stagger within a group (cap 4), once | **none** (owner, 04 feedback 7) | none |
| Actors, shooting star, occasion effect, mascot blink | on | none | none |
| Press, hover light, number roll, status pulse | on | press and roll become 160 ms fades; no hover light | none |
| Theme and language change | instant (was View Transition cross-fade; changed 20/12/2026, 06-BUDGETS note) | instant | instant |
| Popover and palette open | opacity and 4 px rise, origin at the opener | fade | instant |
| Glass | frosted, refraction where RQ-05 allows | frosted | frosted (glass is not motion) |

- **Entrance.** `animation-fill-mode: backwards` only (RQ-07 finding 9); the Today card never starts transparent (it holds the LCP text). `features/entrance.js` (boot) sets `<html data-entrance="done">` when the last animation ends, at once when motion is not `full`.
- **Scroll reveal.** Clarification of 06-BUDGETS (10-TEAM § 7): a one-time reveal is a state change at a scroll position, not a scroll-linked effect, so it uses one IntersectionObserver (`features/reveal.js`, boot) and a CSS transition. Scroll-driven CSS animations would replay on every pass, which the owner does not want. Cards are hidden only under `html[data-motion="full"][data-rv]`, an attribute the module sets after it has marked everything already in the viewport as shown; without script, in print and under `reduced` or `off` every card is visible. A jump-bar jump reveals everything above the target at once. After its transition a card loses the reveal attribute (no leftover animation or `will-change`).
- **Hover light.** One glow element per card group, moved with `transform` from a pointer listener throttled by `requestAnimationFrame`; `(hover: hover) and (pointer: fine)` only; no gradient repaint.
- **Number roll.** `core/roll.js`, called by `core/live.js` when a `data-qd-text` number changes: digit columns move with `transform`, 400 ms; the real value stays in the text node, the rolling spans are `aria-hidden`.
- **Glass.** Path A of `q-design:liquid-glass` everywhere (R1 has it with all fallbacks). From 1100 px the header, the Today card and the open search or palette are glass (three at most; the phone keeps section bar, Today, palette). Refraction is a progressive enhancement decided by RQ-05; constraints for it already fixed: at most one refracting surface, desktop with a fine pointer only, never under `prefers-reduced-transparency`, the displacement map from filter primitives or a same-origin asset (`img-src 'self'` forbids `data:`), no filter over the scene's moving actors.

### 2.6 PWA (answers RQ-09)

R1 has `/manifest.webmanifest` (fixed name), `worker-src 'self'`, `manifest-src 'self'`, the Trusted Types policy name `qdash-sw` in the page header and a separate policy for `/sw.js` chosen by path (`default-src 'none'; connect-src 'self'; frame-ancestors 'none'`). `/sw.js` answers 404 today. Nothing in the header changes; the CSP golden test stays byte-identical.

- **Manifest.** Add 192 and 512 px PNG icons and a maskable 512 (exported by `tools/icons/`), `theme_color` and `background_color` as today. `start_url` and `scope` stay `/`.
- **Registration.** `features/pwa.js`, registry `when: "idle"`, after `load`. `navigator.serviceWorker.register` gets a `TrustedScriptURL` from the policy `qdash-sw`, feature-detected, which accepts only `/sw.js` (RQ-06 D6). No install prompt of our own.
- **Worker file.** `web/sw.js` is a template; `cargo xtask assets` writes the precache list (the first-load set: stylesheet, `main.js` and its preloaded modules, the font, first-screen icons) and a version string into it, so its bytes change with every release. Served at `/sw.js`, `Cache-Control: no-cache`, `Service-Worker-Allowed` not sent. Plain script, ≤ 3 KB gzip, no library. R0-sec n3 is fixed here: the worker policy applies by path and content type.
- **Scope guard.** The scope is `/`, which also covers `/khk`, `/luat` and `/chung-khoan` on the same origin (RQ-06 Risk 3). The fetch handler calls `respondWith` only for: a navigation whose path is exactly `/` or `/en/`; `GET /assets/*`; the fixed names (`/favicon.ico`, `/apple-touch-icon.png`, `/manifest.webmanifest`). Every other request, every non-GET and every cross-origin request returns without `respondWith`. A Rust test and a browser test pin this list.

| Request | Policy | Why |
|---|---|---|
| `/assets/<name>.<hash>.<ext>` | cache first, cache `qd-assets-<version>`; lazy modules are stored on first use | content-hashed and immutable |
| navigation `/`, `/en/` | network first with a 3 s timeout, then the stored copy (cache `qd-pages`, one entry per language, replaced by each good 200) | fresh numbers when online, a page when offline |
| `/api/*` | never handled | `no-store`; the stored page already carries the last values and their times |
| fixed names | stale-while-revalidate | small, rarely change |
| frames, remote images | never handled | RQ-06 D5 |

- **Never old numbers as fresh.** The server writes `<html data-rendered="<epoch>">`. The inline bootstrap (`boot.js`, hash recomputed at start as today) sets `data-shell="old"` when the page is more than 120 s old. CSS under `[data-shell="old"]` shows every `[data-qd-src]` block in its loading placeholder (same box, CLS 0) and hides the occasion decoration, outfit and effect; `core/live.js` then applies the shared state rule to each block from its own `as_of` (stale badge "cũ · N", expired "—"), starts a refresh, and removes the attribute. So an old value is first painted either as a placeholder or with its age. Sky slot and theme are already recomputed in the browser (RQ-04 Risk 5); the offline banner of R1 shows when the refresh fails.
- **Update.** `skipWaiting()` and `clients.claim()`; on `activate` delete caches of other versions. An open page from the old version may miss a lazy module after a deploy; `main.js` already isolates a failed feature, and the next navigation gets the new page. No forced reload.
- **Kill switch.** `[pwa] enabled = false` makes `/sw.js` answer a worker that deletes its caches and unregisters, and the page stops registering.
- **Tests.** `pwa.spec.mjs` (service workers allowed in this spec only; every other project sets `serviceWorkers: "block"` so timings and functional specs do not change): install, offline reload of `/` and `/en/` shows the stored page with ages and the offline banner; a 10-minute-old stored page never paints a value without a placeholder or badge (screenshot at first paint); `/khk/...` and `/api/*` are not intercepted; kill switch unregisters; `csp.spec` stays clean with the worker active.

### 2.7 Command palette (answers RQ-14)

R1 has a search dialog (Google form, a filter over apps and bookmarks, Ctrl/⌘ K, `features/search.js` 5.9 KB at idle). R2 replaces the dialog body; the plain form stays the no-script path.

- **Module.** `features/palette.js`, registry `when: "interaction"` (first Ctrl/⌘ K, header button or phone "Mở tìm kiếm"); ≤ 6 KB gzip; `search.js` shrinks to the opener and the form. First open must meet INP < 100 ms: the dialog shell is in the HTML, the module only fills the list.
- **What it searches** (index built once from the DOM and the `qd-strings` island, no new endpoint, about 120 entries):

| Group | Entries | Enter does |
|---|---|---|
| Ứng dụng | apps, AI links, Đu đỉnh | opens the link as its tile does |
| Lối tắt | every bookmark, with its category | opens the link |
| Mục | sections of the jump bar, calendar, bookmarks | scrolls there |
| Ngày | coming holidays and occasions by name ("tet" finds Tết); a typed `d/m` or `d/m/yyyy` | opens the calendar on that month and the day's details (lunar date, can chi) |
| Lệnh | theme Sáng / Tối / Tự động, effects, mascot, language, "Làm mới dữ liệu", "Lên đầu trang", "Xem lại hiệu ứng", donate | runs the same function as the control sheet |
| Web | "Tìm trên Google: <text>", always last | submits the existing form (new tab) |

- **Matching.** Lower case, Vietnamese folded (tone marks removed, đ → d), so "tu vi" finds "Tử Vi". Order: prefix of the name, then word start, then substring; at most 8 rows per group and 12 in all; the empty query shows apps and commands. No fuzzy library.
- **Keyboard and screen reader.** Native modal `<dialog>`; input `role="combobox"` with `aria-expanded`, `aria-controls`, `aria-activedescendant`, `aria-autocomplete="list"`; list `role="listbox"` with labelled `role="group"`; ↑ ↓ wrap, Home, End, Enter runs, Esc closes and focus returns to the opener; a polite live region says the result count ("5 kết quả") after 300 ms of rest. Rows are built with `createElement` and `textContent` (Trusted Types). Pointer targets ≥ 44 px on phones.
- **Glass.** The palette is the third glass surface while open; `glass.spec` counts with it open.

### 2.8 Idle mode and effects switch

R1 has: idle after 5 minutes (motion `off`, `/api/*` polling paused, `data-idle` dim), wake on input; the effects switch stored as `qdash:effects`. R2 completes:

- the delay comes from `[idle] after_min` (`data-idle-min` on `<html>`; 0 disables);
- a hidden tab (`visibilitychange`) pauses polling and the life scheduler without dimming;
- entering idle or `off` cancels every running WAAPI animation and removes actors and particles; waking never replays the entrance or an occasion effect; waking refreshes sources older than their refresh interval at once;
- the dim layer is one non-interactive element, opacity only, announced to nobody;
- `motion.spec` asserts for `off`, `reduced` and idle at top, middle and bottom: `getAnimations()` empty, no actor node, no timer fires an actor in 60 s (fake clock), polling paused in idle.

## 3. Tasks

One reviewed commit series each on branch `claude/project-thread-fzj5tw` (STATUS: the session may push only there; one PR for the phase). Tiers per 10-TEAM § 3: T2 default, T2+ (Opus xhigh) for the effects pass and performance, T3 (Sonnet, high when it touches code) for specified work, T1 for research and reviews. T1 is the main tier for 4 of 26 tasks.

Shared files are written once by R2-02 with every slot present, then only the coordinator changes them: `web/templates/{base,index}.html`, `web/js/{registry,main,boot}.js`, `web/css/order.txt`, `crates/qdash/src/{state.rs,routes/mod.rs,views/mod.rs}`, `crates/qdash-config/**`, `config/example/qdash.toml`, `tests/budgets.json`, `tests/browser/playwright.config.mjs`, `.github/workflows/ci.yml`, `xtask/src/lint.rs`, `Cargo.toml`.

| ID | Task | Tier | Files owned | Needs | Done when (tests and measurements) |
|---|---|---|---|---|---|
| R2-00 | RQ-05 glass refraction, measured like RQ-04 (frosted, SVG displacement as `backdrop-filter`, pre-rendered backdrop; 390 at scale 3 and 1440 at scale 2; load, scroll, hover, theme switch; layers, raster, main thread); copy § 2.6 and § 2.7 into RQ-09 and RQ-14 (T3) | T1 | `docs/research/RQ-05.md`, `RQ-09.md`, `RQ-14.md`, `docs/research/bench/rq-05/` | — | decision with numbers, fallbacks and the CSP form of the filter; says which surfaces may refract |
| R2-01 | Performance reserve: levers of § 2.2 one by one; lazy images below the fold; reserve tripwire | T2+ | any product file (runs alone), `tests/budgets.json` | — | CI vitals: phone LCP median ≤ 850 ms, CLS unchanged; first-load requests ≤ 30; CSS not larger than 26.8 KB; each lever's before and after in the commit message |
| R2-02 | Seams: scene partials last in `.hero`; `.scene__life`, `.scene__fx`, the three templates, mascot and decoration slots; config keys of § 2.4 with validation and example; registry lines and stubs for `scene, occasion, entrance, reveal, glow, palette, pwa`; CSS files `scene-day, scene-night, life, occasion, mascot, fx, palette` in `order.txt`; `/sw.js` route stub; `data-rendered`; Playwright projects `raster-phone`, `raster-desktop`, `pwa`, `demo`; `serviceWorkers: "block"` elsewhere; hook `QDASH_TEST_LIFE`; generators copied to `tools/art/` and split into `day.py`, `night.py`, `decos.py` | T2+ | the shared files above; stubs of every new file; `tools/art/` (first copy) | R2-01 | page pixels unchanged (screenshot diff ≤ 0.1 %); all R1 tests and budgets green; old configs load; every new key has a validation test |
| R2-03 | Day scene v2: landmarks, river band, low skyline, tints for dawn, golden hour and dusk; day actors (plane, boat, birds) as shapes | T2+ | `tools/art/{day.py,NOTES.md}`, `web/templates/components/{scene-day,actors-day}.html`, `web/css/scene-day.css`, `crates/qdash/src/views/sky.rs` (landmark list) | R2-02 | scene ≤ 7 KB gzip, actors ≤ 1.2 KB; generator reproduces the file byte for byte; screenshots at 390 × 844, 1440 × 900 and four slots; the 390 crop shows sun and ≥ 2 landmarks; no text sits on art; `NOTES.md` has one paragraph per landmark |
| R2-04 | Night scene v2: fields, pond, bamboo bridge, ducks, house, stars, moon reflection; night actors (fish, duck, star, fireflies); moon phase test and Trung thu ring | T2+ | `tools/art/night.py`, `components/{scene-night,actors-night}.html`, `web/css/scene-night.css` | R2-02 | scene ≤ 9 KB gzip, actors ≤ 1.2 KB; no `#000`, brightest pixel is moon or window; moon path right at new, first quarter, full, last quarter (Rust test); screenshots at both widths |
| R2-05 | Occasions and mascot, server side: `occasions::current`, rain rule, `views/{occasion,mascot}.rs`, inline mascot with merged outfit, decoration partials, `data-occasion`, `data-fx`, page-cache key with the local date; art files into `web/art/` | T2 | `crates/qdash-data/src/sources/occasions.rs`, `crates/qdash/src/views/{occasion,mascot,icons}.rs`, `components/{mascot,deco}.html`, `web/art/**`, `tools/art/decos.py` | R2-02 | Rust tests of § 2.4; ordinary day adds 0 decoration bytes; mascot request gone; contract row A13 still passes |
| R2-06 | PWA as § 2.6 | T2 | `web/sw.js`, `web/js/features/pwa.js`, `web/static/manifest.webmanifest`, `web/static/icon-*.png`, `crates/qdash/src/routes/sw.rs`, `xtask/src/assets.rs` (precache list), `crates/qplat-web/src/security.rs` (n3 only), `specs/pwa.spec.mjs`, `[data-shell]` rules in `web/css/cards.css` (one hand-over block) | R2-02 | `pwa.spec` cases of § 2.6; CSP golden string unchanged; worker ≤ 3 KB gzip; first-load JS grows ≤ 1 KB |
| R2-07 | Command palette as § 2.7 | T2 | `web/js/features/{palette,search}.js`, `web/css/palette.css`, `components/search.html`, `specs/card-palette.spec.mjs` | R2-02 | keyboard path and roles asserted; folded search ("tu vi", "tet", "6/2/2027"); axe clean with it open; INP of open and of typing < 100 ms; module ≤ 6 KB gzip; works as the plain form without script |
| R2-08 | GPU scenario harness as § 4.3, and the "before art" baseline | T3 high | `tests/browser/specs/gpu.spec.mjs`, `tests/browser/lib/{trace,gpu-report}.mjs`, `tests/browser/gpu-real.sh`, `docs/reports/R2-gpu.md` (generated) | R2-02 | five brief scenarios recorded for 390 and 1440, both themes; idle gates pass on the R1 page; the report table is generated from `target/budget/gpu.json` |
| R2-09 | T1 art check of R2-03, R2-04, R2-05 from screenshots: cute, calm, readable at 390, OLED rules, landmarks recognisable, clean-room notes present | T1 | `docs/reviews/R2-art.md` | R2-03, 04, 05 | findings by severity; art tasks fix BLOCKING and MAJOR before wave 2 merges |
| R2-10 | Scene life: scheduler and actors as § 2.3 | T2+ | `web/js/features/scene.js`, `web/css/life.css`, `specs/scene.spec.mjs` | R2-03, 04 | hook sequence plays each actor once; 0 animations 3 s after load and after each actor; no actor under `off`, `reduced`, idle, hidden, or behind glass; per flight: raster ≤ 2 ms, ≤ 2 extra layers, back to the rest layer count (R2-08 harness) |
| R2-11 | Occasion effects and mascot behaviour as § 2.4 | T2+ | `web/js/features/{occasion,mascot}.js`, `web/css/{occasion,mascot}.css`, `specs/occasion.spec.mjs` | R2-05 | six effects and rain; each ends ≤ 3 s and leaves 0 nodes and 0 animations; once per day per occasion; none under `off` or `reduced`; hint dismiss remembered; decorations at 390 do not cover the moon or the Today text |
| R2-12 | Entrance, scroll reveal, hover light, number roll, popover entrance as § 2.5 | T2+ | `web/css/{motion,fx}.css`, `web/js/features/{entrance,reveal,glow}.js`, `web/js/core/{roll,live}.js`, `specs/motion.spec.mjs` (entrance and reveal cases) | R2-02 | entrance ends < 600 ms and sets `data-entrance="done"`; CLS exactly 0 after it in every vitals run; LCP element still painted in the first frame; reveal once, none without script, print, `reduced`, `off`; roll keeps the accessible text |
| R2-13 | Glass and surfaces: desktop glass on header, Today, palette; refraction per RQ-05; night cards stand out (rim light, surface steps); focus rings on glass | T2+ | `web/css/{glass,tokens,cards,header}.css`, `specs/glass.spec.mjs`, `docs/design/contrast-r2.*` | R2-00 | ≤ 3 glass at every scroll stop and overlay; every fallback (no `backdrop-filter`, reduced transparency, more contrast, forced colours) screenshotted; contrast receipt passes in both themes over the real scenes; dark surface against canvas ≥ 1.35:1 |
| R2-14 | Idle and effects switch completion as § 2.8 | T3 high | `web/js/features/{idle,effects}.js`, `web/js/core/{motion,api}.js`, `specs/motion.spec.mjs` (idle cases; after R2-12 lands) | R2-12 | cases of § 2.8; contract rows A5, A6 still pass |
| R2-15 | Lower sections A, markets: key numbers large with the source line small, drawn Đu đỉnh thumbnail and no empty band, dark placeholders for frames | T2 | `web/css/markets.css`, `components/{prices,dudinh,ticker,brokers}.html`, `crates/qdash/src/views/markets.rs`, `specs/card-markets.spec.mjs` | R2-02 | card boxes equal across states (± 1 px); before and after screenshots; CSS growth ≤ 0.9 KB gzip |
| R2-16 | Lower sections B, rain and calendar: chart uses the full width with a baseline and a "now" marker; five-row months collapse the sixth row without shift; dark frame placeholder | T2 | `web/css/{rain,calendar}.css`, `web/js/features/{rain,calendar}.js`, `components/{rain,calendar}.html`, their specs | R2-02 | month change keeps CLS 0; label overlap assertions still pass in vi and en; CSS growth ≤ 0.8 KB |
| R2-17 | Lower sections C and small targets: tinted group bands with a scene echo per group, two-level news list, bookmark polish, Kế Hoạch icon for the light tile, hit areas ≥ 40 px for "i", legend, source links and group toggles without covering a tile link (R1-1 m6), optional headline slide on hover or focus | T2 | `web/css/{sections,news,bookmarks,door,today,overlays,footer}.css`, `components/{news,bookmarks,group-head,door,app-card}.html`, `web/icons/qtask*.svg`, their specs | R2-02 | a spec lists every target under 40 px at 390 and it is empty or justified in the report; first screen still holds every app, AI link and Đu đỉnh at 390 × 844 and 1440 × 900; CSS growth ≤ 1.2 KB |
| R2-18 | Language pass: hints, greetings, palette, PWA and offline strings in vi and en, short wording; glossary rows | T3, T1 tone check | `locales/**`, `docs/brief/08-GLOSSARY.md` (clarification) | R2-07, 11 | Fluent parity green; no `⟦key⟧`; T1 check of Vietnamese tone recorded |
| R2-19 | Suites: `contract.json` rows E (sky by real time, seasonal touches, shooting star, glass) and A5, A6, A12, A13 with the palette; axe, keyboard, csp, glass, motion and vitals over every new state; state shots | T3 high | `tests/contract.json`, `specs/{contract,axe,keyboard,csp,vitals,states}.spec.mjs`, `tests/browser/shots/**`, `docs/reports/R2-contract.md` (generated) | wave 2 and 3 | every row asserted in both languages; suite ≤ 12 min in CI |
| R2-20 | Integration, budgets and GPU run: everything together; tune to § 4; reserve tripwire to 950; GPU scenarios on the final page, real-GPU run | T2+ | any product file (runs alone) | R2-10..19 | every gate of § 4.1 and § 4.3 green in CI; `docs/reports/R2-gpu.md` final |
| R2-21 | Release cleanup, the gap only (§ 4.4) | T3 | `release/tests/*.test.sh`, `release/README.md`, `.github/workflows/ci.yml` (one job line, through the coordinator) | — | the two new test cases pass under `dash` and `bash --posix`; ShellCheck clean |
| R2-22 | Demo video as § 6 | T3 high | `tests/browser/demo/**`, `tests/browser/demo.sh`, `docs/reports/r2/**` | R2-20 | four clips and the player page produced by one command locally and by the CI job; stills committed |
| R2-23 | Security review: worker scope and caches, palette input, new config keys, CSSOM and WAAPI under the CSP, `data-shell`, test hooks absent from the release binary | T1 | `docs/reviews/R2-sec.md` | R2-20 | findings by severity; fresh context; no product edits |
| R2-24 | Gate review and polish score as § 5 | T1 | `docs/reviews/R2-1.md` | R2-20, 22 | score per area and overall; no BLOCKING open |
| R2-25 | Fix findings; fresh T1 re-score (`R2-2.md`, …) until ≥ 8; Vietnamese report | T2 fixes, T1 re-score, T3 report | files named by the findings; `docs/reports/R2.md`; STATUS | R2-23, 24 | polish ≥ 8; report with screenshots (390 and 1440, both themes, both languages), measurements, GPU table, video links, NOT CHECKED list; stop at the owner gate |

### Waves (3–4 workers)

| Wave | In parallel | Starts when |
|---|---|---|
| 0 | R2-00 ∥ R2-01 ∥ R2-21, then R2-02 alone | now; R2-02 after R2-01 |
| 1 | R2-03 ∥ R2-04 ∥ R2-05 ∥ R2-06; R2-07 and R2-08 as workers free up | R2-02 merged |
| 2 | R2-09 (review) ∥ R2-12 ∥ R2-13 ∥ R2-15 ∥ R2-16 | art of wave 1 merged; R2-13 needs R2-00 |
| 3 | R2-10 ∥ R2-11 ∥ R2-17 ∥ R2-14 | R2-09 has no open BLOCKING or MAJOR; R2-14 after R2-12 |
| 4 | R2-18 ∥ R2-19, then R2-20 alone | all build tasks merged |
| 5 | R2-22, then R2-23 ∥ R2-24 | R2-20 merged |
| 6 | R2-25, loop with a fresh T1 score | reviews written |

File sets inside a wave are disjoint by the table. A task that needs a shared file asks the coordinator, who lands the change as a small commit between merges. R2-02 splits the scene generator into `tools/art/day.py` and `night.py` so R2-03 and R2-04 do not meet. `specs/motion.spec.mjs` is owned by R2-12, then R2-14, then R2-19, in that order.

### 3.1 Amendment after layout v3 (coordinator, 18/12/2026)

The owner's feedback on the R1 preview (04-DESIGN-DIRECTIONS § layout v3) was built as R2-L (merged `81da06c`) and R2-L2 (one wheel notch, one page). It changes the plan as follows; the table above stays as the record.

- The page is four snap pages (`section.pg`: overview, markets, calendar, news). Wherever a task says "first screen" or "below the fold", read "the overview page" and "pages 2–4".
- R2-12 shrinks: card entrance on pages 2–4 and the hover glow already exist in `web/js/features/cardfx.js` (one module instead of `reveal.js` and `glow.js`). What remains of R2-12: the overview's load entrance (< 600 ms, `data-entrance="done"`), number roll, popover entrance. R2-12 extends `cardfx.js` rather than adding modules.
- R2-02 stubs `scene`, `occasion`, `entrance`, `palette`, `pwa` only (no `reveal`, `glow`), and keeps `tips` and `cardfx` in the registry as they are.
- R2-03 and R2-04 add a per-page scene position: each page shows its own part of the scene (overview: city or village; markets: river; calendar: fields; news: sky), moved by a light parallax on page change. The parallax is transform-only, off under `reduced` and `off`, and costs no layout. Owned by R2-10 (scene.js), art slots by R2-03 and R2-04.
- R2-15 drops the brokers card (moved to the overview Shortcut zone); R2-17 drops bookmark polish and the "i" targets (no per-tile "i" any more; tooltips come from `hint`). The 40 px target rule applies to the Shortcut tool icons and the tooltip trigger.
- Broker logos: no official file reachable from the container (web/icons/SOURCES.md). Letter badges stay until the owner supplies logo files or names a source. Update 19/12: the owner named vnlogos; R2-L3 uses its VPBS, VCBS and VPS logos (identification use, modest size, recorded in SOURCES.md).

## 4. Budgets and measurement plan

### 4.1 Internal caps (owner budgets unchanged)

| Item | R1 measured | R2 internal cap | Owner budget | Gate |
|---|---:|---:|---:|---|
| CSS, gzip, all of it (lazy files count) | 26.8 KB | 38 KB | 40 KB | `xtask budget` |
| JS first load, gzip | 11.5 KB | 20 KB | 60 KB | same; palette, scene, occasion, pwa stay lazy |
| JS total, gzip (tripwire, new) | not recorded | 50 KB | — | same |
| HTML `/`, gzip, Tết fixture (largest) | 30.6 KB | 46 KB | 60 KB | same |
| Phone LCP median | 860–908 ms | ≤ 850 before art, ≤ 950 at the gate | < 1000 ms | vitals job, median of 5 |
| CLS load / after entrance | 0 / 0 | 0.01 / 0 | 0.05 / 0 | vitals, every run |
| INP (press, theme, palette open, palette typing) | ≤ 80 ms | 80 ms | 100 ms | vitals |
| First-load requests | 37 | 30 | tripwire | vitals |
| Animations at rest, frames at rest | 0, not gated | 0, 0 | 0 | motion spec, GPU harness |
| Glass per view | 2 | ≤ 3 | ≤ 3 | glass spec |
| Worker script | — | 3 KB | — | `xtask budget` |

CSS allowance per task (gzip; the sum is 10.2 KB, total 37.0 KB): scenes and life 1.5; occasions and mascot 1.2; motion and fx 1.2; glass and surfaces 1.0; palette 1.5; lower sections 2.9; PWA and idle 0.3; fixes 0.6. A task that needs more says so before it writes it.

### 4.2 When numbers are taken

Every merge: `xtask budget`, `xtask loadtest`, the vitals job. Extra records for the report: after R2-01 (reserve), after wave 1 (art in), after R2-20 (final). The vitals fixtures gain two rows: an occasion day (Tết, largest HTML, effect pending) and night; LCP is gated on all of them.

### 4.3 GPU scenarios (09-PHASES done-when)

**What.** The five of 06-BUDGETS, 10 s each: idle top, idle scrolled, hover sweep over cards, theme switch, effects off. R2 adds: entrance, scroll through with reveal, one day actor (plane), one night actor (fish), shooting star, one occasion effect (mai), palette open and typing, idle mode entered. Each at 390 × 844 (scale 3) and 1440 × 900 (scale 2), light and dark where it applies.

**How recorded, in CI (structure, no GPU there).** Playwright projects `raster-phone` and `raster-desktop` with `--force-device-scale-factor` (RQ-04 trap 1), CDP trace categories `devtools.timeline`, `disabled-by-default-devtools.timeline.frame` and `…timeline.layers` (RQ-04 trap 2). Per scenario: frames drawn, layers at rest and at peak, main-thread paint ms, raster ms, composite ms, running animations at the end. Written to `target/budget/gpu.json`; `lib/gpu-report.mjs` generates `docs/reports/R2-gpu.md`, so the table is never typed.

| Gate (CI) | Limit |
|---|---|
| idle top, idle scrolled: frames after a 1 s settle | 0 |
| idle: layer count | equal to the effects-off run |
| idle: paint + raster + composite | within ± 5 % of effects off, or both under 1 ms |
| any actor or effect: raster per run | ≤ 2 ms (proves transform-only) |
| any actor or effect: extra layers during / after | ≤ 2 / 0 |
| theme switch: wall time to pixels | < 100 ms |
| every scenario: animations at the end | 0 |

**Real GPU (the ± 5 % of the brief).** `tests/browser/gpu-real.sh` runs the same spec with GPU compositing on and adds GPU-process time from the trace; the report prints `SystemInfo.getInfo` so a software run cannot pass as a GPU run. Where it runs is UNKNOWN until tried: R2-08 tries a `macos-14` runner job (Apple GPU through ANGLE Metal; free for a public repository) on `workflow_dispatch`. If no runner exposes a GPU, the real-GPU row is reported NOT CHECKED and the owner is asked to watch the page on a phone for one minute (§ 8 Q5); the structural gates still hold.

### 4.4 Release cleanup: what R0 built and the gap

OBSERVED: `release/prune-r2.sh` keeps the 5 highest versions, the channel's version, its `previous`, the version below the channel, everything above it and the version just uploaded; dry run unless `--apply`; refuses when the channel file is missing or unverified, when its version is not listed, or when more than 3 would go; `release.yml` runs it in the dry-run job and after publish (a failed prune never fails a release). `release/prune-releases.sh` (in every archive) keeps the current link's target, 2 below it and everything above; dry run by default; refuses on a bad link. Both have tests (`release/tests/`, run under `dash` and `bash --posix` with ShellCheck in `release.yml`).

Gap, R2-21 only: (1) a test where the channel points to a version older than the newest five and `--max-delete` is the default, proving the channel version and the refusal message; (2) a test of `prune-releases.sh` right after a rollback (current below two newer folders); (3) `release.yml` runs these tests only when `release/**` changes, so add `release/tests/run.sh` to `ci.yml` as a fast job; (4) one paragraph in `release/README.md` for the operator: the dry-run command for the host and the expected output. No change to the scripts' behaviour.

## 5. Review plan

| Review | When | Tier | Input | Output |
|---|---|---|---|---|
| Art check | after wave 1 | T1, fresh | screenshots of scenes, mascots with every outfit, decorations at 390 and 1440; `tools/art/NOTES.md` | `docs/reviews/R2-art.md` |
| Vietnamese tone | R2-18 | T1 | new locale keys, 08-GLOSSARY | note in the commit, glossary rows |
| Security | after R2-20 | T1, fresh | diff since R1, RQ-06, § 2.6 | `docs/reviews/R2-sec.md` |
| Gate and polish | after R2-22 | T1, fresh | the phase diff, the brief, screenshots, the demo clips, budgets and GPU tables, contract report | `docs/reviews/R2-1.md` |
| Re-score | after each fix pass | T1, fresh each time | fixed build, previous findings | `R2-2.md`, … until ≥ 8 |

Polish score rubric (01-VISION § Quality bar; each 0–10, overall = weighted mean, and no area below 7): first impression and entrance 20 %; scenes, mascot and occasions 20 %; craft (type, alignment, icons, states, focus, 404, print) 20 %; touch (press, hover, roll, palette, reveal) 15 %; lower sections 15 %; reduced motion, effects off, idle and offline still beautiful 10 %. The reviewer lists the ten details that would raise the score most (00-PROMPT § 3). Reviewers never edit product code; fixers are T2.

## 6. Demo video plan

Tool: Playwright `recordVideo` (WebM, bundled encoder; no extra dependency). A script, not a spec: `tests/browser/demo/demo.mjs`, run by `tests/browser/demo.sh` locally and by a CI job `demo` (`workflow_dispatch` and pushes to the phase branch) that uploads the artifact `qdash-demo-<sha>`. It uses the `test-hooks` build with the mock upstream, seeded data, `QDASH_TEST_NOW` and `QDASH_TEST_LIFE`, so every clip is repeatable. The script adds a visible pointer dot and tap ripple in the recording only (never in product code). Viewports: 390 × 844 at scale 2 (video 780 × 1688) and 1440 × 900.

| Clip | Viewport, theme, time | Shows (about 35 s each) |
|---|---|---|
| 1 | phone, light, Tết 06/02/2027 10:12 | entrance; goat mascot in the Tết outfit, greeting, mai effect once; press a tile; scroll with reveal; palette "tet"; switch to dark |
| 2 | phone, dark, ordinary night 21:30 | countryside, moon phase, stars, shooting star, fish jump; cards standing out; a stale badge; idle dim and wake; effects off |
| 3 | desktop, light, ordinary day 10:12 | entrance; landmarks and the plane; hover light; a price rolling to a new value; Ctrl K, a date query, a command; language to English |
| 4 | desktop, dark, Noel 24/12 20:00 | lights strip, snow once, Santa hat; glass on header, Today and palette; offline reload from the worker with ages; reduced-motion pass (fades only) |

Delivery: four `.webm` files and `index.html` that plays them in order with Vietnamese captions (no concatenation tool needed), as the CI artifact; the coordinator attaches them to the gate message. Committed to the repository: stills as WebP and at most 4 MB of short highlights in `docs/reports/r2/`. CI records in software rendering, which can drop frames on glass; if the macOS runner of § 4.3 has a GPU the job records there, else the report says the clips are software-rendered and a local run is preferred.

## 7. Risks

| Risk | Effect | Answer |
|---|---|---|
| Phone LCP margin is about 100 ms and art adds bytes | red vitals gate | reserve first (R2-01); art after the first-screen markup; actors after LCP; fallback lever in § 2.2 |
| CSS room is 13.2 KB | budget gate | allowances in § 4.1; diet in R2-01; raising the budget needs the owner |
| No real GPU, Safari, Firefox or phone measured so far | unknown rendering and battery | structural gates in CI; macOS runner try; owner's one-minute phone look; NOT CHECKED list in the report |
| Worker scope `/` covers the other QHome apps | a worker bug could break `/khk`, `/luat`, `/chung-khoan` | closed handler list with tests; `no-cache` worker; kill switch; T1 security review |
| Old page from the worker shows yesterday's numbers, moon or decoration | wrong data looks fresh | `data-rendered` and `data-shell="old"` by construction; test at first paint |
| Refraction filter is Chromium-only and may be slow | jank on scroll | RQ-05 measures first; one surface, desktop only; frosted glass is the complete design |
| Art quality (cute, calm) is a matter of taste | polish < 8 at the gate | T1 art check after wave 1, before effects are built on it |
| Landmark silhouettes of real buildings | an owner of a building image could object | own drawings from written notes, simple silhouettes, no logos or text; the list is config, any one can be removed |
| Timer-started actors against "0 infinite animations" | budget reading | finite one-shots, first after 25 s, duty ≤ 5 %, cap 12 per view, stop in idle; § 8 Q4 |
| SVG transforms inside the scene repaint the sky | GPU budget | rule 2 of § 2.1; raster gate per actor |
| Software-rendered demo looks choppy | weak gate impression | deterministic hooks, GPU runner if any, stills in the report |
| Single branch, many workers | merge conflicts | file ownership table; shared files through the coordinator |

## 8. Questions for the owner (none blocks; the default runs)

| # | Question | Default |
|---|---|---|
| Q1 | Landmark list and order for the day scene | Golden Gate, Big Ben, Eiffel, Landmark 81, cầu Rồng, Tokyo Tower, Sydney Opera House; change in `[scene] landmarks` |
| Q2 | How often an occasion effect plays | once per day and occasion in each browser; "Xem lại hiệu ứng" in the palette replays it |
| Q3 | Outfit per occasion and the greeting lines | the table in § 2.4; greetings drafted by T3, tone-checked by T1; the owner edits config |
| Q4 | How often the scene comes alive | first after 25–40 s, then every 1–3 minutes, 12 at most per visit; `[scene] life_gap_s`, or `life = false` |
| Q5 | Real-GPU and real-phone check | macOS runner if it has a GPU; else the owner watches the page on a phone for a minute at the gate |
| Q6 | Small touch targets (R1 report question 2) | glyphs stay small, hit areas grow to ≥ 40 px |
| Q7 | Installable app (PWA) with offline page | on; `[pwa] enabled = false` removes it |
| Q8 | Rain touches (light rain layer, nón lá) | on from May to November while the weather source reports rain |
| Q9 | Mascot for Thân (from Tết 2028) and later years | drawn after v1.0.0; until then no mascot shows for a year without a drawing |
