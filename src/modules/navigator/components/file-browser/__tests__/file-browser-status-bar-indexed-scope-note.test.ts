// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION: 批次 70（W-18）—— 云盘作用域的「范围声明」必须真的出现在界面上。
//
// 批次 69 用户拍板：云盘目录递归检索走**云盘索引**，UI 必须标注
// 「仅覆盖已建索引范围」。后端这条（批次 59）早就落地了，但界面上一句提示都没有 ——
// 用户在云盘目录里看到「搜到 12 条」，会以为那就是该目录的全部内容，
// 而索引只覆盖**已勾选连接**的已建索引范围（百度侧还封顶 20,000 条）。
//
// 这组测试是**界面级**的：挂载状态栏组件本身，断言那条声明节点确实渲染 ——
// 不是去 grep 源码里有没有那个字符串。

import { describe, expect, it, vi } from 'vitest';
import { mount } from '@vue/test-utils';
import FileBrowserStatusBar from '../file-browser-status-bar.vue';

// 部分 mock：只换掉 useI18n，保留 createI18n —— 状态栏的依赖链里
// 有人（stores/storage/user-settings）会 import createI18n，整模块替换会直接炸。
vi.mock('vue-i18n', async (importOriginal) => {
  const actual = await importOriginal<typeof import('vue-i18n')>();
  return {
    ...actual,
    useI18n: () => ({
      t: (key: string) => key,
    }),
  };
});

vi.mock('@/stores/runtime/dir-sizes', () => ({
  useDirSizesStore: () => ({
    getSize: () => null,
  }),
}));

vi.mock('@/stores/runtime/mcp', () => ({
  useMcpStore: () => ({
    isEnabled: false,
    status: { activeClients: 0 },
    refresh: vi.fn(),
  }),
}));

vi.mock('../composables/use-file-browser-context', () => ({
  useFileBrowserContext: () => ({
    contextMenu: { value: null },
    openNewItemDialog: vi.fn(),
    onContextMenuAction: vi.fn(),
    createLinksForEntries: vi.fn(),
    currentPath: { value: '' },
  }),
}));

const BACKEND_ERROR = '云盘目录递归检索失败（sfm://remote/conn-a/docs）：该连接当前没有勾选「加入全局检索」，索引层不可见。请先在设置的云盘连接里勾选它。';

const STUBS = {
  Button: true,
  Tooltip: true,
  TooltipTrigger: true,
  TooltipContent: true,
  Input: true,
  ScrollArea: true,
  Popover: true,
  PopoverAnchor: true,
  PopoverContent: true,
  DropdownMenu: true,
  DropdownMenuContent: true,
  DropdownMenuItem: true,
  DropdownMenuLabel: true,
  DropdownMenuSeparator: true,
  DropdownMenuTrigger: true,
  FileBrowserActionsMenu: true,
  FileBrowserExtensionMenuItems: true,
};

function mountStatusBar(options: {
  recursiveSearchIndexedScope?: boolean;
  recursiveSearchError?: string | null;
  hiddenByUser?: boolean;
} = {}) {
  return mount(FileBrowserStatusBar, {
    props: {
      dirContents: null,
      filteredCount: 0,
      ...options,
    },
    global: {
      stubs: STUBS,
      // 默认插槽要渲染出来，否则提示节点（挂在 TooltipTrigger 的插槽里）根本不会出现。
      renderStubDefaultSlot: true,
    },
  });
}

const SCOPE_SELECTOR = '[data-file-browser-recursive-search-indexed-scope]';

describe('file-browser-status-bar · 批次 70（W-18）云盘索引范围声明', () => {
  it('声明为真时状态栏出现范围声明节点，并带着文案键', () => {
    const wrapper = mountStatusBar({ recursiveSearchIndexedScope: true });
    const notice = wrapper.find(SCOPE_SELECTOR);

    expect(notice.exists()).toBe(true);
    expect(notice.text()).toContain('fileBrowser.recursiveSearchIndexedScopeNote');
  });

  it('声明为假时不出现任何范围声明节点', () => {
    const wrapper = mountStatusBar({ recursiveSearchIndexedScope: false });

    expect(wrapper.find(SCOPE_SELECTOR).exists()).toBe(false);
  });

  it('不传该 prop 时同样不出现（默认值为 false）', () => {
    const wrapper = mountStatusBar();

    expect(wrapper.find(SCOPE_SELECTOR).exists()).toBe(false);
  });

  it('后端报错时不出��范围声明：失败原因优先，两条提示不并列', () => {
    const wrapper = mountStatusBar({
      recursiveSearchIndexedScope: true,
      recursiveSearchError: BACKEND_ERROR,
    });

    expect(wrapper.find(SCOPE_SELECTOR).exists()).toBe(false);
    expect(wrapper.find('[data-file-browser-recursive-search-error]').exists()).toBe(true);
  });

  it('用户隐藏状态栏时，范围声明仍要露面：结果只覆盖部分范围必须看得见', () => {
    const wrapper = mountStatusBar({
      recursiveSearchIndexedScope: true,
      hiddenByUser: true,
    });

    // 与批次 67 的「隐藏只对无事发生生效」同一条规则：
    // 报错要露面，范围声明同样要露面。
    expect(wrapper.find('.file-browser-status-bar').exists()).toBe(true);
    expect(wrapper.find(SCOPE_SELECTOR).exists()).toBe(true);
  });
});
