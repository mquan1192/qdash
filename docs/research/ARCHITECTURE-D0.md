# ARCHITECTURE-D0. The architecture R0 builds from

Task T-005, tier T1 (Fable 5.2 high), 2026-12-17. Refines [05-ARCHITECTURE](../brief/05-ARCHITECTURE.md) with the answers to RQ-01, 02, 03, 04, 06, 08, 10, 12 and 13. Where this file and an RQ differ, this file wins and § 1.1 says why. The design direction is not chosen yet; nothing here depends on H1, H2 or H3.

Labels: everything is PROPOSED design unless marked. VERIFIED and OBSERVED facts are quoted from the RQ that measured them; nothing was re-run for this document. Numbers that R0 must still measure are marked UNKNOWN.

## 1. Summary of decisions

| # | Decision | Chosen | Source | How to undo |
|---|---|---|---|---|
| 1 | Templates | Askama 0.16, `.html` files in `web/templates/`, `whitespace = "minimize"`, logic-free view models | RQ-01 | View models are engine-neutral; rewrite the template files (one T2 task) |
| 2 | Config | One TOML file, `/etc/qdash/qdash.toml`, `toml` 1.x, two-pass validation, reload by mtime poll (2 s) and `SIGHUP` | RQ-02 | `load(path)` is the only format-aware function; add a second parser by file extension |
| 3 | Live data | Per-source `mode = "native" \| "feed"`. v1.0: health, almanac, Đu đỉnh and all calendar arithmetic native; weather, prices, news, holidays read from the public feeds | RQ-03 | Flip `mode` in config; API shapes and templates do not change |
| 4 | Lunar calendar | Today's almanac from QMystic; lunar dates for the month grid computed in qdash (clean room, UTC+7). Never ICU, never in the browser | RQ-03, RQ-10 | Fallback is a month endpoint in QMystic (outside this repository: owner decision) |
| 5 | Sky (if the direction has one) | One server-rendered inline SVG, static, colours from custom properties; no canvas, no blur | RQ-04 | CSS gradients read the same properties; swap one partial |
| 6 | Inline script | One static theme bootstrap, allowed by its SHA-256. No nonce, no nonce field in the view model | RQ-06 (overrides RQ-01) | Nonce variant is tested (`csp-check.cjs`); switch `qplat-web`, send HTML `no-store` |
| 7 | CSP sources | `frame-src`, `img-src` and `form-action` origins are derived from the validated config once per load; the sample config gives the header in § 8 | RQ-06, refined | Hard-code the list in `qplat-web` |
| 8 | Trusted Types | Enforced from R0; one policy, `qdash-sw` | RQ-06 | Remove two directives from the header; no code change |
| 9 | Service health | Background checks every 60 s into memory; requests never start a check; states up / slow / down / unknown | RQ-08 | All numbers are config; the checker is one module behind one read interface |
| 10 | i18n | `fluent-bundle` 0.16 behind one facade; own number and date formatter; `/` vi, `/en/` en | RQ-10 | Facade over a JSON map; templates unchanged |
| 11 | Routing | qdash answers a closed list of its own paths and proxies nothing | RQ-12 | Add a `qdash-proxy` crate behind a config block, off by default |
| 12 | Font | One variable WOFF2 (400–700, Vietnamese + Latin-1, generated `tnum`), 26,608 B, metric-adjusted fallbacks | RQ-13 | One file and one CSS variable; two hinted static files still fit the budget |
| 13 | HTML caching | `Cache-Control: no-cache`, rendered per request, compressed on the fly | this file | Add a short `max-age` once ages are proven correct from a cached page (RQ-09) |
| 14 | Assets | Per-file content hash in the name, references rewritten by `xtask`, brotli and gzip made at build time, embedded in the binary | 05, 03 Lesson 7 | One hashed directory `/assets/<digest>/…` with untouched relative imports |
| 15 | Workspace | The four crates of 05 plus `qplat-astro` (pure calendar and sun arithmetic, no dependencies) | this file | Fold it into `qdash-data` |

### 1.1 Conflicts between the answers, resolved here

1. **Nonce or hash.** RQ-01 shows `nonce="{{ page.nonce }}"` as a template field; RQ-06 decides hashes and no nonce. **Hash wins.** Nothing inline depends on the request: the bootstrap reads its per-request inputs from `data-*` attributes on `<html>` (§ 3.3), so its bytes never change and one header value serves every response. A nonce would make every header and every page different, thread a secret through each partial, and rule out the service-worker shell of R2 (a stored page would carry a spent nonce). RQ-01 only showed that a nonce field is possible; the view model has none.
2. **Does qdash compute lunar dates?** RQ-10 says never, RQ-03 says yes for the month grid. **Both hold once narrowed:** RQ-10's finding is about general libraries (ICU puts Tết Đinh Mùi on 7/2/2027; the Vietnamese calendar has 6/2/2027), so qdash never uses ICU or `Intl` calendars, and the browser computes nothing. The server computes the grid with its own function (§ 4.5); for today, QMystic's value wins.
3. **Windy frame host.** RQ-06 allowed `https://www.windy.com` from the first draft of the contract. The contract completed from the live page (B3) frames `https://embed.windy.com/embed2.html?…` and only links to `www.windy.com`. `frame-src` therefore names `https://embed.windy.com` (RQ-06 Risk 1 foresaw this; it is the same Windy iframe, not a new exception). Decision 7 removes this class of drift.
4. **Config keys.** RQ-02's sample uses `href` and a per-card `health = {…}`; RQ-08's uses `link` and `check:` in YAML; RQ-03 writes `source: native`. One vocabulary in § 5: `href`, `check` per card, top-level `health` for defaults, `mode` per source.
5. **Where the bootstrap hash is computed.** RQ-06 has `xtask` compute it. Simpler and drift-free: the binary hashes, once at start, the same embedded constant the template prints. The test of RQ-06 D1 stays.
6. **Language memory.** RQ-12 lists a `qdash:lang` storage key. The server must know the choice before it renders, so language is the one cookie (§ 3.1); theme, effects and the rest stay in `localStorage` (RQ-06 rejected a theme cookie); the place for a reload is in `sessionStorage` (`qdash:at`, 1.10.1).

## 2. Crates and folders

