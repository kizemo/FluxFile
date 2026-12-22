// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import { isBrowsableArchiveName } from '@/utils/archive-formats';
import { buildArchivePath, isArchiveLocationPath } from '@/utils/archive-paths';
import { detectLocalArchiveFormat } from '@/utils/archive-sniff';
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

  // FORK-MODIFICATION 2026-12-19（批次 90 / 91）：本地可浏览归档（zip / tar / tar.gz /
  // tar.bz2 / tar.xz / 7z / rar）作为归档文件夹打开。归档内部条目（本身可能也叫 `.zip`）
  // 不递归进入，远程/shell 路径不走本地归档通道。
  if (
    !isArchiveLocationPath(path)
    && !path.includes('://')
    && !isShellPath(path)
  ) {
    const leafName = path.replace(/\\/g, '/').split('/').pop() ?? '';

    if (isBrowsableArchiveName(leafName)) {
      return {
        targetPath: buildArchivePath(path),
        opensAsFile: false,
      };
    }

    // FORK-MODIFICATION 2026-12-22：扩展名不认识时让后端按文件头兜底嗅探，
    // 改了名的压缩包（例如 `archive.zip` 改名成 `archive.bin`）也能按归档打开。
    // `.lnk` 交给下面的快捷方式解析，不做无谓的嗅探调用。
    if (!leafName.toLowerCase().endsWith('.lnk')) {
      const sniffedFormat = await detectLocalArchiveFormat(path);

      if (sniffedFormat?.browsable) {
        return {
          targetPath: buildArchivePath(path),
          opensAsFile: false,
        };
      }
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
