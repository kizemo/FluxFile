<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import {
  computed, nextTick, onBeforeUnmount, onMounted, provide, ref, watch,
} from 'vue';
import { useI18n } from 'vue-i18n';
import { useRouter } from 'vue-router';
import {
  BlocksIcon, ChevronsLeftIcon, ChevronsRightIcon, CloudIcon, HardDriveIcon, UserIcon,
} from '@lucide/vue';
import { useAppStore } from '@/stores/runtime/app';
import { useAppWindowStore } from '@/stores/runtime/app-window';
import { useExtensionsStore } from '@/stores/runtime/extensions';
import {
  BUILTIN_NAVIGATION_PAGE_SHORTCUTS,
  useShortcutsStore,
} from '@/stores/runtime/shortcuts';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useWorkspacesStore } from '@/stores/storage/workspaces';
import { useDrives } from '@/modules/home/composables';
import { getLucideIcon } from '@/utils/lucide-icons';
// FORK-MODIFICATION 2026-12-22（批次 116）：侧栏公文夹改用「反色的深色公文夹」。
//   logo-32x32.png       = 反色版（深色文件夹 + 浅色 FF），配浅色侧栏；
//   logo-32x32-dark.png  = 米色版（浅色文件夹 + 深色 FF），配深色侧栏。
// 侧栏底色是**按主题**变的（暖纸 / 跃动活力 / 冷杉都是深色轨，柔光通透是浅色玻璃轨），
// 所以不能靠 <html> 的 .dark class 判断 —— 见 resolveSidebarLogoSource()。
import logoInvertedImage from '@/assets/icons/logo-32x32.png';
import logoPaleImage from '@/assets/icons/logo-32x32-dark.png';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip';
import { Button } from '@/components/ui/button';
import { ContextMenuShortcut } from '@/components/ui/context-menu';
import { CONTEXT_MENU_OPEN_COUNT_KEY } from '@/components/dir-entry-interactive';
import { formatKeybindingKeys } from '@/modules/extensions/api';
import QuickAccessPanel from './components/quick-access-panel.vue';
// FORK-MODIFICATION: 批次 58 —— 收藏编辑弹窗挂在**侧栏这一层**，不挂在 panel 里。
// 原因：panel 整体在一个 hover 驱动的 TooltipContent 里，鼠标一移开就会被卸载，
// 挂在它里面的弹窗会跟着一起消失。
import FavoriteEditDialog from '@/components/favorite-edit-dialog.vue';
import type { FavoriteItem } from '@/types/user-stats';
import RemoteNavPanel from './components/remote-nav-panel.vue';
import DrivesNavPanel from './components/drives-nav-panel.vue';
import PersonalNavPanel from './components/personal-nav-panel.vue';
import UserDirectoryEditorDialog from '@/modules/home/components/user-directory-editor-dialog.vue';
import {
  useUserDirectories,
  type UserDirectory,
} from '@/modules/home/composables/use-user-directories';
import {
  editRemoteConnection,
  openRemoteConnection,
} from '@/modules/remote/utils/open-remote-connection';
import { openSettingsTab } from '@/modules/settings/utils/open-settings';
import { useRemoteConnectionsStore } from '@/stores/storage/remote-connections';
import type { RemoteConnection, RemoteProtocol } from '@/types/remote';
import { useTextDirection } from '@/composables/use-text-direction';
// FORK-MODIFICATION: 批次 97 —— 面板 id（快速访问 / 远程），键盘导航时用来对号入座。
import type { NavSidebarPanelId } from './composables/use-nav-sidebar-panel-state';
// FORK-MODIFICATION 2026-12-21（P2-1 轻量布局编辑器）：侧栏区块显隐。
import { isSidebarSectionVisible } from '@/modules/settings/utils/layout-editor';
import type { LayoutSidebarSectionId } from '@/types/user-settings';

const router = useRouter();
const appStore = useAppStore();
const appWindowStore = useAppWindowStore();
const extensionsStore = useExtensionsStore();
const shortcutsStore = useShortcutsStore();
const userSettingsStore = useUserSettingsStore();
const workspacesStore = useWorkspacesStore();
const remoteConnectionsStore = useRemoteConnectionsStore();
const { drives } = useDrives();
const { inlineEndSide } = useTextDirection();
const { t } = useI18n();

/*
 * FORK-MODIFICATION 2026-12-02（用户侧栏调整）——
 * 「添加网络驱动器」对话框不再挂在侧栏。
 *
 * 用户口径：网络驱动器的设置页并进「远程连接设置」，作为**第三个标签页**；
 * 侧栏上原来那颗独立的「网络驱动器」图标也取消，入口并进远程连接悬停面板。
 */

const quickAccessOnHover = computed(() => userSettingsStore.userSettings.quickAccessOnHover);
// FORK-MODIFICATION 2026-12-21（P2-1 轻量布局编辑器）：侧栏区块显隐。
const layoutEditor = computed(() => userSettingsStore.userSettings.layoutEditor);

function isSectionVisible(sectionId: LayoutSidebarSectionId): boolean {
  return isSidebarSectionVisible(layoutEditor.value, sectionId);
}

// 全屏时侧栏头部不该是拖拽区 —— 全屏没有标题栏可拖。
const windowDragRegion = computed(() => (appWindowStore.isMainWindowFullscreen ? 'false' : ''));

// FORK-MODIFICATION 2026-12-22（UI 交互强化）：侧栏可在 42px 图标轨与带文字宽栏之间平滑切换。
const isSidebarExpanded = ref(false);

function toggleSidebar() {
  isSidebarExpanded.value = !isSidebarExpanded.value;
}

const sidebarToggleLabel = computed(() => isSidebarExpanded.value
  ? t('iconButton.navSidebar.navSidebar.collapseSidebar')
  : t('iconButton.navSidebar.navSidebar.expandSidebar'));

const quickAccessContextMenuOpenCount = ref(0);
provide(CONTEXT_MENU_OPEN_COUNT_KEY, quickAccessContextMenuOpenCount);

