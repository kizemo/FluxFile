// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

/**
 * FORK-MODIFICATION (2026-12-17)：「关掉的标签页不该再回来」的**关闭记忆**。
 *
 * 故障链（用户 2026-12-17 报的现象：关机/重开后又冒出上次已经关掉的路径标签）：
 *
 *   1. 外部程序（开机自启项 / 启动文件夹里的目录 / 脚本）带路径参数启动 FluxFile；
 *   2. `use-init.ts` 的 `openDirectoriesFromLaunchArgs()` 把参数里的目录解析成启动目标；
 *   3. `workspacesStore.openOrFocusTabGroup(path)` 发现会话里没有这个路径 ⇒ **新建标签页**；
 *   4. 新标签页被 `persistedWorkspaces` 监听器写回 `user-workspaces.json`；
 *   5. 用户把标签页关掉 ⇒ 会话文件里没有了；
 *   6. 下次启动，第 1 步再来一遍 ⇒ 同一个路径又被新建一次。
 *
 * ⇒ 用户「关掉」的动作只作用于会话文件，**压不住启动参数**，
 * 于是表现为「每次都打开一些上次已经关掉的路径」。
 *
 * 这里提供的关闭记忆解决第 6 步：用户关掉某个路径的标签页时把这个路径记下来，
 * 之后**启动期**的启动参数再命中它就被跳过。配套规则：
 *
 *   · 运行期（`app-launch-args` 事件）**不**过滤 —— 那是用户当下的显式请求；
 *   · 用户在应用里手动打开该路径 ⇒ 解除记忆（否则用户会觉得「打不开」）；
 *   · 只影响启动参数，**不**影响会话恢复本身。
 */

import normalizePath from '@/utils/normalize-path';

/** 落盘键：与工作区会话写在同一个存储文件里（`user-workspaces.json`）。 */
export const DISMISSED_LAUNCH_PATHS_STORAGE_KEY = 'dismissedLaunchPaths';

/** 名单上限：只保留最近的若干条，避免存储文件无限增长。 */
export const MAX_DISMISSED_LAUNCH_PATHS = 200;

/**
 * 路径比较键。
 *
 * 与 `workspaces.ts` 的 `tabPathDedupKey` 同口径：先归一化分隔符，
 * 盘符路径大小写不敏感（Windows 上 `C:/A` 与 `c:/a` 是同一个目录）。
 */
export function getLaunchPathKey(path: string): string {
  if (typeof path !== 'string') {
    return '';
  }

  const normalized = normalizePath(path.trim());

  if (!normalized) {
    return '';
  }

  return /^[A-Za-z]:/.test(normalized) ? normalized.toLowerCase() : normalized;
}

/** 这个路径是否被用户关掉过（= 启动参数不再自动打开它）。 */
export function isLaunchPathDismissed(path: string, dismissedPaths: readonly string[]): boolean {
  const key = getLaunchPathKey(path);

  if (!key || !dismissedPaths.length) {
    return false;
  }

  return dismissedPaths.some(entry => getLaunchPathKey(entry) === key);
}

/**
 * 把路径记进关闭名单。
 *
 * 去重后追加，超出上限时丢掉最旧的 —— 名单只用来抑制启动参数，
 * 不需要历史全量。
 */
export function addDismissedLaunchPath(
  dismissedPaths: readonly string[],
  path: string,
): string[] {
  const key = getLaunchPathKey(path);

  if (!key) {
    return [...dismissedPaths];
  }

  const next = dismissedPaths.filter(entry => getLaunchPathKey(entry) !== key);

  next.push(key);

  return next.slice(-MAX_DISMISSED_LAUNCH_PATHS);
}

/** 解除关闭记忆（用户在应用里手动打开了该路径）。 */
export function removeDismissedLaunchPath(
  dismissedPaths: readonly string[],
  path: string,
): string[] {
  const key = getLaunchPathKey(path);

  if (!key) {
    return [...dismissedPaths];
  }

  return dismissedPaths.filter(entry => getLaunchPathKey(entry) !== key);
}

/**
 * 过滤掉被用户关掉过的启动目标。
 *
 * 比较的是**目标目录**（标签页最终落在哪个目录），
 * 而不是启动参数原文：参数给的是文件时，标签页落在它的父目录上。
 */
export function filterDismissedLaunchTargets<T extends { directoryPath: string }>(
  targets: readonly T[],
  dismissedPaths: readonly string[],
): T[] {
  if (!targets.length || !dismissedPaths.length) {
    return [...targets];
  }

  return targets.filter(target => !isLaunchPathDismissed(target.directoryPath, dismissedPaths));
}

/** 解析存储里的关闭名单：只认字符串、去重、限长。 */
export function parseDismissedLaunchPaths(value: unknown): string[] {
  if (!Array.isArray(value)) {
    return [];
  }

  const parsed: string[] = [];

  for (const entry of value) {
    if (typeof entry !== 'string') {
      continue;
    }

    const key = getLaunchPathKey(entry);

    if (!key) {
      continue;
    }

    if (parsed.some(item => getLaunchPathKey(item) === key)) {
      continue;
    }

    parsed.push(key);
  }

  return parsed.slice(-MAX_DISMISSED_LAUNCH_PATHS);
}
