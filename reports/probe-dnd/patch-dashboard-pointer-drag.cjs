// One-shot patcher for src/modules/dashboard/pages/dashboard.vue:
// swap the HTML5 drag-and-drop wiring for pointer-event drag.
//
// Every replacement must match EXACTLY once; otherwise the script aborts and
// writes nothing. The file keeps its UTF-8 BOM (read/write both use utf8, so
// the leading \uFEFF survives the round trip).
const fs = require('fs');
const path = require('path');

const repo = path.resolve(__dirname, '..', '..');
const file = path.join(repo, 'src', 'modules', 'dashboard', 'pages', 'dashboard.vue');

let text = fs.readFileSync(file, 'utf8');
const hadBom = text.charCodeAt(0) === 0xfeff;

function replaceOnce(label, from, to) {
  const first = text.indexOf(from);

  if (first === -1) {
    throw new Error('NOT_FOUND: ' + label);
  }

  if (text.indexOf(from, first + 1) !== -1) {
    throw new Error('NOT_UNIQUE: ' + label);
  }

  text = text.slice(0, first) + to + text.slice(first + from.length);
  console.log('OK', label);
}

function replaceRegion(label, startMarker, endMarker, to) {
  const start = text.indexOf(startMarker);
  const end = text.indexOf(endMarker, start + startMarker.length);

  if (start === -1) {
    throw new Error('START_NOT_FOUND: ' + label);
  }

  if (end === -1) {
    throw new Error('END_NOT_FOUND: ' + label);
  }

  text = text.slice(0, start) + to + text.slice(end);
  console.log('OK', label);
}

// ── 1. imports ─────────────────────────────────────────────────────────────
replaceOnce(
  'imports',
  [
    '// FORK-MODIFICATION 2026-10-31：拖放落点判定（指针落在目标框的哪一半）。',
    'import { getDropPlacement, getElementRect } from \'@/modules/dashboard/utils/drop-placement\';',
    'import type { DropPlacement } from \'@/stores/storage/utils/favorites-order\';',
  ].join('\n'),
  [
    '// FORK-MODIFICATION 2026-10-31：拖放落点判定（指针落在目标框的哪一半）。',
    '// FORK-MODIFICATION 2026-12-03：落点判定搬进 use-pointer-drag-reorder，这里只留类型。',
    'import type { DropPlacement } from \'@/stores/storage/utils/favorites-order\';',
    'import { usePointerDragReorder } from \'@/modules/dashboard/composables/use-pointer-drag-reorder\';',
  ].join('\n'),
);

