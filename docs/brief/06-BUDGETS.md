# 06. Budgets and how to measure them

These are merge gates from R0 on. A PR that breaks one does not merge; raising a budget needs the owner's approval.

| Budget | Limit | Measured by |
|---|---|---|
| JavaScript shipped (compressed) | ≤ 60 KB on first load | `xtask budget` over the built assets |
| CSS shipped (compressed) | ≤ 40 KB | same |
| Fonts | ≤ 2 files on first load, subset, ≤ 80 KB total | same |
| HTML first response | ≤ 60 KB compressed | same |
| LCP | < 1.0 s on a simulated 4G phone; < 0.5 s desktop | Playwright + Lighthouse CI (RQ-07) |
| CLS | < 0.05, and 0 after the entrance | same |
| INP | < 100 ms for card press, theme switch, palette | Playwright trace |
| Server RSS | ≤ 40 MB steady, ≤ 80 MB peak | `/proc` in an integration test |
| Server response | p95 < 20 ms for `/` with warm cache | load test in CI |
| Idle GPU | ≈ the same page with effects off (± 5 %) | `gpu-scenarios` (Chromium, see below) |
| Infinite animations | 0 without user interaction | test: `document.getAnimations()` after 3 s idle |
| Glass surfaces per view | ≤ 5 (≤ 3 until 1.6.0; owner, 28/12/2026, "Kính nổi": all of them small or floating) | test counts elements with `backdrop-filter` in the viewport |
| Accessibility | axe: 0 serious/critical; keyboard path through every action | Playwright + axe |
| Contrast | text ≥ 4.5:1, large text and UI ≥ 3:1, both themes | q-design:web contrast gate |

## Effects rules

- Animate `transform` and `opacity` only; no layout-triggering properties in animations.
- Scroll effects use CSS scroll-driven animations; View Transitions for theme and language changes; both behind `@supports`, with a complete page without them.
  - Coordinator decision 20/12/2026 (R2-25b, T-096; owner may reverse): the theme and language change is instant, without a View Transition. On the first real-GPU run the cross-fade kept theme-to-pixels at 96–116 ms on desktop against the < 100 ms budget below, and an empty transition alone cost 100–146 ms of raster; without it the switch draws in 2–3 frames. Restoring the fade (for example on wide viewports only) is one function in `web/js/features/theme.js`.
- Exception, owner 22/12/2026: from 12 to 25/12 the Noel snow (`effect_lasts`) draws one canvas at up to 20 frames per second (30 until 23/12/2026) while the page is in use, so "Idle GPU" and "0 frames at rest" do not hold on those days; they hold again once the page rests, and with effects off. `document.getAnimations()` stays empty.
- No `will-change` left on permanently; no `backdrop-filter` over moving content.
- Exception, owner 28/12/2026: the header, the drop in the jump bar and the lens over an app are glass while something moves behind them, for less than a second and on small panes; the big cards are never blurred.
- `prefers-reduced-motion: reduce` → fades only; effects switch off → no decorative motion at all; idle mode → everything stops.

## GPU scenarios

The scenario runs in `tests/browser` (projects `raster-phone` and `raster-desktop`; the idea came from the old site): open the page in Chromium with GPU process metrics, record 10 s for each of: idle top, idle scrolled, hover sweep over cards, theme switch, effects off. Compare to the effects-off baseline. Store the numbers in the PR report.

- Note 21/12/2026 (R2-25e, T-103; owner decision): the theme-switch scenario is measured on the browser's real frame clock. Playwright's fake clock had made `requestAnimationFrame` a 16 ms timer, which added about 10 ms to every theme-switch figure that a real browser does not pay. The limit stays at 100 ms, from the click to the first frame on screen with the new theme, raster included; no warm-up, no pre-raster, no visual change. `QDASH_GPU_FAKE_RAF=1` brings the old method back for comparison.
- Note 30/12/2026 (1.8.2; owner, 23:14 VN: "phần đổi sáng tối bỏ qua, lâu tí ko sao"): the theme-switch limit of this scenario goes from 100 to 150 ms. The runners have no graphics card; 1.8.1 stood at the old limit too (about 110 ms on the test machine, once 101 ms on GitHub for 1.8.0), and 1.8.2 measured 80 to 143 ms. The other limits stay, also the 100 ms from a press to its answer (INP).
