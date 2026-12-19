"""Night scene of the hero: the Vietnamese countryside of the dark theme, made
for OLED screens (drawn for qdash, Apache-2.0; rules in
docs/mockups/h1v2/art/README.md, layers and page regions in
tools/art/NOTES.md). Deterministic: fixed seeds, no dependency beyond the
Python standard library.

Run from the repository root:

  python3 tools/art/night.py            writes web/templates/components/scene-night.html
                                        and web/templates/components/actors-night.html
  python3 tools/art/night.py --svg DIR  also writes DIR/scene-night-country.svg,
                                        the overview's view as one standalone
                                        drawing (full moon, layer ids kept)
  python3 tools/art/night.py --check    writes nothing; exits 1 when a partial
                                        differs from the committed one

Edit this script, never its output, then regenerate and re-measure.

The scene is three `<svg>` layers with the same box and viewBox (sky, far,
near), so a page change can move each one with a transform and nothing inside
an SVG is ever animated. The overview's view is the viewBox (x 0 to 1440);
the far and near layers go on to the right (overflow shown) with the parts of
the other pages: markets the river, calendar the rice fields, news the open
sky. The moon is per-request geometry: the lit part is a path the server
draws from the real phase (`scene.moon_path`, crates/qdash/src/views/sky.rs)
over a dark disc, and its glow follows the lit fraction (`scene.moon_glow`).
"""
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
COMPONENTS = os.path.join(ROOT, "web", "templates", "components")
PARTIAL = os.path.join(COMPONENTS, "scene-night.html")
ACTORS = os.path.join(COMPONENTS, "actors-night.html")
SVG_NAME = "scene-night-country.svg"

# The page regions (NOTES.md): page k shows the near layer moved left by
# STEP * k art units, the far layer by FAR * STEP * k and the sky layer by
# SKY * STEP * k. Things that must line up with the moon (its reflections)
# are placed for these numbers.
STEP = 600
FAR = 0.5
SKY = 0.15
PAGES = 4
# Moon centre and radius, art units (sky.rs MOON_X, MOON_Y, MOON_R).
MX, MY, MR = 860, 82, 25
# The near-layer width the four pages need: 1440 + 3 * STEP.
NEAR_W = 1440 + (PAGES - 1) * STEP
FAR_W = 1440 + round((PAGES - 1) * STEP * FAR)
SKY_W = 1440 + round((PAGES - 1) * STEP * SKY)


def f(v):
    s = f"{round(v, 1):.1f}"
    s = s.rstrip("0").rstrip(".")
    if s == "-0":
        s = "0"
    return s


def rect(x, y, w, h):
    return f"M{f(x)} {f(y)}h{f(w)}v{f(h)}h{f(-w)}z"


def circ(cx, cy, r):
    return f"M{f(cx - r)} {f(cy)}a{f(r)} {f(r)} 0 1 0 {f(2 * r)} 0a{f(r)} {f(r)} 0 1 0 {f(-2 * r)} 0z"


def dot(x, y):
    return f"M{f(x)} {f(y)}h0"


def var(name, default):
    return f"var(--sn-{name}, {default})"


def moon_x(page, factor):
    """x, in a layer moved by `factor`, that sits under the moon on `page`."""
    return MX + (factor - SKY) * STEP * page


# Colours (fallbacks; every one can be set as --sn-<name> in CSS). All low
# saturation and dark; the moon is the brightest thing, the window next.
C = {
    "sky-top": "#070A09",  # shared with .scene's gradient as --scene-sky-top
    "sky-mid": "#0A110F",
    "sky-bot": "#122019",
    "star": "#CFC8B3",
    "moon": "#EDE5CF",
    "moon-shade": "#CFC5A8",
    "far-2": "#101A17",
    "far": "#0C1512",
    "field": "#0B1411",
    "row": "#18261F",
    "water": "#0E1A19",
    "glint": "#EDE5CF",
    "bank": "#24352E",
    "plant": "#1E2F28",
    "house": "#1A2823",
    "roof": "#24352D",
    "door": "#0E1613",
    "rim": "#3E5248",
    "window": "#E9B86E",
    "wood": "#2A3A32",
    "hay": "#232B22",
    "duck": "#1B2824",
    "beak": "#5A5038",
    "firefly": "#C9CB8C",
}


def col(name):
    return var(name, C[name])


V = 'viewBox="0 0 1440 360" preserveAspectRatio="xMidYMax slice" aria-hidden="true" focusable="false"'


def svg_open(layer):
    return f'<svg class="scene__art scene__art--night sn sn--{layer}" {V}>'


