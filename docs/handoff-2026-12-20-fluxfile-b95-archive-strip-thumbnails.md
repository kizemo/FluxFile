# 交接文档：快速查看缩略图条接归档图片（批次 95）

> 上一棒：`docs/handoff-2026-12-19-fluxfile-b94-archive-preview-channels.md`（批次 94 · 归档内条目预览的剩余通道）
> 依据：批次 94 handoff §5「下阶段建议」第 2 项——快速查看缩略图条（strip）接归档图片（`getImageThumbnail` 目前只认本机路径）
> 收口时间：2026-12-20 上午（真机验收 09:29–09:35）
> 范围：后端图片缩略图生成支持归档条目路径（`sfm://archive/<归档路径>::<内部路径>`），前端归档条目关闭占位图通道改走真实缩略图；不新增 IPC / 权限、不改 UI 文案与语言包、不升版本号、不发布

---

## 1. 本轮事

| 阶段 | 结果 | 说明 |
|---|---|---|
| 范围与设计 | 已完成 | 选批次 94 §5 第 2 项。方案选 **后端缩略图缓存** 而非前端 `read_file_binary` → Blob：复用 `generate_image_thumbnail` 既有 IPC、缓存键、限额、临时文件 rename 与解码闸门，`quick-view.vue` 的 strip 逻辑无需改动 |
| 后端实现 | 已完成 | `src-tauri/src/image_thumbnails.rs`（+212 / −1）：`generate_image_thumbnail_file` 在 shell namespace 分支后新增归档分支 `is_archive_path(&path) → generate_archive_image_thumbnail_file(...)`；新增 `generate_archive_image_thumbnail_file` / `decode_archive_image_thumbnail_bytes`：`stat_archive_entry` → 目录 / 大小校验 → 缓存路径 / 限额 / 已有缓存 → `read_archive_entry_bytes(&path, Some(128 MiB + 1))` → PSD 走 `decode_psd_thumbnail_bytes`，其余 `ImageReader::new(Cursor::new(bytes)).with_guessed_format()` + `thumbnail_decode_limits()` + `into_dimensions` → 宽高 / 像素 / `validate_image_thumbnail_source` 校验 → 在 `THUMBNAIL_DECODE_GATE.acquire()` 内重建 reader 解码 → `resize(max_dimension.max(1), …, IMAGE_THUMBNAIL_RESIZE_FILTER)` → `persist_image_thumbnail`；顶部 `use std::io::{BufReader, BufWriter, Cursor};`。新增 `#[cfg(test)] mod archive_thumbnail_tests` 2 条 |
| 前端实现 | 已完成 | `src/modules/navigator/components/file-browser/composables/use-image-thumbnails.ts`（+8）：新增 `import { isArchivePath } from '@/utils/archive-paths';`，`canGenerateImageThumbnailPlaceholder` 在 `isShellNamespacePath` 分支之后新增 `if (isArchivePath(entry.path)) { return false; }`（归档条目不用占位图，等待期显示 spinner，失败走既有 `failedThumbnails` 回退）；`quick-view.vue` 的 strip 模板与 `stripThumbnails = useImageThumbnails()` 无需改动。单测 `__tests__/use-image-thumbnails.test.ts`（+28）：新增 `describe('archive image thumbnails', …)`，断言归档条目 placeholder 不触发 `fetch`、`getImageThumbnail` 调 `generate_image_thumbnail`（`maxDimension: 384`）并返回 `asset://C:/cache/archive-thumb.png` |
| 单测 | 已完成 | Rust 定向 `image_thumbnails` **40 passed**（含新增 2 条：`archive_thumbnail_tests::generates_thumbnail_from_zip_entry_bytes`（zip 夹具 800x400 PNG，路径 `sfm://archive/<zip正斜杠>::images/photo.png`，断言输出 128x64 且缓存 `item_count == 1`）与 `archive_thumbnail_tests::rejects_archive_directory_entries`（断言错误含 `not a file`））；全量 `cargo test --lib` **2054 passed / 0 failed / 7 ignored**（基线 b94 2052 ⇒ +2；`CARGO_TEST_EXIT=0 ELAPSED_SEC=70`） |
| 门禁 | 已完成 | `npm run check` exit 0（摘要 `reports/b95-check-summary.txt`）：vitest 主批次 **387 files / 4239 tests passed**（479.41 s，基线 b94 为 4237 ⇒ +2）、PowerShell 重批次 **3 files / 32 tests passed**（73.79 s）；ts / eslint / stylelint 全绿；verify-changelog / verify:readme / verify:changelog-language / verify:commit-subject-language 全 OK；sandbox `RESULT: VALID (0 violations / 20 patterns)`；`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`；`ICON_AUDIT total=139 named=118 unnamed=21 known=21 new=0`；`SLIDER_NAMES_OK sliders=10 named=10` |
| 打包 | 已完成（第二轮成功） | preflight `PREFLIGHT_EXIT=0`；`scripts/build-release.cmd` 第二轮 `BUILD_EXIT=0`（第一轮 `BUILD_EXIT=1`，原因见 §6 坑 1）；release `fluxfile.exe` **90,653,184 B**（09:24:56，sha256 `9764A1360499F8EF8F5D25E2B1890FF8A8C9CADA5425E1F2C61834D006ABD1AA`）；本地安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe` 与 `src-tauri/target/release/bundle/nsis/FluxFile_5.1.3_x64-setup.exe` 均 **47,760,049 B**（09:24:54，sha256 `4E3F2CB5246C3BF8F04B4807238A4FA6C2EB8AB9428416198E24D9BBAFDFA8DD`）；已发布包 `release/FluxFile_5.1.3_x64-setup.exe` 仍 **47,530,193 B**（12-19 20:00:21，sha256 `25AFEDF9F99CD815B3955065D889780DC0D8E14245FC93B76082C1C67DE2E82E`，未覆盖） |
| 真机验收 | 已完成（2026-12-20 09:29–09:35） | 用新 release 产物逐项取证：`preview.zip::images` → 快速查看 `photo.png` 与 `sample.psd`，底部缩略图条（strip）两张缩略图都渲染（归档 PNG 渐变图 + 归档 PSD 条纹图）；详见 §4 |
| 用户数据恢复 | 已完成 | 快照 `.superpowers/sdd/b95-userdata-snapshot/`（47 文件，4,276,054 B，09:13，`SNAP_EXIT=0`）；验收后先杀 `fluxfile`（`PROC_AFTER_KILL=0`）再 restore：`RESTORED ok=47 bad=0 total=47`、`AFTER_FILES=47`、`TIME=2026-12-20 09:35:04`（`reports/b95-restore.log`，外部输出 `reports/b95-restore-run.log`，`RESTORE_EXIT=0`）；收口 `fluxfile` 进程数 0 |

---

## 2. 代码改动（3 文件 / +248 / −1）

### 2.1 `src-tauri/src/image_thumbnails.rs`（+212 / −1）

- 顶部：`use std::io::{BufReader, BufWriter, Cursor};`（新增 `Cursor`）。
- `generate_image_thumbnail_file`：在 shell namespace 分支之后新增归档分支
  `if crate::archive::browse::is_archive_path(&path) { return generate_archive_image_thumbnail_file(...); }`。
- 新增 `generate_archive_image_thumbnail_file`：
  1. `crate::archive::browse::stat_archive_entry(&path)` → 非文件（目录）报 `not a file` 类错误、超限校验；
  2. 走既有缓存路径与缓存命中直接返回；
  3. `crate::archive::browse::read_archive_entry_bytes(&path, Some(128 MiB + 1))` 取条目字节（上限 +1 用于检测超限截断）；
  4. 解码交给 `decode_archive_image_thumbnail_bytes`：PSD 走 `crate::psd_thumbnails::is_psd_path` + `decode_psd_thumbnail_bytes`；其余 `ImageReader::new(Cursor::new(bytes)).with_guessed_format()` → `thumbnail_decode_limits()` → `into_dimensions` → 宽高 / 像素数 / `validate_image_thumbnail_source` 校验 → `THUMBNAIL_DECODE_GATE.acquire()` 内重建 reader 解码 → `resize(max_dimension.max(1), …, IMAGE_THUMBNAIL_RESIZE_FILTER)`；
  5. `persist_image_thumbnail(...)`（既有 tmp + rename 与缓存计数）。
- 新增 `#[cfg(test)] mod archive_thumbnail_tests`：
  - `generates_thumbnail_from_zip_entry_bytes`：zip 夹具 800x400 PNG，`sfm://archive/<zip路径正斜杠>::images/photo.png` → 断言输出 128x64 且缓存 `item_count == 1`；
  - `rejects_archive_directory_entries`：归档目录条目 → 断言错误消息含 `not a file`。

