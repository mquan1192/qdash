"""Occasion decorations of the page (drawn for qdash, Apache-2.0; rules in
docs/mockups/h1v2/art/README.md, placement in web/css/occasion.css).
Deterministic: fixed seeds, no dependency beyond the Python standard library.

Every decoration has two pieces, both small and flat:

  deco-<id>-hang.svg    a short garland that hangs in the strip of sky
                        between the header and the Today card (under
                        1100 px: phones and tablets), 240 x 72
  deco-<id>-corner.svg  a piece that rises from the bottom-left corner of
                        the band under the cards (1100 px and wider); the
                        page mirrors it into the bottom-right corner with
                        <use href="#deco-<id>-corner">, 300 x 120

for <id> = tet, trung-thu, noel, co-do (30/4 and 2/9), ong-tao (23 tháng
Chạp), hoa (8/3), thieu-nhi (1/6) and halloween, plus
deco-rain.svg (a pattern over the whole scene, the rain look) and
deco-moon-ring.svg (the Trung thu ring as a symbol for the night scene,
centred on the moon; not printed by components/deco.html).

Run from the repository root:

  python3 tools/art/decos.py DIR      writes every file into DIR
  python3 tools/art/decos.py --check  writes nothing; exits 1 when a file
                                      differs from the committed one in
                                      web/art/, or one is missing

Edit this script, never its output, then regenerate and re-measure.
"""
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
COMMITTED = os.path.join(ROOT, "web", "art")


def f(v):
    s = f"{round(v, 1):.1f}".rstrip("0").rstrip(".")
    return "0" if s == "-0" else s


def circ(cx, cy, r):
    return f"M{f(cx - r)} {f(cy)}a{f(r)} {f(r)} 0 1 0 {f(2 * r)} 0a{f(r)} {f(r)} 0 1 0 {f(-2 * r)} 0z"


def dot(x, y):
    return f"M{f(x)} {f(y)}h0"


def flower(cx, cy, r, rot=0):
    """five round petals"""
    s = ""
    for i in range(5):
        a = math.radians(rot - 90 + i * 72)
        s += circ(cx + r * .95 * math.cos(a), cy + r * .95 * math.sin(a), r * .78)
    return s


def star(cx, cy, R, r, rot=-90):
    """five-pointed star, outer radius R, inner r"""
    pts = []
    for i in range(10):
        a = math.radians(rot + i * 36)
        rr = R if i % 2 == 0 else r
        pts.append((cx + rr * math.cos(a), cy + rr * math.sin(a)))
    return "M" + "L".join(f"{f(x)} {f(y)}" for x, y in pts) + "z", pts


def var(n, d):
    return f"var(--{n}, {d})"


def qpt(a, c, b, t):
    """point at t on the quadratic curve a-c-b"""
    return tuple((1 - t) ** 2 * a[i] + 2 * (1 - t) * t * c[i] + t * t * b[i] for i in (0, 1))


HEAD = 'xmlns="http://www.w3.org/2000/svg" aria-hidden="true" focusable="false"'
RED, RED2, GOLD = ("deco-red", "#D8433A"), ("deco-red-2", "#A82E26"), ("deco-gold", "#DDAD50")
WOOD, LEAF = ("deco-wood", "#6B4A35"), ("deco-leaf", "#7FB069")
MAI, MAI_LINE, MAI_EYE = ("deco-mai", "#F7C948"), ("deco-mai-line", "#D49A22"), ("deco-mai-eye", "#E0791F")
DAO, DAO_LINE, DAO_EYE = ("deco-dao", "#F6B3C4"), ("deco-dao-line", "#DE7F99"), ("deco-dao-eye", "#C8496C")
STRING, ORANGE, CANDLE = ("deco-string", "#8A6A4A"), ("deco-orange", "#F08A3C"), ("deco-candle", "#FFE08A")
WIRE, SNOW, PINE = ("deco-wire", "#4F6B5F"), ("deco-snow", "#FFFFFF"), ("deco-pine", "#4E8F6E")
BULBS = [("deco-bulb-1", "#E0574A"), ("deco-bulb-2", "#F2C14E"), ("deco-bulb-3", "#5FAE7E"), ("deco-bulb-4", "#7FC6D6")]


def v(c):
    return var(*c)


def lantern(cx, top, w, h, string_from):
    """round lantern hanging from (cx, string_from): body, ribs, caps, tassel, string"""
    body = f"M{f(cx)} {f(top)}c{f(w * .62)} 0 {f(w * .62)} {f(h)} 0 {f(h)}c{f(-w * .62)} 0 {f(-w * .62)} {f(-h)} 0 {f(-h)}z"
    ribs = (f"M{f(cx)} {f(top)}V{f(top + h)}"
            f"M{f(cx - w * .2)} {f(top + 1)}c{f(-w * .16)} {f(h * .3)} {f(-w * .16)} {f(h * .7)} 0 {f(h - 2)}"
            f"M{f(cx + w * .2)} {f(top + 1)}c{f(w * .16)} {f(h * .3)} {f(w * .16)} {f(h * .7)} 0 {f(h - 2)}")
    caps = (f"M{f(cx - w * .22)} {f(top - 3)}h{f(w * .44)}v4h{f(-w * .44)}z"
            f"M{f(cx - w * .22)} {f(top + h - 1)}h{f(w * .44)}v4h{f(-w * .44)}z")
    tassel = f"M{f(cx)} {f(top + h + 3)}v{f(h * .4)}M{f(cx - 2)} {f(top + h + 4)}l-1 {f(h * .3)}M{f(cx + 2)} {f(top + h + 4)}l1 {f(h * .3)}"
    string = f"M{f(cx)} {f(string_from)}V{f(top - 3)}"
    return body, ribs, caps, tassel, string


