"""Shrinks the raw render of tools/og/render.mjs into web/static/og.png:
1200 x 630, an adaptive 256-colour palette (no dithering on the flat sky),
optimised PNG. Usage: python3 -I pack.py <tmp dir> <web/static dir>
Needs Pillow; neither script is a runtime dependency."""
import sys
from pathlib import Path

from PIL import Image

src, dst = Path(sys.argv[1]), Path(sys.argv[2])
img = Image.open(src / "og-raw.png").convert("RGB")
assert img.size == (1200, 630), img.size
img.quantize(colors=256, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE).save(
    dst / "og.png", format="PNG", optimize=True
)
