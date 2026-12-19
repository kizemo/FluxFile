// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION 2026-12-19（批次 94）：归档内条目预览的 MIME 兜底表。
//
// 归档目录项的 `mime` 可能缺失，也可能只是 `application/octet-stream`；
// 而 Blob URL 必须带上正确的 `blob.type`，否则 `<img>` / `<video>` / `<audio>` /
// `<iframe>` 在 WebView2 里不会按对应类型解码。这里的扩展名表与
// `@/stores/runtime/quick-view` 的 `determineFileType` 保持同一口径。

const MIME_BY_EXTENSION: Record<string, string> = {
  avif: 'image/avif',
  bmp: 'image/bmp',
  gif: 'image/gif',
  ico: 'image/x-icon',
  jpeg: 'image/jpeg',
  jpg: 'image/jpeg',
  png: 'image/png',
  psd: 'image/vnd.adobe.photoshop',
  svg: 'image/svg+xml',
  tif: 'image/tiff',
  tiff: 'image/tiff',
  webp: 'image/webp',
  avi: 'video/x-msvideo',
  flv: 'video/x-flv',
  m4v: 'video/x-m4v',
  mkv: 'video/x-matroska',
  mov: 'video/quicktime',
  mp4: 'video/mp4',
  ogg: 'video/ogg',
  ogv: 'video/ogg',
  webm: 'video/webm',
  wmv: 'video/x-ms-wmv',
  aac: 'audio/aac',
  flac: 'audio/flac',
  m4a: 'audio/mp4',
  mp3: 'audio/mpeg',
  oga: 'audio/ogg',
  opus: 'audio/ogg',
  wav: 'audio/wav',
  wma: 'audio/x-ms-wma',
  pdf: 'application/pdf',
};

export function guessPreviewMimeType(path: string): string {
  const cleanPath = path.split('?')[0]?.split('#')[0] ?? path;
  const lastDotIndex = cleanPath.lastIndexOf('.');

  if (lastDotIndex < 0) {
    return 'application/octet-stream';
  }

  const extension = cleanPath.slice(lastDotIndex + 1).toLowerCase();

  return MIME_BY_EXTENSION[extension] ?? 'application/octet-stream';
}

export function resolvePreviewMimeType(
  path: string,
  explicitMimeType?: string | null,
): string {
  const normalizedExplicit = explicitMimeType?.trim();
  const explicitBaseType = normalizedExplicit
    ?.split(';')[0]
    ?.trim()
    .toLowerCase();

  if (
    normalizedExplicit
    && normalizedExplicit.includes('/')
    && explicitBaseType !== 'application/octet-stream'
  ) {
    return normalizedExplicit;
  }

  return guessPreviewMimeType(path);
}
