# R2-09: art and visual review of R2 so far

Reviewer: independent, read-only (no product file changed; `git status` clean after the run). Date 19/12/2026. Branch `claude/project-thread-fzj5tw`, build `target/test-hooks/debug/qdash`.

## Method

- Own screenshots with Playwright (helpers `cap.mjs`, `cap2.mjs` in this folder), servers started as `startQdash()` does, config `config/example/qdash.toml`, seed `fresh`.
- Sizes 390 × 844 (DPR 2), 1440 × 900, 1920 × 1080. Light by day (10:12), light at night and dark (22:40), vi and en, four pages; light at dawn, golden hour and dusk (1440, overview and news); Tết 2027 (light and dark), Trung thu 2027, Noel 2026 with the effect at 0.7 s, 1.5 s and at rest; mascot horse and goat; scene actors through `data-test-life` on every page at the three sizes (84 frames, decisions logged from `qd:life`).
- The browser clock was fixed to the server's instant (`page.clock.setFixedTime`), otherwise the client picks the sky slot from the real hour.
- Labels: VERIFIED = measured here, OBSERVED = seen in a screenshot here, INFERRED, NOT CHECKED.

Limits of this run:
- Outside hosts are blocked, so the Windy map and the TradingView ticker are empty frames. Their real look is NOT CHECKED.
- The night server reads a seed that is fresh at 10:12, so night shots show "Chưa có dữ liệu thời tiết" and "Cũ · 12 giờ" badges. That is the fixture, not a finding.
- Software rendering, no real OLED panel, no real phone. Hắc đạo day pill, rain look, the 404 page, reduced motion and effects off: NOT CHECKED.

## Counts

BLOCKING 0 · MAJOR 3 · MINOR 7 · NIT 4

## MAJOR

### M1. Light theme at night: page headings are unreadable (contrast 1.18:1)

- Screenshots: `crop-1440-lightnight-headings.png`, `1440-lightnight-vi-calendar.png`, `-markets.png`, `-news.png`, `sheet-390-pages.png` (columns 2 and 3).
- What: with theme Light after sunset (`data-theme="light"`, `data-sky="night"`) the sky becomes dark navy, but the section titles "Lịch & Thời tiết", "Thị trường", "Tin tức" and their collapse chevron keep the dark ink of the day. VERIFIED on the 1440 news shot: title `#0e1e18` on `#182b37`, ratio 1.18:1; chevron at most 1.92:1. Same at 390 and in English. Dawn, golden hour and dusk are fine (`sheet-1440-light-slots-news.png`).
- Why it matters: 02-CONTRACT keeps text contrast ≥ 4.5:1 in both themes, and a budget failure blocks a merge. Anyone who pins Light sees it every evening. The contrast receipt (30/30 PASS, T-073) did not cover this slot.
- Fix: in the `:root[data-theme="light"][data-sky="night"]` block of `web/css/tokens.css` (line 113) give the text that sits straight on the sky (page title, chevron, rule) a light ink, for example the ivory of the dark theme, or put the title on a small surface chip. Add the slot `light + night` (and dusk) to the contrast gate for every text node whose background is `.scene`.

### M2. At 1440 × 900 the sun and the moon are never on the first screen, and elsewhere the moon is cut by a card edge

- Screenshots: `1440-lightday-vi-overview.png`, `1440-dark-vi-overview.png`, `crop-1920-dark-moon-sliver.png` (from `1920-dark-vi-overview.png`), `sheet-1440-dark-pages.png` (Thị trường: a slice of the moon between the two card rows), `occ-1440-trungthu-dark-rest.png`.
- What (OBSERVED): on the overview and the calendar page at 1440 × 900 the cards cover the whole sky; only about 110 px of ground shows at the foot. The sun and the moon are behind the Shortcut card. At 1920 × 1080 the moon shows as a white stub about 100 × 60 px between the Shortcut card and the Đu đỉnh card, which reads as a rendering fault. On Thị trường at 1440 the same stub appears between the rows. On Trung thu the full moon and its lantern ring, the centre of that occasion, are hidden at 1440.
- Why it matters: the chosen direction is "Bầu trời nhà mình"; 01-VISION asks that the sky match the real hour and that a visitor understands the page in three seconds. On the owner's main desktop size the sky is not there on the first screen, and the phase-correct moon (R2-04, tested at four instants) is not seen. A half-hidden moon is the opposite of "small details matter".
- Fix: place the sun/moon where the layout is open instead of a fixed art point. At 1440 the band right of the Đu đỉnh card (x 1090 to 1410, y 750 to 870) is free on the overview; at 1920 the band under the cards is free. Give the sky frame a per-breakpoint offset (as the phone already has `--sky-dx`, `--sky-top`) and add a browser check: on every page and at 1440 and 1920, the disc is either fully visible or fully covered, never cut. Alternative: let the overview cards end 150 px higher at ≥ 1440 so that the horizon band holds the disc.

