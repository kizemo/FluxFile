// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// Generates src-tauri/ui/theme.slint from the DTCG token source
// (docs/brand/tokens/core.json + docs/brand/tokens/themes/*.json).
//
// Slint has no hsl() colour literal, so every resolved colour is quantised to
// 8-bit sRGB hex. Colours with alpha are emitted as #rrggbbaa (alpha last).
// Palette layering mirrors the CSS cascade:
//   base-light = base-light
//   base-dark  = base-light overlaid with base-dark
//   afm-*      = baseTheme (light -> base-light, dark -> base-dark) overlaid with the AFM overrides
// scripts/verify-tokens.mjs gate 7 converts src/styles/tokens.css + afm-themes.generated.ts
// back to hex with the same formula and compares every token value.

import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const ROOT = path.resolve(fileURLToPath(new URL('..', import.meta.url)));
const argv = process.argv.slice(2);
const outDirIndex = argv.indexOf('--out-dir');
const OUT_DIR = outDirIndex !== -1 && argv[outDirIndex + 1]
  ? path.resolve(argv[outDirIndex + 1])
  : ROOT;

const fail = (msg) => {
  console.error('SLINT_TOKENS_FAIL: ' + msg);
  process.exit(1);
};

const readJson = rel => JSON.parse(readFileSync(path.join(ROOT, rel), 'utf8'));

const THEME_FILES = [
  ['base-light', 'docs/brand/tokens/themes/base-light.json'],
  ['base-dark', 'docs/brand/tokens/themes/base-dark.json'],
  ['afm-warm-light', 'docs/brand/tokens/themes/afm-warm-light.json'],
  ['afm-warm-dark', 'docs/brand/tokens/themes/afm-warm-dark.json'],
  ['afm-vivid-light', 'docs/brand/tokens/themes/afm-vivid-light.json'],
  ['afm-cool-light', 'docs/brand/tokens/themes/afm-cool-light.json'],
  ['afm-soft-light', 'docs/brand/tokens/themes/afm-soft-light.json'],
];
const AFM_BASE = {
  'afm-warm-light': 'light',
  'afm-warm-dark': 'dark',
  'afm-vivid-light': 'light',
  'afm-cool-light': 'light',
  'afm-soft-light': 'light',
};

const core = readJson('docs/brand/tokens/core.json').core;
const themeRaw = {};
for (const [id, rel] of THEME_FILES) {
  const json = readJson(rel);
  if (!json.themes || !json.themes[id]) fail('missing theme ' + id + ' in ' + rel);
  themeRaw[id] = json.themes[id];
}
const registry = readFileSync(path.join(ROOT, 'src/modules/themes/registry.ts'), 'utf8');
const defaultMatch = registry.match(/DEFAULT_THEME_ID[^=]*=\s*'([^']+)'/);
if (!defaultMatch) fail('cannot read DEFAULT_THEME_ID from registry.ts');
const DEFAULT_THEME_ID = defaultMatch[1];

function resolveValue(value, themeId, depth = 0) {
  if (depth > 12) fail('alias cycle while resolving value in ' + themeId);
  if (typeof value !== 'string') return value;
  if (!value.startsWith('{') || !value.endsWith('}')) return value;
  const inner = value.slice(1, -1);
  const parts = inner.split('.');
  if (parts[0] === 'core') {
    let node = core;
    for (const key of parts.slice(1)) {
      if (node === undefined || node === null) fail('unknown core alias ' + inner);
      node = node[key];
    }
    if (node && typeof node === 'object' && '$value' in node) node = node.$value;
    return resolveValue(node, themeId, depth + 1);
  }
  if (parts[0] === 'themes') {
    const targetId = parts[1];
    const tokenName = parts.slice(2).join('.');
    const target = themeRaw[targetId] && themeRaw[targetId][tokenName];
    if (!target) fail('unknown theme alias ' + inner);
    return resolveValue(target.$value, targetId, depth + 1);
  }
  return fail('unsupported alias ' + inner);
}

function hslToRgb(h, s, l) {
  const c = (1 - Math.abs(2 * l - 1)) * s;
  const hp = h / 60;
  const x = c * (1 - Math.abs(hp % 2 - 1));
  let r = 0;
  let g = 0;
  let b = 0;
  if (hp < 1) {
    r = c;
    g = x;
  }
  else if (hp < 2) {
    r = x;
    g = c;
  }
  else if (hp < 3) {
    g = c;
    b = x;
  }
  else if (hp < 4) {
    g = x;
    b = c;
  }
  else if (hp < 5) {
    r = x;
    b = c;
  }
  else {
    r = c;
    b = x;
  }
  const m = l - c / 2;
  return [r + m, g + m, b + m];
}

