# 07. Research questions

> History (marked 30/12/2026), not required reading: the research questions, all answered in `docs/research/`.

REVIEW/ARCH answers the questions marked D0 before BUILD starts R0, in `docs/research/RQ-xx.md` (options, evidence, decision, risks). Questions marked R0/R2 are answered when that step starts. Prefer measurements over opinions; cite sources.

| ID | When | Question |
|---|---|---|
| RQ-01 | D0 | Templates: Askama or Maud? Compile time, error quality, ease for others to edit, HTML escaping by default. |
| RQ-02 | D0 | Config format: YAML (which maintained crate?) or TOML? Validation and helpful error messages. |
| RQ-03 | D0 | Live data: which sources stay in the existing feed jobs (read their public output) and which move into qdash now? Weather source and licence, price sources (USD, SJC gold, petrol), their update frequency and failure modes. |
| RQ-04 | D0 | Drawing the sky: CSS gradients, inline SVG, or a canvas drawn once? GPU and paint cost of each at 390 and 1440 px. |
| RQ-05 | R2 | Refractive liquid glass on the Today card: SVG displacement filter vs a pre-rendered backdrop vs plain frosted. Cost on a low-end phone; fallbacks. |
| RQ-06 | D0 | Strict CSP with Windy and TradingView iframes, View Transitions and per-request nonces in server-rendered HTML. |
| RQ-07 | R0 | Budgets in CI: Playwright + Lighthouse CI on GitHub Actions; stable GPU measurement; how to keep runs deterministic. |
| RQ-08 | D0 | Service health: server-side interval checks vs on-demand with cache; timeouts; how to show "slow". |
| RQ-09 | R2 | PWA and service worker: what to cache, update strategy, how to never show very old numbers as fresh. |
| RQ-10 | D0 | i18n: Fluent (`fluent-rs`) vs simple JSON; formatting lunar dates in English; plural rules. |
| RQ-11 | R0 | Release signing: minisign vs GitHub artifact attestation (or both); verification on a host without GitHub access. |
| RQ-12 | D0 | Routing other QHome apps: should qdash also be the local router for `/khk`, `/luat`, `/chung-khoan`, or leave that to a separate proxy (Caddy) on the host? Trade-offs. |
| RQ-13 | D0 | Fonts: Be Vietnam Pro subsetting for Vietnamese, variable vs static weights, metric-compatible fallback to avoid layout shift. |
| RQ-14 | R2 | Command palette (Ctrl/⌘ K): data it searches (services, bookmarks, lunar dates, settings), keyboard and screen-reader behaviour. |
