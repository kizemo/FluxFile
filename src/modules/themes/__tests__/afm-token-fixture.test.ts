// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import path from 'node:path';

const ROOT = process.cwd();

function readRepo(...seg: string[]): string {
  return readFileSync(path.join(ROOT, ...seg), 'utf8');
}

const fixture = JSON.parse(readRepo('src', 'modules', 'themes', '__tests__', 'fixtures', 'afm-theme-values-4.0.6.json')) as {
  root: Record<string, string>;
  dark: Record<string, string>;
  themes: Record<string, Record<string, string>>;
};

function cssBlock(css: string, sel: string): Record<string, string> {
  const re = new RegExp('(^|\\n)' + sel.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '\\s*\\{([\\s\\S]*?)\\n\\}');
  const m = re.exec(css);
  if (!m) throw new Error('css block not found: ' + sel);
  const out: Record<string, string> = {};
  const dre = /(--[a-z0-9-]+):\s*([^;]+);/g;
  let d;
  while ((d = dre.exec(m[2]))) out[d[1]] = d[2].replace(/\s+/g, ' ').trim();
  return out;
}

function tsRecord(ts: string, constName: string): Record<string, string> {
  const re = new RegExp('export const ' + constName + '[^=]*=\\s*\\{([\\s\\S]*?)\\n\\};');
  const m = re.exec(ts);
  if (!m) throw new Error('ts record not found: ' + constName);
  const out: Record<string, string> = {};
  const ere = /'(--[a-z0-9-]+)':\s*'([^']*)'/g;
  let e;
  while ((e = ere.exec(m[1]))) out[e[1]] = e[2];
  return out;
}

const VIVID_EXTRA: Record<string, Record<string, string>> = {
  'afm-vivid-light': {
    '--vivid-cycle-1': '172 100% 38%',
    '--vivid-cycle-2': '349 100% 68%',
    '--vivid-cycle-3': '42 100% 62%',
  },
};
const TS_CONST: Record<string, string> = {
  'afm-warm-light': 'AFM_WARM_LIGHT_VARIABLES',
  'afm-warm-dark': 'AFM_WARM_DARK_VARIABLES',
  'afm-vivid-light': 'AFM_VIVID_LIGHT_VARIABLES',
  'afm-cool-light': 'AFM_COOL_LIGHT_VARIABLES',
};

describe('token fixture equality (zero visual diff)', () => {
  it('tokens.css :root equals fixture.root', () => {
    const css = readRepo('src', 'styles', 'tokens.css');
    expect(cssBlock(css, ':root')).toEqual(fixture.root);
  });
  it('tokens.css .dark equals fixture.dark', () => {
    const css = readRepo('src', 'styles', 'tokens.css');
    expect(cssBlock(css, '.dark')).toEqual(fixture.dark);
  });

  for (const [id, constName] of Object.entries(TS_CONST)) {
    it(`generated ${id} equals fixture.themes.${id}`, () => {
      const ts = readRepo('src', 'modules', 'themes', 'afm-themes.generated.ts');
      const record = tsRecord(ts, constName);
      const expected = { ...fixture.themes[id] };
      Object.assign(expected, VIVID_EXTRA[id]);
      expect(record).toEqual(expected);
    });
  }
});
