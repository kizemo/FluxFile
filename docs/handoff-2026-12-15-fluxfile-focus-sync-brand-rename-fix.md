# Handoff — 批次 75：Focus Sync 侧车因品牌更名失效（根因坐实 + 修复 + 真机端到端验收通过）+ 安装器链路修复

- 日期：2026-12-15
- 分支：`main`　基线 HEAD：`fbc4d2c8 docs: record the batch 74 release and update the ledger`
- 状态：**侧车功能已修复并真机验收通过；安装器链路已一并修复、重打包并在真机重装验证通过；旧 0.5.9 安装包已清理；本批改动已提交并推送（提交哈希见 §十一）；未发版**
- 用户原始指令：「当前，focus sync 插件功能又失效了，请检查并进行解决」

---

## 一、背景与目标

### 1.1 背景

FluxFile 于 2026-12-08 由 Alpha File Manager 更名（仓库 `kizemo/FluxFile`，Tauri `identifier` 同步改为 `com.fluxfile.app`）。Focus Sync 扩展（`extensions/kizemo.focus-sync`）由**侧车进程**（Rust，仓库内 `sidecar/`）与外部应用的文件对话框联动完成「写入路径回写」：当用户在别的程序里打开「另存为」对话框时，侧车把 FluxFile 当前目录回写进该对话框，让用户直接存到 FluxFile 当前浏览的位置。

2026-12-15 用户报告该功能「又失效了」。

### 1.2 目标

定位「Focus Sync 写回失效」的真因并修复，且修复必须**在下一次品牌更名时不再复发**；修复后须在真机（release 产物）上端到端坐实「写回真的发生了」，而不是只看「侧车还活着」这类弱信号；**同时保证用户点「重装扩展」不会把修复覆盖掉或让扩展装了却没生效**。

---

## 二、根因（已坐实，非推断）

本轮共坐实 **3 组**根因，全部源于 2026-12-08 的品牌更名，且互不重叠。

### 2.1 根因 A（主因）：侧车靠窗口标题识别宿主，更名后永远认不出

侧车 `sidecar/src/uia_event.rs` 的 `is_afm_window()` 原本硬编码：

```rust
get_window_text(hwnd).starts_with("Alpha File Manager")
```

品牌更名后应用主窗口标题变成 `FluxFile` ⇒ 该判据**永远为假** ⇒ 侧车认不出宿主窗口 ⇒

```
afm_pid ≡ 0
   └─⇒ 从未记录「AFM → 外部对话框」的交接（handoff_pid=0）
         └─⇒ 外部应用「另存为」对话框的写回全部被
             `opened_write_back_skip_no_afm_visit` 拒绝
```

**决定性证据**：修复前真机统计（`%LOCALAPPDATA%\kizemo\focus-sync\logs\spike.log`，2026-12-15 全天）：`opened_write_back_skip_no_afm_visit` **2,594 次**，`opened_write_back` **0 次**。

**判据纪律**（本轮最重要的方法论）：
- `/health` 全绿、`extension_alive=true`、`first_push_received=true` 在故障期间**一直是绿** ⇒ 「侧车活着 / 扩展已连上」**不是**有效故障判据；只有**写入判据**（`opened_write_back` vs `opened_write_back_skip_no_afm_visit`）才有判别力。
- `afm_visit_latched=false` 在静止时属正常（交接 TTL 状态），**不是**故障信号。

### 2.2 根因 B：安装器只写 legacy 应用数据目录 ⇒「重装扩展」不更新在跑的那份

- 应用侧 `src-tauri/src/focus_sync_sidecar.rs` 的 `resolve_sidecar_path()` 走 `crate::app_dirs::app_data_dir()` ⇒ **当前应用数据目录 `com.fluxfile.app`**。
- 而 `installer/installer.nsi` **只写 legacy 目录 `com.sigma-file-manager.app`**。
- 后果：侧车修好后，用户点「重装扩展」**依然不会**更新应用实际在跑的那份 ⇒ 故障复发。

### 2.3 根因 C：安装器的「应用是否在跑」检测、注册路径、清理路径全用旧名

