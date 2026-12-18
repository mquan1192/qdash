# Art notes: the day scene

Drawn for qdash, Apache-2.0. Generator: `tools/art/day.py` (rules of every art file in [docs/mockups/h1v2/art/README.md](../../docs/mockups/h1v2/art/README.md): plain SVG, no filter, mask, blend mode, SMIL, `<style>` or text; colours are `--scene-*` custom properties with a fallback).

**Clean room.** Each landmark below was first described in words, from general knowledge of the building's shape (proportions, number of tiers, arches), and then drawn from that description as a few rectangles, polygons and curves. Nothing is traced from a photograph, an icon set, a font or another project, and no landmark carries a logo, a name or any text. The list is configuration (`[scene] landmarks`), so any one can be removed.

## Landmarks

All stand on the far bank (y 330 of the 1440 × 360 drawing) in one colour, `--scene-mark`; lighter details use `--scene-hi`. Width is the drawing's box, which `views/sky.rs` uses to place them (a Rust test checks that both sides agree). Each is at most 300 B gzip.

**Golden Gate** (`golden-gate`, 232 wide, 128 high). A suspension bridge seen from the side. A thin deck runs the full width 14 units above the water. Two towers stand 124 units apart; each is two slim legs joined by four horizontal portal beams that get closer together towards the top, on a short pier. One main cable hangs from the tower tops and sags almost to the deck in the middle; two side cables fall from the tower tops to the deck ends. Thin vertical hangers drop from the cables to the deck every 10 units. No colour of its own: the same mint as every other landmark.

**Big Ben** (`big-ben`, 32 wide, 184 high). A square clock tower. A plain shaft about 24 units wide and 100 high with two thin vertical panel lines, then a wider clock stage (30 wide, 30 high) with one round light clock face and a small pinnacle at each corner, then a belfry with two narrow light openings, then a steep pointed roof ending in a spike. The pointed roof and the wider clock stage are what make it read as this tower.

**Eiffel Tower** (`eiffel`, 96 wide, 192 high). A lattice tower drawn as a solid silhouette with curved sides. Four feet spread wide at the bottom with one large rounded arch between them; the legs curve inwards to a first platform (a wide horizontal band at a quarter of the height), continue to a smaller second platform at about half the height, then taper in a long concave curve to a small top cabin and a thin antenna. Two light horizontal lines hint at the lattice.

**Landmark 81** (`landmark-81`, 60 wide, 220 high). Ho Chi Minh City's tallest tower, the tallest shape in the scene and placed near the middle. On a low wide podium stand five square shafts side by side, like a bundle of bamboo stems of different heights: the middle one tallest, the others stepping down on either side, each with chamfered top corners. The middle shaft ends in a small pointed crown and a thin spire. Light vertical lines separate the shafts and two light horizontal bands mark the tiers.

**Cầu Rồng** (`cau-rong`, 208 wide, 53 high). Đà Nẵng's Dragon Bridge. A long flat deck on two short piers; above it a thick round-ended body rises from the deck in five arches that get lower from the head to the tail. The head is raised at the left end, facing left, with open jaws, two horns swept back and a small eye (a hole in the shape); the tail curls up at the right end. Placed under the sun by default.

**Tokyo Tower** (`tokyo-tower`, 64 wide, 172 high). A lattice tower like the Eiffel Tower but with straight sides and boxy decks, which is how the two are told apart. Straight legs with a pointed arch between them rise to a wide rectangular main deck at about half the height; a straight taper continues to a small top deck and a long thin antenna. Four light horizontal stripes across the legs and the upper part stand for its painted bands.

**Sydney Opera House** (`sydney-opera`, 152 wide, 64 high). A low building on a wide stepped platform. On it stand seven shell roofs in two groups, each shell a curved pointed shape whose tip leans to the left over its own base: a steep front edge up to the tip and a long full curve down the back. The shells overlap, the tallest in the middle of the left group and smaller ones towards the right; a thin light line along each front edge separates them.

## Layout of the overview

From back to front: low haze blocks (`--scene-far-2`), eight sparse generic towers (same colour), one row of low shophouses (nhà ống) with a few light windows (`--scene-far`), the landmarks, small round trees on the quay (`--scene-tree`), the quay wall (`--scene-near`), the river band (`--scene-river`, y 330 to 360) with light ripples (`--scene-ripple`), and the melt into the page canvas (y 340 to 360). The sun (centre 872, 96) and five flat clouds are in the sky box.

Placement (`views/sky.rs` `place`, the same rule in `day.py`): in the configured order, the row is centred on x 720; the gaps share what is left of 1300 units (x 70 to 1370), at most 150 each. Default centres: 186, 394, 534, 688, 898, 1110, 1294. A phone at the art height of 190 px keeps x ≈ 350 to 1090: the sun, Big Ben, the Eiffel Tower, Landmark 81 and Cầu Rồng.

## Slot contract (R2-PLAN § 3.1, for R2-10)

