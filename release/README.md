# Releases

A qdash release is built and published only by GitHub Actions
(`.github/workflows/release.yml`) from a tag `vX.Y.Z` on `main`. No person or
agent builds, signs or uploads a release by hand. Background and decisions:
[RQ-11](../docs/research/RQ-11.md), [05-ARCHITECTURE § Release](../docs/brief/05-ARCHITECTURE.md).
Where a release goes on the web host (`/opt/dashboard/releases/<tag>`, the
`current` symlink, config, data, the `qdash.service` unit):
[docs/ops/HOST.md](../docs/ops/HOST.md).

## What a release contains

| File | Content |
|---|---|
| `qdash-x86_64-linux.tar.gz` | one folder `qdash-vX.Y.Z/`: `qdash` (static x86_64 musl binary), `LICENSE`, `NOTICE`, `OFL.txt`, `qdash.example.toml`, `release/verify-release.sh`, `release/prune-releases.sh` |
| `qdash-x86_64-linux.tar.gz.sha256` | for `sha256sum -c` |
| `qdash-x86_64-linux.tar.gz.minisig` | minisign signature; trusted comment `qdash vX.Y.Z commit=<commit> file=qdash-x86_64-linux.tar.gz sha256=<hex>` |
| `qdash-x86_64-linux.tar.gz.sigstore.json` | GitHub attestation bundle (optional evidence; may be missing) |
| `qdash.json`, `qdash.json.minisig` | the channel file and its signature; trusted comment `qdash channel=stable version=X.Y.Z` |

`<commit>` is the git commit ID: 64 hex digits (this repository uses SHA-256
object IDs) or 40.

In the release bucket: `qdash/vX.Y.Z/` holds the first four files,
`channels/qdash.json` and `channels/qdash.json.minisig` point to the latest
version. The GitHub release of the tag holds all six and is never pruned.

`qdash.json` (schema 1):

```json
{ "schema": 1, "name": "qdash", "channel": "stable",
  "version": "1.0.0", "tag": "v1.0.0", "commit": "<commit>",
  "released_at": "2026-12-31T00:00:00Z", "previous": null,
  "minisign_key_id": "74ED188D99090F5E",
  "files": [ { "name": "qdash-x86_64-linux.tar.gz",
               "path": "qdash/v1.0.0/qdash-x86_64-linux.tar.gz",
               "size": 0, "sha256": "<hex>" } ] }
```

`previous` is the version the channel named before this release. The channel
never moves to a version that is not higher than the one it holds.

## Verifying a release offline

Needed on the host: the archive with its `.minisig`, optionally `qdash.json`
with its `.minisig`, the `minisign` program (0.11 or later, a distribution
package or the static program from the minisign project), and the public key
string below, copied once from `release/minisign.pub` of this repository and
kept in your own configuration. Never take the key from the bucket or from the
archive: a key that arrives with the file it checks proves nothing.

```sh
PUB='RWReDwmZjRjtdAwSvkiWMx/p9IsPFuyAMEm0Wr+c2L0sGtBgNd+UtUjU'    # key ID 74ED188D99090F5E
V=1.0.0                                                            # the version you expect
F=qdash-x86_64-linux.tar.gz

# 1. the archive is signed by the project key (needs $F.minisig beside $F)
minisign -V -H -P "$PUB" -m "$F" || exit 1

# 2. the signature was made for this version and this file
tc=$(minisign -Q -V -H -P "$PUB" -m "$F") || exit 1
case "$tc" in
  "qdash v$V commit="*" file=$F sha256=$(sha256sum "$F" | cut -d' ' -f1)") ;;
  *) echo "signed for something else: $tc" >&2; exit 1 ;;
esac

# 3. optional: the channel file is signed and names the same version
minisign -V -H -P "$PUB" -m qdash.json || exit 1
[ "$(minisign -Q -V -H -P "$PUB" -m qdash.json)" = "qdash channel=stable version=$V" ] || exit 1
```

Exit status 0 from each line means verified. The same checks as one command
(also inside every archive, under `release/`):

```sh
verify-release.sh [--channel qdash.json] "$PUB" "$V" qdash-x86_64-linux.tar.gz
```

Exit 0 verified, 1 not verified, 2 usage error. `PUBKEY` may also be the path
of a copy of `minisign.pub`. When `ARCHIVE.sha256` lies beside the archive it
is checked too; with `--channel` the channel file must also list the
archive's SHA-256. Your installer should refuse a channel whose version is
lower than the installed one unless told otherwise; a rollback uses the
releases kept on the host.

The attestation is optional evidence of where the binary was built. Online:
`gh attestation verify qdash-x86_64-linux.tar.gz -R mquan1192/qdash`. Offline,
with a trusted-root file made on a connected machine
(`gh attestation trusted-root > trusted_root.jsonl`):

