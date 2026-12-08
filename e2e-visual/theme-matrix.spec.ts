import { test, expect } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
// FORK-MODIFICATION 2026-12-08 (Task 17 fix, review I1, dispatch §10.2): both
// visual layers share one strict colour-shift criterion and one set of defaults.
import { countColorShiftPixels } from '../e2e-webdriver/test/helpers/color-shift.js';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '..');
const require = createRequire(path.join(ROOT, 'package.json'));
const { PNG } = require('pngjs');
const pixelmatch = require('pixelmatch');

const SURFACE = path.join(HERE, 'surface');
const BASELINES = path.join(HERE, 'baselines');
const UPDATE = process.env.AFM_VISUAL_UPDATE === '1';
const THEMES = ['afm-warm-light', 'afm-warm-dark', 'afm-vivid-light', 'afm-cool-light', 'light', 'dark'];
const MIME: Record<string, string> = {
  '.html': 'text/html',
  '.js': 'text/javascript',
  '.css': 'text/css',
  '.json': 'application/json',
  '.png': 'image/png',
  '.svg': 'image/svg+xml',
  '.woff': 'font/woff',
  '.woff2': 'font/woff2',
  '.ttf': 'font/ttf',
};

test.beforeAll(() => {
  execFileSync(process.execPath, [path.join(SURFACE, 'build-surface.mjs')], {
    cwd: ROOT,
    stdio: 'inherit',
  });
  fs.mkdirSync(BASELINES, { recursive: true });
});

test.beforeEach(async ({ page }) => {
  await page.route('**/*', (route) => {
    const url = new URL(route.request().url());
    const pathname = url.pathname === '/' ? '/index.html' : url.pathname;
    const file = path.join(SURFACE, pathname);

    if (fs.existsSync(file) && fs.statSync(file).isFile()) {
      const ext = path.extname(file).toLowerCase();
      route.fulfill({
        status: 200,
        contentType: MIME[ext] || 'application/octet-stream',
        body: fs.readFileSync(file),
      });
    }
    else {
      route.fulfill({
        status: 404,
        contentType: 'text/plain',
        body: 'not found',
      });
    }
  });
});

test('coverage: every afm-themes.css selector exists in surface', async ({ page }) => {
  await page.goto('/?afm-theme=afm-warm-light');
  const css = fs.readFileSync(path.join(ROOT, 'src', 'styles', 'afm-themes.css'), 'utf8')
    .replace(/\/\*[\s\S]*?\*\//g, '');
  const missing: string[] = [];
  const seen = new Set<string>();

  for (const m of css.matchAll(/html\[data-afm-theme[^\]]*\][^{]*\{/g)) {
    for (const raw of m[0].slice(0, -1).split(',')) {
      const sel = raw.trim()
        .replace(/^html\[data-afm-theme[^\]]*\]\s*/, '')
        .replace(/^[>+~]\s*/, '')
        .replace(/:hover/g, '')
        .replace(/::[a-z-]+/g, '');

      if (!sel || seen.has(sel)) continue;
      seen.add(sel);

      if ((await page.locator(sel).count()) === 0) missing.push(sel);
    }
  }

  expect(missing).toEqual([]);
});

for (const theme of THEMES) {
  test(`matrix: ${theme}`, async ({ page }) => {
    await page.goto(`/?afm-theme=${theme}`);
    await page.evaluate(async () => {
      await document.fonts.ready;
    });
    const shot = await page.screenshot({ fullPage: true });
    const baseline = path.join(BASELINES, `${theme}.png`);

    if (UPDATE || !fs.existsSync(baseline)) {
      fs.writeFileSync(baseline, shot);

      return;
    }

    const a = PNG.sync.read(fs.readFileSync(baseline));
    const b = PNG.sync.read(shot);

    expect(b.width).toBe(a.width);
    expect(b.height).toBe(a.height);

    const diff = pixelmatch(a.data, b.data, null, a.width, a.height, { threshold: 0.1 });

    expect(diff / (a.width * a.height)).toBeLessThanOrEqual(0.001);

    // FORK-MODIFICATION 2026-12-08 (Task 17 fix, review I1, dispatch §10.2):
    // coarse pixelmatch gate above + strict per-channel gate below; either one
    // failing fails the test. pixelmatch threshold 0.1 ⇒ maxDelta ≈ 352, so a
    // flat ~20/255 recolour slips through (vivid-light vs cool-light scores
    // ratio 0.000879). Same helper and same defaults (12 / 64) as the WebDriver
    // layer.
    const shift = countColorShiftPixels(baseline, shot);

    if ('error' in shift) {
      throw new Error(`COLOR_SHIFT_${shift.error}: ${theme}`);
    }

    console.log(`COLOR_SHIFT ${theme} shift=${shift.shiftPixels} ratio=${shift.ratio} minChannelDelta=${shift.minChannelDelta}`);
    expect(shift.shiftPixels).toBeLessThan(shift.minShiftPixels);
  });
}

test('axe: naming rules have no serious/critical violations', async ({ page }) => {
  await page.goto('/?afm-theme=afm-warm-light');
  const results = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
  const namingIds = ['button-name', 'link-name', 'input-button-name', 'aria-command-name', 'label'];
  const naming = results.violations.filter(v => namingIds.includes(v.id) && (v.impact === 'serious' || v.impact === 'critical'));

  expect(naming).toEqual([]);
});
