# 交接文档：归档内条目预览的剩余通道（批次 94）

> 上一棒：`docs/handoff-2026-12-19-fluxfile-b93-archive-entry-open.md`（批次 93 · 归档内条目「用系统默认程序打开」）
> 依据：批次 93 handoff §5「下阶段建议」第 1 项——归档内条目预览的剩余通道（信息栏归档视频 / 音频 / PDF / PSD 预览，快速查看归档图片 / 视频 / 音频 / PDF / PSD 与归档文本只读，打印视图归档 PSD 与显示源等待，后端归档协议 PSD 预览）
> 收口时间：2026-12-20 凌晨
> 范围：统一文件显示源 composable + 三个视图接入；不新增 IPC / 权限、不改 UI 文案与语言包、不升版本号、不发布

---

## 1. 本轮事

| 阶段 | 结果 | 说明 |
|---|---|---|
| 范围与设计 | 已完成 | 按批次 93 handoff §5 第 1 项执行；未新增设计文档。新增 `useFileDisplaySource` 统一处理本地 `convertFileSrc` / `http` 透传 / 归档 `read_file_binary` → Blob URL，并负责竞态序号与 `revokeObjectURL` |
| 前端实现 | 已完成 | 新增 `src/utils/preview-mime.ts`、`src/composables/use-file-display-source.ts`；重写 `use-info-panel-image-preview.ts` 支持归档 image/video/audio/pdf（字节 → Blob）与归档 PSD（`generate_psd_preview`，1024）；`info-panel-preview.vue` 接入 `enabled` 闸门；`quick-view.vue` 接 `useFileDisplaySource` 并给归档文本加只读 / 禁保存；`print-view.vue` 归档 PSD 走 `generate_psd_preview`（2560）+ 新增 `waitForPrintDisplaySource` |
| 后端实现 | 已完成 | `src-tauri/src/psd_thumbnails.rs` 抽出 `ensure_psd_preview_cache_file(...)`；`generate_psd_preview_file` 对 `is_archive_path` 走 `stat_archive_entry`（校验 is_dir / `MAX_PSD_FILE_SIZE_BYTES`）→ `read_archive_entry_bytes(&path, Some(max_bytes))` + `truncated` 检查；新增 2 条单测 |
| 单测 | 已完成 | Rust 定向 `psd_thumbnails` **16 passed**（新增 2）；全量 `cargo test --lib` **2052 passed / 0 failed / 7 ignored**（基线 2050 ⇒ +2）；前端新增 `use-file-display-source.test.ts`（本地 / http / 归档 Blob / 显式 MIME / revoke / enabled 闸门 / 自定义 resolveArchiveUrl / 卸载 / preview-mime）并扩展信息栏预览测试（归档 PSD、归档视频/PDF、gate） |
| 门禁 | 已完成 | `npm run check` → `CHECK_EXIT=0`（vitest 主批次 **387 files / 4237 tests passed**，PowerShell 重批次 **3 files / 32 tests passed**；基线 b93 为 386/4223 + 3/32 ⇒ +1 file / +14 tests；ts / eslint / stylelint 与 6 个校验脚本全绿） |
| 打包 | 已完成 | `scripts/build-release.cmd preflight` → `PREFLIGHT_EXIT=0`；`scripts/build-release.cmd` → `BUILD_EXIT=0`；release `fluxfile.exe` **90,397,696 B**（01:03:15）；本地安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe` **47,744,879 B**（01:03:13，**不覆盖、不上传**已发布包 47,530,193 B） |
| 真机验收 | **未完成（环境阻塞）** | 工作站锁屏（`LogonUI=1`、`GetForegroundWindow()=0`）⇒ `SendInput` 全部 `events=0`，真实双击 / 单击失效；已确认应用可凭 `sfm://archive/C:/Users/Duanyi/b94-fixture/preview.zip` 进入归档根目录（截图 `b94-09` 见 `docs`、`images` 两项），但无法点进 `images` 目录选中 `photo.png` / `sample.psd`，信息栏 / 快速查看 / 打印视图的界面证据均未取得。详见 §4 |
| 用户数据恢复 | 已完成 | 验收前快照 47 文件（4,327,211 B，`.superpowers/sdd/b94-userdata-snapshot/`）；restore 后 `RESTORED ok=47 bad=0 total=47`、`AFTER_FILES=47`（`reports/b94-restore.log`，01:08:15）；收口时 `fluxfile` 进程数 0 |

---

## 2. 代码改动（9 文件 / +795 / −112）

