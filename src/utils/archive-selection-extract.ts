// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION 2026-12-20（批次 102）：归档内条目「解压到…」的选区解析。
//
// 归档浏览视图里选中一个或多个条目（文件 / 目录）后 → 右键「解压到…」。
// 这里只做纯函数判定：选区必须全部来自同一个归档、且每个条目都有非空内部路径。

import { parseArchivePath } from '@/utils/archive-paths';

export interface ArchiveSelectionExtractRequest {
  archivePath: string;
  innerPaths: string[];
  displayName: string;
}

export function resolveArchiveSelectionExtractRequest(
  entries: ReadonlyArray<{
    name: string;
    path: string;
  }>,
): ArchiveSelectionExtractRequest | null {
  if (entries.length === 0) {
    return null;
  }

  const parsedEntries: Array<{
    archivePath: string;
    innerPath: string;
    name: string;
  }> = [];

  for (const entry of entries) {
    const parsed = parseArchivePath(entry.path);

    if (parsed === null || !parsed.innerPath) {
      return null;
    }

    parsedEntries.push({
      archivePath: parsed.archivePath,
      innerPath: parsed.innerPath,
      name: entry.name,
    });
  }

  const archiveKey = parsedEntries[0]!.archivePath.toLowerCase();

  for (const item of parsedEntries) {
    if (item.archivePath.toLowerCase() !== archiveKey) {
      return null;
    }
  }

  const innerPaths: string[] = [];

  for (const item of parsedEntries) {
    if (!innerPaths.includes(item.innerPath)) {
      innerPaths.push(item.innerPath);
    }
  }

  return {
    archivePath: parsedEntries[0]!.archivePath,
    innerPaths,
    displayName: parsedEntries.map(item => item.name).join(', '),
  };
}
