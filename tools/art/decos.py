"""Occasion decorations: the Tết and Trung thu corner pieces, the Noel
lights strip and the rain pattern (drawn for qdash, Apache-2.0; rules in
docs/mockups/h1v2/art/README.md). Deterministic: fixed seeds, no dependency
beyond the Python standard library.

Run from the repository root:

  python3 tools/art/decos.py DIR      writes deco-tet.svg, deco-trungthu.svg,
                                      deco-noel.svg and deco-rain.svg into DIR
  python3 tools/art/decos.py --check  writes nothing; exits 1 when a file
                                      differs from the committed one in
                                      docs/mockups/h1v2/art/

Edit this script, never its output, then regenerate and re-measure.
"""
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
COMMITTED = os.path.join(ROOT, "docs", "mockups", "h1v2", "art")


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


def var(n, d):
    return f"var(--{n}, {d})"


HEAD = 'xmlns="http://www.w3.org/2000/svg" aria-hidden="true" focusable="false"'


def lantern(cx, top, w, h, string_from):
    """round red lantern hanging from (cx, string_from): returns dict of path parts"""
    cy = top + h / 2
    body = f"M{f(cx)} {f(top)}c{f(w * .62)} 0 {f(w * .62)} {f(h)} 0 {f(h)}c{f(-w * .62)} 0 {f(-w * .62)} {f(-h)} 0 {f(-h)}z"
    ribs = (f"M{f(cx)} {f(top)}V{f(top + h)}"
            f"M{f(cx - w * .2)} {f(top + 1)}c{f(-w * .16)} {f(h * .3)} {f(-w * .16)} {f(h * .7)} 0 {f(h - 2)}"
            f"M{f(cx + w * .2)} {f(top + 1)}c{f(w * .16)} {f(h * .3)} {f(w * .16)} {f(h * .7)} 0 {f(h - 2)}")
    caps = (f"M{f(cx - w * .22)} {f(top - 4)}h{f(w * .44)}v5h{f(-w * .44)}z"
            f"M{f(cx - w * .22)} {f(top + h - 1)}h{f(w * .44)}v5h{f(-w * .44)}z")
    tassel = f"M{f(cx)} {f(top + h + 4)}v{f(h * .45)}M{f(cx - 2.5)} {f(top + h + 6)}l-1 {f(h * .35)}M{f(cx + 2.5)} {f(top + h + 6)}l1 {f(h * .35)}"
    string = f"M{f(cx)} {f(string_from)}V{f(top - 4)}"
    return body, ribs, caps, tassel, string


