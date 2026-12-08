import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { browser, $, $$ } from '@wdio/globals';
import { focusWindowThatContainsMainSidebar, dismissChangelogDialogIfShown } from '../helpers/main-window.js';
import { captureFrame } from '../helpers/print-window.js';
import { countColorShiftPixels } from '../helpers/color-shift.js';

// `e2e-webdriver/package.json` declares `"type": "module"`, so this spec is ESM.
// pixelmatch/pngjs/axe-core and the localization JSON files are CommonJS or JSON,
// which ESM cannot import directly without an import attribute; load them through
// a require() bridge created from this module's URL.
const require = createRequire(import.meta.url);
const pixelmatch = require('pixelmatch');
const { PNG } = require('pngjs');
const en = require('../../../src/localization/messages/en.json');
const ch = require('../../../src/localization/messages/ch.json');

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.resolve(__dirname, '..', '..', '..');
const BASELINES = path.join(__dirname, '..', 'baselines');
const UPDATE = process.env.AFM_VISUAL_UPDATE === '1';

// Step 7 probe: the settings entry is `value="settings"` (also asserted by
// nav-sidebar.e2e.js).
//
// The settings page is tabbed: `src/modules/settings/ui/view.vue:107` renders
// `v-if="!settingsStore.search"` around a single `<component :is>` for
// `settingsStore.currentTab`, so exactly one category is mounted at a time.
// Landing on `/settings` opens the default category, which hosts the *language*
// picker — not the theme picker. The theme control lives in the `appearance`
// category (`.../categories/appearance/theme.vue:185`).
//
// Tab buttons come from `.../settings/ui/nav-item.vue:48`, which puts
// `class="settings-nav-item"` on a `Button` whose text is the localized label,
// so the tab list is addressable without depending on locale strings.
//
// Every `src/components/base/combobox.vue` trigger carries
// `combobox__trigger`, and more than one category has a combobox, so the class
// alone is not a unique handle. `ensureThemeCategory()` tags the right trigger
// with `data-afm-theme-trigger="1"` and every later step uses that tag.
const SETTINGS_NAV_SELECTOR = 'button.nav-sidebar-item[value="settings"]';
const SETTINGS_TAB_SELECTOR = 'button.settings-nav-item';
const THEME_TRIGGER_SELECTOR = '[data-afm-theme-trigger="1"]';
const COMBOBOX_LIST_SELECTOR = '.combobox__list';
const OPTION_SELECTOR = '[role="option"]';

// A theme change restyles the whole document and the popup fades/animates, so
// frames taken too early differ run to run. 2s is the settle budget.
const THEME_SETTLE_MS = 2000;

const namingIds = ['button-name', 'link-name', 'input-button-name', 'aria-command-name', 'label'];

// `attributeId` is the value `use-theme.ts` writes to `<html data-afm-theme>`
// (the theme's `cssThemeId`). Base themes carry no `cssThemeId`, so the
// attribute is deleted for them — `dark` is observable only as the `dark` class.
const THEMES = [
  { id: 'afm-warm-light', key: 'warmLight', attributeId: 'afm-warm-light' },
  { id: 'afm-warm-dark', key: 'warmDark', attributeId: 'afm-warm-dark' },
  { id: 'afm-vivid-light', key: 'vividLight', attributeId: 'afm-vivid-light' },
  { id: 'afm-cool-light', key: 'coolLight', attributeId: 'afm-cool-light' },
  { id: 'dark', key: null, attributeId: null },
];

function dig(obj, dotted) {
  return dotted.split('.').reduce((acc, k) => (acc == null ? acc : acc[k]), obj);
}

function themeLabel(locale, t) {
  if (t.key) {
    return dig(locale, 'settings.homeBannerEffects.theme.afmThemes.' + t.key);
  }
  return dig(locale, 'settings.homeBannerEffects.themeTypeRadio.dark')
    ?? dig(locale, 'settings.homeBannerEffects.theme.themeTypeRadio.dark');
}

