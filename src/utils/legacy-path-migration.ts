// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION 2026-12-22（批次 110）：旧路径协议 → 新路径协议的**读时迁移**。
//
// 旧协议（2026-12-22 之前）：
//
//   | 语义            | 旧写法                                        |
//   | --------------- | --------------------------------------------- |
//   | 远程空间根      | `sfm://remote`                                |
//   | 远程连接        | `sfm://remote/<连接id>/<远端路径>`             |
//   | 归档根          | `sfm://archive/<归档本机路径>::`               |
//   | 归档内部        | `sfm://archive/<归档本机路径>::<包内路径>`     |
//   | 位置 / 此电脑   | `sfm://locations`                             |
//
// 新协议：
//
//   | 语义            | 新写法                                        |
//   | --------------- | --------------------------------------------- |
//   | 远程空间根      | `ftp://`                                      |
//   | 远程连接        | `<scheme>://<连接id>/<远端路径>`               |
//   | 归档根          | `<归档本机路径>/`                             |
//   | 归档内部        | `<归档本机路径>/<包内路径>`                   |
//   | 位置 / 此电脑   | `shell:MyComputerFolder`                      |
//
// 迁移策略：**读时迁移 + 写回**。
// 持久化数据里还留着旧串时，读盘那一刻就地改写成新形态；
// 改动过的数据会被标记为脏并在加载完成后写回。
// 这样老用户的收藏、历史、工作区不会因为协议换代而「打不开」，
// 也不会长期背着两套写法。
//
// 本模块零运行时依赖（只 import `virtual-path-constants` 与 `remote-paths` 的常量），
// 任何 store 都可以安全引入。

import { LOCATIONS_VIRTUAL_PATH } from '@/utils/virtual-path-constants';
import {
  REMOTE_ROOT_PATH,
  REMOTE_URL_SCHEMES,
  getRemoteProtocolUrlScheme,
  type RemoteUrlScheme,
} from '@/utils/remote-paths';
import {
  getStartupStorageFile,
  getStartupStorageRecord,
} from '@/stores/storage/utils/startup-storage-bootstrap';

/** 旧协议的三个前缀。 */
const LEGACY_LOCATIONS_PREFIX = 'sfm://locations';
const LEGACY_REMOTE_PREFIX = 'sfm://remote';
const LEGACY_ARCHIVE_PREFIX = 'sfm://archive';

/** 旧归档协议里「归档本机路径」与「包内路径」之间的分隔符。 */
const LEGACY_ARCHIVE_INNER_SEPARATOR = '::';

export interface LegacyPathMigrationOptions {
  /**
   * 连接 id → 协议 scheme。
   *
   * 优先用它决定 `sfm://remote/<id>/...` 迁成什么 scheme；
   * 查不到（或给的不是合法 scheme）时兜底 `ftp`。
   */
  schemeForConnectionId?: (connectionId: string) => RemoteUrlScheme | null | undefined;
}

/** 这条字符串是不是旧协议的路径。 */
export function isLegacyVirtualPath(value: string): boolean {
  if (typeof value !== 'string') {
    return false;
  }

  const lower = value.trim().toLowerCase();

  return lower === LEGACY_LOCATIONS_PREFIX
    || lower.startsWith(`${LEGACY_LOCATIONS_PREFIX}/`)
    || lower === LEGACY_REMOTE_PREFIX
    || lower.startsWith(`${LEGACY_REMOTE_PREFIX}/`)
    || lower === LEGACY_ARCHIVE_PREFIX
    || lower.startsWith(`${LEGACY_ARCHIVE_PREFIX}/`);
}

/**
 * 迁移一条路径字符串。
 *
 * 不是旧协议的路径**原样返回**（不做 trim、不改大小写）——
 * 迁移只认协议前缀，不碰用户路径里的任何字符。
 */
export function migrateLegacyPathString(
  value: string,
  options: LegacyPathMigrationOptions = {},
): string {
  if (typeof value !== 'string' || value.length === 0) {
    return value;
  }

  const trimmed = value.trim();

  if (!trimmed) {
    return value;
  }

  const lower = trimmed.toLowerCase();

  // 位置 / 此电脑
  if (lower === LEGACY_LOCATIONS_PREFIX || lower === `${LEGACY_LOCATIONS_PREFIX}/`) {
    return LOCATIONS_VIRTUAL_PATH;
  }

  // 归档（先判归档：它的本机路径部分可能带 `remote` 之类的字样）
  if (lower === LEGACY_ARCHIVE_PREFIX || lower.startsWith(`${LEGACY_ARCHIVE_PREFIX}/`)) {
    return migrateLegacyArchivePath(trimmed);
  }

  // 远程
  if (lower === LEGACY_REMOTE_PREFIX || lower.startsWith(`${LEGACY_REMOTE_PREFIX}/`)) {
    return migrateLegacyRemotePath(trimmed, options);
  }

  return value;
}

