# R0 security review: web surface

Reviewer: fresh-context security reviewer, tier T1 (Fable 5.2). Read-only: no product code was edited, nothing was committed. Date: 2026-12-18. Tree: `ee48a7e` plus the uncommitted work of the other R0 sessions.

Scope: `crates/qplat-web/src/{security,proxy,ops,i18n,fmt,assets}.rs`, `crates/qdash/src/{serve,routes/*,views/*,hooks,state}.rs`, `web/templates/**`, `web/js/boot.js`, `web/js/core/*.js` (and `features/{lang,theme,status}.js` where they touch the cookie or server data), `crates/qdash-data/src/{http,health}.rs`. Config validation (`qdash-config`) was read only where it feeds this surface.

Labels: **VERIFIED** = I ran it; **OBSERVED** = I read it in the code or a file; **INFERRED** = reasoning from the code, not run.

How it was checked:

- `cargo test -p qplat-web -p qdash -p qdash-data --locked`: all suites pass (VERIFIED).
- The debug binary (disk mode) and the local release binary (embedded mode) were run on `127.0.0.1` only, with a copy of `config/example/qdash.toml` whose hosts were changed to `*.qhome.invalid`, so no check left the machine. Probes: `curl`, raw sockets, a config with hostile text values.

## Counts

| Severity | Count |
|---|---|
| BLOCKING | 0 |
| MAJOR | 1 |
| MINOR | 5 |
| NOTE | 9 |

## MAJOR

### M1. The listener has no time or size limits per connection

`crates/qdash/src/serve.rs:147-151` (`axum::serve` with its defaults), `:65` (2 worker threads).

`axum::serve` sets no header read timeout, no idle timeout, no connection cap and keeps hyper's default header buffer (about 400 KB per connection).

VERIFIED on loopback:

- A request with unfinished headers was still open after 25 s and after 61 s; a connection that sent nothing was still open after 10 s; 900 idle connections were accepted.
- 300 connections, each holding one unfinished 380 KB header: RSS went from 15,5 MB to 130 MB and stayed there for more than 60 s. The budget is 40 MB steady and 80 MB peak, and the proposed hard limit is 96 MB (ARCHITECTURE-D0 § 10), so under systemd `MemoryMax` this is an OOM kill.
- `POST /api/csp-report` with `Content-Length: 100` and one body byte was held open for more than 20 s (no body read timeout).
- A single 200 KB header line is accepted (`200 OK`); only the header count is limited (150 headers → `431`).

Failure scenario: any client that reaches the listen port directly (the port bound to a LAN or container address because the TLS proxy runs on another host, or a proxy that streams instead of buffering) takes the dashboard down with a few hundred sockets and about 100 MB of traffic, or holds every file descriptor with idle sockets. Behind a buffering proxy on the same host with `listen = "127.0.0.1:…"` the attack does not reach qdash (INFERRED); the proxy is outside this repository, so the binary cannot rely on it.

Suggested fix: serve with `hyper_util::server::conn::auto::Builder` (already in the tree) instead of `axum::serve`: `http1().timer(TokioTimer::new()).header_read_timeout(10 s)`, `max_buf_size` 16 to 32 KiB, a `Semaphore` around `accept` (for example 256 connections), and a total request timeout (10 s) so a slow body cannot hold a task. Add a test that an unfinished request is closed and a note in the operator section that `listen` stays on loopback.

## MINOR

### m1. A reload does not apply `trusted_proxies`, and says nothing

`crates/qdash/src/serve.rs:89` and `:133` (the list is parsed once and attached as an `Extension`), `crates/qdash-config/src/reload.rs:168-177` (`needs_restart` names only `listen` and `data_dir`).

Failure scenario (INFERRED from the code): the operator removes or replaces a proxy address; the log says `config reloaded`; the old address is still trusted until a restart, so a host at that address can keep choosing the client address the CSP report rate limit sees. The reverse case (a new proxy is not trusted) puts every visitor in one rate bucket.

Suggested fix: keep `TrustedProxies` behind a swap handle like `PolicyHandle` and replace it in `AppState::apply`, or add `trusted_proxies` to `needs_restart` so the log says a restart is needed.