const channelByte = channel => Math.max(0, Math.min(255, Math.round(channel * 255)));
const byteHex = value => value.toString(16).padStart(2, '0');

function colorToHex(value, label) {
  if (!value || typeof value !== 'object' || !Array.isArray(value.components)) {
    fail('unsupported colour value at ' + label + ': ' + JSON.stringify(value));
  }
  const [h, s, l] = value.components;
  const rgb = hslToRgb(h, s / 100, l / 100);
  let hex = '#' + rgb.map(channel => byteHex(channelByte(channel))).join('');
  if (value.alpha !== undefined && value.alpha !== null && value.alpha < 1) {
    const alpha = value.alpha <= 1 ? value.alpha : value.alpha / 100;
    hex += byteHex(channelByte(alpha));
  }
  return hex;
}

const themeIds = THEME_FILES.map(entry => entry[0]);
const ownColors = {};
for (const id of themeIds) {
  const colors = {};
  for (const [name, token] of Object.entries(themeRaw[id])) {
    if (token.$type !== 'color') continue;
    colors[name] = colorToHex(resolveValue(token.$value, id), id + '.' + name);
  }
  ownColors[id] = colors;
}

const palettes = {};
palettes['base-light'] = { ...ownColors['base-light'] };
palettes['base-dark'] = { ...palettes['base-light'], ...ownColors['base-dark'] };
for (const id of Object.keys(AFM_BASE)) {
  const base = AFM_BASE[id] === 'dark' ? palettes['base-dark'] : palettes['base-light'];
  palettes[id] = { ...base, ...ownColors[id] };
}

const fields = [];
const seenFields = new Set();
const firstValue = {};
for (const id of themeIds) {
  for (const name of Object.keys(ownColors[id])) {
    if (!(name in firstValue)) firstValue[name] = ownColors[id][name];
    if (!seenFields.has(name)) {
      seenFields.add(name);
      fields.push(name);
    }
  }
}
for (const id of themeIds) {
  for (const name of fields) {
    if (!(name in palettes[id])) palettes[id][name] = firstValue[name];
  }
}

// Derived selection colours. The original file-browser list paints a selected
// row with `hsl(var(--primary) / 12%)` plus a 1px `hsl(var(--primary) / 40%)`
// inset ring
// (src/modules/navigator/components/file-browser/file-browser-list-view.vue:1130).
// Slint has no per-slot alpha syntax, so bake the alpha into the 8-digit hex
// (#rrggbbaa) the renderer already understands; the value stays straight
// (non-premultiplied) alpha, exactly like the CSS `hsl() / N%` it mirrors.
const DERIVED_ALPHA = [
  ['state-selected-fill', 'primary', 0.12],
  ['state-selected-outline', 'primary', 0.4],
  // Grid cards (src/modules/navigator/components/file-browser/
  // file-browser-grid-card.vue): selected fill `primary / 20%` + 2px inset
  // ring `primary / 60%`, hover tint `foreground / 5%`.
  ['grid-selected-fill', 'primary', 0.2],
  ['grid-selected-outline', 'primary', 0.6],
  ['grid-hover-fill', 'foreground', 0.05],
  // Grid section bar background `secondary / 50%`.
  ['grid-section-bar', 'secondary', 0.5],
  // Media card bottom overlay: linear-gradient(to top, black / 80%, transparent).
  ['grid-media-overlay-start', 'dark', 0.8],
  ['grid-media-overlay-end', 'dark', 0],
  // Floating surfaces (batch 118). The Vue context menu, dialog and toast card
  // use `backdrop-filter: blur(...)` over a translucent background. Slint 1.16
  // cannot blur what is behind an element, so the floating panels fall back to
  // the tier C skin of the parity spec: a solid semi-transparent surface.
  //   context menu / dialog panel: hsl(var(--popover))  -> overlay-surface
  //   toast card: hsl(var(--background) / 50%)          -> overlay-toast
  //   dialog overlay: rgb(0 0 0 / 60%)                  -> overlay-scrim
  ['overlay-surface', 'popover', 0.92],
  ['overlay-toast', 'background', 0.92],
  ['overlay-scrim', 'dark', 0.6],
];
for (const id of themeIds) {
  for (const [name, src, alpha] of DERIVED_ALPHA) {
    const raw = palettes[id][src];
    if (!raw || !raw.startsWith('#') || (raw.length !== 7 && raw.length !== 9)) {
      fail('cannot derive ' + name + ' from ' + src + ' for ' + id);
    }
    // A source token may carry its own alpha (#rrggbbaa, e.g. the dark theme
    // popover). The derived token replaces that alpha, so keep the RGB part.
    const rgb = raw.slice(0, 7);
    palettes[id][name] = rgb + byteHex(channelByte(alpha));
  }
  for (const [name] of DERIVED_ALPHA) {
    if (!seenFields.has(name)) {
      seenFields.add(name);
      fields.push(name);
    }
  }
}

