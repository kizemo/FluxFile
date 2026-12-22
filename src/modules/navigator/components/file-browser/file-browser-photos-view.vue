<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
// FORK-MODIFICATION 2026-12-21（P2-2 Photos 视图，行为借鉴 Arke）：
// 只借鉴「按原始比例不裁剪、月份在顶部、年份沿滚动条」这组行为，不复制任何 Arke 代码。
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { ImageOffIcon } from '@lucide/vue';
import type { DirEntry } from '@/types/dir-entry';
import { useFileBrowserContext } from './composables/use-file-browser-context';
import {
  buildPhotoYearTicks,
  groupPhotoEntriesByMonth,
  type PhotoMonthGroup,
} from './utils/file-browser-photo-groups';
import { resolveImageDisplaySrc } from '@/modules/navigator/utils/resolve-image-display-src';
import { getImageSrc } from './utils';

const ctx = useFileBrowserContext();
const { t } = useI18n();

// 缩略图请求尺寸：Photos 卡片比网格卡大，取 360 逻辑像素（后端出缩放图，不加载原图）。
const PHOTO_THUMBNAIL_MAX_DIMENSION = 360;

const groups = computed<PhotoMonthGroup[]>(() => groupPhotoEntriesByMonth(ctx.entries.value));
const yearTicks = computed(() => buildPhotoYearTicks(groups.value));
const hasPhotos = computed(() => groups.value.length > 0);

const groupElementRefs = new Map<string, HTMLElement>();

function setGroupRef(groupKey: string) {
  return (element: unknown) => {
    if (element instanceof HTMLElement) {
      groupElementRefs.set(groupKey, element);
    }
    else {
      groupElementRefs.delete(groupKey);
    }
  };
}

function scrollToYearGroup(groupKey: string) {
  groupElementRefs.get(groupKey)?.scrollIntoView({
    block: 'start',
    behavior: 'smooth',
  });
}

function getPhotoSrc(entry: DirEntry): string | undefined {
  return resolveImageDisplaySrc({
    entry,
    preferOriginal: false,
    originalSrc: getImageSrc(entry),
    maxDimension: PHOTO_THUMBNAIL_MAX_DIMENSION,
    getThumbnail: (item, maxDimension) => ctx.getImageThumbnail(item, maxDimension),
  });
}

function getPhotoPlaceholder(entry: DirEntry): string | undefined {
  return ctx.getImageThumbnailPlaceholder(entry, PHOTO_THUMBNAIL_MAX_DIMENSION);
}

function shouldShowFallback(entry: DirEntry): boolean {
  return !getPhotoSrc(entry) && ctx.shouldShowImageThumbnailFallback(entry, PHOTO_THUMBNAIL_MAX_DIMENSION);
}

function getMonthLabel(group: PhotoMonthGroup): string {
  if (group.year === null || group.month === null) {
    return t('fileBrowser.photosUnknownDate');
  }

  return `${String(group.year).padStart(4, '0')}-${String(group.month).padStart(2, '0')}`;
}

function handleGroupContextMenu(event: MouseEvent) {
  if (event.target instanceof Element && event.target.closest('.file-browser-photo-card')) {
    return;
  }

  ctx.handleBackgroundContextMenu();
}
</script>

