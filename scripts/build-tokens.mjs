import StyleDictionary from 'style-dictionary';
import { writeFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const ROOT = path.resolve(fileURLToPath(new URL('..', import.meta.url)));
const args = process.argv.slice(2);
const oi = args.indexOf('--out-dir');
const OUT = oi >= 0 ? path.resolve(args[oi + 1]) : ROOT;

const sd = new StyleDictionary({
  source: [ROOT + '/docs/brand/tokens/core.json', ROOT + '/docs/brand/tokens/themes/*.json'],
  platforms: { css: {} },
});
const tree = await sd.exportPlatform('css');

function collect(node, acc) {
  if (node && typeof node === 'object') {
    if (node.$value !== undefined && Array.isArray(node.path)) {
      acc.push(node);
      return;
    }
    for (const k of Object.keys(node)) {
      collect(node[k], acc);
    }
  }
}
function leaves(groupPath) {
  let n = tree;
  for (const seg of groupPath) {
    n = n[seg];
    if (!n) throw new Error('group missing: ' + groupPath.join('.'));
  }
  const acc = [];
  collect(n, acc);
  return acc;
}
const pct = a => Number((a * 100).toFixed(4));
function serialize(t) {
  const v = t.$value;
  if (t.$type === 'color') {
    const [h, s, l] = v.components;
    let out = `${h} ${s}% ${l}%`;
    if (v.alpha !== undefined) out += ` / ${pct(v.alpha)}%`;
    return out;
  }
  if (t.$type === 'dimension') return `${v.value}${v.unit}`;
  return String(v);
}
function cssBlock(selector, groupPath) {
  const lines = leaves(groupPath).map(t => `  --${t.name}: ${serialize(t)};`);
  return `${selector} {\n${lines.join('\n')}\n}\n`;
}

const cssHeader = '/* Generated from docs/brand/tokens by scripts/build-tokens.mjs. DO NOT EDIT. */\n';
const tokensCss = cssHeader + cssBlock(':root', ['themes', 'base-light']) + '\n' + cssBlock('.dark', ['themes', 'base-dark']);
mkdirSync(OUT + '/src/styles', { recursive: true });
writeFileSync(OUT + '/src/styles/tokens.css', tokensCss);

const TS_MAP = {
  'afm-warm-light': 'AFM_WARM_LIGHT_VARIABLES',
  'afm-warm-dark': 'AFM_WARM_DARK_VARIABLES',
  'afm-vivid-light': 'AFM_VIVID_LIGHT_VARIABLES',
  'afm-cool-light': 'AFM_COOL_LIGHT_VARIABLES',
  // FORK-MODIFICATION 2026-12-22（第 5 套 AFM 主题 · 柔光通透）：新主题排在最后。
  'afm-soft-light': 'AFM_SOFT_LIGHT_VARIABLES',
};
const licenseHeader = '// SPDX-License-Identifier: GPL-3.0-or-later\n'
  + '// License: GNU GPLv3 or later. See the license file in the project root for more information.\n'
  + '// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.\n'
  + '\n';
const tsHeader = licenseHeader + '// Generated from docs/brand/tokens by scripts/build-tokens.mjs. DO NOT EDIT.\n';
let ts = tsHeader;
const TS_MAP_KEYS = Object.keys(TS_MAP);
for (const [id, constName] of Object.entries(TS_MAP)) {
  const entries = leaves(['themes', id]).map(t => `  '--${t.name}': '${serialize(t)}',`);
  ts += `export const ${constName}: Record<\`--\${string}\`, string> = {\n${entries.join('\n')}\n};\n`;
  // 只有最后一个主题后面不加空行：文件尾部多出一个换行会让 gate1 的字节比对失败。
  if (id !== TS_MAP_KEYS[TS_MAP_KEYS.length - 1]) ts += '\n';
}
mkdirSync(OUT + '/src/modules/themes', { recursive: true });
writeFileSync(OUT + '/src/modules/themes/afm-themes.generated.ts', ts);
console.log('TOKENS_OK root=' + leaves(['themes', 'base-light']).length + ' dark=' + leaves(['themes', 'base-dark']).length);
