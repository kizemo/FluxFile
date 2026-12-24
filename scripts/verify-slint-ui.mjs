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

import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const ROOT = path.resolve(fileURLToPath(new URL('..', import.meta.url)));
const UI_DIR = path.join(ROOT, 'src-tauri/ui');

const errors = [];
const fail = msg => errors.push(msg);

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

if (errors.length > 0) {
  for (const error of errors) console.error('SLINT_UI_FAIL: ' + error);
  console.error('SLINT_UI_FAIL errors=' + errors.length);
  process.exit(1);
}

console.log('SLINT_UI_OK files=' + slintFiles.length + ' components=' + REQUIRED_FILES.length + ' icons=' + usedIcons.size);
