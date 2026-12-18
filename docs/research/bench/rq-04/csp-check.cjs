#!/usr/bin/env node
// RQ-06 check: serves the RQ-04 sky prototypes under the proposed qdash security
// headers and verifies in headless Chromium what the policy allows and blocks.
//
//   node csp-check.cjs            run all checks, print PASS/FAIL lines, exit 1 on a failure
//   node csp-check.cjs --print    print the production header values and exit
//
// Three local origins stand in for the real ones (which the test machine cannot reach):
//   A  the qdash page
//   B  an allowed third party (in production: www.windy.com, feeds.qhome.cloud, r2.qhome.cloud)
//   C  any other origin; B embeds a frame from C like the ticker page embeds TradingView
// What is verified is the browser's enforcement of the policy text, not the behaviour
// of the real Windy and TradingView pages.

'use strict';
const crypto = require('crypto');
const fs = require('fs');
const http = require('http');
const path = require('path');

// ---------------------------------------------------------------- the policy
// One function builds the header for the test and for production, so the value in
// docs/research/RQ-06.md is the value that was tested (with other host names).
function csp({ script, style, img, frame, form, trustedTypes, legacyReportsOnly }) {
  return [
    "default-src 'none'",
    `script-src 'self' ${script}`.trim(),
    `style-src 'self' ${style}`.trim(),
    `img-src 'self' ${img}`,
    "font-src 'self'",
    "connect-src 'self'",
    `frame-src ${frame}`,
    "worker-src 'self'",
    "manifest-src 'self'",
    `form-action 'self' ${form}`,
    "base-uri 'none'",
    "frame-ancestors 'none'",
    ...(trustedTypes ? ["require-trusted-types-for 'script'", 'trusted-types qdash-sw'] : []),
    'report-uri /api/csp-report',
    // Browsers that know report-to ignore report-uri. Chromium only delivers Reporting API
    // reports for https origins, so the local test also runs once with report-uri alone.
    ...(legacyReportsOnly ? [] : ['report-to csp']),
  ].join('; ');
}

const PERMISSIONS_POLICY = [
  'accelerometer', 'autoplay', 'camera', 'display-capture', 'encrypted-media',
  'geolocation', 'gyroscope', 'hid', 'idle-detection', 'magnetometer', 'microphone', 'midi',
  'payment', 'publickey-credentials-get', 'screen-wake-lock', 'serial', 'usb', 'xr-spatial-tracking',
].map((feature) => `${feature}=()`).join(', ');

function headers(policy) {
  return {
    'Content-Security-Policy': policy,
    'Reporting-Endpoints': 'csp="/api/csp-report"',
    'X-Content-Type-Options': 'nosniff',
    'Referrer-Policy': 'strict-origin-when-cross-origin',
    'X-Frame-Options': 'DENY',
    'Cross-Origin-Opener-Policy': 'same-origin',
    'Cross-Origin-Resource-Policy': 'same-site',
    'Permissions-Policy': PERMISSIONS_POLICY,
  };
}

// Policy of the service worker script itself: a worker takes its CSP from its own response.
const SW_CSP = "default-src 'none'; connect-src 'self'; frame-ancestors 'none'";
// Policy of everything that is not a page (JSON, assets).
const API_CSP = "default-src 'none'; frame-ancestors 'none'";

const PRODUCTION = {
  img: 'https://qhome.cloud https://r2.qhome.cloud',
  frame: 'https://www.windy.com https://feeds.qhome.cloud',
  form: 'https://www.google.com',
};

const sha256 = (text) => `'sha256-${crypto.createHash('sha256').update(text, 'utf8').digest('base64')}'`;

