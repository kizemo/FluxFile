# 交接文档：归档浏览后续能力（批次 100）

> 上一棒：`docs/handoff-2026-12-20-fluxfile-b99-archive-strip-thumbnail-formats.md`（批次 99 · 归档 strip 缩略图格式覆盖真机验收）
> 依据：批次 99 handoff §5 下阶段建议第 1 项——归档浏览后续能力（归档内搜索与目录大小统计；加密 / 分卷归档错误提示；tar 变体子目录展开真机复核；`Alt+Up` 返回上级；隐藏项行为）
> 收口时间：2026-12-20 晚间（真机验收 19:2x–20:18；最终用户数据恢复 20:18:16）
> 范围：归档内递归搜索、归档内目录大小统计、归档浏览错误中文化提示（i18n）、遗留项真机复核；顺带修复真机验收中发现的「Ctrl+F 过滤框点号被吞」缺陷。不升版本号、不发布、不动受保护常量

---

## 1. 本轮事

| 阶段 | 结果 | 说明 |
|---|---|---|
| 范围选择 | 已完成 | 批次 99 handoff §5 第 1 项：归档浏览后续能力（见上） |
| 代码实现 | 已完成 | 后端归档搜索 / 归档目录大小；前端归档错误可翻译提示（17 语言包同步）；过滤框焦点与点号修复 |
| 单测与门禁 | 已完成 | `npm run check` 全绿（388 文件 / 4253 用例）；定向 vitest 8 passed；`cargo test --lib archive::browse::tests` 17 passed |
| release 打包 | 已完成 | 最终包 20:17:01（`scripts/build-release.cmd`，前端 20:12:43 重新构建） |
| 真机验收 | 已完成 | 见 §4；最终包上带点查询 `data.json` / `readme.txt` 命中、`Alt+Up` 归档父级往返、隐藏项关闭态过滤全部通过 |
| 用户数据快照与恢复 | 已完成 | 快照 `.superpowers/sdd/b100-userdata-snapshot/`（47 文件 / 4,385,578 B）；最终恢复 `RESTORED ok=47 bad=0`，盘上 47 文件 / 4,385,578 B、`fluxfile` 进程 0 个 |
| 提交 / 发版 | 未做 | 改动留在工作区未提交（提交信息需英文标题，供后续决定）；未升版本号、未推送、未发布 |

---

## 2. 代码改动（均在仓库根 `F:\soft\00selfmade\FluxFile`）

### 2.1 归档内递归搜索（`sfm://archive/...`）

- `src-tauri/src/archive/browse.rs`
  - 新增 `ArchiveSearchHit` 结构；`collect_archive_descendants(path, max_depth, cap)`（深度 1 = 归档内根的直接子项，递归 `collect_archive_descendants_recursive` 守卫 `depth > max_depth`）；`calculate_archive_dir_size(path) -> (总字节, 文件数, 子目录数)`（子目录数不含自身）。
  - 新增 2 个 Rust 单测：`collects_descendants_with_depth_limit_and_full_archive_paths`、`sums_nested_archive_directory_size`（`archive::browse::tests` 合计 17 passed）。
- `src-tauri/src/global_search/query.rs`
  - `search_directory_recursive_blocking_with_base_dir` 在 remote 分支之后、`if !root.is_dir()` 之前新增 `is_archive_path` 分支 → `search_archive_directory_recursive(...)`：复用 `parse_query_filters`（自由文本 / Everything 过滤条件）、子串粗筛 + 可选容错、`match_cap` 提前收工、按得分+路径排序截断；命中路径保持完整 `sfm://archive/<归档>::<内部路径>`。
  - 临时诊断日志（`[b100dbg]`）与临时调试测试已全部移除；本文件只保留上述归档分支与 `search_archive_directory_recursive`。
  - 说明：归档分支无独立 Rust 单测（真机 + 前端链路覆盖），归档目录树遍历能力由 `archive::browse::tests` 的新函数测试覆盖。

### 2.2 归档内目录大小统计