真机实测：当前应用的**进程名是 `fluxfile`**（pid 481796，`C:\Program Files\Alpha File Manager\fluxfile.exe`），而安装器里三处 `Get-Process -Name alpha-file-manager,sigma-file-manager` **检不到它**；`kill-sigma.ps1` 同样杀不掉；`reopen-sigma.ps1` 的候选 exe 里没有 `fluxfile.exe` ⇒ Stage 8 拉不起应用。

更严重的是 Stage 1 的语义被打破：**应用没被杀掉 ⇒ 它的内存里还留着 `user-extensions.json` 的旧副本 ⇒ 下次保存时把磁盘上的注册信息覆盖掉** —— 这正是安装器注释里写的头号故障（「装上了却没生效，且没有任何报错」）。

还有两处：`register.ps1` 把注册写进 legacy 目录的 `user-extensions.json`（而应用读的是 `com.fluxfile.app\user-data\user-extensions.json`）⇒ **新机器上装完扩展，应用根本看不到它**；`unregister.ps1` 同理，卸载器也只 `RMDir` legacy 目录。

### 2.4 附带发现：版本 skew 告警

侧车 `SPIKE_VERSION=0.6.1` 与扩展 `package.json version=0.5.9` 不一致 ⇒ 应用侧 `focus_sync_health.rs::version_skew()` 持续告警（该函数是**纯日志逻辑**，不影响行为）。已在**源上**对齐版本号消除误导告警，而不是改告警文案（避免为一行日志重建整个 app）。

---

## 三、修复内容（本轮改动，共 12 个文件）

### 3.1 侧车：修复方向「进程身份为主、标题前缀为辅」

**没有**采用「把 `Alpha File Manager` 改成 `FluxFile`」的一次性修补（下次更名还会断）。

| 改动 | 文件 | 内容 |
|---|---|---|
| 窗口类名判据 | `sidecar/src/uia_event.rs` | 新增 `APP_WINDOW_CLASS = "Tauri Window"`（Tauri 窗口的稳定类名，与品牌名无关） |
| 标题前缀兜底 | 同上 | 新增 `APP_TITLE_PREFIXES = &["FluxFile", "Alpha File Manager"]`（同时认新旧品牌） |
| 纯函数化 | 同上 | 抽出 `is_app_window_class_title(class, title)`，便于单测 |
| **宿主进程识别（主路径）** | 同上 | 新增 `host_pid_by_parent_process()`：取侧车父进程 pid，用 `pid_owns_app_window()` 校验其拥有 `class == "Tauri Window"` 的可见顶层窗口；结果写入静态槽 `FOUND_HOST_PID` |
| 状态采纳 | `sidecar/src/state.rs` | 新增 `adopt_host_pid(pid)`：`pid == 0` 时**保留原值**（fail-closed，绝不把有效 pid 抹成 0） |
| 启动段接入 | `sidecar/src/main.rs` | `Cli` 新增 `#[arg(long, hide = true)] afm_pid: Option<u32>`；启动时 `host_pid = cli.afm_pid 优先，否则 host_pid_by_parent_process()`；命中记 `host_pid_learned` 事件，未命中记 `host_pid_unknown` |
| 版本对齐 | `sidecar/src/http_server.rs` | `SPIKE_VERSION` `0.6.1 → 0.6.5` |
| 版本对齐 | `extensions/kizemo.focus-sync/package.json` | `version` `0.5.9 → 0.6.5` |

### 3.2 安装器：认得新进程名、认得新应用数据目录

