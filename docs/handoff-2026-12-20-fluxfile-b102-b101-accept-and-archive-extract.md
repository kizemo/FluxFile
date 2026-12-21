# 批次 102 handoff — 批次 101 真机验收补齐 + 归档内条目「解压到…」实现

- 日期：2026-12-20（21:32–22:0x）
- 上一棒：`docs/handoff-2026-12-20-fluxfile-b101-archive-openwith-and-props.md`
- 依据：用户指令「先排查批次 101 真机验收中『双击 search.zip 后切到 Umi-OCR 标签』的原因并跑通归档目录『打开方式…』与多选条目『属性』两项界面取证，再按 b100 handoff §5 继续推进下一项」
- 范围：① b101 真机验收补齐（Case A / Case B）；② 排查 Umi-OCR 切换异常；③ b100 §5 第 2 项「归档内条目右键「解压到…」」实现（后端 + 前端 + 单测）。不升版本号、不发布、不动受保护常量、未提交。
- 状态：**b101 两项真机界面取证已通过；下一项代码已写完并跑定向校验，未跑全量 `npm run check`、未打 release 包、未做真机验收。**

## 1. 本轮事

| 阶段 | 结果 | 说明 |
|---|---|---|
| b101 异常排查 | 结论：一次性环境干扰，非产品缺陷 | 同构建 / 同夹具 / 同坐标三次重跑全部正常进入归档；磁盘上找不到 5 标签态来源 |
| b101 Case A 归档目录「打开方式…」 | 通过 | 子菜单展开、无「无扩展名」错误；截图 `screen-b101-01-openwith-docs.png` |
| b101 Case B 多选归档条目「属性」 | 通过 | 系统多选属性对话框 `readme.txt, ... 属性`；截图 `screen-b101-03-multiprops.png` |
| 下一项：归档内条目「解压到…」 | 代码完成，定向校验见 §5 | 新 `extractEntries` 归档任务 + 右键菜单单条入口 + 单测 |
| 用户数据 | 已恢复 | 每次运行前后 `RESTORED ok=47 bad=0 total=47`，`AFTER_BYTES=4385578`，`FINAL_RESTORE_OK=True` |
| 全量门禁 / 打包 / 真机验收 / 提交 | 未做 | 见 §6 |

## 2. 批次 101 真机界面验收（release exe 90,746,880 B / 21:07:21）

### 2.1 第一次运行（21:24 失败，已在 b101 handoff §3.2 记录）
桌面 21:02:43 起被锁（21:07 那轮无效）；21:23:45 解锁后启动，21:24:08 双击 `search.zip` 后画面却是 `Umi-OCR` 标签（5 个标签，地址栏 `D:\Program Files\Umi-OCR`）。

### 2.2 重跑时间线（全部成功，`b100-fixture` 夹具 + `search.zip` 35,118 B）
| 轮次 | 时间 | 驱动 | 结果 |
|---|---|---|---|
| 探针 | 21:33:05 READY → 21:33:13 双击 | `.superpowers/sdd/b102-probe.ps1 -Tag p1` | 10 标签保留，第 10 个由 `b100-fixture` 改名 `search.zip`；面包屑 `C: > Users > Duanyi > b100-fixture > search.zip`；归档根 `docs 63 B / images 33.4 KB / nested 59 B / .hidden_note.txt / visible_marker.txt`；截图 `_acceptance/b101/b102-p1-01.png`；日志 `reports/b102-p1.log` |
| Case A 驱动 | 21:34:51 双击 → 21:34:59 归档根 → 21:35:07 右键 | `.superpowers/sdd/b101-drive.ps1` | `ROOT_HAS_DOCS_CARD=True`；菜单 7 项（复制 Ctrl+C / 打开方式... / 在新标签页中打开 / 复制路径到剪贴板 / 属性 Alt+Enter / 添加到收藏 / 标签）；悬停「打开方式...」后子菜单 `SUB item=fluxfile-launcher.exe`（`推荐应用`）；无 `File has no extension`（UIA 与 stdout 都没有）；无「未找到程序」文案；`A_SHOT=True` |
| Case B 驱动（第 3 次尝试） | 21:41:05 进 `docs` → 21:41:24 属性对话框 | `.superpowers/sdd/b101-drive-b.ps1` | 多选 2 项 → 右键 → 属性 → `AFTER_WIN hwnd=33560142 class=#32770 title=readme.txt, ... 属性`；`B_CACHE_SAME_PARENT_DIR=True`；无同目录错误、无「无法打开属性」；`B_SHOT=True` |