### 2.1 `src/utils/preview-mime.ts`（新增，78 行）

- `guessPreviewMimeType(path)` / `resolvePreviewMimeType(path, explicitMimeType?)`：按扩展名给出预览 MIME（图片 / 视频 / 音频 / PDF / PSD 等），显式 MIME 优先（用于归档条目 `entry.mime`）。

### 2.2 `src/composables/use-file-display-source.ts`（新增，140 行）

- `createArchiveEntryBlobUrl(path, mime)`：调用 `invoke<number[]>('read_file_binary', { path })` 取字节 → `Blob` → `URL.createObjectURL`。
- `useFileDisplaySource(pathSource, options)`：`options` 支持 `enabled`、`resolveLocalUrl`、`resolveMimeType`、`resolveArchiveUrl`。本地路径同步 `convertFileSrc`；`http(s)` 透传；`sfm://archive/...` 走异步 Blob URL；用请求序号防止竞态（过期结果丢弃并 revoke），切换 / 卸载时 revoke 旧 blob。
- `src/composables/__tests__/use-file-display-source.test.ts`（新增，200 行）：覆盖上述全部路径。

### 2.3 `src/modules/navigator/components/info-panel/composables/use-info-panel-image-preview.ts`（+102 / −…）

- 签名改为 `(selectedEntry, options: { enabled?: boolean })`。
- 归档 `image` / `video` / `audio` / `pdf`：读字节（`read_file_binary`）构造 Blob URL；归档 PSD：调 `generate_psd_preview({ path, maxDimension: 1024 })`（`INFO_PANEL_PSD_PREVIEW_MAX_DIMENSION = 1024`）再 `convertFileSrc`。
- 保持原有本地路径逻辑与请求序号 / revoke 语义；`use-info-panel-image-preview.test.ts`（+79 / −…）追加归档 PSD、归档视频/PDF、gate 用例。

### 2.4 `src/modules/navigator/components/info-panel/info-panel-preview.vue`（+22 / −…）

- `useInfoPanelPreviewGate` 前移，`useInfoPanelImagePreview(selectedEntry, { enabled: isPreviewReady })`。

### 2.5 `src/modules/quick-view/pages/quick-view.vue`（+39 / −…）

- `fileDisplayPath`（排除 PSD）+ `fileAssetUrl = useFileDisplaySource(fileDisplayPath, { resolveLocalUrl: getQuickViewDisplayUrl })`。
- `canSaveText` 与 `textEditorReadOnly` 增加归档路径只读；`saveTextFile` guard 加 `isArchivePath(path)`；归档文本在快速查看只读 / 禁保存。
- `loadPsdPreview` 恢复 `t('quickView.psdPreviewFailed')` 失败提示。

### 2.6 `src/modules/print-view/pages/print-view.vue`（+77 / −…）

- `PRINT_VIEW_PSD_PREVIEW_MAX_DIMENSION = 2560`；归档 PSD 走 `generate_psd_preview`。
- 新增 `waitForPrintDisplaySource(requestIdSnapshot, timeoutMs = 10000)`，接入 `waitForMediaPrintReady` 与 PDF 分支，等待异步显示源就绪。归档文本继续走 `loadTextFileForPrint`。

### 2.7 `src-tauri/src/psd_thumbnails.rs`（+170 / −…）

- 抽出 `ensure_psd_preview_cache_file(...)`。
- `generate_psd_preview_file` 对 `is_archive_path` 走：`stat_archive_entry`（校验 `is_dir` / `MAX_PSD_FILE_SIZE_BYTES`）→ `read_archive_entry_bytes(&path, Some(max_bytes))` + `truncated` 检查 → 复用同一缓存落盘路径。
- 新增单测：`writes_and_reuses_psd_preview_cache_file_for_archive_entry`、`rejects_non_psd_archive_entry_for_preview_generation`。

### 2.8 未改动但相关

- 未新增 IPC / 权限：复用 `read_file_binary`、`read_text_preview`、`generate_psd_preview`、`open_with_default`。
- **范围边界**：快速查看底部缩略图条（strip）的归档图片缩略图未接（`getImageThumbnail` 后端只认本机路径），列入 §5。

---

## 3. 门禁、测试与打包

### 3.1 `npm run check`（`CHECK_EXIT=0`，第 3 轮）

