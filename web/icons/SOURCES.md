# Icon sources (web/icons)

Copied from the mockup kit (`docs/mockups/shared/icons/SOURCES.md`, `docs/mockups/shared/brand/`) for R0-09. Every file here is embedded in the `qdash` binary and in the release archive. Marks belong to their owners; they are used only to link to the services.

| File | Source | Licence |
|---|---|---|
| immich.svg, jellyfin.svg, openai.svg, google-gemini.svg, microsoft-copilot.svg, claude-ai.svg, grok.svg, youtube.svg | [homarr-labs/dashboard-icons](https://github.com/homarr-labs/dashboard-icons) `svg/<same name>`, fetched 2026-12-17; byte-identical to upstream (SHA-256 compared 2026-12-18) | Apache-2.0 |
| vaultwarden.svg | homarr-labs/dashboard-icons `svg/bitwarden.svg` (the Bitwarden shield; upstream also has its own `vaultwarden.svg`), fetched 2026-12-17; byte-identical to upstream (SHA-256 compared 2026-12-18) | Apache-2.0 |
| navidrome.svg | homarr-labs/dashboard-icons `svg/navidrome.svg`, fetched 2026-12-17. **Modified:** the `<animateTransform>` spin animation removed (no motion at rest) | Apache-2.0 |
| sftpgo.svg | homarr-labs/dashboard-icons `png/sftpgo.png`, fetched 2026-12-17. **Modified:** scaled from 448×464 to 124×128 px, then (R2-20b) re-encoded as WebP (quality 90, Pillow `method=6`) and wrapped in an SVG as a data URI, so the tile sprite can hold it | Apache-2.0 |
| qstock.svg | owner's QStock logo, small-size version, `logo/qstock/favicon.svg` of the owner's qhome-network repository (22/12/2026). **Modified:** the embedded C2PA metadata removed (7.7 KB, not drawn). Replaces `chung-khoan.svg`; the old icon name still draws it | owner's |
| qhealth.svg | owner's QHealth logo, small-size version, `logo/health/favicon.svg` of the same repository (22/12/2026) | owner's |
| qmystic.svg | owner's repository mquan1192/khao-huyen-kinh `web/static/yinyang.svg` (commit 507084b). **Modified** (layout v3, owner 18/12/2026): the static yin-yang core of the QMystic brand (`web/static/am-duong.svg`, same commit; silver and indigo) added at the centre, still at rest (no rotation) | Apache-2.0 (owner's) |
| qkit.svg | owner's Q Kit app icon, `docs/img/brand/qkit-app.svg` of the owner's repository mquan1192/ai-skills (commit 9c41121). **Modified:** the ids of the four `<g>` groups removed (`qtail` was also a gradient id); the drawing is unchanged | Apache-2.0 (owner's) |
| qlaw.svg | owner's repository mquan1192/luat-vietnam `src/web/icons/favicon.svg` (commit 112b7305) | Apache-2.0 (owner's) |
| qtask.svg (`brand/qn-mark-flat.svg`), qn-mark-dark.svg (`brand/qn-mark-small.svg`), qn-mark-light.svg (`brand/qn-mark-small-on-light.svg`) | QN brand kit, owner's own (chosen 2026-10-28) | owner's |
| qtask-dark.svg | the dark QTask icon the owner asked for (layout v3, 18/12/2026): the QN mark on its dark tile, from the owner's qhome-homepage repository `images/brand/qn-favicon.svg` (read 2026-12-18). **Modified:** the tile drawn as a plain `<rect>`, ids prefixed, `role="img"` and a title. Shown on the same plate at the size of the other QHome icons (owner, 19/12/2026) | owner's |
| vpbs.svg, vcbs.svg, vps.svg | the brokers' logos (VPBank Securities, Vietcombank Securities, VPS) from [RinNguyens/vnlogos](https://github.com/RinNguyens/vnlogos) `extra/logos/tai-chinh/vpbanks.svg`, `vcbs.svg`, `vps.svg`, commit `55e9b2f98a0ee9aadda552b79d4a843ac366e547` (18/12/2026), the source the owner named on 19/12/2026 (also shown on https://vnlogos.com/logos/). **Modified** without changing the drawing: whitespace between path numbers and the `<title>` of `vps.svg` removed; colours, shapes and `viewBox` as upstream (a render at 600 px of each file and its copy is pixel-identical, 19/12/2026). They replace the letter badges drawn for the mockups | trademarks of each company, no licence (below) |
| bookmarks/perplexity.svg, bookmarks/google-news.svg, bookmarks/google-translate.svg, bookmarks/google-maps.svg, bookmarks/gmail.svg, bookmarks/google-drive.svg, bookmarks/github.svg | homarr-labs/dashboard-icons `svg/<same name>` (`https://raw.githubusercontent.com/homarr-labs/dashboard-icons/main/svg/<name>.svg`), fetched 2026-12-18 for R1-16; byte-identical to upstream; licence read in the repository's `LICENSE` file on 2026-12-18 | Apache-2.0 |

