"""Generate the two qdash H1 v2 scenes (drawn for qdash, Apache-2.0).
Deterministic: fixed seeds. Output: scene-day-city.svg, scene-night-country.svg."""
import random, sys, os

OUT = sys.argv[1]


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


# ---------------------------------------------------------------- day city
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


# ---------------------------------------------------------------- night countryside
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


with open(os.path.join(OUT, "scene-day-city.svg"), "w") as fh:
    fh.write(day())
with open(os.path.join(OUT, "scene-night-country.svg"), "w") as fh:
    fh.write(night())
