// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineComponent, nextTick, ref } from 'vue';
import { createPinia, setActivePinia } from 'pinia';
import { flushPromises, mount } from '@vue/test-utils';
import {
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from 'vitest';
import type { DirEntry } from '@/types/dir-entry';
import { useInfoPanelImagePreview } from '../use-info-panel-image-preview';
import { useUserSettingsStore } from '@/stores/storage/user-settings';

const mockConvertFileSrc = vi.hoisted(() => vi.fn((path: string) => `asset://${path}`));
const mockInvoke = vi.hoisted(() => vi.fn());
const mockGetImageThumbnail = vi.hoisted(() => vi.fn<(entry: DirEntry, maxDimension?: number) => string | undefined>());
const mockClearThumbnails = vi.hoisted(() => vi.fn());
const mockCreateObjectUrl = vi.hoisted(() => vi.fn<(blob?: Blob) => string>(() => 'blob:archive-image'));
const mockRevokeObjectUrl = vi.hoisted(() => vi.fn());

vi.mock('@tauri-apps/api/core', () => ({
  convertFileSrc: (path: string) => mockConvertFileSrc(path),
  invoke: (...args: unknown[]) => mockInvoke(...args),
}));

vi.mock('@tauri-apps/plugin-store', () => ({
  LazyStore: class {
    async save(): Promise<void> {}

    async set(): Promise<void> {}

    async entries(): Promise<[string, unknown][]> {
      return [];
    }
  },
}));

vi.mock('@tauri-apps/api/event', () => ({
  emit: vi.fn(),
  listen: vi.fn(async () => vi.fn()),
}));

vi.mock('@tauri-apps/api/webview', () => ({
  getCurrentWebview: () => ({
    setZoom: vi.fn(),
  }),
}));

// FORK-MODIFICATION 2026-10-20：移植上游 8908e214 —— appDataDir 改从
// `@/utils/app-dirs` 取（后端统一解析目录），所以 mock 的目标也跟着换。
vi.mock('@/utils/app-dirs', () => ({
  appDataDir: vi.fn(),
  isIsolatedDataDir: vi.fn(async () => false),
}));

vi.mock('@/stores/storage/user-paths', () => ({
  useUserPathsStore: () => ({
    customPaths: {
      appUserDataSettingsPath: '/tmp/user-data/user-settings.json',
    },
  }),
}));

vi.mock('@/modules/navigator/composables/use-navigator-image-thumbnails', () => ({
  useNavigatorImageThumbnails: () => ({
    getImageThumbnail: mockGetImageThumbnail,
    clearThumbnails: mockClearThumbnails,
  }),
}));

function createImageEntry(extension: string, pathSuffix = extension): DirEntry {
  return {
    name: `photo.${extension}`,
    ext: extension,
    path: `C:/media/photo.${pathSuffix}`,
    size: 1024,
    item_count: null,
    modified_time: 123,
    accessed_time: 123,
    created_time: 123,
    mime: 'image/jpeg',
    is_file: true,
    is_dir: false,
    is_symlink: false,
    is_hidden: false,
  };
}

function mountInfoPanelImagePreview(
  selectedEntry = ref<DirEntry | null>(null),
  options?: Parameters<typeof useInfoPanelImagePreview>[1],
) {
  let composable!: ReturnType<typeof useInfoPanelImagePreview>;

  mount(defineComponent({
    setup() {
      composable = useInfoPanelImagePreview(selectedEntry, options);
      return {};
    },
    template: '<div />',
  }));

  return composable;
}

describe('useInfoPanelImagePreview', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    mockGetImageThumbnail.mockReset();
    mockClearThumbnails.mockReset();
    mockConvertFileSrc.mockClear();
    mockInvoke.mockReset();
    mockGetImageThumbnail.mockReturnValue('asset://thumb');
    mockCreateObjectUrl.mockClear();
    mockRevokeObjectUrl.mockClear();
    Object.defineProperty(URL, 'createObjectURL', {
      configurable: true,
      writable: true,
      value: mockCreateObjectUrl,
    });
    Object.defineProperty(URL, 'revokeObjectURL', {
      configurable: true,
      writable: true,
      value: mockRevokeObjectUrl,
    });

    Object.defineProperty(window, 'matchMedia', {
      configurable: true,
      writable: true,
      value: vi.fn(() => ({
        matches: false,
        addEventListener: vi.fn(),
        removeEventListener: vi.fn(),
      })),
    });
  });

  it('uses the original image when the setting is enabled', async () => {
    const userSettingsStore = useUserSettingsStore();
    userSettingsStore.userSettings.navigator.infoPanel.showFullSizeImagePreview = true;

    const selectedEntry = ref<DirEntry | null>(createImageEntry('png'));
    const preview = mountInfoPanelImagePreview(selectedEntry);
    await nextTick();

    expect(preview.imagePreviewSrc.value).toBe('asset://C:/media/photo.png');
    expect(mockGetImageThumbnail).not.toHaveBeenCalled();
    expect(preview.usesThumbnailImagePreview.value).toBe(false);
  });

  it('uses thumbnails for gif files when the setting is disabled', async () => {
    const selectedEntry = ref<DirEntry | null>(createImageEntry('gif'));
    const preview = mountInfoPanelImagePreview(selectedEntry);
    await nextTick();

    expect(preview.imagePreviewSrc.value).toBe('asset://thumb');
    expect(mockGetImageThumbnail).toHaveBeenCalled();
    expect(preview.usesThumbnailImagePreview.value).toBe(true);
  });

  it('uses thumbnails when the setting is disabled', async () => {
    const selectedEntry = ref<DirEntry | null>(createImageEntry('png'));
    const preview = mountInfoPanelImagePreview(selectedEntry);
    await nextTick();

    expect(preview.imagePreviewSrc.value).toBe('asset://thumb');
    expect(mockGetImageThumbnail).toHaveBeenCalled();
    expect(preview.usesThumbnailImagePreview.value).toBe(true);
  });

  it('falls back to the original svg source when thumbnails are unavailable', async () => {
    mockGetImageThumbnail.mockReturnValue(undefined);
    const selectedEntry = ref<DirEntry | null>(createImageEntry('svg'));
    const preview = mountInfoPanelImagePreview(selectedEntry);
    await nextTick();

    expect(preview.imagePreviewSrc.value).toBe('asset://C:/media/photo.svg');
  });

  it('keeps the shared thumbnail cache when switching between image entries in thumbnail mode', async () => {
    const selectedEntry = ref<DirEntry | null>(createImageEntry('png'));
    mountInfoPanelImagePreview(selectedEntry);
    mockClearThumbnails.mockClear();

    selectedEntry.value = createImageEntry('jpg', 'jpg');
    await nextTick();

    expect(mockClearThumbnails).not.toHaveBeenCalled();
  });

  it('does not clear thumbnails when original preview is enabled', async () => {
    const userSettingsStore = useUserSettingsStore();
    userSettingsStore.userSettings.navigator.infoPanel.showFullSizeImagePreview = true;

    const selectedEntry = ref<DirEntry | null>(createImageEntry('png'));
    mountInfoPanelImagePreview(selectedEntry);
    await nextTick();
    mockClearThumbnails.mockClear();

    selectedEntry.value = createImageEntry('jpg', 'jpg');
    await nextTick();

    expect(mockClearThumbnails).not.toHaveBeenCalled();
  });

  it('keeps the shared thumbnail cache when switching from original preview back to thumbnails', async () => {
    const userSettingsStore = useUserSettingsStore();
    userSettingsStore.userSettings.navigator.infoPanel.showFullSizeImagePreview = true;

    const selectedEntry = ref<DirEntry | null>(createImageEntry('png'));
    mountInfoPanelImagePreview(selectedEntry);
    await nextTick();
    mockClearThumbnails.mockClear();

    userSettingsStore.userSettings.navigator.infoPanel.showFullSizeImagePreview = false;
    await nextTick();

    expect(mockClearThumbnails).not.toHaveBeenCalled();
  });

  it('loads archive entry images through read_file_binary as blob urls', async () => {
    mockInvoke.mockResolvedValue([1, 2, 3, 4]);
    const entry = createImageEntry('png');
    entry.path = 'sfm://archive/C:/media/photo.zip::docs/photo.png';
    entry.mime = 'image/png';

    const selectedEntry = ref<DirEntry | null>(entry);
    const preview = mountInfoPanelImagePreview(selectedEntry);
    await flushPromises();

    expect(mockInvoke).toHaveBeenCalledWith('read_file_binary', { path: entry.path });
    expect(mockConvertFileSrc).not.toHaveBeenCalled();
    expect(mockGetImageThumbnail).not.toHaveBeenCalled();
    expect(preview.usesThumbnailImagePreview.value).toBe(false);
    expect(preview.mediaSrc.value).toBe('blob:archive-image');
    expect(preview.imagePreviewSrc.value).toBe('blob:archive-image');
    expect(mockCreateObjectUrl).toHaveBeenCalledTimes(1);

    const blob = mockCreateObjectUrl.mock.calls[0]?.[0];
    expect(blob?.type).toBe('image/png');
  });

  it('revokes the previous archive blob url when switching to another archive image', async () => {
    mockInvoke
      .mockResolvedValueOnce([1, 2])
      .mockResolvedValueOnce([3, 4]);
    mockCreateObjectUrl
      .mockReturnValueOnce('blob:archive-first')
      .mockReturnValueOnce('blob:archive-second');

    const first = createImageEntry('png');
    first.path = 'sfm://archive/C:/media/photo.zip::docs/first.png';
    const second = createImageEntry('jpg');
    second.path = 'sfm://archive/C:/media/photo.zip::docs/second.jpg';

    const selectedEntry = ref<DirEntry | null>(first);
    const preview = mountInfoPanelImagePreview(selectedEntry);
    await flushPromises();
    expect(preview.imagePreviewSrc.value).toBe('blob:archive-first');

    selectedEntry.value = second;
    await flushPromises();

    expect(mockRevokeObjectUrl).toHaveBeenCalledWith('blob:archive-first');
    expect(preview.imagePreviewSrc.value).toBe('blob:archive-second');
    expect(mockConvertFileSrc).not.toHaveBeenCalled();
  });

  it('keeps existing local image behavior after visiting an archive image', async () => {
    mockInvoke.mockResolvedValue([1, 2, 3]);
    const archiveEntry = createImageEntry('png');
    archiveEntry.path = 'sfm://archive/C:/media/photo.zip::docs/photo.png';

    const selectedEntry = ref<DirEntry | null>(archiveEntry);
    const preview = mountInfoPanelImagePreview(selectedEntry);
    await flushPromises();
    expect(preview.imagePreviewSrc.value).toBe('blob:archive-image');

    selectedEntry.value = createImageEntry('png');
    await nextTick();
    await flushPromises();

    expect(mockRevokeObjectUrl).toHaveBeenCalledWith('blob:archive-image');
    expect(preview.imagePreviewSrc.value).toBe('asset://thumb');
  });

  it('renders archive PSD entries through the backend preview cache instead of blob urls', async () => {
    mockInvoke.mockResolvedValue('C:/cache/archive-preview.png');
    const entry = createImageEntry('psd');
    entry.path = 'sfm://archive/C:/media/art.zip::docs/photo.psd';
    entry.mime = 'image/vnd.adobe.photoshop';

    const selectedEntry = ref<DirEntry | null>(entry);
    const preview = mountInfoPanelImagePreview(selectedEntry);
    await flushPromises();

    expect(mockInvoke).toHaveBeenCalledWith('generate_psd_preview', {
      path: entry.path,
      maxDimension: 1024,
    });
    expect(mockConvertFileSrc).toHaveBeenCalledWith('C:/cache/archive-preview.png');
    expect(mockCreateObjectUrl).not.toHaveBeenCalled();
    expect(preview.usesThumbnailImagePreview.value).toBe(false);
    expect(preview.mediaSrc.value).toBe('asset://C:/cache/archive-preview.png');
    expect(preview.imagePreviewSrc.value).toBe('asset://C:/cache/archive-preview.png');
  });

  it('loads archive video and pdf entries through read_file_binary with extension mime types', async () => {
    mockInvoke
      .mockResolvedValueOnce([1, 2])
      .mockResolvedValueOnce([3, 4]);
    mockCreateObjectUrl
      .mockReturnValueOnce('blob:archive-video')
      .mockReturnValueOnce('blob:archive-pdf');

    const videoEntry = createImageEntry('mp4');
    videoEntry.path = 'sfm://archive/C:/media/demo.zip::media/clip.mp4';
    videoEntry.mime = 'application/octet-stream';

    const selectedEntry = ref<DirEntry | null>(videoEntry);
    const preview = mountInfoPanelImagePreview(selectedEntry);
    await flushPromises();

    expect(preview.mediaSrc.value).toBe('blob:archive-video');
    expect(mockCreateObjectUrl.mock.calls[0]?.[0]?.type).toBe('video/mp4');

    const pdfEntry = createImageEntry('pdf');
    pdfEntry.path = 'sfm://archive/C:/media/demo.zip::docs/viewer.pdf';
    pdfEntry.mime = null;

    selectedEntry.value = pdfEntry;
    await flushPromises();

    expect(preview.mediaSrc.value).toBe('blob:archive-pdf');
    expect(mockCreateObjectUrl.mock.calls[1]?.[0]?.type).toBe('application/pdf');
    expect(mockRevokeObjectUrl).toHaveBeenCalledWith('blob:archive-video');
  });

  it('does not read archive bytes while the preview gate is closed', async () => {
    mockInvoke.mockResolvedValue([1, 2, 3]);
    const enabled = ref(false);
    const entry = createImageEntry('png');
    entry.path = 'sfm://archive/C:/media/photo.zip::docs/photo.png';

    const selectedEntry = ref<DirEntry | null>(entry);
    const preview = mountInfoPanelImagePreview(selectedEntry, { enabled });
    await flushPromises();

    expect(mockInvoke).not.toHaveBeenCalled();
    expect(preview.imagePreviewSrc.value).toBe('');

    enabled.value = true;
    await flushPromises();

    expect(mockInvoke).toHaveBeenCalledWith('read_file_binary', { path: entry.path });
    expect(preview.imagePreviewSrc.value).toBe('blob:archive-image');
  });
});
