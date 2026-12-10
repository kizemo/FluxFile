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
    // 源目录必须显式定位（提权上下文里 $APPDATA 可能不是原用户），复制统一走
    // $FluxBackupCurSrc / $FluxBackupCurDst。
    expect(template).toContain('StrCpy $FluxBackupCurSrc "$APPDATA\\${LEGACYDATADIRNAME}"');
    expect(template).toContain('StrCpy $FluxBackupCurSrc "$LOCALAPPDATA\\${LEGACYDATADIRNAME}"');
    expect(template).toContain('robocopy "$FluxBackupCurSrc" "$FluxBackupCurDst"');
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

  it('defaults the install directory to D:\\Program Files\\FluxFile', () => {
    expect(template).toContain('!define PREFERREDINSTALLDRIVE "D:"');
    expect(template).toContain('!define PREFERREDINSTALLROOT "D:\\Program Files"');

    const fnIdx = template.indexOf('Function FluxComputePreferredInstallDir');
    const body = template.slice(fnIdx, template.indexOf('FunctionEnd', fnIdx));

    expect(fnIdx).toBeGreaterThan(-1);
    // 驱动探测只能用 IfFileExists：System::Call 的 i.r0 从不把返回值写回寄存器
    // （真机实测），IntCmp 读到空串当成 0，于是每一次安装都回落 C 盘。
    expect(body).not.toMatch(/kernel32::GetDriveTypeA/);
    expect(body).toContain('IfFileExists "${PREFERREDINSTALLDRIVE}\\*.*"');
    // D 盘存在 -> D:\Program Files\FluxFile。
    expect(body).toContain(
      'StrCpy $FluxPreferredInstallDir "${PREFERREDINSTALLROOT}\\${PRODUCTNAME}"',
    );
    // D 盘不存在 -> 回落到 C 盘的 Program Files。
    expect(body).toContain('StrCpy $FluxPreferredInstallDir "$PROGRAMFILES64\\${PRODUCTNAME}"');
    expect(body).toContain('StrCpy $FluxPreferredInstallDir "$PROGRAMFILES\\${PRODUCTNAME}"');
  });

  it('lets .onInit ask the shared helper for the default directory', () => {
    // 默认目录只在一个地方算：旧品牌目录被拒绝时的回落目标必须与默认安装目录
    // 是同一个值，否则「拒绝旧目录」会把用户送到另一个意料之外的路径。
    const onInitIdx = template.indexOf('Function .onInit');
    const onInitBody = template.slice(onInitIdx, template.indexOf('FunctionEnd', onInitIdx));

    expect(onInitIdx).toBeGreaterThan(-1);
    expect(onInitBody).toContain('Call FluxComputePreferredInstallDir');
    expect(onInitBody).toContain('StrCpy $INSTDIR $FluxPreferredInstallDir');
  });

  it('refuses a previous-brand install directory before writing any file', () => {
    // 三重复核：末段名 == 旧品牌名、三条整路径硬比较、Install 段兜底。
    // 2026-12-09 真机实测：旧品牌目录守卫（RestorePreviousInstallLocation）
    // 在真机上执行了却没拦住，所以不能再依赖单一机制。
    const fnIdx = template.indexOf('Function FluxRejectLegacyInstallDir');
    const body = template.slice(fnIdx, template.indexOf('FunctionEnd', fnIdx));

    expect(fnIdx).toBeGreaterThan(-1);
    expect(body).toContain('${GetFileName} "$INSTDIR" $FluxPreviousInstallLastSegment');
    expect(body).toContain('${If} $FluxPreviousInstallLastSegment == "${LEGACYPRODUCTNAME}"');
    expect(body).toContain('${If} $INSTDIR == "$PROGRAMFILES64\\${LEGACYPRODUCTNAME}"');
    expect(body).toContain('${If} $INSTDIR == "$PROGRAMFILES\\${LEGACYPRODUCTNAME}"');
    expect(body).toContain('${If} $INSTDIR == "${PREFERREDINSTALLROOT}\\${LEGACYPRODUCTNAME}"');
    expect(body).toContain('StrCpy $INSTDIR $FluxPreferredInstallDir');

    // 兜底必须落在写盘之前。
    const installIdx = template.indexOf('Section Install');
    const callIdx = template.indexOf('Call FluxRejectLegacyInstallDir', installIdx);
    const setOutIdx = template.indexOf('SetOutPath $INSTDIR', installIdx);

    expect(installIdx).toBeGreaterThan(-1);
    expect(callIdx).toBeGreaterThan(installIdx);
    expect(callIdx).toBeLessThan(setOutIdx);
  });

  it('refuses a previous-brand install directory again after the PREINSTALL hook', () => {
    // 真机实测（2026-12-09）：hooks.nsh 的 NSIS_HOOK_PREINSTALL 会读注册表把
    // $INSTDIR 改指回旧品牌目录并重新发一次 SetOutPath，于是模板层的第一道
    // 守卫（写在钩子之前）被绕过，文件仍然写进了旧品牌目录
    // "C:\Program Files\Alpha File Manager"。
    // 修复：钩子之后再拒绝一次，并重新发一次 SetOutPath。
    const installIdx = template.indexOf('Section Install');
    const hookIdx = template.indexOf('!insertmacro NSIS_HOOK_PREINSTALL', installIdx);
    const guardIdx = template.indexOf('Call FluxRejectLegacyInstallDir', hookIdx);
    const setOutIdx = template.indexOf('SetOutPath $INSTDIR', guardIdx);

    expect(installIdx).toBeGreaterThan(-1);
    expect(hookIdx).toBeGreaterThan(installIdx);
    expect(guardIdx).toBeGreaterThan(hookIdx);
    expect(setOutIdx).toBeGreaterThan(guardIdx);
  });

  it('no longer restores the install location from the previous brand MANU key', () => {
    const fnIdx = template.indexOf('Function RestorePreviousInstallLocation');
    const body = template.slice(fnIdx, template.indexOf('FunctionEnd', fnIdx));

    // 旧品牌的 MANU key 正是把 FluxFile 装进 C:\Program Files\Alpha File Manager
    // 的真凶（5.0.0 把它整个搬了过来），现在不再读它。
    expect(body).not.toContain('${LEGACYMANUPRODUCTKEY}');
    expect(body).not.toContain('${LEGACYUNINSTKEY}');
    expect(body).toContain('StrCpy $INSTDIR $4');
  });

  it('rejects a previous install directory that still carries the previous brand name', () => {
    const fnIdx = template.indexOf('Function RestorePreviousInstallLocation');
    const body = template.slice(fnIdx, template.indexOf('FunctionEnd', fnIdx));

    // 5.0.0 把当前品牌装进了旧品牌目录，这段判断把它踢回默认目录；
    // 用户自己选的目录（最后一段不是旧品牌名）仍然原地不动。
    // FileFunc 的签名是 GetFileName <path> <resultVar>，路径在前 —— 写反会
    // 拿到空串，旧品牌目录守卫随之失效（5.0.0 正是这样被带进
    // C:\Program Files\Alpha File Manager 的）。
    expect(body).toContain('${GetFileName} "$4" $FluxPreviousInstallLastSegment');
    expect(body).not.toContain('${GetFileName} $FluxPreviousInstallLastSegment');
    expect(body).toContain('${If} $FluxPreviousInstallLastSegment == "${LEGACYPRODUCTNAME}"');
  });

  it('deploys the extension into the current brand data directory', () => {
    // 扩展必须落在 %APPDATA%\com.fluxfile.app —— Rust 侧用 Tauri path resolver
    // 解析的是同一个路径；旧品牌目录只作为迁移源读取，绝不再作为部署目标。
    expect(hooks).toContain('!define CURRENTDATADIRNAME "com.fluxfile.app"');
    expect(hooks).toContain(
      '$RESOLVEDAPPDATA\\${CURRENTDATADIRNAME}\\extensions\\kizemo.focus-sync',
    );
    expect(hooks).not.toContain('$RESOLVEDAPPDATA\\com.sigma-file-manager.app');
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

  it('clears the NSIS error flag before the previous uninstaller is started', () => {
    // "Unable to uninstall" 的根因（2026-12-09 真机定位）：
    // 跨品牌升级时上面那两条 ReadRegStr 读的是**新品牌**的注册表键，必然读不到
    // -> NSIS 全局错误标志被置位 -> ExecWait 真实返回 0 也被改写成 2
    // -> 弹 "Unable to uninstall" 并 Abort。
    // 同品牌升级两条都读得到，所以 4.0.4 -> 4.0.5 升级没暴露这个问题。
    const execWaitIdx = indexOfAll(template, "ExecWait '$R1' $0");
    const legacyExecWaitIdx = execWaitIdx[execWaitIdx.length - 1];
    const clearIdx = template.lastIndexOf('ClearErrors', legacyExecWaitIdx);

    expect(clearIdx).toBeGreaterThan(-1);
    expect(clearIdx).toBeLessThan(legacyExecWaitIdx);
    // ClearErrors 必须在那两条 ReadRegStr **之后**（它们才是置位的那一方）。
    expect(template.indexOf('ReadRegStr $4 SHCTX "${MANUPRODUCTKEY}" ""')).toBeLessThan(clearIdx);
    expect(
      template.indexOf('ReadRegStr $R1 SHCTX "${UNINSTKEY}" "UninstallString"'),
    ).toBeLessThan(clearIdx);
  });

  it('probes the binary of the installation that was uninstalled', () => {
    // 原来判的是 $INSTDIR\<新品牌>.exe —— 跨品牌升级时新品牌根本没装进
    // $INSTDIR，这个判据没有鉴别力。$R8 指向**被卸载的那个**安装的主二进制。
    expect(template).toContain('StrCpy $R8 "$4\\${LEGACYMAINBINARYNAME}"');
    expect(template).toContain('StrCpy $R8 "$INSTDIR\\${MAINBINARYNAME}.exe"');
    expect(template).toContain('${If} ${FileExists} "$R8"');
  });
  it('keeps the Flux helpers out of the shared template registers', () => {
    // 2026-12-09 真机根因：FluxAppendUpgradeLog 用 FileOpen $0 记日志，
    // FileOpen 把文件句柄写进 $0，覆盖掉 ExecWait 的退出码；后续
    // "$0 <> 0" 恒真，跨品牌升级必弹 "Unable to uninstall"。
    // 约定：Flux* 辅助函数只写自己的 Var，不碰 $0-$9 / $R0-$R9。
    for (const name of ['FluxLogLine', 'FluxCountSrc', 'FluxCountChar', 'FluxFileHandle']) {
      expect(template).toContain('Var ' + name);
    }
    const fluxFunctions = template.match(/^Function Flux[\s\S]*?^FunctionEnd/gm) ?? [];
    expect(fluxFunctions.length).toBeGreaterThanOrEqual(6);
    for (const fn of fluxFunctions) {
      expect(fn).not.toMatch(/(FileOpen|FileClose|FileRead|FileWrite)\s+\$[0-9]/);
    }
    expect(template).not.toContain('StrCpy $1 "uninstall');
    expect(template).toContain('StrCpy $FluxLogLine "uninstall legacy=');
  });

  it('passes the uninstall directory only when it is known', () => {
    // 空的 "_?=" 会让旧卸载器退回自己编译进去的安装目录。
    expect(template).toContain('${If} $4 != ""');
    expect(template).toContain('StrCpy $R1 "$R1 _?=$4"');
  });

  it('proves the backup instead of claiming it', () => {
    const fnIdx = template.indexOf('Function FluxBackupLegacyAppData');
    const body = template.slice(fnIdx, template.indexOf('FunctionEnd', fnIdx));

    expect(fnIdx).toBeGreaterThan(-1);
    // 真实文件数必须落盘（DetailPrint 在本机不落盘，只靠它等于没有证据）。
    expect(template).toContain('backup-report.txt');
    expect(template).toContain('Function FluxCountProfileFiles');
    expect(template).toContain(
      'src_files=$FluxBackupCurSrcCount dst_files=$FluxBackupCurDstCount',
    );
    // 升级链要能被事后复原。
    expect(template).toContain('fluxfile-upgrade.log');
    // 备份失败**不许**中止升级：旧卸载器始终带 /UPDATE，资料不会被删，
    // 迁移由 Rust 侧在首次启动时兜底。
    expect(body).not.toContain('Abort');
    expect(body).not.toContain('Quit');
  });
});
