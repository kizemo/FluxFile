// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
//
// Native UI gate (batch 117): keeps the Slint skeleton honest.
//   1. every component file required by the parity spec exists
//   2. every .slint file carries the SPDX license header
//   3. components must not hardcode colors (theme tokens only)
//   4. metrics.slint keeps the locked density sizes
//   5. every Icons.<name> reference resolves in icons.slint
//   6. app-shell.slint mounts the navigator page
//   7. repeated rows must not take their height from `root.height`
//   8. window-layer dialogs return the focus to the key scope (batch 171)
//   9. every TextInput sits in a FocusScope that takes Escape to a cancel
//      callback (batch 175)

import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

// Under vitest the module URL is a Vite dev-server URL rather than a file URL,
// so the file lookup fails and the process cwd is used.
function resolveRoot() {
  try {
    return path.resolve(fileURLToPath(new URL('..', import.meta.url)));
  }
  catch {
    return process.cwd();
  }
}

export const ROOT = resolveRoot();
const UI_DIR = path.join(ROOT, 'src-tauri/ui');

const REQUIRED_FILES = [
  'src-tauri/ui/models.slint',
  'src-tauri/ui/metrics.slint',
  'src-tauri/ui/theme.slint',
  'src-tauri/ui/icons.slint',
  'src-tauri/ui/app-shell.slint',
  'src-tauri/ui/components/icon.slint',
  'src-tauri/ui/components/nav-sidebar.slint',
  'src-tauri/ui/components/window-toolbar.slint',
  'src-tauri/ui/components/file-browser-list-view.slint',
  'src-tauri/ui/components/file-browser-grid-view.slint',
  'src-tauri/ui/components/file-browser-grid-card.slint',
  'src-tauri/ui/components/file-browser-grid-section-bar.slint',
  'src-tauri/ui/components/file-browser-address-bar.slint',
  'src-tauri/ui/components/file-browser-status-bar.slint',
  'src-tauri/ui/components/file-browser-tree-view.slint',
  'src-tauri/ui/components/navigator-page.slint',
  'src-tauri/ui/components/toast-card.slint',
  'src-tauri/ui/components/toaster.slint',
  'src-tauri/ui/components/context-menu.slint',
  'src-tauri/ui/components/modal-dialog.slint',
  'src-tauri/ui/components/tooltip.slint',
  'src-tauri/ui/components/popup-list.slint',
  'src-tauri/ui/components/view-mode-switch.slint',
  'src-tauri/ui/components/dropdown.slint',
  'src-tauri/ui/components/dropdown-trigger.slint',
  'src-tauri/ui/components/select.slint',
  'src-tauri/ui/components/combobox.slint',
  'src-tauri/ui/components/settings-page.slint',
  'src-tauri/ui/components/toggle-switch.slint',
  'src-tauri/ui/components/number-stepper.slint',
  'src-tauri/ui/components/remote-nav-panel.slint',
  'src-tauri/ui/components/remote-connection-form.slint',
  'src-tauri/ui/components/remote-delete-confirm.slint',
  'src-tauri/ui/components/remote-page.slint',
  'src-tauri/ui/components/remote-row.slint',
  'src-tauri/ui/components/remote-name-dialog.slint',
  'src-tauri/ui/components/remote-conflict-dialog.slint',
  'src-tauri/ui/components/remote-hostkey-dialog.slint',
  'src-tauri/ui/components/remote-remove-failures-dialog.slint',
  'src-tauri/ui/components/network-mount-dialog.slint',
  'src-tauri/ui/components/search-page.slint',
];

