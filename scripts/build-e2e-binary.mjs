#!/usr/bin/env node
// FORK-MODIFICATION 2026-12-11: builds the debug binary that the WebDriver
// e2e suite drives.
//
// Why this script exists instead of `npm run tauri -- build --debug --no-bundle`:
//
//  1. On this machine `~/.cargo/bin` holds only `rustup.exe` / `tauri.exe` /
//     `cargo-tauri.exe` / `tauri-driver.exe` - there is no `cargo.exe` shim.
//     The Tauri CLI therefore aborts while collecting the workspace:
//     "failed to run 'cargo metadata' command to get workspace directory:
//     ... program not found", i.e. it exits after a second with no build.
//  2. Tauri picks "dev mode" vs. "embedded assets" by the `custom-protocol`
//     cargo feature (tauri-2.13.0/build.rs: `let dev = !custom_protocol`),
//     not by a command line switch. A binary built without that feature
//     loads `build.devUrl` (http://localhost:1420) and the e2e run sees a
//     blank page - `window.__TAURI_INTERNALS__` never shows up.
//
// The script resolves the pinned toolchain from `rust-version` in
// src-tauri/Cargo.toml, injects the MSVC environment when vcvars64.bat can be
// found, refreshes the frontend bundle when it is missing or stale, and then
// runs `cargo build --bin fluxfile --features custom-protocol`.
//
// Build output goes to a log FILE on purpose: piping stdout kills the
// process tree on this machine and the build dies half-way with
// "Command aborted".

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const scriptDirectory = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(scriptDirectory, '..');
const tauriDirectory = path.join(repoRoot, 'src-tauri');
const logDirectory = path.join(repoRoot, '.superpowers', 'sdd');
const logPath = path.join(logDirectory, 'build-e2e-binary.log');
const buildScriptPath = path.join(logDirectory, 'build-e2e-binary.cmd');
const binaryPath = path.join(
  tauriDirectory,
  'target',
  'debug',
  process.platform === 'win32' ? 'fluxfile.exe' : 'fluxfile',
);

function readPinnedRustVersion() {
  const manifest = fs.readFileSync(path.join(tauriDirectory, 'Cargo.toml'), 'utf8');
  const match = manifest.match(/^rust-version\s*=\s*"([^"]+)"/m);
  return match ? match[1] : null;
}

// The toolchain directory must carry the full target triple suffix
// (`-pc-windows-msvc`); a shortened name silently falls back to the default
// toolchain, whose standard library is a metadata-only stub on this machine.
function resolveCargoToolchain() {
  const pinnedVersion = readPinnedRustVersion();
  const toolchainsRoot = path.join(os.homedir(), '.rustup', 'toolchains');
  let candidates = [];
  try {
    candidates = fs.readdirSync(toolchainsRoot).filter(name => name.startsWith('1.'));
  }
  catch {
    candidates = [];
  }
  const preferred = pinnedVersion
    ? candidates.find(name => name.startsWith(`${pinnedVersion}-`) && name.includes('msvc'))
    : undefined;
  const fallback = candidates.find(name => name.includes('msvc') && !name.startsWith('stable'));
  const chosen = preferred ?? fallback;
  if (!chosen) {
    return null;
  }
  const binaryDirectory = path.join(toolchainsRoot, chosen, 'bin');
  const cargoExecutable = path.join(binaryDirectory, process.platform === 'win32' ? 'cargo.exe' : 'cargo');
  return fs.existsSync(cargoExecutable) ? { cargoExecutable, binaryDirectory, toolchain: chosen } : null;
}

// FORK-MODIFICATION 2026-12-11: `{ ...process.env }` produces a plain object
// whose PATH key keeps the spelling of the parent process (on Windows that is
// usually `Path`, not `PATH`). Reading `environment.PATH` off that plain
// object therefore yields `undefined`, and prepending the toolchain directory
// to it replaced the whole PATH with a single entry - after which `cmd.exe`
// could not be found any more ("spawnSync cmd.exe ENOENT"). The key is
// therefore looked up case-insensitively and patched in place.
function prependToPath(environment, directory) {
  const pathKey = Object.keys(environment).find(key => key.toLowerCase() === 'path') ?? 'PATH';
  const current = environment[pathKey] ?? '';
  environment[pathKey] = `${directory}${path.delimiter}${current}`;
  return pathKey;
}

function findVisualStudioEnvironment() {
  if (process.platform !== 'win32') {
    return null;
  }
  const candidates = [
    'C:\\Program Files (x86)\\Microsoft Visual Studio\\2022\\BuildTools\\VC\\Auxiliary\\Build\\vcvars64.bat',
    'C:\\Program Files\\Microsoft Visual Studio\\2022\\BuildTools\\VC\\Auxiliary\\Build\\vcvars64.bat',
    'C:\\Program Files\\Microsoft Visual Studio\\2022\\Community\\VC\\Auxiliary\\Build\\vcvars64.bat',
  ];
  return candidates.find(candidate => fs.existsSync(candidate)) ?? null;
}

