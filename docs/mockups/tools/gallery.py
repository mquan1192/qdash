"""Copy a small, committed gallery out of a direction's capture output.

capture.mjs writes ~15 MB per direction to shots/ and clips/ (ignored by Git).
This keeps the images the owner needs for the D0 gate, as WebP, in gallery/.
Usage: python3 docs/mockups/tools/gallery.py h1 [h2 h3]
"""
import shutil
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
SHOTS = [f"{w}-{t}-vi" for w in (1440, 390) for t in ("light", "dark")] + [
    "svc-mixed-1440-light", "svc-mixed-390-light", "state-offline-page-1440-light",
    "404-390-light", "sky-night-1440",
] + [f"state-{s}-light" for s in ("ok", "loading", "stale", "error", "empty", "offline")]
CLIPS = ["entrance-1440", "entrance-390", "press-1440", "theme-1440", "palette-390"]


def main(dirs):
    for d in dirs:
        src, out = ROOT / d / "shots", ROOT / d / "gallery"
        if not src.is_dir():
            sys.exit(f"{src} missing: run capture.mjs {d} first")
        out.mkdir(exist_ok=True)
        for name in SHOTS:
            png = src / f"{name}.png"
            if png.exists():
                Image.open(png).save(out / f"{name}.webp", "WEBP", quality=82, method=6)
            else:
                print(f"skip {d}/{name} (not captured)")
        for name in CLIPS:
            clip = ROOT / d / "clips" / f"{name}.webp"
            if clip.exists():
                shutil.copyfile(clip, out / clip.name)
        print(d, sum(f.stat().st_size for f in out.iterdir()) // 1024, "KB")


if __name__ == "__main__":
    main(sys.argv[1:] or ["h1", "h2", "h3"])
