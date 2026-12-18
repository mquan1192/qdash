#!/bin/sh
# prune-releases.sh: remove old qdash release directories on a deploy host.
# Dry run by default; --apply deletes. POSIX sh.
#
#   prune-releases.sh [--apply] [--keep-previous N] [--current LINK]
#                     [--protect NAME]... RELEASES_DIR
#
# Kept: the target of LINK (default RELEASES_DIR/../current), the N (default 2)
# highest versions below it, every version above it, every --protect NAME, and
# every entry that is not a directory named vMAJOR.MINOR.PATCH.
# Exit 0 done, 1 a deletion failed, 2 refused (nothing deleted).
# Order is by version number, never by time. See release/README.md.
set -eu

apply=0 keep=2 current="" dir="" protect=""
die() { printf 'prune-releases: %s\n' "$1" >&2; exit 2; }

while [ $# -gt 0 ]; do
  case $1 in
    --apply) apply=1 ;;
    --keep-previous) [ $# -ge 2 ] || die "--keep-previous needs a number"; keep=$2; shift ;;
    --current) [ $# -ge 2 ] || die "--current needs a path"; current=$2; shift ;;
    --protect) [ $# -ge 2 ] || die "--protect needs a name"; protect="$protect $2"; shift ;;
    -h | --help) sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    -*) die "unknown option: $1" ;;
    *) [ -z "$dir" ] || die "exactly one RELEASES_DIR expected"; dir=$1 ;;
  esac
  shift
done

# is_num: decimal, no leading zero, at most 9 digits.
is_num() {
  case $1 in '' | *[!0-9]*) return 1 ;; 0) return 0 ;; 0*) return 1 ;; esac
  [ "${#1}" -le 9 ]
}
# is_version: vN.N.N and nothing else (no suffix, no space, no newline).
is_version() {
  case $1 in v*) ;; *) return 1 ;; esac
  set -- "${1#v}"
  case $1 in *[!0-9.]* | *.*.*.*) return 1 ;; *.*.*) ;; *) return 1 ;; esac
  set -- "${1%%.*}" "${1#*.}"
  is_num "$1" && is_num "${2%%.*}" && is_num "${2#*.}"
}

case $keep in '' | *[!0-9]*) die "--keep-previous must be a number" ;; esac
[ "$keep" -ge 1 ] || die "--keep-previous must be at least 1 (rollback needs one)"
[ -n "$dir" ] || die "RELEASES_DIR is required (see --help)"
[ -d "$dir" ] || die "not a directory: $dir"
[ ! -L "${dir%/}" ] || die "RELEASES_DIR must not be a symlink: $dir"
dir=$(cd "$dir" && pwd -P)
[ "$dir" != "/" ] || die "refusing to work in /"
[ -n "$current" ] || current="$dir/../current"
[ -L "$current" ] || die "not a symlink: $current (nothing is deleted without a current release)"
target=$(cd "$current" 2>/dev/null && pwd -P) || die "the current link does not resolve: $current"
cur=${target##*/}
[ "${target%/*}" = "$dir" ] || die "the current release ($target) is not directly inside $dir"
is_version "$cur" || die "the current release has an unexpected name: $cur"
for p in $protect; do is_version "$p" || die "--protect takes a name like v1.2.3: $p"; done

# Version list, highest first. Names are validated, so word splitting below is safe.
versions=$(
  for e in "$dir"/* "$dir"/.[!.]*; do
    [ -e "$e" ] || [ -L "$e" ] || continue
    n=${e##*/}
    if [ -L "$e" ] || [ ! -d "$e" ] || ! is_version "$n"; then
      printf 'skip    %s (not a release directory; left alone)\n' "$n" >&2
      continue
    fi
    printf '%s\n' "${n#v}"
  done | sort -t. -k1,1nr -k2,2nr -k3,3nr
)

seen_current=0 older=0 deleted=0 kept=0 failed=0
for v in $versions; do
  name="v$v" why=""
  if [ "$name" = "$cur" ]; then seen_current=1; why="current"
  elif [ "$seen_current" -eq 0 ]; then why="newer than current"
  else
    older=$((older + 1))
    [ "$older" -gt "$keep" ] || why="rollback $older"
  fi
  for p in $protect; do [ "$p" != "$name" ] || why="${why:-protected}"; done
  if [ -n "$why" ]; then
    kept=$((kept + 1)); printf 'keep    %s (%s)\n' "$name" "$why"
  elif [ "$apply" -eq 1 ]; then
    # The link may have moved since the scan: look again right before deleting.
    now=$(cd "$current" 2>/dev/null && pwd -P) || die "the current link stopped resolving; stopped"
    [ "$now" != "$dir/$name" ] || die "the current link now points at $name; stopped"
    if rm -rf -- "${dir:?}/$name"; then deleted=$((deleted + 1)); printf 'deleted %s\n' "$name"
    else failed=$((failed + 1)); printf 'FAILED  %s\n' "$name" >&2; fi
  else
    deleted=$((deleted + 1)); printf 'would delete %s\n' "$name"
  fi
done
[ "$seen_current" -eq 1 ] || die "internal error: current release not in the list"

if [ "$apply" -eq 1 ]; then printf 'done: kept %s, deleted %s, failed %s\n' "$kept" "$deleted" "$failed"
else printf 'dry run: kept %s, would delete %s. Nothing was deleted; pass --apply to delete.\n' "$kept" "$deleted"; fi
[ "$failed" -eq 0 ] || exit 1
