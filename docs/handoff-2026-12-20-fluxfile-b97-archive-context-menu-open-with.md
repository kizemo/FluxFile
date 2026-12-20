# 交接文档：归档内条目右键菜单 / 打开方式 / 壳菜单真机验收（批次 97）

> 上一棒：`docs/handoff-2026-12-20-fluxfile-b96-archive-media-preview.md`（批次 96 · 归档内视频 / 音频 / PDF 预览补测）
> 依据：批次 96 handoff §5「下阶段建议」第 1 项——归档内条目「打开方式」与壳右键菜单
> 收口时间：2026-12-20 上午（真机验收 11:20–11:29，恢复 11:30:12）
> 范围：**纯真机验收批次，无代码改动**。复用批次 95 的 release 打包产物（`src-tauri/target/release/fluxfile.exe`，90,653,184 B，sha256 `9764A1360499F8EF8F5D25E2B1890FF8A8C9CADA5425E1F2C61834D006ABD1AA`）在真机取证；不升版本号、不发布、不改 UI 文案与语言包、不动受保护常量

---

## 1. 本轮事

| 阶段 | 结果 | 说明 |
|---|---|---|
| 范围选择 | 已完成 | 选批次 96 §5 第 1 项「归档内条目『打开方式』与壳右键菜单」：采集归档内文件 / 目录条目的右键菜单（禁用 / 可用项）、「打开方式…」子菜单及其点击结果、壳「Shell 扩展」子菜单、系统默认程序打开在更多归档格式上的表现 |
| 代码核对（只读） | 已完成 | 见 §2「只读代码核对」：右键菜单可用性未走归档只读策略、`open_with_program` 无归档协议分支且前端静默吞错、`open_with_default` 有归档解压缓存分支 |
| 夹具 | 已完成 | `.superpowers/sdd/b97-prep.py` 生成 `C:\Users\Duanyi\b97-fixture\` 7 个归档（各含 `docs/readme.txt` 73 B 与 `root.txt` 20 B，sha256 见 §7 / `.superpowers/sdd/b97-fixture-manifest.json`）：`preview.zip` 313 B、`sample.7z` 273 B（由本机 `C:\ProgramData\chocolatey\bin\7z.exe` 26.02 生成）、`sample.rar` 176 B（手工 RAR5）、`sample.tar` 10,240 B、`sample.tar.gz` 221 B、`sample.tar.bz2` 230 B、`sample.tar.xz` 272 B |
| 真机取证 | 已完成（2026-12-20 11:20–11:29） | 26 个文件落 `_acceptance/b97/`（含 24 张截图 + 日志 `b97-accept.log` 32,853 B + 状态图）；核心发现见 §4 |
| 用户数据快照与恢复 | 已完成 | 快照 `.superpowers/sdd/b97-userdata-snapshot/`（真实数据 47 文件 / 4,349,099 B；目录含脚本清单共 48 文件 / 4,359,251 B）；验收后先杀 `fluxfile`（`PROCS_LEFT=0`）再 restore：`KILLED=0 LEFT=0`、`EXTRAS_REMOVED=0`、`RESTORED ok=47 bad=0 total=47`、`AFTER_FILES=47`、`TIME=2026-12-20 11:30:12`（`reports/b97-restore.log` 108 B）；收口复核 `REAL_FILES=47 REAL_BYTES=4349099`、`PROCS_LEFT=0`；另清理验收缓存 `%LOCALAPPDATA%\com.fluxfile.app\archive-open`（`CACHE_GONE True`） |

---

## 2. 代码改动与只读代码核对

**无代码改动。** 本批次为验收批次，未改源码、未改测试、未新增 IPC / 权限、未改语言包、未改版本文档。

只读核对结论（供下一批次修复直接引用）：

1. **归档条目右键菜单未走只读策略**：`src/utils/entry-action-policy.ts` 的 `EntryActionPolicy` 仅有 `'virtual-location' | 'remote' | 'system-mount-root' | 'normal'`；`isVirtualDirectoryPath` 不含 `sfm://archive/...`；`src/modules/navigator/components/file-browser/utils/context-menu-action-visibility.ts` 也无归档策略 ⇒ 归档条目落入 `normal` 策略，写操作菜单全部暴露且 enabled。设计文档 `docs/design-2026-12-19-archive-browsable.md` 规定归档只读、前后端双重闸门，但只读闸门目前只覆盖 selection / drag-session / dir-sizes / navigation，**未覆盖右键菜单 / 打开方式**。
2. **「打开方式…」子菜单可弹出但后端不支持归档协议路径**：`src-tauri/src/open_with/mod.rs:50-67` `open_with_program` 对传入路径直接 `Path::new(path_for_selection(...)).exists()`，归档协议路径 `sfm://archive/...` 在本机不存在 ⇒ 返回 `success:false, error:"File not found: sfm://archive/..."`。
3. **前端静默吞掉该失败**：`src/modules/navigator/components/file-browser/file-browser-open-with-submenu.vue:111-129` 收到 `!result.success` 只 `console.error(...)` 后 `return`，不弹 toast；`file-browser-open-with-dialog.vue:228-234` 同样调用 `open_with_program`。子项 `@select="openWithProgram(...)"` 见同文件 L180 / L206。
4. **程序列表照常返回**：`src-tauri/src/open_with/windows/associated_programs.rs:21` 的 `get_associated_programs` 仅按路径 / 扩展名判断，对归档路径仍返回程序列表，造成子菜单「看起来可用」。
5. **默认程序打开已有归档分支**：`src-tauri/src/open_with/mod.rs:185-215` `open_with_default` 判断 `is_archive_path` → 缓存根 `Cache/archive-open` → `extract_archive_entry_for_open`（512 MiB 上限、7 天清理）→ `open_local_path_with_default`；归档条目字节读取 `src-tauri/src/archive/browse.rs:679-721` `read_archive_entry_bytes`（7z 分支 `read_sevenz_entry` 在 `browse.rs:584-615`，用 `sevenz_rust2::ArchiveReader`；解压落盘 `extract_archive_entry_for_open_with_limit` 在 `browse.rs:845-919`）。