/**
 * `sfm://archive/<归档本机路径>[::<包内路径>]` → `<归档本机路径>/[<包内路径>]`。
 *
 * 旧协议用**首个** `::` 切分（与旧 `parseArchivePath` 一致），这里保持同样口径，
 * 否则同一份老数据迁移前后会指向两个不同的包内路径。
 */
function migrateLegacyArchivePath(value: string): string {
  const rest = value.slice(LEGACY_ARCHIVE_PREFIX.length);
  const body = rest.startsWith('/') ? rest.slice(1) : rest;
  const separatorIndex = body.indexOf(LEGACY_ARCHIVE_INNER_SEPARATOR);
  const archiveRaw = separatorIndex >= 0
    ? body.slice(0, separatorIndex)
    : body;
  const innerRaw = separatorIndex >= 0
    ? body.slice(separatorIndex + LEGACY_ARCHIVE_INNER_SEPARATOR.length)
    : '';

  const archivePath = archiveRaw.trim().replace(/\\/g, '/').replace(/\/+$/, '');

  if (!archivePath) {
    return value;
  }

  const innerSegments = innerRaw
    .replace(/\\/g, '/')
    .split('/')
    .filter(segment => segment.length > 0 && segment !== '.');

  // `..` 段与含 `:` 的段在新协议里同样非法 —— 放弃迁移，原样返回。
  if (innerSegments.some(segment => segment === '..' || segment.includes(':'))) {
    return value;
  }

  return innerSegments.length === 0
    ? `${archivePath}/`
    : `${archivePath}/${innerSegments.join('/')}`;
}

/**
 * `sfm://remote[/<连接id>[/<远端路径>]]` → `ftp://` 或 `<scheme>://<连接id>/<远端路径>`。
 */
function migrateLegacyRemotePath(
  value: string,
  options: LegacyPathMigrationOptions,
): string {
  const rest = value.slice(LEGACY_REMOTE_PREFIX.length);
  const body = rest.startsWith('/') ? rest.slice(1) : rest;

  // 远程空间根：`sfm://remote` 与 `sfm://remote/`。
  if (!body) {
    return REMOTE_ROOT_PATH;
  }

  const separatorIndex = body.indexOf('/');
  const connectionId = separatorIndex === -1 ? body : body.slice(0, separatorIndex);
  const tail = separatorIndex === -1 ? '' : body.slice(separatorIndex + 1);

  if (!connectionId) {
    return value;
  }

  const scheme = resolveRemoteScheme(connectionId, options);

  if (!tail) {
    return `${scheme}://${connectionId}`;
  }

  const segments = tail.split('/').filter(segment => segment.length > 0);

  // `.` / `..` 段在新协议里非法 —— 放弃迁移，原样返回。
  if (segments.some(segment => segment === '.' || segment === '..')) {
    return value;
  }

  return `${scheme}://${connectionId}/${segments.join('/')}`;
}

/** 连接 id → scheme；查不到时兜底 `ftp`。 */
function resolveRemoteScheme(
  connectionId: string,
  options: LegacyPathMigrationOptions,
): RemoteUrlScheme {
  const provided = options.schemeForConnectionId?.(connectionId);

  if (provided && (REMOTE_URL_SCHEMES as readonly string[]).includes(provided)) {
    return provided;
  }

  return 'ftp';
}

/**
 * 深度迁移一份持久化数据里的**所有**路径。
 *
 * 处理三类位置：
 *   · 字符串值（`path`、`customPath` 之类）；
 *   · 数组元素（标签页路径数组、收藏列表…）；
 *   · **对象键**（`folderSettings` 这类「以路径为键」的表）。
 *
 * 只递归**普通对象**（原型是 `Object.prototype` 或 `null`）：
 * `Date`、`Map` 这些不是 JSON 形态，持久化数据里不会出现，
 * 真出现了也不该被当成 map 拆开。
 */