def stars(rnd, n, x0, x1, y0, y1, gap, keep_out):
    """`n` points spread over the box with at least `gap` between them and
    none inside the circles `keep_out` [(x, y, r)]; denser high up."""
    pts = []
    tries = 0
    while len(pts) < n and tries < 20000:
        tries += 1
        x = rnd.uniform(x0, x1)
        # more stars high in the sky: squash the distribution upwards
        y = y0 + (y1 - y0) * rnd.random() ** 1.5
        if any((x - a) ** 2 + (y - b) ** 2 < r * r for a, b, r in keep_out):
            continue
        if any((x - a) ** 2 + (y - b) ** 2 < gap * gap for a, b in pts):
            continue
        pts.append((x, y))
    return pts


def star_paths(pts, classes):
    """Round-capped zero-length segments, one path per brightness class;
    `classes` is [(every, width, opacity)], the first match wins."""
    groups = [[] for _ in classes]
    for i, (x, y) in enumerate(pts):
        for k, (every, _, _) in enumerate(classes):
            if i % every == 0 or k == len(classes) - 1:
                groups[k].append(dot(x, y))
                break
    return "".join(
        f'<path stroke-width="{w}" opacity="{op}" d="{"".join(g)}"/>' for g, (_, w, op) in zip(groups, classes) if g
    )


# ---------------------------------------------------------------- sky layer
def sky_layer(full_moon):
    rnd = random.Random(2026)
    o = [svg_open("sky")]
    o.append("<defs>")
    o.append(f'<linearGradient id="qdn-sky" x1="0" y1="0" x2="0" y2="1">'
             f'<stop offset="0" stop-color="var(--scene-sky-top, {C["sky-top"]})"/>'
             f'<stop offset=".62" stop-color="{col("sky-mid")}"/>'
             f'<stop offset="1" stop-color="{col("sky-bot")}"/></linearGradient>')
    o.append(f'<radialGradient id="qdn-halo"><stop offset=".22" stop-color="{col("moon")}" stop-opacity=".24"/>'
             f'<stop offset=".5" stop-color="{col("moon")}" stop-opacity=".07"/>'
             f'<stop offset="1" stop-color="{col("moon")}" stop-opacity="0"/></radialGradient>')
    if not full_moon:
        o.append('<path id="qdn-lit" d="{{ scene.moon_path }}"/>')
        o.append('<clipPath id="qdn-litc"><use href="#qdn-lit"/></clipPath>')
    o.append("</defs>")
    o.append(f'<rect width="{SKY_W}" height="360" fill="url(#qdn-sky)"/>')
    # about seventy stars over the width the sky layer can show, three
    # brightness steps; none near the moon or below the hills
    pts = stars(rnd, 72, 6, SKY_W - 6, 8, 232, 46, [(MX, MY, 112)])
    o.append(f'<g fill="none" stroke="{col("star")}" stroke-linecap="round">'
             + star_paths(pts, [(6, "2.4", ".85"), (2, "1.8", ".55"), (1, "1.3", ".36")]) + "</g>")
    # the moon: the Trung thu ring slot (R2-05's symbol, drawn only while the
    # page holds it), the glow, the dark disc, the lit part, the maria
    side = 130
    o.append(f'<use class="sn-ring" href="#trungthu-ring" x="{MX - side // 2}" y="{MY - side // 2}" width="{side}" height="{side}"/>')
    glow = "" if full_moon else ' opacity="{{ scene.moon_glow }}"'
    o.append(f'<circle cx="{MX}" cy="{MY}" r="104" fill="url(#qdn-halo)"{glow}/>')
    maria = circ(MX - 8, MY - 5, 6) + circ(MX + 7, MY + 7, 4.5) + circ(MX + 9, MY - 9, 2.5) + circ(MX - 10, MY + 9, 3)
    if full_moon:
        o.append(f'<circle cx="{MX}" cy="{MY}" r="{MR}" fill="{col("moon")}"/>')
        o.append(f'<path fill="{col("moon-shade")}" opacity=".5" d="{maria}"/>')
    else:
        o.append(f'<circle cx="{MX}" cy="{MY}" r="{MR}" fill="{col("sky-mid")}" opacity="{{{{ scene.moon_glow }}}}"/>')
        o.append(f'<use href="#qdn-lit" fill="{col("moon")}"/>')
        o.append(f'<path clip-path="url(#qdn-litc)" fill="{col("moon-shade")}" opacity=".5" d="{maria}"/>')
    o.append("</svg>")
    return o


