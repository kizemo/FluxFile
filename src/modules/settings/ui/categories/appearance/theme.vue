<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { BaseCombobox } from '@/components/base';
import { SettingsItem } from '@/modules/settings';
import {
  getAvailableThemeOptions,
  normalizeThemeSelection,
} from '@/modules/themes/registry';
// FORK-MODIFICATION 2026-10-29（AFM UI 重设计）：三套品牌重设计主题。
import { isAfmThemeId, type AfmThemeId } from '@/modules/themes/afm-themes';
// FORK-MODIFICATION 2026-12-22（批次 116）：主色调（accent color）预设。
import { ACCENT_COLOR_IDS } from '@/modules/themes/accents';
import { useExtensionsStorageStore } from '@/stores/storage/extensions';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import type { AccentColorId, Theme } from '@/types/user-settings';
import { useI18n } from 'vue-i18n';
import { computed } from 'vue';
import { PaletteIcon, SunMoonIcon } from '@lucide/vue';
import type { ComboboxHighlightPayload } from '@/components/base/combobox-utils';

type ThemeSelectOption = {
  name: string;
  value: Theme;
  source: 'builtin' | 'extension';
};

type ThemeSelectOptionGroup = {
  heading?: string;
  options: ThemeSelectOption[];
};

// FORK-MODIFICATION 2026-12-22（批次 116）：主色调选项。
type AccentSelectOption = {
  name: string;
  value: AccentColorId;
};

const extensionsStorageStore = useExtensionsStorageStore();
const userSettingsStore = useUserSettingsStore();
const { t } = useI18n();

const availableThemeOptions = computed(() => {
  return getAvailableThemeOptions(extensionsStorageStore.extensionsData.installedExtensions);
});

// FORK-MODIFICATION 2026-10-29（AFM 3.6.5）：经典三套（亮色 / 暗色 / 跟随系统）。
// 内置变体主题带 CSS 变量覆盖（option.variables），所以这里用 variables 把两组分开。
const classicThemeOptions = computed<ThemeSelectOption[]>(() => {
  return availableThemeOptions.value.flatMap((option) => {
    if (option.source !== 'builtin' || option.variables) {
      return [];
    }

    return [{
      // FORK-MODIFICATION 2026-10-30：「跟随系统」已从可选主题中下架，
      // 经典组现在只剩「暗色」一项。
      name: t('settings.homeBannerEffects.theme.themeTypeRadio.dark'),
      value: option.id,
      source: option.source,
    }];
  });
});

// FORK-MODIFICATION 2026-10-29（AFM UI 重设计）：三套品牌重设计主题
// （暖纸浅色 / 暖纸暗色 / 跃动活力）。
const afmThemeOptions = computed<ThemeSelectOption[]>(() => {
  return availableThemeOptions.value.flatMap((option) => {
    if (option.source !== 'builtin' || !option.variables) {
      return [];
    }

    if (!isAfmThemeId(option.builtinThemeId)) {
      return [];
    }

    return [{
      name: getAfmThemeName(option.builtinThemeId),
      value: option.id,
      source: option.source,
    }];
  });
});

function getAfmThemeName(themeId: AfmThemeId): string {
  switch (themeId) {
    case 'afm-warm-light':
      return t('settings.homeBannerEffects.theme.afmThemes.warmLight');
    case 'afm-warm-dark':
      return t('settings.homeBannerEffects.theme.afmThemes.warmDark');
    case 'afm-vivid-light':
      return t('settings.homeBannerEffects.theme.afmThemes.vividLight');
    case 'afm-cool-light':
      return t('settings.homeBannerEffects.theme.afmThemes.coolLight');
    // FORK-MODIFICATION 2026-12-22（批次 116 · 方向 A「柔光通透」）：第 5 套 AFM 主题。
    case 'afm-soft-light':
      return t('settings.homeBannerEffects.theme.afmThemes.softLight');
  }

  return '';
}

const extensionThemeOptions = computed<ThemeSelectOption[]>(() => {
  return availableThemeOptions.value.flatMap((option) => {
    if (option.source === 'builtin') {
      return [];
    }

    return [{
      name: option.title,
      value: option.id,
      source: option.source,
    }];
  });
});