### 2.3 判据与证据
- **Case A**（`_acceptance/b101/screen-b101-01-openwith-docs.png`、`pw-b101-01-openwith-docs.png`；`reports/b101-drive-caseA.log`、`_acceptance/b101/b101-accept-caseA.log`）：
  `ROOT_HAS_DOCS_CARD=True`、`A_MENU_TARGET_FOUND=True`、`A_NO_EXTENSION_ERROR_TEXT=True`、`A_NO_EXTENSION_ERROR_STDOUT=True`、`A_NO_PROGRAMS_MSG_UIA=False`、`A_SHOT=True`。截图里目录子菜单只显示「推荐应用: fluxfile-launcher.exe」（本机 Directory 的 OpenWith 注册项），并且没有「选择其他应用...」「带参数的自定义命令...」——与 b101 修复后预期一致。
- **Case B**（`_acceptance/b101/screen-b101-03-multiprops.png`、`pre-b101-03-multiprops.png`、`pw-b101-03-multiprops.png`；`reports/b101-drive-b.log`、`_acceptance/b101/b101-accept.log`）：
  `B_OPEN_DOCS=True`、`B_HAS_README=True`、`B_HAS_GUIDE=True`、`B_MULTI_CLICK=True`、`B_MENU_TARGET_FOUND=True`、`B_PROPS_DIALOG_WINDOW=True`、`B_PROPS_TITLE=readme.txt, ... 属性`、`B_NO_SAME_FOLDER_ERROR=True`、`B_NO_PROPS_FAIL_TITLE=True`、`B_CACHE_FILES_LISTED=True`、`B_CACHE_SAME_PARENT_DIR=True`、`B_SHOT=True`。
  截图可见：`guide.txt` 与 `readme.txt` 同时高亮、状态栏「已选择 2 个项目 63 B (2 个文件)」、系统属性窗口标题「readme.txt, ... 属性」、正文「2 个文件，0 个文件夹 / 类型均为 文本文档 / 位置 全部位于 `C:\Users\Duanyi\AppData\Local\com.fluxfile.app\archive-open\64432e51891889fb80c88f5a7a5b99de` / 63 字节」。
- 缓存目录落盘复核：`archive-open\64432e51891889fb80c88f5a7a5b99de\guide.txt` 26 B、`readme.txt` 37 B（同父目录）。
- 驱动改动（均在 `.superpowers/sdd/`）：`b101-accept.ps1` 增加 `b97.SendKey(vk, scan, flags)`（C# 侧构造 40 字节 `INPUT`）+ `Send-ModDown/Send-ModUp`（`MapVirtualKey` 扫描码），`MultiProps` 改用 `VK_LCONTROL(0xA2)`；新增纯 ASCII `b101-drive-b.ps1`（只跑 Case B）。保存的历史日志：`reports/b101-drive-b-try1.log`、`b101-drive-b-try2.log`、`_acceptance/b101/b101-accept-caseB-try1.log`、`b101-accept-caseB-try2.log`、`try1-single-select-props.png`。

## 3. 21:24「切到 Umi-OCR 标签」排查结论