### 2.2 `src/modules/navigator/components/file-browser/composables/use-image-thumbnails.ts`（+8）

- 新增 `import { isArchivePath } from '@/utils/archive-paths';`。
- `canGenerateImageThumbnailPlaceholder`：在 `isShellNamespacePath` 分支之后新增 `if (isArchivePath(entry.path)) { return false; }`（归档条目禁用占位图；等待期显示 spinner，失败由既有 `failedThumbnails` 回退）。

### 2.3 `.../composables/__tests__/use-image-thumbnails.test.ts`（+28）

- 新增 `describe('archive image thumbnails', …)`：
  - 归档条目 placeholder 不触发 `fetch`；
  - `getImageThumbnail` 调用 `generate_image_thumbnail`（`maxDimension: 384`）并返回 `asset://C:/cache/archive-thumb.png`。

### 2.4 未改动但相关

- **未新增 IPC / 权限、未改 UI 文案与语言包、未升版本号、未发布**：复用 `generate_image_thumbnail` 通道。
- **`quick-view.vue` 未改**：strip 的缩略图逻辑（`useImageThumbnails` → `getImageThumbnail`）对归档条目路径直接生效。
- **范围边界**：本轮真机只验了 zip 内的 PNG 与 PSD 缩略图（夹具只有 `photo.png` / `sample.psd`）；tar / tar.gz / tar.bz2 / tar.xz / 7z / rar 的缩略图、视频 / 音频 / PDF 条目在 strip 里的表现未做真机取证（代码路径统一走 `read_archive_entry_bytes`）。

