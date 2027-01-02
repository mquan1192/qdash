# Scene art notes

What the drawing at the foot of every page shows, how it was made and how it is placed. Generator: `cargo xtask art` (`xtask/src/art/`): `day.rs` and `night.rs` draw the two scenes with the shapes of `brush.rs`, `life.rs` draws what stands in the yard at night, `tidy.rs` writes the paths short. `cargo xtask art --check` compares every file byte for byte.

**Clean room.** Everything is drawn for qdash (Apache-2.0). Each place and thing was first described in the words below, from general knowledge of its shape, then drawn from that description with rectangles, arcs and curves. Nothing is traced from a photo, an icon set, a font or another project. No drawing carries a logo, a maker's badge, a name or any text.

Decided by the owner on 02/01/2027: by day Vietnam from the mountains to Sài Gòn ("Dọc đất nước"), by night "a dream house in the countryside, a large one, with fields and gardens around it", with constellations, a car, a motorcycle, a dog and chickens. Both are a background: the day scene stays close to the haze, the house and the car sink into the night (the calmer of the levels he was shown). Until 1.10 the day scene was a city of seven landmarks of the world, which `[scene] landmarks` named; the key still loads and does nothing.

## Frame

One `<svg>` per theme, `viewBox="-360 0 2160 420"`, `xMidYMax slice`, class `scene__art scene__art--day` or `--night`, as wide as the screen and standing on its foot (css/scene.css). `--u` is one unit in px: `max(128 px / 420, width / 2160)`, so 280 px high at 1440, 373 at 1920, and 128 on a phone, where x 80 to 1360 of 720 ± 640 shows at 390 px. Below the cards only some 150 units over the foot are free on a wide screen, so tall things stand at the sides (x under −120 or over 1560).

- The sky's colour is not in the drawing: it is a gradient on `.scene`, one for each time of the day.
- Nothing in a drawing is animated. What moves are the actors, each a small `<svg>` of its own.
- No filter, mask, blend mode, `<style>`, text or SMIL. A large shape has a flat colour where that is enough: Chromium paints a shape with a gradient again on every restyle that reaches it.
- The server prints the drawing of its theme into `.scene` and the other one into `<template id="qd-scene-alt">` (`web/templates/components/scene.html`), inert until the first switch.
- A scroll changes nothing of it (owner, 19/12/2026). On the last page and the 404 page the whole scene rises by the footer's height; `--scene-foot` carries the water or the fields on below it.

## Day scene

Left to right along one water (its line at y 372, the foot at 420). The places are mirrored in the water at two fifths of their height.

| Place | x | Description it was drawn from |
|---|---:|---|
| Terraced fields | −360 to −80 | a steep round hill cut into ten steps, each a band of young rice with a light edge, in three greens; three small houses on stilts under steep thatched roofs, a few round trees |
| Hạ Long | 40 to 290 | four limestone islands with steep sides and lumpy tops, a cap of leaves with a ragged lower edge, shade on the left, cracks on the near ones; two junks with two ribbed sails each, the far one smaller and sailing left |
| Tháp Rùa, Hà Nội | 392 | a small tower of three storeys, each narrower than the one below, with arched openings and a low curved roof, on a low green isle |
| Khuê Văn Các, Hà Nội | 500 | four square pillars carry a red wooden pavilion with a round window of eight rays, under two tiled roofs with lifted corners |
| Thiên Mụ pagoda, Huế | 584 | an eight-sided tower of seven storeys, each a little narrower, with a door and a narrow tiled eave, and a small finial |
| Ngọ Môn, Huế | 674 | a broad stone base with five gates, the middle one highest, and a long pavilion with two tiers of tiled roofs on it |
| Cầu Rồng, Đà Nẵng | 886 | a flat deck on piers; a golden body swings through it in five waves that get lower from head to tail, the head raised with an open jaw |
| Chùa Cầu, Hội An | 1092 | a wooden bridge with a roof on three stone arches, the roof a little higher in the middle |
| Chăm towers | 1246 | three square brick towers of different heights, steps of smaller storeys on each, pointed tops, a door with a pointed arch |
| Bến Thành market, Sài Gòn | 1420 | a long low hall with a tiled roof; in its middle a square tower with a clock face on the front |
| Landmark 81 | 1600 | a bundle of square shafts like bamboo stems, the middle one highest, the others stepping down, a thin spire |
| Bitexco | 1680 | a slim tower that bulges like a lotus bud and leans to a point, a round deck standing out at two thirds of its height |