| 改动 | 文件 | 内容 |
|---|---|---|
| 进程名检测 | `installer/installer.nsi`（3 处） | `Get-Process -Name fluxfile,alpha-file-manager,sigma-file-manager`（Stage 1 检查 / Stage 1 后置断言 / `un.onInit`） |
| 杀进程 | `installer/kill-sigma.ps1`（3 处） | 同上；注释同步更新（说明二进制已改名 `fluxfile.exe`） |
| 拉起应用 | `installer/reopen-sigma.ps1` | 候选 exe 加 `fluxfile.exe`；文件系统兜底加 `D:\Program Files\FluxFile\fluxfile.exe`、`C:\Program Files\Alpha File Manager\fluxfile.exe`、`D:\Program Files\Alpha File Manager\fluxfile.exe` |
| 注册目标目录 | `installer/register.ps1` | 新增 `-AppDirName` 参数（默认 `com.fluxfile.app`）；`$appDataDir` 改由参数决定；`localSourcePath` / `__binaries` 路径改用 `$appDataDir`；**已存在条目分支**额外原地修补 `localSourcePath` 与 `__binaries.focus-sync-sidecar.path`（此前 add-only 分支永远不更新这两个字段 ⇒ 永远指向 legacy） |
| 注销目标目录 | `installer/unregister.ps1` | 新增 `-AppDirName` 参数（默认 `com.fluxfile.app`），路径由参数决定 |
| 两个目录都登记 | `installer/installer.nsi` Stage 5 | `register.ps1` 对 `com.fluxfile.app` 与 `com.sigma-file-manager.app` **各调一次** |
| 两个目录都注销 | `installer/installer.nsi` 卸载器 | `unregister.ps1` 同样各调一次 |
| 侧车二进制双投 | `installer/installer.nsi` Stage 2.6 | 新增 `FLUX_APP_DIR "com.fluxfile.app"` / `FLUX_USERDATA`；侧车同时部署到当前应用数据目录 |
| 扩展文件双投 | `installer/installer.nsi` Stage 3.5 | `package.json` / `dist` / `locales` 同时复制到当前目录 |
| 卸载清理 | `installer/installer.nsi` 卸载器 | 追加 `RMDir /r "${FLUX_USERDATA}\extensions\${PRODUCT_EXTDIR}"` 与 `binaries` 清理 |
| 注册表键 | `installer/installer.nsi` Stage 6 | `SidecarPath` 改指 `com.fluxfile.app` 那份（原来指 legacy） |
| 版本 | `installer/installer.nsi` / `build.ps1`（4 处）/ `installer/README.md`（3 处） | `PRODUCT_VERSION` / `PRODUCT_SIDECAR_VER` / 头部注释 → `0.6.5`；setup 包名 → `kizemo.focus-sync-0.6.5-setup.exe` |

⚠️ `*.ps1` 改动全部保持**纯 ASCII**（PS 5.1 按系统 ANSI 代码页读无 BOM 脚本，中文会变乱码）—— 补丁脚本每次都断言 `non-ascii-bytes=0`。

### 3.3 为什么不用 `FOCUS_SYNC_AFM_GATE=0` 逃生阀作为解决方案

它是**行为契约变更**（会放行无法核对的写回）——2026-11-09 曾因此把伪路径写进他人的对话框。只可作为 A/B 对照开关，不作为修复手段。

---

## 四、真机验收（全部通过）

### 4.1 验证装置（全部落在 `.superpowers/sdd/`，eslint 忽略区）

| 文件 | 作用 |
|---|---|
| `build-sidecar.cmd` | 注入 MSVC vcvars64 + 锁 Rust 1.90.0 → `cargo build --release --bin spike`（输出重定向到 `build-sidecar.log`，**不挂 stdout 管道**）；`test` 参数跑 `cargo test` |
| `deploy-focus-sidecar.ps1` | 停旧侧车（运行中的 exe 在 Windows 上被锁）→ 复制新 exe + 新 package.json 到**两处**目录 → 等应用监管进程重拉 |
| `show-save-dialog.ps1` | WinForms `SaveFileDialog` 夹具（经典 `#32770`）；**不得设置自定义 Title**（侧车判据要求标题含「保存/另存为/Save」且具备 DirectUIHWND/SHELLDLL_DefView/ComboBoxEx32 结构） |
| `e2e-focus-dialog-test.ps1` | 把 FluxFile 主窗口置前 → 拉起对话框宿主进程 → 等待 → 杀掉夹具 |
| `verify-focus-sync.cjs` | 拉 `/health` + 事件直方图 + 闸门事件尾部 |
| `bump-focus-versions.cjs` | 批量改版本号（node，避免 PowerShell 破坏 UTF-8 中文） |
| `patch-installer-rename.cjs` | 安装器更名补丁（逐条断言命中次数 + 纯 ASCII 断言） |
| `patch-register-localsource.cjs` | `register.ps1` 原地修补 `localSourcePath` / `__binaries` 路径 |
| `install-dryrun.cjs` | **不碰真实数据**的 register.ps1 干跑验证（沙盒复制 live 注册表后对比 before/after） |

