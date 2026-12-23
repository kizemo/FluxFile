// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION: 字体大小三档（需求 3，2026-10-31）。
// 档位类型只有**一份**定义，在 @/utils/font-size —— 这里不再另起一份。
import type { FontSizeTier } from '@/utils/font-size';

type NestedPaths<T, K extends keyof T = keyof T> = K extends string
  ? T[K] extends Record<string, unknown>
    ? T[K] extends unknown[]
      ? K
      : K | `${K}.${NestedPaths<T[K]>}`
    : K
  : never;

type GetNestedValue<T, P extends string> = P extends keyof T
  ? T[P]
  : P extends `${infer K}.${infer Rest}`
    ? K extends keyof T
      ? GetNestedValue<T[K], Rest>
      : never
    : never;

export type UserSettingsPath = NestedPaths<UserSettings>;

export type UserSettingsValue<P extends UserSettingsPath> = GetNestedValue<UserSettings, P>;

export type HomeBannerPosition = {
  positionX: number;
  positionY: number;
  zoom: number;
};

export type HomeBannerPositions = Record<string, HomeBannerPosition>;

export type CustomBackgroundMediaItem = {
  path: string;
  id: string;
};

export type CustomBackgroundMedia = CustomBackgroundMediaItem[];

export type UserDirectoryCustomization = {
  title?: string;
  path?: string;
  icon?: string;
  deleted?: boolean;
};

export type UserDirectoriesCustomizations = Record<string, UserDirectoryCustomization>;

export type MixBlendMode
  = | 'normal'
    | 'darken'
    | 'multiply'
    | 'color-burn'
    | 'lighten'
    | 'screen'
    | 'color-dodge'
    | 'plus-lighter'
    | 'overlay'
    | 'soft-light'
    | 'hard-light'
    | 'difference'
    | 'exclusion'
    | 'color'
    | 'luminosity';

export type InfusionBlendTarget = 'ui' | 'fill';

export type InfusionPageSettings = {
  blur: number;
  mediaContrast: number;
  mediaBrightness: number;
  opacity: number;
  noise: number;
  noiseScale: number;
  mixBlendMode: MixBlendMode;
  blendTarget: InfusionBlendTarget;
  blendTint: string;
  background: {
    type: 'image' | 'video';
    path: string;
    index: number;
    mediaId?: string;
  };
};

export type InfusionPage = '' | 'home' | 'navigator' | 'dashboard' | 'settings' | 'extensions';

export type InfusionSettings = {
  enabled: boolean;
  sameSettingsForAllPages: boolean;
  selectedPageToCustomize: InfusionPage;
  pauseVideoWhenIdle: boolean;
  pages: Record<InfusionPage, InfusionPageSettings>;
};

export type VisualFiltersSettings = {
  brightness: number;
  contrast: number;
  dialogOverlayBlur: number;
};

export type ShortcutKeys = {
  ctrl?: boolean;
  alt?: boolean;
  shift?: boolean;
  meta?: boolean;
  key: string;
};

export type UserShortcutStoredValue = ShortcutKeys | Array<ShortcutKeys | null>;

export type ShortcutId
  = 'toggleGlobalSearch'
    | 'switchToHomePage'
    | 'switchToNavigatorPage'
    | 'switchToDashboardPage'
    | 'switchToSettingsPage'
    | 'switchToExtensionsPage'
    | 'navigatePageBack'
    | 'navigatePageForward'
    | 'toggleFilter'
    | 'toggleSettingsSearch'
    | 'toggleCommandPalette'
    | 'toggleAddressBar'
    | 'openEntry'
    | 'toggleSplitView'
    | 'createNewFile'
    | 'createNewDirectory'
    | 'copyCurrentDirectoryPath'
    | 'openCopiedPath'
    | 'copy'
    | 'cut'
    | 'paste'
    | 'selectAll'
    | 'delete'
    | 'deletePermanently'
    | 'rename'
    | 'escape'
    | 'quickView'
    | 'print'
    | 'properties'
    | 'openNewTab'
    | 'duplicateCurrentTab'
    | 'closeCurrentTab'
    | 'restoreLastClosedTab'
    | 'switchToNextTab'
    | 'switchToPreviousTab'
    | 'openTerminal'
    | 'openTerminalAdmin'
    | 'navigateUp'
    | 'navigateDown'
    | 'navigateLeft'
    | 'navigateRight'
    | 'openSelected'
    | 'navigateHistoryBack'
    | 'navigateHistoryForward'
    | 'goUpDirectory'
    | 'switchToLeftPane'
    | 'switchToRightPane'
    | 'reloadCurrentDirectory'
    | 'uiZoomIncrease'
    | 'uiZoomDecrease'
    | 'toggleFullscreen';

