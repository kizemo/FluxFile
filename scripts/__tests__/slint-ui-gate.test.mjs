// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
//
// Batch 175: the Slint UI gate must be able to go red. Every case below feeds a
// deliberately broken copy of the Slint sources into the checker and expects a
// complaint about the TextInput escape scope rule (check 9).

import { readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { describe, expect, it } from 'vitest';

import { ROOT, maskSlint, runSlintUiChecks, textInputEscapeErrors } from '../verify-slint-ui.mjs';

function collectSlintSources() {
  const files = [];
  const walk = (dir) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, entry.name);
      if (entry.isDirectory()) walk(full);
      else if (entry.name.endsWith('.slint')) {
        files.push({
          path: path.relative(ROOT, full).replace(/\\/g, '/'),
          source: readFileSync(full, 'utf8'),
        });
      }
    }
  };
  walk(path.join(ROOT, 'src-tauri/ui'));
  return files;
}

const files = collectSlintSources();

function mutate(target, transform) {
  return files.map(file => (file.path === target ? { ...file, source: transform(file.source) } : file));
}

describe('Slint UI gate: TextInput escape scopes', () => {
  it('agrees with the committed Slint sources', () => {
    const { errors, info } = runSlintUiChecks();
    expect(errors).toEqual([]);
    expect(info.files).toBe(52);
    expect(info.components).toBe(41);
    expect(info.icons).toBe(43);
  });

  it('accepts every TextInput that sits in a FocusScope handling Escape', () => {
    expect(textInputEscapeErrors(files)).toEqual([]);
  });

  it('fails when the FocusScope wrapper is replaced by a plain Rectangle', () => {
    const target = 'src-tauri/ui/components/modal-dialog.slint';
    const mutated = mutate(target, source => source.replace('FocusScope {', 'Rectangle {'));
    const errors = textInputEscapeErrors(mutated);
    expect(errors).toHaveLength(1);
    expect(errors[0]).toContain(target);
    expect(errors[0]).toContain('TextInput must sit inside a FocusScope');
  });

  it('fails when the Escape branch is gone', () => {
    const target = 'src-tauri/ui/components/remote-name-dialog.slint';
    const mutated = mutate(target, source =>
      source.replace('event.text == Key.Escape', 'event.text == Key.Return'),
    );
    const errors = textInputEscapeErrors(mutated);
    expect(errors).toHaveLength(1);
    expect(errors[0]).toContain(target);
  });

  it('fails when the Escape branch calls something that is not a cancel callback', () => {
    const target = 'src-tauri/ui/components/network-mount-dialog.slint';
    const mutated = mutate(target, source => source.replaceAll('root.form-cancel();', 'root.form-save();'));
    const errors = textInputEscapeErrors(mutated);
    expect(errors).toHaveLength(5);
    expect(errors.every(message => message.includes(target))).toBe(true);
  });

  it('fails when a new unwrapped TextInput is added to a dialog', () => {
    const target = 'src-tauri/ui/components/remote-connection-form.slint';
    const mutated = mutate(target, source =>
      source.replace(/\n}\s*$/, '\n    bare-input := TextInput {\n    }\n}\n'),
    );
    const errors = textInputEscapeErrors(mutated);
    expect(errors).toHaveLength(1);
    expect(errors[0]).toContain(target);
  });

  it('does not accept a FocusScope hidden in a comment', () => {
    const target = 'src-tauri/ui/components/remote-name-dialog.slint';
    const mutated = mutate(target, source =>
      source
        .replace('FocusScope {', 'Rectangle {')
        .replace(
          /\n}\s*$/,
          '\n    // FocusScope { key-pressed(event) => { if (event.text == Key.Escape) { root.name-cancelled(); return accept; } return reject; } }\n}\n',
        ),
    );
    const errors = textInputEscapeErrors(mutated);
    expect(errors).toHaveLength(1);
    expect(errors[0]).toContain(target);
  });

  it('keeps braces inside strings and comments out of the block scanner', () => {
    const sample = 'a // b { c\n d "e { f"\n';
    const masked = maskSlint(sample);
    expect(masked.length).toBe(sample.length);
    expect(/\{/.test(masked)).toBe(false);
    expect(masked.split('\n')).toHaveLength(sample.split('\n').length);
  });

  it('ignores a TextInput that only appears inside a string literal', () => {
    const target = 'src-tauri/ui/components/remote-name-dialog.slint';
    const mutated = mutate(target, source =>
      source.replace(/\n}\s*$/, '\n    Label { text: "TextInput { }"; }\n}\n'),
    );
    expect(textInputEscapeErrors(mutated)).toEqual([]);
  });
});
