# R1 security review: the new input surface (R1-21)

Reviewer: fresh-context security reviewer, tier T1 (Fable 5.2). Read-only: no product code or test was edited, nothing was committed; this file is the only one written. Date: 2026-12-18. Tree: branch `claude/project-thread-fzj5tw`, `HEAD` `5231898` (the working tree also held another session's uncommitted `web/css/door.css` and `docs/reviews/R1-1.md`; neither is part of this review).

Scope (R1-PLAN § 3, R1-21): feed, ICS and Atom parsing (`crates/qdash-data/src/ics.rs`, `sources/*.rs`, `source.rs`, `hub.rs`, `store.rs`), news links and titles, the `text` maps of `/api/today`, `/api/markets`, `/api/news`, `/api/calendar/*` and how the browser applies them (`web/js/core/*.js`, `web/js/features/*.js`), embeds, the search form, storage keys, the donate images, the 404 page, the test hooks, config validation of URLs, CSP and Trusted Types, resource limits, and the public-repository rule. Findings of `docs/reviews/R0-sec.md` are not repeated; none of its fixes regressed (the listener, the report limiter and the release check were read again, and `crates/qdash/tests/listen.rs` passes).

Labels: **VERIFIED** = I ran it; **OBSERVED** = I read it in the code or a file; **INFERRED** = reasoning from the code, not run.

How it was checked:

- `cargo test --workspace --locked` (separate target directory): 385 tests pass, 0 fail (VERIFIED). `cargo xtask lint`: clean (VERIFIED).
- A mutation run over every file of `tests/fixtures/upstream/` (300 000 inputs: byte flips, cuts, repeats, extreme numbers and dates, markup tokens) against `ics::parse`, `holidays::decode`, `dudinh::decode_atom`, `dudinh::xml::parse`, `dudinh::decode_feed`, `news::decode`, `markets::decode`, `weather::decode`, `almanac::decode` and `almanac::cross_check`, each call inside `catch_unwind`, release profile; then inputs written by hand for the places the code reading pointed at.
- The binary built with `test-hooks` (debug) ran on `127.0.0.1` against a loopback server that answered hostile feed files; app checks were off (`QDASH_TEST_CHECKS='*=never'`). The release binary built without features ran on `127.0.0.1` with a copy of `config/example/qdash.toml` whose hosts were changed to `*.qhome.invalid`. No request left the machine for a real host.
- All experiment files were kept outside the repository.

## Counts

| Severity | Count |
|---|---|
| BLOCKING | 0 |
| MAJOR | 1 |
| MINOR | 4 |
| NOTE | 12 |

## MAJOR

### M1. One bad feed body stops a source for good, without a log line

`crates/qdash-data/src/hub.rs:669-701` (`run_job`: `source.fetch(&cx)` at `:686` runs inside the job's own task, with nothing that catches a panic), and four places where bytes of a feed reach a panic:

| # | Place | Input | Panic |
|---|---|---|---|
| a | `crates/qdash-data/src/ics.rs:233` (`duration_days`: `body.split_at(body.len() - 1)`) | `DURATION:P1é` (any value that ends in a non-ASCII character) | `end byte index 2 is not a char boundary` |
| b | `crates/qdash-data/src/ics.rs:317` (`jiff::Span::new().days(days)`) | `DURATION:P99999999D` (more than 7 304 484 days, or fewer than −7 304 484) | `value for days is out of bounds` |
| c | `crates/qdash-data/src/ics.rs:237` (`n * 7`) | `DURATION:P9223372036854775807W` | debug build: `attempt to multiply with overflow`; release build: wraps, then panics at (b) |
| d | `crates/qdash-data/src/sources/weather.rs:497` (`local`: `t + SignedDuration`), reached from `sun` at `:420` | today's `solarDays` entry with `"sunrise":"9999-12-30T21:00:00Z"` | `adding signed duration to timestamp overflowed` |

VERIFIED:

- Each input above panics in a release build of the parsers (called through `ics::parse` and `weather::decode`). `DURATION:P3D` and the unchanged weather fixture are accepted by the same harness.
- In the running server (`test-hooks` build, holidays and weather read from the loopback server): `tests/fixtures/upstream/holidays/ok.ics` plus one event with `DURATION:P1é`, and `weather/ok.js` with the sunrise of (d). Both jobs panicked at the first read (`thread 'tokio-rt-worker' panicked …` on stderr). `/api/today` then answered `weather`, `air` and `holidays` with `state: "pending"`, `checked_at: null` and no `error`. The upstream files were then replaced by the good fixtures: 100 s later (the first retry step is 60 s) the upstream log still showed one request for each file, the three envelopes had not changed, and `/healthz` answered 200. The almanac, markets, news and Đu đỉnh jobs kept running.

What follows from the code (INFERRED):

- The dead job is replaced only by a restart or by a config reload (`hub.rs:544` restarts a job whose task has finished).
- With a disk copy, the card does not stay on its skeleton: it keeps the last value and ages by the clock. Weather goes `stale` after 1 h and `expired` after 6 h. Holidays have no age limits (`source.rs:93`), so the calendar stays "fresh" on an old file for as long as the process lives, and the "no good read for 7 days" warning (`holidays.rs:413-428`) never fires because `fetch` is never called again.
- The panic text goes to stderr only; `log::warn!("source …: update failed")` is not reached, `failures` and `error` do not change, so the operator's log and `/api/*` show nothing wrong.

Who can send such a body: whoever writes the feed files (`feeds.qhome.cloud`, over verified TLS), or a generator that copies an odd upstream value into them. It is not reachable by a visitor of the page. The cost is one card frozen until a restart, not code execution and not a stopped server; it is MAJOR because R1-PLAN § 6 names exactly this risk ("a parser panic") and the two guards it lists are not in the tree: the workspace has no clippy lint against panicking code on input (`Cargo.toml:75-79` holds only `unsafe_code` and one cargo lint, OBSERVED), and no test feeds changed fixtures to the adapters.

Proposed fix:

1. Isolation in `run_job`: run each `fetch` in its own task (`tokio::spawn`) and treat `JoinError::is_panic()` as a failed attempt (`ErrorKind::Parse`, logged as an error with the source id), so the retry steps and the envelope's `error` work as for any bad body. No new crate is needed.
2. The four places: (a) take the unit with `strip_suffix('D')` / `strip_suffix('W')`; (c) `n.checked_mul(7)?`; (b) refuse a duration outside `1..=MAX_SPAN_DAYS` before building the span, or use the fallible `try_days`; (d) convert with the offset (`Offset::constant(7).to_datetime(t)`, as `Zone::date` does) instead of adding seven hours to the timestamp. `markets.rs:427` has the same addition but only on `now`; change it with (d).
3. Guards: a test that runs changed copies of every fixture through the adapters and fails on a panic, and for `qdash-data` the clippy lints `string_slice`, `indexing_slicing`, `arithmetic_side_effects` and `unwrap_used` (with `allow` where a line is proven safe).

## MINOR

### m1. "Log once" sets keep feed text without a size limit

`crates/qdash-data/src/sources/news.rs:212-221` (`unknown_category`: at most 32 names, each of any length), `holidays.rs:375,392-396` (`logged`: any number of names of any length, each also written whole to the log with `{c:?}`), `almanac.rs:210,340` (`memo.unknown`).

VERIFIED: 40 calls of `news::decode`, each with one item whose `category` is about 1 MiB (the body stays under the 1 MiB cap), raised the resident memory of the test process from 2,4 MB to 39,3 MB, and it stays there (a process-wide `static`). `holidays::decode` accepts an event whose `CATEGORIES` value is 1 000 000 bytes and hands it to the adapter's set.

Failure scenario (INFERRED): a broken or hostile news feed that changes its category text on each read pins about 32 MiB after 32 reads (retries run every 1 to 10 minutes, so within hours). The release binary measured 26,7 MB after a short load here; the budget is 40 MB steady and the proposed hard limit 96 MB. The holiday set grows by up to 1 MiB per good read without an upper bound, and each new name is one log line of that size.

Proposed fix: cut a name to 40 characters before it is stored or logged (the news log line already prints `clean(name, 40)`; store that), cap the holiday and almanac sets (32 entries), and drop a `CATEGORIES` item longer than, say, 60 characters in `holidays::check`.

### m2. A news link may hide its real host

`crates/qdash-data/src/sources/news.rs:192-210` (`web_url`: takes the text after the last `@` as the host), `crates/qdash/src/views/news.rs:205-215`, `web/js/features/news.js:20-27`.

VERIFIED (server run with a hostile `qhome-news-index.js`): the items `https://vnexpress.net@evil.example/a` and `https://evil.example\@vnexpress.net/a` were accepted and printed as `href` on `/` and `/en/` and in `/api/news`. A browser opens `evil.example` for both (the second because `\` is read as `/` in an http URL). Refused, as intended: `JAVASCRIPT://…`, `data://…`, a URL with a space or a quote followed by a space.

Failure scenario: the publisher name and the headline come from the same feed, so a visitor cannot tell anyway where a link leads; the gap is that qdash accepts link forms that exist only to mislead, which Đu đỉnh's `check_link` already refuses (`dudinh.rs:350-364`). `http://` links are accepted on purpose (contract D1).

Proposed fix: in the adapter, parse with `http::Uri` as `check_link` does and refuse credentials (`@` in the authority), a backslash anywhere, and a host with characters outside `[a-z0-9.-]` (or a bracketed IPv6 literal); keep the view's and the script's checks as the second line.

### m3. The "no frame on the page's own origin" rule misses the default port

`crates/qdash-config/src/validate.rs:271` (compares `https_origin(embed.src)` with `https_origin(public_origin)` as text).

VERIFIED: with `public_origin = "https://qhome.cloud"`, `qdash check-config` refuses an embed `src = "https://qhome.cloud/x.html"` (`a frame may not have the page's own origin`) and prints `ok` for `src = "https://qhome.cloud:443/x.html"`, which is the same origin for a browser. The CSP then lists `https://qhome.cloud:443` in `frame-src` (INFERRED from `Config::frame_origins`, `model.rs:586`).

Failure scenario: the sandbox carries `allow-scripts allow-same-origin`, so a frame from the page's origin can remove its own sandbox and act as the page (RQ-06 Risk 2). The config file is trusted, so this is a guard against a mistake, not an attack path.

Proposed fix: compare origins after dropping `:443` (in `https_origin`, so that the CSP sources and the report limiter's origin list get the same form), and add the case to `validate`'s tests.

### m4. The home page is rendered and compressed for every request, and it has grown

`crates/qdash/src/routes/pages.rs:52-75` (`home`), `crates/qplat-web/src/assets.rs` (`compressed`, on the async worker).

VERIFIED on the release binary, one keep-alive connection, loopback, sources in the `empty` state: `GET /` with `Accept-Encoding: br` 5,53 ms per request (27,3 KB sent). R0 measured 2,30 ms for the same request and 1,56 ms for the 404 page, which R0-sec m5 then cached. The new endpoints are cheap: `/api/calendar/<month>` 0,72 ms (500 different months), `/api/today?lang=vi` 0,86 ms, `/api/news?lang=vi` 0,24 ms, `/api/status` 0,07 ms.

Failure scenario (INFERRED): the runtime has two worker threads, shared with the source jobs and the health scheduler; about 360 requests per second for `/` from one client keeps both busy. qdash has no request rate limit of its own (R0-sec m5; the proxy's limit is outside this repository). With data in every card the page is larger than in this measurement.

Proposed fix: the cache that R0 added for the 404 page (`NotFoundCache`: per language, content coding and second, tied to the config) also for `/` and `/en/`; ages on the page already continue in the browser, so a body up to one second old changes nothing a visitor sees.

## NOTE

- **n1. Escaping of feed text (VERIFIED).** With a news feed whose titles, publishers and links held `</script><script>alert(1)</script>`, `<img src=x onerror=…>`, quotes, `&amp;`, `{constructor}`, U+2028 and 5 000-character strings, a Đu đỉnh title of `</script><img src=x onerror=alert(7)>"'&{n}` and a gold `product` with markup: `/` and `/en/` parsed to exactly 3 `<script>` elements, no `on…` attribute, no `javascript:` or `data:` link, no raw `<img src=x`; the JSON island parsed and held no `<`; `/api/news` and `/api/markets` carried the strings as JSON text. Titles are cut to 300 characters, publishers to 40, links over 2 048 bytes are dropped. The 404 page does not echo the path or the query (VERIFIED).
- **n2. Script side (OBSERVED; lint VERIFIED).** No HTML or code sink in `web/js` (`cargo xtask lint` clean). `core/live.js` writes `text` values with `textContent` only and reads keys with `Object.hasOwn`. Attributes set from answers: `href` of a headline only after `new URL()` gives `http:` or `https:` (`news.js:20-27`); the video link only as `https://www.youtube.com/watch?v=<id>` with the id matched by `^[A-Za-z0-9_-]{11}$` (`dudinh.js:37-43`); `#tg-…` fragment references and `data-*` values in `today.js`, `rain.js` (a fixed set of levels). No `postMessage` listener, no `location` assignment from data. One nit of the R0 kind: `words.hol?.[d.holiday]` and `words.terms?.[d.term]` (`calendar.js:55,60`) read inherited names such as `constructor`; a holiday slug `constructor` passes the slug rule. The effect is at most odd text for screen readers; use `Object.hasOwn`.
- **n3. Storage (OBSERVED).** Keys `qdash:theme`, `effects`, `mascot`, `entrance`, `groups`, `dudinh-seen`. Each read is checked against fixed values or used only for comparison; `groups` is parsed inside `try` and filtered to strings; nothing read from storage reaches markup, a URL or a request. Apps under the reserved prefixes share the origin and can change these keys; the effect is a preference.
- **n4. Embeds (OBSERVED; served markup VERIFIED).** Both frames carry `sandbox="allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox"`, a title and no `allow` attribute, in the `<noscript>` frame and in `embed.js` (which sets `sandbox` before `src`, and an empty, strictest value if the attribute were missing). `frame-src` holds exactly the two configured origins; the demo frame exists only with `test-hooks`. Two open points: (1) the real Windy and ticker frames under this sandbox and CSP are still unchecked (R1-PAYLOADS § 8 lists the steps; a browser with internet is needed); (2) INFERRED: the ticker wrapper runs a third-party script inside the origin `feeds.qhome.cloud`, which is same-site with every `*.qhome.cloud` app, so that script can set cookies for `.qhome.cloud`. This is a property of the feed host, not of qdash, and exists without the embed; the owner may want the wrapper on a host outside `qhome.cloud`, or to test the ticker frame without `allow-same-origin`.
- **n5. Search form (VERIFIED in the served page).** One `GET` form to the configured engine, `target="_blank" rel="noopener noreferrer"`, `form-action 'self' https://www.google.com`. The result list is built with `createElement` and `textContent` from links already on the page. Other new-tab links carry `rel="noopener"`; with `Referrer-Policy: strict-origin-when-cross-origin` a news site receives the origin only. Adding `noreferrer` to feed links would send nothing.
- **n6. Test hooks (VERIFIED).** The release binary built here without features contains no `QDASH_TEST_`, `allow_loopback`, `kit-embed`, `data-demo` or fixture path string; the `test-hooks` build contains `QDASH_TEST_`. `hooks()`, `clock()` and the kit demo are behind `cfg(feature = "test-hooks")` (`serve.rs:310-336`, `kit.rs:503-511`), `allow_loopback_http` is `hooks.loopback()`, and the release workflow's "No test hooks" step is in place. The `kit-demo-*` Fluent strings are embedded in every build (14 matches); harmless. The CI artefact itself was not checked.
- **n7. Disk copies are trusted (OBSERVED).** `Store::load` (`store.rs:72`) reads `<data_dir>/cache/<id>.json` into the typed value without the adapter's checks, and the Đu đỉnh card prints the stored `url` as `href` (`views/markets.rs:350-352`). Only someone who can write the data directory can use this, and the CSP blocks a `javascript:` link, but a rule tightened in a later version does not apply to an old copy. Build the link from `video_id`, or run the adapter's checks on load.
- **n8. Resource limits of the fetch path (VERIFIED where measured).** Body cap 1 MiB, 10 s per request, 30 s per `fetch`, no redirect (unchanged from R0). Parsing a 1 MiB body made only of `[],`, `"",`, `{},` or `0,` takes 17 to 84 ms and raises the peak memory by 11 to 16 MB, freed afterwards; six such bodies at once would be about 100 MB (INFERRED), above the 80 MB peak budget, but needs every feed to be hostile at the same moment. JSON nesting stops at serde_json's 128 levels. The Atom reader has its limits (2 MiB, depth 32, 20 000 nodes, 32 attributes, no DTD, no entity beyond the five) and the ICS reader is linear. Apart from M1 the mutation run found no panic.
- **n9. Times that are not tied to "now" (VERIFIED).** A news item with `publishedAt` in the year 9999 or 0001 is accepted and shown as `31/12` or `01/01` (`news.rs:138-141`); with `observedAt: ""` the six `rainForecastHours` may carry any times, for example in 9999 (`weather.rs:215-220`), and the card showed the forecast as current. No panic and no markup problem follows (pages and `/api/*` answered 200). Refuse a `publishedAt` more than five minutes ahead of `updatedAt`, and tie the first forecast hour to `generatedAt` when `observedAt` is empty.
- **n10. `/api/*` answers (VERIFIED).** `Content-Type: application/json`, `nosniff`, `default-src 'none'; frame-ancestors 'none'`, `no-store` (the calendar: `public, max-age=3600`, `Vary: Accept-Encoding`, no visitor data in it). `/api/calendar/` with `2027-13`, `1899-01`, `%2e%2e`, `2027-02x`, `+027-02`, full-width digits: `404`, `no-store`, body `not found`. `?lang=` accepts only `vi` and `en`. A repeated `lang` gives axum's own `400` text (`Failed to deserialize query string: duplicate field …`): `text/plain` with `nosniff`, nothing from the request is echoed, but it is not one of the fixed error bodies of R0-sec n8.
- **n11. Config URLs (OBSERVED; two cases VERIFIED).** Every `href`, `src`, `icon` URL, credit, donate image, search action and source URL goes through `https_origin`: `https://` only, lower-case host of `[a-z0-9.-]`, no credentials, no space or control character; templates escape the rest (VERIFIED in the served page: `&` in the Windy URL is written as an entity). An icon is an embedded name of `[a-z0-9-]` or a full `https://` URL, and remote image origins are added to `img-src`. The donate images carry `referrerpolicy="no-referrer"` and `loading="lazy"`.
- **n12. Public repository (VERIFIED by `git grep` over tracked files, fixtures and documents included).** No RFC 1918, CGNAT or link-local address beyond the two unit-test literals R0 listed; no `.lan`, `.internal` or `.local` host; no hypervisor, router, DNS filter, proxy or tunnel product name; no token, key, password or e-mail address; no secret file name. Hosts in the tree are public ones (`*.qhome.cloud`, YouTube, Google, Windy, the price sources), `*.example`, `*.invalid` and loopback. The news fixtures are synthetic.

## Not checked

- A browser run: `securitypolicyviolation` events, Trusted Types enforcement, the popovers, the donate images and the two real frames (`tests/browser/specs/csp.spec.mjs` exists; it was not run here).
- The reverse proxy, TLS, the edge in front of the feed host, and the feed generators (outside this repository).
- The release artefact of GitHub Actions (the binary checked was built locally from `5231898`).
- `qplat-astro` beyond what `almanac::cross_check` and `/api/calendar` reach.

## Verdict

No blocking finding. What decides whether feed content can run script or leave the page is sound and was confirmed by running it: every feed string is printed as text on the server and written with `textContent` in the browser, links are limited to `http(s)`, the CSP and Trusted Types rules of R0 are unchanged, embeds are sandboxed and limited by `frame-src`, and the release binary holds no test hook. One item should be fixed before R1 is declared done, M1: a single crafted or broken holiday or weather file panics its adapter, and the job then never runs again and never logs, so the card freezes until a restart; the fix is local (`hub.rs`, four lines in `ics.rs` and `weather.rs`) plus the fuzz-style test and lints that R1-PLAN § 6 already promised. The four minor findings (unbounded "log once" sets, misleading link forms, the default-port gap in the frame rule, the uncached home page) are hardening that can follow in R1-23 or early R2.

**Verdict: PASS WITH FIXES (0 blocking, 1 major: M1 before the R1 gate; 4 minor; 12 notes).**
