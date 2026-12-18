#!/bin/sh
# publish.sh: the bucket side of a release (RQ-11 D1, D4). One command per
# workflow step, so each step gets only the secrets it needs.
#
#   publish.sh check-dist     DIST VERSION
#   publish.sh fetch-channel  PUBKEY OUTDIR
#   publish.sh make-channel   DIST VERSION COMMIT PUBKEY CURRENTDIR
#   publish.sh sign           DIST VERSION COMMIT PUBKEY CURRENTDIR
#   publish.sh upload-version DIST VERSION
#   publish.sh upload-channel DIST VERSION PUBKEY
#
# DIST holds qdash-x86_64-linux.tar.gz and its .sha256 (from the build job),
# later its .minisig and .sigstore.json, qdash.json and qdash.json.minisig.
# Storage: QDASH_STORE=s3 (R2) or dir:PATH; QDASH_DRY_RUN=1 prints every write
# instead of doing it (see lib.sh). Needs jq; minisign for the channel.
set -eu

PROG=publish.sh
here=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck source=lib.sh
. "$here/lib.sh"

need_version() { is_semver "$1" || usage_error "VERSION must look like 1.2.3: $1"; }

# check-dist: the checksum matches and the archive has the expected top folder.
cmd_check_dist() {
  [ $# -eq 2 ] || usage_error "usage: publish.sh check-dist DIST VERSION"
  need_version "$2"
  (cd "$1" && sha256sum -c --quiet "$ARCHIVE_NAME.sha256") || fail "checksum mismatch in $1"
  _top=$(tar -tzf "$1/$ARCHIVE_NAME" | sed -n 1p)
  [ "$_top" = "qdash-v$2/" ] || fail "archive top folder is '$_top', expected qdash-v$2/"
  say "dist ok: $ARCHIVE_NAME $(cut -d' ' -f1 "$1/$ARCHIVE_NAME.sha256")"
}

# fetch-channel: copy the current channel file and its signature into OUTDIR
# and check them. Writes OUTDIR/current ("VERSION PREVIOUS", or empty when the
# bucket has no channel yet). A channel that does not verify stops the release.
cmd_fetch_channel() {
  [ $# -eq 2 ] || usage_error "usage: publish.sh fetch-channel PUBKEY OUTDIR"
  store_init
  mkdir -p "$2"
  _rc=0; store_get "$CHANNEL_KEY" "$2/qdash.json" || _rc=$?
  case $_rc in
    0) ;;
    1) : >"$2/current"; say "channel: none yet (first release)"; return 0 ;;
    *) fail "could not read $CHANNEL_KEY" ;;
  esac
  store_get "$CHANNEL_KEY.minisig" "$2/qdash.json.minisig" || fail "$CHANNEL_KEY exists but its signature does not"
  _cur=$(channel_check "$2/qdash.json" "$2/qdash.json.minisig" "$1") || fail "the current channel file does not verify; fix the bucket by hand"
  say "$_cur" >"$2/current"
  say "channel: v${_cur%% *} (previous ${_cur#* })"
}

# make-channel: write DIST/qdash.json for this release, or DIST/channel.skip
# when the channel already holds this or a higher version.
cmd_make_channel() {
  [ $# -eq 5 ] || usage_error "usage: publish.sh make-channel DIST VERSION COMMIT PUBKEY CURRENTDIR"
  _dist=$1 _ver=$2 _commit=$3 _pub=$4 _curdir=$5
  need_version "$_ver"
  # 40 hex digits (SHA-1) or 64 (SHA-256: this repository's object format).
  case $_commit in *[!0-9a-f]*) usage_error "COMMIT must be 40 or 64 hex digits" ;; esac
  [ "${#_commit}" -eq 40 ] || [ "${#_commit}" -eq 64 ] || usage_error "COMMIT must be 40 or 64 hex digits"
  _kid=$(key_id "$_pub") || fail "$_pub is not an Ed25519 minisign public key"
  rm -f "$_dist/qdash.json" "$_dist/qdash.json.minisig" "$_dist/channel.skip"
  _cur=$(cat "$_curdir/current")
  _prev=null
  if [ -n "$_cur" ]; then
    _cv=${_cur%% *}
    if ! version_gt "$_ver" "$_cv"; then
      say "the channel holds v$_cv; v$_ver is not higher, so the channel is not moved" | tee "$_dist/channel.skip"
      return 0
    fi
    _prev="\"$_cv\""
  fi
  jq -n --arg v "$_ver" --arg c "$_commit" --arg at "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
    --argjson prev "$_prev" --arg kid "$_kid" --arg name "$ARCHIVE_NAME" \
    --arg path "${VERSIONS_PREFIX}v$_ver/$ARCHIVE_NAME" \
    --argjson size "$(size_of "$_dist/$ARCHIVE_NAME")" --arg sha "$(sha256_of "$_dist/$ARCHIVE_NAME")" \
    '{schema: 1, name: "qdash", channel: "stable", version: $v, tag: ("v" + $v), commit: $c,
      released_at: $at, previous: $prev, minisign_key_id: $kid,
      files: [{name: $name, path: $path, size: $size, sha256: $sha}]}' >"$_dist/qdash.json"
  say "channel file: v$_ver (previous $(printf '%s' "$_prev" | tr -d '"'), key $_kid)"
}

