#!/bin/sh
# Cases for release/prune-releases.sh (RQ-11 D6 and its appendix).
set -u
# shellcheck source=lib.sh
. "$(dirname "$0")/lib.sh"

# mk ROOT VERSION...: ROOT/releases/vX.Y.Z directories, each with one file.
mk() {
  _r=$1; shift
  rm -rf "$_r"; mkdir -p "$_r/releases"
  for _v in "$@"; do mkdir -p "$_r/releases/$_v"; echo "$_v" >"$_r/releases/$_v/qdash"; done
}
link() { ln -sfn "$2" "$1/current"; }
exists() { [ -d "$1/releases/$2" ]; }

T=$TMPROOT
ALL="v1.8.0 v1.9.0 v1.9.3 v1.10.0 v1.10.1 v1.11.0 v2.0.0"

# 1-2. Mixed set, numeric order (1.9.3 < 1.10.0), dry run deletes nothing.
# shellcheck disable=SC2086 # $ALL is a word list on purpose.
mk "$T/a" $ALL; link "$T/a" releases/v1.11.0
run prune-releases.sh "$T/a/releases"
check "dry run: exit 0 and plan by version number" '[ $rc -eq 0 ] && has "keep    v1.11.0 (current)" && has "keep    v1.10.1 (rollback 1)" && has "keep    v1.10.0 (rollback 2)" && has "would delete v1.9.3" && has "keep    v2.0.0 (newer than current)"'
check "dry run: nothing deleted" 'exists "$T/a" v1.8.0 && exists "$T/a" v1.9.3 && has "Nothing was deleted"'

# 3-4. --apply deletes exactly the old ones; a second run is a no-op.
run prune-releases.sh --apply "$T/a/releases"
check "apply: deletes below current-2, keeps the rest" '[ $rc -eq 0 ] && ! exists "$T/a" v1.9.3 && ! exists "$T/a" v1.9.0 && ! exists "$T/a" v1.8.0 && exists "$T/a" v1.10.0 && exists "$T/a" v1.10.1 && exists "$T/a" v1.11.0 && exists "$T/a" v2.0.0 && has "deleted v1.8.0"'
run prune-releases.sh --apply "$T/a/releases"
check "apply twice: idempotent" '[ $rc -eq 0 ] && lacks "deleted v" && has "deleted 0"'

# 5. Odd names, files, symlinks, hidden entries, spaces, a newline: left alone.
mk "$T/b" v1.0.0 v1.1.0 v1.2.0 v1.3.0; link "$T/b" releases/v1.3.0
R=$T/b/releases
mkdir "$R/notes" "$R/v1.2" "$R/v01.0.0" "$R/v1.0.0-rc1" "$R/.v0.9.0" "$R/v0.1.0 old" "$R/v0.2.0
x" "$R/vx"
echo file >"$R/v0.0.1"; mkdir "$T/b/elsewhere"; ln -s ../elsewhere "$R/v0.0.2"
run prune-releases.sh --apply "$R"
check "odd entries are reported and left alone" '[ $rc -eq 0 ] && [ -d "$R/notes" ] && [ -d "$R/v1.2" ] && [ -d "$R/v01.0.0" ] && [ -d "$R/v1.0.0-rc1" ] && [ -d "$R/.v0.9.0" ] && [ -d "$R/v0.1.0 old" ] && [ -d "$R/vx" ] && has "skip    notes"'
check "newline name, file and symlink left alone" '[ -d "$R/v0.2.0
x" ] && [ -f "$R/v0.0.1" ] && [ -L "$R/v0.0.2" ] && [ -d "$T/b/elsewhere" ]'
check "only the real old version went" '! exists "$T/b" v1.0.0 && exists "$T/b" v1.1.0 && exists "$T/b" v1.2.0 && exists "$T/b" v1.3.0'

# 8. Rolled back: everything newer than current is kept.
mk "$T/c" v1.0.0 v1.1.0 v1.2.0 v1.3.0 v1.4.0; link "$T/c" releases/v1.2.0
run prune-releases.sh --apply "$T/c/releases"
check "rollback: newer kept, two below kept, nothing else" '[ $rc -eq 0 ] && exists "$T/c" v1.4.0 && exists "$T/c" v1.3.0 && exists "$T/c" v1.1.0 && exists "$T/c" v1.0.0 && has "deleted 0"'

# 9-10. --keep-previous 1 and --protect.
mk "$T/d" v1.0.0 v1.1.0 v1.2.0 v1.3.0; link "$T/d" releases/v1.3.0
run prune-releases.sh --apply --keep-previous 1 --protect v1.0.0 "$T/d/releases"
check "--keep-previous 1 with --protect" '[ $rc -eq 0 ] && exists "$T/d" v1.0.0 && ! exists "$T/d" v1.1.0 && exists "$T/d" v1.2.0 && has "keep    v1.0.0 (protected)"'
run prune-releases.sh --protect 1.0.0 "$T/d/releases"
check "--protect needs a vX.Y.Z name" '[ $rc -eq 2 ]'

