// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// 这组测试盯的是「外观 → 主题」选择器。
// FORK-MODIFICATION 2026-10-30：六套 macOS Finder 风格变体已删除，
// 系统自带的「亮色（开发中）」也从可选主题里下架（'light' 只保留在 BuiltinThemeId 类型
// 与 vars.css 的浅色 token 基座里，因为 ResolvedBuiltinThemeId、扩展主题 baseTheme
// 与 afm-warm-light / afm-vivid-light 都依赖它）。
// FORK-MODIFICATION 2026-12-22（批次 116）：AFM 主题加到 5 套
// （暖纸浅 / 暖纸暗 / 跃动活力 / 冷杉 / **柔光通透**），默认主题改成柔光通透，
// 可选主题共 6 个：
//   经典组（无标题）：暗色 / 跟随系统
//   AFM 品牌组：暖纸浅 / 暖纸暗 / 跃动活力 / 冷杉 / 柔光通透
//
// 1. **必须真的渲染出 6 个选项**：注册表里有 id 不等于界面上看得见。组合框的选项来自
//    三段过滤（经典 / AFM 主题 / 扩展主题），任何一段的过滤条件写错，主题就会从界面里
//    消失，而 npm run ts 与单测都不会报错。
// 2. **分组标题必须在**：AFM 主题要单独归组，否则用户要从一长串里自己找。
// 3. **名字键不能拼错**：拼错不会报错，只会渲染出原始 key 字符串。
// 4. **主色调下拉是另一个组合框**（FORK-MODIFICATION 2026-12-22）：它走 `options`
//    而不是 `optionGroups`，所以替身组件要把两条通道都摊平，但**用不同的 class**
//    区分，否则主题选项的计数会被主色调选项污染。
//
// 替身组件一律用 h() 渲染函数，不写 HTML 模板字符串：模板字符串里的标签会让
// 解析器把这个 .ts 文件当成 Vue 模板来读，直接报解析错误。

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';
import type * as VueI18nModule from 'vue-i18n';
import { h, type VNode } from 'vue';
import { mount } from '@vue/test-utils';
import Theme from '@/modules/settings/ui/categories/appearance/theme.vue';

const { userSettingsStoreMock, extensionsStorageStoreMock } = vi.hoisted(() => ({
  userSettingsStoreMock: {
    userSettings: {
      theme: 'afm-warm-light',
      // FORK-MODIFICATION 2026-12-22（批次 116）：主色调的当前值。
      accentColor: 'orange',
    },
    set: vi.fn(async () => {}),
    setThemeTransitionOrigin: vi.fn(),
  },
  extensionsStorageStoreMock: {
    extensionsData: {
      installedExtensions: {},
    },
  },
}));

vi.mock('@/stores/storage/user-settings', () => ({
  useUserSettingsStore: () => userSettingsStoreMock,
}));

vi.mock('@/stores/storage/extensions', () => ({
  useExtensionsStorageStore: () => extensionsStorageStoreMock,
}));

// 替身组件的 setup 参数必须显式标类型：vi.mock 的工厂函数没有上下文类型，
// 不标的话 tsconfig.vitest.json（strict）下就是 implicit any，npm run ts 直接红。
vi.mock('@/modules/settings', () => ({
  SettingsItem: {
    props: ['title', 'description', 'icon'],
    setup(_props: Record<string, unknown>, { slots }: { slots: { default?: () => VNode[] } }) {
      return () => h('section', { class: 'settings-view-item' }, slots.default?.());
    },
  },
}));

// 组合框替身只负责把 options / optionGroups 摊平成可断言的文本节点。
// FORK-MODIFICATION 2026-12-22（批次 116）：主色调那个组合框走的是 `options`（不分组），
// 主题那个走的是 `optionGroups`。两条通道用不同 class 摊平，
// 这样主题选项的计数不会被主色调的 7 个选项污染。
vi.mock('@/components/base', () => ({
  BaseCombobox: {
    // FORK-MODIFICATION 2026-12-22（批次 116）：补 name，
    // 这样 findAllComponents({ name: 'BaseCombobox' }) 能把主题与主色调两个组合框分开。
    name: 'BaseCombobox',
    props: ['modelValue', 'options', 'optionGroups', 'by'],
    setup(props: {
      options?: {
        value: string;
        name: string;
      }[];
      optionGroups?: {
        heading?: string;
        options?: {
          value: string;
          name: string;
        }[];
      }[];
    }) {
      return () => h('div', { class: 'base-combobox' }, [
        ...(props.options ?? []).map(option =>
          h('div', {
            class: 'combobox-plain-option',
            key: option.value,
          }, option.name)),
        ...(props.optionGroups ?? []).map(
          (group, index) => h('div', {
            class: 'combobox-group',
            key: index,
          }, [
            group.heading
              ? h('div', { class: 'combobox-group__heading' }, group.heading)
              : null,
            ...(group.options ?? []).map(option =>
              h('div', {
                class: 'combobox-option',
                key: option.value,
              }, option.name)),
          ]),
        ),
      ]);
    },
  },
}));

vi.mock('vue-i18n', async (importOriginal) => {
  const actual = await importOriginal<typeof VueI18nModule>();

  return {
    ...actual,
    useI18n: () => ({
      t: (key: string) => key,
    }),
  };
});

