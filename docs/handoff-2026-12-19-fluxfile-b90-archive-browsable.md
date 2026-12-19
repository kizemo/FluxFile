# 交接文档：归档作为可浏览文件夹（批次 90）

> 上一棒：`docs/handoff-2026-12-19-fluxfile-b89-release-5.1.3.md`（批次 89 · 5.1.3 发版 + shell namespace 站点判定 + 搜索语法帮助翻译 + 真机取证）
> 依据：批次 89 handoff §5「下阶段建议」第 1 项「归档作为可浏览文件夹」（即批次 89 §1 第 3 项未完成事项）
> 收口时间：2026-12-19 晚间
> 设计文档：`docs/design-2026-12-19-archive-browsable.md`（5,143 B）

---

## 1. 本轮事

把 zip 归档接入为**只读可浏览文件夹**：浏览已进入归档内部的目录树，支持面包屑返回、复制粘贴被拦截、目录大小统计/拖拽/新建等本地副作用被禁用。本轮**不发布、不升版本号（5.1.3 已发布）、不新增 UI 文案与语言包**。

| 阶段 | 结果 | 说明 |
|---|---|---|
| 设计 | 已完成 | `docs/design-2026-12-19-archive-browsable.md`：路径协议、站点判定、目录模型、只读边界、IPC 复用、错误语义、验收计划 |
| 后端实现 | 已完成 | 新建 `src-tauri/src/archive/browse.rs`；`path_site.rs` 增 `PathSite::Archive`；`dir_reader` 按站点路由归档读取 |
| 前端实现 | 已完成 | 新建 `src/utils/archive-paths.ts`；zip 双击解析为归档路径；路径规范化 / 面包屑 / 地址栏 / 只读守卫适配归档 |
| 单测 | 已完成 | Rust 新增 5 单测；前端新增 `archive-paths.test.ts`（6 用例）并给 3 个既有测试文件追加归档用例；定向与全量均绿 |
| 门禁 | 已完成 | `npm run check` → `CHECK_EXIT=0`（`reports/b90-check.log` 20,484 B）；全量 `cargo test --lib` 复跑 2041 passed / 0 failed / 7 ignored |
| 打包 | 已完成 | `scripts/build-release.cmd preflight` → 0；release `fluxfile.exe` 90,160,640 B；本地安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe`（**不覆盖、不上传**已发布的 `release/FluxFile_5.1.3_x64-setup.exe`） |
| 真机验收 | 已完成 | release 二进制上真机走查归档根 / 子目录 / 面包屑返回 / 粘贴拦截 / non-zip 夹具；权威截图 6 张（`_acceptance/b90/`） |
| 用户数据恢复 | 已完成 | 验收前快照 41 文件；验收后杀进程（`FLUXFILE_PROCS=0`）再恢复，逐文件 SHA-256 核对 `ok=41 bad=0 total=41`（`reports/b90-restore.log`） |

---

## 2. 代码改动

### 2.1 路径协议（设计层）

- 归档路径格式：`sfm://archive/<归档本机绝对路径，正斜杠>::<归档内部路径，正斜杠，根为空>`；分隔符 `::`；`ARCHIVE_SCHEME = "sfm://archive"`（大小写敏感，与 `sfm://remote` 语义一致）。UNC 归档路径会呈三斜杠形态（`sfm://archive//server/share/x.zip::`）。
- 归档内条目**不递归进入内部 zip**、不提供预览/打开通道：双击归档内条目维持 `opensAsFile: true`。
- 首期只支持 **zip**；非 zip 归档返回带 `__ARCHIVE_BROWSE_UNSUPPORTED__` 标记的错误；不做临时解压预览；IPC 契约不变（复用 `read_dir` / `get_dir_entry_with_timeout`）。

### 2.2 Rust（5 文件：1 新增 + 4 修改）

