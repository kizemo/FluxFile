# 交接文档：归档可浏览扩展多格式（批次 91）

> 上一棒：`docs/handoff-2026-12-19-fluxfile-b90-archive-browsable.md`（批次 90 · 归档作为可浏览文件夹 zip 只读浏览）
> 依据：批次 90 handoff §5「下阶段建议」第 1 项「归档浏览后续能力」——rar / 7z / tar 支持
> 收口时间：2026-12-19 晚间
> 范围：仅把「归档作为可浏览文件夹」从 zip 扩展到 tar / tar.gz / tar.bz2 / tar.xz / 7z / rar；只读、无新 IPC、不升版本号、不改 UI 文案与语言包、不发布

---

## 1. 本轮事

| 阶段 | 结果 | 说明 |
|---|---|---|
| 范围与设计 | 已完成 | 沿用批次 90 路径协议（`docs/design-2026-12-19-archive-browsable.md`），不新增设计文档；单文件 `.gz` / `.bz2` / `.xz` 不纳入浏览 |
| 后端实现 | 已完成 | `src-tauri/src/archive/browse.rs` 多格式分派（zip / tar 家族 / 7z / rar）；可浏览判定扩展；不支持错误消息更新 |
| 前端实现 | 已完成 | `src/utils/archive-formats.ts` 扩展复合后缀识别 + `isBrowsableArchiveName`；`resolve-navigable-item-target.ts` 改用名字判定 |
| 单测 | 已完成 | Rust 定向 `archive::browse` 8 passed（新增 4 个 + 替换 1 个）；前端用例更新；全量门禁全绿 |
| 门禁 | 已完成 | `npm run check` → `CHECK_EXIT=0`；全量 `cargo test --lib` → `2044 passed / 0 failed / 7 ignored`（`CARGO_EXIT=0`） |
| 打包 | 已完成 | `scripts/build-release.cmd preflight` → 0；`scripts/build-release.cmd` → `BUILD_EXIT=0`；release `fluxfile.exe` 90,380,800 B；本地安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe` 47,624,119 B（**不覆盖、不上传**已发布包） |
| 真机验收 | 已完成 | release 二进制上逐个打开 6 个归档：tar / tar.gz / tar.bz2 / tar.xz / 7z / rar，进入归档根并显示条目与 `sfm://archive/…::` 路径，面包屑返回夹具目录；权威截图 8 张（另有 1 张失败过程截图） |
| 用户数据恢复 | 已完成 | 验收前快照 47 文件（4,430,874 B）；验收后杀进程（`KILLED=1 LEFT=0`）再恢复，逐文件 SHA-256 `ok=47 bad=0 total=47`、`AFTER_FILES=47`（`reports/b91-restore.log`） |

---

## 2. 代码改动（5 文件 / +378 / −45）

### 2.1 Rust（2 文件）

- `src-tauri/src/archive/browse.rs`：
  - `build_archive_tree` 按 `ArchiveFormat` 分派：Zip → `collect_zip_entries`；Tar / TarGz / TarBz2 / TarXz → `collect_tar_entries<R: Read>`（分别用 `flate2::read::GzDecoder` / `bzip2::read::BzDecoder` / `xz2::read::XzDecoder` 解压后按 tar 解析）；SevenZ → `collect_sevenz_entries`（`sevenz_rust2::ArchiveReader::open(path, Password::empty())`，遍历 `archive().files`，时间取 `last_modified_date.into()`）；Rar → `collect_rar_entries`（`unrar_rs::RarArchive::open(file)`，遍历 `indexed_member_infos()`）。
  - 可浏览判定扩展为 Zip / Tar / TarGz / TarBz2 / TarXz / SevenZ / Rar；不支持的归档返回带 `__ARCHIVE_BROWSE_UNSUPPORTED__` 标记的错误，消息改为 `"{}Only zip, tar, 7z and rar archives can be browsed as folders: {}"`；单文件压缩（如 `note.txt.gz`）判为不支持。
  - 测试：新增 `build_tar_bytes` / `compress_gz` / `compress_bz2` / `compress_xz` 辅助；新增 `browses_tar_and_compressed_tar_variants`、`browses_7z_archive_metadata`、`browses_rar_archive_metadata`、`single_file_compressed_archive_returns_unsupported_error`；旧的 `non_zip_archive_returns_unsupported_error` 被替换。定向运行结果：`8 passed; 0 failed; 0 ignored; 2043 filtered out`。
  - 未引入新依赖；不新增 IPC；不做临时解压；加密头归档只报错、不提供密码输入。
