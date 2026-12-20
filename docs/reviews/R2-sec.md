# R2 security review: worker, palette, new config keys (R2-23)

Reviewer: fresh-context security reviewer, tier T1. Read-only: no product code or test was edited; this file is the only one written. Date: 2026-12-20. Tree: branch `r2-sec`, `HEAD` `f4e5b83`. Diff reviewed: `git diff 1b1e819..HEAD` (263 files).

Scope (R2-PLAN § 2.6, § 5, row R2-23): the service worker (`web/sw.js`, `crates/qdash/src/routes/sw.rs`, `web/js/features/pwa.js`, the worker part of `xtask/src/assets.rs`), its scope over the other apps of the origin, its caches, the kill switch, `data-shell="old"`; the command palette (`web/js/features/palette.js`, `search.js`, `components/search.html`); the new config keys (`qdash-config/src/{model,validate}.rs`) and the templates that print them; CSSOM and Web Animations use under the CSP and Trusted Types; embeds; test hooks; `.github/workflows/gpu-real.yml` and the `ci.yml` changes; the public-repository rule. Findings of `R0-sec.md` and `R1-sec.md` are not repeated. R1-sec M1 (panic isolation, `hub.rs:743`) and m3 (default port, `validate.rs:767-775`) were read again and are in place (OBSERVED).

Labels: **VERIFIED** = I ran it; **OBSERVED** = I read it in the code or a file; **INFERRED** = reasoning from the code, not run.

How it was checked:

- `cargo xtask assets`, then `cargo build --release --locked -p qdash` (no features), in a separate target directory. `cargo xtask lint`: clean. `cargo test --locked -p qplat-web -p qdash --lib`: 42 and 52 tests pass (VERIFIED). The integration tests and the Playwright suite (`pwa.spec.mjs`, `csp.spec.mjs`) were not run.
- The release binary ran on `127.0.0.1` with a copy of `config/example/qdash.toml` whose hosts were changed to `*.qhome.invalid`; a second copy held hostile text in the new keys and `[pwa] enabled = false`. Probes: `curl`, and Chromium (the build pinned by `tests/browser`) driven by a script kept outside the repository, service workers allowed, with offline mode, a shifted `Date.now` and a cleared HTTP cache where a finding needed it. No request left the machine for a real host.

## Counts

| Severity | Count |
|---|---|
| BLOCKING | 0 |
| MAJOR | 1 |
| MINOR | 3 |
| NIT | 4 |

## MAJOR

### M1. A `304` for `/sw.js` carries the wrong policy, and the next install of the worker fails

`crates/qdash/src/routes/sw.rs:65-71` (the `304 Not Modified` answer has no `Content-Type`), `crates/qplat-web/src/security.rs:226-234` (the worker policy needs the path and a JavaScript `Content-Type`; any other answer gets `default-src 'none'; frame-ancestors 'none'`).

VERIFIED:

- `curl -H 'If-None-Match: W/"<etag>"' /sw.js` answers `304` with `content-security-policy: default-src 'none'; frame-ancestors 'none'`. The `200` answer has `default-src 'none'; connect-src 'self'; frame-ancestors 'none'`.
- Chromium: load `/`, wait for the worker, then `registration.unregister()` and delete the caches, then load `/` again (the page registers again). The second fetch of `/sw.js` is a revalidation; the browser merges the headers of the `304` into its stored copy, and the response the worker is installed from then reads `csp=default-src 'none'; frame-ancestors 'none'`. Result after 4 s: no registration, and the cache `qd-assets-<version>` exists with 0 entries (the install's `cache.addAll` was refused, because `connect-src` now falls back to `default-src 'none'`).
- Control: the same steps with the browser's HTTP cache cleared before the second load (`Network.clearBrowserCache`): the worker installs, 17 assets and 1 page are stored.

Impact: the failure is closed (no script runs with more rights; the page works from the network), but it is silent and lasts until the next release changes the worker's bytes or the browser drops its cached copy. Any browser that holds `/sw.js` in its HTTP cache without an active registration is affected: a first install that failed once (one precache request lost on a phone network is enough, `addAll` is all or nothing), a registration removed by hand or by the browser's storage cleanup. A running worker is not affected: the browser keeps the policy it was installed with (INFERRED), and offline reloads under the worker worked in the same run (VERIFIED). A new release answers `200` with the right policy.

Proposed fix: give the `304` at `/sw.js` the worker policy. Either set `Content-Type: text/javascript; charset=utf-8` on the `304` in `sw.rs` (the layer then chooses the worker set), or let `Policy::apply` treat a `304` at `SERVICE_WORKER_PATH` as the worker. Add the case to `worker_policy_needs_the_path_and_a_script` and one step to `pwa.spec.mjs`: unregister, load again, expect the worker to install.

## MINOR

### m1. A device clock that runs behind shows a stored page as fresh

`web/js/boot.js:1` (`if(n&&Date.now()/1e3-n>120)a.shell="old"`), `web/js/core/live.js:24-25` (`OLD`, `SHELL_S`).

VERIFIED (Chromium, offline, the page stored by the worker, `Date.now` shifted before the bootstrap): with a correct clock and the page 10 minutes old, `<html data-shell="old">` is set and the blocks are marked `data-qd-aged`. With the same 10 minutes and a clock one hour behind, `data-shell` is not set, no block is aged, and the values paint as fresh.

Impact: R2-PLAN § 2.6 promises "never old numbers as fresh". The check compares a server time with the browser clock, so a device whose clock is behind by more than the page's age (a wrong time zone set by hand, a dead clock battery) shows prices and weather from the stored page with the ages they had when it was rendered. Online this lasts until the first poll (up to the endpoint's interval, 300 s by default); offline it lasts until a poll fails and the offline banner shows (INFERRED from `core/api.js`). Nothing an outside party controls; the cost is wrong freshness, not script.

