# UI Design Tokens & Theme Unification Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 建立 DTCG 单一 token 源经 style-dictionary 构建时生成，零视觉差异地统一四套 AFM 主题，并补齐视觉回归基线与图标按钮可访问性命名。

**Architecture:** 仅构建时改动：`docs/brand/tokens/*.json`（DTCG）→ `scripts/build-tokens.mjs`（style-dictionary `exportPlatform` + 自写序列化）→ `src/styles/tokens.css`（`:root`/`.dark`）与 `src/modules/themes/afm-themes.generated.ts`（四套 variables 记录）。`afm-themes.ts` 变薄壳导入生成记录；`registry.ts`/`use-theme.ts` 运行时通道零改动。`verify-tokens.mjs`（五道门禁）+ 夹具相等 vitest 测试锁死零漂移；Playwright（Edge）+ wdio PrintWindow 提供视觉基线；axe-core + i18n aria-label/title 修图标按钮命名。

**Tech Stack:** Vue 3.5 / TypeScript ~6.0 / Vite 8 / Vitest 4 / style-dictionary 5.8（devDep）/ @playwright/test + @axe-core/playwright + pixelmatch + pngjs（devDep）/ WebdriverIO 9 + EdgeDriver（e2e-webdriver 子包）/ Node >=24.16 / esbuild（既有 devDep，scratch 打包用）。

**Spec:** `docs/superpowers/specs/2026-12-03-ui-design-tokens-theme-unification-design.md`（HEAD 3be9fbab）。

## Global Constraints

以下逐条来自 spec §6（订正后原值），任何批次不得违反：

1. 颜色 token 裸 HSL 三元组，不自带 alpha（例外按段白名单：AFM 主题 --popover/--input；base-dark 另有 --card 原样保留；base-light 无）。
2. FORK-MODIFICATION 锁定尺寸一律不动；不改 html { font-size }。
3. 深色覆盖按 §4.1 门禁 3 订正语义：48 全集约束 AFM 主题；base-dark 覆盖 base-light 颜色 token 减 20 显式继承豁免。
4. 对比度：正文/小字 ≥4.5:1；族色图标对标题栏 ≥3:1。
5. 形状层铁律 A/B：A 只写颜色/形状/字体/阴影，绝不写宽度/高度/间距/位置，加线用 box-shadow: inset 不用 border-left；B 每条选择器必带 html[data-afm-theme='...'] 前缀。
6. 品牌钢蓝 #607A87（= 200 16.9% 45.3%）每套主题至少一处承载（R2）；承载 token = `--brand-steel`（六套主题统一提供），各主题现有 `--brand` 值一律不动。
7. 衬线栈含本机真实安装的 "Noto Serif SC"。
8. 不引 Tailwind；不搬 React 生态依赖；demo 仓与个位数星标工具不上生产。
9. registry.ts / use-theme.ts 运行时通道零改动；扩展主题同构不破坏。
10. 探针/日志/临时脚本写 .superpowers/sdd/（纯 ASCII）；中文内容放 UTF-8 载荷文件。
11. 提交排除接力链未提交改动（docs/relay/**、docs/AGENT-RELAY.md、docs/RELAY-*、docs/plan-relay.md、docs/relay.json、reports/**）；严禁 git add -A / git add .。
12. 浏览器用 Edge；抓屏先确认 Default 桌面，PrintWindow 优先。

执行约束（补充）：

- 零视觉差异为主线；迁移中发现真实缺陷先列清单请用户裁决后才改，不静默改观感。
- 每批提交逐路径 add、英文标题；不 push、不打 tag、不发版（须用户当轮明确授权）。
- 仓库根 `F:\soft\00selfmade\filemanager\sigma-file-manager`；scratch 根 `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens`（纯 ASCII，有 junction 环不能 -Recurse 枚举）。
- 本机 stable Rust 损坏，tauri 构建借 1.90.0 + vcvars64；构建 wrapper 复用已验证的 repo 级 `sigma-file-manager/.superpowers/sdd/build-fb4.cmd`（执行者先读它取工具链路径，不编造）。新 wrapper build-b1.cmd / build-debug-b1.cmd / build-close.cmd 同样放 repo 级 `.superpowers/sdd/`，纯 ASCII。
- 版本号保持 4.0.6（未授权 bump）；NSIS 同版本重装可能返回 2（接受 0/2，但须核安装文件时间戳/哈希）。
- 判据是产物/远端状态真的对，而非退出码 0；台账数字一律盘上回读。

---

## File Structure

**Create（repo，提交入库）:**

- `docs/brand/DESIGN.md` — 设计规范（Task 7）。
- `docs/brand/token-contract.json` — 五道门禁 + 相等测试共享契约（Task 3 生成）。
- `docs/brand/tokens/core.json` — 共享别名靶：brand/serif/sans/radius（Task 3）。
- `docs/brand/tokens/themes/base-light.json`、`base-dark.json`、`afm-warm-light.json`、`afm-warm-dark.json`、`afm-vivid-light.json`、`afm-cool-light.json` — DTCG 主题源（Task 3；vivid 在 Task 10 增 --vivid-cycle-1/2/3）。
- `scripts/build-tokens.mjs` — SD → tokens.css + 生成 TS（Task 4）。
- `scripts/verify-tokens.mjs` — 五道门禁（Task 6）。
- `scripts/audit-icon-button-names.mjs` — 图标按钮命名枚举审计（Task 12）。
- `src/styles/tokens.css` — 生成物，:root/.dark（Task 4）。
- `src/modules/themes/afm-themes.generated.ts` — 生成物，四套 variables（Task 4）。
- `src/modules/themes/__tests__/fixtures/afm-theme-values-4.0.6.json` — 迁移前值夹具（Task 1）。
- `src/modules/themes/__tests__/afm-token-fixture.test.ts` — 生成物 vs 夹具相等测试（Task 2）。
- `e2e-visual/playwright.config.ts`、`e2e-visual/theme-matrix.spec.ts`、`e2e-visual/baselines/**` — 前端视觉基线（Task 16/18；全 app boot 尝试用临时 config+spec，内联 addInitScript 注入 tauri stub，不建独立 stub 文件，尝试结束即删）。
- `e2e-visual/surface/index.html`、`e2e-visual/surface/main.js`、`e2e-visual/surface/build-surface.mjs` — surface harness 源（Task 16；dist/ 构建产物不入库）。
- `e2e-webdriver/test/helpers/print-window.js`、`e2e-webdriver/test/helpers/print-window.ps1`、`e2e-webdriver/test/specs/visual-baseline.e2e.js`、`e2e-webdriver/test/baselines/**` — WebView 视觉基线（Task 17/18）。
- `docs/brand/icon-button-audit.json` — 审计产物（Task 12）。
- `docs/brand/axe-report.json` — 真 app axe 全量违规报告（Task 17）。
- `docs/handoff-2026-12-03-ui-tokens-theme-unification.md` — 收口交接（Task 19）。

**Modify（repo）:**

- `src/styles/vars.css` — 移除被迁移段（Task 5）。
- `src/styles/index.css` — 首行插 `@import "./tokens.css";`（Task 5）。
- `src/modules/themes/afm-themes.ts` — 薄壳化（Task 5）。
- `src/styles/afm-themes.css` — vivid 6 行 hsl + 3 行 --entry-accent 裸三元组 var 化（Task 10）。
- `src/modules/themes/__tests__/afm-themes.test.ts` — 追加形状层禁 hsl 字面量测试（Task 9）。
- `src/modules/themes/__tests__/afm-token-fixture.test.ts` — vivid 分支钉死 3 新 key（Task 10）。
- `package.json` — devDeps + scripts（tokens/verify:tokens/verify:icons/test:visual）+ check 链挂 verify:tokens/verify:icons（Task 4/6/15/16/18）。
- `e2e-webdriver/package.json` — devDeps pixelmatch/pngjs/axe-core（Task 17）。
- `src/localization/messages/*.json`（17 个）— 图标按钮命名 key（Task 13）。
- 含 `size="icon"` 的 `.vue` 站点（Task 12 审计枚举）— 补 :aria-label（Task 14；既有 Tooltip 已覆盖 hover，不另插 title）。
- `docs/open-items-2026-11-24.md` — 登记 axe 非命名类违规/缺陷清单请裁决（Task 17/18/19）。
- `docs/superpowers/specs/2026-12-03-ui-design-tokens-theme-unification-design.md` — 豁免名单与计算值不符时收口订正 §4.1（Task 19）。

**Scratch（.superpowers/sdd/afm-tokens/，纯 ASCII，不提交）:**

- `extract-fixture.mjs`（Task 1）、`convert-dtcg.mjs`（Task 3）、`migrate-vars.mjs` + `thin-shell.mjs`（Task 5）、`alias-pass.mjs`（Task 11）、`migration-manifest.json`（Task 1 产物）、`afm-themes.bundle.mjs`（Task 1 临时）。
- `build-bundle.mjs`、`afm-themes.iife.js`、`capture-frame.ps1`、`capture-frames.mjs`（Task 0/8，mode 参数 pre/post）、`compare-frames.mjs`（Task 8）、`pre-frames.txt`、`exempt-reconcile.txt`（Task 3/19）。
- `patch-shape-red.mjs`（Task 9）、`add-vivid-cycle.mjs` + `replace-vivid-css.mjs` + `patch-fixture-test.mjs`（Task 10）、`icon-labels.json` + `apply-icon-labels.mjs`（Task 13）、`apply-icon-aria.mjs`（Task 14）、`uia-check.ps1`（Task 19）、`b1-install.txt`/`close-install.txt`（Task 8/19 安装记录）。
- 构建 wrapper `build-b1.cmd`（Task 8）、`build-debug-b1.cmd`（Task 17）、`build-close.cmd`（Task 19）放 **repo 级** `sigma-file-manager/.superpowers/sdd/`（与 build-fb4.cmd 同目录，纯 ASCII）。

**零改动（硬约束 9）:** `src/modules/themes/registry.ts`、`src/stores/storage/composables/use-theme.ts`。

---

## Task 0: 迁移前真机取帧（已装 4.0.6 基线，自包含 scratch）

**Files:**
- Create: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\build-bundle.mjs`
- Create: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\capture-frame.ps1`
- Create: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\surface-patterns.json`（UTF-8 载荷，中文匹配词放这里，脚本本体保持纯 ASCII）
- Create: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\capture-frames.mjs`
- Create: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\afm-themes.iife.js`（build-bundle 产物）
- Create: `F:\soft\00selfmade\filemanager\.superpowers\sdd\ui-tokens-frames\pre\*.png`
- Create: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\pre-frames.txt`
- Read（不修改）: 已装 4.0.6 exe（卸载注册表 InstallLocation）、`sigma-file-manager\src\modules\themes\afm-themes.ts`（esbuild bundle 入口）、`sigma-file-manager\package.json`（取 esbuild）

**Interfaces:**
- Consumes: 已装 release exe；repo `afm-themes.ts` 的 `AFM_THEMES`（每条目 `{id, baseTheme:'light'|'dark', cssThemeId:string|null, variables:Record<'--x',string>}`）。
- Produces: `pre/current-main.png`（两模式必取）+ `pre/<theme>-<surface>.png` 矩阵帧（CDP 可用时）+ `pre-frames.txt`（帧清单 + notes）。Task 8 以 `post` 模式复用 `capture-frames.mjs`，Task 19 复用比对。
- 主题切换镜像 `use-theme.ts`：逐键 `removeProperty` → `classList.toggle('dark', baseTheme==='dark')` → `Object.entries(variables).setProperty` → 有 `cssThemeId` 则 `dataset.afmTheme=cssThemeId` 否则 `delete`。

**说明:** 本任务不改 repo、不 commit；全部产物在 workspace 级 scratch（脚本纯 ASCII，中文只进 `surface-patterns.json`）。旧桌面校验探针已不存在，取帧逻辑自包含重写，不指任何盘上探针文件。CDP 注入方向（`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222`）在已装 release 包上未实证，故设优雅降级：15s 不通 → 只取 `current-main.png` + 如实记阻塞，全矩阵由 Task 16/17 基线兜底（spec B1 验收本就是 spot check）。

- [ ] **Step 1: 写 build-bundle.mjs（把 afm-themes.ts 打成 IIFE 供注入）**

Create `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\build-bundle.mjs`:
```js
import { createRequire } from 'node:module';
import { statSync } from 'node:fs';
const REPO = 'F:/soft/00selfmade/filemanager/sigma-file-manager';
const SCRATCH = 'F:/soft/00selfmade/filemanager/.superpowers/sdd/afm-tokens';
const require = createRequire(REPO + '/package.json');
const esbuild = require('esbuild');
const result = esbuild.buildSync({
  entryPoints: [REPO + '/src/modules/themes/afm-themes.ts'],
  bundle: true,
  format: 'iife',
  globalName: 'AfmThemes',
  outfile: SCRATCH + '/afm-themes.iife.js',
  logLevel: 'silent',
  write: true,
});
if (result.errors.length > 0) { console.error(result.errors); process.exit(1); }
console.log('BUNDLE_OK bytes=' + statSync(SCRATCH + '/afm-themes.iife.js').size);
```
（Task 0 在 Task 5 之前跑，源文件仍是全量常量；Task 5 薄壳后 `bundle:true` 同样解析 `./afm-themes.generated` import，无需改本脚本。）

- [ ] **Step 2: 跑 bundle**

Run: `node F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\build-bundle.mjs`
Expected: `BUNDLE_OK bytes=<n>`，生成 `afm-themes.iife.js`（`window.AfmThemes.AFM_THEMES` 可用）。

- [ ] **Step 3: 写 capture-frame.ps1（PrintWindow + Default 桌面断言，纯 ASCII）**

Create `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\capture-frame.ps1`:
```powershell
param([Parameter(Mandatory=$true)][string]$OutPath)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public class WinCap {
  [StructLayout(LayoutKind.Sequential)]
  public struct RECT { public int Left; public int Top; public int Right; public int Bottom; }
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdc, uint flags);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
  [DllImport("user32.dll")] public static extern IntPtr GetThreadDesktop(uint tid);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern bool GetUserObjectInformationW(IntPtr hObj, int index, StringBuilder info, uint len, out uint needed);
  [DllImport("kernel32.dll")] public static extern uint GetCurrentThreadId();
}
"@
Add-Type -AssemblyName System.Drawing
$desk = [WinCap]::GetThreadDesktop([WinCap]::GetCurrentThreadId())
$sb = New-Object System.Text.StringBuilder 256
$need = 0
[void][WinCap]::GetUserObjectInformationW($desk, 2, $sb, 256, [ref]$need)
$deskName = $sb.ToString()
if ($deskName -notmatch 'Default') { throw "NOT_DEFAULT_DESKTOP: $deskName" }
$proc = Get-Process -Name 'alpha-file-manager' -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
if (-not $proc) { throw 'NO_MAIN_WINDOW' }
$hwnd = $proc.MainWindowHandle
$rect = New-Object WinCap+RECT
[void][WinCap]::GetWindowRect($hwnd, [ref]$rect)
$w = $rect.Right - $rect.Left
$h = $rect.Bottom - $rect.Top
if ($w -le 0 -or $h -le 0) { throw "BAD_RECT: ${w}x${h}" }
$bmp = New-Object System.Drawing.Bitmap $w, $h
$gfx = [System.Drawing.Graphics]::FromImage($bmp)
$hdc = $gfx.GetHdc()
$ok = [WinCap]::PrintWindow($hwnd, $hdc, 2)
$gfx.ReleaseHdc()
$gfx.Dispose()
if (-not $ok) { $bmp.Dispose(); throw 'PRINTWINDOW_FAILED' }
$dir = Split-Path -Parent $OutPath
if (-not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
$bmp.Save($OutPath, [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()
"FRAME_OK path=$OutPath w=$w h=$h desktop=$deskName"
```

- [ ] **Step 4: 写 surface-patterns.json（UTF-8 载荷）与 capture-frames.mjs（纯 ASCII）**

Create `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\surface-patterns.json`:
```json
{ "grid": ["grid", "网格"], "settings": ["settings", "设置"] }
```

Create `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\capture-frames.mjs`:
```js
import { spawn, spawnSync } from 'node:child_process';
import { readFileSync, writeFileSync, mkdirSync, existsSync, readdirSync } from 'node:fs';

const MODE = process.argv[2];
if (MODE !== 'pre' && MODE !== 'post') { console.error('usage: node capture-frames.mjs <pre|post>'); process.exit(1); }
const SCRATCH = 'F:/soft/00selfmade/filemanager/.superpowers/sdd/afm-tokens';
const FRAMES = 'F:/soft/00selfmade/filemanager/.superpowers/sdd/ui-tokens-frames/' + MODE;
mkdirSync(FRAMES, { recursive: true });
const notes = [];
const frames = [];
const sleep = ms => new Promise(r => setTimeout(r, ms));

const regScript = [
  "$ErrorActionPreference='SilentlyContinue'",
  "$keys=@('HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*','HKLM:\\SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*','HKCU:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*')",
  "$loc=$null",
  "foreach($k in $keys){ Get-ItemProperty $k | Where-Object { $_.DisplayName -match 'Alpha File Manager' } | ForEach-Object { if($_.InstallLocation){ $loc=$_.InstallLocation } } }",
  "if($loc){ Write-Output $loc }",
].join('\n');
const reg = spawnSync('pwsh', ['-NoProfile', '-Command', regScript], { encoding: 'utf8' });
const install = (reg.stdout || '').trim();
if (!install) { console.error('INSTALL_LOCATION_NOT_FOUND'); process.exit(1); }
const base = install.replace(/[\\/]+$/, '');
let exe = base + '\\alpha-file-manager.exe';
if (!existsSync(exe)) {
  const exes = readdirSync(install).filter(f => f.toLowerCase().endsWith('.exe'));
  if (exes.length !== 1) { console.error('EXE_AMBIGUOUS: ' + JSON.stringify(exes)); process.exit(1); }
  exe = base + '\\' + exes[0];
}
console.log('EXE=' + exe);

spawnSync('pwsh', ['-NoProfile', '-Command', "Get-Process -Name 'alpha-file-manager' -ErrorAction SilentlyContinue | Stop-Process -Force"]);
const child = spawn(exe, [], { detached: true, stdio: 'ignore', env: { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=9222' } });
child.unref();

function captureFrame(outPath) {
  let lastErr = '';
  for (let i = 0; i < 10; i++) {
    const r = spawnSync('pwsh', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', SCRATCH + '/capture-frame.ps1', '-OutPath', outPath], { encoding: 'utf8' });
    if (r.status === 0) { frames.push(outPath); return true; }
    lastErr = (r.stderr || r.stdout || '').trim();
    spawnSync('pwsh', ['-NoProfile', '-Command', 'Start-Sleep -Seconds 1']);
  }
  notes.push('CAPTURE_FAILED ' + outPath + ' :: ' + lastErr);
  return false;
}

function finish() {
  spawnSync('pwsh', ['-NoProfile', '-Command', "Get-Process -Name 'alpha-file-manager' -ErrorAction SilentlyContinue | Stop-Process -Force"]);
  const list = frames.map(f => f + ' ' + (existsSync(f) ? readFileSync(f).length : 0)).join('\n');
  writeFileSync(SCRATCH + '/' + MODE + '-frames.txt', list + '\n\nNOTES:\n' + notes.join('\n') + '\n', 'utf8');
  console.log('FRAMES_DONE mode=' + MODE + ' count=' + frames.length);
}

await sleep(3000);
captureFrame(FRAMES + '/current-main.png');

let wsUrl = null;
for (let i = 0; i < 30; i++) {
  try {
    const list = await (await fetch('http://127.0.0.1:9222/json/list')).json();
    const page = list.find(t => t.type === 'page' && t.webSocketDebuggerUrl);
    if (page) { wsUrl = page.webSocketDebuggerUrl; break; }
  } catch {}
  await sleep(500);
}
if (!wsUrl) {
  notes.push('BLOCKED: CDP 9222 not reachable in 15s; only current-main.png captured. Full matrix deferred to Task 16/17 baselines.');
  finish();
  process.exit(0);
}

const ws = new WebSocket(wsUrl);
await new Promise((res, rej) => { ws.onopen = res; ws.onerror = rej; });
let msgId = 0;
const pending = new Map();
ws.onmessage = ev => {
  const m = JSON.parse(ev.data);
  if (m.id && pending.has(m.id)) {
    const { resolve, reject } = pending.get(m.id);
    pending.delete(m.id);
    if (m.error) reject(new Error(JSON.stringify(m.error))); else resolve(m.result);
  }
};
function cdp(method, params = {}) {
  return new Promise((resolve, reject) => {
    const id = ++msgId;
    pending.set(id, { resolve, reject });
    ws.send(JSON.stringify({ id, method, params }));
  });
}
async function evaluate(expression) {
  const r = await cdp('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
  if (r.exceptionDetails) throw new Error('EVAL_EXCEPTION: ' + JSON.stringify(r.exceptionDetails));
  return r.result.value;
}

await evaluate(readFileSync(SCRATCH + '/afm-themes.iife.js', 'utf8'));
const themes = await evaluate("(() => { const afm = window.AfmThemes.AFM_THEMES.map(t => ({ id: t.id, baseTheme: t.baseTheme, cssThemeId: t.cssThemeId, variables: t.variables })); return afm.concat([{ id: 'dark', baseTheme: 'dark', cssThemeId: null, variables: {} }, { id: 'light', baseTheme: 'light', cssThemeId: null, variables: {} }]); })()");
const allKeys = await evaluate("(() => { const s = new Set(); for (const t of window.AfmThemes.AFM_THEMES) for (const k of Object.keys(t.variables)) s.add(k); return [...s]; })()");
const patterns = JSON.parse(readFileSync(SCRATCH + '/surface-patterns.json', 'utf8'));

function applyExpr(theme) {
  return "(() => { const root = document.documentElement; const keys = " + JSON.stringify(allKeys) + "; for (const k of keys) root.style.removeProperty(k); root.classList.toggle('dark', " + JSON.stringify(theme.baseTheme) + " === 'dark'); const vars = " + JSON.stringify(theme.variables) + "; for (const [k, v] of Object.entries(vars)) root.style.setProperty(k, v); const cssId = " + JSON.stringify(theme.cssThemeId) + "; if (cssId) root.dataset.afmTheme = cssId; else delete root.dataset.afmTheme; return root.dataset.afmTheme || root.className; })()";
}

const surfaces = [
  { name: 'main', expr: "(() => { const b = document.querySelector('button.nav-sidebar-item[value=\"navigator\"]'); if (b) { b.click(); return 'main'; } return null; })()" },
  { name: 'grid', expr: "(() => { const re = new RegExp(" + JSON.stringify(patterns.grid.join('|')) + ", 'i'); const b = [...document.querySelectorAll('button')].find(x => re.test((x.getAttribute('aria-label') || '') + ' ' + x.textContent)); if (b) { b.click(); return 'grid'; } return null; })()" },
  { name: 'settings', expr: "(() => { let b = document.querySelector('button.nav-sidebar-item[value=\"settings\"]'); if (!b) { const re = new RegExp(" + JSON.stringify(patterns.settings.join('|')) + ", 'i'); b = [...document.querySelectorAll('button')].find(x => re.test(x.textContent)); } if (b) { b.click(); return 'settings'; } return null; })()" },
];

for (const theme of themes) {
  await evaluate(applyExpr(theme));
  await sleep(400);
  for (const s of surfaces) {
    const ok = await evaluate(s.expr);
    if (!ok) { notes.push('SKIP surface ' + s.name + ' for ' + theme.id + ' (control not found)'); continue; }
    await sleep(500);
    captureFrame(FRAMES + '/' + theme.id + '-' + s.name + '.png');
  }
}
ws.close();
finish();
process.exit(0);
```

- [ ] **Step 5: 跑 pre 取帧**

Run: `node F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\capture-frames.mjs pre`
Expected: 两种合法结果之一——(a) CDP 通：`FRAMES_DONE mode=pre count=<n>`，`pre\` 下 `current-main.png` + 各主题×界面帧；(b) CDP 不通：`count=1`（仅 `current-main.png`），`pre-frames.txt` 记 `BLOCKED: CDP 9222 not reachable...`。不在 Default 桌面或无主窗口 → 脚本 throw，如实记阻塞，不虚报取帧完成。

- [ ] **Step 6: 核帧清单（scratch 留证，不提交）**

Run: `Get-ChildItem 'F:\soft\00selfmade\filemanager\.superpowers\sdd\ui-tokens-frames\pre' | Select-Object Name,Length`
Expected: 与 `pre-frames.txt` 一致；清单已落 scratch 供 Task 8/19 比对引用。

---

## Task 1: 提取迁移前值夹具（B1）

**Files:**
- Create: `.superpowers\sdd\afm-tokens\extract-fixture.mjs`
- Create: `src/modules/themes/__tests__/fixtures/afm-theme-values-4.0.6.json`
- Create: `.superpowers\sdd\afm-tokens\migration-manifest.json`
- Read: `src/styles/vars.css`、`src/modules/themes/afm-themes.ts`

**Interfaces:**
- Consumes: vars.css `:root`/`.dark` 声明、AFM_THEMES（esbuild bundle 后 import）。
- Produces: 夹具 `{root:{name→规范化值}, dark:{…}, themes:{id:variables}}`；manifest `{root:[migrated names], dark:[migrated names]}`。
- 迁移分类规则（与 Task 5 共用，不硬编码名单）：`isMigrated(name,value) = BARE_HSL_WITH_ALPHA.test(value) || NON_COLOR_MIGRATED.has(name)`，其中 `NON_COLOR_MIGRATED = {--font-mono,--font-display,--radius,--radius-full,--shadow-md,--shadow-lg,--backdrop-filter-blur}`。

- [ ] **Step 1: 写提取脚本（纯 ASCII）**

Create `extract-fixture.mjs`:
```js
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import path from 'node:path';
import esbuild from 'file:///F:/soft/00selfmade/filemanager/sigma-file-manager/node_modules/esbuild/lib/main.js';

const REPO = 'F:/soft/00selfmade/filemanager/sigma-file-manager';
const SCRATCH = 'F:/soft/00selfmade/filemanager/.superpowers/sdd/afm-tokens';
const BARE_HSL = /^\d+(?:\.\d+)?\s+\d+(?:\.\d+)?%\s+\d+(?:\.\d+)?%(?:\s*\/\s*\d+(?:\.\d+)?%)?$/;
const NON_COLOR = new Set(['--font-mono','--font-display','--radius','--radius-full','--shadow-md','--shadow-lg','--backdrop-filter-blur']);
const isMigrated = (n, v) => BARE_HSL.test(v) || NON_COLOR.has(n);

function blockBody(css, sel) {
  const re = new RegExp('(^|\\n)' + sel.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '\\s*\\{');
  const m = re.exec(css);
  if (!m) throw new Error('block not found: ' + sel);
  const start = m.index + m[0].length;
  const end = css.indexOf('}', start);
  if (end < 0) throw new Error('unterminated block: ' + sel);
  return css.slice(start, end);
}
function parseDecls(body) {
  const clean = body.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = {};
  const re = /(--[a-zA-Z0-9-]+)\s*:\s*([^;]+);/g;
  let m;
  while ((m = re.exec(clean))) out[m[1]] = m[2].replace(/\s+/g, ' ').trim();
  return out;
}

const cssRaw = readFileSync(REPO + '/src/styles/vars.css', 'utf8');
// Strip CSS comments first: the comment at vars.css:76 literally contains
// `html { font-size }`, and blockBody's first-`}` scan would otherwise
// truncate the :root block there (silently yielding root=3).
const css = cssRaw.replace(/\/\*[\s\S]*?\*\//g, '');
const rootAll = parseDecls(blockBody(css, ':root'));
// blockBody locates the selector by literal string match, so pass '.dark';
// '\\.dark' searches for a backslash-prefixed string and always misses
// ("block not found: \.dark").
const darkAll = parseDecls(blockBody(css, '.dark'));
const root = {}, dark = {};
for (const [n, v] of Object.entries(rootAll)) if (isMigrated(n, v)) root[n] = v;
for (const [n, v] of Object.entries(darkAll)) if (isMigrated(n, v)) dark[n] = v;

const res = await esbuild.build({ entryPoints: [REPO + '/src/modules/themes/afm-themes.ts'], bundle: true, format: 'esm', write: false, platform: 'node' });
const bundlePath = SCRATCH + '/afm-themes.bundle.mjs';
writeFileSync(bundlePath, res.outputFiles[0].text);
const mod = await import('file:///' + bundlePath);
const themes = {};
for (const t of mod.AFM_THEMES) themes[t.id] = t.variables;

const fixture = { root, dark, themes };
const fixDir = REPO + '/src/modules/themes/__tests__/fixtures';
mkdirSync(fixDir, { recursive: true });
writeFileSync(fixDir + '/afm-theme-values-4.0.6.json', JSON.stringify(fixture, null, 2) + '\n');
writeFileSync(SCRATCH + '/migration-manifest.json', JSON.stringify({ root: Object.keys(root), dark: Object.keys(dark) }, null, 2) + '\n');
console.log('FIXTURE_OK root=' + Object.keys(root).length + ' dark=' + Object.keys(dark).length + ' themes=' + Object.keys(themes).map(k => k + ':' + Object.keys(themes[k]).length).join(','));
```

- [ ] **Step 2: 跑提取脚本**

Run: `node F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\extract-fixture.mjs`
Expected: 打印 `FIXTURE_OK root=80 dark=53 themes=afm-warm-light:84,…`（四套主题各 84；2026-12-04 Task 1 实测核定，原估「约 90」偏高）。root/dark 计数若与预期偏差大，读 vars.css 核对分类规则，不静默继续。

- [ ] **Step 3: 盘上回读夹具结构**

Run:
```powershell
$f = Get-Content 'F:\soft\00selfmade\filemanager\sigma-file-manager\src\modules\themes\__tests__\fixtures\afm-theme-values-4.0.6.json' -Raw | ConvertFrom-Json
'ROOT_COUNT=' + @($f.root.PSObject.Properties).Count
'DARK_COUNT=' + @($f.dark.PSObject.Properties).Count
'THEME_IDS=' + ($f.themes.PSObject.Properties.Name -join ',')
```
Expected: ROOT_COUNT≈80、DARK_COUNT=53、THEME_IDS=afm-warm-light,afm-warm-dark,afm-vivid-light,afm-cool-light。

- [ ] **Step 4: commit 夹具（逐路径）**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add src/modules/themes/__tests__/fixtures/afm-theme-values-4.0.6.json
git -C $repo commit -m "test(themes): snapshot 4.0.6 token values as zero-diff fixture"
```
Expected: 提交成功；`git -C $repo status --porcelain -uall -- src/modules/themes/__tests__/fixtures` 为空。

---

## Task 2: 相等测试（RED）

**Files:**
- Create: `src/modules/themes/__tests__/afm-token-fixture.test.ts`
- Test: 自身

**Interfaces:**
- Consumes: 夹具 JSON、`src/styles/tokens.css`、`src/modules/themes/afm-themes.generated.ts`（Task 4 才生成）。
- Produces: vitest 测试，逐项深相等；B2 放行 vivid 3 新 key（Task 10 调整）。

- [ ] **Step 1: 写相等测试**

Create `afm-token-fixture.test.ts`:
```ts
import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import path from 'node:path';

const ROOT = process.cwd();

function readRepo(...seg: string[]): string {
  return readFileSync(path.join(ROOT, ...seg), 'utf8');
}

const fixture = JSON.parse(readRepo('src', 'modules', 'themes', '__tests__', 'fixtures', 'afm-theme-values-4.0.6.json')) as {
  root: Record<string, string>;
  dark: Record<string, string>;
  themes: Record<string, Record<string, string>>;
};

function cssBlock(css: string, sel: string): Record<string, string> {
  const re = new RegExp('(^|\\n)' + sel.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '\\s*\\{([\\s\\S]*?)\\n\\}');
  const m = re.exec(css);
  if (!m) throw new Error('css block not found: ' + sel);
  const out: Record<string, string> = {};
  const dre = /(--[a-z0-9-]+):\s*([^;]+);/g;
  let d;
  while ((d = dre.exec(m[2]))) out[d[1]] = d[2].replace(/\s+/g, ' ').trim();
  return out;
}

function tsRecord(ts: string, constName: string): Record<string, string> {
  const re = new RegExp('export const ' + constName + '[^=]*=\\s*\\{([\\s\\S]*?)\\n\\};');
  const m = re.exec(ts);
  if (!m) throw new Error('ts record not found: ' + constName);
  const out: Record<string, string> = {};
  const ere = /'(--[a-z0-9-]+)':\s*'([^']*)'/g;
  let e;
  while ((e = ere.exec(m[1]))) out[e[1]] = e[2];
  return out;
}

const TS_CONST: Record<string, string> = {
  'afm-warm-light': 'AFM_WARM_LIGHT_VARIABLES',
  'afm-warm-dark': 'AFM_WARM_DARK_VARIABLES',
  'afm-vivid-light': 'AFM_VIVID_LIGHT_VARIABLES',
  'afm-cool-light': 'AFM_COOL_LIGHT_VARIABLES',
};

describe('token fixture equality (zero visual diff)', () => {
  it('tokens.css :root equals fixture.root', () => {
    const css = readRepo('src', 'styles', 'tokens.css');
    expect(cssBlock(css, ':root')).toEqual(fixture.root);
  });
  it('tokens.css .dark equals fixture.dark', () => {
    const css = readRepo('src', 'styles', 'tokens.css');
    expect(cssBlock(css, '.dark')).toEqual(fixture.dark);
  });

  for (const [id, constName] of Object.entries(TS_CONST)) {
    it(`generated ${id} equals fixture.themes.${id}`, () => {
      const ts = readRepo('src', 'modules', 'themes', 'afm-themes.generated.ts');
      expect(tsRecord(ts, constName)).toEqual(fixture.themes[id]);
    });
  }
});
```

- [ ] **Step 2: 跑测试确认 RED**

Run: `npm run test:unit:run -- src/modules/themes/__tests__/afm-token-fixture.test.ts`
Expected: FAIL —— tokens.css / afm-themes.generated.ts 尚不存在，readFileSync 抛 ENOENT。这是预期 RED（生成物未产出）。

- [ ] **Step 3: commit 测试（RED 入库）**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add src/modules/themes/__tests__/afm-token-fixture.test.ts
git -C $repo commit -m "test(themes): add generated-token vs fixture equality test (red)"
```
Expected: 提交成功。

---

## Task 3: 契约 JSON + DTCG 源（机械转换）

**Files:**
- Create: `.superpowers\sdd\afm-tokens\convert-dtcg.mjs`
- Create: `docs/brand/token-contract.json`
- Create: `docs/brand/tokens/core.json`
- Create: `docs/brand/tokens/themes/{base-light,base-dark,afm-warm-light,afm-warm-dark,afm-vivid-light,afm-cool-light}.json`

**Interfaces:**
- Consumes: Task 1 夹具。
- Produces: DTCG 源（B1 全字面值，无别名）；契约 `{requiredColorTokens[47], alphaAllowedAfm, alphaAllowedBaseDark, alphaAllowedBaseLight, baseDarkInheritExempt[], contrastPairs[9], minTextContrast:4.5, minIconContrast:3, lockedSizes{}}`。
- 类型推断：bare HSL→color（components[h,s,l]，alpha 可选）；--font-mono/--font-display→fontFamily；单值+单位→dimension；其余→cssRaw。core 值从夹具机械派生（brand=root['--brand']、radius=root['--radius']、serif=themes['afm-warm-light']['--font-display']、sans=themes['afm-vivid-light']['--font-display']）。

- [ ] **Step 1: 写转换脚本（纯 ASCII）**

Create `convert-dtcg.mjs`:
```js
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
const REPO = 'F:/soft/00selfmade/filemanager/sigma-file-manager';
const fixture = JSON.parse(readFileSync(REPO + '/src/modules/themes/__tests__/fixtures/afm-theme-values-4.0.6.json', 'utf8'));

function parseColor(v) {
  const m = /^(\d+(?:\.\d+)?)\s+(\d+(?:\.\d+)?)%\s+(\d+(?:\.\d+)?)%(?:\s*\/\s*(\d+(?:\.\d+)?)%)?$/.exec(v);
  if (!m) return null;
  const value = { colorSpace: 'hsl', components: [Number(m[1]), Number(m[2]), Number(m[3])] };
  if (m[4] !== undefined) value.alpha = Number(m[4]) / 100;
  return { $type: 'color', $value: value };
}
function parseDim(v) {
  const m = /^(-?\d+(?:\.\d+)?)(px|rem|em|%)$/.exec(v);
  return m ? { $type: 'dimension', $value: { value: Number(m[1]), unit: m[2] } } : null;
}
function toToken(name, value) {
  const c = parseColor(value); if (c) return c;
  if (name === '--font-mono' || name === '--font-display') return { $type: 'fontFamily', $value: value };
  const d = parseDim(value); if (d) return d;
  return { $type: 'cssRaw', $value: value };
}
function group(map) {
  const g = {};
  for (const [n, v] of Object.entries(map)) g[n.replace(/^--/, '')] = toToken(n, v);
  return g;
}
function writeJson(p, obj) { mkdirSync(p.slice(0, p.lastIndexOf('/')), { recursive: true }); writeFileSync(p, JSON.stringify(obj, null, 2) + '\n'); }

const T = REPO + '/docs/brand/tokens';
writeJson(T + '/themes/base-light.json', { themes: { 'base-light': group(fixture.root) } });
writeJson(T + '/themes/base-dark.json', { themes: { 'base-dark': group(fixture.dark) } });
for (const [id, vars] of Object.entries(fixture.themes)) writeJson(T + '/themes/' + id + '.json', { themes: { [id]: group(vars) } });

const core = { core: {
  brand: parseColor(fixture.root['--brand']),
  radius: parseDim(fixture.root['--radius']),
  serif: { $type: 'fontFamily', $value: fixture.themes['afm-warm-light']['--font-display'] },
  sans: { $type: 'fontFamily', $value: fixture.themes['afm-vivid-light']['--font-display'] }
}};
writeJson(T + '/core.json', core);

const requiredColorTokens = [
  '--background','--background-2','--background-3','--window-toolbar','--icon','--foreground','--muted','--muted-foreground',
  '--popover','--popover-foreground','--card','--card-foreground','--border','--input','--primary','--primary-foreground',
  '--secondary','--secondary-foreground','--destructive','--destructive-foreground','--ring','--success','--dangerous','--warning',
  '--brand','--brand-foreground','--accent','--accent-foreground','--accent-ink','--accent-muted','--nav-rail-background',
  '--nav-rail-foreground','--nav-rail-muted-foreground','--brand-ink','--surface-sidebar','--surface-panel','--surface-stripe',
  '--state-hover','--state-selected','--state-active','--border-subtle','--tab-surface-active','--tab-indicator',
  '--scrollbar-track','--scrollbar-thumb','--scrollbar-thumb-hover','--toolbar-action-foreground'
];
const rootColorNames = Object.keys(fixture.root).filter(n => parseColor(fixture.root[n]));
const darkNames = new Set(Object.keys(fixture.dark));
const baseDarkInheritExempt = rootColorNames.filter(n => !darkNames.has(n)).sort();
const contrastPairs = [
  ['--foreground','--background'],['--muted-foreground','--background'],['--muted-foreground','--background-2'],
  ['--primary-foreground','--primary'],['--accent-foreground','--accent'],['--brand-foreground','--brand'],
  ['--accent-ink','--background-2'],['--nav-rail-foreground','--nav-rail-background'],['--nav-rail-muted-foreground','--nav-rail-background']
];
const lockedSizes = {
  '--nav-sidebar-width':'42px','--quick-access-panel-width':'300px','--window-toolbar-height':'48px',
  '--action-toolbar-height':'42px','--workspace-toolbar-height':'48px','--navigator-list-view-entry-height':'42px',
  '--navigator-grid-view-dir-entry-height':'52px','--navigator-grid-view-entry-height':'120px',
  '--navigator-grid-view-file-entry-height':'86px','--control-button-width':'46px',
  '--tab-min-width':'100px','--tab-max-width':'280px'
};
const contract = {
  requiredColorTokens,
  alphaAllowedAfm: ['--popover','--input'],
  alphaAllowedBaseDark: ['--popover','--input','--card'],
  alphaAllowedBaseLight: [],
  baseDarkInheritExempt,
  contrastPairs,
  minTextContrast: 4.5,
  minIconContrast: 3,
  lockedSizes
};
writeJson(REPO + '/docs/brand/token-contract.json', contract);
console.log('CONVERT_OK required=' + requiredColorTokens.length + ' exempt=' + baseDarkInheritExempt.length);
console.log('EXEMPT=' + JSON.stringify(baseDarkInheritExempt));
```

- [ ] **Step 2: 跑转换脚本**

Run: `node F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\convert-dtcg.mjs`
Expected: `CONVERT_OK required=47 exempt=≈20`；打印 EXEMPT 名单。

- [ ] **Step 3: 核对豁免名单与 spec §4.1 一致**

Run: 读 Step 2 打印的 EXEMPT，与 spec §4.1 门禁 3 的 20 个豁免名比对。
Expected: 计算出的豁免 = rootColors − darkKeys，应恰为 spec 列出的 20 个（--drive-progress-color-green/red、--icon-stroke、--moss、--moss-soft、--terra、--terra-soft、--tab-idle-bg、--tab-idle-border、--list-header-bg/border/foreground、--family-split/tree/info/more/extension/search/create/filter）。若计数/名单不符（例如 --light/--dark 未被 .dark 覆盖而多出来），读 vars.css `.dark` 块核实，把差异如实记进 scratch `exempt-reconcile.txt` 并在收口订正 spec 文档；契约以计算值为准（门禁 3 用冻结的契约豁免，对将来删除 .dark 覆盖有鉴别力）。

- [ ] **Step 4: 盘上回读 DTCG 源与契约**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
Get-ChildItem "$repo\docs\brand\tokens\themes" | Select-Object Name,Length
'CONTRACT_REQUIRED=' + ((Get-Content "$repo\docs\brand\token-contract.json" -Raw | ConvertFrom-Json).requiredColorTokens.Count)
```
Expected: 6 个主题 JSON 存在；CONTRACT_REQUIRED=47。

- [ ] **Step 5: commit DTCG 源 + 契约（逐路径）**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add docs/brand/token-contract.json docs/brand/tokens/core.json docs/brand/tokens/themes/base-light.json docs/brand/tokens/themes/base-dark.json docs/brand/tokens/themes/afm-warm-light.json docs/brand/tokens/themes/afm-warm-dark.json docs/brand/tokens/themes/afm-vivid-light.json docs/brand/tokens/themes/afm-cool-light.json
git -C $repo commit -m "feat(brand): add DTCG token source and shared token contract"
```
Expected: 提交成功；status 对这些路径为空。

---

## Task 4: build-tokens.mjs + 生成物（GREEN）

**Files:**
- Create: `scripts/build-tokens.mjs`
- Create: `src/styles/tokens.css`（生成）
- Create: `src/modules/themes/afm-themes.generated.ts`（生成）
- Modify: `package.json`（devDep style-dictionary + script tokens）
- Test: `src/modules/themes/__tests__/afm-token-fixture.test.ts`（Task 2）

**Interfaces:**
- Consumes: `docs/brand/tokens/core.json` + `themes/*.json`。
- Produces: `tokens.css`（:root←themes.base-light、.dark←themes.base-dark）、`afm-themes.generated.ts`（四常量 `AFM_*_VARIABLES: Record<\`--${string}\`, string>`）。
- 探针实证（probe3，2026-12-03）：`sd.exportPlatform('css')` 返回 token 树（keys=core/themes），叶子含 `$type`/`$value`（别名已解析）/`path`/`name`；序列化按 $type：color→`${h} ${s}% ${l}%`（alpha→` / ${Number((alpha*100).toFixed(4))}%`，防 0.8*100 浮点坑）、dimension→`${value}${unit}`、fontFamily/cssRaw→原样字符串。core 不直接发射（只作别名靶）。支持 `--out-dir` 供门禁 1 临时重生成。

- [ ] **Step 1: 装 style-dictionary devDep + 加 tokens script**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
npm install --prefix $repo --save-dev 'style-dictionary@^5.8.0'
npm pkg set scripts.tokens="node ./scripts/build-tokens.mjs" --prefix $repo
```
Expected: package.json devDependencies 出现 style-dictionary；scripts.tokens 存在。npm pkg set 若不支持 --prefix，改 `Push-Location $repo; npm pkg set scripts.tokens="node ./scripts/build-tokens.mjs"; Pop-Location`。

- [ ] **Step 2: 写 build-tokens.mjs**

Create `scripts/build-tokens.mjs`:
```js
import StyleDictionary from 'style-dictionary';
import { writeFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const ROOT = path.resolve(fileURLToPath(new URL('..', import.meta.url)));
const args = process.argv.slice(2);
const oi = args.indexOf('--out-dir');
const OUT = oi >= 0 ? path.resolve(args[oi + 1]) : ROOT;

const sd = new StyleDictionary({
  source: [ROOT + '/docs/brand/tokens/core.json', ROOT + '/docs/brand/tokens/themes/*.json'],
  platforms: { css: {} },
});
const tree = await sd.exportPlatform('css');

function collect(node, acc) {
  if (node && typeof node === 'object') {
    if (node.$value !== undefined && Array.isArray(node.path)) {
      acc.push(node);
      return;
    }
    for (const k of Object.keys(node)) {
      collect(node[k], acc);
    }
  }
}
function leaves(groupPath) {
  let n = tree;
  for (const seg of groupPath) {
    n = n[seg];
    if (!n) throw new Error('group missing: ' + groupPath.join('.'));
  }
  const acc = [];
  collect(n, acc);
  return acc;
}
const pct = a => Number((a * 100).toFixed(4));
function serialize(t) {
  const v = t.$value;
  if (t.$type === 'color') {
    const [h, s, l] = v.components;
    let out = `${h} ${s}% ${l}%`;
    if (v.alpha !== undefined) out += ` / ${pct(v.alpha)}%`;
    return out;
  }
  if (t.$type === 'dimension') return `${v.value}${v.unit}`;
  return String(v);
}
function cssBlock(selector, groupPath) {
  const lines = leaves(groupPath).map(t => `  --${t.name}: ${serialize(t)};`);
  return `${selector} {\n${lines.join('\n')}\n}\n`;
}

const cssHeader = '/* Generated from docs/brand/tokens by scripts/build-tokens.mjs. DO NOT EDIT. */\n';
const tokensCss = cssHeader + cssBlock(':root', ['themes', 'base-light']) + '\n' + cssBlock('.dark', ['themes', 'base-dark']);
mkdirSync(OUT + '/src/styles', { recursive: true });
writeFileSync(OUT + '/src/styles/tokens.css', tokensCss);

