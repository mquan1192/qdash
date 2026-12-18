#!/bin/sh
# prune-r2.sh: remove old versions from the release bucket (RQ-11 D5).
#
#   prune-r2.sh [--apply] --pubkey FILE [--keep N] [--max-delete M] [--uploaded X.Y.Z]
#   prune-r2.sh --plan --channel-version X.Y.Z [--channel-previous X.Y.Z]
#               [--keep N] [--max-delete M] [--uploaded X.Y.Z] < names
#
# Kept: the N (default 5) highest versions; the channel's version, its
# "previous" and the highest version below it; every version above the
# channel's; the version this run uploaded. Every other qdash/vX.Y.Z/ goes.
# Keys that are not a plain version, and everything outside qdash/, are never
# touched. Dry run unless --apply (QDASH_DRY_RUN=1 also forces a dry run).
#
# --plan reads names (vX.Y.Z, one per line) and only prints the plan; it needs
# no network. Storage for the other mode: QDASH_STORE (see lib.sh).
#
# Stops without deleting anything (exit 3) when the channel file is missing or
# does not verify, the channel's version is not in the listing, the listing is
# empty, or more than M (default 3) versions would go. Exit 0 done, 1 error,
# 2 usage, 3 refused.
set -eu

PROG=prune-r2.sh
here=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck source=lib.sh
. "$here/lib.sh"

refuse() { warn "refused, nothing deleted: $*"; exit 3; }

plan=0 apply=0 pubkey="" keep=5 max_delete=3 uploaded="" chan="" chan_prev=""
while [ $# -gt 0 ]; do
  case $1 in
    --plan) plan=1 ;;
    --apply) apply=1 ;;
    --pubkey | --keep | --max-delete | --uploaded | --channel-version | --channel-previous)
      [ $# -ge 2 ] || usage_error "$1 needs a value"
      case $1 in
        --pubkey) pubkey=$2 ;;
        --keep) keep=$2 ;;
        --max-delete) max_delete=$2 ;;
        --uploaded) uploaded=$2 ;;
        --channel-version) chan=$2 ;;
        --channel-previous) chan_prev=$2 ;;
      esac
      shift ;;
    -h | --help) sed -n '2,21p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) usage_error "unknown argument: $1" ;;
  esac
  shift
done

if ! { is_num "$keep" && [ "$keep" -ge 1 ]; }; then usage_error "--keep must be a number, at least 1"; fi
is_num "$max_delete" || usage_error "--max-delete must be a number"
[ -z "$uploaded" ] || is_semver "$uploaded" || usage_error "--uploaded must look like 1.2.3"
[ "$chan_prev" != null ] || chan_prev=""
[ -z "$chan_prev" ] || is_semver "$chan_prev" || usage_error "--channel-previous must look like 1.2.3"

# make_plan CHANNEL PREVIOUS < names: prints "keep vX (why)", "delete vX" and
# "skip NAME (...)" lines; returns 3 (after a warning) when it must not run.
make_plan() {
  _list=$(mktemp)
  while IFS= read -r _n || [ -n "$_n" ]; do
    if is_semver "${_n#v}" && [ "${_n#v}" != "$_n" ]; then say "${_n#v}"
    else say "skip    $_n (not a plain version; left alone)" >&2; fi
  done | sort -u -t. -k1,1nr -k2,2nr -k3,3nr >"$_list"
  [ -s "$_list" ] || { rm -f "$_list"; warn "refused, nothing deleted: the listing has no version"; return 3; }
  grep -qxF "$1" "$_list" || { rm -f "$_list"; warn "refused, nothing deleted: the channel's version v$1 is not in the listing"; return 3; }
  _rank=0 _below="" _ndel=0 _out=""
  while IFS= read -r _v; do
    _rank=$((_rank + 1)) _why=""
    [ "$_rank" -gt "$keep" ] || _why="newest $keep"
    if [ "$_v" = "$1" ]; then _why="${_why:+$_why, }channel"
    elif version_gt "$_v" "$1"; then _why="${_why:+$_why, }newer than channel"
    elif [ -z "$_below" ]; then _below=$_v; _why="${_why:+$_why, }below channel"; fi
    [ "$_v" != "$2" ] || _why="${_why:+$_why, }channel previous"
    [ "$_v" != "$uploaded" ] || _why="${_why:+$_why, }this release"
    if [ -n "$_why" ]; then _out="${_out}keep    v$_v ($_why)
"
    else _ndel=$((_ndel + 1)); _out="${_out}delete  v$_v
"; fi
  done <"$_list"
  rm -f "$_list"
  printf '%s' "$_out"
  [ "$_ndel" -le "$max_delete" ] || { warn "refused, nothing deleted: $_ndel versions would be deleted (more than --max-delete $max_delete)"; return 3; }
}

if [ "$plan" -eq 1 ]; then
  is_semver "$chan" || usage_error "--plan needs --channel-version X.Y.Z"
  rc=0; make_plan "$chan" "$chan_prev" || rc=$?
  exit "$rc"
fi

if [ -n "$chan" ] || [ -n "$chan_prev" ]; then usage_error "--channel-version and --channel-previous go with --plan"; fi
[ -f "$pubkey" ] || usage_error "--pubkey FILE is required (release/minisign.pub)"
dry_run && apply=0
store_init
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# 1. The channel, verified with the committed key.
rc=0; store_get "$CHANNEL_KEY" "$work/qdash.json" || rc=$?
[ "$rc" -ne 1 ] || refuse "there is no channel file"
[ "$rc" -eq 0 ] || fail "could not read $CHANNEL_KEY"
store_get "$CHANNEL_KEY.minisig" "$work/qdash.json.minisig" || refuse "the channel file has no signature"
cur=$(channel_check "$work/qdash.json" "$work/qdash.json.minisig" "$pubkey") || refuse "the channel file does not verify"
say "channel: v${cur%% *} (previous ${cur#* })"

# 2. The listing: sub-prefixes are candidates; loose keys are reported.
store_list "$VERSIONS_PREFIX" >"$work/listing" || fail "could not list $VERSIONS_PREFIX"
sed -n 's/^key /skip    /p' "$work/listing" | sed 's/$/ (loose key; left alone)/'
sed -n 's/^dir //p' "$work/listing" >"$work/names"

# 3. The plan (exits 3 by itself when it must not run).
rc=0; make_plan "${cur%% *}" "${cur#* }" <"$work/names" >"$work/plan" || rc=$?
cat "$work/plan"
[ "$rc" -eq 0 ] || exit "$rc"

# 4. Delete.
deleted=0 failed=0
sed -n 's/^delete  //p' "$work/plan" >"$work/delete"
while IFS= read -r v; do
  store_keys "$VERSIONS_PREFIX$v/" >"$work/keys" || fail "could not list $VERSIONS_PREFIX$v/"
  while IFS= read -r k; do
    if [ "$apply" -eq 1 ]; then
      if store_delete "$k"; then say "deleted $(store_name "$k")"; else failed=$((failed + 1)); warn "FAILED to delete $k"; fi
    else
      say "would delete $(store_name "$k")"
    fi
  done <"$work/keys"
  deleted=$((deleted + 1))
done <"$work/delete"

if [ "$apply" -eq 1 ]; then say "done: $deleted version(s) deleted, $failed failure(s)"
else say "dry run: $deleted version(s) would be deleted. Nothing was deleted; pass --apply to delete."; fi
[ "$failed" -eq 0 ] || exit 1