function resolveToken(themeId, name) {
  const token = themeRaw[themeId] && themeRaw[themeId][name];
  if (!token) return null;
  return resolveValue(token.$value, themeId);
}

function inheritedToken(themeId, name) {
  const own = resolveToken(themeId, name);
  if (own !== null && own !== undefined) return own;
  if (themeId === 'base-dark') return resolveToken('base-light', name);
  if (AFM_BASE[themeId]) {
    const baseId = AFM_BASE[themeId] === 'dark' ? 'base-dark' : 'base-light';
    const base = inheritedToken(baseId, name);
    if (base !== null && base !== undefined) return base;
    return resolveToken('base-light', name);
  }
  return null;
}

function dimToPx(dim, label) {
  if (!dim || typeof dim !== 'object' || dim.value === undefined) {
    fail('unsupported dimension at ' + label + ': ' + JSON.stringify(dim));
  }
  return dim.unit === 'rem' ? dim.value * 16 : dim.value;
}

const isDark = {};
const sidebarLight = {};
const radiusPx = {};
for (const id of themeIds) {
  isDark[id] = id === 'base-dark' || AFM_BASE[id] === 'dark';
  const sidebar = inheritedToken(id, 'surface-sidebar');
  if (!sidebar || !Array.isArray(sidebar.components)) fail('missing surface-sidebar for ' + id);
  sidebarLight[id] = sidebar.components[2] > 50;
  radiusPx[id] = dimToPx(inheritedToken(id, 'radius'), id + '.radius');
}

const num = value => String(Math.round(value * 100) / 100);
const px = value => num(value) + 'px';
const cond = predicate => themeIds.filter(predicate).map(id => 'theme-id == "' + id + '"').join(' || ');
const pick = valueFor => themeIds
  .map(id => 'theme-id == "' + id + '" ? ' + valueFor(id) + ' : ')
  .join('') + valueFor(DEFAULT_THEME_ID);

const L = [];
L.push('// SPDX-License-Identifier: GPL-3.0-or-later');
L.push('// License: GNU GPLv3 or later. See the license file in the project root for more information.');
L.push('// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.');
L.push('//');
L.push('// Generated from docs/brand/tokens by scripts/build-slint-tokens.mjs. DO NOT EDIT.');
L.push('');
L.push('export struct ThemePalette {');
for (const field of fields) L.push('    ' + field + ': color,');
L.push('}');
L.push('');
L.push('export global Themes {');
for (const id of themeIds) {
  L.push('    out property <ThemePalette> ' + id + ': {');
  for (const field of fields) L.push('        ' + field + ': ' + palettes[id][field] + ',');
  L.push('    };');
  L.push('');
}
L.push('}');
L.push('');
L.push('export global Theme {');
L.push('    in-out property <string> theme-id: "' + DEFAULT_THEME_ID + '";');
L.push('    out property <bool> is-dark: ' + cond(id => isDark[id]) + ';');
L.push('    out property <bool> sidebar-light: ' + cond(id => sidebarLight[id]) + ';');
L.push('    out property <length> radius: ' + pick(id => px(radiusPx[id])) + ';');
L.push('    out property <length> radius-sm: ' + pick(id => px(Math.max(0, radiusPx[id] - 4))) + ';');
L.push('    out property <length> radius-md: ' + pick(id => px(Math.max(0, radiusPx[id] - 2))) + ';');
L.push('    out property <length> radius-lg: ' + pick(id => px(radiusPx[id])) + ';');
L.push('    out property <length> radius-xl: ' + pick(id => px(radiusPx[id] + 4)) + ';');
L.push('    out property <ThemePalette> palette: ' + pick(id => 'Themes.' + id) + ';');
L.push('}');
L.push('');

const target = path.join(OUT_DIR, 'src-tauri/ui/theme.slint');
mkdirSync(path.dirname(target), { recursive: true });
writeFileSync(target, L.join('\n'), 'utf8');
console.log('SLINT_TOKENS_OK themes=' + themeIds.length + ' fields=' + fields.length + ' default=' + DEFAULT_THEME_ID);
