// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import {
  IMAGE_ZOOM_MAX,
  IMAGE_ZOOM_MIN,
  clampImageZoom,
  formatImageZoomPercent,
  stepImageZoom,
  wheelImageZoom,
} from '../image-zoom';

describe('clampImageZoom', () => {
  it('把越界比例收进允许区间', () => {
    expect(clampImageZoom(0.1)).toBe(IMAGE_ZOOM_MIN);
    expect(clampImageZoom(100)).toBe(IMAGE_ZOOM_MAX);
    expect(clampImageZoom(2)).toBe(2);
  });

  it('非法值退回适应窗口（1 倍）', () => {
    expect(clampImageZoom(Number.NaN)).toBe(1);
    expect(clampImageZoom(Number.POSITIVE_INFINITY)).toBe(1);
    expect(clampImageZoom(Number.NEGATIVE_INFINITY)).toBe(1);
  });
});

describe('stepImageZoom', () => {
  it('放大按一步递增，缩小按一步递减', () => {
    expect(stepImageZoom(1, 1)).toBe(1.25);
    expect(stepImageZoom(1, -1)).toBe(0.8);
  });

  it('到上下限后不再继续变化', () => {
    expect(stepImageZoom(IMAGE_ZOOM_MAX, 1)).toBe(IMAGE_ZOOM_MAX);
    expect(stepImageZoom(IMAGE_ZOOM_MIN, -1)).toBe(IMAGE_ZOOM_MIN);
  });

  it('起点非法时先按适应窗口再走一步', () => {
    expect(stepImageZoom(Number.NaN, 1)).toBe(1.25);
  });
});

describe('wheelImageZoom', () => {
  it('向上滚放大、向下滚缩小', () => {
    expect(wheelImageZoom(1, -100)).toBe(1.25);
    expect(wheelImageZoom(1, 100)).toBe(0.8);
  });

  it('没有滚动量或滚动量非法时保持不变', () => {
    expect(wheelImageZoom(2, 0)).toBe(2);
    expect(wheelImageZoom(2, Number.NaN)).toBe(2);
  });
});

describe('formatImageZoomPercent', () => {
  it('按四舍五入显示为百分比', () => {
    expect(formatImageZoomPercent(1)).toBe('100%');
    expect(formatImageZoomPercent(1.25)).toBe('125%');
    expect(formatImageZoomPercent(0.8)).toBe('80%');
  });

  it('越界值先收进区间再显示', () => {
    expect(formatImageZoomPercent(100)).toBe('800%');
    expect(formatImageZoomPercent(0.01)).toBe('25%');
  });
});
