// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import dayjs from 'dayjs';
import dayjsCustomParseFormat from 'dayjs/plugin/customParseFormat';
import dayjsDuration from 'dayjs/plugin/duration';

import 'dayjs/locale/en';
import 'dayjs/locale/ru';
import 'dayjs/locale/es';
import 'dayjs/locale/de';
import 'dayjs/locale/fr';
import 'dayjs/locale/he';
import 'dayjs/locale/hy-am';
import 'dayjs/locale/it';
import 'dayjs/locale/pt';
import 'dayjs/locale/tr';
import 'dayjs/locale/ja';
import 'dayjs/locale/fa';
import 'dayjs/locale/hi';
import 'dayjs/locale/ur';
import 'dayjs/locale/zh-cn';
import 'dayjs/locale/vi';
import 'dayjs/locale/sl';

import { dayjsLocaleMapping, intlLocaleMapping, type AppLocale } from '@/localization/data';
import type { DateTime } from '@/types/user-settings';

dayjs.extend(dayjsCustomParseFormat);
dayjs.extend(dayjsDuration);

const dateTimeFormatters = new Map<string, Intl.DateTimeFormat>();

export function formatDateTime(date: Date, format: string, locale: AppLocale = 'en'): string {
  if (!date) {
    return '';
  }

  try {
    const dayjsLocale = dayjsLocaleMapping[locale] || 'en';
    return dayjs(date).locale(dayjsLocale).format(format);
  }
  catch {
    return '';
  }
}

function toIntlLocale(appLocale: string): string {
  return intlLocaleMapping[appLocale as AppLocale] ?? appLocale;
}

/**
 * 取语言标签的「基础语言」部分：`zh-CN` → `zh`，`en-GB` → `en`。
 */
function baseLanguage(tag: string): string {
  return tag.split('-')[0]?.toLowerCase() ?? '';
}

/**
 * 解析用于日期格式化的 Intl 语言区域标签。
 *
 * FORK-MODIFICATION 2026-12-12（用户报障：非中文界面下，文件列表的
 * 「修改时间 / 创建时间」两列显示的是中文月日）：
 *
 * 「自动检测区域格式」承诺的是**区域**（日期先后顺序、12/24 小时制），
 * 不是**语言**。旧实现把 `navigator.language` 原样交给 Intl，而 WebView2
 * 的语言跟着操作系统走（本机 `zh-CN`，真机实测 WebView2 子进程带
 * `--lang=zh-CN`）⇒ 界面切到英文，日期仍然是「2026年12月12日」。
 *
 * 现在：**语言永远跟着界面语言走**，自动检测只负责在「同一门语言」内
 * 借用系统的区域变体（`en-US` / `en-GB` 的先后顺序差别）。
 * 系统语言与界面语言不同族时（界面英文、系统中文）⇒ 直接用界面语言，
 * 英文界面就不会再出现中文月日。
 */
function resolveFormattingLocale(options: DateTime, appLocale: string): string | undefined {
  const uiTag = toIntlLocale(appLocale);

  if (options.autoDetectRegionalFormat) {
    const detected = typeof navigator !== 'undefined' ? navigator.language : undefined;

    if (!detected) {
      return uiTag;
    }

    // 同一门语言 ⇒ 用系统标签（保住区域差异：en-US 与 en-GB 的先后顺序）。
    if (baseLanguage(detected) === baseLanguage(uiTag)) {
      return detected;
    }

    // 不同门语言 ⇒ 只用界面语言：界面是英文就不该出现中文月日。
    return uiTag;
  }

  const code = options.regionalFormat?.code;

  if (code && code.length > 0) {
    return toIntlLocale(code);
  }

  return uiTag;
}

function monthToIntlOption(month: DateTime['month']): Intl.DateTimeFormatOptions['month'] {
  if (month === 'numeric') {
    return '2-digit';
  }

  if (month === 'long') {
    return 'long';
  }

  return 'short';
}

function getDateTimeFormatOptionsKey(options: DateTime): string {
  return [
    options.month,
    options.hour12,
    options.properties.showSeconds,
    options.properties.showMilliseconds,
  ].join('|');
}

function getDateTimeFormatter(
  locale: string | undefined,
  options: Intl.DateTimeFormatOptions,
  key: string,
): Intl.DateTimeFormat {
  const cacheKey = `${locale ?? 'auto'}|${key}`;
  const existingFormatter = dateTimeFormatters.get(cacheKey);

  if (existingFormatter) {
    return existingFormatter;
  }

  const formatter = new Intl.DateTimeFormat(locale, options);
  dateTimeFormatters.set(cacheKey, formatter);
  return formatter;
}

export function isSameLocalCalendarDay(left: Date, right: Date): boolean {
  return (
    left.getFullYear() === right.getFullYear()
    && left.getMonth() === right.getMonth()
    && left.getDate() === right.getDate()
  );
}

export function isPreviousLocalCalendarDay(candidate: Date, reference: Date): boolean {
  const yesterday = new Date(reference);
  yesterday.setDate(yesterday.getDate() - 1);
  return isSameLocalCalendarDay(candidate, yesterday);
}

export function formatTimeOnly(
  date: Date,
  options: DateTime,
  appLocale: string,
): string {
  try {
    const localeTag = resolveFormattingLocale(options, appLocale);

    const formatOptions: Intl.DateTimeFormatOptions & { fractionalSecondDigits?: number } = {
      hour: 'numeric',
      minute: 'numeric',
      hour12: options.hour12,
    };

    if (options.properties.showSeconds || options.properties.showMilliseconds) {
      formatOptions.second = 'numeric';
    }

    if (options.properties.showMilliseconds) {
      formatOptions.fractionalSecondDigits = 3;
    }

    return getDateTimeFormatter(
      localeTag,
      formatOptions,
      `time|${getDateTimeFormatOptionsKey(options)}`,
    ).format(date);
  }
  catch {
    return '';
  }
}

export function formatDateTimeDisplay(
  date: Date,
  options: DateTime,
  appLocale: string,
  includeTimePart = true,
): string {
  try {
    const localeTag = resolveFormattingLocale(options, appLocale);

    if (!includeTimePart) {
      const formatOptions: Intl.DateTimeFormatOptions = {
        year: 'numeric',
        month: monthToIntlOption(options.month),
        day: 'numeric',
      };

      return getDateTimeFormatter(
        localeTag,
        formatOptions,
        `date|${getDateTimeFormatOptionsKey(options)}`,
      ).format(date);
    }

    const formatOptions: Intl.DateTimeFormatOptions & { fractionalSecondDigits?: 1 | 2 | 3 } = {
      year: 'numeric',
      month: monthToIntlOption(options.month),
      day: 'numeric',
      hour: 'numeric',
      minute: 'numeric',
      hour12: options.hour12,
    };

    if (options.properties.showSeconds || options.properties.showMilliseconds) {
      formatOptions.second = 'numeric';
    }

    if (options.properties.showMilliseconds) {
      formatOptions.fractionalSecondDigits = 3;
    }

    return getDateTimeFormatter(
      localeTag,
      formatOptions,
      `date-time|${getDateTimeFormatOptionsKey(options)}`,
    ).format(date);
  }
  catch {
    return '';
  }
}

export function toLocalTime(date: Date, options: DateTime, appLocale: string): string {
  return formatDateTimeDisplay(date, options, appLocale);
}