def lanterns(o, ls, fills):
    """draw lanterns `ls` (from lantern()) with body fills `fills`"""
    o.append(f'<path fill="none" stroke="{v(GOLD)}" stroke-width="1.3" d="{"".join(p[4] for p in ls)}"/>')
    for p, fill in zip(ls, fills):
        o.append(f'<path fill="{v(fill)}" d="{p[0]}"/>')
    o.append(f'<path fill="none" stroke="{v(RED2)}" stroke-width="1.1" d="{"".join(p[1] for p in ls)}"/>')
    o.append(f'<path fill="{v(GOLD)}" d="{"".join(p[2] for p in ls)}"/>')
    o.append(f'<path fill="none" stroke="{v(GOLD)}" stroke-width="1.4" d="{"".join(p[3] for p in ls)}"/>')


def blossoms(o, rnd, items, petal, line, eye):
    """five-petal flowers (x, y, r) and their centres"""
    fp, fc = "", ""
    for x, y, r in items:
        fp += flower(x, y, r, rnd.uniform(0, 72))
        fc += circ(x, y, r * .36)
    o.append(f'<path fill="{v(petal)}" stroke="{v(line)}" stroke-width="1" d="{fp}"/>')
    o.append(f'<path fill="{v(eye)}" d="{fc}"/>')


def leaves(o, items, size=11):
    s = ""
    for x, y, a in items:
        r = math.radians(a)
        dx, dy = size * math.cos(r), size * math.sin(r)
        s += f"M{f(x)} {f(y)}q{f(dx * .5 - dy * .35)} {f(dy * .5 + dx * .35)} {f(dx)} {f(dy)}q{f(-dx * .5 + dy * .35)} {f(-dy * .5 - dx * .35)} {f(-dx)} {f(-dy)}z"
    o.append(f'<path fill="{v(LEAF)}" d="{s}"/>')


def star_lantern(o, cx, cy, R):
    """đèn ông sao: a red five-pointed star with a gold rim, its frame and a candle"""
    d, pts = star(cx, cy, R, R * .43)
    frame = "".join(f"M{f(cx)} {f(cy)}L{f(pts[i][0])} {f(pts[i][1])}" for i in range(0, 10, 2))
    o.append(f'<path fill="{v(RED)}" stroke="{v(GOLD)}" stroke-width="1.8" stroke-linejoin="round" d="{d}"/>')
    o.append(f'<path fill="none" stroke="{v(RED2)}" stroke-width="1" d="{frame}"/>')
    o.append(f'<path fill="{v(CANDLE)}" d="{circ(cx, cy, R * .24)}"/>')
    o.append(f'<path fill="none" stroke="{v(GOLD)}" stroke-width="1.4" stroke-linecap="round" '
             f'd="M{f(pts[4][0])} {f(pts[4][1])}v{f(R * .5)}M{f(pts[6][0])} {f(pts[6][1])}v{f(R * .5)}"/>')


def flag(x, y, w, h, wave):
    """a waving flag with its hoist edge at x, top at y: outline path"""
    return (f"M{f(x)} {f(y)}c{f(w * .3)} {f(-wave)} {f(w * .6)} {f(wave)} {f(w)} 0"
            f"v{f(h)}c{f(-w * .4)} {f(wave)} {f(-w * .7)} {f(-wave)} {f(-w)} 0z")


def svg(view, gid, body):
    return "\n".join([f'<svg {HEAD} viewBox="{view}">', f'<g id="{gid}" stroke-linecap="round" stroke-linejoin="round">'] + body + ["</g></svg>"]) + "\n"


HANG = "0 0 240 72"
CORNER = "0 0 300 120"
# the garland's string: from the top-left to the top-right, sagging
A, C, B = (2, 3), (120, 30), (238, 3)


def string_path(stroke, width=1.4):
    return f'<path fill="none" stroke="{v(stroke)}" stroke-width="{width}" d="M{A[0]} {A[1]}Q{C[0]} {C[1]} {B[0]} {B[1]}"/>'


