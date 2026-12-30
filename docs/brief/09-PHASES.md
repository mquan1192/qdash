# 09. Phases and gates

> History (marked 30/12/2026), not required reading: the phases D0 to R2, all done with v1.0.0 (21/12/2026).

"Owner gate" = stop, report in Vietnamese, wait for the owner. Everything else runs on without asking.

| Step | Tier (see 10-TEAM § 3) | Work | Done when | Owner gate |
|---|---|---|---|---|
| D0-A | T1 | Research D0 questions, `docs/research/ARCHITECTURE-D0.md` | Every D0 question answered with a decision | — |
| D0-B | T2 + T3, T1 review | Feature list completed from the live site; mockups H1, H2, H3 (390/1440, light/dark, vi/en), motion clips, contrast receipts | REVIEW polish score ≥ 8 for each mockup | **Choose a direction** |
| R0 | T2+ | Workspace, config, templates, theme, i18n skeleton, one group of cards in the chosen direction, CI on PRs (fmt, clippy, test, budgets, Playwright + axe) with auto-merge, Dependabot, release workflow up to a dry run without secrets | Builds in CI; budgets measured; REVIEW no BLOCKING | — |
| R1 | T2 + T3 | Every item of 02-CONTRACT in both languages; data jobs; all states (loading, stale, error, empty, offline); 404 | Contract checklist 100 %; axe clean; REVIEW no BLOCKING | — |
| R2 | T2+, T1 review | Entrance, sky, glass, micro-interactions, command palette, PWA, idle mode, effects switch, polish pass | Budgets green; GPU scenarios recorded; polish ≥ 8; REVIEW no BLOCKING | **Watch the demo video, approve v1.0.0** |
| v1.0.0 | coordinator | Tag `v1.0.0`; Actions builds, signs, uploads | Release files present with signature | Owner's home operator deploys (outside this repo) |
| After | — | Fixes from the trial on the real host | — | — |

## Reports

At each gate: a Vietnamese summary in the PR body, plus `docs/reports/<step>.md` with screenshots (390 and 1440 px, both themes, both languages), measurements, open risks, and what was not checked (real phones, Safari, Firefox, if not run).
