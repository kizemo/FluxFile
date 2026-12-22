<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import {
  computed, inject, markRaw, ref, watch,
} from 'vue';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';
import { open as openDialog, save as saveDialog } from '@tauri-apps/plugin-dialog';
import { toast, ToastStatic } from '@/components/ui/toaster';
import type { DirEntry } from '@/types/dir-entry';
import { ContextMenuSub } from 'reka-ui';
import {
  ContextMenuItem,
  ContextMenuSubTrigger,
  ContextMenuSubContent,
} from '@/components/ui/context-menu';
import { FileArchiveIcon, PackageOpenIcon } from '@lucide/vue';
import { FILE_BROWSER_CONTEXT_KEY } from './composables/use-file-browser-context';
import { useArchiveJobsStore } from '@/stores/runtime/archive-jobs';
import { translateArchiveErrorMessage } from '@/utils/translate-archive-error-message';
import normalizePath, { getParentPath } from '@/utils/normalize-path';
import { isExtractableArchiveExtension, archiveDisplayStem } from '@/utils/archive-formats';
import { isArchiveLocationPath } from '@/utils/archive-paths';
import { canProbeLocalFileArchive, detectLocalArchiveFormat } from '@/utils/archive-sniff';
import { resolveArchiveSelectionExtractRequest } from '@/utils/archive-selection-extract';

const props = defineProps<{
  selectedEntries: DirEntry[];
}>();

const { t } = useI18n();

const fileBrowserContext = inject(FILE_BROWSER_CONTEXT_KEY, undefined);

const archiveJobsStore = useArchiveJobsStore();

function parentDirectoryOfEntry(entry: DirEntry): string {
  const path = entry.path;
  const lastSeparator = Math.max(path.lastIndexOf('/'), path.lastIndexOf('\\'));

  if (lastSeparator > 0) {
    return path.substring(0, lastSeparator);
  }

  if (lastSeparator === 0) {
    return path.substring(0, 1);
  }

  return path;
}

const compressDestinationParentDirectory = computed(() => {
  if (fileBrowserContext) {
    return fileBrowserContext.currentPath.value;
  }

  const firstEntry = props.selectedEntries[0];

  if (!firstEntry) {
    return undefined;
  }

  return parentDirectoryOfEntry(firstEntry);
});

const extractHereDestination = computed(() => {
  if (fileBrowserContext) {
    return fileBrowserContext.currentPath.value;
  }

  const firstEntry = props.selectedEntries[0];

  if (!firstEntry) {
    return null;
  }

  return parentDirectoryOfEntry(firstEntry);
});

const selectedSingleFileEntry = computed<DirEntry | null>(() => {
  if (props.selectedEntries.length !== 1) {
    return null;
  }

  const entry = props.selectedEntries[0];

  if (entry.is_dir) {
    return null;
  }

  // FORK-MODIFICATION 2026-12-20（批次 102）：归档内条目不是本机归档文件，
  // 整包解压语义不成立（走下面的 archiveSelectionRequest 单条「解压到…」）。
  if (isArchiveLocationPath(entry.path)) {
    return null;
  }

  return entry;
});

/**
 * FORK-MODIFICATION 2026-12-22：扩展名不认识、但可能是改了名的压缩包的单条本地文件。
 * 这类条目的「解压到」入口要等后端按文件头嗅探确认后再显示。
 */
const sniffCandidateEntry = computed<DirEntry | null>(() => {
  const entry = selectedSingleFileEntry.value;

  if (!entry) {
    return null;
  }

  if (isExtractableArchiveExtension((entry.ext ?? '').toLowerCase())) {
    return null;
  }

  if (entry.name.toLowerCase().endsWith('.lnk')) {
    return null;
  }

  if (!canProbeLocalFileArchive(entry.path)) {
    return null;
  }

  return entry;
});

const sniffedArchiveEntry = ref<DirEntry | null>(null);
let sniffRequestId = 0;

