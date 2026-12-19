// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineComponent, nextTick, ref } from 'vue';
import { flushPromises, mount } from '@vue/test-utils';
import {
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from 'vitest';
import {
  createArchiveEntryBlobUrl,
  useFileDisplaySource,
} from '../use-file-display-source';
import { guessPreviewMimeType, resolvePreviewMimeType } from '@/utils/preview-mime';

const mockConvertFileSrc = vi.hoisted(() => vi.fn((path: string) => `asset://${path}`));
const mockInvoke = vi.hoisted(() => vi.fn());
const mockCreateObjectUrl = vi.hoisted(() => vi.fn<(blob?: Blob) => string>(() => 'blob:archive-entry'));
const mockRevokeObjectUrl = vi.hoisted(() => vi.fn());

vi.mock('@tauri-apps/api/core', () => ({
  convertFileSrc: (path: string) => mockConvertFileSrc(path),
  invoke: (...args: unknown[]) => mockInvoke(...args),
}));

function mountFileDisplaySource(
  pathSource: Parameters<typeof useFileDisplaySource>[0],
  options?: Parameters<typeof useFileDisplaySource>[1],
) {
  let sourceUrl!: ReturnType<typeof useFileDisplaySource>['sourceUrl'];

  const wrapper = mount(defineComponent({
    setup() {
      ({ sourceUrl } = useFileDisplaySource(pathSource, options));
      return {};
    },
    template: '<div />',
  }));

  return {
    sourceUrl,
    wrapper,
  };
}

describe('useFileDisplaySource', () => {
  beforeEach(() => {
    mockConvertFileSrc.mockClear();
    mockInvoke.mockReset();
    mockInvoke.mockResolvedValue([1, 2, 3]);
    mockCreateObjectUrl.mockReset();
    mockCreateObjectUrl.mockReturnValue('blob:archive-entry');
    mockRevokeObjectUrl.mockReset();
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
  });

  it('resolves local paths through convertFileSrc without reading file bytes', async () => {
    const path = ref('C:/media/photo.png');
    const { sourceUrl } = mountFileDisplaySource(path);

    await nextTick();

    expect(sourceUrl.value).toBe('asset://C:/media/photo.png');
    expect(mockConvertFileSrc).toHaveBeenCalledWith('C:/media/photo.png');
    expect(mockInvoke).not.toHaveBeenCalled();
  });

  it('passes http urls through unchanged', async () => {
    const path = ref('https://example.com/photo.png?size=large');
    const { sourceUrl } = mountFileDisplaySource(path);

    await nextTick();

    expect(sourceUrl.value).toBe('https://example.com/photo.png?size=large');
    expect(mockConvertFileSrc).not.toHaveBeenCalled();
    expect(mockInvoke).not.toHaveBeenCalled();
  });

  it('loads archive entries through read_file_binary as blob urls with a guessed mime type', async () => {
    const archivePath = 'sfm://archive/C:/media/photo.zip::docs/photo.png';
    const path = ref(archivePath);
    const { sourceUrl } = mountFileDisplaySource(path);

    await flushPromises();

    expect(mockInvoke).toHaveBeenCalledWith('read_file_binary', { path: archivePath });
    expect(sourceUrl.value).toBe('blob:archive-entry');
    expect(mockConvertFileSrc).not.toHaveBeenCalled();
    expect(mockCreateObjectUrl).toHaveBeenCalledTimes(1);

    const blob = mockCreateObjectUrl.mock.calls[0]?.[0];
    expect(blob?.type).toBe('image/png');
  });

  it('prefers an explicit mime type and falls back to the extension for generic mime types', async () => {
    mockInvoke.mockResolvedValue([1, 2, 3]);

    await createArchiveEntryBlobUrl('sfm://archive/C:/media/photo.zip::docs/clip.mp4', 'video/x-custom');
    await createArchiveEntryBlobUrl('sfm://archive/C:/media/photo.zip::docs/clip.mp4', 'application/octet-stream');

    const firstBlob = mockCreateObjectUrl.mock.calls[0]?.[0];
    const secondBlob = mockCreateObjectUrl.mock.calls[1]?.[0];

    expect(firstBlob?.type).toBe('video/x-custom');
    expect(secondBlob?.type).toBe('video/mp4');
  });

  it('revokes the previous archive blob url when switching to another archive entry', async () => {
    mockInvoke
      .mockResolvedValueOnce([1, 2])
      .mockResolvedValueOnce([3, 4]);
    mockCreateObjectUrl
      .mockReturnValueOnce('blob:archive-first')
      .mockReturnValueOnce('blob:archive-second');

    const path = ref('sfm://archive/C:/media/photo.zip::docs/first.png');
    const { sourceUrl } = mountFileDisplaySource(path);
    await flushPromises();
    expect(sourceUrl.value).toBe('blob:archive-first');

    path.value = 'sfm://archive/C:/media/photo.zip::docs/second.png';
    await flushPromises();

    expect(mockRevokeObjectUrl).toHaveBeenCalledWith('blob:archive-first');
    expect(sourceUrl.value).toBe('blob:archive-second');
  });

  it('does not load archive entries while disabled and loads once enabled', async () => {
    const enabled = ref(false);
    const path = ref('sfm://archive/C:/media/photo.zip::docs/photo.pdf');
    const { sourceUrl } = mountFileDisplaySource(path, { enabled });

    await nextTick();
    expect(mockInvoke).not.toHaveBeenCalled();
    expect(sourceUrl.value).toBe('');

    enabled.value = true;
    await flushPromises();

    expect(mockInvoke).toHaveBeenCalledWith(
      'read_file_binary',
      { path: 'sfm://archive/C:/media/photo.zip::docs/photo.pdf' },
    );
    expect(sourceUrl.value).toBe('blob:archive-entry');
  });

  it('can delegate archive resolution to a custom loader', async () => {
    const path = ref('sfm://archive/C:/media/photo.zip::docs/photo.psd');
    const resolveArchiveUrl = vi.fn(async (archivePath: string) => {
      void archivePath;
      return 'asset://C:/cache/preview.png';
    });
    const { sourceUrl } = mountFileDisplaySource(path, { resolveArchiveUrl });

    await flushPromises();

    expect(resolveArchiveUrl).toHaveBeenCalledTimes(1);
    expect(resolveArchiveUrl.mock.calls[0]?.[0]).toBe(path.value);
    expect(sourceUrl.value).toBe('asset://C:/cache/preview.png');
    expect(mockInvoke).not.toHaveBeenCalled();
  });

  it('revokes the owned blob url on unmount', async () => {
    const path = ref('sfm://archive/C:/media/photo.zip::docs/photo.png');
    const { wrapper } = mountFileDisplaySource(path);

    await flushPromises();
    wrapper.unmount();

    expect(mockRevokeObjectUrl).toHaveBeenCalledWith('blob:archive-entry');
  });
});

describe('preview mime helpers', () => {
  it('guesses mime types from archive entry extensions', () => {
    expect(guessPreviewMimeType('sfm://archive/C:/a.zip::docs/photo.PSD')).toBe('image/vnd.adobe.photoshop');
    expect(guessPreviewMimeType('sfm://archive/C:/a.zip::docs/clip.mp4')).toBe('video/mp4');
    expect(guessPreviewMimeType('sfm://archive/C:/a.zip::docs/readme.pdf?download=1')).toBe('application/pdf');
    expect(guessPreviewMimeType('sfm://archive/C:/a.zip::docs/unknown')).toBe('application/octet-stream');
  });

  it('respects non-generic explicit mime types', () => {
    expect(resolvePreviewMimeType('x.mp4', 'video/quicktime')).toBe('video/quicktime');
    expect(resolvePreviewMimeType('x.mp4', 'application/octet-stream')).toBe('video/mp4');
    expect(resolvePreviewMimeType('x.mp4', null)).toBe('video/mp4');
  });
});