### M3. The scene's "life" never plays on most of the screens the owner uses

- Evidence (VERIFIED, `qd:life` log of this run, each actor requested once per page):

| Size | Tổng quan | Lịch & Thời tiết | Thị trường | Tin tức |
|---|---|---|---|---|
| 390 | plane, birds, star (boat, fish, duck, fireflies covered) | none | none | none |
| 1440 | none | none | none | all seven |
| 1920 | boat, fish, duck, fireflies (plane, birds, star covered) | same | same | all seven |

- Screenshots: `sheet-life-1440-day.png`, `sheet-life-1440-night.png`, `sheet-life-390.png`, `life-*.png`.
- What: the "covered" rule is right, but the tracks were drawn for an open sky that the layout v3 and R2-L4 cards now fill. At 1440 × 900 three of four pages, including the first screen, never show an actor, by day or night. No shooting star at all at 1440 or 1920 outside the news page.
- Why it matters: the owner asked for "now and then a short fun animation" by day and "occasional shooting stars" and small life (fish, ducks) at night. On the desktop first screen this wish is not met; the scheduler silently drops every candidate.
- Fix: give each actor one or two alternative tracks in the bands that stay open: the foot band at 1440 (boat and duck already fit if the ground frame's open strip is used; a low short plane or bird track right of the Đu đỉnh card), and a short star track in whichever sky rectangle is free. Simplest: let the scheduler measure the largest free rectangle of sky and of water once per page and scale the track into it. Add a spec row: at 1440 on the overview, at least one day actor and one night actor report `played: true`. M2's fix (an open band) helps this one too.

## MINOR

### m1. Night actors are close to invisible

- Screenshots: `sheet-life-night-crops.png`, `sheet-life-390.png` (third panel).
- What (OBSERVED): the shooting star at its full-opacity part of the flight is a thin grey line barely above the sky (dimmer than the fixed stars); the swimming duck is dark on dark water and overlaps the two resting ducks, so it reads as a third still duck; frame difference for the fish is at most 4/255 at 1440. Fireflies read well.
- Why: "more stars; occasional shooting stars" should be noticed without searching; OLED rules limit glare, not a 0.9 s streak.
- Fix: star head in the star colour `#CFC8B3` at full opacity with a tail fading to 0; give the duck and the fish the moonlit rim colour `#3E5248` on their back and a lighter wake; start the duck away from the resting pair.

### m2. Bright cream plates are the largest light area of the night page

- Screenshots: `crop-1440-dark-pill-brokers.png`, `1440-dark-vi-overview.png`.
- What (VERIFIED): broker and tool plates are `#ded8cb`, relative luminance 0.69, eleven tiles in a row; the AI plates beside them are dark (`#2a3833`). The moon is 0.785 on 25 units. The two plate styles in one card look inconsistent.
- Why: "gentle, suited to OLED", low-saturation night; the eye goes to the tools row, not to Today.
- Fix: keep a light plate (the logos need it and must stay unchanged) but dim it at night to about luminance 0.45 (for example `#b9b3a6`) or shrink it to a pad just around the logo; use one plate rule for all Shortcut tiles.

### m3. Near-white cards at day

- Screenshot: `1440-lightday-vi-overview.png`.
- What (VERIFIED): QHome and Shortcut cards are `#f8fcfa` (luminance 0.965) and fill about half of the first screen; the Today glass is `#e8f7f1`, the canvas `#b8dccd`.
- Why: "soft mint, never glaring (no pure-white page)". Not pure white, but the right column is the brightest half of the screen and looks cooler than the Today card beside it.
- Fix: bring solid cards to about `#eef8f3`, the Today glass tone; keep text contrast.

### m4. Occasion corner decoration is mostly hidden at 1440

- Screenshots: `occ-1440-tet-light-fx1500.png`, `occ-1440-trungthu-dark-rest.png`, `occ-1440-noel-dark-rest.png`.
- What (OBSERVED): the left corner sits behind the Today card and the price strip; what shows is a flower or a cut star lantern at the card edge and scraps under the strip. The right corner reads well.
- Why: decorations should look placed, "the small details matter".
- Fix: from 1100 to about 1700 px show only the right corner (it has a free band), or hang the left piece from the top bar as the phone garland does.

### m5. Large empty area in the QHome card at 1440 and 1920

- Screenshots: `1440-lightday-vi-overview.png`, `1920-lightday-vi-overview.png`.
- What (OBSERVED): nine tiles occupy the left 40 % of the card; the right 60 % and a 60 px band under each row are empty, while the sky behind is hidden (M2).
- Why: the "wow" first screen spends its largest open surface on nothing. The owner wants Tiện ích to grow, so room for growth is right, but not this much today.
- Fix: size the card to its content and let the sky show in the freed band, or centre the two groups side by side; the grid still wraps when apps are added.

### m6. Đu đỉnh zone title is cut to "Đu đỉ…" when the stale badge shows

- Screenshot: `crop-1440-dark-overview-foot.png`.
- What (OBSERVED): with "Mới", the age and "Cũ · 12 giờ" in one line, the zone's own name and the age are ellipsed.
- Why: every state must be designed; the name is the only label of the zone.
- Fix: never shrink the name; drop the age text first, or move the stale badge to the second line.

### m7. Embed frames are white boxes when the embed does not load

- Screenshots: `sheet-1440-dark-pages.png`, `sheet-1440-lightday-pages.png`.
- What (OBSERVED with outside hosts blocked): the Windy frame (about 390 × 220 px) and the ticker frame are pure white rectangles on the dark page. T-075 reports a dark Windy placeholder; it did not show in this state. The loaded state is NOT CHECKED.
- Why: a white block is the worst case on OLED at night, and it is what an offline or blocked visitor sees.
- Fix: give the iframe element a dark `background` and `color-scheme: dark` in the dark theme and keep the placeholder until the frame's `load` event; check with the embed host blocked.

## NIT

- n1. The warm window of the night house shows as two yellow bars between the price strip and the Đu đỉnh card at 1440 (`crop-1440-dark-overview-foot.png`); it looks like a pause symbol. Shift the house 30 units or let the cards meet.
- n2. Clouds are cut by card edges at 1920 (`1920-lightday-vi-overview.png`, x 150 and x 1600 to 1800, y 770). Move those two clouds into the open band.
- n3. The VPBank Securities wordmark is about 35 px wide in its plate and cannot be read (`crop-1440-pill-brokers.png`); the name "VPBS" under it carries the identification, so this is acceptable. Do not enlarge it past the plate.
- n4. Eiffel Tower and Tokyo Tower are the same height and tone and stand near each other at 1440; the straight sides and stripes do tell them apart at full view, less so when only the tips show between cards.

## Clean room and logos

- `tools/art/NOTES.md`: every landmark (7) and every countryside object has a description in words written before drawing, a statement that nothing is traced, no text or logo on a landmark, colours and sizes listed. Present and specific. OBSERVED in the drawings: flat single-colour silhouettes consistent with the notes.
- `web/icons/SOURCES.md`: source, commit or fetch date, licence and modification per file; mascots stated as drawn for qdash. Broker logos: source vnlogos commit `55e9b2f`, "no licence, trademarks", identification use stated.
- Broker logos on the page (OBSERVED, `crop-1440-pill-brokers.png`): only in the Shortcut card on each broker's own link, unchanged colours, in a 44 px plate (mark about 35 to 40 px wide), smaller than the QHome brand and the app icons. This meets "identification at modest size". NOT CHECKED: byte identity with upstream (no network).
- Not verified by me: that no art was derived from a GPL source; the notes say so and nothing in the drawings suggests otherwise (INFERRED).

## What works well

- The day skyline in full view (`crop-1440-day-skyline.png`): seven landmarks, each recognisable at a glance (Golden Gate, Big Ben, Eiffel, Landmark 81, Cầu Rồng, Tokyo Tower, Sydney Opera House), evenly spaced, one mint tone, not crowded. Dawn, golden hour and dusk tints are calm and distinct.
- The night village (`crop-1440-night-village.png`): bamboo, house with the warm window, haystack, pond with bridge and ducks, sampan, a phase-correct moon; near-black canvas `#040706`, no pure black or white. It is the strongest piece of R2.
- Cards at night stand out without glare: surface `#212d29` on canvas `#040706`, 1.42:1, with a thin rim.
- Mascot (`sheet-mascots.png`): cute, fully visible above the Today card at 390 and 1440, horse before Tết and goat after, outfits (Tết scarf, mai flower and red envelope, Santa hat, star lantern) read at 50 px.
- Phone first screen (`390-lightday-vi-overview.png`, `390-dark-vi-overview.png`): sun or moon between header and Today card, compact Today card, price strip, all apps; readable, nothing clipped, diacritics intact.
- Hoàng đạo mark: a small gold pill with a star beside the lunar date; fits the card in both themes.
- Đu đỉnh on the overview: about the area of four tiles, warning kept, "Mới" dot only; modest.
- Tết effect (`occ-1440-tet-light-fx1500.png`): mai flowers fall once and leave the page clean; the garland on the phone clears the moon and the card.
- English pages are complete and fit the same boxes.