---

## 3. 门禁、测试与打包

### 3.1 `npm run check`（exit 0）

- 摘要：`reports/b95-check-summary.txt`（764 B，09:10:10；来自后台任务输出，未另存完整日志）。
- 结果：vitest 主批次 **387 files / 4239 tests passed**（479.41 s）；PowerShell 重批次 **3 files / 32 tests passed**（73.79 s）；ts（`vue-tsc --build`）/ eslint（`--max-warnings 0`）/ stylelint 全绿；verify-changelog（应用 5.1.3，CHANGELOG 85 条）/ verify:readme / verify:changelog-language / verify:commit-subject-language 均 OK；sandbox 2 个扩展入口 `RESULT: VALID (0 violations / 20 patterns)`；`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`；`ICON_AUDIT total=139 named=118 unnamed=21 known=21 new=0`；`SLIDER_NAMES_OK sliders=10 named=10`。

### 3.2 Rust 单测

- 定向：`cargo test --manifest-path src-tauri/Cargo.toml --lib image_thumbnails` → **40 passed; 0 failed; 2021 filtered out**（16.73 s；含新增 2 条 `archive_thumbnail_tests::*`）。
- 全量：`cargo test --manifest-path src-tauri/Cargo.toml --lib` → **2054 passed; 0 failed; 7 ignored; 0 measured; 0 filtered out**（40.09 s 测试；`reports/b95-cargo-lib.log` 191,101 B，09:36:00；`reports/b95-cargo-lib-exit.txt` = `CARGO_TEST_EXIT=0 ELAPSED_SEC=70`）；基线 b94 2052 ⇒ +2。

