// A page that arrives the way it does over a real line: a proxy in front of
// the test server hands the document on in parts, a pause between them, and
// answers everything else a little late. A page from loopback arrives whole,
// so what happens while the document still grows (the browser putting the
// scroll back after a reload) never shows there.

import http from "node:http";

import { baseUrl } from "./page.mjs";

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
// hop-by-hop, or no longer true of the body sent on
const DROP = new Set(["connection", "content-encoding", "content-length", "transfer-encoding"]);

/** Starts the proxy; `{ base, stop }`. The server's own headers (CSP) stay. */
export async function slowFront({ parts = 10, gapMs = 30 } = {}) {
  const origin = baseUrl();
  const server = http.createServer(async (req, res) => {
    try {
      const headers = { ...req.headers, "accept-encoding": "identity" };
      delete headers.host;
      delete headers.connection;
      const up = await fetch(new URL(req.url, origin), { method: req.method, headers, redirect: "manual" });
      const body = Buffer.from(await up.arrayBuffer());
      const own = {};
      up.headers.forEach((v, k) => {
        if (!DROP.has(k)) own[k] = v;
      });
      res.writeHead(up.status, own);
      if (!(up.headers.get("content-type") || "").includes("text/html")) {
        await sleep(40);
        res.end(body);
        return;
      }
      const size = Math.ceil(body.length / parts);
      for (let at = 0; at < body.length; at += size) {
        res.write(body.subarray(at, at + size));
        await sleep(gapMs);
      }
      res.end();
    } catch {
      res.destroy();
    }
  });
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  return {
    base: `http://127.0.0.1:${server.address().port}`,
    stop: () =>
      new Promise((resolve) => {
        server.close(resolve);
        server.closeAllConnections();
      }),
  };
}