const quickAccessHoverOpen = ref(false);
const quickAccessReorderOpen = ref(false);
// FORK-MODIFICATION: 批次 97 —— 键盘进入快速访问面板时鼠标并不在触发按钮上，
// hover 那个标志是 false；靠这个标志把面板「钉住」，否则焦点一离开按钮，
// Tooltip 就把面板收走（面板被卸载，键盘焦点也跟着没了）。
const quickAccessKeyboardOpen = ref(false);
const quickAccessTooltipOpen = computed(() =>
  quickAccessHoverOpen.value
  || quickAccessContextMenuOpenCount.value > 0
  || quickAccessReorderOpen.value
  || quickAccessKeyboardOpen.value,
);

// FORK-MODIFICATION: 批次 97 —— 面板用 Escape 关掉后要把焦点还给触发按钮，
// 但按钮一拿到焦点，Tooltip 会「顺便」再打开一次面板。记一个时间戳，
// 把这一次自动重开挡掉。
let ignoreTooltipReopenUntil = 0;

function handleQuickAccessTooltipOpenChange(value: boolean) {
  if (value && Date.now() < ignoreTooltipReopenUntil) {
    return;
  }

  quickAccessHoverOpen.value = value;
}

function handleQuickAccessReorderStart() {
  quickAccessReorderOpen.value = true;
}

function handleQuickAccessReorderEnd() {
  quickAccessHoverOpen.value = true;
  quickAccessReorderOpen.value = false;
}

/**
 * 打开收藏编辑弹窗（批次 58）。
 *
 * 弹窗挂在侧栏这一层而不是 panel 里 —— panel 在 hover Tooltip 内，
 * 鼠标移开就被卸载，挂在它里面的弹窗会跟着消失。
 */
const favoriteEditDialogOpen = ref(false);
const favoriteEditTarget = ref<FavoriteItem | null>(null);

function handleEditFavorite(item: FavoriteItem) {
  favoriteEditTarget.value = item;
  favoriteEditDialogOpen.value = true;
}

function isDashboardPage(item: { name?: unknown }) {
  return item.name === 'dashboard';
}

/**
 * 图标轨上的页面入口（用户 2026-12-02 侧栏调整）。
 *
 * 「设置」不再是图标轨中间的一颗，而是挪到侧栏**最底部**单独一块 ——
 * 它是低频入口，跟导航器、远程这些高频入口挤在同一列会抢注意力。
 * 「扩展功能」已经并进设置页的「拓展功能」分类，侧栏也不再有它的入口。
 *
 * 其余页面的顺序仍由 `routes` 数组决定，这里只做剔除，不重排。
 */
const railPages = computed(() => {
  return appStore.pages.filter(item => item.name !== 'settings' && item.name !== 'extensions');
});

/** 设置入口：单独渲染在侧栏最底部。 */
const settingsPage = computed(() => {
  return appStore.pages.find(item => item.name === 'settings');
});

function openSettingsPage() {
  const name = settingsPage.value?.name;

  if (typeof name === 'string') {
    router.push({ name });
  }
}

const sortedExtensionPages = computed(() => {
  return [...extensionsStore.sidebarPages].sort((a, b) => {
    const orderA = a.page.order ?? 0;
    const orderB = b.page.order ?? 0;
    return orderA - orderB;
  });
});

function isExtensionPageActive(pageId: string) {
  return router.currentRoute.value.name === 'extension-page'
    && router.currentRoute.value.params.fullPageId === pageId;
}

function openExtensionPage(pageId: string) {
  router.push({
    name: 'extension-page',
    params: { fullPageId: pageId },
  });
}

function getPageShortcutLabel(routeName: unknown): string {
  const shortcut = BUILTIN_NAVIGATION_PAGE_SHORTCUTS.find(
    item => item.routeName === routeName,
  );

  return shortcut ? shortcutsStore.getShortcutLabel(shortcut.id) : '';
}

function getExtensionPageShortcutLabel(pageId: string): string {
  const keybinding = extensionsStore.getSidebarPageKeybinding(pageId);
  return keybinding?.keys?.key ? formatKeybindingKeys(keybinding.keys) : '';
}

// ---------------------------------------------------------------------------
// 远程（2026-10-18）
//
// 面板是 hover 驱动的，开合状态自己管 —— 跟上面「仪表盘」那块同一个模式，
// 用 Tooltip 的受控 `:open` 而不是让它自己判断，鼠标从按钮移到面板上时
// 才不会闪一下。
// ---------------------------------------------------------------------------

const remotePanelOpen = ref(false);
// FORK-MODIFICATION: 批次 97 —— 同 quickAccessKeyboardOpen：键盘进入远程面板时
// 鼠标并不在触发按钮上，得把面板钉住，否则焦点一离开按钮面板就被收走。
const remoteKeyboardOpen = ref(false);
const remoteTooltipOpen = computed(() => remotePanelOpen.value || remoteKeyboardOpen.value);

function handleRemotePanelOpenChange(value: boolean) {
  if (value && Date.now() < ignoreTooltipReopenUntil) {
    return;
  }

  remotePanelOpen.value = value;
}

/** 关掉远程面板（鼠标路径与键盘路径都走这里，免得只关了一半）。 */
function closeRemotePanel() {
  remotePanelOpen.value = false;
  remoteKeyboardOpen.value = false;
}

async function openRemoteSettings() {
  closeRemotePanel();
  // 不能只 `router.push({ name: 'settings' })`：用户若已经停在设置页的别的分类上，
  // 点了这个入口会落在旧分类，看着像「按钮没反应」。仓库已有
  // `openSettingsTab`，它会先 setCurrentTab 再跳转。
  await openSettingsTab('remote');
}

/**
 * 连一个远程：切到导航器页，开一组标签页，左本地右远端。
 *
 * 判定与顺序都在 `openRemoteConnection` 里（抽出去是为了能测），
 * 这里只把 router / workspaces store 注入进去。**不在这里自己 if 一次**：
 * 判定逻辑在别处、也已被测过，这里再抄一遍就是两份真相。
 */
async function handleRemoteOpen(connection: RemoteConnection) {
  closeRemotePanel();
  await openRemoteConnection(connection, {
    navigateToNavigator: () => router.push({ name: 'navigator' }),
    openPanes: paths => workspacesStore.openNewTabGroupWithPaths(paths),
  });
}

