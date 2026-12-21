"""Day scene of the light theme: a calm mint city on a river, with sparse
landmarks from around the world (drawn for qdash, Apache-2.0; each landmark
is described in words in tools/art/NOTES.md and drawn from that note).
Deterministic: fixed seeds, no dependency beyond the Python standard library.

Run from the repository root:

  python3 tools/art/day.py            writes web/templates/components/scene-day.html
                                      and web/templates/components/actors-day.html
  python3 tools/art/day.py --svg DIR  also writes DIR/scene-day-city.svg, a
                                      standalone preview: every layer of the
                                      city with the default landmarks
  python3 tools/art/day.py --check    writes nothing; exits 1 when a partial
                                      differs from the committed one

Edit this script, never its output, then regenerate and re-measure.

The scene partial is two <svg> boxes with the same art frame (viewBox
-360 0 2160 360, bottom-anchored, middle kept): the sky (gradient, clouds;
no sun since the owner's change of 20/12/2026)
and the city on its river (`.scene__city`), the one still backdrop of every
page (owner 19/12/2026). The landmarks are per request: the server prints
the ones `[scene] landmarks` lists, each in a `<g transform="translate(x 330)">`
it places (crates/qdash/src/views/sky.rs, `place`); their widths here and
there must agree (a Rust test reads the `lm:` comments of the partial).
"""
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
COMPONENTS = os.path.join(ROOT, "web", "templates", "components")
PARTIAL = os.path.join(COMPONENTS, "scene-day.html")
ACTORS = os.path.join(COMPONENTS, "actors-day.html")
SVG_NAME = "scene-day-city.svg"

BANK = 330      # the far bank: every landmark stands on this line
RIVER = 16      # river band height below the bank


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


def poly(*pts):
    (x0, y0), rest = pts[0], pts[1:]
    return f"M{f(x0)} {f(y0)}L" + " ".join(f"{f(x)} {f(y)}" for x, y in rest) + "z"


def var(name, default):
    return f"var(--{name}, {default})"


def path(fill, d, extra=""):
    return f'<path{extra} fill="{fill}" d="{d}"/>'


def cloud(x, y, w, s=1.0):
    """flat-bottomed soft cloud: base pill and three bumps, one compound shape"""
    h = 12 * s
    parts = [f"M{f(x + h)} {f(y)}h{f(w - 2 * h)}a{f(h)} {f(h)} 0 0 0 0 {f(-2 * h)}h{f(-(w - 2 * h))}a{f(h)} {f(h)} 0 0 0 0 {f(2 * h)}z"]
    parts.append(circ(x + w * 0.36, y - h * 1.7, h * 1.2))
    parts.append(circ(x + w * 0.6, y - h * 2.0, h * 1.5))
    parts.append(circ(x + w * 0.8, y - h * 1.4, h * 0.9))
    return "".join(parts)


# Colours (custom property, fallback). Slot tints live in css/scene-day.css.
C = {
    "sky-top": "#C3E5D6", "sky-mid": "#DDF1E8", "sky-bot": "#EEF6F2",
    "cloud": "#F7FCF9",
    "far-2": "#D3EBE0", "far": "#BBDDCE", "mark": "#97C7B3", "hi": "#E4F3EC",
    "near": "#8DC4AF", "tree": "#7DB8A2", "river": "#D5ECE3", "ripple": "#F1F8F5",
    "canvas": "#EEF6F2", "boat": "#7FB49F", "hat": "#F1E2BC",
}


def c(name):
    return var(f"scene-{name}", C[name])


# ---------------------------------------------------------------------------
# Landmarks. Local coordinates: x centred on 0, the bank at y = 0, up is
# negative. Each returns (body, light details, strokes) as path data; the
# strokes are drawn in the landmark colour, 2 units wide unless noted.