const TS_MAP = {
  'afm-warm-light': 'AFM_WARM_LIGHT_VARIABLES',
  'afm-warm-dark': 'AFM_WARM_DARK_VARIABLES',
  'afm-vivid-light': 'AFM_VIVID_LIGHT_VARIABLES',
  'afm-cool-light': 'AFM_COOL_LIGHT_VARIABLES',
};
const licenseHeader = '// SPDX-License-Identifier: GPL-3.0-or-later\n'
  + '// License: GNU GPLv3 or later. See the license file in the project root for more information.\n'
  + '// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.\n'
  + '\n';
const tsHeader = licenseHeader + '// Generated from docs/brand/tokens by scripts/build-tokens.mjs. DO NOT EDIT.\n';
let ts = tsHeader;
for (const [id, constName] of Object.entries(TS_MAP)) {
  const entries = leaves(['themes', id]).map(t => `  '--${t.name}': '${serialize(t)}',`);
  ts += `export const ${constName}: Record<\`--\${string}\`, string> = {\n${entries.join('\n')}\n};\n`;
  if (id !== 'afm-cool-light') ts += '\n';
}
mkdirSync(OUT + '/src/modules/themes', { recursive: true });
writeFileSync(OUT + '/src/modules/themes/afm-themes.generated.ts', ts);
console.log('TOKENS_OK root=' + leaves(['themes', 'base-light']).length + ' dark=' + leaves(['themes', 'base-dark']).length);
```

- [ ] **Step 3: 跑生成**

Run: `npm run tokens --prefix F:\soft\00selfmade\filemanager\sigma-file-manager`
Expected: `TOKENS_OK root=≈80 dark=53`；生成 src/styles/tokens.css 与 src/modules/themes/afm-themes.generated.ts。

- [ ] **Step 4: 跑相等测试确认 GREEN**

Run: `npm run test:unit:run --prefix F:\soft\00selfmade\filemanager\sigma-file-manager -- src/modules/themes/__tests__/afm-token-fixture.test.ts`
Expected: PASS（6 个 it 全绿：root/dark/四主题深相等）。若某项不等，读生成物与夹具差异（多半是浮点/空白/类型推断），修 build 脚本或转换脚本，不手改生成物。

- [ ] **Step 5: 核生成物头部注释与结构**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
Get-Content "$repo\src\styles\tokens.css" -TotalCount 3
Get-Content "$repo\src\modules\themes\afm-themes.generated.ts" -TotalCount 3
```
Expected: 两文件首行均为「Generated from docs/brand/tokens … DO NOT EDIT」注释。

