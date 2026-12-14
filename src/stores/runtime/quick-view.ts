// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { ref, computed, markRaw, shallowRef } from 'vue';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { toast, ToastStatic } from '@/components/ui/toaster';
import { i18n } from '@/localization';
import type { DirContents } from '@/types/dir-entry';
import { getParentDirectory } from '@/utils/normalize-path';
import {
  emitAuxiliaryWindowEvent,
  findAuxiliaryWindow,
  releaseAuxiliaryWindow,
  runAuxiliaryWindowTask,
} from '@/utils/auxiliary-windows';

export type QuickViewFileType = 'image' | 'video' | 'audio' | 'pdf' | 'text' | 'unsupported';

const IMAGE_EXTENSIONS = ['jpg', 'jpeg', 'png', 'gif', 'webp', 'svg', 'bmp', 'ico', 'tiff', 'tif', 'avif', 'psd'];
const VIDEO_EXTENSIONS = ['mp4', 'webm', 'ogg', 'ogv', 'mov', 'avi', 'mkv', 'm4v', 'wmv', 'flv'];
const AUDIO_EXTENSIONS = ['mp3', 'wav', 'ogg', 'oga', 'flac', 'aac', 'm4a', 'wma', 'opus'];
const PDF_EXTENSIONS = ['pdf'];
const TEXT_EXTENSIONS = ['txt', 'md', 'json', 'xml', 'html', 'css', 'js', 'ts', 'vue', 'jsx', 'tsx', 'yaml', 'yml', 'toml', 'ini', 'cfg', 'conf', 'log', 'sh', 'bash', 'zsh', 'ps1', 'bat', 'cmd', 'py', 'rb', 'rs', 'go', 'java', 'c', 'cpp', 'h', 'hpp', 'cs', 'swift', 'kt', 'php', 'sql', 'graphql', 'env', 'gitignore', 'dockerignore', 'editorconfig', 'prettierrc', 'eslintrc'];

export function isHttpOrHttpsUrl(value: string): boolean {
  return /^https?:\/\//i.test(value);
}

export function getFileExtension(path: string): string {
  let candidate = path;

  if (isHttpOrHttpsUrl(path)) {
    try {
      candidate = new URL(path).pathname;
    }
    catch {
      candidate = path.split('?')[0]?.split('#')[0] ?? path;
    }
  }
  else {
    candidate = path.split('?')[0]?.split('#')[0] ?? path;
  }

  const parts = candidate.split('.');
  return parts.length > 1 ? parts[parts.length - 1].toLowerCase() : '';
}

export function getFileName(path: string): string {
  if (isHttpOrHttpsUrl(path)) {
    try {
      const parsed = new URL(path);
      const segments = parsed.pathname.split('/').filter(Boolean);
      return segments[segments.length - 1] || parsed.hostname;
    }
    catch {
    }
  }

  const normalized = path.replace(/\\/g, '/');
  const parts = normalized.split('/');
  return parts[parts.length - 1] || '';
}

export function determineFileType(path: string): QuickViewFileType {
  const extension = getFileExtension(path);

  if (IMAGE_EXTENSIONS.includes(extension)) return 'image';
  if (VIDEO_EXTENSIONS.includes(extension)) return 'video';
  if (AUDIO_EXTENSIONS.includes(extension)) return 'audio';
  if (PDF_EXTENSIONS.includes(extension)) return 'pdf';
  if (TEXT_EXTENSIONS.includes(extension)) return 'text';

  return 'unsupported';
}

export function isQuickViewSupported(path: string): boolean {
  return determineFileType(path) !== 'unsupported';
}

/**
 * 是不是 PSD（Photoshop）文档。
 *
 * 浏览器渲染不了 PSD，快速查看页必须改走后端渲染出的 PNG 预览，
 * 所以这条判断同时被「显示哪张图」和「要不要显示加载态」两处使用。
 */
export function isPsdPath(path: string): boolean {
  return getFileExtension(path) === 'psd';
}

/**
 * 左右方向键在当前语境下允许步进的兄弟路径。
 *
 * 用户对图片的期待是「上一张 / 下一张图片」，不是「上一个 / 下一个支持快速查看的文件」：
 * 夹着 PDF、文本时按全量列表步进，会跳到根本没有画面的条目上。
 * 只有当前文件是图片时才把列表收窄到图片；其它类型保持原有的全量兄弟导航行为。
 *
 * 收窄后如果连当前文件自己都不在列表里（调用方给的列表与当前文件不匹配），
 * 就退回全量列表 —— 宁可多走一项，也不要让左右键变成死键。
 */