def golden_gate():
    body, hi, st = [], [], []
    deck = -14
    body.append(rect(-115, deck, 230, 3.5))
    for t in (-62, 62):
        body.append(rect(t - 7, -128, 4, 128 + deck))
        body.append(rect(t + 3, -128, 4, 128 + deck))
        for y, h in ((-128, 5), (-100, 3), (-72, 3), (-44, 3)):
            body.append(rect(t - 7, y, 14, h))
        body.append(rect(t - 8, deck, 16, -deck))
    # main cable: quadratic through both tower tops, sagging to just above the deck
    p0, cy, p2 = (-62, -124), 88, (62, -124)
    st.append(f"M-62 -124Q0 {cy} 62 -124M-62 -124Q-92 -46 -115 {deck - 2}M62 -124Q92 -46 115 {deck - 2}")
    sus = []
    for x in range(-50, 51, 10):
        if x == 0:
            continue
        t = (x + 62) / 124
        y = (1 - t) ** 2 * p0[1] + 2 * t * (1 - t) * cy + t * t * p2[1]
        sus.append(f"M{x} {f(y)}V{deck}")
    for s in (-1, 1):
        for x in (78, 94):
            t = (x - 62) / 53
            y = (1 - t) ** 2 * -124 + 2 * t * (1 - t) * -46 + t * t * (deck - 2)
            sus.append(f"M{s * x} {f(y)}V{deck}")
    return "".join(body), "", "".join(st), "".join(sus)


def big_ben():
    body = [rect(-12, -100, 24, 100), rect(-15, -130, 30, 30), rect(-12, -146, 24, 16),
            poly((-15, -130), (-15, -138), (-12, -130)), poly((15, -130), (15, -138), (12, -130)),
            poly((-13, -146), (-3, -168), (0, -184), (3, -168), (13, -146))]
    hi = [circ(0, -115, 8.5), rect(-6, -142, 3, 10), rect(3, -142, 3, 10),
          rect(-6, -94, 1.4, 86), rect(4.6, -94, 1.4, 86)]
    return "".join(body), "".join(hi), "", ""


def eiffel():
    body = [
        # feet and the great arch between them
        "M-48 0Q-38 -24 -30 -50H30Q38 -24 48 0H32Q26 -30 0 -33Q-26 -30 -32 0z",
        rect(-34, -56, 68, 6),
        "M-27 -50Q-20 -78 -14 -100H14Q20 -78 27 -50z",
        rect(-17, -104, 34, 4),
        "M-11 -100Q-6 -142 -2.5 -172H2.5Q6 -142 11 -100z",
        rect(-3.5, -178, 7, 6), rect(-0.8, -192, 1.6, 14),
    ]
    hi = [rect(-24, -82, 48, 1.4), rect(-8, -134, 16, 1.4)]
    return "".join(body), "".join(hi), "", ""


def landmark_81():
    body = [rect(-30, -16, 60, 16)]
    hi = []
    cols = [(-25, 122), (-15, 160), (-5, 198), (5, 174), (15, 140)]
    for x, h in cols:
        body.append(poly((x, -16), (x, -h + 6), (x + 2, -h), (x + 8, -h), (x + 10, -h + 6), (x + 10, -16)))
    body.append(poly((-4, -198), (0, -206), (4, -198)))
    body.append(rect(-0.8, -220, 1.6, 16))
    for x in (-15, -5, 5, 15):
        top = min(h for cx, h in cols if cx in (x - 10, x))
        hi.append(rect(x - 0.6, -top + 10, 1.2, top - 30))
    for y in (-60, -100):
        hi.append(rect(-25, y, 50, 1.4))
    return "".join(body), "".join(hi), "", ""


def cau_rong():
    body = [rect(-104, -12, 208, 4)]
    for x in (-50, 50):
        body.append(rect(x - 2, -8, 4, 8))
    # the head, raised at the left end and facing left: open jaws, two
    # horns swept back (one outline)
    body.append(poly((-75, -29), (-88, -26), (-99, -29), (-90, -34), (-101, -37), (-90, -42),
                     (-80, -42), (-70, -53), (-74, -42), (-63, -49), (-71, -37)))
    # the body: from the neck down to the deck, then five arches lower and
    # lower towards the tail, which curls up at the right end
    d = "M-77 -34Q-73 -16 -68 -12"
    x = -68
    for h in (40, 34, 28, 22, 16):
        d += f"Q{x + 17} {-12 - 2 * h} {x + 34} -12"
        x += 34
    d += f"Q{x + 10} -12 {x + 12} -24Q{x + 13} -32 {x + 6} -30"
    body.append(rect(-87.5, -40, 2.5, 2.5))  # the eye: a hole (even-odd fill)
    return "".join(body), "", d, ""