```text
Cargo.toml  rust-toolchain.toml  deny.toml
crates/
  qdash/         binary: CLI, state, routes, view models (Askama derives), build.rs that embeds dist/
  qdash-config/  model, loader, validation, reload
  qdash-data/    jobs, cache, health checker, source adapters, disk copy
  qplat-web/     shared: security headers, asset serving, i18n facade, formatters, health/version routes, client IP
  qplat-astro/   shared: lunar conversion, can chi of the year, sun times, moon phase; no I/O, no dependencies
web/
  templates/     base.html, index.html, 404.html, components/*.html (one file per component)
  css/           tokens.css (both themes), base, one file per component; order.txt lists the concatenation order
  js/            boot.js, main.js, registry.js, core/*.js, features/*.js (§ 7)
  icons/  fonts/  static/   (favicon, apple-touch icon, manifest, Open Graph image)
locales/vi/*.ftl  locales/en/*.ftl
config/example/qdash.toml
xtask/           assets, budget, fonts, lint, loadtest, ci
tests/browser/   Playwright specs (Node, development only)    tests/fixtures/   synthetic upstream payloads
.github/workflows/ci.yml, release.yml    .github/dependabot.yml
```

Dependency direction: `qdash` → all; `qdash-data` → `qdash-config`, `qplat-astro`; `qplat-web` and `qplat-astro` depend on no `qdash-*` crate, so other QHome apps can use them. Every crate: `#![forbid(unsafe_code)]`, edition 2024.

| Crate | Responsibility | Public interface (sketch) |
|---|---|---|
| `qdash-config` | TOML → typed config; every problem reported at once with file, line, caret (RQ-02) | `load(path) -> Result<Loaded, Vec<Problem>>` (`Loaded` = `Config` + warnings); `Text { vi, en }` with a hand-written visitor; `Lang { Vi, En }`; `Reloader::spawn(path, on_good)`. No `untagged`, no `flatten`, `deny_unknown_fields` everywhere |
| `qdash-data` | Owns every background task and all cached values | `Hub::start(cfg, clock, data_dir) -> Hub`; `hub.status()`, `hub.today()`, `hub.markets()`, `hub.news()`, `hub.month(y, m)` return plain, language-free views; `hub.apply(&Config)` on reload; `trait Source` and `trait Clock` (§ 4) |
| `qplat-web` | Things any QHome web app needs | `security::layer(Policy)`; `assets::Assets` (`url("css/app.css")` → hashed path, a service that picks br / gzip); `i18n::I18n::new(&[(tag, ftl)], fallback)` with `t`, `t_args`, `attr`; `fmt` (numbers, money, dates per language); `ops::router(BuildInfo)` for `/healthz` and `/version`; `ClientIp` extractor; `csp_report` handler |
| `qplat-astro` | Pure functions, table-tested | `lunar_from_solar(date, utc_offset) -> LunarDate`; `month_grid(y, m, utc_offset)`; `year_stem_branch(lunar_year)`; `sun_times(date, lat, lon, utc_offset)`; `moon_phase(instant)` |
| `qdash` | Wiring only | `qdash serve [--config]`, `qdash check-config <path>`, `qdash --version`; handlers build a view model from `Hub` views + `I18n` + `Config` and return `Html(template.render()?)` |
| `xtask` | Build and gate helpers, never linked into the server | `cargo xtask assets \| budget \| fonts [--check] \| lint \| loadtest \| ci` |

Rules that keep the layers honest: data views carry numbers, enums and timestamps, never wording; wording comes from Fluent (UI chrome) or from config (`Text` for what the operator owns: card names, subtitles, about texts). Templates only print ready values (RQ-01 rule 3). Crate choices not fixed by an RQ (HTTP client and TLS stack, time, logging, XML) are R0's to make under 10-TEAM § 7; § 11 lists what to check first.

## 3. Request flow and rendering

One Tokio runtime (2 worker threads, to be confirmed by the RSS test), Axum, HTTP/1.1 only (TLS and HTTP/2 end at the proxy). A request never waits on an upstream: handlers read `Hub` and render.

### 3.1 Routes (the closed list of RQ-12)

| Path | Answer | `Cache-Control` | Notes |
|---|---|---|---|
| `GET /` | HTML, Vietnamese | `no-cache` | If cookie `qdash_lang=en`: `302 /en/` with `private, no-store`. `Vary: Cookie` on this path only |
| `GET /en/` | HTML, English | `no-cache` | `/en` → `308 /en/`. Never redirects by cookie |
| `GET /api/status` | JSON, RQ-08 | `no-store` | language-free |
| `GET /api/today`, `/api/markets`, `/api/news` | JSON, § 4.3 | `no-store` | `?lang=vi\|en` (default `vi`) adds ready-to-print text |
| `GET /api/sources` | JSON: `ok`, `disk_ok`, and per source its state, age and failures | `no-store` | for a monitor; no value and no address ([HOST.md](../ops/HOST.md)) |
| `GET /api/calendar/{yyyy-mm}` | JSON month grid | `public, max-age=3600` | years 1900–2100, else 404; new in this document (RQ-03 asked for "a small JSON endpoint") |
| `POST /api/csp-report` | 204 | `no-store` | 16 KB limit, rate-limited per client, one log line per distinct (directive, origin) (RQ-06 D7) |
| `/auth/login`, `/auth/callback`, `POST /auth/logout`, `/auth/qid.js`, `GET /api/me` | sign-in, from `vendor/qid-client` | `no-store`; `/auth/qid.js`: 1 h | only while `[account] enabled = true` and the environment is complete, else 404 (1.9.0) |
| `GET`, `PUT`, `DELETE /api/pet`, `GET /api/pet/export` | JSON: the signed-in visitor's con giáp, the pet's name, the drawing's address | `no-store` | session checked on the server, writes from this origin only, 1 KB body; 401 without a session; same condition as above |
| `GET /healthz` | `200 ok` once config is valid and the listener is up | `no-store` | independent of every upstream |
| `GET /version` | JSON: name, version, commit, config load time | `no-store` | |
| `GET /assets/*` | embedded file | `public, max-age=31536000, immutable` | hashed names only; unknown name → 404 |
| `GET /favicon.ico`, `/apple-touch-icon.png`, `/manifest.webmanifest`, `/og.png`, `/icon-192.png`, `/icon-512.png`, `/icon-maskable-512.png` | embedded file | `public, max-age=86400` | fixed names that clients ask for by convention; the three icons are the web app manifest's (R2-06) |
| `GET /sw.js` | service worker (R2-06, RQ-09), built by `cargo xtask assets` from `web/sw.js` | `no-cache` | own CSP (§ 8) for a script answer at this path; `[pwa] enabled = false` answers a worker that removes itself |
| `GET /robots.txt` | text | `public, max-age=3600` | built in: `User-agent: *`, `Disallow: /api/`; `robots_txt` in config replaces it |
| a prefix in `reserved_prefixes` (none by default) | plain 404 | `no-store` | for a path that a proxy in front serves; never cacheable |
| anything else | the designed 404 page, English under `/en/`, else Vietnamese | `no-store` | same headers as a page |

