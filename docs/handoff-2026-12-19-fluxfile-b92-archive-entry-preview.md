# 交接文档：归档内条目预览通道（批次 92）

> 上一棒：`docs/handoff-2026-12-19-fluxfile-b91-archive-browse-formats.md`（批次 91 · 归档可浏览扩展多格式）
> 依据：批次 91 handoff §5「下阶段建议」第 1 项「归档浏览后续能力（批次 90 §5 第 1 项剩余）」中最贴近用户的一环——**归档内条目打开 / 预览通道**的**预览部分**（条目内容读取 + 信息栏文本 / 图片预览）
> 收口时间：2026-12-19 晚间
> 范围：只做「归档内条目内容读取通道」与信息栏预览接入；只读、不落盘、不临时解压、不新增 IPC、不改 UI 文案与语言包、不升版本号、不发布

---

## 1. 本轮事

| 阶段 | 结果 | 说明 |
|---|---|---|
| 范围与设计 | 已完成 | 沿用批次 90 设计（`docs/design-2026-12-19-archive-browsable.md`），不新增设计文档。选「预览通道」作为本批增量；「系统默认程序打开」留待下一棒（需临时落盘与清理策略） |
| 后端实现 | 已完成 | `src-tauri/src/archive/browse.rs` 新增 `ArchiveEntryBytes` + `read_archive_entry_bytes(path, max_bytes)`，覆盖 zip / tar / tar.gz / tar.bz2 / tar.xz / 7z / rar；`src-tauri/src/extensions/filesystem.rs` 把 `read_text_preview` 与 `read_file_binary` 对归档协议路径路由到该通道 |
| 前端实现 | 已完成 | `use-info-panel-image-preview.ts`：归档内图片经 `read_file_binary` 取字节 → Blob URL（含竞态保护与 `revokeObjectURL` 清理），不走 `convertFileSrc` / 缩略图；`use-info-panel-preview-gate.ts`：归档图片按「加载原始文件」计大小门禁 |
| 单测 | 已完成 | Rust 定向 `archive::browse` **10 passed**（新增 2 个 + 扩展 1 个）；前端 `use-info-panel-image-preview.test.ts` **10 passed**（新增 3 个归档用例）；全量门禁全绿 |
| 门禁 | 已完成 | `npm run check` → `CHECK_EXIT=0`；全量 `cargo test --lib` → **2046 passed / 0 failed / 7 ignored** |
| 打包 | 已完成 | `scripts/build-release.cmd preflight` → 0；`scripts/build-release.cmd` → `BUILD_EXIT=0`；release `fluxfile.exe` 90,018,816 B；本地安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe` 47,674,055 B（**不覆盖、不上传**已发布包） |
| 真机验收 | 已完成 | release 二进制上 `preview.zip` 内 `docs/readme.txt` 文本预览与 `images/photo.png` 图片预览均可见；`sample.tar` 内 `docs/readme.txt` 文本预览可见；权威截图 7 张（另有多张失败过程帧已被成功帧覆盖） |
| 用户数据恢复 | 已完成 | 验收前快照 47 文件（4,430,874 B）；验收后先杀进程（`KILLED=1 LEFT=0`）再恢复，逐文件 SHA-256 `ok=47 bad=0 total=47`、`AFTER_FILES=47`（`reports/b92-restore.log`）；收口时应用进程数为 0 |

---

## 2. 代码改动（5 文件 / +608 / −17）

### 2.1 Rust（2 文件）

- `src-tauri/src/archive/browse.rs`（+约 410）：
  - 抽出 `is_browsable_format(Option<&ArchiveFormat>) -> bool` 与 `archive_browse_unsupported_error(&Path) -> String`，`build_archive_tree` 改复用（行为不变，错误消息保持 `"{}Only zip, tar, 7z and rar archives can be browsed as folders: {}"` 与 `__ARCHIVE_BROWSE_UNSUPPORTED__` 标记）。
  - 新增 `pub struct ArchiveEntryBytes { pub bytes: Vec<u8>, pub truncated: bool }` 与 `pub fn read_archive_entry_bytes(path: &str, max_bytes: Option<usize>) -> Result<ArchiveEntryBytes, String>`：
    - 先解析归档路径并判定可浏览格式（单文件 `.gz`/`.bz2`/`.xz` 与不认识的格式先报不支持错误），再要求 `inner_path` 非空（归档根路径报 `Path is not a file in archive: …`）。
    - 条目名匹配用 `matches_inner_path`（与建树同一套 `split_inner_segments` 段规则：`\` 归一、跳过空段/`.`，拒绝 `..`/`:`/NUL）。
    - **zip**：先按 `collect_zip_entries` 同样的方式解码条目名（UTF-8 优先，非 UTF-8 样本走 `detect_zip_entry_encoding` + `decode_entry_path_str`，失败 lossy），定位条目索引后 `by_index(index)` 读出。
    - **tar 家族**：`tar::Archive::entries()` 顺序匹配后读 `entry`（`Tar` 用文件流；`TarGz` / `TarBz2` / `TarXz` 分别包 `flate2::read::GzDecoder` / `bzip2::read::BzDecoder` / `xz2::read::XzDecoder`）。
    - **7z**：`sevenz_rust2::ArchiveReader::open(path, Password::empty())` + `for_each_entries`，命中条目读入后返回 `Ok(false)` 提前停止。
    - **rar**：`unrar_rs::RarArchive::open(file)`，用 `member_names().len()` + `member_info(index)` 定位非目录条目索引，`extract_member(index, &ExtractOptions::default(), None).into_bytes()` 后在内存按 `max_bytes` 截断（`Some(0)` 得空字节且 `truncated=false`）。
    - `read_limited_bytes`：`Some(0)` → 空字节 + `truncated=false`（与 `read_text_preview` 现有语义一致）；`Some(n)` → 最多读 n 字节后再读取 1 字节探测是否截断；`None` → `read_to_end` 读全量。
    - 未引入新依赖；不新增 IPC；不落盘、不做临时解压；加密条目（rar 加密成员等）直接报错、不提供密码输入。
  - 测试：新增 `reads_zip_entry_bytes_with_limit`（全量 / 恰好等于 / 截断 / 0 字节 / 中文名 / 目录 / 归档根 / 缺失）、`reads_entry_bytes_across_formats`（tar / tar.gz / tar.bz2 / tar.xz 全量 + 截断 + 缺失；7z 全量 + 截断；rar 全量 + 截断）；扩展 `single_file_compressed_archive_returns_unsupported_error` 断言 `read_archive_entry_bytes` 同样返回不支持错误。
- `src-tauri/src/extensions/filesystem.rs`（+18）：
  - `read_text_preview(path, max_bytes)`：`site_of(&path) == PathSite::Archive` 时调用 `read_archive_entry_bytes(&path, Some(limit))`，返回既有 `ReadTextPreviewResult { bytes, truncated }`（`usize::try_from` 失败提示与本地分支一致）。信息栏文本预览与快速查看文本预览共用该 IPC，自动受益。
  - `read_file_binary(path)`：归档路径调用 `read_archive_entry_bytes(&path, None)` 返回全量字节（供信息栏图片预览 blob 化使用）。

### 2.2 前端（3 文件）

- `src/modules/navigator/components/info-panel/composables/use-info-panel-image-preview.ts`：
  - 新增 `isArchiveEntry`（`isArchivePath(entry.path)`）；`archiveImageSrc` + `archiveRequestSequence` + `archiveObjectUrl`，`watch` 归档图片条目路径后 `invoke<number[]>('read_file_binary', { path })` → `new Blob([new Uint8Array(rawBytes)], { type: entry.mime ?? 'image/*' })` → `URL.createObjectURL`；切条目 / 卸载时 `URL.revokeObjectURL` 并递增序号丢弃过期响应。
  - 归档条目的 `usesThumbnailImagePreview = false`、`mediaSrc` 与 `imagePreviewSrc` 直接返回 blob URL（不再走 `convertFileSrc` / `getImageThumbnail`）；本地条目逻辑不变。
- `src/modules/navigator/components/info-panel/composables/use-info-panel-preview-gate.ts`：
  - `imageUsesOriginalFile: isArchivePath(entry.path) || !shouldUseImageThumbnail(...)` —— 归档图片没有缩略图，预览总是按原始字节加载，按「加载整文件」参与 `tooLarge` 门禁。
- `src/modules/navigator/components/info-panel/composables/__tests__/use-info-panel-image-preview.test.ts`：
  - mock `invoke`（hoisted `mockInvoke`）与 `URL.createObjectURL` / `revokeObjectURL`；新增 3 个用例：归档图片经 `read_file_binary` 生成 blob URL（且不调用 `convertFileSrc` / `getImageThumbnail`、Blob 类型为 `image/png`）；切换归档图片时撤销上一个 blob URL；从归档图片切回本地图片时撤销 blob URL 并恢复既有缩略图行为。`mockCreateObjectUrl` 用 `vi.fn<(blob?: Blob) => string>(...)` 泛型签名（避免 eslint `no-unused-vars`）。

### 2.3 未改动但相关的既有实现

- 归档协议路径 `sfm://archive/<归档路径>::<内部路径>`、`PathSite::Archive`、`read_dir` / `get_dir_entry` 路由、面包屑与只读闸门沿用批次 90 / 91，本轮未改。
- 信息栏文本预览 (`info-panel-preview.vue`) 仍调用 `read_text_preview`，未改前端调用点；`determineFileType` 的扩展名判定对归档协议路径可直接取到末段扩展名（已核对 `quick-view.ts::getFileExtension`）。