# ------------------------------------------------------------------ Tết
def tet_hang():
    rnd = random.Random(7)
    o = [string_path(GOLD)]
    # a mai sprig tied at the left end, a đào sprig at the right end
    o.append(f'<path fill="none" stroke="{v(WOOD)}" stroke-width="2.2" d="M0 6c12 2 22 8 34 18M14 9c2 7 1 12-2 17M206 18c10-6 20-11 34-12M222 10c-1 6 1 12 5 16"/>')
    leaves(o, [(24, 14, 40), (9, 22, 100), (214, 12, -30), (230, 22, 70)], 9)
    blossoms(o, rnd, [(8, 6, 5.5), (22, 13, 6.5), (34, 24, 5.5), (12, 27, 5)], MAI, MAI_LINE, MAI_EYE)
    blossoms(o, rnd, [(232, 6, 5.5), (215, 14, 6.5), (226, 27, 5.5)], DAO, DAO_LINE, DAO_EYE)
    # two red lanterns on the string, and a gold coin-knot in the middle
    p1, p2 = qpt(A, C, B, .33), qpt(A, C, B, .67)
    lanterns(o, [lantern(p1[0], p1[1] + 12, 26, 22, p1[1]), lantern(p2[0], p2[1] + 12, 26, 22, p2[1])], [RED, RED])
    m = qpt(A, C, B, .5)
    o.append(f'<path fill="{v(GOLD)}" stroke="{v(RED2)}" stroke-width="1" d="M{f(m[0])} {f(m[1] - 1)}l6 6l-6 6l-6-6z"/>')
    o.append(f'<path fill="none" stroke="{v(RED)}" stroke-width="1.6" d="M{f(m[0])} {f(m[1] + 11)}v9"/>')
    return svg(HANG, "deco-tet-hang", o)


def tet_corner():
    rnd = random.Random(8)
    o = []
    # a mai branch rising from the corner towards the upper right, two twigs
    o.append(f'<path fill="none" stroke="{v(WOOD)}" stroke-width="4" d="M-4 124C30 96 64 70 112 56S180 34 214 20"/>')
    o.append(f'<path fill="none" stroke="{v(WOOD)}" stroke-width="2.6" d="M60 76c6-16 14-26 26-32M128 52c10 8 16 16 18 28M168 36c6-10 14-16 26-18"/>')
    leaves(o, [(46, 86, -40), (98, 50, -70), (150, 44, 20), (190, 28, -20), (138, 70, 60)])
    blossoms(o, rnd, [(30, 100, 8), (62, 74, 8.5), (88, 44, 7.5), (118, 54, 8), (146, 78, 7.5), (176, 36, 8), (196, 18, 7), (214, 22, 6.5), (84, 64, 6)],
             MAI, MAI_LINE, MAI_EYE)
    buds = "".join(dot(x, y) for x, y in [(44, 90), (104, 50), (160, 42), (206, 14), (74, 58), (134, 62)])
    o.append(f'<path fill="none" stroke="{v(MAI)}" stroke-width="5" d="{buds}"/>')
    # a red lantern hanging from the branch
    lanterns(o, [lantern(244, 40, 30, 26, 12)], [RED])
    o.append(f'<path fill="none" stroke="{v(WOOD)}" stroke-width="2.2" d="M212 21c12-5 22-8 32-9"/>')
    return svg(CORNER, "deco-tet-corner", o)


# ------------------------------------------------------------------ Trung thu
def trungthu_hang():
    o = [string_path(STRING, 1.3)]
    p1, p2, p3 = qpt(A, C, B, .2), qpt(A, C, B, .5), qpt(A, C, B, .8)
    lanterns(o, [lantern(p1[0], p1[1] + 10, 24, 20, p1[1]), lantern(p3[0], p3[1] + 10, 22, 19, p3[1])], [RED, ORANGE])
    o.append(f'<path fill="none" stroke="{v(STRING)}" stroke-width="1.2" d="M{f(p2[0])} {f(p2[1])}v8"/>')
    star_lantern(o, p2[0], p2[1] + 24, 16)
    return svg(HANG, "deco-trung-thu-hang", o)


def trungthu_corner():
    o = []
    # a bamboo pole leaning from the corner with a star lantern; a round lantern on a second stick
    o.append(f'<path fill="none" stroke="{v(WOOD)}" stroke-width="3.2" d="M18 124L92 30M70 124L132 64"/>')
    o.append(f'<path fill="none" stroke="{v(GOLD)}" stroke-width="1.6" d="M37.5 99l5 1M57 74l5 1"/>')
    star_lantern(o, 100, 22, 20)
    lanterns(o, [lantern(150, 70, 28, 24, 60)], [ORANGE])
    o.append(f'<path fill="none" stroke="{v(WOOD)}" stroke-width="2" d="M132 64c6-4 12-5 18-4"/>')
    # a small mooncake on the ground: a round box with a scalloped rim
    sc = ""
    for i in range(10):
        a0, a1 = math.radians(i * 36), math.radians((i + 1) * 36)
        x0, y0 = 196 + 13 * math.cos(a0), 108 + 9 * math.sin(a0)
        x1, y1 = 196 + 13 * math.cos(a1), 108 + 9 * math.sin(a1)
        sc += (f"M{f(x0)} {f(y0)}" if i == 0 else "") + f"A3.6 3.6 0 0 1 {f(x1)} {f(y1)}"
    o.append(f'<path fill="{v(("deco-cake", "#D9A35A"))}" stroke="{v(("deco-cake-line", "#9A6A32"))}" stroke-width="1.2" d="{sc}z"/>')
    o.append(f'<path fill="none" stroke="{v(("deco-cake-line", "#9A6A32"))}" stroke-width="1" d="{circ(196, 108, 5)}"/>')
    return svg(CORNER, "deco-trung-thu-corner", o)


