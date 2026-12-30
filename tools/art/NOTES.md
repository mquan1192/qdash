# Scene art notes

Generators, slot contracts and clean-room notes for the hero art (R2-PLAN § 2.1). Every shape is drawn for qdash from the descriptions below; nothing is traced from a photo, an icon set or another project. Each scene has its own section.

## Day scene (R2-03)

Drawn for qdash, Apache-2.0. Generator: `cargo xtask art` (`xtask/src/art/day.rs`; Python until 1.4.0) (rules of every art file in [docs/mockups/h1v2/art/README.md](../../docs/mockups/h1v2/art/README.md): plain SVG, no filter, mask, blend mode, SMIL, `<style>` or text; colours are `--scene-*` custom properties with a fallback).

**Clean room.** Each landmark below was first described in words, from general knowledge of the building's shape (proportions, number of tiers, arches), and then drawn from that description as a few rectangles, polygons and curves. Nothing is traced from a photograph, an icon set, a font or another project, and no landmark carries a logo, a name or any text. The list is configuration (`[scene] landmarks`), so any one can be removed.

### Landmarks

All stand on the far bank (y 330 of the 1440 × 360 drawing) in one colour, `--scene-mark`; lighter details use `--scene-hi`. Width is the drawing's box, which `crates/qdash/src/views/sky.rs` uses to place them (a Rust test checks that both sides agree). Each is at most 300 B gzip.

**Golden Gate** (`golden-gate`, 232 wide, 128 high). A suspension bridge seen from the side. A thin deck runs the full width 14 units above the water. Two towers stand 124 units apart; each is two slim legs joined by four horizontal portal beams that get closer together towards the top, on a short pier. One main cable hangs from the tower tops and sags almost to the deck in the middle; two side cables fall from the tower tops to the deck ends. Thin vertical hangers drop from the cables to the deck every 10 units. No colour of its own: the same mint as every other landmark.

**Big Ben** (`big-ben`, 32 wide, 184 high). A square clock tower. A plain shaft about 24 units wide and 100 high with two thin vertical panel lines, then a wider clock stage (30 wide, 30 high) with one round light clock face and a small pinnacle at each corner, then a belfry with two narrow light openings, then a steep pointed roof ending in a spike. The pointed roof and the wider clock stage are what make it read as this tower.

**Eiffel Tower** (`eiffel`, 96 wide, 192 high). A lattice tower drawn as a solid silhouette with curved sides. Four feet spread wide at the bottom with one large rounded arch between them; the legs curve inwards to a first platform (a wide horizontal band at a quarter of the height), continue to a smaller second platform at about half the height, then taper in a long concave curve to a small top cabin and a thin antenna. Two light horizontal lines hint at the lattice.

**Landmark 81** (`landmark-81`, 60 wide, 220 high). Ho Chi Minh City's tallest tower, the tallest shape in the scene and placed near the middle. On a low wide podium stand five square shafts side by side, like a bundle of bamboo stems of different heights: the middle one tallest, the others stepping down on either side, each with chamfered top corners. The middle shaft ends in a small pointed crown and a thin spire. Light vertical lines separate the shafts and two light horizontal bands mark the tiers.

**Cầu Rồng** (`cau-rong`, 208 wide, 53 high). Đà Nẵng's Dragon Bridge. A long flat deck on two short piers; above it a thick round-ended body rises from the deck in five arches that get lower from the head to the tail. The head is raised at the left end, facing left, with open jaws, two horns swept back and a small eye (a hole in the shape); the tail curls up at the right end. Placed under the sun by default.

**Tokyo Tower** (`tokyo-tower`, 64 wide, 172 high). A lattice tower like the Eiffel Tower but with straight sides and boxy decks, which is how the two are told apart. Straight legs with a pointed arch between them rise to a wide rectangular main deck at about half the height; a straight taper continues to a small top deck and a long thin antenna. Four light horizontal stripes across the legs and the upper part stand for its painted bands.