1. **不能复现**：同 release 构建、同夹具、同坐标 `click=1072,1581` 在 21:33:05 / 21:34:51 / 21:37:07 三次全部正常进入 `search.zip` 归档（见 §2.2）。b101 改动（`open_with` 目录判定、`archive_open_cache_key` 父目录共享）没有导致该现象。
2. **失败态不是磁盘上的任何会话状态**：对 `%APPDATA%\com.fluxfile.app`（含全部 `user-workspaces*.json*` 备份）、`%LOCALAPPDATA%\com.fluxfile.app`（含 `EBWebView` 全量文件字节扫描）、`.superpowers/sdd`、`reports`、`_acceptance` 做全量扫描，**没有任何文件**包含该 5 标签集合（`00数据汇总分析 / L1网站 / output / dist / Umi-OCR`）。快照 `user-workspaces.json` 是 9 个分组、`currentTabGroupIndex=8`（books），启动后 + 夹具参数 = 10 标签，与 READY dump 一致。
3. **应用日志无异常**：21:23:49–21:24:51 `FluxFile.log` 只有 `drag_no_activate` 焦点行与扩展 HTTP 拉取；没有工作区 / 归档 / 崩溃 / 重载记录。21:24:15 窗口曾失焦 3 秒（`WM_ACTIVATE` 0 → 1），符合「外部窗口短暂抢焦点」。
4. **时间背景**：桌面 21:02:43 被锁（第一轮 21:07 全部输入失效，`INPUT_DESKTOP=OPEN_FAIL err=5`），约 21:23:4x 解锁后立即跑第二轮（21:23:45–21:25:17），失败只发生在解锁后的第一轮；之后三轮均正常。
5. **判定**：按现有证据**无法坐实**具体是哪条外部输入 / UI 操作把标签变成 5 个；最可能是桌面解锁后的一次性环境干扰（解锁后的 shell / 启动项 / 其它窗口盖在上面），**不作为产品缺陷处理，登记为观察项**。若再次出现，建议在双击前后 500 ms 内连拍截图并记录 `GetForegroundWindow()` 与 `WindowFromPoint(1072,1581)` 的 pid。

## 4. 下一项：归档内条目右键「解压到…」（b100 handoff §5 第 2 项）

### 4.1 后端（Rust）
- 新增 `src-tauri/src/archive/extract_selection.rs`：
  - `extract_archive_selection_to_directory(archive_path, inner_paths, destination_dir, sink)`：把归档内选区（文件或目录）解到本机目录，返回写出的文件数。
    - 目录选区用 `collect_archive_descendants`（深度上限 1024、条目上限 1,000,000）展开成文件清单；文件选区直接入列；按内部路径去重。
    - 每个文件走 `read_archive_entry_bytes(entry_protocol_path, None)` 读出后按 `safe_relative_path` 写盘（拒绝空段、`.`、`..`、含 `:` 或 `\0` 的段）；进度按文件上报，`sink.check_cancelled()` 支持取消；`truncated` 直接报错。
  - 单测 2 条：`extracts_selected_file_and_directory_descendants_only`（zip 夹具：选 `docs` + `root.txt`，只解出 3 个文件、`skip.txt` 不出现）、`rejects_unsafe_selection_segments`。
- `src-tauri/src/archive/jobs.rs`：`ArchiveJobRequest` 新增 `ExtractEntries { archive_path, inner_paths, destination_dir }`（`kind: "extractEntries"`），在 `run_archive_job_blocking` 中调用上函数，`resultPath` 返回 destination。
- `src-tauri/src/archive/mod.rs`：注册 `pub mod extract_selection;`。