# ------------------------------------------------------------------ Noel
def noel_hang():
    rnd = random.Random(25)
    o = []
    wire, caps = "", ""
    bulbs = ["", "", "", ""]
    k = 0
    for a, b in [(0, 80), (80, 160), (160, 240)]:
        pa, pc, pb = (a, 3), ((a + b) / 2, 30), (b, 3)
        wire += f"M{a} 3Q{f((a + b) / 2)} 30 {b} 3"
        for t in (.25, .5, .75):
            x, y = qpt(pa, pc, pb, t)
            caps += f"M{f(x - 2)} {f(y)}h4v3.5h-4z"
            bulbs[k % 4] += f"M{f(x)} {f(y + 3.5)}c4 1 4.5 8 0 11c-4.5-3-4-10 0-11z"
            k += 1
    o.append(f'<path fill="none" stroke="{v(WIRE)}" stroke-width="1.3" d="{wire}"/>')
    o.append(f'<path fill="{v(WIRE)}" d="{caps}"/>')
    for i, c in enumerate(BULBS):
        o.append(f'<path fill="{v(c)}" d="{bulbs[i]}"/>')
    snow = "".join(dot(rnd.uniform(6, 234), rnd.uniform(36, 68)) for _ in range(9))
    o.append(f'<path fill="none" stroke="{v(SNOW)}" stroke-width="3" opacity=".8" d="{snow}"/>')
    return svg(HANG, "deco-noel-hang", o)


def noel_corner():
    rnd = random.Random(26)
    o = []
    # a little pine: trunk, three tiers, a gold star, a few lights; snow on the ground
    o.append(f'<path fill="{v(WOOD)}" d="M66 104h12v16h-12z"/>')
    tiers = "M72 18L104 58h-12L114 84h-14L124 108H20L44 84H30L52 58H40z"
    o.append(f'<path fill="{v(PINE)}" stroke="{v(("deco-pine-2", "#3B7358"))}" stroke-width="1.4" d="{tiers}"/>')
    o.append(f'<path fill="none" stroke="{v(SNOW)}" stroke-width="2.4" opacity=".85" d="M56 56q16 6 32 0M42 82q30 8 60 0"/>')
    d, _ = star(72, 16, 9, 3.8)
    o.append(f'<path fill="{v(BULBS[1])}" stroke="{v(GOLD)}" stroke-width="1" d="{d}"/>')
    lights = [(62, 44), (82, 50), (54, 70), (90, 74), (72, 64), (40, 96), (64, 94), (100, 98), (86, 90)]
    for i, c in enumerate(BULBS):
        o.append(f'<path fill="{v(c)}" d="{"".join(circ(x, y, 2.6) for j, (x, y) in enumerate(lights) if j % 4 == i)}"/>')
    o.append(f'<path fill="{v(SNOW)}" opacity=".9" d="M-4 112c40-8 90-8 150 0c40 5 70 4 110 0v12H-4z"/>')
    snow = "".join(dot(rnd.uniform(130, 290), rnd.uniform(10, 96)) for _ in range(10))
    o.append(f'<path fill="none" stroke="{v(SNOW)}" stroke-width="3.2" opacity=".85" d="{snow}"/>')
    return svg(CORNER, "deco-noel-corner", o)


# ------------------------------------------------------------------ cờ đỏ (30/4, 2/9)
FLAG_RED, FLAG_STAR = ("deco-flag", "#DA3B2F"), ("deco-flag-star", "#F6CB3F")


def codo_hang():
    o = [string_path(STRING, 1.2)]
    flags, stars = "", ""
    for i in range(7):
        t = .08 + i * .14
        x, y = qpt(A, C, B, t)
        x2, y2 = qpt(A, C, B, t + .07)
        ang = math.degrees(math.atan2(y2 - y, x2 - x))
        # a small flag hanging from the string, tilted with it
        flags += f'<path transform="rotate({f(ang)} {f(x)} {f(y)})" d="M{f(x)} {f(y)}h22v15c-7 2-15-2-22 0z"/>'
        s, _ = star(x + 11, y + 7.5, 4.6, 1.9)
        stars += f'<path transform="rotate({f(ang)} {f(x)} {f(y)})" d="{s}"/>'
    o.append(f'<g fill="{v(FLAG_RED)}">{flags}</g>')
    o.append(f'<g fill="{v(FLAG_STAR)}">{stars}</g>')
    return svg(HANG, "deco-co-do-hang", o)


def codo_corner():
    o = []
    # a flag on a pole planted in the corner, and a small one beside it
    o.append(f'<path fill="none" stroke="{v(WOOD)}" stroke-width="3" d="M34 124L50 14M88 124l8-52"/>')
    o.append(f'<path fill="{v(GOLD)}" d="{circ(50.5, 11, 3.4)}{circ(96.4, 69.5, 2.4)}"/>')
    o.append(f'<path fill="{v(FLAG_RED)}" stroke="{v(RED2)}" stroke-width="1" d="{flag(49, 16, 78, 50, 7)}{flag(95.5, 74, 40, 26, 4)}"/>')
    s1, _ = star(88, 41, 12, 4.9)
    s2, _ = star(115.5, 87, 6.4, 2.6)
    o.append(f'<path fill="{v(FLAG_STAR)}" d="{s1}{s2}"/>')
    return svg(CORNER, "deco-co-do-corner", o)