const LOCKED_METRICS = [
  'list-row-height-small: 48px',
  'list-row-height-medium: 64px',
  'list-row-height-large: 80px',
  'list-row-height-xlarge: 96px',
  'list-thumbnail-small: 32px',
  'list-thumbnail-medium: 48px',
  'list-thumbnail-large: 64px',
  'list-thumbnail-xlarge: 80px',
  'grid-card-height-small: 120px',
  'grid-card-height-medium: 180px',
  'grid-card-height-large: 240px',
  'grid-card-height-xlarge: 300px',
  'grid-dir-card-height: 52px',
  'grid-file-card-height: 86px',
  'grid-min-column-small: 170px',
  'grid-min-column-medium: 225px',
  'grid-min-column-large: 300px',
  'grid-min-column-xlarge: 420px',
  'folder-tree-panel-width: 240px',
  'address-bar-height: 42px',
  'status-bar-height: 28px',
  'tree-row-height: 28px',
];

const FOCUS_RETURN_ON_CLOSE = [
  'dialog-visible',
  'remote-form-open',
  'remote-name-open',
  'network-mount-visible',
  'local-name-open',
];
const FOCUS_ON_OPEN = [
  'remote-remove-failures-open',
  'remote-hostkey-open',
  'remote-conflict-open',
  'remote-delete-open',
  'remote-entry-delete-open',
  'local-delete-open',
];

// ---- batch 175: TextInput must sit in a FocusScope with Escape ----
// Slint key events bubble from the focused element up its parent chain only
// (i-slint-core window.rs `process_key_input`). A TextInput does not handle
// Escape, so the Escape that closes a dialog reaches the key scope only when
// the input is wrapped in a FocusScope whose `key-pressed` handles Key.Escape
// and calls the cancel callback (batch 173 fixed the four window-layer
// dialogs that had missed this).

// Replaces comments and string literals with spaces while keeping the length
// and the line breaks, so index offsets stay valid and braces inside strings
// or comments cannot confuse the block scanner.
export function maskSlint(source) {
  const out = source.split('');
  const n = source.length;
  const blank = (index) => {
    if (out[index] !== '\n' && out[index] !== '\r') out[index] = ' ';
  };
  let i = 0;
  while (i < n) {
    const c = source[i];
    const next = source[i + 1];
    if (c === '/' && next === '/') {
      while (i < n && source[i] !== '\n') {
        blank(i);
        i += 1;
      }
      continue;
    }
    if (c === '/' && next === '*') {
      blank(i);
      blank(i + 1);
      i += 2;
      while (i < n && !(source[i] === '*' && source[i + 1] === '/')) {
        blank(i);
        i += 1;
      }
      if (i < n) {
        blank(i);
        blank(i + 1);
        i += 2;
      }
      continue;
    }
    if (c === '"') {
      blank(i);
      i += 1;
      while (i < n) {
        if (source[i] === '\\') {
          blank(i);
          if (i + 1 < n) blank(i + 1);
          i += 2;
          continue;
        }
        if (source[i] === '"') {
          blank(i);
          i += 1;
          break;
        }
        blank(i);
        i += 1;
      }
      continue;
    }
    i += 1;
  }
  return out.join('');
}

function blockEnd(masked, openIndex) {
  let depth = 0;
  for (let i = openIndex; i < masked.length; i += 1) {
    const c = masked[i];
    if (c === '{') depth += 1;
    else if (c === '}') {
      depth -= 1;
      if (depth === 0) return i;
    }
  }
  return -1;
}

function findBlocks(masked, pattern) {
  const blocks = [];
  pattern.lastIndex = 0;
  let match;
  while ((match = pattern.exec(masked)) !== null) {
    const open = match.index + match[0].length - 1;
    const end = blockEnd(masked, open);
    if (end < 0) continue;
    blocks.push({ start: match.index, bodyStart: open + 1, end });
  }
  return blocks;
}