export function filterSiblingPathsForNavigation(
  siblingPaths: readonly string[],
  referencePath: string,
): string[] {
  if (determineFileType(referencePath) !== 'image') {
    return [...siblingPaths];
  }

  const imagePaths = siblingPaths.filter(path => determineFileType(path) === 'image');

  if (imagePaths.length === 0 || !imagePaths.includes(referencePath)) {
    return [...siblingPaths];
  }

  return imagePaths;
}

export function quickViewSupportedPathsFromVisibleEntries(
  entries: readonly {
    path: string;
    is_file: boolean;
  }[],
): string[] {
  const paths: string[] = [];

  for (const entry of entries) {
    if (entry.is_file && isQuickViewSupported(entry.path)) {
      paths.push(entry.path);
    }
  }

  return paths;
}

export async function fetchQuickViewSiblingPathsFromDisk(filePath: string): Promise<string[]> {
  if (isHttpOrHttpsUrl(filePath)) {
    return [filePath];
  }

  const parentDir = getParentDirectory(filePath);

  if (!parentDir) {
    return [filePath];
  }

  try {
    const contents = await invoke<DirContents>('read_dir', { path: parentDir });
    const paths = contents.entries
      .filter(entry => entry.is_file && isQuickViewSupported(entry.path))
      .map(entry => entry.path)
      .sort((pathA, pathB) =>
        getFileName(pathA).localeCompare(getFileName(pathB), undefined, { sensitivity: 'base' }),
      );

    if (paths.length === 0) {
      return [filePath];
    }

    if (!paths.includes(filePath)) {
      return [filePath];
    }

    return paths;
  }
  catch {
    return [filePath];
  }
}

export function getFileAssetUrl(path: string): string {
  if (!path) return '';
  return convertFileSrc(path);
}

export function getQuickViewDisplayUrl(pathOrUrl: string): string {
  if (!pathOrUrl) return '';

  if (isHttpOrHttpsUrl(pathOrUrl)) {
    return pathOrUrl;
  }

  return convertFileSrc(pathOrUrl);
}

export const QUICK_VIEW_DISPLAYED_PATH_CHANGED_EVENT = 'quick-view:displayed-path-changed';
export const QUICK_VIEW_LOAD_FILE_EVENT = 'quick-view:load-file';
export const PRINT_VIEW_LOAD_FILE_EVENT = 'quick-view:load-file:print-view';
/**
 * 快速查看窗口关闭时发给主窗口的事件，`path` 是「最后看的那张」。
 *
 * 与 `QUICK_VIEW_DISPLAYED_PATH_CHANGED_EVENT` 的区别：那个是「当前显示变成了什么」，
 * 关闭时也会发一次 `null`，主窗口无从知道关之前停在哪；这个事件专门用于
 * 「退出查看后回到文件列表并定位到该文件」。
 */
export const QUICK_VIEW_CLOSED_EVENT = 'quick-view:closed';

async function runAuxiliaryWindowSteps(
  isCurrent: () => boolean,
  steps: Array<() => Promise<void | boolean>>,
): Promise<boolean> {
  for (const step of steps) {
    if (!isCurrent()) {
      return false;
    }

    const stepResult = await step();

    if (stepResult === false) {
      return false;
    }
  }

  return isCurrent();
}