// Every candidate display name of every theme, in both shipped locales. Used to
// recognise the theme trigger by its current value before the popup is opened.
const THEME_LABEL_TEXTS = THEMES
  .flatMap(t => [themeLabel(en, t), themeLabel(ch, t)])
  .filter(Boolean);

/**
 * Tag the theme combobox inside the currently mounted settings category.
 *
 * Two independent detectors, because both are cheap and either can miss:
 *  - the trigger's own text equals one of the theme display names;
 *  - the trigger sits inside a `SettingsItem` subtree whose text carries the
 *    localized "theme" setting title.
 *
 * Returns `{ ok, text?, triggers? }`; `triggers` is diagnostics only.
 */
function tagThemeCombobox(args) {
  return browser.execute(({ labelTexts, titleTexts }) => {
    const triggers = Array.from(document.querySelectorAll('button.combobox__trigger'));
    const text = el => (el.textContent || '').trim();

    const byValue = triggers.find(el => labelTexts.includes(text(el)));

    const byTitle = byValue || triggers.find((el) => {
      let node = el.parentElement;
      for (let depth = 0; depth < 10 && node && node !== document.body; depth += 1) {
        const inside = node.querySelectorAll('button.combobox__trigger');
        if (inside.length === 1) {
          const blob = (node.textContent || '').trim();
          if (titleTexts.some(title => title && blob.includes(title))) {
            return true;
          }
        }
        node = node.parentElement;
      }
      return false;
    });

    if (!byTitle) {
      return { ok: false, triggers: triggers.map(el => text(el).slice(0, 40)) };
    }

    byTitle.setAttribute('data-afm-theme-trigger', '1');
    return { ok: true, text: text(byTitle) };
  }, args);
}

/**
 * Walk the settings tab strip until the appearance category is mounted and the
 * theme combobox has been tagged. Throws with the visited labels so a failure
 * names exactly what the app rendered.
 */
async function ensureThemeCategory() {
  const titleEn = dig(en, 'settings.homeBannerEffects.theme.title');
  const titleCh = dig(ch, 'settings.homeBannerEffects.theme.title');
  const titleTexts = [titleEn, titleCh].filter(Boolean);
  const visited = [];

  const count = (await $$(SETTINGS_TAB_SELECTOR)).length;
  for (let index = 0; index < count; index += 1) {
    const tab = (await $$(SETTINGS_TAB_SELECTOR))[index];
    if (!tab) {
      break;
    }

    visited.push((await tab.getText()).trim());
    await tab.click();
    await browser.pause(600);

    const result = await tagThemeCombobox({ labelTexts: THEME_LABEL_TEXTS, titleTexts });
    if (result.ok) {
      console.log('THEME_CATEGORY_TAB=' + index + ' trigger="' + result.text + '" tabs=' + JSON.stringify(visited));
      return;
    }
  }

  throw new Error('THEME_CATEGORY_NOT_FOUND tabs=' + JSON.stringify(visited));
}

// The theme combobox is rendered with `:close-on-select="false"`, so picking an
// option leaves the popup open. A baseline taken then would contain the whole
// dropdown, so close it and wait for the listbox to actually leave the DOM.
async function closeThemeCombobox() {
  if (!(await $(COMBOBOX_LIST_SELECTOR).isExisting())) {
    return;
  }

  await browser.keys('Escape');
  const closedByEscape = await browser.waitUntil(
    async () => !(await $(COMBOBOX_LIST_SELECTOR).isExisting()),
    { timeout: 5000, interval: 100 },
  ).catch(() => false);

  if (closedByEscape) {
    return;
  }

  await $(THEME_TRIGGER_SELECTOR).click();
  const closedByToggle = await browser.waitUntil(
    async () => !(await $(COMBOBOX_LIST_SELECTOR).isExisting()),
    { timeout: 5000, interval: 100 },
  ).catch(() => false);

  if (!closedByToggle) {
    throw new Error('SETTINGS_COMBOBOX_NOT_CLOSING');
  }
}

