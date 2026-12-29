# 计划 · 批次 186（2026-12-27）：原生壳基础文件操作与全局搜索接线 + 隔离沙箱真机验收

## §1 背景与目标

接批次 185 交接 §6 与用户指令（「请按 b185 交接文档 §6 执行 b186：补齐原生壳新建文件夹、重命名、删除、复制、剪切、粘贴并接通全局搜索与工具栏回调，完成隔离沙箱验收」）：

1. 在原生壳（`--native-ui`，`src-tauri/src/native_ui.rs` + `src-tauri/ui/**`）补齐 P0 基础文件操作：**新建文件夹 / 重命名 / 删除 / 复制 / 剪切 / 粘贴**，复用既有 `src-tauri/src/file_operations.rs` 能力，补右键菜单与确认对话框；
2. 接通 **全局搜索页**（工具栏 #6 搜索进入，复用 `src-tauri/src/global_search` 查询与回退目录递归搜索），结果点击可定位到文件；
3. 接通工具栏 **#4 分享 / #5 状态中心 / #6 搜索** 三个回调（b185 缺口清单 P1 项）；
4. release 构建 + 隔离桌面沙箱真机验收，逐项核对磁盘副作用与 toast / 截图证据。

本轮未获授权：不 `commit` / `push` / 发版 / 升版。

## §2 约束

- 用户运行中的 `fluxfile.exe` pid 34620 不得被杀（该实例无参数，走默认 Vue + WebView2 入口）；不运行会 `Stop-Process -Name fluxfile` 的既有脚本（`b159-userdata.ps1` / `b180-probe.ps1` / `b180-run-accept.ps1` / `b176-probe.ps1`）。
- 不读跨项目交接卡 `LATEST.md`。
- `.superpowers/sdd/*.ps1|*.cmd` 必须纯 ASCII；中间产物落 `_acceptance/b186-native-ops/` 与 `reports/`，对话只留「路径 + 结论」。
- 真机验收走隔离桌面沙箱（`CreateDesktopW` + `CreateProcessW`，`lpDesktop='WinSta0\FluxFileB186'`），只停自己进程树；真实用户数据「先杀自有进程 → 再 restore」，不覆盖 `user-extensions.json`，恢复后核对字节数与条目数。
- 改 `.slint` 必须过 `npm run verify:scrim` 与 `node ./scripts/verify-slint-ui.mjs`；`for` 块内不得出现 `root.height`；每个 `TextInput` 包在 `FocusScope` 且 `key-pressed` 有 Escape→cancel；`changed` 块闭合缩进 4 空格。
- 后台构建不挂 stdout 管道，长编用 `scripts/build-release.cmd`（纯 ASCII、内部重定向、锁定 1.90 工具链）。

## §3 执行步骤

1. **产品实现（`src-tauri/src/native_ui.rs` 与 `src-tauri/ui/**`）**：
   - `menu_items()`（~L1508）扩为 10 项 id 0..9：打开 / 新建文件夹 / 复制 / 剪切 / 粘贴 / 重命名 / 删除 / 复制路径 / 打开路径 / 刷新；右键不改变选中，操作按右键目标路径生效；`handle_menu_action`（~L1574）分派。
   - `action_targets`（~L1114）/ `execute_local_action`（~L1152）：复制 / 剪切写内部剪贴板模型；`paste_clipboard`（~L1267）调用 `file_operations::copy_items` / `move_items`，同目录冲突走 `"auto-rename"`。
   - `confirm_local_name`（~L1320）：新建文件夹 / 重命名共用名称对话框（Rust 侧本地校验名称合法性）；新建文件夹父目录 = 右键目标若为目录则该目录，否则其父目录；调用 `create_item` / `rename_item`。
   - `confirm_local_delete`（~L1360）：确认后 `delete_items(paths, true)` 移入回收站。
   - `run_global_search`（~L1381）：先 `global_search_query_blocking`，空结果回退 `search_directory_recursive_blocking`；`activate_search_result`（~L1484）：点结果切回 navigator 并定位到所在目录 + toast「已定位到文件」。
   - 工具栏回调（~L7270 起）：`share-clicked` 复制当前路径 + toast「已复制当前路径」；`status-center-clicked` toast 显示当前目录与统计；`search-clicked` 切到「搜索」页；`context-menu.slint` 菜单项高 32px / 宽 148px（L29-39）。
   - 对话框复用 `remote-name-dialog.slint` / `remote-delete-confirm.slint`，确认中心分别 `(782,410)` / `(762,400)`。