if (process.argv.includes('--print')) {
  const show = (title, value) => console.log(`${title}:\n${value}\n`);
  show('Content-Security-Policy (hashes; <...> are computed at build time)', csp({ ...PRODUCTION, script: "'sha256-<theme bootstrap>'", style: '', trustedTypes: true }));
  show('Content-Security-Policy (per-request nonce variant)', csp({ ...PRODUCTION, script: "'nonce-<16 random bytes, base64>'", style: "'nonce-<same>'", trustedTypes: true }));
  for (const [name, value] of Object.entries(headers(''))) if (value) show(name, value);
  show('Content-Security-Policy for /sw.js', SW_CSP);
  show('Content-Security-Policy for /api/* and assets', API_CSP);
  process.exit(0);
}

// ---------------------------------------------------------------- test pages
const PROTOTYPES = ['css', 'svg', 'canvas'];
const proto = (name) => fs.readFileSync(path.join(__dirname, `sky-${name}.html`), 'utf8');

// Inline blocks of a prototype, exactly as the browser hashes them.
function inlineBlocks(html) {
  const scripts = [...html.matchAll(/<script nonce="__NONCE__">([\s\S]*?)<\/script>/g)].map((m) => m[1]);
  const styles = [...html.matchAll(/<style nonce="__NONCE__">([\s\S]*?)<\/style>/g)].map((m) => m[1]);
  return { scripts, styles };
}

// Markup that a strict policy must stop, plus things it must not stop.
const PROBE_MARKUP = (B, C) => `
<script>window.__inlineRan = true;</script>
<script nonce="wrong-nonce">window.__wrongNonceRan = true;</script>
<style>#probe-style-block{color:rgb(1, 2, 3)}</style>
<p id="probe-style-block">style block</p>
<p id="probe-style-attr" style="color:rgb(4, 5, 6)">style attribute</p>
<button id="probe-handler" onclick="window.__handlerRan = true">handler</button>
<script type="application/json" id="probe-data">{"usd":25480,"ok":true}</script>
<svg width="20" height="20"><rect id="probe-svg" width="20" height="20" fill="#010203"/></svg>
<img id="img-allowed" src="${B}/pixel.svg" alt=""><img id="img-blocked" src="${C}/pixel.svg" alt="">
<iframe id="f-full" src="${B}/frame.html?id=f-full" sandbox="allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox" title="t"></iframe>
<iframe id="f-scripts" src="${B}/frame.html?id=f-scripts" sandbox="allow-scripts" title="t"></iframe>
<iframe id="f-none" src="${B}/frame.html?id=f-none" sandbox="" title="t"></iframe>
<iframe id="f-blocked" src="${C}/frame.html?id=f-blocked" sandbox="allow-scripts allow-same-origin" title="t"></iframe>
<iframe name="sink" id="sink" title="t"></iframe>
<form id="form-allowed" action="${B}/api/ok" target="sink"></form>
<form id="form-blocked" action="${C}/api/ok" target="sink"></form>
<script src="/probe.js" defer></script>`;

