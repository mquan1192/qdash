// Shared helpers for capture.mjs and contrast-render.mjs (not a CLI).
// Provides: Playwright loader, tiny static server, timeouts, step runner, demo.* caller.

import { createRequire } from 'node:module';
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

export const TOOLS_DIR = path.dirname(fileURLToPath(import.meta.url));
export const DEFAULT_ROOT = path.resolve(TOOLS_DIR, '..'); // docs/mockups

// `import 'playwright'` does not resolve from here (global install), `require` does.
export function loadPlaywright() {
  const require = createRequire(import.meta.url);
  try {
    return require('playwright');
  } catch (e) {
    throw new Error('Cannot load playwright via require(): ' + e.message);
  }
}

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

export function withTimeout(promise, ms, label) {
  let timer;
  const to = new Promise((_, rej) => {
    timer = setTimeout(() => rej(new Error(`timeout after ${ms} ms: ${label}`)), ms);
  });
  return Promise.race([promise, to]).finally(() => clearTimeout(timer));
}

export function have(cmd) {
  return spawnSync('which', [cmd], { encoding: 'utf8' }).status === 0;
}

export function run(cmd, args, opts = {}) {
  const r = spawnSync(cmd, args, { encoding: 'utf8', maxBuffer: 256 * 1024 * 1024, ...opts });
  return { ok: r.status === 0, status: r.status, stdout: r.stdout, stderr: r.stderr };
}

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.webp': 'image/webp',
  '.avif': 'image/avif',
  '.gif': 'image/gif',
  '.ico': 'image/x-icon',
  '.woff2': 'font/woff2',
  '.woff': 'font/woff',
  '.txt': 'text/plain; charset=utf-8',
  '.webmanifest': 'application/manifest+json',
};
const COMPRESSIBLE = new Set(['.html', '.css', '.js', '.mjs', '.json', '.svg', '.txt', '.webmanifest']);

// Static server for `root`. Text assets are served brotli/gzip compressed (like the product
// server will), so "transferred" bytes measured in the browser are comparable to 06-BUDGETS.
// /favicon.ico answers 204 when the file does not exist, to keep console error counts honest.
export function startServer(root) {
  const cache = new Map();
  const server = http.createServer((req, res) => {
    try {
      const url = new URL(req.url, 'http://x');
      let rel = decodeURIComponent(url.pathname);
      const abs = path.resolve(root, '.' + rel);
      if (abs !== root && !abs.startsWith(root + path.sep)) {
        res.writeHead(403).end('forbidden');
        return;
      }
      let file = abs;
      let st = fs.existsSync(file) ? fs.statSync(file) : null;
      if (st && st.isDirectory()) {
        if (!rel.endsWith('/')) {
          res.writeHead(301, { Location: rel + '/' + url.search }).end();
          return;
        }
        file = path.join(file, 'index.html');
        st = fs.existsSync(file) ? fs.statSync(file) : null;
      }
      if (!st) {
        if (rel === '/favicon.ico') {
          res.writeHead(204).end();
          return;
        }
        res.writeHead(404, { 'Content-Type': 'text/plain' }).end('not found: ' + rel);
        return;
      }
      const ext = path.extname(file).toLowerCase();
      const headers = {
        'Content-Type': MIME[ext] || 'application/octet-stream',
        'Cache-Control': 'no-store',
      };
      let body = fs.readFileSync(file);
      if (COMPRESSIBLE.has(ext)) {
        const ae = String(req.headers['accept-encoding'] || '');
        const enc = /\bbr\b/.test(ae) ? 'br' : /\bgzip\b/.test(ae) ? 'gzip' : null;
        if (enc) {
          const key = `${file}|${st.mtimeMs}|${enc}`;
          if (!cache.has(key)) {
            cache.set(
              key,
              enc === 'br'
                ? zlib.brotliCompressSync(body, { params: { [zlib.constants.BROTLI_PARAM_QUALITY]: 6 } })
                : zlib.gzipSync(body, { level: 6 }),
            );
          }
          body = cache.get(key);
          headers['Content-Encoding'] = enc;
          headers['Vary'] = 'Accept-Encoding';
        }
      }
      headers['Content-Length'] = body.length;
      res.writeHead(200, headers);
      res.end(req.method === 'HEAD' ? undefined : body);
    } catch (e) {
      res.writeHead(500).end(String(e));
    }
  });
  return new Promise((resolve) => {
    server.listen(0, '127.0.0.1', () => {
      const port = server.address().port;
      resolve({
        port,
        base: `http://127.0.0.1:${port}`,
        close: () => new Promise((r) => server.close(() => r())),
      });
    });
  });
}

export function pageUrl(base, dir, file, params = {}) {
  const q = new URLSearchParams();
  for (const [k, v] of Object.entries(params)) if (v !== undefined && v !== null) q.set(k, String(v));
  const s = q.toString();
  return `${base}/${dir}/${file}${s ? '?' + s : ''}`;
}

// Wait for web fonts, then an extra delay so late layout / transitions finish.
export async function settle(page, extraMs = 300) {
  await withTimeout(page.evaluate(() => document.fonts.ready.then(() => true)), 10000, 'document.fonts.ready');
  await page.waitForTimeout(extraMs);
}

// Calls window.demo[name](...args) with a hard 10 s timeout. Returns elapsed ms (in page).
export async function callDemo(page, name, args = [], timeoutMs = 10000) {
  const r = await withTimeout(
    page.evaluate(
      async ([name, args, timeoutMs]) => {
        const d = window.demo;
        if (!d || typeof d[name] !== 'function') return { missing: true };
        const t0 = performance.now();
        let timer;
        const to = new Promise((_, rej) => {
          timer = setTimeout(() => rej(new Error('demo call timed out')), timeoutMs);
        });
        try {
          await Promise.race([Promise.resolve(d[name](...args)), to]);
        } finally {
          clearTimeout(timer);
        }
        return { ms: performance.now() - t0 };
      },
      [name, args, timeoutMs],
    ),
    timeoutMs + 2000,
    `demo.${name}`,
  );
  if (r.missing) throw new Error(`window.demo.${name} is not defined`);
  return r.ms;
}

// Step runner: each step is isolated, logged and timed; failures are collected, never thrown.
export function makeRunner(prefix = '') {
  const failures = [];
  async function step(name, fn) {
    const t0 = Date.now();
    try {
      const r = await fn();
      console.log(`${prefix}[ ok ] ${name} (${((Date.now() - t0) / 1000).toFixed(1)}s)`);
      return r;
    } catch (e) {
      const msg = String(e && e.message ? e.message : e).split('\n')[0];
      console.log(`${prefix}[FAIL] ${name}: ${msg}`);
      failures.push({ step: name, error: msg });
      return undefined;
    }
  }
  return { step, failures };
}

export function ensureDir(d) {
  fs.mkdirSync(d, { recursive: true });
}

export function kb(bytes) {
  return (bytes / 1024).toFixed(0) + ' KB';
}