/**
 * 持久化的快捷键绑定表。
 *
 * 键有两种格式：
 * - 新格式：动作注册表 id（`sigma.shortcut.<shortcutId>`）
 * - 旧格式：历史 `ShortcutId`，只为兼容既有用户数据保留，读取时自动回落到旧逻辑
 *
 * 值与旧格式一致：单槽是一个键位组合，多槽是按槽位排列的数组。
 */
export type UserShortcuts = Partial<Record<string, UserShortcutStoredValue>>;

export type ShortcutUserAlternateChordSlots = Partial<Record<ShortcutId, number[]>>;

export type GlobalShortcutId = 'launchApp';

export type UserGlobalShortcuts = Partial<Record<GlobalShortcutId, string>>;

export type AppUpdatesSettings = {
  autoCheck: boolean;
  lastCheckTimestamp: number;
};

export type ChangelogSettings = {
  showOnUpdate: boolean;
  lastSeenVersion: string;
};

// 上游 #578（a7e7d05a）新增：可选默认终端。
export type DefaultTerminalMode = 'system' | 'detected' | 'custom';

export type DefaultTerminalSettings = {
  mode: DefaultTerminalMode;
  terminalId: string;
  customCommand: string;
  customArgs: string;
};

export type PerformanceSettings = {
  prelaunchQuickViewWindow: boolean;
  prelaunchPrintViewWindow: boolean;
};

export type TextSettings = {
  font: string;
  // FORK-MODIFICATION: 字体大小三档（需求 3，2026-10-31）。
  // 三档是「默认 / 大 / 特大」，对应绝对 px 偏移 0 / 2 / 4。
  // 档位类型只有**一份**定义，见 @/utils/font-size
  // （本文件曾经另起过一份 'xlarge'，与真实档位名 'extra-large' 漂移过）。
  // 可选：升级前的存档里没有这个字段，读侧必须兜得住（见 resolveFontSizeOffset）。
  fontSize?: FontSizeTier;
};

export type ClipboardSettings = {
  showToolbarForExternalImages: boolean;
  showToolbarForExternalPaths: boolean;
};

// FORK-MODIFICATION: 新增 `frequent` / `history` 两个 section（需求 N3②）。
// 点击这两个 section 会切到仪表盘对应页签，见 `useRestoredActiveTab` 的反向 watch。
export type QuickAccessSectionId = 'favorites' | 'tagged' | 'frequent' | 'history';

// FORK-MODIFICATION 2026-12-21（P2-1 轻量布局编辑器）：
// 侧栏区块 / 工具栏按钮的显隐。id 用稳定的字符串字面量，不存标题或图标
// （标题与图标会变，id 才是稳定标识）。读取侧一律按「不等于 false 即可见」
// 兜底，见 @/modules/settings/utils/layout-editor —— 这样升级装机缺键时
// 保持现状，不会凭空把区块藏起来。
export type LayoutSidebarSectionId = 'quickAccess' | 'personal' | 'remote' | 'drives';

export type LayoutToolbarButtonId = 'commandPalette' | 'lanShare' | 'statusCenter' | 'globalSearch';

export type LayoutEditorSettings = {
  sidebarSections: Record<LayoutSidebarSectionId, boolean>;
  toolbarButtons: Record<LayoutToolbarButtonId, boolean>;
};

// FORK-MODIFICATION 2026-12-23（批次 125）：Slint 原生壳的持久化设置。
// 原生壳启动时读取这些键恢复上次的主题与快捷键开关，变更时原子写回。
// `theme` 允许放原生壳专属 id（如 `base-light` / `base-dark`），
// 只在原生壳内使用，不影响 Vue 的 `theme` 字段。
export type NativeShellSettings = {
  theme: string;
  // FORK-MODIFICATION 2026-12-23（批次 126）：信息面板可见性。
  infoPanelVisible: boolean;
  // FORK-MODIFICATION 2026-12-24（批次 129）：原生壳启动目录，空串表示用户主目录。
  defaultDirectory: string;
  shortcuts: Record<'back' | 'forward' | 'up' | 'refresh' | 'select_all' | 'clear_selection', boolean>;
};