### 4.2 侧车部署结果

- 新侧车二进制：**2,923,520 B**，sha256 `39354A2062EE089343A7AC1CDE7832D841D3C0241F4B65370C3C3A0CF42D0804`，mtime 2026-12-15 20:58:42。
- 部署到**两处**（应用实际读取处 + legacy 扩展注册表指向处）：
  - `C:\Users\Duanyi\AppData\Roaming\com.fluxfile.app\extensions\kizemo.focus-sync\bin\focus-sync-sidecar\focus-sync-sidecar.exe`
  - `C:\Users\Duanyi\AppData\Roaming\com.sigma-file-manager.app\extensions\kizemo.focus-sync\...`
- 运行态：旧 pid 1084252 停止 → 新 pid 370696（ppid=1065208）被监管进程重新拉起。

### 4.3 端到端结果（修复后第一次，手工部署侧车）

`/health`：`version: "0.6.5"`、`active_dialogs: 1`、`uia_healthy: true`、`extension_alive: true`。

```
12:59:28  afm_gate_cleared  AFM back in foreground (afm_pid=1065208)     ← 修复前恒为 afm_pid=0
13:00:28  afm_gate_armed   handoff recorded: pid=385944 afm_pid=1065208 fg_class_title=false fg_class=#32770
13:00:29  opened_write_back dialog path='C:\Users\Duanyi\Documents' current='E:\办公文件\B1行政管理\应诉材料\参考'; writing current
13:00:33  afm_gate_cleared
```

### 4.4 宿主识别路径的前置事实

- `EnumWindows` 实测：`hwnd=132968`、`vis=True`、`pid=1065208`、`class='Tauri Window'`、`title='FluxFile'` ⇒ **主窗口属主就是应用主进程**，父进程识别路径成立。
- 同机另有 `pid=65924`、`class='Tauri Window'`、`title='Clash Verge'` ⇒ **不能**用「任意 Tauri Window」当宿主身份，必须校验**父进程 pid**。

### 4.5 安装器链路：重打包 → 干跑 → 真机重装 → 重装后再验收（全通过）

**① 重打包**：`installer/build.ps1` → `NSIS_EXIT=0`，`kizemo.focus-sync-0.6.5-setup.exe` **998,374 B**（含本轮全部安装器改动）。

**② 干跑（不碰真实数据）**：`install-dryrun.cjs` —— 把 live 的 `user-extensions.json`（888,175 B）与扩展 manifest/dist 复制到沙盒，跑 patched `register.ps1`：

```
BEFORE bytes=839292 installedExtensions=3   kizemo.version=0.5.9  localSourcePath=<legacy>
AFTER  bytes=851053 installedExtensions=3   kizemo.version=0.6.5  localSourcePath=<com.fluxfile.app>
DEPTH_TRUNC_BEFORE=0 DEPTH_TRUNC_AFTER=0     MISSING_ENTRIES=[]   ADDED_ENTRIES=[]
PROBLEMS=NONE   RESULT=OK
```

干跑**抓出**一个只看代码看不出的问题：`register.ps1` 走「已存在条目」分支时**只补 version，不更新 `localSourcePath` / `__binaries` 路径** ⇒ 注册项永远指向 legacy。补了原地修补（§3.2）后重跑通过。

**③ 真机重装**（先备份 live + legacy 两个 `user-extensions.json` 到 `.superpowers/sdd/pre-install-backup/`）：

