"""Night scene of the hero: the countryside of the dark theme, made for OLED
screens (drawn for qdash, Apache-2.0; rules in
docs/mockups/h1v2/art/README.md). Deterministic: fixed seeds, no dependency
beyond the Python standard library.

Run from the repository root:

  python3 tools/art/night.py            writes web/templates/components/scene-night.html
  python3 tools/art/night.py --svg DIR  also writes DIR/scene-night-country.svg,
                                        the standalone drawing (layer ids kept)
  python3 tools/art/night.py --check    writes nothing; exits 1 when the
                                        partial differs from the committed one

Edit this script, never its output, then regenerate and re-measure. The
partial is the drawing without `xmlns` and without the layer ids (`sky`,
`moon`, `stars`, `far`, `near`, `window`, `fireflies`), with the scene
classes and a template comment. Its moon is per-request geometry: the lit
part is a path the server draws from the real phase (`scene.moon_path`,
crates/qdash/src/views/sky.rs) over a dark disc (`.moon-dark`).
"""
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
PARTIAL = os.path.join(ROOT, "web", "templates", "components", "scene-night.html")
SVG_NAME = "scene-night-country.svg"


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


def cloud(x, y, w, s=1.0):
    """flat-bottomed soft cloud: base pill + three bumps, as one compound shape"""
    h = 14 * s
    parts = [f"M{f(x + h)} {f(y)}h{f(w - 2 * h)}a{f(h)} {f(h)} 0 0 0 0 {f(-2 * h)}h{f(-(w - 2 * h))}a{f(h)} {f(h)} 0 0 0 0 {f(2 * h)}z"]
    parts.append(circ(x + w * 0.34, y - h * 1.7, h * 1.25))
    parts.append(circ(x + w * 0.58, y - h * 2.0, h * 1.55))
    parts.append(circ(x + w * 0.78, y - h * 1.5, h * 0.95))
    return "".join(parts)


V = 'xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1440 360" preserveAspectRatio="xMidYMax slice" aria-hidden="true" focusable="false"'


def var(name, default):
    return f"var(--{name}, {default})"