def tokyo_tower():
    body = [
        "M-32 0L-20 -66H20L32 0H21Q0 -34 -21 0z",
        rect(-23, -80, 46, 14),
        poly((-14, -80), (-5, -126), (5, -126), (14, -80)),
        rect(-9, -134, 18, 8),
        poly((-3.5, -134), (-1, -172), (1, -172), (3.5, -134)),
    ]
    hi = [rect(-26, -44, 52, 4), rect(-12, -96, 24, 4), rect(-8, -112, 16, 4), rect(-2.4, -150, 4.8, 4)]
    return "".join(body), "".join(hi), "", ""


def sydney_opera():
    body = [rect(-76, -8, 152, 8), rect(-70, -12, 140, 4)]
    hi = []

    def sail(a, b, h):
        # a shell: the tip leans left over its own base; a steep front edge
        # up to the tip, a long full back curve down to the base
        tx = a - 3
        body.append(f"M{a} -12Q{f(a - 4)} {f(-12 - h * 0.6)} {f(tx)} {f(-12 - h)}Q{f(tx + (b - tx) * 0.6)} {f(-12 - h * 0.8)} {b} -12z")
        hi.append(f"M{a} -12Q{f(a - 4)} {f(-12 - h * 0.6)} {f(tx)} {f(-12 - h)}")

    for a, b, h in ((-58, -14, 40), (-42, 6, 52), (-24, 22, 46), (-4, 30, 32),
                    (22, 58, 34), (38, 68, 26), (54, 74, 16)):
        sail(a, b, h)
    return "".join(body), "", "", "".join(hi)


# id: (width, drawing)
LANDMARKS = {
    "golden-gate": (232, golden_gate),
    "big-ben": (32, big_ben),
    "eiffel": (96, eiffel),
    "landmark-81": (60, landmark_81),
    "cau-rong": (208, cau_rong),
    "tokyo-tower": (64, tokyo_tower),
    "sydney-opera": (152, sydney_opera),
}
DEFAULT = ["golden-gate", "big-ben", "eiffel", "landmark-81", "cau-rong", "tokyo-tower", "sydney-opera"]

# Placement, the same rule as crates/qdash/src/views/sky.rs `place`: the row
# is centred on x 720; the gaps share the room left in 1300 units (x 70 to
# 1370), at most 150 each.
CENTRE, SPAN, GAP_MAX = 720, 1300, 150


