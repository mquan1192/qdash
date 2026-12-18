"""Packs the rendered QN marks into web/static: favicon.ico (16, 32, 48 px,
transparent, the mark for light backgrounds) and apple-touch-icon.png
(180 px, opaque: the mark for dark backgrounds on the night canvas).
Usage: python3 -I pack.py <render dir> <web/static dir>"""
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
size, inner = 180, 132  # iOS rounds the corners; the mark keeps clear of them
tile = Image.new("RGBA", (size, size), BG)
small = mark.resize((inner, inner), Image.LANCZOS)
off = (size - inner) // 2
tile.alpha_composite(small, (off, off))
tile.convert("RGB").save(dst / "apple-touch-icon.png", format="PNG", optimize=True)