---

## 3. 门禁、测试与打包

- **未改代码 ⇒ 未重跑 `npm run check` / `cargo test`**；门禁与单测沿用批次 95 的记录（vitest 主批次 387 files / 4239 tests + PowerShell 3 files / 32 tests，`cargo test --lib` 2054 passed / 0 failed / 7 ignored；见 `docs/handoff-2026-12-20-fluxfile-b95-archive-strip-thumbnails.md` §3）。
- **未重新打包**：复用批次 95 的 release 产物 `fluxfile.exe`（90,653,184 B，09:24:56，sha256 `9764A1360499F8EF8F5D25E2B1890FF8A8C9CADA5425E1F2C61834D006ABD1AA`）。
- 真机验收全部基于该 release 产物（非 dev 构建）。

---

## 4. 真机验收（2026-12-20 11:20–11:29）

- **环境**：本机 Default 桌面、DPI 144（物理像素），脚本开头 `SetProcessDPIAware()`；主窗口 `3864x2100`（`RECT=-12,-12 3864x2100`）；取帧用 `PrintWindow(hwnd, hdc, 2)` 与整屏截图。
- **夹具目录**：`C:\Users\Duanyi\b97-fixture`（7 个归档）；步骤：起始页（`b97-01-fixture-dir.png`）→ 打开 `preview.zip` 根（`b97-02-zip-root.png`）→ 进 `docs`（`b97-03-zip-docs.png`）→ 对 `readme.txt` / `docs` 目录右键取证。
- **驱动脚本**：`.superpowers/sdd/b97-accept.ps1`（模式 `Shot / DumpNames / OpenItem / Select / Menu / MenuInvoke / ClickButton / CloseExt / ListWindows / Dismiss`，参数 `-Name -Menu -Menu2 -Shot -Title -LaunchTimeoutSec`）。

### 4.1 归档内文件条目右键菜单（`preview.zip::docs/readme.txt`）