- [ ] **Step 6: commit 管线 + 生成物（逐路径）**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add scripts/build-tokens.mjs src/styles/tokens.css src/modules/themes/afm-themes.generated.ts package.json package-lock.json
git -C $repo commit -m "feat(brand): add style-dictionary token build pipeline and generated outputs"
```
Expected: 提交成功；相等测试仍 GREEN。

---

## Task 5: vars.css 迁移 + afm-themes.ts 薄壳 + index.css 接线（B1）

**Files:**
- Create: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\migrate-vars.mjs`
- Create: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\thin-shell.mjs`
- Modify: `sigma-file-manager\src\styles\vars.css`（删迁移段，保留尺寸/计时/calc/hsl 整函数/派生 radius）
- Modify: `sigma-file-manager\src\styles\index.css`（首条插 `@import "./tokens.css";`）
- Modify: `sigma-file-manager\src\modules\themes\afm-themes.ts`（删字体栈 + 四私有常量，改 import 生成物，留 head 类型/ID + tail AFM_THEMES/getAfmTheme）
- Test（运行，不改）: `src\modules\themes\__tests__\afm-themes.test.ts`、`src\modules\themes\__tests__\afm-token-fixture.test.ts`

**Interfaces:**
- Consumes: scratch `migration-manifest.json`（Task 1 产物，`{root:[带--名], dark:[带--名]}`）；`src/styles/tokens.css` + `src/modules/themes/afm-themes.generated.ts`（Task 4 产物，四常量名 `AFM_WARM_LIGHT_VARIABLES`/`AFM_WARM_DARK_VARIABLES`/`AFM_VIVID_LIGHT_VARIABLES`/`AFM_COOL_LIGHT_VARIABLES`）。
- Produces: 迁移后的 vars.css（只剩保留段）；薄壳 afm-themes.ts（运行时双通道零改动，`AFM_THEMES`/`getAfmTheme`/`AfmThemeId`/`AFM_THEME_IDS`/`isAfmThemeId` 导出形态不变）；index.css 首条 import tokens.css。
- 关键事实：afm-themes.test.ts 不读 afm-themes.ts 源码，VARS_CSS 只断言保留段 `--nav-sidebar-width:42px`，radius/size 测试读内存对象 ⇒ 迁移不破坏现有测试。

- [ ] **Step 1: 写 migrate-vars.mjs（逐名删声明 + 计数断言 + 孤儿注释清理 + .dark 条件移除）**

Create `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\migrate-vars.mjs`:
```js
import { readFileSync, writeFileSync } from 'node:fs';
const REPO = 'F:/soft/00selfmade/filemanager/sigma-file-manager';
const SCRATCH = 'F:/soft/00selfmade/filemanager/.superpowers/sdd/afm-tokens';
const manifest = JSON.parse(readFileSync(SCRATCH + '/migration-manifest.json', 'utf8'));
const varsPath = REPO + '/src/styles/vars.css';
let css = readFileSync(varsPath, 'utf8');
const esc = s => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const names = [...new Set([...manifest.root, ...manifest.dark])];
let total = 0;
for (const name of names) {
  const re = new RegExp('(^|\\n)[ \\t]*' + esc(name) + '\\s*:[^;]*;', 'g');
  const count = (css.match(re) || []).length;
  const want = (manifest.root.includes(name) ? 1 : 0) + (manifest.dark.includes(name) ? 1 : 0);
  if (count !== want) { console.error('COUNT_MISMATCH ' + name + ' got=' + count + ' want=' + want); process.exit(1); }
  css = css.replace(re, '$1');
  total += count;
}
if (total !== manifest.root.length + manifest.dark.length) { console.error('TOTAL_MISMATCH got=' + total); process.exit(1); }
for (const name of names) {
  if (new RegExp('(^|\\n)[ \\t]*' + esc(name) + '\\s*:').test(css)) { console.error('RESIDUE ' + name); process.exit(1); }
}
const darkRe = /(^|\n)\.dark\s*\{([\s\S]*?)\n\}/;
const dm = css.match(darkRe);
if (dm) {
  const body = dm[2].replace(/\/\*[\s\S]*?\*\//g, '');
  if (!/[a-zA-Z-]+\s*:/.test(body)) css = css.replace(darkRe, '$1');
}
const lines = css.split('\n');
const keep = lines.map(() => true);
const isComment = l => /^\s*\/\*.*\*\/\s*$/.test(l);
const isBlank = l => /^\s*$/.test(l);
for (let i = lines.length - 1; i >= 0; i--) {
  if (!isComment(lines[i])) continue;
  let j = i + 1;
  while (j < lines.length && (isBlank(lines[j]) || !keep[j])) j++;
  const next = j < lines.length ? lines[j].trim() : '';
  if (j >= lines.length || next === '}' || next === '') keep[i] = false;
}
css = lines.filter((_, i) => keep[i]).join('\n').replace(/\n{3,}/g, '\n\n');
css = css.replace(/(\n[ \t]*--[a-z0-9-]+:[^;]*;)\n\n(?=[ \t]*--[a-z0-9-]+:)/g, '$1\n');
writeFileSync(varsPath, css, 'utf8');
console.log('VARS_MIGRATED removed=' + total + ' bytes=' + css.length);
```

- [ ] **Step 2: 跑迁移**

Run: `node F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\migrate-vars.mjs`
Expected: `VARS_MIGRATED removed=<n> bytes=<m>`；vars.css 只剩保留段（尺寸 12 项、hover 计时、drop-target calc+hsl 整函数、drive-progress bg/glow hsl() 整函数、派生 radius 阶梯、--font-size-offset、--tab-min/max-width、color-scheme）。计数/残留断言全过。脚本两处必要修正：① 名字表取唯一集合 `new Set([...root, ...dark])` —— migration-manifest 的 53 个 dark 名字全部也在 root 里，原写法第二遍必然 COUNT_MISMATCH（实测 `COUNT_MISMATCH --light got=0 want=2`），去重后每个名字核对一次「root 命中 + dark 命中」条数，断言强度不变；② 写盘前删掉相邻自定义属性之间的空行 —— 删声明后留下的空行会让 stylelint `custom-property-empty-line-before` 变红，属纯空白修复。

- [ ] **Step 3: 写 thin-shell.mjs（head 保留 + import 四常量 + tail 保留，守卫字体栈）**

Create `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\thin-shell.mjs`:
```js
import { readFileSync, writeFileSync } from 'node:fs';
const REPO = 'F:/soft/00selfmade/filemanager/sigma-file-manager';
const p = REPO + '/src/modules/themes/afm-themes.ts';
const src = readFileSync(p, 'utf8');
const hi = src.indexOf('const SERIF_FONT_STACK');
const ti = src.indexOf('export const AFM_THEMES');
if (hi < 0 || ti < 0 || ti <= hi) { console.error('ANCHOR_MISSING hi=' + hi + ' ti=' + ti); process.exit(1); }
let head = src.slice(0, hi);
const tail = src.slice(ti);
if (/SERIF_FONT_STACK|SANS_FONT_STACK/.test(tail)) { console.error('TAIL_USES_STACK'); process.exit(1); }
const orphanRe = /\n\/\*\*[\s\S]*?\*\/\s*$/;
if (!orphanRe.test(head)) { console.error('ORPHAN_JSDOC_NOT_FOUND'); process.exit(1); }
head = head.replace(orphanRe, '\n');
const importLine = "import { AFM_WARM_LIGHT_VARIABLES, AFM_WARM_DARK_VARIABLES, AFM_VIVID_LIGHT_VARIABLES, AFM_COOL_LIGHT_VARIABLES } from './afm-themes.generated';";
const lead = head.match(/^(?:\/\/[^\n]*\n)+/);
if (!lead) { console.error('NO_LEAD_COMMENT'); process.exit(1); }
if (!lead[0].includes('SPDX-License-Identifier')) { console.error('LEAD_NOT_LICENSE_HEADER'); process.exit(1); }
const at = lead[0].length;
head = head.slice(0, at) + '\n' + importLine + '\n' + head.slice(at);
const out = head.replace(/\s+$/, '') + '\n\n' + tail;
writeFileSync(p, out, 'utf8');
console.log('THIN_SHELL_OK bytes=' + out.length);
```

- [ ] **Step 4: 跑薄壳**

Run: `node F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\thin-shell.mjs`
Expected: `THIN_SHELL_OK bytes=<n>`；afm-themes.ts 只剩 head（AfmThemeId/AfmThemeDefinition/AFM_THEME_IDS/isAfmThemeId）+ import 四常量 + tail（AFM_THEMES/getAfmTheme）。字体栈与四私有常量已删（全 src 无外部消费方，已核实）。两处必要修正：① import 必须插在文件开头的许可头注释块**之后**（用正则匹配文件开头连续的 `//` 注释行，取其结束位置 `at`，再在该位置后插入一个空行与 import 行；并断言 lead 块里含 `SPDX-License-Identifier`，否则 `LEAD_NOT_LICENSE_HEADER` 退出），不能顶到第 1 行 —— 否则 `scripts/sync-license.js` 的首行判重看不到 SPDX，会再插一份许可头，形成两份 SPDX；② 删掉描述已删 `SERIF_FONT_STACK` 的那段孤儿 JSDoc（它会挂到后面的 `AFM_THEMES` 上，给导出常量带上错误文档）。本 fence 的输出与已提交的 `src/modules/themes/afm-themes.ts` 逐字节一致（许可头 3 行 + 空行 + import 行 + 空行 + 其余）。

- [ ] **Step 5: index.css 首条插 tokens.css**

用 edit 工具改 `sigma-file-manager\src\styles\index.css`：
old_string: `@import "./vars.css";`
new_string:
```css
@import "./tokens.css";
@import "./vars.css";
```
Expected: 唯一锚命中；tokens.css 成为首条 import，末条 import 仍 afm-themes.css（afm-themes.test.ts INDEX_CSS 断言不破坏）。

- [ ] **Step 6: 类型 + 主题/夹具测试 + lint 全绿**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
npm --prefix $repo run ts
npm --prefix $repo run test:unit:run -- src/modules/themes/__tests__/afm-themes.test.ts src/modules/themes/__tests__/afm-token-fixture.test.ts
npm --prefix $repo run lint:check
```
Expected: 三道全 GREEN。夹具测试读 tokens.css/generated.ts（Task 4 产物，未变）；afm-themes.test.ts 读内存 AFM_THEMES（值不变）+ vars.css 保留段。

- [ ] **Step 7: 提交（逐路径）**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add src/styles/vars.css src/styles/index.css src/modules/themes/afm-themes.ts
git -C $repo commit -m "refactor(themes): migrate base vars and theme constants to generated token source"
```
Expected: 提交成功；运行时双通道（registry.ts/use-theme.ts）零改动。

---

## Task 6: verify-tokens.mjs 五门禁 + 接入 check 链（B1）

**Files:**
- Create: `sigma-file-manager\scripts\verify-tokens.mjs`
- Modify: `sigma-file-manager\package.json`（scripts.verify:tokens + check 链尾追加）
- Test（运行）: `scripts\verify-tokens.mjs` 自身正/负探针

**Interfaces:**
- Consumes: `docs/brand/token-contract.json`（Task 3 产物：requiredColorTokens[47]、alphaAllowedAfm=['--popover','--input']、alphaAllowedBaseDark=['--popover','--input','--card']、alphaAllowedBaseLight=[]（base-light 例外：--brand-ink 为 AFM 专属 token，迁移前 vars.css 基础主题无此 token，gate2 对 base-light 排除该项）、baseDarkInheritExempt、contrastPairs[9]、minTextContrast:4.5、minIconContrast:3、lockedSizes{12}）；tokens.css、afm-themes.generated.ts、vars.css、DTCG base-light/base-dark。
- Produces: `npm run verify:tokens`（exit 0 = `TOKENS_VERIFY_OK root= dark= exempt=`；exit 1 = `TOKENS_VERIFY_FAIL: <gate>`）；check 链尾新增 verify:tokens。

- [ ] **Step 1: 写 verify-tokens.mjs（五门禁，自带 WCAG 副本）**

Create `sigma-file-manager\scripts\verify-tokens.mjs`:
```js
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
  for (const rel of ['src/styles/tokens.css', 'src/modules/themes/afm-themes.generated.ts']) {
    if (!readFileSync(path.join(tmp, rel)).equals(readFileSync(path.join(ROOT, rel)))) fail('gate1 regen mismatch ' + rel);
  }
}
finally {
  rmSync(tmp, { recursive: true, force: true });
}
// gate 2: per-segment bare HSL + alpha whitelist + required colors
const BARE = /^\d+(\.\d+)? \d+(\.\d+)?% \d+(\.\d+)?%$/;
// The contract pins the required color names, but every segment emits more colors
// (base-light 73, base-dark 53, each AFM theme 79). The DTCG source is the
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
const TS_MAP = { 'afm-warm-light': 'AFM_WARM_LIGHT_VARIABLES', 'afm-warm-dark': 'AFM_WARM_DARK_VARIABLES', 'afm-vivid-light': 'AFM_VIVID_LIGHT_VARIABLES', 'afm-cool-light': 'AFM_COOL_LIGHT_VARIABLES' };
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
console.log('TOKENS_VERIFY_OK root=' + Object.keys(rootSeg).length + ' dark=' + Object.keys(darkSeg).length + ' exempt=' + exempt.length);
```

- [ ] **Step 2: 正探针**

Run: `node F:\soft\00selfmade\filemanager\sigma-file-manager\scripts\verify-tokens.mjs`
Expected: `TOKENS_VERIFY_OK root=<n> dark=<m> exempt=<k>`，exit 0。exempt 应等于 spec §4.1 预期 20 项；若不符，读 vars.css `.dark` 核实、记 scratch `exempt-reconcile.txt`、收口（Task 19）订正 spec，契约以计算值为准。gate2 的受检集合 = 各段 DTCG 源中 `$type==='color'` 的全部 token（base-light 73 / base-dark 53 / 每套 AFM 79），契约 47 项只负责「必填存在」断言；因此契约外的颜色 token（`--row-dir-bg` / `--family-*` / `--moss` / `--terra` / `--icon-stroke` 等）带上 alpha 也会判红。

- [ ] **Step 3: 负探针（改坏 → FAIL → 还原 → OK）**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
Add-Content -Path "$repo\src\styles\tokens.css" -Value ' ' -NoNewline
node "$repo\scripts\verify-tokens.mjs"
"NEG_EXIT=$LASTEXITCODE"
git -C $repo checkout -- src/styles/tokens.css
node "$repo\scripts\verify-tokens.mjs"
"POS_EXIT=$LASTEXITCODE"
```
Expected: `NEG_EXIT=1`（gate1 regen mismatch）；`POS_EXIT=0`（TOKENS_VERIFY_OK）。判据有鉴别力：坏样本判红、好样本判绿。

- [ ] **Step 4: 接线 verify:tokens + check 链**

Run:
```powershell
Push-Location 'F:\soft\00selfmade\filemanager\sigma-file-manager'
npm pkg set scripts.verify:tokens="node ./scripts/verify-tokens.mjs"
npm pkg set scripts.check="run-s ts lint:check test:unit:run verify-changelog verify:readme verify:changelog-language verify:commit-subject-language verify:sandbox verify:tokens"
Pop-Location
```
Expected: package.json scripts.verify:tokens 新增；check 链尾追加 verify:tokens（其余顺序不变）。

- [ ] **Step 5: 跑 verify:tokens 经 npm**

Run: `npm --prefix F:\soft\00selfmade\filemanager\sigma-file-manager run verify:tokens`
Expected: `TOKENS_VERIFY_OK ...`，exit 0。

- [ ] **Step 6: 提交（逐路径）**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add scripts/verify-tokens.mjs package.json
git -C $repo commit -m "feat(brand): add token verification gates to check pipeline"
```
Expected: 提交成功；check 链含 verify:tokens。

---

## Task 7: docs/brand/DESIGN.md UI 设计合同（B1）

**Files:**
- Create: `sigma-file-manager\docs\brand\DESIGN.md`

**Interfaces:**
- Consumes: spec §4.3 清单、token-contract.json、afm-themes.ts 字体栈事实。
- Produces: 外观变更的唯一权威合同文档；新会话改外观先读它。

- [ ] **Step 1: 写 DESIGN.md（完整正文）**

Create `sigma-file-manager\docs\brand\DESIGN.md`:
```markdown
# AFM UI 设计合同（DESIGN.md）

本文件是 Alpha File Manager 外观的唯一权威合同。改任何颜色/形状/字体/阴影前，先读这里，再走文末标准流程。单一 token 源在 `docs/brand/tokens/`（DTCG 格式），经 `npm run tokens`（style-dictionary）产出 `src/styles/tokens.css` 与 `src/modules/themes/afm-themes.generated.ts`。运行时双通道（`registry.ts` / `use-theme.ts`）不在本合同改动范围。

## 1. 品牌色（R2）
- 品牌钢蓝唯一权威值：`#607A87` = HSL `200 16.9% 45.3%`，定义在 `core.json` 的 `core.brand`。
- base-light / afm-warm-light / afm-vivid-light / afm-cool-light 的 `--brand` 直接等于该值。
- base-dark / afm-warm-dark 的 `--brand` 是同族提亮变体（`200 27.2% 70.4%` / `201 20.4% 63.5%`，保深底对比度），**不等于**精确钢蓝。
- 每套主题至少一处渲染精确钢蓝（R2 硬约束）：承载 token = `--brand-steel`（六套主题统一提供，值引用 `core.brand`）；AFM 四主题落位 `.file-browser-status-bar` 的 inset 2px 左边线（形状层 `afm-themes.css`，消费 `hsl(var(--brand-steel))`）；base 两主题落位待 B4 基线判据①收口时冻结。
- 暗色主题承载精确钢蓝的承载 token 已冻结为 `--brand-steel`（I-2 裁决 2026-12-08，方案 A）：六套主题统一提供该 token，值引用 `core.brand`（不复制字面量）；各主题现有 `--brand` 值一律不动（零视觉差异主线）。

## 2. 颜色 token 格式
- 颜色值一律裸 HSL 三元组 `H S% L%`（不带 `hsl()` 包裹），消费方用 `hsl(var(--x))`。
- alpha 例外按段白名单：AFM 四主题 = `--popover`、`--input`；base-dark = `--popover`、`--input`、`--card`；base-light 无 alpha。白名单外出现 ` / ` 即门禁判红。
- 48 个必需颜色 token 见 `token-contract.json` 的 `requiredColorTokens`，每套 AFM 主题必须全含。

## 3. 锁定尺寸（FORK-MODIFICATION，不动）
以下 12 项尺寸锁定，改外观不得触碰（理由：布局回归风险高于收益，已在上游 fork 固化）：
`--nav-sidebar-width:42px`、`--quick-access-panel-width:300px`、`--window-toolbar-height:48px`、`--action-toolbar-height:42px`、`--workspace-toolbar-height:48px`、`--navigator-list-view-entry-height:42px`、`--navigator-grid-view-dir-entry-height:52px`、`--navigator-grid-view-entry-height:120px`、`--navigator-grid-view-file-entry-height:86px`、`--control-button-width:46px`、`--tab-min-width:100px`、`--tab-max-width:280px`。
不改 `html { font-size }`。门禁 5 逐项核对名与值。

## 4. 字体栈
- 衬线（warm-light/warm-dark 的 `--font-display`）：`"Iowan Old Style", "Palatino Linotype", Palatino, Georgia, "Songti SC", "Source Han Serif SC", "Noto Serif SC", "Noto Serif CJK SC", serif`。`"Noto Serif SC"` 是本机真实安装的字体，CJK 回退到微软雅黑体系。
- 无衬线（vivid-light/cool-light 的 `--font-display`）：`system-ui, -apple-system, "Segoe UI", Roboto, "Helvetica Neue", "PingFang SC", "Microsoft YaHei", sans-serif`。
- 字体栈在 core.json 的 `core.serif` / `core.sans` 定义，主题别名引用。

## 5. 双层换肤同构
- base 层：`:root`（base-light）+ `.dark`（base-dark 覆盖）。base-dark 只覆盖颜色，未覆盖的颜色继承 base-light（豁免名单 = base-light 颜色名 − base-dark 颜色名，由门禁 3 从 DTCG 计算冻结进契约）。
- AFM 层：四套主题（afm-warm-light/afm-warm-dark/afm-vivid-light/afm-cool-light）经 `html[data-afm-theme]` + 注入 CSS 变量生效。afm-warm-dark 的 baseTheme='dark'，其余 'light'。
- 深色覆盖订正语义：48 全集只约束 AFM 四主题；base-dark = base-light 颜色减计算豁免，不要求全含 48。

## 6. 对比度门槛
- 正文/小字 ≥ 4.5:1（9 对 contrastPairs）；族色/工具栏图标 ≥ 3:1（`--toolbar-action-foreground` vs `--window-toolbar` / vs `--background`）。
- AFM 四主题硬判红；base-light/base-dark 两段只报告（继承语义下不强制）。alpha 前景与背景合成后再算（背景带 alpha 先合成到白底）。WCAG 相对亮度公式见 `scripts/verify-tokens.mjs`。

## 7. 形状层两铁律
- 铁律 A：形状层（`afm-themes.css`）只改颜色/形状/字体/阴影；凹陷用 `inset` 阴影，不用 `border`（避免布局位移）。
- 铁律 B：每条选择器必带 `html[data-afm-theme]` 前缀（不污染 base 层）。
- 形状层禁 `hsl()` 字面量与裸三元组硬编码；颜色一律走 token（`var(--x)` / `hsl(var(--x))`）。vivid 循环色经 `--vivid-cycle-1/2/3` token。

## 8. 组件范式
- 对标 nuxt/ui 的 reka-ui 用法（无头组件 + 自有样式），不引 Tailwind（与现有 BEM 双轨，收益低于成本）。
- 图标按钮必须有可访问名（`aria-label`，i18n `iconButton.*`），同时满足屏幕阅读器与 UIA 自动化定位。门禁 `verify:icons` 强制。

## 9. 避坑清单
- React 生态组件不搬进 Vue 项目。
- demo 仓（如 Flutter-UI-Kit）不当生产依赖。
- 个位数星标的工具只当思路来源，不上生产。
- 新增依赖仅 devDependencies；构建期工具不进运行时 bundle。

## 10. 改外观标准流程
1. 改 DTCG 源 `docs/brand/tokens/`（core.json / themes/*.json）。
2. `npm run tokens` 重新生成 tokens.css + afm-themes.generated.ts。
3. `npm run verify:tokens` 过五门禁（regen 一致 / 裸 HSL+白名单 / 豁免一致 / 对比度 / 锁定尺寸）。
4. 视觉基线：`npm run test:visual`（Playwright surface 矩阵）+ WebDriver PrintWindow 真机基线。
5. `npm run check` 全绿后逐路径提交（英文标题）。
真实缺陷列清单请用户裁决后才改，不静默改观感；零视觉差异是迁移主线。
```

- [ ] **Step 2: 提交**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add docs/brand/DESIGN.md
git -C $repo commit -m "docs(brand): add DESIGN.md UI design contract"
```
Expected: 提交成功；DESIGN.md 落盘，外观变更标准流程可被新会话直接遵循。

---

## Task 8: B1 收口——真机帧比对确认零视觉差异，视觉回归依赖入库

**Files:**
- Create: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\compare-frames.mjs`（scratch，不入库，纯 ASCII）
- Create: `F:\soft\00selfmade\filemanager\sigma-file-manager\.superpowers\sdd\build-b1.cmd`（repo 级 wrapper，不入库，纯 ASCII）
- Modify: `package.json`、`package-lock.json`（仅 devDependencies）
- Read（不修改）: `.superpowers/sdd/build-fb4.cmd`（构建环境行模板，74 行）
- Test: 真机帧比对（scratch `compare-frames.mjs`）+ `npm run check`

**Interfaces:**
- Consumes: Task 0 scratch `capture-frames.mjs` / `capture-frame.ps1` / `surface-patterns.json` / `afm-themes.iife.js` 与 `F:/soft/00selfmade/filemanager/.superpowers/sdd/ui-tokens-frames/pre/` 帧；Tasks 1-7 已提交的 token 迁移产物。
- Produces: `ui-tokens-frames/post/` 帧；`FRAMES_OK pairs= worst=` 判定（逐对差异比 ≤0.001）；devDeps `pixelmatch@5.3.0` / `pngjs` / `@types/pixelmatch` / `@types/pngjs`（Tasks 16/17 复用）；scratch `b1-install.txt` 安装记录、`build-started.txt` 构建起始时间。

- [ ] **Step 1: 核对构建环境模板**

Read `.superpowers/sdd/build-fb4.cmd`，核对 RUST_TC / vcvars64 路径 / libcore rlib 体积阈值与 Step 4 wrapper 一致；不符时以盘上 build-fb4.cmd 为准订正 wrapper（本机 stable Rust 损坏，构建必须借 1.90.0-x86_64-pc-windows-msvc）。

- [ ] **Step 2: 安装视觉回归依赖（钉版）**

Run:
```powershell
npm --prefix F:\soft\00selfmade\filemanager\sigma-file-manager i -D pixelmatch@5.3.0 pngjs @types/pixelmatch @types/pngjs
```
Expected: 安装成功。**钉 5.3.0 的原因**：pixelmatch 6+/7+ 为 ESM-only，scratch 的 createRequire 桥载不了；5.x 是 CJS 且 API 相同（`pixelmatch(a, b, diff, w, h, { threshold })` 返回差异像素数）。

- [ ] **Step 3: 写 compare-frames.mjs**

Create `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\compare-frames.mjs`:
```js
import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
const REPO = 'F:/soft/00selfmade/filemanager/sigma-file-manager';
const require = createRequire(REPO + '/package.json');
const { PNG } = require('pngjs');
const pixelmatch = require('pixelmatch');
const FRAMES = 'F:/soft/00selfmade/filemanager/.superpowers/sdd/ui-tokens-frames';
const preDir = path.join(FRAMES, 'pre');
const postDir = path.join(FRAMES, 'post');
function fail(msg) { console.error('FRAMES_FAIL ' + msg); process.exit(1); }
if (!fs.existsSync(preDir)) fail('missing pre dir');
const preFiles = fs.readdirSync(preDir).filter(f => f.endsWith('.png')).sort();
if (preFiles.length === 0) fail('no pre frames');
let worst = 0;
let pairs = 0;
for (const name of preFiles) {
  const postPath = path.join(postDir, name);
  if (!fs.existsSync(postPath)) fail('missing post frame ' + name);
  const a = PNG.sync.read(fs.readFileSync(path.join(preDir, name)));
  const b = PNG.sync.read(fs.readFileSync(postPath));
  if (a.width !== b.width || a.height !== b.height) fail('size mismatch ' + name);
  const diff = new PNG({ width: a.width, height: a.height });
  const n = pixelmatch(a.data, b.data, diff.data, a.width, a.height, { threshold: 0.1 });
  const ratio = n / (a.width * a.height);
  console.log('PAIR ' + name + ' diff=' + ratio.toFixed(6));
  worst = Math.max(worst, ratio);
  pairs += 1;
  if (ratio > 0.001) fail('visual diff ' + name + ' ratio=' + ratio);
}
console.log('FRAMES_OK pairs=' + pairs + ' worst=' + worst.toFixed(6));
```
以 pre 目录帧清单为配对基准：pre 降级只有 current-main.png 时仍有有效 spot 对；post 多出的帧不配对（矩阵由 Task 16/17 基线兜底）。

- [ ] **Step 4: 写 build-b1.cmd（repo 级，纯 ASCII）**

Create `F:\soft\00selfmade\filemanager\sigma-file-manager\.superpowers\sdd\build-b1.cmd`:
```bat
@echo off
setlocal
set RUST_TC=1.90.0-x86_64-pc-windows-msvc
set RUST_BIN=C:\Users\Duanyi\.rustup\toolchains\%RUST_TC%\bin
call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul 2>&1
if errorlevel 1 exit /b 1
if not exist "%RUST_BIN%\cargo.exe" exit /b 2
set PATH=%RUST_BIN%;%PATH%
set RUSTUP_TOOLCHAIN=%RUST_TC%
set CORE_OK=0
for %%F in ("%RUST_BIN%\..\lib\rustlib\x86_64-pc-windows-msvc\lib\libcore-*.rlib") do if %%~zF GEQ 20000000 set CORE_OK=1
if "%CORE_OK%"=="0" exit /b 3
if "%1"=="preflight" exit /b 0
cd /d F:\soft\00selfmade\filemanager\sigma-file-manager
call npm run tauri:build > "%CD%\reports\build-b1.log" 2>&1
set RC=%ERRORLEVEL%
echo BUILD_EXIT=%RC%
exit /b %RC%
```

- [ ] **Step 5: preflight**

Run:
```powershell
& 'F:\soft\00selfmade\filemanager\sigma-file-manager\.superpowers\sdd\build-b1.cmd' preflight
"EXIT=$LASTEXITCODE"
```
Expected: EXIT=0。非 0 → 环境损坏（1=vcvars、2=cargo 缺、3=core rlib 损坏），停下诊断，不启动构建。

- [ ] **Step 6: 记录构建起始时间并后台构建**

Run（bash 工具 run_in_background=true）:
```powershell
Get-Date -Format o | Set-Content -LiteralPath 'F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\build-started.txt' -Encoding UTF8
& 'F:\soft\00selfmade\filemanager\sigma-file-manager\.superpowers\sdd\build-b1.cmd'
```
Expected: 终态 stdout 出现 `BUILD_EXIT=0`。进度一律读 `sigma-file-manager\reports\build-b1.log` 判断（wrapper 全重定向时 task_output 恒空，不要靠它等）。构建约 10-20 分钟；期间**不得改 src/**（会污染构建产物）。版本保持 4.0.6，不升版、不发布。

- [ ] **Step 7: 安装器核验**

Run:
```powershell
$ErrorActionPreference = 'Stop'
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
$scratch = 'F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens'
$exes = @(Get-ChildItem -LiteralPath (Join-Path $repo 'release') -Filter *.exe -File)
if ($exes.Count -ne 1) { throw 'INSTALLER_NOT_UNIQUE' }
$installer = $exes[0].FullName
$hash = (Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash
$bytes = (Get-Item -LiteralPath $installer).Length
"INSTALLER=$installer`nINSTALLER_SHA256=$hash`nINSTALLER_BYTES=$bytes" | Set-Content -LiteralPath (Join-Path $scratch 'b1-install.txt') -Encoding UTF8
"INSTALLER_OK bytes=$bytes"
```
Expected: INSTALLER_OK；release\ 顶层 exe 唯一（NSIS 安装器）。

- [ ] **Step 8: 静默安装 + 已装核验**

Run:
```powershell
$ErrorActionPreference = 'Stop'
$scratch = 'F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens'
$rec = Get-Content -LiteralPath (Join-Path $scratch 'b1-install.txt') -Encoding UTF8
$installer = ($rec | Where-Object { $_ -match '^INSTALLER=' }) -replace '^INSTALLER=', ''
$p = Start-Process -FilePath $installer -ArgumentList '/S' -Wait -PassThru
if ($p.ExitCode -notin 0, 2) { throw 'INSTALL_EXIT=' + $p.ExitCode }
"INSTALL_EXIT=$($p.ExitCode)" | Add-Content -LiteralPath (Join-Path $scratch 'b1-install.txt') -Encoding UTF8
$reg = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -match 'Alpha File Manager' } | Select-Object -First 1
if (-not $reg) { throw 'REG_NOT_FOUND' }
$dir = $reg.InstallLocation
$exe = Join-Path $dir 'alpha-file-manager.exe'
if (-not (Test-Path -LiteralPath $exe)) {
  $candidates = @(Get-ChildItem -LiteralPath $dir -Filter *.exe -File)
  if ($candidates.Count -ne 1) { throw 'EXE_AMBIGUOUS' }
  $exe = $candidates[0].FullName
}
$f = Get-Item -LiteralPath $exe
$ver = $f.VersionInfo.FileVersion
if ($ver -notmatch '4\.0\.6') { throw 'VERSION_MISMATCH ' + $ver }
$buildStarted = [DateTime]::Parse((Get-Content -LiteralPath (Join-Path $scratch 'build-started.txt') -Encoding UTF8 -Raw).Trim())
if ($f.LastWriteTime -lt $buildStarted.AddMinutes(-5)) { throw 'INSTALLED_MTIME_STALE' }
"INSTALLED_EXE=$exe`nINSTALLED_MTIME=$($f.LastWriteTime.ToString('o'))`nINSTALLED_VERSION=$ver" | Add-Content -LiteralPath (Join-Path $scratch 'b1-install.txt') -Encoding UTF8
'INSTALL_VERIFY_OK'
```
Expected: INSTALL_VERIFY_OK。NSIS 同版本重装返回 2 属正常（状态未变语义），0/2 均接受。**安装器哈希 ≠ 已装 exe 哈希，不得拿两者比对**；判据 = 已装 exe mtime 不早于本次构建起始（减 5 分钟容差）+ 版本含 4.0.6。

- [ ] **Step 9: 取 post 帧**

Run:
```powershell
node F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\capture-frames.mjs post
```
Expected: `FRAMES_DONE mode=post count=19`（6 主题 × 3 表面 + current-main）。CDP 不通时 count=1（仅 current-main），scratch `post-frames.txt` 记 BLOCKED——矩阵由 Task 16/17 基线兜底，不算失败。抓屏前脚本自带 Default 桌面断言，不进影刀虚拟桌面。

- [ ] **Step 10: 帧比对（零视觉差异终判据之一）**

Run:
```powershell
node F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\compare-frames.mjs
```
Expected: `FRAMES_OK pairs=N worst=≤0.001`。FAIL → 先重取帧排除瞬态 UI（动画/tooltip/焦点环）；持续差异 → 诊断根因、修复、重建、重比，**不得静默接受观感变化**。

- [ ] **Step 11: B1 批门禁**

Run:
```powershell
npm --prefix F:\soft\00selfmade\filemanager\sigma-file-manager run check
```
Expected: 九道全绿（ts / lint:check / test:unit:run / verify-changelog / verify:readme / verify:changelog-language / verify:commit-subject-language / verify:sandbox / verify:tokens）。

- [ ] **Step 12: 提交**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add package.json package-lock.json
git -C $repo commit -m "chore(deps): add pixelmatch and pngjs for visual regression"
```
Expected: 提交成功；wrapper 与 scratch 脚本不入库。B1（Tasks 0-8）收口。

---

## Task 9: B2 RED——形状层禁 hsl 字面量用例先红

**Files:**
- Create: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\patch-shape-red.mjs`（scratch，不入库）
- Modify: `src/modules/themes/__tests__/afm-themes.test.ts`（外层 describe 末尾追加一个 it）
- Test: 同文件（新用例 RED 即本任务交付物）

**Interfaces:**
- Consumes: `afm-themes.test.ts` 内既有 `AFM_THEMES_CSS` 常量（读 `src/styles/afm-themes.css` 全文）。
- Produces: 用例 `shape layer contains no hsl literals`（正则 `/hsl\(\s*\d/g` 断言零命中）；Task 10 使其转绿。

- [ ] **Step 1: 确认外层闭合唯一**

Read `src/modules/themes/__tests__/afm-themes.test.ts` 535-545 行，确认外层 describe 闭合 `});` 在列 0（544 行）、it 缩进 2 空格。

- [ ] **Step 2: 写 patch-shape-red.mjs**

Create `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\patch-shape-red.mjs`:
```js
import fs from 'node:fs';
const REPO = 'F:/soft/00selfmade/filemanager/sigma-file-manager';
const target = REPO + '/src/modules/themes/__tests__/afm-themes.test.ts';
const src = fs.readFileSync(target, 'utf8');
const closes = src.match(/\n\}\);/g) ?? [];
if (closes.length !== 1) { console.error('CLOSE_NOT_UNIQUE count=' + closes.length); process.exit(1); }
const idx = src.lastIndexOf('\n});');
const block = [
  '',
  "  it('shape layer contains no hsl literals', () => {",
  '    expect(AFM_THEMES_CSS.match(/hsl\\(\\s*\\d/g) ?? []).toEqual([]);',
  '  });',
].join('\n');
const out = src.slice(0, idx) + block + src.slice(idx);
fs.writeFileSync(target, out);
console.log('PATCH_RED_OK');
```
JS 串里双反斜杠 → 盘上测试文件里是单反斜杠正则 `/hsl\(\s*\d/g`。插入轨迹：block 以空串开头产生换行，it/expect 行自带 2/4 空格缩进，外层 `\n});` 闭合不动。

- [ ] **Step 3: 应用补丁**

Run:
```powershell
node F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\patch-shape-red.mjs
```
Expected: PATCH_RED_OK。CLOSE_NOT_UNIQUE → 停下读文件确认结构再订正定位逻辑，不得盲插。

- [ ] **Step 4: 跑单测确认 RED**

Run:
```powershell
npm --prefix F:\soft\00selfmade\filemanager\sigma-file-manager run test:unit:run -- src/modules/themes/__tests__/afm-themes.test.ts
```
Expected: 新用例 FAIL，断言差异列出 6 个 hsl 字面量（3 个 box-shadow + 3 个 alpha 形）；其余用例仍 GREEN。**意外 GREEN → 停下检查判据鉴别力**（正则是否命中实际 CSS 形态），不得继续。Tasks 9-10 之间 check 暂红属 TDD 节奏，不跑全量 check。

- [ ] **Step 5: 提交**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add src/modules/themes/__tests__/afm-themes.test.ts
git -C $repo commit -m "test(themes): forbid hsl literals in shape layer (red)"
```
Expected: 提交成功；RED 用例入库，作为 Task 10 的鉴别证据。

---

## Task 10: B2 GREEN——vivid 循环色走 token，形状层零 hsl 字面量

**Files:**
- Create: scratch `add-vivid-cycle.mjs`、`replace-vivid-css.mjs`、`patch-fixture-test.mjs`（均在 `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\`，不入库）
- Modify: `docs/brand/tokens/themes/afm-vivid-light.json`、`src/modules/themes/afm-themes.generated.ts`（npm run tokens 产物）、`src/styles/afm-themes.css`、`src/modules/themes/__tests__/afm-token-fixture.test.ts`
- Test: `afm-themes.test.ts` + `afm-token-fixture.test.ts` + `npm run verify:tokens` + `npm run lint:check`

**Interfaces:**
- Consumes: DTCG 源 `afm-vivid-light.json`（`themes['afm-vivid-light']`，键无 -- 前缀）；`npm run tokens`（Task 4 build-tokens.mjs）；冻结夹具 `src/modules/themes/__tests__/fixtures/afm-theme-values-4.0.6.json`（不含 3 个新 key）。
- Produces: `--vivid-cycle-1/2/3` 裸 HSL token（`172 100% 38%` / `349 100% 68%` / `42 100% 62%`）；afm-themes.css 9 处 var() 路由；夹具测试 vivid 分支（钉 3 新 key 精确值 + rest 与夹具深相等）。

- [ ] **Step 1: 写 add-vivid-cycle.mjs 并运行**

Create `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\add-vivid-cycle.mjs`:
```js
import fs from 'node:fs';
const REPO = 'F:/soft/00selfmade/filemanager/sigma-file-manager';
const file = REPO + '/docs/brand/tokens/themes/afm-vivid-light.json';
const doc = JSON.parse(fs.readFileSync(file, 'utf8'));
const theme = doc.themes['afm-vivid-light'];
const additions = {
  'vivid-cycle-1': [172, 100, 38],
  'vivid-cycle-2': [349, 100, 68],
  'vivid-cycle-3': [42, 100, 62],
};
for (const [key, components] of Object.entries(additions)) {
  if (theme[key] !== undefined) { console.error('ALREADY_EXISTS ' + key); process.exit(1); }
  theme[key] = { $type: 'color', $value: { colorSpace: 'hsl', components } };
}
fs.writeFileSync(file, JSON.stringify(doc, null, 2) + '\n');
console.log('VIVID_CYCLE_ADDED');
```
Run:
```powershell
node F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\add-vivid-cycle.mjs
```
Expected: VIVID_CYCLE_ADDED。

- [ ] **Step 2: 重新生成 token 产物**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
npm --prefix $repo run tokens
git -C $repo diff --stat -- src/styles/tokens.css
```
Expected: TOKENS_OK；`afm-themes.generated.ts` 的 AFM_VIVID_LIGHT_VARIABLES 增 3 个裸 HSL 键；tokens.css diff 为空（vivid 键只进 TS 映射，不进 base CSS）。此时夹具测试因 3 个新 key 暂 RED（Step 4 解决）、Task 9 用例仍 RED（Step 3 解决），属预期中间态。

- [ ] **Step 3: 写 replace-vivid-css.mjs 并运行**

Create `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\replace-vivid-css.mjs`:
```js
import fs from 'node:fs';
const REPO = 'F:/soft/00selfmade/filemanager/sigma-file-manager';
const file = REPO + '/src/styles/afm-themes.css';
let src = fs.readFileSync(file, 'utf8');
const replacements = [
  ['hsl(172deg 100% 38% / 14%)', 'hsl(var(--vivid-cycle-1) / 14%)'],
  ['hsl(349deg 100% 68% / 14%)', 'hsl(var(--vivid-cycle-2) / 14%)'],
  ['hsl(42deg 100% 62% / 18%)', 'hsl(var(--vivid-cycle-3) / 18%)'],
  ['hsl(172deg 100% 38%)', 'hsl(var(--vivid-cycle-1))'],
  ['hsl(349deg 100% 68%)', 'hsl(var(--vivid-cycle-2))'],
  ['hsl(42deg 100% 62%)', 'hsl(var(--vivid-cycle-3))'],
  ['--entry-accent: 172 100% 38%;', '--entry-accent: var(--vivid-cycle-1);'],
  ['--entry-accent: 349 100% 68%;', '--entry-accent: var(--vivid-cycle-2);'],
  ['--entry-accent: 42 100% 62%;', '--entry-accent: var(--vivid-cycle-3);'],
];
let total = 0;
for (const [from, to] of replacements) {
  const count = src.split(from).length - 1;
  if (count !== 1) { console.error('COUNT_MISMATCH ' + from + ' count=' + count); process.exit(1); }
  src = src.replace(from, to);
  total += 1;
}
fs.writeFileSync(file, src);
console.log('VIVID_CSS_ROUTED replacements=' + total);
```
Run:
```powershell
node F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\replace-vivid-css.mjs
```
Expected: VIVID_CSS_ROUTED replacements=9。COUNT_MISMATCH → 读 afm-themes.css 实际行（box-shadow 在 grid-card:nth-child 4n+2/3/0 系、alpha 在 __icon、裸三元组在 159-169 行），以盘上为准订正 from 串后重跑。alpha 形先替换是防御性顺序。103 行基础 `--entry-accent: var(--primary)` 不动。色值等价：`hsl(172deg …)` ≡ `hsl(172 …)`，零视觉差异。

- [ ] **Step 4: 写 patch-fixture-test.mjs 并运行**

Create `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\patch-fixture-test.mjs`:
```js
import fs from 'node:fs';
const REPO = 'F:/soft/00selfmade/filemanager/sigma-file-manager';
const file = REPO + '/src/modules/themes/__tests__/afm-token-fixture.test.ts';
const src = fs.readFileSync(file, 'utf8');
const constAnchor = 'const TS_CONST: Record<string, string> = {';
const constIdx = src.indexOf(constAnchor);
if (constIdx < 0) { console.error('CONST_ANCHOR_NOT_FOUND'); process.exit(1); }
const extra = [
  'const VIVID_EXTRA: Record<string, Record<string, string>> = {',
  "  'afm-vivid-light': {",
  "    '--vivid-cycle-1': '172 100% 38%',",
  "    '--vivid-cycle-2': '349 100% 68%',",
  "    '--vivid-cycle-3': '42 100% 62%',",
  '  },',
  '};',
  '',
].join('\n');
let out = src.slice(0, constIdx) + extra + src.slice(constIdx);
const needle = 'expect(tsRecord(ts, constName)).toEqual(fixture.themes[id]);';
const idx = out.indexOf(needle);
if (idx < 0) { console.error('NEEDLE_NOT_FOUND'); process.exit(1); }
if (out.indexOf(needle, idx + 1) >= 0) { console.error('NEEDLE_NOT_UNIQUE'); process.exit(1); }
const lineStart = out.lastIndexOf('\n', idx) + 1;
const lineEnd = out.indexOf('\n', idx);
const indent = out.slice(lineStart, idx);
const block = [
  'const record = tsRecord(ts, constName);',
  'const expected = { ...fixture.themes[id] };',
  'Object.assign(expected, VIVID_EXTRA[id]);',
  'expect(record).toEqual(expected);',
];
out = out.slice(0, lineStart) + block.map(l => indent + l).join('\n') + out.slice(lineEnd);
fs.writeFileSync(file, out);
console.log('FIXTURE_TEST_PATCHED');
```
Run:
```powershell
node F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\patch-fixture-test.mjs
```
Expected: FIXTURE_TEST_PATCHED。目标是 **afm-token-fixture.test.ts**（Task 2 创建的相等测试），不是 afm-themes.test.ts。夹具冻结 4.0.6 值、无 3 个新 key，rest 深相等成立。断言形态说明：模块级 `VIVID_EXTRA` 常量钉住 vivid 的 3 个新 key 精确值，期望对象 = 夹具 + VIVID_EXTRA[id]（非 vivid 主题 VIVID_EXTRA[id] 为 undefined，展开等价空对象），`expect` 不在条件分支内——仓库 eslint 的 `vitest/no-conditional-expect` 禁止条件里调 expect，`@stylistic/object-property-newline` 要求对象属性逐行，故期望对象用 `{ ...fixture.themes[id] }` + `Object.assign(expected, VIVID_EXTRA[id])` 两步而非一行多属性字面量。CONST_ANCHOR_NOT_FOUND / NEEDLE_NOT_FOUND / NEEDLE_NOT_UNIQUE → 读盘上实际行订正锚点后重跑。

- [ ] **Step 5: 验证 GREEN**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
npm --prefix $repo run test:unit:run -- src/modules/themes/__tests__/afm-themes.test.ts src/modules/themes/__tests__/afm-token-fixture.test.ts
npm --prefix $repo run verify:tokens
npm --prefix $repo run lint:check
```
Expected: 两测试文件全 GREEN（含 Task 9 用例转绿）；TOKENS_VERIFY_OK（gate2 遍历实际条目，3 个新裸键过 BARE 校验，required 47 子集仍在，无需改门禁）；lint 无错。若 lint 报 brace-style，按盘上 eslint 配置订正 else 换行形态后重跑。

- [ ] **Step 6: 提交（四路径）**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add docs/brand/tokens/themes/afm-vivid-light.json src/modules/themes/afm-themes.generated.ts src/styles/afm-themes.css src/modules/themes/__tests__/afm-token-fixture.test.ts
git -C $repo commit -m "refactor(themes): route vivid cycle colors through tokens"
```
Expected: 提交成功；tokens.css 无变化不入本笔。

---

## Task 11: B2 收口——重复主题 token 别名化到 base/core，生成物逐字节不变

**Files:**
- Create: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\alias-pass.mjs`（scratch，不入库）
- Modify: `docs/brand/tokens/themes/` 下 6 个 json（afm-warm-light / afm-warm-dark / afm-vivid-light / afm-cool-light / base-light / base-dark；只写回有变更的文件）
- Test: 两生成物 `git diff --exit-code` + 夹具测试 + `npm run verify:tokens` + `npm run check`

**Interfaces:**
- Consumes: 6 个 DTCG 主题 json + `docs/brand/tokens/core.json`（`{core:{brand,radius,serif,sans}}`）；deref 语义与 style-dictionary exportPlatform 一致（别名已解析）。
- Produces: `{core.brand}` / `{core.serif}` / `{core.sans}` / `{themes.<base>.<key>}` 别名；**两生成物（tokens.css / afm-themes.generated.ts）逐字节不变**是别名正确性的硬判据。

- [ ] **Step 1: 写 alias-pass.mjs**

Create `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\alias-pass.mjs`:
```js
import fs from 'node:fs';
import path from 'node:path';
const REPO = 'F:/soft/00selfmade/filemanager/sigma-file-manager';
const ROOT = path.join(REPO, 'docs/brand/tokens');
const IDS = ['afm-warm-light', 'afm-warm-dark', 'afm-vivid-light', 'afm-cool-light', 'base-light', 'base-dark'];
const docs = {};
for (const id of IDS) {
  docs[id] = JSON.parse(fs.readFileSync(path.join(ROOT, 'themes', id + '.json'), 'utf8'));
}
const core = JSON.parse(fs.readFileSync(path.join(ROOT, 'core.json'), 'utf8'));
function deref(value, seen = new Set()) {
  if (typeof value !== 'string' || !value.startsWith('{') || !value.endsWith('}')) return value;
  const ref = value.slice(1, -1);
  if (seen.has(ref)) { console.error('ALIAS_CYCLE ' + ref); process.exit(1); }
  seen.add(ref);
  const parts = ref.split('.');
  if (parts[0] === 'core') {
    const node = core.core[parts[1]];
    if (!node) { console.error('REF_NOT_FOUND ' + ref); process.exit(1); }
    return deref(node.$value, seen);
  }
  if (parts[0] === 'themes') {
    const doc = docs[parts[1]];
    if (!doc) { console.error('UNKNOWN_THEME ' + parts[1]); process.exit(1); }
    const node = doc.themes[parts[1]][parts[2]];
    if (!node) { console.error('REF_NOT_FOUND ' + ref); process.exit(1); }
    return deref(node.$value, seen);
  }
  console.error('BAD_REF ' + ref); process.exit(1);
}
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const changedIds = new Set();
const brandValue = deref(core.core.brand.$value);
for (const id of IDS) {
  const theme = docs[id].themes[id];
  for (const [key, node] of Object.entries(theme)) {
    if (node.$type !== 'color') continue;
    if (typeof node.$value === 'string' && node.$value.startsWith('{')) continue;
    if (same(deref(node.$value), brandValue)) {
      node.$value = '{core.brand}';
      changedIds.add(id);
    }
  }
}
const FONT_ALIAS = {
  'afm-warm-light': ['font-display', '{core.serif}'],
  'afm-warm-dark': ['font-display', '{core.serif}'],
  'afm-vivid-light': ['font-display', '{core.sans}'],
  'afm-cool-light': ['font-display', '{core.sans}'],
};
for (const [id, [key, ref]] of Object.entries(FONT_ALIAS)) {
  const node = docs[id].themes[id][key];
  if (!node) { console.error('FONT_KEY_MISSING ' + id + ' ' + key); process.exit(1); }
  if (!same(deref(node.$value), deref(ref))) { console.error('FONT_MISMATCH ' + id + ' ' + key); process.exit(1); }
  node.$value = ref;
  changedIds.add(id);
}
const BASE_OF = {
  'afm-warm-light': 'base-light',
  'afm-warm-dark': 'base-dark',
  'afm-vivid-light': 'base-light',
  'afm-cool-light': 'base-light',
  'base-dark': 'base-light',
};
for (const [id, baseId] of Object.entries(BASE_OF)) {
  const theme = docs[id].themes[id];
  const base = docs[baseId].themes[baseId];
  for (const [key, node] of Object.entries(theme)) {
    if (key === 'brand') continue;
    if (typeof node.$value === 'string' && node.$value.startsWith('{')) continue;
    const baseNode = base[key];
    if (!baseNode) continue;
    if (same(deref(node.$value), deref(baseNode.$value))) {
      node.$value = '{themes.' + baseId + '.' + key + '}';
      changedIds.add(id);
    }
  }
}
for (const id of changedIds) {
  fs.writeFileSync(path.join(ROOT, 'themes', id + '.json'), JSON.stringify(docs[id], null, 2) + '\n');
}
console.log('ALIAS_PASS_OK changed=' + changedIds.size);
```
三遍顺序安全性：brand 遍先跑覆盖全 6 id（已别名不重复计数）；BASE_OF 插入序 base-dark 最后处理、base-light 永不被别名化；deref 递归可解析链（warm-dark → base-dark → base-light）。主题 json 键无 -- 前缀，`{themes.<id>.<key>}` 引用同样无前缀。

- [ ] **Step 2: 运行别名化**

Run:
```powershell
node F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\alias-pass.mjs
```
Expected: ALIAS_PASS_OK changed=N（N≤6；brand 遍对全部 6 个 id 生效，base-light 的 4 个钢蓝色键 brand/family-info/family-extension/family-search 必然被改为 `{core.brand}`，故实际为 35 处 / 6 文件，base-light 不是「无变更」）。FONT_MISMATCH → 读盘上字体栈核实（衬线栈含本机真实安装的 "Noto Serif SC"），不得为过脚本改值。

- [ ] **Step 3: 重新生成并验证逐字节不变**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
npm --prefix $repo run tokens
git -C $repo diff --exit-code -- src/styles/tokens.css src/modules/themes/afm-themes.generated.ts
"DIFF_EXIT=$LASTEXITCODE"
```
Expected: TOKENS_OK；DIFF_EXIT=0（无任何输出）。SD exportPlatform 已解析别名，任何字节变化 = 别名错：诊断 deref 链/键名，修复后重跑，**不得提交值变化**。写回文件的 git diff 应只有 $value 行变化；若出现整文件格式噪音，先核原文件缩进再订正 JSON.stringify 参数。

- [ ] **Step 4: 夹具与门禁**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
npm --prefix $repo run test:unit:run -- src/modules/themes/__tests__/afm-token-fixture.test.ts src/modules/themes/__tests__/afm-themes.test.ts
npm --prefix $repo run verify:tokens
```
Expected: 夹具 GREEN；TOKENS_VERIFY_OK（gate3 豁免名单由 DTCG 计算，别名化不改颜色集合）。

- [ ] **Step 5: B2 批门禁**

Run:
```powershell
npm --prefix F:\soft\00selfmade\filemanager\sigma-file-manager run check
```
Expected: 九道全绿。B2（Tasks 9-11）收口。

- [ ] **Step 6: 提交（6 json 逐路径）**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add docs/brand/tokens/themes/afm-warm-light.json docs/brand/tokens/themes/afm-warm-dark.json docs/brand/tokens/themes/afm-vivid-light.json docs/brand/tokens/themes/afm-cool-light.json docs/brand/tokens/themes/base-light.json docs/brand/tokens/themes/base-dark.json
git -C $repo commit -m "refactor(brand): alias duplicate theme tokens to base and core"
```
Expected: 提交成功；别名化后两生成物逐字节不变，夹具测试仍 GREEN。

---

## Task 12: B3——图标按钮命名审计脚本与基线清单

**Files:**
- Create: `scripts/audit-icon-button-names.mjs`
- Create: `docs/brand/icon-button-audit.json`（脚本产出，随脚本入库）
- Test: 无新测试文件；脚本本体即门禁（Task 15 接入 check），本任务用 read 抽样 + grep 绑定形式交叉核对

**Interfaces:**
- Consumes: `src/` 下全部 `.vue`；`vue/compiler-sfc` 的 `parse`（repo 既有 devDep）。图标按钮判别：静态 `size="icon"`（AST type 6）或字面量绑定 `:size="'icon'"`（type 7，exp 为字符串字面量），不限 tag。
- Produces: `docs/brand/icon-button-audit.json` = `{total:number, named:number, unnamed:[{file:string, line:number, tag:string, insertOffset:number}]}`；file 为 repo 相对正斜杠路径，line 1 基，insertOffset 为 JS 字符串 0 基偏移（UTF-16 code unit；消费方按 `fs.readFileSync(file,'utf8')` + `String.slice` 使用，与 Task 14 一致；带 BOM 的 .vue 同样以 utf8 读取才对齐；开标签最后一个属性之后的插入点；无属性标签为 `<tag` 之后）。CLI：`node scripts/audit-icon-button-names.mjs [--strict]`；stdout `ICON_AUDIT total= named= unnamed=`；`--strict` 且 unnamed>0 ⇒ exit 1。**三元组 `file:line:insertOffset` 是唯一站点键**，Task 13/14/15 消费。

- [ ] **Step 1: 写审计脚本（AST 版）**

Create `scripts/audit-icon-button-names.mjs`:
```js
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { parse } from 'vue/compiler-sfc';

const ROOT = path.resolve(fileURLToPath(new URL('..', import.meta.url)));
const STRICT = process.argv.includes('--strict');
const NAME_PROPS = new Set(['aria-label', 'aria-labelledby', 'title']);

function walkVue(dir, out) {
  const ents = fs.readdirSync(dir, { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name));
  for (const ent of ents) {
    const p = path.join(dir, ent.name);
    if (ent.isDirectory()) walkVue(p, out);
    else if (ent.isFile() && ent.name.endsWith('.vue')) out.push(p);
  }
  return out;
}

const audit = { total: 0, named: 0, unnamed: [] };

function visit(node, file, source) {
  if (node.type === 1) {
    const isIcon = node.props.some(p =>
      (p.type === 6 && p.name === 'size' && p.value && p.value.content === 'icon')
      || (p.type === 7 && p.arg && p.arg.type === 4 && p.arg.content === 'size'
        && p.exp && p.exp.type === 4 && /^['"]icon['"]$/.test(p.exp.content.trim())),
    );
    if (isIcon) {
      audit.total += 1;
      const hasName = node.props.some(p =>
        (p.type === 6 && NAME_PROPS.has(p.name) && p.value && p.value.content.trim() !== '')
        || (p.type === 7 && p.arg && p.arg.type === 4 && NAME_PROPS.has(p.arg.content)),
      );
      if (hasName) {
        audit.named += 1;
      }
      else {
        const insertOffset = node.props.length
          ? Math.max(...node.props.map(p => p.loc.end.offset))
          : node.loc.start.offset + 1 + node.tag.length;
        const line = source.slice(0, node.loc.start.offset).split('\n').length;
        audit.unnamed.push({
          file: path.relative(ROOT, file).split(path.sep).join('/'),
          line,
          tag: node.tag,
          insertOffset,
        });
      }
    }
  }
  for (const child of node.children || []) visit(child, file, source);
  for (const branch of node.branches || []) visit(branch, file, source);
}

for (const file of walkVue(path.join(ROOT, 'src'), [])) {
  const source = fs.readFileSync(file, 'utf8');
  const { descriptor, errors } = parse(source, { filename: file });
  if (errors.length) throw new Error('PARSE_ERROR ' + file + ' ' + errors[0].message);
  if (descriptor.template) visit(descriptor.template.ast, file, source);
}

audit.unnamed.sort((a, b) => a.file.localeCompare(b.file) || a.line - b.line);
fs.writeFileSync(path.join(ROOT, 'docs', 'brand', 'icon-button-audit.json'), JSON.stringify(audit, null, 2) + '\n');
console.log('ICON_AUDIT total=' + audit.total + ' named=' + audit.named + ' unnamed=' + audit.unnamed.length);
if (STRICT && audit.unnamed.length > 0) process.exit(1);
```

必须用 AST 而非正则：属性值里绑定表达式的 `=>` 会被正则的 `>` 截断导致漏检。walker 的 children/branches 递归放在 type 判断之外（覆盖 ROOT/IF/IF_BRANCH/FOR 节点）。brace-style 按 repo eslint stroustrup（else 独占一行）。

- [ ] **Step 2: 运行产清单**

Run:
```powershell
node F:\soft\00selfmade\filemanager\sigma-file-manager\scripts\audit-icon-button-names.mjs
```
Expected: ICON_AUDIT total>0 且 unnamed>0（存量清单，精确名单在 json；已知 size="icon" 的 grep 命中达 80+）。total=0 ⇒ 判别器或解析失效，停诊（0 命中不等于生效）。

- [ ] **Step 3: 交叉核对**

用 read 抽 3 个 unnamed 站点（对应行 ±10 行），确认 insertOffset 落在开标签内（最后一个属性之后、`>` 或 `/>` 之前）。再用 grep 工具搜 `:size=|v-bind:size`（path=`F:\soft\00selfmade\filemanager\sigma-file-manager\src`，glob=`*.vue`，output_mode=content）：字面量绑定已被脚本覆盖；真动态绑定的站点逐个 read 判定——若实为图标按钮且无名，直接 edit 该站点插入 ` :aria-label="$t('iconButton.<module>.<component>')"`（与 Task 14 同格式），并把同 key 追加进 Task 13 的 icon-labels.json、条目带 `"manual": true` 标记（apply 脚本对 manual 条目跳过站点校验但仍产 locale key）；处理过程记 scratch notes。

- [ ] **Step 4: 提交**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add scripts/audit-icon-button-names.mjs docs/brand/icon-button-audit.json
git -C $repo commit -m "feat(a11y): add icon button name audit script and baseline inventory"
```
Expected: 提交成功；清单入库成为 B3 基线。

---

## Task 13: B3——为无名图标按钮产语义标签并写入 17 locale

**Files:**
- Create: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\icon-labels.json`（UTF-8 载荷，含中文，不入库）
- Create: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\apply-icon-labels.mjs`（scratch，纯 ASCII，不入库）
- Modify: `src/localization/messages/` 下 17 个 json（ch/de/en/es/fa/fr/he/hi/hy/it/ja/pt/ru/sl/tr/ur/vi）
- Test: localization alignment 单测 + `git diff --stat`

**Interfaces:**
- Consumes: Task 12 的 `docs/brand/icon-button-audit.json` unnamed 清单（三元组站点键）。
- Produces: 每个 locale 顶层新增 `iconButton` 子树；key 规范 `iconButton.<module>.<component>[n]`；ch 用中文值、其余 16 语言用英文占位（翻译批次记 handoff 跟进）；17 locale 叶子 key 全集一致（alignment 门禁）。Task 14 以 `$t('iconButton.…')` 或 `t('iconButton.…')` 引用这些 key。

- [ ] **Step 1: 断言无既有 iconButton 子树**

Run:
```powershell
node -e "const fs=require('fs');const LOCS=['ch','de','en','es','fa','fr','he','hi','hy','it','ja','pt','ru','sl','tr','ur','vi'];for(const l of LOCS){const j=JSON.parse(fs.readFileSync('F:/soft/00selfmade/filemanager/sigma-file-manager/src/localization/messages/'+l+'.json','utf8'));if('iconButton' in j)throw new Error('ICONBUTTON_EXISTS '+l);}console.log('NO_ICONBUTTON_OK');"
```
Expected: NO_ICONBUTTON_OK。若报 ICONBUTTON_EXISTS ⇒ read 该 locale 核实来源，停诊，不得静默覆盖。

- [ ] **Step 2: 逐站点产 icon-labels.json**

对 audit.unnamed 的每一条：用 read 打开对应 .vue 的该行 ±20 行上下文，判定按钮语义动作（最小化/刷新/搜索设置…），按 `iconButton.<module>.<component>[n]` 定 key（module=功能域或 src/modules 子目录名，component=文件名驼峰；同组件多按钮加序号 n），填 en/ch 值。file/line/insertOffset 逐字抄审计清单，不得改动。用 write 工具写 `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\icon-labels.json`，格式为数组，三个示例（**file/line/insertOffset 为示意值，仅演示格式；实际条目按审计清单逐站点产出，条数=unnamed 数（+manual 条目）**）：

```json
[
  { "file": "src/modules/window/ui/WindowActions.vue", "line": 12, "insertOffset": 340, "key": "iconButton.windowActions.minimize", "en": "Minimize", "ch": "最小化" },
  { "file": "src/modules/navigator/ui/FileBrowserToolbar.vue", "line": 45, "insertOffset": 1520, "key": "iconButton.fileBrowserToolbar.refresh", "en": "Refresh", "ch": "刷新" },
  { "file": "src/modules/settings/ui/SettingsSearch.vue", "line": 8, "insertOffset": 210, "key": "iconButton.settingsSearch.search", "en": "Search settings", "ch": "搜索设置" }
]
```

- [ ] **Step 3: 写 apply-icon-labels.mjs**

Create `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\apply-icon-labels.mjs`:
```js
import fs from 'node:fs';
import path from 'node:path';

const SCRATCH = 'F:/soft/00selfmade/filemanager/.superpowers/sdd/afm-tokens';
const REPO = 'F:/soft/00selfmade/filemanager/sigma-file-manager';
const LOCALES = ['ch', 'de', 'en', 'es', 'fa', 'fr', 'he', 'hi', 'hy', 'it', 'ja', 'pt', 'ru', 'sl', 'tr', 'ur', 'vi'];

const labels = JSON.parse(fs.readFileSync(path.join(SCRATCH, 'icon-labels.json'), 'utf8'));
const audit = JSON.parse(fs.readFileSync(path.join(REPO, 'docs/brand/icon-button-audit.json'), 'utf8'));
const manualCount = labels.filter((e) => e.manual).length;
if (labels.length - manualCount !== audit.unnamed.length) {
  throw new Error('COUNT_MISMATCH labels=' + labels.length + ' manual=' + manualCount + ' audit=' + audit.unnamed.length);
}

const sites = new Set(audit.unnamed.map((u) => u.file + ':' + u.line + ':' + u.insertOffset));
const seenKeys = new Set();
for (const e of labels) {
  if (!e.manual && !sites.has(e.file + ':' + e.line + ':' + e.insertOffset)) throw new Error('SITE_NOT_IN_AUDIT ' + e.file + ':' + e.line);
  if (!e.key.startsWith('iconButton.')) throw new Error('BAD_KEY ' + e.key);
  if (seenKeys.has(e.key)) throw new Error('DUP_KEY ' + e.key);
  seenKeys.add(e.key);
  if (!e.en || !e.en.trim() || !e.ch || !e.ch.trim()) throw new Error('EMPTY_LABEL ' + e.key);
}

function buildTree(entries, valueOf) {
  const tree = {};
  const seen = new Set();
  for (const e of entries) {
    const segs = e.key.split('.').slice(1);
    const full = segs.join('.');
    if (seen.has(full)) throw new Error('DUP_KEY ' + e.key);
    seen.add(full);
    let node = tree;
    for (let i = 0; i < segs.length - 1; i++) {
      const seg = segs[i];
      if (seg in node && (typeof node[seg] !== 'object' || node[seg] === null)) throw new Error('KEY_COLLISION ' + e.key);
      if (!(seg in node)) node[seg] = {};
      node = node[seg];
    }
    const leaf = segs[segs.length - 1];
    if (leaf in node) throw new Error('KEY_COLLISION ' + e.key);
    node[leaf] = valueOf(e);
  }
  return tree;
}

const chTree = buildTree(labels, (e) => e.ch);
const enTree = buildTree(labels, (e) => e.en);

for (const loc of LOCALES) {
  const file = path.join(REPO, 'src/localization/messages', loc + '.json');
  const raw = fs.readFileSync(file, 'utf8');
  const parsed = JSON.parse(raw);
  if ('iconButton' in parsed) throw new Error('ICONBUTTON_EXISTS ' + loc);
  const tree = loc === 'ch' ? chTree : enTree;
  let out;
  if (JSON.stringify(parsed, null, 2) + '\n' === raw) {
    parsed.iconButton = tree;
    out = JSON.stringify(parsed, null, 2) + '\n';
  }
  else {
    const closeIdx = raw.lastIndexOf('}');
    const head = raw.slice(0, closeIdx).replace(/\s+$/, '');
    const body = JSON.stringify(tree, null, 2).split('\n').map((ln, i) => (i === 0 ? ln : '  ' + ln)).join('\n');
    out = head + ',\n  "iconButton": ' + body + '\n' + raw.slice(closeIdx);
  }
  if (raw.includes('\r\n')) out = out.replace(/\r\n/g, '\n').replace(/\n/g, '\r\n');
  JSON.parse(out);
  fs.writeFileSync(file, out);
}
console.log('LABELS_APPLIED locales=' + LOCALES.length + ' keys=' + labels.length);
```

seen Set 声明在 buildTree 内部（chTree/enTree 两次调用各自独立，共享外层 Set 会误报 DUP_KEY）。写盘策略：原文件恰为 2 空格 JSON.stringify 形态才整体重写，否则文本插入（保原格式）；CRLF 守卫保持原行尾。

- [ ] **Step 4: 运行**

Run:
```powershell
node F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\apply-icon-labels.mjs
```
Expected: LABELS_APPLIED locales=17 keys=N。COUNT_MISMATCH/SITE_NOT_IN_AUDIT/DUP_KEY/KEY_COLLISION ⇒ 按报错读载荷与审计清单订正后重跑。

- [ ] **Step 5: 验证**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo diff --stat -- src/localization/messages/
npm --prefix $repo run test:unit:run -- localization
```
Expected: diff --stat 恰 17 个 json；alignment 测试 GREEN（叶子 key 全集一致、无空值）。

- [ ] **Step 6: 提交（目录 add 例外）**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo status --porcelain -uall -- src/localization/messages/
git -C $repo add src/localization/messages/
git -C $repo commit -m "feat(i18n): add iconButton labels across 17 locales"
```
Expected: status 恰 17 条 M（目录内恰为 17 个目标 json，目录 add 例外成立）；提交成功。

---

## Task 14: B3——为无名站点批量插入 :aria-label

**Files:**
- Create: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\apply-icon-aria.mjs`（scratch，纯 ASCII，不入库）
- Modify: `src/**/*.vue` 中审计清单内的 unnamed 站点（精确清单运行时由 `docs/brand/icon-button-audit.json` 决定，此处不写占位路径）
- Modify: `docs/brand/icon-button-audit.json`（重跑审计刷新）
- Test: `npm run ts` + `npm run lint:check` + 审计 --strict + 全量 unit

**Interfaces:**
- Consumes: Task 12 清单 + Task 13 `icon-labels.json`（三元组键对应）；locale key `iconButton.…`。
- Produces: 每个 unnamed 图标按钮开标签获得 ` :aria-label="$t('iconButton.…')"`（或 `t(…)`，按 repo 惯例）；审计 unnamed=0；UIA/axe 可按名发现。**只补 :aria-label，不另插 title**（既有 Tooltip 已覆盖 hover 提示）。

- [ ] **Step 1: grep 定 t 惯例**

用 grep 工具两次（path=`F:\soft\00selfmade\filemanager\sigma-file-manager\src`，glob=`*.vue`，output_mode=count）：pattern `:aria-label="\$t\(` 与 `:aria-label="t\(`。命中多者为 repo 惯例；都为 0 ⇒ 默认 $t（模板全局可用，免 import）。结论记 scratch notes。

- [ ] **Step 2: 写 apply-icon-aria.mjs**

Create `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\apply-icon-aria.mjs`:
```js
import fs from 'node:fs';
import path from 'node:path';

const SCRATCH = 'F:/soft/00selfmade/filemanager/.superpowers/sdd/afm-tokens';
const REPO = 'F:/soft/00selfmade/filemanager/sigma-file-manager';
const GLOBAL_T = process.argv.includes('--global-t');
const fn = GLOBAL_T ? '$t' : 't';

const labels = JSON.parse(fs.readFileSync(path.join(SCRATCH, 'icon-labels.json'), 'utf8'));
const audit = JSON.parse(fs.readFileSync(path.join(REPO, 'docs/brand/icon-button-audit.json'), 'utf8'));
const auto = labels.filter((e) => !e.manual);
if (auto.length !== audit.unnamed.length) throw new Error('COUNT_MISMATCH');

const labelBySite = new Map();
for (const e of auto) labelBySite.set(e.file + ':' + e.line + ':' + e.insertOffset, e);

const byFile = new Map();
for (const u of audit.unnamed) {
  const site = u.file + ':' + u.line + ':' + u.insertOffset;
  const e = labelBySite.get(site);
  if (!e) throw new Error('LABEL_MISSING ' + site);
  if (!byFile.has(u.file)) byFile.set(u.file, []);
  byFile.get(u.file).push({ file: u.file, line: u.line, tag: u.tag, offset: u.insertOffset, key: e.key });
}

for (const [rel, entries] of byFile) {
  const file = path.join(REPO, rel);
  let src = fs.readFileSync(file, 'utf8');
  entries.sort((a, b) => b.offset - a.offset);
  for (const e of entries) {
    const before = src.slice(0, e.offset);
    const tagOpen = before.lastIndexOf('<' + e.tag);
    if (tagOpen < 0 || before.slice(tagOpen).includes('>')) throw new Error('OFFSET_MISMATCH ' + rel + ':' + e.line);
    const attr = ' :aria-label="' + fn + "('" + e.key + "')" + '"';
    src = src.slice(0, e.offset) + attr + src.slice(e.offset);
  }
  fs.writeFileSync(file, src);
}
console.log('ARIA_APPLIED sites=' + auto.length + ' files=' + byFile.size + ' fn=' + fn);
```

站点键用三元组（file:line 会在同行双按钮时碰撞）。每文件按 offset 降序插入（后插不影响先插的 offset）。OFFSET_MISMATCH 防御断言在属性值内含 `>` 的罕见情形会误报：read 该站点核实 offset 正确后，把断言放宽为只验 tagOpen>=0，并记 scratch。Task 13 只改 locale json 不动 .vue，故审计 offset 仍有效。

- [ ] **Step 3: 运行**

Run:
```powershell
node F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\apply-icon-aria.mjs --global-t
```
Expected: ARIA_APPLIED sites=N files=M fn=$t。Step 1 结论为局部 t 惯例时去掉 `--global-t` 重跑（fn=t）。

- [ ] **Step 4: ts 门禁与缺 t 修复**

Run:
```powershell
npm --prefix F:\soft\00selfmade\filemanager\sigma-file-manager run ts
```
Expected: GREEN。若报 Cannot find name 't' ⇒ read 对应 .vue 的 script setup，把 `import { useI18n } from 'vue-i18n';` 与 `const { t } = useI18n();` 并入既有块（不建重复 script setup），重跑至 GREEN。$t 惯例应无此类错误。

- [ ] **Step 5: lint 门禁与审计刷新**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
npm --prefix $repo run lint:check
node $repo\scripts\audit-icon-button-names.mjs
```
Expected: lint 无错；ICON_AUDIT unnamed=0。若 lint 报 vue/attributes-order ⇒ Push-Location 到 repo 后对每个变更 .vue 跑 `npx eslint --fix <路径>`，Pop-Location，重跑 lint:check，再重跑审计刷新 json（eslint 可能调整属性顺序/偏移）。

- [ ] **Step 6: strict 审计 + 全量 unit**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
node $repo\scripts\audit-icon-button-names.mjs --strict
npm --prefix $repo run test:unit:run
```
Expected: unnamed=0、exit 0；unit 全 GREEN。快照失败若纯因新增 aria 属性 ⇒ 核对 diff 只含 aria-label  additions 后 `npm --prefix $repo run test:unit:run -- -u` 更新并入本笔提交；其他失败停诊。

- [ ] **Step 7: 提交（逐路径）**

先跑 `git -C $repo status --porcelain -uall -- src/` 核对清单：只含审计清单内的 .vue（locale 已在 Task 13 提交，不应再现）。**对清单中每个路径 P 运行 `git -C F:\soft\00selfmade\filemanager\sigma-file-manager add P`（逐路径，禁目录/全仓 add）**，然后：

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add docs/brand/icon-button-audit.json
git -C $repo commit -m "feat(a11y): name all icon buttons for screen readers and automation"
```
Expected: 清单与审计一致；逐路径 add 已先行完成；提交成功。

---

## Task 15: B3 收口——verify:icons 接入 check 链

**Files:**
- Modify: `package.json`（scripts.verify:icons + scripts.check）
- Modify: `docs/brand/icon-button-audit.json`（如需刷新）
- Test: 正/负探针 + 十道 check

**Interfaces:**
- Consumes: Task 12 脚本（--strict）、Task 14 的 unnamed=0 状态、Task 6 的 check 链尾 verify:tokens。
- Produces: `npm run verify:icons` = `node ./scripts/audit-icon-button-names.mjs --strict`；check 十道 = ts lint:check test:unit:run verify-changelog verify:readme verify:changelog-language verify:commit-subject-language verify:sandbox verify:tokens verify:icons。

- [ ] **Step 1: 接线**

Run:
```powershell
Push-Location F:\soft\00selfmade\filemanager\sigma-file-manager
$check = npm pkg get scripts.check | ConvertFrom-Json
if (-not $check.EndsWith('verify:tokens')) { throw 'CHAIN_TAIL' }
npm pkg set "scripts.check=$check verify:icons"
npm pkg set scripts.verify:icons="node ./scripts/audit-icon-button-names.mjs --strict"
Pop-Location
```
Expected: check 以 verify:icons 结尾。CHAIN_TAIL ⇒ read package.json 核实实际链尾后订正断言。

- [ ] **Step 2: 正跑**

Run:
```powershell
npm --prefix F:\soft\00selfmade\filemanager\sigma-file-manager run verify:icons
"POS_EXIT=$LASTEXITCODE"
```
Expected: ICON_AUDIT unnamed=0；POS_EXIT=0。

- [ ] **Step 3: 负探针（删一个名字必须转红）**

先跑 `git -C F:\soft\00selfmade\filemanager\sigma-file-manager show --name-only --format= HEAD` 取 Task 14 提交的文件清单，取第一个 .vue 记其 repo 相对路径为 P；用 grep 在 P 中定位一处插入的 `:aria-label="…iconButton…"` 属性全文 A（含前导空格）；用 edit 删除（old_string=A，new_string=空）。然后：

Run:
```powershell
npm --prefix F:\soft\00selfmade\filemanager\sigma-file-manager run verify:icons
"NEG_EXIT=$LASTEXITCODE"
```
Expected: NEG_EXIT=1，ICON_AUDIT unnamed=1（判据有鉴别力：删名必红）。

- [ ] **Step 4: 还原 + 正跑**

对 P 运行 `git -C F:\soft\00selfmade\filemanager\sigma-file-manager checkout -- P`（代入实际 repo 相对路径）还原文件。然后：

Run:
```powershell
npm --prefix F:\soft\00selfmade\filemanager\sigma-file-manager run verify:icons
"POS_EXIT=$LASTEXITCODE"
```
Expected: POS_EXIT=0，unnamed=0。

- [ ] **Step 5: 审计刷新 + 十道批门禁**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
node $repo\scripts\audit-icon-button-names.mjs
npm --prefix $repo run check
```
Expected: ICON_AUDIT unnamed=0；十道全绿（ts / lint:check / test:unit:run / verify-changelog / verify:readme / verify:changelog-language / verify:commit-subject-language / verify:sandbox / verify:tokens / verify:icons）。B3（Tasks 12-15）收口。

- [ ] **Step 6: 提交**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add package.json docs/brand/icon-button-audit.json
git -C $repo commit -m "feat(a11y): enforce icon button names in check pipeline"
```
Expected: 提交成功；verify:icons 进 check 链，审计 unnamed=0。

---

## Task 15b: R2 钢蓝承载冻结——新增 `--brand-steel` 专用 token（I-2 裁决方案 A）

**背景.** I-2 裁决（2026-12-08，方案 A）：新增钢蓝专用色位，六套主题统一用它承载精确钢蓝 `#607A87`，各主题 `--brand` 一律不动。`DESIGN.md` §1 的「暗色主题承载精确钢蓝的 token 尚未冻结」一句由本任务订正为冻结态。

**Files:**
- Modify: `docs/brand/tokens/themes/base-light.json`（主题对象内新增 `brand-steel`）
- Modify: `docs/brand/tokens/themes/base-dark.json`
- Modify: `docs/brand/tokens/themes/afm-warm-light.json`
- Modify: `docs/brand/tokens/themes/afm-warm-dark.json`
- Modify: `docs/brand/tokens/themes/afm-vivid-light.json`
- Modify: `docs/brand/tokens/themes/afm-cool-light.json`
- Modify: `docs/brand/token-contract.json`（`requiredColorTokens` 47→48，紧随 `--brand` 插入 `--brand-steel`）
- Modify（生成物）: `src/styles/tokens.css`
- Modify（生成物）: `src/modules/themes/afm-themes.generated.ts`
- Modify: `src/styles/afm-themes.css`（3 处状态条 inset 左边线改用 `--brand-steel`）
- Modify: `docs/brand/DESIGN.md`（§1 冻结态 + 47→48）
- Modify: `scripts/verify-tokens.mjs`（仅注释去掉硬编码 47，不改判定逻辑）
- Test: `verify:tokens` / `ts` / `lint:check` / `test:unit:run` / `check` 十道

**Interfaces:**
- Consumes: Task 3 的 DTCG 源与 `docs/brand/token-contract.json`；Task 6 的 `scripts/verify-tokens.mjs`（gate1 重建比对 / gate2 裸 HSL + 必填存在 / gate3 豁免重算）；Task 11 的别名化结果（`{core.brand}` 引用形态）；Task 15 之后 check 链尾 = `verify:icons`。
- Produces: 六套主题统一的 `--brand-steel`（精确钢蓝）；契约 `requiredColorTokens` = 48；`DESIGN.md` §1 冻结；`afm-themes.css` 状态条左边线渲染精确钢蓝。

**红线（不可越界）:**
- 各主题现有 `--brand` 值一律不动：base-dark `200 27.2% 70.4%`、afm-warm-dark `201 20.4% 63.5%` 保持原样。
- 钢蓝字面量唯一权威值仍是 `core.json` 的 `core.brand`；`brand-steel` 只写引用 `{core.brand}`，禁止复制字面量。
- 不改 `src/modules/themes/registry.ts` / `use-theme.ts` / `package.json` / `package-lock.json`；版本保持 4.0.6；禁 `git add -A` / `git add .`；不 push / tag / amend。
- `src/styles/afm-themes.css` 中 `hsl(var(--brand) / 12%)`（nav-sidebar 选中态）与 `hsl(var(--brand-ink))` 不得改。
- 形状层铁律 A/B：只改颜色 token 名，不写宽度/高度/间距/位置。
- base 两主题的钢蓝落位仍未冻结：本任务只提供 token，不给 base 主题安排消费点。
- 本任务之前的 Task 3 / 6 / 10 章节中的 47 是当时的契约规模（历史记录，不再改动）。

- [ ] **Step 1: 六套主题 DTCG 源新增 `brand-steel`**

在每个主题 JSON 的主题对象内、`brand` 键之后插入（与同级 `brand` 同缩进，6 空格）：
```json
      "brand-steel": {
        "$type": "color",
        "$value": "{core.brand}"
      },
```
（各主题 `brand` 现有写法不同：base-light / afm-warm-light / afm-vivid-light / afm-cool-light 的 `brand` 已是 `{core.brand}`；base-dark 是 `200 27.2% 70.4%` 字面量对象；afm-warm-dark 是 `201 20.4% 63.5%` 字面量对象——**这三处 `brand` 一律不动**。）

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
Select-String -Path "$repo\docs\brand\tokens\themes\*.json" -Pattern 'brand-steel'
```
Expected: 6 个主题各 1 处命中共 6 行；每处 `$value` 都是字符串引用 `{core.brand}`（不是字面量）。

- [ ] **Step 2: 契约 `requiredColorTokens` 47→48**

在 `docs/brand/token-contract.json` 的 `requiredColorTokens` 数组里，紧随 `--brand` 之后插入 `"--brand-steel"`（其余项与 `baseDarkInheritExempt` 一律不动）。

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
$c = Get-Content "$repo\docs\brand\token-contract.json" -Raw | ConvertFrom-Json
$c.requiredColorTokens.Count
$c.baseDarkInheritExempt.Count
```
Expected: `48`；`20`（豁免名单不变——`brand-steel` 六套主题都有，不进豁免）。

- [ ] **Step 3: 重生成 token 产物**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
npm --prefix $repo run tokens
```
（若该脚本名不存在，先 `npm --prefix $repo pkg get scripts` 核实实际 token 构建脚本名；等效命令 `node $repo\scripts\build-tokens.mjs`。）

Expected: 打印 `TOKENS_OK`（root / dark 计数较改动前各 +1；**以脚本自报为准**，脚本自报别的数字就记脚本自报值）；`src/styles/tokens.css` 与 `src/modules/themes/afm-themes.generated.ts` 被重写且各含 1 处 `--brand-steel`。

- [ ] **Step 4: 形状层状态条左边线改用 `--brand-steel`**

`src/styles/afm-themes.css` 中 `box-shadow: inset 2px 0 0 hsl(var(--brand));` 共 **3 处**（行 67 / 151 / 191；行 67 的规则同时服务 afm-warm-light 与 afm-warm-dark，合计覆盖 AFM 四主题），全部改为 `hsl(var(--brand-steel))`。

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
Select-String -Path "$repo\src\styles\afm-themes.css" -Pattern 'var\(--brand'
```
Expected: 3 行 `hsl(var(--brand-steel))`（inset 左边线）；另有 2 行 `hsl(var(--brand) / 12%)`（nav-sidebar 选中态）与 2 行 `hsl(var(--brand-ink))` 原样未动。

判据（写进报告）：afm-warm-light / afm-vivid-light / afm-cool-light 的 `--brand` 本已等于精确钢蓝 ⇒ 渲染值逐像素不变；**afm-warm-dark 的左边线由 `201 20.4% 63.5%` 变为 `200 16.9% 45.3%`，属 I-2 裁决授权的有意变更**，不是缺陷。

- [ ] **Step 5: 门禁脚本注释去硬编码**

`scripts/verify-tokens.mjs` 的注释 `The contract pins 47 required color names, but every segment emits more colors` 改为 `The contract pins the required color names, but every segment emits more colors`（仅注释，判定逻辑一行不动）。

- [ ] **Step 6: `DESIGN.md` §1 冻结态**

`docs/brand/DESIGN.md` §1：
- 「暗色主题承载精确钢蓝的 token 尚未冻结（…待裁决）」一句替换为：「暗色主题承载精确钢蓝的承载 token 为 `--brand-steel`：六套主题统一提供该 token，值引用 `core.brand`（不复制字面量）；各主题现有 `--brand` 值一律不动（零视觉差异主线）。」
- 「每套主题至少一处渲染精确钢蓝」一句补明：承载 token = `--brand-steel`，AFM 四主题落位状态条 inset 2px 左边线，base 两主题落位仍待 B4 基线判据①冻结。
- 「47 个必需颜色 token」改为「48 个必需颜色 token」。

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
Select-String -Path "$repo\docs\brand\DESIGN.md" -Pattern 'brand-steel|48 个必需|尚未冻结'
```
Expected: `brand-steel` ≥2 处命中；`48 个必需颜色 token` 命中；`尚未冻结` **0** 命中。

- [ ] **Step 7: 钢蓝对比度自检（报告项，不改色）**

逐主题计算 `--brand-steel` 与状态条底色的对比度。底色来源（**已核实**，不要按形状层规则去猜）：AFM 形状层 `src/styles/afm-themes.css` 的 `.file-browser-status-bar` 规则**只有** inset 左边线、**没有** background 声明；真实底色是组件 scoped 样式 `src/modules/navigator/components/file-browser/file-browser-status-bar.vue:611` 的 `background-color: hsl(var(--background-2))`（`--active-pane` 变体另叠一层 `--primary` 渐变，本步按基础态计算并在报告里注明取的是基础态）。因此逐主题取 `--background-2` 的值（AFM 四主题取 `afm-themes.generated.ts` 的记录，base 两主题取 `tokens.css` 的 `:root` / `.dark`），与 `--brand-steel` 算对比度，数值写进报告。若任一主题 < 3:1：登记为 deferred / open-item（在 `docs/open-items-2026-11-24.md` 追加条目，编号续现有最大、状态=待用户裁决），**不要**自行调色或改 `--brand`。

- [ ] **Step 8: 全量门禁**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
npm --prefix $repo run verify:tokens
npm --prefix $repo run ts
npm --prefix $repo run lint:check
npm --prefix $repo run test:unit:run
npm --prefix $repo run check
```
Expected: `TOKENS_VERIFY_OK root=<n> dark=<m> exempt=20`（数字以脚本自报为准）；ts / lint:check / unit 全 exit 0；check 十道全 exit 0。

- [ ] **Step 9: 逐路径提交**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add docs/brand/tokens/themes/base-light.json docs/brand/tokens/themes/base-dark.json docs/brand/tokens/themes/afm-warm-light.json docs/brand/tokens/themes/afm-warm-dark.json docs/brand/tokens/themes/afm-vivid-light.json docs/brand/tokens/themes/afm-cool-light.json docs/brand/token-contract.json src/styles/tokens.css src/modules/themes/afm-themes.generated.ts src/styles/afm-themes.css docs/brand/DESIGN.md scripts/verify-tokens.mjs
git -C $repo commit -m "feat(tokens): add dedicated brand-steel token for R2 carry"
```
Expected: 提交成功、12 路径；若 Step 7 追加了 open-items 条目，另 `git -C $repo add docs/open-items-2026-11-24.md` 并入同一 commit；`git status --porcelain` 脏条目数不增加（接力链排除路径除外）。

---

## Task 16: B4 前端视觉基线——Playwright surface harness（主题矩阵 + 覆盖鉴别器 + axe 命名门禁）

**Files:**
- Create: `e2e-visual/playwright.config.ts`
- Create: `e2e-visual/theme-matrix.spec.ts`
- Create: `e2e-visual/surface/index.html`
- Create: `e2e-visual/surface/main.js`
- Create: `e2e-visual/surface/build-surface.mjs`
- Modify: `package.json`（devDependencies 增 `@playwright/test`、`@axe-core/playwright`）
- Modify: `package-lock.json`
- Modify（仅当需要）: 根 `tsconfig*.json`（exclude 增 `e2e-visual`）、`.gitignore`（增 `e2e-visual/surface/dist/`）
- Test: `e2e-visual/theme-matrix.spec.ts`（自测试：覆盖鉴别器 + 6 主题矩阵 + axe）
- 临时（尝试结束即删，不入库）: `e2e-visual/playwright.fullapp.config.ts`、`e2e-visual/boot-probe.spec.ts`
- 产物（不入库）: `e2e-visual/surface/dist/`；基线 PNG `e2e-visual/baselines/*.png` ×6 由 Task 18 提交
- scratch: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\fullapp-boot.txt`

**Interfaces:**
- Consumes: `src/styles/index.css`（全量样式入口，已证实存在）；`src/modules/themes/afm-themes.ts` 的 `AFM_THEMES`/`getAfmTheme`；`docs/brand/token-contract.json` 的 `requiredColorTokens`（Task 3 产物 47 项；Task 15b 起契约规模为 48 项）；`src/styles/afm-themes.css`（覆盖鉴别器读它，576 行）；root devDeps `esbuild`（Task 4 已装）、`pixelmatch@5.3.0`/`pngjs`（Task 8 已装）。
- Produces: surface 基线 harness（Task 18 接线为 `npm run test:visual`）；`e2e-visual/baselines/<theme>.png` ×6；环境变量 `AFM_VISUAL_UPDATE=1` 重生成基线（Task 17 同名同义）；scratch `fullapp-boot.txt`（FULLAPP_BOOT_OK / FULLAPP_BOOT_BLOCKED）。

**Global Constraints 适用:** 不引 Tailwind；新增依赖仅 devDependencies；浏览器用系统 Edge（`channel: 'msedge'`，不下载 Playwright 自带浏览器）；`registry.ts`/`use-theme.ts` 零改动（main.js 镜像 use-theme 的 DOM 操作，不 import store）；surface markup 类名一律以盘上 `afm-themes.css` 真实选择器为准（`file-browser-*` 前缀、`is-active` 属性态、复合修饰类）。

- [ ] **Step 1: 安装 devDependencies**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
Push-Location $repo
npm i -D @playwright/test @axe-core/playwright
Pop-Location
```
Expected: 安装成功；`package.json` devDependencies 出现两包；不下载浏览器（msedge 用系统 Edge）。

- [ ] **Step 2: 全 app 先行尝试（限 2 轮，临时文件用后即删）**

Create `e2e-visual/playwright.fullapp.config.ts`:
```ts
import { defineConfig } from '@playwright/test';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(fileURLToPath(new URL('..', import.meta.url)));

export default defineConfig({
  testDir: '.',
  testMatch: 'boot-probe.spec.ts',
  workers: 1,
  use: {
    baseURL: 'http://localhost:4173',
    channel: 'msedge',
    viewport: { width: 1440, height: 900 },
  },
  webServer: {
    command: 'npm run preview -- --port 4173 --strictPort',
    cwd: ROOT,
    url: 'http://localhost:4173',
    reuseExistingServer: true,
    timeout: 60000,
  },
});
```

Create `e2e-visual/boot-probe.spec.ts`（tauri stub 内联，不建独立 stub 文件）:
```ts
import { test, expect } from '@playwright/test';

test('full app boots with inline tauri stub', async ({ page }) => {
  await page.addInitScript(() => {
    (window as any).__TAURI_INTERNALS__ = {
      invoke: async () => null,
      transformCallback: () => 0,
    };
  });
  await page.goto('/');
  await expect(page.locator('[data-e2e-root="nav-sidebar"]')).toBeVisible({ timeout: 15000 });
});
```

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
Push-Location $repo
npm run build-only
npx playwright test --config e2e-visual/playwright.fullapp.config.ts
Pop-Location
```
Expected: 成功→scratch `fullapp-boot.txt` 记 `FULLAPP_BOOT_OK`；失败→读输出修复重跑，**最多 2 轮**；2 轮仍败→记 `FULLAPP_BOOT_BLOCKED` + 失败原因（spec §8 预批准降级：入库基线一律走 surface，全 app 尝试只作 boot 证据）。无论成败，尝试结束即删两个临时文件：
```powershell
rm -- "F:\soft\00selfmade\filemanager\sigma-file-manager\e2e-visual\playwright.fullapp.config.ts" "F:\soft\00selfmade\filemanager\sigma-file-manager\e2e-visual\boot-probe.spec.ts"
```

- [ ] **Step 3: 写 surface/main.js（镜像 use-theme 的 DOM 操作 + 48 色板）**

Create `e2e-visual/surface/main.js`:
```js
import '../../src/styles/index.css';
import { AFM_THEMES, getAfmTheme } from '../../src/modules/themes/afm-themes';
import contract from '../../docs/brand/token-contract.json';

const params = new URLSearchParams(window.location.search);
const id = params.get('afm-theme') || 'afm-warm-light';
const root = document.documentElement;

if (id === 'light' || id === 'dark') {
  root.classList.toggle('dark', id === 'dark');
  delete root.dataset.afmTheme;
}
else {
  const theme = getAfmTheme(id);
  if (!theme) throw new Error('UNKNOWN_THEME: ' + id);
  const allKeys = new Set();
  for (const t of AFM_THEMES) for (const k of Object.keys(t.variables)) allKeys.add(k);
  for (const k of allKeys) root.style.removeProperty(k);
  root.classList.toggle('dark', theme.baseTheme === 'dark');
  for (const [k, v] of Object.entries(theme.variables)) root.style.setProperty(k, v);
  root.dataset.afmTheme = id;
}

const swatches = document.getElementById('token-swatches');
if (!swatches) throw new Error('NO_SWATCH_CONTAINER');
for (const name of contract.requiredColorTokens) {
  const div = document.createElement('div');
  div.className = 'token-swatch';
  div.dataset.token = name;
  div.style.background = `hsl(var(${name}))`;
  div.title = name;
  swatches.appendChild(div);
}
```

- [ ] **Step 4: 写 surface/index.html（类名全部按盘上 afm-themes.css 真实选择器）**

Create `e2e-visual/surface/index.html`:
```html
<!doctype html>
<html lang="en" data-afm-theme="afm-warm-light">
<head>
  <meta charset="utf-8">
  <title>AFM theme surface</title>
  <link rel="stylesheet" href="/dist/bundle.css">
  <style>
    body { margin: 0; }
    .surface-row { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; padding: 4px 8px; }
    .surface-grid { display: flex; flex-wrap: wrap; gap: 8px; padding: 4px 8px; }
    .surface-list { display: flex; flex-direction: column; gap: 2px; padding: 4px 8px; }
    #token-swatches { display: flex; flex-wrap: wrap; gap: 4px; padding: 8px; }
    .token-swatch { width: 32px; height: 32px; }
  </style>
</head>
<body>
<div class="app-layout">
  <nav class="nav-sidebar" data-e2e-root="nav-sidebar">
    <button class="nav-sidebar-item" is-active="true" aria-label="Navigator">
      <svg class="nav-sidebar-item-icon" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg>
    </button>
    <button class="nav-sidebar-item" aria-label="Settings">
      <svg class="nav-sidebar-item-icon" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg>
    </button>
    <div class="nav-sidebar-drive">
      <svg class="nav-sidebar-drive-icon" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg>
      <span class="nav-sidebar-drive-label">C:</span>
    </div>
    <button class="nav-sidebar-drive nav-sidebar-drive--add" aria-label="Add drive">+</button>
  </nav>
  <main>
    <div class="surface-row">
      <button class="tab" is-active="true" aria-label="Tab one">Tab 1</button>
      <button class="tab" aria-label="Tab two">Tab 2</button>
      <button class="tab" aria-label="Tab three">Tab 3</button>
    </div>
    <div class="quick-access-panel__section-title">Quick access</div>
    <div class="file-browser-grid-section-bar">Files</div>
    <div class="surface-grid">
      <div class="file-browser-grid-card"><svg class="file-browser-grid-card__icon file-browser-grid-card__icon--folder" aria-hidden="true" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg><span>Folder 1</span></div>
      <div class="file-browser-grid-card"><svg class="file-browser-grid-card__icon" aria-hidden="true" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg><span>Item 2</span></div>
      <div class="file-browser-grid-card"><svg class="file-browser-grid-card__icon" aria-hidden="true" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg><span>Item 3</span></div>
      <div class="file-browser-grid-card"><svg class="file-browser-grid-card__icon" aria-hidden="true" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg><span>Item 4</span></div>
      <div class="file-browser-grid-card"><svg class="file-browser-grid-card__icon file-browser-grid-card__icon--folder" aria-hidden="true" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg><span>Folder 5</span></div>
      <div class="file-browser-grid-card"><svg class="file-browser-grid-card__icon" aria-hidden="true" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg><span>Item 6</span></div>
      <div class="file-browser-grid-card"><svg class="file-browser-grid-card__icon" aria-hidden="true" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg><span>Item 7</span></div>
      <div class="file-browser-grid-card"><svg class="file-browser-grid-card__icon" aria-hidden="true" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg><span>Item 8</span></div>
    </div>
    <div class="file-browser-list-view__header-container">
      <div class="file-browser-list-view__header-layout">
        <div class="file-browser-list-view__header">Name</div>
        <div class="file-browser-list-view__header-columns-actions"></div>
      </div>
    </div>
    <div class="surface-list">
      <div class="file-browser-list-view__entry"><svg class="file-browser-list-view__entry-icon file-browser-list-view__entry-icon--folder" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg><span>Folder 1</span></div>
      <div class="file-browser-list-view__entry"><svg class="file-browser-list-view__entry-icon" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg><span>Item 2</span></div>
      <div class="file-browser-list-view__entry"><svg class="file-browser-list-view__entry-icon" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg><span>Item 3</span></div>
      <div class="file-browser-list-view__entry"><svg class="file-browser-list-view__entry-icon" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg><span>Item 4</span></div>
      <div class="file-browser-list-view__entry"><svg class="file-browser-list-view__entry-icon file-browser-list-view__entry-icon--folder" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg><span>Folder 5</span></div>
      <div class="file-browser-list-view__entry"><svg class="file-browser-list-view__entry-icon" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg><span>Item 6</span></div>
      <div class="file-browser-list-view__entry"><svg class="file-browser-list-view__entry-icon" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg><span>Item 7</span></div>
      <div class="file-browser-list-view__entry"><svg class="file-browser-list-view__entry-icon" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg><span>Item 8</span></div>
    </div>
    <div class="file-tree-row file-tree-row--selected">
      <svg class="file-tree-row__chevron" aria-hidden="true" viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor"><path d="M9 6l6 6-6 6"/></svg>
      <svg class="file-tree-row__icon" aria-hidden="true" viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg>
      <span class="file-tree-row__name">Selected folder</span>
    </div>
    <div class="file-tree-row">
      <svg class="file-tree-row__chevron" aria-hidden="true" viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor"><path d="M9 6l6 6-6 6"/></svg>
      <svg class="file-tree-row__icon" aria-hidden="true" viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg>
      <span class="file-tree-row__name">Folder</span>
    </div>
    <div class="file-browser-status-bar">16 items</div>
    <div class="info-panel-header__name">report.pdf</div>
    <div class="surface-row">
      <button class="navigator-toolbar-actions__button navigator-toolbar-actions__button--active" aria-label="Tree view active"><svg class="navigator-toolbar-actions__icon navigator-toolbar-actions__icon--tree" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="navigator-toolbar-actions__button navigator-toolbar-actions__button--active" aria-label="Info panel active"><svg class="navigator-toolbar-actions__icon navigator-toolbar-actions__icon--info" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="navigator-toolbar-actions__button" aria-label="Split"><svg class="navigator-toolbar-actions__icon navigator-toolbar-actions__icon--split" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="navigator-toolbar-actions__button" aria-label="Compare"><svg class="navigator-toolbar-actions__icon navigator-toolbar-actions__icon--compare" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="navigator-toolbar-actions__button" aria-label="More"><svg class="navigator-toolbar-actions__icon navigator-toolbar-actions__icon--more" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="file-browser-toolbar-nav-buttons__button" aria-label="Back"><svg class="file-browser-toolbar-nav-buttons__icon file-browser-toolbar-nav-buttons__icon--nav" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="file-browser-toolbar-nav-buttons__button" aria-label="Location"><svg class="file-browser-toolbar-nav-buttons__icon file-browser-toolbar-nav-buttons__icon--location" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="file-browser-toolbar-nav-buttons__button" aria-label="Refresh"><svg class="file-browser-toolbar-nav-buttons__icon file-browser-toolbar-nav-buttons__icon--refresh" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="file-browser-toolbar-nav-buttons__button" aria-label="View"><svg class="file-browser-toolbar-nav-buttons__icon file-browser-toolbar-nav-buttons__icon--view" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="file-browser-toolbar-nav-buttons__button" aria-label="Thumbnail"><svg class="file-browser-toolbar-nav-buttons__icon file-browser-toolbar-nav-buttons__icon--thumbnail" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="file-browser-toolbar-nav-buttons__button" aria-label="Nav more"><svg class="file-browser-toolbar-nav-buttons__icon file-browser-toolbar-nav-buttons__icon--more" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="file-browser-toolbar-swap-panes-button" aria-label="Swap panes"><svg class="file-browser-toolbar-swap-panes-button__icon--split" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="file-browser-toolbar-sync-browsing-button file-browser-toolbar-sync-browsing-button--active" aria-label="Sync browsing"><svg class="file-browser-toolbar-sync-browsing-button__icon--split" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="extensions-toolbar-actions__button" aria-label="Extensions"><svg class="extensions-toolbar-actions__icon--extension" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="settings-search-toolbar-button" aria-label="Search settings"><svg class="settings-search-toolbar-button__icon--search" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="file-browser-toolbar-create-button" aria-label="Create"><svg class="file-browser-toolbar-create-button__icon--create" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <div class="file-browser-toolbar-filter">
        <button class="file-browser-toolbar-filter__button file-browser-toolbar-filter__button--active" aria-label="Filter active"><svg class="file-browser-toolbar-filter__icon--filter" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      </div>
      <button class="lan-share-toolbar-button__trigger lan-share-toolbar-button__trigger--active" aria-label="LAN share active"><svg class="lan-share-toolbar-button__icon" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="lan-share-toolbar-button__trigger" aria-label="LAN share"><svg class="lan-share-toolbar-button__icon" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="status-center-toolbar-button" aria-label="Status center active"><svg class="status-center-toolbar-button__icon status-center-toolbar-button__icon--active" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
      <button class="status-center-toolbar-button" aria-label="Status center"><svg class="status-center-toolbar-button__icon" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"><path d="M3 6h18M3 12h18M3 18h18"/></svg></button>
    </div>
    <div id="token-swatches"></div>
  </main>
</div>
<script src="/dist/bundle.js"></script>
</body>
</html>
```
markup 依据（盘上 afm-themes.css 已全文核实）：grid/list 各 8 项独占容器，nth-child 位置 1-8 覆盖 `(4n + 2)/(4n + 3)/(4n)` 三条 vivid 规则；`is-active` 是**属性态**（`[is-active='true']` / `:not([is-active="true"])`），不是类；nav-buttons 图标是**复合双类**（基类+修饰类）；激活态规则需要 `--active` 祖先（navigator/sync-browsing/filter/lan-share）；`.app-layout` 与 `body` 承载暖纸衬线规则；树行含 chevron svg 供 `svg:not(.file-tree-row__chevron)` 鉴别。若覆盖鉴别器仍报 missing，read afm-themes.css 对应段补 markup，迭代至 missing=[]（Step 8 程序）。

- [ ] **Step 5: 写 surface/build-surface.mjs 并跑通**

Create `e2e-visual/surface/build-surface.mjs`:
```js
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(fileURLToPath(new URL('../..', import.meta.url)));
const require = createRequire(path.join(ROOT, 'package.json'));
const esbuild = require('esbuild');

const outFile = path.join(ROOT, 'e2e-visual', 'surface', 'dist', 'bundle.js');

try {
  esbuild.buildSync({
    entryPoints: [path.join(ROOT, 'e2e-visual', 'surface', 'main.js')],
    bundle: true,
    format: 'iife',
    outfile: outFile,
    loader: {
      '.png': 'file',
      '.svg': 'file',
      '.woff': 'file',
      '.woff2': 'file',
      '.ttf': 'file',
    },
    assetNames: 'assets/[name]',
    logLevel: 'silent',
  });
}
catch (err) {
  console.error('SURFACE_BUILD_FAIL', err && err.message ? err.message : err);
  process.exit(1);
}

console.log('SURFACE_BUILD_OK bytes=' + fs.statSync(outFile).size);
```
（`write: true` 默认时 `outputFiles` 为 undefined，bytes 一律用 `fs.statSync`；CSS import 自动分离出 `dist/bundle.css`。）

Run:
```powershell
node F:\soft\00selfmade\filemanager\sigma-file-manager\e2e-visual\surface\build-surface.mjs
```
Expected: `SURFACE_BUILD_OK bytes=<N>`，`dist/bundle.js` + `dist/bundle.css` 生成。若 `SURFACE_BUILD_FAIL`：read `src/modules/themes/afm-themes.ts` 1-90 行核实 head imports——`import type` 会被 esbuild 自动消除；若存在 vue/pinia **值导入**，把包名与行号记 scratch `surface-build-fail.txt` 并停下报告（不静默改源文件、不复制常量破坏单一源）。

- [ ] **Step 6: 写 theme-matrix.spec.ts（覆盖鉴别器 + 矩阵 + axe）**

Create `e2e-visual/theme-matrix.spec.ts`:
```ts
import { test, expect } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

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
  '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.json': 'application/json',
  '.png': 'image/png', '.svg': 'image/svg+xml', '.woff': 'font/woff', '.woff2': 'font/woff2', '.ttf': 'font/ttf',
};

test.beforeAll(() => {
  execFileSync(process.execPath, [path.join(SURFACE, 'build-surface.mjs')], { cwd: ROOT, stdio: 'inherit' });
  fs.mkdirSync(BASELINES, { recursive: true });
});

test.beforeEach(async ({ page }) => {
  await page.route('**/*', (route) => {
    const url = new URL(route.request().url());
    const pathname = url.pathname === '/' ? '/index.html' : url.pathname;
    const file = path.join(SURFACE, pathname);
    if (fs.existsSync(file) && fs.statSync(file).isFile()) {
      const ext = path.extname(file).toLowerCase();
      route.fulfill({ status: 200, contentType: MIME[ext] || 'application/octet-stream', body: fs.readFileSync(file) });
    } else {
      route.fulfill({ status: 404, contentType: 'text/plain', body: 'not found' });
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
    await page.evaluate(async () => { await document.fonts.ready; });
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
  });
}