export type UserSettings = {
  language: LocalizationLanguage;
  theme: Theme;
  // FORK-MODIFICATION 2026-12-22（批次 116）：主色调。
  // 「跟随主题」= 不做任何覆盖，让主题自己的主色说话；
  // 其余取值 = 在主题变量之上再叠一层主色调变量（换主色调即换全站外观）。
  accentColor: AccentColorId;
  text: TextSettings;
  transparentToolbars: boolean;
  dateTime: DateTime;
  navigator: UserSettingsNavigator;
  globalSearch: UserSettingsGlobalSearch;
  UIZoomLevel?: number;
  showHomeBanner: boolean;
  homeBannerIndex: number;
  homeBannerMediaId: string;
  homeBannerPauseVideoWhenIdle: boolean;
  customBackgroundMedia: CustomBackgroundMedia;
  homeBannerPositions: HomeBannerPositions;
  driveCard: DriveCardSettings;
  clipboard: ClipboardSettings;
  userDirectories: UserDirectoriesCustomizations;
  // FORK-MODIFICATION 2026-12-02：个人资料文件夹的显示顺序（存 directory id）。
  // 与 `quickAccessSectionOrder` 同一套做法：只存 id 数组，不存标题 / 路径 ——
  // 标题与路径会变，id 才是稳定标识。
  userDirectoryOrder?: string[];
  infusion: InfusionSettings;
  visualFilters: VisualFiltersSettings;
  settingsCurrentTab: string;
  shortcuts?: UserShortcuts;
  shortcutUserAlternateChordSlots?: ShortcutUserAlternateChordSlots;
  globalShortcuts?: UserGlobalShortcuts;
  focusWindowOnDriveConnected: boolean;
  preventDropdownCloseFocusReturn: boolean;
  quickAccessOnHover: boolean;
  quickAccessSectionOrder: QuickAccessSectionId[];
  // FORK-MODIFICATION 2026-12-21（P2-1 轻量布局编辑器）：
  // 必须出现在默认对象里 —— 允许键集合（buildAllowedUserSettingsStorageKeys）
  // 从默认对象派生，缺了它读侧不认、写侧也存不进去。
  layoutEditor: LayoutEditorSettings;
  // FORK-MODIFICATION 2026-12-23（批次 125）：Slint 原生壳设置持久化。
  // 必须出现在默认对象里 —— 允许键集合从默认对象派生，缺了它读侧不认、写侧存不进去。
  nativeShell: NativeShellSettings;
  tooltipDelayMs: number;
  launchAtStartup: boolean;
  launchAtStartupHidden: boolean;
  startupPage: StartupPage;
  customStartupPath: string;
  lastRoute: LastRoute;
  performance: PerformanceSettings;
  appUpdates: AppUpdatesSettings;
  changelog: ChangelogSettings;
  terminal: DefaultTerminalSettings;
};

export type UserSettingsGlobalSearch = {
  scanDepth: number;
  autoScanPeriodMinutes: number;
  autoReindexWhenIdle: boolean;
  ignoredPaths: string[];
  selectedDriveRoots: string[];
  parallelScan: boolean;
  resultLimit: number;
  includeFiles: boolean;
  includeDirectories: boolean;
  exactMatch: boolean;
  typoTolerance: boolean;
  lastManualCancelTime: number | null;
};

export type DriveSpaceIndicatorStyle = 'linearVertical' | 'linearHorizontal' | 'linearHorizontalCentered' | 'circular';

export type DriveCardSettings = {
  showSpaceIndicator: boolean;
  spaceIndicatorStyle: DriveSpaceIndicatorStyle;
};

export type LocalizationLanguage = {
  name: string;
  locale: string;
  isHumanReviewed: boolean;
  isRtl: boolean;
};

