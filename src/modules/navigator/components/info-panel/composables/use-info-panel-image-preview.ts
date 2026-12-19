// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  computed,
  onBeforeUnmount,
  ref,
  toValue,
  watch,
  type MaybeRefOrGetter,
} from 'vue';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { isImageFile as checkIsImage } from '@/modules/navigator/components/file-browser/utils';
import { useDevicePixelPreviewSize } from '@/modules/navigator/composables/use-device-pixel-preview-size';
import { useNavigatorImageThumbnails } from '@/modules/navigator/composables/use-navigator-image-thumbnails';
import {
  resolveImageDisplaySrc,
  shouldUseImageThumbnail,
} from '@/modules/navigator/utils/resolve-image-display-src';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { isArchivePath } from '@/utils/archive-paths';
import type { DirEntry } from '@/types/dir-entry';

const DEFAULT_INFO_PANEL_THUMBNAIL_SIZE = {
  width: 560,
  height: 360,
};

export function useInfoPanelImagePreview(selectedEntry: MaybeRefOrGetter<DirEntry | null>) {
  const { getImageThumbnail } = useNavigatorImageThumbnails();
  const userSettingsStore = useUserSettingsStore();

  const isImageFile = computed(() => {
    const entry = toValue(selectedEntry);

    if (!entry) {
      return false;
    }

    return checkIsImage(entry);
  });

  // FORK-MODIFICATION 2026-12-19（批次 92）：归档内条目不落盘，`convertFileSrc` 读不到它；
  // 改为经 `read_file_binary`（后端路由到归档浏览读取通道）取字节并生成 blob URL。
  const isArchiveEntry = computed(() => {
    const entry = toValue(selectedEntry);

    return Boolean(entry?.path) && isArchivePath(entry?.path ?? '');
  });

  const archiveImageSrc = ref('');
  let archiveRequestSequence = 0;
  let archiveObjectUrl: string | null = null;

  function revokeArchiveObjectUrl() {
    if (archiveObjectUrl !== null) {
      URL.revokeObjectURL(archiveObjectUrl);
      archiveObjectUrl = null;
    }
  }

  watch(
    () => {
      const entry = toValue(selectedEntry);

      return entry && !entry.is_dir && isImageFile.value && isArchivePath(entry.path)
        ? entry.path
        : '';
    },
    async (archivePath) => {
      const requestSequence = ++archiveRequestSequence;
      revokeArchiveObjectUrl();
      archiveImageSrc.value = '';

      if (!archivePath) {
        return;
      }

      try {
        const rawBytes = await invoke<number[]>('read_file_binary', { path: archivePath });

        if (requestSequence !== archiveRequestSequence) {
          return;
        }

        const mimeType = toValue(selectedEntry)?.mime ?? 'image/*';
        const blob = new Blob([new Uint8Array(rawBytes)], { type: mimeType });
        const objectUrl = URL.createObjectURL(blob);

        if (requestSequence !== archiveRequestSequence) {
          URL.revokeObjectURL(objectUrl);
          return;
        }

        archiveObjectUrl = objectUrl;
        archiveImageSrc.value = objectUrl;
      }
      catch (error) {
        if (requestSequence === archiveRequestSequence) {
          console.error('Failed to load archive image preview:', error);
        }
      }
    },
    { immediate: true },
  );

  onBeforeUnmount(() => {
    archiveRequestSequence += 1;
    revokeArchiveObjectUrl();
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
      return archiveImageSrc.value;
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
      return archiveImageSrc.value;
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