test('axe: naming rules have no serious/critical violations', async ({ page }) => {
  await page.goto('/?afm-theme=afm-warm-light');
  const results = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
  const namingIds = ['button-name', 'link-name', 'input-button-name', 'aria-command-name', 'label'];
  const naming = results.violations.filter((v) => namingIds.includes(v.id) && (v.impact === 'serious' || v.impact === 'critical'));
  expect(naming).toEqual([]);
});
```
（覆盖鉴别器是文件内第一个 test，`workers: 1` 保证先跑；先剥 CSS 注释再匹配，单引号属性前缀已被 `[^\]]*` 覆盖；剥前导组合器防 `> .foo` 非法 locator；`document.fonts.ready` 用 async 块内 await，避免 FontFaceSet 序列化问题。）

- [ ] **Step 7: 写入库版 playwright.config.ts**

Create `e2e-visual/playwright.config.ts`:
```ts
import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: '.',
  testMatch: 'theme-matrix.spec.ts',
  workers: 1,
  use: {
    baseURL: 'http://surface.local',
    channel: 'msedge',
    viewport: { width: 1440, height: 900 },
  },
});
```
（无 webServer：`page.route('**/*')` 拦截全部请求从磁盘 fulfill，baseURL 主机不会被真正访问。Windows 路径一律 `fileURLToPath`，不用 `URL.pathname`。）

- [ ] **Step 8: 首跑生成基线 + 复跑比对 + 负探针（100×100 块）**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
Push-Location $repo
$env:AFM_VISUAL_UPDATE = '1'
npx playwright test --config e2e-visual/playwright.config.ts
$env:AFM_VISUAL_UPDATE = ''
npx playwright test --config e2e-visual/playwright.config.ts
Pop-Location
```
Expected: 首跑 8 passed（1 覆盖 + 6 矩阵 + 1 axe），`e2e-visual/baselines/` 写出 6 张 PNG；二跑 8 passed（逐像素比对）。覆盖 test missing 非空→read afm-themes.css 对应段，往 surface/index.html 补 markup，重跑至 missing=[]。