// ── 2. drag state + pointer drag wiring (replaces the old HTML5 block) ─────
replaceRegion(
  'drag-state-block',
  '// FORK-MODIFICATION: 2026-10-31 —— 收藏夹排序（拖拽 + 上移 / 下移）。',
  '/**\n * 分类能不能上移 / 下移。',
  [
    '// FORK-MODIFICATION: 2026-10-31 —— 收藏夹排序（拖拽 + 上移 / 下移）。',
    '//',
    '// 两条交互路径落到**同一份数据**上：',
    '//   - 上移 / 下移按钮 → store.moveFavoriteCategory / moveFavoriteWithinCategory',
    '//   - 拖拽          → store.reorderFavoriteCategories / reorderFavorites',
    '// 两条路径最后都走 store 的 saveStats()，所以都真的落盘到 user-stats.json。',
    '//',
    '// FORK-MODIFICATION: 2026-12-03 —— 拖拽改成**指针事件**。',
    '//',
    '// 原来这里是 HTML5 拖放（draggable + dragstart/dragover/drop）。Windows 下这条路',
    '// 根本不通：Tauri 默认在 WebView2 上装原生 OLE 拖放处理器（dragDropEnabled 默认',
    '// true），它在事件到达页面前就把拖放吃掉 —— dragstart 会触发，dragover / drop /',
    '// dragleave 永远不来，于是既没有落点指示也落不下去。',
    '// 外部文件拖入（资源管理器 → 窗口）用的正是 Tauri 的原生事件、不能关掉，',
    '// 于是页面内的排序只能自己跟踪 pointermove / pointerup。',
    '//',
    '// 落点判定仍然沿用 drop-placement.ts 的语义：沿排列方向分成两半，横向网格用',
    '// 左右（插到它前面 / 后面），竖排的分类分区用上下。',
    'const draggedCategoryId = ref<string | null>(null);',
    'const draggedFavoritePath = ref<string | null>(null);',
    'const categoryDropTargetKey = ref<string | null>(null);',
    'const categoryDropPlacement = ref<DropPlacement | null>(null);',
    'const favoriteDropTargetPath = ref<string | null>(null);',
    'const favoriteDropPlacement = ref<DropPlacement | null>(null);',
    '',
    'function clearCategoryDropTarget() {',
    '  categoryDropTargetKey.value = null;',
    '  categoryDropPlacement.value = null;',
    '}',
    '',
    'function clearFavoriteDropTarget() {',
    '  favoriteDropTargetPath.value = null;',
    '  favoriteDropPlacement.value = null;',
    '}',
    '',
    '// 落点判定要拿到候选元素的矩形，所以登记一下 DOM 元素。',
    '// 用 Map 而不是响应式对象：拖拽过程中只读，不需要触发渲染。',
    'const favoriteItemElements = new Map<string, HTMLElement>();',
    'const categorySectionElements = new Map<string, HTMLElement>();',
    '',
    'function setFavoriteItemElement(path: string, element: unknown) {',
    '  if (element instanceof HTMLElement) {',
    '    favoriteItemElements.set(path, element);',
    '    return;',
    '  }',
    '',
    '  favoriteItemElements.delete(path);',
    '}',
    '',
    'function setCategorySectionElement(key: string, element: unknown) {',
    '  if (element instanceof HTMLElement) {',
    '    categorySectionElements.set(key, element);',
    '    return;',
    '  }',
    '',
    '  categorySectionElements.delete(key);',
    '}',
    '',
    '// 收藏条目：横向多列网格，落点按左右两半判。',
    'const favoritePointerDrag = usePointerDragReorder({',
    '  axis: \'horizontal\',',
    '  getTargets: (draggedPath) => {',
    '    const section = favoriteSections.value.find(',
    '      candidate => candidate.items.some(item => item.path === draggedPath),',
    '    );',
    '',
    '    if (!section) {',
    '      return [];',
    '    }',
    '',
    '    return section.items',
    '      .map(item => favoriteItemElements.get(item.path))',
    '      .filter((element): element is HTMLElement => Boolean(element));',
    '  },',
    '  getTargetKey: element => element.dataset.favoritePath ?? null,',
    '  onHover: (targetPath, placement) => {',
    '    favoriteDropTargetPath.value = targetPath;',
    '    favoriteDropPlacement.value = placement;',
    '  },',
    '  onDrop: (draggedPath, targetPath, placement) => {',
    '    void userStatsStore.reorderFavorites(draggedPath, targetPath, placement);',
    '  },',
    '  onFinish: () => {',
    '    draggedFavoritePath.value = null;',
    '    clearFavoriteDropTarget();',
    '  },',
    '});',
    '',
    '// 收藏分类：竖排列表，落点按上下两半判。',
    'const categoryPointerDrag = usePointerDragReorder({',
    '  axis: \'vertical\',',
    '  getTargets: () => {',
    '    const elements: HTMLElement[] = [];',
    '',
    '    for (const section of favoriteSections.value) {',
    '      // 「未分类」是虚拟分区，永远排在最后，没有可换位的对象。',
    '      if (!section.category) {',
    '        continue;',
    '      }',
    '',
    '      const element = categorySectionElements.get(section.key);',
    '',
    '      if (element) {',
    '        elements.push(element);',
    '      }',
    '    }',
    '',
    '    return elements;',
    '  },',
    '  getTargetKey: element => element.dataset.favoriteSection ?? null,',
    '  onHover: (targetKey, placement) => {',
    '    categoryDropTargetKey.value = targetKey;',
    '    categoryDropPlacement.value = placement;',
    '  },',
    '  onDrop: (draggedId, targetId, placement) => {',
    '    void userStatsStore.reorderFavoriteCategories(draggedId, targetId, placement);',
    '  },',
    '  onFinish: () => {',
    '    draggedCategoryId.value = null;',
    '    clearCategoryDropTarget();',
    '  },',
    '});',
    '',
    '',
  ].join('\n'),
);

// ── 3. old HTML5 handlers -> pointer handlers ──────────────────────────────
replaceRegion(
  'drag-handlers',
  'function handleCategoryDragStart(category: FavoriteCategory) {',
  '// FORK-MODIFICATION: 批次 37 —— 可见名与 a11y 标签必须一致：',
  [
    'function handleCategoryPointerDown(category: FavoriteCategory, event: PointerEvent) {',
    '  favoritePointerDrag.cancel();',
    '  draggedCategoryId.value = category.id;',
    '  draggedFavoritePath.value = null;',
    '  clearFavoriteDropTarget();',
    '  categoryPointerDrag.startDrag(event, category.id);',
    '}',
    '',
    'function handleFavoritePointerDown(item: FavoriteItem, event: PointerEvent) {',
    '  categoryPointerDrag.cancel();',
    '  draggedFavoritePath.value = item.path;',
    '  draggedCategoryId.value = null;',
    '  clearCategoryDropTarget();',
    '  favoritePointerDrag.startDrag(event, item.path);',
    '}',
    '',
    '',
  ].join('\n'),
);

