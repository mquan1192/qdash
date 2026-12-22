# Head icons (web/static)

`favicon.ico`, `apple-touch-icon.png` and the web app icons `icon-192.png`,
`icon-512.png` (purpose `any`) and `icon-maskable-512.png` (purpose
`maskable`, R2-06) are drawn from the QN brand SVGs in `web/icons/` (owner's
own; `qn-mark-dark.svg` on `#0f1a16` for the opaque ones). Run again only when
the mark changes:

```
node tools/icons/render.mjs "$PWD" web/static
```

`render.mjs` takes the repository root as an absolute path (Node's
`createRequire` refuses a relative one) and uses the Chromium of the pinned
`@playwright/test` in `tests/browser`, so each icon is drawn at its own size.
It is not a runtime dependency. The committed files were packed by an earlier
script from a 512 px render; the mark is the same.
