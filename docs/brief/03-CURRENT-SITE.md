# 03. The current site: facts and lessons

> History (marked 30/12/2026), not required reading: the Next.js site that qdash replaced, measured on 17/12/2026.

Measured on the live site on 17/12/2026 unless noted. Use these as the baseline qdash must beat or match.

## Numbers

| Measure | Value |
|---|---|
| LCP | 144 ms (desktop) / 256 ms (phone profile) |
| TTFB | 19–20 ms |
| CLS | 0 |
| Server RAM (Next.js process) | ~200 MB RSS, peak 221 MB |
| Custom JavaScript | 5,547 lines in 28 source files |
| Custom CSS | 8,688 lines in 20 source files |
| `backdrop-filter` layers on screen | 12 |
| Workarounds against React re-rendering | 8 MutationObservers, 15 retry-until-ready loops, 38 timers |
| Text contrast | body 15.5:1 (dark) / 16.1:1 (light); muted 7.0 / 6.5 |
| Card surface vs canvas | 1.07:1 (dark), 1.13:1 (light): cards almost merge with the background in dark mode |

## Lessons (do not repeat)

1. **Glass is expensive when things move.** A GPU test on 04/12/2026 showed GPU load rising with each blurred layer once anything animated behind it. Keep ≤ 3 glass surfaces per view, none over moving content, none behind dense data.
2. **Looping animations cost CPU on every visitor.** An animated SVG logo on one card raised CPU from 5 % to 20 %. No infinite animation without interaction; stop everything in idle mode.
3. **Removing a feature means removing its call too.** On 17/12 a deleted script left `initLawMark()` in the start-up sequence; the ReferenceError stopped four other features for a minute. qdash: each feature is a module with one registration; tests check every registered module exists and every module is registered.
4. **Dark theme needs separation.** The audit found dark cards nearly invisible against the canvas. Lift the dark surface a step and add a top rim light.
5. **Hover-only information fails on phones.** Anything shown on hover needs a tap or focus path.
6. **The "Online" hover chip overlapped the subtitle** (audit GD-01). Design status so it never collides with text.
7. **Cloudflare caches static files for a long time.** Use content-hashed file names for every asset; never rely on purging.

## What users liked (keep the spirit)

- The sky that follows the sun, the shooting stars at night, the seasonal touches.
- The lunar calendar on the front page.
- Prices and market data at a glance without opening another site.
- The glass dock and the phone section bar (added 16/12/2026).