---

## 3. 门禁、测试与打包

### 3.1 `npm run check`（`CHECK_EXIT=0`）

- 日志：`reports/b92-check.log`（20,443 B，2026-12-19 21:52:03）；退出码 `reports/b92-check-exit.txt`（`CHECK_EXIT=0`）。
- 结果：vitest 主批次 **386 files / 4222 tests passed**（比批次 91 的 4218 多 4 个）；PowerShell 重批次 **3 files / 32 tests passed**；ts / eslint / stylelint 全绿；verify-changelog / verify:readme / verify:changelog-language / verify:commit-subject-language 通过；sandbox `RESULT: VALID (0 violations / 20 patterns)`；`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`；`ICON_AUDIT total=139 named=118 unnamed=21 known=21 new=0`；`SLIDER_NAMES_OK sliders=10 named=10`。
- 首轮失败记录（过程）：`vue-tsc` 报测试里 `mockCreateObjectUrl.mock.calls[0]?.[0]` 类型为 `[]`（mock 无参数签名）；改成 `vi.fn<(blob?: Blob) => string>` 后 ts 通过，但 `_blob` 参数触发 `@typescript-eslint/no-unused-vars`（eslint 失败，`CHECK_EXIT=1`）；改用泛型签名无参数后重跑全绿。