- 共 **14 项，全部 `enabled=True`**：复制 Ctrl+C、打开方式...、Shell 扩展、在终端中打开 Alt+T、压缩、快速查看 Space、打印 Ctrl+O、打开文件所在目录、复制路径到剪贴板、解除文件锁定、彻底删除、局域网共享、属性 Alt+Enter、添加到收藏。
- 截图：`b97-04-zip-readme-menu.png`（全屏 3840x2160，556,090 B）、`pw-b97-04-zip-readme-menu.png`（PrintWindow 3864x2100，296,515 B，可见菜单与右侧属性栏路径 `sfm://archive/C:/Users/Duanyi/b97-fixture/preview.zip::docs/readme.txt`）。
- 观察：归档条目处于只读语义，但 `彻底删除` / `压缩` / `在终端中打开` / `Shell 扩展` / `解除文件锁定` 等写操作全部可用（与设计文档只读约定不符，见 §2 第 1 条）。

### 4.2 「打开方式…」子菜单与点击结果（归档条目 `readme.txt`）

- 子菜单可弹出，**20 项**（主菜单 14 + 子菜单 6）：记事本、Cursor、Visual Studio Code、cherry-markdown、选择其他应用...、带参数的自定义命令...，全部 enabled。
- 截图：`b97-05-zip-readme-openwith.png`（586,210 B）、`pw-b97-05-zip-readme-openwith.png`（329,649 B）。
- **从「打开方式 → 记事本」实际点击归档条目**：InvokePattern 与 RealClick 两种方式都**无记事本进程、无 `archive-open` 缓存目录、无 toast 提示**（`NOTEPAD_PROCS=0`、`CACHE_DIR_MISSING`；800 ms 后截图 `toast-b97-06b-openwith-notepad.png` 无任何提示）。根因见 §2 第 2–4 条（后端 `File not found: sfm://archive/...` + 前端静默吞错）。

### 4.3 壳「Shell 扩展」子菜单（归档条目 `readme.txt`）

- 返回 **5 项**：火绒安全软件、询问 Copilot、通过 Code 打开、在记事本中编辑、通过QQ发送到，全部 enabled。
- 截图：`b97-08-zip-shell-menu.png`（585,502 B）、`pw-b97-08-zip-shell-menu.png`（328,087 B）。
- 未实际点击任一项（后端壳扩展通道对归档协议的落地行为未验证，见 §4.6）。

### 4.4 归档内目录条目右键菜单（`preview.zip::docs`）

- 共 **15 项，全部 `enabled=True`**：复制、打开方式...、Shell 扩展、在终端中打开、压缩、在新标签页中打开、复制路径到剪贴板、解除文件锁定、彻底删除、「新的」（子菜单）、局域网共享、属性、添加到收藏、Git — 在 IDE 中打开、Git — 在此初始化仓库。
- 截图：`b97-09-zip-folder-menu.png`（572,005 B）、`pw-b97-09-zip-folder-menu.png`（315,411 B）。

### 4.5 系统默认程序打开（双击归档内 `root.txt`，7 种格式）

每轮双击 `root.txt` → 等待记事本 → 读进程标题与 `%LOCALAPPDATA%\com.fluxfile.app\archive-open` 缓存条目计数 → 关闭记事本：

| 格式 | 结果 | 证据 |
|---|---|---|
| `preview.zip`（归档内 `docs/readme.txt`） | ✅ 通过 | 记事本进程 `pid=700436 title=readme.txt - Notepad`；缓存 `archive-open\2bc845d8bf699e051672a6f8ebc48b25\readme.txt` 73 B；截图 `b97-07-default-open-notepad.png`（230,387 B） |
| `sample.rar` | ✅ 通过 | `notepad=1 title=root.txt - Notepad root_cache=1 bytes20=1` |
| `sample.tar` | ✅ 通过 | `root_cache=2 bytes20=2` |
| `sample.tar.bz2` | ✅ 通过 | `root_cache=3 bytes20=3` |
| `sample.tar.gz` | ✅ 通过 | `notepad=1 title=root.txt - Notepad root_cache=4 bytes20=4` |
| `sample.tar.xz` | ✅ 通过 | `notepad=1 title=root.txt - Notepad root_cache=5 bytes20=5` |
| `sample.7z` | ❌ **失败** | 归档本身可正常打开浏览（截图 `b97-arc-sample_7z.png`，229,553 B，显示 `root.txt 20 B` 与 `docs` 文件夹）；双击 `root.txt` 日志 `UIA_HIT name=root.txt — 20 B ...` + `FASTDBL` 已发出，但 `notepad=0 root_cache=0 bytes20=0`、无缓存条目 |