- `src-tauri/src/archive/browse.rs`（新增，约 20 KB）：`ARCHIVE_SCHEME` / `INNER_SEPARATOR` / `ArchivePath`；`is_archive_path` / `parse_archive_path` / `build_archive_path` / `split_inner_segments`；`build_zip_tree`（仅 Zip，非 UTF-8 扫描编码并 lossy 回退，补齐隐式父目录，跳过非法段，非 zip 报 `__ARCHIVE_BROWSE_UNSUPPORTED__`）；`read_archive_dir` / `stat_archive_entry`（根为合成目录：ext=`zip`、size=归档文件字节数、mime=None、目录 size=0、`item_count` 仅在请求时给直接子项数、隐藏项按 `.` 前缀判定、排序 `(!is_dir, name.to_lowercase())`）；5 个单测。
- `src-tauri/src/archive/mod.rs`：`pub mod browse;`。
- `src-tauri/src/path_site.rs`：新增 `PathSite::Archive`；`has_archive_scheme`（大小写敏感，scheme 整段或后跟 `/`）；`site_of` 中在 `Remote` 之后、`ShellNamespace` 之前判定；更新既有单测（含 `archive_paths_are_archive`）。
- `src-tauri/src/dir_reader.rs`：`pub(crate) mod read; pub(crate) mod types;`；`get_dir_entry` / `read_dir` 开头按 `PathSite::Archive` 分别路由到 `stat_archive_entry` / `read_archive_dir`。
- `src-tauri/src/dir_reader/read.rs`：`get_mime_type` 改 `pub(crate)`，供归档目录项复用。

### 2.3 前端（9 源文件：2 新增 + 7 修改）

- `src/utils/archive-paths.ts`（新增，零依赖）：`ARCHIVE_SCHEME`、`isArchivePath`、`parseArchivePath`、`buildArchivePath`、`getArchiveRootPath`、`getArchiveParentPath`、`getArchiveDisplayName`、`getArchiveFileName`，内部 `getLocalParentPath` 处理 `C:/`、UNC `//server/share`、Unix `/` 边界。
- `src/utils/archive-formats.ts`：`BROWSABLE_ARCHIVE_EXTENSIONS = ['zip']`、`isBrowsableArchiveExtension`。
- `src/utils/resolve-navigable-item-target.ts`：本地 zip ⇒ `{ targetPath: buildArchivePath(path), opensAsFile: false }`（进入归档作为目录）。
- `src/utils/normalize-path.ts`：`getPathLeafName` 走 `getArchiveDisplayName`；`getParentPath` 走 `getArchiveParentPath`；`isSameOrDescendantPath` 增归档分支。
- `src/modules/navigator/components/file-browser/address-bar-parts.ts`：archive 分支（parse 失败返回 `[]`；各段 `disableDropTarget: true`；归档段 path=`buildArchivePath(parsed.archivePath, '')`、name=`getArchiveFileName`；递归继承 `Locations` 前置）。
- `composables/use-file-browser-navigation.ts`：`requiresLocalDirectorySideWork` 排除 archive；`init()` 兜底。
- `composables/use-file-browser-selection.ts`：`pasteItems` / `handleExternalDrop` / `createNewItem` 对归档路径早退（只读）。
- `composables/use-file-browser-dir-sizes.ts`、`composables/use-file-browser-drag-session.ts`：归档路径不发起本地副作用。

### 2.4 测试（4 前端文件；Rust 5 单测在 browse.rs）

- 新增 `src/utils/__tests__/archive-paths.test.ts`（6 用例）：构建 / 解析 / 根 / 父路径 / 边界 / 显示名。**定向运行首跑发现 1 个真实边界 bug**（`walks up inner levels, then back to the archive directory` 期望 `D:/` 实得 `null`），修复后重跑 **6 passed（6）**（`reports/b90-vitest-archive.log`，8.15s）。
- 追加归档用例到 `resolve-navigable-item-target.test.ts`、`normalize-path.test.ts`、`address-bar-parts.test.ts`。
- 定向结果：browse 5 passed（`reports/b90-cargo-browse.log`）；前端定向起初 4 文件 74 用例中 1 失败（即上面那个 bug，`reports/b90-vitest-targeted.log` 为修复前日志），修复后 `archive-paths.test.ts` 6/6，且全量门禁 386 文件 / 4216 用例全过。

---

## 3. 门禁、测试与打包

### 3.1 `npm run check`（`CHECK_EXIT=0`）

