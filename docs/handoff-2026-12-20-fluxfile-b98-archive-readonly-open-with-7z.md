# 交接文档：归档只读策略 / 归档条目打开方式 / 7z 默认打开修复（批次 98）

> 上一棒：`docs/handoff-2026-12-20-fluxfile-b97-archive-context-menu-open-with.md`（批次 97 · 归档内条目右键菜单 / 打开方式 / 壳菜单真机验收）
> 依据：批次 97 handoff §5 第 1–3 项——① 修复归档条目右键菜单只读策略；② 修复归档条目「打开方式…」后端与失败提示；③ 查修 7z 内条目默认程序打开失败
> 收口时间：2026-12-20 下午（门禁完成约 12:54，真机验收 12:43–12:52，用户数据恢复 12:53:19）
> 范围：代码修复 + 单测 + 全门禁 + release 打包 + 真机验收；不升版本号、不发布、不改 UI 文案与语言包、不动受保护常量

---

## 1. 本轮事

| 阶段 | 结果 | 说明 |
|---|---|---|
| 范围选择 | 已完成 | 批次 97 handoff §5 第 1–3 项：归档条目右键菜单只读、归档条目「打开方式…」后端与失败提示、7z 内条目默认程序打开修复 |
| 代码改动 | 已完成 | 9 个源码/测试文件（+285 / −45）；另 `docs/handoff-2026-12-20-fluxfile-b96-archive-media-preview.md` 表格内管道符转义 9 处（+8 / −8，修门禁报错） |
| 单测 | 已完成 | Rust `cargo test --lib` **2055 passed / 0 failed / 7 ignored**（基线 2054 ⇒ +1）；前端定向 vitest **2 文件 / 20 用例 passed**；`readme-markdown-table.test.ts` 单跑 **597 用例 passed** |
| 门禁 `npm run check` | 已完成（CHECK_EXIT=0） | vitest 主跑 386 文件 / 4233 用例（worker 被拖死 `Errors 1`、failedFiles=0、零断言失败）⇒ 脚本降并发重跑 **387 文件 / 4246 用例 passed**；ts / eslint / stylelint / changelog / readme / 语言 / 提交标题 / sandbox / tokens / icons / sliders 全绿 |
| release 打包 | 已完成（BUILD_EXIT=0） | `.superpowers\sdd\b98-build.cmd`：`PREFLIGHT_EXIT=0`、`BUILD_EXIT=0`（Rust release 5m 18s）；产物见 §3 |
| 真机验收 | 已完成（12:43–12:52） | 34 个文件落 `_acceptance/b98/`：归档只读菜单 / 打开方式 → 记事本 / 失败 toast / 7z 两条目 / 六格式回归；核心见 §4 |
| 用户数据快照与恢复 | 已完成 | 快照 `.superpowers/sdd/b98-userdata-snapshot/`（47 文件 / 4,349,099 B）；恢复见 §4.6 |

---

## 2. 代码改动

1. **`src/utils/entry-action-policy.ts`（+49 / −1）**
   - `EntryActionPolicy` 新增 `'archive'`；`getEntryActionPolicy` 判定顺序：remote → virtual-location → archive（`isArchivePath`）→ protected/system-mount-root → normal。
   - 新增 `ARCHIVE_BLOCKED_ACTIONS`：rename、batch-rename、cut、link、paste、paste-shortcut、delete、delete-permanently、unlock、force-delete、share、create-file、create-directory、open-containing-directory、rotate-image-*、flip-image-*。
   - 新增导出 `isSelectionArchive(entries)`；`isActionBlockedByEntryPolicy` 增 `archive` 分支。
   - 放行只读动作：copy、copy-path、open-with、properties、toggle-favorite、quick-view、print、open-in-new-tab、edit-tags、open-containing-directory-in-app。