负探针（单像素翻转无判别力，禁用；改 100×100 块 RGB 各 +128 mod 256）：
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
Push-Location $repo
node -e "const fs=require('fs');const {PNG}=require('pngjs');const p='e2e-visual/baselines/afm-warm-light.png';const png=PNG.sync.read(fs.readFileSync(p));for(let y=10;y<110;y++){for(let x=10;x<110;x++){const i=(png.width*y+x)<<2;png.data[i]=(png.data[i]+128)%256;png.data[i+1]=(png.data[i+1]+128)%256;png.data[i+2]=(png.data[i+2]+128)%256;}}fs.writeFileSync(p,PNG.sync.write(png));console.log('BLOCK_SHIFTED');"
npx playwright test --config e2e-visual/playwright.config.ts
'NEG_EXIT=' + $LASTEXITCODE
$env:AFM_VISUAL_UPDATE = '1'
npx playwright test --config e2e-visual/playwright.config.ts
$env:AFM_VISUAL_UPDATE = ''
npx playwright test --config e2e-visual/playwright.config.ts
'POS_EXIT=' + $LASTEXITCODE
Pop-Location
```
Expected: `BLOCK_SHIFTED`；`NEG_EXIT=1`（10000 像素远超 0.1% 容差，每通道 delta 128 超 threshold 0.1）；重生成基线后 `POS_EXIT=0`。

- [ ] **Step 9: ts 编译范围与 gitignore 核查**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
npm --prefix $repo run ts
git -C $repo status --porcelain -uall -- e2e-visual/
```
Expected: ts 绿。若 vue-tsc 把 e2e-visual 收进编译报错→read 根 `tsconfig*.json`，在对应 exclude 数组加 `"e2e-visual"`，重跑至绿（改动并入 Step 10 commit）。status 中 `surface/dist/` 不列出（已被 .gitignore 覆盖）；若列出→`.gitignore` 加一行 `e2e-visual/surface/dist/`（并入 commit）。`baselines/*.png` 未跟踪属预期（Task 18 提交）。

