#!/usr/bin/env bun
import fs from "node:fs";
import path from "node:path";
import { spawnTree, stopTree } from "./lib/cargo-dev.js";

const ROOT_DIR = path.resolve(import.meta.dir, "..");
const WEB_DIR = path.join(ROOT_DIR, "web");
const RUNTIME_BUILD_JSON = path.join(WEB_DIR, "public", "runtime", "build.json");
const DEBOUNCE_MS = 600;

const WATCH_DIRS = [
  path.join(ROOT_DIR, "crates", "app-gpui", "src"),
  path.join(ROOT_DIR, "crates", "app-gpui", "assets"),
  path.join(ROOT_DIR, "crates", "core-domain", "src"),
  path.join(ROOT_DIR, "crates", "i18n", "src"),
  path.join(ROOT_DIR, "locales"),
];
const WATCH_FILES = [
  path.join(ROOT_DIR, "crates", "app-gpui", "Cargo.toml"),
  path.join(ROOT_DIR, "Cargo.toml"),
];

const args = new Set(process.argv.slice(2));
const buildOnly = args.has("--build-only");
const noWasm = args.has("--no-wasm");
const isProductionBuild = buildOnly && !args.has("--local");

function wasmBuildCommand() {
  if (process.platform === "win32") {
    const cmd = [
      "powershell",
      "-ExecutionPolicy",
      "Bypass",
      "-File",
      path.join(ROOT_DIR, "scripts", "build-web.ps1"),
    ];
    if (isProductionBuild) cmd.push("-Production");
    return cmd;
  }
  const cmd = ["bash", path.join(ROOT_DIR, "scripts", "build-web.sh")];
  if (isProductionBuild) cmd.push("--production");
  return cmd;
}

function newestMtimeMs(targetPath) {
  let maxMs = 0;
  let stat;
  try {
    stat = fs.statSync(targetPath);
  } catch {
    return 0;
  }
  if (stat.isFile()) {
    return stat.mtimeMs;
  }
  if (stat.isDirectory()) {
    for (const entry of fs.readdirSync(targetPath, { withFileTypes: true })) {
      const full = path.join(targetPath, entry.name);
      const m = newestMtimeMs(full);
      if (m > maxMs) maxMs = m;
    }
  }
  return maxMs;
}

function isWasmStale() {
  let buildMtime = 0;
  try {
    buildMtime = fs.statSync(RUNTIME_BUILD_JSON).mtimeMs;
  } catch {
    return true;
  }
  for (const p of [...WATCH_DIRS, ...WATCH_FILES]) {
    if (newestMtimeMs(p) > buildMtime) {
      return true;
    }
  }
  return false;
}

function runWasmBuild() {
  return new Promise((resolve) => {
    const buildEnv = { ...process.env };
    if (isProductionBuild) {
      delete buildEnv.FAMILION_API_URL;
      buildEnv.FAMILION_BUILD_MODE = "production";
    }
    const child = spawnTree(wasmBuildCommand(), {
      cwd: ROOT_DIR,
      stdio: "inherit",
      env: buildEnv,
    });
    activeBuildChild = child;
    child.on("exit", (code) => {
      if (activeBuildChild === child) {
        activeBuildChild = null;
      }
      resolve(code ?? 1);
    });
  });
}

let activeBuildChild = null;
let nextChild = null;
let building = false;
let pendingRebuild = false;
let stopping = false;

async function triggerWasmBuild(reason) {
  if (stopping) return 0;
  if (building) {
    pendingRebuild = true;
    return 0;
  }
  building = true;
  let lastCode = 0;
  try {
    do {
      pendingRebuild = false;
      console.log(`\n[wasm-watch] ${reason} — rebuilding WASM for /app...`);
      lastCode = await runWasmBuild();
      if (stopping) break;
      if (lastCode === 0) {
        console.log(
          "[wasm-watch] WASM build ready. Refresh /app in your browser to load the update.\n",
        );
      } else {
        console.error(
          `[wasm-watch] WASM build failed (exit ${lastCode}). Fix errors and save to retry.\n`,
        );
      }
      reason = "Queued app change detected";
    } while (pendingRebuild && !stopping);
  } finally {
    building = false;
  }
  return lastCode;
}

if (buildOnly) {
  const code = await triggerWasmBuild("Manual WASM build requested");
  process.exit(code);
}

nextChild = spawnTree([process.execPath, "run", "--cwd", "web", "dev"], {
  cwd: ROOT_DIR,
  stdio: "inherit",
});

nextChild.on("exit", async (code) => {
  if (!stopping) {
    stopping = true;
    await stopTree(activeBuildChild);
    process.exit(code ?? 0);
  }
});

const watchers = [];
let debounceTimer = null;

function scheduleRebuild(changedPath) {
  if (stopping) return;
  if (debounceTimer) clearTimeout(debounceTimer);
  debounceTimer = setTimeout(() => {
    debounceTimer = null;
    const rel = path.relative(ROOT_DIR, changedPath);
    void triggerWasmBuild(`Change detected in ${rel}`);
  }, DEBOUNCE_MS);
}

if (!noWasm) {
  if (isWasmStale()) {
    void triggerWasmBuild("App sources are newer than web/public/runtime/build.json");
  } else {
    console.log("[wasm-watch] WASM bundle is up to date. Watching app crates for changes...");
  }

  for (const dir of WATCH_DIRS) {
    if (!fs.existsSync(dir)) continue;
    try {
      const w = fs.watch(dir, { recursive: true }, (_event, filename) => {
        if (!filename) return;
        const full = path.join(dir, filename.toString());
        scheduleRebuild(full);
      });
      watchers.push(w);
    } catch {
      // Ignore unsupported recursive watch errors on niche filesystems
    }
  }

  for (const file of WATCH_FILES) {
    if (!fs.existsSync(file)) continue;
    try {
      const w = fs.watch(file, () => scheduleRebuild(file));
      watchers.push(w);
    } catch {
      // Ignore watch errors
    }
  }
}

async function shutdown(signal) {
  if (stopping) return;
  stopping = true;
  if (debounceTimer) clearTimeout(debounceTimer);
  for (const w of watchers) {
    try {
      w.close();
    } catch {
      // Ignore close errors
    }
  }
  await Promise.all([stopTree(activeBuildChild), stopTree(nextChild)]);
  process.exit(signal === "SIGINT" ? 130 : 0);
}

process.on("SIGINT", () => void shutdown("SIGINT"));
process.on("SIGTERM", () => void shutdown("SIGTERM"));
