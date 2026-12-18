#!/bin/sh
# run.sh: run every release/tests/*.test.sh under each shell given (default:
# dash and bash --posix, those that exist). Exit 1 if any case fails.
#
#   release/tests/run.sh ["dash" "bash --posix" ...]
#
# QDASH_REQUIRE_TOOLS=1 turns a missing minisign or jq into a failure (CI).
set -u
dir=$(cd "$(dirname "$0")" && pwd -P)
[ $# -gt 0 ] || set -- dash "bash --posix"
status=0 ran=0
for sh in "$@"; do
  command -v "${sh%% *}" >/dev/null 2>&1 || { echo "# SKIP shell not found: $sh"; continue; }
  for t in "$dir"/*.test.sh; do
    ran=$((ran + 1))
    # shellcheck disable=SC2086 # "$sh" may hold options.
    TEST_SH=$sh $sh "$t" || status=1
  done
done
[ "$ran" -gt 0 ] || { echo "no shell to run the tests" >&2; exit 1; }
exit "$status"