### 3.2 全量 `cargo test --lib`（`CARGO_FULL_EXIT=0`）

- 日志：`reports/b92-cargo-full.log`（190,394 B，2026-12-19 21:41:27）；结果 **`2046 passed; 0 failed; 7 ignored; 0 measured; 0 filtered out; finished in 22.38s`**（比批次 91 的 2044 多 2 个）。
- 定向：`cargo test --manifest-path src-tauri/Cargo.toml --lib archive::browse` → **10 passed**（0.17 s，`reports/b92-cargo-browse.log`，12,382 B，21:38:59）。
- 首跑定向失败记录（过程）：`single_file_compressed_archive_returns_unsupported_error` 因 `inner_path` 空检查排在格式检查之前而命中「不是文件」错误；调整为先判格式再判空后通过。

### 3.3 release 打包

- `scripts/build-release.cmd preflight` → `PREFLIGHT_EXIT=0`（`reports/b92-preflight.log` / `b92-preflight-exit.txt`）。
- `scripts/build-release.cmd` → `BUILD_EXIT=0`（`reports/b92-build-exit.txt`；日志 `reports/build-guarded.log`，256,917 B，21:53:01）。
- 产物：`src-tauri/target/release/fluxfile.exe` **90,018,816 B**（21:53:00）。
- 本地安装包：`src-tauri/target/release/bundle/nsis/FluxFile_5.1.3_x64-setup.exe` 47,674,055 B（21:52:57）；`release/local-builds/FluxFile_5.1.3_x64-setup.exe` 同 47,674,055 B；`release/FluxFile_5.1.3_x64-setup.exe` 仍是已发布包 **47,530,193 B**（20:00:21，不被覆盖）。**本批未上传、未发布、未升版本号。**
- 门禁与构建并行执行（`npm run check` 内无 cargo 步骤，与 release 构建不抢锁）。

### 3.4 提交与推送

- 代码笔 `dc6e3d10`（`feat: preview archive entries through the info panel`，5 files / +608 / −17）。
- 文档笔 `86379f44`（`docs: record the batch 92 archive entry preview handoff and ledger entry`，2 files / +157 / −1：本 handoff + 台账）。
- `git push origin main`（走本机配置代理 `http://127.0.0.1:7897`）→ `96a4e35d..86379f44`，`PUSH_EXIT=0`；远端 `refs/heads/main` 回读 `86379f4439b8b3d423cd3f62e67be61c1a69c7e7`，与本地 HEAD 相同。
- 推送过程记录：先按批次 91 写法 `-c http.proxy= -c https.proxy=` 直连失败两次（`Recv failure: Connection was reset` / `Failed to connect to github.com port 443 after 21057 ms`），改走默认代理配置后推送成功。
- 随后以一笔 `docs: record the batch 92 commit hashes` 把终值补写进本文件与台账；该补记笔的 hash 与远端终值见回答正文。

