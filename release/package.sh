#!/bin/sh
# package.sh: pack the release archive reproducibly (RQ-11 D1, D2 step 5).
#
#   SOURCE_DATE_EPOCH=... package.sh VERSION BINARY OUTDIR
#
# Writes OUTDIR/qdash-x86_64-linux.tar.gz (one top directory qdash-vVERSION/)
# and OUTDIR/qdash-x86_64-linux.tar.gz.sha256. Same inputs, same bytes: names
# sorted, fixed time, owner 0, ustar, gzip without a name or time stamp.
# Needs GNU tar.
set -eu

PROG=package.sh
die() { printf '%s: %s\n' "$PROG" "$1" >&2; exit 2; }

[ $# -eq 3 ] || die "usage: package.sh VERSION BINARY OUTDIR"
version=$1 binary=$2 out=$3
case $version in *[!0-9.]* | '') die "VERSION must look like 1.2.3: $version" ;; esac
[ -f "$binary" ] || die "no such binary: $binary"
[ -n "${SOURCE_DATE_EPOCH:-}" ] || die "SOURCE_DATE_EPOCH is not set"
root=$(cd "$(dirname "$0")/.." && pwd -P)
name=qdash-x86_64-linux.tar.gz
top=qdash-v$version

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/$top/release"
cp "$binary" "$stage/$top/qdash"
cp "$root/LICENSE" "$root/NOTICE" "$stage/$top/"
cp "$root/web/fonts/OFL.txt" "$stage/$top/OFL.txt"
cp "$root/config/example/qdash.toml" "$stage/$top/qdash.example.toml"
cp "$root/release/prune-releases.sh" "$root/release/verify-release.sh" "$stage/$top/release/"
find "$stage/$top" -type d -exec chmod 0755 {} +
find "$stage/$top" -type f -exec chmod 0644 {} +
chmod 0755 "$stage/$top/qdash" "$stage/$top/release/prune-releases.sh" "$stage/$top/release/verify-release.sh"

mkdir -p "$out"
LC_ALL=C tar --sort=name --mtime="@$SOURCE_DATE_EPOCH" --owner=0 --group=0 --numeric-owner \
  --format=ustar --mode=go-w -C "$stage" -cf - "$top" | gzip -n -9 >"$out/$name"
(cd "$out" && sha256sum "$name" >"$name.sha256")
printf 'packed %s/%s: %s\n' "$out" "$name" "$(cut -d' ' -f1 "$out/$name.sha256")"
