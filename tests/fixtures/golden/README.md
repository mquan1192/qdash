# Golden files

What the calendar and feed scripts of the old dashboard produced, so that
`crates/qdash-data/tests/{weather,markets,news,holidays}.rs` can show that
qdash's own sources give the same result.

Made on 2026-12-22 with the scripts at commit
`8d3a51440da22cf713390be015ed0441f4d6aa03` of `mquan1192/qhome-homepage`
(`scripts/merge_news_feeds.py`, `update_vn_markets.py` and the holiday
calendar), run on the synthetic answers of `tests/fixtures/upstream/`. Those
scripts end with qdash 1.4.0, so the files are kept as they are and not made
again. Every name, headline and price in the inputs is invented.

Where qdash differs on purpose, the test beside the golden file says so.