- `src-tauri/src/dir_size.rs`：新增 `archive_path_size_result`；`run_dir_sizes` 改为 `slots + waiters` 保持入参顺序，归档路径同步填结果，普通目录仍走后台 job；`get_dir_size` 与 `get_dir_sizes_batch` 均生效。
- 前端 `src/modules/navigator/components/file-browser/composables/use-file-browser-dir-sizes.ts`：去掉 `isArchivePath` 守卫，归档路径交由后端统计。

### 2.3 加密 / 分卷 / 不支持格式归档错误提示（i18n）

- `src/utils/translate-archive-error-message.ts`：保留原有映射；新增 `unsupported` 标记与 `/unsupported|not supported/i` → `unsupportedFormat`；`/password|encrypted|decrypt/i` → `encryptedArchive`；`/failed to (open|read)|invalid zip archive|could not find central directory|unexpected eof|unexpected end of file/i`（排除 `no such file|os error 2|cannot find the file`）→ `damagedOrIncompleteArchive`。
- `src/modules/navigator/components/file-browser/composables/use-file-browser-navigation.ts`：readDir 错误改为 `translateArchiveErrorMessage(describeRemoteError(caughtError))`。
- 语言包：`en.json` / `ch.json` 在 `fileBrowser.archive.errors` 新增 3 键 `encryptedArchive`、`unsupportedFormat`、`damagedOrIncompleteArchive`（中文值：「这个压缩包已加密，无法直接浏览。请先用密码解压后再查看。」「该压缩包格式暂不支持以文件夹方式浏览。」「压缩包已损坏、不完整，或缺少分卷，无法读取。」），已跑 `npm run sync-i18n` 同步 17 个语言包。
- 新增前端单测 `src/utils/__tests__/translate-archive-error-message.test.ts`（4 用例）；`use-file-browser-navigation.test.ts` 的 `vue-i18n` mock 补 `createI18n` 桩函数。

### 2.4 真机验收顺带修复：Ctrl+F 过滤框吞点号

- **现象**：归档内（`search.zip` 根）用 Ctrl+F 输入 `data.json` → 界面「无匹配」；同一后端在 Rust 调试单测里用 `data.json` 返回非空，本地目录对照 `data.json` 也命中。
- **根因（后端日志实证）**：`FluxFile.log` 诊断行显示后端收到的查询是 `query="datajson"`（点号被剥掉），不是 `data.json`。链路为：Ctrl+F 快捷键走 `focusFilter()` 打开过滤框，但输入框随 Popover 异步挂载，`file-browser-toolbar-filter.vue` 里单次 `await nextTick()` 后 `filterInputRef` 仍可能为空 ⇒ 焦点没进输入框 ⇒ 按键走 `use-file-browser-filter.ts` 的窗口级兜底输入（`FILTER_TYPING_KEY_PATTERN = /^[\p{L}\p{N}]$/u` 只收字母和数字）⇒ `.` 被丢弃，`datajson` 自然搜不到 `data.json`。矩阵探针（`b100-probe4`）显示 `data` 命中、`json` 命中、`data.` 命中（点号被吞后变 `data`）而 `data.json` / `readme.txt` / `guide.txt` 均不命中，与「点号被吞」完全吻合。
- **修复**（两处）：
  1. `src/modules/navigator/components/file-browser/composables/use-file-browser-filter.ts`：`FILTER_TYPING_KEY_PATTERN` 放宽为 `/^[\p{L}\p{N}.]$/u`（只加点号；`-`、空格等保持原样，已有测试断言仍通过），窗口兜底路径也能拼出带扩展名的文件名。
  2. `src/modules/navigator/components/file-browser/file-browser-toolbar-filter.vue`：抽出 `tryFocusFilterInput()`（`nextTick` 后 ref 仍为空则等待），并新增 `watch(filterInputRef, ...)` 在输入框挂载即补上焦点，消除 Ctrl+F 聚焦竞态。
- **测试**：`use-file-browser-filter.test.ts` 新增 1 条断言（`.` 被接受），该文件 8 passed。

---