export function migrateLegacyPathsDeep<T>(
  value: T,
  options: LegacyPathMigrationOptions = {},
): T {
  return migrateLegacyPathsDeepWithReport(value, options).value;
}

/**
 * 深度迁移，并报告「数据是否真的被改写过」。
 *
 * store 用它决定要不要写回磁盘：没改过就不写，
 * 免得每次启动都无意义地落一次盘。
 */
export function migrateLegacyPathsDeepWithReport<T>(
  value: T,
  options: LegacyPathMigrationOptions = {},
): LegacyPathMigrationReport<T> {
  const state: LegacyPathMigrationState = { changed: false };
  const next = migrateValue(value, options, new WeakMap<object, unknown>(), state) as T;

  return {
    value: next,
    changed: state.changed,
  };
}

function migrateValue(
  value: unknown,
  options: LegacyPathMigrationOptions,
  seen: WeakMap<object, unknown>,
  state: LegacyPathMigrationState,
): unknown {
  if (typeof value === 'string') {
    const next = migrateLegacyPathString(value, options);

    if (next !== value) {
      state.changed = true;
    }

    return next;
  }

  if (Array.isArray(value)) {
    const cached = seen.get(value);

    if (cached !== undefined) {
      return cached;
    }

    const result: unknown[] = [];
    seen.set(value, result);

    for (const item of value) {
      result.push(migrateValue(item, options, seen, state));
    }

    return result;
  }

  if (value !== null && typeof value === 'object') {
    const prototype = Object.getPrototypeOf(value);

    if (prototype !== Object.prototype && prototype !== null) {
      return value;
    }

    const cached = seen.get(value);

    if (cached !== undefined) {
      return cached;
    }

    const result: Record<string, unknown> = {};
    seen.set(value, result);

    for (const [key, item] of Object.entries(value as Record<string, unknown>)) {
      // 键也要迁：`folderSettings` 这类表是以路径为键的。
      const nextKey = migrateLegacyPathString(key, options);

      if (nextKey !== key) {
        state.changed = true;
      }

      result[nextKey] = migrateValue(item, options, seen, state);
    }

    return result;
  }

  return value;
}

/** 深度迁移的结果：值 + 「是否真的改写过」。 */
export interface LegacyPathMigrationReport<T> {
  value: T;
  changed: boolean;
}

/** 迁移过程中的可变状态。 */
interface LegacyPathMigrationState {
  changed: boolean;
}

/**
 * 从**启动期引导**里读连接表，得到「连接 id → scheme」。
 *
 * 为什么读引导而不是连接 store：
 * - 连接的 `init()` 在启动序列里排在工作区之后（见 `use-init.ts`），
 *   store 读盘那一刻连接表往往还没进内存 ⇒ 迁移只能拿到兜底的 `ftp`，
 *   SFTP / 网盘连接会被写成一辈子的 `ftp://`；
 * - 引导（`get_startup_storage_bootstrap`）一次性带回**全部**存储档，
 *   其中就包含连接表 ⇒ 不受 store 初始化顺序影响。
 *
 * 引导拿不到时（后端命令失败、文件缺失）返回空表，
 * 迁移会退回到 `ftp` 兜底 —— 路径仍然可用，只是 scheme 不精确。
 */
export async function loadLegacyPathMigrationOptions(): Promise<LegacyPathMigrationOptions> {
  const schemeByConnectionId = new Map<string, RemoteUrlScheme>();

  try {
    const bootstrapFile = await getStartupStorageFile('remoteConnections');
    const bootstrapRecord = getStartupStorageRecord(bootstrapFile);
    const storedConnections = bootstrapRecord?.connections;

    if (Array.isArray(storedConnections)) {
      for (const entry of storedConnections) {
        if (!entry || typeof entry !== 'object') {
          continue;
        }

        const { id, protocol } = entry as {
          id?: unknown;
          protocol?: unknown;
        };

        if (typeof id !== 'string' || !id || typeof protocol !== 'string') {
          continue;
        }

        schemeByConnectionId.set(id, getRemoteProtocolUrlScheme(protocol));
      }
    }
  }
  catch (error) {
    console.warn('[legacy-path-migration] Failed to resolve remote schemes:', error);
  }

  return {
    schemeForConnectionId: connectionId => schemeByConnectionId.get(connectionId) ?? null,
  };
}
