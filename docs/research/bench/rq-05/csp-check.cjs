#!/usr/bin/env node
// RQ-05 check: which forms of an SVG filter for glass does the qdash page policy
// allow? Serves small pages under the policy of crates/qplat-web/src/security.rs
// (style-src 'self', img-src 'self', Trusted Types enforced) and reads, in headless
// Chromium, whether the filter drew and which violations were reported.
//
//   node csp-check.cjs          prints one line per check, exit 1 when a result
//                               differs from what Chromium 158 did on 2026-12-18
//
// Every page has a striped body and one 200x100 box at 20,20. A filter that works
// floods the box with rgb(128,0,0) (the neutral colour of the x map), so one pixel
// in the middle of the box tells whether it drew.

'use strict';
const fs = require('fs');
const http = require('http');
const path = require('path');
const { chromium } = require('playwright');

const csp = (img) => [
  "default-src 'none'", "script-src 'self'", "style-src 'self'", `img-src ${img}`, "font-src 'self'",
  "connect-src 'self'", "frame-src 'none'", "worker-src 'self'", "manifest-src 'self'", "form-action 'self'",
  "base-uri 'none'", "frame-ancestors 'none'", "require-trusted-types-for 'script'", 'trusted-types qdash-sw',
].join('; ');
const OTHER_CSP = "default-src 'none'; frame-ancestors 'none'";

const CSS = `body{margin:0;height:300px;background:repeating-linear-gradient(90deg,#fff 0 10px,#246 10px 20px)}
svg.defs{position:absolute}
.box{position:absolute;left:20px;top:20px;width:200px;height:100px}
.bf{backdrop-filter:url(#f)}
.ext{backdrop-filter:url(filters.svg#f)}
.extf{background:#777;filter:url(filters.svg#f)}
.f{background:#777;filter:url(#f)}
.q{flood-color:#800000}
`;
// Page script: records violations; builds things when the page asks through data-do.
const JS = `'use strict';
window.__v = [];
addEventListener('securitypolicyviolation', (e) => window.__v.push(e.effectiveDirective + ' ' + (e.blockedURI || '').slice(0, 24)));
addEventListener('DOMContentLoaded', () => {
  const todo = document.body.dataset.do;
  const NS = 'http://www.w3.org/2000/svg';
  const box = document.querySelector('.box');
  const build = (href) => {
    const svg = document.createElementNS(NS, 'svg');
    svg.setAttribute('class', 'defs'); svg.setAttribute('width', '0'); svg.setAttribute('height', '0');
    const filter = document.createElementNS(NS, 'filter');
    filter.setAttribute('id', 'f'); filter.setAttribute('x', '0'); filter.setAttribute('y', '0');
    filter.setAttribute('width', '1'); filter.setAttribute('height', '1');
    const image = document.createElementNS(NS, 'feImage');
    image.setAttribute('href', href); image.setAttribute('preserveAspectRatio', 'none');
    filter.append(image); svg.append(filter); document.body.prepend(svg);
  };
  try {
    if (todo === 'dom') build('lens-x.svg');
    if (todo === 'blob') build(URL.createObjectURL(new Blob(['<svg xmlns="' + NS + '"><rect width="100%" height="100%" fill="#800000"/></svg>'], { type: 'image/svg+xml' })));
    if (todo === 'innerhtml') document.body.innerHTML = '<svg><filter id="f"><feFlood flood-color="#800000"/></filter></svg>';
    if (todo === 'cssom') box.style.setProperty('backdrop-filter', 'url(#f)');
  } catch (error) {
    window.__v.push('threw ' + error.name);
  }
  document.documentElement.dataset.supports = String(CSS.supports('backdrop-filter', 'url(#f)'));
});
`;
const filter = (body) => `<svg class="defs" width="0" height="0" aria-hidden="true"><filter id="f" x="0" y="0" width="1" height="1" color-interpolation-filters="sRGB">${body}</filter></svg>`;
const page = (svg, boxClass = 'box bf', todo = '') => `<!doctype html><html><head><meta charset="utf-8"><link rel="stylesheet" href="t.css"><script src="t.js"></script></head><body${todo ? ` data-do="${todo}"` : ''}>${svg}<div class="${boxClass}"></div></body></html>`;
const DATA_MAP = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg'%3E%3Crect width='100%25' height='100%25' fill='%23800000'/%3E%3C/svg%3E";