## 3. 门禁、测试与打包

- 全量门禁 `npm run check`（最终代码）：**全绿**，日志 `reports/b100-check3.log` —— `ts` / eslint / stylelint 通过，vitest **388 files / 4253 tests passed**，verify-changelog / readme / changelog-language / commit-subject-language / sandbox / tokens / icons / sliders（`SLIDER_NAMES_OK sliders=10 named=10`）通过。
- 定向单测：
  - `node ./scripts/vitest-run.mjs run src/utils/__tests__/translate-archive-error-message.test.ts` → 4 passed。
  - `node ./scripts/vitest-run.mjs run src/modules/navigator/components/file-browser/composables/__tests__/use-file-browser-navigation.test.ts` → 8 passed。
  - `node ./scripts/vitest-run.mjs run src/modules/navigator/components/file-browser/composables/__tests__/use-file-browser-filter.test.ts` → 8 passed（日志 `reports/b100-vitest-filter.log`）。
  - `cargo test --manifest-path src-tauri/Cargo.toml --lib archive::browse::tests` → **17 passed / 0 failed**。
- **最终 release 产物（盘上回读，2026-12-20）**：
  - `src-tauri\target\release\fluxfile.exe`：**90,764,288 B**，2026-12-20 20:17:01，sha256 `0A39BCC83D46CDC1E962EB14D02DBF7CF258E2E5C1AC0FD425B8FD7C70CFC73C`
  - `release\local-builds\FluxFile_5.1.3_x64-setup.exe`：**47,793,508 B**，2026-12-20 20:17:00，sha256 `FCDF07307C38C591F7151C2A73F44A272A95B1BAC85C35C61AA0B47941C837FD`
  - 版本号仍为 5.1.3（未升版）；构建日志 `reports/build-guarded.log`（frontend `built in 10.47s`，20:12:43 产出 `dist/`）。

---

## 4. 真机验收（release 打包产物；用户数据每次验收前后 restore）

