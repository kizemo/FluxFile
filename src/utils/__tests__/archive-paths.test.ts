// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import {
  ARCHIVE_SCHEME,
  buildArchivePath,
  getArchiveDisplayName,
  getArchiveFileName,
  getArchiveParentPath,
  getArchiveRootPath,
  isArchivePath,
  parseArchivePath,
} from '@/utils/archive-paths';

// FORK-MODIFICATION 2026-12-19（批次 90）：归档路径协议单测。
describe('archive paths', () => {
  it('recognizes only the archive scheme', () => {
    expect(isArchivePath(ARCHIVE_SCHEME)).toBe(true);
    expect(isArchivePath('sfm://archive/C:/Data/a.zip::')).toBe(true);
    expect(isArchivePath('sfm://remote/c/file.zip')).toBe(false);
    expect(isArchivePath('sfm://archivex/c/file.zip')).toBe(false);
    expect(isArchivePath('SFM://ARCHIVE/C:/Data/a.zip::')).toBe(false);
    expect(isArchivePath('C:/Data/a.zip')).toBe(false);
  });

  it('round-trips root and nested paths', () => {
    const root = buildArchivePath('C:\\Data\\books.zip');

    expect(root).toBe('sfm://archive/C:/Data/books.zip::');
    expect(parseArchivePath(root)).toEqual({
      archivePath: 'C:/Data/books.zip',
      innerPath: '',
    });

    const nested = buildArchivePath('C:/Data/books.zip', '/docs//ch1/./page.txt');

    expect(nested).toBe('sfm://archive/C:/Data/books.zip::docs/ch1/page.txt');
    expect(parseArchivePath(nested)).toEqual({
      archivePath: 'C:/Data/books.zip',
      innerPath: 'docs/ch1/page.txt',
    });
  });

  it('treats a path without inner separator as the archive root', () => {
    expect(parseArchivePath('sfm://archive/C:/Data/books.zip')).toEqual({
      archivePath: 'C:/Data/books.zip',
      innerPath: '',
    });
  });

  it('rejects malformed paths and unsafe inner segments', () => {
    expect(parseArchivePath('C:/Data/books.zip')).toBeNull();
    expect(parseArchivePath('sfm://archive/::')).toBeNull();
    expect(parseArchivePath('sfm://archive/C:/Data/books.zip::../evil')).toBeNull();
    expect(parseArchivePath('sfm://archive/C:/Data/books.zip::docs/../evil')).toBeNull();
    expect(parseArchivePath('sfm://archive/C:/Data/books.zip::C:/evil')).toBeNull();
    expect(buildArchivePath('C:/Data/books.zip', '../evil'))
      .toBe('sfm://archive/C:/Data/books.zip::');
    expect(getArchiveRootPath('C:/Data/books.zip'))
      .toBe('sfm://archive/C:/Data/books.zip::');
  });

  it('walks up inner levels, then back to the archive directory', () => {
    const nested = 'sfm://archive/C:/Data/books.zip::docs/ch1/page.txt';

    expect(getArchiveParentPath(nested)).toBe('sfm://archive/C:/Data/books.zip::docs/ch1');
    expect(getArchiveParentPath('sfm://archive/C:/Data/books.zip::docs/ch1'))
      .toBe('sfm://archive/C:/Data/books.zip::docs');
    expect(getArchiveParentPath('sfm://archive/C:/Data/books.zip::docs'))
      .toBe('sfm://archive/C:/Data/books.zip::');
    expect(getArchiveParentPath('sfm://archive/C:/Data/books.zip::')).toBe('C:/Data');
    expect(getArchiveParentPath('sfm://archive/C:/books.zip::')).toBe('C:/');
    expect(getArchiveParentPath('sfm://archive/D:/books.zip::')).toBe('D:/');
    expect(getArchiveParentPath(buildArchivePath('/a.zip'))).toBe('/');
    expect(getArchiveParentPath(buildArchivePath('//server/share/dir/books.zip')))
      .toBe('//server/share/dir');
    expect(getArchiveParentPath(buildArchivePath('//server/share/books.zip')))
      .toBe('//server/share');
    expect(getArchiveParentPath(buildArchivePath('//server'))).toBeNull();
    expect(getArchiveParentPath('/home/user/books.zip')).toBeNull();
    expect(getArchiveParentPath('sfm://archive/C:/a.zip::../x')).toBeNull();
  });

  it('shows the archive file name at the root and the last inner segment inside', () => {
    expect(getArchiveDisplayName('sfm://archive/C:/Data/books.zip::')).toBe('books.zip');
    expect(getArchiveDisplayName('sfm://archive/C:/Data/books.zip::docs/ch1/page.txt'))
      .toBe('page.txt');
    expect(getArchiveDisplayName('C:/Data/books.zip')).toBe('');
    expect(getArchiveFileName('sfm://archive/C:/Data/books.zip::')).toBe('books.zip');
    expect(getArchiveFileName('sfm://archive/C:/Data/books.zip::docs/page.txt')).toBe('books.zip');
    expect(getArchiveFileName('not-an-archive')).toBe('');
  });
});
