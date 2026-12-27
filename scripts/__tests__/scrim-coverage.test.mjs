// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
//
// Batch 142: the gate itself must be able to go red. Every check below feeds a
// deliberately broken copy of the sources or of the spec into the checker and
// expects a complaint.

import { readFileSync } from 'node:fs';
import path from 'node:path';
import { describe, expect, it } from 'vitest';

import {
  ROOT,
  SPEC_PATH,
  collectSlintFiles,
  countTouchAreas,
  parseInventory,
  runScrimChecks,
} from '../verify-scrim-coverage.mjs';

const specSource = readFileSync(path.join(ROOT, SPEC_PATH), 'utf8');
const files = collectSlintFiles();

function replaceFile(target, transform) {
  return files.map(file => (file.path === target ? { ...file, source: transform(file.source) } : file));
}

function codesOf(result) {
  return result.errors.map(error => error.code);
}

describe('scrim coverage gate', () => {
  it('agrees with the committed spec and the Slint sources', () => {
    const { errors, info } = runScrimChecks({ specSource, files });
    expect(errors).toEqual([]);
    expect(info.files).toBe(35);
    expect(info.touchareas).toBe(100);
    expect(info.shellElements).toBe(13);
    expect(info.railWidth).toBe(54);
    expect(info.rightEdge).toBe(138);
  });

  it('fails when a third scrim band is added', () => {
    const mutated = replaceFile('src-tauri/ui/app-shell.slint', source =>
      source.replace(
        '            // The window toolbar, next to the rail.',
        [
          '            TouchArea {',
          '                x: 0;',
          '                y: 0;',
          '                width: 10px;',
          '                height: 10px;',
          '            }',
          '',
          '            // The window toolbar, next to the rail.',
        ].join('\n'),
      ),
    );
    const { errors } = runScrimChecks({ specSource, files: mutated });
    expect(codesOf({ errors })).toContain('C1');
  });

  it('fails when the spec falls back to the stale 42px rail band', () => {
    const mutatedSpec = specSource.replace('[0, 54]', '[0, 42]');
    expect(mutatedSpec).not.toBe(specSource);
    const { errors } = runScrimChecks({ specSource: mutatedSpec, files });
    expect(codesOf({ errors })).toContain('C4');
  });

  it('fails when a rule of 6.12.2 stops naming the rail width', () => {
    const mutatedSpec = specSource.replace('`x < root.sidebar-width`，即折叠态', '`x < 42`，即折叠态');
    expect(mutatedSpec).not.toBe(specSource);
    const { errors } = runScrimChecks({ specSource: mutatedSpec, files });
    expect(codesOf({ errors })).toContain('C5');
  });

  it('fails when a new clickable element is not registered in 6.12.7', () => {
    const mutated = replaceFile('src-tauri/ui/components/nav-sidebar.slint', source =>
      source.replace(/\n}\s*$/, '\n    extra-area := TouchArea {\n        clicked => {}\n    }\n}\n'),
    );
    const { errors } = runScrimChecks({ specSource, files: mutated });
    expect(codesOf({ errors })).toContain('C7');
    expect(errors.some(error => error.message.includes('nav-sidebar.slint'))).toBe(true);
  });

  it('fails when the inventory counts drift away from the source', () => {
    const mutatedSpec = specSource.replace(
      '| `src-tauri/ui/components/window-toolbar.slint` | 3 |',
      '| `src-tauri/ui/components/window-toolbar.slint` | 4 |',
    );
    expect(mutatedSpec).not.toBe(specSource);
    const { errors } = runScrimChecks({ specSource: mutatedSpec, files });
    expect(codesOf({ errors })).toContain('C7');
  });

  it('fails when an inventory row points at a row that does not exist', () => {
    const mutatedSpec = specSource.replace('§6.12.3 #7-#13', '§6.12.3 #7-#99');
    expect(mutatedSpec).not.toBe(specSource);
    const { errors } = runScrimChecks({ specSource: mutatedSpec, files });
    expect(codesOf({ errors })).toContain('C8');
  });

  it('counts TouchArea declarations and ignores prose', () => {
    expect(countTouchAreas('TouchArea {\n}')).toBe(1);
    expect(countTouchAreas('// TouchArea {\n')).toBe(0);
    expect(countTouchAreas('ta := TouchArea {')).toBe(1);
  });

  it('reports a missing machine inventory', () => {
    expect(parseInventory('no markers here')).toBeNull();
    expect(parseInventory(specSource)?.size).toBe(35);
  });
});
