# R2 demo clips (R2-22, T-097)

Four clips of the real page, recorded by `tests/browser/demo.sh` (about 2.5
minutes on a machine without a GPU): Playwright's recorder (WebM), the
test-hooks build, the example config with the seeded data moved to each clip's
day, the health checks answered by the mock upstream, the server clock fixed
at the clip's instant. Nothing leaves the machine. A pointer dot and a tap
ripple are drawn in the recording only (`tests/browser/demo/pointer.mjs`).
The captions below are the ones the player page shows (in Vietnamese).

Committed here: WebP stills (phone: 390 px at scale 2, so 780 px wide;
desktop: 1440 px) and one short highlight per clip (`highlight-N.webm`, about
1 MB together; made by `tests/browser/demo/publish.sh`). The full clips
(`clip-1.webm` to `clip-4.webm`, 2.7 to 3.7 MB each) and `index.html`, the
player that plays them in order with captions, are in `target/demo/`
(ignored by git) and in the CI artifact `qdash-demo-<sha>`.

Software rendering: Chromium in a container has no GPU, so frames can drop
where there is glass or many moving parts. These clips were recorded that
way. A local run on a laptop with a GPU looks smoother.

## Clip 1: phone, light, Tết 06/02/2027 10:12 (33 s)

| Stills | `clip-1-entrance-390`, `clip-1-palette-390`, `clip-1-dark-390` |
|---|---|
| Highlight | `highlight-1.webm`: the first 6 s |

Opens on the morning of the first day of Tết: the 2027 goat in the Tết
outfit, the greeting, the mai petals once. A held press on an app tile (let go
away from it, so nothing opens). Two swipes with the blocks revealing; the
bottom bar to Lịch & Thời tiết, Thị trường, Tin tức and back. The palette:
"tet" finds Tết without the tone marks. Then the control sheet, theme Tối.

## Clip 2: phone, dark, ordinary night 21:30 (39 s)

| Stills | `clip-2-night-390`, `clip-2-stale-390`, `clip-2-scenery-390` |
|---|---|
| Highlight | `highlight-2.webm`: scenery mode with the shooting star |

The open sky Today with the moon (first quarter, 54 %) and the stars. The Today block
expanded: the weather is 90 minutes old, so it carries the "Cũ · 1 giờ"
badge. The cards on the dark sky. Scenery mode (Ngắm cảnh) once: the cards
fade, the village shows, a shooting star and a jumping fish (the test
sequence `star@21,fish@26`). Five idle minutes (the browser clock is moved):
motion stops and the page dims; a tap wakes it. Effects switched off in the
control sheet.

## Clip 3: desktop, light, ordinary day 10:12 (36 s)

| Stills | `clip-3-entrance-1440`, `clip-3-markets-1440`, `clip-3-english-1440` |
|---|---|
| Highlight | `highlight-3.webm`: the markets page and a price rolling |

The open sky Today with the sun, the landmark band at the foot and the plane
(`plane@6`). The pointer moves over the cards (hover light). One wheel notch
per page: Lịch & Thời tiết, Thị trường (left Đu đỉnh and the three prices,
right the ticker frame; it cannot load offline, so its empty placeholder
shows), Tin tức. On the markets page a new USD value comes in and its digits
roll. Ctrl K: a date ("24/12" finds the day), then a command ("toi" runs
Tối, so the clip ends in dark). The EN chip: the whole page in English.

## Clip 4: desktop, dark, Christmas Eve 24/12 20:00 (32 s)

| Stills | `clip-4-entrance-1440`, `clip-4-glass-1440`, `clip-4-offline-1440` |
|---|---|
| Highlight | `highlight-4.webm`: the reload from the worker, server gone |

The two Christmas trees in the scene band, snow once, the mascot in the
Santa hat. Glass on the header, the Today block and the search dialog (the
palette typed with "gi"). The reduced-motion pass: pages change by fade
only. Then the server is stopped and the browser goes offline: the reload
opens from the worker's store with the offline bar and the age of each value.

## Where the clips differ from R2-PLAN § 6

- Clip 1: the tile press is held and let go away from the tile, so no app
  opens. The theme is changed in the control sheet: the phone header has no
  theme chip.
- Clip 2: the idle dim is reached by moving the browser clock (five minutes),
  not by waiting. The stale badge is the weather's, in the expanded Today block.
- Clip 3: the "landmarks" are the band of cities at the foot of the page
  (the landmark list of the example config), not an animation of their own.
  The palette's command row is the theme command; the clip ends in dark.
- Clip 4: the garland of lights hangs only on phones (under 1100 px); on
  desktop the Noel decoration is the two trees in the scene band, which is
  what this clip shows. The offline pass comes last so the clip ends on it;
  the reduced-motion pass comes before it.
- Not shown in any clip: the 360 px layout, the Trung thu decoration, rain,
  the ticker frame with real content (it needs the network).