# ---------------------------------------------------------------- shapes
def bamboo_symbol():
    """A lũy tre clump, base at (0, 0): stalks fan out like a fountain, the
    tips droop, leaves hang along the upper stalks. Drawn once, placed with
    <use>."""
    r = random.Random(7)
    n, hgt, spread = 10, 112, 2.6
    stalks, leaves = "", ""
    for i in range(n):
        u = (i - (n - 1) / 2) / ((n - 1) / 2)
        bx = u * 7 + r.uniform(-1.5, 1.5)
        th = hgt * (1 - .28 * abs(u)) + r.uniform(-8, 8)
        tx = bx + u * spread * 9 + r.uniform(-4, 4)
        ty = -th
        c1x, c1y = bx + u * spread * 1.5, -th * .7
        d = 1 if u >= 0 else -1
        stalks += f"M{round(bx)} 0Q{round(c1x)} {round(c1y)} {round(tx)} {round(ty)}q{d * 8} -4 {d * 14} 4"
        for k in range(6):
            t = .44 + k * .095
            lx = 2 * (1 - t) * t * c1x + t * t * tx + (1 - t) ** 2 * bx
            ly = 2 * (1 - t) * t * c1y + t * t * ty
            side = 1 if k % 2 else -1
            L = 11 + r.uniform(0, 6)
            ex, ey = side * L, L * .45
            leaves += (f"M{round(lx)} {round(ly)}q{round(ex * .5)} {round(ey * .1 - 3)} {round(ex)} {round(ey)}"
                       f"q{round(-ex * .6)} {round(-ey * .2)} {round(-ex)} {round(-ey)}z")
    return (f'<symbol id="qdn-bamboo" overflow="visible">'
            f'<path fill="none" stroke-width="2" stroke-linecap="round" d="{stalks}"/>'
            f'<path stroke="none" d="{leaves}"/></symbol>')


def palm_symbol():
    """A coconut palm, base at (0, 0), 96 tall, leaning right."""
    trunk = "M0 0Q12-48 6-96h3Q16-48 5 0z"
    tx, ty = 7.5, -96
    fr = ""
    for dx, dy, cx, cy in [(-34, 12, -16, -12), (-26, 24, -18, 2), (34, 14, 16, -12), (28, 26, 20, 2), (-4, -20, -10, -16), (14, -16, 12, -18)]:
        fr += f"M{f(tx)} {ty}q{cx} {cy} {dx} {dy}"
    return (f'<symbol id="qdn-palm" overflow="visible"><path stroke="none" d="{trunk}"/>'
            f'<path fill="none" stroke-width="4.5" stroke-linecap="round" d="{fr}"/></symbol>')


def duck_symbol():
    """A duck resting on the water, facing right, waterline at y 0."""
    body = "M-9 0q-1-5 2-7l2 1q3-2 9-1q3-3 2-6q0-4 4-4q4 0 4 4q0 2-2 4q2 3 0 7q-2 2-6 2z"
    rim = "M-6 -6q4-2 9-1M8 -14q3 0 3 3"
    beak = "M12 -12l4 1-4 1z"
    return (f'<symbol id="qdn-duck" overflow="visible"><path fill="{col("duck")}" d="{body}"/>'
            f'<path fill="none" stroke="{col("rim")}" stroke-width="1" stroke-linecap="round" d="{rim}"/>'
            f'<path fill="{col("beak")}" d="{beak}"/></symbol>')


def use(sym, x, y, s=1.0, mirror=False, extra=""):
    sx = f(-s) if mirror else f(s)
    t = f"translate({f(x)} {f(y)})" + ("" if s == 1 and not mirror else f" scale({sx} {f(s)})")
    return f'<use href="#{sym}" transform="{t}"{extra}/>'


def glints(cx, ys_ws, opacity, seed=1):
    """Moonlight on water: short horizontal dashes under the moon, wider
    towards the viewer, each nudged sideways and the long ones broken."""
    r = random.Random(seed)
    d = ""
    for y, w in ys_ws:
        x0 = cx - w / 2 + r.uniform(-4, 4)
        if w > 22:
            cut = w * r.uniform(.35, .6)
            d += f"M{f(x0)} {f(y)}h{f(cut - 3)}m6 0h{f(w - cut - 3)}"
        else:
            d += f"M{f(x0)} {f(y)}h{f(w)}"
    path = (f'<path fill="none" stroke="{col("glint")}" stroke-width="1.6" stroke-linecap="round" '
            f'opacity="{opacity}" d="{d}"/>')
    # no moon, no moonlight: the server's glow (0 at new moon) dims them
    return path if FULL_MOON[0] else f'<g opacity="{{{{ scene.moon_glow }}}}">{path}</g>'


