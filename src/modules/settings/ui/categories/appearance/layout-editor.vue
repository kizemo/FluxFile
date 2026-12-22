<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { LayoutTemplateIcon } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import { Switch } from '@/components/ui/switch';
import { SettingsItem } from '@/modules/settings';
import {
  LAYOUT_SIDEBAR_SECTION_IDS,
  LAYOUT_TOOLBAR_BUTTON_IDS,
  getLayoutEditorResetEntries,
  isSidebarSectionVisible,
  isToolbarButtonVisible,
} from '@/modules/settings/utils/layout-editor';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import type {
  LayoutSidebarSectionId,
  LayoutToolbarButtonId,
} from '@/types/user-settings';

const userSettingsStore = useUserSettingsStore();
const { t } = useI18n();

const layoutEditor = computed(() => userSettingsStore.userSettings.layoutEditor);

function isSidebarVisible(id: LayoutSidebarSectionId): boolean {
  return isSidebarSectionVisible(layoutEditor.value, id);
}

function setSidebarVisible(id: LayoutSidebarSectionId, value: boolean) {
  void userSettingsStore.set(`layoutEditor.sidebarSections.${id}`, value);
}

function isToolbarVisible(id: LayoutToolbarButtonId): boolean {
  return isToolbarButtonVisible(layoutEditor.value, id);
}

function setToolbarVisible(id: LayoutToolbarButtonId, value: boolean) {
  void userSettingsStore.set(`layoutEditor.toolbarButtons.${id}`, value);
}

function resetAll() {
  void userSettingsStore.setMany(getLayoutEditorResetEntries());
}
</script>

<template>
  <SettingsItem
    :title="t('settings.layoutEditor.title')"
    :description="t('settings.layoutEditor.description')"
    :icon="LayoutTemplateIcon"
  >
    <template #nested>
      <div class="layout-editor-settings">
        <div class="layout-editor-settings__group">
          <span class="layout-editor-settings__group-title">
            {{ t('settings.layoutEditor.sidebar') }}
          </span>
          <div
            v-for="sectionId in LAYOUT_SIDEBAR_SECTION_IDS"
            :key="sectionId"
            class="layout-editor-settings__row"
          >
            <span class="layout-editor-settings__label">
              {{ t(`settings.layoutEditor.sections.${sectionId}`) }}
            </span>
            <Switch
              :aria-label="t(`settings.layoutEditor.sections.${sectionId}`)"
              :model-value="isSidebarVisible(sectionId)"
              @update:model-value="setSidebarVisible(sectionId, $event)"
            />
          </div>
        </div>

        <div class="layout-editor-settings__group">
          <span class="layout-editor-settings__group-title">
            {{ t('settings.layoutEditor.toolbar') }}
          </span>
          <div
            v-for="buttonId in LAYOUT_TOOLBAR_BUTTON_IDS"
            :key="buttonId"
            class="layout-editor-settings__row"
          >
            <span class="layout-editor-settings__label">
              {{ t(`settings.layoutEditor.buttons.${buttonId}`) }}
            </span>
            <Switch
              :aria-label="t(`settings.layoutEditor.buttons.${buttonId}`)"
              :model-value="isToolbarVisible(buttonId)"
              @update:model-value="setToolbarVisible(buttonId, $event)"
            />
          </div>
        </div>

        <div class="layout-editor-settings__row">
          <div class="layout-editor-settings__copy">
            <span class="layout-editor-settings__label">
              {{ t('settings.layoutEditor.resetAll') }}
            </span>
            <p class="layout-editor-settings__description">
              {{ t('settings.layoutEditor.resetAllDescription') }}
            </p>
          </div>
          <Button
            variant="secondary"
            size="xs"
            class="layout-editor-settings__reset-button"
            @click="resetAll"
          >
            {{ t('settings.layoutEditor.resetAll') }}
          </Button>
        </div>
      </div>
    </template>
  </SettingsItem>
</template>

<style scoped>
.layout-editor-settings {
  display: flex;
  width: 100%;
  flex-direction: column;
  gap: 1rem;
}

.layout-editor-settings__group {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.layout-editor-settings__group-title {
  color: hsl(var(--muted-foreground));
  font-size: 0.75rem;
  font-weight: 600;
  letter-spacing: 0.04em;
  text-transform: uppercase;
}

.layout-editor-settings__row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 1rem 2rem;
}

.layout-editor-settings__copy {
  display: flex;
  min-width: min(100%, 16rem);
  flex: 1 1 12rem;
  flex-direction: column;
}

.layout-editor-settings__label {
  color: hsl(var(--foreground));
  font-size: 0.875rem;
}

.layout-editor-settings__description {
  margin: 0;
  color: hsl(var(--muted-foreground));
  font-size: 0.875rem;
  line-height: 1.4;
}

.layout-editor-settings__reset-button {
  flex-shrink: 0;
}
</style>
