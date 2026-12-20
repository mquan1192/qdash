#!/usr/bin/env bash
# The demo clips (R2-22, R2-PLAN § 6): four WebM recordings of the page and a
# player page, repeatable run after run.
#
#   tests/browser/demo.sh                 build the test-hooks binary, record the four clips
#   QDASH_SKIP_BUILD=1 tests/browser/demo.sh   reuse the binary already built
#   QDASH_DEMO_CLIPS=2,3 tests/browser/demo.sh only these clips
#   QDASH_DEMO_OUT=dir tests/browser/demo.sh   write there (default target/demo)
#
# Output (target/demo/, ignored by git): clip-1.webm .. clip-4.webm, index.html
# (plays them in order with Vietnamese captions), clips.json, stills/*.png.
# Needs what run.sh needs: Rust toolchain, Node 22, `npm ci` in this folder
# and the Chromium build that @playwright/test pins. No other tool: the video
# comes from Playwright's own recorder. Chromium renders in software on a
# machine without a GPU, so glass and many moving parts can drop frames; a
# local run on a laptop with a GPU looks smoother (docs/reports/r2/README.md).
# tests/browser/demo/publish.sh (needs ffmpeg) makes the committed stills and
# highlights from this output.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"
cd "$root"

# The same own target directory as run.sh: the test-hooks build.
export CARGO_TARGET_DIR="$root/target/test-hooks"
if [[ "${QDASH_SKIP_BUILD:-0}" != "1" ]]; then
  cargo xtask assets
  cargo build --locked -p qdash --features test-hooks
fi

cd "$here"
if [[ ! -d node_modules ]]; then
  npm ci --no-audit --no-fund
fi

QDASH_BIN="$CARGO_TARGET_DIR/debug/qdash" node demo/demo.mjs
out="${QDASH_DEMO_OUT:-$root/target/demo}"
echo "player: $out/index.html"
