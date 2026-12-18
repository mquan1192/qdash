# H1 v2 art: scenes, mascots of the year, accessories, decorations

Licence: Apache-2.0, drawn for qdash. Every shape here was drawn for this repository; nothing is traced or copied from other art, fonts or projects.

Why: the owner's D0 choice for H1 v2 ([04-DESIGN-DIRECTIONS](../../../brief/04-DESIGN-DIRECTIONS.md) § "Owner choice at D0", points 3 to 6): day = Ho Chi Minh City in soft mint, night = gentle countryside for OLED screens, a cute mascot of the zodiac year instead of bé Mây, and Vietnamese occasions.

## Rules every file follows

- Plain SVG, no raster, no `filter`, no blur, no masks, no blend modes, no SMIL, no `<style>`, no `<script>`, no `<title>`. The page labels and animates from outside (one effect on load, ≤ 3 s, then still; nothing with effects off or reduced motion).
- Every file has `aria-hidden="true" focusable="false"`: the art is decorative and holds no text, so there is no text contrast to check. The page must keep its own text on solid or glass surfaces, never directly on art.
- Colours are CSS custom properties with a fallback in presentation attributes, `fill="var(--name, #HEX)"`. They take effect only when the SVG is **inlined** in the page (server-rendered, as [RQ-04](../../../research/RQ-04.md) recommends). Loaded through `<img>` or `background-image`, the fallbacks are used.
- Coordinates are rounded to one decimal at most.
- Internal ids (gradients, pattern, symbol) start with `qd-` or the file name so they do not collide. The scenes share the layer ids `sky`, `far`, `near`: inline **one scene at a time**. Mascots share `body`, `eyes`, `acc`: inline one mascot per page.

## Files

Sizes measured with `gzip -9` (VERIFIED, 18/12/2026).

| File | Raw B | gzip B | Budget (gzip) | viewBox |
|---|---:|---:|---:|---|
| `scene-day-city.svg` | 18 226 | 5 192 | ≤ 10 KB | `0 0 1440 360` |
| `scene-night-country.svg` | 27 895 | 7 299 | ≤ 10 KB | `0 0 1440 360` |
| `mascot-ngo.svg` | 1 861 | 770 | ≤ 3 KB | `0 0 120 120` |
| `mascot-mui.svg` | 2 076 | 852 | ≤ 3 KB | `0 0 120 120` |
| `acc-tet.svg` | 1 644 | 620 | ≤ 1.5 KB | `0 0 120 120` |
| `acc-trungthu.svg` | 791 | 416 | ≤ 1.5 KB | `0 0 120 120` |
| `acc-noel.svg` | 485 | 333 | ≤ 1.5 KB | `0 0 120 120` |
| `acc-quockhanh.svg` | 601 | 365 | ≤ 1.5 KB | `0 0 120 120` |
| `acc-tetduonglich.svg` | 549 | 362 | ≤ 600 B | `0 0 120 120` |
| `acc-giotohungvuong.svg` | 634 | 394 | ≤ 600 B | `0 0 120 120` |
| `acc-vulan.svg` | 532 | 364 | ≤ 600 B | `0 0 120 120` |
| `acc-phunu.svg` | 571 | 347 | ≤ 600 B | `0 0 120 120` |
| `acc-nhagiao.svg` | 579 | 361 | ≤ 600 B | `0 0 120 120` |
| `acc-muamua.svg` | 429 | 301 | ≤ 600 B | `0 0 120 120` |
| `deco-tet.svg` | 6 334 | 1 613 | ≤ 4 KB | `0 0 300 200` |
| `deco-trungthu.svg` | 2 943 | 990 | ≤ 4 KB | `0 0 300 200` |
| `deco-noel.svg` | 3 167 | 879 | ≤ 4 KB | `0 0 1440 80` |
| `deco-rain.svg` | 742 | 465 | ≤ 4 KB | none (pattern) |
| `preview.html` | | | | review sheet |
| `src/scenes.py`, `src/decos.py` | | | | generators for the six files above |

The two scenes and four decorations come from `src/scenes.py` and `src/decos.py` (fixed seeds; `python3 src/scenes.py <outdir>` reproduces the files byte for byte, VERIFIED). Edit the script, not the output, then re-measure. Mascots and accessories are hand-written SVG; edit them directly.

## Scenes

Both: `viewBox="0 0 1440 360"`, `preserveAspectRatio="xMidYMax slice"`. Place the `<svg>` absolutely in the hero box with `width:100%; height:100%`. The bottom edge stays anchored; on a narrow box the middle of the drawing is kept. At 390 × 360 the visible part is x ≈ 525 to 915; at 390 × 260 about x ≈ 450 to 990. The sun and the moon sit inside that band so a phone shows them too.