- **环境**：本机 Default 桌面、DPI 144；脚本开头 `SetProcessDPIAware()`；主窗口 `Tauri Window`，`PrintWindow` 截图；证据目录 `_acceptance/b100/`，日志 `reports/b100-*.log`。
- **夹具目录** `C:\Users\Duanyi\b100-fixture\`（`.superpowers/sdd/b100-prep.py` 生成，清单 `.superpowers/sdd/b100-fixture-manifest.json`）：
  - `search.zip`（35,118 B）：`docs/readme.txt`、`docs/guide.txt`、`nested/sub/deep/data.json`（42 B，内容 `{"batch": 100, "marker": "deep-data-marker"}`）、`nested/sub/deep/report.txt`、`images/photo.png`、`visible_marker.txt`、`.hidden_note.txt`
  - `sizes.zip`（8,724 B）：`alpha/one.bin` 1024 B、`alpha/inner/two.bin` 2048 B（alpha 合计 3072 B）、`beta/five.bin` 5120 B、`root.bin` 100 B
  - `sample.tar`、`sample.tar.gz`、`sample.tar.bz2`、`sample.tar.xz`（`docs/readme.txt`、`nested/sub/deep/data.json`）
  - `enc_header.7z`（269 B，7z 加密头）、`multi.zip` + `.002`–`.005`（分卷 zip）、`corrupt.zip`（33 B 垃圾文本）、`unsupported_note.txt.gz`（69 B 单文件 gzip）
- **本地对照目录** `C:\Users\Duanyi\b100-local\parent\child\`（`inner.txt`、`data.json` 13 B）。

### 4.1 验收结果总表

| 编号 | 项目 | 判据 / 证据 | 结果 |
|---|---|---|---|
| C1 | 归档内目录大小统计 | `b100-08-sizes.png` 显示 `alpha` = 3.0 KB、`beta` = 5.0 KB、`root.bin` = 100 B；`b100-02-search-root.png` 亦显示 `docs` 63 B / `images` 33.4 KB / `nested` 59 B | 通过 |
| C2 | tar 变体多层嵌套子目录展开 | `sample.tar.gz` 进 `nested/sub/deep` 命中 `data.json`（`b100-09-targz-deep.png`，`C3_TARGZ_NESTED_DEPTH=True`、`C3_TARGZ_DATA_HIT=True`）；`sample.tar.xz` 进 `docs` 命中 `readme.txt`（`b100-10-tarxz-docs.png`，`C3_TARXZ_DOCS=True`、`C3_TARXZ_README_HIT=True`） | 通过 |
| C3 | 加密 / 分卷 / 损坏错误中文化 | `b100-11-err-encrypted.png` 空态显示「无法打开此文件夹 / 这个压缩包已加密，无法直接浏览。请先用密码解压后再查看。」；`b100-12-err-multi.png` 与 `b100-13-err-corrupt.png` 显示「压缩包已损坏、不完整，或缺少分卷，无法读取。」（`DumpNames` 120 条上限未覆盖中文文案，`C4_*_TEXT_VISIBLE=False` 为探针口径限制，以截图为证） | 通过 |
| C4 | 归档内递归搜索（纯字母查询） | `b100-probe2-data.png`：`data` 命中 1 行 `data.json` 42 B，路径 `sfm://archive/C:/Users/Duanyi/b100-fixture/search.zip::nested/sub/deep/data.json`，右上「匹配 1 项」 | 通过 |
| C5 | 归档内递归搜索（带点查询，修复后） | `b100-final-datajson.png`：最终包 `data.json` 命中 1 行（`DATAJSON_NOMATCH=False`、`DATAJSON_ROW_VISIBLE=True`）；`readme.txt` 命中（`READMETXT_NOMATCH=False`，截图 `b100-final-readmetxt.png`） | 通过 |
| C6 | `Alt+Up` 归档父级路径 | 左 Alt 注入（`VK_LMENU 0xA4`，脚本 `.superpowers/sdd/b100-altup.ps1`）：从 `search.zip::docs` 按 `Alt+Up` 回到归档根（`UP1_AT_ARCHIVE_ROOT=True`，`b100-probe3-up1.png`），再按一次回到本地父目录 `C:\Users\Duanyi\b100-fixture`（`UP2_AT_LOCAL_PARENT=True`，`b100-probe3-up2.png`） | 通过 |
| C7 | 关闭「显示隐藏文件」后归档内隐藏项 | 临时把 `user-data/user-settings.json` 的 `"navigator.showHiddenFiles": true` 改为 `false`（`HIDDEN_PATCHED=True`）后启动：归档根 UIA 不含 `.hidden_note.txt`（`HIDDEN_OFF_NOTE_VISIBLE=False`），`b100-final-hidden-off.png`；验收后已从快照恢复 | 通过 |
| C8 | 不支持格式（`unsupportedFormat`） | 仅单测覆盖（`translate-archive-error-message.test.ts` 含 `unsupported` 映射）；真机入口未取证：`.gz` 不在 `BROWSABLE_ARCHIVE_EXTENSIONS`，双击不进入归档浏览；`Start-Process fluxfile "sfm://archive/...::"` 启动参数不当作归档路径（`b100-14-err-unsupported.png` 拍到旧标签页） | 未取证（登记遗留） |

### 4.2 缺陷定位过程（点号被吞）

- `reports/b100-probe4.log` 矩阵：`data` 命中、`data.json` 无匹配、`readme` 命中、`readme.txt` 无匹配、`guide.txt` 无匹配、`data.` 命中、`json` 命中。
- `reports/b100-probe5.log` 本地目录对照：`data.json` / `data` / `txt` / `inner.txt` 全部命中 ⇒ 排除前端 matcher 与通用递归检索。
- `reports/b100-probe6.log` 诊断版（临时 `log::warn!`）：`FluxFile.log` 出现 `[b100dbg] recursive-enter ... query="datajson"` 与 `archive-search ... query="datajson" text="datajson" ... descendants=12 ... matched=0` ⇒ 后端收到的查询已丢点号；裁图 `b100-probe6-datajson-crop.png` 显示输入框内容确实是 `datajson`。
- 修复后在最终包上复验（C5）通过；诊断日志与临时调试测试已从源码移除。