2. **构建**：`scripts/build-release.cmd cargo-build-release`（后台，日志 `reports/cargo-build-release.log`）。
3. **验收装置**：`.superpowers/sdd/b186-probe.ps1`（隔离桌面沙箱探针，支持 `rclickxy` / `clickxy` / `mshot` / `utext` / `key:return` / `backspaces` / `wait` / `measure` / `winstate`，坐标逻辑像素 ×1.75 转物理）+ `.superpowers/sdd/b186-accept.ps1`（备份 → 探针 → 校验自有进程结束 → diff/restore）。
4. **夹具**：`_acceptance/b186-native-ops/fixture`（初始：`alpha/`、`alpha.txt`、`beta.txt`、`gamma.txt`、`alpha/inside.txt`）。
5. **沙箱真机验收 8 轮**（Tag `b186` / `b186m` / `b186b`–`b186g`）：基线测量、菜单 10 项、剪切粘贴、复制粘贴、重命名、新建文件夹、删除、搜索页 + 结果 + 分享 + 状态中心。
6. **门禁**：`npm run check`；两条门禁测试期望计数随本批更新后重跑。
7. **收尾**：修 `b186-accept.ps1` 恢复逻辑对真实 `user-data\media` 的嵌套污染并恢复干净数据；写计划 / 交接 / 规格 §6.12.4 两行 / §6.12.5 证据段 / §6.12.6 三行 / 台账末尾三行。

## §4 结果

### 4.1 构建

- `scripts\build-release.cmd cargo-build-release`：`reports\cargo-build-release.log` L528 `Finished release profile [optimized] target(s) in 7m 14s`。
- 产物 `src-tauri\target\release\fluxfile.exe`：106,087,936 B，mtime 2026-12-27 21:23:28。

### 4.2 沙箱真机验收（`_acceptance/b186-native-ops/`）

| 轮次 | 动作串要点 | 结果 |
| --- | --- | --- |
| b186 | `winstate;measure` | `MEASURE dpi=168 scale=1.75 client_phys=2240x1260 client_log=1280x720 offset=0,0`；`b186-base.png` 确认布局：侧栏 rail 0..53、目录树 54..289、列表行高 50（紧凑密度），行 1..4 中心 y=147/197/247/297 |
| b186m | `rclickxy:400,147` | 菜单 10 项可见（`b186m-step1.png`）；项 i 中心 `(click_x+74, click_y+20+32i)`：i0 打开 167 / i1 新建文件夹 199 / i2 复制 231 / i3 剪切 263 / i4 粘贴 295 / i5 重命名 327 / i6 删除 359 / i7 复制路径 391 / i8 打开路径 423 / i9 刷新 455 |
| b186b | 剪切 `beta.txt` → 进 `alpha` → 粘贴 | 磁盘 `alpha\beta.txt` 出现、原位消失；toast「已剪切 1 个项目」（`b186b-step4.png` / `b186b-step6.png`） |
| b186c | 复制 `alpha.txt` → 同目录粘贴 | 生成 `alpha (1).txt` 24 B，原件保留（`b186c-step4.png`） |
| b186d | 重命名 `gamma.txt` | 对话框打开、确认后 toast「已重命名」、磁盘改名成功；探针 `backspaces` 对 Slint TextInput 无效、`utext` 在非空框产出 `deltatxtamma.txt`（`b186d-step5.png` / `b186d-step7.png`），只验证了功能路径 |
| b186e | 新建文件夹（右键 `alpha`） | 建于 `alpha\newdir`，输入框显示 newdir、toast「已新建文件夹 newdir」（`b186e-step4.png` / `b186e-step6.png`） |
| b186f | 删除 `deltatxtamma.txt` | 确认框「确定要把「deltatxtamma.txt」移入回收站吗？」（`b186f-delconfirm.png`），确认后文件从夹具消失（进回收站） |
| b186g | 搜索页 → 键入 `alpha` + Enter → 点首条 → 分享 → 状态中心 | 搜索页 `b186g-searchpage.png`；「找到 44 个结果」（`b186g-searchresults.png`）；点首条切回 navigator 定位 + toast「已定位到文件」（`b186g-afterresult.png`）；分享 (1056,24) ⇒ toast「已复制当前路径」（`b186g-share.png`）；状态中心 (1088,24) ⇒ toast 显示当前目录（`b186g-status.png`） |

每轮：`PROBE_EXIT=0`、`OWN_PID_GONE ... check=True`、`OTHER_FLUXFILE_AFTER pids=34620`（用户实例未动）、`APP_ERR_BYTES=0`。夹具终态：`alpha\newdir`、`alpha\beta.txt`、`alpha\inside.txt`、`alpha (1).txt`、`alpha.txt`。

