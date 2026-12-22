// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION 2026-12-21（P2-2 Photos 视图，行为借鉴 Arke）：
// 只借鉴「按原始比例不裁剪、月份分组、年份沿滚动条」这组**行为**，不复制任何 Arke 代码。
// 本文件刻意做成不依赖 Vue / Pinia 的纯函数，便于判别性单测。
import type { DirEntry } from '@/types/dir-entry';
import { FILE_EXTENSIONS } from '@/constants';

const IMAGE_EXTENSIONS = new Set(FILE_EXTENSIONS.IMAGE.map(ext => ext.toLowerCase()));

/** 只认图片文件；目录、视频、文档一律排除（Photos 视图只呈现照片）。 */
export function isPhotoEntry(entry: DirEntry): boolean {
  if (!entry.is_file || !entry.ext) {
    return false;
  }

  return IMAGE_EXTENSIONS.has(entry.ext.toLowerCase());
}

export interface PhotoMonthGroup {
  /** 稳定键：`YYYY-MM`；无有效时间戳时为 `unknown`。 */
  key: string;
  /** 4 位年份；无有效时间戳时为 null。 */
  year: number | null;
  /** 1–12 的月份；无有效时间戳时为 null。 */
  month: number | null;
  /** 属于该月的图片条目，按修改时间倒序（最新在前）。 */
  entries: DirEntry[];
}

/**
 * 把图片条目按「修改时间」归到年/月分组。
 *
 * - 组间：有日期的按 年→月 倒序（新月份在前），无日期的 `unknown` 组垫底。
 * - 组内：按修改时间倒序（最新在前）。
 * - 修改时间非法（<=0 / NaN / 无效 Date）一律进 `unknown` 组，绝不丢弃条目。
 */
export function groupPhotoEntriesByMonth(entries: DirEntry[]): PhotoMonthGroup[] {
  const byKey = new Map<string, PhotoMonthGroup>();

  for (const entry of entries) {
    if (!isPhotoEntry(entry)) {
      continue;
    }

    let key = 'unknown';
    let year: number | null = null;
    let month: number | null = null;

    const timestamp = entry.modified_time;

    if (Number.isFinite(timestamp) && timestamp > 0) {
      const date = new Date(timestamp);

      if (!Number.isNaN(date.getTime())) {
        year = date.getFullYear();
        month = date.getMonth() + 1;
        key = `${String(year).padStart(4, '0')}-${String(month).padStart(2, '0')}`;
      }
    }

    let group = byKey.get(key);

    if (!group) {
      group = {
        key,
        year,
        month,
        entries: [],
      };
      byKey.set(key, group);
    }

    group.entries.push(entry);
  }

  const groups = [...byKey.values()];

  for (const group of groups) {
    group.entries.sort((a, b) => b.modified_time - a.modified_time);
  }

  groups.sort((a, b) => {
    if (a.year === null) return 1;
    if (b.year === null) return -1;
    if (a.year !== b.year) return b.year - a.year;
    return (b.month ?? 0) - (a.month ?? 0);
  });

  return groups;
}

export interface PhotoYearTick {
  year: number;
  /** 指向该年最新月份分组的 key，供滚动定位。 */
  groupKey: string;
}

/** 年份沿滚动条刻度：每个年份取最新（排在最前）的月份分组作为跳转锚点。 */
export function buildPhotoYearTicks(groups: PhotoMonthGroup[]): PhotoYearTick[] {
  const seen = new Set<number>();
  const ticks: PhotoYearTick[] = [];

  for (const group of groups) {
    if (group.year === null || seen.has(group.year)) {
      continue;
    }

    seen.add(group.year);
    ticks.push({
      year: group.year,
      groupKey: group.key,
    });
  }

  return ticks;
}

/** 布局切换三态循环：list → grid → photos → list（tree 由侧栏树独立控制，不在此列）。 */
export type NavigatorLayoutCycle = 'list' | 'grid' | 'photos';

export function getNextNavigatorLayout(current: NavigatorLayoutCycle): NavigatorLayoutCycle {
  if (current === 'list') return 'grid';
  if (current === 'grid') return 'photos';
  return 'list';
}
