#!/bin/sh
# install-minisign.sh: put the pinned minisign program into DIR (CI only).
#
#   install-minisign.sh DIR
#
# Downloads the official static Linux build of minisign 2.0.1 and refuses it
# unless its SHA-256 is the one pinned below (RQ-11 "Facts from
# documentation"). Bumping the version means a new hash in a reviewed PR.
set -eu

version=2.0.1
sha256=a6e6f0eb5affcd13b730fcd04acc0537c9260ef03eee0b510af2c35255c4273d
url=https://github.com/jedisct1/minisign/releases/download/$version/minisign-$version-linux.tar.gz

[ $# -eq 1 ] || { echo "usage: install-minisign.sh DIR" >&2; exit 2; }
dir=$1
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

curl --proto '=https' --tlsv1.2 -fsSL --retry 3 -o "$tmp/minisign.tar.gz" "$url"
echo "$sha256  $tmp/minisign.tar.gz" | sha256sum -c --quiet -
tar -xzf "$tmp/minisign.tar.gz" -C "$tmp" minisign-linux/x86_64/minisign 2>/dev/null
mkdir -p "$dir"
install -m 0755 "$tmp/minisign-linux/x86_64/minisign" "$dir/minisign"
"$dir/minisign" -v