function newestModificationTime(directory, extensions) {
  let newest = 0;
  const stack = [directory];
  while (stack.length > 0) {
    const current = stack.pop();
    let entries = [];
    try {
      entries = fs.readdirSync(current, { withFileTypes: true });
    }
    catch {
      continue;
    }
    for (const entry of entries) {
      const entryPath = path.join(current, entry.name);
      if (entry.isDirectory()) {
        if (entry.name === 'node_modules' || entry.name.startsWith('.')) {
          continue;
        }
        stack.push(entryPath);
        continue;
      }
      if (!extensions.includes(path.extname(entry.name).toLowerCase())) {
        continue;
      }
      try {
        newest = Math.max(newest, fs.statSync(entryPath).mtimeMs);
      }
      catch {
        // A file that vanished while scanning is not worth failing the build for.
      }
    }
  }
  return newest;
}

function frontendBundleIsStale() {
  const indexPath = path.join(repoRoot, 'dist', 'index.html');
  if (!fs.existsSync(indexPath)) {
    return true;
  }
  const builtAt = fs.statSync(indexPath).mtimeMs;
  const sourcesNewest = Math.max(
    newestModificationTime(path.join(repoRoot, 'src'), ['.vue', '.ts', '.css', '.js']),
    fs.existsSync(path.join(repoRoot, 'package.json'))
      ? fs.statSync(path.join(repoRoot, 'package.json')).mtimeMs
      : 0,
  );
  return sourcesNewest > builtAt;
}

function runFrontendBuild(logDescriptor) {
  const npmExecutable = process.platform === 'win32' ? 'npm.cmd' : 'npm';
  console.log('[e2e-build] building the frontend bundle (npm run build)');
  const result = spawnSync(npmExecutable, ['run', 'build'], {
    cwd: repoRoot,
    stdio: ['ignore', logDescriptor, logDescriptor],
    shell: process.platform === 'win32',
  });
  if (result.error) {
    throw result.error;
  }
  if (result.status !== 0) {
    throw new Error(`npm run build failed with exit code ${result.status}`);
  }
}

// FORK-MODIFICATION 2026-12-11: the build steps are written into a generated
// batch file instead of being passed to `cmd.exe /c` on the command line.
// cmd.exe has its own quote handling (`/s` strips the first and the last
// quote character), and Node quotes arguments with the C runtime rules that
// cmd.exe does not understand, so a command line containing the quoted path
// of vcvars64.bat never reached cargo at all (empty log, exit code 1). A
// batch file is parsed by cmd.exe itself, so quoting works there.
function writeBuildScript({ vcvars, toolchain }) {
  const lines = [
    '@echo off',
    'rem Generated by scripts/build-e2e-binary.mjs - do not edit.',
    'rem Keep this file ASCII only: cmd.exe parses it with the system ANSI code page.',
  ];
  if (vcvars) {
    lines.push(`call "${vcvars}" >nul 2>&1`);
  }
  if (toolchain) {
    lines.push(`set "PATH=${toolchain.binaryDirectory};%PATH%"`);
  }
  lines.push(`cd /d "${tauriDirectory}"`);
  lines.push('cargo build --bin fluxfile --features custom-protocol');
  lines.push('exit /b %ERRORLEVEL%');
  fs.writeFileSync(buildScriptPath, `${lines.join('\r\n')}\r\n`, 'ascii');
}

function main() {
  fs.mkdirSync(logDirectory, { recursive: true });
  const logDescriptor = fs.openSync(logPath, 'w');
  try {
    if (frontendBundleIsStale()) {
      runFrontendBuild(logDescriptor);
    }
    else {
      console.log('[e2e-build] frontend bundle is up to date');
    }

    const toolchain = resolveCargoToolchain();
    const vcvars = findVisualStudioEnvironment();
    const environment = { ...process.env };
    if (toolchain) {
      prependToPath(environment, toolchain.binaryDirectory);
      console.log(`[e2e-build] toolchain: ${toolchain.toolchain}`);
    }
    else {
      console.log('[e2e-build] no rustup toolchain directory found, using cargo from PATH');
    }
    if (vcvars) {
      console.log(`[e2e-build] MSVC environment: ${vcvars}`);
    }

    writeBuildScript({ vcvars, toolchain });

    console.log('[e2e-build] running: cargo build --bin fluxfile --features custom-protocol');
    console.log(`[e2e-build] log: ${logPath}`);
    const commandInterpreter = process.env.ComSpec || 'cmd.exe';
    const result = spawnSync(commandInterpreter, ['/d', '/c', buildScriptPath], {
      cwd: repoRoot,
      env: environment,
      stdio: ['ignore', logDescriptor, logDescriptor],
    });
    if (result.error) {
      throw result.error;
    }
    if (result.status !== 0) {
      throw new Error(`cargo build failed with exit code ${result.status}; see ${logPath}`);
    }
    if (!fs.existsSync(binaryPath)) {
      throw new Error(`cargo build reported success but ${binaryPath} is missing`);
    }

    const { size } = fs.statSync(binaryPath);
    console.log(`E2E_BINARY=${binaryPath}`);
    console.log(`E2E_BINARY_BYTES=${size}`);
  }
  finally {
    fs.closeSync(logDescriptor);
  }
}

try {
  main();
}
catch (error) {
  console.error(`[e2e-build] ${error.message}`);
  process.exit(1);
}
