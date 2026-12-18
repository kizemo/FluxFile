# 交接文档：开机自动打开「火流猩输入法」+ 任务栏重复图标（批次 80/81）

- 交接时间：2026-12-18 09:30
- 仓库：`F:\soft\00selfmade\FluxFile`（品牌 FluxFile）
- 上一棒交接：`docs/handoff-2026-12-17-launch-dismissed-and-cleanup.md`（批次 79）
- 本棒新增：批次 80（AUMID 修复）、批次 81（会话种子 + 任务栏固定项重建 + 端到端验收）

---

## 1. 用户报的两个现象（本棒目标）

1. **开机/启动时自动打开上次没开的路径**：`C:/ProgramData/Microsoft/Windows/Start Menu/Programs/Startup/火流猩输入法`。
   用户已多次重启 FF 和电脑仍复现。
2. **任务栏出现重复图标**：用户曾把软件图标「固定在任务栏」，但开机自动打开的 FF 会另外显示一个重复图标。

---

## 2. 根因（盘上取证，证据链闭合）

### 2.1 现象 1：两段根因

**第 ① 段（启动入口）**：Explorer 登录时会恢复 `Startup` 文件夹窗口 → 触发
`HKCU\Software\Classes\Folder\shell\open\command` =
`"C:\Users\Duanyi\AppData\Local\FluxFile\fluxfile-launcher.exe" "%1"`
→ 启动器按 `launch-target.txt` 拉起 FluxFile 并把该路径当启动参数传进去。

旧版本链路里 `launch-target.txt` 指向的是 **旧版 5.0.0**（`C:\Program Files\Alpha File Manager\fluxfile.exe`），
而旧版每次运行都会把 `launch-target.txt` 改写回自己 ⇒ 每次开机都带该路径启动 5.0.0 ⇒ 用户看到「又自动打开了」。

**第 ② 段（产品侧）**：批次 79 的「关闭记忆」只压**启动参数**，而**会话恢复不滤**；
`user-workspaces.json` 里存着「火流猩输入法」标签页 ⇒ 即使装新包，会话恢复仍会把它拉回来。

⇒ 修复必须是「切断启动入口 + 装含关闭记忆的版本 + 写关闭记忆种子」，只改 `launch-target.txt` 不够
（旧版每次运行会把它改写回去）。

### 2.2 现象 2：决定性证据 = AUMID 分组

- 安装器给快捷方式写了**显式 AUMID `com.fluxfile.app`**（从 `.lnk` 二进制 UTF-16 串读出：
  开始菜单 `FluxFile.lnk` 与旧的 `FluxFile.lnk` 任务栏固定项都有）。
- 但**程序本体从不调用 `SetCurrentProcessExplicitAppUserModelID`** ⇒「按路径启动的实例」拿隐式 AUMID，
  与固定项分成两组 ⇒ 必然两个图标。
- UIA 实测（修复前）：`FluxFile 已固定` 与 `FluxFile - 1 个运行窗口` 并存。

### 2.3 已排除项

- FluxFile 自启动注册项全空：HKCU/HKLM `Run`、WOW6432Node `Run`、`RunOnce`、启动文件夹、计划任务。
- `Startup\火流猩输入法` 内 11 个 `.lnk` 目标全是 `D:\Program Files\fluxing\weasel\*`（输入法自己的，与 FluxFile 无关）。
- `HKCR\Directory\shell\open\command` 为空。

### 2.4 机器上的两个安装

| 安装 | 路径 | 版本 | 注册表 | 结论 |
| --- | --- | --- | --- | --- |
| 现行 | `D:\Program Files\FluxFile\fluxfile.exe` | 5.1.2 | `HKLM\...\Uninstall\FluxFile` → InstallLocation=`D:\Program Files\FluxFile` | 唯一有效安装 |
| 孤儿 | `C:\Program Files\Alpha File Manager\fluxfile.exe` | 5.0.0 | **无** `Uninstall\Alpha File Manager` | 孤儿，本轮已切断其全部启动入口 |

---

## 3. 本棒改动

### 3.1 产品侧（批次 80，已进新安装包）