- 日志：`reports/b90-check.log`（20,484 B，2026-12-19 20:37:28）；退出码文件 `reports/b90-check-exit.txt`（`CHECK_EXIT=0`）。
- vitest 主批次：**386 files / 4216 tests passed**（442.43 s）；PowerShell 重批次：**3 files / 32 tests passed**（115.76 s）。
- ts / eslint / stylelint 全绿；verify-changelog / verify:readme / verify:changelog-language / verify:commit-subject-language 均过；sandbox `RESULT: VALID (0 violations / 20 patterns)`；tokens `root=81 dark=54 exempt=20 alias=6`；sliders `sliders=10 named=10`。

### 3.2 全量 `cargo test --lib`

- 首次全量（`reports/b90-cargo-test.log`，190,729 B；`reports/b90-cargo-full-exit.txt` = `CARGO_TEST_EXIT=101 ELAPSED_SEC=77`）：`2040 passed; 1 failed; 7 ignored; finished in 47.04s`。唯一失败 `file_lock::tests::unlock_on_a_locked_file_reports_that_it_is_still_held`（`file_lock.rs:1151` 断言 `wait_for_holder(..., 45s)`：占用进程没能锁住文件，测不出「被占用」）—— 真机文件锁测试并行满载下的环境性时序失败，与本批改动无关。
- 单跑该测试：**ok（1 passed，1.21 s）**；随后复跑全量（`reports/b90-cargo-test-rerun.log`，189,835 B）：**`2041 passed; 0 failed; 7 ignored; finished in 22.81s`**。
- 定向：`cargo test --lib archive::browse` → 5 passed（0.04 s，`reports/b90-cargo-browse.log`）。

### 3.3 release 打包

- `scripts/build-release.cmd preflight` → `PREFLIGHT_EXIT=0`（Rust 1.90.0 工具链与标准库预检通过）。
- `scripts/build-release.cmd` 成功（约 9 分 45 秒；日志 `.superpowers/sdd/build-release.log`）。
- 产物：`src-tauri/target/release/fluxfile.exe` **90,160,640 B**，2026-12-19 20:36:28。
- 本地安装包：`release/local-builds/FluxFile_5.1.3_x64-setup.exe` **47,663,684 B**（20:36:25）；`publish-bundle-to-release.mjs` 不覆盖已发布同名文件，`release/FluxFile_5.1.3_x64-setup.exe` 仍为已发布的 47,530,193 B（20:00:21）旧内容。**本批未上传、未发布、未升版本号。**

### 3.4 提交与推送

- 代码笔 `4e5c41d2`（`feat: browse zip archives as read-only folders`，18 files / +1201 / −11）。
- 文档笔 `7b6cdc19`（`docs: record the batch 90 archive browser handoff and ledger entry`，3 files / +231 / −1：设计文档、本 handoff、台账）。
- `git -c http.proxy= -c https.proxy= push origin main` → `497629cf..7b6cdc19`，`PUSH_EXIT=0`；远端 `refs/heads/main` 回读 `7b6cdc19e3cb34e32b6eb0fdb4ce10fb2c8c8f13`，与本地 HEAD 相同。
- 随后以一笔 `docs: record the batch 90 commit hashes` 把推送终值补写进本文件与台账；该补记笔的 hash 与远端终值见回答正文（台账中 `批次 90 提交` 行记录代码笔与文档笔）。

---

## 4. 真机验收

- 用户数据快照：`.superpowers/sdd/b90-userdata-snapshot/`（41 文件 + `manifest.json`）。
- 夹具：`.superpowers/sdd/b90-fixture.ps1` 生成 `C:\Users\Duanyi\b90-fixture`：
  - `archive.zip` **846 B**，sha256 `E2B97E0C316841002EF140335068CF294E23C4D53B68E8C8348068D9C75DA5A6`，7 条目：`docs/readme.txt`（14 B）、`docs/nested/notes.md`（8 B）、`images/logo.txt`、`empty-folder/`、`中文目录/说明.txt`、`.hidden.txt`、`space name.txt`；
  - 外部：`regular.txt`（14 B）、`not-browsable.rar`（17 B）、`folder.zip/inside.txt`。
  - 清单 `.superpowers/sdd/b90-fixture-manifest.json`（其中中文名显示为 `????` 是清单写出编码问题，夹具本体正常）。
