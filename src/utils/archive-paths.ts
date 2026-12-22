// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION 2026-12-22（批次 110）：「归档作为可浏览文件夹」的路径协议。
//
// FORK-MODIFICATION 2026-12-19（批次 90）起协议形如
// `sfm://archive/<归档包>::<包内相对路径>`；
// 2026-12-22 起换成**与 Windows 一致的普通路径**：
//
//     <归档包本机路径>/<包内路径>
//
// 例：`C:/Users/demo/a.zip/docs/readme`；归档根是 `C:/Users/demo/a.zip/`（**保留尾斜杠**）。
// UNC 同样成立：`//server/share/a.zip/docs/readme`。
//
// 为什么去掉自定义地址名：`sfm:` 是应用私有的，Windows 与外部工具都不认识；
// 归档路径本来就是一个真实存在的本机文件加一段包内相对路径，
// 用普通路径写法反而更贴近用户看到的东西。
//
// 旧协议（`sfm://archive/...`）的读时迁移在 `src/utils/legacy-path-migration.ts`。
//
// 本文件零依赖，避免与 `normalize-path.ts` 形成循环引用。

/**
 * 可作为「文件夹浏览」的归档后缀。
 *
 * 与 `src-tauri/src/archive/formats.rs` 的 `ArchiveFormat::is_browsable` 对齐：
 * zip / tar / tar.gz / tar.bz2 / tar.xz / 7z / rar 及其短后缀变体。
 * 单文件压缩（gz / bz2 / xz）不在此列 —— 它们没有目录层级。
 */
export const BROWSABLE_ARCHIVE_SUFFIXES = [
  '.tar.gz',
  '.tgz',
  '.tar.bz2',
  '.tbz2',
  '.tbz',
  '.tar.xz',
  '.txz',
  '.tar',
  '.zip',
  '.7z',
  '.rar',
] as const;

export interface ParsedArchivePath {
  archivePath: string;
  innerPath: string;
}

/** 归档本机路径归一：trim、反斜杠转正斜杠、去掉尾斜杠。 */
export function normalizeArchiveFilePath(path: string): string {
  return path.trim().replace(/\\/g, '/').replace(/\/+$/, '');
}

/**
 * 拆包内路径段。任一段是 `..`、含 `:` 或含 `\0` 则返回 `null`。
 * 空段与 `.` 段跳过。
 */
export function splitInnerSegments(innerPath: string): string[] | null {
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

/**
 * 把一条路径**猜**成「归档路径」。
 *
 * 规则：按 `/` 切段，从前往后找**第一个**「段名长度大于后缀长度、且小写后以某个
 * 可浏览后缀结尾」的段；命中段之前（含该段）拼成 `archivePath`，其后各段拼成
 * `innerPath`（没有则空串）。
 *
 * 例：
 * - `C:/Users/demo/a.zip/docs/readme` → archive `C:/Users/demo/a.zip`、inner `docs/readme`
 * - `//server/share/a.zip/docs` → archive `//server/share/a.zip`、inner `docs`
 * - `C:/Users/demo/a.zip` → archive `C:/Users/demo/a.zip`、inner ``
 *
 * 明确排除：空串、带 `://` 的（远程 URL）、`shell:` / `::{` 开头的（shell 命名空间）。
 */
export function splitArchiveCandidate(path: string): {
  archivePath: string;
  innerPath: string;
} | null {
  const trimmed = path.trim();

  if (!trimmed) {
    return null;
  }

  const normalizedPath = trimmed.replace(/\\/g, '/');

  if (normalizedPath.includes('://')) {
    return null;
  }

  const lowerPath = normalizedPath.toLowerCase();

  if (lowerPath.startsWith('shell:') || lowerPath.startsWith('::{')) {
    return null;
  }

  const segments = normalizedPath.split('/');
  let archiveSegmentIndex = -1;

  for (let index = 0; index < segments.length; index += 1) {
    const lowerSegment = segments[index].toLowerCase();
    const matched = BROWSABLE_ARCHIVE_SUFFIXES.some(
      suffix => lowerSegment.length > suffix.length && lowerSegment.endsWith(suffix),
    );

    if (matched) {
      archiveSegmentIndex = index;
      break;
    }
  }

  if (archiveSegmentIndex === -1) {
    return null;
  }

  return {
    archivePath: segments.slice(0, archiveSegmentIndex + 1).join('/'),
    innerPath: segments.slice(archiveSegmentIndex + 1).filter(segment => segment.length > 0).join('/'),
  };
}

/**
 * 这条路径是不是归档协议路径。
 *
 * 判据是「能不能拆出一个归档候选」—— 也就是路径里存在一段可浏览归档后缀。
 */
export function isArchivePath(path: string): boolean {
  return splitArchiveCandidate(path) !== null;
}

/**
 * 这条路径是不是**已经位于归档内部**（归档根或包内某一级）。
 *
 * 与 `isArchivePath` 的区别：`C:/Data/a.zip` 这条**本机文件**路径同样能拆出候选，
 * 但它不是「归档内部的位置」—— 归档内部的根一定带尾斜杠（`C:/Data/a.zip/`），
 * 包内路径一定有非空 innerPath。
 *
 * 这个区分是必须的：把本机的 `.zip` 文件误判成「已经在归档里」，
 * 会让双击压缩包退化成「用默认程序打开」，也会让右键菜单误禁改名 / 删除。
 */
export function isArchiveLocationPath(path: string): boolean {
  const trimmed = path.trim();

  if (!trimmed) {
    return false;
  }

  const candidate = splitArchiveCandidate(trimmed);

  if (candidate === null) {
    return false;
  }

  if (candidate.innerPath) {
    return true;
  }

  return trimmed.replace(/\\/g, '/').endsWith('/');
}

/** 解析归档协议路径；不是归档路径或内部段非法时返回 `null`。 */
export function parseArchivePath(path: string): ParsedArchivePath | null {
  const candidate = splitArchiveCandidate(path);

  if (candidate === null) {
    return null;
  }

  const segments = splitInnerSegments(candidate.innerPath);

  if (segments === null) {
    return null;
  }

  const archivePath = normalizeArchiveFilePath(candidate.archivePath);

  if (!archivePath) {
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

  return segments.length === 0
    ? `${archivePath}/`
    : `${archivePath}/${segments.join('/')}`;
}

/** 归档根路径（尾斜杠保留）。 */
export function getArchiveRootPath(archiveFilePath: string): string {
  return buildArchivePath(archiveFilePath, '');
}

/** 归档本机文件所在目录的父级（仅支持正斜杠/盘符/UNC 形态）。 */
export function getLocalParentPath(path: string): string | null {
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