// Runs as a same-origin external script, like product code would.
const PROBE_JS = (B, C) => `
window.__frames = {};
addEventListener('message', (e) => { if (e.data && e.data.id) window.__frames[e.data.id] = e.data; });
const attempt = (fn) => { try { return fn(); } catch (error) { return 'threw ' + error.name; } };
const settled = (promise) => promise.then(() => 'ok', (error) => 'rejected ' + error.name);
window.__probe = (async () => {
  const out = {};
  const el = document.getElementById('probe-style-attr');
  out.styleAttrApplied = getComputedStyle(el).color === 'rgb(4, 5, 6)';
  out.styleBlockApplied = getComputedStyle(document.getElementById('probe-style-block')).color === 'rgb(1, 2, 3)';
  out.svgAttrApplied = getComputedStyle(document.getElementById('probe-svg')).fill === 'rgb(1, 2, 3)';
  el.style.setProperty('color', 'rgb(7, 8, 9)');                      // CSSOM: allowed
  out.cssomApplied = getComputedStyle(el).color === 'rgb(7, 8, 9)';
  el.setAttribute('style', 'color:rgb(10, 11, 12)');                  // attribute: blocked
  out.setAttributeStyleApplied = getComputedStyle(el).color === 'rgb(10, 11, 12)';
  document.getElementById('probe-handler').click();
  out.jsonIsland = attempt(() => JSON.parse(document.getElementById('probe-data').textContent).usd);
  out.eval = attempt(() => (0, eval)('1 + 1'));
  out.newFunction = attempt(() => new Function('return 2')());
  out.animate = await settled(el.animate([{ opacity: 0 }, { opacity: 1 }], 50).finished);
  out.viewTransition = document.startViewTransition
    ? await settled(document.startViewTransition(() => { document.documentElement.dataset.theme = 'dark'; }).finished)
    : 'unsupported';
  out.fetchSelf = await settled(fetch('/api/ok'));
  out.fetchOther = await settled(fetch('${B}/api/ok'));
  out.dynamicImport = await settled(import('/module.js'));
  document.getElementById('form-allowed').submit();
  document.getElementById('form-blocked').submit();
  await new Promise((resolve) => setTimeout(resolve, 1200));          // frames, images, reports
  out.imgAllowed = document.getElementById('img-allowed').naturalWidth > 0;
  out.imgBlocked = document.getElementById('img-blocked').naturalWidth > 0;
  out.inlineRan = !!window.__inlineRan;
  out.wrongNonceRan = !!window.__wrongNonceRan;
  out.handlerRan = !!window.__handlerRan;
  out.bootstrapRan = !!document.documentElement.dataset.sky;
  out.frames = window.__frames;
  out.violations = window.__violations;
  return out;
})();`;

// Page inside a third-party frame: reports what its sandbox lets it do.
const FRAME_HTML = (C) => `<!doctype html><meta charset="utf-8"><title>frame</title><body><script>
const id = new URLSearchParams(location.search).get('id');
const attempt = (fn) => { try { return fn(); } catch (error) { return 'threw ' + error.name; } };
const report = { id, origin: self.origin,
  storage: attempt(() => { localStorage.setItem('k', '1'); return 'ok'; }),
  topNavigation: attempt(() => { top.location.href = 'about:blank'; return 'navigated'; }) };
if (id === 'f-full') {
  // Like the ticker page embedding a TradingView frame: an origin the parent's frame-src does not list.
  addEventListener('message', (e) => { if (e.data && e.data.id === 'nested') { report.nested = e.data; parent.postMessage(report, '*'); } });
  const nested = document.createElement('iframe');
  nested.src = '${C}/frame.html?id=nested';
  document.body.append(nested);
} else {
  parent.postMessage(report, '*');
}
</script>`;

const TT_HTML = `<!doctype html><html lang="vi"><meta charset="utf-8"><title>trusted types</title>
<body><div id="box"></div><template id="tpl"><b>ok</b></template><script src="/tt-probe.js" defer></script></body></html>`;

const TT_JS = (B) => `
const attempt = (fn) => { try { return fn(); } catch (error) { return 'threw ' + error.name; } };
const settled = (promise) => promise.then(() => 'ok', (error) => 'rejected ' + error.name);
window.__probe = (async () => {
  const out = {};
  const box = document.getElementById('box');
  out.innerHTML = attempt(() => { box.innerHTML = '<i>x</i>'; return 'assigned'; });
  out.insertAdjacentHTML = attempt(() => { box.insertAdjacentHTML('beforeend', '<i>x</i>'); return 'assigned'; });
  out.domParser = attempt(() => { new DOMParser().parseFromString('<p>x</p>', 'text/html'); return 'parsed'; });
  out.textContent = attempt(() => { box.textContent = '<i>x</i>'; return 'assigned'; });
  out.templateClone = attempt(() => { box.append(document.getElementById('tpl').content.cloneNode(true)); return box.querySelector('b') ? 'cloned' : 'missing'; });
  out.timeoutString = attempt(() => { setTimeout('window.__timeoutRan = true', 0); return 'scheduled'; });
  out.dynamicImport = await settled(import('/module.js'));
  out.swRegisterString = await settled(Promise.resolve().then(() => navigator.serviceWorker.register('/sw.js')));
  out.otherPolicy = attempt(() => { trustedTypes.createPolicy('other', {}); return 'created'; });
  const policy = trustedTypes.createPolicy('qdash-sw', { createScriptURL: (url) => { if (url === '/sw.js') return url; throw new TypeError('not the service worker'); } });
  out.swRegisterPolicy = await settled(navigator.serviceWorker.register(policy.createScriptURL('/sw.js')));
  const registration = await navigator.serviceWorker.ready;
  out.swFetch = await new Promise((resolve) => {
    navigator.serviceWorker.addEventListener('message', (e) => resolve(e.data));
    registration.active.postMessage({ other: '${B}/api/ok' });
    setTimeout(() => resolve('no answer'), 3000);
  });
  await new Promise((resolve) => setTimeout(resolve, 100));
  out.timeoutRan = !!window.__timeoutRan;
  return out;
})();`;