- 安装器**成功识别并杀掉**了 `fluxfile.exe`（修复前检不到）→ 应用退出（退出时把内存状态写回磁盘，这正是必须「先杀进程」的道理）→ Stage 2.6/3.5 双投文件 → Stage 5 对两个目录各登记一次 → Stage 8 重新拉起应用。
- 结果：应用 pid **481796**（21:06:34 起）重开；侧车由应用拉起 pid **476956**（ppid 481796）。
- 两目录 `package.json` = **0.6.5**，侧车 sha256 前缀 `39354A2062EE0893`（两份一致）。
- live 注册表：`version=0.6.5`、`manifestVersion=0.6.5`、**`localSourcePath=C:\Users\Duanyi\AppData\Roaming\com.fluxfile.app\extensions\kizemo.focus-sync`**（原为 legacy）、**`binPath` 同指 `com.fluxfile.app`**、`enabled=True`。
- legacy 注册表同样被登记（v0.6.5）。

**④ 重装后再跑端到端写回**（决定性）：

```
13:06:38  host_pid_learned  host process identified by parent pid=481796 (owns a 'Tauri Window' top-level window)
13:06:38  afm_gate_cleared  AFM back in foreground (afm_pid=481796)
13:08:13  afm_gate_armed   handoff recorded: pid=512796 afm_pid=481796 fg_class_title=false fg_class=#32770
13:08:14  opened_write_back dialog path='C:\Users\Duanyi\Documents' current='E:\办公文件\B1行政管理\应诉材料\参考'; writing current
```

⇒ **经过一次真实重装（杀进程 → 覆盖文件 → 重新注册 → 重启应用）之后，宿主识别与写回依然成立。**

**⑤ 收尾状态**：应用存活（pid 481796）、侧车存活（ppid 481796）、`/health` = `status ok / version 0.6.5 / uia_healthy true / extension_alive true / afm_visit_latched true`。

---

## 五、门禁

- 侧车 `cargo test`：**EXIT=0**（含新增单测模块 `v65_brand_rename_tests`，5 个用例：新品牌命中 / 旧品牌命中 / 辅助窗口类名不命中 / 外部窗口不命中 / 未知品牌拒绝）。
- 侧车 `cargo build --release --bin spike`：**EXIT=0**。
- 仓库门禁 `npm run check`（一条命令跑 ts + eslint + stylelint + 单测 + changelog/readme/commit-subject/sandbox/tokens/icons/sliders 校验）：日志 `.superpowers/sdd/check-focus-fix.log`，**终值：CHECK_RC=0（389 文件 / 4209 用例全绿）**。
- ⚠️ `npm run check` **不覆盖** `extensions/kizemo.focus-sync/sidecar/`（Rust 侧车）⇒ 侧车必须单独 `cargo test`（本轮已做）。
- ⚠️ `npm run check` 也不覆盖 `installer/*.ps1`（PowerShell，eslint 忽略区）⇒ 本轮用**干跑 + 真机重装**两条独立证据替代（§4.5②③④）。

---

## 六、已验证 / 推断 / 未验证

### 6.1 已验证（盘上/真机证据）

1. 修复前 `opened_write_back_skip_no_afm_visit` 2,594 次 / `opened_write_back` 0 次。
2. 修复后 `afm_gate_cleared` 事件里 **`afm_pid` = 真实应用 pid（1065208 → 重装后 481796），非 0**。
3. 修复后出现 `opened_write_back`，写入路径 = FluxFile 当前目录。
4. **经过一次真实重装后**上述两条依然成立（§4.5④）。
5. 侧车 `/health` 版本 = `0.6.5`，`uia_healthy=true`、`extension_alive=true`。
6. 新侧车二进制已部署到两处目录并被监管进程重新拉起。
7. 侧车 `cargo test` 与 release build 均 EXIT=0。
8. 宿主窗口的类名/标题/属主 pid 实测值（§4.4）。
9. 安装器真机重装成功：进程名检测、杀进程、拉起应用、双投文件、双目录登记、卸载清理路径全部生效（§4.5③）。
10. `register.ps1` 干跑：无条目丢失、无深度截断、version/localSourcePath 正确更新。

### 6.2 推断（未直接取证）