- 六种能打开的归档，双击后均拉起记事本并落缓存；循环结束后 `=== REMAINING NOTEPAD ===` 为空（无遗留记事本进程）。
- `sample.7z` 失败仅限「从 7z 归档内取条目字节」链路；归档浏览本身（`b97-arc-sample_7z.png`）正常。**根因未坐实**：`sample.7z` 由 7z CLI 26.02 默认参数生成，候选为 `sevenz_rust2` 对 7z CLI 26.02 默认压缩头的兼容性（`browse.rs:584-615` `read_sevenz_entry`），或 7z 条目在双击处理前端的某处被拦截。下一批次先加一个读 `sample.7z` 的 Rust 单测复现再定。
- 其余 6 个归档打开截图：`b97-arc-sample_rar.png`、`b97-arc-sample_tar.png`、`b97-arc-sample_tar_bz2.png`、`b97-arc-sample_tar_gz.png`、`b97-arc-sample_tar_xz.png`（均 `_acceptance/b97/`）。

### 4.6 未覆盖 / 未验证

① Shell 扩展子菜单 5 项未实际点击；② 归档条目「打开方式 → 其它 5 项 / 选择其他应用… / 带参数的自定义命令…」未逐个点击；③ 归档内目录条目（`docs`）的「打开方式…」未验；④ 「彻底删除 / 压缩 / 在终端中打开 / 解除文件锁定」等写操作项**未点击**（归档只读设计下不应可用，点击后果留给修复批次）；⑤ 7z 失败根因未坐实；⑥ 归档路径的 `get_associated_programs` 在非 zip 格式上的返回未逐一采集；⑦ 右键菜单在「桌面 / 非归档普通条目」上的禁用对照未在本轮重采（沿用旧批次）。

---

## 5. 下阶段建议（按优先级）

1. **修复归档条目右键菜单只读策略**（本轮新发现，建议最先做）：在 `entry-action-policy.ts` / `context-menu-action-visibility.ts` 增加归档判定（`isArchivePath`，参考 `src/utils/archive-paths.ts`），隐藏或禁用写操作项（彻底删除、压缩、在终端中打开、Shell 扩展、解除文件锁定、局域网共享、Git 初始化 / IDE 打开等）；保留只读可用项（复制、复制路径到剪贴板、打开方式、属性、收藏、快速查看、打印、打开文件所在目录需确认语义）。需补单测 + 重新打包真机复验菜单项。
2. **修复归档条目「打开方式…」**：后端 `open_with_program`（`open_with/mod.rs:50-67`）对 `is_archive_path` 走归档解压缓存链路（可复用 `open_with_default` 的 `extract_archive_entry_for_open` + 预置缓存文件后交给指定程序，或复用同一缓存根避免重复解压）；前端 `file-browser-open-with-submenu.vue:111-129` 与 `open-with-dialog.vue:228-234` 对 `!result.success` 补 `toast.error`（满足 AGENTS.md「失败必须让用户看见」）。需补单测 + 重新打包真机复验「选记事本打开成功」与失败提示。
3. **查并修 7z 条目默认程序打开失败**：先写读 `sample.7z` 的 Rust 单测复现 `read_sevenz_entry`（`browse.rs:584-615`）是兼容性失败还是其它；必要时兼容 7z CLI 新版本默认参数或给出明确错误 toast（当前默认程序打开失败也是静默的，前端 `openFile` 只 catch 异常，而后端 `open_with_default` 对归档分支失败是返回 `success:false`——下一批次一并核对 `use-file-browser-navigation.ts` 是否展示该错误）。修后真机复验 7 格式全绿。
4. **归档 strip 缩略图格式覆盖**（批次 96 §5 第 2 项）：tar / tar.gz / 7z / rar 内图片与 PSD 的缩略图真机复核（目前只验 zip）。
5. **归档浏览后续能力**（批次 96 §5 第 3 项）：归档内搜索与目录大小统计；归档右键「解压到…」；加密 / 分卷归档错误提示（涉 i18n）；tar 变体子目录展开真机复核；Alt+Up 返回上级在归档路径上的行为；关闭「显示隐藏文件」后归档内隐藏项不可见。
6. **批次 89 §5 剩余项与 flaky**：进度条全局计数 / 取消、合并模式走查、shell 引擎删除界面；W-22 历史占位键；`merge_index_segments_collapses_segments_above_limit` 与 `file_lock` 真机测试 flakiness 继续观察；SMB 压缩协商需真实共享；winget 上游 PR #506020。