- 日志：`reports/b94-check.log`（20,482 B，00:55:43）；退出码 `reports/b94-check-exit.txt`（`CHECK_EXIT=0`）。
- 结果：vitest 主批次 **387 files / 4237 tests passed**（383.52 s）；PowerShell 重批次 **3 files / 32 tests passed**（54.73 s）；ts / eslint / stylelint 全绿；verify-changelog / verify:readme / verify:changelog-language / verify:commit-subject-language 通过；sandbox `RESULT: VALID (0 violations / 20 patterns)`；`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`；`ICON_AUDIT total=139 named=118 unnamed=21 known=21 new=0`；`SLIDER_NAMES_OK sliders=10 named=10`。

### 3.2 Rust 单测

- 定向：`cargo test --manifest-path src-tauri/Cargo.toml --lib psd_thumbnails` → **16 passed / 0 failed / 2043 filtered**（0.08 s；`reports/b94-cargo-psd.log`，12,819 B，00:44:03）。
- 全量：`cargo test --manifest-path src-tauri/Cargo.toml --lib` → **2052 passed; 0 failed; 7 ignored**（基线 2050 ⇒ +2；`reports/b94-cargo-lib.log`，190,914 B，00:44:40）。

### 3.3 release 打包

- `scripts/build-release.cmd preflight` → `PREFLIGHT_EXIT=0`（`reports/b94-preflight.log`，160 B，00:54:40；cargo / rustc 1.90.0）。
- `scripts/build-release.cmd` → `BUILD_EXIT=0`（`reports/b94-build-exit.txt`，01:03:16；脚本输出 `reports/b94-build.log` 224 B；主日志 `reports/build-guarded.log` 256,750 B，01:03:16；`reports/b94-build-facts.txt` 1,247 B）。
- 产物：`src-tauri/target/release/fluxfile.exe` **90,397,696 B**（01:03:15，sha256 `D1C493FFFDE5F6C2580B5EB2900690A187BC054F5072533E31E02BB16E5FBBAF`）；`src-tauri/target/release/bundle/nsis/FluxFile_5.1.3_x64-setup.exe` 与 `release/local-builds/FluxFile_5.1.3_x64-setup.exe` 均 **47,744,879 B**（01:03:13，sha256 `C06AF802911457EB37CDF18BDF52CDFE3C4029F4ED20450EDC64E6ECA01A5E01`）；`release/FluxFile_5.1.3_x64-setup.exe` 仍是已发布包 **47,530,193 B**（20:00:21，未被覆盖）。**本批未上传、未发布、未升版本号。**

### 3.4 提交

- 代码笔 `4c47ee79`（`feat: preview archive entries across info panel quick view and print view`，9 files / +795 / −112）。
- 文档笔 `87839837`（`docs: record the batch 94 archive preview channels handoff and ledger entry`，2 files / +157 / −1：本 handoff + 台账）。
- 补记笔 `docs: record the batch 94 commit hashes`（hash 见回答正文与台账）。
- 未推送远端（见 §6）。

---

## 4. 真机验收（未完成 · 环境阻塞）

- 用户数据快照：`.superpowers/sdd/b94-userdata.ps1 -Mode snapshot` → `SNAPSHOT files=47 bytes=4327211 dir=F:\soft\00selfmade\FluxFile\.superpowers\sdd\b94-userdata-snapshot`，`SNAPSHOT_EXIT=0`（`reports/b94-accept-prep.log`）。
- 夹具：`.superpowers/sdd/b94-fixture.ps1`（纯 ASCII 已核对）生成 `C:\Users\Duanyi\b94-fixture\preview.zip`：`docs/readme.txt`、`images/photo.png`、`images/sample.psd`（64x48 最小 RGB raw PSD）；清单 `.superpowers/sdd/b94-fixture-manifest.json`。
- 脚本：`.superpowers/sdd/b94-accept.ps1`、`b94-drive.ps1`、`b94-userdata.ps1`（均由 b92 / b93 对应脚本替换前缀生成并核对纯 ASCII）、`b94-uia.ps1`。
- 验收目录：`_acceptance/b94/`（`b94-accept.log` 26,544 B、`b94-uia.log`、PNG `b94-01..09`）。
- **阻塞原因**：`Get-Process LogonUI` 非空、`GetForegroundWindow()=0`（`SESSION=True`）⇒ 当前工作站处于锁屏态，`SendInput` 返回 `events=0`，真实鼠标双击 / 单击均不生效。
- **已取得的证据**：
  1. 应用能通过 `sfm://archive/C:/Users/Duanyi/b94-fixture/preview.zip` 启动并进入归档根目录：`_acceptance/b94/b94-09-launch-archive-url.png`（149,951 B）画面显示面包屑 `b94-fixture > preview.zip` 与 `docs`、`images` 两项，信息栏未选中条目。说明 URL 入口与归档根列目录在打包产物上可用。
  2. 卡片 `preview.zip` 的 UIA 支持 `InvokePattern` + `ScrollItemPattern`（`reports/b94-uia-probe.log`）；`b94-uia.ps1 -Mode Invoke` 返回 `INVOKED=1`（`reports/b94-uia-invoke1.log`），但截图 `b94-07-after-invoke-zip.png` 画面未变化（停在夹具目录，未进入归档）。
  3. `b94-drive.ps1` 首轮全部 `UIA_MISS`（`UIA_MISS preview.zip` 属启动初期瞬态，`DumpNames` 后补可见卡片名，见 `reports/b94-dump-sample.txt` / `reports/b94-accept-hits.txt`）；双击 zip 的真实注入 `FASTDBL events=0`（`reports/b94-dblclick.log`），被锁屏吞掉。
