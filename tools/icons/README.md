# Head icons (web/static)

`favicon.ico`, `apple-touch-icon.png` and the web app icons `icon-192.png`,
`icon-512.png` (purpose `any`) and `icon-maskable-512.png` (purpose
`maskable`, R2-06) are made once from the QN brand SVGs in `web/icons/`
(owner's own; `qn-mark-dark.svg` on `#0f1a16` for the opaque ones). Run
again only when the mark changes:

```
node tools/icons/render.mjs "$PWD" <tmp dir>
python3 -I tools/icons/pack.py <tmp dir> web/static "#0f1a16" qn-mark-dark
```

`render.mjs` takes the repository root as an absolute path (Node's
`createRequire` refuses a relative one) and uses the Chromium of the
pinned `@playwright/test` in `tests/browser`; `pack.py` needs Pillow.
Neither is a runtime dependency.