**Sydney Opera House** (`sydney-opera`, 152 wide, 64 high). A low building on a wide stepped platform. On it stand seven shell roofs in two groups, each shell a curved pointed shape whose tip leans to the left over its own base: a steep front edge up to the tip and a long full curve down the back. The shells overlap, the tallest in the middle of the left group and smaller ones towards the right; a thin light line along each front edge separates them.

### Layout of the overview

From back to front: low haze blocks (`--scene-far-2`), eight sparse generic towers (same colour), one row of low shophouses (nhà ống) with a few light windows (`--scene-far`), the landmarks, small round trees on the quay (`--scene-tree`), the quay wall (`--scene-near`), the river band (`--scene-river`, y 330 to 360) with light ripples (`--scene-ripple`), and the melt into the page canvas (y 340 to 360). Seven flat clouds are in the sky box. Owner, 20/12/2026: no sun any more, and the frame is 360 units wider on each side (x −360 to 1800, the sides drawn from their own seed so the middle is unchanged), so a wide screen shows the scene smaller than its width (css/scene.css `--u` = max(art height / 360, width / 2160), `--art-h` about two thirds of R2's).

Placement (`crates/qdash/src/views/sky.rs` `place`, the same rule in `day.rs`): in the configured order, the row is centred on x 720; the gaps share what is left of 1300 units (x 70 to 1370), at most 150 each. Default centres: 186, 394, 534, 688, 898, 1110, 1294. A phone at the art height of 128 px keeps x ≈ 170 to 1270: the Golden Gate's tower, Big Ben, the Eiffel Tower, Landmark 81 and Cầu Rồng.

### Slot contract (R2-PLAN § 3.1; R2-10, R2-01b)

`web/templates/components/scene-day.html` prints two `<svg>` boxes, both with the class `scene__art scene__art--day`, the same art frame (viewBox `-360 0 2160 360`, `xMidYMax slice`, the box of `.scene__art`: full width, `--art-h` high, bottom-anchored) and nothing animated inside:

| Box | Class | Shows |
|---|---|---|
| sky | `.scene__sky` | gradient, clouds |
| city | `.scene__city` | haze, towers, houses, landmarks, river band |

- Owner 19/12/2026: the background stays still; on a scroll only the cards change. The city is the one ground of every page. R2-03 drew three more regions, one per later page (a riverside for Thị trường, rice fields for Lịch & Trời, an open sky with kites for Tin tức); R2-10 hid them and R2-01b dropped them from the generator (the day scene went from 6.3 to 3.5 KB gzip in every first HTML). `git show c58dde6^:tools/art/day.py` still draws them.
- `web/templates/components/scene.html` (R2-01b) chooses: the drawing of the server's theme (`data-theme-auto`) goes into `.scene`, the other one into `<template id="qd-scene-alt">` just before it, inert (parsed, never styled or painted). It joins the sky in the same task as the first theme that needs it: `boot.js` (a MutationObserver, only when the first theme is not the server's: a stored choice, or a stored page opened later; the template comes first, so it is in place before the server's drawing, hidden, is parsed) or `web/js/features/theme.js` (a switch, Auto at sunset or sunrise, another tab). Both drawings then stay; css/scene.css shows the theme's one. Without script the server's theme is the page's, and so is the drawing.
- Do not paint a shape of the scene with a gradient (`url(#…)`) where a flat colour does: Chromium repaints such a shape on every style recalculation that reaches it, and one repaint re-rasters the whole fixed `.scene` layer (about 2 ms at 390 × 3). Today the sun's glow, the melt and the night's halo and Milky Way use gradients; they stay cheap only because nothing restyles the whole page any more (R2-01b removed the last `body:has()` and a `:root[data-page] … > :first-child` rule; keep `:has()` subjects off `body` and `:root`, and give every rule that depends on an attribute of `<html>` that changes after load a class, id or tag in its last compound, or Chromium restyles the whole document).

### Backdrop and frames (R2-10, both scenes)

`.scene` is `position: fixed` under the pages (`z-index: -1`; the overview section is no stacking context), one screen large, so the pages slide over it and a scroll repaints nothing of it. The sky's colour on `.scene` is one flat `--scene-sky-top` above the scene band (owner, 21/12/2026: cheaper theme switch) and a gradient within it (`--scene-sky-top`, mid, low), and the gradient rect of each sky drawing (`#qd-dsky`, `#qdn-sky`) is hidden, so the sky frame can move. `--u` (registered `<length>`, on every child of `.scene`) is one art unit: `max(art height / 360, width / 1440)`. Two frames, both `--art-h` high:

- **ground** (the day city, night far and near layers, ground actors): stands on `--foot`, the screen's foot on a wide screen, 8 px over the section bar on a phone (`bar + safe area + 8 px`);
- **sky** (`.scene__sky`, `.sn--sky`, the plane, the birds, the shooting star): on a wide screen 0.18 art heights lower than the ground frame (the moon at about y 680 at 1440 × 900, clear of the cards of pages 2 to 4, whose free band starts near y 500 to 625); on a phone it hangs from `--sky-top: 42px` and moves 93 units left (`--sky-dx`), so the sun or the moon stands at about (220, 85), between the header and the Today card, left of the mascot; on the 404 page it hangs under the header (`hdr + 8 px`) above the card.

On a phone the moon is then off its drawn reflections; they lie behind the cards there. The scene is still: no region change, no pan, no transition on a page change; the night drawing shows its first screen (page offset 0) on every page. `<html data-page>` (features/scene.js) still names the page in view, for the decoration only. The occasion decoration (`.deco`, css/occasion.css) is part of the backdrop: the phone garland at the left of the strip (hidden off the overview), the corners on the screen's foot from 1100 px; the Trung thu ring symbol is printed by `web/templates/components/deco.html` on Trung thu.

### Actors (template `qd-actors-day`)

Each actor is its own small `<svg class="act act--NAME" data-actor="NAME">` (R2-PLAN § 2.1 rule 2). css/scene-day.css gives its start box in art units (`--x`, `--y` = left and bottom edge, `--w`); css/life.css turns them into px with `--u` and puts the box in its frame: `left: calc(50% + (x − 720) · u)`, `bottom: calc(frame foot + (360 − y_bottom) · u)`, `width: w · u`. The travel is in attributes, art units and milliseconds; R2-10 multiplies by `--u` and moves the box with `transform` (and `opacity` to fade in and out).

| Actor | Box (viewBox, width in units) | Start: left x, bottom y | `data-dx`, `data-dy` | `data-ms` | Note |
|---|---|---|---|---|---|
| plane | `0 0 58 20`, 58 | x −80, y 120 (phone 56) | 1600, 40 | 5000 | crosses the whole sky left to right, descending as planes do over the city towards the airport |
| boat | `0 0 46 26`, 46 | x 1000, y 342 | −300, 0 | 6000 | a small boat with a rower in a nón lá gliding left on the river band; fade in and out |
| birds | `0 0 60 22`, 60 | x 390, y 200 (phone 150) | 520, −36 | 4000 | five birds rising to the right |

The plane and the birds belong to the sky frame, the boat to the ground frame. Where the cards cover a track (the overview at 1440, most of a phone) the scheduler skips the actor (R2-10).

### Colours

Fallbacks are the day slot. css/scene.css tints `--scene-sky-*`, `--scene-sun*`, `--scene-cloud`, `--scene-far*`, `--scene-near`, `--scene-tree` per slot; css/scene-day.css tints the rest for dawn, golden hour, dusk and the light theme at night (dark teal shapes, warm lit details, the sun dimmed to a moon).

| Property | Day | Use |
|---|---|---|
| `--scene-mark` | `#97C7B3` | landmarks, plane |
| `--scene-hi` | `#E4F3EC` | light details: clock face, stripes, windows, walls |
| `--scene-far-2` / `--scene-far` | `#D3EBE0` / `#BBDDCE` | haze and towers / shophouses, tree line |
| `--scene-river` / `--scene-ripple` | `#D5ECE3` / `#F1F8F5` | water / ripples, reflections |
| `--scene-boat`, `--scene-hat` | `#7FB49F`, `#F1E2BC` | the boat actor and its rower's nón lá |

### Sizes (gzip -9, rendered page with the default config, VERIFIED 18/12/2026; day scene 19/12/2026)

Day scene (sky and city): 3.5 KB, budget 7 KB (five boxes before R2-01b: 6.3 KB). Day actors: 0.5 KB, budget 1.2 KB. Landmarks 208 to 299 B each.

## Night scene (R2-04)

`xtask/src/art/night.rs` draws `web/templates/components/scene-night.html` and `actors-night.html`; `cargo xtask art --check` compares every drawing byte for byte, `--svg DIR` writes the standalone views. Sizes (gzip -9, template comment left out): scene 5.3 KB (18.0 KB raw; R1 drawing 7.3 KB), actors 0.7 KB (2.0 KB raw).

### Layers

Three `<svg class="scene__art scene__art--night sn sn--LAYER">` elements, in this order, all with `viewBox="-360 0 2160 360"` (owner, 20/12/2026: the wide frame; no moon, no moonlight on the water since then), `preserveAspectRatio="xMidYMax slice"` and the box of `.scene__art`. They paint their overflow (`.sn { overflow: visible }`); `.scene` clips.

| Layer | Holds | Width drawn (art units) |
|---|---|---|
| `sn--sky` | sky gradient, 72 stars in three brightness steps, the moon and its ring slot | 0 to 1710 |
| `sn--far` | hills, tree line, far palms; the news page's sky (a soft Milky Way band and 34 more stars, x ≥ 1450) | 0 to 2340 |
| `sn--near` | fields, rows and dikes, and every thing of the four page parts | 0 to 3240 |

Nothing inside a layer is animated. Moving a layer is a transform on its `<svg>` element.

### Page regions (slot contract for R2-10)

Unused since 19/12/2026 (owner: the background stays still, R2-10 shows page 0 on every page); kept as the drawing's layout. The viewBox (x 0 to 1440) is the overview. Page `k` (0 overview, 1 markets, 2 calendar, 3 news) is shown by moving each layer left by `f × 600 × k` art units:

| Layer | f | Page 1 | Page 2 | Page 3 |
|---|---:|---:|---:|---:|
| near | 1 | −600 | −1200 | −1800 |
| far | 0.5 | −300 | −600 | −900 |
| sky | 0.15 | −90 | −180 | −270 |

In pixels: `translateX(calc(-1 * f * 600 * k * var(--s)))`, where `--s` is the slice scale `max(box width / 1440, art height / 360)`. `var(--art-h) / 360` equals it while the box is no wider than four art heights (true at 390 and 1440; at 1920 × 1080 the width decides: 1.33 against 1.11). One way to get the exact value in CSS: `.scene { container-type: size }` and `--s: max(100cqw / 1440, var(--art-h) / 360)`.

What each page shows (near-layer x of the window centre; a 390 phone sees about ±370, a 1440 screen ±693):

| Page | Centre | Part |
|---|---:|---|
| overview | 720 | lũy tre, haystack, the house with the warm window, a coconut palm, the pond with the bamboo bridge and two resting ducks |
| markets | 1320 | the river from the horizon to the foot, a sampan at the left bank, water coconut on the right bank |
| calendar | 1920 | paddies with dikes running to a point on the horizon, young rice as dashed rows, a field hut on stilts, a scarecrow in a nón lá |
| news | 2520 | the ground drops, the sky opens: Milky Way band and more stars (far layer), a lone banyan and a palm |

Owner, 20/12/2026: the night sky has no moon and the water no moonlight; the moon of the day is on the Today card (see Moon below).

Under `reduced` and `off` nothing moves; the layers stay at page 0 (or jump without a transition).

### Moon

Removed from the sky by the owner on 20/12/2026: the moon of the day is drawn small beside the date on the Today card (`web/templates/components/today-moon.html`, `crates/qdash/src/views/today.rs`), its lit part from `views::sky::moon_path` at the real phase, with a tooltip of its phase, lit share and next full moon. The Rust test `views::today::tests::the_card_moon_is_drawn_at_its_real_phase` checks new moon, first quarter, full moon and last quarter at the instants qplat-astro computes for December 2026 to January 2027. On Trung thu the card's moon wears the ring (`<use class="tmoon__ring" href="#trungthu-ring">`, the symbol printed by `web/templates/components/deco.html`).

### Actors (`actors-night.html`)

Each a small `<svg class="na na--NAME">`, `aria-hidden`, inside `<template id="qd-actors-night">`. `web/css/scene-night.css` places the box: bottom-left corner at art point (`--x`, `--y`) of the near layer, `--w` × `--h` art units, turned into px by css/life.css with `--u`. Actors live in `.scene__life`, which does not move, at their default place on every page (the scene is still, so the *Other places* column is unused). The star is placed in the sky frame.

| Class | Box | Default place | Motion (R2-10) | Other places |
|---|---|---|---|---|
| `na--fish` | 16 × 10, head right | pond, (872, 330) | arc up about 24 and right about 20, 1.2 s; then `na--ripple` | river (1420, 344) |
| `na--ripple` | 30 × 6 | (866, 335) | scale from 0.3 to 1 and fade | river (1414, 349) |
| `na--duck` | 22 × 14, facing right, wake behind | (872, 338) | right about 90 along the pond, 4 s | river (1300, 352) to the right |
| `na--star` | 100 × 34, head bottom-left | (400, 70) | along (−94, 30), fade the tail, 0.9 s | any clear sky; keep 120 away from the moon |
| `na--flies` | 60 × 30, five fireflies | by the bamboo, (432, 274) | fade in and out once, 3 s | river bank (1500, 318), banyan (2800, 300) |

### Colours

Fallbacks in the drawing; each can be set as `--sn-NAME` (the sky's top stop reads `--scene-sky-top`, shared with `.scene`'s gradient). sky `#070A09` / `#0A110F` / `#122019`; star `#CFC8B3`; moon `#EDE5CF`, maria `#CFC5A8`; hills `#101A17`, tree line `#0C1512`; field `#0B1411`, rows `#18261F`; water `#0E1A19`, bank `#24352E`; plants `#1E2F28`; house `#1A2823`, roof `#24352D`, door `#0E1613`, moonlit rim `#3E5248`; window `#E9B86E`; wood `#2A3A32`; hay `#232B22`; duck `#1B2824`, beak `#5A5038`; firefly `#C9CB8C`. No `#000` anywhere.

Brightness, measured on the drawing alone (relative luminance of the brightest pixel): the moon 0.785 on every page and phase it is lit; at new moon the window, 0.527; the brightest star 0.47.

### Clean-room notes

- **Lũy tre**: a clump of ten stalks fanning out from one root like a fountain, the outer ones shorter, each tip drooping outwards; narrow leaves hang in alternate pairs along the upper half. One symbol, placed eight times at different scales, some mirrored.
- **House**: a three-bay village house, about four times as wide as its wall is tall; a tiled roof as tall as the wall with eaves overhanging both sides and the ridge ends lifted a little; a door in the left bay, one window with three wooden bars in the right bay, a low plinth. Moonlight catches the ridge and the right slope.
- **Haystack (đống rơm)**: a dome as wide as it is tall with a short pole on top.
- **Coconut palm**: a slim trunk bending right, six fronds from the crown, two drooping on each side and two rising.
- **Bamboo bridge (cầu tre)**: one bamboo deck pole sagging across the water, a handrail on four posts, crossed bamboo legs (an X) under the deck.
- **Ducks**: resting on the water, a rounded body with a raised tail, a round head on a short neck, a small bill; a thin moonlit line on the back.
- **Sampan**: a shallow hull with raised ends and an arched woven roof (mui) over the middle, a pole leaning against it, a mooring post on the bank.
- **Water coconut (dừa nước)**: five long fronds arching from the waterline.
- **Field hut (chòi canh)**: a small platform on four stilts under a steep thatched roof.
- **Scarecrow (bù nhìn)**: a pole with a crossbar, a shirt, a conical nón lá.
- **Banyan (cây đa)**: a short thick trunk, a broad crown of six overlapping round masses, a few aerial roots hanging straight down.
- **Milky Way**: two soft ellipses of starlight (radial gradients, no blur) along a diagonal, with small faint stars gathered along them.