- **未取得的证据（必须在解锁的交互桌面补做）**：信息栏选中归档 `photo.png`（blob 图片预览）与 `sample.psd`（后端 `generate_psd_preview` 预览）；快速查看归档图片 / 视频 / 音频 / PDF / PSD 与归档文本只读禁保存；打印视图归档 PSD 预览；归档内 `docs/readme.txt` 文本预览回归。
- **收尾**：`b94-userdata.ps1 -Mode restore` → `KILLED=0 LEFT=0`、`EXTRAS_REMOVED=0`、`RESTORED ok=47 bad=0 total=47`、`AFTER_FILES=47`、`TIME=2026-12-20 01:08:15`（`reports/b94-restore.log` 111 B）；收口 `fluxfile` 进程数 0（首次 restore 已先杀进程，后续 restore 幂等复核）。

---

## 5. 下阶段建议（按优先级）

1. **解锁后补做批次 94 真机验收**（本批唯一缺口）：确认已登录且 `GetForegroundWindow() != 0`、无 `LogonUI`，用 `release/local-builds/FluxFile_5.1.3_x64-setup.exe`（或直接 `src-tauri/target/release/fluxfile.exe`）按 §4 清单取证：信息栏归档 PNG / PSD、快速查看各类型与归档文本只读、打印视图归档 PSD；夹具与脚本已在 `.superpowers/sdd/b94-*`，先 `snapshot` 再 `seed` 夹具，验完杀进程再 `restore`。
2. **快速查看缩略图条（strip）接归档图片**：`getImageThumbnail` 目前只认本机路径，可为归档条目复用 `read_file_binary` → Blob 或走后端缩略图缓存，沿用 `useFileDisplaySource` 思路。
3. **归档内条目预览的后续类型**：如归档内 PDF 在打印视图的全链路、归档内音频 / 视频在快速查看的播放控件行为复核；归档内条目「打开方式」与壳右键菜单（批次 93 §5 第 3 项）。
4. **归档浏览后续能力**（批次 91 §5 第 1 项其余 + 93 §5 第 2、4 项）：归档内搜索与目录大小统计；归档右键「解压到…」；加密 / 分卷归档错误提示（涉 i18n）；tar.gz / tar.bz2 / tar.xz / 7z / rar 子目录展开真机复核；Alt+Up 返回上级在归档路径上的行为；关闭「显示隐藏文件」后归档内隐藏项不可见。
5. **批次 89 §5 剩余项与 flaky**：进度条全局计数 / 取消、合并模式走查、shell 引擎删除界面；W-22 历史占位键；`merge_index_segments_collapses_segments_above_limit` 与 `file_lock` 真机测试 flakiness 继续观察；SMB 压缩协商需真实共享；winget 上游 PR #506020。

---

## 6. 诚实边界与工具坑