/**
 * 从悬停面板直接进某条连接的编辑表单（用户 2026-10-18 要求）。
 */
async function handleRemoteEdit(connection: RemoteConnection) {
  closeRemotePanel();
  await editRemoteConnection(connection, {
    requestEdit: id => remoteConnectionsStore.requestRemoteEdit(id),
    openSettingsTab: tab => openSettingsTab(tab),
  });
}

/**
 * 「添加连接」入口（2026-11-08）。
 *
 * 需求来源：用户反馈「左侧导航里找不到添加百度网盘的入口」。
 *
 * 现在**只剩悬停面板这一个入口**：图标轨上那颗常驻的「+」按用户要求撤掉了
 * （2026-11-08）。面板里分成「网盘」「远程连接」两个分区，各自带一颗添加按钮，
 * 点哪颗就把新建请求的协议预置成对应的那个（网盘 → `baidu_pan`）。
 *
 * 入口只做两件事：往 store 里放一个**新建请求**（瞬态，消费即清空），
 * 再跳到设置页的远程分类 —— 表单与标签页由那一侧自己打开，
 * 这里不直接操纵设置页的内部状态（那是设置页自己的职责）。
 */
async function openRemoteCreate(protocol: RemoteProtocol) {
  closeRemotePanel();
  remoteConnectionsStore.requestRemoteCreate(protocol);
  await openSettingsTab('remote');
}

/**
 * 「网络驱动器」入口（2026-12-02）。
 *
 * 用户口径：网络驱动器的设置页并入「远程连接设置」，作为**第三个标签页**；
 * 侧栏上原来那颗独立的「网络驱动器」图标取消，入口并进远程连接悬停面板。
 *
 * 这里只做两件事：把「要落到哪个标签」告诉 store（一次性请求，消费即清空），
 * 再跳到设置页的远程分类 —— 具体切到哪个标签由设置页自己完成。
 */
async function openNetworkDriveSettings() {
  closeRemotePanel();
  remoteConnectionsStore.requestRemoteSection('network');
  await openSettingsTab('remote');
}

// ---------------------------------------------------------------------------
// 驱动器面板（2026-12-02）
//
// 用户口径：侧栏底部那一列盘符按钮合并成**一颗**驱动器图标，
// 位置挪到「远程连接设置」云图标的正下方，鼠标悬停才展开所有分区。
// ---------------------------------------------------------------------------

const drivesPanelOpen = ref(false);
// FORK-MODIFICATION 批次 97 同款：键盘进入面板时鼠标并不在触发按钮上，
// 得把面板钉住，否则焦点一离开按钮面板就被收走。
const drivesKeyboardOpen = ref(false);
const drivesTooltipOpen = computed(() => drivesPanelOpen.value || drivesKeyboardOpen.value);

function handleDrivesPanelOpenChange(value: boolean) {
  if (value && Date.now() < ignoreTooltipReopenUntil) {
    return;
  }

  drivesPanelOpen.value = value;
}

function closeDrivesPanel() {
  drivesPanelOpen.value = false;
  drivesKeyboardOpen.value = false;
}

// ---------------------------------------------------------------------------
// 个人资料面板（2026-12-02）
//
// 用户口径：快速访问图标下方新增「个人资料」图标，悬停列出个人资料文件夹，
// 可拖拽排序、右键改指向。
//
// 编辑弹窗挂在**侧栏这一层**（与收藏编辑弹窗同理：面板整体在 hover 驱动的
// TooltipContent 里，鼠标一移开就被卸载，挂在它里面的弹窗会跟着一起消失）。
// ---------------------------------------------------------------------------

const personalPanelOpen = ref(false);
const personalKeyboardOpen = ref(false);
// FORK-MODIFICATION 2026-12-03 —— 个人资料面板里的右键菜单用 ContextMenuPortal
// 渲染到 document.body，**不在** TooltipContent 的 DOM 子树里。鼠标从面板移到
// 「设置指向」上时，Tooltip 的 hoverable grace area 判「指针已离开」→ 面板被
// 卸载 → 挂在面板里的右键菜单连同一起消失，「设置指向」根本点不到。
// 菜单开着的时候把这个标志算进去，把面板钉住（与「快速访问」面板同一套做法）。
const personalContextMenuOpen = ref(false);
const personalTooltipOpen = computed(() =>
  personalPanelOpen.value
  || personalKeyboardOpen.value
  || personalContextMenuOpen.value,
);

/** 个人资料面板里的右键菜单开合：开着就把面板钉住。 */
function handlePersonalContextMenuOpenChange(value: boolean): void {
  personalContextMenuOpen.value = value;
}

function handlePersonalPanelOpenChange(value: boolean) {
  if (value && Date.now() < ignoreTooltipReopenUntil) {
    return;
  }

  personalPanelOpen.value = value;
}

function closePersonalPanel() {
  personalPanelOpen.value = false;
  personalKeyboardOpen.value = false;
  personalContextMenuOpen.value = false;
}

const personalDirectoryEditorOpen = ref(false);
const personalDirectoryEditorTarget = ref<UserDirectory | null>(null);

const { updateUserDirectory, deleteUserDirectory } = useUserDirectories();

/** 面板里右键 →「设置指向」：把编辑弹窗拉起来。 */
function handleEditPersonalDirectory(directory: UserDirectory) {
  closePersonalPanel();
  personalDirectoryEditorTarget.value = directory;
  personalDirectoryEditorOpen.value = true;
}

async function handleSavePersonalDirectory(
  directoryId: string,
  title: string,
  path: string,
  icon: string | undefined,
) {
  await updateUserDirectory(directoryId, {
    title,
    path,
    icon,
  });
}

async function handleDeletePersonalDirectory(directoryId: string) {
  await deleteUserDirectory(directoryId);
}

// ---------------------------------------------------------------------------
// 面板键盘导航（批次 97）
//
// 只用键盘就能在「图标轨 → 面板内的行」之间来回走；两个面板来回切换时，
// 各自的选中行与滚动位置都还在 —— 那部分状态放在
// ../composables/use-nav-sidebar-panel-state 里，按面板分开记。
//
// 面板挂在 Tooltip 的 portal 下（在 document.body 里），它的事件不会冒泡到
// .nav-sidebar，所以面板内的方向键由面板自己处理；这里只管图标轨这一层。
// ---------------------------------------------------------------------------

