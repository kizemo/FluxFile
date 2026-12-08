import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

// FORK-MODIFICATION 2026-12-08 (Task 17): `e2e-webdriver/package.json` declares
// `"type": "module"`, so this helper is ESM like the existing `main-window.js`
// (CJS `require` in a `.js` file of that package would throw).
//
// The capture itself stays in Windows PowerShell 5.1 on purpose: `System.Drawing`
// + `Add-Type -TypeDefinition` are verified there, and the ps1 is a byte-exact
// copy of the Task 0 scratch `capture-frame.ps1` (PrintWindow(hwnd,hdc,2)).
const helpersDirectory = fileURLToPath(new URL('.', import.meta.url));

export function captureFrame(outPath) {
  const result = spawnSync(
    'powershell',
    [
      '-NoProfile',
      '-ExecutionPolicy',
      'Bypass',
      '-File',
      path.join(helpersDirectory, 'print-window.ps1'),
      '-OutPath',
      outPath
    ],
    { encoding: 'utf8' }
  );
  if (result.status !== 0) {
    throw new Error('PRINT_WINDOW_FAIL: ' + (result.stdout || '') + (result.stderr || ''));
  }
  return result.stdout.trim();
}