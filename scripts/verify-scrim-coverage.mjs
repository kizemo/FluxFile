// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
//
// Batch 142: the machine check behind section 6.12 of
// docs/ui-parity-spec-slint-rewrite.md.
//
// Section 6.12 is the authoritative table of "which clickable element does the
// suggestion bubble scrim cover". This gate keeps that table and the Slint
// sources in sync, so a new clickable element cannot slip in without a spec
// update.
//
//   C1  the scrim still has exactly two TouchArea bands
//   C2  the left band is root.sidebar-width wide, the full window height
//   C3  the toolbar band stops before the window action buttons
//   C4  the geometry written in 6.12.1 matches the code
//   C5  the two rules in 6.12.2 name the same band edges as 6.12.1
//   C6  the element count of 6.12.3 matches the source
//   C7  the touchable inventory of 6.12.7 matches the source
//   C8  every inventory row points at a 6.12.3 / 6.12.4 row that exists
//
// Exit code 0 when everything matches, 1 otherwise.

import { readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

/**
 * The repo root. Under vitest the module URL is a Vite dev-server URL rather
 * than a file URL, so the file lookup fails and the process cwd is used.
 */
function resolveRoot() {
  try {
    return path.resolve(fileURLToPath(new URL('..', import.meta.url)));
  }
  catch {
    return process.cwd();
  }
}

export const ROOT = resolveRoot();
export const SPEC_PATH = 'docs/ui-parity-spec-slint-rewrite.md';
export const UI_DIR = 'src-tauri/ui';

const APP_SHELL = `${UI_DIR}/app-shell.slint`;
const METRICS = `${UI_DIR}/metrics.slint`;
const NAV_SIDEBAR = `${UI_DIR}/components/nav-sidebar.slint`;
const WINDOW_TOOLBAR = `${UI_DIR}/components/window-toolbar.slint`;

export function escapeRegExp(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

/**
 * Blanks out comments and string literals so the brace matcher and the
 * property reader never trip over prose. Newlines are kept so line numbers
 * stay meaningful.
 */
export function stripCommentsAndStrings(source) {
  return source
    .replace(/"(?:[^"\\\n]|\\.)*"/g, m => m.replace(/[^\n]/g, ' '))
    .replace(/\/\*[\s\S]*?\*\//g, m => m.replace(/[^\n]/g, ' '))
    .replace(/\/\/[^\n]*/g, m => m.replace(/[^\n]/g, ' '));
}

export function countTouchAreas(source) {
  const matches = stripCommentsAndStrings(source).match(/\bTouchArea\s*\{/g);
  return matches ? matches.length : 0;
}

/** Counts the usages of a component; the `component X inherits ...` declaration is not a usage. */
export function countComponentUsages(source, componentName) {
  const clean = stripCommentsAndStrings(source);
  const matches = clean.match(new RegExp(`\\b${escapeRegExp(componentName)}\\s*\\{`, 'g'));
  return matches ? matches.length : 0;
}

export function collectSlintFiles(uiDirAbs = path.join(ROOT, UI_DIR)) {
  const files = [];
  const walk = (dir) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const abs = path.join(dir, entry.name);
      if (entry.isDirectory()) {
        walk(abs);
        continue;
      }
      if (!entry.name.endsWith('.slint')) {
        continue;
      }
      const rel = path.relative(ROOT, abs).split(path.sep).join('/');
      files.push({ path: rel, source: readFileSync(abs, 'utf8') });
    }
  };
  walk(uiDirAbs);
  files.sort((a, b) => a.path.localeCompare(b.path));
  return files;
}

function findBlockEnd(clean, openIndex) {
  let depth = 0;
  for (let i = openIndex; i < clean.length; i += 1) {
    const ch = clean[i];
    if (ch === '{') {
      depth += 1;
    }
    else if (ch === '}') {
      depth -= 1;
      if (depth === 0) {
        return i + 1;
      }
    }
  }
  return -1;
}

function findElementBlocks(clean, pattern) {
  const blocks = [];
  const re = new RegExp(pattern, 'g');
  let match = re.exec(clean);
  while (match) {
    const open = clean.indexOf('{', match.index);
    const end = open < 0 ? -1 : findBlockEnd(clean, open);
    if (end < 0) {
      break;
    }
    blocks.push({ start: open, end, text: clean.slice(open, end) });
    re.lastIndex = end;
    match = re.exec(clean);
  }
  return blocks;
}

function readProperty(blockText, name) {
  const re = new RegExp(`(?:^|[;{])\\s*${escapeRegExp(name)}\\s*:\\s*([^;]+);`);
  const match = re.exec(blockText);
  return match ? match[1].trim().replace(/\s+/g, ' ') : null;
}

/** The scrim is the Rectangle whose visible property is `root.combo-menu-visible`. */
export function extractScrimGeometry(appShellSource) {
  const clean = stripCommentsAndStrings(appShellSource);
  const visibleIndex = clean.indexOf('visible: root.combo-menu-visible;');
  if (visibleIndex < 0) {
    return null;
  }
  const rectIndex = clean.lastIndexOf('Rectangle {', visibleIndex);
  if (rectIndex < 0) {
    return null;
  }
  const open = clean.indexOf('{', rectIndex);
  const end = findBlockEnd(clean, open);
  if (end < 0) {
    return null;
  }
  const scrimText = clean.slice(open, end);
  const bands = findElementBlocks(scrimText, /\bTouchArea\s*\{/g);
  return {
    bandCount: bands.length,
    bands: bands.map(band => ({
      x: readProperty(band.text, 'x'),
      y: readProperty(band.text, 'y'),
      width: readProperty(band.text, 'width'),
      height: readProperty(band.text, 'height'),
    })),
  };
}

export function parseSidebarWidth(appShellSource) {
  const clean = stripCommentsAndStrings(appShellSource);
  const match = /sidebar-width\s*:\s*sidebar-expanded\s*\?\s*(\d+)px\s*:\s*(\d+)px\s*;/.exec(clean);
  if (!match) {
    return null;
  }
  return { expanded: Number.parseInt(match[1], 10), collapsed: Number.parseInt(match[2], 10) };
}

export function parseMetrics(metricsSource) {
  const clean = stripCommentsAndStrings(metricsSource);
  const metrics = new Map();
  const re = /([a-z][a-z0-9-]*)\s*:\s*(\d+(?:\.\d+)?)px\s*[,;]?/g;
  let match = re.exec(clean);
  while (match) {
    if (!metrics.has(match[1])) {
      metrics.set(match[1], Number.parseFloat(match[2]));
    }
    match = re.exec(clean);
  }
  return metrics;
}

/** The nav rail renders one TouchArea per entry of the nav-items array. */
export function parseNavItemCount(navSidebarSource) {
  const clean = stripCommentsAndStrings(navSidebarSource);
  const start = clean.indexOf('nav-items:');
  if (start < 0) {
    return null;
  }
  const open = clean.indexOf('[', start);
  const close = clean.indexOf(']', open);
  if (open < 0 || close < 0) {
    return null;
  }
  const matches = clean.slice(open, close).match(/\bpage\s*:/g);
  return matches ? matches.length : 0;
}

/** How many TouchArea declarations live inside the `for ... nav-items` loop. */
export function countTouchAreasInNavLoop(navSidebarSource) {
  const clean = stripCommentsAndStrings(navSidebarSource);
  const start = clean.search(/for\s+\w+\[[^\]]*\]\s+in\s+root\.nav-items\s*:/);
  if (start < 0) {
    return 0;
  }
  const open = clean.indexOf('{', start);
  const end = findBlockEnd(clean, open);
  if (end < 0) {
    return 0;
  }
  return countTouchAreas(clean.slice(open, end));
}

export function extractSection(source, heading) {
  const re = new RegExp(`^${escapeRegExp(heading)} .*$`, 'm');
  const match = re.exec(source);
  if (!match) {
    return null;
  }
  const after = source.slice(match.index + match[0].length);
  const endMatch = /^\n## /m.exec(after);
  return endMatch ? after.slice(0, endMatch.index) : after;
}

export function parseTableRows(sectionText) {
  return sectionText
    .split(/\r?\n/)
    .filter(line => line.trim().startsWith('|'))
    .map(line => line.trim().replace(/^\|/, '').replace(/\|$/, '').split('|').map(cell => cell.trim()));
}

export function extractNumbers(text) {
  return (text.match(/\d+/g) || []).map(n => Number.parseInt(n, 10));
}

export function parseInventory(specSource) {
  const match = /<!--\s*scrim-inventory:start\s*-->([\s\S]*?)<!--\s*scrim-inventory:end\s*-->/.exec(specSource);
  if (!match) {
    return null;
  }
  const entries = new Map();
  for (const cells of parseTableRows(match[1])) {
    if (cells.length < 2) {
      continue;
    }
    const filePath = cells[0].replace(/`/g, '').trim();
    const count = Number.parseInt(cells[1], 10);
    if (!filePath || !Number.isFinite(count) || filePath === '文件') {
      continue;
    }
    entries.set(filePath, { count, category: cells[2] ?? '', reference: cells[3] ?? '' });
  }
  return entries;
}

function findRow(rows, firstCell) {
  return rows.find(cells => cells[0] === firstCell);
}

function requireNumbers(errors, code, label, text, expected) {
  const numbers = extractNumbers(text);
  for (const value of expected) {
    if (!numbers.includes(value)) {
      errors.push({ code, message: `${label} 缺少数字 ${value}（实际：${text}）` });
    }
  }
}

function forbidNumber(errors, code, label, text, forbidden) {
  if (extractNumbers(text).includes(forbidden)) {
    errors.push({ code, message: `${label} 仍写着过时的 ${forbidden}（实际：${text}）` });
  }
}

export function runScrimChecks({ specSource, files }) {
  const errors = [];
  const byPath = new Map(files.map(file => [file.path, file]));
  const source = (filePath) => {
    const file = byPath.get(filePath);
    if (!file) {
      errors.push({ code: 'C0', message: `缺少源文件 ${filePath}` });
      return null;
    }
    return file.source;
  };

  const appShell = source(APP_SHELL);
  const metricsSource = source(METRICS);
  const navSidebar = source(NAV_SIDEBAR);
  const windowToolbar = source(WINDOW_TOOLBAR);

  const section = extractSection(specSource, '### 6.12');
  if (!section) {
    errors.push({ code: 'C0', message: `规格里找不到 6.12 节（${SPEC_PATH}）` });
    return { errors, info: {} };
  }
  const rows = parseTableRows(section);

  const info = {
    files: 0,
    touchareas: 0,
    shellElements: 0,
    inventory: 0,
    railWidth: 0,
    rightEdge: 0,
  };

  if (!appShell || !metricsSource || !navSidebar || !windowToolbar) {
    return { errors, info };
  }

  const geometry = extractScrimGeometry(appShell);
  if (!geometry) {
    errors.push({ code: 'C1', message: 'app-shell.slint 里找不到建议气泡的遮罩（visible: root.combo-menu-visible）' });
    return { errors, info };
  }

  // C1: the scrim may only have two bands.
  if (geometry.bandCount !== 2) {
    errors.push({
      code: 'C1',
      message: `遮罩的 TouchArea 段数是 ${geometry.bandCount}，规格 6.12.1 只登记了 2 段（左轨 ＋ 标题栏）`,
    });
  }

  const [leftBand, toolbarBand] = geometry.bands;
  if (leftBand) {
    // C2: the left band is the whole rail, not the 42px panel content.
    if (leftBand.x !== '0') {
      errors.push({ code: 'C2', message: `遮罩左段的 x 应该是 0，实际是 ${leftBand.x}` });
    }
    if (leftBand.width !== 'root.sidebar-width') {
      errors.push({ code: 'C2', message: `遮罩左段的 width 应该是 root.sidebar-width，实际是 ${leftBand.width}` });
    }
    if (leftBand.height !== 'parent.height') {
      errors.push({ code: 'C2', message: `遮罩左段的 height 应该是 parent.height，实际是 ${leftBand.height}` });
    }
  }

  const metrics = parseMetrics(metricsSource);
  const controlButtonWidth = metrics.get('control-button-width');
  const toolbarHeight = metrics.get('window-toolbar-height');
  const windowActionButtons = countComponentUsages(windowToolbar, 'WindowActionButton');
  const toolbarButtons = countComponentUsages(windowToolbar, 'ToolbarIconButton');
  const sidebarWidth = parseSidebarWidth(appShell);

  if (!controlButtonWidth || !toolbarHeight || !sidebarWidth) {
    errors.push({ code: 'C0', message: 'metrics.slint 或 app-shell.slint 里读不到 control-button-width / window-toolbar-height / sidebar-width' });
    return { errors, info };
  }

  const rightEdge = controlButtonWidth * windowActionButtons;

  if (toolbarBand) {
    // C3: the toolbar band starts after the rail and stops before the window actions.
    if (toolbarBand.x !== 'root.sidebar-width') {
      errors.push({ code: 'C3', message: `遮罩标题栏段的 x 应该是 root.sidebar-width，实际是 ${toolbarBand.x}` });
    }
    if (toolbarBand.height !== 'Metrics.window-toolbar-height') {
      errors.push({
        code: 'C3',
        message: `遮罩标题栏段的 height 应该是 Metrics.window-toolbar-height，实际是 ${toolbarBand.height}`,
      });
    }
    const width = toolbarBand.width ?? '';
    if (!width.includes('root.sidebar-width')) {
      errors.push({ code: 'C3', message: `遮罩标题栏段的 width 没有减去左轨宽度（实际：${width}）` });
    }
    const multiplier = /Metrics\.control-button-width\s*\*\s*(\d+)/.exec(width);
    if (!multiplier) {
      errors.push({ code: 'C3', message: `遮罩标题栏段的 width 没有写 Metrics.control-button-width * N（实际：${width}）` });
    }
    else if (Number.parseInt(multiplier[1], 10) !== windowActionButtons) {
      errors.push({
        code: 'C3',
        message: `遮罩标题栏段按 ${multiplier[1]} 个窗口动作按钮收口，window-toolbar.slint 里实际有 ${windowActionButtons} 个`,
      });
    }
  }

  info.railWidth = sidebarWidth.collapsed;
  info.rightEdge = rightEdge;

  // C4: the geometry written in 6.12.1 must match the code.
  const leftRow = findRow(rows, '左轨段');
  const titleRow = findRow(rows, '标题栏段');
  const actionRow = findRow(rows, '窗口动作按钮段');
  if (!leftRow || !titleRow || !actionRow) {
    errors.push({ code: 'C4', message: '规格 6.12.1 里找不到「左轨段 / 标题栏段 / 窗口动作按钮段」三行' });
  }
  else {
    requireNumbers(errors, 'C4', '6.12.1 左轨段的 x 范围', leftRow[1], [sidebarWidth.collapsed, sidebarWidth.expanded]);
    forbidNumber(errors, 'C4', '6.12.1 左轨段的 x 范围', leftRow[1], 42);
    requireNumbers(errors, 'C4', '6.12.1 标题栏段的 x 范围', titleRow[1], [sidebarWidth.collapsed, rightEdge]);
    forbidNumber(errors, 'C4', '6.12.1 标题栏段的 x 范围', titleRow[1], 42);
    requireNumbers(errors, 'C4', '6.12.1 标题栏段的 y 范围', titleRow[2], [toolbarHeight]);
    requireNumbers(errors, 'C4', '6.12.1 窗口动作按钮段的 x 范围', actionRow[1], [rightEdge]);
  }

  // C5: the two rules of 6.12.2 must use the same edges as 6.12.1.
  const ruleLines = section.split(/\r?\n/).filter(line => /^\s*\d+\.\s+\*\*规则\s*[AB]/.test(line));
  const ruleA = ruleLines.find(line => line.includes('规则 A'));
  const ruleB = ruleLines.find(line => line.includes('规则 B'));
  if (!ruleA || !ruleB) {
    errors.push({ code: 'C5', message: '规格 6.12.2 里找不到「规则 A / 规则 B」两条判定规则' });
  }
  else {
    if (!ruleA.includes('root.sidebar-width')) {
      errors.push({ code: 'C5', message: '规则 A 没有用 root.sidebar-width 描述左轨带' });
    }
    if (!ruleB.includes('root.sidebar-width')) {
      errors.push({ code: 'C5', message: '规则 B 没有用 root.sidebar-width 描述内容区起点' });
    }
    requireNumbers(errors, 'C5', '规则 A', ruleA, [sidebarWidth.collapsed, sidebarWidth.expanded, toolbarHeight, rightEdge]);
    requireNumbers(errors, 'C5', '规则 B', ruleB, [sidebarWidth.collapsed, toolbarHeight]);
    forbidNumber(errors, 'C5', '规则 A', ruleA, 42);
    forbidNumber(errors, 'C5', '规则 B', ruleB, 42);
  }

  // C6: the element count of 6.12.3 must match the source.
  const shellRows = rows.filter(cells => /^\d+$/.test(cells[0]));
  const leftRows = shellRows.filter(cells => cells[1].startsWith('左轨'));
  const titleRows = shellRows.filter(cells => cells[1].startsWith('标题栏'));
  const navItems = parseNavItemCount(navSidebar);
  const navLoopTouchAreas = countTouchAreasInNavLoop(navSidebar);
  const railElements = navItems + countTouchAreas(navSidebar) - navLoopTouchAreas;
  const toolbarElements = toolbarButtons + windowActionButtons;
  info.shellElements = shellRows.length;

  if (leftRows.length !== railElements) {
    errors.push({
      code: 'C6',
      message: `6.12.3 登记了 ${leftRows.length} 个左轨元素，nav-sidebar.slint 里实际是 ${railElements} 个（${navItems} 个导航项 ＋ ${countTouchAreas(navSidebar) - navLoopTouchAreas} 个页脚元素）`,
    });
  }
  if (titleRows.length !== toolbarElements) {
    errors.push({
      code: 'C6',
      message: `6.12.3 登记了 ${titleRows.length} 个标题栏元素，window-toolbar.slint 里实际是 ${toolbarElements} 个（${toolbarButtons} 个次级按钮 ＋ ${windowActionButtons} 个窗口动作按钮）`,
    });
  }
  if (shellRows.length !== leftRows.length + titleRows.length) {
    errors.push({
      code: 'C6',
      message: `6.12.3 有 ${shellRows.length - leftRows.length - titleRows.length} 行既不属于左轨也不属于标题栏`,
    });
  }

  // C7: the machine inventory of 6.12.7 must match the source.
  const inventory = parseInventory(specSource);
  const withTouchAreas = files.filter(file => countTouchAreas(file.source) > 0);
  info.files = withTouchAreas.length;
  info.touchareas = withTouchAreas.reduce((sum, file) => sum + countTouchAreas(file.source), 0);
  if (!inventory) {
    errors.push({ code: 'C7', message: '规格 6.12.7 的机器清单缺失（找不到 scrim-inventory 标记）' });
  }
  else {
    info.inventory = inventory.size;
    for (const file of withTouchAreas) {
      const actual = countTouchAreas(file.source);
      const entry = inventory.get(file.path);
      if (!entry) {
        errors.push({
          code: 'C7',
          message: `${file.path} 里有 ${actual} 个 TouchArea 声明，但 6.12.7 的清单里没有这个文件`,
        });
      }
      else if (entry.count !== actual) {
        errors.push({
          code: 'C7',
          message: `6.12.7 清单里 ${file.path} 写的是 ${entry.count} 个 TouchArea 声明，实际是 ${actual} 个`,
        });
      }
    }
    for (const filePath of inventory.keys()) {
      if (!byPath.has(filePath)) {
        errors.push({ code: 'C7', message: `6.12.7 清单里的 ${filePath} 在 ${UI_DIR} 下不存在` });
      }
    }

    // C8: every inventory row must point at a row that really exists.
    const shellNumbers = new Set(shellRows.map(cells => Number.parseInt(cells[0], 10)));
    for (const [filePath, entry] of inventory) {
      const reference = entry.reference.trim();
      if (reference.startsWith('§6.12.3')) {
        for (const value of extractNumbers(reference)) {
          if (!shellNumbers.has(value)) {
            errors.push({ code: 'C8', message: `清单里 ${filePath} 引用的 6.12.3 第 ${value} 行不存在` });
          }
        }
      }
      else if (reference.startsWith('§6.12.4')) {
        const label = reference.replace('§6.12.4', '').trim();
        if (!label || !section.includes(label)) {
          errors.push({ code: 'C8', message: `清单里 ${filePath} 引用的「${label}」在 6.12.4 里找不到` });
        }
      }
      else if (!reference.startsWith('§6.12')) {
        errors.push({ code: 'C8', message: `清单里 ${filePath} 的「对应条目」不是 §6.12.x 引用：${reference}` });
      }
    }
  }

  return { errors, info };
}

function main() {
  const specSource = readFileSync(path.join(ROOT, SPEC_PATH), 'utf8');
  const files = collectSlintFiles();
  const { errors, info } = runScrimChecks({ specSource, files });

  if (process.argv.includes('--report')) {
    console.log(JSON.stringify(info, null, 2));
  }

  if (errors.length > 0) {
    for (const error of errors) {
      console.error(`SCRIM_FAIL ${error.code}: ${error.message}`);
    }
    console.error(`SCRIM_FAIL errors=${errors.length}`);
    process.exit(1);
  }

  console.log(
    `SCRIM_OK files=${info.files} touchareas=${info.touchareas} shell=${info.shellElements} inventory=${info.inventory} rail=${info.railWidth} rightEdge=${info.rightEdge}`,
  );
}

if (process.argv[1] && import.meta.url === `file:///${process.argv[1].replace(/\\/g, '/')}`) {
  main();
}
