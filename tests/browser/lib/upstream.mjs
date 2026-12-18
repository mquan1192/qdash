// Mock upstream for the browser tests: loopback only, synthetic answers, no
// recorded data.
//
// Health targets (QDASH_TEST_CHECKS):
//   GET /up    200 at once          -> "up"
//   GET /slow  200 after SLOW_MS    -> "slow" (fixture slow_ms is 600)
//   GET /down  503                  -> "down"
// An app set to `never` stays "unknown".
//
// Data sources (QDASH_TEST_SOURCES, R1-PLAN § 5):
//   GET /src/<source>/<file>  the synthetic file tests/fixtures/upstream/<source>/<file>
//   GET /hold/...             never answers (the source stays `pending`)
//   GET /fail/...             503 (a failed update: the seeded value ages)

import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { fileURLToPath } from "node:url";

export const SLOW_MS = 900;

const FIXTURES = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../fixtures/upstream");
const TYPES = { ".js": "text/javascript", ".json": "application/json", ".ics": "text/calendar", ".xml": "application/atom+xml" };

/** The fixture file of `/src/<source>/<file>`, or null (no `..`, no other folder). */
function fixture(pathname) {
  const m = /^\/src\/([a-z]+)\/([a-z0-9-]+\.(?:js|json|ics|xml))$/.exec(pathname);
  if (!m) return null;
  const file = path.join(FIXTURES, m[1], m[2]);
  return fs.existsSync(file) ? file : null;
}

export function startUpstream() {
  const held = new Set();
  const server = http.createServer((req, res) => {
    const reply = (status, body, type = "text/plain") => {
      res.writeHead(status, { "content-type": type, "cache-control": "no-store" });
      res.end(body);
    };
    const pathname = new URL(req.url, "http://x").pathname;
    if (pathname.startsWith("/hold/")) {
      held.add(res);
      res.on("close", () => held.delete(res));
      return;
    }
    if (pathname.startsWith("/fail/")) return reply(503, "unavailable\n");
    if (pathname.startsWith("/src/")) {
      const file = fixture(pathname);
      if (!file) return reply(404, "not found\n");
      return reply(200, fs.readFileSync(file), TYPES[path.extname(file)]);
    }
    switch (pathname) {
      case "/up":
        reply(200, "ok\n");
        break;
      case "/slow":
        setTimeout(() => reply(200, "ok, slowly\n"), SLOW_MS);
        break;
      case "/down":
        reply(503, "unavailable\n");
        break;
      default:
        reply(404, "not found\n");
    }
  });
  return new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const { port } = server.address();
      resolve({
        origin: `http://127.0.0.1:${port}`,
        close: () =>
          new Promise((r) => {
            for (const res of held) res.destroy();
            server.close(r);
          }),
      });
    });
  });
}