- `src-tauri/src/archive/formats.rs`：`mod tests` → `pub(crate) mod tests`；`build_7z_fixture`、`build_rar5_fixture` 改 `pub(crate)`（供 `browse.rs` 测试复用夹具，避免复制 ~110 行 RAR5 构造代码）。

### 2.2 前端（3 文件）

- `src/utils/archive-formats.ts`：
  - `BROWSABLE_ARCHIVE_EXTENSIONS = ['zip', 'rar', '7z', 'tar', 'tar.gz', 'tgz', 'tar.bz2', 'tbz2', 'tbz', 'tar.xz', 'txz']`；
  - 新增 `BROWSABLE_ARCHIVE_NAME_SUFFIXES`（长后缀优先）与 `isBrowsableArchiveName(name)`（处理 `.tar.gz` 这类复合后缀，不再用单层 `lastIndexOf('.')`）；
  - `isBrowsableArchiveExtension` 保留（grep 确认仅本文件内部引用）。
- `src/utils/resolve-navigable-item-target.ts`：本地归档判定改用 `isBrowsableArchiveName(leafName)`，双击仍进入 `buildArchivePath(path)`（只读浏览）。
- `src/utils/__tests__/resolve-navigable-item-target.test.ts`：更新批次 90 / 91 用例——tar 变体 / 7z / RAR 正例；`note.txt.gz`、`note.txt.bz2`、远程归档路径、归档内嵌套条目均判为文件（`opensAsFile: true`）。

### 2.3 未改动但相关的既有实现（批次 90 已落盘）

- 路径协议 `sfm://archive/<归档本机绝对路径正斜杠>::<归档内路径>`、`PathSite::Archive`、`dir_reader` 路由、面包屑 / 路径规范化 / 只读守卫均直接复用，本轮未改。

---

## 3. 门禁、测试与打包

### 3.1 `npm run check`（`CHECK_EXIT=0`）

- 日志：`reports/b91-check.log`（20,460 B，2026-12-19 21:07:26）；退出码文件 `reports/b91-check-exit.txt`（`CHECK_EXIT=0 CARGO_EXIT=0`）。
- 结果：vitest 主批次 **386 files / 4218 tests passed**（比批次 90 的 4216 多 2 个）；PowerShell 重批次 **3 files / 32 tests passed**；ts / eslint / stylelint 全绿；verify-changelog / verify:readme / verify:changelog-language / verify:commit-subject-language 通过；sandbox `RESULT: VALID (0 violations / 20 patterns)`；`ICON_AUDIT total=139 named=118 unnamed=21 known=21 new=0`；`SLIDER_NAMES_OK sliders=10 named=10`。
- 首轮 `npm run check` 因 `src/utils/archive-formats.ts:101` 的 `@stylistic/arrow-parens` 失败，改 `(suffix) =>` 为 `suffix =>` 后重跑全绿。

### 3.2 全量 `cargo test --lib`（`CARGO_EXIT=0`）

- 日志：`reports/b91-cargo-full.log`（190,114 B，2026-12-19 21:07:56）；结果 **`2044 passed; 0 failed; 7 ignored; 0 measured; 0 filtered out; finished in 26.64s`**（比批次 90 的 2041 多 3 个）。
- 定向：`cargo test --manifest-path src-tauri/Cargo.toml --lib archive::browse` → **8 passed**（0.03 s，`reports/b91-cargo-browse.log`，12,240 B）。

### 3.3 release 打包

