# D0 mockups: H1, H2, H3

Static HTML/CSS/JS mockups of the three design directions in [04-DESIGN-DIRECTIONS](../brief/04-DESIGN-DIRECTIONS.md). They are for choosing a direction at gate D0, not product code: R0 rebuilds the chosen one in the Rust server.

## View them

Serve this folder with any static server, then open a direction:

```bash
cd docs/mockups && python3 -m http.server 8080
# http://localhost:8080/h1/   http://localhost:8080/h2/   http://localhost:8080/h3/
```

Screenshots, motion clips and contrast receipts are in each direction's `shots/`, `clips/` and `contrast/` folders; the summary is in [../reports/D0.md](../reports/D0.md).

## Layout

```text
shared/      content (data.js, vi + en), fonts (Be Vietnam Pro, OFL), icons, QN brand kit
h1/ h2/ h3/  one direction each: index.html, style.css, app.js, 404.html, contrast/, shots/, clips/
h1v2/        the owner's revision of H1 after D0 (same contract; art/ holds its scenes, mascots and occasion pieces)
tools/       capture.mjs (screenshots, clips, metrics), contrast-render.mjs (rendered contrast check), lib.mjs (shared helpers)
```

## Demo contract (every direction implements it)

URL parameters, all optional:

| Param | Values | Default |
|---|---|---|
| `lang` | `vi`, `en` | `vi` |
| `theme` | `light`, `dark`, `auto` | `auto` (by the sun: dark before sunrise and after sunset) |
| `fx` | `on`, `off` (effects switch) | `on` |
| `state` | `ok`, `loading`, `stale`, `error`, `empty`, `offline` (applies to the "Giá trong nước" card; `offline` also shows the page-level banner) | `ok` |
| `sky` | `auto`, `dawn`, `day`, `golden`, `dusk`, `night`, `rain` (H1 uses it; H2 and H3 may tint by it) | `auto` from `now` |
| `now` | ISO time, e.g. `2026-12-17T21:30:00+07:00` | `QD.common.now` |
| `entrance` | `1` play the first-visit entrance, `0` render the final state at once | `1` |
| `reduced` | `1` behave as `prefers-reduced-motion: reduce` | follows the browser |
| `svc` | `up` (all services up), `mixed` (Ảnh slow at 820 ms, Phim down, Nhạc unknown: last check too old) | `up` |
| `occasion` | H1 v2 only: `auto` (from `now`), `none`, or one id: `tet`, `tetduonglich`, `giotohungvuong`, `thongnhat`, `vulan`, `quockhanh`, `trungthu`, `phunu`, `nhagiao`, `noel`, `mua-mua` (mascot accessory, corner decoration, one effect ≤ 3 s, none with `fx=off` or reduced motion) | `auto` |

`window.demo` (all functions return a Promise that resolves when the motion has finished):

| Call | Shows |
|---|---|
| `demo.entrance()` | replays the first-visit entrance (< 600 ms) |
| `demo.press()` | a physical press on the element marked `data-demo="press"` (first app card) |
| `demo.setTheme("light" \| "dark")` | theme change (View Transition when supported) |
| `demo.tick()` | a live number change on `data-demo="number"` (USD sell +30 đ, rolling digits, one status pulse) |
| `demo.palette(true \| false)` | opens / closes the Ctrl/⌘ K command palette (`data-demo="palette"`) |
| `demo.effects(false \| true)` | the effects switch |
| `demo.setState(name)` | switches the data card state as in `state` |
| `demo.idle(true \| false)` | idle mode (motion stops, page dims) |
| `demo.occasion(id)` | H1 v2 only: switches the occasion as in `occasion` and plays its effect once |

Elements the capture script looks for: `data-demo="press"`, `data-demo="number"`, `data-demo="palette"`, `data-demo="price-card"`.

Contrast: each direction keeps `contrast/contrast-input.json` (tokens per mode, every text / muted / status / focus pair, glass composites over the real backdrops) and the receipts written by the `q-design:web` contrast gate, `contrast/receipt-light.json` and `contrast/receipt-dark.json`.

## Content

`shared/data.js` holds every string in both languages and a snapshot of the live numbers on 17/12/2026. News headlines and the world ticker values are samples written for the mockups, not real data.
