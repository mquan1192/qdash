// Seeded data directories and private qdash instances for the state specs
// (R1-PLAN § 5). A spec that needs a server unlike the shared one (other
// seed, other sources, the kit's test cards) starts its own here, on a free
// loopback port, from the test-hook build, and stops it after.
//
//   const q = await startQdash({ seed: "fresh", sources: "*=never", env: { QDASH_TEST_KIT: "1" } });
//   ... page.goto(q.base + "/") ...
//   await q.stop();
//
// `seed`: a folder of tests/fixtures/seed/ copied to a fresh data directory
// (a good read would overwrite the copy), or null for an empty one.
// `sources`: the rest of QDASH_TEST_SOURCES (`<id>=<url>`, `<id>=never`).
// `config`: TOML appended to the base file (a new table only).
// `configFile`: the config file, relative to the repository (default tests/fixtures/qdash.toml;
// the contract spec passes config/example/qdash.toml).

import { spawn } from "node:child_process";
import fs from "node:fs";
import net from "node:net";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { NOW } from "./fixture.mjs";

const HERE = path.dirname(fileURLToPath(import.meta.url));
export const ROOT = path.resolve(HERE, "../../..");
const SEEDS = path.join(ROOT, "tests/fixtures/seed");

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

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

/** A new data directory, empty or with a copy of seed `name`. */
export function seedDir(name = null) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "qdash-seed-"));
  if (name) fs.cpSync(path.join(SEEDS, name), dir, { recursive: true });
  return dir;
}

/** The hashed URL of a logical asset (`js/core/live.js`) in dist/manifest.json. */
export function assetUrl(logical) {
  const manifest = JSON.parse(fs.readFileSync(path.join(ROOT, "dist/manifest.json"), "utf8"));
  const entry = manifest.files.find((f) => f.logical === logical);
  if (!entry) throw new Error(`${logical}: not in dist/manifest.json`);
  return entry.url;
}

export async function startQdash({ seed = null, sources = "*=never", config = "", configFile = "tests/fixtures/qdash.toml", env = {}, now = NOW } = {}) {
  const bin = path.resolve(ROOT, process.env.QDASH_BIN || "target/test-hooks/debug/qdash");
  if (!fs.existsSync(bin)) throw new Error(`${bin}: missing; run tests/browser/run.sh`);
  const data = seedDir(seed);
  let configPath = configFile;
  if (config) {
    configPath = path.join(data, "qdash.toml");
    fs.writeFileSync(configPath, `${fs.readFileSync(path.join(ROOT, configFile), "utf8")}\n${config}\n`);
  }
  const port = await freePort();
  const logPath = path.join(data, "qdash.log");
  const log = fs.openSync(logPath, "w");
  const child = spawn(bin, ["serve", "--config", configPath], {
    cwd: ROOT,
    env: {
      PATH: process.env.PATH,
      QDASH_LISTEN: `127.0.0.1:${port}`,
      QDASH_TEST_NOW: now,
      QDASH_TEST_CHECKS: "*=never",
      QDASH_TEST_SOURCES: [`data=${data}`, sources].filter(Boolean).join(";"),
      ...env,
    },
    stdio: ["ignore", log, log],
  });
  let exited = null;
  child.on("exit", (code, signal) => {
    exited = { code, signal };
  });
  const base = `http://127.0.0.1:${port}`;
  const stop = async () => {
    if (!exited) {
      child.kill("SIGTERM");
      for (let i = 0; i < 50 && !exited; i++) await sleep(100);
      if (!exited) child.kill("SIGKILL");
    }
    fs.rmSync(data, { recursive: true, force: true });
  };
  const until = Date.now() + 15_000;
  for (;;) {
    if (exited) throw new Error(`qdash exited ${JSON.stringify(exited)}: ${fs.readFileSync(logPath, "utf8").slice(-2000)}`);
    try {
      if ((await fetch(`${base}/healthz`)).ok) break;
    } catch {
      // not listening yet
    }
    if (Date.now() > until) {
      await stop();
      throw new Error("qdash did not answer /healthz in 15 s");
    }
    await sleep(100);
  }
  return { base, data, stop };
}