- `scripts/build-release.cmd preflight` → `PREFLIGHT_EXIT=0`（Rust 1.90.0）。
- `scripts/build-release.cmd` → `BUILD_EXIT=0`（日志 `reports/build-guarded.log`，257,273 B，2026-12-19 21:12:35）。
- 产物：`src-tauri/target/release/fluxfile.exe` **90,380,800 B**（21:11:54）。
- 本地安装包：`release/local-builds/FluxFile_5.1.3_x64-setup.exe` **47,624,119 B**（21:12:34）；`publish-bundle-to-release.mjs` 不覆盖已发布同名文件，`release/FluxFile_5.1.3_x64-setup.exe` 保持已发布包（47,530,193 B）。**本批未上传、未发布、未升版本号。**
- 注：构建期间与门禁并行（门禁 `cargo test` 等待构建锁后完成），两者退出码均为 0。

### 3.4 提交与推送

- 代码笔 `e17a6694`（`feat: browse tar 7z and rar archives as read-only folders`，5 files / +378 / −45）。
- 文档笔 `ccd0e1a3`（`docs: record the batch 91 archive format support handoff and ledger entry`，2 files / +151 / −1：本 handoff + 台账）。
- `git -c http.proxy= -c https.proxy= push origin main` → `28f6c751..ccd0e1a3`，`PUSH_EXIT=0`；远端 `refs/heads/main` 回读 `ccd0e1a3dae93bbe5a30a2a950aa80ec4481ed98`，与本地 HEAD 相同。
- 随后以一笔 `docs: record the batch 91 commit hashes` 把推送终值补写进本文件与台账；该补记笔的 hash 与远端终值见回答正文（台账中 `批次 91 提交` 行记录代码笔与文档笔）。

---

## 4. 真机验收

- 用户数据快照：`.superpowers/sdd/b91-userdata-snapshot/`（47 文件 + `manifest.json`，4,430,874 B；脚本 `.superpowers/sdd/b91-userdata.ps1 -Mode snapshot|restore`）。
- 夹具：`.superpowers/sdd/b91-fixture.ps1` 生成 `C:\Users\Duanyi\b91-fixture\`，清单 `.superpowers/sdd/b91-fixture-manifest.json`：
  - `sample.tar` **6,656 B** sha256 `5AD56BD7B112E3BF47695D7DBC7516A4A7CBAFB7B5983B9B5AF96B0B52042F3E`
  - `sample.tar.gz` **269 B** sha256 `D04E523F4A7D974653856830889CDC8BD3EBA6145AC0679ED23E5400D52A00E0`
  - `sample.tar.bz2` **279 B** sha256 `A5A44D0957BAF2AE555A802D46143457B7FCD66B7C56B35D47C58A287D5B96BD`
  - `sample.tar.xz` **304 B** sha256 `9079382B5C412E4230989489A8EC9A4D1986F6A1686830B1C49FF74283528B0F`
  - `sample.7z` **296 B** sha256 `91B20D16BE4FAB92BAF6D9BCDBCA60C86C2D86094C9602EAD11D48705775955A`
  - `sample.rar` **112 B** sha256 `2237CD328C9762ACC6C617F83EAEF8E6324468F059F478AD958E45FBEF64677C`
  - `note.txt.gz` **47 B** sha256 `A87A190FAFCF5677EFE8F6695FDCA32A7084491E0695F61677850771CB580CB8`（不可浏览）
  - 目录 `folder.tar\inside.txt`（由夹具脚本生成，用于验证名字以 `.tar` 结尾的目录不被当归档）
- 验收脚本：`.superpowers/sdd/b91-accept.ps1`（由批次 90 脚本替换 B90→B91 生成，纯 ASCII）；驱动 `.superpowers/sdd/b91-drive.ps1`；日志 `_acceptance/b91/b91-accept.log`（57,665 B）；截图 `_acceptance/b91/`。
- 执行与证据（`DESKTOP=Default`、HWND=18027370、RECT=-12,-12 3864x2100、FOCUS_OK=True）：
  1. `Launch -Arg C:\Users\Duanyi\b91-fixture` → `b91-01-fixture-dir.png`：夹具目录显示 `folder.tar`（文件夹）、`note.txt.gz`、`sample.7z`、`sample.tar`、`sample.tar.bz2`、`sample.tar.gz`、`sample.tar.xz`、`sample.rar` 共 8 项。
  2. `sample.tar`：**首次打开未生效**（`b91-02-tar.png` 画面仍是夹具目录，属启动初期双击未落地，非产品缺陷）；补跑 → `b91-02b-tar.png`：sample.tar 归档根 3 项（`docs`、`images`、`root-note.txt`），信息栏路径 `sfm://archive/C:/Users/Duanyi/b91-fixture/sample.tar::`。
  3. `sample.tar.gz` → `b91-03-tar-gz.png`：归档根 3 项（`docs`、`images`、`root-note.txt` 10 B），路径 `sfm://archive/…/sample.tar.gz::`。
  4. `sample.tar.bz2` → `b91-04-tar-bz2.png`：归档根 `docs` + `root-note.txt`（10 B），路径 `sfm://archive/…/sample.tar.bz2::`。
  5. `sample.tar.xz` → `b91-05-tar-xz.png`：归档根 `docs` + `root-note.txt`（10 B），路径 `sfm://archive/…/sample.tar.xz::`。
  6. `sample.7z` → `b91-06-7z.png`：归档根 `docs` + `root-note.txt`（10 B），路径 `sfm://archive/…/sample.7z::`。
  7. `sample.rar` → `b91-07-rar.png`：归档根 `docs` + `root-note.txt`（10 B），路径 `sfm://archive/…/sample.rar::`。
  8. 每轮用面包屑点 `b91-fixture` 返回夹具目录（日志 `BTN_HIT name=b91-fixture` + `REALCLICK`），最终 → `b91-08-back-to-fixture.png`：夹具目录 6 个归档仍在。
