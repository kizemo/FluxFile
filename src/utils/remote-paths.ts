// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// 远程空间的路径族：`<scheme>://<连接id>/<远端路径>`。
//
// FORK-MODIFICATION 2026-12-22（批次 110）：协议前缀从自定义地址名 `sfm://remote`
// 换成**标准协议 URL**（`ftp://` / `sftp://` / `ftps://` / `baidupan://` / …）。
//
// 为什么要换：
// - `sfm:` 是应用自定义的地址名，Windows 侧完全不认识，资源管理器 / 第三方工具
//   拿到这样的路径只会当成一个坏掉的相对路径；
// - 换成标准协议 URL 之后，路径自带「这是远程、这是哪个协议」的信息，
//   复制到浏览器、粘贴给别的工具、跟用户口头沟通都用同一套写法。
//
// 规范化规则（与后端 `src-tauri/src/remote/path.rs` 对齐）：
// - 尾斜杠一律剥离，远端根固定为 `/`
// - 连续斜杠折叠（用户会手输，要宽容）
// - `.` 与 `..` 段**拒绝**，不做词法解析，防 VFS 命名空间逃逸
// - 空连接 id 拒绝
// - **不做百分号编码**，空格与 Unicode 原样存放 —— 与本项目已有的本地路径
//   （`C:/My Documents/`）处理一致，也避免编码/解码不对称。

import type { RemoteProtocol } from '@/types/remote';

/**
 * 远程空间的根（连接列表页）的地址字面量。
 *
 * 它**不是**某台服务器上的目录，它本来就是「连接清单」这一层，
 * 和「位置」页同属应用自己维护的虚拟空间。
 */
export const REMOTE_ROOT_PATH = 'ftp://';

/** 远程路径允许使用的协议 scheme。 */
export const REMOTE_URL_SCHEMES = [
  'ftp',
  'ftps',
  'sftp',
  'baidupan',
  'quark',
  'aliyunpan',
  'onedrive',
] as const;

/** 远程路径的协议 scheme。 */
export type RemoteUrlScheme = (typeof REMOTE_URL_SCHEMES)[number];

/**
 * 协议（连接配置里的 `protocol`）→ URL scheme。
 *
 * `ftps_explicit` / `ftps_implicit` 都是 FTPS，统一映射到 `ftps`；
 * 四家网盘各有各的 scheme。
 */
const REMOTE_PROTOCOL_URL_SCHEMES: Readonly<Record<RemoteProtocol, RemoteUrlScheme>> = {
  ftp: 'ftp',
  ftps_explicit: 'ftps',
  ftps_implicit: 'ftps',
  sftp: 'sftp',
  baidu_pan: 'baidupan',
  quark_pan: 'quark',
  aliyun_pan: 'aliyunpan',
  onedrive_pan: 'onedrive',
};

export interface RemotePath {
  connectionId: string;
  /** 恒以 `/` 开头；根目录为 `/`；不含尾斜杠（根目录除外）。 */
  remotePath: string;
  /** 本条路径使用的协议 scheme。 */
  scheme: RemoteUrlScheme;
}

/**
 * 连接 id 是否可用：非空，且不含正反斜杠。
 *
 * 正斜杠由「按首个斜杠切分」天然排除；反斜杠是真需要挡的 ——
 * Windows 上误传一个 `a\b` 会让两端解析出不同结果。
 */
function isValidConnectionId(connectionId: string): boolean {
  return connectionId.length > 0 && !connectionId.includes('/') && !connectionId.includes('\\');
}

/** 远端路径段。任一段是 `.` / `..` 则整个路径非法。 */
function splitRemoteSegments(remotePath: string): string[] | null {
  const segments = remotePath.split('/').filter(segment => segment.length > 0);

  if (segments.some(segment => segment === '.' || segment === '..')) {
    return null;
  }

  return segments;
}

/**
 * 规范化一个**远端**路径（不含连接 id）：折叠连续斜杠、剥离尾斜杠，
 * 根目录固定为 `/`。任一段是 `.` / `..` 则返回 `null`。
 *
 * 阶段 2/5 的 FTP、SFTP 交回来的路径要过这里才能和后端对齐。
 */
export function normalizeRemotePath(remotePath: string): string | null {
  const segments = splitRemoteSegments(remotePath);

  if (segments === null) {
    return null;
  }

  return segments.length === 0 ? '/' : `/${segments.join('/')}`;
}

/**
 * 把一段原始 scheme 归一成合法的远程 scheme。
 *
 * trim + 小写；命中 `REMOTE_URL_SCHEMES` 才返回，否则返回 `null`。
 */
export function normalizeRemoteScheme(raw: string): RemoteUrlScheme | null {
  const normalized = raw.trim().toLowerCase();

  if (!(REMOTE_URL_SCHEMES as readonly string[]).includes(normalized)) {
    return null;
  }

  return normalized as RemoteUrlScheme;
}

/**
 * 取一条路径的远程 scheme。
 *
 * 做法：trim 后取 `://` 之前的前缀，再走 `normalizeRemoteScheme`。
 * `ftp://` → `ftp`；`ftp://conn/pub` → `ftp`；
 * `C:/x` / `shell:MyComputerFolder` / `ftp://` → `null`。
 */
