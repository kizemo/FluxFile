// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';

const { invokeMock } = vi.hoisted(() => ({
  invokeMock: vi.fn<(command: string, payload: unknown) => Promise<unknown>>(),
}));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: invokeMock,
}));

import {
  resolveNavigableItemTarget,
  resolveWindowsDirectoryShortcutPath,
} from '@/utils/resolve-navigable-item-target';

describe('resolveNavigableItemTarget', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('returns directories as navigable directory targets', async () => {
    await expect(resolveNavigableItemTarget('C:/Users/aleks/Documents', false)).resolves.toEqual({
      targetPath: 'C:/Users/aleks/Documents',
      opensAsFile: false,
    });

    expect(invokeMock).not.toHaveBeenCalled();
  });

  it('returns regular files as file targets after the archive probe finds nothing', async () => {
    invokeMock.mockResolvedValue(null);

    await expect(resolveNavigableItemTarget('C:/Users/aleks/file.txt', true)).resolves.toEqual({
      targetPath: 'C:/Users/aleks/file.txt',
      opensAsFile: true,
    });

    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith('detect_archive_format', {
      path: 'C:/Users/aleks/file.txt',
    });
  });

  it('resolves Windows directory shortcuts to their target directory', async () => {
    invokeMock.mockResolvedValue('C:/Users/aleks/Projects');

    await expect(resolveNavigableItemTarget('C:/Users/aleks/Desktop/Projects.LNK', true)).resolves.toEqual({
      targetPath: 'C:/Users/aleks/Projects',
      opensAsFile: false,
    });

    expect(invokeMock).toHaveBeenCalledWith('resolve_windows_directory_shortcut', {
      path: 'C:/Users/aleks/Desktop/Projects.LNK',
    });
  });

  it('keeps shortcut files as file targets when they do not resolve to directories', async () => {
    invokeMock.mockResolvedValue(null);

    await expect(resolveNavigableItemTarget('C:/Users/aleks/Desktop/Notes.lnk', true)).resolves.toEqual({
      targetPath: 'C:/Users/aleks/Desktop/Notes.lnk',
      opensAsFile: true,
    });

    expect(invokeMock).not.toHaveBeenCalledWith('detect_archive_format', expect.anything());
  });
});

describe('resolveWindowsDirectoryShortcutPath', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('returns null when the backend shortcut resolution call fails', async () => {
    invokeMock.mockRejectedValue(new Error('failure'));

    await expect(resolveWindowsDirectoryShortcutPath('C:/Users/aleks/Desktop/Broken.lnk')).resolves.toBeNull();
  });
});