Proposed fix: the worker knows when it answers from `qd-pages`, without any clock. Let it mark that answer (for example, serve the stored body with `<html data-shell="old"` written into the first tag; attributes are outside the bootstrap's hash), and let `live.js` read every block again at once when the mark is present. Keep the 120 s clock rule as the second line for a page restored by the browser itself.

### m2. An installed worker outlives a rollback or a change of what serves `/`

`web/sw.js:21-29` (`route`), `crates/qdash/src/routes/sw.rs:47-55`, `release/README.md` (no line about the worker in the rollback text, OBSERVED).

INFERRED from the update rules of service workers: a browser that installed the worker keeps it while `/sw.js` answers anything but a new script. If `/` goes back to a build without the route (R1 answers `404` there) or to another program, the update check fails and the old worker stays. It then keeps answering navigations to `/` and `/en/` from `qd-pages` when the network fails or takes more than 3 s, and every `GET /assets/*` cache first, for a site that is no longer qdash. Another program that serves its own files under `/assets/` with names that do not change would get old files until the browser data is cleared.

Impact: no data leaves and no script gains rights; visitors may see an old qdash page instead of the current site, and the kill switch (`[pwa] enabled = false`) only works while a qdash with the route is serving.

Proposed fix: one paragraph in `release/README.md` (rollback) and in the cutover notes: once a release with the worker has been public, whatever serves the origin's `/` must answer `/sw.js` with the kill worker (`routes/sw.rs` `KILL`, 3 lines) until old clients are gone; a rollback goes to a build that has the route, or sets `[pwa] enabled = false` first.

### m3. `qd-pages` is kept across releases while the asset caches are not

`web/sw.js:16,44-69` (`activate` deletes `qd-assets-*` of other versions and stores again only the home pages that are open), `:87`.

INFERRED from the code: after a release, a stored `/en/` (or `/`) that is not open in a window stays in `qd-pages` with the old markup, the old policy header and links to hashed files of the old version, which `activate` has just deleted. Offline, that page then loads without its stylesheet and scripts until one good navigation replaces it. The page is still served with the headers it was stored with, so its bootstrap hash matches.

Impact: the offline page of the language that was not open breaks after each release, and a page stored before a policy change can be shown (offline or after the 3 s wait) with the old policy. Low: the network copy wins whenever the server answers in time.

Proposed fix: in `activate`, when an asset cache of another version was deleted, delete the entries of `qd-pages` too and fetch both `HOME` paths again (not only the open ones); a failed fetch leaves that language without an offline copy, which is better than a broken one.

## NIT

- **n1. Query variants fill the asset cache (VERIFIED).** `web/sw.js:126-133`: `cache.match(event.request)` and `cache.put(event.request, …)` key on the full URL, and the server answers `/assets/<file>?x=1` with `200`. 25 fetches of the stylesheet with `?v=0…24` from the page raised the cache from 17 to 42 entries. Only a script of the same origin can do this (a cross-site page is not a client of the worker, and a navigation to `/assets/…` is not handled), and such a script can write Cache Storage directly, so this is tidiness: refuse a request with `url.search` in `route()`, or match and store with the path alone.
- **n2. The release page script keeps the test paths (VERIFIED by `grep -a` on the release binary).** `QDASH_TEST_`, `allow_loopback`, `kit-embed`, `data-demo`: 0 matches; `QDASH_TEST_LIFE` is read only under `cfg(feature = "test-hooks")` (`serve.rs:333-335`) and the release page prints no `data-test-*` attribute. The strings `data-test-life` (`web/js/features/scene.js:91,197`, `base.html`) and `data-test-fx` (`occasion.js:255`) are in the binary: the shipped script still plays a fixed actor sequence or announces effect decisions if `<html>` carries the attribute. Nothing outside the page can set it. The release workflow's check (`release.yml:112`) looks for `QDASH_TEST_` only, which is the right string for the server side; a line in that step's comment could say that the two attribute names are expected.
- **n3. `gpu-real.yml` (OBSERVED).** `permissions: contents: read`, every action pinned by commit (the same pins as `ci.yml`), `persist-credentials: false`, no secret, no `pull_request` trigger, artefact kept 14 days with the runner's GPU report only. Two small things: the `push` trigger names the working branch (`.github/workflows/gpu-real.yml:11`), which will be dead after the merge to the default branch; `tests/browser/gpu-real.sh:32` still says the CI job is "not enabled; needs the owner's agreement", while the workflow now exists (STATUS T-091 records it; the owner's agreement is not recorded there). The `ci.yml` changes (art generators with `python3 -I -B`, the `release-scripts` job with minisign pinned by SHA-256, the new browser shards) add no permission, secret or unpinned action.
- **n4. Cache names and stored answers (OBSERVED).** The kill worker and `pwa.js:28` delete every cache of the origin whose name starts with `qd-`; Cache Storage is shared with the apps under `/khk`, `/luat` and `/chung-khoan`, so those apps must not use that prefix (one line in the worker's header comment would record it). `page()` stores any same-origin, unredirected `200` for `/` as the offline page; a `200` interstitial from something in front of qdash would be stored until the next good answer. A cheap guard: store only an answer whose `Content-Type` is `text/html` and whose body the server marked (a response header such as `X-QDash: 1`, checked by `good()`).

## Checked and sound

- **Scope guard (VERIFIED in Chromium, offline, worker active).** Navigations to `/khk/`, `/luat/x`, `/chung-khoan/`, `/en`, `/nope` and `/sw.js` fail with the browser's own network error (the worker does not answer them); `fetch("/api/status")`, `fetch("/", {method: "POST"})`, a non-navigation `fetch("/")` and `/og.png` are rejected; a hashed asset answers `200` from the cache; a navigation to `/` answers the stored page. `route()` is the only decision and `respondWith` has three call sites (OBSERVED; the Rust test in `routes/sw.rs` pins both). Cross-origin requests return before any work; only `basic`, unredirected `200` answers are stored.
- **`/sw.js` response (VERIFIED).** `text/javascript`, `Cache-Control: no-cache`, `nosniff`, the worker policy, no `Service-Worker-Allowed`; `POST` gives `405`; `/SW.js`, `/sw.js/`, `/en/sw.js` give the designed `404` page with the page policy (R0-sec n3 closed). The version and the precache list come from `cargo xtask assets` (hashes and file names of the build, no request data).
- **Kill switch (VERIFIED on the server, OBSERVED in the script).** With `[pwa] enabled = false`, `/sw.js` answers the three-line kill worker (no `fetch` handler; deletes `qd-*` caches; unregisters) and `<html>` has no `data-pwa`, so `pwa.js` removes a registration whose script is `/sw.js`. The browser steps are covered by `pwa.spec.mjs`, not run here.
- **Registration (OBSERVED; VERIFIED once).** `pwa.js` creates the Trusted Types policy `qdash-sw`, which accepts the string `/sw.js` only; a direct `register("/sw.js")` from page context was refused by Trusted Types in the run.
- **CSP and Trusted Types with the worker active (VERIFIED).** Load, reload under the worker: no `securitypolicyviolation` event, no console error. The page policy is the R1 one; the bootstrap's SHA-256 computed from the served page equals the hash in the header. The served page has 3 `<script>` elements, no `style` attribute and no `on…` attribute.
- **CSSOM and Web Animations (OBSERVED; lint VERIFIED).** Run-time styles go through `style.setProperty` of custom properties with numbers the script computed (`cardfx.js`, `tips.js`, `core/roll.js`) and `Element.animate` with fixed keyframes (`mascot.js`, `scene.js`, `occasion.js`); neither needs `'unsafe-inline'`. No HTML or code sink in `web/js` or `web/sw.js` (`innerHTML`, `insertAdjacentHTML`, `eval`, `document.write`, `srcdoc`, `location` assignment, `postMessage`, `cssText`, `insertRule`: 0 matches).
- **Palette (OBSERVED).** The index is built from nodes already on the page and the strings island. Typed text reaches the DOM only as `textContent` (the "Tìm trên Google" row) and the server only through the existing `GET` form (`form-action` allows the configured engine alone). Rows run `a.click()` on existing links, a control's own `click()`, or the calendar jump with a date that passed `day()` (a real day from 1900 to 2100, written as `yyyy-mm-dd`). Icons are fixed sprite ids or clones of images already rendered. No URL is built from input.
- **New config keys (VERIFIED with `qdash check-config` and the served pages).** Refused: an occasion `id` with a quote, `outfit = "../x"`, `decoration = "<x>"`, `effect = "x y"`, a landmark `<x>`, a greeting of 61 characters, `idle.after_min = 99999`, `life_gap_s = [1, 2]`, an unknown key under `[pwa]`. `outfit`, `decoration`, `effect` and landmarks are closed enums; the art they select is included at compile time by name (`components/mascot.html`, `deco.html`), never by a path from the file. Accepted free text (an app `hint`, an occasion `name`, a `greeting` with `"><script>…`, `<svg onload=…>`, quotes and `&`) is printed escaped on `/` and `/en/`: 3 scripts, no event attribute, no raw markup; `data-greeting` and the tooltip hold the text as attribute or text content; the island parses and holds no `<`. `|safe` is used for the bootstrap and the island only.
- **Links (VERIFIED).** A bookmark `href` of `javascript:`, `data:`, `http://`, `//host`, a URL with credentials, a space, an upper-case scheme, a relative path or a backslash is refused; `https://` only. A quote in the path is accepted and escaped.
- **Embeds (OBSERVED; markup VERIFIED).** `components/embed.html` and `features/embed.js` did not change since R1: both frames carry `sandbox="allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox"`, a title, no `allow` attribute, referrer policy `strict-origin-when-cross-origin`; `frame-src` lists the two configured origins; the worker never handles a frame or a remote image. The two open points of R1-sec n4 (the real frames under this sandbox; the ticker wrapper on a `qhome.cloud` host) stand as they were.
- **Stale data, the designed path (VERIFIED).** A stored page more than 120 s old gets `data-shell="old"` before the first paint and its blocks are aged from `data-rendered` (see m1 for the clock case). The home page answers `Cache-Control: no-cache`; query strings are not echoed (`/?q=<script>…`: 0 matches) and the worker stores under the path alone.
- **Public repository (VERIFIED by `git grep` over tracked files).** No RFC 1918, CGNAT or link-local address beyond the two unit-test literals R0 listed; no `.lan`, `.internal` or `.local` host; no hypervisor, router, DNS filter, proxy or tunnel product name; no token, key or password; no home-directory path in the R2 files. The new hosts of the example config are public ones (`github.com`, `news.google.com`, `www.perplexity.ai`).

## Not checked

- `pwa.spec.mjs`, `csp.spec.mjs` and the rest of the Playwright suite; the integration tests of the workspace.
- Safari and Firefox (M1 and m1 were run in Chromium only).
- The real Windy and ticker frames (no internet in this run), the reverse proxy, and the apps under the reserved prefixes (other repositories): whether any of them requests root paths under `/assets/` is unknown.
- The release artefact of GitHub Actions (the binary checked was built locally from `f4e5b83`) and a run of `gpu-real.yml`.

## Verdict

No blocking finding. The worker answers a closed list and leaves the other apps of the origin alone, the kill switch answers as designed, the palette and the new config keys add no path from input to markup, a URL or the server, and the release binary reads no test variable. One item should be fixed before the R2 gate, M1: after any `304` for `/sw.js` the browser's cached copy carries the policy of ordinary answers, and a later install from that copy fails without a trace; the fix is one header. The three minor findings (the clock rule behind `data-shell`, the worker after a rollback, stored pages across releases) are hardening for the fix pass or the cutover notes.

**Verdict: PASS WITH FIXES (0 blocking, 1 major: M1 before the R2 gate; 3 minor; 4 nits).**

## Answers (R2-25a)

Branch `r2-secfix`, from `e44e794`. Each fix has a test that failed before it (VERIFIED by running it on the build before the fix), except where noted.

| Finding | Commit | What changed | Test |
|---|---|---|---|
| M1 | `eaee46f` | `Policy::apply` gives a `304` without a media type at `/sw.js` the worker policy (`security.rs`); the browser merges it into the copy it installs from | layer case for a `304` at `/sw.js` and elsewhere; the route's `304` headers (`seams.rs`); `pwa.spec` "install again": unregister, delete the caches, reload with `/sw.js` warm in the HTTP cache, wait for the worker and its first-load set |
| m1 | `ce0a180` | the worker stamps each stored page (`x-qd-stored`) and, when it answers from `qd-pages`, writes `data-stored-s` (age by the device clock at both ends) and, past 120 s or when unknown, `data-shell="old"` into `<html>`; `core/live.js` ages blocks by the larger of that and the clock rule, which stays for a page the browser restores | `kept()` in Node (5 s, 10 min, no stamp, a stamp in the future); browser case "clock behind": stamp 10 min back, page clock 50 min behind the render time, `data-shell="old"`, `data-stored-s` about 600, the weather age counts the 10 minutes |
| m2 | `b8b75ce` | `release/README.md` § "Cutover and rollback: `/sw.js` keeps answering", with the `GET` check (status and type, worker or kill worker body) | the two commands tried on a local server (worker, kill worker, another path); no automated test |
| m3 | `0373fe0` | `activate` deletes every cache of ours but the new asset cache, `qd-pages` included, and stores both `/` and `/en/` again | install case: an old `qd-pages` entry for `/en/` is replaced by the new worker's page |
| n1 | `ba0292a` | `route()` answers no request with a query other than a home navigation | Rust needles and return count; `pwa.spec` scope guard: three query variants of the stylesheet and one of the manifest pass through, the cache entry count does not change |
| n2 | `217dd16` | not stripped: no JavaScript strip step exists in `xtask/src/assets.rs` (only CSS comments are stripped) and that file belongs to another task. Harmless: only the hook build prints `data-test-life` (from `QDASH_TEST_LIFE` under the feature), `data-test-fx` is set by specs, and both only replay actors or dispatch `qd:fx`. The release workflow's "No test hooks" comment now says the two names are expected | none (comment only) |
| n3 | `e44e794` (before this series) | `gpu-real.yml` trigger and the script comment | — |
| n4 | `0ef22cf`, `cb4e9a9` | `page()` and `activate` keep only a `text/html` 200 whose `<html>` has `data-pwa`; the worker, the kill worker and `features/pwa.js` delete caches by one exact pattern (`qd-pages`, `qd-assets-<16 hex or dev>`), never by the `qd-` prefix; the worker's header names the rule | Rust test pins the one pattern in all three scripts; `store()` in Node refuses a sign-in page, `data-pwa` outside `<html>`, a longer name, `text/plain`, a `203`; the kill switch case keeps three foreign caches through the kill worker and the page's clean-up |

Found on the way (`ab5e855`): `page.waitForFunction` does not await an async predicate, so `installed()` never waited for `qd-pages` and the kill switch case never waited for the registration to go; a small `until()` helper polls through `expect.poll`.

Worker size: 2 712 bytes gzip filled (`dist/manifest.json`), 2 517 before; the comments are shorter to stay under the 3 KB cap.
