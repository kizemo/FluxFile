// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// 本文件是 `src-tauri/src/remote/path.rs` 里同名测试的逐条镜像。
// 两边必须同时通过同一组断言 —— 这是整个功能唯一的跨语言共享契约，
// 任何一侧改了规范化规则而另一侧没跟上，阶段 2 之后才会以「点不进去」的形式暴露。
//
// FORK-MODIFICATION 2026-12-22（批次 110）：路径前缀从自定义地址名换成标准协议 URL，
// `parseRemotePath` 因此多返回一个 `scheme` 字段。

import { describe, expect, it } from 'vitest';
import {
  buildRemoteConnectionPath,
  buildRemotePath,
  getRemoteParentPath,
  getRemoteProtocolUrlScheme,
  getRemoteUrlScheme,
  isRemoteConnectionRootPath,
  isRemotePath,
  isRemoteRootPath,
  normalizeRemotePath,
  normalizeRemoteScheme,
  parseRemotePath,
  REMOTE_ROOT_PATH,
  REMOTE_URL_SCHEMES,
} from '@/utils/remote-paths';

describe('remote-paths', () => {
  it('parses connection root and nested paths', () => {
    expect(parseRemotePath('ftp://conn-a')).toEqual({
      connectionId: 'conn-a',
      remotePath: '/',
      scheme: 'ftp',
    });
    expect(parseRemotePath('ftp://conn-a/')).toEqual({
      connectionId: 'conn-a',
      remotePath: '/',
      scheme: 'ftp',
    });
    expect(parseRemotePath('ftp://conn-a/pub')).toEqual({
      connectionId: 'conn-a',
      remotePath: '/pub',
      scheme: 'ftp',
    });
    expect(parseRemotePath('ftp://conn-a/pub/docs/')).toEqual({
      connectionId: 'conn-a',
      remotePath: '/pub/docs',
      scheme: 'ftp',
    });
  });

  it('collapses repeated slashes', () => {
    expect(parseRemotePath('ftp://conn-a/pub//docs'))
      .toEqual({
        connectionId: 'conn-a',
        remotePath: '/pub/docs',
        scheme: 'ftp',
      });
  });

  it('rejects dot and dot-dot segments', () => {
    expect(parseRemotePath('ftp://conn-a/pub/./docs')).toBeNull();
    expect(parseRemotePath('ftp://conn-a/pub/../etc')).toBeNull();
  });

  it('rejects scheme root and empty connection id', () => {
    expect(parseRemotePath('ftp://')).toBeNull();
    expect(parseRemotePath('ftp:///')).toBeNull();
    expect(parseRemotePath('ftp:///pub')).toBeNull();
    expect(parseRemotePath('C:/Users')).toBeNull();
  });

  it('takes the authority as the connection id', () => {
    expect(parseRemotePath('ftp://x/conn-a')).toEqual({
      connectionId: 'x',
      remotePath: '/conn-a',
      scheme: 'ftp',
    });
  });

  it('detects the scheme prefix independently of validity', () => {
    expect(isRemotePath('ftp://')).toBe(true);
    expect(isRemotePath('ftp://conn-a/pub/../x')).toBe(true);
    expect(isRemotePath('sftp://conn-a')).toBe(true);
    expect(isRemotePath('shell:MyComputerFolder')).toBe(false);
    expect(isRemotePath('C:/Users')).toBe(false);
  });

  it('builds canonical paths', () => {
    expect(buildRemotePath('conn-a', '')).toBe('ftp://conn-a');
    expect(buildRemotePath('conn-a', '/')).toBe('ftp://conn-a');
    expect(buildRemotePath('conn-a', '/pub/docs/')).toBe('ftp://conn-a/pub/docs');
    expect(buildRemotePath('conn-a', '/pub/docs', 'sftp')).toBe('sftp://conn-a/pub/docs');
    expect(buildRemotePath('', '/pub')).toBeNull();
    expect(buildRemotePath('a/b', '/pub')).toBeNull();
    expect(buildRemotePath('a\\b', '/pub')).toBeNull();
    expect(buildRemoteConnectionPath('conn-a')).toBe('ftp://conn-a');
    expect(buildRemoteConnectionPath('conn-a', 'sftp')).toBe('sftp://conn-a');
    expect(buildRemoteConnectionPath('')).toBeNull();
  });

  it('normalizes remote paths without a connection id', () => {
    expect(normalizeRemotePath('')).toBe('/');
    expect(normalizeRemotePath('/')).toBe('/');
    expect(normalizeRemotePath('pub')).toBe('/pub');
    expect(normalizeRemotePath('/pub/docs/')).toBe('/pub/docs');
    expect(normalizeRemotePath('pub//docs')).toBe('/pub/docs');
    expect(normalizeRemotePath('/中文目录/')).toBe('/中文目录');
    expect(normalizeRemotePath('/pub/../etc')).toBeNull();
    expect(normalizeRemotePath('./x')).toBeNull();
  });

  it('round trips build and parse', () => {
    for (const remote of ['/', '/pub', '/pub/docs', '/中文目录/文件 1.txt']) {
      const built = buildRemotePath('conn-a', remote);
      expect(built).not.toBeNull();
      expect(parseRemotePath(built as string)).toEqual({
        connectionId: 'conn-a',
        remotePath: remote,
        scheme: 'ftp',
      });
    }
  });

  it('keeps unicode and spaces verbatim', () => {
    expect(buildRemotePath('conn-a', '/中文目录/文件 1.txt')).toBe('ftp://conn-a/中文目录/文件 1.txt');
    expect(parseRemotePath('ftp://conn-a/中文目录/文件 1.txt'))
      .toEqual({
        connectionId: 'conn-a',
        remotePath: '/中文目录/文件 1.txt',
        scheme: 'ftp',
      });
  });

  it('walks up to the scheme root', () => {
    expect(getRemoteParentPath('ftp://conn-a/pub/docs')).toBe('ftp://conn-a/pub');
    expect(getRemoteParentPath('ftp://conn-a/pub')).toBe('ftp://conn-a');
    expect(getRemoteParentPath('ftp://conn-a')).toBe(REMOTE_ROOT_PATH);
    expect(getRemoteParentPath('ftp://')).toBeNull();
    expect(getRemoteParentPath('C:/Users')).toBeNull();
  });

  it('keeps the scheme while walking up', () => {
    expect(getRemoteParentPath('sftp://conn-a/pub/docs')).toBe('sftp://conn-a/pub');
    expect(getRemoteParentPath('sftp://conn-a/pub')).toBe('sftp://conn-a');
    expect(getRemoteParentPath('sftp://conn-a')).toBe(REMOTE_ROOT_PATH);
  });

  it('detects connection roots', () => {
    expect(isRemoteConnectionRootPath('ftp://conn-a')).toBe(true);
    expect(isRemoteConnectionRootPath('ftp://conn-a/')).toBe(true);
    expect(isRemoteConnectionRootPath('ftp://')).toBe(false);
    expect(isRemoteConnectionRootPath('ftp://conn-a/pub')).toBe(false);
    expect(isRemoteConnectionRootPath('C:/Users')).toBe(false);
  });

  // FORK-MODIFICATION 2026-11-09 反馈 6：`isRemoteRootPath` 只服务前端的「远程根分流」——
  // 后端 parse_remote_path 要求带连接 id，压根不存在「根」这个概念，因此这条**不参与**上面
  // 声明的跨语言镜像，单独在这里把它自己的语义钉死（重点是尾斜杠与「带 id 就不算根」）。
  it('recognizes only the remote root, never a connection root', () => {
    expect(isRemoteRootPath('ftp://')).toBe(true);
    expect(isRemoteRootPath('ftp:///')).toBe(true);
    expect(isRemoteRootPath('ftp://conn-a')).toBe(false);
    expect(isRemoteRootPath('ftp://conn-a/pub')).toBe(false);
    expect(isRemoteRootPath('shell:MyComputerFolder')).toBe(false);
    expect(isRemoteRootPath('')).toBe(false);
  });

  it('exposes the remote root literal and the allowed schemes', () => {
    expect(REMOTE_ROOT_PATH).toBe('ftp://');
    expect(REMOTE_URL_SCHEMES).toEqual([
      'ftp',
      'ftps',
      'sftp',
      'baidupan',
      'quark',
      'aliyunpan',
      'onedrive',
    ]);
  });

  it('recognizes every allowed scheme and rejects the others', () => {
    for (const scheme of REMOTE_URL_SCHEMES) {
      expect(getRemoteUrlScheme(`${scheme}://conn-a/pub`)).toBe(scheme);
      expect(parseRemotePath(`${scheme}://conn-a/pub`)?.scheme).toBe(scheme);
    }

    expect(getRemoteUrlScheme('gopher://conn-a/pub')).toBeNull();
    expect(getRemoteUrlScheme('C:/Users')).toBeNull();
    expect(normalizeRemoteScheme('SFTP')).toBe('sftp');
    expect(normalizeRemoteScheme('gopher')).toBeNull();
  });

  it('maps connection protocols to url schemes', () => {
    expect(getRemoteProtocolUrlScheme('ftp')).toBe('ftp');
    expect(getRemoteProtocolUrlScheme('ftps_explicit')).toBe('ftps');
    expect(getRemoteProtocolUrlScheme('ftps_implicit')).toBe('ftps');
    expect(getRemoteProtocolUrlScheme('sftp')).toBe('sftp');
    expect(getRemoteProtocolUrlScheme('baidu_pan')).toBe('baidupan');
    expect(getRemoteProtocolUrlScheme('quark_pan')).toBe('quark');
    expect(getRemoteProtocolUrlScheme('aliyun_pan')).toBe('aliyunpan');
    expect(getRemoteProtocolUrlScheme('onedrive_pan')).toBe('onedrive');
    expect(getRemoteProtocolUrlScheme('unknown_protocol')).toBe('ftp');
  });
});