def place(ids):
    ws = [LANDMARKS[i][0] for i in ids]
    if not ws:
        return []
    gap = min(GAP_MAX, (SPAN - sum(ws)) // (len(ws) - 1)) if len(ws) > 1 else 0
    x = CENTRE - (sum(ws) + gap * (len(ws) - 1)) // 2
    out = []
    for w in ws:
        out.append(x + w // 2)
        x += w + gap
    return out


def landmark_svg(lid):
    """One landmark at the origin: fill from the group, details and strokes."""
    body, hi, st, thin = LANDMARKS[lid][1]()
    # the dragon's eye is a hole in its head
    o = f'<path fill-rule="evenodd" d="{body}"/>' if lid == "cau-rong" else f'<path d="{body}"/>'
    if hi:
        o += f'<path fill="{c("hi")}" opacity=".7" d="{hi}"/>'
    if st:
        o += f'<path fill="none" stroke="{c("mark")}" stroke-width="{"4.5" if lid == "cau-rong" else "1.6"}" stroke-linecap="round" d="{st}"/>'
    if thin:
        o += f'<path fill="none" stroke="{c("hi" if lid == "sydney-opera" else "mark")}" stroke-width=".8" d="{thin}"/>'
    return o


# ---------------------------------------------------------------------------

# The frame: the 1440 units of the overview's city and 360 more on each
# side, so a wide screen can show the scene smaller than its width (owner,
# 20/12/2026: a smaller, lower scene; css/scene.css --u).
X0, XW = -360, 2160
V = f'viewBox="{X0} 0 {XW} 360" preserveAspectRatio="xMidYMax slice" aria-hidden="true" focusable="false"'


def sky():
    o = [f'<svg class="scene__art scene__art--day scene__sky" {V}>', "<defs>"]
    o.append(f'<linearGradient id="qd-dsky" x1="0" y1="0" x2="0" y2="1">'
             f'<stop offset="0" stop-color="{c("sky-top")}"/>'
             f'<stop offset=".62" stop-color="{c("sky-mid")}"/>'
             f'<stop offset="1" stop-color="{c("sky-bot")}"/></linearGradient>')
    o.append(f'<linearGradient id="qd-dmelt" x1="0" y1="0" x2="0" y2="1">'
             f'<stop offset="0" stop-color="{c("canvas")}" stop-opacity="0"/>'
             f'<stop offset="1" stop-color="{c("canvas")}"/></linearGradient>')
    o.append("</defs>")
    o.append(f'<rect x="{X0}" width="{XW}" height="360" fill="url(#qd-dsky)"/>')
    cl = [(-270, 120, 130, .9), (110, 96, 150, 1.0), (440, 150, 116, .8), (640, 66, 160, 1.05),
          (1000, 160, 104, .72), (1200, 88, 150, .95), (1560, 136, 120, .85)]
    o.append(f'<path fill="{c("cloud")}" opacity=".88" d="' + "".join(cloud(*x) for x in cl) + '"/>')
    o.append("</svg>")
    return "\n".join(o)


def melt():
    return f'<rect x="{X0}" y="340" width="{XW}" height="20" fill="url(#qd-dmelt)"/>'


def city(landmarks):
    """The city: haze, a few generic towers, a low row of shophouses, the
    landmarks on the bank, the river band. `landmarks` is the markup that
    goes between the house row and the river (per request in the page)."""
    rnd = random.Random(1975)
    o = [f'<svg class="scene__art scene__art--day scene__city" {V}>']
    # haze: long low blocks far away
    haze, xx = [], 0
    while xx < 1440:
        w = rnd.randint(60, 110)
        t = rnd.randint(262, 290)
        haze.append(rect(xx, t, w + 1, BANK - t))
        xx += w
    # the sides of the wide frame: their own seed, so the middle is unchanged
    side = random.Random(2160)
    for a, b in ((X0, 0), (xx, X0 + XW)):
        x = a
        while x < b:
            w = side.randint(60, 110)
            t = side.randint(262, 290)
            haze.append(rect(x, t, w + 1, BANK - t))
            x += w
    # a few generic towers, sparse, between and behind the landmarks
    towers = []
    for x, w, t, k in ((24, 34, 214, 0), (300, 30, 236, 1), (412, 36, 222, 2), (590, 30, 240, 0),
                       (760, 34, 228, 1), (1010, 38, 218, 2), (1172, 30, 238, 0), (1384, 40, 226, 1),
                       (-300, 32, 232, 2), (-150, 30, 242, 0), (1540, 34, 228, 1), (1700, 36, 220, 2)):
        towers.append(rect(x, t, w, BANK - t))
        if k == 0:
            towers.append(rect(x + 4, t - 5, w - 8, 5))
        elif k == 1:
            towers.append(rect(x + w / 2 - 1, t - 18, 2, 18))
        else:
            towers.append(rect(x + 6, t - 12, w - 12, 12))
    # shophouses (nhà ống): one low row along the bank
    houses, wins, xx = [], [], -6
    while xx < 1446:
        w = rnd.choice([24, 28, 30, 34, 40])
        h = rnd.choice([26, 30, 36, 42, 48, 56])
        top = BANK - h
        houses.append(rect(xx, top, w, h))
        r = rnd.random()
        if r < .3:
            houses.append(poly((xx - 2, top), (xx + w / 2, top - 8), (xx + w + 2, top)))
        elif r < .5:
            houses.append(rect(xx + 3, top - 3, w - 6, 3))
        if rnd.random() < .55:
            wins.append(rect(xx + w / 2 - 3, top + 7, 6, 7))
        xx += w + rnd.choice([0, 0, 2, 4])
    for a, b in ((X0 - 6, -6), (xx, X0 + XW + 6)):
        x = a
        while x < b:
            w = side.choice([24, 28, 30, 34, 40])
            h = side.choice([26, 30, 36, 42, 48, 56])
            houses.append(rect(x, BANK - h, w, h))
            if side.random() < .3:
                houses.append(poly((x - 2, BANK - h), (x + w / 2, BANK - h - 8), (x + w + 2, BANK - h)))
            if side.random() < .55:
                wins.append(rect(x + w / 2 - 3, BANK - h + 7, 6, 7))
            x += w + side.choice([0, 0, 2, 4])
    o.append(path(c("far-2"), "".join(haze) + "".join(towers)))
    o.append(path(c("far"), "".join(houses)))
    o.append(path(c("hi"), "".join(wins), ' opacity=".6"'))
    o.append(f'<g fill="{c("mark")}">{landmarks}</g>')
    # small round trees on the quay
    trees, tx = [], 30
    while tx < 1440:
        r = rnd.randint(5, 8)
        trees.append(circ(tx, BANK - r + 2, r) + circ(tx + r * .9, BANK - r * .6 + 2, r * .7))
        tx += rnd.randint(110, 190)
    for a, b in ((X0 + 40, 0), (tx, X0 + XW)):
        x = a
        while x < b:
            r = side.randint(5, 8)
            trees.append(circ(x, BANK - r + 2, r) + circ(x + r * .9, BANK - r * .6 + 2, r * .7))
            x += side.randint(110, 190)
    o.append(path(c("tree"), "".join(trees)))
    # the quay wall, the river, and a few light ripples
    rip = "".join(rect(x, BANK + 5 + (i % 3) * 3, rnd.randint(14, 36), 1.4)
                  for i, x in enumerate(range(40, 1440, 97)))
    rip += "".join(rect(x, BANK + 5 + (i % 3) * 3, side.randint(14, 36), 1.4)
                   for i, x in enumerate([*range(X0 + 20, 0, 97), *range(1480, X0 + XW, 97)]))
    o.append(path(c("river"), rect(X0, BANK, XW, 360 - BANK)))
    o.append(path(c("near"), rect(X0, BANK - 1, XW, 2.5)))
    o.append(path(c("ripple"), rip))
    o.append(melt())
    o.append("</svg>")
    return "\n".join(o)


# ---------------------------------------------------------------------------
# Actors: each a small box of its own (R2-PLAN § 2.1 rule 2), printed inside
# <template id="qd-actors-day">. Where each starts and how far it travels is
# in art units: the start box is a class in css/scene-day.css (`.act--*`),
# the travel is `data-dx`, `data-dy` (art units) and `data-ms`.

def actors():
    plane = ("M56 11L50 9H18L8 4H4L8 10L2 11L8 13H50z"  # fuselage and tail fin, nose right
             "M34 11L26 18H22L26 11zM34 10L28 5H25L28 10z")  # wings
    plane_win = "".join(rect(x, 10, 1.6, 1.4) for x in range(18, 44, 4))
    boat = ("M2 16Q22 24 44 15L41 19Q22 25 5 19z"            # hull of a small boat (ghe)
            "M28 15V7")                                       # the oar post
    boat_body = "M14 16V10a4 4 0 0 1 8 0V16z"                  # the rower
    hat = "M11 10L18 4L25 10z"                                 # nón lá
    birds = "".join(f"M{x} {y}q3 -3 6 0q3 -3 6 0" for x, y in ((2, 12), (16, 6), (28, 14), (40, 4), (46, 16)))
    o = [
        f'<svg class="act act--plane" data-actor="plane" data-dx="1600" data-dy="40" data-ms="5000" viewBox="0 0 58 20" aria-hidden="true" focusable="false">'
        f'<path fill="{c("mark")}" d="{plane}"/><path fill="{c("ripple")}" d="{plane_win}"/></svg>',
        f'<svg class="act act--boat" data-actor="boat" data-dx="-300" data-dy="0" data-ms="6000" viewBox="0 0 46 26" aria-hidden="true" focusable="false">'
        f'<path fill="{c("boat")}" d="{boat}{boat_body}"/><path fill="none" stroke="{c("boat")}" stroke-width="1.4" stroke-linecap="round" d="M27 8L36 22"/>'
        f'<path fill="{c("hat")}" d="{hat}"/></svg>',
        f'<svg class="act act--birds" data-actor="birds" data-dx="520" data-dy="-36" data-ms="4000" viewBox="0 0 60 22" aria-hidden="true" focusable="false">'
        f'<path fill="none" stroke="{c("near")}" stroke-width="1.5" stroke-linecap="round" d="{birds}"/></svg>',
    ]
    return ACTORS_COMMENT + "\n".join(o) + "\n"


ACTORS_COMMENT = (
    "{#- Day actors (R2-PLAN § 2.1, § 2.3), generated by tools/art/day.py: the plane, the boat and the "
    "birds, each its own small <svg> box. Printed inside <template id=\"qd-actors-day\">, so nothing "
    "here renders until features/scene.js clones it into .scene__life. Start boxes: .act--* in "
    "css/scene-day.css; travel: data-dx, data-dy (art units), data-ms. Contract in tools/art/NOTES.md. -#}\n"
)

COMMENT = (
    "{#- Day scene, inlined (RQ-04), generated by tools/art/day.py (drawn for qdash, Apache-2.0; "
    "landmark notes in tools/art/NOTES.md). The sky, then the city on its river, the one still "
    "backdrop of every page. The landmarks are the ones [scene] landmarks lists, placed by "
    "views/sky.rs. -#}\n"
)


def template_landmarks():
    """askama: the configured landmarks, each at the place the server chose."""
    parts = ["{%- for l in scene.landmarks %}", f'<g transform="translate({{{{ l.x }}}} {BANK})">']
    for i, lid in enumerate(LANDMARKS):
        kw = "if" if i == 0 else "else if"
        parts.append(f'{{%- {kw} l.id == "{lid}" %}}{{#- lm:{lid} w={LANDMARKS[lid][0]} #}}{landmark_svg(lid)}')
    parts.append("{%- endif %}</g>{%- endfor %}")
    return "".join(parts)


def static_landmarks(ids):
    return "".join(f'<g transform="translate({x} {BANK})">{landmark_svg(i)}</g>' for i, x in zip(ids, place(ids)))


def scene_partial():
    return COMMENT + "\n".join([sky(), city(template_landmarks())]) + "\n"


def standalone():
    """a preview file: the sky and the city with the default landmarks"""
    body = city(static_landmarks(DEFAULT))
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{X0} 0 {XW} 360">\n'
            + sky().replace(f"<svg class=\"scene__art scene__art--day scene__sky\" {V}>", "<g>").replace("</svg>", "</g>")
            + "\n" + body.split(">", 1)[1].rsplit("</svg>", 1)[0] + "\n</svg>\n")


def main(argv):
    files = {PARTIAL: scene_partial(), ACTORS: actors()}
    if "--check" in argv:
        bad = 0
        for p, text in files.items():
            with open(p, encoding="utf-8") as fh:
                same = fh.read() == text
            print(f"{os.path.relpath(p, ROOT)}: {'same' if same else 'DIFFERS'}")
            bad |= not same
        return 1 if bad else 0
    for p, text in files.items():
        with open(p, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
    if "--svg" in argv:
        out = argv[argv.index("--svg") + 1]
        with open(os.path.join(out, SVG_NAME), "w", encoding="utf-8", newline="\n") as fh:
            fh.write(standalone())
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