# sign: make-channel, then sign the archive and the channel file (sign.sh,
# MINISIGN_SECRET_KEY and MINISIGN_PASSWORD), then verify both with PUBKEY.
# With the committed key as PUBKEY, a secret that does not belong to it stops
# the release here, before anything is uploaded.
cmd_sign() {
  [ $# -eq 5 ] || usage_error "usage: publish.sh sign DIST VERSION COMMIT PUBKEY CURRENTDIR"
  cmd_make_channel "$@"
  set -- "$1" "$2" "$3" "$4"
  "$here/sign.sh" "$1/$ARCHIVE_NAME" \
    "qdash v$2 commit=$3 file=$ARCHIVE_NAME sha256=$(sha256_of "$1/$ARCHIVE_NAME")"
  if [ -f "$1/qdash.json" ]; then
    "$here/sign.sh" "$1/qdash.json" "qdash channel=stable version=$2"
    "$here/verify-release.sh" --channel "$1/qdash.json" "$4" "$2" "$1/$ARCHIVE_NAME"
  else
    "$here/verify-release.sh" "$4" "$2" "$1/$ARCHIVE_NAME"
  fi
}

# put_checked KEY FILE once|replace: upload, then read back and compare.
put_checked() {
  _want=$(sha256_of "$2")
  if dry_run; then
    say "would put $(store_name "$1") ($(size_of "$2") bytes, sha256 $_want)"
    return 0
  fi
  if [ "$3" = once ]; then
    _rc=0; store_put_new "$1" "$2" || _rc=$?
    case $_rc in
      0) ;;
      3) say "exists  $1; comparing" ;;
      *) fail "upload failed: $1" ;;
    esac
  else
    store_put "$1" "$2" || fail "upload failed: $1"
  fi
  _back=$(mktemp)
  store_get "$1" "$_back" || fail "read-back failed: $1"
  _got=$(sha256_of "$_back"); rm -f "$_back"
  [ "$_got" = "$_want" ] || fail "$1 in the bucket differs from this build (sha256 $_got, expected $_want); a published file is never replaced"
  say "put     $(store_name "$1") (sha256 $_want, read back)"
}

# upload-version: the version files, written once under qdash/vX.Y.Z/.
cmd_upload_version() {
  [ $# -eq 2 ] || usage_error "usage: publish.sh upload-version DIST VERSION"
  need_version "$2"
  store_init
  for _f in "$ARCHIVE_NAME" "$ARCHIVE_NAME.sha256" "$ARCHIVE_NAME.minisig" "$ARCHIVE_NAME.sigstore.json"; do
    if [ ! -f "$1/$_f" ]; then
      [ "$_f" = "$ARCHIVE_NAME.sigstore.json" ] || fail "missing $1/$_f"
      say "skip    $_f (no attestation in this run)"
      continue
    fi
    put_checked "${VERSIONS_PREFIX}v$2/$_f" "$1/$_f" once
  done
}

# upload-channel: signature first, then the file (shortest window in which a
# reader sees a new file with an old signature); then check what is there.
cmd_upload_channel() {
  [ $# -eq 3 ] || usage_error "usage: publish.sh upload-channel DIST VERSION PUBKEY"
  need_version "$2"
  if [ -f "$1/channel.skip" ]; then say "channel not moved: $(cat "$1/channel.skip")"; return 0; fi
  if [ ! -f "$1/qdash.json" ] || [ ! -f "$1/qdash.json.minisig" ]; then fail "missing $1/qdash.json or its signature"; fi
  _c=$(channel_check "$1/qdash.json" "$1/qdash.json.minisig" "$3") || fail "the new channel file does not verify"
  [ "${_c%% *}" = "$2" ] || fail "the new channel file names v${_c%% *}, not v$2"
  store_init
  put_checked "$CHANNEL_KEY.minisig" "$1/qdash.json.minisig" replace
  put_checked "$CHANNEL_KEY" "$1/qdash.json" replace
  dry_run && return 0
  _tmp=$(mktemp -d)
  store_get "$CHANNEL_KEY" "$_tmp/qdash.json" || fail "channel read-back failed"
  store_get "$CHANNEL_KEY.minisig" "$_tmp/qdash.json.minisig" || fail "channel read-back failed"
  _c=$(channel_check "$_tmp/qdash.json" "$_tmp/qdash.json.minisig" "$3") || fail "the channel in the bucket does not verify"
  rm -rf "$_tmp"
  say "channel now points to v${_c%% *}"
}

[ $# -ge 1 ] || usage_error "usage: publish.sh COMMAND ... (see the head of this file)"
cmd=$1; shift
case $cmd in
  check-dist) cmd_check_dist "$@" ;;
  fetch-channel) cmd_fetch_channel "$@" ;;
  make-channel) cmd_make_channel "$@" ;;
  sign) cmd_sign "$@" ;;
  upload-version) cmd_upload_version "$@" ;;
  upload-channel) cmd_upload_channel "$@" ;;
  -h | --help) sed -n '2,17p' "$0" | sed 's/^# \{0,1\}//' ;;
  *) usage_error "unknown command: $cmd" ;;
esac
