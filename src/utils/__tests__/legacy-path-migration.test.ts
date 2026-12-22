// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION 2026-12-22（批次 110）：旧路径协议 → 新路径协议的读时迁移。
//
// 这个模块会**改写用户的持久化数据**（工作区、收藏、历史、设置、扩展数据），
// 所以它的每一条规则都必须被单测钉住：迁对了老数据还能打开，
// 迁错了就是「用户存的东西全变成打不开的路径」。

import { describe, expect, it } from 'vitest';
import {
  isLegacyVirtualPath,
  migrateLegacyPathString,
  migrateLegacyPathsDeep,
  migrateLegacyPathsDeepWithReport,
} from '@/utils/legacy-path-migration';

describe('legacy-path-migration — 是不是旧协议', () => {
  it('认得旧协议的三个前缀', () => {
    expect(isLegacyVirtualPath('sfm://locations')).toBe(true);
    expect(isLegacyVirtualPath('sfm://remote')).toBe(true);
    expect(isLegacyVirtualPath('sfm://remote/conn-a/pub')).toBe(true);
    expect(isLegacyVirtualPath('sfm://archive/C:/a.zip::docs')).toBe(true);
  });

  it('新协议与普通本机路径都不是旧协议', () => {
    expect(isLegacyVirtualPath('ftp://conn-a/pub')).toBe(false);
    expect(isLegacyVirtualPath('shell:MyComputerFolder')).toBe(false);
    expect(isLegacyVirtualPath('C:/Users/demo/a.zip/docs')).toBe(false);
    expect(isLegacyVirtualPath('')).toBe(false);
  });
});

describe('legacy-path-migration — 单条路径迁移', () => {
  it('位置 / 此电脑换成 shell 虚拟路径', () => {
    expect(migrateLegacyPathString('sfm://locations')).toBe('shell:MyComputerFolder');
  });

  it('远程空间根换成远程根字面量', () => {
    expect(migrateLegacyPathString('sfm://remote')).toBe('ftp://');
    expect(migrateLegacyPathString('sfm://remote/')).toBe('ftp://');
  });

  it('远程连接与远程内部路径换成标准协议 URL', () => {
    expect(migrateLegacyPathString('sfm://remote/conn-a')).toBe('ftp://conn-a');
    expect(migrateLegacyPathString('sfm://remote/conn-a/pub/docs')).toBe('ftp://conn-a/pub/docs');
  });

  it('scheme 跟着连接协议走（查得到连接表时不是 ftp 兜底）', () => {
    const options = {
      schemeForConnectionId: (connectionId: string) => (connectionId === 'conn-sftp' ? 'sftp' : null),
    };

    expect(migrateLegacyPathString('sfm://remote/conn-sftp/pub', options)).toBe('sftp://conn-sftp/pub');
    // 查不到的连接 id 兜底 ftp。
    expect(migrateLegacyPathString('sfm://remote/conn-other/pub', options)).toBe('ftp://conn-other/pub');
  });

  it('连接表给出非法 scheme 时兜底 ftp，不产出乱七八糟的前缀', () => {
    const options = {
      schemeForConnectionId: () => 'gopher' as never,
    };

    expect(migrateLegacyPathString('sfm://remote/conn-a/pub', options)).toBe('ftp://conn-a/pub');
  });

  it('归档内部路径去掉分隔符，归档根保留尾斜杠', () => {
    expect(migrateLegacyPathString('sfm://archive/C:/Users/demo/a.zip::docs/readme'))
      .toBe('C:/Users/demo/a.zip/docs/readme');
    expect(migrateLegacyPathString('sfm://archive/C:/Users/demo/a.zip::'))
      .toBe('C:/Users/demo/a.zip/');
  });

  it('UNC 归档同样成立', () => {
    expect(migrateLegacyPathString('sfm://archive///server/share/a.zip::docs'))
      .toBe('//server/share/a.zip/docs');
  });

  it('旧协议里的父级段一律放弃迁移，原样返回', () => {
    expect(migrateLegacyPathString('sfm://remote/conn-a/../etc')).toBe('sfm://remote/conn-a/../etc');
    expect(migrateLegacyPathString('sfm://archive/C:/a.zip::../x')).toBe('sfm://archive/C:/a.zip::../x');
  });

  it('不是旧协议的字符串一字不动', () => {
    expect(migrateLegacyPathString('C:\\Users\\demo')).toBe('C:\\Users\\demo');
    expect(migrateLegacyPathString('ftp://conn-a/pub')).toBe('ftp://conn-a/pub');
    expect(migrateLegacyPathString('shell:MyComputerFolder')).toBe('shell:MyComputerFolder');
  });
});

describe('legacy-path-migration — 深度迁移', () => {
  it('嵌套的值、数组元素与对象键都迁', () => {
    const report = migrateLegacyPathsDeepWithReport({
      tabs: ['sfm://remote/conn-a/pub', 'C:/Users/demo'],
      nested: { path: 'sfm://locations' },
      folderSettings: {
        'sfm://remote/conn-a/pub': { showHidden: true },
      },
    });

    expect(report.changed).toBe(true);
    expect(report.value.tabs).toEqual(['ftp://conn-a/pub', 'C:/Users/demo']);
    expect(report.value.nested.path).toBe('shell:MyComputerFolder');
    // 键也要迁：`folderSettings` 这类「以路径为键」的表。
    expect(report.value.folderSettings).toEqual({ 'ftp://conn-a/pub': { showHidden: true } });
  });

  it('没有旧协议时不改写，也如实报告「没改」', () => {
    const report = migrateLegacyPathsDeepWithReport({
      tabs: ['C:/Users/demo'],
      nested: { path: 'ftp://conn-a/pub' },
    });

    expect(report.changed).toBe(false);
    expect(report.value).toEqual({
      tabs: ['C:/Users/demo'],
      nested: { path: 'ftp://conn-a/pub' },
    });
  });

  it('薄封装与带报告版本给的是同一份结果', () => {
    const source = { path: 'sfm://remote/conn-a/pub' };

    expect(migrateLegacyPathsDeep(source)).toEqual(migrateLegacyPathsDeepWithReport(source).value);
  });
});