// FORK-MODIFICATION 2026-10-30（AFM 3.6.7 · 主题精简）：六套 macOS Finder 风格主题与
// 系统自带的「亮色（开发中）」已从**可选主题**中下架（见 `registry.ts` 的 `BUILTIN_THEME_IDS`）。
// 但 `light` 必须保留在本类型里：它是 `ResolvedBuiltinThemeId` 与浅色 token 基座
// （`src/styles/vars.css` 的 `:root`），AFM 浅色主题与扩展主题的 `baseTheme` 都依赖它。
export type BuiltinThemeId
  = | 'light'
    | 'dark'
    | 'system'
    // FORK-MODIFICATION 2026-10-29（AFM UI 重设计）：三套品牌重设计主题
    // （暖纸浅色 / 暖纸暗色 / 跃动活力），与经典主题（暗色 / 跟随系统）并存可切换。
    // 这三个 id 与 `src/modules/themes/afm-themes.ts` 里的 `AFM_THEME_IDS` 一一对应，
    // 该文件有单测断言两边不漂移。
    | 'afm-warm-light'
    | 'afm-warm-dark'
    | 'afm-vivid-light'
    | 'afm-cool-light'
    // FORK-MODIFICATION 2026-12-22（批次 116 · 方向 A「柔光通透」）：
    // 新增的第 5 套 AFM 主题。原有四套与经典暗色主题全部保留，可在设置页自行选择。
    | 'afm-soft-light';
export type Theme = BuiltinThemeId | `extension:${string}:${string}`;

// FORK-MODIFICATION 2026-12-22（批次 116）：主色调取值。
// 'theme' = 跟随主题（不覆盖，主题自己的主色说话）；
// 其余 = 预置的搭配色（暖橙 / 湖蓝 / 翠绿 / 紫罗兰 / 樱粉 / 琥珀）。
export type AccentColorId
  = | 'theme'
    | 'orange'
    | 'blue'
    | 'green'
    | 'purple'
    | 'pink'
    | 'amber';
export type NavigatorIconTheme = string;

export type DateTime = {
  month: 'numeric' | 'short' | 'long';
  regionalFormat: {
    code: string;
    name: string;
  };
  autoDetectRegionalFormat: boolean;
  hour12: boolean;
  showRelativeDates: boolean;
  properties: {
    showSeconds: boolean;
    showMilliseconds: boolean;
  };
};

export type ListColumnVisibility = {
  kind: boolean;
  links: boolean;
  linkTarget: boolean;
  linkStatus: boolean;
  items: boolean;
  size: boolean;
  availableSpace: boolean;
  modified: boolean;
  created: boolean;
  tags: boolean;
};

export type ListColumnWidths = {
  name?: number;
  items?: number;
  size?: number;
  availableSpace?: number;
  modified?: number;
  created?: number;
  tags?: number;
  kind?: number;
  links?: number;
  linkStatus?: number;
};

export type ListColumnFlexWeights = {
  name?: number;
  items?: number;
  size?: number;
  availableSpace?: number;
  modified?: number;
  created?: number;
  tags?: number;
  kind?: number;
  links?: number;
  linkStatus?: number;
};

export type ListReorderableColumnId
  = | 'items'
    | 'size'
    // FORK-MODIFICATION 2026-10-20（用户 2026-10-20 00:05 附图要求）：
    // 列表视图在「大小」右侧加一列「可用空间」。
    | 'availableSpace'
    | 'modified'
    | 'created'
    | 'tags'
    | 'kind'
    | 'links'
    | 'linkStatus';

export type ListColumnOrder = ListReorderableColumnId[];

export type ListSortColumn = 'name' | 'kind' | 'links' | 'items' | 'size' | 'modified' | 'created' | 'linkStatus' | 'tags';

export type ListSortDirection = 'asc' | 'desc';

export type LastTabCloseBehavior = 'createDefaultTab' | 'closeWindow' | 'navigateToHomePage';

export type StartupPage = 'last' | 'home' | 'dashboard' | 'navigator' | 'customPath';

export type RestorableRouteName
  = 'home'
    | 'navigator'
    | 'dashboard'
    | 'settings'
    | 'extensions'
    | 'extension-page';

export type LastRoute = {
  name: RestorableRouteName;
  fullPageId: string;
};

export type DefaultDirectoryKind = 'userHome' | 'locations' | 'custom';

export type DefaultDirectorySettings = {
  kind: DefaultDirectoryKind;
  customPath: string;
};