```sh
gh attestation verify qdash-x86_64-linux.tar.gz -R mquan1192/qdash \
  --bundle qdash-x86_64-linux.tar.gz.sigstore.json --custom-trusted-root trusted_root.jsonl
```

## Cutover and rollback: `/sw.js` keeps answering

From the first release with the installable app (`[pwa] enabled = true`,
R2 and later) that has served `https://qhome.cloud/`, visitors' browsers keep
its service worker. At each visit they ask `/sw.js` for an update, and they
keep the installed worker while the answer is not a script: a `404`, an
error page, another program's page. That worker goes on answering `/` and
`/en/` from its stored copy when the network is slow or down, and
`/assets/*` from its cache, for a site that may no longer be this qdash
(R2-sec m2).

So, for as long as anything is served at `/` of that origin:

- `/sw.js` answers a worker script with status 200: the release's worker,
  or the kill worker that `[pwa] enabled = false` serves (it deletes
  qdash's caches and unregisters itself; no request is handled).
- A rollback goes to a release that has the `/sw.js` route (R2 or later).
  To go back to an older build (R1 answers `404` there) or to hand `/` to
  another program, first run qdash with `[pwa] enabled = false` and keep it
  until returning visitors have had their next visit; afterwards, whatever
  serves the origin answers `/sw.js` with the same kill worker (the
  constant `KILL` in `crates/qdash/src/routes/sw.rs`, served as
  `text/javascript; charset=utf-8` with `Cache-Control: no-cache`). Keep
  that answer for good: a browser that comes back after months still asks.

The check, after every cutover and every rollback (a `GET` from outside the
home network):

```sh
curl -sS -o sw.js -w '%{http_code} %{content_type}\n' https://qhome.cloud/sw.js
grep -cE '^const VERSION = |self\.registration\.unregister\(\)' sw.js
```

The first line must print `200 text/javascript; charset=utf-8` and the second
a number other than `0` (the worker or the kill worker). Anything else:
visitors keep the old worker; fix `/sw.js` before anything else.

## Cleaning up old releases on the deploy host

`prune-releases.sh` (in this folder and in every archive) removes old release
folders. It only reads names and one symlink; it never stops or starts a
service. qdash agents never run it; the operator does.

```text
prune-releases.sh [--apply] [--keep-previous N] [--current LINK] [--protect NAME]... RELEASES_DIR
```

- `RELEASES_DIR` holds one folder per installed release, named
  `vMAJOR.MINOR.PATCH`. `LINK` is the symlink to the running release; default
  `RELEASES_DIR/../current`.
- **Kept**: the target of `LINK`; the `N` highest versions below it (default
  2, at least 1); every version above it (installed but not switched to, or
  left after a rollback); every `--protect vX.Y.Z`; every entry that is not a
  plain version folder (other names, files, symlinks, hidden entries), which
  is reported and left alone.
- **Dry run by default**: prints `keep … (reason)` and `would delete …`.
  `--apply` deletes and prints `deleted …`.
- **Refuses** (exit 2, nothing deleted) when `LINK` is missing, is not a
  symlink, does not resolve, or does not point at a version folder directly
  inside `RELEASES_DIR`; when `RELEASES_DIR` is `/` or a symlink; on any
  unknown option.
- Right before each deletion it resolves `LINK` again and stops if it now
  points at the folder about to go.
- Exit 0 done, 1 a deletion failed, 2 refused. Needs only POSIX `sh`, `sort`,
  `rm`. Order is by version number, never by modification time.

Typical use, after a successful switch to a new release:

```sh
RELEASES=/path/to/releases            # your layout; "current" sits beside it
sh prune-releases.sh "$RELEASES"          # read the plan
sh prune-releases.sh --apply "$RELEASES"  # then delete
```

If a process may still run an older release than the one `current` names,
keep it with `--protect vX.Y.Z`.

What the dry run looks like right after a rollback (`current` points at
v1.10.1 while v1.11.0 and v2.0.0 are installed but not running). Only the
oldest folder is listed for deletion, so the cleanup is safe to run in this
state; check that the `keep    … (current)` line names the release you expect
before you add `--apply`:

```text
keep    v2.0.0 (newer than current)
keep    v1.11.0 (newer than current)
keep    v1.10.1 (current)
keep    v1.10.0 (rollback 1)
keep    v1.9.0 (rollback 2)
would delete v1.8.0
dry run: kept 5, would delete 1. Nothing was deleted; pass --apply to delete.
```

The bucket side needs no operator action: CI prunes it after each release and
never deletes the version `channels/qdash.json` points to. To see its plan by
hand, run `release/prune-r2.sh --pubkey release/minisign.pub` with the
storage settings of `release/lib.sh`; without `--apply` it only prints.

## Cleaning up old versions in the bucket

`prune-r2.sh` runs as the last step of every release. It keeps the 5 highest
versions; the channel's version, its `previous` and the highest version below
it; every version above the channel's; and the version just uploaded. Every
other `qdash/vX.Y.Z/` is deleted. Keys that are not a plain version, and
everything outside `qdash/`, are never touched. It deletes nothing, and the
release still succeeds with a warning, when the channel file is missing or
does not verify with `release/minisign.pub`, the channel's version is not in
the listing, the listing is empty, or more than 3 versions would go. To see
the plan for any listing without a bucket:

```sh
printf '%s\n' v1.0.0 v1.1.0 v1.2.0 | release/prune-r2.sh --plan --channel-version 1.2.0 --channel-previous 1.1.0
```

## What the owner sets up (once, before `v1.0.0`)

Names only; the values never go into this repository or a log.

1. **Environment `release`** (Settings → Environments): deployment tags
   limited to `v*`; required reviewer: the owner (recommended; each release
   then waits for one approval before anything is signed).
2. **Six secrets in that environment**: `MINISIGN_SECRET_KEY` (the whole
   secret key file, both lines), `MINISIGN_PASSWORD`, `R2_ACCOUNT_ID`,
   `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY`, `R2_BUCKET`. The R2 token:
   "Object Read & Write", limited to the release bucket. Keep an offline copy
   of the secret key and its password; GitHub secrets cannot be read back.
3. **Tag ruleset** for `v*`: creation restricted, no update, no deletion, so a
   release tag cannot be moved.
4. **R2 lifecycle rule** on the release bucket, once: abort incomplete
   multipart uploads after 1 day, no prefix (the release token cannot change
   bucket settings). In the dashboard under the bucket's settings, or
   `npx wrangler r2 bucket lifecycle add <BUCKET> abort-multipart --abort-multipart-days 1`.
   Add **no** expiry rule by age on `qdash/` or `channels/`: it would delete
   the current release after a quiet period.
5. Give the operator the key string above, `verify-release.sh` and
   `prune-releases.sh`, and decide when the host script runs.

Until 1 and 2 exist, a tag builds and the dry run passes, and `publish` stops
at its first step with "environment release has no …", before anything is
published.

**Replacing the key**: `minisign -G -E` (Ed25519; without `-E` minisign 2.x
makes a post-quantum key that older verifiers reject), commit the new
`release/minisign.pub`, keep the old one as `release/minisign-<key id>.pub`,
replace the two secrets, and tell the operator the new key string through a
channel other than the bucket.

## How the workflow runs

| Trigger | `build` | `dry-run` | `publish` |
|---|---|---|---|
| tag `vX.Y.Z` pushed to `mquan1192/qdash` | yes | yes | yes, in environment `release` |
| pull request touching `release/**` or the workflow | yes | yes | no |
| manual run (`workflow_dispatch`) | yes | yes | no |

- `build` has no secrets and a read-only token. For a tag it first checks the
  tag form, that it equals the workspace version, and that its commit is on
  `main`. It runs the tests, builds the static musl binary, checks that it
  has no dynamic dependency, runs `--version` and `check-config`, starts the
  server and calls `GET /healthz` and `GET /version` (blocking for tags), and
  packs the archive twice to prove the bytes are reproducible.
- `dry-run` runs the same `publish.sh` commands as `publish`, with a key made
  in the job and a folder on the runner standing in for the bucket. Nothing is
  uploaded to R2 or GitHub and nothing there is deleted. Then the negative
  signature checks on the built archive, the script tests under `dash` and
  `bash --posix`, and ShellCheck.
- `publish` order: secrets present → read and verify the current channel →
  sign and verify with the committed key (a secret that does not match stops
  here) → attestation → version files (written once, read back) → GitHub
  release → channel signature, then channel file (read back) → prune.
  Re-running a failed `publish` is safe: an existing file with the same bytes
  passes, a different one stops the job.

## Files here

| File | Use |
|---|---|
| `minisign.pub` | the project's public key (Ed25519, key ID `74ED188D99090F5E`) |
| `verify-release.sh` | offline verification (operator) |
| `prune-releases.sh` | old release folders on the deploy host (operator) |
| `package.sh` | reproducible archive (CI) |
| `sign.sh` | minisign signing with the key from the environment (CI) |
| `publish.sh`, `lib.sh` | bucket side of a release: channel, upload, read-back (CI) |
| `prune-r2.sh` | old versions in the bucket (CI) |
| `install-minisign.sh` | pinned minisign 2.0.1, checked by SHA-256 (CI) |
| `tests/` | script tests; `tests/run.sh` runs them under `dash` and `bash --posix` |

Run the tests locally (minisign and jq needed for most cases; without them
those files are skipped):

```sh
release/tests/run.sh                 # dash and bash --posix
shellcheck -s sh release/*.sh release/tests/*.sh
```
