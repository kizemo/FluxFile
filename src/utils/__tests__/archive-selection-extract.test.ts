// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import { resolveArchiveSelectionExtractRequest } from '@/utils/archive-selection-extract';

// FORK-MODIFICATION 2026-12-22（批次 110）：归档路径协议从
// `sfm://archive/<包>::<包内路径>` 换成 `<包本机路径>/<包内路径>`，
// 这里的夹具路径也跟着换（不再有 `::` 分隔符）。

const ARCHIVE = 'C:/Users/Duanyi/fixture/search.zip/';

function entry(name: string, innerPath: string, archive = ARCHIVE) {
  return {
    name,
    path: `${archive}${innerPath}`,
  };
}

describe('resolveArchiveSelectionExtractRequest', () => {
  it('collects inner paths for a single archive entry', () => {
    const request = resolveArchiveSelectionExtractRequest([entry('readme.txt', 'docs/readme.txt')]);

    expect(request).toEqual({
      archivePath: 'C:/Users/Duanyi/fixture/search.zip',
      innerPaths: ['docs/readme.txt'],
      displayName: 'readme.txt',
    });
  });

  it('keeps files and directories from the same archive together', () => {
    const request = resolveArchiveSelectionExtractRequest([
      entry('readme.txt', 'docs/readme.txt'),
      entry('docs', 'docs'),
      entry('readme.txt', 'docs/readme.txt'),
    ]);

    expect(request?.innerPaths).toEqual(['docs/readme.txt', 'docs']);
    expect(request?.displayName).toBe('readme.txt, docs, readme.txt');
  });

  it('returns null for empty selections, local entries and archive roots', () => {
    expect(resolveArchiveSelectionExtractRequest([])).toBeNull();
    expect(resolveArchiveSelectionExtractRequest([{
      name: 'a.txt',
      path: 'C:/a.txt',
    }])).toBeNull();
    expect(resolveArchiveSelectionExtractRequest([{
      name: 'search.zip',
      path: ARCHIVE,
    }])).toBeNull();
  });

  it('returns null when entries come from different archives', () => {
    const other = 'C:/Users/Duanyi/fixture/sizes.zip/';

    expect(resolveArchiveSelectionExtractRequest([
      entry('readme.txt', 'docs/readme.txt'),
      entry('root.bin', 'root.bin', other),
    ])).toBeNull();
  });

  it('compares drive letters case-insensitively', () => {
    const lower = 'c:/users/duanyi/fixture/search.zip/';
    const request = resolveArchiveSelectionExtractRequest([
      entry('readme.txt', 'docs/readme.txt'),
      entry('guide.txt', 'docs/guide.txt', lower),
    ]);

    expect(request?.archivePath).toBe('C:/Users/Duanyi/fixture/search.zip');
    expect(request?.innerPaths).toEqual(['docs/readme.txt', 'docs/guide.txt']);
  });
});