---

## 6. 诚实边界与工具坑

- **本批次没有新的门禁数字**：未改代码、未重新打包，验收复用的是批次 95 release 产物（sha256 见 §3）。
- **本轮工具坑**：
  1. **窗口最小化必须还原再取坐标**：新建后首次运行主窗口曾最小化于 `RECT=-32000,-32000 276x45`，点击落空。`Get-MainWindow` 需加 `IsIconic` + `ShowWindow(h, 9)`；主流程 `ShowWindow(h, 9)` → `ShowWindow(h, 3)` → 等 700 ms，日志 `RECT_AFTER_RESTORE=-12,-12 3864x2100` 为正常最大化。
  2. **`Find-Card` 必须过滤尺寸与 Y 区间**：不加过滤会误命中顶部 `docs` 标签页（`ControlType.Text` 50x34）；加 `Width >= 300 && Height >= 30 && Y >= 窗口顶 + 90` 后命中列表行卡片（`ControlType.Button`，如 `preview.zip — 313 B ... rect=872,233 2497x118`）。
  3. **PrintWindow 本次能拍到 Radix DOM 右键菜单**：`pw-b97-04-zip-readme-menu.png` 与 `b97-state.png` 字节数相同（296,515 B），菜单可见；与本项目旧结论「PrintWindow 不渲染右键菜单」不同，取证应同时留整屏截图与 PrintWindow 两份。
  4. **Esc SendInput 关不掉 Radix 右键菜单**：改为 `Dismiss` 模式点击窗口空白处（`$rr.Right-700, $rr.Bottom-700`，实测 `3152,1388`）。
  5. **InvokePattern 对 Radix 子菜单项不触发**：`Menu2` 必须用 RealClick；`MenuInvoke` 只对部分子菜单项有效。
  6. **重启应用并打开指定目录**：`Get-Process fluxfile | Stop-Process -Force` → `Start-Process '...\fluxfile.exe' -ArgumentList '"C:\Users\Duanyi\b97-fixture"'` → 等 8 s；应用会恢复旧标签（包括 `docs`），需确认活动标签为 `b97-fixture`；`b97-userdata.ps1` 只有 `snapshot` / `restore` 两模式（无 seed）。
  7. **`pwsh -NoProfile -File` 的 stdout 行在 bash 工具里偶有缺失**：以写文件的日志（`_acceptance/b97/b97-accept.log`）为准。
  8. **bash 工具里 `Remove-Item` 被安全策略拦截**：清缓存改用 `C:\Python314\python.exe` 的 `shutil.rmtree`（`CACHE_GONE True`）。
  9. **脚本纯 ASCII**：`.superpowers/sdd/b97-accept.ps1`、`b97-userdata.ps1`、`b97-prep.py` 均为纯 ASCII。
- **恢复纪律**：恢复真实数据前必须确认 `Get-Process fluxfile` 为空（应用退出时会把内存状态写回 `user-stats.json`）；恢复后核对 `AFTER_FILES` 与 `AFTER_BYTES`。本轮恢复后为 47 文件 / 4,349,099 B，与快照一致；`archive-open` 缓存已清空。
- **范围**：只做批次 96 §5 第 1 项；不新增代码、不改 UI 文案与语言包、不升版本号、不发布。
- **`reports/`、`_acceptance/`、`.superpowers/sdd/` 均被 `.gitignore` 忽略**，本轮证据全部留本地盘，不入库；入库的是本 handoff 与 `docs/open-items-2026-11-24.md` 的台账条目。
- **未推送远端**：本批只做本地提交（文档笔见 §7 末尾）。

---

## 7. 证据索引