export function getRemoteUrlScheme(path: string): RemoteUrlScheme | null {
  const trimmed = path.trim();
  const separatorIndex = trimmed.indexOf('://');

  if (separatorIndex <= 0) {
    return null;
  }

  return normalizeRemoteScheme(trimmed.slice(0, separatorIndex));
}

/**
 * 是否是一条远程路径。
 *
 * 注意：这**不**保证路径合法 —— `ftp://c/../x` 前缀成立，
 * 但 `parseRemotePath` 对它返回 `null`。两者分工不同，不要混用。
 */
export function isRemotePath(path: string): boolean {
  return getRemoteUrlScheme(path) !== null;
}

/**
 * 是否恰好是**远程空间的根**（`ftp://`，可带一个尾斜杠）。
 *
 * 它是 `isRemotePath` 的特例，但 `parseRemotePath` 对它返回 `null` —— 根上没有一个
 * 「连接 id + 远端路径」可以解析出来。所以凡是拿 `parseRemotePath` 当唯一判据的地方，
 * 都会把根当成非法路径（用户 2026-11-09 反馈 6：地址栏点「远程」直接报错）。
 * 需要区分「根」与「根下某条路径」时，先判这个。
 */
export function isRemoteRootPath(path: string): boolean {
  const normalized = path.trim().toLowerCase();

  return normalized === 'ftp://' || normalized === 'ftp:///';
}

/** 解析并规范化。scheme 非法、连接 id 为空、任一段是 `.` / `..` 时返回 `null`。 */
export function parseRemotePath(path: string): RemotePath | null {
  const trimmed = path.trim();
  const scheme = getRemoteUrlScheme(trimmed);

  if (scheme === null) {
    return null;
  }

  const remainder = trimmed.slice(trimmed.indexOf('://') + 3);

  // 连接 id 取「首个斜杠之前」的那一段，不折叠空段 ——
  // 否则 `ftp:////pub` 会被折叠成合法的 `pub` 连接。
  const separatorIndex = remainder.indexOf('/');
  const connectionId = separatorIndex === -1 ? remainder : remainder.slice(0, separatorIndex);
  const tail = separatorIndex === -1 ? '' : remainder.slice(separatorIndex + 1);

  if (!isValidConnectionId(connectionId)) {
    return null;
  }

  const remotePath = normalizeRemotePath(tail);

  if (remotePath === null) {
    return null;
  }

  return {
    connectionId,
    remotePath,
    scheme,
  };
}

/**
 * 反向构造。`remotePath` 为 `''` 或 `'/'` 时产出连接根。
 * 连接 id 为空或含正反斜杠时返回 `null`。
 */
export function buildRemotePath(
  connectionId: string,
  remotePath: string,
  scheme: RemoteUrlScheme = 'ftp',
): string | null {
  if (!isValidConnectionId(connectionId)) {
    return null;
  }

  const segments = splitRemoteSegments(remotePath);

  if (segments === null) {
    return null;
  }

  return segments.length === 0
    ? `${scheme}://${connectionId}`
    : `${scheme}://${connectionId}/${segments.join('/')}`;
}

/** `<scheme>://<连接id>`。连接 id 非法时返回 `null`。 */
export function buildRemoteConnectionPath(
  connectionId: string,
  scheme: RemoteUrlScheme = 'ftp',
): string | null {
  if (!isValidConnectionId(connectionId)) {
    return null;
  }

  return `${scheme}://${connectionId}`;
}

/** 词法父级。已在连接根时返回 `REMOTE_ROOT_PATH`；已在根或路径非法时返回 `null`。 */
export function getRemoteParentPath(path: string): string | null {
  const parsed = parseRemotePath(path);

  if (parsed === null) {
    return null;
  }

  if (parsed.remotePath === '/') {
    return isRemotePath(path) ? REMOTE_ROOT_PATH : null;
  }

  // 必须在**最后一个**斜杠处切：`/pub/docs` 用 indexOf 会在首个斜杠处切开，
  // 父级变成空串、直接退回连接根。
  const lastSeparatorIndex = parsed.remotePath.lastIndexOf('/');
  const parent = parsed.remotePath.slice(0, lastSeparatorIndex);

  return buildRemotePath(parsed.connectionId, parent, parsed.scheme);
}

/** 是否恰好是某个连接的根（`<scheme>://<连接id>`，可带尾斜杠）。 */
export function isRemoteConnectionRootPath(path: string): boolean {
  return parseRemotePath(path)?.remotePath === '/';
}

/**
 * 连接协议 → URL scheme。
 *
 * 未知协议名兜底返回 `'ftp'` —— 连接表里的协议是有限集合，
 * 真遇到不认识的值时，退回最常见的那个总比抛错让整页打不开好。
 */
export function getRemoteProtocolUrlScheme(protocol: string): RemoteUrlScheme {
  return REMOTE_PROTOCOL_URL_SCHEMES[protocol as RemoteProtocol] ?? 'ftp';
}