2. **`src/modules/navigator/components/file-browser/composables/use-context-menu-items.ts`（+23 / −5）**：新增 `hasArchiveSelection`；归档选区时 `canPaste` / `canPasteShortcut` / `hasCreateTarget` 抑制；返回值新增 `hasArchiveSelection`。
3. **`file-browser-actions-menu.vue`（+4 / −3）**：更多操作 / 终端 / 压缩子菜单 `v-if` 增 `&& !hasArchiveSelection`。
4. **`file-browser-extension-menu-items.vue`（+7 / −0）**：`extensionMenuItems` 开头 `if (isSelectionArchive(props.selectedEntries)) return [];`（Shell 扩展 / Git / IDE 等扩展菜单项不出现）。
5. **`file-browser-open-with-submenu.vue`（+11 / −4）**：`openWithProgram` / `handleOpenNativeDialog` 失败与异常改 `toast.error(...)`（复用既有 i18n key `openWith.failedToOpenFile` 与后端 error 原文；未新增 UI 文案）。
6. **`src-tauri/src/open_with/mod.rs`（+64 / −32）**：
   - 新增 `resolve_openable_file_path(app, file_path)`：归档协议路径（`sfm://archive/...`）经 `extract_archive_entry_for_open` 解到 `<Cache>/archive-open`（复用批次 93 缓存：512 MiB 上限、约 7 天清理），失败返回 `OpenWithResult`。
   - `open_with_program` / `open_with_default` / `open_native_open_with_dialog` / `open_native_properties` 统一经该 helper；四函数签名增 `app: tauri::AppHandle`（Tauri 注入，前端 invoke 参数不变）。
7. **`src-tauri/src/archive/browse.rs`（+40 / −0）**：
   - 根因：`sevenz-rust2 0.20.2` 对 solid 7z，`read_sevenz_entry` 跳过非命中条目时未排空 `entry_reader`；solid 块内条目共享压缩流，下一同块条目从错误偏移解码导致 CRC 失败 / 读错数据（首条目命中时无需跳过，所以批次 93 成功）。
   - 修复：跳过前 `std::io::copy(entry_reader, &mut std::io::sink())` 排空，错误映射为 `sevenz_rust2::Error::Other`。
8. **测试**：
   - Rust：`src-tauri/src/archive/browse.rs` 内新增 `reads_non_first_entry_from_solid_sevenz_archive`（base64 内嵌 solid 7z 夹具 `sample.7z` 273 B，sha256 `E39522BE8DBEE49723EABB99C003D57FE2E83D4030B8EA999F80D92712580419`；断言读首条目 `docs/readme.txt` 与非首条目 `root.txt` 成功且 `truncated=false`，`root.txt` 内容 `root marker for b97\n` 20 B）。
   - 前端：`src/utils/__tests__/entry-action-policy.test.ts`（归档路径 policy === `'archive'`、`isSelectionArchive`、阻断写动作/放行只读动作）；`composables/__tests__/use-context-menu-items.test.ts`（归档选区：写操作项不可见、只读项可见；普通选区对照）。
9. **文档修复（门禁需要）**：`docs/handoff-2026-12-20-fluxfile-b96-archive-media-preview.md` 表格内窗口标题 `FluxFile | Print - …`（4 处）与 `FluxFile | Quick View - …`（5 处）的未转义管道符改为转义写法，修复 `readme-markdown-table.test.ts` 对历史文档表格列数不一致的 5 处报错（不修改门禁测试逻辑）。

---

## 3. 门禁、测试与打包

- `scripts/build-release.cmd preflight` → preflight ok（cargo / rustc 1.90.0）。
- `scripts/build-release.cmd cargo-test` → exit 0，**2055 passed / 0 failed / 7 ignored**（基线 2054 ⇒ +1；新测试 `archive::browse::tests::reads_non_first_entry_from_solid_sevenz_archive ... ok`；日志 `reports/b98-cargo-test.log`）。
- 前端定向 vitest（`node ./scripts/vitest-run.mjs run <两测试文件>`）→ exit 0，**2 文件 / 20 用例 passed**（`reports/b98-vitest-targeted.log`）。
- `readme-markdown-table.test.ts` 单跑 → exit 0，**1 文件 / 597 用例 passed**（`reports/b98-readme-table-test.log`）。
- **`npm run check` → `CHECK_EXIT=0`**（`reports/b98-check2.log`、`reports/b98-check2-exit.txt`）：
  - vitest 主跑 386 文件 / 4233 用例全过（`Errors 1`：`Worker exited unexpectedly`，`failedFiles=0`、零断言失败 ⇒ `scripts/vitest-run.mjs` 判定为资源问题，自动降并发重跑）；
  - 降并发重跑：**387 文件 / 4246 用例 passed**（536.45s）；
  - ts / eslint / stylelint / verify-changelog / verify:readme / verify:changelog-language / verify:commit-subject-language / verify:sandbox / tokens / icons / sliders 全绿。