- 恢复：先杀进程（`KILLED=1 LEFT=0`），再恢复并逐文件 SHA-256 核对：`RESTORED ok=47 bad=0 total=47`、`AFTER_FILES=47`（`reports/b91-restore.log`，21:15:42）。**收口时未再启动 release 应用。**

---

## 5. 下阶段建议（按优先级）

1. **归档浏览后续能力（批次 90 §5 第 1 项剩余）**：归档内条目打开 / 预览通道；归档内搜索与目录大小统计；归档右键「解压到…」入口；加密 / 分卷归档（zip / 7z / rar）的错误语义与提示文案（会涉及 i18n）；归档内子目录在真机上的多格式展开复核（本轮真机只进到归档根，未点开 `docs` / `images` 子目录；Rust 单测覆盖归档树构建，`browse` 路径与批次 90 zip 子目录共用）。
2. **补做批次 90 §5 第 2 项**：① Alt+Up 返回上级快捷键在归档路径（及本地路径）上的真实行为；② 关闭「显示隐藏文件」设置后归档内隐藏项应不可见。
3. **未被本轮真机覆盖的格式变体**：简写扩展名 `.tgz` / `.tbz2` / `.tbz` / `.txz`、大写扩展名、以及归档内条目双击维持 `opensAsFile: true` 与粘贴拦截在非 zip 多格式上的复核。
4. **批次 89 §5 剩余项**：第 2 项剩余真机取证（进度条全局计数、取消、串行 vs 并发耗时、合并模式走查、shell 引擎删除界面）；W-22 历史占位键 538 个与 13 包 changelog 停在 4.0.6；`merge_index_segments_collapses_segments_above_limit` flaky 继续观察；SMB 压缩协商需真实共享；winget 上游 PR #506020。
5. **`file_lock` 真机测试 flakiness**：`unlock_on_a_locked_file_reports_that_it_is_still_held` / `force_delete_on_a_locked_file_reports_failure_instead_of_faking_success` 的 `wait_for_holder(45s)` 在并行满载全量跑时可能超时；本轮全量一次通过，若再复现勿误判为产品回归。

---

## 6. 诚实边界与工具坑