### m2. Anyone can blind the CSP report log

`crates/qplat-web/src/security.rs:384` (`MAX_KINDS = 256`), `:500-517` (`record`), `:379-380` (global bucket 200, then 2 per second).

- The `seen` table never forgets. 256 distinct (directive, origin) pairs fill it; one client may send 20 reports at once and each `application/reports+json` body carries up to 32 pairs, so one burst from one address is enough. After that every new real violation is logged as `other/other` until the process restarts (INFERRED).
- Six or seven addresses sending at their steady rate (one report each 3 s) use the whole global refill of 2 per second, so real reports get `429` (INFERRED).

VERIFIED parts: the per-client limit works (requests 21 to 23 from one client got `429`); a forged left part of `X-Forwarded-For` does not give a new bucket; a blocked URL with a query and a line break was logged as `https://evil.example` only, so there is no log injection and no path or query in the log.

Suggested fix: accept only known CSP directive names (a fixed list) instead of any `[a-z-]{1,40}`; give `seen` a lifetime (clear it hourly, or drop the least recent pair); keep a small reserve of the global bucket for origins on the page's own policy.

### m3. `check-config` accepts URLs that stop `serve`

`crates/qdash-config/src/validate.rs:622-643` (`https_origin`: a port is 1 to 5 digits; a label may end with `-`) against `crates/qplat-web/src/security.rs:315-350` (`origin`: the port must parse as `u16` and not be 0; no label may start or end with `-`).

VERIFIED: with `action = "https://www.google.com:99999/search"`, `qdash check-config` prints `ok`, then `qdash serve` exits with code 1 (`form-action: "https://www.google.com:99999": bad port`). On a reload the same file is "not applied" (OBSERVED, `serve.rs:116`), so the fault shows only at the next restart: the service does not come back.

Suggested fix: one origin function for both crates, or let `validate` build the `Policy` sources so that both commands fail the same way with a config error (exit code 2).

### m4. Nothing proves that a release build is free of the test hooks

`crates/qdash/Cargo.toml:32`, `crates/qdash/src/serve.rs:77,190,203`, `.github/workflows/release.yml:95`.

Today the state is right: the feature is not a default, `release.yml` builds `-p qdash` with no `--features` (OBSERVED), and the local release binary holds no `QDASH_TEST_` string (VERIFIED with `strings`). But it holds by convention only. A later `--all-features` or `--features test-hooks` in the release job (or a workspace-wide feature unification) would ship a binary whose check URLs and clock can be set by environment variables and whose HTTP client accepts plain `http://` to loopback.

Suggested fix: a step in `release.yml` after the build that fails when `strings "$BIN"` contains `QDASH_TEST_`; and, if the browser harness can use a debug build, `#[cfg(all(feature = "test-hooks", not(debug_assertions)))] compile_error!(…)` in `hooks.rs`.

### m5. Every unknown path costs a full render and a brotli pass

`crates/qdash/src/routes/pages.rs:67-115`, `crates/qplat-web/src/assets.rs:441-475` (`compressed`, quality 5, run on the async worker).

VERIFIED on the release binary, one keep-alive connection: `GET /x<n>` with `Accept-Encoding: br` 1,56 ms per request (58 KB page, 15 KB sent); `GET /` 2,30 ms; without compression 0,16 ms; `/api/status` 0,17 ms. Nothing is cached (`no-store` on the 404) and qdash has no request rate limit.

Failure scenario: a scanner or a single client asking for random paths at a few hundred requests per second fills both worker threads with compression; pages and the health scheduler share those threads (INFERRED).

Suggested fix: keep the 404 page small (it now carries both sky scenes), or cache the compressed 404 body per language and second; a request rate limit at the proxy is the other half and belongs in the operator notes.

## NOTE