// ── 4. template: category section head becomes a pointer drop target ───────
replaceOnce(
  'category-head-ref',
  '                class="dashboard-page__tagged-section-head"\n',
  [
    '                :ref="element => setCategorySectionElement(section.key, element)"',
    '                class="dashboard-page__tagged-section-head"',
    '                :data-favorite-section="section.key"',
    '',
  ].join('\n'),
);

replaceOnce(
  'category-head-handlers',
  [
    '                @dragover="handleCategoryDragOver($event, section)"',
    '                @drop="handleCategoryDrop($event, section)"',
    '                @dragleave="handleCategoryDragLeave($event, section)"',
    '',
  ].join('\n'),
  '',
);

replaceOnce(
  'category-header-binding',
  [
    '                  @drag-start="handleCategoryDragStart"',
    '                  @drag-end="handleCategoryDragEnd"',
  ].join('\n'),
  '                  @drag-start="handleCategoryPointerDown"',
);

// ── 5. template: favorite item becomes a pointer drop target ───────────────
replaceOnce(
  'favorite-item-ref',
  '                  class="dashboard-page__favorite-item"\n',
  [
    '                  :ref="element => setFavoriteItemElement(item.path, element)"',
    '                  class="dashboard-page__favorite-item"',
    '                  :data-favorite-path="item.path"',
    '',
  ].join('\n'),
);

replaceOnce(
  'favorite-item-dragging-class',
  [
    '                    \'dashboard-page__favorite-item--drop-after\': favoriteDropTargetPath === item.path && favoriteDropPlacement === \'after\',',
    '                  }"',
  ].join('\n'),
  [
    '                    \'dashboard-page__favorite-item--drop-after\': favoriteDropTargetPath === item.path && favoriteDropPlacement === \'after\',',
    '                    \'dashboard-page__favorite-item--dragging\': draggedFavoritePath === item.path,',
    '                  }"',
  ].join('\n'),
);

replaceOnce(
  'favorite-item-handlers',
  [
    '                  @dragover="handleFavoriteDragOver($event, item)"',
    '                  @drop="handleFavoriteDrop($event, item)"',
    '                  @dragleave="handleFavoriteDragLeave($event, item)"',
    '',
  ].join('\n'),
  '',
);

replaceOnce(
  'favorite-order-controls-binding',
  [
    '                        @drag-start="handleFavoriteDragStart(item)"',
    '                        @drag-end="handleFavoriteDragEnd"',
  ].join('\n'),
  '                        @drag-start="handleFavoritePointerDown(item, $event)"',
);

// ── 6. styles ──────────────────────────────────────────────────────────────
replaceOnce(
  'pointer-drag-styles',
  '.dashboard-page__favorite-item--drop-before::before,\n.dashboard-page__favorite-item--drop-after::after {',
  [
    '/* FORK-MODIFICATION: 2026-12-03 —— 指针拖拽期间禁止选中文本、光标变抓手。 */',
    'html.dashboard-pointer-dragging,',
    'html.dashboard-pointer-dragging * {',
    '  cursor: grabbing !important;',
    '  user-select: none !important;',
    '}',
    '',
    '/* FORK-MODIFICATION: 2026-12-03 —— 正在被拖动的那张收藏卡片。 */',
    '.dashboard-page__favorite-item--dragging {',
    '  opacity: 0.5;',
    '}',
    '',
    '.dashboard-page__favorite-item--drop-before::before,',
    '.dashboard-page__favorite-item--drop-after::after {',
  ].join('\n'),
);

// ── write + verify ─────────────────────────────────────────────────────────
if (text.indexOf('\uFFFD') !== -1) {
  throw new Error('REPLACEMENT_CHAR_PRESENT');
}

fs.writeFileSync(file, text, 'utf8');

const after = fs.readFileSync(file, 'utf8');
console.log('BOM', hadBom, '->', after.charCodeAt(0) === 0xfeff);
console.log('BYTES', Buffer.byteLength(after, 'utf8'));
console.log('LEFTOVER_dragover', after.includes('@dragover'));
console.log('HAS_pointer_drag', after.includes('usePointerDragReorder'));
