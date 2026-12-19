#!/usr/bin/env bash
# The GPU scenarios of R2-PLAN § 4.3 on a machine with a real GPU (R2-08).
#
# CI and the build container have no GPU: Chromium rasterizes and composites
# in software there, so the brief's "idle GPU within 5 % of effects off" can
# only be checked structurally (frames, layers, thread time). This script runs
# the same spec (specs/gpu.spec.mjs) with GPU compositing and GPU rasterization
# switched on, adds the busy time of the GPU process to every row
# (`gpuProcMs`, the `gpu` trace category) and prints what Chromium reports
# about its GPU (`SystemInfo.getInfo`), so a software run cannot pass as a GPU
# run: the script stops with exit code 3 if the GPU is a software renderer.
#
#   tests/browser/gpu-real.sh                   the owner's laptop (macOS: Apple GPU through ANGLE Metal)
#   QDASH_SKIP_BUILD=1 tests/browser/gpu-real.sh   reuse the binary already built
#   QDASH_GPU_RUNS=3 tests/browser/gpu-real.sh     three timing runs per row, medians (default 1)
#   QDASH_GPU_HEADED=1 tests/browser/gpu-real.sh   a visible window (some GPUs need it)
#   QDASH_GPU_ARGS="--use-angle=metal" ...         extra Chromium switches (space separated)
#   QDASH_GPU_ALLOW_SOFTWARE=1 ...                 do not stop on a software renderer (a rehearsal)
#
# Needs what run.sh needs (Rust toolchain, Node 22, `npm ci` in this folder)
# plus the full Chromium build of Playwright: `npx playwright install chromium`
# (the default headless shell is software only; this run uses the "chromium"
# channel, the new headless mode, or a window with QDASH_GPU_HEADED=1).
# Close other heavy programs and plug the laptop in; leave the machine alone
# while it runs (about 15 minutes, one browser at a time).
#
# Output:
#   target/budget/gpu-real.json    one row per scenario, profile and theme, with the environment
#   docs/reports/R2-gpu.md         regenerated: the software tables and, under "Real GPU", these rows
# Send both files to the coordinator, or commit docs/reports/R2-gpu.md.
#
# A real-GPU job in CI (not enabled; needs the owner's agreement because it
# adds a workflow): GitHub's macos-14 runners may or may not expose a GPU to
# Chromium. To try it, a `workflow_dispatch` job on `macos-14` that runs
# `npx playwright install chromium`, then this script with
# QDASH_GPU_ALLOW_SOFTWARE=1, and uploads target/budget/gpu-real.json; the
# verdict line in that file says whether it had a GPU. R2-PLAN § 4.3: if no
# runner exposes a GPU the row stays NOT CHECKED and the owner watches the
# page on a phone for one minute (§ 8 Q5).
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"
cd "$root"

export CARGO_TARGET_DIR="$root/target/test-hooks"
if [[ "${QDASH_SKIP_BUILD:-0}" != "1" ]]; then
  cargo xtask assets
  cargo build --locked -p qdash --features test-hooks
fi

cd "$here"
if [[ ! -d node_modules ]]; then
  npm ci --no-audit --no-fund
fi

rm -rf "$root/target/budget/gpu-real" "$root/target/budget/gpu-real.json"
status=0
QDASH_GPU_REAL=1 QDASH_GPU_OUT=gpu-real QDASH_VITALS=0 QDASH_BIN="$CARGO_TARGET_DIR/debug/qdash" \
  npx playwright test --project=raster-phone --project=raster-desktop --workers=1 || status=$?

# Merge the rows (the spec does it too) and regenerate the report.
QDASH_GPU_OUT=gpu-real node lib/gpu-report.mjs

echo
echo "What Chromium reported about its GPU:"
node -e '
const doc = JSON.parse(require("fs").readFileSync(process.argv[1], "utf8"));
let software = false;
for (const [profile, env] of Object.entries(doc.environment)) {
  const g = env.gpu;
  console.log(`  ${profile}: renderer ${g.glRenderer}; gpu_compositing ${g.gpuCompositing}; rasterization ${g.rasterization}; ${env.verdict}`);
  if (/NOT a GPU run/.test(env.verdict)) software = true;
}
process.exit(software ? 3 : 0);
' "$root/target/budget/gpu-real.json" || {
  code=$?
  if [[ "$code" == "3" && "${QDASH_GPU_ALLOW_SOFTWARE:-0}" != "1" ]]; then
    echo "This was a software run, not a GPU run. Do not use these numbers as the real-GPU row." >&2
    exit 3
  fi
}
exit "$status"