function sameEntrySnapshot(a: DirEntry | null, b: DirEntry | null): boolean {
  return a !== null
    && b !== null
    && a.path === b.path
    && a.size === b.size
    && a.modified_time === b.modified_time;
}

watch(
  () => {
    const entry = sniffCandidateEntry.value;
    return entry ? `${entry.path}\u0000${entry.size}\u0000${entry.modified_time}` : null;
  },
  async () => {
    const requestId = ++sniffRequestId;
    sniffedArchiveEntry.value = null;

    const entry = sniffCandidateEntry.value;

    if (!entry) {
      return;
    }

    const info = await detectLocalArchiveFormat(entry.path);

    // 选区在等待期间变了就丢弃这次结果，避免把旧条目的嗅探结果套到新条目上。
    if (requestId !== sniffRequestId) {
      return;
    }

    if (info?.extractable) {
      sniffedArchiveEntry.value = entry;
    }
  },
  { immediate: true },
);

const extractableArchiveEntry = computed(() => {
  const entry = selectedSingleFileEntry.value;

  if (!entry) {
    return null;
  }

  const extension = (entry.ext ?? '').toLowerCase();

  // FORK-MODIFICATION 2026-11-30（缺陷三）：以前这里只认 `.zip`，
  // `.rar` / `.7z` / `.tar.gz` 之类的压缩文件右键时没有「解压到」子菜单。
  if (isExtractableArchiveExtension(extension)) {
    return entry;
  }

  // FORK-MODIFICATION 2026-12-22：扩展名不认识时，用后端嗅探结果兜底。
  if (sameEntrySnapshot(sniffedArchiveEntry.value, entry)) {
    return entry;
  }

  return null;
});

const showExtractSubmenu = computed(() => extractableArchiveEntry.value !== null);

// FORK-MODIFICATION 2026-12-20（批次 102）：归档浏览选区（同一归档内的文件 / 目录）。
const archiveSelectionRequest = computed(() => {
  return resolveArchiveSelectionExtractRequest(props.selectedEntries);
});

const showCompressSubmenu = computed(() => {
  if (props.selectedEntries.length === 0) {
    return false;
  }

  if (archiveSelectionRequest.value !== null) {
    return false;
  }

  if (props.selectedEntries.length === 1) {
    const only = props.selectedEntries[0];

    if (!only.is_dir && isExtractableArchiveExtension((only.ext ?? '').toLowerCase())) {
      return false;
    }

    // 改了名的压缩包同样不该再被当成普通文件去压缩。
    if (!only.is_dir && sameEntrySnapshot(sniffedArchiveEntry.value, only)) {
      return false;
    }
  }

  return true;
});

const archiveStemForExtractLabel = computed(() => {
  const entry = extractableArchiveEntry.value;

  if (!entry) {
    return '';
  }

  return archiveDisplayStem(entry.name);
});

const quickCompressZipFileName = computed(() => {
  if (props.selectedEntries.length === 1) {
    return `${props.selectedEntries[0].name}.zip`;
  }

  return t('fileBrowser.archive.multiSelectionArchiveFileName');
});

const defaultSaveArchivePath = computed(() => {
  const parentPath = compressDestinationParentDirectory.value;

  if (!parentPath) {
    return undefined;
  }

  const separator = parentPath.includes('\\') ? '\\' : '/';
  return `${parentPath}${separator}${quickCompressZipFileName.value}`;
});

function afterArchiveComplete(detail?: { resultPath?: string | null }) {
  if (fileBrowserContext && detail?.resultPath) {
    const entryPath = normalizePath(detail.resultPath);
    const parentPath = getParentPath(entryPath);

    if (parentPath !== null && normalizePath(fileBrowserContext.currentPath.value) === parentPath) {
      fileBrowserContext.requestFocusEntryAfterRefresh(parentPath, entryPath);
    }
  }

  fileBrowserContext?.refresh();
}

