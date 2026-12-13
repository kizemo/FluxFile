import assert from 'node:assert/strict';
import fs from 'node:fs';
import { $, browser } from '@wdio/globals';
import {
  FILE_BROWSER_DIRECTORY_ENTRY_SELECTOR,
  focusWindowThatContainsMainSidebar,
  getNavigatorCurrentPath,
  openNavigatorFromSidebar,
  waitForNavigatorDirectoryListing,
} from '../helpers/main-window.js';

function looksLikeFilesystemPath(path) {
  if (!path || typeof path !== 'string') {
    return false;
  }
  const trimmed = path.trim();
  if (trimmed.length < 2) {
    return false;
  }
  if (/^[\\/]{2}/.test(trimmed)) {
    return true;
  }
  if (/^[A-Za-z]:[\\/]/.test(trimmed)) {
    return true;
  }
  if (trimmed.startsWith('/')) {
    return true;
  }
  return false;
}

// 目录能不能列出，先在 Node 侧问一遍：Windows 用户目录里的 "Application Data"
// 之类的联接点能看见但列不出，双击进去只会得到访问错误。
function isListableDirectory(directoryPath) {
  try {
    fs.readdirSync(directoryPath);
    return true;
  }
  catch {
    return false;
  }
}

// FORK-MODIFICATION 2026-12-11: 导航器的落地位置**不是**固定的。
// 一次 e2e 运行里所有 spec 共用同一个隔离数据目录，上一个 spec 把窗口停在
// 哪里，会被写进 user-workspaces.json；新起的实例就从那里继续。
// 落点是虚拟的「位置」页时地址栏是 `sfm://locations`（不是文件系统路径），
// 2026-12-11 那轮就因此把本 spec 跑红了（留证：
// e2e-webdriver/artifacts/Navigator-page-*.html 里 data-e2e-current-path="sfm://locations"）。
// 所以这里自己走进一个真实目录，再断言地址栏，而不是假设落地位置。
async function openRealDirectoryFromListing() {
  for (const directoryEntry of await $$(FILE_BROWSER_DIRECTORY_ENTRY_SELECTOR)) {
    const entryPath = await directoryEntry.getAttribute('data-entry-path');
    if (entryPath && looksLikeFilesystemPath(entryPath) && isListableDirectory(entryPath)) {
      await directoryEntry.doubleClick();
      return entryPath;
    }
  }
  return null;
}

describe('Navigator page', () => {
  it('opens on a real folder and shows a directory listing or empty state', async () => {
    await focusWindowThatContainsMainSidebar();
    await openNavigatorFromSidebar();
    await waitForNavigatorDirectoryListing();

    const landingPath = await getNavigatorCurrentPath();
    if (!looksLikeFilesystemPath(landingPath)) {
      const openedPath = await openRealDirectoryFromListing();
      assert.ok(
        openedPath,
        `Expected a listable real directory in the listing, but the navigator landed on ${landingPath}`,
      );
    }

    await browser.waitUntil(async () => {
      const pathValue = await getNavigatorCurrentPath();
      return looksLikeFilesystemPath(pathValue);
    }, {
      timeout: 30000,
      interval: 100,
      timeoutMsg: 'Timed out waiting for navigator address bar to show a resolved filesystem path',
    });

    await waitForNavigatorDirectoryListing();
  });
});