# ------------------------------------------------------------------ ông Công ông Táo (23 tháng Chạp): the carps that carry them to heaven
CARP, CARP2, CARP_LINE = ("deco-carp", "#E8693A"), ("deco-carp-2", "#F6B45E"), ("deco-carp-line", "#A83F1E")
CLOUD, WAVE = ("deco-cloud", "#F4E3BE"), ("deco-wave", "#6FB3B8")


def carp(o, x, y, size, turn):
    """a carp swimming to the right, its middle at (x, y), `size` times 60 x 30, turned by `turn` degrees"""
    o.append(f'<g transform="translate({f(x)} {f(y)}) rotate({f(turn)}) scale({size})" stroke="{v(CARP_LINE)}" stroke-width="1.4">')
    # tail and fins, then the body, the paler belly, scales, gill, whisker and eye
    o.append(f'<path fill="{v(CARP2)}" d="M-20 0C-28-3-34-10-40-13C-38-6-37-3-34 0C-38 4-39 8-41 14C-33 11-27 5-20 0zM-6-10C-3-18 6-19 13-16C10-13 9-11 9-9zM0 9C-3 14-8 16-12 16C-11 12-9 10-7 8z"/>')
    o.append(f'<path fill="{v(CARP)}" d="M-22 0C-12-13 14-15 27-3Q29 0 27 3C14 13-12 12-22 0z"/>')
    o.append(f'<path fill="{v(CARP2)}" stroke="none" d="M-12 5.5C2 11 17 9.5 26 3.4C14 5 0 6-12 5.5z"/>')
    o.append(f'<path fill="none" d="M15-9q-5 8 0 16M-11-3q3 3 0 6M-4-6q3 3 0 6M-4 1q3 3 0 6M3-7q3 3 0 6M3 0q3 3 0 6M27 2q3 2 3 6"/>')
    o.append(f'<path fill="{v(CARP_LINE)}" stroke="none" d="{circ(20.5, -3, 1.9)}"/></g>')


def cloud(x, y, w):
    """a lucky cloud: three round heads on a flat foot"""
    return (f"M{f(x)} {f(y)}a{f(w * .16)} {f(w * .16)} 0 0 1 {f(w * .1)} {f(-w * .3)}a{f(w * .2)} {f(w * .2)} 0 0 1 {f(w * .38)} {f(-w * .08)}"
            f"a{f(w * .17)} {f(w * .17)} 0 0 1 {f(w * .32)} {f(w * .1)}a{f(w * .14)} {f(w * .14)} 0 0 1 {f(w * .06)} {f(w * .28)}z")


def ongtao_hang():
    o = [string_path(GOLD)]
    p1, p2, p3 = qpt(A, C, B, .2), qpt(A, C, B, .5), qpt(A, C, B, .8)
    o.append(f'<path fill="{v(CLOUD)}" stroke="{v(GOLD)}" stroke-width="1.2" d="{cloud(p1[0] - 17, p1[1] + 24, 34)}{cloud(p3[0] - 17, p3[1] + 24, 34)}"/>')
    o.append(f'<path fill="none" stroke="{v(GOLD)}" stroke-width="1.2" d="M{f(p1[0])} {f(p1[1])}v8M{f(p2[0])} {f(p2[1])}v14M{f(p3[0])} {f(p3[1])}v8"/>')
    carp(o, p2[0] + 4, p2[1] + 27, .95, -10)
    return svg(HANG, "deco-ong-tao-hang", o)


def ongtao_corner():
    o = []
    # waves in the corner, a big carp leaping out of them, a small one after it, lucky clouds ahead
    o.append(f'<path fill="{v(CLOUD)}" stroke="{v(GOLD)}" stroke-width="1.4" d="{cloud(196, 34, 58)}{cloud(140, 100, 40)}"/>')
    carp(o, 112, 48, 1.5, -32)
    carp(o, 40, 78, .85, -44)
    waves = "M-4 124V104" + "".join("q8-12 17 0t17 0" for _ in range(4)) + "q10-10 20 2q8 8 26 18z"
    o.append(f'<path fill="{v(WAVE)}" opacity=".9" d="{waves}"/>')
    o.append(f'<path fill="none" stroke="{v(CLOUD)}" stroke-width="1.8" opacity=".9" d="M4 113q8-9 17 0t17 0M58 114q8-9 17 0t17 0M112 113q8-9 17 0"/>')
    o.append(f'<path fill="none" stroke="{v(WAVE)}" stroke-width="4" d="{dot(66, 90)}{dot(76, 80)}{dot(22, 92)}{dot(92, 92)}"/>')
    return svg(CORNER, "deco-ong-tao-corner", o)


# ------------------------------------------------------------------ hoa (8/3)
ROSE, ROSE_LINE, ROSE_EYE = ("deco-rose", "#EE86A6"), ("deco-rose-line", "#C24F76"), ("deco-rose-eye", "#F7D774")
LILAC, LILAC_LINE = ("deco-lilac", "#C3A3E0"), ("deco-lilac-line", "#8E69B4")


