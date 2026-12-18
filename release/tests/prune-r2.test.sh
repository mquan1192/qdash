#!/bin/sh
# Cases for release/prune-r2.sh (RQ-11 D5): the plan alone, then a run against
# a local directory that stands in for the bucket.
set -u
# shellcheck source=lib.sh
. "$(dirname "$0")/lib.sh"

# shellcheck disable=SC2086 # $_in is a word list on purpose.
plan() { _in=$1; shift; rc=0; out=$(printf '%s\n' $_in | $TEST_SH "$REL/prune-r2.sh" --plan "$@" 2>&1) || rc=$?; }

# 1. Numeric order: 1.9.3 < 1.10.0; newest 5 kept, channel's neighbours kept.
plan "v1.8.0 v1.9.3 v1.10.0 v1.10.1 v1.11.0 v1.12.0 v1.13.0 v2.0.0" --channel-version 1.12.0 --channel-previous 1.11.0
check "plan: newest 5 by version number" '[ $rc -eq 0 ] && has "keep    v2.0.0 (newest 5, newer than channel)" && has "keep    v1.12.0 (newest 5, channel)" && has "keep    v1.10.1 (newest 5)" && has "delete  v1.10.0" && has "delete  v1.9.3" && has "delete  v1.8.0"'

# 2. The channel's previous and the version below the channel survive outside the top 5.
plan "v1.0.0 v1.1.0 v1.2.0 v1.3.0 v1.4.0 v1.5.0 v1.6.0 v1.7.0 v1.8.0" --channel-version 1.2.0 --channel-previous 1.0.0 --max-delete 9
check "plan: channel, previous and below kept" '[ $rc -eq 0 ] && has "keep    v1.2.0 (channel)" && has "keep    v1.1.0 (below channel)" && has "keep    v1.0.0 (channel previous)" && has "keep    v1.3.0 (newer than channel)"'

# 3. The version this run uploaded is kept.
plan "v1.0.0 v1.1.0 v1.2.0 v1.3.0 v1.4.0 v1.5.0 v1.6.0 v1.7.0" --channel-version 1.7.0 --channel-previous 1.6.0 --keep 1 --uploaded 1.0.0 --max-delete 9
check "plan: --uploaded is kept" '[ $rc -eq 0 ] && has "keep    v1.0.0 (this release)" && has "delete  v1.4.0" && has "delete  v1.2.0"'

# 4. More than --max-delete: refused, exit 3.
plan "v1.0.0 v1.1.0 v1.2.0 v1.3.0 v1.4.0 v1.5.0 v1.6.0 v1.7.0 v1.8.0 v1.9.0" --channel-version 1.9.0 --channel-previous 1.8.0
check "plan: more than 3 deletions refused" '[ $rc -eq 3 ] && has "5 versions would be deleted"'

# 5. Channel version not in the listing; empty listing.
plan "v1.0.0 v1.1.0" --channel-version 1.2.0
check "plan: channel version missing from listing refused" '[ $rc -eq 3 ]'
plan "" --channel-version 1.2.0
check "plan: empty listing refused" '[ $rc -eq 3 ]'

# 6. Odd names are reported, never planned.
plan "v1.0.0 v1.0.0-rc1 1.0.0 v01.0.0 README.txt v1.1.0" --channel-version 1.1.0
check "plan: odd names skipped" '[ $rc -eq 0 ] && has "skip    v1.0.0-rc1" && has "skip    1.0.0" && has "skip    v01.0.0" && lacks "delete"'

# 7. Bad arguments.
plan "v1.0.0" --channel-version 1.0.0 --keep 0
check "plan: --keep 0 refused as usage" '[ $rc -eq 2 ]'
plan "v1.0.0" --channel-version v1.0.0
check "plan: channel version must be X.Y.Z" '[ $rc -eq 2 ]'
run prune-r2.sh --bogus
check "unknown argument" '[ $rc -eq 2 ]'

