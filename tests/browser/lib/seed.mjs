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
// the contract spec passes config/example/qdash.toml), or an absolute path.
// `edit`: changes the config file's text first.
// `held`: changes the copied seed before the start: `{ "cache/markets.json":
// (json) => { … } }`.
//
// The suites' ordinary day (NOW, 17/12/2026, the day of the seeds) lies in
// the example's Christmas window (from 12/12 since 22/12/2026). A server
// started from 12 to 23/12/2026 therefore reads the example with that window
// from its eve, 24/12, so the ordinary day stays one.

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

const EVE = (text) => text.replace('solar = "12-25"\nfrom = "12-12"\n', 'solar = "12-25"\nfrom = "12-24"\n');
const plainDay = (now) => now >= "2026-12-11T17:00" && now < "2026-12-23T17:00";
// The example ships without the mascot (owner, 28/12/2026: kept for signed-in
// visitors). The suites turn it on, so the drawing and its tooltip stay
// tested; `mascot: false` reads the example as shipped (desk.spec).
const PET = (text) =>
  text.includes("\n[mascot]\n") ? text.replace(/(\n\[mascot\]\nshow = )false/, "$1true") : `${text}\n[mascot]\nshow = true\n`;
/** The config text a server started at `now` reads (see above). */
export const configAt = (text, now, mascot = true) => ((t) => (mascot ? PET(t) : t))(plainDay(now) ? EVE(text) : text);

export async function startQdash({ seed = null, sources = "*=never", config = "", configFile = "tests/fixtures/qdash.toml", edit = null, env = {}, now = NOW, mascot = true, held = {} } = {}) {
  const bin = path.resolve(ROOT, process.env.QDASH_BIN || "target/test-hooks/debug/qdash");
  if (!fs.existsSync(bin)) throw new Error(`${bin}: missing; run tests/browser/run.sh`);
  const data = seedDir(seed);
  for (const [file, change] of Object.entries(held)) {
    const at = path.join(data, file);
    const json = JSON.parse(fs.readFileSync(at, "utf8"));
    change(json);
    fs.writeFileSync(at, JSON.stringify(json));
  }
  let configPath = configFile;
  const original = fs.readFileSync(path.resolve(ROOT, configFile), "utf8");
  let text = configAt(original, now, mascot);
  if (edit) text = edit(text);
  if (config) text = `${text}\n${config}\n`;
  if (text !== original) {
    configPath = path.join(data, "qdash.toml");
    fs.writeFileSync(configPath, text);
  }
  // A port from freePort() is free when asked, but another worker's server
  // (or any socket) may take it before qdash binds. qdash then exits at once
  // with "Address already in use" while /healthz may still answer, from the
  // other server. So a start counts only if the child is still alive a
  // moment after /healthz answers; a lost port is retried with a new one.
  for (let attempt = 1; ; attempt++) {
    const started = await spawnQdash(bin, configPath, data, now, sources, env);
    if (started.ok) return started.server;
    if (!started.portTaken || attempt === 5) throw started.error;
  }
}

async function spawnQdash(bin, configPath, data, now, sources, env) {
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
  const failed = () => {
    const text = fs.readFileSync(logPath, "utf8");
    return {
      ok: false,
      portTaken: text.includes("Address already in use"),
      error: new Error(`qdash exited ${JSON.stringify(exited)}: ${text.slice(-2000)}`),
    };
  };
  const until = Date.now() + 15_000;
  for (;;) {
    if (exited) return failed();
    try {
      if ((await fetch(`${base}/healthz`)).ok) break;
    } catch {
      // not listening yet
    }
    if (Date.now() > until) {
      await stop();
      return { ok: false, portTaken: false, error: new Error("qdash did not answer /healthz in 15 s") };
    }
    await sleep(100);
  }
  // a bind failure exits within a few tens of ms
  await sleep(250);
  if (exited) return failed();
  return { ok: true, server: { base, data, stop } };
}
