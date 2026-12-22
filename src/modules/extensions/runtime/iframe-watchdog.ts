// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.

/**
 * iframe 扩展的看门狗（纯逻辑，不依赖 DOM，便于单测）。
 *
 * 与 `api` 扩展的 worker 看门狗保持同一套语义：
 * - 加载阶段有超时（`awaitLoaded` 超时 reject，属于初始化失败，不触发 `onFatalError`）；
 * - 加载完成后周期性发送 `ping`，收到 `pong` 后进入强制心跳判定，后续缺 pong 即视为挂死；
 * - iframe 主动上报 `fatal-error` 时立即视为致命故障。
 *
 * 兼容性：历史上已有的 iframe 扩展不处理 `ping`，因此**只有明确回应过 pong 的 iframe**
 * 才会因心跳超时被判死；未回应 pong 的旧扩展只保留加载超时与显式 `fatal-error` 两条判据。
 */

import { createRequestId } from '@/modules/extensions/runtime/worker-protocol';
import { recordWorkerDiagnostic } from '@/modules/extensions/runtime/worker-diagnostics';

export const DEFAULT_IFRAME_LOAD_TIMEOUT_MS = 15_000;
export const DEFAULT_IFRAME_HEARTBEAT_INTERVAL_MS = 10_000;
export const DEFAULT_IFRAME_HEARTBEAT_TIMEOUT_MS = 5_000;

export type IframeWatchdogOptions = {
  extensionId: string;
  /** 向 iframe 投递消息（调用方负责绑定 contentWindow 与 origin）。 */
  post: (message: Record<string, unknown>) => void;
  /** iframe 加载超时（毫秒）；<= 0 关闭。 */
  loadTimeoutMs?: number;
  /** 心跳发送间隔（毫秒）；<= 0 关闭心跳。 */
  heartbeatIntervalMs?: number;
  /** 发出 ping 后等待 pong 的超时（毫秒）。 */
  heartbeatTimeoutMs?: number;
  /**
   * iframe 在加载完成之后出现致命故障（心跳超时、主动上报 fatal-error）时调用。
   * 重启策略（退避、熔断）由调用方决定；本模块只负责报告一次。
   */
  onFatalError?: (error: Error) => void;
};

export type IframeWatchdog = {
  /** 等待 iframe 触发 load；超时或加载阶段收到的 fatal-error 会让它 reject。 */
  awaitLoaded: () => Promise<void>;
  /** iframe 触发 load 事件时调用。 */
  notifyLoaded: () => void;
  /**
   * 处理来自 iframe 的消息；返回 true 表示该消息已被看门狗消费
   * （pong / fatal-error），调用方不应再把它当业务消息分发。
   */
  handleMessage: (data: unknown) => boolean;
  /** 卸载时调用：清除定时器，之后不再上报致命错误。 */
  dispose: () => void;
};

