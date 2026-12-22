// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import { isArchiveLocationPath } from '@/utils/archive-paths';
import { isShellPath } from '@/utils/shell-paths';

/**
 * 后端 `detect_archive_format` 的返回结构。
 *
 * FORK-MODIFICATION 2026-12-22：给改了名的压缩包兜底 —— 前端原先只看扩展名，
 * 把 `.zip` 改成 `.bin` 后双击不会进归档浏览，右键也不会出现「解压到」。
 */
export interface ArchiveFormatInfo {
  format: string;
  browsable: boolean;
  extractable: boolean;
}

/** 只有本地真实文件才值得让后端去读文件头（归档内部/远程/shell 路径不嗅探）。 */
export function canProbeLocalFileArchive(path: string): boolean {
  return path.length > 0 && !isArchiveLocationPath(path) && !path.includes('://') && !isShellPath(path);
}

/** 让后端按文件头嗅探本地文件；失败或非归档返回 `null`，调用方按普通文件处理。 */
export async function detectLocalArchiveFormat(path: string): Promise<ArchiveFormatInfo | null> {
  if (!canProbeLocalFileArchive(path)) {
    return null;
  }

  try {
    return await invoke<ArchiveFormatInfo | null>('detect_archive_format', { path });
  }
  catch (error) {
    console.error('Failed to probe archive format:', error);
    return null;
  }
}
