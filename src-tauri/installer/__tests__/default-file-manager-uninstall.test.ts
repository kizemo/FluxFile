// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.

// 结构性守卫：卸载时必须把「默认资源管理器」还给 Windows 自带的资源管理器。
//
// 这条修复涉及四个文件（NSIS 钩子、tauri.conf.json 资源映射、PowerShell 助手、
// Rust 侧的共享常量），任何一个被改动都可能让「卸载后资源管理器失效」静默复发，
// 而这种复发在真机上要装一遍包才能看出来 —— 成本太高，所以在这里用静态断言
// 把接线顺序、路径映射、常量同步全部钉死。

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

// 本文件就在 src-tauri/installer/__tests__/ 里，安装器目录是它的上一级。
// 直接以文件自身位置定位，不依赖 cwd —— 门禁有时是从仓库根、有时是从工作区
// 根拉起 vitest，依赖 cwd 的写法会在其中一种下找不到目录。
const INSTALLER_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const REPO_ROOT = path.resolve(INSTALLER_DIR, '..', '..');

const RESTORE_SCRIPT_PATH = path.join(INSTALLER_DIR, 'restore_default_file_manager.ps1');
const HOOKS_PATH = path.join(INSTALLER_DIR, 'hooks.nsh');
const TEMPLATE_PATH = path.join(INSTALLER_DIR, 'installer.nsi');
const TAURI_CONF_PATH = path.join(INSTALLER_DIR, '..', 'tauri.conf.json');
const COMMON_RUST_PATH = path.join(
  REPO_ROOT,
  'src-tauri',
  'default-file-manager-common',
  'src',
  'lib.rs',
);
const WINDOWS_INSTALLATION_RUST_PATH = path.join(
  REPO_ROOT,
  'src-tauri',
  'src',
  'windows_installation.rs',
);

function readText(filePath: string): string {
  return fs.readFileSync(filePath, 'utf8');
}

/** 取出 hooks.nsh 里某个宏的正文（不含结尾的 !macroend）。 */
function extractMacro(source: string, macroName: string): string {
  const start = source.indexOf(`!macro ${macroName}`);
  expect(start, `hooks.nsh 里找不到 !macro ${macroName}`).toBeGreaterThanOrEqual(0);

  const end = source.indexOf('!macroend', start);
  expect(end, `!macro ${macroName} 没有对应的 !macroend`).toBeGreaterThan(start);

  return source.slice(start, end);
}

/** 取出 Rust 里 `[&str; N] = [...]` 形式的常量数组。 */
function extractRustStringArray(source: string, constName: string): string[] {
  const pattern = new RegExp(`${constName}:\\s*\\[&str;\\s*\\d+\\]\\s*=\\s*\\[([\\s\\S]*?)\\];`, 'm');
  const match = source.match(pattern);
  expect(match, `Rust 源码里找不到常量 ${constName}`).not.toBeNull();

  const values = match![1].matchAll(/r?"([^"]+)"/g);
  return Array.from(values, (entry) => entry[1]);
}

/** 取出 Rust 里 `NAME: &str = "..."` 形式的常量。 */
function extractRustString(source: string, constName: string): string {
  const pattern = new RegExp(`${constName}:\\s*&str\\s*=\\s*"([^"]+)"`);
  const match = source.match(pattern);
  expect(match, `Rust 源码里找不到常量 ${constName}`).not.toBeNull();

  return match![1];
}

