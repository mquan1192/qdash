# Scene art notes

Generators, slot contracts and clean-room notes for the hero art (R2-PLAN § 2.1). Every shape is drawn for qdash from the descriptions below; nothing is traced from a photo, an icon set or another project. Each scene has its own section.

## Night scene (R2-04)

`tools/art/night.py` writes `web/templates/components/scene-night.html` and `actors-night.html`; `--check` compares both byte for byte, `--svg DIR` writes the overview's view as one standalone drawing. Sizes (gzip -9, template comment left out): scene 5.3 KB (18.0 KB raw; R1 drawing 7.3 KB), actors 0.7 KB (2.0 KB raw).

### Layers

Three `<svg class="scene__art scene__art--night sn sn--LAYER">` elements, in this order, all with `viewBox="0 0 1440 360"`, `preserveAspectRatio="xMidYMax slice"` and the box of `.scene__art`. They paint their overflow (`.sn { overflow: visible }`); `.scene` clips.

| Layer | Holds | Width drawn (art units) |
|---|---|---|
| `sn--sky` | sky gradient, 72 stars in three brightness steps, the moon and its ring slot | 0 to 1710 |
| `sn--far` | hills, tree line, far palms; the news page's sky (a soft Milky Way band and 34 more stars, x ≥ 1450) | 0 to 2340 |
| `sn--near` | fields, rows and dikes, and every thing of the four page parts | 0 to 3240 |

Nothing inside a layer is animated. Moving a layer is a transform on its `<svg>` element.

### Page regions (slot contract for R2-10)

The viewBox (x 0 to 1440) is the overview. Page `k` (0 overview, 1 markets, 2 calendar, 3 news) is shown by moving each layer left by `f × 600 × k` art units:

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

The moon stays in view on every page (sky layer, screen x 860, 770, 680, 590). Its light on the water is drawn where it falls with these offsets: pond x 860, river 1370, paddies 1880 and 2390. Other factors or steps keep the regions but move the reflections off the moon.

Under `reduced` and `off` nothing moves; the layers stay at page 0 (or jump without a transition).

### Moon

Centre (860, 82), radius 25, in the sky layer (`views/sky.rs` `MOON`; the generator's `MX`, `MY`, `MR`). Per request the server prints:

- `scene.moon_path`: the lit part (`moon_path`, waxing lights the right side), in `<path id="qdn-lit">`; the disc, a `<use>` of it, and the maria clipped to it;
- `scene.moon_glow`: `0` at new moon, else `0.3 + 0.7 × lit fraction`; it is the opacity of the halo, of the dark disc and of every moonlight glint on the water, so a new moon leaves no glow and no light on the pond.

The Rust test `views::sky::tests::the_moon_is_drawn_at_its_real_phase` checks new moon, first quarter, full moon and last quarter at the instants qplat-astro computes for December 2026 to January 2027.

**Trung thu ring slot**: `<use class="sn-ring" href="#trungthu-ring" x="795" y="17" width="130" height="130"/>`, centred on the moon (side 2.6 × its diameter), under the glow and the disc. It draws only while the page holds the symbol `#trungthu-ring` (viewBox `-50 -50 100 100`) of the Trung thu decoration (`tools/art/decos.py`, R2-05); on other days the reference is empty and draws nothing.

### Actors (`actors-night.html`)

Each a small `<svg class="na na--NAME">`, `aria-hidden`, inside `<template id="qd-actors-night">`. `css/scene-night.css` places the box: bottom-left corner at art point (`--x`, `--y`) of the near layer, `--w` × `--h` art units, with `--u` (life.css) or `var(--art-h) / 360`. Actors live in `.scene__life`; give it the near layer's transform so these coordinates follow the page.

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
