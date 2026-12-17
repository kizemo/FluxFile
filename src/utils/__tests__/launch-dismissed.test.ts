// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import {
  addDismissedLaunchPath,
  DISMISSED_LAUNCH_PATHS_STORAGE_KEY,
  filterDismissedLaunchTargets,
  getLaunchPathKey,
  isLaunchPathDismissed,
  MAX_DISMISSED_LAUNCH_PATHS,
  parseDismissedLaunchPaths,
  removeDismissedLaunchPath,
} from '@/utils/launch-dismissed';

describe('启动参数的关闭记忆', () => {
  it('存储键固定', () => {
    expect(DISMISSED_LAUNCH_PATHS_STORAGE_KEY).toBe('dismissedLaunchPaths');
  });

  it('盘符路径的大小写不影响比较', () => {
    expect(getLaunchPathKey('C:/Users/aleks/Projects')).toBe('c:/users/aleks/projects');
    expect(isLaunchPathDismissed('c:/users/aleks/projects', ['C:/Users/aleks/Projects'])).toBe(true);
    expect(isLaunchPathDismissed('D:/Docs', ['C:/Users/aleks/Projects'])).toBe(false);
  });

  it('记进关闭记忆时去重', () => {
    const first = addDismissedLaunchPath([], 'C:/Users/aleks/Projects');
    const second = addDismissedLaunchPath(first, 'c:/users/aleks/projects');

    expect(second).toHaveLength(1);
    expect(second[0]).toBe('c:/users/aleks/projects');
  });

  it('关闭记忆名单限长，超出后丢掉最旧的', () => {
    let list: string[] = [];

    for (let index = 0; index < MAX_DISMISSED_LAUNCH_PATHS + 10; index += 1) {
      list = addDismissedLaunchPath(list, `D:/dir-${index}`);
    }

    expect(list).toHaveLength(MAX_DISMISSED_LAUNCH_PATHS);
    expect(list[0]).toBe('d:/dir-10');
  });

  it('手动打开会解除关闭记忆', () => {
    const list = addDismissedLaunchPath([], 'C:/Users/aleks/Projects');

    expect(removeDismissedLaunchPath(list, 'C:/Users/aleks/Projects')).toEqual([]);
  });

  it('过滤掉被关掉过的启动目标', () => {
    const targets = [
      { directoryPath: 'C:/Launch' },
      { directoryPath: 'D:/Docs' },
    ];

    const filtered = filterDismissedLaunchTargets(targets, ['c:/launch']);

    expect(filtered).toHaveLength(1);
    expect(filtered[0].directoryPath).toBe('D:/Docs');
  });

  it('解析存储里的名单时只认字符串并去重', () => {
    expect(parseDismissedLaunchPaths(['C:/Launch', 'c:/launch', 42, null, 'D:/Docs']))
      .toEqual(['c:/launch', 'd:/docs']);
    expect(parseDismissedLaunchPaths(undefined)).toEqual([]);
  });
});