`components/scene-day.html` prints five `<svg>` boxes inside `.scene`, all with the class `scene__art scene__art--day`, the same art frame (viewBox `0 0 1440 360`, `xMidYMax slice`, the box of `.scene__art`: full width, `--art-h` high, bottom-anchored) and nothing animated inside:

| Box | Class, attribute | Shows | Page |
|---|---|---|---|
| sky | `.scene__sky` | gradient, sun, clouds | all pages (the shared back layer) |
| city | `.scene__reg[data-reg="overview"]` | haze, towers, houses, landmarks, river band | Tổng quan |
| riverside | `.scene__reg[data-reg="markets"]` | far bank, wide river, landing, two moored boats (one rower in a nón lá), water hyacinth, palms and reeds on the near bank | Thị trường |
| fields | `.scene__reg[data-reg="calendar"]` | faint skyline at the city's edge, tree line, paddy rows, raised path, two houses in bamboo, haystacks, a grazing water buffalo | Lịch & Trời |
| open sky | `.scene__reg[data-reg="news"]` | high clouds, two paper kites (diều) on long strings | Tin tức |

- `data-reg` is the id of the page's `<section class="pg">`.
- css/scene-day.css shows one region: the overview when `<html>` has no `data-page`, else the region whose `data-reg` equals `<html data-page>`. A region at rest has no transform; every other one has `transform: translateY(100%)`, which puts it under the art box, where `.scene` (`overflow: hidden`, `contain: strict`) clips it.
- R2-10 owns the motion: it sets `data-page` from the page in view and may animate `transform` (and only `transform`) of `.scene__sky` and `.scene__reg` between those two states, for example the outgoing region down and the incoming one up, the sky a few pixels for parallax. Under `reduced` and `off` the change is instant. Today `.scene` lies inside the overview section; to show a region on pages 2 to 4, R2-10 must also keep the scene in view (for example `position: fixed` behind the pages), which is a change to css/scene.css.
- The night scene (R2-04) is free to follow the same `data-reg` names so one `data-page` drives both themes.

## Actors (template `qd-actors-day`)

Each actor is its own small `<svg class="act act--NAME" data-actor="NAME">` (R2-PLAN § 2.1 rule 2). css/scene-day.css places its start box in art units, `--u` being one unit in px (the art height / 360, set on `.scene__life` by R2-10): `left: calc(50% + (x − 720) · u)`, `bottom: calc((360 − y_bottom) · u)`, `width: w · u`. The travel is in attributes, art units and milliseconds; R2-10 multiplies by `--u` and moves the box with `transform` (and `opacity` to fade in and out).

| Actor | Box (viewBox, width in units) | Start: left x, bottom y | `data-dx`, `data-dy` | `data-ms` | Note |
|---|---|---|---|---|---|
| plane | `0 0 58 20`, 58 | x −80, y 210 | 1600, 40 | 5000 | crosses the whole sky left to right, descending as planes do over the city towards the airport |
| boat | `0 0 46 26`, 46 | x 1000, y 342 | −300, 0 | 6000 | a small boat with a rower in a nón lá gliding left on the river band; fade in and out |
| birds | `0 0 60 22`, 60 | x 390, y 250 | 520, −36 | 4000 | five birds rising to the right |

At 1440 × 900 the overview's cards cover the art above y ≈ 254; the plane's track is partly behind them (R2-10 may lower it, or let the glass check skip it).

## Colours

Fallbacks are the day slot. css/scene.css tints `--scene-sky-*`, `--scene-sun*`, `--scene-cloud`, `--scene-far*`, `--scene-near`, `--scene-tree` per slot; css/scene-day.css tints the rest for dawn, golden hour, dusk and the light theme at night (dark teal shapes, warm lit details, the sun dimmed to a moon).

| Property | Day | Use |
|---|---|---|
| `--scene-mark` | `#97C7B3` | landmarks, plane |
| `--scene-hi` | `#E4F3EC` | light details: clock face, stripes, windows, walls |
| `--scene-far-2` / `--scene-far` | `#D3EBE0` / `#BBDDCE` | haze and towers / shophouses, tree line |
| `--scene-river` / `--scene-ripple` | `#D5ECE3` / `#F1F8F5` | water / ripples, reflections |
| `--scene-paddy` / `--scene-paddy-row` | `#B5DAC6` / `#A3CFB8` | rice field / its rows |
| `--scene-boat`, `--scene-hat` | `#7FB49F`, `#F1E2BC` | boats, landing / nón lá, haystacks |
| `--scene-kite`, `--scene-kite-2` | `#F2BBA7`, `#F3D894` | kites, hyacinth flowers |

## Sizes (gzip -9, rendered page with the default config, VERIFIED 18/12/2026)

Day scene (five boxes): 6.3 KB, budget 7 KB. Day actors: 0.5 KB, budget 1.2 KB. Landmarks 208 to 299 B each.