const navSidebarRef = ref<HTMLElement | null>(null);

// ---------------------------------------------------------------------------
// 滑动式选中指示器（2026-12-22）
//
// 指示器绝对定位在侧栏根节点里，位置 / 尺寸完全由当前激活按钮的实测矩形
// 推导；路由切换、侧栏展开/收起、窗口缩放或扩展按钮异步出现时都重新量一次。
// 这样不依赖某个固定按钮顺序，也能覆盖底部的设置按钮与扩展入口。
// ---------------------------------------------------------------------------
const indicatorStyle = ref<Record<string, string>>({ opacity: '0' });
const indicatorReady = ref(false);
let indicatorResizeObserver: ResizeObserver | null = null;
let indicatorFrame = 0;

// ---------------------------------------------------------------------------
// 侧栏公文夹图标（2026-12-22，批次 116）
//
// 图标有两套配色，按**侧栏实际底色**选，不能按明暗主题选：
//   logoInvertedImage（logo-32x32.png）  = 深色文件夹 + 浅色 FF，配浅色侧栏；
//   logoPaleImage（logo-32x32-dark.png） = 米色文件夹 + 深色 FF，配深色侧栏。
//
// 原因是侧栏底色是「按主题」走的，不跟 <html> 的 .dark class 一一对应：
// 暖纸浅色 / 暖纸暗色 / 跃动活力 / 冷杉四套的侧栏都是**深色轨**，
// 柔光通透（afm-soft-light）是**浅色玻璃轨**。深色轨上摆深色文件夹会看不见，
// 浅色轨上摆米色文件夹会糊掉。
//
// 所以这里读的是 `--surface-sidebar` 这条令牌的明度：> 50% 判浅色轨。
// 主题切换时 use-theme.ts 会改写 <html> 的内联 style，用 MutationObserver
// 盯着 style / class 两个属性即可跟上（一次切换会连着写几十条变量，
// 所以回调里用 requestAnimationFrame 合并成一次重算）。
// ---------------------------------------------------------------------------
const sidebarLogoSource = ref<string>(logoInvertedImage);
let sidebarLogoObserver: MutationObserver | null = null;
let sidebarLogoFrame = 0;

/** 从裸 HSL 三元组（"H S% L%"）里取明度；兜底兼容 hsl(H S% L%) 写法。 */
function parseHslLightness(raw: string): number | null {
  const trimmed = raw.trim();

  if (!trimmed) {
    return null;
  }

  const inner = /^hsl\((.*)\)$/i.exec(trimmed)?.[1] ?? trimmed;
  const parts = inner.split(/[\s,/]+/).filter(Boolean);

  if (parts.length < 3 || !parts[2].endsWith('%')) {
    return null;
  }

  const lightness = Number.parseFloat(parts[2]);

  return Number.isFinite(lightness) ? lightness : null;
}

function resolveSidebarLogoSource(): string {
  const raw = getComputedStyle(document.documentElement)
    .getPropertyValue('--surface-sidebar');
  const lightness = parseHslLightness(raw);

  // 读不到令牌（尚未应用主题）时保持当前图，不闪一下。
  if (lightness === null) {
    return sidebarLogoSource.value;
  }

  return lightness > 50 ? logoInvertedImage : logoPaleImage;
}

function refreshSidebarLogo() {
  if (sidebarLogoFrame) {
    return;
  }

  sidebarLogoFrame = requestAnimationFrame(() => {
    sidebarLogoFrame = 0;
    sidebarLogoSource.value = resolveSidebarLogoSource();
  });
}

function updateActiveIndicator() {
  const root = navSidebarRef.value;

  if (!root) {
    return;
  }

  const active = root.querySelector<HTMLElement>(
    '.nav-sidebar-item[data-active="true"], .nav-sidebar-item[is-active="true"]',
  );

  if (!active) {
    indicatorStyle.value = { opacity: '0' };
    return;
  }

  const rootRect = root.getBoundingClientRect();
  const activeRect = active.getBoundingClientRect();

  if (activeRect.width <= 0 || activeRect.height <= 0) {
    return;
  }

  indicatorStyle.value = {
    width: `${activeRect.width}px`,
    height: `${activeRect.height}px`,
    transform: `translate3d(${activeRect.left - rootRect.left}px, ${activeRect.top - rootRect.top}px, 0)`,
    opacity: '1',
  };
}

function scheduleActiveIndicatorUpdate() {
  if (indicatorFrame) {
    cancelAnimationFrame(indicatorFrame);
  }

  indicatorFrame = requestAnimationFrame(() => {
    indicatorFrame = 0;
    updateActiveIndicator();
  });
}

watch(
  [
    () => router.currentRoute.value.fullPath,
    isSidebarExpanded,
    () => layoutEditor.value,
    () => railPages.value.map(page => page.name).join('|'),
    () => sortedExtensionPages.value.map(registration => registration.page.id).join('|'),
  ],
  async () => {
    await nextTick();
    updateActiveIndicator();
    scheduleActiveIndicatorUpdate();
  },
  { deep: true },
);

onMounted(async () => {
  await nextTick();
  updateActiveIndicator();
  scheduleActiveIndicatorUpdate();
  indicatorReady.value = true;

  const root = navSidebarRef.value;

  if (root && typeof ResizeObserver !== 'undefined') {
    indicatorResizeObserver = new ResizeObserver(scheduleActiveIndicatorUpdate);
    indicatorResizeObserver.observe(root);
  }

  // FORK-MODIFICATION 2026-12-22（批次 116）：按侧栏底色明度挑公文夹图标配色。
  refreshSidebarLogo();

  if (typeof MutationObserver !== 'undefined') {
    sidebarLogoObserver = new MutationObserver(refreshSidebarLogo);
    sidebarLogoObserver.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ['style', 'class'],
    });
  }
});

