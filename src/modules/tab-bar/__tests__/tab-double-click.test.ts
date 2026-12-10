// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

/**
 * 导航器标签页「双击关闭」的静态守卫（2026-12-09）。
 *
 * 这条链路跨三个文件：tab.vue 收双击并 emit，tab-bar.vue 把 emit 的参数
 * 转发给 store，workspaces.ts 在「最后一个标签页」时改走 navigateToHomePage
 * 分支退回位置页。任何一环被改坏，界面上的表现都是「双击没反应」或
 * 「双击最后一个标签页停在原地」，而模板上的事件绑定很难被单元测试覆盖
 * —— 所以这里用静态守卫把三段接线钉住。
 */
import { describe, expect, it } from 'vitest';
import fs from 'node:fs';
import path from 'node:path';

function findRepoRoot(): string {
  let dir = process.cwd();

  for (let i = 0; i < 10; i += 1) {
    if (fs.existsSync(path.join(dir, 'src', 'modules', 'tab-bar', 'tab', 'tab.vue'))) {
      return dir;
    }

    const parent = path.dirname(dir);

    if (parent === dir) break;
    dir = parent;
  }

  throw new Error('找不到仓库根（cwd=' + process.cwd() + '）');
}

const repoRoot = findRepoRoot();

function readSource(relativePath: string): string {
  return fs.readFileSync(path.join(repoRoot, relativePath), 'utf8');
}

describe('navigator tab double-click close', () => {
  it('标签页绑定双击并带标记发出 close-tab', () => {
    const tabSource = readSource('src/modules/tab-bar/tab/tab.vue');

    expect(tabSource).toMatch(/@dblclick="handleTabDoubleClick"/);
    expect(tabSource).toMatch(
      /emit\('close-tab', props\.tabGroup, \{ navigateHomeIfLast: true \}\)/,
    );
  });

  it('双击关闭按钮不重复触发关闭', () => {
    const tabSource = readSource('src/modules/tab-bar/tab/tab.vue');

    // 关闭按钮自己的 click 已经关过一次标签页，双击按钮不能再关一次
    // （否则「最后一个标签页」会被二次关闭，直接跳走）。
    expect(tabSource).toMatch(/closest\('\.tab__close-button'\)/);
  });

  it('标签条把 close-tab 的选项透传给 store', () => {
    const tabBarSource = readSource('src/modules/tab-bar/tab-bar.vue');

    expect(tabBarSource).toMatch(
      /@close-tab="\(group, options\) => closeTabGroup\(group, options\)"/,
    );
  });

  it('最后一个标签页被双击时退回位置页', () => {
    const storeSource = readSource('src/stores/storage/workspaces.ts');

    expect(storeSource).toMatch(
      /options\?\.navigateHomeIfLast \? 'navigateToHomePage' : undefined/,
    );
    expect(storeSource).toMatch(/router\.push\(\{ name: 'home' \}\)/);
  });
});