| 文件 | 改动 |
| --- | --- |
| `src-tauri/src/app_user_model_id.rs`（**新增**） | `pub const APP_USER_MODEL_ID: &str = "com.fluxfile.app"`；`pub fn apply()` 在 `#[cfg(windows)]` 下调用 `windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(PCWSTR(...))`（`Win32_UI_Shell` 已在 `src-tauri/Cargo.toml` 的 `windows` features 里）；单元测试 `app_user_model_id_matches_tauri_identifier` 用 `include_str!("../tauri.conf.json")` 断言与 `identifier` 逐字一致 |
| `src-tauri/src/lib.rs` | 新增 `mod app_user_model_id;`；在 `pub fn run()` **最开头**（早于 Tauri builder 与窗口创建）调用 `app_user_model_id::apply();` |

AUMID 取 `com.fluxfile.app`，与 `tauri.conf.json` 的 `identifier`、安装器写进快捷方式的 AUMID 三者一致，
并用单元测试锁住同步关系。**受保护常量未改动**（mDNS 服务名、legacy 数据目录名、`identifier`）。

### 3.2 机器侧（批次 81，已执行并逐项核对）

1. `launch-target.txt` 改为 `D:\Program Files\FluxFile\fluxfile.exe`（`[System.IO.File]::WriteAllText`，无 BOM）。
2. 杀掉旧 5.0.0 实例（pid 3504）；当时 `fluxfile` 进程数 0。
3. 顶层 `rm --`（可恢复，移入回收站）5 项：
   - `%APPDATA%\...\User Pinned\TaskBar\FluxFile.lnk`
   - `%APPDATA%\...\User Pinned\TaskBar\Alpha File Manager.lnk`
   - `C:\ProgramData\...\Programs\02文件管理\FluxFile.lnk`
   - `C:\ProgramData\...\Programs\02文件管理\Sigma File Manager.lnk`
   - `F:\soft\00selfmade\FluxFile\.superpowers\sdd\fix-check-20261218`
   任务栏固定目录当时只剩 `Claude Code Haha.lnk`、`MiniMax Code.lnk`。
   备份保留在 `.superpowers\sdd\taskbar-backup-20261218\`（4 个 `.lnk`）。
4. **会话种子**：新增脚本 `.superpowers\sdd\seed-dismissed-launch-path.mjs`
   （备份会话 → 摘掉「火流猩输入法」标签组 → 写 `dismissedLaunchPaths` → 修 `currentTabGroupIndex`）。
5. **重装新包**：`release\local-builds\FluxFile_5.1.2_x64-setup.exe` 静默安装（`/S`，退出码 0）。
6. **重建任务栏固定项**：把带 AUMID 的开始菜单快捷方式
   `C:\ProgramData\Microsoft\Windows\Start Menu\Programs\FluxFile.lnk`
   （target=`D:\Program Files\FluxFile\fluxfile.exe`，AUMID=True）
   复制到 `%APPDATA%\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar\FluxFile.lnk`。

### 3.3 顺带修掉的仓库缺陷

`docs/handoff-2026-12-17-launch-dismissed-and-cleanup.md` 第 82 行表格里 `source?: 'user'|'launch'`
的竖线未转义 ⇒ GFM 把该行拆成 3 列 ⇒ `readme-markdown-table.test.ts` 失败（门禁红）。
已改成 `source?: 'user'\|'launch'`。

---

## 4. 构建与安装记录

| 项 | 值 |
| --- | --- |
| 第一次后台构建 | **失败**：`error: could not compile digest (lib)`，rustc 无任何诊断直接 exit 1（同批 90+ crate 成功，磁盘 138 GB 空闲、内存 38.6 GB 空闲、20 CPU，无崩溃事件）⇒ 判定偶发 |
| 第二次后台构建 | **成功**：Rust release 12m40s，NSIS 打包 45.34 MiB |
| 产物 | `release\local-builds\FluxFile_5.1.2_x64-setup.exe`（47,542,516 B / 2026-12-18 09:04:00） |
| 同步副本 | `src-tauri\target\release\bundle\nsis\FluxFile_5.1.2_x64-setup.exe`（同尺寸） |
| ⚠️ 上一棒的「已构建产物」实为**修复前**版本 | `release\local-builds\FluxFile_5.1.2_x64-setup.exe` 旧件 47,523,078 B / 2026-12-17 12:08:43，解包后 `dismissedLaunchPaths = False`，而修复提交 `90e85a31` 是 12:28:17 ⇒ 早 20 分钟 |
| 静默安装 | `INSTALL_EXIT=0`；`REG_BEFORE` 与 `REG_AFTER` 完全一致（默认文件管理器关联未被卸载流程动过）⇒ **没走卸载分支** |
| 装入件校验 | 装入 exe 与构建产物**只差 3 字节**（偏移 78,612,512–78,612,514，PE 校验和字段）；两者都含 `SetCurrentProcessExplicitAppUserModelID` 与 `com.fluxfile.app` |

---

## 5. 真机验收结果（全部用打包安装的 `D:\Program Files\FluxFile\fluxfile.exe`）

### 5.1 关闭记忆端到端（`.superpowers\sdd\verify-launch-dismissed.ps1`）

日志：`reports\verify-launch-dismissed-batch81.log`

```
[09:09:21] state file restored from backup before the run
[09:09:21] started fluxfile pid=328064 arg=C:\Users\Duanyi\fluxfile-verify-launch
[09:09:27] STEP1 tab opened = True
[09:09:30] Ctrl+W SendInput returned 4
[09:09:33] STEP2 tab closed = True
[09:09:33] STEP2 dismissedLaunchPaths = c:/programdata/.../startup/火流猩输入法 | c:/users/duanyi/fluxfile-verify-launch
[09:09:35] started fluxfile pid=328384 arg=C:\Users\Duanyi\fluxfile-verify-launch
[09:10:01] STEP3 tab reopened = False
[09:10:01] VERDICT=PASS
[09:10:01] STEP1_opened=True STEP2_closed=True STEP3_reopened=False
```

`VERIFY_EXIT=0`。⇒ 装入的新版本确实在**启动期**过滤已关闭路径。

### 5.2 会话终态

```
BYTES 1658
DISMISSED ["c:/programdata/microsoft/windows/start menu/programs/startup/火流猩输入法"]
GROUPS  ["E:/办公文件/G1销售管理/00数据汇总分析","E:/办公文件/L1网站","G:/study/阿伟低价引流","E:/办公文件/B1行政管理/应诉材料/OLD/音乐侵权案件诉讼用文件/原告提供的证据"]
HAS_HUOLIU false
```

跑完真机再读一次仍然保持（上表最后一行复核：`DISMISSED` 未丢、`HAS_HUOLIU=false`）⇒ 种子没有被应用覆盖掉。

### 5.3 任务栏重复图标（UIA 枚举任务栏按钮）

```
TASKBAR_BUTTON_COUNT=22
BTN | ControlType.Button | 'FluxFile - 1 个运行窗口 已固定' | 1613,2076,77,84
BTN | ControlType.Button | 'FluxLog - 1 个运行窗口'        | 1920,2076,77,84
```

⇒ **FluxFile 任务栏按钮只剩 1 个**，且名称同时带「已固定」与「1 个运行窗口」⇒ 固定项与运行实例已合并到同一 AUMID 分组，
重复图标消失。（另一条 `FluxLog` 是另一个软件，不是重复。）

---

## 6. 已验证 / 推断 / 未验证

**已验证（盘上取证）**

- 启动器目标 `launch-target.txt` = `D:\Program Files\FluxFile\fluxfile.exe`。
- 装入件含 AUMID 修复（符号 + 字符串均命中）。
- 关闭记忆在装入件上端到端生效（`VERDICT=PASS`）。
- 任务栏只有一个 FluxFile 按钮，且与固定项合并。
- 会话文件里「火流猩输入法」标签组已摘除、`dismissedLaunchPaths` 已写入且不被应用覆盖。
- 静默安装未触发卸载流程（默认文件管理器关联前后一致）。
- 安装器写出的开始菜单快捷方式带 `com.fluxfile.app` AUMID。

**推断（未直接观测）**

- 下次开机时 Explorer 恢复 `Startup` 文件夹窗口 → 启动器带该路径拉起 FluxFile → 该路径被关闭记忆压掉。
  这一跳依赖「Explorer 登录时确实会恢复该窗口」，本棒**没有做真实重启**来观测。
- 旧版 5.0.0 若被手动运行，仍会把 `launch-target.txt` 改写回自己（本棒只切断了它的启动入口，没删掉二进制）。

**未验证**

- 真实重启（用户下次开机时自验）。
- `C:\Program Files\Alpha File Manager` 孤儿目录**删不掉**：本地硬安全策略拦截「protected Windows path `C:\Program Files\`」的删除。
  该目录内容已核对与现行安装逐字同尺寸（`extensions/kizemo.focus-sync`、`kizemo.git`、`tools\focus-sync-sidecar.exe`），
  用户扩展状态在 `%APPDATA%\com.fluxfile.app\extensions` ⇒ 删孤儿目录不丢东西。**需用户手动删除**。
- 本棒未 push、未发布。

---

## 7. 证据路径

| 内容 | 路径 |
| --- | --- |
| 新安装包 | `F:\soft\00selfmade\FluxFile\release\local-builds\FluxFile_5.1.2_x64-setup.exe` |
| 构建日志 | `reports\build-guarded.log` |
| 门禁日志 | `reports\check-batch80.log`（第 1 次，红在 handoff 表格）／`reports\check-batch81.log`（第 2 次） |
| 安装记录 | `reports\install-batch81.log` |
| 端到端验收日志 | `reports\verify-launch-dismissed-batch81.log` |
| 会话备份（种子前） | `.superpowers\sdd\session-backup-20261218\user-workspaces.json`（1879 B） |
| 会话备份（种子后，验收用的还原基准） | `.superpowers\sdd\session-backup-20261218\user-workspaces.post-seed.json`（1658 B） |
| 任务栏固定项备份 | `.superpowers\sdd\taskbar-backup-20261218\`（4 个 `.lnk`） |
| 种子脚本 | `.superpowers\sdd\seed-dismissed-launch-path.mjs` |
| 端到端验收脚本 | `.superpowers\sdd\verify-launch-dismissed.ps1` |
| 新增源码 | `src-tauri\src\app_user_model_id.rs` |
| 改动的源码 | `src-tauri\src\lib.rs` |

---

## 8. 本轮踩的坑（写给下一棒）

1. **构建偶发失败**：`error: could not compile digest (lib)` 且 rustc 无诊断 ⇒ 重跑即过（第二次构建 12m40s 通过）。
   不要在第一次失败后改代码，先重跑。
2. **NSIS 静默安装同版本**：`/S` + 已安装同版本时**没有**走卸载分支（`REG_BEFORE`/`REG_AFTER` 完全一致），
   默认文件管理器关联没被 `restore_default_file_manager.ps1` 解除。
3. **装入 exe 与构建产物哈希不同是正常的**：只差 3 字节（PE 校验和字段）。别误判成「装错包」。
4. **开始菜单路径是 `C:\ProgramData\Microsoft\Windows\Start Menu\Programs`**（少写一层 `Windows` 会扫不到任何东西）。
5. **本项目 `dismissedLaunchPaths` 的键必须是小写 + 正斜杠**：`c:/programdata/microsoft/windows/start menu/programs/startup/火流猩输入法`
   （`getLaunchPathKey` 归一化分隔符 + 盘符路径小写）。
6. **`closeAllTabGroups('closeWindow')` 会把全部打开路径记进关闭名单**（上限 200），关闭名单会越积越多。
   属批次 79 的已知过宽行为，**本棒没改**（会话恢复不滤，避免破坏「重开后恢复上次会话」）。
7. **会话恢复不滤关闭名单**是既定设计，不要在会话恢复里加过滤，否则「重开后恢复上次会话」会变空。

---

## 9. 下一步建议

1. **让用户重启一次**自验：开机后 FF 不应再自动打开「火流猩输入法」标签页，任务栏只有一个 FluxFile 图标。
2. 用户手动删除孤儿目录 `C:\Program Files\Alpha File Manager`（本机策略删不掉）。
3. 若要发布：版本仍为 5.1.2，需要用户拍板是否 bump 到 5.1.3 再出包、push、发布（对外发布必须先问）。
4. 可选后续：给「关闭记忆」加上限收敛策略（第 8 条第 6 点），以及在应用内对「本次启动被关闭记忆跳过的路径」给一条静默提示，
   避免用户以为功能失灵。