onBeforeUnmount(() => {
  indicatorResizeObserver?.disconnect();
  indicatorResizeObserver = null;

  if (indicatorFrame) {
    cancelAnimationFrame(indicatorFrame);
    indicatorFrame = 0;
  }

  // FORK-MODIFICATION 2026-12-22（批次 116）：断开图标配色观察者。
  sidebarLogoObserver?.disconnect();
  sidebarLogoObserver = null;

  if (sidebarLogoFrame) {
    cancelAnimationFrame(sidebarLogoFrame);
    sidebarLogoFrame = 0;
  }
});

/** 图标轨上的按钮（页面入口 + 盘符）。 */
function getRailButtons(): HTMLElement[] {
  const root = navSidebarRef.value;

  if (!root) {
    return [];
  }

  return Array.from(
    root.querySelectorAll<HTMLElement>(
      '.nav-sidebar-items button, .nav-sidebar-footer button',
    ),
  );
}

/** 焦点是不是已经在某个面板里（面板在 portal 下，只能按 data 属性判断）。 */
function isFocusInsideNavPanel(): boolean {
  const active = document.activeElement;

  return active instanceof HTMLElement && Boolean(active.closest('[data-nav-panel]'));
}

/** 这个按钮对应哪个面板（不是面板入口就返回 null）。 */
function getPanelIdForTrigger(button: HTMLElement | null): NavSidebarPanelId | null {
  const trigger = button?.getAttribute('data-nav-rail-trigger');

  if (
    trigger === 'quick-access'
    || trigger === 'remote'
    || trigger === 'drives'
    || trigger === 'personal'
  ) {
    return trigger;
  }

  return null;
}

/** 面板是异步挂上的，要等它真的出现在 DOM 里再把焦点送进去。 */
function focusNavPanelRoot(panelId: NavSidebarPanelId): void {
  let attempts = 0;

  function tryFocus() {
    const element = document.querySelector<HTMLElement>(`[data-nav-panel="${panelId}"]`);

    if (element) {
      element.focus();
      return;
    }

    attempts += 1;

    if (attempts < 20) {
      setTimeout(tryFocus, 50);
    }
  }

  tryFocus();
}

/** 键盘打开某个面板：先把面板钉住，再把焦点送进面板。 */
function openNavPanelInKeyboardMode(panelId: NavSidebarPanelId): void {
  if (panelId === 'quick-access') {
    // 快速访问面板只在「悬停打开」这个模式下才有；关掉悬停打开就没有面板。
    if (!quickAccessOnHover.value) {
      return;
    }

    quickAccessKeyboardOpen.value = true;
  }
  else if (panelId === 'remote') {
    remoteKeyboardOpen.value = true;
  }
  else if (panelId === 'drives') {
    drivesKeyboardOpen.value = true;
  }
  else {
    personalKeyboardOpen.value = true;
  }

  focusNavPanelRoot(panelId);
}

/** 面板关闭（Escape / 左方向键）：把焦点还给图标轨上对应的按钮。 */
function handleNavPanelClose(panelId: NavSidebarPanelId): void {
  ignoreTooltipReopenUntil = Date.now() + 300;

  if (panelId === 'quick-access') {
    quickAccessKeyboardOpen.value = false;
    quickAccessHoverOpen.value = false;
  }
  else if (panelId === 'remote') {
    closeRemotePanel();
  }
  else if (panelId === 'drives') {
    closeDrivesPanel();
  }
  else {
    closePersonalPanel();
  }

  document.querySelector<HTMLElement>(`[data-nav-rail-trigger="${panelId}"]`)?.focus();
}

/**
 * 图标轨上的键盘导航。
 *
 * ↑/↓ 在图标轨的按钮之间移动焦点（到头不循环）；→ 进入该按钮对应的面板。
 * 面板内部的方向键由面板自己处理，这里不插手。
 */
function handleNavSidebarKeydown(event: KeyboardEvent) {
  if (isFocusInsideNavPanel()) {
    return;
  }

  const key = event.key;

  if (key !== 'ArrowDown' && key !== 'ArrowUp' && key !== 'ArrowRight') {
    return;
  }

  const target = event.target;

  if (!(target instanceof HTMLElement)) {
    return;
  }

  const buttons = getRailButtons();
  const index = buttons.findIndex(button => button === target.closest('button'));

  if (index === -1) {
    return;
  }

  if (key === 'ArrowRight') {
    const panelId = getPanelIdForTrigger(buttons[index]);

    if (!panelId) {
      return;
    }

    event.preventDefault();
    openNavPanelInKeyboardMode(panelId);
    return;
  }

  event.preventDefault();

  // 到头不循环：图标轨的顺序就是页面的顺序，循环跳回顶端容易让人以为按错了。
  const nextIndex = key === 'ArrowDown' ? index + 1 : index - 1;

  if (nextIndex < 0 || nextIndex >= buttons.length) {
    return;
  }

  buttons[nextIndex].focus();
}
</script>