- [ ] **Step 10: commit harness**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add e2e-visual/playwright.config.ts e2e-visual/theme-matrix.spec.ts e2e-visual/surface/index.html e2e-visual/surface/main.js e2e-visual/surface/build-surface.mjs package.json package-lock.json
git -C $repo commit -m "test(visual): add Playwright theme matrix baseline harness"
```
（tsconfig / .gitignore 若有改动，逐路径 `git -C $repo add <该文件>` 并入本 commit。）
Expected: 提交成功；surface harness 入库，主题矩阵基线可生成（基线 PNG 由 Task 18 提交）。

---

## Task 17: B4 WebView 层 — PrintWindow 取帧、真机主题基线与 axe 门禁

**Files:**
- Create: `e2e-webdriver/test/helpers/print-window.js`
- Create: `e2e-webdriver/test/helpers/print-window.ps1`
- Create: `e2e-webdriver/test/specs/visual-baseline.e2e.js`
- Create: `.superpowers/sdd/build-debug-b1.cmd`（repo 级构建 wrapper，与 build-fb4.cmd 同目录；不入库，脚本本体纯 ASCII）
- Create: `docs/brand/axe-report.json`（spec 运行生成，入库）
- Modify: `e2e-webdriver/package.json`、`e2e-webdriver/package-lock.json`（devDependencies 增 `pixelmatch@5.3.0`、`pngjs`、`axe-core`）
- Modify（仅当需要）: `.gitignore`（增 `e2e-webdriver/test/baselines/*.current.png`）
- Test: `e2e-webdriver/test/specs/visual-baseline.e2e.js`（6 测试：5 主题帧 + 1 axe）
- 临时（尝试结束即删，不入库）: `e2e-webdriver/test/specs/_probe-settings.e2e.js`
- 产物（不入库）: `e2e-webdriver/test/baselines/*.current.png`；`reports/build-debug-b1.log`；`reports/page-source-dump.html`（仅 SETTINGS_NAV_NOT_FOUND 失败时）；基线 PNG `e2e-webdriver/test/baselines/*.png` ×5 由 Task 18 提交
- scratch: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\locale-probe.txt`、`F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\probe-settings.png`、`F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\probe-page-source.html`、`F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\settings-selectors.txt`

**Interfaces:**
- Consumes: Task 16 的环境变量 `AFM_VISUAL_UPDATE=1`（同名同义：重生成基线）；`e2e-webdriver/test/helpers/main-window.js` 的 `focusWindowThatContainsMainSidebar()`、`dismissChangelogDialogIfShown()`；`src/localization/messages/en.json`、`ch.json`（主题显示名键路径 `settings.homeBannerEffects.theme.afmThemes.{warmLight,warmDark,vividLight,coolLight}` 与 dark 键双路径）；Task 0 scratch `capture-frame.ps1` 的 Default 桌面校验 + PrintWindow(hwnd,hdc,2) 取帧方案（本任务 print-window.ps1 逐字重复其全文）。
- Produces: `captureFrame(outPath) -> string`（成功返回 ps1 stdout trim；失败 throw `PRINT_WINDOW_FAIL: <stdout+stderr>`）；真机基线 `e2e-webdriver/test/baselines/{afm-warm-light,afm-warm-dark,afm-vivid-light,afm-cool-light,dark}.png` ×5（Task 18 提交）；`docs/brand/axe-report.json`（axe 全量 violations，JSON 2 空格缩进 + 尾换行）。

**Global Constraints 适用:** 取帧先确认 Default 桌面（影刀虚拟桌面拒绝，throw NOT_DEFAULT_DESKTOP）；PrintWindow(hwnd,hdc,2) 优先于 CopyFromScreen；新增依赖仅 devDependencies，pixelmatch 钉 5.3.0（6+/7+ ESM-only，CJS require 载不了）；零视觉差异为主线（基线记录现状，不静默改观感）；`*.current.png` 永不入库；`registry.ts`/`use-theme.ts` 零改动；版本号保持 4.0.6。

- [ ] **Step 1: 确认 e2e-webdriver 模块系统并安装依赖**

先用 read 工具读 `e2e-webdriver/package.json`：确认无 `"type": "module"`（CJS 假定成立，本任务 spec/helpers 全部用 require）。若发现 `"type": "module"`，本任务所有 require 改 `createRequire(import.meta.url)` 桥，并把该决定记入 scratch `settings-selectors.txt`。

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
Push-Location (Join-Path $repo 'e2e-webdriver')
npm i -D pixelmatch@5.3.0 pngjs axe-core
Pop-Location
```
Expected: 安装成功；`npm --prefix e2e-webdriver pkg get devDependencies.pixelmatch` 回读为 5.3.0；pngjs、axe-core 进入 e2e-webdriver/package.json devDependencies。

- [ ] **Step 2: Create print-window.js（CJS 包装）**

Create `e2e-webdriver/test/helpers/print-window.js`（spawnSync 调 Windows PowerShell 5.1 跑 ps1——System.Drawing 在 5.1 可用，不用 pwsh）:

```javascript
const { spawnSync } = require('node:child_process');
const path = require('node:path');

function captureFrame(outPath) {
  const r = spawnSync(
    'powershell',
    ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', path.join(__dirname, 'print-window.ps1'), '-OutPath', outPath],
    { encoding: 'utf8' }
  );
  if (r.status !== 0) {
    throw new Error('PRINT_WINDOW_FAIL: ' + (r.stdout || '') + (r.stderr || ''));
  }
  return r.stdout.trim();
}

module.exports = { captureFrame };
```

- [ ] **Step 3: Create print-window.ps1（逐字重复 Task 0 capture-frame.ps1 全文）**

Create `e2e-webdriver/test/helpers/print-window.ps1`（内容与 Task 0 的 `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\capture-frame.ps1` 逐字相同，参数名 `$OutPath` 不变；入库版，本体纯 ASCII）:

```powershell
param([Parameter(Mandatory=$true)][string]$OutPath)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public class WinCap {
  [StructLayout(LayoutKind.Sequential)]
  public struct RECT { public int Left; public int Top; public int Right; public int Bottom; }
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdc, uint flags);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
  [DllImport("user32.dll")] public static extern IntPtr GetThreadDesktop(uint tid);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern bool GetUserObjectInformationW(IntPtr hObj, int index, StringBuilder info, uint len, out uint needed);
  [DllImport("kernel32.dll")] public static extern uint GetCurrentThreadId();
}
"@
Add-Type -AssemblyName System.Drawing
$desk = [WinCap]::GetThreadDesktop([WinCap]::GetCurrentThreadId())
$sb = New-Object System.Text.StringBuilder 256
$need = 0
[void][WinCap]::GetUserObjectInformationW($desk, 2, $sb, 256, [ref]$need)
$deskName = $sb.ToString()
if ($deskName -notmatch 'Default') { throw "NOT_DEFAULT_DESKTOP: $deskName" }
$proc = Get-Process -Name 'alpha-file-manager' -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
if (-not $proc) { throw 'NO_MAIN_WINDOW' }
$hwnd = $proc.MainWindowHandle
$rect = New-Object WinCap+RECT
[void][WinCap]::GetWindowRect($hwnd, [ref]$rect)
$w = $rect.Right - $rect.Left
$h = $rect.Bottom - $rect.Top
if ($w -le 0 -or $h -le 0) { throw "BAD_RECT: ${w}x${h}" }
$bmp = New-Object System.Drawing.Bitmap $w, $h
$gfx = [System.Drawing.Graphics]::FromImage($bmp)
$hdc = $gfx.GetHdc()
$ok = [WinCap]::PrintWindow($hwnd, $hdc, 2)
$gfx.ReleaseHdc()
$gfx.Dispose()
if (-not $ok) { $bmp.Dispose(); throw 'PRINTWINDOW_FAILED' }
$dir = Split-Path -Parent $OutPath
if (-not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
$bmp.Save($OutPath, [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()
"FRAME_OK path=$OutPath w=$w h=$h desktop=$deskName"
```

- [ ] **Step 4: 离线 locale 探针（定稿 dark 键路径）**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
node -e "const en=require(process.argv[1]+'/src/localization/messages/en.json');const dig=(o,p)=>p.split('.').reduce((a,k)=>(a==null?a:a[k]),o);console.log('A='+dig(en,'settings.homeBannerEffects.themeTypeRadio.dark'));console.log('B='+dig(en,'settings.homeBannerEffects.theme.themeTypeRadio.dark'));console.log('AFM='+JSON.stringify(Object.keys(dig(en,'settings.homeBannerEffects.theme.afmThemes')||{})));" $repo
```
Expected: A 与 B 恰一个非 undefined（该路径即定稿 dark 显示名键）；AFM 含 warmLight/warmDark/vividLight/coolLight。把三行输出原样写入 scratch `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\locale-probe.txt` 并追加一行 `LOCALE_PROBE_OK`。（node -e 时 process.argv[1]=首个附加参数 $repo；JS 内无 `$` 字符，PowerShell 双引号安全。）Step 8 的 themeLabel 保留双路径 `??` 回退，不因探针定稿而删。

- [ ] **Step 5: Create 临时设置页探针 spec（定稿导航/主题选择器）**

Create `e2e-webdriver/test/specs/_probe-settings.e2e.js`（临时件，Step 7 结束即删，不入库）:

```javascript
const { browser, $, $$ } = require('@wdio/globals');
const fs = require('node:fs');
const path = require('node:path');
const { focusWindowThatContainsMainSidebar, dismissChangelogDialogIfShown } = require('../helpers/main-window');

const SCRATCH = 'F:/soft/00selfmade/filemanager/.superpowers/sdd/afm-tokens';

describe('settings probe', () => {
  it('dumps nav values and comboboxes', async () => {
    await focusWindowThatContainsMainSidebar();
    await dismissChangelogDialogIfShown();
    const navs = await $$('button.nav-sidebar-item');
    for (const nav of navs) {
      console.log('NAV value=' + (await nav.getAttribute('value')) + ' text=' + (await nav.getText()));
    }
    const settings = await $('button.nav-sidebar-item[value="settings"]');
    if (await settings.isExisting()) {
      await settings.click();
      await browser.pause(1500);
    }
    const combos = await $$('[role="combobox"]');
    console.log('COMBOBOX_COUNT=' + combos.length);
    for (const c of combos) {
      console.log('COMBO text=' + (await c.getText()) + ' aria=' + (await c.getAttribute('aria-label')));
    }
    await browser.saveScreenshot(path.join(SCRATCH, 'probe-settings.png'));
    fs.writeFileSync(path.join(SCRATCH, 'probe-page-source.html'), await browser.getPageSource(), 'utf8');
  });
});
```

- [ ] **Step 6: 预构建 debug 二进制（repo 级 wrapper，后台）**

wdio onPrepare 默认自动跑 `npm run tauri -- build --debug --no-bundle`，在本机损坏的 stable Rust 上会失败；必须先用本 wrapper（build-fb4.cmd 同款守护环境）预构建，再以 `SFM_SKIP_TAURI_BUILD_FOR_WEBDRIVER=1` 跑 wdio。

Create `.superpowers/sdd/build-debug-b1.cmd`（repo 级，不入库；脚本本体纯 ASCII——cmd 用 ANSI 代码页读 .cmd，中文会乱码；环境块 setlocal→preflight ok→preflight-only 分支与 build-fb4.cmd 逐字相同，只换头部注释与尾部 log 名/构建命令；npm 用 `call` 保证 npm.cmd 返回后 RC 行仍执行）:

```bat
REM Build debug binary + dist for the WebView visual baseline (Task 17).
REM Same guarded environment as build-fb4.cmd: the broken stable Rust std is
REM a metadata stub, so pin the healthy 1.90.0 toolchain and preflight it.
REM Dead path lesson: "1.90.0-x86_64-msvc" does not exist; use the full triple.
REM Pure ASCII only: cmd reads .cmd files in the ANSI code page.
REM Log goes to a file because piping kills the process tree on timeout.
setlocal

set "RUST_TC=1.90.0-x86_64-pc-windows-msvc"
set "RUST_BIN=C:\Users\Duanyi\.rustup\toolchains\%RUST_TC%\bin"

call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul 2>&1
if errorlevel 1 (
  echo [build] vcvars64 failed
  exit /b 1
)

if not exist "%RUST_BIN%\cargo.exe" (
  echo [build] rust toolchain missing: %RUST_BIN%
  echo [build] list available: dir /b "%USERPROFILE%\.rustup\toolchains"
  exit /b 2
)

set "PATH=%RUST_BIN%;%PATH%"
set "RUSTUP_TOOLCHAIN=%RUST_TC%"

echo [build] cargo:
cargo --version
echo [build] rustc:
rustc --version

REM Preflight: the standard library of a broken toolchain is a metadata stub
REM (libcore-*.rlib only a couple of MB). A healthy one is tens of MB.
set "CORELIB=%USERPROFILE%\.rustup\toolchains\%RUST_TC%\lib\rustlib\x86_64-pc-windows-msvc\lib\libcore-*.rlib"
if not exist "%CORELIB%" (
  echo [build] preflight failed: core lib not found: %CORELIB%
  exit /b 3
)
for %%F in ("%CORELIB%") do (
  if %%~zF LSS 20000000 (
    echo [build] preflight failed: core lib is a metadata stub, size=%%~zF
    echo [build] fix the toolchain, do not build with it
    exit /b 3
  )
)
echo [build] preflight ok

if /i "%~1"=="preflight" (
  echo [build] preflight only, no build
  exit /b 0
)

cd /d "F:\soft\00selfmade\filemanager\sigma-file-manager"
set "LOG=%CD%\reports\build-debug-b1.log"
echo [build] starting tauri debug build, log: %LOG%
call npm run tauri -- build --debug --no-bundle > "%LOG%" 2>&1
set "RC=%ERRORLEVEL%"
echo [build] exit code: %RC%
echo [build] log: %LOG%
exit /b %RC%
```

Run（run_in_background=true；构建慢，早启动丢后台，期间可做 Step 4/5 等不依赖构建产物的工作，不要重复启动同一命令）:
```powershell
& 'F:\soft\00selfmade\filemanager\sigma-file-manager\.superpowers\sdd\build-debug-b1.cmd'
```
Expected: 后台任务启动。输出全重定向进 log，task_output 恒空——读 `F:\soft\00selfmade\filemanager\sigma-file-manager\reports\build-debug-b1.log` 判进度；完成判据 = `src-tauri\target\debug\alpha-file-manager.exe` 与 `dist\index.html` 均存在且 log 尾 `exit code: 0`。

- [ ] **Step 7: 跑设置页探针，定稿三件，删临时 spec**

Run（Step 6 完成判据满足后）:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
Push-Location $repo
$env:SFM_SKIP_TAURI_BUILD_FOR_WEBDRIVER = '1'
npm run test --prefix e2e-webdriver -- --spec ./test/specs/_probe-settings.e2e.js
Pop-Location
```
Expected: 探针 spec 通过；console 输出 NAV value/text 清单、COMBOBOX_COUNT 与每个 COMBO 的 text/aria-label；scratch 出现 probe-settings.png 与 probe-page-source.html。（`--spec` 限定单文件——wdio.conf.js 的 specs 是全量 glob `./test/specs/**/*.js`，不限定会跑全套引入无关失败；`SFM_SKIP_TAURI_BUILD_FOR_WEBDRIVER=1` 跳过 onPrepare 自动构建，但要求 debug exe 与 dist/index.html 已存在。）

随后用 read 工具查看 probe-settings.png 与 probe-page-source.html，定稿三件写入 scratch `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\settings-selectors.txt`：
1. SETTINGS_NAV_SELECTOR：NAV 清单中设置项的实际 value（若不是 `settings`，订正 Step 8 的常量）；
2. dark 显示名键路径（与 Step 4 locale-probe.txt 互证）；
3. 主题 combobox 唯一识别：若 COMBOBOX_COUNT > 1，按 aria-label/text 定位主题那个，把 Step 8 的 `$('[role="combobox"]')` 订正为唯一选择器。

Run（删临时探针 spec，可恢复删除）:
```powershell
rm -- "F:\soft\00selfmade\filemanager\sigma-file-manager\e2e-webdriver\test\specs\_probe-settings.e2e.js"
```
Expected: 临时件已删，不入库。

- [ ] **Step 8: Create visual-baseline.e2e.js（5 主题取帧 + 像素比对 + axe）**

Create `e2e-webdriver/test/specs/visual-baseline.e2e.js`（CJS，mocha bdd；SETTINGS_NAV_SELECTOR 与 combobox 选择器以 Step 7 定稿值为准，下面是待探针确认的默认值；locale 相对路径 specs→test→e2e-webdriver→repo 三层已核实）:

```javascript
const fs = require('node:fs');
const path = require('node:path');
const { browser, $, $$ } = require('@wdio/globals');
const pixelmatch = require('pixelmatch');
const { PNG } = require('pngjs');
const { focusWindowThatContainsMainSidebar, dismissChangelogDialogIfShown } = require('../helpers/main-window');
const { captureFrame } = require('../helpers/print-window');
const en = require('../../../src/localization/messages/en.json');
const ch = require('../../../src/localization/messages/ch.json');

