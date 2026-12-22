// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION 2026-12-22（批次 116）：主色调（accent color）色板的单测。
//
// 这份用例守三组约束：
//   1. **技术约束** —— 每套变量**恰好**覆盖那 14 个 token，值全是裸 HSL 三元组
//      （不带 alpha：全仓写法是 `hsl(var(--primary))` / `hsl(var(--primary) / 50%)`，
//      自带 alpha 会让两种写法同时失效）。
//   2. **可读性** —— 按钮文字 / 实底色、ink 文字 / 浅底（深底）这 5 组配对
//      按 WCAG 相对亮度**实算**，不靠肉眼。
//   3. **契约** —— 'theme'（跟随主题）与非法取值 = 不覆盖（返回 null）。

import { describe, expect, it } from 'vitest';
import {
  ACCENT_COLOR_IDS,
  ACCENT_PALETTES,
  isAccentColorId,
  resolveAccentVariables,
} from '@/modules/themes/accents';
import type { AccentColorId } from '@/types/user-settings';

/** 主色调必须覆盖的变量集合：不多不少就这 14 个。 */
const REQUIRED_VARIABLES = [
  '--primary',
  '--primary-foreground',
  '--brand',
  '--brand-steel',
  '--brand-foreground',
  '--brand-ink',
  '--ring',
  '--accent',
  '--accent-foreground',
  '--accent-ink',
  '--accent-muted',
  '--tab-indicator',
  '--tab-active-border',
  '--state-active',
] as const;

/** 裸 HSL 三元组：`H S% L%`（hue 可带小数）。 */
const BARE_HSL_PATTERN = /^\d+(?:\.\d+)?\s+\d+(?:\.\d+)?%\s+\d+(?:\.\d+)?%$/;

const MINIMUM_CONTRAST = 4.5;

/** 浅色变体里 ink 文字落的浅底：纯白（L=100 ≥ 92）。 */
const LIGHT_BASE = '0 0% 100%';

/** 深色变体里 ink 文字落的深底：页面底色的代表值（L=12 ≤ 18）。 */
const DARK_BASE = '220 20% 12%';

// ---------------------------------------------------------------------------
// WCAG 相对亮度与对比度
// ---------------------------------------------------------------------------

function parseHslTriplet(value: string): {
  h: number;
  s: number;
  l: number;
} {
  const [hue, saturation, lightness] = value.trim().split(/\s+/);

  return {
    h: Number.parseFloat(hue),
    s: Number.parseFloat(saturation) / 100,
    l: Number.parseFloat(lightness) / 100,
  };
}

/**
 * HSL → RGB。
 *
 * 注意：这里刻意**没有**照抄 `afm-themes.test.ts` 里那份同名函数 ——
 * 那份把第 4、5 个扇区写反了（`(C,0,X)` / `(X,0,C)`），对 hue ≥ 240°
 * 的颜色会算出偏色结果（紫罗兰、樱粉都落在这一段）。
 * 这里按标准定义：扇区 4 = `(X,0,C)`、扇区 5 = `(C,0,X)`。
 */
function hslToRgb(h: number, s: number, l: number): {
  r: number;
  g: number;
  b: number;
} {
  const chroma = (1 - Math.abs(2 * l - 1)) * s;
  const hueSector = (((h % 360) + 360) % 360) / 60;
  const second = chroma * (1 - Math.abs((hueSector % 2) - 1));

  let r = 0;
  let g = 0;
  let b = 0;

  if (hueSector < 1) {
    r = chroma;
    g = second;
  }
  else if (hueSector < 2) {
    r = second;
    g = chroma;
  }
  else if (hueSector < 3) {
    g = chroma;
    b = second;
  }
  else if (hueSector < 4) {
    g = second;
    b = chroma;
  }
  else if (hueSector < 5) {
    r = second;
    b = chroma;
  }
  else {
    r = chroma;
    b = second;
  }

  const offset = l - chroma / 2;

  return {
    r: r + offset,
    g: g + offset,
    b: b + offset,
  };
}

