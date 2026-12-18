# Test helpers for release/tests/*.test.sh. POSIX sh; sourced.
# TEST_SH is the shell that runs the scripts under test ("dash", "bash --posix").

TEST_SH=${TEST_SH:-sh}
REL=$(cd "$(dirname "$0")/.." && pwd -P)
pass=0 failures=0 n=0
TMPROOT=$(mktemp -d)
trap 'rm -rf "$TMPROOT"' EXIT

# run SCRIPT ARGS...: runs release/SCRIPT under TEST_SH; sets rc, out (stdout
# and stderr together).
run() {
  _s=$1; shift
  rc=0
  # shellcheck disable=SC2086 # TEST_SH may hold options ("bash --posix").
  out=$($TEST_SH "$REL/$_s" "$@" 2>&1) || rc=$?
}

ok() { n=$((n + 1)); pass=$((pass + 1)); printf 'ok %s - %s\n' "$n" "$1"; }
not_ok() {
  n=$((n + 1)); failures=$((failures + 1))
  printf 'not ok %s - %s\n' "$n" "$1"
  printf '%s\n' "$out" | sed 's/^/    | /'
}

# check NAME CONDITION...: one test; CONDITION is a command list run by eval.
check() {
  _name=$1; shift
  if eval "$*"; then ok "$_name"; else not_ok "$_name"; fi
}

has() { printf '%s\n' "$out" | grep -qF -- "$1"; }
lacks() { ! has "$1"; }

finish() {
  printf '# %s: %s passed, %s failed (shell: %s)\n' "${0##*/}" "$pass" "$failures" "$TEST_SH"
  [ "$failures" -eq 0 ]
}

# need_minisign: sets MINISIGN or skips the file (fails it when
# QDASH_REQUIRE_TOOLS=1, as in CI).
need_tools() {
  for _t in "$@"; do
    if [ "$_t" = minisign ]; then _p=${MINISIGN:-minisign}; else _p=$_t; fi
    if ! command -v "$_p" >/dev/null 2>&1; then
      if [ "${QDASH_REQUIRE_TOOLS:-0}" = 1 ]; then echo "not ok - $_t is required but missing"; exit 1; fi
      echo "# SKIP ${0##*/}: $_t not found"; exit 0
    fi
  done
  export MINISIGN="${MINISIGN:-minisign}"
}

# new_key DIR: a throw-away Ed25519 key with a password. Exports
# MINISIGN_SECRET_KEY and MINISIGN_PASSWORD; the public key is DIR/test.pub.
new_key() {
  MINISIGN_PASSWORD="test-$$-pw"
  printf '%s\n%s\n' "$MINISIGN_PASSWORD" "$MINISIGN_PASSWORD" |
    "$MINISIGN" -G -E -f -p "$1/test.pub" -s "$1/test.key" >/dev/null 2>&1
  MINISIGN_SECRET_KEY=$(cat "$1/test.key")
  export MINISIGN_SECRET_KEY MINISIGN_PASSWORD
}
