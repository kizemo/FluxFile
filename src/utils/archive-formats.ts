// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

/**
 * 支持「解压到」的压缩格式。
 *
 * FORK-MODIFICATION 2026-11-30（缺陷三）：这里以前只认 `.zip`，所以 `.rar` 之类的
 * 压缩文件右键时压根看不到「解压到」子菜单。名单要与后端
 * `src-tauri/src/archive/formats.rs` 的 `ArchiveFormat::from_path` 对齐。
 */
export const EXTRACTABLE_ARCHIVE_EXTENSIONS = [
  'zip',
  'rar',
  '7z',
  'tar',
  'tar.gz',
  'tgz',
  'tar.bz2',
  'tbz2',
  'tbz',
  'tar.xz',
  'txz',
  'gz',
  'bz2',
  'xz',
] as const;

/** 压缩包文件名上要剥掉的后缀（长的排前面，免得 `.tar.gz` 被 `.gz` 抢先匹配）。 */
const ARCHIVE_NAME_SUFFIXES = [
  '.tar.gz',
  '.tar.bz2',
  '.tar.xz',
  '.tgz',
  '.tbz2',
  '.tbz',
  '.txz',
  '.zip',
  '.rar',
  '.7z',
  '.tar',
  '.gz',
  '.bz2',
  '.xz',
] as const;

/** 这个扩展名是不是我们能解压的压缩格式。 */
export function isExtractableArchiveExtension(extension: string): boolean {
  const normalized = extension.trim().toLowerCase().replace(/^\./, '');

  return (EXTRACTABLE_ARCHIVE_EXTENSIONS as readonly string[]).includes(normalized);
}

/**
 * 可以「作为文件夹浏览」的压缩格式（批次 90 首期 zip，批次 91 扩展到多格式）。
 *
 * 与后端 `archive::browse::build_archive_tree` 的可浏览判定对齐：
 * zip / tar / tar.gz / tar.bz2 / tar.xz / 7z / rar。
 * 单文件压缩（gz / bz2 / xz）不在此列。
 */
export const BROWSABLE_ARCHIVE_EXTENSIONS = [
  'zip',
  'rar',
  '7z',
  'tar',
  'tar.gz',
  'tgz',
  'tar.bz2',
  'tbz2',
  'tbz',
  'tar.xz',
  'txz',
] as const;

/** 可浏览归档的文件名后缀（长的排前面，免得 `.tar.gz` 被 `.gz` 或 `.tar` 抢先匹配）。 */
const BROWSABLE_ARCHIVE_NAME_SUFFIXES = [
  '.tar.gz',
  '.tar.bz2',
  '.tar.xz',
  '.tgz',
  '.tbz2',
  '.tbz',
  '.txz',
  '.zip',
  '.rar',
  '.7z',
  '.tar',
] as const;

/** 这个扩展名是不是可浏览的归档格式。 */
export function isBrowsableArchiveExtension(extension: string): boolean {
  const normalized = extension.trim().toLowerCase().replace(/^\./, '');

  return (BROWSABLE_ARCHIVE_EXTENSIONS as readonly string[]).includes(normalized);
}

/** 这个文件名（或路径的末段）是不是可浏览的归档 —— 支持 `.tar.gz` 这类复合后缀。 */
export function isBrowsableArchiveName(name: string): boolean {
  const lowerName = name.trim().toLowerCase();

  return BROWSABLE_ARCHIVE_NAME_SUFFIXES.some(suffix => lowerName.endsWith(suffix) && lowerName.length > suffix.length);
}

/** 压缩包文件名去掉压缩后缀 —— 「解压到 xxx」标签里显示的就是它。 */
export function archiveDisplayStem(name: string): string {
  const lowerName = name.toLowerCase();

  for (const suffix of ARCHIVE_NAME_SUFFIXES) {
    if (lowerName.endsWith(suffix)) {
      return name.slice(0, name.length - suffix.length);
    }
  }

  return name;
}
