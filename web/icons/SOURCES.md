# Icon sources (web/icons)

Copied from the mockup kit (`docs/mockups/shared/icons/SOURCES.md`, `docs/mockups/shared/brand/`) for R0-09. Every file here is embedded in the `qdash` binary and in the release archive. Marks belong to their owners; they are used only to link to the services.

| File | Source | Licence |
|---|---|---|
| immich.svg, jellyfin.svg, openai.svg, google-gemini.svg, microsoft-copilot.svg, claude-ai.svg, grok.svg, youtube.svg | [homarr-labs/dashboard-icons](https://github.com/homarr-labs/dashboard-icons) `svg/<same name>`, fetched 2026-12-17; byte-identical to upstream (SHA-256 compared 2026-12-18) | Apache-2.0 |
| vaultwarden.svg | homarr-labs/dashboard-icons `svg/bitwarden.svg` (the Bitwarden shield; upstream also has its own `vaultwarden.svg`), fetched 2026-12-17; byte-identical to upstream (SHA-256 compared 2026-12-18) | Apache-2.0 |
| navidrome.svg | homarr-labs/dashboard-icons `svg/navidrome.svg`, fetched 2026-12-17. **Modified:** the `<animateTransform>` spin animation removed (no motion at rest) | Apache-2.0 |
| sftpgo.png | homarr-labs/dashboard-icons `png/sftpgo.png`, fetched 2026-12-17. **Modified:** scaled from 448×464 to 124×128 px | Apache-2.0 |
| chung-khoan.svg | QHome stocks logo, owner's own | owner's |
| qmystic.svg | owner's repository mquan1192/khao-huyen-kinh `web/static/yinyang.svg` (commit 507084b). **Modified** (layout v3, owner 18/12/2026): the static yin-yang core of the QMystic brand (`web/static/am-duong.svg`, same commit; silver and indigo) added at the centre, still at rest (no rotation) | Apache-2.0 (owner's) |
| qlaw.svg | owner's repository mquan1192/luat-vietnam `src/web/icons/favicon.svg` (commit 112b7305) | Apache-2.0 (owner's) |
| qtask.svg (`brand/qn-mark-flat.svg`), qn-mark-dark.svg (`brand/qn-mark-small.svg`), qn-mark-light.svg (`brand/qn-mark-small-on-light.svg`) | QN brand kit, owner's own (chosen 2026-10-28) | owner's |
| qtask-dark.svg | the dark QTask icon the owner asked for (layout v3, 18/12/2026): the QN mark on its dark tile, from the owner's qhome-homepage repository `images/brand/qn-favicon.svg` (read 2026-12-18). **Modified:** the tile drawn as a plain `<rect>`, ids prefixed, `role="img"` and a title | owner's |
| vpbs.svg, vcbs.svg, vps.svg | letter badges drawn for the mockups (`*-standin.svg`); kept until a broker logo whose use is allowed is found (below) | Apache-2.0 (this repo) |
| bookmarks/perplexity.svg, bookmarks/google-news.svg, bookmarks/google-translate.svg, bookmarks/google-maps.svg, bookmarks/gmail.svg, bookmarks/google-drive.svg, bookmarks/github.svg | homarr-labs/dashboard-icons `svg/<same name>` (`https://raw.githubusercontent.com/homarr-labs/dashboard-icons/main/svg/<name>.svg`), fetched 2026-12-18 for R1-16; byte-identical to upstream; licence read in the repository's `LICENSE` file on 2026-12-18 | Apache-2.0 |

Bookmark logos (`web/icons/bookmarks/`, R1-16) are trademarks of the sites they link to; qdash shows each only on a link to that site, to identify it, and claims no right in them. No permissively licensed logo was found for VPBS, VCBS or VPS (not in homarr-labs/dashboard-icons or simple-icons on 2026-12-18): their links keep the stand-in badges above until the owner supplies files whose use is allowed. Searched again for layout v3 (owner: "find the logos and commit them", 18/12/2026): GitHub code search and the npm registry found no repository or package that ships these logos under a licence that allows reuse (the brokers' own sites cannot be reached from the build machine, and the old site linked the brokers' favicons from their servers, which qdash does not do). The badges stay; the tiles name the brokers under them.

`web/icons/beer.svg` (the donate box's glyph when the beer picture fails) is drawn for qdash (R1-17), Apache-2.0.

`web/static/favicon.ico` (16, 32 and 48 px, transparent, from `qn-mark-light.svg`) and `web/static/apple-touch-icon.png` (180 px, `qn-mark-dark.svg` at 132 px on `#0f1a16`) are generated once from the owner's QN marks above (R1-17): the marks are rendered at 512 px by the Chromium build that `tests/browser`'s pinned `@playwright/test` installs (`node render.mjs <repo> <out>`: an `<img>` of the SVG, screenshot with a transparent background), then packed with Pillow (`python3 -I pack.py <out> web/static "#0f1a16" qn-mark-dark`: ICO with `sizes=[16, 32, 48]`, the touch icon resized with Lanczos). Neither tool is a runtime dependency; the two scripts are in the R1-17 report. The web app icons `web/static/icon-192.png`, `icon-512.png` (`qn-mark-dark.svg` at 140 and 376 px on `#0f1a16`) and `icon-maskable-512.png` (the same mark at 384 px, inside the 40 % safe circle) come from the same two steps (R2-06; `tools/icons/`). `web/static/manifest.webmanifest` is written by hand.

`web/art/mascot-ngo.svg` and `mascot-mui.svg` are drawn for qdash (docs/mockups/h1v2/art), Apache-2.0.

To re-check a third-party file: download the upstream file named above from `https://raw.githubusercontent.com/homarr-labs/dashboard-icons/main/` and compare `sha256sum` (the two modified files differ by design).

`icons/sprite.txt` lists the SVG icons that `cargo xtask assets` packs into one file, `icons/sprite.svg` (R2-01: one request for every tile; `xtask/src/sprite.rs`). The sprite holds the same drawings: prologs and comments dropped, root size and `role` / `aria-*` dropped, ids that something references prefixed with the file's stem, the others dropped. The files above stay as they are and are still served.