// FORK-MODIFICATION 2026-10-30：AFM 品牌重设计主题（暖纸浅 / 暖纸暗 / 跃动活力 / 冷杉）。
// FORK-MODIFICATION 2026-12-22（批次 116）：新增第 5 套「柔光通透」。
const AFM_GROUP_HEADING = 'settings.homeBannerEffects.theme.afmThemeThemes';
const AFM_NAME_KEYS = [
  'settings.homeBannerEffects.theme.afmThemes.warmLight',
  'settings.homeBannerEffects.theme.afmThemes.warmDark',
  'settings.homeBannerEffects.theme.afmThemes.vividLight',
  'settings.homeBannerEffects.theme.afmThemes.coolLight',
  'settings.homeBannerEffects.theme.afmThemes.softLight',
];
const CLASSIC_NAME_KEYS = [
  'settings.homeBannerEffects.theme.themeTypeRadio.dark',
];
// FORK-MODIFICATION 2026-12-22（批次 116）：主色调（accent color）预设。
// 顺序必须与 ACCENT_COLOR_IDS 一致，第一项是「跟随主题」。
const ACCENT_NAME_KEYS = [
  'settings.homeBannerEffects.theme.accentColor.options.theme',
  'settings.homeBannerEffects.theme.accentColor.options.orange',
  'settings.homeBannerEffects.theme.accentColor.options.blue',
  'settings.homeBannerEffects.theme.accentColor.options.green',
  'settings.homeBannerEffects.theme.accentColor.options.purple',
  'settings.homeBannerEffects.theme.accentColor.options.pink',
  'settings.homeBannerEffects.theme.accentColor.options.amber',
];
// 已下架 / 已删除的主题：界面上一个都不能再出现。
const REMOVED_NAME_KEYS = [
  'settings.homeBannerEffects.theme.themeTypeRadio.light',
  'settings.homeBannerEffects.theme.macVariantThemes',
  'settings.homeBannerEffects.theme.macVariants.classicLight',
  'settings.homeBannerEffects.theme.macVariants.classicDark',
  'settings.homeBannerEffects.theme.macVariants.modernLight',
  'settings.homeBannerEffects.theme.macVariants.modernDark',
  'settings.homeBannerEffects.theme.macVariants.glassLight',
  'settings.homeBannerEffects.theme.macVariants.glassDark',
];

describe('theme settings', () => {
  beforeEach(() => {
    userSettingsStoreMock.userSettings.theme = 'afm-warm-light';
    userSettingsStoreMock.userSettings.accentColor = 'orange';
    userSettingsStoreMock.set.mockClear();
  });

  it('lists the classic dark theme plus the five AFM themes', () => {
    const wrapper = mount(Theme);
    const options = wrapper.findAll('.combobox-option');

    expect(options, '主题选择器应当有 6 个选项').toHaveLength(6);
  });

  it('groups the AFM themes under their own heading', () => {
    const wrapper = mount(Theme);
    const headings = wrapper.findAll('.combobox-group__heading');

    expect(headings, '经典主题没有标题，AFM 主题有一个分组标题').toHaveLength(1);
    expect(headings[0].text()).toBe(AFM_GROUP_HEADING);
  });

  it('names every classic theme and every AFM theme', () => {
    const wrapper = mount(Theme);
    const names = wrapper.findAll('.combobox-option').map(option => option.text());

    for (const key of CLASSIC_NAME_KEYS) {
      expect(names, `经典主题应当包含 ${key}`).toContain(key);
    }

    for (const key of AFM_NAME_KEYS) {
      expect(names, `AFM 主题应当包含 ${key}`).toContain(key);
    }
  });

  it('no longer offers the removed light option or the macOS variants', () => {
    const wrapper = mount(Theme);
    const names = wrapper.findAll('.combobox-option').map(option => option.text());
    const headings = wrapper.findAll('.combobox-group__heading').map(node => node.text());

    for (const key of REMOVED_NAME_KEYS) {
      expect(names, `已下架的主题不应再出现：${key}`).not.toContain(key);
      expect(headings, `已删除的分组标题不应再出现：${key}`).not.toContain(key);
    }
  });

  it('keeps the AFM themes in their own group', () => {
    const wrapper = mount(Theme);
    const groups = wrapper.findAll('.combobox-group');

    expect(groups).toHaveLength(2);
    expect(groups[0].findAll('.combobox-option')).toHaveLength(1);
    expect(groups[1].findAll('.combobox-option')).toHaveLength(5);
  });

  // FORK-MODIFICATION 2026-12-22（批次 116）：主色调下拉。
  // 它走 options（不分组），所以摊平成 .combobox-plain-option；
  // 但主题那个组合框同时也传了 :options（6 项），所以必须**按组合框实例**分开数。
  it('offers the preset accent colors in a separate dropdown', () => {
    const wrapper = mount(Theme);
    const comboboxes = wrapper.findAllComponents({ name: 'BaseCombobox' });

    expect(comboboxes.length, '应当有主题与主色调两个组合框').toBe(2);

    const accentOptions = comboboxes[1].findAll('.combobox-plain-option');

    expect(accentOptions, '主色调选择器应当有 7 个选项').toHaveLength(7);
    expect(accentOptions.map(option => option.text())).toEqual(ACCENT_NAME_KEYS);
  });

  it('writes the chosen accent color back to the user settings', () => {
    const wrapper = mount(Theme);
    const comboboxes = wrapper.findAllComponents({ name: 'BaseCombobox' });

    comboboxes[1].vm.$emit('update:modelValue', {
      name: ACCENT_NAME_KEYS[2],
      value: 'blue',
    });

    expect(userSettingsStoreMock.set).toHaveBeenCalledWith('accentColor', 'blue');
  });
});