def hoa_hang():
    rnd = random.Random(83)
    o = [string_path(LEAF, 2)]
    ts = [.06, .2, .35, .5, .65, .8, .94]
    pts = [qpt(A, C, B, t) for t in ts]
    leaves(o, [(x, y, a) for (x, y) in pts for a in (35, 145)], 13)
    leaves(o, [(*qpt(A, C, B, t), 90) for t in (.13, .28, .42, .58, .72, .87)], 10)
    blossoms(o, rnd, [(x, y + 3, 7.5 if i == 3 else 6) for i, (x, y) in enumerate(pts) if i % 2], ROSE, ROSE_LINE, ROSE_EYE)
    blossoms(o, rnd, [(x, y + 3, 5) for i, (x, y) in enumerate(pts) if not i % 2], LILAC, LILAC_LINE, ROSE_EYE)
    return svg(HANG, "deco-hoa-hang", o)


def hoa_corner():
    rnd = random.Random(84)
    o = []
    # a flower bed growing from the corner: stems, leaves, big and small flowers, buds
    stems = [(24, 40, 10), (62, 26, 18), (100, 52, 60), (136, 70, 112), (172, 88, 158), (206, 98, 200)]
    o.append(f'<path fill="none" stroke="{v(LEAF)}" stroke-width="2.6" d="{"".join(f"M{b} 124Q{b} {f((y + 124) / 2)} {x} {y}" for x, y, b in stems)}"/>')
    leaves(o, [(16, 96, -50), (20, 84, -140), (44, 78, -30), (52, 62, -150), (76, 96, -40), (78, 88, -150), (118, 104, -30), (124, 94, -150), (162, 108, -30), (202, 112, -20)], 17)
    blossoms(o, rnd, [(24, 40, 12), (100, 52, 11.5), (172, 88, 9)], ROSE, ROSE_LINE, ROSE_EYE)
    blossoms(o, rnd, [(62, 26, 10), (136, 70, 9), (206, 98, 7)], LILAC, LILAC_LINE, ROSE_EYE)
    o.append(f'<path fill="none" stroke="{v(ROSE)}" stroke-width="5" d="{"".join(dot(x, y) for x, y in [(44, 78), (84, 74), (150, 98), (226, 104)])}"/>')
    return svg(CORNER, "deco-hoa-corner", o)


# ------------------------------------------------------------------ thiếu nhi (1/6)
BALLOONS = [("deco-balloon-1", "#EF6F6C"), ("deco-balloon-2", "#F7C04A"), ("deco-balloon-3", "#5DB7DE"), ("deco-balloon-4", "#7CC48A")]
SHINE = ("deco-shine", "#FFFFFF")


def balloons(o, items, foot=None):
    """balloons (x, y, r, colour) with their knots and shine; strings run down, or to the point `foot`"""
    strings = "".join(f"M{f(x)} {f(y + r * 1.32)}" + (f"Q{f(x)} {f((y + foot[1]) / 2 + 8)} {f(foot[0])} {f(foot[1])}" if foot else f"q3 {f(r * .5)} 0 {f(r)}") for x, y, r, _ in items)
    o.append(f'<path fill="none" stroke="{v(STRING)}" stroke-width="1.1" d="{strings}"/>')
    for x, y, r, c in items:
        body = (f"M{f(x)} {f(y - r * 1.1)}C{f(x + r * 1.3)} {f(y - r * 1.1)} {f(x + r * 1.1)} {f(y + r * .7)} {f(x)} {f(y + r * 1.15)}"
                f"C{f(x - r * 1.1)} {f(y + r * .7)} {f(x - r * 1.3)} {f(y - r * 1.1)} {f(x)} {f(y - r * 1.1)}z")
        o.append(f'<path fill="{v(c)}" d="{body}M{f(x)} {f(y + r * 1.1)}l{f(r * .2)} {f(r * .24)}h{f(-r * .4)}z"/>')
    o.append(f'<path fill="none" stroke="{v(SHINE)}" stroke-width="2" opacity=".7" d="{"".join(f"M{f(x - r * .5)} {f(y - r * .2)}q0 {f(-r * .4)} {f(r * .3)} {f(-r * .5)}" for x, y, r, _ in items)}"/>')


def pinwheel(o, x, y, r, foot):
    """chong chóng: four paper blades on a stick down to `foot`"""
    o.append(f'<path fill="none" stroke="{v(WOOD)}" stroke-width="2.4" d="M{f(x)} {f(y)}L{f(foot[0])} {f(foot[1])}"/>')
    for i, c in enumerate(BALLOONS):
        o.append(f'<path fill="{v(c)}" transform="translate({f(x)} {f(y)}) rotate({i * 90 + 12})" d="M0 0L0 {f(-r)}Q{f(r * .9)} {f(-r * .8)} {f(r * .55)} {f(-r * .4)}z"/>')
    o.append(f'<path fill="{v(GOLD)}" d="{circ(x, y, r * .14)}"/>')


