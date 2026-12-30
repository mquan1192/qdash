# 05. Architecture (starting point; REVIEW/ARCH refines it at D0)

> History (marked 30/12/2026), not required reading: the starting point of 17/12/2026. The code and `config/example/qdash.toml` are what holds; § i18n and § Security are still the rules.

## Shape

- **One Rust binary** (`qdash`): Axum + Tokio. Serves HTML, CSS, JS, fonts and icons (embedded in the binary), and small JSON APIs.
- **Server-rendered HTML** with compile-time templates (Askama or Maud, RQ-01). The first response contains all content; JavaScript only adds interaction.
- **Front end**: plain ES modules and CSS, no framework, no bundler required (a tiny build step for hashing and compression is fine). Each feature is one module registered in one list (see 03 § Lessons 3).
- **Workspace** so other QHome apps can reuse pieces later:

```text
crates/
  qdash/          the server binary
  qdash-config/   config model + loader + validation
  qdash-data/     data jobs: status checks, feeds, prices, calendar
  qplat-web/      shared: security headers, i18n, health/version routes, asset serving
web/              templates, CSS, JS modules, icons, fonts
locales/vi/, locales/en/   Fluent files
config/example/   sample config with public URLs only
xtask/            build helpers: hashing, compression, budget checks
```

## Config

- YAML or TOML (RQ-02) in `/etc/qdash/` on the server; a sample in `config/example/`.
- Groups, cards, links, health checks, data sources; every user-facing string has `vi` and `en` (fallback `vi`).
- Validated at start; reloaded when the file changes; an invalid file keeps the last good config and logs the error.
- A one-time converter from the old Homepage YAML (`services.yaml`, `widgets.yaml`) is a nice-to-have in R1.

## Live data

- Background jobs in the binary (Tokio tasks) with an in-memory cache: service health (interval, timeout, latency), lunar day (from QMystic API), prices, news, Đu đỉnh. Each source has a TTL, a last-success time and an error state, exposed to the page.
- JSON endpoints: `/api/status`, `/api/today`, `/api/markets`, `/api/news`, and `/api/sources` for a monitor (states only). The page renders with cached values and refreshes them in the background.
- Since 1.4.0 qdash asks every publisher itself; the Python feed jobs of the old host are not needed any more (owner, 22/12/2026).

## i18n

- `/` Vietnamese, `/en/` English; `hreflang`, language switch remembered (cookie or localStorage), no flash.
- Fluent (`.ftl`) for UI strings (RQ-10). A test fails when a key exists in one language only.
- Dates, numbers and currency formatted per language (vi `1.234,5 ₫`, en `1,234.5 VND`). Lunar terms per [08-GLOSSARY](08-GLOSSARY.md).

## Security

- Strict CSP without `unsafe-inline` (nonces or hashes if needed; RQ-06), `X-Content-Type-Options: nosniff`, `Referrer-Policy: strict-origin-when-cross-origin`, `X-Frame-Options: DENY` for our pages, `Permissions-Policy`.
- Third-party iframes (Windy, TradingView) sandboxed with the minimum permissions.
- No cookies except the language/theme preference; no tracking. With sign-in on (owner, 28/12/2026; 1.9.0) also the cookies of `vendor/qid-client`: the session (`HttpOnly`, `Secure`, this host only) and `qid_sso`, which only says that a sign-in exists on `qhome.cloud`; and two short-lived ones of a sign-in under way (`__Host-qid_login_*`, `__Host-sso_nghi`).

## Assets and caching

- File names carry a content hash; `Cache-Control: public, max-age=31536000, immutable` for hashed assets; HTML short-cached.
- Pre-compressed brotli and gzip at build time.
- PWA: service worker caches the shell; data shows the last value with its age, then refreshes (RQ-09).

## Release (built by GitHub Actions, never by an agent)

1. A tag `vX.Y.Z` on `main` triggers the release workflow.
2. It builds `x86_64-unknown-linux-musl` (static), runs the tests and budget checks, writes `qdash-x86_64-linux.tar.gz` and its SHA-256.
3. It signs with minisign (key in Actions secrets) and uploads to the private release bucket (Cloudflare R2) under `qdash/vX.Y.Z/`, plus `channels/qdash.json` pointing to the latest version. It also attaches the files to the GitHub release.
4. Deployment is done by the owner's home operator, outside this repository.

Secrets live in the GitHub **Environment `release`**, which only tags `v*` may use (names only; the owner sets them): `R2_ACCOUNT_ID`, `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY`, `R2_BUCKET`, `MINISIGN_SECRET_KEY`, `MINISIGN_PASSWORD`. The release job declares `environment: release`; no other job may. The public key goes in `release/minisign.pub`. The workflow runs only on tags pushed to this repository, never on pull requests from forks. Upload with the S3 API of R2 (`https://<R2_ACCOUNT_ID>.r2.cloudflarestorage.com`, region `auto`).

## Runtime contract (what the home operator expects)

- `GET /healthz` returns 200 when ready; `GET /version` returns the version and commit.
- Config in `/etc/qdash/`, data in `/var/lib/qdash/`, logs to stdout (journald).
- Runs as an unprivileged user under systemd with a memory limit; listens on one port given by config or `QDASH_LISTEN`.
- Behind a reverse proxy that terminates TLS; trust `X-Forwarded-*` only from a configured proxy address.