const REPO = path.resolve(__dirname, '..', '..', '..');
const BASELINES = path.join(__dirname, '..', 'baselines');
const UPDATE = process.env.AFM_VISUAL_UPDATE === '1';
// Step 7 探针定稿：若设置项 value 不是 settings，订正此常量。
const SETTINGS_NAV_SELECTOR = 'button.nav-sidebar-item[value="settings"]';
const namingIds = ['button-name', 'link-name', 'input-button-name', 'aria-command-name', 'label'];

const THEMES = [
  { id: 'afm-warm-light', key: 'warmLight' },
  { id: 'afm-warm-dark', key: 'warmDark' },
  { id: 'afm-vivid-light', key: 'vividLight' },
  { id: 'afm-cool-light', key: 'coolLight' },
  { id: 'dark', key: null }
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
  });

  for (const t of THEMES) {
    it('theme ' + t.id + ' matches baseline', async () => {
      const labelEn = themeLabel(en, t);
      const labelCh = themeLabel(ch, t);
      if (!labelEn && !labelCh) {
        throw new Error('LABEL_NOT_FOUND: ' + t.id);
      }
      // Step 7 探针定稿：若 combobox 多于一个，订正为唯一选择器。
      await $('[role="combobox"]').click();
      await browser.pause(500);
      const options = await $$('[role="option"]');
      let target = null;
      for (const opt of options) {
        const text = (await opt.getText()).trim();
        if (text === labelEn || text === labelCh) {
          target = opt;
          break;
        }
      }
      if (!target) {
        throw new Error('OPTION_NOT_FOUND: ' + t.id);
      }
      await target.click();
      await browser.pause(1500);
      const current = path.join(BASELINES, t.id + '.current.png');
      const baseline = path.join(BASELINES, t.id + '.png');
      captureFrame(current);
      if (UPDATE || !fs.existsSync(baseline)) {
        fs.copyFileSync(current, baseline);
        return;
      }
      const a = PNG.sync.read(fs.readFileSync(baseline));
      const b = PNG.sync.read(fs.readFileSync(current));
      if (a.width !== b.width || a.height !== b.height) {
        throw new Error('SIZE_MISMATCH: ' + t.id);
      }
      const diff = pixelmatch(a.data, b.data, null, a.width, a.height, { threshold: 0.1 });
      const ratio = diff / (a.width * a.height);
      if (ratio > 0.001) {
        throw new Error('VISUAL_DIFF: ' + t.id + ' ratio=' + ratio);
      }
      // fix 轮增补（2026-12-08，评审 I1）：threshold 0.1 ⇒ maxDelta≈352，
      // 结构性放过 ≈20/255 级面状配色偏移（vivid↔cool 交叉替换实测 ratio=0.000879 判绿）。
      // 追加逐通道硬差判据：两条判据任一触发即红（helper 见 test/helpers/color-shift.js）。
      const shift = countColorShiftPixels(baseline, current);
      if (shift.shiftPixels >= shift.minShiftPixels) {
        throw new Error('COLOR_SHIFT_DETECTED: ' + t.id + ' shift=' + shift.shiftPixels + ' ratio=' + shift.ratio);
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
    fs.writeFileSync(path.join(REPO, 'docs', 'brand', 'axe-report.json'), JSON.stringify(results.violations, null, 2) + '\n', 'utf8');
    const naming = results.violations
      .filter((v) => namingIds.includes(v.id) && (v.impact === 'serious' || v.impact === 'critical'));
    if (naming.length > 0) {
      throw new Error('AXE_NAMING: ' + naming.map((v) => v.id).join(','));
    }
  });
});
```

- [ ] **Step 9: 首跑写基线，二跑零差异回归**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
Push-Location $repo
$env:SFM_SKIP_TAURI_BUILD_FOR_WEBDRIVER = '1'
$env:AFM_VISUAL_UPDATE = '1'
npm run test --prefix e2e-webdriver -- --spec ./test/specs/visual-baseline.e2e.js
$env:AFM_VISUAL_UPDATE = ''
npm run test --prefix e2e-webdriver -- --spec ./test/specs/visual-baseline.e2e.js
Pop-Location
```
Expected: 首跑 6 passing（5 主题帧 + 1 axe），写出 5 张基线 PNG 与 `docs/brand/axe-report.json`；二跑 6 passing（零视觉差异）。PRINT_WINDOW_FAIL 诊断：stdout 含 NOT_DEFAULT_DESKTOP = 当前在影刀虚拟桌面，须回真实 Default 桌面再重试；NO_MAIN_WINDOW = app 未起或最小化。AXE_NAMING 失败→read axe-report.json 按节点 html 定位 .vue，按 Task 13/14 的载荷+apply 流程程序补名后重跑；非 naming 类违规本任务不修，记数留给 Task 18 入台账。