`HEAD` follows `GET`; other methods get 405. Query strings on pages are ignored and never echoed. A new top-level path needs a line in this table; new features go under `/api/` or `/assets/`.

Language: the URL is the truth. The switch is a plain link; its feature module writes `qdash_lang` (`Path=/; Max-Age=31536000; SameSite=Lax; Secure`) before navigating. Without script no cookie is ever set and the links still work. `hreflang` `vi`, `en` and `x-default` links are built from `public_origin` in config, never from the `Host` header.

### 3.2 Assets, hashing, compression

- `cargo xtask assets` reads `web/`, writes `dist/`: CSS concatenated in `order.txt` order into one file; JS modules kept as files; each file named `<stem>.<hash>.<ext>` (first 16 hex digits of SHA-256). References are rewritten leaf-first: `url("…")` in CSS and `from "./x.js"` / `import("./x.js")` in JS, each in one linted form (double quotes, relative path, one per line) so a small scanner is enough and no bundler is needed. Output also holds `manifest.json` (logical → hashed name, sizes raw / br / gzip) and `.br` (quality 11) and `.gz` copies of text files.
- `crates/qdash/build.rs` turns `dist/manifest.json` into a static table with `include_bytes!`. Release builds fail without `dist/`. A debug build without it runs in **disk mode**: files from `web/` under their plain names with `no-store`, so CSS and JS edits need no rebuild (RQ-01).
- Templates name assets only through `assets.url("…")`; the entry page adds `<link rel="modulepreload">` for every boot-time module and `<link rel="preload" as="font" crossorigin>` for the font.
- Pages and JSON are compressed per request (brotli quality 5 or gzip, by `Accept-Encoding`, `Vary: Accept-Encoding`). A page renders in microseconds (RQ-01, VERIFIED on the prototype), so there is no rendered-page cache; add one only if the load test asks for it.
- Why `no-cache` for HTML and not a short `max-age`: the page carries ages that the browser continues from the moment the response arrives (RQ-08). A copy replayed from a cache would show wrong ages as fresh.

### 3.3 Theme without a flash, under the hash policy

