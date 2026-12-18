#!/bin/sh
# verify-release.sh: check a qdash release offline (RQ-11 D3).
#
#   verify-release.sh [--channel qdash.json] PUBKEY VERSION ARCHIVE
#
# PUBKEY is the key string from release/minisign.pub (the second line), or a
# path to that file. VERSION is the version you expect, X.Y.Z. ARCHIVE needs
# ARCHIVE.minisig beside it; ARCHIVE.sha256 is checked too when present.
# With --channel, the channel file (and FILE.minisig beside it) must be signed
# by the same key, name VERSION and list the archive's SHA-256.
#
# Needs only minisign (0.11 or later; MINISIGN names another program), a
# SHA-256 tool and POSIX sh. Nothing is fetched. Exit 0 verified, 1 not
# verified, 2 usage error.
set -eu

PROG=verify-release.sh
die() { printf '%s: %s\n' "$PROG" "$1" >&2; exit 2; }
bad() { printf '%s: NOT VERIFIED: %s\n' "$PROG" "$1" >&2; exit 1; }

channel=""
while [ $# -gt 0 ]; do
  case $1 in
    --channel) [ $# -ge 2 ] || die "--channel needs a file"; channel=$2; shift 2 ;;
    -h | --help) sed -n '2,15p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    --) shift; break ;;
    -*) die "unknown option: $1" ;;
    *) break ;;
  esac
done
[ $# -eq 3 ] || die "usage: verify-release.sh [--channel qdash.json] PUBKEY VERSION ARCHIVE"
pub=$1 version=$2 archive=$3
minisign=${MINISIGN:-minisign}

case $version in
  *[!0-9.]* | *.*.*.* | .* | *.) die "VERSION must look like 1.2.3: $version" ;;
  *.*.*) ;;
  *) die "VERSION must look like 1.2.3: $version" ;;
esac
[ -f "$archive" ] || die "no such file: $archive"
[ -f "$archive.minisig" ] || die "no signature beside the archive: $archive.minisig"
if [ -f "$pub" ]; then set -- -p "$pub"; else set -- -P "$pub"; fi

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1
  else shasum -a 256 "$1" | cut -d' ' -f1; fi
}

name=${archive##*/}
sum=$(sha256 "$archive")

# 1. Signed by the project key; -H refuses the legacy (not pre-hashed) format.
tc=$("$minisign" -Q -V -H "$@" -x "$archive.minisig" -m "$archive" 2>/dev/null) ||
  bad "$name: the signature does not verify with this key"

# 2. Signed for this version, this file name and these bytes.
case $tc in
  "qdash v$version commit="*" file=$name sha256=$sum") ;;
  *) bad "$name: signed for something else: $tc" ;;
esac
commit=${tc#"qdash v$version commit="}
commit=${commit%%' '*}
# A git commit ID: 40 hex digits (SHA-1) or 64 (SHA-256 repositories).
case $commit in
  '' | *[!0-9a-f]*) bad "$name: commit is not a git commit ID: $commit" ;;
esac
[ "${#commit}" -eq 40 ] || [ "${#commit}" -eq 64 ] || bad "$name: commit is not a git commit ID: $commit"

# 3. The checksum file, when present, agrees.
if [ -f "$archive.sha256" ]; then
  [ "$(cut -d' ' -f1 "$archive.sha256")" = "$sum" ] || bad "$name.sha256 does not match the archive"
fi

# 4. Optional: the channel file is signed, names this version and this archive.
if [ -n "$channel" ]; then
  if [ ! -f "$channel" ] || [ ! -f "$channel.minisig" ]; then die "need $channel and $channel.minisig"; fi
  ctc=$("$minisign" -Q -V -H "$@" -x "$channel.minisig" -m "$channel" 2>/dev/null) ||
    bad "${channel##*/}: the signature does not verify with this key"
  [ "$ctc" = "qdash channel=stable version=$version" ] || bad "${channel##*/}: signed for something else: $ctc"
  vre=$(printf '%s' "$version" | sed 's/\./\\./g')
  grep -Eq "\"version\": *\"$vre\"" "$channel" || bad "${channel##*/}: does not name version $version"
  grep -Eq "\"sha256\": *\"$sum\"" "$channel" || bad "${channel##*/}: does not list this archive's SHA-256"
fi

printf 'verified: %s is qdash v%s, commit %s, sha256 %s\n' "$name" "$version" "$commit" "$sum"
[ -z "$channel" ] || printf 'verified: %s points to v%s\n' "${channel##*/}" "$version"