# ---------------------------------------------------------------- far layer
def far_layer():
    rnd = random.Random(1408)
    o = [svg_open("far")]
    # the news page's sky: a faint band of the Milky Way and more stars, far
    # right in this layer (the overview never shows it); none where the moon
    # stands while the calendar and news pages are on screen
    keep = [(moon_x(k, FAR), MY, 100) for k in (2, 3)]
    o.append(f'<radialGradient id="qdn-mw"><stop offset="0" stop-color="{col("star")}" stop-opacity=".075"/>'
             f'<stop offset=".55" stop-color="{col("star")}" stop-opacity=".03"/>'
             f'<stop offset="1" stop-color="{col("star")}" stop-opacity="0"/></radialGradient>')
    o.append('<g fill="url(#qdn-mw)"><ellipse cx="1830" cy="118" rx="420" ry="58" transform="rotate(-22 1830 118)"/>'
             '<ellipse cx="1900" cy="96" rx="200" ry="30" transform="rotate(-24 1900 96)"/></g>')
    o.append(f'<g fill="none" stroke="{col("star")}" stroke-linecap="round">')
    band = []
    br = random.Random(5)
    while len(band) < 26:
        t = br.random()
        x = 1470 + 700 * t + br.uniform(-26, 26)
        y = 262 - 282 * t + br.uniform(-22, 22)
        if y < 6 or y > 250 or any((x - a) ** 2 + (y - b) ** 2 < r * r for a, b, r in keep):
            continue
        band.append((x, y))
    pts = stars(rnd, 34, 1450, FAR_W - 6, 8, 250, 44, keep)
    o.append(star_paths(pts, [(5, "2.4", ".85"), (2, "1.8", ".55"), (1, "1.3", ".36")]))
    o.append(f'<path stroke-width="1.1" opacity=".42" d="{"".join(dot(x, y) for x, y in band)}"/></g>')

    def base(x):
        """foot of the tree line: level, then lower towards the open sky"""
        if x < 1400:
            return 276
        if x > 1860:
            return 300
        return 276 + 24 * (x - 1400) / 460

    hills = ("M0 360V262C140 236 260 250 380 244S620 230 760 246S1010 238 1150 250S1340 236 1440 250"
             f"S1700 284 1860 292S2200 290 {FAR_W} 294V360z")
    tl = [f"M0 360V{base(0)}"]
    x = 0
    while x < FAR_W:
        w = rnd.randint(16, 34)
        h = rnd.randint(4, 14) * (1 if x < 1400 else .55)
        y0, y1 = base(x), base(x + w)
        tl.append(f"q{f(w / 2)} {f(-h + (y1 - y0) / 2)} {w} {f(y1 - y0)}")
        x += w
    tl.append("V360z")
    o.append(f'<path fill="{col("far-2")}" d="{hills}"/>')
    o.append(f'<path fill="{col("far")}" d="{"".join(tl)}"/>')
    palms = "".join(use("qdn-palm", px, base(px) - 2, s) for px, s in
                    [(150, .46), (176, .38), (440, .42), (1010, .48), (1034, .4), (1290, .44), (1980, .34), (2230, .3)])
    o.append(f'<g fill="{col("far")}" stroke="{col("far")}">{palms}</g>')
    o.append("</svg>")
    return o


