import { readFileSync, mkdtempSync, rmSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
const ROOT = path.resolve(fileURLToPath(new URL('..', import.meta.url)));
const fail = (msg) => {
  console.error('TOKENS_VERIFY_FAIL: ' + msg);
  process.exit(1);
};
const contract = JSON.parse(readFileSync(ROOT + '/docs/brand/token-contract.json', 'utf8'));
const css = readFileSync(ROOT + '/src/styles/tokens.css', 'utf8');
const ts = readFileSync(ROOT + '/src/modules/themes/afm-themes.generated.ts', 'utf8');
const vars = readFileSync(ROOT + '/src/styles/vars.css', 'utf8');
const esc = s => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
function cssBlock(sel) {
  const m = css.match(new RegExp('(^|\\n)' + esc(sel) + '\\s*\\{([\\s\\S]*?)\\n\\}'));
  if (!m) fail('cssBlock missing ' + sel);
  const out = {};
  const entry = /(--[a-z0-9-]+):\s*([^;]+);/g;
  let e;
  while ((e = entry.exec(m[2])) !== null) out[e[1]] = e[2].replace(/\s+/g, ' ').trim();
  return out;
}
function tsRecord(constName) {
  const m = ts.match(new RegExp('export const ' + constName + '[^=]*=\\s*\\{([\\s\\S]*?)\\n\\};'));
  if (!m) fail('tsRecord missing ' + constName);
  const out = {};
  const entry = /'(--[a-z0-9-]+)':\s*'([^']*)'/g;
  let e;
  while ((e = entry.exec(m[1])) !== null) out[e[1]] = e[2];
  return out;
}
// gate 1: temp regen byte-compare
const tmp = mkdtempSync(path.join(tmpdir(), 'afm-tokens-'));
try {
  execFileSync(process.execPath, [ROOT + '/scripts/build-tokens.mjs', '--out-dir', tmp], { stdio: 'inherit' });
  execFileSync(process.execPath, [ROOT + '/scripts/build-slint-tokens.mjs', '--out-dir', tmp], { stdio: 'inherit' });
  execFileSync(process.execPath, [ROOT + '/scripts/build-slint-icons.mjs', '--out-dir', tmp], { stdio: 'inherit' });
  for (const rel of ['src/styles/tokens.css', 'src/modules/themes/afm-themes.generated.ts', 'src-tauri/ui/theme.slint', 'src-tauri/ui/icons.slint']) {
    if (!readFileSync(path.join(tmp, rel)).equals(readFileSync(path.join(ROOT, rel)))) fail('gate1 regen mismatch ' + rel);
  }
}
finally {
  rmSync(tmp, { recursive: true, force: true });
}
// gate 2: per-segment bare HSL + alpha whitelist + required colors
const BARE = /^\d+(\.\d+)? \d+(\.\d+)?% \d+(\.\d+)?%$/;
// The contract pins the required color names, but every segment emits more colors
// (base-light 74, base-dark 54, AFM themes 80 except afm-vivid-light 83). The DTCG source is the
// authority on WHICH names are colors, so the checked set of a segment is every
// $type==='color' token of that segment's DTCG theme. Checking only the contract
// names would let any other color token gain alpha without turning a gate red.
const dtcgTheme = id => JSON.parse(readFileSync(ROOT + '/docs/brand/tokens/themes/' + id + '.json', 'utf8')).themes[id];
const colorNames = theme => Object.keys(theme).filter(k => theme[k].$type === 'color').map(k => '--' + k);
function checkSeg(label, seg, required, alphaAllowed, colorSet) {
  for (const name of required) if (!(name in seg)) fail('gate2 ' + label + ' missing ' + name);
  for (const name of colorSet) {
    if (!(name in seg)) continue;
    const value = seg[name];
    if (value.includes(' / ')) {
      if (!alphaAllowed.includes(name)) fail('gate2 ' + label + ' alpha not allowed ' + name);
      if (!BARE.test(value.split(' / ')[0])) fail('gate2 ' + label + ' bad alpha base ' + name + '=' + value);
    }
    else if (!BARE.test(value)) fail('gate2 ' + label + ' not bare HSL ' + name + '=' + value);
  }
}
const rootSeg = cssBlock(':root');
const darkSeg = cssBlock('.dark');
// --brand-ink is AFM-only: it is absent from the pre-migration base themes in vars.css,
// so base-light/base-dark legitimately do not declare it. Contract list = AFM union.
const AFM_ONLY_COLOR_TOKENS = ['--brand-ink'];
const baseLightRequired = contract.requiredColorTokens.filter(name => !AFM_ONLY_COLOR_TOKENS.includes(name));
const baseLightTheme = dtcgTheme('base-light');
const baseDarkTheme = dtcgTheme('base-dark');
checkSeg('base-light', rootSeg, baseLightRequired, contract.alphaAllowedBaseLight, colorNames(baseLightTheme));
checkSeg('base-dark', darkSeg, Object.keys(darkSeg), contract.alphaAllowedBaseDark, colorNames(baseDarkTheme));
const TS_MAP = { 'afm-warm-light': 'AFM_WARM_LIGHT_VARIABLES', 'afm-warm-dark': 'AFM_WARM_DARK_VARIABLES', 'afm-vivid-light': 'AFM_VIVID_LIGHT_VARIABLES', 'afm-cool-light': 'AFM_COOL_LIGHT_VARIABLES', 'afm-soft-light': 'AFM_SOFT_LIGHT_VARIABLES' };
for (const [id, constName] of Object.entries(TS_MAP)) checkSeg(id, tsRecord(constName), contract.requiredColorTokens, contract.alphaAllowedAfm, colorNames(dtcgTheme(id)));
// gate 3: base-dark inherit exempt recomputed from DTCG
const lightColors = colorNames(baseLightTheme);
const darkNames = new Set(colorNames(baseDarkTheme));
const exempt = lightColors.filter(n => !darkNames.has(n)).sort();
if (JSON.stringify(exempt) !== JSON.stringify(contract.baseDarkInheritExempt)) fail('gate3 exempt mismatch computed=' + JSON.stringify(exempt) + ' contract=' + JSON.stringify(contract.baseDarkInheritExempt));
// gate 4: contrast (AFM hard fail, base report only)
function parseHsl(v) {
  const m = v.match(/^(\d+(?:\.\d+)?) (\d+(?:\.\d+)?)% (\d+(?:\.\d+)?)%(?: \/ (\d+(?:\.\d+)?)%)?$/);
  if (!m) fail('gate4 unparseable ' + v);
  return { h: +m[1], s: +m[2] / 100, l: +m[3] / 100, a: m[4] === undefined ? 1 : +m[4] / 100 };
}
function hslToRgb({ h, s, l }) {
  const c = (1 - Math.abs(2 * l - 1)) * s, hp = h / 60, x = c * (1 - Math.abs(hp % 2 - 1));
  let r = 0, g = 0, b = 0;
  if (hp < 1) {
    [r, g, b] = [c, x, 0];
  }
  else if (hp < 2) {
    [r, g, b] = [x, c, 0];
  }
  else if (hp < 3) {
    [r, g, b] = [0, c, x];
  }
  else if (hp < 4) {
    [r, g, b] = [0, x, c];
  }
  else if (hp < 5) {
    [r, g, b] = [x, 0, c];
  }
  else {
    [r, g, b] = [c, 0, x];
  }
  const m = l - c / 2;
  return [r + m, g + m, b + m];
}
function tokenRgb(value, backdrop) {
  const p = parseHsl(value), rgb = hslToRgb(p);
  if (p.a < 1) {
    const bg = backdrop || [1, 1, 1];
    return [0, 1, 2].map(i => p.a * rgb[i] + (1 - p.a) * bg[i]);
  }
  return rgb;
}
const lin = c => c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
const lum = (rgb) => {
  const [r, g, b] = rgb.map(lin);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const ratio = (f, b) => {
  const l1 = lum(f), l2 = lum(b);
  return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
};
function segContrast(seg, pair, min, label, hard) {
  const fv = seg[pair[0]], bv = seg[pair[1]];
  if (fv === undefined || bv === undefined) {
    if (hard) fail('gate4 ' + label + ' missing pair ' + pair.join('/'));
    return;
  }
  const bg = tokenRgb(bv, [1, 1, 1]), fg = tokenRgb(fv, bg), r = ratio(fg, bg);
  if (r < min) {
    if (hard) fail('gate4 ' + label + ' ' + pair.join('/') + ' ratio=' + r.toFixed(3) + ' < ' + min);
    else console.log('REPORT ' + label + ' ' + pair.join('/') + ' ratio=' + r.toFixed(3) + ' < ' + min);
  }
}
const TOOLBAR = [['--toolbar-action-foreground', '--window-toolbar'], ['--toolbar-action-foreground', '--background']];
for (const [id, constName] of Object.entries(TS_MAP)) {
  const seg = tsRecord(constName);
  for (const pair of contract.contrastPairs) segContrast(seg, pair, contract.minTextContrast, id, true);
  for (const pair of TOOLBAR) segContrast(seg, pair, contract.minIconContrast, id, true);
}
for (const pair of contract.contrastPairs) segContrast(rootSeg, pair, contract.minTextContrast, 'base-light', false);
for (const pair of TOOLBAR) segContrast(rootSeg, pair, contract.minIconContrast, 'base-light', false);
const darkMerged = { ...rootSeg, ...darkSeg };
for (const pair of contract.contrastPairs) segContrast(darkMerged, pair, contract.minTextContrast, 'base-dark', false);
for (const pair of TOOLBAR) segContrast(darkMerged, pair, contract.minIconContrast, 'base-dark', false);
// gate 5: locked sizes present in vars.css
for (const [name, value] of Object.entries(contract.lockedSizes)) {
  if (!new RegExp('(^|\\n)[ \\t]*' + esc(name) + '\\s*:\\s*' + esc(value) + '\\s*;').test(vars)) fail('gate5 locked size missing ' + name + ':' + value);
}
// gate 6: brand-steel stays an alias to core.brand in every theme.
// Theme unification's red line: all six themes must author brand-steel as
// $type=color with $value="{core.brand}" — never an inlined literal. dtcgTheme()
// is a plain JSON.parse of the DTCG file with no alias resolution, so this gate
// sees the raw authoring value rather than a resolved colour.
const BRAND_STEEL_THEME_IDS = ['base-light', 'base-dark', 'afm-warm-light', 'afm-warm-dark', 'afm-vivid-light', 'afm-cool-light', 'afm-soft-light'];
const BRAND_STEEL_ALIAS = '{core.brand}';
for (const id of BRAND_STEEL_THEME_IDS) {
  const brandSteel = dtcgTheme(id)['brand-steel'];
  if (brandSteel === undefined) fail('gate6 brand-steel alias missing ' + id + ' actual=undefined');
  if (brandSteel.$type !== 'color') fail('gate6 brand-steel $type not color ' + id + ' actual=' + JSON.stringify(brandSteel.$type));
  if (brandSteel.$value !== BRAND_STEEL_ALIAS) fail('gate6 brand-steel alias broken ' + id + ' expected=' + BRAND_STEEL_ALIAS + ' actual=' + JSON.stringify(brandSteel.$value));
}
// gate 7: generated Slint theme / metrics stay value-identical to the CSS cascade.
// Slint has no hsl() literal, so src-tauri/ui/theme.slint stores every colour as
// 8-bit sRGB hex (#rrggbb or #rrggbbaa). Convert the CSS HSL strings back with
// the same formula the generator uses and compare token by token.
const slintTheme = readFileSync(ROOT + '/src-tauri/ui/theme.slint', 'utf8');
const slintMetrics = readFileSync(ROOT + '/src-tauri/ui/metrics.slint', 'utf8');
const slintNativeUi = readFileSync(ROOT + '/src-tauri/src/native_ui.rs', 'utf8');
const slintThemesBlock = slintTheme.match(/export global Themes \{([\s\S]*?)\n\}/);
if (!slintThemesBlock) fail('gate7 Themes block missing');
const slintPalettes = {};
const slintPaletteRe = /out property <ThemePalette> ([a-z0-9-]+): \{([\s\S]*?)\n {4}\};/g;
let paletteMatch;
while ((paletteMatch = slintPaletteRe.exec(slintThemesBlock[1])) !== null) {
  const palette = {};
  const fieldRe = /^\s*([a-z0-9-]+):\s*(#[0-9a-f]{6}(?:[0-9a-f]{2})?),\s*$/gm;
  let fieldMatch;
  while ((fieldMatch = fieldRe.exec(paletteMatch[2])) !== null) palette[fieldMatch[1]] = fieldMatch[2];
  slintPalettes[paletteMatch[1]] = palette;
}
const IS_COLOR_HSL = /^\d+(?:\.\d+)? \d+(?:\.\d+)?% \d+(?:\.\d+)?%(?: \/ \d+(?:\.\d+)?%)?$/;
function hexByte(c) {
  return Math.max(0, Math.min(255, Math.round(c * 255))).toString(16).padStart(2, '0');
}
function hexFromCss(value) {
  const p = parseHsl(value);
  const rgb = hslToRgb(p);
  let hex = '#' + rgb.map(hexByte).join('');
  if (p.a < 1) hex += hexByte(p.a);
  return hex;
}
const slintExpected = { 'base-light': rootSeg, 'base-dark': { ...rootSeg, ...darkSeg } };
for (const [id, constName] of Object.entries(TS_MAP)) {
  const base = id === 'afm-warm-dark' ? slintExpected['base-dark'] : rootSeg;
  slintExpected[id] = { ...base, ...tsRecord(constName) };
}
let slintCompared = 0;
for (const [id, cssSeg] of Object.entries(slintExpected)) {
  const palette = slintPalettes[id];
  if (!palette) fail('gate7 slint palette missing ' + id);
  for (const [cssName, value] of Object.entries(cssSeg)) {
    if (!IS_COLOR_HSL.test(value)) continue;
    const name = cssName.replace(/^--/, '');
    if (!(name in palette)) fail('gate7 slint token missing ' + id + '.' + name);
    const expected = hexFromCss(value);
    if (palette[name] !== expected) fail('gate7 slint token mismatch ' + id + '.' + name + ' expected=' + expected + ' actual=' + palette[name]);
    slintCompared++;
  }
}
// Default theme + theme id list must agree across registry.ts, theme.slint and native_ui.rs.
const registrySource = readFileSync(ROOT + '/src/modules/themes/registry.ts', 'utf8');
const registryDefault = registrySource.match(/DEFAULT_THEME_ID[^=]*=\s*'([^']+)'/);
if (!registryDefault) fail('gate7 cannot read DEFAULT_THEME_ID from registry.ts');
const slintDefault = slintTheme.match(/out property <string> theme-id: "([^"]+)";/);
if (!slintDefault) fail('gate7 theme.slint theme-id default missing');
if (slintDefault[1] !== registryDefault[1]) fail('gate7 theme.slint default mismatch expected=' + registryDefault[1] + ' actual=' + slintDefault[1]);
const nativeDefault = slintNativeUi.match(/pub const DEFAULT_THEME_ID: &str = "([^"]+)";/);
if (!nativeDefault) fail('gate7 native_ui.rs DEFAULT_THEME_ID missing');
if (nativeDefault[1] !== registryDefault[1]) fail('gate7 native_ui.rs default mismatch expected=' + registryDefault[1] + ' actual=' + nativeDefault[1]);
const nativeIdsBlock = slintNativeUi.match(/pub const THEME_IDS: &\[&str\] = &\[([\s\S]*?)\];/);
if (!nativeIdsBlock) fail('gate7 native_ui.rs THEME_IDS missing');
const nativeIds = [...nativeIdsBlock[1].matchAll(/"([^"]+)"/g)].map(m => m[1]);
const paletteIds = Object.keys(slintPalettes);
if (JSON.stringify(nativeIds) !== JSON.stringify(paletteIds)) fail('gate7 THEME_IDS order mismatch native=' + JSON.stringify(nativeIds) + ' slint=' + JSON.stringify(paletteIds));
// Locked sizes must be present verbatim in metrics.slint.
for (const [name, value] of Object.entries(contract.lockedSizes)) {
  const prop = name.replace(/^--/, '');
  if (!new RegExp('\\b' + esc(prop) + '\\s*:\\s*' + esc(value) + '\\s*;').test(slintMetrics)) fail('gate7 metrics locked size missing ' + prop + ':' + value);
}
console.log('TOKENS_VERIFY_OK root=' + Object.keys(rootSeg).length + ' dark=' + Object.keys(darkSeg).length + ' exempt=' + exempt.length + ' alias=' + BRAND_STEEL_THEME_IDS.length + ' slint=' + paletteIds.length + ' slintTokens=' + slintCompared);