// Two same-origin pages for a cross-document view transition (the language switch).
const VT_HTML = (n) => `<!doctype html><html lang="vi"><meta charset="utf-8"><title>vt ${n}</title>
<link rel="stylesheet" href="/vt.css"><script src="/vt.js"></script>
<body><h1>page ${n}</h1><a id="go" href="/vt?n=${n + 1}">next</a></body></html>`;
const VT_CSS = '@view-transition{navigation:auto}h1{view-transition-name:title}';
const VT_JS = "addEventListener('pagereveal', (e) => { window.__revealWithTransition = !!e.viewTransition; });";

const SW_JS = `
const settled = (promise) => promise.then(() => 'ok', (error) => 'rejected ' + error.name);
self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', (event) => event.waitUntil(self.clients.claim()));
self.addEventListener('message', async (event) => {
  event.source.postMessage({ self: await settled(fetch('/api/ok')), other: await settled(fetch(event.data.other)) });
});`;

// ---------------------------------------------------------------- servers
function listen(handler) {
  const server = http.createServer(handler);
  return new Promise((resolve) => server.listen(0, '127.0.0.1', () => resolve(server)));
}
const originOf = (server) => `http://127.0.0.1:${server.address().port}`;

// Injected by the test driver before any page script, so violations during parsing are seen.
const WATCH_VIOLATIONS = () => {
  if (window.top !== window) return;
  window.__violations = [];
  document.addEventListener('securitypolicyviolation', (e) => window.__violations.push(e.effectiveDirective + ' ' + e.blockedURI));
};