function linearizeChannel(value: number): number {
  return value <= 0.03928
    ? value / 12.92
    : ((value + 0.055) / 1.055) ** 2.4;
}

function relativeLuminance(color: {
  r: number;
  g: number;
  b: number;
}): number {
  return 0.2126 * linearizeChannel(color.r)
    + 0.7152 * linearizeChannel(color.g)
    + 0.0722 * linearizeChannel(color.b);
}

function tokenToRgb(value: string): {
  r: number;
  g: number;
  b: number;
} {
  const { h, s, l } = parseHslTriplet(value);

  return hslToRgb(h, s, l);
}

function contrastRatio(foregroundToken: string, backgroundToken: string): number {
  const foreground = relativeLuminance(tokenToRgb(foregroundToken));
  const background = relativeLuminance(tokenToRgb(backgroundToken));

  const lighter = Math.max(foreground, background);
  const darker = Math.min(foreground, background);

  return (lighter + 0.05) / (darker + 0.05);
}

/** 实底色上的文字：三种「实底 + 前景」组合都必须够 4.5:1。 */
const SOLID_COLOR_PAIRS = [
  {
    label: '主按钮文字 / 主色',
    foreground: '--primary-foreground',
    background: '--primary',
  },
  {
    label: '点缀按钮文字 / 点缀色',
    foreground: '--accent-foreground',
    background: '--accent',
  },
  {
    label: '品牌文字 / 品牌色',
    foreground: '--brand-foreground',
    background: '--brand',
  },
] as const;

/** ink 文字色：浅色变体落在浅底上，深色变体落在深底上。 */
const INK_PAIRS = [
  {
    label: '点缀文字 / 浅底',
    foreground: '--accent-ink',
    background: '--accent-muted',
  },
  {
    label: '品牌文字 / 浅底',
    foreground: '--brand-ink',
    background: '--accent-muted',
  },
] as const;

const ACCENT_IDS = Object.keys(ACCENT_PALETTES) as Exclude<AccentColorId, 'theme'>[];