Between them: low isles with round trees, coconut palms, plain towers behind Sài Gòn. Behind them: two ranges of hills that are high in the north-west and low elsewhere, with banks of haze. In front: two sampans, one with a rower in a nón lá and one with a woven roof, short light strokes on the water, dark banks with reeds and palms at the lower corners, a few far birds.

Colours are the `--sc-*` properties of `web/css/scene-day.css`, one set for each time of the day (dawn, day, golden hour, dusk, and the light theme at night). `.sc-nt` (stars, lamps, lit windows) shows from dusk on, `.sc-dy` (the birds) goes at night.

## Night scene

One palette, written into the drawing (`COLOURS` in `night.rs`). The horizon is at y 336, the ground line of the house at 382, the foot at 420.

| Part | x | Description it was drawn from |
|---|---:|---|
| Bamboo | −360 to −150, 20, 1215 | clumps of seven stalks that fan out from one root, the tips drooping, narrow leaves along the upper half; two clumps drawn once and placed at several sizes |
| Paddies | both sides | one sheet of still water with rows of young rice and crooked dikes; two haystacks (a dome on a pole) and a buffalo lying down, its horns swept back |
| Vegetable beds | 290 to 470 | long beds with round plants in rows, beans on a trellis of poles |
| The house | 714 | two storeys under hipped tile roofs: in the middle a gable with a round window, an arched door and a balcony, a veranda along the front with an arched double door, a low wing on each side, a chimney, a glasshouse at the right end; windows of four panes, about half of them lit |
| The yard | 460 to 760 | a drive of pale stone with two lamp posts; a boxy off-road car of three rows, long and upright, with a dark roof and a rack on it; a tall touring motorcycle with a beak, a flat boxer engine, side cases and wire wheels; a village dog sitting, its tail curled |
| Lotus pond | 800 to 1000 | an oval pond with a landing stage, round leaves and a few flowers |
| Orchard and coop | 1000 to 1150 | round trees with fruit; a small wooden coop with a lit door, a rooster, a hen and four chicks |
| Banyan | 1672 | a short thick trunk, a broad crown of round masses, roots hanging straight down, a swing; a string of small lamps to the palm beside it |

Behind: two ranges of hills, a line of trees, four far thatched houses of three rooms with one light each.

**Constellations** (`.sao`, `scene-night.css`): Bắc Đẩu (the Big Dipper), Thiên Hậu (Cassiopeia), Lạp Hộ (Orion) and Bọ Cạp (Scorpius) in their real shapes, in the side gutters, from 1760 px only (narrower they would lie behind the cards). Their stars are always there, faint. The lines and a pale gold light are a second `<svg>` (`.sao__l`) that `web/js/features/scene.js` fades in for a few seconds.

## Actors

Each is a small `<svg>` in `<template id="qd-actors-day">` or `qd-actors-night`, cloned into `.scene__life` for one flight and removed after it. `--x`, `--y` are the left and bottom edge of its box in units of the drawing, `--w` and `--h` its size (`web/css/scene-day.css`, `scene-night.css`; `css/life.css` turns them into px). The first comes 25 to 35 s after load, then one every `[scene] life_gap_s` (60 to 180 s), only under full motion, on a visible page, where its whole track is open sky. On a phone the cards cover every track, so none plays there.

| Actor | Theme | Motion |
|---|---|---|
| plane | day | 300 units from Hội An towards Sài Gòn, climbing 16, 3.2 s; from 1900 px beside the cards, 165 units over Sài Gòn. Narrower, only the news page leaves its track open |
| boat | day | 300 units to the left on the water, from Hội An to Cầu Rồng, 6 s |
| birds | day | 420 units to the right over the water, 4 s |
| fish, then ripple | night | an arc of 20 units over the pond, 1.2 s; a ring where it falls back, 0.9 s |
| duck | night | 70 units along the pond, 4 s |
| star | night | falls 94 units to the lower left over the fields, 0.9 s; from 1900 px beside the cards, over the banyan. Narrower, only the news page leaves its track open |
| flies | night | five fireflies over the orchard light up once, 3 s |
| stars | night | one constellation lights up; every second turn, so about one in four minutes |

## Sizes

gzip -9 of the partial without its comment, 02/01/2027: day scene 9.0 KB, night scene with the constellations 13.1 KB, actors 0.4 and 0.7 KB. The budget is the page's: 60 KB for the HTML (`tests/budgets.json`).