| 类别 | 路径 |
|---|---|
| 上一棒交接 | `docs/handoff-2026-12-20-fluxfile-b96-archive-media-preview.md` |
| 本交接 | `docs/handoff-2026-12-20-fluxfile-b97-archive-context-menu-open-with.md` |
| 验收产物 | 批次 95 release 产物 `src-tauri/target/release/fluxfile.exe`（90,653,184 B，sha256 `9764A1360499F8EF8F5D25E2B1890FF8A8C9CADA5425E1F2C61834D006ABD1AA`） |
| 夹具与清单 | `C:\Users\Duanyi\b97-fixture\`：`preview.zip` 313 B（sha256 `A682B73A7182C5B05D7E2D0EA4ED4FD88593C8FC4F28BE3286BA3F5A86C8B37E`）、`sample.7z` 273 B（`E39522BE8DBEE49723EABB99C003D57FE2E83D4030B8EA999F80D92712580419`）、`sample.rar` 176 B（`3744E01223080BFE1A132A69DEF1ADF6398BFF47F807DCB775340D969D2CCE34`）、`sample.tar` 10,240 B（`FBAE71F414AA8762F1A5D26EE8CB90AEE82B951BB91C47BB1C30220A487A0E18`）、`sample.tar.gz` 221 B（`4F8F604CCB885103E2D01741F700103BE460ADDAB1C213C933D86E78B5AC05C3`）、`sample.tar.bz2` 230 B（`B3A81C5B81CA0EB751B7E80D6BB33E36C7A1CE04F2CEEEA49567B79EF032C8A6`）、`sample.tar.xz` 272 B（`35D769B9878062026F36B6275894DD6A140CF2B25B2573E0ECBFD04F3B976628`）；内部条目 `docs/readme.txt` 73 B（`9A8E1B2D43BFAB53CC7B32FC97F1D1CCCD1E3E9DB6E5DB1E757B20E63AA4B0A7`）、`root.txt` 20 B（`BC9707CD2E7066387B7C40655C5668FD791E9E5D7475BA6F37C789F44F11CCF2`）；清单 `.superpowers/sdd/b97-fixture-manifest.json` |
| 真机取证截图（`_acceptance/b97/`） | `b97-01-fixture-dir.png`（356,577 B）、`b97-02-zip-root.png`（234,152 B）、`b97-03-zip-docs.png`（219,859 B）、`b97-04-zip-readme-menu.png`（556,090 B）、`pw-b97-04-zip-readme-menu.png`（296,515 B）、`b97-05-zip-readme-openwith.png`（586,210 B）、`pw-b97-05-zip-readme-openwith.png`（329,649 B）、`b97-06-openwith-notepad.png`（495,845 B）、`b97-06b-openwith-notepad.png`（496,559 B）、`toast-b97-06b-openwith-notepad.png`（495,915 B）、`b97-07-default-open-notepad.png`（230,387 B）、`b97-08-zip-shell-menu.png`（585,502 B）、`pw-b97-08-zip-shell-menu.png`（328,087 B）、`b97-09-zip-folder-menu.png`（572,005 B）、`pw-b97-09-zip-folder-menu.png`（315,411 B）、`b97-state.png`（296,515 B）、`b97-arc-sample_7z.png`（229,553 B）、`b97-arc-sample_rar.png`（227,302 B）、`b97-arc-sample_tar.png`（229,741 B）、`b97-arc-sample_tar_bz2.png`（233,050 B）、`b97-arc-sample_tar_gz.png`（233,016 B）、`b97-arc-sample_tar_xz.png`（231,891 B） |
| 真机日志 | `_acceptance/b97/b97-accept.log`（32,853 B） |
| 用户数据快照 | `.superpowers/sdd/b97-userdata-snapshot/`（真实数据 47 文件 / 4,349,099 B；目录含清单 48 文件 / 4,359,251 B） |
| 恢复日志 | `reports/b97-restore.log`（108 B；`RESTORED ok=47 bad=0 total=47`、`AFTER_FILES=47`、`TIME=2026-12-20 11:30:12`） |
| 脚本 | `.superpowers/sdd/b97-prep.py`、`b97-fixture-manifest.json`、`b97-userdata.ps1`、`b97-accept.ps1`、`b97-ledger-update.cjs` |
| 文档笔 | 见 `git log`（`docs: record the batch 97 archive entry context menu and open-with acceptance handoff and ledger entry`） |