// FORK-MODIFICATION 2026-12-19（批次 90 / 91）：本地可浏览归档作为归档文件夹打开。
describe('resolveNavigableItemTarget for archives', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('opens local zip files as archive folders without invoking the backend', async () => {
    await expect(resolveNavigableItemTarget('C:\\Users\\demo\\archive.zip', true)).resolves.toEqual({
      targetPath: 'C:/Users/demo/archive.zip/',
      opensAsFile: false,
    });

    expect(invokeMock).not.toHaveBeenCalled();
  });

  it('accepts uppercase zip extensions and ignores archive-named directories', async () => {
    await expect(resolveNavigableItemTarget('C:/Users/demo/ARCHIVE.ZIP', true)).resolves.toEqual({
      targetPath: 'C:/Users/demo/ARCHIVE.ZIP/',
      opensAsFile: false,
    });

    await expect(resolveNavigableItemTarget('C:/Users/demo/folder.zip', false)).resolves.toEqual({
      targetPath: 'C:/Users/demo/folder.zip',
      opensAsFile: false,
    });
  });

  it('opens tar variants, 7z and rar archives as folders', async () => {
    const cases: Array<[string, string]> = [
      ['C:\\Users\\demo\\bundle.tar', 'C:/Users/demo/bundle.tar/'],
      ['C:\\Users\\demo\\bundle.tar.gz', 'C:/Users/demo/bundle.tar.gz/'],
      ['C:\\Users\\demo\\bundle.tgz', 'C:/Users/demo/bundle.tgz/'],
      ['C:\\Users\\demo\\bundle.tar.bz2', 'C:/Users/demo/bundle.tar.bz2/'],
      ['C:\\Users\\demo\\bundle.tar.xz', 'C:/Users/demo/bundle.tar.xz/'],
      ['C:\\Users\\demo\\bundle.7z', 'C:/Users/demo/bundle.7z/'],
      ['C:\\Users\\demo\\bundle.RAR', 'C:/Users/demo/bundle.RAR/'],
    ];

    for (const [input, expected] of cases) {
      await expect(resolveNavigableItemTarget(input, true)).resolves.toEqual({
        targetPath: expected,
        opensAsFile: false,
      });
    }

    expect(invokeMock).not.toHaveBeenCalled();
  });

  it('keeps single-file compression, remote archives and nested archives as files', async () => {
    invokeMock.mockResolvedValue({
      format: 'gz',
      browsable: false,
      extractable: true,
    });

    await expect(resolveNavigableItemTarget('C:/Users/demo/note.txt.gz', true)).resolves.toEqual({
      targetPath: 'C:/Users/demo/note.txt.gz',
      opensAsFile: true,
    });

    await expect(resolveNavigableItemTarget('C:/Users/demo/note.txt.bz2', true)).resolves.toEqual({
      targetPath: 'C:/Users/demo/note.txt.bz2',
      opensAsFile: true,
    });

    invokeMock.mockClear();

    await expect(resolveNavigableItemTarget('ftp://conn-a/archive.zip', true)).resolves.toEqual({
      targetPath: 'ftp://conn-a/archive.zip',
      opensAsFile: true,
    });

    await expect(resolveNavigableItemTarget('C:/Users/demo/archive.zip/nested.zip', true)).resolves.toEqual({
      targetPath: 'C:/Users/demo/archive.zip/nested.zip',
      opensAsFile: true,
    });

    expect(invokeMock).not.toHaveBeenCalled();
  });

  // FORK-MODIFICATION 2026-12-22：改了名的压缩包也能按归档文件夹打开。
  it('opens renamed archives as folders when the backend probe reports browsable', async () => {
    invokeMock.mockResolvedValue({
      format: 'zip',
      browsable: true,
      extractable: true,
    });

    await expect(resolveNavigableItemTarget('C:\\Users\\demo\\renamed.bin', true)).resolves.toEqual({
      targetPath: 'C:/Users/demo/renamed.bin/',
      opensAsFile: false,
    });

    expect(invokeMock).toHaveBeenCalledWith('detect_archive_format', {
      path: 'C:\\Users\\demo\\renamed.bin',
    });
  });

  // 回归：pptx / docx 等 Office 文件本身是 ZIP 容器，后端探针现在会把它们判为非归档，
  // 双击必须按普通文件打开，不能再跳成归档目录。
  it('keeps zip-container office documents as files', async () => {
    invokeMock.mockResolvedValue(null);

    await expect(resolveNavigableItemTarget('C:\\Users\\demo\\slides.pptx', true)).resolves.toEqual({
      targetPath: 'C:\\Users\\demo\\slides.pptx',
      opensAsFile: true,
    });

    await expect(resolveNavigableItemTarget('C:/Users/demo/report.docx', true)).resolves.toEqual({
      targetPath: 'C:/Users/demo/report.docx',
      opensAsFile: true,
    });
  });

  it('keeps files as file targets when the archive probe fails', async () => {
    const consoleErrorSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
    invokeMock.mockRejectedValue(new Error('probe failed'));

    await expect(resolveNavigableItemTarget('C:/Users/demo/broken.bin', true)).resolves.toEqual({
      targetPath: 'C:/Users/demo/broken.bin',
      opensAsFile: true,
    });

    consoleErrorSpy.mockRestore();
  });
});