### `scene-day-city.svg` (light theme, daytime)

Soft mint sky, pale cream sun, seven flat clouds, two depths of generic towers (no landmark), a street of tube houses (nhà ống) with balconies, rooftop water tanks, street trees and sagging power lines. The bottom 44 px melt into the page canvas.

| id | What | Animation hook |
|---|---|---|
| `sky` | full rect, vertical gradient | none |
| `sun` | halo + ring + disc, centre (872, 96), disc r 30 | rise once: `translate` + `opacity` |
| `clouds` | one path, all clouds | drift once a few px with `transform` |
| `far` | back blocks, towers, glass bands | none |
| `near` | houses, tanks, poles, windows, trees, wires, canvas melt | none |

| Property | Default | Use |
|---|---|---|
| `--scene-sky-top` / `-mid` / `-bot` | `#C3E5D6` / `#DDF1E8` / `#EEF6F2` | sky gradient |
| `--scene-sun` / `--scene-sun-glow` | `#FFF5DA` / `#FFF7E0` | disc and ring / halo |
| `--scene-cloud` | `#F7FCF9` | clouds (path opacity .88) |
| `--scene-far-2` / `--scene-far` / `--scene-far-hi` | `#CFE8DD` / `#B4DAC9` / `#C7E4D7` | back blocks / towers / glass bands |
| `--scene-near` | `#8DC4AF` | houses, tanks, poles |
| `--scene-window` | `#E4F3EC` | balcony doors (opacity .75) |
| `--scene-tree` | `#79B69F` | trees |
| `--scene-wire` | `#6EA690` | power lines |
| `--scene-canvas` | `#EEF6F2` | the melt at the bottom: set it to the page canvas |

Proposed time-slot tints (shown in `preview.html`; only properties change):

| Slot | Changed properties |
|---|---|
| dawn | sky `#CFE5E0` / `#E5EFE9` / `#F3EFE7`, sun `#FFEBD2`, glow `#FFE6CC`, canvas `#F1F3EE` |
| day | defaults |
| golden hour | sky `#CDE6D7` / `#E8EFDC` / `#F5EEDD`, sun `#FFE9BC`, glow `#FFE4B2`, far `#BCD8C3`, far-2 `#D6E6D6`, near `#93C2AB`, tree `#7FB59C`, canvas `#F2F2E8` |
| dusk | sky `#AFD0C9` / `#D3E2DC` / `#EEE4E1`, sun `#FFDCC8`, glow `#FFD6C2`, cloud `#F5F1F0`, far `#A9C9BF`, far-2 `#C4DBD3`, near `#86B3A5`, tree `#76A897`, window `#F6E6CF`, canvas `#ECEFEC` |

### `scene-night-country.svg` (dark theme, night)

Near-black sky (top `#070A09`, never `#000`), ivory full moon with a gradient halo, 30 static stars, soft hills and a distant tree line with coconut palms, rice-field rows with dikes and the moon's reflection, six bamboo clumps (lũy tre), a coconut palm, a small tiled house with one warm window, ten fireflies.

| id | What | Animation hook |
|---|---|---|
| `sky` | full rect, gradient | none |
| `moon` | halo r 96, disc r 25 at (878, 86), three soft maria | rise once; a phase path can replace the disc. The page (D0-5) adds one shadow path for the phase and moves the group only to clear-sky slots: x 330, 720 (above the roof), 920 (right of the palm), 1120, with the skyline top under each at y 242, 231, 247, 245. D0-6: under 1100 px the moon has one fixed spot at the left of the strip above the Today card (x 330 to 460, over open fields, far hills at y 242), and the hint starts right of it; on a desktop window too short for the band under the cards, it moves (scaled to about 42 px, Trung thu ring included) into the strip between the top bar and the cards, above "Cửa chính"; on the 404 page it sits beside the card when there is room, else it is hidden |
| `stars` | two paths (bright, dim) of round-capped dots | fade in once |
| `far` | hills, tree line, far palms | none |
| `near` | field, rows, dikes, reflection, bamboo, palm, house; contains `window` and `fireflies` | none |
| `window` | warm glow (gradient) + window + mullions, window at (712, 272) 22 × 15 | light up once (`opacity`) |
| `fireflies` | halo + dot paths | fade in and out once, then rest visible or hidden |

