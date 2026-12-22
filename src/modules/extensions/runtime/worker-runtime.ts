// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { FluxFileExtensionAPI } from '@/modules/extensions/api';
import { ensureClipboardChangeBridge } from '@/modules/extensions/api/clipboard-change-bridge';
import type { Disposable, ExtensionActivateContext, ModalHandle } from '@/types/extension';
import { createExtensionApiMethodMap } from '@/modules/extensions/runtime/api-method-map';
import extensionWorkerUrl from '@/modules/extensions/runtime/extension-worker.ts?worker&url';
import { createSandboxedWorker, type SandboxedWorker } from '@/modules/extensions/runtime/sandboxed-worker';
import { createRequestId } from '@/modules/extensions/runtime/worker-protocol';
import { cloneBridgeResult } from '@/modules/extensions/utils/worker-message-clone';
import {
  describeError as describeWorkerError,
  recordWorkerDiagnostic,
} from '@/modules/extensions/runtime/worker-diagnostics';
import type {
  HostToWorkerMessage,
  WorkerRuntimeMessage,
} from '@/modules/extensions/runtime/worker-protocol';

type PendingRequest = {
  resolve: (value: unknown) => void;
  reject: (reason?: unknown) => void;
  timer?: ReturnType<typeof setTimeout>;
};

export const DEFAULT_WORKER_REQUEST_TIMEOUT_MS = 15_000;
export const DEFAULT_WORKER_HANDLER_TIMEOUT_MS = 30_000;
export const DEFAULT_WORKER_HEARTBEAT_INTERVAL_MS = 10_000;
export const DEFAULT_WORKER_HEARTBEAT_TIMEOUT_MS = 5_000;

export type WorkerHostOptions = {
  extensionId?: string;
  /** initialize / activate / deactivate 请求的超时；<= 0 关闭超时。 */
  requestTimeoutMs?: number;
  /** 调用扩展命令/事件处理器时的超时；<= 0 关闭超时。 */
  handlerTimeoutMs?: number;
  /** 心跳发送间隔；<= 0 关闭心跳。 */
  heartbeatIntervalMs?: number;
  /** 发出 ping 后等待 pong 的超时。 */
  heartbeatTimeoutMs?: number;
  /**
   * worker 在 initialize 成功之后出现致命故障（请求超时、心跳超时、onerror）时调用。
   * 由上层决定是否重启；本模块只负责报告一次并停掉心跳。
   */
  onFatalError?: (error: Error) => void;
};

type HostProgressTask = {
  report: (value: unknown) => void;
  resolve: () => void;
  reject: (reason?: unknown) => void;
  disposeCancellation: () => void;
};

type HostShellTask = Awaited<ReturnType<FluxFileExtensionAPI['shell']['runWithProgress']>>;

export type WorkerHost = {
  initialize: (entryUrl: string) => Promise<void>;
  activate: (context: ExtensionActivateContext) => Promise<void>;
  deactivate: () => Promise<void>;
  disposeActivationResources: () => void;
  destroy: () => void;
};

function createWorker(): SandboxedWorker {
  return createSandboxedWorker(new URL(extensionWorkerUrl, window.location.href).href);
}