- [ ] **Step 10: 核查 *.current.png 不入库**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo status --porcelain -uall -- e2e-webdriver/
```
Expected: 输出不列出任何 `*.current.png`（若列出→`.gitignore` 追加一行 `e2e-webdriver/test/baselines/*.current.png`，并入 Step 11 commit）；基线 `.png` 未跟踪属预期（Task 18 提交）；helpers 两件、spec、package.json、package-lock.json 出现为新增/修改。

- [ ] **Step 11: commit WebView 层 harness**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add e2e-webdriver/test/helpers/print-window.js e2e-webdriver/test/helpers/print-window.ps1 e2e-webdriver/test/specs/visual-baseline.e2e.js e2e-webdriver/package.json e2e-webdriver/package-lock.json docs/brand/axe-report.json
git -C $repo commit -m "test(visual): add WebView2 PrintWindow theme baselines and axe gate"
```
（`.gitignore` 若 Step 10 有改动，逐路径 `git -C $repo add .gitignore` 并入本 commit。基线 PNG 由 Task 18 提交；`*.current.png` 永不入库；严禁 git add -A / git add .，排除接力链未提交改动。）
Expected: 提交成功；WebView 层取帧 + axe 门禁入库（基线 PNG 由 Task 18 提交）。

---

### Task 17 fix 轮增补（2026-12-08，评审后追补）

评审 `task-17-review.md` 裁决 `NON-COMPLIANT / FAIL / Critical 0 / Important 3 / Minor 5`，追补三条（权威细则见 workspace `task-17-dispatch.md` §10）：

1. **I1 双判据**：保留 pixelmatch 粗筛（`threshold: 0.1`、`ratio > 0.001`），**另加**逐通道硬差判据——`d = max(|ΔR|,|ΔG|,|ΔB|)`，`shiftPixels = count(d >= minChannelDelta)`，默认 `minChannelDelta=12`、`minShiftPixels=64`，两条判据任一触发即红。理由：threshold 0.1 ⇒ maxDelta≈352，22/255 级面状偏移 YIQ delta≈172，结构性低于阈值 ⇒ `vivid↔cool` 交叉替换旧判据判绿。Task 16 的 `e2e-visual/theme-matrix.spec.ts` 必须同义同步同一组参数。
2. **I3 主题断言**：每个主题用例必须断言 `document.documentElement.getAttribute('data-afm-theme')` 等于期望主题 id，不等抛 `THEME_NOT_APPLIED: …`（原实现只有 `console.log`）。
3. **I2 aria-label 改键**：`src/modules/settings/ui/categories/appearance/drive-card.vue:88` 的 `SelectTrigger` 改用同文件 `:80` 已在用的 `t('settings.uiElements.driveSpaceIndicatorStyle')`。

另订正报告口径（M1 `pwsh -File … -OutFile` → 实为 `powershell … -OutPath`；M2 `WDIO_EXIT=0` → 日志原文 `Runner 0-0 finished with exit code 0`）。

---

## Task 18: B4 收口 — 基线目检、双层复跑、axe 台账与基线提交

**Files:**
- Modify: `package.json`（root，scripts 增 `test:visual`）
- Modify（仅当需要）: `docs/open-items-2026-11-24.md`（axe 非 naming 类 serious/critical 违规追加条目，待用户裁决）
- 提交（Task 16/17 已生成）: 11 张基线 PNG（6 surface + 5 真机，Step 5 逐张列路径）
- scratch: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\baseline-review.txt`

**Interfaces:**
- Consumes: Task 16 的 `e2e-visual/baselines/*.png` ×6 与 `e2e-visual/playwright.config.ts`；Task 17 的 `e2e-webdriver/test/baselines/*.png` ×5、`visual-baseline.e2e.js` 与 `docs/brand/axe-report.json`。
- Produces: root `npm run test:visual` 入口；11 张基线入库；scratch baseline-review.txt（逐张目检结论）；台账 axe 待裁决条目（若有）。

**Global Constraints 适用:** 零视觉差异为主线——基线记录现状；真实缺陷（axe 非 naming 违规）列清单待用户裁决，不静默修观感；品牌钢蓝 #607A87 每主题至少一处（R2，承载 token = `--brand-steel`；surface 落位 = `.file-browser-status-bar` inset 2px 左边线）；基线目录禁整目录 add（会扫进 `*.current.png`），必须逐张列 11 个路径；版本号保持 4.0.6。

- [ ] **Step 1: 接线 test:visual 脚本**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
Push-Location $repo
npm pkg set scripts.test:visual="playwright test --config e2e-visual/playwright.config.ts"
npm pkg get scripts.test:visual
Pop-Location
```
Expected: 回读值与设置值一致（`playwright test --config e2e-visual/playwright.config.ts`）。

- [ ] **Step 2: 逐张目检 11 张基线**

用 read 工具逐张查看以下 11 张 PNG（read 支持图片；路径相对 repo 根）：
- `e2e-visual/baselines/afm-warm-light.png`
- `e2e-visual/baselines/afm-warm-dark.png`
- `e2e-visual/baselines/afm-vivid-light.png`
- `e2e-visual/baselines/afm-cool-light.png`
- `e2e-visual/baselines/light.png`
- `e2e-visual/baselines/dark.png`
- `e2e-webdriver/test/baselines/afm-warm-light.png`
- `e2e-webdriver/test/baselines/afm-warm-dark.png`
- `e2e-webdriver/test/baselines/afm-vivid-light.png`
- `e2e-webdriver/test/baselines/afm-cool-light.png`
- `e2e-webdriver/test/baselines/dark.png`

每张过三判据：① 品牌钢蓝（#607A87）至少出现一处（R2；承载 token = `--brand-steel`；surface 层落位是 `.file-browser-status-bar` 的 inset 2px 左边线，真机层看状态栏左缘；base 两主题的钢蓝落位仍未冻结，本批不签认 base 两主题已渲染钢蓝）；② 色板跨主题有差（warm-light/warm-dark/vivid-light/cool-light 不应雷同）；③ 无白屏/黑屏/字体回退异常（衬线栈应渲染 Noto Serif SC，而非宋体回退）。逐张结论写入 scratch `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\baseline-review.txt`。任何异常→定位修复后按对应层的 `AFM_VISUAL_UPDATE=1` 流程重生成该基线并重新目检；不提交异常基线。

- [ ] **Step 3: 双层基线回归复跑**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
npm --prefix $repo run test:visual
Push-Location $repo
$env:SFM_SKIP_TAURI_BUILD_FOR_WEBDRIVER = '1'
$env:AFM_VISUAL_UPDATE = ''
npm run test --prefix e2e-webdriver -- --spec ./test/specs/visual-baseline.e2e.js
Pop-Location
```
Expected: Playwright 8 passed（1 覆盖鉴别器 + 6 主题矩阵 + 1 axe）；WebDriver 6 passing（5 帧 + 1 axe）。任何红→先修再复跑，不带红进入提交。

- [ ] **Step 4: axe 非 naming 违规入台账（待用户裁决）**

用 read 工具读 `docs/brand/axe-report.json`：筛出 id 不在 namingIds（button-name/link-name/input-button-name/aria-command-name/label）内的 serious/critical 违规（如 color-contrast）。若有：用 edit 工具在 `docs/open-items-2026-11-24.md` 追加条目——编号续现有最大、状态=待用户裁决、附规则 id、节点数、示例节点 html；不静默修观感类违规（零视觉差异主线）。若无：跳过本步。

- [ ] **Step 5: 逐张 commit 11 张基线 + test:visual**

逐路径 add（禁整目录 add `e2e-visual/baselines/` 或 `e2e-webdriver/test/baselines/`——会扫进 `*.current.png`）。Step 4 若改了 `docs/open-items-2026-11-24.md`，再跑 `git -C $repo add docs/open-items-2026-11-24.md` 并入本 commit。

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add e2e-visual/baselines/afm-warm-light.png e2e-visual/baselines/afm-warm-dark.png e2e-visual/baselines/afm-vivid-light.png e2e-visual/baselines/afm-cool-light.png e2e-visual/baselines/light.png e2e-visual/baselines/dark.png
git -C $repo add e2e-webdriver/test/baselines/afm-warm-light.png e2e-webdriver/test/baselines/afm-warm-dark.png e2e-webdriver/test/baselines/afm-vivid-light.png e2e-webdriver/test/baselines/afm-cool-light.png e2e-webdriver/test/baselines/dark.png
git -C $repo add package.json
git -C $repo commit -m "test(visual): commit theme baselines and wire test:visual script"
```
Expected: 提交成功；11 张基线入库，B4（Tasks 16-18）收口。

---

## Task 19: 收口 — check 十道、打包安装真机验收、零差异终判与 handoff

**Files:**
- Create: `docs/handoff-2026-12-03-ui-tokens-theme-unification.md`
- Modify: `docs/open-items-2026-11-24.md`（追加收口条目）
- Modify（仅当需要）: `docs/superpowers/specs/2026-12-03-ui-design-tokens-theme-unification-design.md`（§4.1 豁免名单订正，仅当 Task 6 gate3 产出过 exempt-reconcile.txt）
- Create: `.superpowers/sdd/build-close.cmd`（repo 级构建 wrapper，不入库，纯 ASCII）
- scratch: `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\close-build-started.txt`、`F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\close-install.txt`、`F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\uia-check.ps1`
- 产物（不入库）: `release/*.exe`；`reports/build-close.log`；帧目录 `F:\soft\00selfmade\filemanager\.superpowers\sdd\ui-tokens-frames\post\`

**Interfaces:**
- Consumes: Task 0 scratch 的 `capture-frames.mjs`（post 模式）与 Task 8 scratch 的 `compare-frames.mjs`（FRAMES_OK 终判据）；Task 6 的 exempt-reconcile.txt（若存在）；B1-B4 各批 commit sha（`git log --oneline origin/main..HEAD` 盘上回读，不抄记忆/摘要）。
- Produces: check 十道全绿记录；release exe 字节+SHA256；已装 exe mtime/版本核验；FRAMES_OK；UIA_BUTTONS unnamed=0；handoff 文档（七节，自带完整全文）；台账收口条目；一句话接力 prompt（写最终回答正文，不另建文件）。

**Global Constraints 适用:** 对外动作须用户当轮明确授权——本任务不 push、不 tag、不发 GitHub Release、不更新 aiec/winget、不升版本（保持 4.0.6）；本地 commit 属流程内动作；提交逐路径 add、英文标题，排除接力链未提交改动（docs/relay/**、docs/AGENT-RELAY.md、docs/RELAY-*、docs/plan-relay.md、docs/relay.json、reports/**）；取帧确认 Default 桌面；台账数字当场盘上回读；handoff 自带完整全文（新会话无需回翻派工书或摘要）。

- [ ] **Step 1: check 十道全绿**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
npm --prefix $repo run check
```
Expected: 十道全绿（原八道 + verify:tokens + verify:icons）。任何红→先修再复跑，不带红打包。

- [ ] **Step 2: 打包 release exe（后台）**

先写构建开始时间戳（Step 3 已装 exe mtime 核验用；纯 ASCII 内容，Set-Content 安全）:

Run:
```powershell
Set-Content -LiteralPath 'F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\close-build-started.txt' -Value (Get-Date -Format 'o') -Encoding utf8
```
Expected: 时间戳文件写入。

Create `.superpowers/sdd/build-close.cmd`（repo 级，不入库，纯 ASCII；环境块 setlocal→preflight ok→preflight-only 分支与 build-fb4.cmd 逐字相同，只换头部注释与尾部 log 名；构建命令 `npm run tauri:build`，用 `call` 保证 RC 行执行）:

```bat
REM Closeout release build for the UI token unification task (Task 19).
REM Same guarded environment as build-fb4.cmd: pin the healthy 1.90.0
REM toolchain (the broken stable std is a metadata stub) and preflight it.
REM Dead path lesson: "1.90.0-x86_64-msvc" does not exist; use the full triple.
REM Pure ASCII only: cmd reads .cmd files in the ANSI code page.
REM Log goes to a file because piping kills the process tree on timeout.
setlocal

set "RUST_TC=1.90.0-x86_64-pc-windows-msvc"
set "RUST_BIN=C:\Users\Duanyi\.rustup\toolchains\%RUST_TC%\bin"

call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul 2>&1
if errorlevel 1 (
  echo [build] vcvars64 failed
  exit /b 1
)

if not exist "%RUST_BIN%\cargo.exe" (
  echo [build] rust toolchain missing: %RUST_BIN%
  echo [build] list available: dir /b "%USERPROFILE%\.rustup\toolchains"
  exit /b 2
)

set "PATH=%RUST_BIN%;%PATH%"
set "RUSTUP_TOOLCHAIN=%RUST_TC%"

echo [build] cargo:
cargo --version
echo [build] rustc:
rustc --version

REM Preflight: the standard library of a broken toolchain is a metadata stub
REM (libcore-*.rlib only a couple of MB). A healthy one is tens of MB.
set "CORELIB=%USERPROFILE%\.rustup\toolchains\%RUST_TC%\lib\rustlib\x86_64-pc-windows-msvc\lib\libcore-*.rlib"
if not exist "%CORELIB%" (
  echo [build] preflight failed: core lib not found: %CORELIB%
  exit /b 3
)
for %%F in ("%CORELIB%") do (
  if %%~zF LSS 20000000 (
    echo [build] preflight failed: core lib is a metadata stub, size=%%~zF
    echo [build] fix the toolchain, do not build with it
    exit /b 3
  )
)
echo [build] preflight ok

if /i "%~1"=="preflight" (
  echo [build] preflight only, no build
  exit /b 0
)

cd /d "F:\soft\00selfmade\filemanager\sigma-file-manager"
set "LOG=%CD%\reports\build-close.log"
echo [build] starting npm run tauri:build, log: %LOG%
call npm run tauri:build > "%LOG%" 2>&1
set "RC=%ERRORLEVEL%"
echo [build] exit code: %RC%
echo [build] log: %LOG%
exit /b %RC%
```

Run（run_in_background=true；tauri build 很慢，早启动丢后台，期间可做 Step 6 的 spec 订正检查与 Step 7 的 handoff 草稿）:
```powershell
& 'F:\soft\00selfmade\filemanager\sigma-file-manager\.superpowers\sdd\build-close.cmd'
```
Expected: 后台任务启动；输出全重定向进 log，task_output 恒空——读 `F:\soft\00selfmade\filemanager\sigma-file-manager\reports\build-close.log` 判进度；完成判据 = log 尾 `exit code: 0`。

完成后核验 release 目录恰一个 exe 并记录字节+哈希:

Run:
```powershell
$ErrorActionPreference = 'Stop'
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
$exes = @(Get-ChildItem -LiteralPath (Join-Path $repo 'release') -Filter *.exe -File)
if ($exes.Count -ne 1) { throw 'RELEASE_EXE_COUNT_NOT_1' }
'RELEASE_EXE=' + $exes[0].Name
'BYTES=' + $exes[0].Length
'SHA256=' + (Get-FileHash -LiteralPath $exes[0].FullName -Algorithm SHA256).Hash
```
Expected: 不 throw（release 顶层 exe 计数恰 1；≠1 停诊）；输出 exe 名、字节、SHA256，写入 scratch `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\close-install.txt`。版本保持 4.0.6，不升不发布。

- [ ] **Step 3: 静默安装 + 已装 exe 核验**

Run（bash 调用间变量不持久，围栏自包含重新枚举 $exes）:
```powershell
$ErrorActionPreference = 'Stop'
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
$exes = @(Get-ChildItem -LiteralPath (Join-Path $repo 'release') -Filter '*.exe' -File)
if ($exes.Count -ne 1) { throw 'RELEASE_EXE_COUNT_NOT_1' }
$p = Start-Process -FilePath $exes[0].FullName -ArgumentList '/S' -Wait -PassThru
'INSTALL_EXIT=' + $p.ExitCode
```
Expected: INSTALL_EXIT=0 或 2（NSIS 同版本重装返回 2 = 状态未变，均可接受）。

Run（已装 exe 核验——安装器哈希 ≠ 已装 exe 哈希，不比哈希；核 mtime ≥ 构建开始减 5 分钟 + 版本号）:
```powershell
$ErrorActionPreference = 'Stop'
$keys = @(
  'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*',
  'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
  'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'
)
$entry = Get-ItemProperty -Path $keys -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -match 'Alpha File Manager' } | Select-Object -First 1
if (-not $entry) { throw 'INSTALL_ENTRY_NOT_FOUND' }
$dir = $entry.InstallLocation
$exes = @(Get-ChildItem -LiteralPath $dir -Filter 'alpha-file-manager.exe' -File)
if ($exes.Count -ne 1) { $exes = @(Get-ChildItem -LiteralPath $dir -Filter '*.exe' -File) }
if ($exes.Count -ne 1) { throw 'INSTALLED_EXE_AMBIGUOUS' }
$started = [datetime]::Parse((Get-Content -LiteralPath 'F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\close-build-started.txt' -Raw).Trim())
'MTIME_OK=' + ($exes[0].LastWriteTime -ge $started.AddMinutes(-5))
'VERSION_MATCH=' + ($exes[0].VersionInfo.ProductVersion -match '4\.0\.6')
'INSTALLED_EXE=' + $exes[0].FullName
'BYTES=' + $exes[0].Length
'SHA256=' + (Get-FileHash -LiteralPath $exes[0].FullName -Algorithm SHA256).Hash
```
Expected: MTIME_OK=True、VERSION_MATCH=True；输出已装 exe 全路径、字节、SHA256，追加进 scratch close-install.txt。任何 False/throw→停诊（装错包或构建未更新），不进入取帧。

- [ ] **Step 4: post 取帧 + 零视觉差异终判**

Run:
```powershell
node 'F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\capture-frames.mjs' post
node 'F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\compare-frames.mjs'
```
Expected: capture-frames 输出 `FRAMES_DONE mode=post`；compare-frames 输出 `FRAMES_OK`（零视觉差异终判据）。若 Task 0 曾因 CDP 不通降级（只有 current-main.png），compare 同口径 pairs=1；满矩阵缺失记 BLOCKED，由 Task 16/17 基线兜底，不算失败。取帧脚本内置 Default 桌面校验（NOT_DEFAULT_DESKTOP→回真实桌面重试）。

- [ ] **Step 5: UIA 按钮名验收（unnamed=0）**

前提：app 主窗口在跑（Step 4 的 capture-frames 会启动已装 exe；若已关闭，先 `Start-Process` 已装 exe 并等主窗口出现）。可先用 read 工具读 `reports\_probe-uia.ps1` 参考（repo 现存 UIA 探针）。

Create scratch `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\uia-check.ps1`（纯 ASCII）:

```powershell
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$proc = Get-Process -Name 'alpha-file-manager' -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
if (-not $proc) { throw 'NO_MAIN_WINDOW' }
$root = [System.Windows.Automation.AutomationElement]::FromHandle($proc.MainWindowHandle)
$cond = New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)
$buttons = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)
$unnamed = 0
foreach ($b in $buttons) {
  if ([string]::IsNullOrWhiteSpace($b.Current.Name)) { $unnamed++ }
}
"UIA_BUTTONS total=$($buttons.Count) unnamed=$unnamed"
if ($unnamed -gt 0) { exit 1 }
```

Run:
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File 'F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\uia-check.ps1'
'UIA_EXIT=' + $LASTEXITCODE
```
Expected: `UIA_BUTTONS total=N unnamed=0`、UIA_EXIT=0。失败→扩展脚本输出 unnamed 按钮的 ClassName/AutomationId 定位，按 Task 13/14 流程程序补名，重建重装后重跑本步。

- [ ] **Step 6: spec 豁免名单订正（仅当需要）**

检查 scratch `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\exempt-reconcile.txt` 是否存在（Task 6 gate3 计算豁免与契约不符时产出）。若存在：用 read 工具读它与 `src/styles/vars.css` 的 .dark 段，用 edit 工具把 `docs/superpowers/specs/2026-12-03-ui-design-tokens-theme-unification-design.md` §4.1 的豁免名单订正为 DTCG 计算值（契约以计算值为准），单独 commit（不 amend spec 原提交）:

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add docs/superpowers/specs/2026-12-03-ui-design-tokens-theme-unification-design.md
git -C $repo commit -m "docs(brand): reconcile base-dark exemption list with computed contract"
```
Expected: 订正提交成功（仅当发生订正）。exempt-reconcile.txt 不存在则跳过本步。

- [ ] **Step 7: handoff 文档完整落盘**

先盘上回读本任务全部提交清单（不抄记忆/摘要数字）:

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo log --oneline origin/main..HEAD
```
Expected: 列出 spec 之后全部提交（含 B1-B4 各批与收口订正），sha 供 handoff 第 3 节引用。

Create `docs/handoff-2026-12-03-ui-tokens-theme-unification.md`（自带完整全文，新会话无需回翻派工书或摘要；七节）:
1. **背景**：用户五条设计评审意见（token 单一源 / 视觉回归基线 / 图标按钮可访问性 / reka 范式对标不引 Tailwind / 避坑）+ 用户裁决（五条全做、方案 A 构建时单一源运行时通道不动、零视觉差异主线、真实缺陷列清单待裁决）。
2. **目标**：DTCG token 契约收口、六主题统一、图标按钮命名、双层视觉基线、check 十道。
3. **进度**：B1（Tasks 0-8）/ B2（9-11）/ B3（12-15）/ B4（16-18）/ 收口（19）逐批结果与 commit sha 清单（来自上面盘上回读）。
4. **已验证 vs 推断 vs 未验证**三分，各附全路径证据：已验证 = check 十道、TOKENS_VERIFY_OK、FRAMES_OK、UIA unnamed=0、11 张基线、exe 字节+SHA256、安装核验（close-install.txt）；推断 = 未实证部分（如 CDP 注入在已装包的可用性，若 Task 0 降级则如实记）；未验证 = push/发版未做（未授权）、15 语言 en 占位翻译未做、axe 非 naming 违规待裁决。
5. **下阶段计划**：15 语言 iconButton 翻译批次（当前 en 占位）、axe 非 naming 违规用户裁决、push/tag/发版待用户授权。
6. **本轮工具坑**：pixelmatch 钉 5.3.0（6+ ESM-only）；AST 版图标审计（正则版被 '=>' 的 '>' 截断）；NSIS 同版本重装返回 2；后台构建读 log 不读 task_output；安装器哈希 ≠ 已装 exe 哈希；负探针须有判别力（100×100 块 +128 mod 256）；manual:true 绑定机制；surface 类名须按盘上 afm-themes.css 真实选择器；wdio 全量 glob 须 --spec 限定；bash 变量不持久围栏自包含；台账数字当场盘上回读。
7. **关键文件全路径索引**：spec、本计划、token-contract.json、DESIGN.md、夹具、e2e-visual/、e2e-webdriver/test/、scratch 根、帧目录、构建 wrapper、台账。

- [ ] **Step 8: 台账收口条目**

用 edit 工具在 `docs/open-items-2026-11-24.md` 追加收口条目：本任务完成状态、check 十道、FRAMES_OK、UIA unnamed=0、11 张基线入库、exe 字节+SHA256（close-install.txt 盘上回读）、遗留待裁决项（axe 非 naming 违规若有、15 语言翻译）。不碰其他用户侧 OPEN 条目（B-2/B-5/B-6/W-14/W-17/W-18/W-4/W-20 等）。凡进台账的具体值必须当场回读盘上产物，不抄摘要。

- [ ] **Step 9: commit 收口文档 + 回读 + 接力 prompt**

Run:
```powershell
$repo = 'F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $repo add docs/handoff-2026-12-03-ui-tokens-theme-unification.md docs/open-items-2026-11-24.md
git -C $repo commit -m "docs(brand): close out UI token unification with handoff"
'SHA=' + (git -C $repo rev-parse --short HEAD)
'AHEAD_BEHIND=' + (git -C $repo rev-list --left-right --count origin/main...HEAD)
git -C $repo log --oneline origin/main..HEAD
```
Expected: 提交成功；handoff + 台账落盘，收口完成，未 push/tag/发版。AHEAD_BEHIND 回读值记入 handoff 与最终回答（若他会话插入提交致 ahead 超预期，先调查再汇报）。接力 prompt 写最终回答正文（一句话、只给全路径指针引导新会话读 handoff 与本计划，不复述内容、不另建文件）。不 push、不 tag、不发版、不升版本。