export const useQuickViewStore = defineStore('quickView', () => {
  const currentFilePath = ref<string | null>(null);
  const isLoading = ref(false);
  const lastOpenedPath = ref<string | null>(null);
  const displayedPathEventUnlisteners = shallowRef<UnlistenFn[]>([]);

  const fileType = computed((): QuickViewFileType => {
    if (!currentFilePath.value) return 'unsupported';
    return determineFileType(currentFilePath.value);
  });

  const fileName = computed((): string => {
    if (!currentFilePath.value) return '';
    return getFileName(currentFilePath.value);
  });

  const fileAssetUrl = computed((): string => {
    if (!currentFilePath.value) return '';
    return getQuickViewDisplayUrl(currentFilePath.value);
  });

  async function getQuickViewWindow() {
    return findAuxiliaryWindow('quick-view');
  }

  async function getPrintViewWindow() {
    return findAuxiliaryWindow('print-view');
  }

  function showUnsupportedFileToast(
    fileName: string,
    context: 'quickView' | 'printView',
  ): void {
    const { t } = i18n.global;
    const titleTranslationKey = context === 'printView'
      ? 'notifications.printViewFileIsNotSupported'
      : 'notifications.quickViewFileIsNotSupported';

    toast.custom(markRaw(ToastStatic), {
      componentProps: {
        data: {
          title: t(titleTranslationKey),
          description: fileName,
        },
      },
      duration: 3000,
    });
  }

  async function openFileFromMainWindow(
    path: string,
    siblingPaths?: string[] | null,
  ): Promise<boolean> {
    const type = determineFileType(path);

    if (type === 'unsupported') {
      showUnsupportedFileToast(getFileName(path), 'quickView');
      return false;
    }

    const opened = await runAuxiliaryWindowTask('quick-view', async ({ window: quickWindow, isCurrent }) => {
      return runAuxiliaryWindowSteps(isCurrent, [
        () => quickWindow.setTitle(`FluxFile | Quick View - ${getFileName(path)}`),
        () => emitAuxiliaryWindowEvent('quick-view', QUICK_VIEW_LOAD_FILE_EVENT, {
          path,
          siblingPaths:
            siblingPaths === undefined || siblingPaths === null || siblingPaths.length === 0
              ? null
              : siblingPaths,
        }),
        () => quickWindow.center(),
        () => quickWindow.show(),
        () => quickWindow.setFocus(),
      ]);
    });

    if (opened) {
      lastOpenedPath.value = path;
    }

    return opened ?? false;
  }

  async function openPrintViewFromMainWindow(path: string): Promise<boolean> {
    const type = determineFileType(path);

    if (type === 'unsupported' || type === 'audio') {
      showUnsupportedFileToast(getFileName(path), 'printView');
      return false;
    }

    const opened = await runAuxiliaryWindowTask('print-view', async ({ window: printWindow, isCurrent }) => {
      return runAuxiliaryWindowSteps(isCurrent, [
        () => printWindow.setTitle(`FluxFile | Print - ${getFileName(path)}`),
        () => printWindow.center(),
        () => printWindow.show(),
        () => printWindow.setFocus(),
        async () => {
          const didEmitLoadEvent = await emitAuxiliaryWindowEvent('print-view', PRINT_VIEW_LOAD_FILE_EVENT, {
            path,
            siblingPaths: null,
          });

          return didEmitLoadEvent;
        },
      ]);
    });

    return opened ?? false;
  }

  function loadFile(path: string): void {
    currentFilePath.value = path;
    isLoading.value = false;
  }

  async function closeWindow(): Promise<void> {
    await releaseAuxiliaryWindow('quick-view');
    lastOpenedPath.value = null;
  }

  async function isWindowVisible(): Promise<boolean> {
    const quickWindow = await getQuickViewWindow();

    if (quickWindow) {
      return await quickWindow.isVisible();
    }

    return false;
  }

  async function toggleQuickView(
    path: string,
    siblingPaths?: string[] | null,
  ): Promise<boolean> {
    const isVisible = await isWindowVisible();

    if (isVisible && lastOpenedPath.value === path) {
      await closeWindow();
      return true;
    }

    return await openFileFromMainWindow(path, siblingPaths);
  }

  async function ensureMainWindowDisplayedPathListener(): Promise<void> {
    if (displayedPathEventUnlisteners.value.length > 0) {
      return;
    }

    if (getCurrentWebviewWindow().label !== 'main') {
      return;
    }

    const unlisten = await listen<{ path: string | null }>(
      QUICK_VIEW_DISPLAYED_PATH_CHANGED_EVENT,
      (event) => {
        lastOpenedPath.value = event.payload.path;
      },
    );

    displayedPathEventUnlisteners.value = [unlisten];
  }

  return {
    currentFilePath,
    isLoading,
    fileType,
    fileName,
    fileAssetUrl,
    lastOpenedPath,
    loadFile,
    openFileFromMainWindow,
    openPrintViewFromMainWindow,
    closeWindow,
    isWindowVisible,
    toggleQuickView,
    getQuickViewWindow,
    getPrintViewWindow,
    ensureMainWindowDisplayedPathListener,
  };
});