async function startArchiveJob(
  request: Parameters<typeof archiveJobsStore.startJob>[0],
  operationLabel: string,
  displayName: string,
) {
  try {
    await archiveJobsStore.startJob(request, {
      label: operationLabel,
      displayPath: displayName,
      onComplete: afterArchiveComplete,
    });
  }
  catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    const description = translateArchiveErrorMessage(message);
    toast.custom(markRaw(ToastStatic), {
      componentProps: {
        data: {
          title: t('fileBrowser.archive.operationErrorTitle'),
          description,
        },
      },
      duration: 5000,
    });
  }
}

async function resolveArchiveOptions(archivePath: string): Promise<{
  password?: string;
  encoding?: string;
} | null> {
  try {
    const info = await invoke<{
      encrypted: boolean;
      encodingUndetermined: boolean;
      detectedEncoding?: string | null;
    }>('check_archive', { archivePath });

    if (!info.encrypted && !info.encodingUndetermined) {
      return {};
    }

    const options = await fileBrowserContext?.requestArchiveOptions(
      info.encrypted,
      info.encodingUndetermined,
      info.detectedEncoding ?? undefined,
    );

    if (!options) {
      return null;
    }

    return {
      password: options.password || undefined,
      encoding: options.encoding,
    };
  }
  catch (error) {
    const rawMessage = error instanceof Error ? error.message : String(error);
    toast.custom(markRaw(ToastStatic), {
      componentProps: {
        data: {
          title: t('fileBrowser.archive.operationErrorTitle'),
          description: translateArchiveErrorMessage(rawMessage),
        },
      },
      duration: 5000,
    });
    return null;
  }
}

async function handleExtractHere() {
  const archiveEntry = extractableArchiveEntry.value;
  const destination = extractHereDestination.value;

  if (!archiveEntry || !destination) {
    return;
  }

  const opts = await resolveArchiveOptions(archiveEntry.path);

  if (opts === null) {
    return;
  }

  await startArchiveJob(
    {
      kind: 'extractHere',
      archivePath: archiveEntry.path,
      destinationDir: destination,
      password: opts.password,
      encoding: opts.encoding,
    },
    t('fileBrowser.archive.extractHere'),
    archiveEntry.name,
  );
}

async function handleExtractToNamedFolder() {
  const archiveEntry = extractableArchiveEntry.value;

  if (!archiveEntry) {
    return;
  }

  const opts = await resolveArchiveOptions(archiveEntry.path);

  if (opts === null) {
    return;
  }

  await startArchiveJob(
    {
      kind: 'extractToNamedFolder',
      archivePath: archiveEntry.path,
      password: opts.password,
      encoding: opts.encoding,
    },
    t('fileBrowser.archive.extractToNamedFolder', {
      folderName: `${archiveStemForExtractLabel.value}/`,
    }),
    archiveEntry.name,
  );
}

async function handleExtractToPicker() {
  const archiveEntry = extractableArchiveEntry.value;

  if (!archiveEntry) {
    return;
  }

  const opts = await resolveArchiveOptions(archiveEntry.path);

  if (opts === null) {
    return;
  }

  const picked = await openDialog({
    directory: true,
    multiple: false,
    title: t('fileBrowser.archive.pickExtractFolderTitle'),
  });

  if (picked === null || picked === undefined) {
    return;
  }

  const destinationDir = typeof picked === 'string' ? picked : picked[0];

  if (!destinationDir) {
    return;
  }

  await startArchiveJob(
    {
      kind: 'extractHere',
      archivePath: archiveEntry.path,
      destinationDir,
      password: opts.password,
      encoding: opts.encoding,
    },
    t('fileBrowser.archive.extractToPicker'),
    archiveEntry.name,
  );
}

async function handleExtractSelectedToPicker() {
  const request = archiveSelectionRequest.value;

  if (!request) {
    return;
  }

  const picked = await openDialog({
    directory: true,
    multiple: false,
    title: t('fileBrowser.archive.pickExtractFolderTitle'),
  });

  if (picked === null || picked === undefined) {
    return;
  }

  const destinationDir = typeof picked === 'string' ? picked : picked[0];

  if (!destinationDir) {
    return;
  }

  await startArchiveJob(
    {
      kind: 'extractEntries',
      archivePath: request.archivePath,
      innerPaths: request.innerPaths,
      destinationDir,
    },
    t('fileBrowser.archive.extractToPicker'),
    request.displayName,
  );
}