export type SplitViewMode = 'split' | 'linked';

// FORK-MODIFICATION 2026-12-21（P2-2 Photos 视图）：新增 photos 布局（行为借鉴 Arke）。
export type NavigatorFolderLayoutName = 'list' | 'grid' | 'tree' | 'photos';

export type NavigatorFolderSettings = {
  layout: NavigatorFolderLayoutName;
  listSortColumn: ListSortColumn | null;
  listSortDirection: ListSortDirection;
  gridSortColumn: ListSortColumn | null;
  gridSortDirection: ListSortDirection;
  showHiddenFiles: boolean;
};

export type NavigatorFolderSettingsMap = Record<string, NavigatorFolderSettings>;

export type UserSettingsNavigator = {
  lastTabCloseBehavior: LastTabCloseBehavior;
  defaultDirectory: DefaultDirectorySettings;
  boldActiveTabTitle: boolean;
  layout: NavigatorLayout;
  infoPanel: UserSettingsNavigatorInfoPanel;
  showHiddenFiles: boolean;
  splitViewMode: SplitViewMode;
  folderSettings: NavigatorFolderSettingsMap;
  folderIconTheme: NavigatorIconTheme;
  fileIconTheme: NavigatorIconTheme;
  listColumnVisibility: ListColumnVisibility;
  listColumnFillWidth: boolean;
  listColumnWidths: ListColumnWidths;
  listColumnFlexWeights: ListColumnFlexWeights;
  listColumnOrder: ListColumnOrder;
  listSortColumn: ListSortColumn | null;
  listSortDirection: ListSortDirection;
  // FORK-MODIFICATION: 可关闭的文件夹优先排序（上游 #529/#481/#482）
  foldersFirst: boolean;
  gridSortColumn: ListSortColumn | null;
  gridSortDirection: ListSortDirection;
  enableBoxSelection: boolean;
  // FORK-MODIFICATION: 列表视图缩略图开关（上游 #231）
  showListThumbnails: boolean;
  // FORK-MODIFICATION: 缩略图大小四档（small / medium / large / xlarge），默认 medium。
  //   缩略图像素 32 / 48 / 64 / 80，行高联动 48 / 64 / 80 / 96 逻辑像素。
  //   其余档位参数（带说明行高、网格卡高、网格最小列宽）不要在这里抄第二份，
  //   唯一度量来源是 navigator/components/file-browser/utils/file-browser-thumbnail-sizes.ts。
  thumbnailSize: 'small' | 'medium' | 'large' | 'xlarge';
  increaseFileViewGaps: boolean;
  // FORK-MODIFICATION: sidebar tree toggle persistence (issue #499)
  showFolderTree?: boolean;
};

export type UserSettingsNavigatorInfoPanel = {
  show: boolean;
  dynamicSize: boolean;
  widthPx: number | null;
  previewHeightPx: number | null;
  showFullSizeImagePreview: boolean;
  muteVideoPreviewByDefault: boolean;
  autoplayVideoPreview: boolean;
  // FORK-MODIFICATION 2026-11-29: 移植上游 #652 —— 哪些类型自动加载预览、
  // 大文件阈值多少。
  autoPreviewFileTypes: InfoPanelAutoPreviewFileTypes;
  autoPreviewMaxSizeMb: number;
};

/**
 * 信息面板能预览的文件类型。
 *
 * 与 `QuickViewFileType`（`src/stores/runtime/quick-view.ts`）一致：
 * 快速查看判定为 `unsupported` 的类型不参与自动预览开关。
 */
export type InfoPanelPreviewFileType = 'image' | 'video' | 'audio' | 'pdf' | 'text';

export type InfoPanelAutoPreviewFileTypes = Record<InfoPanelPreviewFileType, boolean>;

export type NavigatorLayout = {
  type: {
    // FORK-MODIFICATION 2026-12-21（P2-2）：photosLayout / photos 加入布局枚举。
    title: 'compactListLayout' | 'listLayout' | 'gridLayout' | 'treeLayout' | 'photosLayout';
    name: 'compact-list' | 'list' | 'grid' | 'tree' | 'photos';
  };
  dirItemOptions: {
    title: {
      height: number;
    };
    directory: {
      height: number;
    };
    file: {
      height: number;
    };
  };
};
