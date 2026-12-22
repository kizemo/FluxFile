// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.

import { describe, expect, it } from 'vitest';
import {
  createExtensionSupervisor,
  type ExtensionSupervisorPolicy,
} from '@/modules/extensions/runtime/extension-supervisor';

const POLICY: ExtensionSupervisorPolicy = {
  maxRestarts: 3,
  restartWindowMs: 60_000,
  baseBackoffMs: 500,
  maxBackoffMs: 4_000,
};

describe('extension supervisor', () => {
  it('schedules restarts with exponential backoff and caps the delay', () => {
    const supervisor = createExtensionSupervisor(POLICY, () => 1_000);

    expect(supervisor.recordFailure('ext.a')).toMatchObject({
      action: 'restart',
      attempt: 1,
      delayMs: 500,
    });
    expect(supervisor.recordFailure('ext.a')).toMatchObject({
      action: 'restart',
      attempt: 2,
      delayMs: 1_000,
    });
    expect(supervisor.recordFailure('ext.a')).toMatchObject({
      action: 'restart',
      attempt: 3,
      delayMs: 2_000,
    });
  });

  it('opens the circuit after exceeding the restart budget', () => {
    const supervisor = createExtensionSupervisor(POLICY, () => 1_000);

    supervisor.recordFailure('ext.a');
    supervisor.recordFailure('ext.a');
    supervisor.recordFailure('ext.a');

    expect(supervisor.recordFailure('ext.a')).toMatchObject({
      action: 'halt',
      failuresInWindow: 4,
    });
    expect(supervisor.isCircuitOpen('ext.a')).toBe(true);
    expect(supervisor.getSnapshot('ext.a', 2_000)).toMatchObject({
      circuitOpen: true,
    });
  });

  it('keeps a halted circuit open until it is explicitly reset', () => {
    // 熔断后即使时间窗过去也不自动恢复：必须等用户重新加载/启用时 reset，
    // 否则持续崩溃的扩展会每隔一个窗口再拉起来撞一次。
    let now = 1_000;
    const supervisor = createExtensionSupervisor(POLICY, () => now);

    for (let index = 0; index < 4; index++) {
      supervisor.recordFailure('ext.a');
    }

    expect(supervisor.isCircuitOpen('ext.a')).toBe(true);
    now = 10_000_000;
    expect(supervisor.recordFailure('ext.a').action).toBe('halt');

    supervisor.reset('ext.a');
    expect(supervisor.isCircuitOpen('ext.a')).toBe(false);
    expect(supervisor.recordFailure('ext.a')).toMatchObject({
      action: 'restart',
      attempt: 1,
    });
  });

  it('forgets failures older than the restart window', () => {
    let now = 1_000;
    const supervisor = createExtensionSupervisor(POLICY, () => now);

    expect(supervisor.recordFailure('ext.a')).toMatchObject({ attempt: 1 });
    now += POLICY.restartWindowMs + 1;
    expect(supervisor.recordFailure('ext.a')).toMatchObject({ attempt: 1 });
    expect(supervisor.getSnapshot('ext.a', now).failuresInWindow).toBe(1);
  });

  it('tracks each extension independently', () => {
    const supervisor = createExtensionSupervisor(POLICY, () => 1_000);

    for (let index = 0; index < 4; index++) {
      supervisor.recordFailure('ext.a');
    }

    expect(supervisor.isCircuitOpen('ext.a')).toBe(true);
    expect(supervisor.isCircuitOpen('ext.b')).toBe(false);
    expect(supervisor.recordFailure('ext.b')).toMatchObject({
      action: 'restart',
      attempt: 1,
    });
  });
});
