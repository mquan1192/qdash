// Starts the mock upstream and the test-hook build of qdash on loopback ports
// for one Playwright run (globalSetup), and stops both (globalTeardown).
//
// QDASH_BIN      the binary (default: target/test-hooks/debug/qdash, built
//                by run.sh with --features test-hooks)
// QDASH_VITALS   "1": the binary is the release build (no test hooks); only
//                /healthz is awaited, the apps all read down and every
//                source fails (closed port; see configFor)
// QDASH_BASE_URL set here for the specs; when it is already set, nothing is
//                started and the specs use that server as it is.

import { spawn } from "node:child_process";
import fs from "node:fs";
import net from "node:net";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { startUpstream } from "./upstream.mjs";
import { NOW, STATES } from "./fixture.mjs";

const HERE = path.dirname(fileURLToPath(import.meta.url));
export const ROOT = path.resolve(HERE, "../../..");

function freePort() {
  return new Promise((resolve, reject) => {
    const s = net.createServer();
    s.once("error", reject);
    s.listen(0, "127.0.0.1", () => {
      const { port } = s.address();
      s.close(() => resolve(port));
    });
  });
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function waitFor(what, fn, limitMs) {
  const until = Date.now() + limitMs;
  let last;
  while (Date.now() < until) {
    try {
      if (await fn()) return;
    } catch (e) {
      last = e;
    }
    await sleep(200);
  }
  throw new Error(`timed out after ${limitMs} ms waiting for ${what}${last ? `: ${last.message}` : ""}`);
}

let stop = null;

/**
 * The config to serve. Functional runs: tests/fixtures/qdash.toml (the test
 * hooks keep every source and app check local) with the mascot turned on (off
 * by default since 1.8.0, kept for signed-in visitors). Timings: the release build
 * has no hooks, so a copy (vitalsConfig) with every `url` (sources and checks)
 * on a closed loopback port and an empty data directory: nothing leaves the
 * machine, and every run sees the same page (every source failing, every app
 * down).
 */
function configFor(vitals) {
  const fixture = "tests/fixtures/qdash.toml";
  if (vitals) return vitalsConfig(fixture);
  const file = path.join(fs.mkdtempSync(path.join(os.tmpdir(), "qdash-shared-")), "qdash.toml");
  fs.writeFileSync(file, `${fs.readFileSync(path.join(ROOT, fixture), "utf8")}\n[mascot]\nshow = true\n`);
  return file;
}

/** The addresses built into qdash, by source (qdash-config `Sources::upstreams`). */
const BUILT_IN = {
  weather: ["forecast", "air"],
  markets: ["usd", "gold", "fuel"],
  news: [
    "cafef", "vnexpress-thoi-su", "vnexpress-kinh-doanh", "thanhnien-home", "thanhnien-kinh-te",
    "thanhnien-thoi-su", "tuoitre-kinh-doanh", "tuoitre-thoi-su", "dantri-thoi-su",
    "dantri-kinh-doanh", "vnexpress-the-gioi", "dantri-the-gioi", "thanhnien-the-gioi",
    "tuoitre-the-gioi",
  ],
};

/**
 * A copy of `fixture` (relative to the repository) for the release build, as
 * above; `edit` changes its text first (the occasion and night rows of the
 * vitals spec move a date or the place). Returns the file's absolute path.
 */
export function vitalsConfig(fixture, edit = (text) => text) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "qdash-vitals-"));
  let text = edit(fs.readFileSync(path.join(ROOT, fixture), "utf8"))
    .replace(/^data_dir = .*$/m, `data_dir = ${JSON.stringify(path.join(dir, "data"))}`)
    .replace(/\burl = "https:\/\/[^"]*"/g, 'url = "https://127.0.0.1:9/"');
  // Sources with built-in addresses (qdash 1.4.0): without this the release
  // build asks the real publishers, and a page moves when they answer.
  for (const [id, names] of Object.entries(BUILT_IN)) {
    const urls = names.map((name) => `${name} = "https://127.0.0.1:9/"`).join(", ");
    const entry = new RegExp(`(^${id} = \\{ |^\\[sources\\.${id}\\]\\n)mode = "native"`, "m");
    if (!entry.test(text)) throw new Error(`${fixture}: no native source "${id}"`);
    text = text.replace(entry, (all, head) => (head.endsWith("\n") ? `${all}\nurls = { ${urls} }` : `${all}, urls = { ${urls} }`));
  }
  const file = path.join(dir, "qdash.toml");
  fs.writeFileSync(file, text);
  return file;
}

export default async function globalSetup() {
  if (process.env.QDASH_BASE_URL) return;
  const bin = path.resolve(ROOT, process.env.QDASH_BIN || "target/test-hooks/debug/qdash");
  if (!fs.existsSync(bin)) throw new Error(`${bin}: missing; run tests/browser/run.sh (it builds it)`);
  const upstream = await startUpstream();
  const port = await freePort();
  const target = (state) => (state === "unknown" ? "never" : `${upstream.origin}/${state}`);
  const checks = Object.entries(STATES)
    .map(([id, state]) => `${id}=${target(state)}`)
    .join(";");
  const logPath = path.join(ROOT, "target/browser/qdash.log");
  fs.mkdirSync(path.dirname(logPath), { recursive: true });
  const log = fs.openSync(logPath, "w");
  const child = spawn(bin, ["serve", "--config", configFor(process.env.QDASH_VITALS === "1")], {
    cwd: ROOT,
    env: {
      PATH: process.env.PATH,
      QDASH_LISTEN: `127.0.0.1:${port}`,
      QDASH_TEST_NOW: NOW,
      QDASH_TEST_CHECKS: checks,
      QDASH_TEST_SOURCES: "*=never",
    },
    stdio: ["ignore", log, log],
  });
  let exited = null;
  child.on("exit", (code, signal) => {
    exited = { code, signal };
  });
  const base = `http://127.0.0.1:${port}`;
  stop = async () => {
    if (!exited) {
      child.kill("SIGTERM");
      for (let i = 0; i < 50 && !exited; i++) await sleep(100);
      if (!exited) child.kill("SIGKILL");
    }
    await upstream.close();
  };
  try {
    await waitFor(
      "/healthz",
      async () => {
        if (exited) throw new Error(`qdash exited ${JSON.stringify(exited)}; see ${logPath}`);
        return (await fetch(`${base}/healthz`)).ok;
      },
      15000,
    );
    // Every app has its first result (the first round is spread over 5 s).
    if (process.env.QDASH_VITALS !== "1") await waitFor(
      "every app state",
      async () => {
        const body = await (await fetch(`${base}/api/status`)).json();
        return body.services.every((s) => s.state === STATES[s.id]);
      },
      20000,
    );
  } catch (e) {
    await stop();
    throw e;
  }
  const html = await (await fetch(`${base}/`)).text();
  if (!/href="\/assets\/css\/app\.[0-9a-f]+\.css"/.test(html)) {
    await stop();
    throw new Error(`${bin} serves web/ from disk; build it after \`cargo xtask assets\` (run.sh does)`);
  }
  process.env.QDASH_BASE_URL = base;
  globalThis.__qdashStop = stop;
  return async () => {
    await stop();
  };
}