### 4.2 前端（Vue / TS）
- 新增 `src/utils/archive-selection-extract.ts`：`resolveArchiveSelectionExtractRequest(entries)` → `{ archivePath, innerPaths, displayName } | null`。要求选区全部来自同一归档（盘符大小写不敏感）、每个条目内部路径非空、内部路径去重；本地路径 / 混合归档 / 归档根返回 `null`。
- 新增 `src/utils/__tests__/archive-selection-extract.test.ts`（5 用例）。
- `src/stores/runtime/archive-jobs.ts`：`StartArchiveJobRequest` 增加 `{ kind: 'extractEntries'; archivePath; innerPaths; destinationDir }`。
- `file-browser-archive-submenu.vue`：
  - 归档选区（`archiveSelectionRequest` 非空）渲染单条菜单项「解压到…」（文案复用 `fileBrowser.archive.extractToPicker`，目录选择框标题复用 `pickExtractFolderTitle`，**未新增 i18n 键**）→ `openDialog(directory)` → `startArchiveJob({ kind: 'extractEntries', ... })`。
  - `extractableArchiveEntry` 对 `isArchivePath(entry.path)` 返回 `null`（归档内的嵌套 `.zip` 条目不再误触发整包解压子菜单）；`showCompressSubmenu` 对归档选区返回 `false`。
- `file-browser-actions-menu.vue`：`<FileBrowserArchiveSubmenu>` 的 `v-if` 从 `!hasVirtualLocationSelection && !hasArchiveSelection` 改为 `!hasVirtualLocationSelection`。

### 4.3 已知取舍
- 每个文件重新打开一次归档（复用已验证读通道的代价），大选区会慢；
- 解出到目标目录时同名文件直接覆盖，不做冲突提示；
- 不带密码 / 编码选项（归档浏览本身只接受可浏览、未加密的归档）。

## 5. 本轮定向校验（数值盘上回读）
- 定向 vitest：`src/utils/__tests__/archive-selection-extract.test.ts` → `tests 5 passed (5)`，`VITEST_EXIT=0`（`reports/b102-vitest.log`）
- 类型检查：`npm run ts` → `TS_EXIT=0`（`reports/b102-ts.log`）
- Rust 定向测试：`scripts\build-release.cmd cargo-test ... extract_selection` → `2 passed; 0 failed; 2067 filtered out`，`CARGO_EXIT=0`（`reports/b102-cargo-extract.log`）
- 汇总：`reports/b102-checks-summary.txt`
- 收尾终态回读（2026-12-20 收工前）：`PROC_COUNT=0`（fluxfile 进程已清）；`USER_DATA_FILES=47 BYTES=4385578`（与快照一致，夹具已 restore）；`GIT_HEAD=a22f4168`、`GIT_DIRTY=43`（b101 + b102 改动未提交）；release exe 仍为 21:07:21 / 90,746,880 B（含 b101、**不含 b102**），`release/` 最新安装包仍为 5.1.3。

## 6. 诚实边界 / 未覆盖
1. **未跑全量 `npm run check`**（ts + eslint + stylelint + 全量 vitest + 各 verify 脚本）；只跑了定向 vitest、`npm run ts`、Rust 定向测试。改动若触发 eslint/stylelint 规则（例如组件里新 import 的排序）需在全量门禁里确认。
2. **未重新打包 release exe，未做「解压到…」的真机界面验收**（入口未在真机上点过；选目录对话框、状态中心进度、跨格式解出均未验）。
3. 未提交、未推送、未升版本号（仍 5.1.3）、未发布；b101 与 b102 的代码改动都留在工作区。
4. Umi-OCR 异常根因未坐实（见 §3.5），只登记为观察项。

## 7. 下一步建议
1. 跑 `npm run check` 全量门禁并把失败修掉（当前工作区含 b101 + b102 改动）；通过后 `scripts\build-release.cmd` 打包。
2. 真机验收「解压到…」：在 `C:\Users\Duanyi\b100-fixture\search.zip` 归档内选中 `docs`（或 `docs`+`visible_marker.txt`）→ 右键「解压到…」→ 选 `C:\Users\Duanyi\b102-extract-out` → 核对落盘文件字节（`docs/readme.txt` 37 B、`docs/guide.txt` 26 B）与状态中心完成态；建议再对 `sample.tar.gz` / `sample.7z` 各验一次（读通道相同但树构建不同）。验收前后照例 `b100-userdata.ps1 -Mode restore`。
3. b100 §5 第 3 项（进度条全局计数 / 取消、合并模式走查、shell 引擎删除界面、W-22 历史占位键、flaky 观察、SMB 压缩协商、winget 上游 PR）或提交 / 发版节奏（由用户决定）。

