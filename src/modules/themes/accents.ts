// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION 2026-12-22（批次 116）：主色调（accent color）预设色板。
//
// 「主色调」是**叠在主题之上**的一层 CSS 变量覆盖：
//   - 主题决定基底（明暗 class + 主题自己的主色 + 形状特征层）；
//   - 主色调决定按钮、选中态、高亮、侧栏指示器、标签页这些「外观色」。
// 'theme' = 跟随主题 = 不做任何覆盖，让主题自己的主色说话。
//
// 取值一律是**裸 HSL 三元组**（`H S% L%`）：全仓的写法都是
// `hsl(var(--primary))` 或 `hsl(var(--primary) / 50%)`，
// 自带 alpha 会让这两种写法同时失效。
//
// 每个色相的 lightness 不是拍脑袋填的，是**实算**出来的：
//   - 浅色变体：实底色上写白色前景（`0 0% 100%`）；
//   - 深色变体：实底色上写近黑前景（`30 14% 10%`）——
//     亮橙 / 亮蓝上写白字达不到 4.5:1，近黑才行。
// 全部配对都按 WCAG 相对亮度实算到 >= 4.5:1，
// 断言见 `src/modules/themes/__tests__/accents.test.ts`。

import type { AccentColorId } from '@/types/user-settings';

export type { AccentColorId };

export type AccentVariables = Record<`--${string}`, string>;

export type AccentPalette = {
  light: AccentVariables;
  dark: AccentVariables;
};

/** 全部主色调取值。'theme'（跟随主题）必须排第一，它是设置页里的默认项。 */
export const ACCENT_COLOR_IDS: AccentColorId[] = [
  'theme',
  'orange',
  'blue',
  'green',
  'purple',
  'pink',
  'amber',
];

/**
 * 预置主色调的色板。
 *
 * 浅色变体：实底 L≈42%（翠绿 / 琥珀因白字对比度不足压到 31% / 33.5%），
 * 文字色 L≈30%，淡底 L≈92%，淡胶囊底 L≈90%。
 * 深色变体：实底 L≈58%（湖蓝 59%、紫罗兰 66.5% 起步才够亮），
 * 文字色 L≈72%，淡底 L≈26%，淡胶囊底 L≈24%。
 */
