// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { afterEach, describe, expect, it } from 'vitest';
import {
  formatDateTimeDisplay,
  formatTimeOnly,
  isPreviousLocalCalendarDay,
  isSameLocalCalendarDay,
} from '@/utils/date-time';
import type { DateTime } from '@/types/user-settings';

function createDateTimeOptions(overrides: Partial<DateTime> = {}): DateTime {
  return {
    month: 'short',
    regionalFormat: {
      code: 'en',
      name: 'English',
    },
    autoDetectRegionalFormat: false,
    hour12: false,
    showRelativeDates: true,
    properties: {
      showSeconds: false,
      showMilliseconds: false,
    },
    ...overrides,
  };
}

const SAMPLE_DATE = new Date(2026, 2, 26, 17, 25, 45, 123);

describe('formatDateTimeDisplay', () => {
  describe('locale resolution', () => {
    it('uses the regional format code mapped to a valid BCP-47 tag', () => {
      const result = formatDateTimeDisplay(
        SAMPLE_DATE,
        createDateTimeOptions({
          regionalFormat: {
            code: 'ch',
            name: '中文 (zhōngwén)',
          },
        }),
        'en',
      );

      expect(result).not.toBe('');
      expect(result).toMatch(/2026/);
    });

    it('produces Chinese-formatted output for the ch locale, not English fallback', () => {
      const chineseResult = formatDateTimeDisplay(
        SAMPLE_DATE,
        createDateTimeOptions({
          regionalFormat: {
            code: 'ch',
            name: '中文',
          },
        }),
        'en',
      );

      const englishResult = formatDateTimeDisplay(
        SAMPLE_DATE,
        createDateTimeOptions({
          regionalFormat: {
            code: 'en',
            name: 'English',
          },
        }),
        'en',
      );

      expect(chineseResult).not.toBe(englishResult);
    });

    it('falls back to appLocale (mapped) when regional format code is empty', () => {
      const result = formatDateTimeDisplay(
        SAMPLE_DATE,
        createDateTimeOptions({
          regionalFormat: {
            code: '',
            name: '',
          },
        }),
        'ja',
      );

      expect(result).not.toBe('');
      expect(result).toMatch(/2026/);
    });

    it('uses navigator.language when autoDetectRegionalFormat is true', () => {
      const result = formatDateTimeDisplay(
        SAMPLE_DATE,
        createDateTimeOptions({ autoDetectRegionalFormat: true }),
        'en',
      );

      expect(result).not.toBe('');
      expect(result).toMatch(/2026/);
    });

    it('returns empty string for an entirely invalid date', () => {
      const result = formatDateTimeDisplay(
        new Date(NaN),
        createDateTimeOptions(),
        'en',
      );

      expect(result).toBe('');
    });
  });

  describe('month format options', () => {
    it('renders numeric month as 2-digit', () => {
      const result = formatDateTimeDisplay(
        SAMPLE_DATE,
        createDateTimeOptions({ month: 'numeric' }),
        'en',
        false,
      );

      expect(result).toMatch(/03|3/);
    });

    it('renders short month name', () => {
      const result = formatDateTimeDisplay(
        SAMPLE_DATE,
        createDateTimeOptions({ month: 'short' }),
        'en',
        false,
      );

      expect(result).toMatch(/Mar/);
    });

    it('renders long month name', () => {
      const result = formatDateTimeDisplay(
        SAMPLE_DATE,
        createDateTimeOptions({ month: 'long' }),
        'en',
        false,
      );

      expect(result).toMatch(/March/);
    });
  });

  describe('time properties', () => {
    it('excludes seconds by default', () => {
      const result = formatDateTimeDisplay(
        SAMPLE_DATE,
        createDateTimeOptions(),
        'en',
      );

      expect(result).not.toMatch(/:45/);
    });

    it('includes seconds when showSeconds is true', () => {
      const result = formatDateTimeDisplay(
        SAMPLE_DATE,
        createDateTimeOptions({
          properties: {
            showSeconds: true,
            showMilliseconds: false,
          },
        }),
        'en',
      );

      expect(result).toMatch(/45/);
    });

    it('includes fractional seconds when showMilliseconds is true', () => {
      const result = formatDateTimeDisplay(
        SAMPLE_DATE,
        createDateTimeOptions({
          properties: {
            showSeconds: true,
            showMilliseconds: true,
          },
        }),
        'en',
      );

      expect(result).toMatch(/123/);
    });

    it('enables seconds automatically when only showMilliseconds is true', () => {
      const result = formatDateTimeDisplay(
        SAMPLE_DATE,
        createDateTimeOptions({
          properties: {
            showSeconds: false,
            showMilliseconds: true,
          },
        }),
        'en',
      );

      expect(result).toMatch(/45/);
      expect(result).toMatch(/123/);
    });
  });

  describe('includeTimePart', () => {
    it('returns date-only when includeTimePart is false', () => {
      const result = formatDateTimeDisplay(
        SAMPLE_DATE,
        createDateTimeOptions(),
        'en',
        false,
      );

      expect(result).toMatch(/2026/);
      expect(result).not.toMatch(/17|5/);
    });

    it('returns date and time when includeTimePart is true', () => {
      const result = formatDateTimeDisplay(
        SAMPLE_DATE,
        createDateTimeOptions(),
        'en',
        true,
      );

      expect(result).toMatch(/2026/);
      expect(result).toMatch(/25/);
    });
  });
});

