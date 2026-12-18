# Head icons (web/static)

`favicon.ico` and `apple-touch-icon.png` are made once from the QN brand SVGs
in `web/icons/` (owner's own). Run again only when the mark changes:

```
node tools/icons/render.mjs . <tmp dir>
python3 -I tools/icons/pack.py <tmp dir> web/static "#0f1a16" qn-mark-dark
```

`render.mjs` uses the Chromium of the pinned `@playwright/test` in
`tests/browser`; `pack.py` needs Pillow. Neither is a runtime dependency.
