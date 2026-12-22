// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  AFM_WARM_LIGHT_VARIABLES, AFM_WARM_DARK_VARIABLES, AFM_VIVID_LIGHT_VARIABLES, AFM_COOL_LIGHT_VARIABLES, AFM_SOFT_LIGHT_VARIABLES,
} from './afm-themes.generated';

// FORK-MODIFICATION 2026-10-29（AFM UI 重设计）：品牌重设计主题。
//
// 设计稿来源：`.superpowers/sdd/design-demos/` 下的 D1 / D2 / D3（真实产品骨架上的三种皮肤），
// 方向确认见同目录 `direction-approved.md`（第 6 节记录了用户逐字选择原话）。
//
// FORK-MODIFICATION 2026-12-22：新增第 5 套「柔光通透」（`afm-soft-light`），
// 方向稿见 `docs/design/2026-12-22-theme-mockups/dir-a.png`
// （浅色玻璃侧栏 + 淡主色胶囊 + 柔和阴影 + 较大圆角 + 暖橙主色）。
//
// 约束（改这个文件前务必先读下面几条说明）：
//
// 1. 所有颜色 token 必须是裸 HSL 三元组（`240 30% 99%`），**不能自带 alpha**。
//    全仓有大量 `hsl(var(--token) / N%)` 的「二次加 alpha」写法。
//    唯一例外是 `--popover` 与 `--input`。
//
// 2. 只写颜色 token 与形状 token。带 FORK-MODIFICATION 注释的**尺寸类变量一律不动**
//    （`--nav-sidebar-width: 42px` 是用户明确要求保留的硬约束；
//      `--navigator-list-view-entry-height: 42px` 是运行时注入判据）。
//
// 3. 深色变体必须覆盖 `.dark` 块里**全部**颜色 token。
//
// 4. 落地方式是「基础明暗 class + CSS 变量覆盖」，与扩展主题走同一条通道：
//    `use-theme.ts` 切 `documentElement.classList` 的 `dark`，再把 variables 写成内联样式。
//
// 5. **可读性是硬门槛**：正文与小字对比度必须 ≥ 4.5:1。
//    设计稿初版的三个值没过线（暖纸浅色的三级文字、跃动活力版的珊瑚红与柠檬黄），
//    已由 `.superpowers/sdd/afm-palette-solve.cjs` 求解出等色相的合规色再落进下面的 token。
//    柔光通透的取值由 `.superpowers/sdd/afm-soft-light-solve.cjs` 批量求解，
//    9 组正文配对最低 5.25:1，工具栏按钮与 15 个族色最低 5.05:1。
//
// 2026-10-30 主题精简之后，这几套是内置主题里唯一「带 CSS 变量覆盖」的一组，
// id 前缀 `afm-`，与经典主题（暗色 / 跟随系统）并存，可在设置里切换。

export type AfmThemeId
  = | 'afm-warm-light'
    | 'afm-warm-dark'
    | 'afm-vivid-light'
    | 'afm-cool-light'
    | 'afm-soft-light';

export type AfmThemeDefinition = {
  id: AfmThemeId;
  /** 决定 `documentElement` 是否带上 `dark` class（即 `.dark` 里的基础 token）。 */
  baseTheme: 'light' | 'dark';
  /**
   * 写入 `<html data-afm-theme="...">` 的值。
   * 少量「token 表达不了的形状特征」（衬线小标题、彩色左边条、彩色图标块）
   * 靠这个属性在全局样式表 `src/styles/afm-themes.css` 里做作用域覆盖。
   */
  cssThemeId: string;
  /** 覆盖用的 CSS 变量集合。 */
  variables: Record<`--${string}`, string>;
};

export const AFM_THEME_IDS: AfmThemeId[] = [
  'afm-warm-light',
  'afm-warm-dark',
  'afm-vivid-light',
  'afm-cool-light',
  'afm-soft-light',
];

const AFM_THEME_ID_SET = new Set<string>(AFM_THEME_IDS);

export function isAfmThemeId(theme: string): theme is AfmThemeId {
  return AFM_THEME_ID_SET.has(theme);
}

export const AFM_THEMES: AfmThemeDefinition[] = [
  {
    id: 'afm-warm-light',
    baseTheme: 'light',
    cssThemeId: 'afm-warm-light',
    variables: AFM_WARM_LIGHT_VARIABLES,
  },
  {
    id: 'afm-warm-dark',
    baseTheme: 'dark',
    cssThemeId: 'afm-warm-dark',
    variables: AFM_WARM_DARK_VARIABLES,
  },
  {
    id: 'afm-vivid-light',
    baseTheme: 'light',
    cssThemeId: 'afm-vivid-light',
    variables: AFM_VIVID_LIGHT_VARIABLES,
  },
  {
    id: 'afm-cool-light',
    baseTheme: 'light',
    cssThemeId: 'afm-cool-light',
    variables: AFM_COOL_LIGHT_VARIABLES,
  },
  {
    id: 'afm-soft-light',
    baseTheme: 'light',
    cssThemeId: 'afm-soft-light',
    variables: AFM_SOFT_LIGHT_VARIABLES,
  },
];

export function getAfmTheme(themeId: string): AfmThemeDefinition | undefined {
  return AFM_THEMES.find(theme => theme.id === themeId);
}