# 11-16. The current link: missing, dangling, outside, not a link, self, odd target.
mk "$T/e" v1.0.0 v1.1.0 v1.2.0 v1.3.0
run prune-releases.sh --apply "$T/e/releases"
check "missing link: refused" '[ $rc -eq 2 ] && exists "$T/e" v1.0.0'
link "$T/e" releases/v9.9.9
run prune-releases.sh --apply "$T/e/releases"
check "dangling link: refused" '[ $rc -eq 2 ] && exists "$T/e" v1.0.0'
mkdir -p "$T/outside/v1.3.0"; link "$T/e" ../outside/v1.3.0
run prune-releases.sh --apply "$T/e/releases"
check "link outside RELEASES_DIR: refused" '[ $rc -eq 2 ] && exists "$T/e" v1.0.0'
rm -f "$T/e/current"; mkdir "$T/e/current"
run prune-releases.sh --apply "$T/e/releases"
check "current is a directory, not a link: refused" '[ $rc -eq 2 ] && exists "$T/e" v1.0.0'
rmdir "$T/e/current"; ln -s current "$T/e/current"
run prune-releases.sh --apply "$T/e/releases"
check "self-pointing link: refused" '[ $rc -eq 2 ] && exists "$T/e" v1.0.0'
rm -f "$T/e/current"; mkdir "$T/e/releases/next"; link "$T/e" releases/next
run prune-releases.sh --apply "$T/e/releases"
check "link to a non-version directory: refused" '[ $rc -eq 2 ] && exists "$T/e" v1.0.0'

# 17-21. Arguments.
mk "$T/f" v1.0.0 v1.1.0 v1.2.0 v1.3.0; link "$T/f" releases/v1.3.0
run prune-releases.sh --apply --keep-previous 0 "$T/f/releases"
check "--keep-previous 0: refused" '[ $rc -eq 2 ] && exists "$T/f" v1.0.0'
run prune-releases.sh --apply --keep-previous x "$T/f/releases"
check "--keep-previous x: refused" '[ $rc -eq 2 ]'
run prune-releases.sh --apply --force "$T/f/releases"
check "unknown option: refused" '[ $rc -eq 2 ] && exists "$T/f" v1.0.0'
run prune-releases.sh --apply
check "no RELEASES_DIR: refused" '[ $rc -eq 2 ]'
run prune-releases.sh --apply "$T/f/missing"
check "RELEASES_DIR does not exist: refused" '[ $rc -eq 2 ]'
run prune-releases.sh --apply "$T/f/releases" "$T/f/releases"
check "two RELEASES_DIRs: refused" '[ $rc -eq 2 ]'
run prune-releases.sh --apply --current "$T/f/current" /
check "/ as RELEASES_DIR: refused" '[ $rc -eq 2 ]'

# 22-23. A symlinked RELEASES_DIR is refused, with or without a trailing slash.
ln -s releases "$T/f/rel-link"
run prune-releases.sh --apply --current "$T/f/current" "$T/f/rel-link"
check "symlinked RELEASES_DIR: refused" '[ $rc -eq 2 ] && exists "$T/f" v1.0.0'
run prune-releases.sh --apply --current "$T/f/current" "$T/f/rel-link/"
check "symlinked RELEASES_DIR with a trailing slash: refused" '[ $rc -eq 2 ] && exists "$T/f" v1.0.0'

# 24-25. Relative path with a trailing slash; --current given explicitly.
rc=0; out=$(cd "$T/f" && $TEST_SH "$REL/prune-releases.sh" --apply releases/ 2>&1) || rc=$?
check "relative path with trailing slash" '[ $rc -eq 0 ] && ! exists "$T/f" v1.0.0 && exists "$T/f" v1.1.0'
mk "$T/g" v1.0.0 v1.1.0 v1.2.0 v1.3.0; mkdir -p "$T/g/run"; ln -s ../releases/v1.3.0 "$T/g/run/live"
run prune-releases.sh --apply --current "$T/g/run/live" "$T/g/releases"
check "--current LINK elsewhere" '[ $rc -eq 0 ] && ! exists "$T/g" v1.0.0 && exists "$T/g" v1.1.0'

# 26. --help prints the usage and exits 0.
run prune-releases.sh --help
check "--help" '[ $rc -eq 0 ] && has "prune-releases.sh [--apply]"'

# 27. Right after a rollback: current sits below two newer folders. Dry run
# first (plan only), then --apply; the newer folders and the two below the
# current one stay, only the oldest goes, and the link still resolves.
mk "$T/h" v1.8.0 v1.9.0 v1.10.0 v1.10.1 v1.11.0 v2.0.0; link "$T/h" releases/v1.10.1
run prune-releases.sh "$T/h/releases"
check "after rollback, dry run: plan keeps newer, current and two below" '[ $rc -eq 0 ] && has "keep    v2.0.0 (newer than current)" && has "keep    v1.11.0 (newer than current)" && has "keep    v1.10.1 (current)" && has "keep    v1.10.0 (rollback 1)" && has "keep    v1.9.0 (rollback 2)" && has "would delete v1.8.0" && exists "$T/h" v1.8.0'
run prune-releases.sh --apply "$T/h/releases"
check "after rollback, apply: only the oldest goes, link intact" '[ $rc -eq 0 ] && ! exists "$T/h" v1.8.0 && exists "$T/h" v1.9.0 && exists "$T/h" v1.10.0 && exists "$T/h" v1.10.1 && exists "$T/h" v1.11.0 && exists "$T/h" v2.0.0 && [ "$(readlink "$T/h/current")" = releases/v1.10.1 ] && [ -f "$T/h/current/qdash" ]'

finish