def night():
    rnd = random.Random(2026)
    o = []
    o.append(f"<svg {V}>")
    o.append("<defs>")
    o.append(f'<linearGradient id="qd-nsky" x1="0" y1="0" x2="0" y2="1">'
             f'<stop offset="0" stop-color="{var("scene-sky-top", "#070A09")}"/>'
             f'<stop offset=".6" stop-color="{var("scene-sky-mid", "#0B1311")}"/>'
             f'<stop offset="1" stop-color="{var("scene-sky-bot", "#14211E")}"/></linearGradient>')
    o.append(f'<radialGradient id="qd-nmoon"><stop offset=".2" stop-color="{var("scene-moon", "#EDE5CF")}" stop-opacity=".2"/>'
             f'<stop offset="1" stop-color="{var("scene-moon", "#EDE5CF")}" stop-opacity="0"/></radialGradient>')
    o.append(f'<radialGradient id="qd-nwin"><stop offset="0" stop-color="{var("scene-window", "#E9B86E")}" stop-opacity=".32"/>'
             f'<stop offset="1" stop-color="{var("scene-window", "#E9B86E")}" stop-opacity="0"/></radialGradient>')
    o.append("</defs>")
    o.append('<rect id="sky" width="1440" height="360" fill="url(#qd-nsky)"/>')
    mx, my = 878, 86
    o.append(f'<g id="moon"><circle cx="{mx}" cy="{my}" r="96" fill="url(#qd-nmoon)"/>'
             f'<circle cx="{mx}" cy="{my}" r="25" fill="{var("scene-moon", "#EDE5CF")}"/>'
             f'<path fill="{var("scene-moon-shade", "#D9CFB4")}" opacity=".55" d="{circ(mx - 8, my - 5, 6)}{circ(mx + 7, my + 7, 4.5)}{circ(mx + 9, my - 9, 2.5)}"/></g>')
    # stars: zero-length round-capped segments
    bright, dim = [], []
    pts = []
    while len(pts) < 30:
        x, y = rnd.uniform(10, 1430), rnd.uniform(12, 200)
        if (x - mx) ** 2 + (y - my) ** 2 < 120 ** 2:
            continue
        if any((x - a) ** 2 + (y - b) ** 2 < 70 ** 2 for a, b in pts):
            continue
        pts.append((x, y))
    for i, (x, y) in enumerate(pts):
        (bright if i % 3 == 0 else dim).append(dot(x, y))
    o.append(f'<g id="stars" fill="none" stroke="{var("scene-star", "#E8E1CC")}" stroke-linecap="round">'
             f'<path stroke-width="2.8" opacity=".85" d="{"".join(bright)}"/>'
             f'<path stroke-width="1.8" opacity=".5" d="{"".join(dim)}"/></g>')

    # far: soft hills and a distant tree line with coconut palms
    hills = "M0 360V262C140 236 260 250 380 244S620 230 760 246 1010 238 1150 250 1360 232 1440 246V360z"
    tl = ["M0 360V276"]
    x = 0
    while x < 1440:
        w = rnd.randint(14, 30)
        hgt = rnd.randint(4, 14)
        tl.append(f"q{f(w / 2)} {-hgt} {w} 0")
        x += w
    tl.append(f"V360z")
    treeline = "".join(tl)
    palms_far = ""
    for px, ph in [(150, 44), (176, 36), (440, 40), (1010, 46), (1034, 38), (1290, 42)]:
        top = 272 - ph
        palms_far += f"M{px} 272Q{px + 3} {top + ph / 2} {px + 1} {top}l1.6 0Q{px + 5} {top + ph / 2} {px + 2} 272z"
        palms_far += (f"M{px + 1.8} {top}q-10-3-17 6q9-6 17-6zq-6-9-16-8q10 1 16 8zq3-10 12-11q-9 3-12 11zq10-5 18 1q-9-3-18-1zq8 2 13 11q-6-7-13-11z")
    o.append('<g id="far">')
    o.append(f'<path fill="{var("scene-far-2", "#111C19")}" d="{hills}"/>')
    o.append(f'<path fill="{var("scene-far", "#0D1714")}" d="{treeline}"/>')
    o.append(f'<path fill="none" stroke="{var("scene-far", "#0D1714")}" stroke-width="3.5" stroke-linejoin="round" d="{palms_far}"/>')
    o.append("</g>")

    # near: rice fields, dikes, bamboo clumps, coconut palm, small house
    o.append('<g id="near">')
    field = "M0 360V292C300 284 600 288 760 290S1200 284 1440 290V360z"
    o.append(f'<path fill="{var("scene-field", "#0C1512")}" d="{field}"/>')
    # rice rows: gentle perspective curves
    rows = ""
    for i, y in enumerate([300, 309, 319, 330, 342, 355]):
        amp = 2 + i
        rows += f"M0 {y}C360 {y - amp} 720 {y + amp} 1080 {y - amp / 2}S1400 {y + amp / 2} 1440 {y}"
    dikes = "M330 292L250 360M1120 290L1210 360M560 296C620 318 700 330 820 334"
    o.append(f'<path fill="none" stroke="{var("scene-field-row", "#1A2A24")}" stroke-width="1.4" d="{rows}"/>')
    o.append(f'<path fill="none" stroke="{var("scene-field-row", "#1A2A24")}" stroke-width="3" stroke-linecap="round" d="{dikes}"/>')
    # moon reflection in the paddy water
    refl = "".join(f"M{f(mx - w / 2)} {y}h{w}" for w, y in [(40, 304), (28, 314), (52, 326), (22, 338), (36, 350)])
    o.append(f'<path fill="none" stroke="{var("scene-moon", "#EDE5CF")}" stroke-width="1.6" stroke-linecap="round" opacity=".14" d="{refl}"/>')

    def bamboo(cx, base, n, hgt, spread, seed):
        """a lũy tre clump: stalks fan out like a fountain, tips droop; leaves hang along the upper stalk"""
        r = random.Random(seed)
        stalks, leaves = "", ""
        for i in range(n):
            u = (i - (n - 1) / 2) / max(1, (n - 1) / 2)  # -1..1
            bx = cx + u * 7 + r.uniform(-1.5, 1.5)
            th = hgt * (1 - .28 * abs(u)) + r.uniform(-8, 8)
            tx = bx + u * spread * 9 + r.uniform(-4, 4)
            ty = base - th
            c1x, c1y = bx + u * spread * 1.5, base - th * .7
            stalks += f"M{f(bx)} {base}Q{f(c1x)} {f(c1y)} {f(tx)} {f(ty)}"
            # tip droops outward
            d = 1 if u >= 0 else -1
            stalks += f"q{f(d * 8)} -4 {f(d * 14)} 4"
            for k in range(7):
                t = .42 + k * .085
                # point on the quadratic
                lx = (1 - t) ** 2 * bx + 2 * (1 - t) * t * c1x + t * t * tx
                ly = (1 - t) ** 2 * base + 2 * (1 - t) * t * c1y + t * t * ty
                side = 1 if k % 2 else -1
                L = 11 + r.uniform(0, 6)
                ex, ey = side * L, L * .45
                leaves += f"M{f(lx)} {f(ly)}q{f(ex * .5)} {f(ey * .1 - 3)} {f(ex)} {f(ey)}q{f(-ex * .6)} {f(-ey * .2)} {f(-ex)} {f(-ey)}z"
        return stalks, leaves

    st, lv = "", ""
    for cx, base, n, h, sp, sd in [(592, 297, 11, 112, 2.6, 1), (536, 300, 7, 84, 2.4, 2), (118, 296, 12, 124, 2.8, 3),
                                   (226, 298, 7, 88, 2.4, 4), (1330, 292, 11, 108, 2.6, 5), (1236, 294, 6, 76, 2.2, 6)]:
        a, b = bamboo(cx, base, n, h, sp, sd)
        st += a
        lv += b
    o.append(f'<path fill="none" stroke="{var("scene-bamboo", "#21332C")}" stroke-width="2" stroke-linecap="round" d="{st}"/>')
    o.append(f'<path fill="{var("scene-bamboo", "#21332C")}" d="{lv}"/>')
    # coconut palm beside the house
    px, pb, ph = 806, 296, 96
    top = pb - ph
    trunk = f"M{px} {pb}Q{px + 12} {pb - ph * .5} {px + 6} {top}l3 0Q{px + 16} {pb - ph * .5} {px + 5} {pb}z"
    fr = ""
    tx, ty = px + 7.5, top
    for dx, dy, cx_, cy_ in [(-34, 12, -16, -12), (-26, 24, -18, 2), (34, 14, 16, -12), (28, 26, 20, 2), (-4, -20, -10, -16), (14, -16, 12, -18)]:
        fr += f"M{f(tx)} {f(ty)}Q{f(tx + cx_)} {f(ty + cy_)} {f(tx + dx)} {f(ty + dy)}"
    o.append(f'<path fill="{var("scene-bamboo", "#21332C")}" d="{trunk}"/>')
    o.append(f'<path fill="none" stroke="{var("scene-bamboo", "#21332C")}" stroke-width="4.5" stroke-linecap="round" d="{fr}"/>')
    # house: tile roof, walls, door; centre around x 700
    hx, hy, hw, hh = 650, 262, 110, 36
    walls = rect(hx, hy, hw, hh)
    roof = f"M{hx - 14} {hy + 2}L{hx + 18} {hy - 26}H{hx + hw - 18}L{hx + hw + 14} {hy + 2}z"
    ridge = f"M{hx + 14} {hy - 26}h{hw - 28}"
    door = rect(hx + 16, hy + 12, 14, 24)
    o.append(f'<path fill="{var("scene-house", "#1C2A25")}" d="{walls}"/>')
    o.append(f'<path fill="{var("scene-roof", "#26372F")}" d="{roof}"/>')
    o.append(f'<path fill="none" stroke="{var("scene-rim", "#41544A")}" stroke-width="2" stroke-linecap="round" d="{ridge}M{hx + 14} {hy - 26}L{hx - 14} {hy + 2}"/>')
    o.append(f'<path fill="{var("scene-door", "#0F1714")}" d="{door}M{hx - 6} {hy + 36}h{hw + 12}v4h-{hw + 12}z"/>')
    wx, wy, ww, wh = hx + 62, hy + 10, 22, 15
    o.append(f'<g id="window"><circle cx="{wx + ww / 2}" cy="{wy + wh / 2}" r="46" fill="url(#qd-nwin)"/>'
             f'<rect x="{wx}" y="{wy}" width="{ww}" height="{wh}" rx="1.5" fill="{var("scene-window", "#E9B86E")}"/>'
             f'<path stroke="{var("scene-house", "#1C2A25")}" stroke-width="1.6" d="M{wx + ww / 2} {wy}v{wh}M{wx} {wy + wh / 2}h{ww}"/></g>')
    # fireflies
    ff = [(560, 250), (626, 228), (612, 276), (520, 262), (770, 248), (148, 236), (210, 260), (1300, 240), (1352, 262), (980, 280)]
    halo = "".join(dot(x, y) for x, y in ff)
    o.append(f'<g id="fireflies" fill="none" stroke="{var("scene-firefly", "#D3E39C")}" stroke-linecap="round">'
             f'<path stroke-width="8" opacity=".12" d="{halo}"/><path stroke-width="2.4" opacity=".8" d="{halo}"/></g>')
    o.append("</g></svg>")
    return "\n".join(o) + "\n"