async function main() {
  const { chromium } = require('playwright');
  const reports = [];
  const nonces = [];
  let A, B, C;

  const thirdParty = (req, res) => {
    const url = new URL(req.url, 'http://x');
    if (url.pathname === '/frame.html') res.writeHead(200, { 'content-type': 'text/html' }).end(FRAME_HTML(originOf(C)));
    else if (url.pathname === '/embed') res.writeHead(200, { 'content-type': 'text/html' }).end(`<!doctype html><title>embedder</title><iframe src="${url.searchParams.get('u')}"></iframe>`);
    else if (url.pathname === '/pixel.svg') res.writeHead(200, { 'content-type': 'image/svg+xml' }).end('<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"/>');
    else if (url.pathname === '/api/ok') res.writeHead(200, { 'content-type': 'application/json', 'access-control-allow-origin': '*' }).end('{}');
    else res.writeHead(404).end();
  };
  B = await listen(thirdParty);
  C = await listen(thirdParty);

  A = await listen((req, res) => {
    const url = new URL(req.url, 'http://x');
    const b = originOf(B);
    const c = originOf(C);
    const send = (type, body, extra = { 'Content-Security-Policy': API_CSP }) =>
      res.writeHead(200, { 'content-type': type, 'cache-control': 'no-store', 'X-Content-Type-Options': 'nosniff', ...extra }).end(body);
    const page = (body, policy) => send('text/html; charset=utf-8', body, headers(policy));
    const test = { img: b, frame: b, form: b };
    const name = PROTOTYPES.includes(url.searchParams.get('p')) ? url.searchParams.get('p') : 'canvas';

    if (url.pathname === '/nonce' || url.pathname === '/probes') {
      const nonce = crypto.randomBytes(16).toString('base64');
      nonces.push(nonce);
      let html = proto(name).replaceAll('__NONCE__', nonce);
      if (url.pathname === '/probes') html = html.replace('</body>', PROBE_MARKUP(b, c) + '</body>');
      page(html, csp({ ...test, script: `'nonce-${nonce}'`, style: `'nonce-${nonce}'`, legacyReportsOnly: url.searchParams.has('legacy') }));
    } else if (url.pathname === '/hash') {
      const source = proto(name);
      const { scripts, styles } = inlineBlocks(source);
      page(source.replaceAll(' nonce="__NONCE__"', ''), csp({ ...test, script: scripts.map(sha256).join(' '), style: styles.map(sha256).join(' ') }));
    } else if (url.pathname === '/tt') {
      page(TT_HTML, csp({ ...test, script: '', style: '', trustedTypes: true }));
    } else if (url.pathname === '/vt') {
      page(VT_HTML(+url.searchParams.get('n') || 1), csp({ ...test, script: '', style: '' }));
    } else if (url.pathname === '/vt.css') send('text/css', VT_CSS);
    else if (url.pathname === '/vt.js') send('text/javascript', VT_JS);
    else if (url.pathname === '/shared.css') send('text/css', fs.readFileSync(path.join(__dirname, 'shared.css')));
    else if (url.pathname === '/shared.js') send('text/javascript', fs.readFileSync(path.join(__dirname, 'shared.js')));
    else if (url.pathname === '/probe.js') send('text/javascript', PROBE_JS(b, c));
    else if (url.pathname === '/tt-probe.js') send('text/javascript', TT_JS(b));
    else if (url.pathname === '/module.js') send('text/javascript', 'export const ok = true;');
    else if (url.pathname === '/sw.js') send('text/javascript', SW_JS, { 'Content-Security-Policy': SW_CSP });
    else if (url.pathname === '/api/ok') send('application/json', '{}');
    else if (url.pathname === '/api/csp-report' && req.method === 'POST') {
      let body = '';
      req.on('data', (chunk) => { body += chunk; });
      req.on('end', () => { reports.push({ type: req.headers['content-type'], body }); res.writeHead(204).end(); });
    } else res.writeHead(404).end();
  });

  const a = originOf(A);
  const b = originOf(B);
  const c = originOf(C);
  let failed = 0;
  const check = (label, ok, detail = '') => {
    if (!ok) failed++;
    console.log(`${ok ? 'PASS' : 'FAIL'}  ${label}${detail ? '  [' + detail + ']' : ''}`);
  };

  const browser = await chromium.launch();
  console.log(`Chromium ${browser.version()}; A=${a} (page), B=${b} (allowed third party), C=${c} (other)\n`);

  // 1. The three prototypes, clean, under nonce and hash policies: nothing is blocked.
  for (const mode of ['nonce', 'hash']) {
    for (const name of PROTOTYPES) {
      const context = await browser.newContext();
      const page = await context.newPage();
      const messages = [];
      page.on('console', (m) => { if (m.type() !== 'log') messages.push(m.text()); });
      await page.addInitScript(WATCH_VIOLATIONS);
      const response = await page.goto(`${a}/${mode}?p=${name}&slot=night&theme=dark&star=1`);
      await page.waitForTimeout(300);
      const state = await page.evaluate(async () => {
        await window.__sky.fireStar();
        const canvas = document.querySelector('canvas');
        return {
          violations: window.__violations,
          sky: document.documentElement.dataset.sky,
          background: getComputedStyle(document.documentElement).backgroundColor,
          canvasDrawn: canvas ? canvas.getContext('2d').getImageData(5, 5, 1, 1).data[2] > 0 : null,
        };
      });
      check(`${mode} policy, sky-${name}: bootstrap script ran, styles applied, star animated, 0 violations`,
        state.sky === 'night' && state.background === 'rgb(11, 16, 32)' && state.violations.length === 0 && messages.length === 0 && state.canvasDrawn !== false,
        [...state.violations, ...messages].join(' | '));
      if (mode === 'nonce' && name === 'css') {
        const sent = response.headers()['content-security-policy'];
        check('header carries default-src none and no unsafe-inline / unsafe-eval', sent.startsWith("default-src 'none'") && !/unsafe/.test(sent));
      }
      await context.close();
    }
  }
  check('every response got a different nonce', new Set(nonces).size === nonces.length && nonces.length >= 3, `${nonces.length} responses`);

  // 2. Things the policy must block or must leave alone.
  {
    const context = await browser.newContext();
    const page = await context.newPage();
    const messages = [];
    page.on('console', (m) => messages.push(m.text()));
    await page.addInitScript(WATCH_VIOLATIONS);
    await page.goto(`${a}/probes?p=canvas&slot=noon`);
    const r = await page.evaluate(() => window.__probe);
    const has = (text) => r.violations.some((v) => v.includes(text));
    check('nonced inline script runs', r.bootstrapRan);
    check('inline script without nonce is blocked', !r.inlineRan && has('script-src-elem inline'));
    check('inline script with a wrong nonce is blocked', !r.wrongNonceRan);
    check('inline event handler attribute is blocked', !r.handlerRan && has('script-src-attr inline'));
    check('<style> without nonce is blocked', !r.styleBlockApplied && has('style-src-elem inline'));
    check('style="" attribute in markup is blocked', !r.styleAttrApplied && has('style-src-attr inline'));
    check('setAttribute("style") from script is blocked', !r.setAttributeStyleApplied);
    check('CSSOM element.style.setProperty() is allowed', r.cssomApplied);
    check('SVG presentation attributes (fill=...) are allowed', r.svgAttrApplied);
    check('JSON data island without nonce is readable and not a violation', r.jsonIsland === 25480);
    check('eval and new Function are blocked', r.eval === 'threw EvalError' && r.newFunction === 'threw EvalError', `${r.eval}, ${r.newFunction}`);
    check('Web Animations API works', r.animate === 'ok', r.animate);
    check('document.startViewTransition works', r.viewTransition === 'ok', r.viewTransition);
    check('dynamic import() of a same-origin module works', r.dynamicImport === 'ok', r.dynamicImport);
    check('fetch to own origin allowed, to another origin blocked (connect-src)', r.fetchSelf === 'ok' && r.fetchOther !== 'ok' && has('connect-src ' + b), `${r.fetchSelf}, ${r.fetchOther}`);
    check('image from allowed origin loads, from another origin is blocked (img-src)', r.imgAllowed && !r.imgBlocked && has('img-src ' + c));
    check('frame from an origin outside frame-src is blocked', !r.frames['f-blocked'] && has('frame-src ' + c));
    const full = r.frames['f-full'] || {};
    check('sandbox "allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox": scripts run with the real origin and storage',
      full.origin === b && full.storage === 'ok', JSON.stringify(full).slice(0, 200));
    check('... and the frame cannot navigate the top page', /^threw/.test(full.topNavigation || ''), full.topNavigation);
    check('... and it may embed a frame from an origin our frame-src does not list (CSP does not cascade); the sandbox does',
      !!full.nested && full.nested.origin === c && /^threw/.test(full.nested.topNavigation), JSON.stringify(full.nested || null));
    const scripts = r.frames['f-scripts'] || {};
    check('sandbox "allow-scripts" only: opaque origin, no storage', scripts.origin === 'null' && /^threw/.test(scripts.storage), JSON.stringify(scripts));
    check('sandbox "" (empty): frame scripts do not run', !r.frames['f-none']);
    check('form to an origin outside form-action is blocked, allowed origin passes', has('form-action ' + c) && !has('form-action ' + b));
    const policyNoise = messages.filter((m) => /Permissions-Policy|Unrecognized feature|Reporting-Endpoints/i.test(m));
    check('Permissions-Policy and Reporting-Endpoints headers parse without console warnings', policyNoise.length === 0, policyNoise.join(' | ').slice(0, 300));
    await page.waitForTimeout(1500);
    const count = (type) => reports.filter((x) => (x.type || '').includes(type)).length;
    console.log(`INFO  with report-to + report-uri over http: ${count('reports+json')} application/reports+json, ${count('csp-report')} application/csp-report`);
    await page.goto(`${a}/probes?p=canvas&slot=noon&legacy`);
    await page.evaluate(() => window.__probe);
    check('with report-uri alone, reports reach /api/csp-report as application/csp-report', count('csp-report') > 0, `${count('csp-report')} reports`);
    await context.close();
  }

  // 3. Cross-document view transition between two pages, and framing of our page by others.
  {
    const context = await browser.newContext();
    const page = await context.newPage();
    await page.addInitScript(WATCH_VIOLATIONS);
    await page.goto(`${a}/vt?n=1`);
    await page.click('#go');
    await page.waitForURL(/n=2/);
    await page.waitForTimeout(600);
    const r = await page.evaluate(() => ({ transition: window.__revealWithTransition, violations: window.__violations }));
    check('cross-document view transition (@view-transition in a same-origin stylesheet) runs, 0 violations', r.transition === true && r.violations.length === 0, JSON.stringify(r));
    await page.goto(`${b}/embed?u=${encodeURIComponent(a + '/nonce')}`);
    await page.waitForTimeout(500);
    const framed = page.frames().find((frame) => frame !== page.mainFrame());
    check('another origin cannot frame our page (frame-ancestors none + X-Frame-Options DENY)', !framed || !framed.url().startsWith(a), framed && framed.url());
    await context.close();
  }

  // 4. Trusted Types and the service worker.
  {
    const context = await browser.newContext();
    const page = await context.newPage();
    await page.goto(`${a}/tt`);
    const r = await page.evaluate(() => window.__probe);
    check('Trusted Types: innerHTML, insertAdjacentHTML and DOMParser with strings throw',
      r.innerHTML === 'threw TypeError' && r.insertAdjacentHTML === 'threw TypeError' && r.domParser === 'threw TypeError', `${r.innerHTML}, ${r.insertAdjacentHTML}, ${r.domParser}`);
    check('Trusted Types: textContent and <template> cloning still work', r.textContent === 'assigned' && r.templateClone === 'cloned', `${r.textContent}, ${r.templateClone}`);
    check('Trusted Types: setTimeout(string) does not run', !r.timeoutRan, r.timeoutString);
    check('Trusted Types: dynamic import() is not affected', r.dynamicImport === 'ok', r.dynamicImport);
    check('Trusted Types: serviceWorker.register("/sw.js") with a plain string is rejected', r.swRegisterString !== 'ok', r.swRegisterString);
    check('Trusted Types: a policy name outside "trusted-types qdash-sw" cannot be created', r.otherPolicy === 'threw TypeError', r.otherPolicy);
    check('Trusted Types: register through the qdash-sw policy works (worker-src self)', r.swRegisterPolicy === 'ok', r.swRegisterPolicy);
    check("service worker under its own CSP: fetch to own origin ok, to another origin blocked", r.swFetch && r.swFetch.self === 'ok' && r.swFetch.other !== 'ok', JSON.stringify(r.swFetch));
    await context.close();
  }

  await browser.close();
  for (const server of [A, B, C]) server.close();
  console.log(`\n${failed ? failed + ' check(s) FAILED' : 'all checks passed'}`);
  process.exit(failed ? 1 : 0);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