# ------------------------------------------------------------------ Tết: mai + đào + two lanterns, top-left corner
def tet():
    rnd = random.Random(7)
    o = [f'<svg {HEAD} viewBox="0 0 300 200">', '<g id="deco-tet" stroke-linecap="round" stroke-linejoin="round">']
    # branches
    mai_branch = "M-4 26C40 30 70 22 104 34S160 44 196 38M70 26c8-10 18-14 30-14M128 40c6 10 8 18 6 28M160 42c10-8 20-10 30-8"
    dao_branch = "M-4 150C26 140 44 120 58 96S82 64 96 58M44 122c12-2 22 2 30 10M60 92c-10-8-14-18-12-28"
    o.append(f'<path fill="none" stroke="{var("deco-wood", "#6B4A35")}" stroke-width="3.2" d="{mai_branch}{dao_branch}"/>')
    # leaves
    leaves = ""
    for x, y, a in [(88, 30, -20), (150, 44, 20), (36, 128, -50), (72, 84, -30), (176, 39, -10)]:
        r = math.radians(a)
        dx, dy = 12 * math.cos(r), 12 * math.sin(r)
        leaves += f"M{f(x)} {f(y)}q{f(dx * .5 - dy * .35)} {f(dy * .5 + dx * .35)} {f(dx)} {f(dy)}q{f(-dx * .5 + dy * .35)} {f(-dy * .5 - dx * .35)} {f(-dx)} {f(-dy)}z"
    o.append(f'<path fill="{var("deco-leaf", "#7FB069")}" d="{leaves}"/>')
    # mai (yellow) flowers along the top branch
    mai = [(20, 28, 7), (54, 26, 8.5), (98, 13, 6.5), (112, 36, 8), (136, 62, 7), (170, 42, 7.5), (196, 36, 6), (188, 34, 5.5)]
    mp, mc = "", ""
    for x, y, r in mai:
        mp += flower(x, y, r, rnd.uniform(0, 72))
        mc += circ(x, y, r * .38)
    buds = "".join(dot(x, y) for x, y in [(80, 22), (146, 46), (124, 52), (206, 38), (100, 10)])
    o.append(f'<path fill="{var("deco-mai", "#F7C948")}" stroke="{var("deco-mai-line", "#D49A22")}" stroke-width="1" d="{mp}"/>')
    o.append(f'<path fill="{var("deco-mai-eye", "#E0791F")}" d="{mc}"/>')
    o.append(f'<path fill="none" stroke="{var("deco-mai", "#F7C948")}" stroke-width="5" d="{buds}"/>')
    # đào (pink) flowers
    dao = [(18, 144, 7.5), (46, 116, 8), (64, 88, 7), (88, 62, 6.5), (54, 66, 6), (76, 130, 6.5)]
    dp, dc = "", ""
    for x, y, r in dao:
        dp += flower(x, y, r, rnd.uniform(0, 72))
        dc += circ(x, y, r * .34)
    o.append(f'<path fill="{var("deco-dao", "#F6B3C4")}" stroke="{var("deco-dao-line", "#DE7F99")}" stroke-width="1" d="{dp}"/>')
    o.append(f'<path fill="{var("deco-dao-eye", "#C8496C")}" d="{dc}"/>')
    # two red lanterns
    parts = [lantern(236, 52, 34, 30, 0), lantern(276, 30, 26, 24, 0)]
    o.append(f'<path fill="none" stroke="{var("deco-gold", "#DDAD50")}" stroke-width="1.4" d="{parts[0][4]}{parts[1][4]}"/>')
    o.append(f'<path fill="{var("deco-red", "#D8433A")}" d="{parts[0][0]}{parts[1][0]}"/>')
    o.append(f'<path fill="none" stroke="{var("deco-red-2", "#A82E26")}" stroke-width="1.2" d="{parts[0][1]}{parts[1][1]}"/>')
    o.append(f'<path fill="{var("deco-gold", "#DDAD50")}" d="{parts[0][2]}{parts[1][2]}"/>')
    o.append(f'<path fill="none" stroke="{var("deco-gold", "#DDAD50")}" stroke-width="1.6" d="{parts[0][3]}{parts[1][3]}"/>')
    o.append("</g></svg>")
    return "\n".join(o) + "\n"


# ------------------------------------------------------------------ Trung thu: lanterns top-right + moon ring symbol
def trungthu():
    o = [f'<svg {HEAD} viewBox="0 0 300 200">']
    o.append("<defs>")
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
    o.append('<g id="deco-trungthu" stroke-linecap="round" stroke-linejoin="round">')
    # a string sagging from the top-right corner, three lanterns
    o.append(f'<path fill="none" stroke="{var("deco-string", "#8A6A4A")}" stroke-width="1.4" d="M304 6Q210 46 96 10"/>')
    l1 = lantern(250, 44, 30, 26, 23)
    l2 = lantern(140, 44, 26, 22, 26)
    o.append(f'<path fill="none" stroke="{var("deco-string", "#8A6A4A")}" stroke-width="1.2" d="{l1[4]}{l2[4]}M196 30v26"/>')
    o.append(f'<path fill="{var("deco-red", "#D8433A")}" d="{l1[0]}"/>')
    o.append(f'<path fill="{var("deco-orange", "#F08A3C")}" d="{l2[0]}"/>')
    o.append(f'<path fill="none" stroke="{var("deco-red-2", "#A82E26")}" stroke-width="1.1" d="{l1[1]}{l2[1]}"/>')
    o.append(f'<path fill="{var("deco-gold", "#DDAD50")}" d="{l1[2]}{l2[2]}"/>')
    o.append(f'<path fill="none" stroke="{var("deco-gold", "#DDAD50")}" stroke-width="1.5" d="{l1[3]}{l2[3]}"/>')
    # đèn ông sao in the middle
    cx, cy, R, r = 196, 74, 18, 7.8
    pts = []
    for i in range(10):
        a = math.radians(-90 + i * 36)
        rr = R if i % 2 == 0 else r
        pts.append((cx + rr * math.cos(a), cy + rr * math.sin(a)))
    star = "M" + "L".join(f"{f(x)} {f(y)}" for x, y in pts) + "z"
    frame = "".join(f"M{cx} {cy}L{f(pts[i][0])} {f(pts[i][1])}" for i in range(0, 10, 2))
    o.append(f'<path fill="{var("deco-red", "#D8433A")}" stroke="{var("deco-gold", "#DDAD50")}" stroke-width="2" d="{star}"/>')
    o.append(f'<path fill="none" stroke="{var("deco-red-2", "#A82E26")}" stroke-width="1" d="{frame}"/>')
    o.append(f'<circle cx="{cx}" cy="{cy}" r="4.5" fill="{var("deco-candle", "#FFE08A")}"/>')
    o.append(f'<path fill="none" stroke="{var("deco-gold", "#DDAD50")}" stroke-width="1.5" d="M{f(pts[4][0])} {f(pts[4][1])}v9M{f(pts[6][0])} {f(pts[6][1])}v9"/>')
    o.append("</g></svg>")
    return "\n".join(o) + "\n"