<template>
  <div
    ref="navSidebarRef"
    class="nav-sidebar"
    :class="{ 'nav-sidebar--expanded': isSidebarExpanded }"
    data-e2e-root="nav-sidebar"
    :data-expanded="isSidebarExpanded ? 'true' : 'false'"
    @keydown="handleNavSidebarKeydown"
  >
    <div
      class="nav-sidebar__indicator"
      :class="{ 'nav-sidebar__indicator--ready': indicatorReady }"
      :style="indicatorStyle"
      aria-hidden="true"
    />
    <div
      class="nav-sidebar-header"
      :data-tauri-drag-region="windowDragRegion"
    >
      <div class="nav-sidebar-header-logo">
        <img
          :data-tauri-drag-region="windowDragRegion"
          :src="sidebarLogoSource"
          width="20"
          height="20"
          alt=""
        >
      </div>
    </div>

    <div class="nav-sidebar-items">
      <template
        v-for="(item, index) in railPages"
        :key="index"
      >
        <!-- FORK-MODIFICATION 2026-12-21（P2-1 轻量布局编辑器）：
             「快速访问」区块可隐藏。隐藏时仪表盘那一颗按钮整体不渲染
             （含 v-else 的普通按钮分支），但下方「个人资料」区块独立保留。 -->
        <Tooltip
          v-if="isDashboardPage(item) && quickAccessOnHover && isSectionVisible('quickAccess')"
          :open="quickAccessTooltipOpen"
          @update:open="handleQuickAccessTooltipOpenChange"
        >
          <TooltipTrigger as-child>
            <Button
              class="nav-sidebar-item"
              size="icon"
              data-nav-rail-trigger="quick-access"
              :value="item.name"
              :is-active="item.name === router.currentRoute.value.name"
              :data-active="item.name === router.currentRoute.value.name ? 'true' : 'false'"
              @click="router.push({ name: item.name })"
              :aria-label="t('iconButton.navSidebar.navSidebar.openQuickAccess')"
            >
              <component
                :is="item.icon"
                :size="18"
                class="nav-sidebar-item-icon"
              />
              <span
                class="nav-sidebar-item-label"
                aria-hidden="true"
              >{{ item.title }}</span>
            </Button>
          </TooltipTrigger>
          <TooltipContent
            :side="inlineEndSide"
            align="start"
            :side-offset="12"
            :collision-padding="6"
            class="nav-sidebar__quick-access-tooltip"
          >
            <!-- FORK-MODIFICATION: 需求 N3① —— 删掉「仪表盘 Alt+3」这行标题。
                 面板内容本身就是仪表盘快捷入口，标题行是重复信息。
                 Alt+3 快捷键本身不变（`BUILTIN_NAVIGATION_PAGE_SHORTCUTS`），
                 仍可用，也仍在设置页展示。 -->
            <QuickAccessPanel
              @drag-start="handleQuickAccessReorderStart"
              @drag-end="handleQuickAccessReorderEnd"
              @edit-favorite="handleEditFavorite"
              @close="handleNavPanelClose('quick-access')"
            />
          </TooltipContent>
        </Tooltip>
        <Tooltip
          v-else-if="!isDashboardPage(item) || isSectionVisible('quickAccess')"
        >
          <TooltipTrigger as-child>
            <Button
              class="nav-sidebar-item"
              size="icon"
              :value="item.name"
              :is-active="item.name === router.currentRoute.value.name"
              :data-active="item.name === router.currentRoute.value.name ? 'true' : 'false'"
              @click="router.push({ name: item.name })"
              :aria-label="t('iconButton.navSidebar.navSidebar.navigateToPage')"
            >
              <component
                :is="item.icon"
                :size="18"
                class="nav-sidebar-item-icon"
              />
              <span
                class="nav-sidebar-item-label"
                aria-hidden="true"
              >{{ item.title }}</span>
            </Button>
          </TooltipTrigger>
          <TooltipContent
            :side="inlineEndSide"
            :side-offset="12"
          >
            <div class="nav-sidebar__tooltip-row">
              <span>{{ item.title }}</span>
              <ContextMenuShortcut v-if="getPageShortcutLabel(item.name)">
                {{ getPageShortcutLabel(item.name) }}
              </ContextMenuShortcut>
            </div>
          </TooltipContent>
        </Tooltip>

        <!--
          FORK-MODIFICATION 2026-12-02（用户侧栏调整）——
          「个人资料」图标：排在「快速访问」图标正下方。

          快速访问图标本身就是仪表盘那颗按钮（悬停时浮出快速访问面板），
          所以「下方」指的就是它在图标轨上的下一位。

          面板里列出个人资料文件夹，可拖拽排序、右键改指向；
          编辑弹窗挂在侧栏这一层（面板在 hover Tooltip 里会被卸载）。
        -->
        <Tooltip
          v-if="isDashboardPage(item) && isSectionVisible('personal')"
          :open="personalTooltipOpen"
          @update:open="handlePersonalPanelOpenChange"
        >
          <TooltipTrigger as-child>
            <Button
              class="nav-sidebar-item"
              size="icon"
              data-test="personal-profile-button"
              data-nav-rail-trigger="personal"
              :aria-label="t('personalProfile')"
            >
              <UserIcon
                :size="18"
                class="nav-sidebar-item-icon"
              />
              <span
                class="nav-sidebar-item-label"
                aria-hidden="true"
              >{{ t('personalProfile') }}</span>
            </Button>
          </TooltipTrigger>
          <TooltipContent
            :side="inlineEndSide"
            align="start"
            :side-offset="12"
            :collision-padding="6"
            class="nav-sidebar__personal-tooltip"
          >
            <PersonalNavPanel
              @close="handleNavPanelClose('personal')"
              @edit-target="handleEditPersonalDirectory"
              @context-menu-open-change="handlePersonalContextMenuOpenChange"
            />
          </TooltipContent>
        </Tooltip>
      </template>

      <Tooltip
        v-if="isSectionVisible('remote')"
        :open="remoteTooltipOpen"
        @update:open="handleRemotePanelOpenChange"
      >
        <TooltipTrigger as-child>
          <Button
            class="nav-sidebar-item"
            size="icon"
            data-test="remote-nav-button"
            data-nav-rail-trigger="remote"
            :aria-label="t('iconButton.navSidebar.navSidebar.openRemoteLocations')"
          >
            <CloudIcon
              :size="18"
              class="nav-sidebar-item-icon"
            />
            <span
              class="nav-sidebar-item-label"
              aria-hidden="true"
            >{{ t('iconButton.navSidebar.navSidebar.openRemoteLocations') }}</span>
          </Button>
        </TooltipTrigger>
        <TooltipContent
          :side="inlineEndSide"
          align="start"
          :side-offset="12"
          :collision-padding="6"
          class="nav-sidebar__remote-tooltip"
        >
          <RemoteNavPanel
            @add="openRemoteCreate"
            @open-settings="openRemoteSettings"
            @open-network-settings="openNetworkDriveSettings"
            @open="handleRemoteOpen"
            @edit="handleRemoteEdit"
            @close="handleNavPanelClose('remote')"
          />
        </TooltipContent>
      </Tooltip>

      <!--
        FORK-MODIFICATION 2026-12-02（用户侧栏调整）——
        「驱动器」图标：原先侧栏底部那一列盘符按钮合并成这一颗，
        位置挪到「远程连接设置」云图标的正下方，鼠标悬停展开所有分区。

        「网络驱动器」不再占图标轨上的一颗 —— 它并进了上面那张悬停面板
        （远程面板里的「网络驱动器」那一行），设置页那边则落到第三个标签页。
      -->
      <Tooltip
        v-if="isSectionVisible('drives')"
        :open="drivesTooltipOpen"
        @update:open="handleDrivesPanelOpenChange"
      >
        <TooltipTrigger as-child>
          <Button
            class="nav-sidebar-item"
            size="icon"
            data-test="drives-button"
            data-nav-rail-trigger="drives"
            :aria-label="t('drives')"
          >
            <HardDriveIcon
              :size="18"
              class="nav-sidebar-item-icon"
            />
            <span
              class="nav-sidebar-item-label"
              aria-hidden="true"
            >{{ t('drives') }}</span>
          </Button>
        </TooltipTrigger>
        <TooltipContent
          :side="inlineEndSide"
          align="start"
          :side-offset="12"
          :collision-padding="6"
          class="nav-sidebar__drives-tooltip"
        >
          <DrivesNavPanel
            :drives="drives"
            @close="handleNavPanelClose('drives')"
          />
        </TooltipContent>
      </Tooltip>

      <Tooltip
        v-for="registration in sortedExtensionPages"
        :key="registration.page.id"
      >
        <TooltipTrigger as-child>
          <Button
            class="nav-sidebar-item"
            size="icon"
            :is-active="isExtensionPageActive(registration.page.id)"
            :data-active="isExtensionPageActive(registration.page.id) ? 'true' : 'false'"
            @click="openExtensionPage(registration.page.id)"
            :aria-label="t('iconButton.navSidebar.navSidebar.openExtensionPage')"
          >
            <component
              :is="getLucideIcon(registration.page.icon) ?? BlocksIcon"
              :size="18"
              class="nav-sidebar-item-icon"
            />
            <span
              class="nav-sidebar-item-label"
              aria-hidden="true"
            >{{ registration.page.title }}</span>
          </Button>
        </TooltipTrigger>
        <TooltipContent
          :side="inlineEndSide"
          :side-offset="12"
        >
          <div class="nav-sidebar__tooltip-row">
            <span>{{ registration.page.title }}</span>
            <ContextMenuShortcut v-if="getExtensionPageShortcutLabel(registration.page.id)">
              {{ getExtensionPageShortcutLabel(registration.page.id) }}
            </ContextMenuShortcut>
          </div>
        </TooltipContent>
      </Tooltip>
    </div>

    <div class="nav-sidebar-spacer" />

    <!--
      FORK-MODIFICATION 2026-12-02（用户侧栏调整）——
      「设置」图标从图标轨中间挪到侧栏**最底部**，单独占一块。
      盘符列之下、页面之内，是这类低频设置入口的惯例位置。
    -->
    <div class="nav-sidebar-footer">
      <Tooltip>
        <TooltipTrigger as-child>
          <Button
            class="nav-sidebar-item"
            size="icon"
            data-test="nav-sidebar-toggle"
            :aria-label="sidebarToggleLabel"
            :aria-expanded="isSidebarExpanded"
            @click="toggleSidebar"
          >
            <component
              :is="isSidebarExpanded ? ChevronsLeftIcon : ChevronsRightIcon"
              :size="18"
              class="nav-sidebar-item-icon"
            />
            <span
              class="nav-sidebar-item-label"
              aria-hidden="true"
            >{{ sidebarToggleLabel }}</span>
          </Button>
        </TooltipTrigger>
        <TooltipContent
          :side="inlineEndSide"
          :side-offset="12"
        >
          <div class="nav-sidebar__tooltip-row">
            <span>{{ sidebarToggleLabel }}</span>
          </div>
        </TooltipContent>
      </Tooltip>
      <Tooltip>
        <TooltipTrigger as-child>
          <Button
            class="nav-sidebar-item"
            size="icon"
            data-test="nav-sidebar-settings"
            :value="settingsPage?.name"
            :is-active="settingsPage?.name === router.currentRoute.value.name"
            :data-active="settingsPage?.name === router.currentRoute.value.name ? 'true' : 'false'"
            @click="openSettingsPage"
            :aria-label="t('iconButton.navSidebar.navSidebar.openSettings')"
          >
            <component
              :is="settingsPage?.icon"
              :size="18"
              class="nav-sidebar-item-icon"
            />
            <span
              class="nav-sidebar-item-label"
              aria-hidden="true"
            >{{ settingsPage?.title }}</span>
          </Button>
        </TooltipTrigger>
        <TooltipContent
          :side="inlineEndSide"
          :side-offset="12"
        >
          <div class="nav-sidebar__tooltip-row">
            <span>{{ settingsPage?.title }}</span>
            <ContextMenuShortcut v-if="getPageShortcutLabel('settings')">
              {{ getPageShortcutLabel('settings') }}
            </ContextMenuShortcut>
          </div>
        </TooltipContent>
      </Tooltip>
    </div>

    <!-- FORK-MODIFICATION: 批次 58 —— 收藏编辑弹窗（标题 / 路径 / 分类）。 -->
    <FavoriteEditDialog
      v-model:open="favoriteEditDialogOpen"
      :favorite="favoriteEditTarget"
    />

    <!--
      FORK-MODIFICATION 2026-12-02 —— 个人资料文件夹的编辑弹窗。

      与收藏编辑弹窗同理：弹窗挂在侧栏这一层，不挂在面板里 ——
      面板整体在 hover 驱动的 TooltipContent 里，鼠标一移开就被卸载，
      挂在它里面的弹窗会跟着一起消失。
    -->
    <UserDirectoryEditorDialog
      v-model:open="personalDirectoryEditorOpen"
      :directory="personalDirectoryEditorTarget"
      @save="handleSavePersonalDirectory"
      @delete="handleDeletePersonalDirectory"
    />
  </div>
