// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
//
// FluxFile 跨品牌升级补丁（Task 6）的结构性守卫。
//
// 背景：更名前的产品是 "Alpha File Manager"。旧品牌的卸载注册表键、MANU 键、
// 主程序名、AppData 目录名全部带旧品牌，而 installer.nsi 是**未渲染的 handlebars
// 模板**（{{product_name}} 之类），旧品牌的值没法从模板推导出来，只能在模板里以
// 字面量形式写死 —— 这些字面量因此升级为「受保护的只读常量」，由本文件钉住。
//
// 这些断言不是风格检查，而是跨品牌升级能不能成立的前提：
//   1. 旧品牌的键 / 目录名必须以字面量出现在模板里（模板推导不出来）；
//   2. 备份必须发生在旧卸载器被调用**之前**（旧 AppData 先被清空就备份不到了）；
//   3. 旧注册表键只能在旧卸载器**成功之后**清理（卸载失败要能重试）；
//   4. 安装器里的字面量必须与 Rust 侧 legacy_paths.rs / data_migration.rs 逐字一致
//      （两边各写一份必然漂移，而漂移的后果是「备份了一个空目录」）。
//
// 跨 Task 硬契约（Task 5 已定稿，Task 6 只能适配）：
//   - 备份根：%TEMP%\FluxFileLegacyBackup，子目录顺序 [Roaming, Local]
//   - 旧数据目录名：com.sigma-file-manager.app

import { describe, expect, it } from 'vitest';
import fs from 'node:fs';
import path from 'node:path';

// vitest 的 import.meta.url 不是 file:// URL（ERR_INVALID_URL_SCHEME），
// 所以从 cwd 往上找包含 installer 目录的仓库根，而不是用 import.meta 推导。
function findInstallerDir(): string {
  let dir = process.cwd();

  for (let i = 0; i < 10; i += 1) {
    const candidate = path.join(dir, 'src-tauri', 'installer');

    if (fs.existsSync(path.join(candidate, 'kill-app-tree.ps1'))) {
      return candidate;
    }

    const parent = path.dirname(dir);

    if (parent === dir) break;
    dir = parent;
  }

  throw new Error('找不到 src-tauri/installer 目录（cwd=' + process.cwd() + '）');
}

function countOccurrences(haystack: string, needle: string): number {
  if (!needle) return 0;

  return haystack.split(needle).length - 1;
}

function indexOfAll(haystack: string, needle: string): number[] {
  const out: number[] = [];
  let idx = haystack.indexOf(needle);

  while (idx !== -1) {
    out.push(idx);
    idx = haystack.indexOf(needle, idx + needle.length);
  }

  return out;
}

/** 取出 NSIS 模板里 `!define NAME "value"` 的 value。 */
function defineValue(source: string, name: string): string {
  const match = source.match(new RegExp('!define\\s+' + name + '\\s+"([^"]*)"'));

  return match ? match[1] : '';
}

/** 取出 Rust 里 `pub const NAME: &str = r"value";` 的 value。 */
function rustConst(source: string, name: string): string {
  const match = source.match(new RegExp('pub const ' + name + ': &str =\\s*r?"([^"]*)"'));

  return match ? match[1] : '';
}

const installerDir = findInstallerDir();
const rustDir = path.join(installerDir, '..', 'src');

const template = fs.readFileSync(path.join(installerDir, 'installer.nsi'), 'utf8');
const hooks = fs.readFileSync(path.join(installerDir, 'hooks.nsh'), 'utf8');
const killScript = fs.readFileSync(path.join(installerDir, 'kill-app-tree.ps1'), 'utf8');
const legacyPaths = fs.readFileSync(path.join(rustDir, 'legacy_paths.rs'), 'utf8');
const dataMigration = fs.readFileSync(path.join(rustDir, 'data_migration.rs'), 'utf8');

// 旧品牌的真实值（2026-12-09 在用户机器上实测，不是猜的）。
const LEGACY_UNINSTALL_KEY =
  'Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Alpha File Manager';
const LEGACY_MANU_KEY = 'Software\\kizemo\\Alpha File Manager';
const LEGACY_DATA_DIR = 'com.sigma-file-manager.app';
const LEGACY_PRODUCT = 'Alpha File Manager';
const BACKUP_DIR_NAME = 'FluxFileLegacyBackup';