async function handleCompressQuick() {
  if (props.selectedEntries.length === 0) {
    return;
  }

  const parentPath = compressDestinationParentDirectory.value;

  if (!parentPath) {
    return;
  }

  const separator = parentPath.includes('\\') ? '\\' : '/';
  const destinationZipPath = `${parentPath}${separator}${quickCompressZipFileName.value}`;

  const sourcePaths = props.selectedEntries.map(entry => entry.path);

  await startArchiveJob(
    {
      kind: 'compress',
      sourcePaths,
      destinationZipPath,
    },
    t('fileBrowser.archive.compressQuick', {
      name: quickCompressZipFileName.value,
    }),
    quickCompressZipFileName.value,
  );
}

async function handleCompressWithDialog() {
  if (props.selectedEntries.length === 0) {
    return;
  }

  const savedPath = await saveDialog({
    title: t('fileBrowser.archive.saveArchiveTitle'),
    defaultPath: defaultSaveArchivePath.value,
    filters: [
      {
        name: t('fileBrowser.archive.zipFilterName'),
        extensions: ['zip'],
      },
    ],
  });

  if (!savedPath) {
    return;
  }

  const sourcePaths = props.selectedEntries.map(entry => entry.path);

  await startArchiveJob(
    {
      kind: 'compress',
      sourcePaths,
      destinationZipPath: savedPath,
    },
    t('fileBrowser.archive.compressWithDialog'),
    quickCompressZipFileName.value,
  );
}
</script>

<template>
  <ContextMenuItem
    v-if="archiveSelectionRequest"
    @select="handleExtractSelectedToPicker"
  >
    {{ t('fileBrowser.archive.extractToPicker') }}
  </ContextMenuItem>

  <ContextMenuSub v-if="showExtractSubmenu">
    <ContextMenuSubTrigger class="file-browser-archive-submenu__trigger">
      <PackageOpenIcon :size="16" />
      <span>{{ t('fileBrowser.archive.extract') }}</span>
    </ContextMenuSubTrigger>
    <ContextMenuSubContent class="file-browser-archive-submenu">
      <ContextMenuItem
        :disabled="!extractHereDestination"
        @select="handleExtractHere"
      >
        {{ t('fileBrowser.archive.extractHere') }}
      </ContextMenuItem>
      <ContextMenuItem @select="handleExtractToNamedFolder">
        {{
          t('fileBrowser.archive.extractToNamedFolder', {
            folderName: `${archiveStemForExtractLabel}/`,
          })
        }}
      </ContextMenuItem>
      <ContextMenuItem @select="handleExtractToPicker">
        {{ t('fileBrowser.archive.extractToPicker') }}
      </ContextMenuItem>
    </ContextMenuSubContent>
  </ContextMenuSub>

  <ContextMenuSub v-if="showCompressSubmenu">
    <ContextMenuSubTrigger class="file-browser-archive-submenu__trigger">
      <FileArchiveIcon :size="16" />
      <span>{{ t('fileBrowser.archive.compress') }}</span>
    </ContextMenuSubTrigger>
    <ContextMenuSubContent class="file-browser-archive-submenu">
      <ContextMenuItem @select="handleCompressWithDialog">
        {{ t('fileBrowser.archive.compressWithDialog') }}
      </ContextMenuItem>
      <ContextMenuItem @select="handleCompressQuick">
        {{
          t('fileBrowser.archive.compressQuick', {
            name: quickCompressZipFileName,
          })
        }}
      </ContextMenuItem>
    </ContextMenuSubContent>
  </ContextMenuSub>
</template>

<style>
.file-browser-archive-submenu {
  min-width: 220px;
  padding: 8px;
}

.file-browser-archive-submenu__trigger {
  display: flex;
  align-items: center;
  gap: 8px;
}
</style>