</template>

<style scoped>
.nav-sidebar {
  position: relative;
  z-index: 10;
  display: flex;
  overflow: hidden;
  width: var(--nav-sidebar-width);
  height: calc(100vh - 12px);
  flex-direction: column;
  flex-shrink: 0;
  border-radius: var(--radius-sm);
  margin: 6px;

  /* FORK-MODIFICATION 2026-10-29（AFM UI 重设计）：图标轨底色改走 token，
     让「跃动活力」那套能把整条轨换成深钢蓝。默认宽度仍由 --nav-sidebar-width 决定（42px 不变）。 */
  background-color: hsl(var(--surface-sidebar));

  /* FORK-MODIFICATION 2026-12-22：展开/收起时宽度平滑过渡。 */
  transition: width 260ms cubic-bezier(0.22, 1, 0.36, 1);
}

.nav-sidebar--expanded {
  width: 184px;
}

/* 滑动式选中指示器：位置由激活按钮的实测矩形驱动（见 script）。 */
.nav-sidebar__indicator {
  position: absolute;
  z-index: 0;
  top: 0;
  left: 0;
  border-radius: var(--radius-sm);

  /* FORK-MODIFICATION 2026-12-22：选中指示器加左侧品牌色强调线，提高浅色主题下可见度。 */
  background-color: hsl(var(--primary) / 20%);
  box-shadow: inset 2px 0 0 hsl(var(--primary));
  opacity: 0;
  pointer-events: none;
  transition:
    transform 280ms cubic-bezier(0.22, 1, 0.36, 1),
    width 260ms cubic-bezier(0.22, 1, 0.36, 1),
    height 200ms ease,
    opacity 150ms ease;
  will-change: transform;
}