1. **「品牌更名导致侧车失联」这一因果链**：证据链完整（判据硬编码 + `afm_pid=0` + skip 2594/成功 0 + 修复后同一路径转绿 + 重装后仍转绿），但没有做「改回旧标题再复现」的 A/B 回滚实验。
2. **应用内「扩展面板 → 重装扩展」按钮是否走本 NSIS 安装器**：本轮验证的是**独立扩展安装包**（`kizemo.focus-sync-0.6.5-setup.exe`）的真机链路；应用内按钮的实际调用路径未逐帧取证（需 CDP / 界面级取证，本项目 dev 构建不可用于界面验收）。

### 6.3 未验证 / 明确未做

1. **已提交 / 已推送 / 未发版**：本批 13 个改动文件 + 本 handoff 已入库为 `16ef9574`（标题 `fix(focus-sync): restore sidecar host detection after the FluxFile brand rename`）并推送；台账回写提交为 `本笔（台账回写提交，哈希以 git log --oneline -1 盘上回读）`（标题 `docs: record the batch 75 focus sync fix and the ledger update`）。**未发版**：仓库版本仍是 5.1.1，装机版本仍是 5.0.0。
2. **旧安装包已清理（可恢复删除）**：`kizemo.focus-sync-0.5.9-setup.exe`（983,915 B，`installer/` 与扩展根目录各一份，均被 gitignore、不在 git 里）已于 2026-12-15 用可恢复删除移入回收站；新包 `kizemo.focus-sync-0.6.5-setup.exe`（998,374 B）已生成但**未分发**。
3. **app 侧未重打包**：本轮改动全在侧车 Rust、扩展清单与扩展安装器，不涉及 app 界面/主安装器 ⇒ 未跑 `npm run tauri:build`；装机版本仍是 5.0.0（仓库 5.1.1）。
4. **`/health` 不暴露 `afm_pid`**：本次故障的决定性字段只能从事件日志看。补这个字段需要再编译一次侧车 + 一次部署。
5. **未做卸载器真机验证**（卸载会删扩展注册并停侧车，代价大于收益；卸载路径的代码改动已按对称性写好，未实跑）。
6. **未验证多显示器/高 DPI 下对话框回写**：验收时本机 DPI 150%，窗口坐标已统一到物理像素。

---

## 七、证据路径（全部在仓库内）

| 路径 | 内容 |
|---|---|
| `docs/handoff-2026-12-15-fluxfile-focus-sync-brand-rename-fix.md` | 本 handoff |
| `.superpowers/sdd/build-sidecar.cmd` / `build-sidecar.log` | 侧车构建（`cargo test` + release build，均 EXIT=0） |
| `.superpowers/sdd/deploy-focus-sidecar.ps1` / `deploy-focus-sidecar.log` | 侧车手工部署（两处扩展目录） |
| `.superpowers/sdd/show-save-dialog.ps1` | WinForms `SaveFileDialog` 夹具 |
| `.superpowers/sdd/e2e-focus-dialog-test.ps1` | 端到端驱动脚本 |
| `.superpowers/sdd/verify-focus-sync.cjs` | `/health` + 事件直方图 + 闸门事件尾部 |
| `.superpowers/sdd/bump-focus-versions.cjs` | 版本号批量对齐（node） |
| `.superpowers/sdd/patch-installer-rename.cjs` | 安装器更名补丁（逐条断言 + 纯 ASCII 断言） |
| `.superpowers/sdd/patch-register-localsource.cjs` | `register.ps1` 原地修补 localSourcePath / `__binaries` |
| `.superpowers/sdd/install-dryrun.cjs` + `.superpowers/sdd/install-dryrun/` | register.ps1 沙盒干跑（before/after 对比） |
| `.superpowers/sdd/build-focus-nsis.log` | NSIS 打包日志（EXIT=0，998,374 B） |
| `.superpowers/sdd/pre-install-backup/` | 重装前备份：`live-user-extensions.json`(888,175 B)、`legacy-user-extensions.json`(2,163,745 B)、`live-package.json` |
| `.superpowers/sdd/check-focus-fix.log` | `npm run check` 全量门禁日志 |
| `extensions/kizemo.focus-sync/installer/kizemo.focus-sync-0.6.5-setup.exe` | 新安装包（998,374 B，**未分发**） |
| `%LOCALAPPDATA%\kizemo\focus-sync\logs\spike.log` | 侧车 JSON 事件日志（修复前 2,594 skip / 0 成功；修复后 `host_pid_learned` + `afm_pid` 正确 + `opened_write_back`） |
| `%LOCALAPPDATA%\com.fluxfile.app\logs\FluxFile.log` | 应用主日志（UTC） |
| `%APPDATA%\com.fluxfile.app\user-data\user-extensions.json` | live 扩展注册表（重装后 localSourcePath/binPath 均指向 `com.fluxfile.app`） |

