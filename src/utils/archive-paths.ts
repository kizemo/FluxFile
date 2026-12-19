// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION 2026-12-19（批次 90）：「归档作为可浏览文件夹」路径协议。
//
// 协议形如 `sfm://archive/<归档本机绝对路径（正斜杠）>::<归档内相对路径>`
// （根内部路径为空：`sfm://archive/C:/Users/demo/a.zip::`）。
// 本文件零依赖，避免与 `normalize-path.ts` 形成循环引用。
// 后端镜像：`src-tauri/src/archive/browse.rs`。

export const ARCHIVE_SCHEME = 'sfm://archive';
export const ARCHIVE_SCHEME_PREFIX = 'sfm://archive/';
export const ARCHIVE_INNER_SEPARATOR = '::';

export interface ParsedArchivePath {
  archivePath: string;
  innerPath: string;
}

function normalizeArchiveFilePath(path: string): string {
  return path.trim().replace(/\\/g, '/').replace(/\/+$/, '');
}

function splitInnerSegments(innerPath: string): string[] | null {
  const segments = innerPath.replace(/\\/g, '/').split('/');
  const result: string[] = [];

  for (const segment of segments) {
    if (!segment || segment === '.') {
      continue;
    }

    if (segment === '..' || segment.includes(':') || segment.includes('\0')) {
      return null;
    }

    result.push(segment);
  }

  return result;
}

/** 这条路径是不是归档协议路径（整段等于 scheme，或 scheme 后紧跟 `/`）。 */
export function isArchivePath(path: string): boolean {
  const trimmed = path.trim();

  return trimmed === ARCHIVE_SCHEME || trimmed.startsWith(ARCHIVE_SCHEME_PREFIX);
}

/** 解析归档协议路径；不是归档路径或内部段非法时返回 `null`。 */
export function parseArchivePath(path: string): ParsedArchivePath | null {
  const trimmed = path.trim();

  if (!trimmed.startsWith(ARCHIVE_SCHEME_PREFIX)) {
    return null;
  }

  const rest = trimmed.slice(ARCHIVE_SCHEME_PREFIX.length);
  const separatorIndex = rest.indexOf(ARCHIVE_INNER_SEPARATOR);
  const archiveRaw = separatorIndex >= 0 ? rest.slice(0, separatorIndex) : rest;
  const innerRaw = separatorIndex >= 0 ? rest.slice(separatorIndex + ARCHIVE_INNER_SEPARATOR.length) : '';
  const archivePath = normalizeArchiveFilePath(archiveRaw);

  if (!archivePath) {
    return null;
  }

  const segments = splitInnerSegments(innerRaw);

  if (segments === null) {
    return null;
  }

  return {
    archivePath,
    innerPath: segments.join('/'),
  };
}

/** 构造归档协议路径；`innerPath` 会被归一并去掉首尾斜杠。 */
export function buildArchivePath(archiveFilePath: string, innerPath = ''): string {
  const archivePath = normalizeArchiveFilePath(archiveFilePath);
  const segments = splitInnerSegments(innerPath) ?? [];

  return `${ARCHIVE_SCHEME_PREFIX}${archivePath}${ARCHIVE_INNER_SEPARATOR}${segments.join('/')}`;
}

/** 归档根路径（`::` 后为空）。 */
export function getArchiveRootPath(archiveFilePath: string): string {
  return buildArchivePath(archiveFilePath, '');
}

/** 归档本机文件所在目录的父级（仅支持正斜杠/盘符/UNC 形态）。 */
function getLocalParentPath(path: string): string | null {
  const canonical = path.replace(/\/+$/, '');

  if (!canonical) {
    return null;
  }

  if (canonical.startsWith('//')) {
    const segments = canonical.slice(2).split('/').filter(Boolean);

    if (segments.length <= 1) {
      return null;
    }

    return `//${segments.slice(0, -1).join('/')}`;
  }

  const slashIndex = canonical.lastIndexOf('/');

  if (slashIndex < 0) {
    return null;
  }

  if (slashIndex === 0) {
    return '/';
  }

  const parentPath = canonical.slice(0, slashIndex);
  return parentPath.endsWith(':') ? `${parentPath}/` : parentPath;
}

/** 归档路径的上一级：内部 → 上级内部；归档根 → 归档文件所在本机目录。 */
export function getArchiveParentPath(path: string): string | null {
  const parsed = parseArchivePath(path);

  if (parsed === null) {
    return null;
  }

  if (!parsed.innerPath) {
    return getLocalParentPath(parsed.archivePath);
  }

  const segments = parsed.innerPath.split('/');
  segments.pop();

  return buildArchivePath(parsed.archivePath, segments.join('/'));
}

/** 归档路径的显示名：归档根显示归档文件名，内部显示末段名。 */
export function getArchiveDisplayName(path: string): string {
  const parsed = parseArchivePath(path);

  if (parsed === null) {
    return '';
  }

  if (parsed.innerPath) {
    const segments = parsed.innerPath.split('/');
    return segments[segments.length - 1] ?? '';
  }

  const archiveSegments = parsed.archivePath.split('/').filter(Boolean);
  return archiveSegments[archiveSegments.length - 1] ?? parsed.archivePath;
}

/** 归档路径对应归档文件的文件名。 */
export function getArchiveFileName(path: string): string {
  const parsed = parseArchivePath(path);

  if (parsed === null) {
    return '';
  }

  const archiveSegments = parsed.archivePath.split('/').filter(Boolean);
  return archiveSegments[archiveSegments.length - 1] ?? parsed.archivePath;
}
