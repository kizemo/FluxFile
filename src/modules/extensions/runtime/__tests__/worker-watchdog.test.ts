// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.

import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';

const {
  createSandboxedWorkerMock,
  postMessageMock,
  terminateMock,
  fakeWorker,
} = vi.hoisted(() => {
  const postMessage = vi.fn();
  const terminate = vi.fn();
  const worker = {
    postMessage,
    terminate,
    onmessage: null as ((event: MessageEvent) => void) | null,
    onerror: null as ((event: ErrorEvent) => void) | null,
    onmessageerror: null as ((event: MessageEvent) => void) | null,
    onsetuperror: null as ((error: unknown) => void) | null,
  };

  return {
    createSandboxedWorkerMock: vi.fn(() => worker),
    postMessageMock: postMessage,
    terminateMock: terminate,
    fakeWorker: worker,
  };
});

vi.mock('@/modules/extensions/runtime/sandboxed-worker', () => ({
  createSandboxedWorker: createSandboxedWorkerMock,
}));

vi.mock('@/modules/extensions/runtime/extension-worker.ts?worker&url', () => ({
  default: '/assets/extension-worker.js',
}));

import { createWorkerHost } from '@/modules/extensions/runtime/worker-runtime';

type PostedMessage = {
  type?: string;
  id?: string;
  callId?: string;
};

function postedMessages(): PostedMessage[] {
  return postMessageMock.mock.calls.map(call => call[0] as PostedMessage);
}

function respondTo(message: PostedMessage, payload: Record<string, unknown> = {}): void {
  fakeWorker.onmessage?.({
    data: {
      type: 'bridge-response',
      id: message.id,
      result: true,
      ...payload,
    },
  } as MessageEvent);
}

async function flushMicrotasks(): Promise<void> {
  await Promise.resolve();
  await Promise.resolve();
}

