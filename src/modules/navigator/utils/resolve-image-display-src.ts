// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { DirEntry } from '@/types/dir-entry';

const ORIGINAL_ONLY_IMAGE_EXTENSIONS = new Set(['svg']);

/**
 * 浏览器渲染不了的图片格式 —— 只能用后端出的缩略图。
 *
 * PSD 进了这个名单：`preferOriginal` 为真时把原图塞进 `<img src>` 只会得到
 * 一个破图图标（浏览器不认 PSD），所以这类格式**永远**走缩略图。
 */
const THUMBNAIL_ONLY_IMAGE_EXTENSIONS = new Set(['psd']);

export function shouldAlwaysUseOriginalImageEntry(entry: DirEntry): boolean {
  const extension = entry.ext?.toLowerCase();

  return extension ? ORIGINAL_ONLY_IMAGE_EXTENSIONS.has(extension) : false;
}

export function shouldUseImageThumbnail(entry: DirEntry, preferOriginal: boolean): boolean {
  const extension = entry.ext?.toLowerCase();

  if (extension && THUMBNAIL_ONLY_IMAGE_EXTENSIONS.has(extension)) {
    return true;
  }

  return !preferOriginal && !shouldAlwaysUseOriginalImageEntry(entry);
}

export function resolveImageDisplaySrc(options: {
  entry: DirEntry;
  preferOriginal: boolean;
  originalSrc: string;
  maxDimension: number;
  getThumbnail: (entry: DirEntry, maxDimension: number) => string | undefined;
}): string | undefined {
  const {
    entry,
    preferOriginal,
    originalSrc,
    maxDimension,
    getThumbnail,
  } = options;

  if (!shouldUseImageThumbnail(entry, preferOriginal)) {
    return originalSrc;
  }

  return getThumbnail(entry, maxDimension);
}