### 3.3 release 打包

- `scripts/build-release.cmd preflight` → `PREFLIGHT_EXIT=0`（`reports/b95-preflight.log` 160 B，09:13:22）。
- 第一轮构建 `BUILD_EXIT=1`：release 二进制文件被占用（`failed to remove file ... target\release\fluxfile.exe`，`os error 5` 拒绝访问），当时有一个 09:09:24 启动的旧 `fluxfile.exe`（PID 34176）。结束该进程后重新跑 `scripts/build-release.cmd` → 第二轮 `BUILD_EXIT=0`（`reports/b95-build-exit.txt` = `PREFLIGHT_EXIT=0 | BUILD_EXIT=0`；`reports/b95-build.log` 224 B，09:13:27；主日志 `reports/build-guarded.log` 约 256 KB）。
- 产物：
  - `src-tauri/target/release/fluxfile.exe` **90,653,184 B**（09:24:56，sha256 `9764A1360499F8EF8F5D25E2B1890FF8A8C9CADA5425E1F2C61834D006ABD1AA`）；
  - `src-tauri/target/release/bundle/nsis/FluxFile_5.1.3_x64-setup.exe` 与 `release/local-builds/FluxFile_5.1.3_x64-setup.exe` 均 **47,760,049 B**（09:24:54，sha256 `4E3F2CB5246C3BF8F04B4807238A4FA6C2EB8AB9428416198E24D9BBAFDFA8DD`）；
  - `release/FluxFile_5.1.3_x64-setup.exe` 仍是已发布包 **47,530,193 B**（12-19 20:00:21，sha256 `25AFEDF9F99CD815B3955065D889780DC0D8E14245FC93B76082C1C67DE2E82E`，未被覆盖）。
- **本批未上传、未发布、未升版本号。**

### 3.4 提交

- 代码笔 `5fc854c8`（`feat: generate image thumbnails for archive entries in quick view strip`，3 files / +248 / −1）。
- 文档笔 `226b88d5`（`docs: record the batch 95 archive strip thumbnails handoff and ledger entry`，2 files / +151 / −1：本 handoff + 台账）。
- 补记笔：见下一笔 `docs: record the batch 95 commit hashes`。

---

## 4. 真机验收（2026-12-20 09:29–09:35）

- **环境**：桌面会话 `Default`（`THREAD_DESKTOP=Default`、`INPUT_DESKTOP=Default`、`GetForegroundWindow()=5899600`、`LOGONUI=0`，已解锁）。使用新 release 产物 `src-tauri/target/release/fluxfile.exe`（90,653,184 B，09:24:56，sha256 `9764A1360499F8EF8F5D25E2B1890FF8A8C9CADA5425E1F2C61834D006ABD1AA`）。
- **夹具**：`C:\Users\Duanyi\b95-fixture\preview.zip`（18,480 B，sha256 `A256F38A638CF25A4250B77B7AEE0CAEFD80CEE187F41110DEE451EC150EFBB2`；含 `docs/readme.txt`、`images/photo.png` 480x300 渐变图、`images/sample.psd` 64x48 RGB raw PSD；`reports/b95-fixture.log`）。
- **用户数据准备**：先杀残留 `fluxfile`（09:09:24 启动的 PID 34176）→ `b95-userdata.ps1 -Mode snapshot` → 47 文件 / 4,276,054 B（`SNAP_EXIT=0`，`reports/b95-accept-prep.log`）。
- **取证结果（截图均在 `_acceptance/b95/`）**：
  1. 归档根：`b95-02-zip-root.png`（278,945 B，09:31:05）— 双击 `preview.zip` 进入归档根，可见 `images` 目录。
  2. 归档 `images` 目录：`b95-03-zip-images.png`（299,583 B，09:31:27）— 列出 `photo.png`（33.4 KB）与 `sample.psd`（9.0 KB）；UIA Dump 确认地址栏 `sfm://archive/C:/Users/Duanyi/b95-fixture/preview.zip::images`。
  3. 快速查看 `photo.png`：`b95-04-kv-png-strip.png` 与 `b95-05-kv-png-strip-later.png`（均 282,666 B；2264x1324）— 主图显示渐变 “FluxFile B95” 图片；**底部缩略图条（`Group 2198x161`）出现两张缩略图：`photo.png` 渐变图与 `sample.psd` 条纹图**（UIA Info：`Document ... VALUE_RO=True`、`Image photo.png`、strip `Tab 此文件夹中的文件` + 2 个 `TabItem`，`reports/b95-kv-png-info.log`）。
  4. 快速查看 `sample.psd`：`b95-06-kv-psd-strip.png`（118,647 B；2264x1324）— 标题 `FluxFile | Quick View - sample.psd`，主图显示 PSD 条纹；**底部 strip 两张缩略图都在，PSD 项处于选中态**（`reports/b95-kv-psd-info2.log`：`Image sample.psd 112x85`、strip `Group 2198x161`）。
