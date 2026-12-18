#!/usr/bin/env bash
# Browser tests (R0-14): build the binaries, then run Playwright. Its global
# setup (lib/server.mjs) starts the mock upstream and qdash on loopback ports
# and stops both at the end.
#
#   tests/browser/run.sh                         functional specs, 390 and 1440 px
#   tests/browser/run.sh specs/csp.spec.mjs --project=390
#   QDASH_VITALS=1 tests/browser/run.sh          then the timings (LCP, CLS, INP)
#                                                on the release build
#   QDASH_SKIP_BUILD=1 ...                       reuse the binaries already built
#   QDASH_VITALS=only tests/browser/run.sh       the timings alone (CI runs the
#                                                functional specs in shards)
#
# Needs Node 22 and the packages of package-lock.json (`npm ci` here; the
# Chromium build that @playwright/test pins: `npx playwright install chromium`).
# Failure screenshots go to tests/browser/test-results/, report screenshots
# to tests/browser/shots/ (both ignored by git).
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"
cd "$root"

# Own target directory: switching the test-hooks feature on and off in
# target/debug would rebuild the crate each time, and a build that started
# without dist/ stays in disk mode (crates/qdash/build.rs).
export CARGO_TARGET_DIR="$root/target/test-hooks"
vitals="${QDASH_VITALS:-0}"
if [[ "${QDASH_SKIP_BUILD:-0}" != "1" ]]; then
  # Embedded assets, as a release ships them (dist/ is ignored by git).
  cargo xtask assets
  cargo build --locked -p qdash --features test-hooks
  if [[ "$vitals" == "1" || "$vitals" == "only" ]]; then
    cargo build --release --locked -p qdash
  fi
fi

cd "$here"
if [[ ! -d node_modules ]]; then
  npm ci --no-audit --no-fund
fi

status=0
if [[ "$vitals" != "only" ]]; then
  QDASH_VITALS=0 QDASH_BIN="$CARGO_TARGET_DIR/debug/qdash" npx playwright test "$@" || status=$?
fi
if [[ "$vitals" == "1" || "$vitals" == "only" ]]; then
  rm -f "$root/target/budget/browser.jsonl"
  QDASH_VITALS=1 QDASH_BIN="$CARGO_TARGET_DIR/release/qdash" npx playwright test || status=$?
fi
exit "$status"