Bookmark logos (`web/icons/bookmarks/`, R1-16) are trademarks of the sites they link to; qdash shows each only on a link to that site, to identify it, and claims no right in them.

Broker logos (`vpbs.svg`, `vcbs.svg`, `vps.svg`): vnlogos's MIT licence covers its code and data, not these logos. Its `TRADEMARKS.md` (same commit) says the company logos in `extra/logos/` stay the trademark and copyright of each company, with no licence granted, and that they may be used to identify the company, as they are, at a modest size, with the user's own name and logo more prominent. qdash uses them that way: each only on the link to that broker's own trading site, unchanged, in a 35–49 px wide mark under the broker's name, smaller than the QHome brand; qdash is not affiliated with or endorsed by the brokers. Earlier searches (18/12/2026) had found no source; the owner named vnlogos on 19/12/2026.

`web/icons/beer.svg` (the donate box's glyph when the beer picture fails) is drawn for qdash (R1-17), Apache-2.0.

`web/icons/app.svg` (the generic tile of a site from the host's site list whose `icon` has no drawing here, T-102) is drawn for qdash, Apache-2.0.

`web/static/favicon.ico` (16, 32 and 48 px, transparent, from `qn-mark-light.svg`) and `web/static/apple-touch-icon.png` (180 px, `qn-mark-dark.svg` at 132 px on `#0f1a16`) and the web app icons `web/static/icon-192.png`, `icon-512.png` (the same mark at 140 and 376 px on `#0f1a16`) and `icon-maskable-512.png` (at 384 px, inside the 40 % safe circle) are drawn from the owner's QN marks above (R1-17, R2-06) with the Chromium build that `tests/browser`'s pinned `@playwright/test` installs: `tools/icons/`. `web/static/manifest.webmanifest` is written by hand.

`web/art/mascot-ngo.svg` and `mascot-mui.svg` are drawn for qdash (docs/mockups/h1v2/art), Apache-2.0.

To re-check a third-party file: download the upstream file named above from `https://raw.githubusercontent.com/homarr-labs/dashboard-icons/main/` and compare `sha256sum` (the two modified files differ by design).

`icons/sprite.txt` lists the SVG icons that `cargo xtask assets` packs into one file, `icons/sprite.svg` (R2-01: one request for every tile; `xtask/src/sprite.rs`). The sprite holds the same drawings: prologs and comments dropped, root size and `role` / `aria-*` dropped, ids that something references prefixed with the file's stem, the others dropped. `icons/logos.txt` lists the brokers' wordmarks (VCBS, VPBS, VPS), packed the same way into `icons/logos.svg`: they are a third of the tile pictures' bytes, so the page asks for them only after load (R2-L4). Packing changes no drawing: the paths, colours and gradients are the owners' files, byte for byte. The files above stay as they are and are still served.