### 4.3 用户数据快照与恢复

- 快照：`.superpowers/sdd/b100-userdata-snapshot/`（47 数据文件 / 4,385,578 B，另有脚本生成的 `manifest.json` 不计入 user-data 统计）。
- 各轮验收（drive / probe / probe2–7）每次都先 `restore` 再启动、结束杀进程后再 `restore`；最终一次（20:18:16，`reports/b100-probe7.log`）`FINAL_RESTORE_OK=True`，`RESTORED ok=47 bad=0 total=47`，盘上复核 `user-data` **47 文件 / 4,385,578 B**，`Get-Process fluxfile` **0 个**。

---

## 5. 诚实边界、遗留与下阶段建议

**诚实边界 / 未覆盖**：

1. **不支持格式真机入口未取证**：`unsupportedFormat` 仅由前端单测覆盖（见 C8 原因）；要真机取证需从地址栏/路径框导航到 `sfm://archive/...::` 或增加可浏览格式。
2. **`Alt+Up` 注入方式**：通用 `VK_MENU(0x12)` 的 SendInput 在本地对照与归档上都不触发 `goUpDirectory`；改用 `VK_LMENU(0xA4)` + 扫描码后正常。真实键盘左 Alt 与注入一致；右 Alt（AltGr）未测。
3. **归档内搜索 / 目录大小每次重新 `build_archive_tree`（`archive::browse::read_archive_dir` 既有行为）**：未做缓存/增量索引，大归档会稍慢，属已知设计取舍。
4. **隐藏项关闭态验收改的是 live `user-settings.json` 的 `navigator.showHiddenFiles`**，验收后已用快照恢复；设置页 UI 切换路径未单独点验。
5. **分卷 / 损坏错误分类依赖错误文案正则**：本轮真机覆盖了 `enc_header.7z`（加密头）、分卷 zip、损坏 zip；其它后端错误文案若变化会落到兜底原文，不误报为已翻译。
6. 归档右键「解压到…」不在本批范围，未做。

**下阶段建议（按优先级）**：

1. **批次 98 遗留收尾**：归档内目录「打开方式…」关联程序判定（目录不应列出无扩展名提示）；多选归档条目「属性」（各条目缓存目录 key 不同可能触发同目录校验失败）。
2. **归档右键「解压到…」**（批次 99 §5 第 1 项中未做部分）。
3. **批次 89 §5 剩余项与 flaky**：进度条全局计数 / 取消、合并模式走查、shell 引擎删除界面；W-22 历史占位键；`merge_index_segments_collapses_segments_above_limit` 与 `file_lock` flakiness 继续观察；SMB 压缩协商需真实共享；winget 上游 PR #506020。
4. **发布节奏**：本批改动已通过门禁与真机验收但**未提交、未升版、未推送**；是否随下一版发布由用户决定（当前本地构建版本号 5.1.3）。

---

## 6. 工具坑