.nav-sidebar__indicator--ready {
  transition:
    transform 280ms cubic-bezier(0.22, 1, 0.36, 1),
    width 260ms cubic-bezier(0.22, 1, 0.36, 1),
    height 200ms ease,
    opacity 150ms ease;
}

.nav-sidebar-header {
  position: relative;
  z-index: 1;
  display: flex;
  height: var(--window-toolbar-height);
  height: 40px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--radius-sm);
  margin-bottom: 12px;
  background-color: hsl(var(--surface-sidebar));
  transition: padding-inline-start 260ms cubic-bezier(0.22, 1, 0.36, 1);
}

.nav-sidebar-items {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 4px;
  gap: 12px;
}

.nav-sidebar-spacer {
  flex: 1;
}

/*
 * 侧栏最底部的「设置」按钮（用户 2026-12-02）。
 *
 * 它单独占一块，跟上面的盘符列之间留一点呼吸 ——
 * 放在同一列里会被看成一堆盘符里的一个。
 */

.nav-sidebar-footer {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  flex-shrink: 0;
  align-items: center;
  padding: 4px;
  padding-bottom: 12px;
  gap: 4px;
}

.nav-sidebar-item {
  position: relative;
  z-index: 1;
  display: flex;
  width: 28px;
  height: 28px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  padding: 0;
  border-radius: var(--radius-sm);
  background-color: transparent;
  cursor: pointer;

  /* FORK-MODIFICATION 2026-12-22：收紧态标签折叠后仍保留 gap 会把图标推左，这里归零；
     展开态再恢复 8px 间距。 */
  gap: 0;
  transition:
    width 260ms cubic-bezier(0.22, 1, 0.36, 1),
    background-color 0.15s ease;
}

.nav-sidebar-item:hover {
  background-color: hsl(var(--foreground) / 3%);
}

.nav-sidebar-item[is-active="true"] {
  background-color: transparent;
}

.nav-sidebar-item-icon {
  flex-shrink: 0;
  stroke: hsl(var(--nav-rail-foreground));
}

.nav-sidebar-item[is-active="true"] .nav-sidebar-item-icon,
.nav-sidebar-item[data-active="true"] .nav-sidebar-item-icon {
  stroke: hsl(var(--primary));
}

.nav-sidebar-item-label {
  overflow: hidden;
  max-width: 0;
  color: hsl(var(--nav-rail-foreground));
  font-size: 0.75rem;
  font-weight: 500;
  line-height: 1;
  margin-inline-start: 0;
  opacity: 0;
  pointer-events: none;
  text-overflow: ellipsis;
  transition:
    max-width 220ms ease,
    margin-inline-start 220ms ease,
    opacity 160ms ease;
  white-space: nowrap;
}

.nav-sidebar-item[is-active="true"] .nav-sidebar-item-label,
.nav-sidebar-item[data-active="true"] .nav-sidebar-item-label {
  color: hsl(var(--primary));
}

.nav-sidebar--expanded .nav-sidebar-header {
  justify-content: flex-start;
  padding-inline-start: 11px;
}

.nav-sidebar--expanded .nav-sidebar-items,
.nav-sidebar--expanded .nav-sidebar-footer {
  align-items: stretch;
}

.nav-sidebar--expanded .nav-sidebar-item {
  width: 100%;
  justify-content: flex-start;
  gap: 8px;
  padding-inline: 6px;
}

.nav-sidebar--expanded .nav-sidebar-item-label {
  max-width: 140px;
  margin-inline-start: 2px;
  opacity: 1;
}

</style>

<style>
.sigma-ui-tooltip-content.nav-sidebar__quick-access-tooltip {
  overflow: visible;
  padding: 0;
  border: 1px solid hsl(var(--border) / 50%);
  margin-top: 0;
}

/* FORK-MODIFICATION: 需求 N3① 删掉「仪表盘 Alt+3」标题行后，
   原 `.nav-sidebar__quick-access-title` 已无对应元素，一并删除。 */

/* 远程面板与盘符面板一样，去掉气泡自身的内边距与边框，由面板自己排版。 */
.sigma-ui-tooltip-content.nav-sidebar__remote-tooltip {
  padding: 0;
  border: none;
  background: transparent;
}

/* FORK-MODIFICATION 2026-12-02 —— 驱动器面板与个人资料面板同样由面板自己排版。 */
.sigma-ui-tooltip-content.nav-sidebar__drives-tooltip {
  padding: 0;
  border: none;
  background: transparent;
}

.sigma-ui-tooltip-content.nav-sidebar__personal-tooltip {
  padding: 0;
  border: none;
  background: transparent;
}

.nav-sidebar__tooltip-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

/* FORK-MODIFICATION 2026-12-22：选中底色由滑动指示器统一承担，
   主题里给 [is-active] 写的背景要压掉，否则指示器会被按钮底色盖住。 */

html[data-afm-theme] .nav-sidebar .nav-sidebar-item[is-active="true"] {
  background-color: transparent;
}

</style>
