"""Day scene of the hero: the mint city of the light theme (drawn for qdash,
Apache-2.0; rules in docs/mockups/h1v2/art/README.md). Deterministic: one
fixed seed, no dependency beyond the Python standard library.

Run from the repository root:

  python3 tools/art/day.py            writes web/templates/components/scene-day.html
  python3 tools/art/day.py --svg DIR  also writes DIR/scene-day-city.svg, the
                                      standalone drawing (layer ids kept)
  python3 tools/art/day.py --check    writes nothing; exits 1 when the partial
                                      differs from the committed one

Edit this script, never its output, then regenerate and re-measure. The
partial is the drawing without `xmlns` and without the layer ids (`sky`,
`sun`, `clouds`, `far`, `near`), with the scene classes and a template
comment; it is printed inside `.scene` by web/templates/index.html.
"""
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
PARTIAL = os.path.join(ROOT, "web", "templates", "components", "scene-day.html")
SVG_NAME = "scene-day-city.svg"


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



def day():
    rnd = random.Random(1975)
    o = []
    o.append(f"<svg {V}>")
    o.append("<defs>")
    o.append(f'<linearGradient id="qd-dsky" x1="0" y1="0" x2="0" y2="1">'
             f'<stop offset="0" stop-color="{var("scene-sky-top", "#C3E5D6")}"/>'
             f'<stop offset=".62" stop-color="{var("scene-sky-mid", "#DDF1E8")}"/>'
             f'<stop offset="1" stop-color="{var("scene-sky-bot", "#EEF6F2")}"/></linearGradient>')
    o.append(f'<radialGradient id="qd-dsun"><stop offset=".22" stop-color="{var("scene-sun-glow", "#FFF7E0")}" stop-opacity=".75"/>'
             f'<stop offset="1" stop-color="{var("scene-sun-glow", "#FFF7E0")}" stop-opacity="0"/></radialGradient>')
    o.append(f'<linearGradient id="qd-dmelt" x1="0" y1="0" x2="0" y2="1">'
             f'<stop offset="0" stop-color="{var("scene-canvas", "#EEF6F2")}" stop-opacity="0"/>'
             f'<stop offset="1" stop-color="{var("scene-canvas", "#EEF6F2")}"/></linearGradient>')
    o.append("</defs>")
    o.append('<rect id="sky" width="1440" height="360" fill="url(#qd-dsky)"/>')
    # sun: soft cream disc with a gradient halo; centre (872, 96)
    sx, sy = 872, 96
    o.append(f'<g id="sun"><circle cx="{sx}" cy="{sy}" r="120" fill="url(#qd-dsun)"/>'
             f'<circle cx="{sx}" cy="{sy}" r="44" fill="none" stroke="{var("scene-sun", "#FFF5DA")}" stroke-width="1.5" opacity=".5"/>'
             f'<circle cx="{sx}" cy="{sy}" r="30" fill="{var("scene-sun", "#FFF5DA")}"/></g>')
    # clouds
    cl = [(120, 92, 150, 1.0), (430, 150, 120, .8), (640, 70, 170, 1.1), (960, 156, 110, .75),
          (1180, 84, 160, 1.0), (1330, 182, 90, .6), (20, 196, 80, .55)]
    o.append(f'<path id="clouds" fill="{var("scene-cloud", "#F7FCF9")}" opacity=".88" d="' + "".join(cloud(*c) for c in cl) + '"/>')

    # far: towers (two depths)
    far_back, far_front, glass = [], [], []
    # (x, w, top_y, kind)
    towers = [(28, 40, 206, "flat"), (96, 30, 232, "ant"), (180, 44, 186, "step"), (250, 34, 220, "slant"),
              (330, 50, 168, "crown"), (420, 30, 214, "flat"), (470, 38, 196, "ant"),
              (548, 46, 150, "step"), (606, 34, 188, "slant"), (668, 30, 112, "spire"), (712, 52, 172, "flat"),
              (790, 40, 140, "crown"), (850, 30, 210, "ant"), (910, 48, 182, "step"), (978, 34, 204, "slant"),
              (1040, 56, 158, "flat"), (1120, 32, 196, "ant"), (1180, 44, 178, "crown"), (1256, 36, 214, "step"),
              (1318, 46, 190, "flat"), (1390, 40, 224, "slant")]
    for x, w, t, k in towers:
        b = 360
        if k == "flat":
            far_front.append(rect(x, t, w, b - t))
            far_front.append(rect(x + 4, t - 6, w - 8, 6))
        elif k == "ant":
            far_front.append(rect(x, t, w, b - t))
            far_front.append(rect(x + w / 2 - 1, t - 22, 2, 22))
        elif k == "step":
            far_front.append(rect(x, t + 30, w, b - t - 30))
            far_front.append(rect(x + 5, t + 12, w - 10, 18))
            far_front.append(rect(x + 11, t, w - 22, 12))
        elif k == "slant":
            far_front.append(f"M{f(x)} {f(t + 14)}L{f(x + w)} {f(t)}V{b}H{f(x)}z")
        elif k == "crown":
            far_front.append(rect(x, t + 8, w, b - t - 8))
            far_front.append(f"M{f(x + 3)} {f(t + 8)}a{f(w / 2 - 3)} {f(10)} 0 0 1 {f(w - 6)} 0z")
        elif k == "spire":
            far_front.append(f"M{f(x)} {b}V{f(t + 40)}L{f(x + 6)} {f(t + 14)}L{f(x + w / 2)} {f(t - 26)}L{f(x + w - 6)} {f(t + 14)}L{f(x + w)} {f(t + 40)}V{b}z")
        # glass bands on some towers
        if k in ("flat", "crown", "step") and w >= 40:
            top = t + (36 if k == "step" else 18)
            yy = top
            while yy < 300:
                glass.append(rect(x + 5, yy, w - 10, 2.5))
                yy += 13
        if k == "spire":
            yy = t + 50
            while yy < 300:
                glass.append(rect(x + 5, yy, w - 10, 2.5))
                yy += 13
    # back layer: long low blocks behind the towers
    xx = 0
    while xx < 1440:
        w = rnd.randint(50, 90)
        t = rnd.randint(214, 246)
        far_back.append(rect(xx, t, w + 2, 360 - t))
        xx += w
    o.append('<g id="far">')
    o.append(f'<path fill="{var("scene-far-2", "#CFE8DD")}" d="' + "".join(far_back) + '"/>')
    o.append(f'<path fill="{var("scene-far", "#B4DAC9")}" d="' + "".join(far_front) + '"/>')
    o.append(f'<path fill="{var("scene-far-hi", "#C7E4D7")}" d="' + "".join(glass) + '"/>')
    o.append("</g>")

    # near: shophouses (nha ong), rooftop water tanks, street trees, power lines
    houses, wins, tanks, trees = [], [], [], []
    xx = -4
    hs = []
    while xx < 1444:
        w = rnd.choice([26, 28, 30, 32, 34, 38, 42])
        h = rnd.choice([58, 66, 74, 84, 96, 108, 118, 128])
        hs.append((xx, w, h))
        xx += w + rnd.choice([0, 0, 0, 2])
    for x, w, h in hs:
        top = 360 - h
        houses.append(rect(x, top, w, h))
        r = rnd.random()
        if r < .32:  # small tile roof
            houses.append(f"M{f(x - 2)} {f(top)}L{f(x + w / 2)} {f(top - 10)}L{f(x + w + 2)} {f(top)}z")
        elif r < .55:  # parapet
            houses.append(rect(x + 2, top - 4, w - 4, 4))
        elif r < .8:  # rooftop water tank on legs
            tx = x + rnd.randint(4, max(5, w - 16))
            tanks.append(f"M{f(tx)} {f(top - 13)}h12v7h-12z" + rect(tx + 1, top - 6, 1.6, 6) + rect(tx + 9.4, top - 6, 1.6, 6))
            tanks.append(f"M{f(tx)} {f(top - 13)}a6 2.5 0 0 1 12 0z")
        # balcony slabs and doors per floor (floor 16 px)
        fy = top + 7
        while fy < 334:
            if rnd.random() < .7:
                dw = 7 if w < 34 else 9
                wins.append(rect(x + w / 2 - dw / 2, fy, dw, 9))
            houses.append(rect(x - 2, fy + 10, w + 4, 2))
            fy += 17
    # trees along the street
    tx = 10
    while tx < 1440:
        cx = tx + rnd.randint(0, 30)
        r = rnd.randint(16, 23)
        cy = 360 - rnd.randint(62, 86)
        trees.append(rect(cx - 2, cy, 4, 360 - cy))
        trees.append(circ(cx, cy, r))
        trees.append(circ(cx - r * .8, cy + r * .45, r * .72))
        trees.append(circ(cx + r * .85, cy + r * .35, r * .75))
        trees.append(circ(cx + r * .1, cy - r * .6, r * .7))
        tx += rnd.randint(96, 160)
    # power poles and drooping wires
    poles = [70, 300, 520, 760, 1000, 1220, 1430]
    pp = "".join(rect(p - 1.2, 300, 2.4, 60) + rect(p - 8, 304, 16, 1.6) for p in poles)
    wires = ""
    for a, b in zip(poles, poles[1:]):
        m = (a + b) / 2
        wires += f"M{a - 7} 305Q{f(m)} 322 {b - 7} 305M{a + 7} 305Q{f(m)} 318 {b + 7} 305"
    o.append('<g id="near">')
    o.append(f'<path fill="{var("scene-near", "#8DC4AF")}" d="' + "".join(houses) + "".join(tanks) + pp + '"/>')
    o.append(f'<path fill="{var("scene-window", "#E4F3EC")}" opacity=".75" d="' + "".join(wins) + '"/>')
    o.append(f'<path fill="{var("scene-tree", "#79B69F")}" d="' + "".join(trees) + '"/>')
    o.append(f'<path fill="none" stroke="{var("scene-wire", "#6EA690")}" stroke-width="1" opacity=".55" d="{wires}"/>')
    o.append('<rect y="316" width="1440" height="44" fill="url(#qd-dmelt)"/>')
    o.append("</g></svg>")
    return "\n".join(o) + "\n"


COMMENT = (
    '{#- Day scene, inlined (RQ-04): drawn for qdash, Apache-2.0 (docs/mockups/h1v2/art/README.md). '
    "Colours come from --scene-* properties in css/scene.css; the server writes per-request geometry "
    "as attributes. Generated from docs/mockups/h1v2/art/scene-day-city.svg with the shared layer ids "
    "removed. -#}\n"
)


def once(text, old, new):
    """`text` with the single `old` replaced; fails loudly when `old` is not there exactly once."""
    if text.count(old) != 1:
        sys.exit(f"day.py: expected one {old!r} in the drawing, found {text.count(old)}")
    return text.replace(old, new)


def partial(svg):
    """The drawing as the page prints it."""
    out = once(svg, '<svg xmlns="http://www.w3.org/2000/svg" ', '<svg class="scene__art scene__art--day" ')
    for layer in ("sky", "sun", "clouds", "far", "near"):
        out = once(out, f' id="{layer}"', "")
    return COMMENT + out


def main(argv):
    svg = day()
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