describe('extension worker watchdog', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    postMessageMock.mockReset();
    terminateMock.mockReset();
    createSandboxedWorkerMock.mockClear();
    fakeWorker.onmessage = null;
    fakeWorker.onerror = null;
    fakeWorker.onmessageerror = null;
    fakeWorker.onsetuperror = null;
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('times out a hung initialize request without reporting a running-worker fatal', async () => {
    const onFatalError = vi.fn();
    const host = createWorkerHost({} as never, {
      extensionId: 'test.ext',
      requestTimeoutMs: 1_000,
      heartbeatIntervalMs: 0,
      onFatalError,
    });

    const initPromise = host.initialize('blob:entry');
    const rejection = expect(initPromise).rejects.toThrow(/timed out after 1000 ms: initialize/);
    await vi.advanceTimersByTimeAsync(1_000);
    await rejection;

    // 初始化阶段失败由加载流程负责报错，不应再触发自动重启回调。
    expect(onFatalError).not.toHaveBeenCalled();
    host.destroy();
  });

  it('reports a fatal error when activate hangs after a successful initialize', async () => {
    const onFatalError = vi.fn();
    const host = createWorkerHost({} as never, {
      extensionId: 'test.ext',
      requestTimeoutMs: 1_000,
      heartbeatIntervalMs: 0,
      onFatalError,
    });

    const initPromise = host.initialize('blob:entry');
    respondTo(postedMessages()[0]!);
    await initPromise;

    const activatePromise = host.activate({ extensionId: 'test.ext' } as never);
    const rejection = expect(activatePromise).rejects.toThrow(/timed out after 1000 ms: activate/);
    await vi.advanceTimersByTimeAsync(1_000);
    await rejection;

    expect(onFatalError).toHaveBeenCalledTimes(1);
    host.destroy();
  });

  it('detects a frozen worker through the heartbeat and reports one fatal error', async () => {
    const onFatalError = vi.fn();
    const host = createWorkerHost({} as never, {
      extensionId: 'test.ext',
      heartbeatIntervalMs: 1_000,
      heartbeatTimeoutMs: 500,
      onFatalError,
    });

    const initPromise = host.initialize('blob:entry');
    respondTo(postedMessages()[0]!);
    await initPromise;

    await vi.advanceTimersByTimeAsync(1_000);
    const ping = postedMessages().find(message => message.type === 'ping');
    expect(ping).toBeDefined();

    await vi.advanceTimersByTimeAsync(500);
    expect(onFatalError).toHaveBeenCalledTimes(1);

    // 同一 worker 只报告一次，后续心跳不再叠加重启次数。
    await vi.advanceTimersByTimeAsync(5_000);
    expect(onFatalError).toHaveBeenCalledTimes(1);
    host.destroy();
  });

  it('keeps a responsive worker alive when pongs arrive in time', async () => {
    const onFatalError = vi.fn();
    const host = createWorkerHost({} as never, {
      extensionId: 'test.ext',
      heartbeatIntervalMs: 1_000,
      heartbeatTimeoutMs: 500,
      onFatalError,
    });

    const initPromise = host.initialize('blob:entry');
    respondTo(postedMessages()[0]!);
    await initPromise;

    await vi.advanceTimersByTimeAsync(1_000);
    const firstPing = postedMessages().find(message => message.type === 'ping');
    expect(firstPing).toBeDefined();

    fakeWorker.onmessage?.({
      data: {
        type: 'pong',
        id: firstPing!.id,
      },
    } as MessageEvent);

    await vi.advanceTimersByTimeAsync(1_000);
    expect(onFatalError).not.toHaveBeenCalled();

    const pings = postedMessages().filter(message => message.type === 'ping');
    expect(pings.length).toBe(2);
    host.destroy();
  });

  it('does not treat an initialize-time worker error as a running-worker fatal', async () => {
    const onFatalError = vi.fn();
    const host = createWorkerHost({} as never, {
      extensionId: 'test.ext',
      requestTimeoutMs: 0,
      heartbeatIntervalMs: 0,
      onFatalError,
    });

    const initPromise = host.initialize('blob:entry');
    const rejection = expect(initPromise).rejects.toThrow('Extension worker error: boom');
    fakeWorker.onerror?.({ message: 'boom' } as ErrorEvent);
    await rejection;

    expect(onFatalError).not.toHaveBeenCalled();
    host.destroy();
  });

  it('reports a worker error that happens after activation', async () => {
    const onFatalError = vi.fn();
    const host = createWorkerHost({} as never, {
      extensionId: 'test.ext',
      requestTimeoutMs: 0,
      heartbeatIntervalMs: 0,
      onFatalError,
    });

    const initPromise = host.initialize('blob:entry');
    respondTo(postedMessages()[0]!);
    await initPromise;

    fakeWorker.onerror?.({ message: 'worker crashed' } as ErrorEvent);

    expect(onFatalError).toHaveBeenCalledTimes(1);
    expect(onFatalError.mock.calls[0]?.[0]).toBeInstanceOf(Error);
    host.destroy();
  });

  it('times out a hung command handler and reports a fatal error', async () => {
    const onFatalError = vi.fn();
    let registeredHandler: ((...args: unknown[]) => unknown) | null = null;
    const api = {
      commands: {
        registerCommand: (_command: unknown, handler: (...args: unknown[]) => unknown) => {
          registeredHandler = handler;
          return { dispose: vi.fn() };
        },
      },
    } as never;
    const host = createWorkerHost(api, {
      extensionId: 'test.ext',
      requestTimeoutMs: 0,
      handlerTimeoutMs: 800,
      heartbeatIntervalMs: 0,
      onFatalError,
    });

    const initPromise = host.initialize('blob:entry');
    respondTo(postedMessages()[0]!);
    await initPromise;

    fakeWorker.onmessage?.({
      data: {
        type: 'register-command',
        id: 'register-1',
        resourceId: 'resource-1',
        command: {
          id: 'hello',
          title: 'Hello',
        },
        handlerId: 'handler-1',
      },
    } as MessageEvent);
    await flushMicrotasks();
    expect(registeredHandler).not.toBeNull();

    const handlerPromise = Promise.resolve(registeredHandler!());
    const rejection = expect(handlerPromise).rejects.toThrow(/handler timed out after 800 ms/);
    await vi.advanceTimersByTimeAsync(800);
    await rejection;

    expect(onFatalError).toHaveBeenCalledTimes(1);
    host.destroy();
  });

  it('stops heartbeat timers on destroy so a disposed host never reports fatal', async () => {
    const onFatalError = vi.fn();
    const host = createWorkerHost({} as never, {
      extensionId: 'test.ext',
      heartbeatIntervalMs: 1_000,
      heartbeatTimeoutMs: 500,
      onFatalError,
    });

    const initPromise = host.initialize('blob:entry');
    respondTo(postedMessages()[0]!);
    await initPromise;

    host.destroy();
    await vi.advanceTimersByTimeAsync(5_000);

    expect(terminateMock).toHaveBeenCalledTimes(1);
    expect(onFatalError).not.toHaveBeenCalled();
  });
});
