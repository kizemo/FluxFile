// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION 2026-12-23（批次 125）：Slint 原生壳设置持久化契约。
//
// 原生壳直接把扁平点号键写进 user-settings.json，而 Vue 侧的允许键集合
// （buildAllowedUserSettingsStorageKeys）是从默认对象自动派生的。
// 两边任何一边漂移，磁盘上的设置就会被 Vue 静默丢弃或读侧不认：
//   1. Rust 写入的 23 个键必须全部出现在允许键集合里；
//   2. 6 个快捷键键的默认值与 TS 默认对象一致（全部 true）；
//   3. Rust 映射到 `theme` 的值必须是 Vue 能识别的主题 id
//      （`base-light` / `base-dark` 不在 Vue 可选主题里，必须映射成合法值）；
//   4. 存储里存着 false / 非默认值时，加载进内存必须原样读回。

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { createPinia, setActivePinia } from 'pinia';
import {
  buildAllowedUserSettingsStorageKeys,
  USER_SETTINGS_SCHEMA_VERSION,
  USER_SETTINGS_SCHEMA_VERSION_KEY,
} from '@/stores/schemas/user-settings';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import type { StartupStorageFileBootstrap } from '@/stores/storage/utils/startup-storage-bootstrap';
import type { UserSettings } from '@/types/user-settings';

const {
  emitMock,
  lazyStoreSaveMock,
  lazyStoreSetMock,
  lazyStoreGetMock,
  listenMock,
  webviewSetZoomMock,
} = vi.hoisted(() => ({
  emitMock: vi.fn(),
  lazyStoreSaveMock: vi.fn(),
  lazyStoreSetMock: vi.fn(),
  lazyStoreGetMock: vi.fn(),
  listenMock: vi.fn(),
  webviewSetZoomMock: vi.fn(),
}));

const storedValues = new Map<string, unknown>();

vi.mock('@tauri-apps/plugin-store', () => ({
  LazyStore: class {
    async save(): Promise<void> {
      await lazyStoreSaveMock();
    }

    async set(key: string, value: unknown): Promise<void> {
      await lazyStoreSetMock(key, value);
      storedValues.set(key, value);
    }

    async get(key: string): Promise<unknown> {
      await lazyStoreGetMock(key);

      return storedValues.get(key);
    }

    async entries(): Promise<[string, unknown][]> {
      return [...storedValues.entries()];
    }
  },
}));

vi.mock('@tauri-apps/plugin-os', () => ({
  locale: vi.fn(async () => null),
  platform: vi.fn(() => 'linux'),
}));

vi.mock('@tauri-apps/api/event', () => ({
  emit: emitMock,
  listen: listenMock,
}));

vi.mock('@tauri-apps/api/webview', () => ({
  getCurrentWebview: () => ({
    setZoom: webviewSetZoomMock,
  }),
}));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

vi.mock('@/utils/app-dirs', () => ({
  appDataDir: vi.fn(),
  isIsolatedDataDir: vi.fn(async () => false),
}));

vi.mock('@/stores/storage/user-paths', () => ({
  useUserPathsStore: () => ({
    customPaths: {
      appUserDataSettingsPath: '/tmp/user-data/user-settings.json',
    },
  }),
}));

const REPO_ROOT = join(__dirname, '..', '..', '..', '..');
const NATIVE_UI_RS = readFileSync(join(REPO_ROOT, 'src-tauri', 'src', 'native_ui.rs'), 'utf8');

function readRustStringConstants(source: string): Map<string, string> {
  const constants = new Map<string, string>();
  const pattern = /const\s+([A-Z0-9_]+):\s*&str\s*=\s*"([^"]+)"\s*;/g;

  for (const match of source.matchAll(pattern)) {
    constants.set(match[1], match[2]);
  }

  return constants;
}

function readRustStringArrayKeys(source: string, name: string): string[] {
  const blockPattern = new RegExp(`const\\s+${name}:\\s*\\[&str;\\s*\\d+\\]\\s*=\\s*\\[([\\s\\S]*?)\\];`);
  const block = source.match(blockPattern);

  expect(block, `native_ui.rs 缺少常量 ${name}`).not.toBeNull();

  const constants = readRustStringConstants(source);
  const keys: string[] = [];

  for (const match of block![1].matchAll(/\b(KEY_[A-Z0-9_]+)\b/g)) {
    const value = constants.get(match[1]);

    expect(value, `native_ui.rs 缺少字符串常量 ${match[1]}`).toBeDefined();
    keys.push(value!);
  }

  return keys;
}