export function createIframeWatchdog(options: IframeWatchdogOptions): IframeWatchdog {
  const {
    extensionId,
    post,
    loadTimeoutMs = DEFAULT_IFRAME_LOAD_TIMEOUT_MS,
    heartbeatIntervalMs = DEFAULT_IFRAME_HEARTBEAT_INTERVAL_MS,
    heartbeatTimeoutMs = DEFAULT_IFRAME_HEARTBEAT_TIMEOUT_MS,
    onFatalError,
  } = options;

  let loaded = false;
  let disposed = false;
  let fatalReported = false;
  let loadSettled = false;
  /** 只有回应过 pong 的 iframe 才会被心跳超时判死。 */
  let heartbeatArmed = false;
  let loadTimer: ReturnType<typeof setTimeout> | null = null;
  let heartbeatTimer: ReturnType<typeof setInterval> | null = null;
  let heartbeatTimeoutTimer: ReturnType<typeof setTimeout> | null = null;
  let pendingPingId: string | null = null;

  let resolveLoaded: (() => void) | null = null;
  let rejectLoaded: ((error: Error) => void) | null = null;

  function settleLoad(error?: Error): void {
    if (loadSettled) {
      return;
    }

    loadSettled = true;

    if (loadTimer !== null) {
      clearTimeout(loadTimer);
      loadTimer = null;
    }

    const resolve = resolveLoaded;
    const reject = rejectLoaded;
    resolveLoaded = null;
    rejectLoaded = null;

    if (error) {
      reject?.(error);
    }
    else {
      resolve?.();
    }
  }

  const loadedPromise = new Promise<void>((resolve, reject) => {
    resolveLoaded = resolve;
    rejectLoaded = reject;
  });
  // 调用方未必立刻 await；先吸收默认的未处理拒绝，await 时仍能拿到错误。
  loadedPromise.catch(() => {});

  if (loadTimeoutMs > 0) {
    loadTimer = setTimeout(() => {
      loadTimer = null;

      if (loaded || loadSettled) {
        return;
      }

      const error = new Error(`Extension iframe timed out after ${loadTimeoutMs} ms: load`);

      recordWorkerDiagnostic({
        extensionId,
        stage: 'iframe.load.timeout',
        level: 'error',
        message: error.message,
      });

      settleLoad(error);
    }, loadTimeoutMs);
  }

  function stopHeartbeat(): void {
    if (heartbeatTimer !== null) {
      clearInterval(heartbeatTimer);
      heartbeatTimer = null;
    }

    if (heartbeatTimeoutTimer !== null) {
      clearTimeout(heartbeatTimeoutTimer);
      heartbeatTimeoutTimer = null;
    }

    pendingPingId = null;
  }

  function reportFatal(error: Error): void {
    if (disposed || fatalReported || !loaded) {
      return;
    }

    fatalReported = true;
    stopHeartbeat();
    onFatalError?.(error);
  }

  function sendPing(): void {
    if (disposed || fatalReported || pendingPingId !== null) {
      return;
    }

    const id = createRequestId('iframe-ping');

    pendingPingId = id;

    try {
      post({
        type: 'ping',
        id,
      });
    }
    catch {
      // 向已销毁的 iframe 投递失败不算致命；心跳超时逻辑会兜底。
    }

    heartbeatTimeoutTimer = setTimeout(() => {
      if (pendingPingId !== id) {
        return;
      }

      pendingPingId = null;
      heartbeatTimeoutTimer = null;

      if (!heartbeatArmed) {
        // 旧版 iframe 不处理 ping：不判死，下个周期继续探测。
        return;
      }

      const error = new Error(`Extension iframe heartbeat timed out after ${heartbeatTimeoutMs} ms`);

      recordWorkerDiagnostic({
        extensionId,
        stage: 'iframe.heartbeat.timeout',
        level: 'error',
        message: error.message,
      });

      reportFatal(error);
    }, heartbeatTimeoutMs);
  }

  function startHeartbeat(): void {
    stopHeartbeat();

    if (
      disposed
      || fatalReported
      || heartbeatIntervalMs <= 0
      || heartbeatTimeoutMs <= 0
    ) {
      return;
    }

    sendPing();
    heartbeatTimer = setInterval(sendPing, heartbeatIntervalMs);
  }

  return {
    awaitLoaded() {
      return loadedPromise;
    },
    notifyLoaded() {
      if (loaded || disposed) {
        return;
      }

      loaded = true;
      settleLoad();
      startHeartbeat();
    },
    handleMessage(data) {
      if (!data || typeof data !== 'object') {
        return false;
      }

      const message = data as {
        type?: unknown;
        id?: unknown;
        message?: unknown;
      };

      if (message.type === 'pong') {
        if (typeof message.id === 'string' && message.id === pendingPingId) {
          pendingPingId = null;
          heartbeatArmed = true;

          if (heartbeatTimeoutTimer !== null) {
            clearTimeout(heartbeatTimeoutTimer);
            heartbeatTimeoutTimer = null;
          }
        }

        return true;
      }

      if (message.type === 'fatal-error') {
        const detail = typeof message.message === 'string' && message.message.trim().length > 0
          ? message.message.trim()
          : 'Extension iframe reported a fatal error';
        const error = new Error(`Extension iframe error: ${detail}`);

        recordWorkerDiagnostic({
          extensionId,
          stage: 'iframe.fatal',
          level: 'error',
          message: error.message,
        });

        if (!loaded) {
          // 加载阶段主动报错：让加载流程直接失败，而不是在启动中途触发重启。
          settleLoad(error);
          return true;
        }

        reportFatal(error);
        return true;
      }

      return false;
    },
    dispose() {
      if (disposed) {
        return;
      }

      disposed = true;
      stopHeartbeat();

      if (!loadSettled) {
        settleLoad(new Error('Extension iframe watchdog disposed'));
      }
    },
  };
}