def thieunhi_hang():
    o = [string_path(STRING, 1.3)]
    # paper bunting on the string
    for i in range(8):
        x, y = qpt(A, C, B, .05 + i * .118)
        x2, y2 = qpt(A, C, B, .05 + i * .118 + .075)
        o.append(f'<path fill="{v(BALLOONS[i % 4])}" d="M{f(x)} {f(y)}L{f(x2)} {f(y2)}L{f((x + x2) / 2)} {f((y + y2) / 2 + 17)}z"/>')
    return svg(HANG, "deco-thieu-nhi-hang", o)


def thieunhi_corner():
    o = []
    # a bunch of balloons tied in the corner, a pinwheel and a small one beside it
    balloons(o, [(26, 44, 18, BALLOONS[2]), (92, 40, 18, BALLOONS[3]), (58, 26, 20, BALLOONS[0]), (62, 62, 16, BALLOONS[1])], (58, 124))
    pinwheel(o, 148, 62, 27, (140, 124))
    pinwheel(o, 200, 90, 17, (204, 124))
    return svg(CORNER, "deco-thieu-nhi-corner", o)


# ------------------------------------------------------------------ Halloween (31/10)
PUMPKIN, PUMPKIN_LINE = ("deco-pumpkin", "#EE8432"), ("deco-pumpkin-line", "#B4551B")
BAT, GLOW = ("deco-bat", "#5A4A78"), ("deco-pumpkin-glow", "#FFE08A")


def pumpkin(o, x, y, r, face=True):
    """a round pumpkin with ribs and a stem, and a smiling lantern face"""
    e = lambda dx, rx: f"M{f(x + dx - rx)} {f(y)}a{f(rx)} {f(r * .82)} 0 1 0 {f(2 * rx)} 0a{f(rx)} {f(r * .82)} 0 1 0 {f(-2 * rx)} 0z"  # noqa: E731
    o.append(f'<path fill="none" stroke="{v(LEAF)}" stroke-width="{f(max(2, r * .18))}" d="M{f(x)} {f(y - r * .78)}q0 {f(-r * .3)} {f(r * .28)} {f(-r * .38)}"/>')
    o.append(f'<g fill="{v(PUMPKIN)}" stroke="{v(PUMPKIN_LINE)}" stroke-width="1.2"><path d="{e(-r * .52, r * .5)}{e(r * .52, r * .5)}"/><path d="{e(0, r * .55)}"/></g>')
    if face:
        o.append(f'<path fill="{v(GLOW)}" stroke="{v(PUMPKIN_LINE)}" stroke-width=".8" d="M{f(x - r * .55)} {f(y - r * .05)}l{f(r * .2)} {f(-r * .32)}l{f(r * .2)} {f(r * .32)}z'
                 f'M{f(x + r * .15)} {f(y - r * .05)}l{f(r * .2)} {f(-r * .32)}l{f(r * .2)} {f(r * .32)}z'
                 f'M{f(x - r * .6)} {f(y + r * .18)}q{f(r * .6)} {f(r * .28)} {f(r * 1.2)} 0q{f(-r * .22)} {f(r * .46)} {f(-r * .6)} {f(r * .46)}t{f(-r * .6)} {f(-r * .46)}z"/>')


def bat(x, y, s):
    """a bat seen from the front, 2 x 26 s wide"""
    half = [(3, -5), (4, -9), (6, -5), (12, -8), (19, -9), (26, -3), (20, -2), (17, 3), (12, 0), (7, 4), (0, 9)]
    pts = [(0, -4)] + half + [(-a, b) for a, b in reversed(half[:-1])]
    return "M" + "L".join(f"{f(x + a * s)} {f(y + b * s)}" for a, b in pts) + "z"


def halloween_hang():
    o = [string_path(BAT, 1.3)]
    ps = [qpt(A, C, B, t) for t in (.14, .32, .5, .68, .86)]
    o.append(f'<path fill="none" stroke="{v(BAT)}" stroke-width="1.2" d="{"".join(f"M{f(x)} {f(y)}v9" for x, y in ps)}"/>')
    for i in (0, 2, 4):
        pumpkin(o, ps[i][0], ps[i][1] + 20, 12 if i == 2 else 10)
    o.append(f'<path fill="{v(BAT)}" d="{bat(ps[1][0], ps[1][1] + 14, .62)}{bat(ps[3][0], ps[3][1] + 14, .62)}"/>')
    return svg(HANG, "deco-halloween-hang", o)


def halloween_corner():
    o = []
    # a bare branch from the corner with a bat over it, two lantern pumpkins on the ground
    o.append(f'<path fill="none" stroke="{v(WOOD)}" stroke-width="3.6" d="M-4 74C16 60 30 46 44 18"/>')
    o.append(f'<path fill="none" stroke="{v(WOOD)}" stroke-width="2.2" d="M16 59C34 54 48 52 64 40M32 40C28 30 20 24 14 12M48 50q10 0 16 8"/>')
    o.append(f'<path fill="{v(BAT)}" d="{bat(128, 26, 1.05)}{bat(206, 54, .7)}{bat(86, 14, .55)}"/>')
    pumpkin(o, 62, 92, 28)
    pumpkin(o, 122, 102, 18)
    pumpkin(o, 160, 109, 11, False)
    return svg(CORNER, "deco-halloween-corner", o)