- **范围**：仅只读浏览、仅扩格式判定与归档树构建；没有新增 IPC、没有新增 UI 文案与语言包、没有设计文档（沿用 `docs/design-2026-12-19-archive-browsable.md`）。
- **单文件压缩不算归档**：`.gz` / `.bz2` / `.xz` 单文件压缩（如 `note.txt.gz`）不可浏览，后端返回带 `__ARCHIVE_BROWSE_UNSUPPORTED__` 标记的错误；加密头归档只报错，不提供密码输入。
- **真机只验到归档根**：6 个格式都进入归档根并显示 `docs` / `root-note.txt` 等条目与 `sfm://archive/…::` 路径；未在真机点开 `docs` / `images` 子目录，未重测归档内粘贴拦截。
- **`sample.tar` 首次双击未生效**：应用启动初期（约 1.5 s 内）UIA / 双击未落地，画面仍为夹具目录（`b91-02-tar.png` 为失败过程截图，勿引用作结论）；补跑 `b91-02b-tar.png` 成功，同一文件在窗口稳定后能正常进入。属启动时序问题，非格式支持缺陷（单测也有 tar 覆盖）。
- **验收日志为 ASCII 编码**：中文名在 `b91-accept.log` 里显示为 `?`（与批次 90 同因），不影响界面证据；`b91-02b` 等截图已目视确认。
- **`publish-bundle-to-release.mjs` 不覆盖已发布同名安装包**：新包落 `release/local-builds/FluxFile_5.1.3_x64-setup.exe`，`release/FluxFile_5.1.3_x64-setup.exe` 仍是已发布旧包。
- **`reports/`、`_acceptance/`、`.superpowers/sdd/` 均被 `.gitignore` 忽略**（`git check-ignore` 实测），本轮证据全部留本地盘，不入库；入库的是 `docs/handoff-…` 与 `docs/open-items-2026-11-24.md` 及 5 个源码文件。
- **门禁与构建并行**：本轮门禁（`npm run check` 后接全量 `cargo test --lib`）与 release 构建同时在后台跑，构建占 cargo 锁使全量测试稍后完成；两者最终退出码均为 0，无回归。
- 其余真机脚本约束沿用批次 90 §6：必须在 `Default` 桌面、脚本开头 `SetProcessDPIAware()`、修复恢复顺序「先杀进程 → 再 restore」、UIA 读不到 Radix Toast、`PrintWindow` 不渲染 hover 层、应用内双击阈值 300 ms。

---

## 7. 证据索引

| 类别 | 路径 |
|---|---|
| 上一棒交接 | `docs/handoff-2026-12-19-fluxfile-b90-archive-browsable.md` |
| 设计文档（沿用） | `docs/design-2026-12-19-archive-browsable.md` |
| 本交接 | `docs/handoff-2026-12-19-fluxfile-b91-archive-browse-formats.md` |
| 门禁日志 | `reports/b91-check.log`（20,460 B）、`reports/b91-check-exit.txt`（`CHECK_EXIT=0 CARGO_EXIT=0`） |
| 全量 cargo | `reports/b91-cargo-full.log`（190,114 B，2044/0/7）、`reports/b91-cargo-browse.log`（12,240 B，8 passed） |
| 构建 | `src-tauri/target/release/fluxfile.exe`（90,380,800 B，21:11:54）、`release/local-builds/FluxFile_5.1.3_x64-setup.exe`（47,624,119 B）、`reports/build-guarded.log`（257,273 B） |
| 真机取证 | `_acceptance/b91/`（`b91-01-fixture-dir.png`、`b91-02b-tar.png`、`b91-03-tar-gz.png`、`b91-04-tar-bz2.png`、`b91-05-tar-xz.png`、`b91-06-7z.png`、`b91-07-rar.png`、`b91-08-back-to-fixture.png`、`b91-accept.log`；`b91-02-tar.png` 为失败过程截图） |
| 用户数据快照 | `.superpowers/sdd/b91-userdata-snapshot/`（47 文件 + `manifest.json`，4,430,874 B） |
| 恢复日志 | `reports/b91-restore.log`（`RESTORED ok=47 bad=0 total=47`） |
| 脚本与夹具清单 | `.superpowers/sdd/b91-fixture.ps1`、`b91-accept.ps1`、`b91-drive.ps1`、`b91-userdata.ps1`、`b91-fixture-manifest.json` |