1. The server renders `<html lang data-theme data-theme-auto data-sunrise data-sunset data-sky data-now>`: its own answer for "Auto" at render time (sun times for the configured place, computed by `qplat-astro`, the feed's values when fresh), the two sun instants as epoch seconds, and the server time. With script off the page is already right for Auto. `data-sky` is the time slot for any direction: a direction with a sky draws it as inline SVG in one partial, geometry in SVG attributes (RQ-04); the others may only tint by it. The `theme` feature corrects `data-theme` and `data-sky` when the slot changes on an open or cached page.
2. The first element after `<meta charset>` is the inline bootstrap, printed from the embedded constant `web/js/boot.js` (a newtype that is the single non-template entry on the `|safe` allow list). It is the same bytes on every page and for every visitor. Inside one `try`: read `qdash:theme`, `qdash:effects`; resolve Auto from `data-sunrise` / `data-sunset` against the clock, falling back to `prefers-color-scheme` when they are missing (STATUS assumption A); set `data-theme`, the initial `data-motion` (§ 7) and `data-entrance` (on every load since 20/12/2026 21:23 VN) on `<html>`. Before that try, it sets `data-first-frame` and removes it in the task after the first frame (`requestAnimationFrame`, then `setTimeout`): while it is set, `pages.css` holds pages 2–4 at `content-visibility: hidden`, so the first frame lays out the overview alone (R2-01c, phone LCP). No request data is ever templated into it. It also sets `data-landing`, which keeps the scroll snap off while the document arrives, and drops it once the document is whole (1.10.1: a reload stays on its page). On a reload it also puts the page back at the place that `features/jump.js` kept in `sessionStorage` (`qdash:at`, 1.10.1).
3. CSS keys both themes on `[data-theme]` only (Auto is not the system setting, so no `prefers-color-scheme` rules). The stylesheet link comes after the bootstrap; the first paint already has the final theme.
4. At start the binary computes `sha256(boot.js)` and builds the header. A unit test renders `/`, `/en/` and the 404 page and compares the bytes between the script tags with the header's hash (RQ-06 D1). `xtask lint` rejects `</script` and `<!--` in `boot.js`.

## 4. Data layer

### 4.1 Jobs and cache

- `Hub` owns one task per source plus the health scheduler. All share one HTTP client (RQ-03: 10 s total timeout, no redirects, 1 MiB body cap, TLS verified, `User-Agent: qdash/<version>`, URLs from config only) and one `Clock` (monotonic for intervals and ages, wall clock for display, fixed UTC offset from config; no time-zone database).
- Each source holds one slot: last good value, its own timestamp from inside the payload, last attempt, last error kind. Readers take a cheap snapshot; state is derived at read time, so a dead job ages correctly.
- Every accepted value is written to `<data_dir>/cache/<source>.json` (temporary file, then rename) and loaded at start, so a restart does not blank the page. Health is never written to disk (RQ-08). An unwritable data directory is logged once and the process continues in memory.
- No request starts an upstream call. "Làm mới dữ liệu" and "Thử lại" re-read `/api/*` (RQ-03, RQ-08).
- Each source implements one trait: `trait Source { type Value; fn id(&self) -> &'static str; fn policy(&self) -> Policy; async fn fetch(&self, cx: &FetchCx) -> Result<Fetched<Self::Value>, FetchError>; }`, where `Policy` holds refresh, stale-after, expire-after and retry steps and `Fetched` is the value with its `as_of`. A `feed` adapter and a `native` adapter of the same source return the same `Value`; `mode` only selects which one is constructed.

### 4.2 One state model for every source

| State | Meaning | Page shows (mockup `state`) |
|---|---|---|
| `pending` | no value yet and the first attempt has not finished | placeholder of the final size (`loading`) |
| `fresh` | value age ≤ `stale_after` | value (`ok`) |
| `stale` | age > `stale_after` | value + "cũ · N" badge (`stale`) |
| `expired` | age > `expire_after`: value withheld | "Chưa có dữ liệu …", source link, "Thử lại" (`error`) |
| `empty` | attempts made, never a valid value; or a valid, legitimately empty list | designed empty state with links (`empty`) |

- Age is always `now − as_of`, where `as_of` is the payload's own time (`generatedAt`, `fetchedAt`, `updatedAt`), never the fetch time. A timestamp more than 5 minutes in the future, a missing field, an out-of-range number, or a "fresh but empty" news list is a failed update: keep the previous value (RQ-03).
- A failed attempt changes no state by itself; it sets `error` (`timeout`, `connect`, `http`, `parse`, `invalid`) and the retry steps 1, 2, 5, then 10 minutes. Public answers never contain an upstream URL or error text (the operator may point a source at a private address).
- `offline` is a browser-only state: when `/api/*` cannot be reached, the page shows the banner and keeps ageing what it has; a value past its own `stale_after` gets the badge.
- Health uses RQ-08's own four states with the same rule: old data is never shown as live (`unknown` after 150 s).

Sources in v1.0 (numbers from RQ-03 and RQ-08; all overridable in config). Windy (B3) and the ticker (B4) are not in the table: they stay iframes with a sized placeholder, a link and "Thử lại", and have no server state.

| Source | Contract | Mode | Refresh | Stale after | Expired after | In |
|---|---|---|---|---|---|---|
| `health` | C1–C9, A10 | native | 60 s | 150 s → `unknown` | — | `/api/status` |
| `almanac` | B1, B1b | native (QMystic) | start, 00:00:05, hourly with ETag | when `date` ≠ today (UTC+7) | same moment | `/api/today` |
| `calendar` | B1a | computed | — | — | — | `/api/today`, `/api/calendar/…` |
| `holidays` | B1 | feed (ICS) | 24 h | never by age | — | `/api/today` |
| `weather`, `air` | B2, B2a, B3a | feed | 10 min | 60 min, air 90 min | 6 h | `/api/today` |
| `usd`, `gold` | B8 | feed (one file) | 10 min | 6 h | 72 h | `/api/markets` |
| `fuel` | B8 | feed (same file) | 10 min | 8 days | 30 days | `/api/markets` |
| `dudinh` | B7 | native (Atom), feed as fallback | 30 min | 90 min | never (last video stays) | `/api/markets` |
| `news` | D1, D2 | feed | 10 min | 90 min | 24 h | `/api/news` |

### 4.3 JSON shapes

`/api/status` is exactly RQ-08's. The other three share one envelope per source. Values are samples. R1 changes these shapes (R1-PAYLOADS § 9): see R1-PLAN § 9 "Seams", which wins where the two differ.

```jsonc
// envelope, used for every source below
{ "state": "stale", "as_of": "2026-12-17T05:40:00Z", "age_s": 5112, "checked_at": "2026-12-17T07:05:02Z",
  "stale_after_s": 3600, "expire_after_s": 21600, "error": "timeout",          // "error" only after a failed attempt
  "source": { "name": "Open-Meteo.com", "url": "https://open-meteo.com/" },   // attribution shown next to the data
  "value": { }, "text": { } }                                                  // "text" only with ?lang=
// GET /api/today
{ "schema": 1, "generated_at": "2026-12-17T07:05:12Z", "date": "2026-12-17", "utc_offset": "+07:00",
  "lunar":   { "day": 9, "month": 11, "leap": false, "year_name": "Bính Ngọ", "from": "computed" },
  "sun":     { "sunrise": "2026-12-16T23:04:00Z", "sunset": "2026-12-17T10:34:00Z", "sky": "day", "theme_auto": "light" },
  "almanac": { /* envelope */ "value": { "quality": "hoang-dao", "can_chi": { "day": "…", "month": "…", "year": "Bính Ngọ" },
               "solar_term": "dai-tuyet", "good_for": ["…"], "avoid": ["…"], "truc": "…", "directions": { }, "element": "…", "tomorrow": { "quality": "hac-dao" } } },
  "weather": { /* envelope */ "value": { "now": { "temp_c": 31, "feels_c": 35, "humidity": 62, "wind_kmh": 9, "sky": "cloudy" },
               "rain": { "next_6h": "unlikely", "hourly": [{ "t": "2026-12-17T08:00:00Z", "pct": 10, "mm": 0 }] },
               "days": [{ "date": "2026-12-17", "high_c": 33, "low_c": 24, "rain_pct": 20 }], "moon": { "phase": "first-quarter" }, "season": "dry" } },
  "air":      { /* envelope */ "value": { "aqi": 74, "category": "moderate", "uv": 7 } },
  "holidays": { /* envelope */ "value": { "upcoming": [{ "id": "tet", "date": "2027-02-06", "days_left": 51, "name": { "vi": "…", "en": "…" } }] } } }
// GET /api/markets
{ "schema": 1, "generated_at": "…",
  "usd":    { /* envelope */ "value": { "buy": 25880, "sell": 26290, "change": 30, "change_from": "day-open", "quoted_at": "…" } },
  "gold":   { /* envelope */ "value": { "buy": 131500000, "sell": 135500000, "change": 0, "change_from": "day-open", "per": "luong" } },
  "fuel":   { /* envelope */ "value": { "price": 20340, "change": -690, "changed_on": "2026-12-17", "per": "litre" } },
  "dudinh": { /* envelope */ "value": { "video_id": "…", "title": "…", "url": "https://www.youtube.com/watch?v=…", "published_at": "…", "age_class": "h24" } } }
// GET /api/news          items: 15 + 15, text only, http(s) links only, Vietnamese in both languages (lang="vi")
{ "schema": 1, "generated_at": "…",
  "domestic": { /* envelope */ "value": { "items": [{ "title": "…", "url": "https://…", "source": "VnExpress", "published_at": "…" }] } },
  "world":    { /* envelope */ "value": { "items": [] } } }
// GET /api/calendar/2027-02
{ "schema": 1, "month": "2027-02",                       // no "today" here: the answer is cacheable
  "days": [{ "date": "2027-02-06", "lunar_day": 1, "lunar_month": 1, "leap": false, "holiday": "tet" }] }
```

Rules: times are UTC, RFC 3339; money is whole đồng; `schema` rises on a breaking change; enum values are stable English keys (the wording is in Fluent). With `?lang=` the server adds `text` (for example `"sell": "26.290 ₫"`), so scripts never compose sentences or format money; they only continue ages with `Intl.RelativeTimeFormat` (RQ-10 decision 6). The first HTML holds the same facts as `data-*` attributes on the elements, not a second copy in a JSON island; the island (`<script type="application/json">`, `<` escaped as `\u003c`) carries only the `js-` strings and refresh settings.

### 4.4 The feed / native switch

`[sources] <id> = { mode = "feed" | "native", url = "…" }`. Validation rejects a mode that the build does not implement for that source (v1.0: `weather`, `usd`, `gold`, `fuel`, `news`, `holidays` are feed-only; `almanac` is native-only; `dudinh` has both). A feed file is `globalThis.__NAME__=<JSON>;`: strip the exact prefix and the final `;`, parse JSON, never evaluate (RQ-03). A query value that changes every 10 minutes defeats edge caches. Order for leaving the feed jobs later: weather, news, prices last.

### 4.5 Lunar calendar plan

- **Today's almanac** (can chi of day and month, auspicious or not, activities, directions) is QMystic's, accepted only with `ok: true`, the known schema and `date` = today at UTC+7. Yesterday's is never shown as today's.
- **Dates** (month grid B1a, today's lunar date when QMystic is down, the Tết countdown, seasonal windows) come from `qplat-astro`, written from the published rules, in our own words: days are counted at UTC+7; a lunar month begins on the day that contains the new moon; the month that contains the winter solstice is month 11; when 13 months fall between two month-11s, the first month without a principal solar term is the leap month. New moon and solar longitude come from standard astronomical series (Meeus, *Astronomical Algorithms*).
- **Clean room.** The best-known reference implementation is not under a licence compatible with Apache-2.0 (RQ-03, INFERRED): its code is not opened. The PR records the method description and formula sources it used.
- **Checks, all three required:** (1) a table test against the lunar holidays of the owner's public ICS for 2025–2035; (2) recorded QMystic days as fixtures; (3) at run time, a daily comparison with QMystic that logs any mismatch (QMystic wins for today). Mandatory vectors: **1 Giêng Đinh Mùi = 6/2/2027** (RQ-10: ICU says 7/2; the new moon is close to midnight at UTC+8, about an hour earlier at UTC+7, INFERRED), and years in which the Vietnamese and Chinese calendars differ (1985 and 2030 are the commonly cited ones; INFERRED from memory, confirm against published calendars before use).
- **If the checks cannot be made to pass:** the fallback is a month endpoint in QMystic, outside this repository; that is the only point where the owner is asked (§ 11).
- English wording, can chi glosses and the 24 solar-term keys follow RQ-10; names stay Vietnamese with their marks.

## 5. Config model

```toml
# config/example/qdash.toml (public URLs only)
listen = "127.0.0.1:8080"               # QDASH_LISTEN overrides
public_origin = "https://qhome.cloud"
default_lang = "vi"
utc_offset = "+07:00"
data_dir = "/var/lib/qdash"
trusted_proxies = ["127.0.0.1"]
reserved_prefixes = ["/khk", "/luat", "/chung-khoan"]
place = { name = { vi = "TP.HCM", en = "Ho Chi Minh City" }, lat = 10.7769, lon = 106.7009 }
health = { interval_s = 60, timeout_ms = 5000, slow_ms = 1000 }   # RQ-08 defaults; a card may override in `check`

[sources]
almanac = { mode = "native", url = "https://qhome.cloud/khk/api/lich-ngay" }
weather = { mode = "feed", url = "https://feeds.qhome.cloud/qhome-weather.js" }

[[groups]]
id = "apps"
title = { vi = "Ứng dụng", en = "Apps" }

[[groups.cards]]
id = "passwords"
kind = "app"
name = { vi = "Mật khẩu", en = "Passwords" }
subtitle = { vi = "Vaultwarden: két mật khẩu", en = "Vaultwarden: password vault" }
href = "https://luupass.qhome.cloud"    # no `check`: the link itself is checked
icon = "vaultwarden"                    # an icon embedded in the binary

[[groups.cards]]
id = "astrology"
kind = "app"
name = { vi = "Tử Vi", en = "Astrology" }
subtitle = { vi = "QMystic: lá số, chọn ngày", en = "QMystic: charts, choosing days" }
href = "https://qhome.cloud/khk/"
icon = "https://qhome.cloud/khk/yinyang.svg"   # remote icon: its origin joins img-src (§ 8)
check = { url = "https://qhome.cloud/khk/api/health", expect = [200] }

[[groups.cards]]
id = "rain-map"
kind = "embed"
title = { vi = "Dự báo mưa TP.HCM", en = "Rain forecast, Ho Chi Minh City" }
src = "https://embed.windy.com/embed2.html?lat=10.7769&lon=106.7009&zoom=8&level=surface&overlay=rain&product=ecmwf&metricWind=km%2Fh&metricTemp=%C2%B0C"
href = "https://www.windy.com/10.7769/106.7009"
```

- Card kinds: `app` (link + health), `link` (AI, brokers), `embed` (sandboxed iframe), `widget` (a built-in: `today`, `calendar`, `weather`, `rain`, `prices`, `dudinh`, `news-domestic`, `news-world`). A `[site]` table holds the search engine, footer and donate images.
- **Validation** (RQ-02): pass 1 `toml::from_str` (syntax, types, unknown and missing keys, with the source snippet); pass 2 over `Spanned` fields, all problems in one run: unique ids, `https://` only, timeout < interval, non-empty `vi`, known source ids and modes, known embedded icons, valid listen address, no own route under a reserved prefix, and **an `embed` whose origin equals `public_origin` is an error** (same-origin frame with `allow-scripts allow-same-origin`, RQ-06 Risk 2). A missing `en` is a warning; CI fails if the example has any warning.
- **Start**: an invalid file prints every problem and exits with code 2. `qdash check-config <path>` runs both passes for the operator.
- **Reload**: mtime poll every 2 s, or `SIGHUP`. A good file swaps the config atomically; `Hub::apply` keeps the state of unchanged ids and restarts only changed jobs; the security header is rebuilt. A bad file is logged in full and the last good config stays; `/healthz` stays 200; `/version` shows the active config's load time. A changed `listen` is logged as "needs restart".

## 6. i18n and fonts

**Fluent** (RQ-10). `locales/<lang>/*.ftl` are embedded by `qdash` and handed to `qplat_web::i18n::I18n`: one concurrent bundle per language, `set_use_isolating(false)`, `add_builtins()`, and our formatter through `set_formatter` (vi `1.234,5 ₫`, en `1,234.5 VND`). A missing key renders `⟦key⟧`, logs once and falls back to `vi`. Rust passes numbers and enum keys; order and endings live in the `.ftl` files. Keys are string literals, so they can be scanned.

Tests, all in `cargo test`: (1) `vi_and_en_have_the_same_keys` over ids, `id.attribute` and terms, where junk or a duplicate id also fails; (2) `every_message_formats_in_both_languages` with one table of the variables code may pass, failing on any Fluent error or empty result; (3) every key used in `web/templates/` and in Rust exists in `vi`, and unused keys are reported; (4) no output contains U+2068 or U+2069, and both pages render every card name of the example config in both languages.

**Font** (RQ-13). `cargo xtask fonts` runs the pinned fontTools script: fetch the upstream variable font by commit, check its SHA-256, subset (314 code points), limit the axis to 400–700, add the generated `tnum`, write WOFF2 with `SOURCE_DATE_EPOCH` fixed. `cargo xtask fonts --check` rebuilds and compares the hash with the committed file (the build is byte-reproducible, VERIFIED in RQ-13); CI runs it when `web/fonts/**` or the script changes. Committed: `web/fonts/<name>.woff2`, `web/fonts/OFL.txt`, `web/fonts/README.md` (upstream commit and hash, what was changed). CSS: the `@font-face` block and the four fallback faces of RQ-13, `font-display: swap`, never `local("Be Vietnam Pro")`; `.tnum` on every price, time and counter; explicit unitless line heights; symbols as SVG, not text. `NOTICE` gains:

```text
- Be Vietnam Pro (web/fonts/): Copyright 2021 The Be Vietnam Pro Project Authors, SIL Open Font
  License 1.1 (web/fonts/OFL.txt). Modified: subset, weight axis limited to 400–700, tabular figures added.
```

The release archive carries `LICENSE`, `NOTICE` and `OFL.txt` beside the binary, because the font travels inside it.

## 7. Front-end module system

- `web/js/registry.js` is the single list. One entry per line: `{ id: "theme", when: "boot", load: () => import("./features/theme.js") }`. `when` is `boot`, `idle`, `visible` or `interaction`, so heavy features (command palette) stay out of the first-load budget.
- A feature is one file, `features/<id>.js`, exporting `init(ctx)` (may return `dispose`). It finds its markup by `data-qd="<id>"`, never by class name. `main.js` runs each `init` in its own `try`: one broken feature cannot stop the others (03 Lesson 3), and its id is recorded in `<html data-qd-failed>`.
- Shared code lives in `core/`: `motion.js`, `store.js` (prefixed `qdash:*` keys, never clears storage wholesale), `api.js` (the only code that calls `/api/*`: one scheduler, paused when the tab is hidden or idle, ages continued from the response time), `dom.js` (`<template>` cloning and `textContent`).
- **Tests** (`cargo xtask lint`, in CI): the ids in `registry.js` equal the files in `features/`; every `data-qd` in the templates is a registered id and every registered id has markup or is marked `headless`; no import reaches a file that does not exist. A Playwright test asserts every `boot` feature initialised, `data-qd-failed` is empty and the console has no error, on `/` and `/en/`.
- **One motion state.** `<html data-motion="full | reduced | off">` comes from three inputs: the effects switch (`qdash:effects`), idle mode, and `prefers-reduced-motion`. The bootstrap writes its first value (no decorative frame before the modules load); after that only `core/motion.js` writes it, and a test checks that both apply the same rule. `off` if effects are off or the page is idle; else `reduced` if the system asks; else `full`. CSS allows decorative animation only under `[data-motion="full"]`, fades under `reduced`, nothing under `off`. Scripts ask `motion.allows("decorative")` and subscribe to changes; no module reads the three inputs itself.
- **Trusted Types.** No `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write`, `DOMParser`, string timers, `eval`; `xtask lint` greps for them and the CSP test makes a miss loud. The only policy is `qdash-sw`, created inside the service-worker feature (R2), feature-detected as in RQ-06 D6.
- No inline `style` or `on…` attributes in templates (lint); run-time values go through `el.style.setProperty`, per-request geometry through SVG or `data-*` attributes.

## 8. Security headers and iframes

Every HTML response (pages, 404, errors). `<BOOT>` is computed at start (§ 3.3). This is the value the sample config produces; it is RQ-06 D2 with one change, the Windy host (§ 1.1 point 3):

```http
Content-Security-Policy: default-src 'none'; script-src 'self' 'sha256-<BOOT>'; style-src 'self'; img-src 'self' https://qhome.cloud https://r2.qhome.cloud; font-src 'self'; connect-src 'self'; frame-src https://embed.windy.com https://feeds.qhome.cloud; worker-src 'self'; manifest-src 'self'; form-action 'self' https://www.google.com; base-uri 'none'; frame-ancestors 'none'; require-trusted-types-for 'script'; trusted-types qdash-sw; report-uri /api/csp-report; report-to csp
Reporting-Endpoints: csp="/api/csp-report"
X-Content-Type-Options: nosniff
Referrer-Policy: strict-origin-when-cross-origin
X-Frame-Options: DENY
Cross-Origin-Opener-Policy: same-origin
Cross-Origin-Resource-Policy: same-site
Permissions-Policy: accelerometer=(), autoplay=(), camera=(), display-capture=(), encrypted-media=(), geolocation=(), gyroscope=(), hid=(), idle-detection=(), magnetometer=(), microphone=(), midi=(), payment=(), publickey-credentials-get=(), screen-wake-lock=(), serial=(), usb=(), xr-spatial-tracking=()

# /sw.js
Content-Security-Policy: default-src 'none'; connect-src 'self'; frame-ancestors 'none'
# /api/*, assets and everything that is not a page
Content-Security-Policy: default-src 'none'; frame-ancestors 'none'
X-Content-Type-Options: nosniff
```

- Derived parts: `frame-src` = origins of `embed` cards; `img-src` = `'self'` + origins of configured remote images and icons; `form-action` = `'self'` + the search engine's origin. A golden test pins the string above for `config/example/`; the effective header is logged at start and after a reload.
- Not sent: `Cross-Origin-Embedder-Policy` (would block both frames), `upgrade-insecure-requests`, `X-XSS-Protection`. `Strict-Transport-Security` belongs to the TLS proxy.
- 1.1.1 (owner, 21/12/2026 23:52 VN, option A): the ticker frames TradingView's own widget pages directly (`https://www.tradingview-widget.com/embed-widget/mini-symbol-overview/` over `.../tickers/`, `[[embeds]] src` and `below`), so the sample config's `frame-src` reads `https://embed.windy.com https://www.tradingview-widget.com`, without `'self'`. Both frames keep the four tokens below; `allow-same-origin` there is TradingView's own origin, and the referrer policy `strict-origin-when-cross-origin` lets it see the page as the frame's ancestor. qdash sets the widget's `colorTheme` and `locale` in the address and reloads the frames on a theme change. 1.1.0 had served its own `/embed/tv` page without `allow-same-origin`: its opaque origin made TradingView refuse the quotes socket (403, ancestor-origin=null), so that page and its policy are gone and `check-config` names the new value. The rest of this section is the R0 record.
- Both iframes: `sandbox="allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox"`, a `title`, `loading="lazy"` for the map, no `allow` attribute. Never `allow-top-navigation`, `allow-forms`, `allow-modals`, `allow-downloads`. The ticker page stays on `feeds.qhome.cloud`; validation enforces that no frame shares the page's origin. Behaviour of the real frames under this sandbox is INFERRED (RQ-06): test both from a browser with internet access in R1.
- Cookies: only `qdash_lang`. No tracking, no third-party script.

## 9. Testing and CI for R0

`ci.yml` on every PR and on `main`. `cargo xtask ci` runs the same steps locally.

| Job | Steps | Gate |
|---|---|---|
| rust | `cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace` | includes: config traps and example without warnings, Fluent parity (§ 6), bootstrap hash, CSP golden string, JSON-island escaping (`</script>` headline), rendered pages parse as valid HTML in both languages, source state transitions with a fake clock, health hysteresis, lunar vectors |
| lint | `cargo xtask lint`; `cargo deny check` | template lint (`style=`, `on…=`, `\|safe` allow list), registry parity, Trusted Types sinks; licence allow list of 10-TEAM § 7 plus Unicode-3.0, advisories |
| build + budgets | `cargo xtask assets`; release build for `x86_64-unknown-linux-musl`; `cargo xtask budget`; `cargo xtask loadtest` | 06-BUDGETS sizes from `dist/manifest.json` and from `/` and `/en/` as served: first-load JS ≤ 60 KB, CSS ≤ 40 KB, fonts ≤ 2 files and 80 KB, HTML ≤ 60 KB; RSS ≤ 40 MB steady and ≤ 80 MB peak from `/proc/<pid>/status` (`VmRSS`, `VmHWM`) after warm-up and after the load; p95 < 20 ms for `/` with a warm cache |
| browser | Playwright, pinned Chromium, binary built with the `test-hooks` feature, a local mock upstream | below |

Browser tests (390 and 1440 px, light and dark, `/` and `/en/`):

- axe: 0 serious or critical; a keyboard path through every action. Run in a context that bypasses CSP, because axe injects script (RQ-06 Risk 5).
- CSP: a second context that does **not** bypass it; any `securitypolicyviolation` event or console error fails.
- `document.getAnimations().length === 0` after 3 s without input.
- Glass count: elements whose computed `backdrop-filter` is not `none` and that intersect the viewport, at top, middle and bottom scroll positions and with the palette open: ≤ 3.
- Contrast: the `q-design:web` contrast gate on the token pairs plus a rendered check (the idea of `docs/mockups/tools/contrast-render.mjs`): text ≥ 4.5:1, large text and UI ≥ 3:1, both themes.
- States: one data card in `pending`, `stale`, `expired`, `empty` and offline, driven by the mock upstream and the fake clock; screenshots stored for the report.
- Theme: no frame with the wrong theme on load for each stored preference; LCP, CLS and INP as RQ-07 decides.

`test-hooks` is a cargo feature (fixed clock, fixture directory) that the release binary never contains; budgets are always measured on the release binary. Fixtures are synthetic (the repository is public; no recorded headlines).

**Inputs for RQ-07** (answered at the start of R0): Playwright's `deviceScaleFactor` alone rasters at 1×, so pass `--force-device-scale-factor=<n>` (RQ-04, VERIFIED); layer data only comes from the trace category `disabled-by-default-devtools.timeline.layers`, the CDP `LayerTree` domain is silent in the headless shell (VERIFIED); CI Chromium has no GPU (SwiftShader), so the "idle GPU ± 5 %" budget can only be gated structurally in CI (frames drawn at rest, layer count, raster time) and needs a real-GPU run for the R2 report; run-to-run noise was ± 25 % on a shared machine, so gate on medians of 5 and on counters, not on single timings; pin the browser build; decide Lighthouse throttling settings and whether the p95 and RSS gates are stable on hosted runners; `report-to` delivery is unverified until an https preview exists.

**Inputs for RQ-11**: the public key is already in `release/minisign.pub`; the home host may have no access to GitHub, which favours a signature that verifies offline with that key, with an attestation as an extra at most; the dry run must pass with no secret and outside the `release` environment; what is signed (archive, checksum file, `channels/qdash.json` so a channel pointer cannot be replayed); a trusted comment with version and commit; reproducibility inputs (`--locked`, pinned toolchain, `SOURCE_DATE_EPOCH`, the font check); archive contents (§ 6).

## 10. Runtime contract for the home operator

| Item | Contract |
|---|---|
| Config | `/etc/qdash/qdash.toml` (override: `--config` or `QDASH_CONFIG`); test a file with `qdash check-config <path>`; reload with `SIGHUP` or by replacing the file |
| Data | `/var/lib/qdash/` (override: `data_dir`), writable by the service user; holds only last good values (`cache/*.json`); safe to delete while stopped |
| Listen | one address and port, `listen` in config or `QDASH_LISTEN` (the variable wins); plain HTTP/1.1 |
| Health | `GET /healthz` → `200` when ready; it does not depend on any upstream |
| Version | `GET /version` → JSON with version, commit and the active config's load time |
| Logs | stdout, one line per event (journald). Never secrets; qdash has none |
| Process | unprivileged user, no capabilities, `SIGTERM` drains within 5 s; exit code 2 = invalid config at start |
| Memory | budget 40 MB steady, 80 MB peak; a hard limit of 96 MB or more is suggested (PROPOSED; the operator's call) |
| Proxy | TLS ends in front; `X-Forwarded-For` / `-Proto` are honoured only from `trusted_proxies`, and only for logs and rate limits; qdash builds URLs from `public_origin`, never from `Host` |
| Routing | send everything to qdash except the three app prefixes; qdash answers only the paths in § 3.1 and a 404 for the rest. qdash answers `robots.txt` itself; HSTS is its `hsts_max_age_s`, off by default |
| Outbound | only the URLs in config: health targets, the feed files, QMystic, the YouTube Atom feed. A source may be pointed at a private address in the private config |
| Edge cache | hashed assets may be cached for a year; pages and `/api/*` must not be cached by a "cache everything" rule |
| **Cloudflare** | features that inject script into HTML or rewrite it must stay **off** for this host: JavaScript detections, automatic Web Analytics, Rocket Loader, e-mail obfuscation, any HTML minification. The hash policy refuses injected scripts and a rewritten bootstrap. If one is needed, qdash must first switch to the nonce variant |

## 11. Risks and open questions

**For the owner** (10-TEAM § 7; batched in the D0 report, none blocks R0):

1. Theme "Auto": by the sun in Ho Chi Minh City with the system setting as fallback (assumed, as on the live page), or the system setting only.
2. Home operator: the config path, § 10, and the Cloudflare settings above.
3. Lunar fallback: only if `qplat-astro` cannot pass its checks, a month endpoint in QMystic (another repository).
4. QMystic fields: if `lich-ngay` has no numeric lunar fields or keys for English (UNKNOWN, the API is unreachable from the build machine), adding them is a change outside this repository.
5. Icons: files for QMystic, QLaw, the brokers and the QN brand are on `qhome.cloud`. Either the owner adds them to this repository (with the right to publish them under it), or the cards load them by URL (`img-src` already allows the origin).
6. Open-Meteo's free tier is for non-commercial use; the footer has a donation QR. Assumed fine (RQ-03); the owner may read it otherwise.
7. After CI is green on `main`: turn on the ruleset requiring the CI checks, if a session cannot.
8. Optional, later: feed jobs writing plain `.json` with a schema number (RQ-03).

**R0 settles itself** (record in STATUS):

- HTTP client and TLS stack: static musl build without OpenSSL; check the licences of the crypto provider and of the root-certificate data against § 7 before the first PR (T4), and measure its share of RSS first. The RSS budget is the tightest unknown (UNKNOWN until `Hub` runs with nine checks and five feeds).
- Per-file hashes with rewritten references, or the hashed-directory fallback, if the scanner proves fragile.
- Which group is the R0 slice. Suggested: **Apps**, because it exercises config → health job → template → `/api/status` → a feature module → every state, with no outside feed.
- `data-*` attributes versus a larger JSON island; brotli quality for pages; worker thread count; logging crate; ICS and Atom parsing.
- Whether the search-engine picker of A3 stays (then `form-action` follows the configured engines).
- Build time of the real workspace and Askama's derive-site type errors (RQ-01, not measured beyond the prototype).

**Risks carried into R0–R2:** no real GPU, Safari, Firefox or phone has been measured by any RQ; the real Windy and ticker frames have not run under the sandbox; `'self'` covers the three apps on the same origin (RQ-06 Risk 3), so a script-injection bug in one of them reaches the dashboard and the reverse; an edge challenge in front of QMystic or the feed host would answer 403 to qdash; five cards age together if the feed host stops; Fluent and the font upstream are slow-moving (both pinned, both behind one seam).

## 12. R0 task breakdown

One PR each. Tiers per 10-TEAM § 3 (T2+ = Opus 5.5 xhigh). T1 is the main tier for 3 of the 18 tasks and reviews 3 more.

| ID | Task | Files | Done when | Tier |
|---|---|---|---|---|
| R0-00a | RQ-07 budgets in CI | `docs/research/RQ-07.md` | decision with the inputs of § 9 | T1 |
| R0-00b | RQ-11 release signing | `docs/research/RQ-11.md` | decision; offline verification steps | T1 |
| R0-01 | Workspace and CI skeleton | `Cargo.toml`, `rust-toolchain.toml`, `deny.toml`, `crates/*/Cargo.toml` and stubs, `xtask/` stub, `.github/workflows/ci.yml`, `.github/dependabot.yml` | fmt, clippy, test and `cargo deny` green on the empty workspace; `qdash --version` | T2+ |
| R0-02 | Config | `crates/qdash-config/**`, `config/example/qdash.toml` | RQ-02's seven traps and five-problem file covered by tests; example has no warning; `check-config` works; reload keeps the last good file | T2 |
| R0-03 | Security headers, ops routes, client IP | `crates/qplat-web/src/{security,ops,proxy}.rs` | golden header test; `/healthz`, `/version`, `/api/csp-report` | T2, then T1 security review |
| R0-04 | i18n facade and formatters | `crates/qplat-web/src/{i18n,fmt}.rs`, `locales/**` (skeleton keys) | four tests of § 6 green | T2 |
| R0-05 | Locale content for the R0 slice | `locales/vi/*.ftl`, `locales/en/*.ftl` | parity green; T1 check of terms against 08-GLOSSARY | T3, T1 check |
| R0-06 | Font build | `xtask/src/fonts.rs`, `xtask/fonts/**`, `web/fonts/**`, `web/css/fonts.css`, `NOTICE` | `xtask fonts --check` reproduces the committed hash; digits equal width under `.tnum` | T3 (high) |
| R0-07 | Asset pipeline | `xtask/src/assets.rs`, `crates/qplat-web/src/assets.rs`, `crates/qdash/build.rs` | hashed names, rewritten references, br / gzip negotiation, immutable header, disk mode | T2+ |
| R0-08 | `qplat-astro` | `crates/qplat-astro/**` | vectors of § 4.5 green; sources recorded in the PR | T2+, T1 review of provenance |
| R0-09 | Page shell in the chosen direction | `web/templates/**`, `web/css/**`, `web/js/boot.js`, `crates/qdash/src/{routes,views}/**` | `/`, `/en/`, 404 render; hash test; template lint; no wrong-theme frame | T2+ |
| R0-10 | Module system | `web/js/{main,registry}.js`, `web/js/core/**`, `web/js/features/{theme,effects,lang}.js`, `xtask/src/lint.rs` | registry parity tests; one motion state; Trusted Types lint | T2+ |
| R0-11 | Data core | `crates/qdash-data/src/{hub,source,store,clock,http}.rs` | state table of § 4.2 tested with a fake clock; disk copy survives a restart | T2+ |
| R0-12 | Health and the Apps slice | `crates/qdash-data/src/health.rs`, `crates/qdash/src/routes/api.rs`, `web/templates/components/app-card.html`, `web/js/features/status.js` | `/api/status` equals RQ-08; hysteresis tests; four states visible | T2 |
| R0-13 | Budget gates | `xtask/src/{budget,loadtest}.rs`, CI job | every size, RSS and p95 gate of § 9 reported in the PR | T3 (high) from the RQ-07 spec |
| R0-14 | Browser tests | `tests/browser/**`, `tests/fixtures/**`, CI job | axe, CSP, `getAnimations`, glass count, contrast, states all run in CI | T2, later specs T3 |
| R0-15 | Release workflow, dry run | `.github/workflows/release.yml` | builds the musl archive and checksum without secrets; signing step only in the `release` environment | T2 |
| R0-16 | R0 review and report | `docs/reviews/R0-1.md`, `docs/reports/R0.md` | no BLOCKING finding; Vietnamese report with measurements | T1 review, T3 report |

Order: 00a, 00b and 01 first. R0-01 declares every module, `xtask` subcommand and workspace dependency as a stub, so later tasks only fill their own files; then 02, 03, 04, 06 and 08 run in parallel; 07 → 09 → 10; 11, then 12 (after 10); 05 beside 09; 13 and 14 once a page exists; 15; 16 last. R0-08 may slip to the first task of R1 without blocking the slice, but it should start early because its fallback needs the owner.