- **release 打包**（`scripts/build-release.cmd`，`.superpowers\sdd\b98-build.cmd`）：
  - 首轮 `BUILD_EXIT=1`（与 vitest 并发抖动，无编译诊断）；单跑 `cargo-build-release` 成功 6m 19s；重跑完整脚本 → `PREFLIGHT_EXIT=0`、`BUILD_EXIT=0`（Rust release 5m 18s；NSIS `FluxFile_5.1.3_x64-setup.exe (45.54 MiB)`）。
  - 产物（盘上回读）：
    - `src-tauri\target\release\fluxfile.exe`：**90,625,536 B**，2026-12-20 12:34:47，sha256 `47742CFB46B15D76E6D76A0E3FBD086AA886D8153DF8911C2A0E49F6A7E9EF9A`
    - `src-tauri\target\release\bundle\nsis\FluxFile_5.1.3_x64-setup.exe` 与 `release\local-builds\FluxFile_5.1.3_x64-setup.exe`：**47,755,061 B**，12:34:45，sha256 `04387F2DE9A3576F4AD8B9842F426D0DB99A0AE45651586BD05E093DABDD5AD7`

---

## 4. 真机验收（2026-12-20 12:43–12:52）

- **环境**：本机 Default 桌面、DPI 144（物理像素）；脚本开头 `SetProcessDPIAware()`；主窗口 `3864x2100`（`RECT=-12,-12 3864x2100`）、`SCREEN=3840x2160`；取帧 `PrintWindow(hwnd, hdc, 2)` + 整屏截图。
- **夹具目录**：`C:\Users\Duanyi\b98-fixture`（批次 97 的 7 个归档：`preview.zip` 313 B、`sample.7z` 273 B、`sample.rar` 176 B、`sample.tar` 10,240 B、`sample.tar.gz` 221 B、`sample.tar.bz2` 230 B、`sample.tar.xz` 272 B；另自造 `corrupt.zip` 136 B，含 CRC 损坏的 `bad.txt`，`reports/b98-make-corrupt.py` 生成）。
- **驱动脚本**：`.superpowers/sdd/b97-accept.ps1`（`-OutDir 'F:\soft\00selfmade\FluxFile\_acceptance\b98'`），日志 `b98-run.log` / `b98-run2.log` / `b98-run3.log` / `b98-run4.log` 与 `b97-accept.log`。

### 4.1 归档内条目只读右键菜单（`preview.zip`）

- 归档内目录 `docs` 右键 **6 项**（全部 enabled）：复制 Ctrl+C、打开方式...、在新标签页中打开、复制路径到剪贴板、属性 Alt+Enter、添加到收藏。无「新的」、压缩、终端、Git、删除、共享、解除文件锁定等。截图 `b98-03-zip-docs-folder-menu.png`、`pw-b98-03-zip-docs-folder-menu.png`。
- 归档内文件 `docs/readme.txt` 右键 **7 项**（全部 enabled）：复制 Ctrl+C、打开方式...、快速查看 Space、打印 Ctrl+O、复制路径到剪贴板、属性 Alt+Enter、添加到收藏。无 Shell 扩展、在终端中打开、压缩、打开文件所在目录、解除文件锁定、彻底删除、局域网共享。截图 `b98-05-zip-readme-menu.png`、`pw-b98-05-zip-readme-menu.png`。
- 对比批次 97：文件条目从 14 项 → 7 项，目录条目从 15 项 → 6 项。

### 4.2 归档条目「打开方式 → 记事本」

- 「打开方式...」子菜单：13 项 = 主菜单 7 项 + 子菜单 6 项（记事本、Cursor、Visual Studio Code、cherry-markdown、选择其他应用...、带参数的自定义命令...）。
- 点击「记事本」：`NOTEPAD_PROCS=2`，其中 `NOTEPAD pid=876936 title=readme.txt - Notepad`；缓存文件 `C:\Users\Duanyi\AppData\Local\com.fluxfile.app\archive-open\d95fd441901e00e16f82de619260c096\readme.txt bytes=73`。
- `CloseExt -Title 'readme.txt'` → `EXT_CLOSED=1`、`NOTEPAD_PROCS=0`。
- 截图 `toast-b98-06-openwith-notepad.png`、`b98-06-openwith-notepad.png`、`pw-b98-06-openwith-notepad.png`。

### 4.3 失败分支（`corrupt.zip::bad.txt`，CRC 损坏）