---

## 4. 真机验收

- 用户数据快照：`.superpowers/sdd/b92-userdata-snapshot/`（47 文件 + `manifest.json`，4,430,874 B；脚本 `.superpowers/sdd/b92-userdata.ps1 -Mode snapshot|restore`，由 b91 脚本改前缀生成，纯 ASCII）。
- 夹具：`.superpowers/sdd/b92-fixture.ps1` 生成 `C:\Users\Duanyi\b92-fixture\`，清单 `.superpowers/sdd/b92-fixture-manifest.json`：
  - `preview.zip` **17,972 B** sha256 `9B54D53890B0F8B128300C28FFD18FDF62218F0762DADB91289B8E0F86B1F153`（`docs/readme.txt` 4 行 168 B + `images/photo.png` 480x300 渐变 PNG 33.4 KB）
  - `sample.tar` **37,888 B** sha256 `FF72FACB147F5BC4149D834A9771663F2C62DCE029208D2BE650D7E514EABB3D`（同内容）
- 验收脚本：`.superpowers/sdd/b92-accept.ps1`（由 b91 脚本改前缀生成并新增 `Select` 单选模式，纯 ASCII，UIA 命中 + 真实点击 + PrintWindow 截图）；驱动 `.superpowers/sdd/b92-drive.ps1`；日志 `_acceptance/b92/b92-accept.log`（128,904 B）；截图 `_acceptance/b92/`。
- 执行与证据（`DESKTOP=Default`，HWND=6033804 / 2098340，RECT=-12,-12 3864x2100）：
  1. 首轮驱动：Launch → `b92-01-fixture-dir.png` 显示夹具目录 `preview.zip`、`sample.tar` 两项。但该次 `FOCUS_OK=False`（FG=0），`preview.zip` 的 `FASTDBL events=0` 未落地，后续 zip 步骤全部停在夹具目录（`b92-02..06-zip-*.png` 为失败过程帧，内容与夹具目录相同）。点面包屑 `b92-fixture` 后焦点恢复（`REALCLICK events=4`、`FOCUS_OK=True`）；随后 `sample.tar` → `docs` → `readme.txt` 全部命中：`b92-07-tar-root.png`（归档根 `docs`、`images`，路径 `sfm://archive/C:/Users/Duanyi/b92-fixture/sample.tar::`）、**`b92-08-tar-text-preview.png`**（信息栏文本预览显示 4 行正文，路径 `sfm://archive/.../sample.tar::docs/readme.txt`，168 B，`text/plain`）。
  2. 第二次补跑未重启应用：上轮末尾点当前目录同名面包屑把地址栏切进编辑态并带了过滤词 `sample.tar`，列表只剩 `sample.tar`，`preview.zip` 的 UIA 全部 `UIA_MISS`（该轮截图随后被成功帧覆盖，仅日志可查）。
  3. 重新 Launch（`b92-10-relaunch.png`，`FOCUS_OK=True`）：`preview.zip` → **`b92-02b-zip-root.png`**（归档根 `docs`、`images`，路径 `sfm://archive/C:/Users/Duanyi/b92-fixture/preview.zip::`）→ `docs` → **`b92-03b-zip-docs.png`** → 单击 `readme.txt` → **`b92-04b-zip-text-preview.png`**（信息栏文本预览显示 `FluxFile archive preview fixture (batch 92)` 等 4 行，路径 `sfm://archive/.../preview.zip::docs/readme.txt`，168 B，`text/plain`）→ 点面包屑 `preview.zip` 回根 → `images` → **`b92-05b-zip-images.png`** → 单击 `photo.png` → **`b92-06b-zip-image-preview.png`**（信息栏实际渲染出蓝-橙渐变 PNG 图片与 `FluxFile B…` 文字，路径 `sfm://archive/.../preview.zip::images/photo.png`，`image/png`，33.4 KB）。
  4. 首轮结束时已用面包屑返回夹具目录 → `b92-09-back-to-fixture.png`。