# ------------------------------------------------------------------ rain: a pattern tile filling any box at a constant size
def rain():
    rnd = random.Random(11)
    lines = ""
    for i in range(14):
        x, y = rnd.uniform(0, 180), rnd.uniform(0, 180)
        ln = rnd.uniform(12, 24)
        lines += f"M{f(x)} {f(y)}l{f(-ln * .28)} {f(ln)}"
        # wrap copies so the tile seams vanish
        if y + ln > 180:
            lines += f"M{f(x)} {f(y - 180)}l{f(-ln * .28)} {f(ln)}"
        if x - ln * .28 < 0:
            lines += f"M{f(x + 180)} {f(y)}l{f(-ln * .28)} {f(ln)}"
    o = [f'<svg {HEAD} width="100%" height="100%">',
         '<defs><pattern id="qd-rain" width="180" height="180" patternUnits="userSpaceOnUse">'
         f'<path fill="none" stroke="{var("deco-rain", "#7FA79C")}" stroke-width="1.3" stroke-linecap="round" opacity=".5" d="{lines}"/>'
         "</pattern></defs>",
         '<rect id="deco-rain" width="100%" height="100%" fill="url(#qd-rain)"/>', "</svg>"]
    return "\n".join(o) + "\n"


# ------------------------------------------------------------------ the Trung thu ring around the moon (symbol)
def moon_ring():
    o = [f'<svg {HEAD} viewBox="-50 -50 100 100">', "<defs>"]
    o.append(f'<radialGradient id="qd-ttglow"><stop offset=".5" stop-color="{var("deco-glow", "#F3D58A")}" stop-opacity="0"/>'
             f'<stop offset=".74" stop-color="{var("deco-glow", "#F3D58A")}" stop-opacity=".22"/>'
             f'<stop offset="1" stop-color="{var("deco-glow", "#F3D58A")}" stop-opacity="0"/></radialGradient>')
    # mooncake ring: scalloped edge like a bánh nướng mould, a dotted ring, a soft gradient band
    sc = ""
    n = 16
    for i in range(n):
        a0 = math.radians(i * 360 / n)
        a1 = math.radians((i + 1) * 360 / n)
        x0, y0 = 38 * math.cos(a0), 38 * math.sin(a0)
        x1, y1 = 38 * math.cos(a1), 38 * math.sin(a1)
        sc += (f"M{f(x0)} {f(y0)}" if i == 0 else "") + f"A7.6 7.6 0 0 1 {f(x1)} {f(y1)}"
    dots = "".join(dot(45 * math.cos(math.radians(i * 15 + 7.5)), 45 * math.sin(math.radians(i * 15 + 7.5))) for i in range(24))
    o.append('<symbol id="trungthu-ring" viewBox="-50 -50 100 100">'
             '<circle r="50" fill="url(#qd-ttglow)"/>'
             f'<path fill="none" stroke="{var("deco-gold", "#DDAD50")}" stroke-width="1.2" opacity=".55" d="{sc}z"/>'
             f'<path fill="none" stroke="{var("deco-gold", "#DDAD50")}" stroke-width="1.8" stroke-linecap="round" opacity=".5" d="{dots}"/>'
             "</symbol>")
    o.append("</defs>")
    o.append('<use href="#trungthu-ring" x="-50" y="-50" width="100" height="100"/>')
    o.append("</svg>")
    return "\n".join(o) + "\n"


FILES = [
    ("deco-tet-hang", tet_hang), ("deco-tet-corner", tet_corner),
    ("deco-trung-thu-hang", trungthu_hang), ("deco-trung-thu-corner", trungthu_corner),
    ("deco-noel-hang", noel_hang), ("deco-noel-corner", noel_corner),
    ("deco-co-do-hang", codo_hang), ("deco-co-do-corner", codo_corner),
    ("deco-ong-tao-hang", ongtao_hang), ("deco-ong-tao-corner", ongtao_corner),
    ("deco-hoa-hang", hoa_hang), ("deco-hoa-corner", hoa_corner),
    ("deco-thieu-nhi-hang", thieunhi_hang), ("deco-thieu-nhi-corner", thieunhi_corner),
    ("deco-halloween-hang", halloween_hang), ("deco-halloween-corner", halloween_corner),
    ("deco-rain", rain), ("deco-moon-ring", moon_ring),
]


def main(argv):
    if argv[:1] == ["--check"]:
        bad = 0
        for name, fn in FILES:
            path = os.path.join(COMMITTED, name + ".svg")
            try:
                with open(path, encoding="utf-8") as fh:
                    same = fh.read() == fn()
            except FileNotFoundError:
                same = False
            bad += not same
            print(f"{os.path.relpath(path, ROOT)}: {'same' if same else 'DIFFERS'}")
        return 1 if bad else 0
    if len(argv) != 1:
        sys.exit(__doc__)
    for name, fn in FILES:
        with open(os.path.join(argv[0], name + ".svg"), "w", encoding="utf-8", newline="\n") as fh:
            fh.write(fn())
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