- **n1. CSP is as designed (VERIFIED).** The page header is `default-src 'none'; script-src 'self' 'sha256-…'; style-src 'self'; …; base-uri 'none'; frame-ancestors 'none'; require-trusted-types-for 'script'; trusted-types qdash-sw; report-uri …; report-to csp`: no `unsafe-inline`, no `unsafe-eval`, no nonce. The SHA-256 of the bytes between `<script>` and `</script>` in the served page equals the header's hash in both disk and embedded mode. The page has exactly three `<script>` elements (bootstrap, module, JSON island), no `style=` and no `on…=` attribute. `xtask lint` rejects `</script`, `<!--` and CR in `boot.js` (OBSERVED, `xtask/src/lint.rs:415-425`). Two remarks: `'self'` also covers the apps under the reserved prefixes on the same origin (known, RQ-06 Risk 3); and `trusted-types qdash-sw` names a policy no code creates before R2, so `trusted-types 'none'` would be tighter until then (`state.rs:45`).
- **n2. Other headers (VERIFIED).** HTML: `nosniff`, `Referrer-Policy: strict-origin-when-cross-origin`, `X-Frame-Options: DENY`, COOP `same-origin`, CORP `same-site`, `Permissions-Policy`. Everything else (JSON, assets, plain 404, 405, redirects): `default-src 'none'; frame-ancestors 'none'` and `nosniff`. `Cross-Origin-Resource-Policy` would do more on `/api/*` and the assets than on documents; consider `same-origin` there (`security.rs:215-231`). No `Strict-Transport-Security`: assigned to the TLS proxy by ARCHITECTURE-D0 § 8, which this review cannot see.
- **n3. `/sw.js` policy is chosen by path only** (`security.rs:300`, `:221`). Until R2 the path answers the designed HTML 404, which then gets the service worker policy instead of the page set (VERIFIED: `404 text/html`). Harmless (the policy is stricter), but the 404 page there is unstyled; choose by path and content type.
- **n4. Trusted proxy parsing (VERIFIED by tests and by probe).** Forwarding headers are ignored unless the TCP peer is listed; the chain is read right to left, a malformed hop stops at the last trusted address, IPv4-mapped peers are normalised, IPv6 clients share a /64 bucket. `ClientIp.https` is parsed but used nowhere, which is right: no URL, redirect or cookie decision depends on it. Config accepts single addresses only (`validate.rs:133`) while `proxy.rs` also parses networks, `0.0.0.0/0` included; if networks ever reach config, warn on very wide ones.
- **n5. Host and redirects (VERIFIED).** The only redirects are `302 /en/` (cookie) and `308 /en/`, both fixed relative paths. `Host: evil.example`, `X-Forwarded-Host`, an absolute request URI and `//evil.example/` change nothing; no request value appears in any page (the 404 page does not echo the path or the query). `hreflang` links come from `public_origin`. No open redirect.
- **n6. Language cookie (OBSERVED, `web/js/features/lang.js:10`).** `qdash_lang=<en|vi>; Path=/; Max-Age=31536000; SameSite=Lax`, plus `Secure` on https; set by script, so not `HttpOnly`; the server accepts only `en` and `vi` (`pages.rs:128-141`). It has no `__Host-` prefix, so a sibling subdomain or a same-origin app can set it; the only effect is the language redirect. The `302` is `private, no-store` with `Vary: Cookie` (VERIFIED).
- **n7. Escaping (VERIFIED).** A config with `</script><script>alert(1)</script><!-- \" ' & U+2028 <img src=x onerror=alert(2)>` as app name, place name and maintainer passed `check-config`; in `/`, `/en/` and the 404 page the count of `<script>` elements stayed 3, no raw `<script>alert` or `<img` appeared, attribute values were entity-escaped, and the JSON island parsed, held no `<` and wrote U+2028 as `\u2028`. `|safe` is used twice, on `boot` and `island` (`base.html:11,35`); every `href` and `src` from config is `https://` only (`validate.rs:603`), so no `javascript:` URL can be configured. Scripts write with `textContent` and `setAttribute("title" | "aria-label")` only. One nit: `svc.state in counts` (`status.js:31`) is true for inherited names such as `constructor`; use `Object.hasOwn`.
- **n8. Assets, caching, errors (VERIFIED).** Embedded mode looks a URL up in a table, so there is no path to traverse; unhashed names, `/assets/js/boot.js` and `manifest.json` answer 404. Disk mode (debug builds only) refused `..`, `%2e%2e`, `%2f`, a backslash, `%00`, an empty segment and `templates/`; it follows symlinks and serves any other file under `web/` (for example `css/order.txt`), which is acceptable for a developer build. Hashed assets are `immutable`; pages `no-cache`; `/api/status`, `/version`, `/healthz`, 404 and 405 are `no-store`. Error bodies are `not found`, `method not allowed`, `internal error`; `/api/status` carries ids, states, times and a failure class (`dns`, `tls`, `connect`, `timeout`, `status`), never a URL or error text. `/version` gives the exact version and commit to anyone; the source is public, but the operator may prefer to keep it behind the proxy. The `308` and the method router's `405` have no `Cache-Control`.
- **n9. Outbound HTTP and repository content.** `GET` only, `https://` only, credentials in a URL refused, redirects never followed (hyper client, `Location` unread), TLS checked by rustls against the system roots, connect limit 3 s, total limit per request, body cap (1 MiB kept, 64 KiB read and dropped for health), 4 checks at a time (OBSERVED in `http.rs`, `health.rs`; the crate tests for plain http, credentials, a non-TLS server and the limits pass, VERIFIED). Plain `http://` to loopback needs `allow_loopback_http`, which is set only when the hook list is not empty, and that list is always empty without the feature (`serve.rs:77,202-208`). Targets come from config only; there is no filter for private addresses, by design (the operator may point a check at one), so the config file is the trust boundary. Repository scan (tracked files, `tests/fixtures`, `tests/browser/lib`, `xtask/src/harness.rs`): no RFC 1918 or CGNAT address outside two unit-test literals (`10.0.0.1`, `10.0.0.0/33`), no `.lan` / `.internal` host name, no hypervisor or router name, no token, key or password (VERIFIED by `git grep`); only public `*.qhome.cloud` names appear.