# ---------------------------------------------------------------- near layer
def near_layer():
    o = [svg_open("near")]
    o.append("<defs>" + win_gradient() + bamboo_symbol() + palm_symbol() + duck_symbol() + "</defs>")

    # the ground: level fields, lower under the news page's open sky
    ground = ("M0 360V292C300 284 600 288 760 290S1200 284 1440 290S2000 286 2240 292"
              f"C2330 296 2400 316 2520 318S2900 316 {NEAR_W} 318V360z")
    o.append(f'<path fill="{col("field")}" d="{ground}"/>')
    # rice rows in gentle perspective (overview to calendar), then the low
    # field of the news page
    rows = ""
    for i, y in enumerate([300, 309, 319, 330, 342, 355]):
        a = 2 + i
        rows += f"M0 {y}C360 {y - a} 720 {y + a} 1080 {y - a / 2}S1800 {y + a / 2} {2160 + 20 * i} {y}"
    for i, y in enumerate([326, 336, 348]):
        rows += f"M{2330 - 40 * i} {y + 4 - 2 * i}C2500 {y} 2800 {y + 2} {NEAR_W} {y}"
    # dikes: the overview's, the paddy grid of the calendar page that runs
    # towards a point on the horizon, the news page's
    vx, vy = 1920, 262
    grid = "".join(f"M{f(vx + (bx - vx) * .2)} {f(vy + (360 - vy) * .2)}L{bx} 360" for bx in (1560, 1700, 1840, 1990, 2140, 2280))
    dikes = ("M330 292L250 360M1080 292C1060 318 1050 340 1040 360" + grid
             + "M1500 302C1700 298 2100 298 2330 304M1470 318C1700 313 2100 313 2380 322M1430 338C1700 332 2100 332 2420 340"
             + "M2600 320L2560 360")
    o.append(f'<path fill="none" stroke="{col("row")}" stroke-width="1.4" d="{rows}"/>')
    o.append(f'<path fill="none" stroke="{col("row")}" stroke-width="3" stroke-linecap="round" d="{dikes}"/>')
    # young rice in the calendar page's paddies: dashed rows read as tufts
    tufts = "".join(f"M{x0} {y}C{x0 + 200} {y - 1} {x1 - 200} {y - 1} {x1} {y}" for x0, x1, y in
                    [(1600, 2200, 307), (1560, 2230, 324), (1520, 2260, 345), (1500, 2280, 353)])
    o.append(f'<path fill="none" stroke="{col("plant")}" stroke-width="2.6" stroke-dasharray="1.6 5" stroke-linecap="round" d="{tufts}"/>')
    # moonlight on the paddy water, under the moon on the calendar and news pages
    o.append(glints(moon_x(2, 1), [(310, 16), (318, 26), (328, 20), (338, 34), (350, 28)], ".12", 5))
    o.append(glints(moon_x(3, 1), [(330, 14), (340, 26), (352, 20)], ".1", 6))

    # -- overview: lũy tre, haystack, house with the warm window, palm, pond,
    # bamboo bridge, ducks
    bam = "".join([use("qdn-bamboo", 104, 296, 1.1), use("qdn-bamboo", 214, 298, .78, True), use("qdn-bamboo", 470, 294, .98),
                   use("qdn-bamboo", 530, 297, .7, True), use("qdn-bamboo", 1072, 292, .82), use("qdn-bamboo", 1210, 290, .6, True),
                   use("qdn-bamboo", 1640, 292, .7), use("qdn-bamboo", 2390, 300, .62, True)])
    o.append(f'<g fill="{col("plant")}" stroke="{col("plant")}">{bam}</g>')
    # haystack (đống rơm) with its pole
    o.append(f'<path fill="{col("hay")}" d="M548 300Q547 279 563 273Q579 279 578 300zM562 274v-9h2v9z"/>')
    o.append(f'<path fill="none" stroke="{col("rim")}" stroke-width="1.2" stroke-linecap="round" opacity=".7" d="M567 276Q575 282 576 294"/>')
    # house: three bays, tiled roof with lifted ridge ends, door, the window
    hx, hy, hw, hh = 594, 272, 104, 27
    roof = f"M{hx - 12} {hy + 4}L{hx + 12} {hy - 24}H{hx + hw - 12}L{hx + hw + 12} {hy + 4}z"
    ridge = f"M{hx + 7} {hy - 27}q4 2 5 3H{hx + hw - 12}q1-1 5-3"
    o.append(f'<path fill="{col("house")}" d="{rect(hx, hy, hw, hh)}"/>')
    o.append(f'<path fill="{col("roof")}" d="{roof}"/>')
    o.append(f'<path fill="none" stroke="{col("rim")}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" '
             f'd="{ridge}M{hx + hw - 12} {hy - 24}L{hx + hw + 12} {hy + 4}"/>')
    o.append(f'<path fill="{col("door")}" d="{rect(hx + 14, hy + 9, 15, hh - 9)}{rect(hx - 6, hy + hh, hw + 12, 3)}'
             f'M{hx + 40} {hy + 4}h2v{hh - 4}h-2z"/>')
    wx, wy, ww, wh = hx + 62, hy + 7, 24, 14
    bars = "".join(f"M{wx + ww * k / 4} {wy}v{wh}" for k in (1, 2, 3))
    o.append(f'<g><circle cx="{wx + ww / 2}" cy="{wy + wh / 2}" r="44" fill="url(#qdn-win)"/>'
             f'<rect x="{wx}" y="{wy}" width="{ww}" height="{wh}" rx="1.5" fill="{col("window")}"/>'
             f'<path stroke="{col("house")}" stroke-width="1.6" d="{bars}"/></g>')
    # coconut palm leaning over the pond, a second one by the river
    o.append(f'<g fill="{col("plant")}" stroke="{col("plant")}">'
             + use("qdn-palm", 716, 300) + use("qdn-palm", 1292, 291, .78, True) + use("qdn-palm", 2706, 318, .7) + "</g>")
    # the pond, its moonlit far edge and the moon in it
    pond = "M742 300C790 292 900 293 1004 300C1022 312 1006 334 962 339C880 345 792 343 752 335C726 327 728 307 742 300z"
    o.append(f'<path fill="{col("water")}" d="{pond}"/>')
    o.append(f'<path fill="none" stroke="{col("bank")}" stroke-width="1.4" d="M744 300C790 292 900 293 1003 300"/>')
    o.append(glints(moon_x(0, 1), [(303, 26), (309, 16), (315, 34), (322, 20), (330, 30)], ".2", 3))
    # bamboo bridge (cầu tre) across the pond: deck, handrail, posts, crossed legs
    deck = "M736 320Q782 311 830 316"
    rail = "M740 307Q782 298 826 303"
    posts = "".join(f"M{x} {y0}V{y1}" for x, y0, y1 in [(744, 306, 332), (774, 301, 328), (802, 300, 328), (824, 303, 330)])
    legs = "".join(f"M{x - 6} 334L{x + 6} 314M{x + 6} 334L{x - 6} 314" for x in (759, 788, 813))
    o.append(f'<path fill="none" stroke="{col("wood")}" stroke-width="1.3" stroke-linecap="round" d="{posts}{legs}{rail}"/>')
    o.append(f'<path fill="none" stroke="{col("wood")}" stroke-width="2.6" stroke-linecap="round" d="{deck}"/>')
    o.append(f'<path fill="none" stroke="{col("rim")}" stroke-width=".9" stroke-linecap="round" opacity=".8" d="M782 311Q806 310.5 830 315.5"/>')
    o.append(use("qdn-duck", 930, 322) + use("qdn-duck", 958, 328, .9, True))

    # -- markets: the river from the horizon to the foot, a sampan at the
    # left bank, water coconut on the right bank
    left = "M1346 291C1318 298 1318 308 1300 318S1200 342 1150 360"
    right = "M1376 291C1364 300 1396 310 1412 318S1520 344 1592 360"
    o.append(f'<path fill="{col("water")}" d="{left}H1592C1520 344 1428 326 1412 318S1364 300 1376 291z"/>')
    o.append(f'<path fill="none" stroke="{col("bank")}" stroke-width="1.4" d="{left}{right}"/>')
    o.append(glints(moon_x(1, 1), [(297, 8), (304, 12), (312, 18), (321, 14), (331, 30), (343, 24), (354, 40)], ".16", 4))
    hull = "M1196 335q5 8 18 9h40q12-1 18-9z"
    mui = "M1212 335q1-11 18-12q17 1 18 12z"
    o.append(f'<path fill="{col("house")}" d="{hull}"/><path fill="{col("roof")}" d="{mui}"/>')
    o.append(f'<path fill="none" stroke="{col("rim")}" stroke-width="1.1" stroke-linecap="round" d="M1196 335h76M1232 323q12 2 16 12"/>')
    o.append(f'<path fill="none" stroke="{col("wood")}" stroke-width="1.6" stroke-linecap="round" d="M1186 336v-14M1186 324q6 4 10 11M1266 336l20-34"/>')
    fronds = ""
    for bx, by, s in [(1508, 342, 1), (1556, 348, .85), (1222, 312, .7)]:
        for dx, dy, cx, cy in [(-24, -8, -12, -14), (-10, -26, -4, -18), (4, -28, 2, -20), (18, -20, 10, -18), (26, -6, 16, -12)]:
            fronds += f"M{bx} {by}q{f(cx * s)} {f(cy * s)} {f(dx * s)} {f(dy * s)}"
    o.append(f'<path fill="none" stroke="{col("plant")}" stroke-width="2.2" stroke-linecap="round" d="{fronds}"/>')

    # -- calendar: a field hut on stilts, a scarecrow with a nón lá
    cx_, cb = 2074, 300
    o.append(f'<path fill="none" stroke="{col("wood")}" stroke-width="1.6" stroke-linecap="round" '
             f'd="M{cx_ - 12} {cb}v-14M{cx_ + 12} {cb}v-14M{cx_ - 4} {cb + 2}v-14M{cx_ + 4} {cb + 2}v-14M{cx_ - 16} {cb - 14}h32"/>')
    o.append(f'<path fill="{col("roof")}" d="M{cx_ - 22} {cb - 14}L{cx_} {cb - 34}L{cx_ + 22} {cb - 14}z"/>')
    o.append(f'<path fill="none" stroke="{col("rim")}" stroke-width="1.2" stroke-linecap="round" d="M{cx_} {cb - 34}L{cx_ + 22} {cb - 14}"/>')
    sx, sb = 1772, 322
    o.append(f'<g transform="translate({sx} {sb}) scale(1.35) translate({-sx} {-sb})">')
    o.append(f'<path fill="none" stroke="{col("wood")}" stroke-width="1.8" stroke-linecap="round" d="M{sx} {sb}v-30M{sx - 12} {sb - 22}h24"/>')
    o.append(f'<path fill="{col("house")}" d="M{sx - 6} {sb - 24}h12l2 12h-16z"/><path fill="{col("hay")}" d="M{sx - 11} {sb - 30}L{sx} {sb - 39}L{sx + 11} {sb - 30}z"/>')
    o.append(f'<path fill="none" stroke="{col("rim")}" stroke-width="1" stroke-linecap="round" d="M{sx} {sb - 39}L{sx + 11} {sb - 30}"/></g>')

    # -- news: a lone banyan (cây đa) on the low field, the rest is sky
    bx, bb = 2860, 318
    crown = (circ(bx - 30, bb - 52, 20) + circ(bx - 8, bb - 66, 24) + circ(bx + 20, bb - 60, 22) + circ(bx + 40, bb - 46, 16)
             + circ(bx - 46, bb - 40, 14) + circ(bx + 4, bb - 44, 22))
    trunk = f"M{bx - 8} {bb}q4-16 2-34h12q-2 18 4 34z"
    roots = f"M{bx - 30} {bb - 36}v20M{bx - 20} {bb - 34}v26M{bx + 24} {bb - 34}v24M{bx + 34} {bb - 32}v18"
    o.append(f'<path fill="{col("plant")}" d="{crown}{trunk}"/>')
    o.append(f'<path fill="none" stroke="{col("plant")}" stroke-width="1.2" d="{roots}"/>')
    o.append(f'<path fill="none" stroke="{col("rim")}" stroke-width="1.2" stroke-linecap="round" opacity=".6" '
             f'd="M{bx - 18} {bb - 88}q14-6 26 0M{bx + 26} {bb - 80}q12 2 16 12"/>')

    # fireflies by the bamboo, the pond, the river and the banyan
    ff = [(452, 250), (508, 232), (526, 276), (420, 262), (152, 236), (218, 262), (1060, 256), (1110, 272),
          (1196, 300), (1530, 318), (1660, 262), (2110, 284), (2830, 290), (2900, 300), (2780, 270)]
    halo = "".join(dot(x, y) for x, y in ff)
    o.append(f'<g fill="none" stroke="{col("firefly")}" stroke-linecap="round">'
             f'<path stroke-width="8" opacity=".1" d="{halo}"/><path stroke-width="2.2" opacity=".75" d="{halo}"/></g>')
    o.append("</svg>")
    return o