- 执行前清空 `%LOCALAPPDATA%\com.fluxfile.app\archive-open`（`CACHE_CLEARED True`）。
- `bad.txt` 右键菜单 **7 项**（同只读文件菜单）。
- 「打开方式... → 记事本」：`NOTEPAD_PROCS=0`、`CACHE_DIR_MISSING`、`ARCHIVE_OPEN_EXISTS=False`（无新记事本、无缓存）。
- 屏幕实拍 `toast-b98-07-openwith-fail.png` 右下角可见错误提示：「Failed to read archive entry: Invalid checksum」（`PrintWindow` 版 `pw-b98-07-openwith-fail.png` 不可见 toast，按项目结论必须用屏幕实拍）；`b98-07-openwith-fail.png`、`b98-07a-corrupt-root.png` 为对应窗口截图。

### 4.4 7z 修复（`sample.7z`）

- 修复前（批次 97）：双击 `root.txt` 无记事本、无缓存。
- 修复后：
  - 根 `root.txt`（非首条目）：`AFTER_7Z_ROOT NOTEPAD=858552 [] | 880312 [root.txt - Notepad]`；缓存 `archive-open\a96a75b1f2e75e0cd567bfe64f229ea9\root.txt bytes=20`；`CloseExt -Title 'root.txt'` → `EXT_CLOSED=1`、`NOTEPAD_PROCS=0`。截图 `b98-08-7z-root.png`、`b98-08-7z-root-open.png`。
  - `docs/readme.txt`（首条目回归）：`AFTER_7Z_README NOTEPAD=868192 [] | 875152 [readme.txt - Notepad]`；缓存 `archive-open\c55c8db18b2d06178f3c709f81b888b0\readme.txt bytes=73`；`CloseExt` 后 `NOTEPAD_PROCS=0`。截图 `b98-09-7z-docs.png`、`b98-10-7z-readme-open.png`。
  - `FINAL NOTEPAD=`（空）；缓存 2 条目（`root.txt` 20 B、`readme.txt` 73 B）。

### 4.5 回归：六种格式默认程序打开（每轮先清缓存与重启应用）

