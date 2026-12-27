// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// Generates src-tauri/ui/icons.slint from the Lucide icon definitions in
// node_modules/@lucide/vue/dist/esm/icons/*.mjs. Every icon is flattened into
// one SVG path command string that Slint's Path element can draw.
// Icon path data comes from Lucide (ISC License).

import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const ROOT = path.resolve(fileURLToPath(new URL('..', import.meta.url)));
const argv = process.argv.slice(2);
const outDirIndex = argv.indexOf('--out-dir');
const OUT_DIR = outDirIndex !== -1 && argv[outDirIndex + 1]
  ? path.resolve(argv[outDirIndex + 1])
  : ROOT;

const fail = (msg) => {
  console.error('SLINT_ICONS_FAIL: ' + msg);
  process.exit(1);
};

const ICON_NAMES = [
  'folder-closed',
  'bookmark',
  'user',
  'cloud',
  'hard-drive',
  // drive hover panel rows (batch 152): a network share, a removable disk
  // and the terminal glyph the WSL rows use.
  'network',
  'usb',
  'terminal',
  'settings',
  'chevrons-left',
  'chevrons-right',
  'search',
  'share-2',
  'activity',
  'minus',
  'square',
  'x',
  // navigator page skeleton (batch 117)
  'folder',
  'file',
  'chevron-right',
  'chevron-down',
  'arrow-left',
  'arrow-right',
  'arrow-up',
  'refresh-cw',
  'panel-right',
  'list',
  'grid-2x2',
  'info',
  'check',
  // personal hover panel rows (batch 153): the built-in personal
  // directories. `picture` is published as `image` upstream, the alias map
  // below points the generated property at that file.
  'house',
  'monitor',
  'download',
  'file-text',
  'picture',
  'video',
  'music',
  // remote hover panel and remote page (batch 154): the server glyph of the
  // FTP / SFTP connections, the "+" of the "添加远程连接" button and the
  // globe of the "网络驱动器" row.
  'server',
  'plus',
  'globe',
  // the write actions of the remote listing (batch 156): a folder with a
  // plus, a pencil and a trash can.
  'folder-plus',
  'pencil',
  'trash-2',
  // the transfer actions of the remote listing (batch 157): the arrow that
  // sends a file to the server. The arrow that brings it back is the
  // `download` icon of the personal hover panel above.
  'upload',
];

/**
 * Generated property name -> Lucide source file. Some Lucide icons are
 * published under another file name than the name the shell uses (the picture
 * icon lives in `image.mjs`). Without this map the generator would skip the
 * icon and the UI gate would report a missing `Icons.picture`.
 */
const ICON_SOURCES = {
  picture: 'image',
};

const trimNum = (value) => {
  const n = Number(value);
  return Number.isFinite(n) ? String(Math.round(n * 1000) / 1000) : String(value);
};
const num = value => trimNum(value);

function parseAttrs(body) {
  const attrs = {};
  const re = /(\w+):\s*"([^"]*)"/g;
  let m;
  while ((m = re.exec(body)) !== null) attrs[m[1]] = m[2];
  return attrs;
}

function pointsToPath(points) {
  const nums = (points || '').match(/-?\d+(?:\.\d+)?/g) || [];
  const pairs = [];
  for (let i = 0; i + 1 < nums.length; i += 2) pairs.push([Number(nums[i]), Number(nums[i + 1])]);
  if (pairs.length === 0) return '';
  return pairs.map((p, i) => (i === 0 ? 'M ' : 'L ') + num(p[0]) + ' ' + num(p[1])).join(' ');
}

