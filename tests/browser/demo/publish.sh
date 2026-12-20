#!/usr/bin/env bash
# Makes what is committed from a demo run (R2-22): WebP stills and short
# highlights in docs/reports/r2/, from the PNG stills and WebM clips that
# tests/browser/demo.sh wrote to target/demo/. A maintainer's tool, not part
# of the recording: it needs ffmpeg (libwebp, libvpx-vp9) on the PATH.
#
#   tests/browser/demo/publish.sh                  target/demo -> docs/reports/r2
#   QDASH_DEMO_OUT=dir tests/browser/demo/publish.sh   read another run
#
# Stills: phone 780 px wide (390 at scale 2), desktop 1440 px, WebP quality
# 78. Highlights: one short piece of each clip, VP9, phone 480 px wide and
# desktop 1200 px wide, 24 frames a second, together under 4 MB (checked).
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../../.." && pwd)"
src="${QDASH_DEMO_OUT:-$root/target/demo}"
dst="$root/docs/reports/r2"
command -v ffmpeg >/dev/null || { echo "ffmpeg is needed" >&2; exit 1; }
mkdir -p "$dst"

# clip, still name, width in the file name
stills=(
  "1 entrance 390" "1 palette 390" "1 dark 390"
  "2 night 390" "2 stale 390" "2 scenery 390"
  "3 entrance 1440" "3 markets 1440" "3 english 1440"
  "4 entrance 1440" "4 glass 1440" "4 offline 1440"
)
for row in "${stills[@]}"; do
  read -r n name w <<<"$row"
  in="$src/stills/clip-$n-$name.png"
  [[ -f "$in" ]] || { echo "missing $in" >&2; exit 1; }
  ffmpeg -v error -y -i "$in" -c:v libwebp -quality 78 "$dst/clip-$n-$name-$w.webp"
done

# clip, start (s), length (s), width: the piece that says most about the clip
pieces=(
  "1 0.5 6 480"    # the Tết morning: mascot, greeting, mai
  "2 19.5 9.5 480" # scenery mode: shooting star, fish
  "3 16 8 1200"     # markets page and a price rolling
  "4 21.5 8.5 1200" # the reload from the worker with the server gone
)
for row in "${pieces[@]}"; do
  read -r n ss t w <<<"$row"
  ffmpeg -v error -y -ss "$ss" -t "$t" -i "$src/clip-$n.webm" -vf "fps=24,scale=$w:-2" \
    -c:v libvpx-vp9 -b:v 0 -crf 31 -row-mt 1 -an "$dst/highlight-$n.webm"
done

bytes=$(cat "$dst"/highlight-*.webm | wc -c)
echo "highlights: $bytes bytes"
[[ "$bytes" -le 4000000 ]] || { echo "highlights are over 4 MB" >&2; exit 1; }
du -ch "$dst"/*.webp "$dst"/*.webm | tail -1
