// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

/**
 * 图片缩放的比例算术。
 *
 * 抽成纯函数是为了让「放大 / 缩小 / 上下限 / 百分比显示」这几条能被单测钉住：
 * 缩放状态挂在组件里，一旦上下限写错，只能靠肉眼在真机上试出来。
 */

/** 最小缩放比例（25%）。 */
export const IMAGE_ZOOM_MIN = 0.25;

/** 最大缩放比例（800%）。 */
export const IMAGE_ZOOM_MAX = 8;

/** 单次缩放的倍率：每次按 1.25 倍递增 / 递减。 */
export const IMAGE_ZOOM_STEP = 1.25;

/** 把任意比例收进允许区间；非法值（NaN / Infinity）退回 1（适应窗口）。 */
export function clampImageZoom(zoom: number): number {
  if (!Number.isFinite(zoom)) {
    return 1;
  }

  return Math.min(IMAGE_ZOOM_MAX, Math.max(IMAGE_ZOOM_MIN, zoom));
}

/** 按一步放大（`direction > 0`）或缩小。 */
export function stepImageZoom(current: number, direction: number): number {
  const base = clampImageZoom(current);

  return clampImageZoom(direction > 0 ? base * IMAGE_ZOOM_STEP : base / IMAGE_ZOOM_STEP);
}

/**
 * 滚轮方向的缩放。
 *
 * 浏览器里 `deltaY < 0` 是「向上滚」，用户对它的期待是放大（与图片查看器的惯例一致）。
 */
export function wheelImageZoom(current: number, deltaY: number): number {
  if (!Number.isFinite(deltaY) || deltaY === 0) {
    return clampImageZoom(current);
  }

  return stepImageZoom(current, deltaY < 0 ? 1 : -1);
}

/** 工具栏上显示的百分比文案。 */
export function formatImageZoomPercent(zoom: number): string {
  return `${Math.round(clampImageZoom(zoom) * 100)}%`;
}