function elementToPath(tag, attrs) {
  if (tag === 'path') return attrs.d || '';
  if (tag === 'circle') {
    const cx = Number(attrs.cx), cy = Number(attrs.cy), r = Number(attrs.r);
    return 'M ' + num(cx - r) + ' ' + num(cy)
      + ' A ' + num(r) + ' ' + num(r) + ' 0 1 0 ' + num(cx + r) + ' ' + num(cy)
      + ' A ' + num(r) + ' ' + num(r) + ' 0 1 0 ' + num(cx - r) + ' ' + num(cy) + ' Z';
  }
  if (tag === 'line') {
    return 'M ' + num(Number(attrs.x1)) + ' ' + num(Number(attrs.y1))
      + ' L ' + num(Number(attrs.x2)) + ' ' + num(Number(attrs.y2));
  }
  if (tag === 'polyline') return pointsToPath(attrs.points);
  if (tag === 'polygon') {
    const p = pointsToPath(attrs.points);
    return p ? p + ' Z' : '';
  }
  if (tag === 'rect') {
    const x = Number(attrs.x), y = Number(attrs.y);
    const w = Number(attrs.width), h = Number(attrs.height);
    const rx = attrs.rx === undefined ? 0 : Number(attrs.rx);
    if (rx <= 0) {
      return 'M ' + num(x) + ' ' + num(y)
        + ' L ' + num(x + w) + ' ' + num(y)
        + ' L ' + num(x + w) + ' ' + num(y + h)
        + ' L ' + num(x) + ' ' + num(y + h) + ' Z';
    }
    const r = Math.min(rx, w / 2, h / 2);
    return 'M ' + num(x + r) + ' ' + num(y)
      + ' L ' + num(x + w - r) + ' ' + num(y)
      + ' A ' + num(r) + ' ' + num(r) + ' 0 0 1 ' + num(x + w) + ' ' + num(y + r)
      + ' L ' + num(x + w) + ' ' + num(y + h - r)
      + ' A ' + num(r) + ' ' + num(r) + ' 0 0 1 ' + num(x + w - r) + ' ' + num(y + h)
      + ' L ' + num(x + r) + ' ' + num(y + h)
      + ' A ' + num(r) + ' ' + num(r) + ' 0 0 1 ' + num(x) + ' ' + num(y + h - r)
      + ' L ' + num(x) + ' ' + num(y + r)
      + ' A ' + num(r) + ' ' + num(r) + ' 0 0 1 ' + num(x + r) + ' ' + num(y) + ' Z';
  }
  return '';
}

function buildIconPath(name) {
  const iconSource = ICON_SOURCES[name] || name;
  const file = path.join(ROOT, 'node_modules/@lucide/vue/dist/esm/icons', iconSource + '.mjs');
  if (!existsSync(file)) {
    // A missing upstream icon must not break the whole generation chain:
    // skip it and let the UI verify gate report the missing reference.
    console.warn('SLINT_ICONS_WARN: missing lucide icon, skipped: ' + iconSource);
    return null;
  }
  const source = readFileSync(file, 'utf8');
  const nodeMatch = source.match(/__iconNode\s*=\s*\[([\s\S]*?)\];/);
  if (!nodeMatch) fail('cannot find __iconNode in ' + name);
  const elementRe = /\[\s*"([a-z]+)"\s*,\s*\{([^}]*)\}\s*\]/g;
  const parts = [];
  let m;
  while ((m = elementRe.exec(nodeMatch[1])) !== null) {
    const pathData = elementToPath(m[1], parseAttrs(m[2]));
    if (pathData) parts.push(pathData);
  }
  if (parts.length === 0) fail('no path elements parsed for ' + name);
  // Each Lucide element is a standalone <path>/<shape>. When flattened into one
  // Slint Path command string, a later element starting with a relative command
  // (e.g. lowercase m) would otherwise resolve against the previous element's
  // end point and drift outside the 24x24 viewbox. Resetting the current point
  // to the origin with an absolute move-to keeps standalone semantics.
  return parts.join(' M 0 0 ');
}

const L = [];
L.push('// SPDX-License-Identifier: GPL-3.0-or-later');
L.push('// License: GNU GPLv3 or later. See the license file in the project root for more information.');
L.push('// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.');
L.push('//');
L.push('// Generated from node_modules/@lucide/vue by scripts/build-slint-icons.mjs. DO NOT EDIT.');
L.push('// Icon path data from Lucide (ISC License).');
L.push('');
L.push('export global Icons {');
let written = 0;
for (const name of ICON_NAMES) {
  const d = buildIconPath(name);
  if (d === null) continue;
  L.push('    out property <string> ' + name + ': "' + d + '";');
  written += 1;
}
L.push('}');
L.push('');

const target = path.join(OUT_DIR, 'src-tauri/ui/icons.slint');
mkdirSync(path.dirname(target), { recursive: true });
writeFileSync(target, L.join('\n'), 'utf8');
console.log('SLINT_ICONS_OK icons=' + written);
