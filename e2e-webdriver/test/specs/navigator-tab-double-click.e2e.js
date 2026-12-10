import assert from 'node:assert/strict';
import { $, $$, browser } from '@wdio/globals';
import {
  focusWindowThatContainsMainSidebar,
  openNavigatorFromSidebar,
  waitForNavigatorDirectoryListing,
} from '../helpers/main-window.js';

// 双击标签页 -> 关闭该标签页打开的目录；最后一个标签页则退回「位置页」(home)。
// 判据用 Chromium 自己的 dblclick（WebDriver W3C Actions），不是坐标注入。
const TAB_SELECTOR = '.tab-bar .tab';
const TAB_TITLE_SELECTOR = '.tab-bar .tab .tab__title';
const ADD_TAB_BUTTON_SELECTOR = '.tab-bar__add-tab-button';

async function countTabs() {
  return browser.execute((selector) => document.querySelectorAll(selector).length, TAB_SELECTOR);
}

async function currentPathname() {
  return browser.execute(() => window.location.pathname);
}

async function doubleClickFirstTabTitle() {
  const tabTitles = await $$(TAB_TITLE_SELECTOR);
  assert.ok(tabTitles.length > 0, 'Expected at least one navigator tab title to double click');
  await tabTitles[0].waitForClickable({ timeout: 30000 });
  await tabTitles[0].doubleClick();
}

describe('Navigator tab double click', () => {
  it('closes the double clicked tab and returns to the home page for the last tab', async () => {
    await focusWindowThatContainsMainSidebar();
    await openNavigatorFromSidebar();
    await waitForNavigatorDirectoryListing();

    // 先保证至少两个标签页：标签条上的「+」会新开一组标签页。
    const addTabButton = $(ADD_TAB_BUTTON_SELECTOR);
    await addTabButton.waitForClickable({ timeout: 30000 });
    const countBeforeAdd = await countTabs();
    await addTabButton.click();
    await browser.waitUntil(async () => (await countTabs()) === countBeforeAdd + 1, {
      timeout: 30000,
      interval: 100,
      timeoutMsg: 'The add-tab button did not create a new navigator tab',
    });

    // 双击第一个标签页 -> 该标签页关闭，标签数回到加标签之前的数量。
    const countBeforeDoubleClick = await countTabs();
    await doubleClickFirstTabTitle();
    await browser.waitUntil(async () => (await countTabs()) === countBeforeDoubleClick - 1, {
      timeout: 30000,
      interval: 100,
      timeoutMsg: 'Double clicking a navigator tab did not close that tab',
    });
    assert.equal(
      await currentPathname(),
      '/navigator',
      'Closing a non-last tab must keep the navigator page open',
    );

    // 逐个双击关闭剩下的标签页，直到只剩最后一个。
    let remainingTabs = await countTabs();
    while (remainingTabs > 1) {
      const countBefore = remainingTabs;
      await doubleClickFirstTabTitle();
      await browser.waitUntil(async () => (await countTabs()) === countBefore - 1, {
        timeout: 30000,
        interval: 100,
        timeoutMsg: 'Double clicking a navigator tab did not close that tab',
      });
      remainingTabs = await countTabs();
    }

    // 最后一个标签页：双击 -> 退回「位置页」(home 路由)。
    await doubleClickFirstTabTitle();
    await browser.waitUntil(async () => (await currentPathname()) === '/home', {
      timeout: 30000,
      interval: 100,
      timeoutMsg: 'Double clicking the last navigator tab did not navigate to the home page',
    });
  });
});