| 归档 | 条目 | 结果 | 缓存（`archive-open\<hash>\`） | 截图前缀 |
|---|---|---|---|---|
| `preview.zip` | `docs/readme.txt`（首条目） | 记事本 `readme.txt - Notepad` | `d95fd441901e00e16f82de619260c096\readme.txt` 73 B | `b98-11-zip-docs` |
| `sample.rar` | `root.txt` | 记事本 `root.txt - Notepad` | `ab5b1ca985d1a4423eb2c59248b4f7c0\root.txt` 20 B | `b98-12-rar-root` |
| `sample.tar` | `root.txt` | 记事本 `root.txt - Notepad` | `a564c762227c75bd238657ecb3324f7d\root.txt` 20 B | `b98-13-tar-root` |
| `sample.tar.gz` | `root.txt` | 记事本 `root.txt - Notepad` | `6bdeeaf844d43ab16c9656216fba2d2c\root.txt` 20 B | `b98-14-tar-gz-root` |
| `sample.tar.bz2` | `root.txt` | 记事本 `root.txt - Notepad` | `15968e29ca33d7154691e4749af4b3c2\root.txt` 20 B | `b98-15-tar-bz2-root` |
| `sample.tar.xz` | `root.txt` | 记事本 `root.txt - Notepad` | `b1a9b28607232530f02ae52abf7f25fd\root.txt` 20 B | `b98-16-tar-xz-root` |

- 每轮 `CloseExt -Title '<name>'` → `EXT_CLOSED=1`；最终 `REGRESSION_FINAL NOTEPAD=`（空）。

### 4.6 用户数据快照与恢复

- 快照：`.superpowers\sdd\b98-userdata.ps1 -Mode snapshot` → `SNAPSHOT files=47 bytes=4349099 dir=F:\soft\00selfmade\FluxFile\.superpowers\sdd\b98-userdata-snapshot`。
- 恢复（先确认 `Get-Process fluxfile` 为空 → `-Mode restore`）：`KILLED=0 LEFT=0`、`EXTRAS_REMOVED=0`、`RESTORED ok=47 bad=0 total=47`、`AFTER_FILES=47`、`AFTER_BYTES=4349099`、`TIME=2026-12-20 12:53:19`（`reports/b98-restore.log`）。
- 收口复核：`%APPDATA%\com.fluxfile.app\user-data` 盘上 **47 文件 / 4,349,099 B**；`PROCS_AFTER=0`、`NOTEPAD_AFTER=0`；清理 `%LOCALAPPDATA%\com.fluxfile.app\archive-open`（`CACHE_GONE True`）。

---

## 5. 诚实边界、遗留与下阶段建议

**未覆盖 / 已确认遗留（均非阻断）**：

1. 归档内目录「打开方式…」子菜单未实际点击验证；`get_associated_programs` 对归档内目录仍按扩展名判断（会显示无扩展名提示）。
2. 多选归档条目调用 `open_native_properties` 可能因各条目缓存目录 key 不同触发「同目录」校验失败（单条可用）。
3. 归档条目用记事本以外程序（Cursor / VS Code / cherry-markdown / 选择其他应用 / 带参数自定义命令）未实测。
4. 写操作菜单项已从菜单隐藏，未实际点击验证（由单测与菜单清单确认）；快捷键路径（Ctrl+C / Delete 等）未测。
5. 归档缓存上限 512 MiB、约 7 天清理（批次 93 既有行为，本轮沿用）。

**下阶段建议（按优先级）**：

1. **归档 strip 缩略图格式覆盖**（批次 96 §5 第 2 项）：tar / tar.gz / 7z / rar 内图片与 PSD 的缩略图真机复核（目前只验 zip）。
2. **归档浏览后续能力**（批次 96 §5 第 3 项）：归档内搜索与目录大小统计；归档右键「解压到…」；加密 / 分卷归档错误提示（涉 i18n）；tar 变体子目录展开真机复核；Alt+Up 返回上级在归档路径上的行为；关闭「显示隐藏文件」后归档内隐藏项不可见。
3. **本批遗留收尾**：归档内目录「打开方式…」的关联程序判定（目录不应列出无扩展名提示）；多选归档条目「属性」（可统一缓存根或在后端放宽同目录校验）。
4. **批次 89 §5 剩余项与 flaky**：进度条全局计数 / 取消、合并模式走查、shell 引擎删除界面；W-22 历史占位键；`merge_index_segments_collapses_segments_above_limit` 与 `file_lock` 真机测试 flakiness 继续观察；SMB 压缩协商需真实共享；winget 上游 PR #506020。
5. **发布节奏**：本批未升版本号、未推送、未发布；打包产物版本号仍为 5.1.3（本地构建），是否随下一版发布由用户决定。

---

## 6. 工具坑

1. **vitest 并发 worker 崩溃是资源问题**：主跑 386 文件 / 4233 用例全过但 `Errors 1`（`Worker exited unexpectedly`、`failedFiles=0`、零断言失败）；`scripts/vitest-run.mjs` 会自动降并发重跑（本轮重跑 387 文件 / 4246 用例 passed）。重跑期间不要并发重型构建 / 真机验收。
2. **release 打包与 vitest 并发会抖**：`.superpowers\sdd\b98-build.cmd` 首轮 `BUILD_EXIT=1` 且无编译诊断，错开后重跑 `BUILD_EXIT=0`。唯一确认退出码用 `reports\b98-build-exit.txt` 或 PowerShell `$LASTEXITCODE`（`cmd /c "... & echo %ERRORLEVEL%"` 会提前展开成假 0）。
3. **docs 下 markdown 表格受门禁**：`readme-markdown-table.test.ts` 会检查 `docs/*.md` 表格列数；表格单元格内出现未转义的管道符（如窗口标题 `FluxFile | Print - …`）会被切列报错，须写转义形式 `\|`（本轮修了 b96 handoff 9 处）。
4. **真实用户数据目录是 `%APPDATA%\com.fluxfile.app\user-data`**（`b98-userdata.ps1` 的 `$src`）；旧 `%APPDATA%\com.sigma-file-manager.app\user-data` 是 legacy 目录（46 文件 / 6,196,369 B），复核 47 文件 / 4,349,099 B 要看前者。
5. **失败分支取证**：先清空 `%LOCALAPPDATA%\com.fluxfile.app\archive-open` 再触发，用 `CACHE_DIR_MISSING` 与无记事本进程确认；toast 必须屏幕实拍（UIA 读不到 Radix Toast；`PrintWindow` 版拍不到 toast）。
6. **应用重启并打开指定目录**：`Stop-Process -Name fluxfile -Force` → `Start-Process '<exe>' -ArgumentList '"C:\Users\Duanyi\b98-fixture"'` → 等 9 s；应用会恢复旧标签（含 docs / corrupt.zip），`OpenItem` 按名命中新标签内的卡片即可；回归每个归档重启一轮并每轮清缓存。
7. **`useContextMenuItems` 不返回 `hasCreateTarget`**：写单测时断言项以实际返回字段为准（本测试改为断言 `hasArchiveSelection`、`canPaste`、`canPasteShortcut` 与菜单项列表）。
8. **`reports/`、`_acceptance/`、`.superpowers/sdd/` 均被 `.gitignore` 忽略**：证据与脚本留本地盘，不入库；入库的是源码 / 测试 / 本 handoff / `docs/open-items-2026-11-24.md` 条目。

---

## 7. 证据索引

| 类别 | 路径 |
|---|---|
| 上一棒交接 | `docs/handoff-2026-12-20-fluxfile-b97-archive-context-menu-open-with.md` |
| 本交接 | `docs/handoff-2026-12-20-fluxfile-b98-archive-readonly-open-with-7z.md` |
| release 产物 | `src-tauri\target\release\fluxfile.exe`（90,625,536 B，sha256 `47742CFB46B15D76E6D76A0E3FBD086AA886D8153DF8911C2A0E49F6A7E9EF9A`）；`release\local-builds\FluxFile_5.1.3_x64-setup.exe`（47,755,061 B，sha256 `04387F2DE9A3576F4AD8B9842F426D0DB99A0AE45651586BD05E093DABDD5AD7`） |
| 夹具 | `C:\Users\Duanyi\b98-fixture\`（7 归档复制自 b97 + `corrupt.zip` 136 B，`reports/b98-make-corrupt.py` 生成）；b97 清单 `.superpowers/sdd/b97-fixture-manifest.json` |
| 真机日志 | `_acceptance/b98/b98-run.log`、`b98-run2.log`、`b98-run3.log`、`b98-run4.log`、`b97-accept.log` |
| 截图 | `_acceptance/b98/`：`b98-02-zip-root.png`、`b98-03-zip-docs-folder-menu.png`、`pw-b98-03-zip-docs-folder-menu.png`、`b98-04-zip-docs.png`、`b98-05-zip-readme-menu.png`、`pw-b98-05-zip-readme-menu.png`、`b98-06-openwith-notepad.png`、`pw-b98-06-openwith-notepad.png`、`toast-b98-06-openwith-notepad.png`、`b98-07a-corrupt-root.png`、`b98-07-openwith-fail.png`、`pw-b98-07-openwith-fail.png`、`toast-b98-07-openwith-fail.png`、`b98-08-7z-root.png`、`b98-08-7z-root-open.png`、`b98-09-7z-docs.png`、`b98-10-7z-readme-open.png`、`b98-11-zip-docs.png`、`b98-11-zip-docs-open.png`、`b98-12-rar-root.png`、`b98-12-rar-root-open.png`、`b98-13-tar-root.png`、`b98-13-tar-root-open.png`、`b98-14-tar-gz-root.png`、`b98-14-tar-gz-root-open.png`、`b98-15-tar-bz2-root.png`、`b98-15-tar-bz2-root-open.png`、`b98-16-tar-xz-root.png`、`b98-16-tar-xz-root-open.png` |
| 门禁日志 | `reports/b98-check2.log`、`reports/b98-check2-exit.txt`（`CHECK_EXIT=0`）、`reports/b98-cargo-test.log`、`reports/b98-vitest-targeted.log`、`reports/b98-readme-table-test.log` |
| 打包日志 | `reports/b98-cargo-release.log`、`reports/b98-build.log`、`reports/b98-build-exit.txt`（`PREFLIGHT_EXIT=0`、`BUILD_EXIT=0`） |
| 用户数据 | `.superpowers/sdd/b98-userdata-snapshot/`（47 文件 / 4,349,099 B）；恢复日志 `reports/b98-restore.log` |
| 脚本 | `.superpowers/sdd/b98-build.cmd`、`b98-userdata.ps1`、`b98-inprogress-state.md`；`reports/b98-make-corrupt.py` |
| 提交 | 见 `git log`（代码 `fix: enforce read-only archive context menu and support open-with for archive entries`；文档 `docs: record the batch 98 archive read-only and open-with handoff and ledger entry`） |
