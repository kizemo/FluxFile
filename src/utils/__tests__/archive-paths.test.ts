// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import {
  buildArchivePath,
  getArchiveDisplayName,
  getArchiveFileName,
  getArchiveParentPath,
  getArchiveRootPath,
  isArchiveLocationPath,
  isArchivePath,
  parseArchivePath,
  splitArchiveCandidate,
} from '@/utils/archive-paths';

// FORK-MODIFICATION 2026-12-19（批次 90）：归档路径协议单测。
// FORK-MODIFICATION 2026-12-22（批次 110）：协议从 `sfm://archive/<包>::<包内>`
// 换成「归档本机路径 + 包内路径」的普通写法（`C:/Data/books.zip/docs/ch1`）。
describe('archive paths', () => {
  it('recognizes paths that point at a browsable archive', () => {
    expect(isArchivePath('C:/Data/a.zip/')).toBe(true);
    expect(isArchivePath('C:/Data/a.zip')).toBe(true);
    expect(isArchivePath('C:/Data/a.zip/docs/readme')).toBe(true);
    expect(isArchivePath('//server/share/a.zip/docs')).toBe(true);
    expect(isArchivePath('ftp://c/file.zip')).toBe(false);
    expect(isArchivePath('shell:MyComputerFolder')).toBe(false);
    expect(isArchivePath('C:/Data/a.zip.bak')).toBe(false);
    expect(isArchivePath('C:/Data/books')).toBe(false);
  });

  it('tells archive locations apart from plain archive files', () => {
    expect(isArchiveLocationPath('C:/Data/a.zip/')).toBe(true);
    expect(isArchiveLocationPath('C:/Data/a.zip/docs/readme')).toBe(true);
    // 裸的本机压缩包**不是**「已经在归档里」—— 双击它应当用默认程序打开，
    // 右键也应当允许改名 / 删除。
    expect(isArchiveLocationPath('C:/Data/a.zip')).toBe(false);
    expect(isArchiveLocationPath('ftp://c/file.zip')).toBe(false);
  });

  it('splits at the first browsable archive segment', () => {
    expect(splitArchiveCandidate('C:/Data/a.zip/docs/readme')).toEqual({
      archivePath: 'C:/Data/a.zip',
      innerPath: 'docs/readme',
    });
    expect(splitArchiveCandidate('C:/Data/a.zip')).toEqual({
      archivePath: 'C:/Data/a.zip',
      innerPath: '',
    });
    expect(splitArchiveCandidate('C:/Data/a.zip/')).toEqual({
      archivePath: 'C:/Data/a.zip',
      innerPath: '',
    });
    expect(splitArchiveCandidate('C:/Data/notes.txt')).toBeNull();
    expect(splitArchiveCandidate('ftp://c/file.zip')).toBeNull();
    expect(splitArchiveCandidate('shell:MyComputerFolder')).toBeNull();
    expect(splitArchiveCandidate('')).toBeNull();
  });

  it('round-trips root and nested paths', () => {
    const root = buildArchivePath('C:\\Data\\books.zip');

    expect(root).toBe('C:/Data/books.zip/');
    expect(parseArchivePath(root)).toEqual({
      archivePath: 'C:/Data/books.zip',
      innerPath: '',
    });

    const nested = buildArchivePath('C:/Data/books.zip', '/docs//ch1/./page.txt');

    expect(nested).toBe('C:/Data/books.zip/docs/ch1/page.txt');
    expect(parseArchivePath(nested)).toEqual({
      archivePath: 'C:/Data/books.zip',
      innerPath: 'docs/ch1/page.txt',
    });
  });

  it('treats a path without inner path as the archive root', () => {
    expect(parseArchivePath('C:/Data/books.zip/')).toEqual({
      archivePath: 'C:/Data/books.zip',
      innerPath: '',
    });
  });

  it('rejects malformed paths and unsafe inner segments', () => {
    expect(parseArchivePath('C:/Data/books.zip/../evil')).toBeNull();
    expect(parseArchivePath('C:/Data/books.zip/docs/../evil')).toBeNull();
    expect(parseArchivePath('C:/Data/books.zip/C:/evil')).toBeNull();
    expect(parseArchivePath('not-an-archive')).toBeNull();
    expect(buildArchivePath('C:/Data/books.zip', '../evil'))
      .toBe('C:/Data/books.zip/');
    expect(getArchiveRootPath('C:/Data/books.zip'))
      .toBe('C:/Data/books.zip/');
  });

  it('walks up inner levels, then back to the archive directory', () => {
    const nested = 'C:/Data/books.zip/docs/ch1/page.txt';

    expect(getArchiveParentPath(nested)).toBe('C:/Data/books.zip/docs/ch1');
    expect(getArchiveParentPath('C:/Data/books.zip/docs/ch1'))
      .toBe('C:/Data/books.zip/docs');
    expect(getArchiveParentPath('C:/Data/books.zip/docs'))
      .toBe('C:/Data/books.zip/');
    expect(getArchiveParentPath('C:/Data/books.zip/')).toBe('C:/Data');
    expect(getArchiveParentPath('C:/books.zip/')).toBe('C:/');
    expect(getArchiveParentPath('D:/books.zip/')).toBe('D:/');
    expect(getArchiveParentPath(buildArchivePath('/a.zip'))).toBe('/');
    expect(getArchiveParentPath(buildArchivePath('//server/share/dir/books.zip')))
      .toBe('//server/share/dir');
    expect(getArchiveParentPath(buildArchivePath('//server/share/books.zip')))
      .toBe('//server/share');
    expect(getArchiveParentPath(buildArchivePath('//server'))).toBeNull();
    expect(getArchiveParentPath('/home/user/books.zip')).toBe('/home/user');
    expect(getArchiveParentPath('C:/a.zip/../x')).toBeNull();
  });

  it('shows the archive file name at the root and the last inner segment inside', () => {
    expect(getArchiveDisplayName('C:/Data/books.zip/')).toBe('books.zip');
    expect(getArchiveDisplayName('C:/Data/books.zip/docs/ch1/page.txt'))
      .toBe('page.txt');
    expect(getArchiveDisplayName('C:/Data/books.zip')).toBe('books.zip');
    expect(getArchiveFileName('C:/Data/books.zip/')).toBe('books.zip');
    expect(getArchiveFileName('C:/Data/books.zip/docs/page.txt')).toBe('books.zip');
    expect(getArchiveFileName('not-an-archive')).toBe('');
  });
});