describe('卸载时恢复 Windows 自带的资源管理器', () => {
  it('把恢复助手作为安装资源打进 $INSTDIR\\tools', () => {
    const tauriConf = JSON.parse(readText(TAURI_CONF_PATH)) as {
      bundle: { resources: Record<string, string> };
    };

    expect(tauriConf.bundle.resources['installer/restore_default_file_manager.ps1']).toBe(
      'tools/restore_default_file_manager.ps1',
    );
  });

  it('在卸载前钩子里调用恢复助手', () => {
    const preUninstall = extractMacro(readText(HOOKS_PATH), 'NSIS_HOOK_PREUNINSTALL');

    expect(preUninstall).toContain('restore_default_file_manager.ps1');
    expect(preUninstall).toContain('nsExec::ExecToLog');
  });

  it('在调用恢复助手之前先杀掉应用进程树', () => {
    // 应用进程还活着时它可能把注册表覆盖重新写回来，恢复就会白做。
    const preUninstall = extractMacro(readText(HOOKS_PATH), 'NSIS_HOOK_PREUNINSTALL');

    const killIndex = preUninstall.indexOf('un.AlphaTerminateAppProcesses');
    const restoreIndex = preUninstall.indexOf('restore_default_file_manager.ps1');

    expect(killIndex).toBeGreaterThanOrEqual(0);
    expect(restoreIndex).toBeGreaterThan(killIndex);
  });

  it('原地升级（/UPDATE）时不得把 shell 交还给资源管理器', () => {
    // 升级走的是同一个卸载器（installer.nsi 会给旧卸载器追加 /UPDATE）。
    // 升级时启动器与注册表覆盖都必须留着，否则升级完 shell 就废了。
    const preUninstall = extractMacro(readText(HOOKS_PATH), 'NSIS_HOOK_PREUNINSTALL');

    const guardIndex = preUninstall.indexOf('$UpdateMode <> 1');
    const callIndex = preUninstall.indexOf('restore_default_file_manager.ps1');

    expect(guardIndex, '恢复调用必须被 $UpdateMode <> 1 守卫').toBeGreaterThanOrEqual(0);
    expect(callIndex).toBeGreaterThan(guardIndex);
  });

  it('在卸载器删除应用文件之前执行恢复', () => {
    // 助手脚本随安装资源落在 $INSTDIR\tools，卸载器随后会把它删掉；
    // 恢复必须发生在删除之前。
    const template = readText(TEMPLATE_PATH);

    const hookIndex = template.indexOf('!insertmacro NSIS_HOOK_PREUNINSTALL');
    const deleteIndex = template.indexOf('Delete "$INSTDIR\\${MAINBINARYNAME}.exe"');

    expect(hookIndex).toBeGreaterThanOrEqual(0);
    expect(deleteIndex).toBeGreaterThan(hookIndex);
  });

  it('助手脚本是纯 ASCII', () => {
    // Windows PowerShell 5.1 按系统 ANSI 码页读无 BOM 的脚本，非 ASCII 字节会变乱码。
    const bytes = fs.readFileSync(RESTORE_SCRIPT_PATH);

    for (const byte of bytes) {
      expect(byte, '恢复助手脚本里出现了非 ASCII 字节').toBeLessThanOrEqual(0x7f);
    }
  });

  it('助手脚本覆盖应用接管的那三个注册表根', () => {
    const script = readText(RESTORE_SCRIPT_PATH);
    const roots = extractRustStringArray(
      readText(COMMON_RUST_PATH),
      'ROOT_REGISTRY_KEYS',
    );

    expect(roots).toHaveLength(3);

    for (const root of roots) {
      expect(script, `恢复助手脚本缺少注册表根 ${root}`).toContain(root);
    }
  });

  it('助手脚本认得当前与历史两个启动器文件名', () => {
    const script = readText(RESTORE_SCRIPT_PATH);
    const rust = readText(WINDOWS_INSTALLATION_RUST_PATH);

    expect(script).toContain(extractRustString(rust, 'DEFAULT_FILE_MANAGER_LAUNCHER_FILE_NAME'));
    expect(script).toContain(extractRustString(rust, 'LEGACY_DEFAULT_FILE_MANAGER_LAUNCHER_FILE_NAME'));
  });

  it('助手脚本认得当前的启动器数据目录名', () => {
    const script = readText(RESTORE_SCRIPT_PATH);

    expect(script).toContain(
      extractRustString(readText(COMMON_RUST_PATH), 'DEFAULT_FILE_MANAGER_DATA_DIR_NAME'),
    );
  });

  it('助手脚本按 SID 写原用户的注册表，而不是提权卸载器自己的 HKCU', () => {
    // 卸载器以管理员身份运行，它的 HKCU 是管理员的；覆盖写在安装用户的
    // HKCU 里，写错 hive 会静默无效 —— 这正是本条修复要治的病。
    const script = readText(RESTORE_SCRIPT_PATH);

    expect(script).toContain('[Microsoft.Win32.RegistryHive]::Users');
    expect(script).toContain('OpenBaseKey');
    expect(script).toContain('Win32_LoggedOnUser');
  });

  it('助手脚本同时清理启动器部署目录', () => {
    // 只删注册表不删启动器，会留下悬空的启动器文件；只删文件不删注册表，
    // shell 会指向一个不存在的可执行文件。两边都要清。
    const script = readText(RESTORE_SCRIPT_PATH);

    expect(script).toContain('Remove-LauncherDeployment');
  });

  it('恢复助手用 CreateSubKey 重建被删掉的根键', () => {
    // Restore-KeySnapshot 跑在 Remove-KeyTree 之后：键已经被删掉，
    // 这时再用 OpenSubKey 打开必然失败，快照里记录的旧状态就永远回不来。
    const script = readText(RESTORE_SCRIPT_PATH);

    expect(script).toContain('CreateSubKey');
    expect(script).not.toContain('$parent.OpenSubKey($name, $true)');
  });

  it('恢复助手会清掉残留的命令键子树', () => {
    // 根键删掉后命令键若还留着，空壳处理器仍会遮住 HKLM 原生的接管方式。
    const script = readText(RESTORE_SCRIPT_PATH);

    expect(script).toContain('Remove-LeftoverCommandKeys');
    expect(script).toContain('Remove-KeyTree -Hive $Hive -Path $CommandKeyPath');
    expect(script).toContain("REMOVED_COMMAND_KEYS");
  });

  it('恢复助手记录快照判定与删键结果，便于定位残留', () => {
    // 上一轮的空壳键残留无法判断是「快照 existed:true 重建」还是
    // 「Remove-KeyTree 失败」，所以把这两个判据打进日志。
    const script = readText(RESTORE_SCRIPT_PATH);

    expect(script).toContain('snapshot existed=');
    expect(script).toContain('Remove-KeyTree=');
  });
});
