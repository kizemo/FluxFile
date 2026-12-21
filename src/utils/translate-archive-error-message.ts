// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { i18n } from '@/localization';

export const ARCHIVE_ERROR_CODE_DESTINATION_INSIDE_SELECTED_FOLDER
  = '__ARCHIVE_DESTINATION_INSIDE_SELECTED_FOLDER__';
export const ARCHIVE_ERROR_CODE_OUTPUT_ALREADY_EXISTS
  = '__ARCHIVE_OUTPUT_ALREADY_EXISTS__';
export const ARCHIVE_ERROR_CODE_WRONG_PASSWORD
  = '__ARCHIVE_WRONG_PASSWORD__';

const LEGACY_EN_DESTINATION_INSIDE_SELECTED_FOLDER
  = 'Destination archive is inside a selected folder';

// 与 src-tauri/src/archive/browse.rs 的 `ARCHIVE_ERROR_BROWSE_UNSUPPORTED` 保持一致。
const ARCHIVE_ERROR_MARKER_BROWSE_UNSUPPORTED = '__ARCHIVE_BROWSE_UNSUPPORTED__';

export function translateArchiveErrorMessage(raw: string): string {
  const trimmed = raw.trim();

  if (
    trimmed === ARCHIVE_ERROR_CODE_DESTINATION_INSIDE_SELECTED_FOLDER
    || trimmed === LEGACY_EN_DESTINATION_INSIDE_SELECTED_FOLDER
  ) {
    return i18n.global.t('fileBrowser.archive.errors.destinationInsideSelectedFolder');
  }

  if (trimmed === ARCHIVE_ERROR_CODE_OUTPUT_ALREADY_EXISTS) {
    return i18n.global.t('errors.errorPathAlreadyExists');
  }

  if (trimmed === ARCHIVE_ERROR_CODE_WRONG_PASSWORD) {
    return i18n.global.t('fileBrowser.archive.errors.wrongPassword');
  }

  if (/encoding/i.test(trimmed)) {
    return i18n.global.t('fileBrowser.archive.errors.encodingError');
  }

  // FORK-MODIFICATION（批次 100）：浏览归档失败时后端给的是原始库错误 / 固定标记，
  // 直接上屏是英文技术串。这里归成可翻译文案：
  //   加密（7z/rar 加密头需要密码）→ 提示先密码解压
  //   不支持的格式 → 格式不可浏览
  //   其余打开/读取失败（损坏、分卷缺失）→ 压缩包损坏或不完整
  if (
    trimmed.includes(ARCHIVE_ERROR_MARKER_BROWSE_UNSUPPORTED)
    || /unsupported|not supported/i.test(trimmed)
  ) {
    return i18n.global.t('fileBrowser.archive.errors.unsupportedFormat');
  }

  if (/password|encrypted|decrypt/i.test(trimmed)) {
    return i18n.global.t('fileBrowser.archive.errors.encryptedArchive');
  }

  if (
    /failed to (open|read)|invalid zip archive|could not find central directory|unexpected eof|unexpected end of file/i.test(trimmed)
    && !/no such file|os error 2|cannot find the file/i.test(trimmed)
  ) {
    return i18n.global.t('fileBrowser.archive.errors.damagedOrIncompleteArchive');
  }

  return raw;
}