## Not checked

- Browser behaviour: no `securitypolicyviolation` run, Trusted Types enforcement in a real engine, or the cookie in a browser (the Playwright job is R0-14).
- The reverse proxy, TLS, HSTS and Cloudflare settings (private, outside this repository).
- `store.rs`, `hub.rs`, `source.rs` and the release scripts, beyond what the scan above covers.
- The release binary was the local `target/release/qdash`, not a CI artefact.

## Verdict

No blocking finding. The parts that decide whether a visitor can run script or steer the server are sound and were confirmed by running them: a hash-only CSP with Trusted Types that matches the served bootstrap byte for byte, correct escaping of hostile config text in HTML and in the JSON island, fixed relative redirects that ignore `Host`, forwarding headers honoured only from a listed peer, table-based asset serving, generic error bodies, `no-store` on `/api/status`, and an outbound client that speaks verified https only and follows no redirect. The one item to fix before R0 is declared done is M1: the listener has no header timeout, buffer limit or connection cap, and 300 half-open requests took the process to 130 MB, above its own memory limit; the fix is local to `serve.rs`. The five minor findings (proxy list not reloaded, CSP report log can be blinded, two origin validators that disagree, no build-time proof that test hooks stay out of a release, uncached compressed 404) are robustness and hardening work that can follow in R0 or early R1 without changing the design.

## Fixes

Worker T2 (Opus 5.5), 2026-12-18, uncommitted on `claude/project-thread-fzj5tw`. Checks: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, `cargo deny --locked check` (advisories, bans, licenses, sources ok; the `windows-sys` duplicate warning was there before), `cargo xtask lint`: all pass (VERIFIED).