export const ACCENT_PALETTES: Record<Exclude<AccentColorId, 'theme'>, AccentPalette> = {
  // 暖橙 h=18
  orange: {
    light: {
      '--primary': '18 90% 42%',
      '--primary-foreground': '0 0% 100%',
      '--brand': '18 90% 42%',
      '--brand-steel': '18 26% 36%',
      '--brand-foreground': '0 0% 100%',
      '--brand-ink': '18 90% 30%',
      '--ring': '18 90% 48%',
      '--accent': '18 90% 42%',
      '--accent-foreground': '0 0% 100%',
      '--accent-ink': '18 90% 30%',
      '--accent-muted': '18 90% 92%',
      '--tab-indicator': '18 90% 42%',
      '--tab-active-border': '18 90% 70%',
      '--state-active': '18 90% 90%',
    },
    dark: {
      '--primary': '18 90% 58%',
      '--primary-foreground': '30 14% 10%',
      '--brand': '18 90% 58%',
      '--brand-steel': '18 30% 52%',
      '--brand-foreground': '30 14% 10%',
      '--brand-ink': '18 90% 72%',
      '--ring': '18 90% 60%',
      '--accent': '18 90% 58%',
      '--accent-foreground': '30 14% 10%',
      '--accent-ink': '18 90% 72%',
      '--accent-muted': '18 90% 26%',
      '--tab-indicator': '18 90% 62%',
      '--tab-active-border': '18 90% 42%',
      '--state-active': '18 90% 24%',
    },
  },
  // 湖蓝 h=218
  blue: {
    light: {
      '--primary': '218 88% 42%',
      '--primary-foreground': '0 0% 100%',
      '--brand': '218 88% 42%',
      '--brand-steel': '218 26% 36%',
      '--brand-foreground': '0 0% 100%',
      '--brand-ink': '218 88% 30%',
      '--ring': '218 88% 48%',
      '--accent': '218 88% 42%',
      '--accent-foreground': '0 0% 100%',
      '--accent-ink': '218 88% 30%',
      '--accent-muted': '218 88% 92%',
      '--tab-indicator': '218 88% 42%',
      '--tab-active-border': '218 88% 70%',
      '--state-active': '218 88% 90%',
    },
    dark: {
      '--primary': '218 88% 59%',
      '--primary-foreground': '30 14% 10%',
      '--brand': '218 88% 59%',
      '--brand-steel': '218 30% 52%',
      '--brand-foreground': '30 14% 10%',
      '--brand-ink': '218 88% 72%',
      '--ring': '218 88% 60%',
      '--accent': '218 88% 59%',
      '--accent-foreground': '30 14% 10%',
      '--accent-ink': '218 88% 72%',
      '--accent-muted': '218 88% 26%',
      '--tab-indicator': '218 88% 62%',
      '--tab-active-border': '218 88% 42%',
      '--state-active': '218 88% 24%',
    },
  },
  // 翠绿 h=152（浅色变体的实底压到 31%，白字才够 4.5:1）
  green: {
    light: {
      '--primary': '152 70% 31%',
      '--primary-foreground': '0 0% 100%',
      '--brand': '152 70% 31%',
      '--brand-steel': '152 26% 36%',
      '--brand-foreground': '0 0% 100%',
      '--brand-ink': '152 70% 28.5%',
      '--ring': '152 70% 48%',
      '--accent': '152 70% 31%',
      '--accent-foreground': '0 0% 100%',
      '--accent-ink': '152 70% 28.5%',
      '--accent-muted': '152 70% 92%',
      '--tab-indicator': '152 70% 42%',
      '--tab-active-border': '152 70% 70%',
      '--state-active': '152 70% 90%',
    },
    dark: {
      '--primary': '152 70% 58%',
      '--primary-foreground': '30 14% 10%',
      '--brand': '152 70% 58%',
      '--brand-steel': '152 30% 52%',
      '--brand-foreground': '30 14% 10%',
      '--brand-ink': '152 70% 72%',
      '--ring': '152 70% 60%',
      '--accent': '152 70% 58%',
      '--accent-foreground': '30 14% 10%',
      '--accent-ink': '152 70% 72%',
      '--accent-muted': '152 70% 26%',
      '--tab-indicator': '152 70% 62%',
      '--tab-active-border': '152 70% 42%',
      '--state-active': '152 70% 24%',
    },
  },
  // 紫罗兰 h=262
  purple: {
    light: {
      '--primary': '262 78% 42%',
      '--primary-foreground': '0 0% 100%',
      '--brand': '262 78% 42%',
      '--brand-steel': '262 26% 36%',
      '--brand-foreground': '0 0% 100%',
      '--brand-ink': '262 78% 30%',
      '--ring': '262 78% 48%',
      '--accent': '262 78% 42%',
      '--accent-foreground': '0 0% 100%',
      '--accent-ink': '262 78% 30%',
      '--accent-muted': '262 78% 92%',
      '--tab-indicator': '262 78% 42%',
      '--tab-active-border': '262 78% 70%',
      '--state-active': '262 78% 90%',
    },
    dark: {
      '--primary': '262 78% 66.5%',
      '--primary-foreground': '30 14% 10%',
      '--brand': '262 78% 66.5%',
      '--brand-steel': '262 30% 52%',
      '--brand-foreground': '30 14% 10%',
      '--brand-ink': '262 78% 72%',
      '--ring': '262 78% 60%',
      '--accent': '262 78% 66.5%',
      '--accent-foreground': '30 14% 10%',
      '--accent-ink': '262 78% 72%',
      '--accent-muted': '262 78% 26%',
      '--tab-indicator': '262 78% 62%',
      '--tab-active-border': '262 78% 42%',
      '--state-active': '262 78% 24%',
    },
  },
  // 樱粉 h=332
  pink: {
    light: {
      '--primary': '332 82% 42%',
      '--primary-foreground': '0 0% 100%',
      '--brand': '332 82% 42%',
      '--brand-steel': '332 26% 36%',
      '--brand-foreground': '0 0% 100%',
      '--brand-ink': '332 82% 30%',
      '--ring': '332 82% 48%',
      '--accent': '332 82% 42%',
      '--accent-foreground': '0 0% 100%',
      '--accent-ink': '332 82% 30%',
      '--accent-muted': '332 82% 92%',
      '--tab-indicator': '332 82% 42%',
      '--tab-active-border': '332 82% 70%',
      '--state-active': '332 82% 90%',
    },
    dark: {
      '--primary': '332 82% 58%',
      '--primary-foreground': '30 14% 10%',
      '--brand': '332 82% 58%',
      '--brand-steel': '332 30% 52%',
      '--brand-foreground': '30 14% 10%',
      '--brand-ink': '332 82% 72%',
      '--ring': '332 82% 60%',
      '--accent': '332 82% 58%',
      '--accent-foreground': '30 14% 10%',
      '--accent-ink': '332 82% 72%',
      '--accent-muted': '332 82% 26%',
      '--tab-indicator': '332 82% 62%',
      '--tab-active-border': '332 82% 42%',
      '--state-active': '332 82% 24%',
    },
  },
  // 琥珀 h=38（浅色变体的实底压到 33.5%，白字才够 4.5:1）
  amber: {
    light: {
      '--primary': '38 92% 33.5%',
      '--primary-foreground': '0 0% 100%',
      '--brand': '38 92% 33.5%',
      '--brand-steel': '38 26% 36%',
      '--brand-foreground': '0 0% 100%',
      '--brand-ink': '38 92% 30%',
      '--ring': '38 92% 48%',
      '--accent': '38 92% 33.5%',
      '--accent-foreground': '0 0% 100%',
      '--accent-ink': '38 92% 30%',
      '--accent-muted': '38 92% 92%',
      '--tab-indicator': '38 92% 42%',
      '--tab-active-border': '38 92% 70%',
      '--state-active': '38 92% 90%',
    },
    dark: {
      '--primary': '38 92% 58%',
      '--primary-foreground': '30 14% 10%',
      '--brand': '38 92% 58%',
      '--brand-steel': '38 30% 52%',
      '--brand-foreground': '30 14% 10%',
      '--brand-ink': '38 92% 72%',
      '--ring': '38 92% 60%',
      '--accent': '38 92% 58%',
      '--accent-foreground': '30 14% 10%',
      '--accent-ink': '38 92% 72%',
      '--accent-muted': '38 92% 26%',
      '--tab-indicator': '38 92% 62%',
      '--tab-active-border': '38 92% 42%',
      '--state-active': '38 92% 24%',
    },
  },
};

/** 是不是一个已知的主色调取值。 */
export function isAccentColorId(value: string): value is AccentColorId {
  return (ACCENT_COLOR_IDS as string[]).includes(value);
}

/**
 * 取主色调对应的 CSS 变量。
 *
 * 返回 `null` 表示「不覆盖」：'theme'（跟随主题）或非法取值都走这条。
 * 运行时拿到 null 就不写任何 accent 变量，
 * 主题自己的主色（以及上一轮被清掉的 accent 变量）说了算。
 */
export function resolveAccentVariables(accentId: string, isDark: boolean): AccentVariables | null {
  if (!isAccentColorId(accentId) || accentId === 'theme') {
    return null;
  }

  const palette = ACCENT_PALETTES[accentId];

  return isDark ? palette.dark : palette.light;
}
