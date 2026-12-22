// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.

/**
 * 扩展 worker 的故障监督器（纯逻辑，不依赖 Vue / Pinia / 浏览器 API）。
 *
 * 背景：`api` 扩展跑在隐藏 iframe 里创建的 Web Worker 中，Worker 挂死或反复崩溃时
 * 主界面虽然不会跟着崩，但该扩展会永久失联。这里提供「熔断 + 自动拉起」的判定：
 *
 * - 每个扩展在一个滑动时间窗内最多自动重启 `maxRestarts` 次；
 * - 每次重启延迟按指数退避（`baseBackoffMs` 起，封顶 `maxBackoffMs`）；
 * - 超过预算后熔断（circuit open），不再自动重启，直到用户重新加载/启用该扩展时
 *   调用 `reset()` 手动复位，避免崩溃循环把 CPU 打满。
 */

export type ExtensionSupervisorPolicy = {
  /** 时间窗内允许的自动重启次数。 */
  maxRestarts: number;
  /** 统计失败次数的时间窗（毫秒）。 */
  restartWindowMs: number;
  /** 第一次重启前的等待时间（毫秒）。 */
  baseBackoffMs: number;
  /** 指数退避的上限（毫秒）。 */
  maxBackoffMs: number;
};

export const DEFAULT_EXTENSION_SUPERVISOR_POLICY: ExtensionSupervisorPolicy = {
  maxRestarts: 3,
  restartWindowMs: 60_000,
  baseBackoffMs: 500,
  maxBackoffMs: 8_000,
};

export type ExtensionSupervisorDecision
  = | {
    action: 'restart';
    /** 第几次重启（从 1 开始）。 */
    attempt: number;
    /** 建议的等待毫秒数。 */
    delayMs: number;
    failuresInWindow: number;
  }
  | {
    action: 'halt';
    failuresInWindow: number;
  };

export type ExtensionSupervisorSnapshot = {
  failuresInWindow: number;
  circuitOpen: boolean;
};

export type ExtensionSupervisor = {
  recordFailure: (extensionId: string, nowMs?: number) => ExtensionSupervisorDecision;
  reset: (extensionId: string) => void;
  isCircuitOpen: (extensionId: string) => boolean;
  getSnapshot: (extensionId: string, nowMs?: number) => ExtensionSupervisorSnapshot;
};

export function createExtensionSupervisor(
  policy: ExtensionSupervisorPolicy = DEFAULT_EXTENSION_SUPERVISOR_POLICY,
  now: () => number = () => Date.now(),
): ExtensionSupervisor {
  const failuresByExtension = new Map<string, number[]>();
  const openCircuits = new Set<string>();

  function prune(extensionId: string, at: number): number[] {
    const recent = (failuresByExtension.get(extensionId) ?? [])
      .filter(timestamp => at - timestamp < policy.restartWindowMs);

    if (recent.length === 0) {
      failuresByExtension.delete(extensionId);
    }
    else {
      failuresByExtension.set(extensionId, recent);
    }

    return recent;
  }

  return {
    recordFailure(extensionId, nowMs = now()) {
      if (openCircuits.has(extensionId)) {
        return {
          action: 'halt',
          failuresInWindow: prune(extensionId, nowMs).length,
        };
      }

      const recent = prune(extensionId, nowMs);
      recent.push(nowMs);
      failuresByExtension.set(extensionId, recent);

      if (recent.length > policy.maxRestarts) {
        openCircuits.add(extensionId);
        return {
          action: 'halt',
          failuresInWindow: recent.length,
        };
      }

      const attempt = recent.length;
      const delayMs = Math.min(
        policy.baseBackoffMs * (2 ** (attempt - 1)),
        policy.maxBackoffMs,
      );

      return {
        action: 'restart',
        attempt,
        delayMs,
        failuresInWindow: recent.length,
      };
    },
    reset(extensionId) {
      failuresByExtension.delete(extensionId);
      openCircuits.delete(extensionId);
    },
    isCircuitOpen(extensionId) {
      return openCircuits.has(extensionId);
    },
    getSnapshot(extensionId, nowMs = now()) {
      return {
        failuresInWindow: prune(extensionId, nowMs).length,
        circuitOpen: openCircuits.has(extensionId),
      };
    },
  };
}
