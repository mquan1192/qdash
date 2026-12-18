#!/bin/sh
# sign.sh: sign one file with the project's minisign key (RQ-11 D3).
#
#   MINISIGN_SECRET_KEY=... MINISIGN_PASSWORD=... sign.sh FILE TRUSTED_COMMENT
#
# Writes FILE.minisig. MINISIGN_SECRET_KEY is the whole key file (both lines;
# the second line alone is accepted too). The password goes to minisign on
# standard input; the key is written with umask 077 to a temporary file that
# is removed on exit. Nothing secret reaches the command line or the log.
# MINISIGN names the minisign program (default: minisign on PATH).
set -eu

PROG=sign.sh
die() { printf '%s: %s\n' "$PROG" "$1" >&2; exit 2; }

[ $# -eq 2 ] || die "usage: sign.sh FILE TRUSTED_COMMENT"
file=$1 trusted=$2
[ -f "$file" ] || die "no such file: $file"
case $trusted in *'
'*) die "the trusted comment must be one line" ;; esac
[ -n "${MINISIGN_SECRET_KEY:-}" ] || die "MINISIGN_SECRET_KEY is not set"
[ "${MINISIGN_PASSWORD+set}" = set ] || die "MINISIGN_PASSWORD is not set"
minisign=${MINISIGN:-minisign}

umask 077
tmp=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/qdash-sign.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
key=$tmp/minisign.key

case $MINISIGN_SECRET_KEY in
  'untrusted comment:'*) printf '%s\n' "$MINISIGN_SECRET_KEY" ;;
  *) printf 'untrusted comment: minisign encrypted secret key\n%s\n' "$MINISIGN_SECRET_KEY" ;;
esac | tr -d '\r' >"$key"

# No -E here: the key type comes from the key file (RQ-11 check 3).
# minisign's prompts go to a file that is shown only when signing fails.
if ! printf '%s\n' "$MINISIGN_PASSWORD" |
  "$minisign" -S -s "$key" -x "$file.minisig" -m "$file" \
    -c "signature from the qdash release key" -t "$trusted" >"$tmp/log" 2>&1; then
  cat "$tmp/log" >&2
  printf '%s: signing %s failed\n' "$PROG" "$file" >&2
  exit 1
fi
printf 'signed %s (%s)\n' "$file" "$trusted"