- **过程说明**：首轮自动驱动 `b95-drive-strip.ps1` 因启动瞬态全部 `UIA_MISS`（未导航，截图被覆盖前为 360,395 B 的占位帧）；随后分步驱动成功，`b95-02/03/04/05/06` 均为成功后的帧（`b95-01-fixture-dir.png` 360,395 B 为初始目录帧）。`b95-06` 覆盖了过程里一张误拍的 `photo.png` 最大化帧。
- **未覆盖**：夹具只含 txt/png/psd —— 归档内视频 / 音频 / PDF 条目缩略图、tar/7z/rar 归档的 strip 缩略图、strip 多图时横向滚动与键盘左右切换行为未做真机取证。
- **收尾**：先杀 `fluxfile`（`PROC_AFTER_KILL=0`）→ `b95-userdata.ps1 -Mode restore`（外部输出重定向 `reports/b95-restore-run.log`）→ `KILLED=0 LEFT=0`、`EXTRAS_REMOVED=0`、`RESTORED ok=47 bad=0 total=47`、`AFTER_FILES=47`、`TIME=2026-12-20 09:35:04`（`reports/b95-restore.log`）；收口 `fluxfile` 进程数 0。

---

## 5. 下阶段建议（按优先级）

1. **归档内视频 / 音频 / PDF 预览补测**（批次 94 §5 第 3 项顺延）：夹具补入 mp4/mp3/pdf，验证信息栏与快速查看的播放 / 渲染控件、打印视图归档 PDF 全链路。
2. **归档内条目「打开方式」与壳右键菜单**（批次 93 §5 第 3 项）：验证右键菜单对归档条目的禁用 / 可用项，以及系统默认程序打开在更多归档格式上的表现。
3. **归档 strip 缩略图的格式覆盖**：tar / tar.gz / 7z / rar 内图片与 PSD 的缩略图真机复核（本轮只验 zip）。
4. **归档浏览后续能力**（批次 91 §5 第 1 项其余 + 93 §5 第 2、4 项）：归档内搜索与目录大小统计；归档右键「解压到…」；加密 / 分卷归档错误提示（涉 i18n）；tar 变体子目录展开真机复核；Alt+Up 返回上级在归档路径上的行为；关闭「显示隐藏文件」后归档内隐藏项不可见。
5. **批次 89 §5 剩余项与 flaky**：进度条全局计数 / 取消、合并模式走查、shell 引擎删除界面；W-22 历史占位键；`merge_index_segments_collapses_segments_above_limit` 与 `file_lock` 真机测试 flakiness 继续观察；SMB 压缩协商需真实共享；winget 上游 PR #506020。

---

## 6. 诚实边界与工具坑

