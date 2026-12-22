// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  computed,
  ref,
  toValue,
  type MaybeRefOrGetter,
} from 'vue';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { useFileDisplaySource } from '@/composables/use-file-display-source';
import { isImageFile as checkIsImage } from '@/modules/navigator/components/file-browser/utils';
import { useDevicePixelPreviewSize } from '@/modules/navigator/composables/use-device-pixel-preview-size';
import { useNavigatorImageThumbnails } from '@/modules/navigator/composables/use-navigator-image-thumbnails';
import {
  resolveImageDisplaySrc,
  shouldUseImageThumbnail,
} from '@/modules/navigator/utils/resolve-image-display-src';
import { determineFileType, isPsdPath } from '@/stores/runtime/quick-view';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { isArchiveLocationPath } from '@/utils/archive-paths';
import type { DirEntry } from '@/types/dir-entry';

const DEFAULT_INFO_PANEL_THUMBNAIL_SIZE = {
  height: 360,
  width: 560,
};

const INFO_PANEL_PSD_PREVIEW_MAX_DIMENSION = 1024;
const INFO_PANEL_ARCHIVE_PREVIEW_FILE_TYPES = new Set([
  'image',
  'video',
  'audio',
  'pdf',
]);

export interface UseInfoPanelImagePreviewOptions {
  enabled?: MaybeRefOrGetter<boolean>;
}

export function useInfoPanelImagePreview(
  selectedEntry: MaybeRefOrGetter<DirEntry | null>,
  options: UseInfoPanelImagePreviewOptions = {},
) {
  const { getImageThumbnail } = useNavigatorImageThumbnails();
  const userSettingsStore = useUserSettingsStore();

  const isImageFile = computed(() => {
    const entry = toValue(selectedEntry);

    if (!entry) {
      return false;
    }

    return checkIsImage(entry);
  });

  // FORK-MODIFICATION 2026-12-19（批次 92 / 批次 94）：归档内条目不落盘，
  // `convertFileSrc` 读不到它；统一经 `useFileDisplaySource` 读字节生成 blob URL，
  // 归档 PSD 改走后端 `generate_psd_preview` 渲染缓存 PNG 再交给 asset 协议。
  const isArchiveEntry = computed(() => {
    const entry = toValue(selectedEntry);

    return Boolean(entry?.path) && isArchiveLocationPath(entry?.path ?? '');
  });

  const archivePreviewPath = computed(() => {
    const entry = toValue(selectedEntry);

    if (!entry?.path || entry.is_dir || !isArchiveLocationPath(entry.path)) {
      return '';
    }

    return INFO_PANEL_ARCHIVE_PREVIEW_FILE_TYPES.has(determineFileType(entry.path))
      ? entry.path
      : '';
  });

  const { sourceUrl: archivePreviewSrc } = useFileDisplaySource(archivePreviewPath, {
    enabled: options.enabled,
    resolveMimeType: (path) => {
      const entry = toValue(selectedEntry);

      return entry?.path === path ? entry.mime : null;
    },
    resolveArchiveUrl: async (path, loadDefault) => {
      if (!isPsdPath(path)) {
        return loadDefault();
      }

      const previewPath = await invoke<string>('generate_psd_preview', {
        path,
        maxDimension: INFO_PANEL_PSD_PREVIEW_MAX_DIMENSION,
      });

      return convertFileSrc(previewPath);
    },
  });

  const showFullSizeImagePreview = computed(
    () => userSettingsStore.userSettings.navigator.infoPanel.showFullSizeImagePreview,
  );

  const usesThumbnailImagePreview = computed(() => {
    const entry = toValue(selectedEntry);

    if (!entry || !isImageFile.value) {
      return false;
    }

    if (isArchiveEntry.value) {
      return false;
    }

    return shouldUseImageThumbnail(entry, showFullSizeImagePreview.value);
  });

  const previewRef = ref<HTMLElement | null>(null);

  const { previewSize } = useDevicePixelPreviewSize({
    previewRef,
    defaultSize: DEFAULT_INFO_PANEL_THUMBNAIL_SIZE,
    enabled: usesThumbnailImagePreview,
  });

  const mediaSrc = computed(() => {
    const entry = toValue(selectedEntry);

    if (!entry?.path) {
      return '';
    }

    if (isArchiveEntry.value) {
      return archivePreviewSrc.value;
    }

    return convertFileSrc(entry.path);
  });

  const imageThumbnailMaxDimension = computed(
    () => Math.max(previewSize.value.width, previewSize.value.height),
  );

  const imagePreviewSrc = computed(() => {
    const entry = toValue(selectedEntry);

    if (!entry?.path || !isImageFile.value) {
      return '';
    }

    if (isArchiveEntry.value) {
      return archivePreviewSrc.value;
    }

    return resolveImageDisplaySrc({
      entry,
      preferOriginal: showFullSizeImagePreview.value,
      originalSrc: mediaSrc.value,
      maxDimension: imageThumbnailMaxDimension.value,
      getThumbnail: getImageThumbnail,
    }) ?? '';
  });

  return {
    previewRef,
    isImageFile,
    mediaSrc,
    imagePreviewSrc,
    usesThumbnailImagePreview,
  };
}