describe('WebView visual baseline', () => {
  before(async () => {
    fs.mkdirSync(BASELINES, { recursive: true });
    await focusWindowThatContainsMainSidebar();
    await dismissChangelogDialogIfShown();

    let nav = await $(SETTINGS_NAV_SELECTOR);
    if (!(await nav.isExisting())) {
      const navs = await $$('button.nav-sidebar-item');
      for (const n of navs) {
        const text = await n.getText();
        if (/settings|设置/i.test(text)) {
          nav = n;
          break;
        }
      }
    }
    if (!(await nav.isExisting())) {
      fs.writeFileSync(path.join(REPO, 'reports', 'page-source-dump.html'), await browser.getPageSource(), 'utf8');
      throw new Error('SETTINGS_NAV_NOT_FOUND');
    }

    await nav.click();
    await browser.pause(1500);

    await ensureThemeCategory();
  });

  for (const t of THEMES) {
    it('theme ' + t.id + ' matches baseline', async () => {
      const labelEn = themeLabel(en, t);
      const labelCh = themeLabel(ch, t);
      if (!labelEn && !labelCh) {
        throw new Error('LABEL_NOT_FOUND: ' + t.id);
      }

      // The popup must be closed even when the option lookup fails, otherwise
      // it overlays the page and every later test dies with "click intercepted".
      let target = null;
      try {
        await $(THEME_TRIGGER_SELECTOR).click();
        await browser.waitUntil(async () => $(COMBOBOX_LIST_SELECTOR).isExisting(), {
          timeout: 10000,
          timeoutMsg: 'Theme combobox did not open for ' + t.id,
        });

        const options = await $$(OPTION_SELECTOR);
        console.log('OPTION_COUNT ' + t.id + ' = ' + options.length);
        for (const opt of options) {
          const text = (await opt.getText()).trim();
          if (text === labelEn || text === labelCh) {
            target = opt;
            break;
          }
        }
        if (!target) {
          const seen = [];
          for (const opt of options) {
            seen.push((await opt.getText()).trim());
          }
          throw new Error('OPTION_NOT_FOUND: ' + t.id + ' labels=' + JSON.stringify([labelEn, labelCh]) + ' options=' + JSON.stringify(seen));
        }

        await target.click();
      } finally {
        await closeThemeCombobox();
      }
      await browser.pause(THEME_SETTLE_MS);

      // FORK-MODIFICATION 2026-12-08 (Task 17 fix, review I3): this used to be a
      // console.log only. Assert the applied theme instead — with the strict
      // colour gate in place a mismatched theme must also fail here.
      const applied = await browser.execute(() => {
        const root = document.documentElement;
        return {
          attribute: root.getAttribute('data-afm-theme'),
          dataset: root.dataset.afmTheme ?? null,
          darkClass: root.classList.contains('dark'),
        };
      });
      const appliedTheme = applied.attribute ?? applied.dataset;
      console.log('APPLIED_THEME ' + t.id + ' = ' + appliedTheme + ' darkClass=' + applied.darkClass);

      if (t.attributeId) {
        if (appliedTheme !== t.attributeId) {
          throw new Error('THEME_NOT_APPLIED: expected=' + t.attributeId + ' actual=' + appliedTheme + ' id=' + t.id);
        }
      }
      else if (appliedTheme !== null || !applied.darkClass) {
        // A correctly applied `dark` theme leaves no attribute behind (base
        // themes have no `cssThemeId`) and only adds the `dark` class.
        throw new Error('THEME_NOT_APPLIED: expected=dark actual=' + appliedTheme + ' id=' + t.id);
      }

      // The launch sequence may still be settling when the first frame is
      // taken: artwork on the initial view loads late and startup toasts
      // (vue-sonner, bottom right) pop up a few seconds in. Either one makes a
      // frame differ run to run, so wait for the document to finish loading,
      // every <img> to settle, the fonts to be ready and the toast stack to
      // clear before capturing.
      await browser.waitUntil(
        async () =>
          await browser.execute(() => {
            if (document.readyState !== 'complete') {
              return false;
            }
            const images = Array.from(document.images || []);
            if (!images.every((img) => img.complete)) {
              return false;
            }
            return document.querySelectorAll('[data-sonner-toast]').length === 0;
          }),
        { timeout: 30000, interval: 250, timeoutMsg: 'PAGE_NOT_SETTLED: ' + t.id },
      );
      await browser.executeAsync(function (done) {
        if (document.fonts && document.fonts.ready) {
          document.fonts.ready.then(function () {
            done(true);
          });
        } else {
          done(true);
        }
      });
      await browser.pause(500);

      const current = path.join(BASELINES, t.id + '.current.png');
      const baseline = path.join(BASELINES, t.id + '.png');
      const frameOutput = captureFrame(current);
      console.log('FRAME ' + t.id + ' bytes=' + fs.statSync(current).size + ' ' + frameOutput);

      if (UPDATE || !fs.existsSync(baseline)) {
        fs.copyFileSync(current, baseline);
        return;
      }

      const a = PNG.sync.read(fs.readFileSync(baseline));
      const b = PNG.sync.read(fs.readFileSync(current));
      if (a.width !== b.width || a.height !== b.height) {
        throw new Error('SIZE_MISMATCH: ' + t.id + ' baseline=' + a.width + 'x' + a.height + ' current=' + b.width + 'x' + b.height);
      }

      const diff = pixelmatch(a.data, b.data, null, a.width, a.height, { threshold: 0.1 });
      const ratio = diff / (a.width * a.height);
      console.log('DIFF ' + t.id + ' pixels=' + diff + ' ratio=' + ratio + ' size=' + a.width + 'x' + a.height);
      if (ratio > 0.001) {
        throw new Error('VISUAL_DIFF: ' + t.id + ' ratio=' + ratio);
      }

      // FORK-MODIFICATION 2026-12-08 (Task 17 fix, review I1): coarse pixelmatch
      // gate above + strict per-channel gate below; either one failing fails the
      // test. pixelmatch threshold 0.1 ⇒ maxDelta ≈ 352, which lets a uniform
      // ~20/255 surface recolour through (vivid-light vs cool-light: ratio
      // 0.000879). Defaults: minChannelDelta=12 (≈4.7% per channel),
      // minShiftPixels=64 (an 8×8 block of shifted pixels).
      const shift = countColorShiftPixels(baseline, current);
      if (shift.error) {
        throw new Error('COLOR_SHIFT_' + shift.error + ': ' + t.id);
      }
      console.log('COLOR_SHIFT ' + t.id + ' shift=' + shift.shiftPixels + ' ratio=' + shift.ratio + ' minChannelDelta=' + shift.minChannelDelta);
      if (shift.shiftPixels >= shift.minShiftPixels) {
        throw new Error('COLOR_SHIFT_DETECTED: ' + t.id + ' shift=' + shift.shiftPixels + ' ratio=' + shift.ratio + ' minChannelDelta=' + shift.minChannelDelta);
      }
    });
  }

  it('axe naming gate on real app', async () => {
    const axeSource = fs.readFileSync(require.resolve('axe-core/axe.min.js'), 'utf8');
    await browser.execute(axeSource);
    const results = await browser.executeAsync(function (done) {
      window.axe.run(document, { runOnly: ['wcag2a', 'wcag2aa'] }).then(done).catch(function (e) {
        done({ error: String(e) });
      });
    });
    if (results.error) {
      throw new Error('AXE_RUN_FAIL: ' + results.error);
    }

    fs.writeFileSync(
      path.join(REPO, 'docs', 'brand', 'axe-report.json'),
      JSON.stringify(results.violations, null, 2) + '\n',
      'utf8',
    );

    const summary = results.violations.map((v) => v.id + ':' + v.impact + ':' + v.nodes.length);
    console.log('AXE_VIOLATIONS=' + results.violations.length + ' ' + JSON.stringify(summary));

    const naming = results.violations
      .filter((v) => namingIds.includes(v.id) && (v.impact === 'serious' || v.impact === 'critical'));
    if (naming.length > 0) {
      throw new Error('AXE_NAMING: ' + naming.map((v) => v.id).join(','));
    }
  });
});
