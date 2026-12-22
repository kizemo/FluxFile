// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION 2026-12-19（批次 94）：统一的「文件显示源」解析。
//
// 本地路径走 `convertFileSrc`，http(s) URL 原样透传；归档协议路径
// （`<归档本机路径>/<包内路径>`）没有本机文件可交给 asset 协议，必须先经
// `read_file_binary` 取字节生成 Blob URL。快速查看、信息栏、打印视图
// 三个入口共用这里，避免各自维护一份竞态与 revoke 逻辑。

import {
  onBeforeUnmount,
  ref,
  toValue,
  watch,
  type MaybeRefOrGetter,
  type Ref,
} from 'vue';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { isArchiveLocationPath } from '@/utils/archive-paths';
import { resolvePreviewMimeType } from '@/utils/preview-mime';

const HTTP_URL_PATTERN = /^https?:\/\//i;

export interface UseFileDisplaySourceOptions {
  enabled?: MaybeRefOrGetter<boolean>;
  resolveLocalUrl?: (path: string) => string;
  resolveMimeType?: (path: string) => string | null | undefined;
  resolveArchiveUrl?: (path: string, loadDefault: () => Promise<string>) => Promise<string>;
}

export interface UseFileDisplaySourceResult {
  sourceUrl: Ref<string>;
}

export async function createArchiveEntryBlobUrl(
  path: string,
  explicitMimeType?: string | null,
): Promise<string> {
  const rawBytes = await invoke<number[]>('read_file_binary', { path });
  const blob = new Blob([new Uint8Array(rawBytes)], {
    type: resolvePreviewMimeType(path, explicitMimeType),
  });

  return URL.createObjectURL(blob);
}

export function useFileDisplaySource(
  pathSource: MaybeRefOrGetter<string | null | undefined>,
  options: UseFileDisplaySourceOptions = {},
): UseFileDisplaySourceResult {
  const sourceUrl = ref('');
  let requestSequence = 0;
  let ownedObjectUrl: string | null = null;

  function revokeOwnedObjectUrl() {
    if (ownedObjectUrl !== null) {
      URL.revokeObjectURL(ownedObjectUrl);
      ownedObjectUrl = null;
    }
  }

  async function loadArchiveSource(archivePath: string, requestId: number) {
    async function loadDefault() {
      return createArchiveEntryBlobUrl(
        archivePath,
        options.resolveMimeType?.(archivePath),
      );
    }

    try {
      const nextUrl = options.resolveArchiveUrl
        ? await options.resolveArchiveUrl(archivePath, loadDefault)
        : await loadDefault();

      if (!nextUrl) {
        return;
      }

      if (requestId !== requestSequence) {
        if (nextUrl.startsWith('blob:')) {
          URL.revokeObjectURL(nextUrl);
        }

        return;
      }

      if (nextUrl.startsWith('blob:')) {
        ownedObjectUrl = nextUrl;
      }

      sourceUrl.value = nextUrl;
    }
    catch (error) {
      if (requestId === requestSequence) {
        console.error('Failed to load archive entry preview source:', error);
      }
    }
  }

  watch(
    () => {
      const path = toValue(pathSource);
      const enabled = options.enabled === undefined ? true : toValue(options.enabled);

      return enabled && path ? path : '';
    },
    (nextPath) => {
      const requestId = ++requestSequence;

      revokeOwnedObjectUrl();
      sourceUrl.value = '';

      if (!nextPath) {
        return;
      }

      if (HTTP_URL_PATTERN.test(nextPath)) {
        sourceUrl.value = nextPath;
        return;
      }

      if (!isArchiveLocationPath(nextPath)) {
        sourceUrl.value = (options.resolveLocalUrl ?? convertFileSrc)(nextPath);
        return;
      }

      void loadArchiveSource(nextPath, requestId);
    },
    { immediate: true },
  );

  onBeforeUnmount(() => {
    requestSequence += 1;
    revokeOwnedObjectUrl();
  });

  return { sourceUrl };
}
