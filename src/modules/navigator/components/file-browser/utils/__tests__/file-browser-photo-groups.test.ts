// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import type { DirEntry } from '@/types/dir-entry';
import {
  buildPhotoYearTicks,
  getNextNavigatorLayout,
  groupPhotoEntriesByMonth,
  isPhotoEntry,
} from '../file-browser-photo-groups';

function makeEntry(name: string, ext: string | null, modifiedTime: number, overrides: Partial<DirEntry> = {}): DirEntry {
  return {
    name,
    ext,
    path: `C:/photos/${name}`,
    size: 100,
    item_count: null,
    modified_time: modifiedTime,
    accessed_time: modifiedTime,
    created_time: modifiedTime,
    mime: null,
    is_file: true,
    is_dir: false,
    is_symlink: false,
    is_hidden: false,
    ...overrides,
  };
}

// 用本地时间构造，避免 UTC 时区导致月份错位。
function localTime(year: number, monthIndex: number, day = 15): number {
  return new Date(year, monthIndex, day).getTime();
}

describe('isPhotoEntry', () => {
  it('认图片扩展名（大小写不敏感）', () => {
    expect(isPhotoEntry(makeEntry('a.jpg', 'jpg', 1))).toBe(true);
    expect(isPhotoEntry(makeEntry('b.PNG', 'PNG', 1))).toBe(true);
  });

  it('排除视频、文档、目录与无扩展名条目', () => {
    expect(isPhotoEntry(makeEntry('v.mp4', 'mp4', 1))).toBe(false);
    expect(isPhotoEntry(makeEntry('d.txt', 'txt', 1))).toBe(false);
    expect(isPhotoEntry(makeEntry('n', '', 1))).toBe(false);
    expect(isPhotoEntry(makeEntry('dir', null, 1, {
      is_file: false,
      is_dir: true,
    }))).toBe(false);
  });
});

describe('groupPhotoEntriesByMonth', () => {
  it('跨月：按月份倒序分组，组内按时间倒序', () => {
    const groups = groupPhotoEntriesByMonth([
      makeEntry('jan-late.jpg', 'jpg', localTime(2025, 0, 25)),
      makeEntry('feb.jpg', 'jpg', localTime(2025, 1, 5)),
      makeEntry('jan-early.jpg', 'jpg', localTime(2025, 0, 2)),
    ]);

    expect(groups.map(group => group.key)).toEqual(['2025-02', '2025-01']);
    expect(groups[0].entries.map(entry => entry.name)).toEqual(['feb.jpg']);
    expect(groups[1].entries.map(entry => entry.name)).toEqual(['jan-late.jpg', 'jan-early.jpg']);
  });

  it('跨年：年份新的在前，年年月月都按倒序', () => {
    const groups = groupPhotoEntriesByMonth([
      makeEntry('2024dec.jpg', 'jpg', localTime(2024, 11)),
      makeEntry('2025jan.jpg', 'jpg', localTime(2025, 0)),
      makeEntry('2024nov.jpg', 'jpg', localTime(2024, 10)),
    ]);

    expect(groups.map(group => group.key)).toEqual(['2025-01', '2024-12', '2024-11']);
    expect(groups.map(group => group.year)).toEqual([2025, 2024, 2024]);
  });

  it('非图片条目被过滤，不产生分组', () => {
    const groups = groupPhotoEntriesByMonth([
      makeEntry('v.mp4', 'mp4', localTime(2025, 0)),
      makeEntry('d.txt', 'txt', localTime(2025, 0)),
    ]);

    expect(groups).toEqual([]);
  });

  it('无/非法时间戳兜底进 unknown 组并垫底，不丢条目', () => {
    const groups = groupPhotoEntriesByMonth([
      makeEntry('zero.jpg', 'jpg', 0),
      makeEntry('nan.jpg', 'jpg', Number.NaN),
      makeEntry('valid.jpg', 'jpg', localTime(2025, 0)),
    ]);

    expect(groups.map(group => group.key)).toEqual(['2025-01', 'unknown']);
    expect(groups[1].entries.map(entry => entry.name).sort()).toEqual(['nan.jpg', 'zero.jpg']);
    expect(groups[1].year).toBeNull();
    expect(groups[1].month).toBeNull();
  });

  it('同月同时间戳稳定保留条目', () => {
    const ts = localTime(2025, 4, 10);
    const groups = groupPhotoEntriesByMonth([
      makeEntry('a.jpg', 'jpg', ts),
      makeEntry('b.jpg', 'jpg', ts),
    ]);

    expect(groups).toHaveLength(1);
    expect(groups[0].entries).toHaveLength(2);
  });
});

describe('buildPhotoYearTicks', () => {
  it('每年一个刻度，指向该年最新月份', () => {
    const groups = groupPhotoEntriesByMonth([
      makeEntry('2024dec.jpg', 'jpg', localTime(2024, 11)),
      makeEntry('2025feb.jpg', 'jpg', localTime(2025, 1)),
      makeEntry('2025jan.jpg', 'jpg', localTime(2025, 0)),
    ]);

    expect(buildPhotoYearTicks(groups)).toEqual([
      {
        year: 2025,
        groupKey: '2025-02',
      },
      {
        year: 2024,
        groupKey: '2024-12',
      },
    ]);
  });

  it('unknown 组不产生刻度', () => {
    const groups = groupPhotoEntriesByMonth([makeEntry('zero.jpg', 'jpg', 0)]);
    expect(buildPhotoYearTicks(groups)).toEqual([]);
  });
});

describe('getNextNavigatorLayout', () => {
  it('三态循环 list → grid → photos → list', () => {
    expect(getNextNavigatorLayout('list')).toBe('grid');
    expect(getNextNavigatorLayout('grid')).toBe('photos');
    expect(getNextNavigatorLayout('photos')).toBe('list');
  });
});