## 8. 本轮工具坑
1. **PowerShell 往嵌套值类型字段赋值不可靠**：`$input.ki.wVk = ...` 这种写法构造的按键事件被 `SendInput` 静默吞掉（`events=1` 但 Ctrl 没生效），必须像 `b100-altup.ps1` 一样在 C# 里构造完整 `INPUT` 再 `SendInput`；Ctrl 用 `VK_LCONTROL(0xA2)` + `MapVirtualKey(0xA2, 0)` 扫描码。`b101-accept.ps1` 已补 `b97.SendKey`、`Send-ModDown/Up`。
2. **`OpenWithSub` 收尾两次 Esc 会把归档视图退回上一级**：紧接着的 `Open-Item docs` 找不到卡片。Case A 与 Case B 要拆成两个驱动（`b101-drive.ps1` / `b101-drive-b.ps1`），或在 Case B 前重新双击 `search.zip`。
3. **`Call-Script` 的日志时间戳是命令完成时间**，不是启动时间（`LogLine` 在 `& pwsh ... | Out-String` 之后）；读时间线要按此换算（例如 `[21:24:08] CMD OpenItem` 实际约 21:24:05 开始点击）。
4. 读 `PrintWindow` 结果时，状态栏 / 选中态以 `pw-*.png` 为准，系统属性对话框 / 右键菜单等独立窗口要走 `screen-*.png`（屏幕 BitBlt）。

## 9. 证据索引

| 类别 | 路径 |
|---|---|
| 上一棒交接 | `docs/handoff-2026-12-20-fluxfile-b101-archive-openwith-and-props.md`（末尾已加 §8 补记） |
| 本交接 | `docs/handoff-2026-12-20-fluxfile-b102-b101-accept-and-archive-extract.md` |
| b101 探针与驱动 | `.superpowers/sdd/b102-probe.ps1`、`.superpowers/sdd/b101-drive.ps1`、`.superpowers/sdd/b101-drive-b.ps1`、`.superpowers/sdd/b101-accept.ps1`、`.superpowers/sdd/b100-userdata.ps1` |
| b101 日志 | `reports/b102-p1.log`、`reports/b101-drive-caseA.log`、`reports/b101-drive-b.log`、`reports/b101-drive-b-try1.log`、`reports/b101-drive-b-try2.log`、`_acceptance/b101/b101-accept-caseA.log`、`_acceptance/b101/b101-accept.log`、`_acceptance/b101/b101-accept-caseB-try1.log`、`_acceptance/b101/b101-accept-caseB-try2.log` |
| b101 截图 | `_acceptance/b101/b102-p1-00-before.png`、`b102-p1-01.png` ~ `b102-p1-04.png`、`b101-00-root.png`、`b101-02-archive-root.png`、`b101-02-docs.png`、`screen-b101-01-openwith-docs.png`、`pw-b101-01-openwith-docs.png`、`screen-b101-03-multiprops.png`、`pw-b101-03-multiprops.png`、`pre-b101-03-multiprops.png`、`try1-single-select-props.png` |
| 下一项代码 | `src-tauri/src/archive/extract_selection.rs`、`src-tauri/src/archive/jobs.rs`、`src-tauri/src/archive/mod.rs`、`src/utils/archive-selection-extract.ts`、`src/utils/__tests__/archive-selection-extract.test.ts`、`src/stores/runtime/archive-jobs.ts`、`src/modules/navigator/components/file-browser/file-browser-archive-submenu.vue`、`file-browser-actions-menu.vue` |
| 定向校验 | `reports/b102-vitest.log`、`reports/b102-ts.log`、`reports/b102-cargo-extract.log`、`reports/b102-checks-summary.txt` |
| 扩展测试夹具 | `C:\Users\Duanyi\b100-fixture`（含 `search.zip` 35,118 B） |
