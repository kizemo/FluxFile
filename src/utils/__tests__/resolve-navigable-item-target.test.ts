// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';

const { invokeMock } = vi.hoisted(() => ({
  invokeMock: vi.fn<(command: string, payload: unknown) => Promise<string | null>>(),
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

  it('returns regular files as file targets without invoking shortcut resolution', async () => {
    await expect(resolveNavigableItemTarget('C:/Users/aleks/file.txt', true)).resolves.toEqual({
      targetPath: 'C:/Users/aleks/file.txt',
      opensAsFile: true,
    });

    expect(invokeMock).not.toHaveBeenCalled();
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
      targetPath: 'sfm://archive/C:/Users/demo/archive.zip::',
      opensAsFile: false,
    });

    expect(invokeMock).not.toHaveBeenCalled();
  });

  it('accepts uppercase zip extensions and ignores archive-named directories', async () => {
    await expect(resolveNavigableItemTarget('C:/Users/demo/ARCHIVE.ZIP', true)).resolves.toEqual({
      targetPath: 'sfm://archive/C:/Users/demo/ARCHIVE.ZIP::',
      opensAsFile: false,
    });

    await expect(resolveNavigableItemTarget('C:/Users/demo/folder.zip', false)).resolves.toEqual({
      targetPath: 'C:/Users/demo/folder.zip',
      opensAsFile: false,
    });
  });

  it('opens tar variants, 7z and rar archives as folders', async () => {
    const cases: Array<[string, string]> = [
      ['C:\\Users\\demo\\bundle.tar', 'sfm://archive/C:/Users/demo/bundle.tar::'],
      ['C:\\Users\\demo\\bundle.tar.gz', 'sfm://archive/C:/Users/demo/bundle.tar.gz::'],
      ['C:\\Users\\demo\\bundle.tgz', 'sfm://archive/C:/Users/demo/bundle.tgz::'],
      ['C:\\Users\\demo\\bundle.tar.bz2', 'sfm://archive/C:/Users/demo/bundle.tar.bz2::'],
      ['C:\\Users\\demo\\bundle.tar.xz', 'sfm://archive/C:/Users/demo/bundle.tar.xz::'],
      ['C:\\Users\\demo\\bundle.7z', 'sfm://archive/C:/Users/demo/bundle.7z::'],
      ['C:\\Users\\demo\\bundle.RAR', 'sfm://archive/C:/Users/demo/bundle.RAR::'],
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
    await expect(resolveNavigableItemTarget('C:/Users/demo/note.txt.gz', true)).resolves.toEqual({
      targetPath: 'C:/Users/demo/note.txt.gz',
      opensAsFile: true,
    });

    await expect(resolveNavigableItemTarget('C:/Users/demo/note.txt.bz2', true)).resolves.toEqual({
      targetPath: 'C:/Users/demo/note.txt.bz2',
      opensAsFile: true,
    });

    await expect(resolveNavigableItemTarget('sfm://remote/conn-a/archive.zip', true)).resolves.toEqual({
      targetPath: 'sfm://remote/conn-a/archive.zip',
      opensAsFile: true,
    });

    await expect(resolveNavigableItemTarget('sfm://archive/C:/Users/demo/archive.zip::nested.zip', true)).resolves.toEqual({
      targetPath: 'sfm://archive/C:/Users/demo/archive.zip::nested.zip',
      opensAsFile: true,
    });
  });
});