- **真机验收未完成**：门禁、Rust 单测与 release 打包全部通过，但信息栏 / 快速查看 / 打印视图的归档预览只有单元测试覆盖，**没有打包产物上的界面截图证据**；不得把本批写成「已真机验收」。唯一真机证据是应用能通过 `sfm://archive/...` URL 进入归档根目录（`b94-09`）。
- **范围**：只做批次 93 handoff §5 第 1 项；不新增 IPC / 权限、不改 UI 文案与语言包、不升版本号、不发布。快速查看缩略图条未接归档图片。
- **锁屏态工具坑**：`LogonUI` 进程存在、`GetForegroundWindow()=0` 时 `SendInput` 返回 `events=0`（无报错）；`InvokePattern` 对 grid 卡片只选中 / 不导航，不能替代双击；此时不要继续尝试交互式验收，直接记录阻塞并收尾。
- **restore 脚本日志冲突坑**：`b94-userdata.ps1 -Mode restore` 会把日志写到 `reports/b94-restore.log`；若在外部用 `*> reports/b94-restore.log` 重定向 stdout 到同一路径，脚本第 89 行 `Set-Content` 报「文件被另一进程占用」并 `RESTORE_EXIT=1`（此时 restore 动作其实已执行，只是写日志失败）。正确写法是外部重定向到不同文件（如 `reports/b94-restore-run.log`）或直接读脚本自身日志。
- **`b94-drive.ps1` 启动初期瞬态**：`Launch` 后首轮 UIA 查找可能 `UIA_MISS`（`preview.zip`），稍后 `DumpNames` 可见；与批次 92 / 93 同类，非产品缺陷。
- **`reports/`、`_acceptance/`、`.superpowers/sdd/` 均被 `.gitignore` 忽略**，本轮证据全部留本地盘，不入库；入库的是 `docs/handoff-…`、`docs/open-items-2026-11-24.md` 与 9 个源码文件。
- **未推送远端**：本批只做本地三笔提交，未 `git push`（与批次 93 不同；若需推送由下一棒或用户执行 `git push origin main`）。
- 其余真机脚本约束沿用批次 90–93 §6：必须在 `Default` 桌面、脚本开头 `SetProcessDPIAware()`、先杀进程再 restore、`PrintWindow` 不渲染 hover 层 / 外部程序窗口、恢复后核对 SHA-256。

---

## 7. 证据索引

| 类别 | 路径 |
|---|---|
| 上一棒交接 | `docs/handoff-2026-12-19-fluxfile-b93-archive-entry-open.md` |
| 设计文档（沿用） | `docs/design-2026-12-19-archive-browsable.md` |
| 本交接 | `docs/handoff-2026-12-19-fluxfile-b94-archive-preview-channels.md` |
| 门禁日志 | `reports/b94-check.log`（20,482 B，00:55:43）、`reports/b94-check-exit.txt`（`CHECK_EXIT=0`） |
| 全量 cargo | `reports/b94-cargo-lib.log`（190,914 B，2052/0/7，00:44:40）、`reports/b94-cargo-psd.log`（12,819 B，16 passed，00:44:03） |
| 构建 | `reports/b94-preflight.log`（`PREFLIGHT_EXIT=0`）、`reports/b94-build.log`、`reports/b94-build-exit.txt`（`BUILD_EXIT=0`）、`reports/b94-build-facts.txt`、主日志 `reports/build-guarded.log`（256,750 B，01:03:16）；`src-tauri/target/release/fluxfile.exe`（90,397,696 B，01:03:15）、`release/local-builds/FluxFile_5.1.3_x64-setup.exe`（47,744,879 B，01:03:13） |
| 真机取证（部分） | `_acceptance/b94/b94-09-launch-archive-url.png`（归档根目录）、`b94-01..08`（锁屏下失败过程帧）、`_acceptance/b94/b94-accept.log`（26,544 B）、`_acceptance/b94/b94-uia.log` |
| 真机探针日志 | `reports/b94-accept-prep.log`、`reports/b94-accept-hits.txt`、`reports/b94-dump-sample.txt`、`reports/b94-drive-run.log`、`reports/b94-drive-exit.txt`、`reports/b94-uia-probe.log`、`reports/b94-uia-invoke1.log`、`reports/b94-dblclick.log`、`reports/b94-launch-url.log`、`reports/b94-shot7.log`、`reports/b94-scripts.log` |
| 用户数据快照 | `.superpowers/sdd/b94-userdata-snapshot/`（47 文件，4,327,211 B） |
| 恢复日志 | `reports/b94-restore.log`（`RESTORED ok=47 bad=0 total=47`，`AFTER_FILES=47`，01:08:15） |
| 脚本与夹具清单 | `.superpowers/sdd/b94-fixture.ps1`、`b94-fixture-manifest.json`、`b94-accept.ps1`、`b94-drive.ps1`、`b94-uia.ps1`、`b94-userdata.ps1`、`b94-build.cmd` |
| 代码笔 | `4c47ee79`（`feat: preview archive entries across info panel quick view and print view`，9 files / +795 / −112） |
| 文档笔 | `87839837`（`docs: record the batch 94 archive preview channels handoff and ledger entry`，2 files / +157 / −1） |
| 补记 | `docs: record the batch 94 commit hashes`（hash 见回答正文与台账） |