def win_gradient():
    return (f'<radialGradient id="qdn-win"><stop offset="0" stop-color="{col("window")}" stop-opacity=".3"/>'
            f'<stop offset="1" stop-color="{col("window")}" stop-opacity="0"/></radialGradient>')


FULL_MOON = [False]


def scene(full_moon):
    FULL_MOON[0] = full_moon
    return sky_layer(full_moon), far_layer(), near_layer()


# ---------------------------------------------------------------- actors
def actors():
    """The night actors, each its own small <svg> box (R2-PLAN § 2.1 rule 2):
    R2-10 places them by the classes of css/scene-night.css and moves only
    the box. Sizes and tracks in tools/art/NOTES.md."""
    a = 'aria-hidden="true" focusable="false"'
    o = []
    # fish: arched body with a forked tail, a moonlit back
    o.append(f'<svg class="na na--fish" viewBox="0 0 20 12" {a}>'
             f'<path fill="{col("rim")}" d="M4 7q5-6 11-4q3 1 4 3q-2 2-5 3q-6 2-10-2zM6 7L0 2l1.5 5L0 12z"/>'
             f'<path fill="none" stroke="{col("glint")}" stroke-width=".8" stroke-linecap="round" opacity=".5" d="M8 4q4-2 8 0"/></svg>')
    # ripple where the fish goes back in
    o.append(f'<svg class="na na--ripple" viewBox="0 0 40 8" {a}>'
             f'<path fill="none" stroke="{col("glint")}" stroke-width="1" opacity=".3" '
             f'd="M10 4a10 2.4 0 1 0 20 0a10 2.4 0 1 0-20 0zM2 4a18 3.4 0 1 0 36 0a18 3.4 0 1 0-36 0z"/></svg>')
    # duck paddling to the right, with its wake
    o.append(f'<svg class="na na--duck" viewBox="0 0 34 22" {a}>'
             f'<g transform="translate(14 19)"><path fill="{col("duck")}" d="M-9 0q-1-5 2-7l2 1q3-2 9-1q3-3 2-6q0-4 4-4q4 0 4 4q0 2-2 4q2 3 0 7q-2 2-6 2z"/>'
             f'<path fill="none" stroke="{col("rim")}" stroke-width="1" stroke-linecap="round" d="M-6-6q4-2 9-1M8-14q3 0 3 3"/>'
             f'<path fill="{col("beak")}" d="M12-12l4 1-4 1z"/></g>'
             f'<path fill="none" stroke="{col("glint")}" stroke-width=".9" stroke-linecap="round" opacity=".25" d="M1 19h6M0 21h4"/></svg>')
    # shooting star: head bottom left, tail up right; it moves along (-94, 30)
    o.append(f'<svg class="na na--star" viewBox="0 0 100 34" {a}>'
             f'<linearGradient id="qdn-a-star" gradientUnits="userSpaceOnUse" x1="98" y1="2" x2="4" y2="32">'
             f'<stop offset="0" stop-color="{col("star")}" stop-opacity="0"/><stop offset="1" stop-color="{col("star")}" stop-opacity=".9"/></linearGradient>'
             f'<path fill="none" stroke="url(#qdn-a-star)" stroke-width="1.6" stroke-linecap="round" d="M98 2L4 32"/>'
             f'<path fill="none" stroke="{col("star")}" stroke-width="3" stroke-linecap="round" d="M4 32h0"/></svg>')
    # a few fireflies, faded in and out together
    ff = [(6, 20), (18, 8), (30, 24), (42, 12), (54, 22)]
    d = "".join(dot(x, y) for x, y in ff)
    o.append(f'<svg class="na na--flies" viewBox="0 0 60 30" {a}>'
             f'<g fill="none" stroke="{col("firefly")}" stroke-linecap="round">'
             f'<path stroke-width="8" opacity=".12" d="{d}"/><path stroke-width="2.2" opacity=".8" d="{d}"/></g></svg>')
    return "\n".join(o) + "\n"


