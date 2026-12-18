# Font provenance

`be-vietnam-pro-qdash-var.woff2` is a modified version of Be Vietnam Pro (Copyright 2021 The Be Vietnam Pro Project Authors, https://github.com/bettergui/BeVietnamPro), licensed under the SIL Open Font License 1.1 (`OFL.txt`). The font has no Reserved Font Name.

Source: upstream commit `804e62d`, file `fonts/variable/BeVietnamPro[wght].ttf`, SHA-256 `2e7f074803b2252224a55ebc3112d19e2e844b5edee4dcf1e91e254f78e69f4c` (checked again on 2026-12-18).

Changes (research RQ-13): `wght` axis limited to 400-700; subset to 314 code points (Vietnamese, Latin-1, common punctuation); features cut to `kern mark mkmk ccmp tnum` (`liga` removed); a generated `tnum` feature added (digits `zero.tnum` to `nine.tnum`, all as wide as the digit 0, kept centred by `gvar` and `HVAR`). WOFF2 written with `SOURCE_DATE_EPOCH` fixed. Unhinted. Output: 26,608 bytes, SHA-256 `830f6e95fdaac538f2801569c42581df1f9de35454b2c17f95ad9f47b16faa38`.

## Reproducibility

The fontTools script of RQ-13 was a scratch prototype and was never committed, so a rebuild from the upstream file is not offered and would not be byte-identical. The pins live in `xtask/fonts/pins.txt`. `cargo xtask fonts --check` (no network) verifies:

1. the committed WOFF2 and `OFL.txt` match the pinned SHA-256 and size;
2. the font is a variable `wght` 400-700 font with a `tnum` feature, and at weights 400, 550 and 700 the ten digits under `tnum` have one advance width (read with `ttf-parser`, HVAR applied), while without `tnum` they differ.

To change the font: build the new file, update `pins.txt` and this file in the same commit.
