// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.

import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { createIframeWatchdog } from '@/modules/extensions/runtime/iframe-watchdog';

type PostedMessage = {
  type?: string;
  id?: string;
};

function createHarness(overrides: Partial<Parameters<typeof createIframeWatchdog>[0]> = {}) {
  const posted: PostedMessage[] = [];
  const onFatalError = vi.fn();

  const watchdog = createIframeWatchdog({
    extensionId: 'test.iframe',
    post: (message) => {
      posted.push(message as PostedMessage);
    },
    onFatalError,
    ...overrides,
  });

  function pings(): PostedMessage[] {
    return posted.filter(message => message.type === 'ping');
  }

  return {
    watchdog,
    posted,
    pings,
    onFatalError,
  };
}

describe('iframe extension watchdog', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('rejects the load promise on timeout without reporting a running-iframe fatal', async () => {
    const { watchdog, onFatalError } = createHarness({ loadTimeoutMs: 1_000 });

    const loadPromise = watchdog.awaitLoaded();
    const rejection = expect(loadPromise).rejects.toThrow('Extension iframe timed out after 1000 ms: load');
    await vi.advanceTimersByTimeAsync(1_000);
    await rejection;

    expect(onFatalError).not.toHaveBeenCalled();
    watchdog.dispose();
  });

  it('does not kill a legacy iframe that never answers ping', async () => {
    const { watchdog, pings, onFatalError } = createHarness({
      loadTimeoutMs: 0,
      heartbeatIntervalMs: 1_000,
      heartbeatTimeoutMs: 500,
    });

    const loadPromise = watchdog.awaitLoaded();
    watchdog.notifyLoaded();
    await loadPromise;

    expect(pings().length).toBe(1);

    await vi.advanceTimersByTimeAsync(5_000);

    // 旧扩展不处理 ping：心跳超时只重新探测，不判死。
    expect(onFatalError).not.toHaveBeenCalled();
    expect(pings().length).toBeGreaterThan(1);
    watchdog.dispose();
  });

  it('detects a frozen iframe through the heartbeat after it answered once', async () => {
    const { watchdog, pings, onFatalError } = createHarness({
      loadTimeoutMs: 0,
      heartbeatIntervalMs: 1_000,
      heartbeatTimeoutMs: 500,
    });

    const loadPromise = watchdog.awaitLoaded();
    watchdog.notifyLoaded();
    await loadPromise;

    const firstPing = pings()[0]!;
    expect(watchdog.handleMessage({
      type: 'pong',
      id: firstPing.id,
    })).toBe(true);
    expect(onFatalError).not.toHaveBeenCalled();

    await vi.advanceTimersByTimeAsync(1_000);
    expect(pings().length).toBe(2);

    // 第二次 ping 得不到 pong → 判定挂死，只上报一次。
    await vi.advanceTimersByTimeAsync(500);
    expect(onFatalError).toHaveBeenCalledTimes(1);

    await vi.advanceTimersByTimeAsync(5_000);
    expect(onFatalError).toHaveBeenCalledTimes(1);
    watchdog.dispose();
  });

  it('keeps a responsive iframe alive when pongs arrive in time', async () => {
    const { watchdog, pings, onFatalError } = createHarness({
      loadTimeoutMs: 0,
      heartbeatIntervalMs: 1_000,
      heartbeatTimeoutMs: 500,
    });

    const loadPromise = watchdog.awaitLoaded();
    watchdog.notifyLoaded();
    await loadPromise;

    watchdog.handleMessage({
      type: 'pong',
      id: pings()[0]!.id,
    });

    await vi.advanceTimersByTimeAsync(1_000);
    const secondPing = pings()[1]!;
    expect(secondPing).toBeDefined();
    watchdog.handleMessage({
      type: 'pong',
      id: secondPing.id,
    });

    await vi.advanceTimersByTimeAsync(1_000);
    expect(onFatalError).not.toHaveBeenCalled();
    expect(pings().length).toBeGreaterThanOrEqual(3);
    watchdog.dispose();
  });

  it('reports a fatal-error message sent by the iframe after load', async () => {
    const { watchdog, onFatalError } = createHarness({
      loadTimeoutMs: 0,
      heartbeatIntervalMs: 0,
    });

    const loadPromise = watchdog.awaitLoaded();
    watchdog.notifyLoaded();
    await loadPromise;

    expect(watchdog.handleMessage({
      type: 'fatal-error',
      message: 'boom',
    })).toBe(true);

    expect(onFatalError).toHaveBeenCalledTimes(1);
    expect(onFatalError.mock.calls[0]?.[0]).toBeInstanceOf(Error);
    expect(onFatalError.mock.calls[0]?.[0]?.message).toContain('boom');

    // 后续致命消息不重复上报。
    watchdog.handleMessage({
      type: 'fatal-error',
      message: 'again',
    });
    expect(onFatalError).toHaveBeenCalledTimes(1);
    watchdog.dispose();
  });

  it('rejects loading when the iframe reports fatal-error before load completes', async () => {
    const { watchdog, onFatalError } = createHarness({ loadTimeoutMs: 1_000 });

    const loadPromise = watchdog.awaitLoaded();
    const rejection = expect(loadPromise).rejects.toThrow('boom');
    expect(watchdog.handleMessage({
      type: 'fatal-error',
      message: 'boom',
    })).toBe(true);
    await rejection;

    expect(onFatalError).not.toHaveBeenCalled();
    watchdog.dispose();
  });

  it('lets non-watchdog messages pass through to the api dispatcher', async () => {
    const { watchdog } = createHarness({
      loadTimeoutMs: 0,
      heartbeatIntervalMs: 0,
    });

    expect(watchdog.handleMessage({
      type: 'api-call',
      method: 'ui.notify',
      id: '1',
    })).toBe(false);
    expect(watchdog.handleMessage(null)).toBe(false);
    expect(watchdog.handleMessage('text')).toBe(false);
    watchdog.dispose();
  });

  it('stops timers on dispose so a disposed watchdog never reports fatal', async () => {
    const { watchdog, onFatalError } = createHarness({
      loadTimeoutMs: 0,
      heartbeatIntervalMs: 1_000,
      heartbeatTimeoutMs: 500,
    });

    const loadPromise = watchdog.awaitLoaded();
    watchdog.notifyLoaded();
    await loadPromise;

    watchdog.handleMessage({
      type: 'pong',
      id: 'unmatched',
    });
    watchdog.dispose();

    await vi.advanceTimersByTimeAsync(5_000);
    expect(onFatalError).not.toHaveBeenCalled();
  });
});
