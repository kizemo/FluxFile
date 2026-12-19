// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import { isBrowsableArchiveExtension } from '@/utils/archive-formats';
import { buildArchivePath, isArchivePath } from '@/utils/archive-paths';
import { isShellPath } from '@/utils/shell-paths';

export interface NavigableItemTarget {
  targetPath: string;
  opensAsFile: boolean;
}

export async function resolveWindowsDirectoryShortcutPath(path: string): Promise<string | null> {
  try {
    return await invoke<string | null>('resolve_windows_directory_shortcut', { path });
  }
  catch (error) {
    console.error('Failed to resolve Windows directory shortcut:', error);
    return null;
  }
}

export async function resolveNavigableItemTarget(
  path: string,
  isFile: boolean,
): Promise<NavigableItemTarget> {
  if (!isFile) {
    return {
      targetPath: path,
      opensAsFile: false,
    };
  }

  // FORK-MODIFICATION 2026-12-19（批次 90）：本地 zip 文件作为可浏览归档文件夹打开。
  // 归档内部条目（本身可能也叫 `.zip`）不递归进入，远程/shell 路径不走本地归档通道。
  if (
    !isArchivePath(path)
    && !path.includes('://')
    && !isShellPath(path)
  ) {
    const leafName = path.replace(/\\/g, '/').split('/').pop() ?? '';
    const dotIndex = leafName.lastIndexOf('.');
    const extension = dotIndex > 0 ? leafName.slice(dotIndex + 1) : '';

    if (isBrowsableArchiveExtension(extension)) {
      return {
        targetPath: buildArchivePath(path),
        opensAsFile: false,
      };
    }
  }

  if (!path.toLowerCase().endsWith('.lnk')) {
    return {
      targetPath: path,
      opensAsFile: true,
    };
  }

  const resolvedDirectoryShortcutPath = await resolveWindowsDirectoryShortcutPath(path);

  if (resolvedDirectoryShortcutPath) {
    return {
      targetPath: resolvedDirectoryShortcutPath,
      opensAsFile: false,
    };
  }

  return {
    targetPath: path,
    opensAsFile: true,
  };
}