function scopeHandlesEscape(masked, scope) {
  const body = masked.slice(scope.bodyStart, scope.end);
  const keyPressed = /key-pressed\s*\([^)]*\)\s*=>\s*\{/.exec(body);
  if (!keyPressed) return false;
  const open = scope.bodyStart + keyPressed.index + keyPressed[0].length - 1;
  const handlerEnd = blockEnd(masked, open);
  if (handlerEnd < 0 || handlerEnd > scope.end) return false;
  const handler = masked.slice(open + 1, handlerEnd);
  const escape = /if\s*\([^{]*Key\.Escape[^{]*\)\s*\{/.exec(handler);
  if (!escape) return false;
  const escapeOpen = open + 1 + escape.index + escape[0].length - 1;
  const escapeEnd = blockEnd(masked, escapeOpen);
  if (escapeEnd < 0 || escapeEnd > handlerEnd) return false;
  const escapeBody = masked.slice(escapeOpen + 1, escapeEnd);
  return /root\.[A-Za-z0-9_-]*cancel[A-Za-z0-9_-]*\s*\(/i.test(escapeBody);
}

export function textInputEscapeErrors(files) {
  const errors = [];
  for (const file of files) {
    const masked = maskSlint(file.source);
    const scopes = findBlocks(masked, /(?:[A-Za-z0-9_-]+\s*:=\s*)?FocusScope\s*\{/g);
    const inputs = findBlocks(masked, /(?:[A-Za-z0-9_-]+\s*:=\s*)?TextInput\s*\{/g);
    for (const input of inputs) {
      const ancestors = scopes.filter(scope => scope.start < input.start && input.end < scope.end);
      if (ancestors.some(scope => scopeHandlesEscape(masked, scope))) continue;
      const line = file.source.slice(0, input.start).split(/\r?\n/).length;
      errors.push(
        file.path
        + ':'
        + line
        + ': TextInput must sit inside a FocusScope whose key-pressed handles Key.Escape and calls a root cancel callback',
      );
    }
  }
  return errors;
}

export function runSlintUiChecks() {
  const errors = [];
  const fail = msg => errors.push(msg);

  const read = (relative) => {
    const full = path.join(ROOT, relative);
    if (!existsSync(full)) {
      fail('missing file: ' + relative);
      return '';
    }
    return readFileSync(full, 'utf8');
  };

  // ---- 1. required files ----
  for (const relative of REQUIRED_FILES) {
    if (!existsSync(path.join(ROOT, relative))) fail('missing file: ' + relative);
  }

  // ---- 2. SPDX header on every .slint file ----
  const slintFiles = [];
  const collect = (dir) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, entry.name);
      if (entry.isDirectory()) collect(full);
      else if (entry.name.endsWith('.slint')) slintFiles.push(full);
    }
  };
  if (existsSync(UI_DIR)) collect(UI_DIR);

  for (const file of slintFiles) {
    const content = readFileSync(file, 'utf8');
    if (!content.startsWith('// SPDX-License-Identifier: GPL-3.0-or-later')) {
      fail('missing SPDX header: ' + path.relative(ROOT, file));
    }
  }

  // ---- 3. no hardcoded colors inside components ----
  const componentDir = path.join(UI_DIR, 'components');
  if (existsSync(componentDir)) {
    for (const entry of readdirSync(componentDir, { withFileTypes: true })) {
      if (!entry.isFile() || !entry.name.endsWith('.slint')) continue;
      const relative = path.relative(ROOT, path.join(componentDir, entry.name));
      const content = readFileSync(path.join(componentDir, entry.name), 'utf8');
      const hex = content.match(/#[0-9a-fA-F]{3,8}\b/g);
      if (hex) fail('hardcoded color in ' + relative + ': ' + hex.join(', '));
      if (!content.includes('Theme.palette.')) {
        fail('component does not use theme tokens: ' + relative);
      }
    }
  }

  // ---- 4. locked density sizes ----
  const metrics = read('src-tauri/ui/metrics.slint');
  for (const locked of LOCKED_METRICS) {
    if (!metrics.includes(locked)) fail('metrics.slint misses locked size: ' + locked);
  }

  // ---- 5. icon references resolve ----
  const iconsSource = read('src-tauri/ui/icons.slint');
  const availableIcons = new Set();
  for (const match of iconsSource.matchAll(/out property <string> ([a-z0-9-]+):/g)) {
    availableIcons.add(match[1]);
  }
  const usedIcons = new Set();
  for (const file of slintFiles) {
    const content = readFileSync(file, 'utf8');
    for (const match of content.matchAll(/Icons\.([a-z0-9-]+)/g)) usedIcons.add(match[1]);
  }
  for (const name of usedIcons) {
    if (!availableIcons.has(name)) fail('icon not generated: Icons.' + name);
  }

  // ---- 6. app shell mounts the navigator page ----
  const appShell = read('src-tauri/ui/app-shell.slint');
  if (!appShell.includes('NavigatorPage')) fail('app-shell.slint does not mount NavigatorPage');
  if (!appShell.includes('components/navigator-page.slint')) {
    fail('app-shell.slint does not import navigator-page.slint');
  }

  // ---- 7. repeated rows must not size themselves from `root.height` ----
  // `root` always points at the component root, never at the visual parent.
  // Inside a `for` row, `root.height` is therefore the height of the whole
  // component: the batch 117 selection highlight was sized that way, bled over
  // every row below it and stacked one translucent layer per row into a
  // gradient. A repeated row must take its height from the row itself.
  for (const file of slintFiles) {
    const lines = readFileSync(file, 'utf8').split(/\r?\n/);
    let depth = 0;
    let forDepth = -1;
    for (const raw of lines) {
      const line = raw.replace(/\/\/.*$/, '');
      const trimmed = line.trim();
      if (/^for\s/.test(trimmed)) forDepth = depth;
      if (forDepth >= 0 && /\broot\.height\b/.test(line)) {
        fail('root.height inside repeated block: ' + path.relative(ROOT, file) + ': ' + trimmed);
      }
      for (const ch of line) {
        if (ch === '{') depth += 1;
        else if (ch === '}') depth -= 1;
      }
      if (forDepth >= 0 && depth <= forDepth) forDepth = -1;
    }
  }

  // ---- 8. every window-layer dialog hands the focus back to the key scope ----
  // Batch 171: dialogs with a text field take the focus away from the key scope
  // (app-shell.slint `shortcut-scope`), which kills Escape and every shortcut
  // after the dialog closes. app-shell.slint must restore the focus when such a
  // dialog closes, and focus the key scope when a dialog without a field opens.
  const changedBlocks = new Map();
  for (const match of appShell.matchAll(/changed\s+([a-z0-9-]+)\s*=>\s*\{([\s\S]*?)\n\s{4}\}/g)) {
    changedBlocks.set(match[1], match[2]);
  }
  for (const name of FOCUS_RETURN_ON_CLOSE) {
    const block = changedBlocks.get(name);
    if (!block || !/shortcut-scope\.focus\(\)/.test(block) || !new RegExp('!root\\.' + name).test(block)) {
      fail('app-shell.slint must focus shortcut-scope when ' + name + ' closes');
    }
  }
  for (const name of FOCUS_ON_OPEN) {
    const block = changedBlocks.get(name);
    if (!block || !/shortcut-scope\.focus\(\)/.test(block) || !new RegExp('if \\(root\\.' + name + '\\)').test(block)) {
      fail('app-shell.slint must focus shortcut-scope when ' + name + ' opens');
    }
  }

  // ---- 9. every TextInput sits in a FocusScope that takes Escape ----
  const slintSources = slintFiles.map(file => ({
    path: path.relative(ROOT, file).replace(/\\/g, '/'),
    source: readFileSync(file, 'utf8'),
  }));
  for (const message of textInputEscapeErrors(slintSources)) fail(message);

  return {
    errors,
    info: {
      files: slintFiles.length,
      components: REQUIRED_FILES.length,
      icons: usedIcons.size,
    },
  };
}

function main() {
  const { errors, info } = runSlintUiChecks();

  if (errors.length > 0) {
    for (const error of errors) console.error('SLINT_UI_FAIL: ' + error);
    console.error('SLINT_UI_FAIL errors=' + errors.length);
    process.exit(1);
  }

  console.log(
    'SLINT_UI_OK files=' + info.files + ' components=' + info.components + ' icons=' + info.icons,
  );
}

if (process.argv[1] && import.meta.url === `file:///${process.argv[1].replace(/\\/g, '/')}`) {
  main();
}