function readThemeVueIds(source: string): [string, string][] {
  const block = source.match(/const\s+THEME_VUE_IDS:\s*\[\(&str,\s*&str\);\s*\d+\]\s*=\s*\[([\s\S]*?)\];/);

  expect(block, 'native_ui.rs 缺少常量 THEME_VUE_IDS').not.toBeNull();

  return [...block![1].matchAll(/\("([^"]+)",\s*"([^"]+)"\)/g)].map(pair => [pair[1], pair[2]]);
}

function createBootstrap(data: Record<string, unknown>): StartupStorageFileBootstrap {
  return {
    path: '/tmp/user-data/user-settings.json',
    status: 'ready',
    data: {
      [USER_SETTINGS_SCHEMA_VERSION_KEY]: USER_SETTINGS_SCHEMA_VERSION,
      ...data,
    },
    schemaVersion: USER_SETTINGS_SCHEMA_VERSION,
    error: null,
    recovery: null,
  };
}

const EXPECTED_NATIVE_SHELL_KEYS = [
  'theme',
  'nativeShell.theme',
  'navigator.layout.type',
  'navigator.thumbnailSize',
  'navigator.listSortColumn',
  'navigator.listSortDirection',
  'navigator.gridSortColumn',
  'navigator.gridSortDirection',
  'navigator.showHiddenFiles',
  'nativeShell.shortcuts.back',
  'nativeShell.shortcuts.forward',
  'nativeShell.shortcuts.up',
  'nativeShell.shortcuts.refresh',
  'nativeShell.shortcuts.select_all',
  'nativeShell.shortcuts.clear_selection',
  'nativeShell.infoPanelVisible',
  'focusWindowOnDriveConnected',
  'nativeShell.defaultDirectory',
  'globalSearch.parallelScan',
  'globalSearch.autoReindexWhenIdle',
  'globalSearch.scanDepth',
  'globalSearch.resultLimit',
  'globalSearch.autoScanPeriodMinutes',
];

const SHORTCUT_KEYS = EXPECTED_NATIVE_SHELL_KEYS.slice(9, 15);