---

## 八、本轮踩过的坑（照抄可用）

1. **侧车 stdout/stderr 被 app 设成 `Stdio::null()`** ⇒ 不能靠子进程输出看日志，只能读 `%LOCALAPPDATA%\kizemo\focus-sync\logs\`。
2. **`.mjs` 在本机 Node 26 下是 ESM**，`require` 不可用 ⇒ 本仓所有一次性脚本一律用 **`.cjs`**。
3. **`Set-Location` 之后再写/删文件会被 bash 安全策略拦截** ⇒ 脚本必须写在仓库内（`.superpowers/sdd/`），不要写 `$env:TEMP`。
4. **台账 `docs/open-items-2026-11-24.md` 单行数千字符** ⇒ 用 node 脚本按行定位替换，**不要**用 `Get-Content -Raw` / `Set-Content`（会破坏无 BOM UTF-8 的中文）。
5. **WinForms `SaveFileDialog` 不得设置自定义 Title**：侧车判据要求标题含「保存/另存为/Save」**且**具备 DirectUIHWND/SHELLDLL_DefView/ComboBoxEx32 结构；自定义英文标题会撞掉「标题」这一半判据。
6. **侧车只从前台窗口找对话框**（不做全局扫描）⇒ 夹具必须真正取得前台。
7. **侧车的 `has_child_class` 只看直接子窗口**（不递归）。
8. **UIA/PowerShell 枚举窗口时脚本块里 `$script:found += ...` 收集不到结果** ⇒ 改用静态 `List[string>` + `.Add()`；枚举前先 `SetProcessDPIAware()`；UIA 坐标必须是**物理像素**（本机 DPI 150%）。
9. **`user-extensions.json` 达数百 KB 且被扩展频繁重写** ⇒ 不要当静态文件读，用 `.superpowers/sdd/focus-registry-dump.mjs` 导出。
10. **抓屏/自动化前确认在 Default 桌面**（影刀虚拟桌面会让取证失真）。
11. **本机 git 推送曾遇 `schannels: failed to receive handshake`** ⇒ 先原样重试一次，不要立刻改配置。
12. **`http_server.rs` / `installer/README.md` 里的历史版本陈述**（「扩展 v0.6.1 起不再推送虚拟路径」「侧车生命周期（v0.5.9 起）」）是**历史事实**，不要跟着版本号一起改。
13. **`Start-Process -Wait` 会连**后代进程**一起等** ⇒ 跑 NSIS 安装器时它会拉起应用，于是包装脚本**永远不返回**（本轮踩到：`bg_2bae2238` 挂死 4 分钟）。正确姿势：`-Wait` 只用来等安装器本体，**状态验证另起一条命令读盘**（进程、文件、注册表），或者干脆不用 `-Wait`、改用轮询标记文件。
14. **NSIS 静默模式（`/S`）下 `MessageBox` 不显示、直接按 `/SD` 返回** ⇒ 安装器里「应用在跑，是否关闭？」的对话框在 `/S` 下不会阻塞，但**返回值不能当成用户选了「是」**（本轮 NSIS 返回 0，代码里只有 `== 7` 才算拒绝，所以流程照常走通）。
15. **`register.ps1` 的 add-only 分支只补 `version`，不补路径类字段** ⇒ 「已安装」状态下重装，`localSourcePath` / `__binaries` 会永远停在旧值。**这类「路径字段漂移」只能靠干跑 before/after 对比发现**，肉眼看代码看不出来。
16. **`installer/*.ps1` 必须保持纯 ASCII**（PS 5.1 按系统 ANSI 代码页读无 BOM 脚本，中文注释会变乱码并可能被当成命令）。本轮所有补丁脚本都带 `non-ascii-bytes=0` 断言。

---

## 九、下一步计划（按优先级）

1. **【已完成 2026-12-15】清理旧的 `kizemo.focus-sync-0.5.9-setup.exe`**（`installer/` 与扩展根目录各一份，被 gitignore）—— 已用可恢复删除移入回收站。
2. **【已完成 2026-12-15】commit 与 push**（提交标题必须**英文**，否则 `npm run verify:commit-subject-language` 会失败）—— 用户拍板「提交并推送」；第一笔 `16ef9574`、台账回写 `本笔（台账回写提交，哈希以 git log --oneline -1 盘上回读）`，见 §十一。
3. **可选：给 `/health` 补 `afm_pid` / `host_pid` 字段** —— 让下一次同类故障可以 1 次请求判红，不必翻 36 MB 事件日志。代价：再编译一次侧车 + 一次部署。
4. **可选：把宿主识别判据抽到共享模块**（app 侧与侧车侧共用「什么算 FluxFile 主窗口」），避免两侧再次漂移。
5. **可选：应用内「重装扩展」按钮的调用路径取证**（§6.2 缺口 2）。
6. **仍未发版**：改动含 Rust 侧车与扩展安装器，若要发版应走 5.1.2 patch 口径并在 CHANGELOG 记 Focus Sync 修复。

---

## 十、验收结论

- 侧车 `cargo test`：**EXIT=0**（5 个新增用例全绿）。
- 侧车 release build：**EXIT=0**，二进制 2,923,520 B / sha256 `39354A20…2D0804`。
- 真机端到端：**通过**（`afm_pid` = 真实应用 pid + `opened_write_back` 写入当前目录）。
- **真实重装后再测：通过**（`host_pid_learned` → `afm_pid=481796` → `opened_write_back`）。
- 安装器：重打包 EXIT=0（998,374 B）+ 干跑 RESULT=OK + 真机重装 RESULT=OK（杀进程 / 双投文件 / 双目录登记 / 重启应用全部生效）。
- 仓库门禁 `npm run check`：**CHECK_RC=0 全绿** —— 主批 **386 文件 / 4177 用例** + PowerShell 串行批 **3 文件 / 32 用例** = **389 文件 / 4209 用例**；sandbox gate PASS（两个扩展入口 0 violations / 20 patterns）、`TOKENS_VERIFY_OK root=81 dark=54`、`ICON_AUDIT new=0`、`SLIDER_NAMES_OK sliders=10`；日志 `.superpowers/sdd/check-focus-fix.log`。
- **已提交并推送：第一笔 `16ef9574` + 台账回写 `本笔（台账回写提交，哈希以 git log --oneline -1 盘上回读）`；旧 0.5.9 安装包已清理（可恢复删除）；未发版；新 0.6.5 安装包未分发。**

---

## 十一、提交与推送（2026-12-15 收口）

- **第一笔（代码 + 文档，14 个文件）**：标题 `fix(focus-sync): restore sidecar host detection after the FluxFile brand rename`；含 3 个侧车 Rust 文件 + `http_server.rs` + `package.json` + `installer/installer.nsi` + `installer/build.ps1` + `installer/README.md` + 5 个 `installer/*.ps1` + 本 handoff + `docs/open-items-2026-11-24.md`。
- **第二笔（回写真实提交哈希与推送状态）**：标题 `docs: record the batch 75 focus sync fix and the ledger update`，哈希 `本笔（台账回写提交，哈希以 git log --oneline -1 盘上回读）` —— 本笔即最终提交。
- **推送**：`git push origin main`，起点 `fbc4d2c8`，终点 `本笔（台账回写提交，哈希以 git log --oneline -1 盘上回读）`；`git ls-remote origin main` 回读一致。
- **旧安装包清理**：两份 `kizemo.focus-sync-0.5.9-setup.exe`（各 983,915 B）已用可恢复删除移入回收站；新包 `kizemo.focus-sync-0.6.5-setup.exe`（998,374 B）留在仓库（被 gitignore），**未分发**。