1. **`Start-Process fluxfile "sfm://archive/...::"` 启动参数不会导航到归档路径**，只会显示恢复后的旧标签页；要进入归档必须从窗口双击归档。
2. **Ctrl+A 在过滤框里被全局快捷键「全选文件」截走**，清空查询要用 N 个 `backspace`（`b100-type.ps1 -Keys "backspace,..."`）；`-ClearFirst` 不可靠。
3. **`DumpNames` 的 UIA 名称列表有 120 条上限且不包含空态中文文案**：判断加密/损坏错误中文提示必须看截图（`PrintWindow` 实拍），不能只看 `*_TEXT_VISIBLE` 标志。
4. **`Alt+Up` 注入使用 `VK_LMENU(0xA4)`** 并带 `MapVirtualKey` 扫描码（`.superpowers/sdd/b100-altup.ps1 -Style lalt`），不要用通用 `VK_MENU(0x12)`。
5. **定位「输入框显示的值 ≠ 绑定值」这类前端问题**：先看实际写入磁盘的截图裁图（`.superpowers/sdd` 脚本裁图方法见 `probe6` 流程），再配合临时后端 `log::warn!` 落 `%LOCALAPPDATA%\com.fluxfile.app\logs\FluxFile.log`（UTC 时间戳，比本地慢 8 小时），比猜代码快得多。诊断改动必须收口前撤掉并重打。
6. **构建产物带 log 字符串会改变体积**：最终包必须用移除诊断日志后的源码重打（最终 exe 90,764,288 B；诊断版为 90,606,592 B）。
7. **用户数据每次验收前后都要 restore**；probe7 临时改 live `user-settings.json` 后靠快照 restore 复原，最终复核 47 文件 / 4,385,578 B。
8. `.superpowers/sdd/*.ps1` 必须纯 ASCII；`reports/`、`_acceptance/`、`.superpowers/sdd/` 被 `.gitignore` 忽略，证据留本地，入库的只有本 handoff 与 `docs/open-items-2026-11-24.md` 条目。docs 下 Markdown 表格单元格内不要出现未转义的管道符。

---

## 7. 证据索引

| 类别 | 路径 |
|---|---|
| 上一棒交接 | `docs/handoff-2026-12-20-fluxfile-b99-archive-strip-thumbnail-formats.md` |
| 本交接 | `docs/handoff-2026-12-20-fluxfile-b100-archive-browse-followups.md` |
| 最终 release 产物 | `src-tauri\target\release\fluxfile.exe`（90,764,288 B，2026-12-20 20:17:01，sha256 `0A39BCC83D46CDC1E962EB14D02DBF7CF258E2E5C1AC0FD425B8FD7C70CFC73C`）；`release\local-builds\FluxFile_5.1.3_x64-setup.exe`（47,793,508 B，20:17:00，sha256 `FCDF07307C38C591F7151C2A73F44A272A95B1BAC85C35C61AA0B47941C837FD`） |
| 夹具 | `C:\Users\Duanyi\b100-fixture\`（清单 `.superpowers/sdd/b100-fixture-manifest.json`，生成脚本 `.superpowers/sdd/b100-prep.py`）；本地对照 `C:\Users\Duanyi\b100-local\parent\child\` |
| 验收脚本 | `.superpowers/sdd/b100-accept.ps1`、`b100-aux.ps1`、`b100-type.ps1`、`b100-altup.ps1`、`b100-userdata.ps1`、`b100-drive.ps1`、`b100-probe.ps1` ~ `b100-probe7.ps1` |
| 真机日志 | `reports/b100-drive.log`、`reports/b100-probe.log`、`b100-probe2.log` ~ `b100-probe7.log`、`reports/b100-restore.log` |
| 截图 | `_acceptance/b100/`：`b100-01-fixture.png`、`b100-02-search-root.png`、`b100-08-sizes.png`、`b100-09-targz-deep.png`、`b100-10-tarxz-docs.png`、`b100-11-err-encrypted.png`、`b100-12-err-multi.png`、`b100-13-err-corrupt.png`、`b100-probe3-docs.png`、`b100-probe3-up1.png`、`b100-probe3-up2.png`、`b100-probe4-*.png`、`b100-probe5-*.png`、`b100-probe6-*.png`、`b100-probe6-datajson-crop.png`、`b100-final-datajson.png`、`b100-final-readmetxt.png`、`b100-final-hidden-off.png` 等 |
| 门禁日志 | `reports/b100-check3.log`（388 files / 4253 tests / sliders 10 named 10）；`reports/b100-vitest-filter.log`（8 passed）；`reports/b100-build4-cmd.log`、`reports/build-guarded.log` |
| 用户数据 | `.superpowers/sdd/b100-userdata-snapshot/`（47 文件 / 4,385,578 B）；最终恢复记录见 `reports/b100-probe7.log`（20:18:16，`RESTORED ok=47 bad=0`） |
| 提交 | 本次改动尚未提交（是否提交与是否随下版发布由用户决定） |