const themeOptions = computed<ThemeSelectOption[]>(() => [
  ...classicThemeOptions.value,
  ...afmThemeOptions.value,
  ...extensionThemeOptions.value,
]);

const themeOptionGroups = computed<ThemeSelectOptionGroup[]>(() => {
  const groups: ThemeSelectOptionGroup[] = [
    {
      options: classicThemeOptions.value,
    },
  ];

  // FORK-MODIFICATION 2026-10-29（AFM UI 重设计）：三套品牌重设计主题单独一组，
  // 放在经典主题之后、扩展主题之前。
  if (afmThemeOptions.value.length > 0) {
    groups.push({
      heading: t('settings.homeBannerEffects.theme.afmThemeThemes'),
      options: afmThemeOptions.value,
    });
  }

  if (extensionThemeOptions.value.length > 0) {
    groups.push({
      heading: t('settings.homeBannerEffects.theme.extensionThemes'),
      options: extensionThemeOptions.value,
    });
  }

  return groups;
});

const selectedThemeId = computed(() => {
  return normalizeThemeSelection(
    userSettingsStore.userSettings.theme,
    extensionsStorageStore.extensionsData.installedExtensions,
  );
});

const selectedTheme = computed({
  get: () => {
    return themeOptions.value.find(option => option.value === selectedThemeId.value)
      ?? themeOptions.value[0];
  },
  set: (option) => {
    if (option) {
      userSettingsStore.set('theme', option.value);
    }
  },
});

// FORK-MODIFICATION 2026-12-22（批次 116）：主色调选项。
// 顺序 = ACCENT_COLOR_IDS 的顺序，第一项是「跟随主题」。
const accentColorOptions = computed<AccentSelectOption[]>(() => {
  return ACCENT_COLOR_IDS.map(id => ({
    name: t(`settings.homeBannerEffects.theme.accentColor.options.${id}`),
    value: id,
  }));
});

const selectedAccentColor = computed({
  get: () => {
    return accentColorOptions.value.find(
      option => option.value === userSettingsStore.userSettings.accentColor,
    ) ?? accentColorOptions.value[0];
  },
  set: (option) => {
    if (option) {
      userSettingsStore.set('accentColor', option.value);
    }
  },
});

function setThemeTransitionOrigin(element: HTMLElement) {
  const { left, top, width, height } = element.getBoundingClientRect();

  userSettingsStore.setThemeTransitionOrigin({
    x: left + width / 2,
    y: top + height / 2,
  });
}

function onThemeComboboxKeyboardHighlight(payload: ComboboxHighlightPayload) {
  if (payload?.ref) {
    setThemeTransitionOrigin(payload.ref);
  }
}

function onThemeComboboxSelect(payload: { ref: HTMLElement }) {
  setThemeTransitionOrigin(payload.ref);
}
</script>

<template>
  <SettingsItem
    :title="t('settings.homeBannerEffects.theme.title')"
    :icon="SunMoonIcon"
  >
    <BaseCombobox
      v-model="selectedTheme"
      :options="themeOptions"
      :option-groups="themeOptionGroups"
      by="value"
      :search-placeholder="t('search')"
      :empty-text="t('noData')"
      :select-on-highlight="true"
      :close-on-select="false"
      @keyboard-highlight="onThemeComboboxKeyboardHighlight"
      @select="onThemeComboboxSelect"
    />
  </SettingsItem>

  <!-- FORK-MODIFICATION 2026-12-22（批次 116）：主色调。
       「跟随主题」= 不覆盖主题自己的主色；其余取值 = 叠一层主色调变量。 -->
  <SettingsItem
    :title="t('settings.homeBannerEffects.theme.accentColor.title')"
    :description="t('settings.homeBannerEffects.theme.accentColor.description')"
    :icon="PaletteIcon"
  >
    <BaseCombobox
      v-model="selectedAccentColor"
      :options="accentColorOptions"
      by="value"
      :search-placeholder="t('search')"
      :empty-text="t('noData')"
    />
  </SettingsItem>
</template>