COMMENT = (
    '{#- Night scene, inlined (RQ-04): drawn for qdash, Apache-2.0 (docs/mockups/h1v2/art/README.md). '
    "Colours come from --scene-* properties in css/scene.css; the server writes per-request geometry "
    "as attributes. Generated from docs/mockups/h1v2/art/scene-night-country.svg with the shared layer "
    "ids removed. -#}\n"
)

# The drawn full moon of the standalone file, and what the page prints in its
# place: a dark disc and the lit part from the real phase.
MOON_SVG = '<circle cx="878" cy="86" r="25" fill="var(--scene-moon, #EDE5CF)"/>'
MOON_PAGE = ('<circle class="moon-dark" cx="878" cy="86" r="25"/>'
             '<path fill="var(--scene-moon, #EDE5CF)" d="{{ scene.moon_path }}"/>')


def once(text, old, new):
    """`text` with the single `old` replaced; fails loudly when `old` is not there exactly once."""
    if text.count(old) != 1:
        sys.exit(f"night.py: expected one {old!r} in the drawing, found {text.count(old)}")
    return text.replace(old, new)


def partial(svg):
    """The drawing as the page prints it."""
    out = once(svg, '<svg xmlns="http://www.w3.org/2000/svg" ', '<svg class="scene__art scene__art--night" ')
    for layer in ("sky", "moon", "stars", "far", "near", "window", "fireflies"):
        out = once(out, f' id="{layer}"', "")
    out = once(out, MOON_SVG, MOON_PAGE)
    return COMMENT + out


def main(argv):
    svg = night()
    html = partial(svg)
    if "--check" in argv:
        with open(PARTIAL, encoding="utf-8") as fh:
            same = fh.read() == html
        print(f"{os.path.relpath(PARTIAL, ROOT)}: {'same' if same else 'DIFFERS'}")
        return 0 if same else 1
    with open(PARTIAL, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(html)
    if "--svg" in argv:
        out = argv[argv.index("--svg") + 1]
        with open(os.path.join(out, SVG_NAME), "w", encoding="utf-8", newline="\n") as fh:
            fh.write(svg)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