<template>
  <div
    :key="ctx.currentPath.value"
    class="file-browser-photos-view"
    @contextmenu="handleGroupContextMenu"
  >
    <div
      v-if="!hasPhotos"
      class="file-browser-photos-view__empty"
    >
      <ImageOffIcon :size="40" />
      <p>{{ t('fileBrowser.photosEmpty') }}</p>
    </div>

    <template v-else>
      <div class="file-browser-photos-view__groups">
        <section
          v-for="group in groups"
          :key="group.key"
          :ref="setGroupRef(group.key)"
          class="file-browser-photos-view__group"
          :data-photo-month="group.key"
        >
          <h3 class="file-browser-photos-view__month-title">
            {{ getMonthLabel(group) }}
            <span class="file-browser-photos-view__month-count">{{ group.entries.length }}</span>
          </h3>
          <div class="file-browser-photos-view__grid">
            <div
              v-for="entry in group.entries"
              :key="entry.path"
              class="file-browser-photo-card"
              :class="{ 'file-browser-photo-card--selected': ctx.isEntrySelected(entry) }"
              :data-entry-path="entry.path"
              :data-selected="ctx.isEntrySelected(entry) || undefined"
              tabindex="0"
              @mousedown="ctx.onEntryMouseDown(entry, $event)"
              @mouseup="ctx.onEntryMouseUp(entry, $event)"
              @focus="ctx.handleEntryFocus(entry, $event)"
              @contextmenu="ctx.handleEntryContextMenu(entry)"
            >
              <div class="file-browser-photo-card__frame">
                <img
                  v-if="getPhotoPlaceholder(entry) && !shouldShowFallback(entry)"
                  :src="getPhotoPlaceholder(entry)"
                  :alt="entry.name"
                  class="file-browser-photo-card__image"
                  loading="lazy"
                >
                <img
                  v-if="getPhotoSrc(entry) && !shouldShowFallback(entry)"
                  :src="getPhotoSrc(entry)"
                  :alt="entry.name"
                  class="file-browser-photo-card__image file-browser-photo-card__image--final"
                  loading="lazy"
                >
                <div
                  v-if="shouldShowFallback(entry)"
                  class="file-browser-photo-card__fallback"
                >
                  <ImageOffIcon :size="32" />
                </div>
              </div>
              <div
                class="file-browser-photo-card__caption"
                :title="entry.name"
              >
                {{ entry.name }}
              </div>
            </div>
          </div>
        </section>
      </div>

      <!-- 年份沿滚动条：点击刻度平滑滚到该年最新月份。 -->
      <nav
        v-if="yearTicks.length > 0"
        class="file-browser-photos-view__year-rail"
        aria-label="photos year rail"
      >
        <button
          v-for="tick in yearTicks"
          :key="tick.year"
          type="button"
          class="file-browser-photos-view__year-tick"
          @click="scrollToYearGroup(tick.groupKey)"
        >
          {{ tick.year }}
        </button>
      </nav>
    </template>
  </div>
</template>

<style scoped>
.file-browser-photos-view {
  position: relative;
  display: flex;
  min-height: 0;
  flex: 1;
  flex-direction: row;
  align-items: flex-start;
}

.file-browser-photos-view__empty {
  display: flex;
  width: 100%;
  flex: 1;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  color: hsl(var(--muted-foreground));
  font-size: calc(13px + var(--font-size-offset, 0px));
  gap: 12px;
}

.file-browser-photos-view__groups {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  padding: 0 16px 24px 0;
}

.file-browser-photos-view__group {
  display: flex;
  flex-direction: column;
}

.file-browser-photos-view__month-title {
  position: sticky;
  z-index: 5;
  top: 0;
  display: flex;
  align-items: center;
  padding: 10px 0 8px;
  margin: 0;
  background-color: hsl(var(--background-3));
  color: hsl(var(--muted-foreground));
  font-size: calc(14px + var(--font-size-offset, 0px));
  font-weight: 600;
  gap: 8px;
  letter-spacing: 0.02em;
}

.file-browser-photos-view__month-count {
  color: hsl(var(--muted-foreground));
  font-size: calc(11px + var(--font-size-offset, 0px));
  font-weight: 400;
}

.file-browser-photos-view__grid {
  display: grid;
  padding-top: 6px;
  gap: 12px;
  grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
}

.file-browser-photo-card {
  display: flex;
  min-width: 0;
  flex-direction: column;
  border-radius: 6px;
  cursor: default;
  outline: none;
}

.file-browser-photo-card__frame {
  display: flex;
  overflow: hidden;
  align-items: center;
  justify-content: center;
  border-radius: 6px;
  aspect-ratio: 4 / 3;
  background-color: hsl(var(--muted));
}

/* 原比例不裁剪：contain 让整张图完整落在框内，不裁边、不拉伸。 */
.file-browser-photo-card__image {
  width: 100%;
  height: 100%;
  object-fit: contain;
}

.file-browser-photo-card__image--final {
  animation: sigma-ui-fade-in 0.2s ease-out;
}

.file-browser-photo-card__fallback {
  display: flex;
  align-items: center;
  justify-content: center;
  color: hsl(var(--muted-foreground));
}

.file-browser-photo-card__caption {
  overflow: hidden;
  padding-top: 5px;
  color: hsl(var(--foreground));
  font-size: calc(12px + var(--font-size-offset, 0px));
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-browser-photo-card--selected .file-browser-photo-card__frame {
  outline: 2px solid hsl(var(--primary));
  outline-offset: -2px;
}

.file-browser-photos-view__year-rail {
  position: sticky;
  top: 0;
  display: flex;
  flex-direction: column;
  flex-shrink: 0;
  align-items: center;
  padding-top: 8px;
  gap: 4px;
}

.file-browser-photos-view__year-tick {
  padding: 2px 4px;
  border: none;
  background: transparent;
  color: hsl(var(--muted-foreground));
  cursor: pointer;
  font-size: calc(11px + var(--font-size-offset, 0px));
  font-variant-numeric: tabular-nums;
}

.file-browser-photos-view__year-tick:hover {
  color: hsl(var(--primary));
}
</style>
