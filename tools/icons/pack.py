"""Packs the rendered QN marks into web/static: favicon.ico (16, 32, 48 px,
transparent, the mark for light backgrounds), apple-touch-icon.png
(180 px, opaque: the mark for dark backgrounds on the night canvas) and the
web app icons of manifest.webmanifest (R2-06): icon-192.png and icon-512.png
(purpose "any", the touch icon's layout), icon-maskable-512.png (purpose
"maskable": the tile to the edges, the mark inside the safe circle of
radius 40 %, so any launcher mask keeps it whole).
Usage: python3 -I pack.py <render dir> <web/static dir> [<tile colour> <mark>]"""
import sys
from pathlib import Path

from PIL import Image

src, dst = Path(sys.argv[1]), Path(sys.argv[2])
dst.mkdir(parents=True, exist_ok=True)

light = Image.open(src / "qn-mark-light-512.png").convert("RGBA")
light.save(dst / "favicon.ico", format="ICO", sizes=[(16, 16), (32, 32), (48, 48)])

BG = sys.argv[3] if len(sys.argv) > 3 else "#10201a"
MARK = sys.argv[4] if len(sys.argv) > 4 else "qn-mark-dark"
mark = Image.open(src / f"{MARK}-512.png").convert("RGBA")


def tile(size, inner, name):
    """The mark at `inner` px, centred on an opaque `size` px tile."""
    out = Image.new("RGBA", (size, size), BG)
    small = mark.resize((inner, inner), Image.LANCZOS)
    off = (size - inner) // 2
    out.alpha_composite(small, (off, off))
    out.convert("RGB").save(dst / name, format="PNG", optimize=True)


tile(180, 132, "apple-touch-icon.png")  # iOS rounds the corners; the mark keeps clear of them
tile(192, 140, "icon-192.png")  # same proportion as the touch icon
tile(512, 376, "icon-512.png")
# maskable: the mark's farthest drawn pixel lies 0.51 of its box from the
# centre (the Q's tail), so at 384 px it reaches 196 px, inside the 204.8 px
# safe circle
tile(512, 384, "icon-maskable-512.png")