- 验收脚本 `.superpowers/sdd/b90-accept.ps1`（纯 ASCII）；日志 `_acceptance/b90/b90-accept.log`；截图 `_acceptance/b90/`。
- 执行与证据（`DESKTOP=Default`、HWND=2360496、RECT=-12,-12 3864x2100、FOCUS_OK=True）：
  1. `Launch -Arg C:\Users\Duanyi\b90-fixture` → `b90-01-fixture-dir.png`：夹具目录显示 `folder.zip` / `archive.zip` / `not-browsable.rar` / `regular.txt`。
  2. 双击 `archive.zip` → `b90-02d-archive-root.png`：进入归档根，显示 6 项（`中文目录`、`docs`、`empty-folder`、`images`、`.hidden.txt`、`space name.txt`；用户设置显示隐藏文件，故 `.hidden.txt` 可见）；面包屑 `… > b90-fixture > archive.zip`；信息面板路径 `sfm://archive/C:/Users/Duanyi/b90-fixture/archive.zip::`。
  3. 面包屑回 `b90-fixture` → 选中 `regular.txt` Ctrl+C → 再双击 `archive.zip` → Ctrl+V → `b90-03-paste-blocked.png`：归档根仍 6 项无新增、夹具目录 4 项未变、`archive.zip` sha256 前后一致（`E2B97E0C…DA5A6`）⇒ 粘贴被拦截，归档未被改写。
  4. 双击 `docs` → `b90-04-docs.png`：`nested`（目录）、`readme.txt`（14 B），路径 `sfm://archive/…/archive.zip::docs`。
  5. 双击 `nested` → `b90-06-nested.png`：`notes.md`（8 B），路径 `…archive.zip::docs/nested`，面包屑含 `docs > nested`。
  6. 面包屑点 `docs` 返回上级；再点 `archive.zip` → `b90-07-breadcrumb-root.png`：回归档根 6 项。
  - 非权威/失败过程截图保留：`b90-02-archive-root.png`、`b90-02b-archive-root.png`、`b90-02c-archive-root.png`、`b90-05-back-root.png`（旧双击注入间隔超阈值未打开归档等过程产物，勿作为结论引用）。
- 恢复：先确认 `Get-Process fluxfile` 为空（`FLUXFILE_PROCS=0`），再从快照逐文件恢复并比对 SHA-256：`RESTORED ok=41 bad=0 total=41`、`BEFORE extra= missing=`、`AFTER_FILES=41`（`reports/b90-restore.log`，89 B，20:42:52）。**收口时未再启动 release 应用。**

---

## 5. 下阶段建议（按优先级）

1. **归档浏览后续能力**：rar / 7z / tar 支持（`browse.rs` 走枚举分派 + 非 zip 错误标记替换）；归档内条目打开/预览通道；归档内搜索与目录大小统计；归档右键「解压到…」入口；加密 / 分卷 zip 的错误语义与提示文案（会涉及 i18n）。
2. **补做两项真机复核**：① Alt+Up 返回上级快捷键在归档路径（及本地路径）上的真实行为——本轮 `SendInput` 组合键未触发（见 §6），目前返回上级已由面包屑验证；② 关闭「显示隐藏文件」设置后在归档内 `.hidden.txt` 应不可见（本轮为默认/用户设置显示隐藏文件）。
3. **批次 89 §5 剩余项**：第 2 项剩余真机取证（进度条全局计数、取消、串行 vs 并发耗时、合并模式走查、shell 引擎删除界面）；W-22 历史占位键 538 个与 13 包 changelog 停在 4.0.6；`merge_index_segments_collapses_segments_above_limit` flaky 继续观察；SMB 压缩协商需真实共享；winget 上游 PR #506020。
4. **`file_lock` 真机测试 flakiness**：`unlock_on_a_locked_file_reports_that_it_is_still_held` / `force_delete_on_a_locked_file_reports_failure_instead_of_faking_success` 的 `wait_for_holder(45s)` 在并行满载全量跑时可能超时；若再复现可提高超时或减少并行度，勿把「占用进程没锁上」误判为产品回归。

---

## 6. 诚实边界与工具坑