- **真机验收已完成（2026-12-20）**：已用新 release 产物取得 zip 归档内 `photo.png` 与 `sample.psd` 在快速查看底部缩略图条的缩略图截图（`_acceptance/b95/b95-04/05/06`）。**未覆盖**：归档内视频 / 音频 / PDF 的 strip 缩略图、zip 之外归档格式的 strip 缩略图、strip 横向滚动 / 方向键切换；`b95-01/02/03` 中失败过程帧已被成功帧覆盖（`b95-01` 为初始目录帧）。
- **本轮工具坑**：
  1. **打包前必须结束 `fluxfile` 进程**：第一轮 `scripts/build-release.cmd` 报 `BUILD_EXIT=1`：`error: failed to remove file ...\src-tauri\target\release\fluxfile.exe` / `Caused by: 拒绝访问。 (os error 5)` —— 是一个 09:09:24 启动的旧 `fluxfile.exe`（PID 34176，路径就是 `target\release\fluxfile.exe`）占着文件。结束它后重跑直接增量成功（`deps\fluxfile.exe` 09:12:42 已生成 90,653,184 B）。
  2. **`b95-drive-strip.ps1` 连续调用撞启动瞬态**：`Launch` 后立即 `OpenItem preview.zip` 等全部 `UIA_MISS`（与 b94 相同）；需等主窗稳定后分步调 `b95-accept.ps1`（`OpenItem preview.zip` → `OpenItem images` → `Select photo.png` → aux `Key space`）。
  3. **`b95-aux.ps1` 的 `Focus-Window` 会 `ShowWindow($h, 3)` 最大化目标窗口**：给 `FluxFile | Quick View` 发 `esc` 时它被最大化成 3864x2100，随后 `b95-accept.ps1` 的 `Get-MainWindow`（取面积最大可见 `Tauri Window`）误选了 Quick View 而不是主窗口（`Select sample.psd` 报 `UIA_MISS`）；并且最大化后 WebView2 内容区未取得键盘焦点，连续两次 `esc` 都未能关闭 Quick View（`WINDOW_COUNT` 仍为 4、标题仍是 `Quick View - photo.png`）。
  4. **关闭 Quick View 的可靠做法**：向标题以 `FluxFile | Quick View` 开头的 `Tauri Window` 发 `PostMessage(hwnd, WM_CLOSE=0x0010, 0, 0)`（本轮用内联 Add-Type 完成）；窗口消失后再走 `b95-accept.ps1 -Mode Select -Name sample.psd`（主窗经真实点击聚焦 WebView2 后 `space` 就能打开 Quick View）。本轮由此拿到正确的 `b95-06-kv-psd-strip.png`（2264x1324，标题 `Quick View - sample.psd`）。
  5. **bash 工具里 `Set-Location` 会触发安全拦截**（`Local hard safety policy blocked bash: write/delete targets cannot be verified safely after a command working directory change`）；在 PowerShell 里直接用绝对路径（`--manifest-path "$root\src-tauri\Cargo.toml"`）即可，无需 `cd`。
- **范围**：只做批次 94 §5 第 2 项；不新增 IPC / 权限、不改 UI 文案与语言包、不升版本号、不发布。
- **`reports/`、`_acceptance/`、`.superpowers/sdd/` 均被 `.gitignore` 忽略**，本轮证据全部留本地盘，不入库；入库的是 `docs/handoff-…`、`docs/open-items-2026-11-24.md` 与 3 个源码文件。
- **未推送远端**：本批只做本地提交（代码笔 `5fc854c8`、文档笔见 §7 末尾补记），未 `git push`。
- 其余真机脚本约束沿用批次 90–94 §6：必须在 `Default` 桌面、脚本开头 `SetProcessDPIAware()`、先杀进程再 restore、`PrintWindow` 不渲染 hover 层 / 外部程序窗口、恢复后核对 SHA-256。

---

## 7. 证据索引