export function createWorkerHost(
  api: FluxFileExtensionAPI,
  options?: WorkerHostOptions,
): WorkerHost {
  const methodMap = createExtensionApiMethodMap(api);
  const diagnosticExtensionId = options?.extensionId ?? 'unknown';
  const requestTimeoutMs = options?.requestTimeoutMs ?? DEFAULT_WORKER_REQUEST_TIMEOUT_MS;
  const handlerTimeoutMs = options?.handlerTimeoutMs ?? DEFAULT_WORKER_HANDLER_TIMEOUT_MS;
  const heartbeatIntervalMs = options?.heartbeatIntervalMs ?? DEFAULT_WORKER_HEARTBEAT_INTERVAL_MS;
  const heartbeatTimeoutMs = options?.heartbeatTimeoutMs ?? DEFAULT_WORKER_HEARTBEAT_TIMEOUT_MS;
  const onFatalError = options?.onFatalError;
  const worker = createWorker();
  const pendingRequests = new Map<string, PendingRequest>();
  const pendingHandlerCalls = new Map<string, PendingRequest>();
  const resourceDisposables = new Map<string, Disposable>();
  const modalHandles = new Map<string, ModalHandle>();
  const activeProgressTasks = new Map<string, HostProgressTask>();
  const activeShellTasks = new Map<string, HostShellTask>();
  let initialized = false;
  let destroyed = false;
  let fatalReported = false;
  let heartbeatTimer: ReturnType<typeof setInterval> | null = null;
  let heartbeatTimeoutTimer: ReturnType<typeof setTimeout> | null = null;
  let pendingPingId: string | null = null;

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

  function notifyFatal(error: Error): void {
    // initialize 成功之前的失败由加载流程本身处理；只有运行中的 worker 才需要自动拉起。
    if (destroyed || fatalReported || !initialized) {
      return;
    }

    fatalReported = true;
    stopHeartbeat();
    onFatalError?.(error);
  }

  function sendHeartbeatPing(): void {
    if (destroyed || fatalReported || pendingPingId) {
      return;
    }

    const id = createRequestId('ping');
    pendingPingId = id;
    heartbeatTimeoutTimer = setTimeout(() => {
      if (pendingPingId !== id) {
        return;
      }

      pendingPingId = null;
      heartbeatTimeoutTimer = null;
      const error = new Error(`Extension worker heartbeat timed out after ${heartbeatTimeoutMs} ms`);

      recordWorkerDiagnostic({
        extensionId: diagnosticExtensionId,
        stage: 'worker.heartbeat.timeout',
        level: 'error',
        message: error.message,
      });

      failWorker(error);
    }, heartbeatTimeoutMs);

    worker.postMessage({
      type: 'ping',
      id,
    } satisfies HostToWorkerMessage);
  }

  function startHeartbeat(): void {
    stopHeartbeat();

    if (
      destroyed
      || fatalReported
      || heartbeatIntervalMs <= 0
      || heartbeatTimeoutMs <= 0
    ) {
      return;
    }

    heartbeatTimer = setInterval(sendHeartbeatPing, heartbeatIntervalMs);
  }

  function clearPendingTimer(pending: PendingRequest): void {
    if (pending.timer !== undefined) {
      clearTimeout(pending.timer);
      pending.timer = undefined;
    }
  }

  function failWorker(error: Error): void {
    rejectAllPending(error);
    notifyFatal(error);
  }

  function postWorkerRequest<T>(message: Record<string, unknown>): Promise<T> {
    const id = createRequestId('worker');

    return new Promise<T>((resolve, reject) => {
      const pending: PendingRequest = {
        resolve: (value) => {
          clearPendingTimer(pending);
          resolve(value as T);
        },
        reject: (reason) => {
          clearPendingTimer(pending);
          reject(reason);
        },
      };

      if (requestTimeoutMs > 0) {
        pending.timer = setTimeout(() => {
          if (!pendingRequests.has(id)) {
            return;
          }

          pendingRequests.delete(id);
          const error = new Error(
            `Extension worker request timed out after ${requestTimeoutMs} ms: ${String(message.type)}`,
          );

          recordWorkerDiagnostic({
            extensionId: diagnosticExtensionId,
            stage: 'worker.timeout',
            level: 'error',
            message: error.message,
            detail: `request=${String(message.type)}`,
          });

          pending.reject(error);
          failWorker(error);
        }, requestTimeoutMs);
      }

      pendingRequests.set(id, pending);
      worker.postMessage({
        ...message,
        id,
      });
    });
  }

  function invokeWorkerHandler(handlerId: string, args: unknown[]): Promise<unknown> {
    const callId = createRequestId('handler');

    return new Promise<unknown>((resolve, reject) => {
      const pending: PendingRequest = {
        resolve: (value) => {
          clearPendingTimer(pending);
          resolve(value);
        },
        reject: (reason) => {
          clearPendingTimer(pending);
          reject(reason);
        },
      };

      if (handlerTimeoutMs > 0) {
        pending.timer = setTimeout(() => {
          if (!pendingHandlerCalls.has(callId)) {
            return;
          }

          pendingHandlerCalls.delete(callId);
          const error = new Error(
            `Extension worker handler timed out after ${handlerTimeoutMs} ms`,
          );

          recordWorkerDiagnostic({
            extensionId: diagnosticExtensionId,
            stage: 'worker.handler.timeout',
            level: 'error',
            message: error.message,
            detail: `handler=${handlerId}`,
          });

          pending.reject(error);
          failWorker(error);
        }, handlerTimeoutMs);
      }

      pendingHandlerCalls.set(callId, pending);
      worker.postMessage({
        type: 'invoke-worker-handler',
        callId,
        handlerId,
        args,
      } satisfies HostToWorkerMessage);
    });
  }

  /**
   * Without this, a worker that fails to load rejects nobody: every
   * `postWorkerRequest` promise stays pending forever and `initialize()`
   * never settles, so the extension silently never activates.
   */
  function rejectAllPending(error: Error): void {
    for (const pending of pendingRequests.values()) {
      clearPendingTimer(pending);
      pending.reject(error);
    }

    pendingRequests.clear();

    for (const pending of pendingHandlerCalls.values()) {
      clearPendingTimer(pending);
      pending.reject(error);
    }

    pendingHandlerCalls.clear();
  }

  worker.onsetuperror = (error) => {
    const setupError = error instanceof Error ? error : new Error(String(error));

    failWorker(setupError);
  };

  worker.onerror = (event: ErrorEvent) => {
    const message = event.message || 'Extension worker failed to load';
    const detailParts = [
      event.filename ?? '',
      event.lineno ? `line ${event.lineno}:${event.colno}` : '',
      event.error instanceof Error ? (event.error.stack ?? event.error.message) : '',
    ].filter(Boolean);

    recordWorkerDiagnostic({
      extensionId: diagnosticExtensionId,
      stage: 'worker.error',
      level: 'error',
      message,
      detail: detailParts.join(' | '),
    });

    failWorker(new Error(`Extension worker error: ${message}`));
  };

  worker.onmessageerror = (event: MessageEvent) => {
    const message = 'Extension worker sent a message that could not be deserialized';

    recordWorkerDiagnostic({
      extensionId: diagnosticExtensionId,
      stage: 'worker.messageerror',
      level: 'error',
      message,
      detail: String(event?.data ?? ''),
    });

    failWorker(new Error(message));
  };

  worker.onmessage = async (event: MessageEvent<WorkerRuntimeMessage>) => {
    const message = event.data;

    if (!message || typeof message !== 'object') {
      return;
    }

    if (message.type === 'pong') {
      if (pendingPingId === message.id) {
        pendingPingId = null;

        if (heartbeatTimeoutTimer !== null) {
          clearTimeout(heartbeatTimeoutTimer);
          heartbeatTimeoutTimer = null;
        }
      }

      return;
    }

    if (message.type === 'bridge-response') {
      const pending = pendingRequests.get(message.id);

      if (!pending) {
        return;
      }

      pendingRequests.delete(message.id);

      if (message.error) {
        pending.reject(new Error(message.error));
        return;
      }

      pending.resolve(message.result);
      return;
    }

    if (message.type === 'invoke-worker-handler-result') {
      const pending = pendingHandlerCalls.get(message.callId);

      if (!pending) {
        return;
      }

      pendingHandlerCalls.delete(message.callId);

      if (message.error) {
        pending.reject(new Error(message.error));
        return;
      }

      pending.resolve(message.result);
      return;
    }

    function reply(result?: unknown, error?: string): void {
      const messageId = 'id' in message ? message.id : undefined;

      if (!messageId) {
        return;
      }

      worker.postMessage({
        type: 'bridge-response',
        id: messageId,
        result: error ? undefined : cloneBridgeResult(result),
        error,
      } satisfies HostToWorkerMessage);
    }

    try {
      if (message.type === 'bridge-call') {
        const handler = methodMap[message.method];

        if (!handler) {
          throw new Error(`Extension API method is not available in the isolated runtime: ${message.method}`);
        }

        reply(await handler(...message.args));
        return;
      }

      if (message.type === 'register-command') {
        const disposable = api.commands.registerCommand(message.command as never, (...args) => {
          return invokeWorkerHandler(message.handlerId, args);
        });
        resourceDisposables.set(message.resourceId, disposable);
        reply(true);
        return;
      }

      if (message.type === 'register-context-menu-item') {
        const disposable = api.contextMenu.registerItem(message.item as never, (contextMenuContext) => {
          return invokeWorkerHandler(message.handlerId, [contextMenuContext]).then(() => undefined);
        });
        resourceDisposables.set(message.resourceId, disposable);
        reply(true);
        return;
      }

      if (message.type === 'register-toolbar-dropdown') {
        const proxyHandlers = Object.fromEntries(
          Object.entries(message.handlers).map(([key, handlerId]) => {
            return [key, () => invokeWorkerHandler(handlerId, []).then(() => undefined)];
          }),
        );
        const disposable = api.toolbar.registerDropdown(message.dropdown as never, proxyHandlers);
        resourceDisposables.set(message.resourceId, disposable);
        reply(true);
        return;
      }

      if (message.type === 'register-sidebar-page') {
        const disposable = api.sidebar.registerPage(message.page as never);
        resourceDisposables.set(message.resourceId, disposable);
        reply(true);
        return;
      }

      if (message.type === 'subscribe-context-path') {
        const disposable = api.context.onPathChange((path) => {
          worker.postMessage({
            type: 'emit-worker-listener',
            handlerId: message.handlerId,
            args: [path],
          } satisfies HostToWorkerMessage);
        });
        resourceDisposables.set(message.resourceId, disposable);
        reply(true);
        return;
      }

      if (message.type === 'subscribe-context-selection') {
        const disposable = api.context.onSelectionChange((entries) => {
          worker.postMessage({
            type: 'emit-worker-listener',
            handlerId: message.handlerId,
            args: [entries],
          } satisfies HostToWorkerMessage);
        });
        resourceDisposables.set(message.resourceId, disposable);
        reply(true);
        return;
      }

      if (message.type === 'subscribe-settings-change') {
        const disposable = api.settings.onChange(message.key, (newValue, oldValue) => {
          worker.postMessage({
            type: 'emit-worker-listener',
            handlerId: message.handlerId,
            args: [newValue, oldValue],
          } satisfies HostToWorkerMessage);
        });
        resourceDisposables.set(message.resourceId, disposable);
        reply(true);
        return;
      }

      if (message.type === 'subscribe-clipboard-change') {
        void ensureClipboardChangeBridge().then(() => {
          const disposable = api.ui.onClipboardChange(() => {
            worker.postMessage({
              type: 'emit-worker-listener',
              handlerId: message.handlerId,
              args: [],
            } satisfies HostToWorkerMessage);
          });
          resourceDisposables.set(message.resourceId, disposable);
          reply(true);
        }).catch((error: unknown) => {
          reply(undefined, error instanceof Error ? error.message : String(error));
        });
        return;
      }

      if (message.type === 'create-modal') {
        const modalHandle = api.ui.createModal(message.options as never);
        modalHandle.onSubmit(async (values, buttonId) => {
          const result = await invokeWorkerHandler(message.submitHandlerId, [values, buttonId]);
          return result !== false;
        });
        modalHandle.onClose(() => {
          resourceDisposables.delete(message.resourceId);
          modalHandles.delete(message.resourceId);
          worker.postMessage({
            type: 'emit-modal-event',
            resourceId: message.resourceId,
            eventName: 'close',
          } satisfies HostToWorkerMessage);
        });
        modalHandle.onValueChange((elementId, value, allValues) => {
          void invokeWorkerHandler(message.valueChangeHandlerId, [elementId, value, allValues]).catch(() => {});
        });

        if (message.selectionChangeHandlerId) {
          modalHandle.onSelectionChange(async (itemId) => {
            await invokeWorkerHandler(message.selectionChangeHandlerId!, [itemId]).catch(() => {});
          });
        }

        if (message.searchChangeHandlerId) {
          modalHandle.onSearchChange(async (searchQuery) => {
            await invokeWorkerHandler(message.searchChangeHandlerId!, [searchQuery]).catch(() => {});
          });
        }

        if (message.filterChangeHandlerId) {
          modalHandle.onFilterChange(async (filterValue) => {
            await invokeWorkerHandler(message.filterChangeHandlerId!, [filterValue]).catch(() => {});
          });
        }

        modalHandles.set(message.resourceId, modalHandle);
        resourceDisposables.set(message.resourceId, {
          dispose: () => {
            modalHandles.get(message.resourceId)?.close();
            modalHandles.delete(message.resourceId);
          },
        });
        reply(true);
        return;
      }

      if (message.type === 'modal-close') {
        modalHandles.get(message.resourceId)?.close();
        reply(true);
        return;
      }

      if (message.type === 'modal-update-element') {
        modalHandles.get(message.resourceId)?.updateElement(message.elementId, message.updates as never);
        reply(true);
        return;
      }

      if (message.type === 'modal-set-content') {
        modalHandles.get(message.resourceId)?.setContent(
          message.content as never,
          message.options,
        );
        reply(true);
        return;
      }

      if (message.type === 'modal-set-buttons') {
        modalHandles.get(message.resourceId)?.setButtons(message.buttons as never);
        reply(true);
        return;
      }

      if (message.type === 'modal-set-list-detail') {
        modalHandles.get(message.resourceId)?.setListDetail(message.updates as never);
        reply(true);
        return;
      }

      if (message.type === 'progress-start') {
        resourceDisposables.set(message.resourceId, {
          dispose: () => {
            const activeTask = activeProgressTasks.get(message.resourceId);

            if (!activeTask) {
              return;
            }

            activeProgressTasks.delete(message.resourceId);
            activeTask.disposeCancellation();
            activeTask.reject(new Error('Progress task disposed'));
          },
        });

        void api.ui.withProgress(message.options as never, async (progress, token) => {
          const cancellationSubscription = token.onCancellationRequested(() => {
            worker.postMessage({
              type: 'emit-progress-cancel',
              resourceId: message.resourceId,
            } satisfies HostToWorkerMessage);
          });

          return new Promise<void>((resolve, reject) => {
            activeProgressTasks.set(message.resourceId, {
              report: (value: unknown) => progress.report(value as never),
              resolve,
              reject,
              disposeCancellation: () => cancellationSubscription.dispose(),
            });
          });
        }).catch(() => {
        }).finally(() => {
          const activeTask = activeProgressTasks.get(message.resourceId);
          activeTask?.disposeCancellation();
          activeProgressTasks.delete(message.resourceId);
          resourceDisposables.delete(message.resourceId);
        });

        reply(true);
        return;
      }

      if (message.type === 'progress-report') {
        activeProgressTasks.get(message.resourceId)?.report(message.value);
        reply(true);
        return;
      }

      if (message.type === 'progress-finish') {
        activeProgressTasks.get(message.resourceId)?.resolve();
        reply(true);
        return;
      }

      if (message.type === 'progress-error') {
        activeProgressTasks.get(message.resourceId)?.reject(
          new Error(message.error ?? 'Progress task failed'),
        );
        reply(true);
        return;
      }

      if (message.type === 'shell-run-with-progress-start') {
        const shellTask = await api.shell.runWithProgress(
          message.commandPath,
          message.args,
          (payload) => {
            worker.postMessage({
              type: 'emit-shell-progress',
              resourceId: message.resourceId,
              payload,
            } satisfies HostToWorkerMessage);
          },
        );

        activeShellTasks.set(message.resourceId, shellTask);
        resourceDisposables.set(message.resourceId, {
          dispose: () => {
            void shellTask.cancel().catch(() => {});
          },
        });

        void shellTask.result.then((result) => {
          activeShellTasks.delete(message.resourceId);
          resourceDisposables.delete(message.resourceId);
          worker.postMessage({
            type: 'emit-shell-complete',
            resourceId: message.resourceId,
            result,
          } satisfies HostToWorkerMessage);
        }).catch((error) => {
          activeShellTasks.delete(message.resourceId);
          resourceDisposables.delete(message.resourceId);
          worker.postMessage({
            type: 'emit-shell-complete',
            resourceId: message.resourceId,
            error: error instanceof Error ? error.message : String(error),
          } satisfies HostToWorkerMessage);
        });

        reply(shellTask.taskId);
        return;
      }

      if (message.type === 'shell-run-with-progress-cancel') {
        await activeShellTasks.get(message.resourceId)?.cancel();
        reply(true);
        return;
      }

      if (message.type === 'dispose-resource') {
        resourceDisposables.get(message.resourceId)?.dispose();
        resourceDisposables.delete(message.resourceId);
        modalHandles.delete(message.resourceId);
        activeProgressTasks.delete(message.resourceId);
        activeShellTasks.delete(message.resourceId);
        reply(true);
      }
    }
    catch (error) {
      reply(undefined, error instanceof Error ? error.message : String(error));
    }
  };

  return {
    async initialize(entryUrl) {
      recordWorkerDiagnostic({
        extensionId: diagnosticExtensionId,
        stage: 'initialize.start',
        message: `posting initialize for ${entryUrl.slice(0, 64)}`,
      });

      try {
        await postWorkerRequest<void>({
          type: 'initialize',
          entryUrl,
        });

        initialized = true;
        startHeartbeat();

        recordWorkerDiagnostic({
          extensionId: diagnosticExtensionId,
          stage: 'initialize.ok',
          message: 'worker initialized',
        });
      }
      catch (error) {
        const described = describeWorkerError(error);

        recordWorkerDiagnostic({
          extensionId: diagnosticExtensionId,
          stage: 'initialize.fail',
          level: 'error',
          message: described.message,
          detail: described.detail,
        });

        throw error;
      }
    },
    async activate(context) {
      recordWorkerDiagnostic({
        extensionId: diagnosticExtensionId,
        stage: 'activate.start',
        message: 'posting activate',
      });

      try {
        await postWorkerRequest<void>({
          type: 'activate',
          context,
        });

        recordWorkerDiagnostic({
          extensionId: diagnosticExtensionId,
          stage: 'activate.ok',
          message: 'extension activated',
        });
      }
      catch (error) {
        const described = describeWorkerError(error);

        recordWorkerDiagnostic({
          extensionId: diagnosticExtensionId,
          stage: 'activate.fail',
          level: 'error',
          message: described.message,
          detail: described.detail,
        });

        throw error;
      }
    },
    deactivate() {
      return postWorkerRequest<void>({
        type: 'deactivate',
      });
    },
    disposeActivationResources() {
      for (const disposable of resourceDisposables.values()) {
        disposable.dispose();
      }

      resourceDisposables.clear();
      modalHandles.clear();
      activeProgressTasks.clear();
      activeShellTasks.clear();
    },
    destroy() {
      recordWorkerDiagnostic({
        extensionId: diagnosticExtensionId,
        stage: 'worker.destroy',
        message: 'terminating worker',
      });

      destroyed = true;
      stopHeartbeat();

      for (const disposable of resourceDisposables.values()) {
        disposable.dispose();
      }

      resourceDisposables.clear();

      const destroyError = new Error('Extension worker destroyed');

      for (const pending of pendingRequests.values()) {
        clearPendingTimer(pending);
        pending.reject(destroyError);
      }

      pendingRequests.clear();

      for (const pending of pendingHandlerCalls.values()) {
        clearPendingTimer(pending);
        pending.reject(destroyError);
      }

      pendingHandlerCalls.clear();

      worker.terminate();
    },
  };
}