# 8-12. Against a directory bucket (needs minisign and jq).
need_tools minisign jq
mkdir "$TMPROOT/k"; new_key "$TMPROOT/k"
PUB=$TMPROOT/k/test.pub
B=$TMPROOT/bucket
export QDASH_STORE="dir:$B"
mkdir "$B"
$TEST_SH "$REL/tests/seed-bucket.sh" "$B" "$PUB" 0.6.0 0.5.0 0.1.0 0.2.0 0.3.0 0.4.0 0.5.0 0.6.0 0.7.0
run prune-r2.sh --pubkey "$PUB"
check "bucket: dry run by default" '[ $rc -eq 0 ] && has "would delete dir://qdash/v0.1.0/qdash-x86_64-linux.tar.gz" && [ -d "$B/qdash/v0.1.0" ] && has "skip    README.txt" && has "skip    v1.0.0-rc1"'
export QDASH_DRY_RUN=1; run prune-r2.sh --apply --pubkey "$PUB"; unset QDASH_DRY_RUN
check "bucket: QDASH_DRY_RUN wins over --apply" '[ $rc -eq 0 ] && [ -d "$B/qdash/v0.1.0" ]'
run prune-r2.sh --apply --pubkey "$PUB"
check "bucket: --apply deletes the two old versions only" '[ $rc -eq 0 ] && [ ! -e "$B/qdash/v0.1.0" ] && [ ! -e "$B/qdash/v0.2.0" ] && [ -d "$B/qdash/v0.3.0" ] && [ -d "$B/qdash/v0.7.0" ] && [ -f "$B/qdash/README.txt" ] && [ -d "$B/qdash/v1.0.0-rc1" ] && [ -f "$B/other/keep.txt" ]'
run prune-r2.sh --apply --pubkey "$PUB"
check "bucket: second run deletes nothing" '[ $rc -eq 0 ] && lacks "deleted dir"'

printf 'tampered\n' >>"$B/channels/qdash.json"
run prune-r2.sh --apply --pubkey "$PUB"
check "bucket: channel that does not verify refused" '[ $rc -eq 3 ] && [ -d "$B/qdash/v0.3.0" ]'
rm -f "$B/channels/qdash.json" "$B/channels/qdash.json.minisig"
run prune-r2.sh --apply --pubkey "$PUB"
check "bucket: no channel refused" '[ $rc -eq 3 ] && [ -d "$B/qdash/v0.3.0" ]'

# 17-19. The channel points to a version older than the newest five (an
# unfinished rollback): the default --max-delete refuses, and a wider limit
# still keeps the channel's version, its previous and the one below.
B2=$TMPROOT/bucket2
export QDASH_STORE="dir:$B2"
mkdir "$B2"
$TEST_SH "$REL/tests/seed-bucket.sh" "$B2" "$PUB" 0.6.0 0.5.0 0.1.0 0.2.0 0.3.0 0.4.0 0.5.0 0.6.0 0.7.0 0.8.0 0.9.0 0.10.0 0.11.0
run prune-r2.sh --apply --pubkey "$PUB"
check "old channel: default --max-delete refuses, names the channel version" '[ $rc -eq 3 ] && has "channel: v0.6.0 (previous 0.5.0)" && has "keep    v0.6.0 (channel)" && has "keep    v0.5.0 (below channel, channel previous)" && has "keep    v0.11.0 (newest 5, newer than channel)" && has "delete  v0.4.0" && has "refused, nothing deleted: 4 versions would be deleted (more than --max-delete 3)" && lacks "deleted dir"'
check "old channel: refusal deleted nothing" '[ -d "$B2/qdash/v0.1.0" ] && [ -d "$B2/qdash/v0.4.0" ] && [ -d "$B2/qdash/v0.5.0" ] && [ -d "$B2/qdash/v0.6.0" ] && [ -d "$B2/qdash/v0.11.0" ]'
run prune-r2.sh --apply --pubkey "$PUB" --max-delete 4
check "old channel: wider limit deletes the four below, keeps channel, previous and newer" '[ $rc -eq 0 ] && [ ! -e "$B2/qdash/v0.1.0" ] && [ ! -e "$B2/qdash/v0.4.0" ] && [ -d "$B2/qdash/v0.5.0" ] && [ -d "$B2/qdash/v0.6.0" ] && [ -d "$B2/qdash/v0.7.0" ] && [ -d "$B2/qdash/v0.11.0" ] && [ -f "$B2/channels/qdash.json" ]'

finish