- 恢复：`KILLED=1 LEFT=0` → 恢复并逐文件 SHA-256 核对 `RESTORED ok=47 bad=0 total=47`、`AFTER_FILES=47`、`TIME=2026-12-19 21:58:50`（`reports/b92-restore.log`，`RESTORE_EXIT=0`）。**收口时 `Get-Process fluxfile` 计数为 0，未再启动 release 应用。**

---

## 5. 下阶段建议（按优先级）

1. **归档内条目「用系统默认程序打开」**（批次 91 §5 第 1 项「打开 / 预览通道」的剩余一半）：归档内文件双击目前仍走 `opensAsFile: true` → `openPathDefault`（对 `sfm://archive/...` 路径必然失败）。需要设计临时/缓存落盘位置、按归档+内部路径+更新时间命名与清理策略、冲突与超大条目处理（可路由进既有 `open_with_default`，也可新增命令）。
2. **归档内条目预览的剩余通道**：快速查看窗口的文本路径复用 `read_text_preview`（通道已通），但图片 / 视频 / PDF 仍走 `convertFileSrc`（归档路径不可达）；信息栏视频预览、PDF 预览、PSD 缩略图同样未接入。可按本轮图片方案（字节 → Blob URL）逐类扩展，或统一在信息栏 / 快速查看抽一个「媒体源解析」工具。
3. **归档浏览后续能力（批次 91 §5 第 1 项其余）**：归档内搜索与目录大小统计；归档右键「解压到…」入口；加密 / 分卷归档（zip / 7z / rar）的错误语义与提示文案（会涉及 i18n）；归档内子目录多格式真机展开复核（本轮真机已展开 zip / tar 的 `docs` / `images` 子目录，tar.gz / tar.bz2 / tar.xz / 7z / rar 的子目录展开仍只有 Rust 单测覆盖）。
4. **补做批次 90 §5 第 2 项 / 批次 91 §5 第 2-3 项**：① Alt+Up 返回上级快捷键在归档路径（及本地路径）上的真实行为；② 关闭「显示隐藏文件」设置后归档内隐藏项应不可见；③ 简写扩展名 `.tgz` / `.tbz2` / `.tbz` / `.txz`、大写扩展名，以及归档内条目双击维持 `opensAsFile: true` 与粘贴拦截在非 zip 多格式上的复核。
5. **批次 89 §5 剩余项与 flaky**：进度条全局计数 / 取消 / 串行 vs 并发耗时、合并模式走查、shell 引擎删除界面；W-22 历史占位键；`merge_index_segments_collapses_segments_above_limit` 与 `file_lock` 真机测试 flakiness 继续观察；SMB 压缩协商需真实共享；winget 上游 PR #506020。

---

## 6. 诚实边界与工具坑

- **范围**：只做只读条目内容读取（内存，不落盘、不临时解压）与信息栏预览接入；没有新增 IPC、没有改 UI 文案与语言包、没有升版本号、没有发布。
- **真机覆盖有限**：真机只验到 `preview.zip` 的文本 + 图片预览、`sample.tar` 的文本预览；tar.gz / tar.bz2 / tar.xz / 7z / rar 的条目字节读取只由 Rust 单测（`reads_entry_bytes_across_formats`）覆盖，未上真机。
- **快速查看窗口只通文本**：`quick-view.vue` 文本预览走 `read_text_preview` 应自动可用（未单独真机取证）；图片 / 视频 / PDF / PSD 仍走 `convertFileSrc` 或缩略图 IPC，归档内不可用。
- **`read_file_binary` 归档分支无大小上限**：全量读入内存；信息栏图片只对图片条目调用，且预览门禁已把归档图片按原始大小计入 `autoPreviewMaxSizeMb`（默认 25 MB）；非图片场景若误用该路径需自行限流。
- **rar 大条目**：`extract_member(...).into_bytes()` 受 unrar-rs 内存物化上限约束，超限返回错误（非流式截断）；本轮只做真机小夹具与单测小夹具。
- **加密头归档**：7z / rar 加密头在打开阶段已报错；条目级加密成员读取会报 rar 错误，不提供密码输入（沿用批次 91 边界）。
- **首次启动焦点问题**：`Launch` 后首个 `Get-Foreground` 可能 `FG=0`，`SendInput` 的 `DoFastDblClick` 返回 `events=0`（非产品缺陷）；一次真实点击后焦点恢复。遇 UIA 找不到条目先看截图里的地址栏是否处于编辑态 + 过滤中——在**当前目录**再点同名面包屑会打开路径编辑框并带过滤词。
- **PowerShell 调用 npm 的门禁写法**：本机 bash 策略会拦截 `Set-Location …; … > reports\…`（`Local hard safety policy blocked bash: write/delete targets cannot be verified safely after a command working directory change`）；改用 `npm --prefix F:\soft\00selfmade\FluxFile run check *> F:\…\reports\b92-check.log` 可正常执行。`cargo test` 直接用 `--manifest-path` 绝对路径、重定向绝对路径也可绕过。
- **Vitest mock 的类型坑**：`vi.hoisted(() => vi.fn(() => 'x'))` 的 `mock.calls[0]` 是零元组，TS 报 `Tuple type '[]' has no element at index '0'`；改 `vi.fn<(blob?: Blob) => string>(...)` 可保留调用参数类型，但不要写未使用的命名参数（eslint `no-unused-vars`）。
- **Rust 错误消息约定**：新增读取通道复用 `Only zip, tar, 7z and rar archives can be browsed as folders: …` 与 `__ARCHIVE_BROWSE_UNSUPPORTED__` 标记；条目缺失 / 目录 / 根路径均为普通 `Err(String)`，前端预览失败时显示占位状态（本次真机未触发失败态）。
- **`reports/`、`_acceptance/`、`.superpowers/sdd/` 均被 `.gitignore` 忽略**，本轮证据全部留本地盘，不入库；入库的是 `docs/handoff-…` 与 `docs/open-items-2026-11-24.md` 及 5 个源码文件。
- 其余真机脚本约束沿用批次 90 / 91 §6：必须在 `Default` 桌面、脚本开头 `SetProcessDPIAware()`、先杀进程再 restore、`PrintWindow` 不渲染 hover 层、恢复后核对 SHA-256。