| Finding | Fix | Regression test | State |
|---|---|---|---|
| M1 | `serve::listen` replaces `axum::serve`: hyper `http1::Builder` with `TokioTimer`, header read timeout 10 s (hyper also uses it as the keep-alive idle timeout), `max_buf_size` 32 KiB (a longer head gets `431`), a `Semaphore` of 256 connections around `accept`, and a 10 s limit on each request (handler and body read; then `408` with `Connection: close`). `ConnectInfo<SocketAddr>` is inserted by hand; drain on `SIGTERM` uses hyper-util `GracefulShutdown`, at most 5 s. No new crate: `hyper` (`server`), `hyper-util` (`server`, `server-graceful`) and `tower-service` were already in the tree through axum; `Cargo.lock` only gains three lines in the `qdash` entry. | `crates/qdash/tests/listen.rs` (loopback, 0,6 s): a half-open head and a silent socket are closed after the timeout; a head four times the buffer gets `431` without being read; a slow body gets `408`; a third client waits for a slot when the cap is 2 | VERIFIED |
| m1 | `trusted_proxies` added to `needs_restart`, so a reload logs `config: trusted_proxies change(s) need a restart`; the example config says so next to the key | `a_trusted_proxy_change_needs_a_restart` in `crates/qdash-config/tests/reload.rs` | VERIFIED |
| m2 | The `seen` table remembers when each pair was last seen: when full, pairs older than 1 h go first, then the least recently seen, so a new real pair always gets its own line. Directive names come from a fixed list of CSP directives (else `other`). The last 50 tokens of the global bucket serve only a client whose own bucket is full (quiet for a minute), so clients at their steady rate cannot push a visitor's first report to `429`; one client alone takes 20 at most | `a_flood_of_made_up_reports_cannot_hide_a_real_one` (20 bodies of 32 made-up pairs from one address, then a real report is logged by name; 1 h ageing), `steady_clients_cannot_drain_the_reserve` (12 clients for a minute at twice the refill; a new client still gets in) in `security.rs` | VERIFIED |
| m3 | `state::check_policy` builds the page policy with `qplat_web::security::Policy::new`, the check `serve` runs; `check-config` and `serve` both call it before anything else and exit 2 with every problem | `check_config_and_serve_refuse_the_same_origins` in `crates/qdash/tests/cli.rs` (`:99999` port: both exit 2, `bad port`) | VERIFIED |
| m4 | Step "No test hooks" in the `build` job of `release.yml`, after the static check: fails when `$BIN` contains `QDASH_TEST_` | Local run of the same `grep -qaF`: the release binary passes; a release build with `--features test-hooks` would fail the step. The step itself in GitHub Actions: NOT RUN | VERIFIED locally |
| m5 | The rendered and compressed 404 page is cached per language, content coding and second, and only for the config it was made from (`NotFoundCache` in `routes/pages.rs`) | `not_found_is_rendered_once_per_second_and_language` in `crates/qdash/tests/pages.rs` (40 br requests alternating `vi` / `en`, each decoded and checked for its `lang`; at most 3 renders per second) | VERIFIED |

M1 measured as in the review (release binary, loopback, config hosts on `*.qhome.invalid`, `VmRSS` from `/proc`), VERIFIED:

| Probe | Before (release binary built before the fix) | After |
|---|---|---|
| 300 connections, each an unfinished 380 KB head | 7,4 → 123,0 MB, all 300 still open after 14 s | 7,6 → 7,7 MB; every connection answered `431` and closed at once |
| 300 connections, each an unfinished 20 KB head (under the buffer) | 7,5 → 18,6 MB, all 300 still open after 14 s | 7,4 → 16,3 MB; 256 accepted, closed after 10 s, the other 44 then accepted and closed; 0 open after 26 s, 15,8 MB |
| 200 KB header line | `200 OK` (review) | `431`, closed |
| `POST /api/csp-report`, `Content-Length: 100`, 1 byte sent | open > 20 s (review) | `408` after 10,0 s, closed |
| Socket that sends nothing | open > 10 s (review) | closed after 10,0 s |
| `GET /x<n>`, `Accept-Encoding: br`, one keep-alive connection, 500 requests (m5) | 1,41 ms (`vi`), 1,47 ms (`en`) | 0,05 ms, 0,05 ms |
| `SIGTERM` after one request | | exit 0 after 4 ms |

Not done: the operator note that `listen` stays on loopback (the operator documents are private); the `compile_error!` guard in `hooks.rs` (the browser harness may build a release binary with `test-hooks`); a request rate limit at the proxy (outside this repository).
