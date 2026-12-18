// Mock upstream for the browser tests: the health targets the test-hook
// build checks instead of the real apps (QDASH_TEST_CHECKS). Loopback only,
// synthetic answers, no recorded data.
//
//   GET /up    200 at once          -> "up"
//   GET /slow  200 after SLOW_MS    -> "slow" (fixture slow_ms is 600)
//   GET /down  503                  -> "down"
// An app set to `never` stays "unknown".

import http from "node:http";

export const SLOW_MS = 900;

export function startUpstream() {
  const server = http.createServer((req, res) => {
    const reply = (status, body) => {
      res.writeHead(status, { "content-type": "text/plain", "cache-control": "no-store" });
      res.end(body);
    };
    switch (new URL(req.url, "http://x").pathname) {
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
      resolve({ origin: `http://127.0.0.1:${port}`, close: () => new Promise((r) => server.close(r)) });
    });
  });
}