---

## 7. 证据索引

| 类别 | 路径 |
|---|---|
| 上一棒交接 | `docs/handoff-2026-12-19-fluxfile-b91-archive-browse-formats.md` |
| 设计文档（沿用） | `docs/design-2026-12-19-archive-browsable.md` |
| 本交接 | `docs/handoff-2026-12-19-fluxfile-b92-archive-entry-preview.md` |
| 门禁日志 | `reports/b92-check.log`（20,443 B，21:52:03）、`reports/b92-check-exit.txt`（`CHECK_EXIT=0`） |
| 全量 cargo | `reports/b92-cargo-full.log`（190,394 B，2046/0/7）、`reports/b92-cargo-browse.log`（12,382 B，10 passed） |
| 构建 | `reports/b92-build-exit.txt`（`BUILD_EXIT=0`）、`reports/b92-preflight-exit.txt`（`PREFLIGHT_EXIT=0`）、`reports/build-guarded.log`（256,917 B，21:53:01）；`src-tauri/target/release/fluxfile.exe`（90,018,816 B，21:53:00）、`release/local-builds/FluxFile_5.1.3_x64-setup.exe`（47,674,055 B） |
| 真机取证 | `_acceptance/b92/`（`b92-01-fixture-dir.png`、`b92-02b-zip-root.png`、`b92-03b-zip-docs.png`、`b92-04b-zip-text-preview.png`、`b92-05b-zip-images.png`、`b92-06b-zip-image-preview.png`、`b92-07-tar-root.png`、`b92-08-tar-text-preview.png`、`b92-09-back-to-fixture.png`、`b92-10-relaunch.png`、`b92-accept.log`；`b92-02..06-zip-*.png` 为失败过程帧） |
| 用户数据快照 | `.superpowers/sdd/b92-userdata-snapshot/`（47 文件 + `manifest.json`，4,430,874 B） |
| 恢复日志 | `reports/b92-restore.log`（`RESTORED ok=47 bad=0 total=47`，21:58:50） |
| 脚本与夹具清单 | `.superpowers/sdd/b92-fixture.ps1`、`b92-accept.ps1`、`b92-drive.ps1`、`b92-userdata.ps1`、`b92-fixture-manifest.json` |
| 代码笔 | `dc6e3d10`（`feat: preview archive entries through the info panel`，5 files / +608 / −17） |
| 文档笔 | `86379f44`（`docs: record the batch 92 archive entry preview handoff and ledger entry`，2 files / +157 / −1） |
| 推送 | `git push origin main` → `96a4e35d..86379f44`（`PUSH_EXIT=0`）；远端 `refs/heads/main` = `86379f4439b8b3d423cd3f62e67be61c1a69c7e7` |
| 补记笔 | `docs: record the batch 92 commit hashes`（hash 见回答正文与台账「批次 92 提交」行） |