| 类别 | 路径 |
|---|---|
| 上一棒交接 | `docs/handoff-2026-12-19-fluxfile-b94-archive-preview-channels.md` |
| 本交接 | `docs/handoff-2026-12-20-fluxfile-b95-archive-strip-thumbnails.md` |
| 门禁摘要 | `reports/b95-check-summary.txt`（764 B，09:10:10；exit 0，vitest 387/4239 + 3/32） |
| 全量 cargo | `reports/b95-cargo-lib.log`（191,101 B，2054 passed / 0 failed / 7 ignored，09:36:00）、`reports/b95-cargo-lib-exit.txt`（`CARGO_TEST_EXIT=0 ELAPSED_SEC=70`） |
| 构建 | `reports/b95-preflight.log`（`PREFLIGHT_EXIT=0`）、`reports/b95-build-exit.txt`（`PREFLIGHT_EXIT=0 \| BUILD_EXIT=0`）、`reports/b95-build.log`（224 B，09:13:27）、`reports/build-guarded.log`；`src-tauri/target/release/fluxfile.exe`（90,653,184 B，09:24:56，sha256 `9764A1360499F8EF8F5D25E2B1890FF8A8C9CADA5425E1F2C61834D006ABD1AA`）；`release/local-builds/FluxFile_5.1.3_x64-setup.exe`（47,760,049 B，09:24:54，sha256 `4E3F2CB5246C3BF8F04B4807238A4FA6C2EB8AB9428416198E24D9BBAFDFA8DD`） |
| 真机取证 | `_acceptance/b95/b95-02-zip-root.png`（278,945 B）、`b95-03-zip-images.png`（299,583 B）、`b95-04-kv-png-strip.png`（282,666 B）、`b95-05-kv-png-strip-later.png`（282,666 B）、`b95-06-kv-psd-strip.png`（118,647 B）；日志 `_acceptance/b95/b95-accept.log`（23,918 B）、`_acceptance/b95/b95-aux.log`（11,129 B）；分步探针日志 `reports/b95-open-zip.log`、`b95-open-images.log`、`b95-select-photo.log`、`b95-kv-open.log`、`b95-kv-cap1.log`、`b95-kv-cap2.log`、`b95-kv-png-info.log`、`b95-kv-close.log`、`b95-kv-close2.log`、`b95-kv-after-esc.log`、`b95-kv-after-close.log`、`b95-select-psd.log`、`b95-select-psd2.log`、`b95-kv-psd-open.log`、`b95-kv-psd-open2.log`、`b95-kv-psd-cap.log`、`b95-kv-psd-cap2.log`、`b95-kv-psd-info.log`、`b95-kv-psd-info2.log`、`b95-dump-nav.log`、`b95-dump-nav2.log`、`b95-dump-images.log`、`b95-drive-run.log`、`b95-accept-prep.log`、`b95-fixture.log`、`b95-restore.log`、`b95-restore-run.log` |
| 用户数据快照 | `.superpowers/sdd/b95-userdata-snapshot/`（47 文件，4,276,054 B，09:13） |
| 恢复日志 | `reports/b95-restore.log`（`RESTORED ok=47 bad=0 total=47`，`AFTER_FILES=47`，2026-12-20 09:35:04）+ `reports/b95-restore-run.log`（外部输出，`RESTORE_EXIT=0`） |
| 脚本与夹具清单 | `.superpowers/sdd/b95-fixture.ps1`、`b95-fixture-manifest.json`、`b95-accept.ps1`、`b95-aux.ps1`、`b95-drive.ps1`、`b95-drive-strip.ps1`、`b95-uia.ps1`、`b95-userdata.ps1`、`b95-build.cmd` |
| 代码笔 | `5fc854c8`（`feat: generate image thumbnails for archive entries in quick view strip`，3 files / +248 / −1） |
| 文档笔 | `226b88d5`（`docs: record the batch 95 archive strip thumbnails handoff and ledger entry`，2 files / +151 / −1） |

> 补记笔：`docs: record the batch 95 commit hashes`（hash 见 `git log`）。