describe('FluxFile cross-brand upgrade patch', () => {
  it('pins the previous brand identifiers as read-only literals in the template', () => {
    expect(template).toContain('!define LEGACYPRODUCTNAME "Alpha File Manager"');
    expect(template).toContain(
      '!define LEGACYUNINSTKEY "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Alpha File Manager"',
    );
    expect(template).toContain('!define LEGACYMANUPRODUCTKEY "Software\\kizemo\\Alpha File Manager"');
    expect(template).toContain('!define LEGACYDATADIRNAME "com.sigma-file-manager.app"');
    expect(template).toContain('!define LEGACYMAINBINARYNAME "alpha-file-manager.exe"');
    expect(template).toContain('!define LEGACYBACKUPDIRNAME "FluxFileLegacyBackup"');
  });

  it('detects a previous-brand installation from both HKLM and HKCU', () => {
    expect(template).toContain('ReadRegStr $R0 HKLM "${LEGACYUNINSTKEY}" "UninstallString"');
    expect(template).toContain('ReadRegStr $R1 HKCU "${LEGACYUNINSTKEY}" "UninstallString"');
    expect(template).toContain('StrCpy $FluxLegacyInstalled 1');
    expect(template).toContain('Call FluxDetectLegacyInstall');
  });

  it('treats a previous-brand installation as an existing installation', () => {
    // 否则重装页被跳过 -> 旧产品原地留存 -> 机器上出现两个产品、两个数据目录。
    // 判据：只有「当前品牌没装」且「旧品牌也没装」时才中止重装页。
    expect(template).toContain('${AndIf} $FluxLegacyInstalled = 0');
    expect(template).toContain('StrCpy $R0 $FluxLegacyVersion');
  });

  it('uninstalls the previous brand when the current brand is not installed', () => {
    expect(template).toContain('StrCpy $R1 "$FluxLegacyUninstallString"');
    expect(template).toContain('StrCpy $4 "$FluxLegacyInstDir"');
    expect(template).toContain('StrCpy $FluxLegacyUninstalling 1');
  });

  it('backs up the previous profile data before the previous uninstaller runs', () => {
    const backupCallIdx = template.indexOf('Call FluxBackupLegacyAppData');
    const labelIdx = template.indexOf('reinst_uninstall:');
    const execWaitIdx = indexOfAll(template, "ExecWait '$R1' $0");

    expect(backupCallIdx).toBeGreaterThan(-1);
    expect(labelIdx).toBeGreaterThan(-1);
    // 模板里有两处 ExecWait（Wix 分支 / NSIS 分支），旧品牌卸载器是后者。
    expect(execWaitIdx.length).toBeGreaterThanOrEqual(2);

    const legacyExecWaitIdx = execWaitIdx[execWaitIdx.length - 1];

    // 备份调用必须落在「进入卸载分支之后、旧卸载器被调用之前」。
    expect(backupCallIdx).toBeGreaterThan(labelIdx);
    expect(backupCallIdx).toBeLessThan(legacyExecWaitIdx);

    // 备份布局就是跨 Task 硬契约里的那套：%TEMP%\FluxFileLegacyBackup\{Roaming,Local}。
    expect(template).toContain('"$TEMP\\${LEGACYBACKUPDIRNAME}\\Roaming"');
    expect(template).toContain('"$TEMP\\${LEGACYBACKUPDIRNAME}\\Local"');
    expect(template).toContain('robocopy "$APPDATA\\${LEGACYDATADIRNAME}"');
    expect(template).toContain('robocopy "$LOCALAPPDATA\\${LEGACYDATADIRNAME}"');
  });

  it('removes the previous brand registry keys only after the previous uninstaller succeeded', () => {
    const execWaitIdx = indexOfAll(template, "ExecWait '$R1' $0");
    const legacyExecWaitIdx = execWaitIdx[execWaitIdx.length - 1];

    expect(template).toContain('DeleteRegKey HKLM "${LEGACYUNINSTKEY}"');
    expect(template).toContain('DeleteRegKey HKCU "${LEGACYUNINSTKEY}"');
    expect(template).toContain('DeleteRegKey HKLM "${LEGACYMANUPRODUCTKEY}"');
    expect(template).toContain('DeleteRegKey HKCU "${LEGACYMANUPRODUCTKEY}"');

    expect(template.indexOf('DeleteRegKey HKLM "${LEGACYUNINSTKEY}"')).toBeGreaterThan(
      legacyExecWaitIdx,
    );
    expect(template.indexOf('DeleteRegKey HKLM "${LEGACYMANUPRODUCTKEY}"')).toBeGreaterThan(
      legacyExecWaitIdx,
    );
  });

  it('restores the previous install location from the previous brand MANU key', () => {
    const fnIdx = template.indexOf('Function RestorePreviousInstallLocation');
    const body = template.slice(fnIdx, template.indexOf('FunctionEnd', fnIdx));

    expect(body).toContain('${LEGACYMANUPRODUCTKEY}');
    expect(body).toContain('StrCpy $INSTDIR $4');
  });

  it('kills and verifies the renamed main binary', () => {
    expect(killScript).toContain("'fluxfile.exe'");
    expect(killScript).toContain("Join-Path $InstDir 'fluxfile.exe'");
  });

  it('removes the previous brand main binary left over in the install directory', () => {
    expect(hooks).toContain('${FileExists} "$INSTDIR\\${MAINBINARYNAME}.exe"');
    expect(hooks).toContain('Delete "$INSTDIR\\alpha-file-manager.exe"');
  });

  it('keeps the installer literals in sync with the Rust side', () => {
    // Rust 侧的两个旧键常量曾经漏掉反斜杠（成了 "SoftwarekizemoAlpha File Manager"），
    // 安装器与 Rust 各写一份就会漂移 —— 这里逐字钉住。
    expect(rustConst(legacyPaths, 'LEGACY_UNINSTALL_KEY')).toBe(LEGACY_UNINSTALL_KEY);
    expect(rustConst(legacyPaths, 'LEGACY_MANU_KEY')).toBe(LEGACY_MANU_KEY);
    expect(rustConst(legacyPaths, 'LEGACY_IDENTIFIER')).toBe(LEGACY_DATA_DIR);
    expect(rustConst(legacyPaths, 'LEGACY_PRODUCT_NAME')).toBe(LEGACY_PRODUCT);

    expect(defineValue(template, 'LEGACYUNINSTKEY')).toBe(rustConst(legacyPaths, 'LEGACY_UNINSTALL_KEY'));
    expect(defineValue(template, 'LEGACYMANUPRODUCTKEY')).toBe(rustConst(legacyPaths, 'LEGACY_MANU_KEY'));
    expect(defineValue(template, 'LEGACYDATADIRNAME')).toBe(rustConst(legacyPaths, 'LEGACY_IDENTIFIER'));
    expect(defineValue(template, 'LEGACYPRODUCTNAME')).toBe(rustConst(legacyPaths, 'LEGACY_PRODUCT_NAME'));

    // 备份根目录：安装器与 Rust 必须指向同一个目录。
    expect(dataMigration).toContain('join("FluxFileLegacyBackup")');
    expect(dataMigration).toContain('base.join("Roaming")');
    expect(dataMigration).toContain('base.join("Local")');
    expect(defineValue(template, 'LEGACYBACKUPDIRNAME')).toBe(BACKUP_DIR_NAME);
  });

  it('does not smuggle the previous brand name into the current brand registry keys', () => {
    // UNINSTKEY / MANUPRODUCTKEY 是按 ${PRODUCTNAME} 推导的，改名后必须指向新品牌，
    // 否则旧安装永远读不到（这正是本任务要修的根因）。
    expect(template).toContain(
      '!define UNINSTKEY "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\${PRODUCTNAME}"',
    );
    expect(template).toContain('!define MANUPRODUCTKEY "${MANUKEY}\\${PRODUCTNAME}"');
    expect(countOccurrences(template, '!define LEGACYUNINSTKEY ')).toBe(1);
    expect(countOccurrences(template, '!define LEGACYMANUPRODUCTKEY ')).toBe(1);
  });
});
