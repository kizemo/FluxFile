// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { AFM_WARM_LIGHT_VARIABLES, AFM_WARM_DARK_VARIABLES, AFM_VIVID_LIGHT_VARIABLES, AFM_COOL_LIGHT_VARIABLES } from './afm-themes.generated';
// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION 2026-10-29（AFM UI 重设计）：三套品牌重设计主题。
//
// 设计稿来源：`.superpowers/sdd/design-demos/` 下的 D1 / D2 / D3（真实产品骨架上的三种皮肤），
// 方向确认见同目录 `direction-approved.md`（第 6 节记录了用户逐字选择原话）。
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
//
// 2026-10-30 主题精简之后，这三套是内置主题里唯一「带 CSS 变量覆盖」的一组，
// id 前缀 `afm-`，与经典主题（暗色 / 跟随系统）并存，可在设置里切换。

export type AfmThemeId
  = | 'afm-warm-light'
    | 'afm-warm-dark'
    | 'afm-vivid-light'
    | 'afm-cool-light';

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
];

const AFM_THEME_ID_SET = new Set<string>(AFM_THEME_IDS);

export function isAfmThemeId(theme: string): theme is AfmThemeId {
  return AFM_THEME_ID_SET.has(theme);
}

/**
 * 衬线字族：暖纸两套用它做小标题，让「编辑式」气质落到字上而不只是落到颜色上。
 * 放在 token 里而不是写死在样式表里，是为了让「换字体」也走同一条变量通道。
 *
 * FORK-MODIFICATION 2026-10-31（暖纸加粗回退非衬线）：
 * 栈里必须出现**本机真正装了的 CJK 衬线家族名**。Windows 上装的是
 * "Noto Serif SC"（可变字重 200-900，自带粗体轴），而 "Noto Serif CJK SC"
 * 这个家族名在本机**不存在**；两者取不到时浏览器会退回通用衬线，
 * 再取不到中文粗体字形就退到无衬线兜底（微软雅黑）——表现就是
 * 「普通字是衬线、加粗变雅黑」。把 "Noto Serif SC" 写进栈里，粗细两档
 * 都由同一家族出，不会再跨到无衬线。
 */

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
];

export function getAfmTheme(themeId: string): AfmThemeDefinition | undefined {
  return AFM_THEMES.find(theme => theme.id === themeId);
}