describe('isSameLocalCalendarDay', () => {
  it('returns true for the same local calendar day', () => {
    const morning = new Date(2026, 3, 5, 8, 0, 0);
    const evening = new Date(2026, 3, 5, 22, 30, 0);
    expect(isSameLocalCalendarDay(morning, evening)).toBe(true);
  });

  it('returns false across local midnights', () => {
    const late = new Date(2026, 3, 5, 23, 59, 0);
    const early = new Date(2026, 3, 6, 0, 1, 0);
    expect(isSameLocalCalendarDay(late, early)).toBe(false);
  });
});

describe('isPreviousLocalCalendarDay', () => {
  it('returns true when candidate is the local calendar day before reference', () => {
    const reference = new Date(2026, 3, 6, 14, 0, 0);
    const candidate = new Date(2026, 3, 5, 23, 30, 0);
    expect(isPreviousLocalCalendarDay(candidate, reference)).toBe(true);
  });

  it('returns false for the same day or two days back', () => {
    const reference = new Date(2026, 3, 6, 8, 0, 0);
    expect(isPreviousLocalCalendarDay(new Date(2026, 3, 6, 1, 0, 0), reference)).toBe(false);
    expect(isPreviousLocalCalendarDay(new Date(2026, 3, 4, 12, 0, 0), reference)).toBe(false);
  });
});

describe('formatTimeOnly', () => {
  it('formats hour and minute using 24-hour preference', () => {
    const result = formatTimeOnly(
      new Date(2026, 2, 26, 17, 5, 0),
      createDateTimeOptions({ hour12: false }),
      'en',
    );

    expect(result).toMatch(/17/);
    expect(result).toMatch(/05|5/);
  });
});

/**
 * FORK-MODIFICATION 2026-12-12（用户报障：非中文界面下，文件列表的
 * 「修改时间 / 创建时间」两列显示的是中文月日）。
 *
 * 根因：WebView2 跟着操作系统语言走（本机 `zh-CN`，真机实测 WebView2
 * 子进程带 `--lang=zh-CN`）⇒ `navigator.language` 是 `zh-CN`，而界面是英文。
 * 「自动检测区域格式」承诺的是**区域**，不是**语言** ⇒ 语言必须跟着界面语言走。
 */
describe('date formatting does not follow the operating system language', () => {
  const originalLanguage = navigator.language;

  afterEach(() => {
    Object.defineProperty(navigator, 'language', {
      value: originalLanguage,
      configurable: true,
    });
  });

  function setNavigatorLanguage(value: string) {
    Object.defineProperty(navigator, 'language', {
      value,
      configurable: true,
    });
  }

  it('does not leak the Chinese month/day into an English interface', () => {
    setNavigatorLanguage('zh-CN');

    const result = formatDateTimeDisplay(
      SAMPLE_DATE,
      createDateTimeOptions({ autoDetectRegionalFormat: true }),
      'en',
    );

    // 判别性断言：修复前这里会是「2026年3月26日 17:25」。
    expect(result).not.toMatch(/[\u4e00-\u9fff]/);
    expect(result).toMatch(/Mar/);
    expect(result).toMatch(/2026/);
  });

  it('keeps the Chinese format when the interface itself is Chinese', () => {
    setNavigatorLanguage('zh-CN');

    const result = formatDateTimeDisplay(
      SAMPLE_DATE,
      createDateTimeOptions({ autoDetectRegionalFormat: true }),
      'ch',
    );

    expect(result).toMatch(/[\u4e00-\u9fff]/);
    expect(result).toMatch(/2026/);
  });

  it('still honours the regional variant inside one language', () => {
    setNavigatorLanguage('en-GB');
    const british = formatDateTimeDisplay(
      SAMPLE_DATE,
      createDateTimeOptions({ autoDetectRegionalFormat: true }),
      'en',
    );

    setNavigatorLanguage('en-US');
    const american = formatDateTimeDisplay(
      SAMPLE_DATE,
      createDateTimeOptions({ autoDetectRegionalFormat: true }),
      'en',
    );

    // 同一门语言内的区域差异（先后顺序）必须保留，否则这个设置就白设了。
    expect(british).not.toBe(american);
  });

  it('falls back to the interface language when no regional format was chosen', () => {
    setNavigatorLanguage('zh-CN');

    const result = formatDateTimeDisplay(
      SAMPLE_DATE,
      createDateTimeOptions({
        autoDetectRegionalFormat: false,
        regionalFormat: {
          code: '',
          name: '',
        },
      }),
      'en',
    );

    expect(result).not.toMatch(/[\u4e00-\u9fff]/);
    expect(result).toMatch(/2026/);
  });
});