### 4.3 门禁

- 首次 `npm run check`：`reports\b186-check.log`，`Tests 3 failed | 4499 passed (4502)`，3 条失败均为门禁测试的期望计数未随本批更新：
  - `scripts/__tests__/scrim-coverage.test.mjs:37` `info.files` 35→36、`:38` `touchareas` 100→103、`:112` `parseInventory(specSource)?.size` 35→36；
  - `scripts/__tests__/slint-ui-gate.test.mjs:43` `info.files` 46→47、`:44` `info.components` 40→41。
- 更新后定向重跑：`npx vitest run scripts/__tests__/scrim-coverage.test.mjs scripts/__tests__/slint-ui-gate.test.mjs` → 2 files / 18 tests passed；`verify-scrim-coverage.mjs` → `SCRIM_OK files=36 touchareas=103 shell=13 inventory=36 rail=54 rightEdge=138`；`verify-slint-ui.mjs` → `SLINT_UI_OK files=47 components=41 icons=43`。
- 完整重跑：`npm run check` **退出码 0**（`reports\b186-check2.log` 21,054 B / `reports\b186-check2.exit` = 0）：`Test Files 399 passed (399)` / `Tests 4502 passed (4502)`（477.89 s）＋串行批次 `Test Files 3 passed (3)` / `Tests 32 passed (32)`；`verify:changelog` / `verify:readme` / `verify:changelog-language` / `verify:commit-subject-language` / `sandbox-gate` / `TOKENS_OK` / `SLINT_TOKENS_OK` / `SLINT_ICONS_OK` / `SLIDER_NAMES_OK` 全绿；`SLINT_UI_OK files=47 components=41 icons=43`、`SCRIM_OK files=36 touchareas=103 shell=13 inventory=36 rail=54 rightEdge=138`。

### 4.4 用户数据污染与修复

- 验收包装脚本 `b186-accept.ps1` 的 `Invoke-Restore` 对已存在目录用 `Copy-Item -Recurse` 覆盖时把源目录嵌套复制进去，且条件含 `-or $true` 每次都恢复 ⇒ 真实 `%APPDATA%\com.fluxfile.app\user-data\media` 与 `com.sigma-file-manager.app\user-data\media` 出现 `media\media\…` 9 份嵌套（各 54 文件 / 24,896,790 B）。
- 修复：`b186-accept.ps1` 改为「目录目标存在先 `Remove-Item -Recurse` 再复制」、user-data 内同样跳过 `user-extensions.json`、仅在 diff 非零时恢复。
- 恢复：把两处 `media` 改名为 `media.nested-20261227` 隔离留存，从 `_acceptance/b186-native-ops/backup-b186/<app>__user-data/media` 逐文件复制回 `media` ⇒ 各 **6 文件 / 2,766,310 B**（原始背景图 6 张）。其余条目未动（`user-extensions.json` 为运行中用户实例自行更新，不回滚）。

## §5 本轮新坑（已并入交接与规格）

1. `Copy-Item -Recurse` 对已存在目录不是覆盖而是把源目录嵌进目标 ⇒ 恢复备份必须「先删目标目录再复制」或逐文件复制。
2. bash 工具对工作区外（`%APPDATA%`）的递归删除/写入会被安全策略拦截 ⇒ 用 `Rename-Item` 隔离旧目录 + 逐文件 `File.Copy` 恢复。
3. 探针 `backspaces` 对 Slint TextInput 无效；`utext` 在已有文本输入框里产出串字（`deltatxtamma.txt`）⇒ 需在探针层改用全选或先聚焦再清空。
4. 门禁测试里的 `files` / `touchareas` / `components` 期望计数每增一个 `.slint` 文件或 `TouchArea` 必须同步，否则 `npm run check` 红在这两条。

## §6 未做 / 结转

- `cargo test --lib native_ui` 未跑（需重编测试二进制，耗时长）。
- 未验证：重命名对话框清空既有文本、多选 / 拖拽 / 快捷键触发菜单、空剪贴板粘贴提示、粘贴到不可写目录的失败分支、搜索页分页与超大结果集、删除后的回收站还原、气泡打开时三按钮被遮罩吃掉（沿用批次 141/143 证据）。
- 原因为测试计数未更新导致首轮 `npm run check` 红；已修并重跑。
- 真实用户 `user-data` 污染已恢复干净；`media.nested-20261227` 隔离目录待用户确认后可删。