- **范围**：仅 zip 可浏览；非 zip 只给出带 `__ARCHIVE_BROWSE_UNSUPPORTED__` 标记的错误；不做临时解压、不做归档内条目预览/打开、不递归内部 zip；归档内搜索/大小统计/解压入口未做。
- **只读边界**：粘贴/拖入/新建在归档内早退，未真机逐项验证拖入与新建（代码路径同属 `use-file-browser-selection` 早退）；已真机验证粘贴拦截与 zip 哈希不变。
- **`.hidden.txt` 在截图中可见**：因当前用户设置显示隐藏文件，属预期而非缺陷；设计只保证隐藏判定与排序。
- **Alt+Up 注入未生效**：`b90-accept.ps1` 的 `Combo 'alt+up'` 在归档根与 `docs` 内均未触发返回，改用面包屑完成返回验证；Alt+Up 在归档路径上的真实快捷键行为**未验证**（本地路径同样未验证，可能与本项目键盘注入或快捷键上下文有关）。另一次 `Combo 'enter'` 误把活动标签切到另一标签（`Flux_3Dtripmap`），根因未查明。
- **应用自管双击阈值 300 ms**：`src/constants/index.ts:9` 的 `UI_CONSTANTS.DOUBLE_CLICK_DELAY = 300` 与 `use-file-browser-click-selection.ts:118` 按应用内计时判双击。旧 `DoRealClick` 两次点击间隔（120+60ms 休眠 + 110ms 间隔）超过 300 ms 导致双击不触发；验收脚本新增 `DoFastDblClick`（~40 ms 间隔）后成功。
- **`Find-Card` 精确同名会命中面包屑按钮**：在归档根再次 `OpenItem archive.zip` 时会命中面包屑上同名的 `Button` 而非卡片；脚本执行前需确认所在目录或用面包屑 `ClickButton` 区分。
- **UIA 卡片是整行 `Button`**；冷启动约 1.5 s 内 UIA 可能 `UIA_MISS`；UIA 读不到 Radix Toast（需屏幕 BitBlt）。
- **`publish-bundle-to-release.mjs` 不覆盖已发布同名安装包**：新打包结果落在 `release/local-builds/`。
- **夹具 manifest 中文显示 `????`**：仅清单文件写入编码显示问题，zip 内中文目录在真机界面与归档树中正常。
- **定向 vitest 日志陷阱**：`reports/b90-vitest-targeted.log` 记录的是修复前 1 失败结果；修复后证据看 `reports/b90-vitest-archive.log`（6/6）与全量 `reports/b90-check.log`（4216/4216）。
- **全量 cargo 首次 1 失败为环境时序 flaky**：见 §3.2，单跑与全量复跑均通过；收口以复跑 `2041 passed / 0 failed / 7 ignored` 为准并保留两次日志。
- 脚本必须在 `Default` 桌面；验收前快照、验收后**先杀进程再恢复**并逐文件哈希核对。

---

## 7. 证据索引

| 类别 | 路径 |
|---|---|
| 设计文档 | `docs/design-2026-12-19-archive-browsable.md` |
| 本交接 | `docs/handoff-2026-12-19-fluxfile-b90-archive-browsable.md` |
| 门禁日志 | `reports/b90-check.log`（20,484 B）、`reports/b90-check-exit.txt`（`CHECK_EXIT=0`） |
| 全量 cargo | `reports/b90-cargo-test.log`（首跑 2040/1/7，exit 101）、`reports/b90-cargo-full-exit.txt`、`reports/b90-cargo-test-rerun.log`（复跑 2041/0/7）、`reports/b90-cargo-rerun-exit.txt` |
| 定向测试 | `reports/b90-cargo-browse.log`（5 passed）、`reports/b90-vitest-targeted.log`（修复前 1 失败）、`reports/b90-vitest-archive.log`（修复后 6 passed） |
| 构建 | `src-tauri/target/release/fluxfile.exe`（90,160,640 B，20:36:28）、`release/local-builds/FluxFile_5.1.3_x64-setup.exe`（47,663,684 B） |
| 真机取证 | `_acceptance/b90/b90-01-fixture-dir.png`、`b90-02d-archive-root.png`、`b90-03-paste-blocked.png`、`b90-04-docs.png`、`b90-06-nested.png`、`b90-07-breadcrumb-root.png`、`b90-accept.log` |
| 用户数据快照 | `.superpowers/sdd/b90-userdata-snapshot/`（41 文件 + `manifest.json`） |
| 恢复日志 | `reports/b90-restore.log`（`ok=41 bad=0 total=41`） |
| 脚本 | `.superpowers/sdd/b90-fixture.ps1`、`b90-accept.ps1`、`b90-fixture-manifest.json`、`b90-ledger-update.mjs` |