| Property | Default | Use |
|---|---|---|
| `--scene-sky-top` / `-mid` / `-bot` | `#070A09` / `#0B1311` / `#14211E` | sky gradient |
| `--scene-moon` / `--scene-moon-shade` | `#EDE5CF` / `#D9CFB4` | moon, halo, reflection / maria |
| `--scene-star` | `#E8E1CC` | stars |
| `--scene-far-2` / `--scene-far` | `#111C19` / `#0D1714` | hills / tree line and far palms |
| `--scene-field` / `--scene-field-row` | `#0C1512` / `#1A2A24` | field / rows and dikes |
| `--scene-bamboo` | `#21332C` | bamboo, near palm |
| `--scene-house` / `--scene-roof` / `--scene-door` / `--scene-rim` | `#1C2A25` / `#26372F` / `#0F1714` / `#41544A` | house; `rim` is the moonlit roof edge |
| `--scene-window` | `#E9B86E` | warm window and its glow |
| `--scene-firefly` | `#D3E39C` | fireflies |

Every colour is low-saturation; the brightest areas are the moon (disc about 0.4 % of the box at 1440) and the window. Ivory, not white, for the moon and stars.

## Mascots of the year

`mascot-ngo.svg`: baby horse, Bính Ngọ (until 5/2/2027). `mascot-mui.svg`: baby goat, Đinh Mùi (from 6/2/2027). Same pose, same head, eyes, body and legs geometry, so every accessory fits both.

Structure: `<g id="body">` (outline and shapes), `<g id="eyes">` (two eyes and their highlights), `<g id="acc">` (empty, on top).

**Blink**: `#eyes { transform-box: fill-box; transform-origin: center; }` then animate `transform: scaleY(.12)` and back (≈ 160 ms, once). The eyes' centre is (60, 52). VERIFIED: the closed state reads as happy closed eyes.

**Anchors** (viewBox units, shared by both mascots and all accessories):

| Anchor | Point | Used by |
|---|---|---|
| head centre | (60, 50), head about 30 × 28 | |
| eyes centre | (60, 52); eyes at x 46.5 and 73.5 | blink |
| head top | (60, 22) | `acc-noel` |
| left ear base | (36, 30) | `acc-tet` hoa mai sprig |
| neck | band y 76 to 86, x 39 to 82 | scarves in `acc-tet`, `acc-quockhanh` |
| right side | (101, 75) | `acc-trungthu` lantern, held by a stick from the right hoof (73, 108) |
| left side | (30, 100) | `acc-tet` lì xì |
| ground | y 118 | the page sits the mascot on this line |

**Properties** (each mascot has its own defaults):

| Property | Ngọ default | Mùi default |
|---|---|---|
| `--m-coat` | `#EDB98A` | `#F7EEE1` |
| `--m-line` | `#6E4630` | `#6E4630` |
| `--m-mane` / `--m-horn` | `#A0603A` (mane, tail) | `#DDB98E` (horns) |
| `--m-muzzle` | `#FBE4CA` | `#FCE5DC` |
| `--m-ear` | `#F3A9A0` | `#F1BFA8` |
| `--m-nose` | `#B9805E` | `#C98B7E` |
| `--m-hoof` | `#8A5A3E` | `#9A7458` |
| `--m-eye` | `#3A2620` | `#3A2620` |
| `--m-blush` | `#F59A8F` (opacity .6) | same |