// id, what, html, expectation: draws (true/false), violation directive or ''
const CHECKS = [
  ['1', 'inline <svg><filter> in the HTML, feImage of a same-origin SVG file, backdrop-filter: url(#f) in the external stylesheet',
    page(filter('<feImage href="lens-x.svg" preserveAspectRatio="none"/>')), true, ''],
  ['2', 'the same with img-src \'none\': shows that img-src governs feImage',
    page(filter('<feImage href="lens-x.svg" preserveAspectRatio="none"/>')), false, 'img-src', "'none'"],
  ['3', 'feImage of a data: URL', page(filter(`<feImage href="${DATA_MAP}" preserveAspectRatio="none"/>`)), false, 'img-src'],
  ['4', 'feImage of a blob: URL made by script', page('', 'box bf', 'blob'), false, 'img-src'],
  ['5', 'feImage of an element in the document (href="#m"), through backdrop-filter',
    page('<svg class="defs" width="0" height="0"><defs><rect id="m" width="200" height="100" fill="#800000"/></defs></svg>' + filter('<feImage href="#m"/>')), false, ''],
  ['5b', 'the same through the filter property',
    page('<svg class="defs" width="0" height="0"><defs><rect id="m" width="200" height="100" fill="#800000"/></defs></svg>' + filter('<feImage href="#m"/>'), 'box f'), true, ''],
  ['6', 'filter primitives only, colour as a presentation attribute (feFlood flood-color="…")',
    page(filter('<feFlood flood-color="#800000"/>')), true, ''],
  ['7', 'style attribute on a filter primitive', page(filter('<feFlood style="flood-color:#800000"/>')), false, 'style-src-attr'],
  ['8', '<style> element inside the inline SVG', page(filter('<style>.z{flood-color:#800000}</style><feFlood class="z"/>')), false, 'style-src-elem'],
  ['9', 'class on a filter primitive, rule in the external stylesheet', page(filter('<feFlood class="q"/>')), true, ''],
  ['10', 'filter in a same-origin SVG file, backdrop-filter: url(filters.svg#f)', page('', 'box ext'), true, ''],
  ['10b', 'the same with img-src \'none\'', page('', 'box ext'), false, 'img-src', "'none'"],
  ['11', 'filter in a same-origin SVG file, filter: url(filters.svg#f)', page('', 'box extf'), true, ''],
  ['12', 'filter built by script with createElementNS and setAttribute (Trusted Types enforced)', page('', 'box bf', 'dom'), true, ''],
  ['13', 'filter built by script with innerHTML', page('<div class="x"></div>', 'box bf', 'innerhtml'), false, 'require-trusted-types-for'],
  ['14', 'backdrop-filter set through the CSSOM (style.setProperty)', page(filter('<feFlood flood-color="#800000"/>'), 'box', 'cssom'), true, ''],
];

(async () => {
  const pages = Object.fromEntries(CHECKS.map((c) => [`/c${c[0]}.html`, c]));
  const server = http.createServer((req, res) => {
    const url = new URL(req.url, 'http://x').pathname;
    const send = (type, body, policy) => {
      res.writeHead(200, { 'content-type': type, 'cache-control': 'no-store', 'content-security-policy': policy, 'x-content-type-options': 'nosniff' });
      res.end(body);
    };
    if (pages[url]) return send('text/html; charset=utf-8', pages[url][2], csp(pages[url][5] || "'self'"));
    if (url === '/t.css') return send('text/css', CSS, OTHER_CSP);
    if (url === '/t.js') return send('text/javascript', JS, OTHER_CSP);
    if (url === '/lens-x.svg') return send('image/svg+xml', fs.readFileSync(path.join(__dirname, 'lens-x.svg')), OTHER_CSP);
    if (url === '/filters.svg') return send('image/svg+xml', '<svg xmlns="http://www.w3.org/2000/svg"><filter id="f" x="0" y="0" width="1" height="1"><feFlood flood-color="#800000"/></filter></svg>', OTHER_CSP);
    res.writeHead(404).end();
    return undefined;
  });
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  const origin = `http://127.0.0.1:${server.address().port}`;
  const browser = await chromium.launch();
  const reader = await (await browser.newContext()).newPage(); // no policy: decodes screenshots
  let failed = 0;
  for (const [id, what, , draws, violation] of CHECKS) {
    const tab = await (await browser.newContext({ viewport: { width: 400, height: 300 } })).newPage();
    const errors = [];
    tab.on('pageerror', (error) => errors.push(error.name));
    await tab.goto(`${origin}/c${id}.html`, { waitUntil: 'load' });
    await tab.waitForTimeout(300);
    const png = await tab.screenshot({ clip: { x: 119, y: 69, width: 1, height: 1 } });
    const rgb = await reader.evaluate(async (src) => {
      const img = new Image();
      await new Promise((resolve) => { img.onload = resolve; img.src = src; });
      const canvas = new OffscreenCanvas(1, 1);
      const ctx = canvas.getContext('2d');
      ctx.drawImage(img, 0, 0);
      return [...ctx.getImageData(0, 0, 1, 1).data.slice(0, 3)];
    }, 'data:image/png;base64,' + png.toString('base64'));
    const drew = rgb[0] > 120 && rgb[0] < 136 && rgb[1] < 8 && rgb[2] < 8;
    const violations = [...new Set(await tab.evaluate(() => window.__v || []))];
    const supports = await tab.evaluate(() => document.documentElement.dataset.supports);
    const ok = drew === draws && (violation ? violations.some((v) => v.startsWith(violation)) : violations.length === 0);
    if (!ok) failed++;
    console.log(`${ok ? 'PASS' : 'FAIL'} ${id.padEnd(3)} draws=${drew ? 'yes' : 'no '} rgb=${rgb.join(',')} violations=[${violations.join('; ')}]${errors.length ? ' errors=[' + errors.join(';') + ']' : ''} | ${what}`);
    if (id === '1') console.log(`INFO  - CSS.supports('backdrop-filter', 'url(#f)') = ${supports}`);
    await tab.context().close();
  }
  await browser.close();
  server.close();
  process.exit(failed ? 1 : 0);
})();
