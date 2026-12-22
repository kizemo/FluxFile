// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION 2026-12-21（P2-1 轻量布局编辑器）：
// 侧栏区块 / 工具栏按钮显隐的**唯一真相**。id 清单、默认全可见、可见性判定
// 都在这里，供设置页、工具栏、侧栏和单测共用 —— 避免在多处各抄一份清单后漂移。
import type {
  LayoutEditorSettings,
  LayoutSidebarSectionId,
  LayoutToolbarButtonId,
  UserSettingsPath,
} from '@/types/user-settings';

export const LAYOUT_SIDEBAR_SECTION_IDS = [
  'quickAccess',
  'personal',
  'remote',
  'drives',
] as const satisfies readonly LayoutSidebarSectionId[];

export const LAYOUT_TOOLBAR_BUTTON_IDS = [
  'commandPalette',
  'lanShare',
  'statusCenter',
  'globalSearch',
] as const satisfies readonly LayoutToolbarButtonId[];

function createAllVisibleMap<T extends string>(ids: readonly T[]): Record<T, boolean> {
  return Object.fromEntries(ids.map(id => [id, true])) as Record<T, boolean>;
}

/**
 * 默认「全部可见」。
 *
 * 升级装机没有落盘这些键 ⇒ 读侧拿到的就是这份默认值 ⇒ 界面与先前一致；
 * 只有用户显式关掉某一项（存成 false）才会隐藏。
 */
export function createDefaultLayoutEditorSettings(): LayoutEditorSettings {
  return {
    sidebarSections: createAllVisibleMap(LAYOUT_SIDEBAR_SECTION_IDS),
    toolbarButtons: createAllVisibleMap(LAYOUT_TOOLBAR_BUTTON_IDS),
  };
}

/**
 * 侧栏某区块是否可见。
 *
 * 判据是「不严格等于 false」而不是「严格等于 true」：缺省、旧存档缺键、
 * 手改配置写坏成 undefined 的情况下都视为可见 —— 宁可多显示，也不能让
 * 升级用户一开应用就发现侧栏少了好几块。
 */
export function isSidebarSectionVisible(
  settings: LayoutEditorSettings | null | undefined,
  id: LayoutSidebarSectionId,
): boolean {
  return settings?.sidebarSections?.[id] !== false;
}

/** 工具栏某按钮是否可见。默认策略同 {@link isSidebarSectionVisible}。 */
export function isToolbarButtonVisible(
  settings: LayoutEditorSettings | null | undefined,
  id: LayoutToolbarButtonId,
): boolean {
  return settings?.toolbarButtons?.[id] !== false;
}

type LayoutEditorResetEntry = {
  key: UserSettingsPath;
  value: boolean;
};

/** 「Reset all」要写的叶子键：全部恢复成 true。 */
export function getLayoutEditorResetEntries(): LayoutEditorResetEntry[] {
  return [
    ...LAYOUT_SIDEBAR_SECTION_IDS.map(id => ({
      key: `layoutEditor.sidebarSections.${id}` as UserSettingsPath,
      value: true,
    })),
    ...LAYOUT_TOOLBAR_BUTTON_IDS.map(id => ({
      key: `layoutEditor.toolbarButtons.${id}` as UserSettingsPath,
      value: true,
    })),
  ];
}