Sizes on the page: 56 to 72 px for the hint corner (bé Mây's place), 40 px in tight spots (phone bar), up to 120 px for the 404 page. Checked at 40, 56, 72, 120 and 200 px on `#EEF6F2` and `#070A09` (OBSERVED in screenshots): face, ears or horns and the accessory stay legible at 40 px; the light coat keeps a clear outline on mint and a clear silhouette on near-black.

## Accessories

Same `0 0 120 120` viewBox. Two ways to use one:

1. Preferred: insert the accessory's single top-level `<g>` into the mascot's `#acc` group (server-side, or as `preview.html` does). One `<svg>`, one blink.
2. Or stack the accessory `<svg>` on top of the mascot `<svg>` in the same box.

| File | Group id | Content | Properties (defaults) |
|---|---|---|---|
| `acc-tet.svg` | `acc-tet` | red scarf with two tails, a hoa mai sprig at the left ear, a lì xì at the left side | `--acc-red #D8433A`, `--acc-red-2 #A72B23`, `--acc-gold #F2C14E`, `--acc-wood #7A4A2E`, `--acc-leaf #7FB069`, `--acc-mai #F7C948`, `--acc-mai-line #C98A1C`, `--acc-mai-eye #E0791F` |
| `acc-trungthu.svg` | `acc-trungthu` | đèn ông sao on a stick, lower right, with tassels and a candle dot | `--acc-red`, `--acc-red-2`, `--acc-gold`, `--acc-wood`, `--acc-glow #FFE08A` |
| `acc-noel.svg` | `acc-noel` | Santa hat on the head top, pompom to the right | `--acc-red`, `--acc-white #FBF7F0` |
| `acc-quockhanh.svg` | `acc-quockhanh` | khăn quàng đỏ with a yellow star on the knot (30/4, 2/9) | `--acc-red`, `--acc-gold` |
| `acc-tetduonglich.svg` | `acc-tetduonglich` | party hat between the ears, gold stripes and pompom (31/12–1/1) | `--acc-teal #3FA58C`, `--acc-gold`, `--acc-white` |
| `acc-giotohungvuong.svg` | `acc-giotohungvuong` | bronze-drum (trống đồng) medal on a red cord (10/3 âm) | `--acc-red`, `--acc-bronze #C8913F`, `--acc-bronze-2 #8A5A22`, `--acc-gold` |
| `acc-vulan.svg` | `acc-vulan` | red rose pinned on the chest, two leaves (Vu Lan) | `--acc-rose #E0475B`, `--acc-rose-2 #A8283A`, `--acc-leaf` |
| `acc-phunu.svg` | `acc-phunu` | pink five-petal flower at the right ear (20/10) | `--acc-pink #F4A3C0`, `--acc-gold`, `--acc-leaf` |
| `acc-nhagiao.svg` | `acc-nhagiao` | open book held at the chest (20/11) | `--acc-book #3E7FB0`, `--acc-white`, `--acc-line #B9A98F` |
| `acc-muamua.svg` | `acc-muamua` | nón lá on the head (rainy season, only when it rains; D0-5 N9) | `--acc-straw #EBCB86`, `--acc-straw-2 #C29A4E` |

The five files above were added in the D0-4 fix pass (hand-written, same outline width and palette as the first four; checked on both mascots in a preview sheet, OBSERVED).

Outlines use `--m-line`, so they follow the mascot.

## Decorations

| File | viewBox | Placement | Content |
|---|---|---|---|
| `deco-tet.svg` (`#deco-tet`) | `0 0 300 200` | top-left corner of the scene; mirror with `transform: scaleX(-1)` for the top-right | hoa mai branch along the top, hoa đào branch up the left edge, two red lanterns |
| `deco-trungthu.svg` (`#deco-trungthu`) | `0 0 300 200` | top-right corner (do not mirror) | a sagging string with a round red lantern, an orange lantern and a đèn ông sao |
| `deco-trungthu.svg` symbol `#trungthu-ring` | `-50 -50 100 100` | `<svg><use href="#trungthu-ring"/></svg>` centred on the moon, side ≈ 2.6 × the moon's diameter | gradient glow band, a scalloped mooncake-mould ring and a dotted ring, no blur |
| `deco-noel.svg` (`#deco-noel`) | `0 0 1440 80`, `xMidYMin slice` | a strip across the top of the scene, height 60 to 80 px | a string of lights in eight swags, four bulb colours, 26 snow dots |
| `deco-rain.svg` (`#deco-rain`) | none: `width/height 100%` + a 180 × 180 `pattern` | over the whole scene | light slanted rain; the strokes keep the same size at any box size |

Sizes on the page: corner pieces 300 × 200 at 1440 and **200 × 133 on a 390 phone** (at 300 px the Trung thu lanterns cover the moon on a phone; OBSERVED). For one-time motion, move the lanterns or the rain rect with `transform`, then stop.

| Property | Default |
|---|---|
| `--deco-red` / `--deco-red-2` / `--deco-gold` | `#D8433A` / `#A82E26` / `#DDAD50` |
| `--deco-wood`, `--deco-leaf` | `#6B4A35`, `#7FB069` |
| `--deco-mai`, `--deco-mai-line`, `--deco-mai-eye` | `#F7C948`, `#D49A22`, `#E0791F` |
| `--deco-dao`, `--deco-dao-line`, `--deco-dao-eye` | `#F6B3C4`, `#DE7F99`, `#C8496C` |
| `--deco-orange`, `--deco-candle`, `--deco-glow`, `--deco-string` | `#F08A3C`, `#FFE08A`, `#F3D58A`, `#8A6A4A` |
| `--deco-wire`, `--deco-bulb-1..4`, `--deco-snow` | `#4F6B5F`, `#E0574A` `#F2C14E` `#5FAE7E` `#7FC6D6`, `#FFFFFF` |
| `--deco-rain` | `#7FA79C` (path opacity .5) |

## Preview

`preview.html` fetches and inlines every file (so the custom properties work) and shows: both scenes at 1440 × 360, 390 × 360 and 390 × 260; the four day tints; both mascots with each accessory at 40, 56, 72 and 120 px; every decoration on the scenes; all of it on a mint `#EEF6F2` canvas and a near-black `#070A09` canvas. It needs HTTP: from `docs/mockups/` run `python3 -m http.server` and open `/h1v2/art/preview.html`.