describe('原生壳设置持久化契约（批次 125）', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    storedValues.clear();
    document.documentElement.className = '';
    document.documentElement.style.cssText = '';
    emitMock.mockReset().mockResolvedValue(undefined);
    lazyStoreSaveMock.mockReset();
    lazyStoreSetMock.mockReset();
    lazyStoreGetMock.mockReset().mockResolvedValue(undefined);
    webviewSetZoomMock.mockReset();
    listenMock.mockReset().mockResolvedValue(vi.fn());

    Object.defineProperty(window, 'matchMedia', {
      configurable: true,
      writable: true,
      value: vi.fn(() => ({
        matches: false,
        addEventListener: vi.fn(),
      })),
    });
  });

  it('默认对象带 nativeShell，快捷键开关默认全开', async () => {
    const userSettingsStore = useUserSettingsStore();

    await userSettingsStore.init(createBootstrap({}));

    expect(userSettingsStore.userSettings.nativeShell).toEqual({
      theme: 'afm-soft-light',
      infoPanelVisible: true,
      defaultDirectory: '',
      shortcuts: {
        back: true,
        forward: true,
        up: true,
        refresh: true,
        select_all: true,
        clear_selection: true,
      },
    });
  });

  it('Rust 写入的 23 个键全部落在 Vue 允许键集合内', async () => {
    const userSettingsStore = useUserSettingsStore();

    await userSettingsStore.init(createBootstrap({}));

    const rustKeys = readRustStringArrayKeys(NATIVE_UI_RS, 'NATIVE_SHELL_SETTING_KEYS');

    expect(rustKeys).toEqual(EXPECTED_NATIVE_SHELL_KEYS);

    const allowedKeys = buildAllowedUserSettingsStorageKeys(
      userSettingsStore.userSettingsDefault as UserSettings,
    );

    for (const key of rustKeys) {
      expect(allowedKeys.has(key), `允许键集合缺少 ${key}`).toBe(true);
    }
  });

  it('Rust 快捷键键顺序与 TS 默认对象一致，且默认值全为 true', async () => {
    const userSettingsStore = useUserSettingsStore();

    await userSettingsStore.init(createBootstrap({}));

    const shortcutSettingKeys = readRustStringArrayKeys(NATIVE_UI_RS, 'SHORTCUT_SETTING_KEYS');

    expect(shortcutSettingKeys).toEqual(SHORTCUT_KEYS);

    const defaults = userSettingsStore.userSettingsDefault as UserSettings;

    expect(defaults.nativeShell.shortcuts).toEqual({
      back: true,
      forward: true,
      up: true,
      refresh: true,
      select_all: true,
      clear_selection: true,
    });
  });

  it('主题映射写入 Vue 可识别的主题 id', () => {
    // Vue registry 的可选内置主题：dark + 五个 AFM 主题。
    // `base-light` / `base-dark` 是原生壳专属 id，写进顶级 theme 会被 Vue 归一化覆盖。
    const vueValidThemeIds = new Set([
      'dark',
      'afm-warm-light',
      'afm-warm-dark',
      'afm-vivid-light',
      'afm-cool-light',
      'afm-soft-light',
    ]);
    const pairs = readThemeVueIds(NATIVE_UI_RS);

    expect(pairs).toHaveLength(7);

    for (const [nativeId, vueId] of pairs) {
      expect(vueId, `主题 ${nativeId} 映射到了 Vue 不认的 id`).toBeDefined();
      expect(vueValidThemeIds.has(vueId), `${nativeId} -> ${vueId} 不是 Vue 可选主题`).toBe(true);
    }

    expect(new Map(pairs).get('base-light')).toBe('afm-soft-light');
    expect(new Map(pairs).get('base-dark')).toBe('dark');
  });

  it('存储里存着 false / 非默认值时，加载进内存原样读回', async () => {
    const userSettingsStore = useUserSettingsStore();

    await userSettingsStore.init(createBootstrap({
      'navigator.thumbnailSize': 'large',
      'navigator.listSortColumn': 'size',
      'navigator.listSortDirection': 'desc',
      'navigator.gridSortColumn': 'size',
      'navigator.gridSortDirection': 'desc',
      'navigator.showHiddenFiles': true,
      'nativeShell.theme': 'base-light',
      'nativeShell.shortcuts.back': false,
      'nativeShell.shortcuts.clear_selection': false,
      'nativeShell.infoPanelVisible': false,
      'nativeShell.defaultDirectory': 'D:\\Files',
      'globalSearch.parallelScan': true,
      'globalSearch.autoReindexWhenIdle': false,
      'globalSearch.scanDepth': 12,
      'globalSearch.resultLimit': 120,
      'globalSearch.autoScanPeriodMinutes': 2880,
    }));

    expect(userSettingsStore.userSettings.nativeShell.theme).toBe('base-light');
    expect(userSettingsStore.userSettings.nativeShell.infoPanelVisible).toBe(false);
    expect(userSettingsStore.userSettings.nativeShell.defaultDirectory).toBe('D:\\Files');
    expect(userSettingsStore.userSettings.nativeShell.shortcuts.back).toBe(false);
    expect(userSettingsStore.userSettings.nativeShell.shortcuts.clear_selection).toBe(false);
    expect(userSettingsStore.userSettings.nativeShell.shortcuts.forward).toBe(true);
    expect(userSettingsStore.userSettings.navigator.thumbnailSize).toBe('large');
    expect(userSettingsStore.userSettings.navigator.listSortColumn).toBe('size');
    expect(userSettingsStore.userSettings.navigator.showHiddenFiles).toBe(true);
    expect(userSettingsStore.userSettings.globalSearch.parallelScan).toBe(true);
    expect(userSettingsStore.userSettings.globalSearch.autoReindexWhenIdle).toBe(false);
    expect(userSettingsStore.userSettings.globalSearch.scanDepth).toBe(12);
    expect(userSettingsStore.userSettings.globalSearch.resultLimit).toBe(120);
    expect(userSettingsStore.userSettings.globalSearch.autoScanPeriodMinutes).toBe(2880);
  });
});