# ---------------------------------------------------------------- output
COMMENT = (
    "{#- Night scene, inlined (RQ-04): the countryside of the dark theme, drawn for qdash, Apache-2.0 "
    "(docs/mockups/h1v2/art/README.md). Generated by tools/art/night.py: edit the script, never this file. "
    "Three layers (sky, far, near) with the same box; the far and near layers go on to the right with the "
    "other pages' parts (tools/art/NOTES.md, night). Colours are --sn-* properties with fallbacks; the "
    "server writes the moon's lit part and glow from the real phase (views/sky.rs). -#}\n"
)

ACTORS_COMMENT = (
    "{#- Night actors (R2-PLAN § 2.1, § 2.3): fish, ripple, duck, shooting star and fireflies, each its own "
    "small <svg> box. Printed inside <template id=\"qd-actors-night\">, cloned by features/scene.js into "
    ".scene__life; placed by css/scene-night.css. Generated by tools/art/night.py. -#}\n"
)


def partial():
    return COMMENT + "\n".join(line for layer in scene(False) for line in layer) + "\n"


def standalone():
    """The overview's view as one drawing, full moon, layer ids kept."""
    sky, far, near = scene(True)

    def body(layer, name):
        inner = "\n".join(layer[1:-1])
        return f'<g id="{name}">\n{inner}\n</g>'

    return ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1440 360" preserveAspectRatio="xMidYMax slice" '
            'aria-hidden="true" focusable="false">\n' + body(sky, "sky") + "\n" + body(far, "far") + "\n"
            + body(near, "near") + "\n</svg>\n")


def main(argv):
    outputs = {PARTIAL: partial(), ACTORS: ACTORS_COMMENT + actors()}
    if "--check" in argv:
        status = 0
        for path, text in outputs.items():
            with open(path, encoding="utf-8") as fh:
                same = fh.read() == text
            print(f"{os.path.relpath(path, ROOT)}: {'same' if same else 'DIFFERS'}")
            status |= 0 if same else 1
        return status
    for path, text in outputs.items():
        with open(path, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
    if "--svg" in argv:
        out = argv[argv.index("--svg") + 1]
        with open(os.path.join(out, SVG_NAME), "w", encoding="utf-8", newline="\n") as fh:
            fh.write(standalone())
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