# ------------------------------------------------------------------ Noel: a string of lights across the top + a few snow dots
def noel():
    rnd = random.Random(25)
    o = [f'<svg {HEAD} viewBox="0 0 1440 80" preserveAspectRatio="xMidYMin slice">', '<g id="deco-noel" stroke-linecap="round" stroke-linejoin="round">']
    swags = [(-20, 160), (160, 360), (360, 540), (540, 720), (720, 900), (900, 1080), (1080, 1280), (1280, 1460)]
    wire = ""
    bulbs = {0: "", 1: "", 2: "", 3: ""}
    caps = ""
    k = 0
    for a, b in swags:
        sag = 26
        wire += f"M{a} 4Q{(a + b) / 2} {4 + sag * 2} {b} 4"
        for t in (.2, .4, .6, .8):
            x = (1 - t) ** 2 * a + 2 * (1 - t) * t * (a + b) / 2 + t * t * b
            y = (1 - t) ** 2 * 4 + 2 * (1 - t) * t * (4 + sag * 2) + t * t * 4
            # bulb hangs below the wire: cap + rounded drop
            caps += f"M{f(x - 2.2)} {f(y)}h4.4v4h-4.4z"
            bulbs[k % 4] += f"M{f(x)} {f(y + 4)}c4.5 1 5 9 0 12c-5-3-4.5-11 0-12z"
            k += 1
    o.append(f'<path fill="none" stroke="{var("deco-wire", "#4F6B5F")}" stroke-width="1.4" d="{wire}"/>')
    o.append(f'<path fill="{var("deco-wire", "#4F6B5F")}" d="{caps}"/>')
    cols = [("deco-bulb-1", "#E0574A"), ("deco-bulb-2", "#F2C14E"), ("deco-bulb-3", "#5FAE7E"), ("deco-bulb-4", "#7FC6D6")]
    for i, (n, d) in enumerate(cols):
        o.append(f'<path fill="{var(n, d)}" d="{bulbs[i]}"/>')
    snow = ""
    for _ in range(26):
        snow += dot(rnd.uniform(10, 1430), rnd.uniform(26, 78))
    o.append(f'<path fill="none" stroke="{var("deco-snow", "#FFFFFF")}" stroke-width="3" opacity=".85" d="{snow}"/>')
    o.append("</g></svg>")
    return "\n".join(o) + "\n"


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


FILES = [("deco-tet", tet), ("deco-trungthu", trungthu), ("deco-noel", noel), ("deco-rain", rain)]


def main(argv):
    if argv[:1] == ["--check"]:
        bad = 0
        for name, fn in FILES:
            path = os.path.join(COMMITTED, name + ".svg")
            with open(path, encoding="utf-8") as fh:
                same = fh.read() == fn()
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