describe('主色调色板', () => {
  it('提供 6 套预置主色调，每套都有浅色 / 深色两套变量', () => {
    expect(ACCENT_IDS).toHaveLength(6);

    for (const accentId of ACCENT_IDS) {
      const palette = ACCENT_PALETTES[accentId];

      expect(palette.light, `${accentId} 缺浅色变体`).toBeDefined();
      expect(palette.dark, `${accentId} 缺深色变体`).toBeDefined();
    }
  });

  it('每套变量恰好覆盖那 14 个 token', () => {
    for (const accentId of ACCENT_IDS) {
      for (const variant of ['light', 'dark'] as const) {
        const variables = ACCENT_PALETTES[accentId][variant];
        const actual = Object.keys(variables).sort();
        const expected = [...REQUIRED_VARIABLES].sort();

        expect(actual, `${accentId} 的 ${variant} 变体变量集合不对`).toEqual(expected);
      }
    }
  });

  it('所有值都是裸 HSL 三元组，不带 alpha', () => {
    for (const accentId of ACCENT_IDS) {
      for (const variant of ['light', 'dark'] as const) {
        const variables = ACCENT_PALETTES[accentId][variant];

        for (const [token, value] of Object.entries(variables)) {
          expect(
            value,
            `${accentId} 的 ${variant}.${token} 不是裸 HSL 三元组：${value}`,
          ).toMatch(BARE_HSL_PATTERN);

          expect(
            value,
            `${accentId} 的 ${variant}.${token} 带了 alpha：${value}`,
          ).not.toContain('/');
        }
      }
    }
  });

  it('浅色变体：实底色上的文字与浅底上的 ink 都达到 4.5:1', () => {
    for (const accentId of ACCENT_IDS) {
      const variables = ACCENT_PALETTES[accentId].light;

      for (const pair of SOLID_COLOR_PAIRS) {
        const ratio = contrastRatio(variables[pair.foreground], variables[pair.background]);

        expect(
          ratio,
          `${accentId} 浅色：${pair.label} 只有 ${ratio.toFixed(2)}:1`,
        ).toBeGreaterThanOrEqual(MINIMUM_CONTRAST);
      }

      for (const pair of INK_PAIRS) {
        const ratio = contrastRatio(variables[pair.foreground], variables[pair.background]);

        expect(
          ratio,
          `${accentId} 浅色：${pair.label} 只有 ${ratio.toFixed(2)}:1`,
        ).toBeGreaterThanOrEqual(MINIMUM_CONTRAST);
      }

      // ink 文字也要能在纯白底（L=100 ≥ 92）上读。
      for (const token of ['--accent-ink', '--brand-ink'] as const) {
        const ratio = contrastRatio(variables[token], LIGHT_BASE);

        expect(
          ratio,
          `${accentId} 浅色：${token} / 白底只有 ${ratio.toFixed(2)}:1`,
        ).toBeGreaterThanOrEqual(MINIMUM_CONTRAST);
      }
    }
  });

  it('深色变体：实底色上的文字与深底上的 ink 都达到 4.5:1', () => {
    for (const accentId of ACCENT_IDS) {
      const variables = ACCENT_PALETTES[accentId].dark;

      for (const pair of SOLID_COLOR_PAIRS) {
        const ratio = contrastRatio(variables[pair.foreground], variables[pair.background]);

        expect(
          ratio,
          `${accentId} 深色：${pair.label} 只有 ${ratio.toFixed(2)}:1`,
        ).toBeGreaterThanOrEqual(MINIMUM_CONTRAST);
      }

      for (const token of ['--accent-ink', '--brand-ink'] as const) {
        const ratio = contrastRatio(variables[token], DARK_BASE);

        expect(
          ratio,
          `${accentId} 深色：${token} / 深底只有 ${ratio.toFixed(2)}:1`,
        ).toBeGreaterThanOrEqual(MINIMUM_CONTRAST);
      }
    }
  });

  it('主题默认值与非法取值都表示不覆盖', () => {
    expect(resolveAccentVariables('theme', false)).toBeNull();
    expect(resolveAccentVariables('theme', true)).toBeNull();
    expect(resolveAccentVariables('不存在的值', false)).toBeNull();
    expect(resolveAccentVariables('', false)).toBeNull();
  });

  it('已知取值能解析出对应的浅色 / 深色变量', () => {
    expect(resolveAccentVariables('orange', false)).toEqual(ACCENT_PALETTES.orange.light);
    expect(resolveAccentVariables('orange', true)).toEqual(ACCENT_PALETTES.orange.dark);
    expect(resolveAccentVariables('blue', false)).not.toBeNull();
    expect(resolveAccentVariables('green', true)).not.toBeNull();
    expect(resolveAccentVariables('purple', false)).not.toBeNull();
    expect(resolveAccentVariables('pink', true)).not.toBeNull();
    expect(resolveAccentVariables('amber', false)).not.toBeNull();
  });

  it('ACCENT_COLOR_IDS 覆盖 7 个取值，且 isAccentColorId 与之一致', () => {
    expect(ACCENT_COLOR_IDS).toHaveLength(7);
    expect(new Set(ACCENT_COLOR_IDS).size).toBe(7);
    expect(ACCENT_COLOR_IDS[0]).toBe('theme');

    for (const accentId of ACCENT_COLOR_IDS) {
      expect(isAccentColorId(accentId), `${accentId} 应当被认成主色调取值`).toBe(true);
    }

    expect(isAccentColorId('不存在的值')).toBe(false);
    expect(isAccentColorId('')).toBe(false);
    expect(isAccentColorId('Orange')).toBe(false);
  });
});
