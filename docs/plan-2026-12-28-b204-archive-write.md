# 批次 204 计划：归档内条目重命名 / 删除（写回归档本体）

## 背景

批次 191–203 已把归档浏览、预览、密码、解压到盘做齐，归档页目前是「只读」定位。
本批次把归档内的写操作补上：重命名条目、删除条目，**直接写回归档本体**（临时文件 + 原子替换）。

## 范围

- 支持格式：`zip`、`tar`、`tar.gz`、`tar.bz2`、`tar.xz`（含 `.tgz/.tbz2/.tbz/.txz` 别名，由 `ArchiveFormat::from_path` 统一识别）。
- 明确拒绝（中文错误，不改归档）：
  - `7z` / `rar` / 单文件 `.gz/.bz2/.xz` → 「暂不支持修改此格式的归档（仅支持 zip、tar、tar.gz、tar.bz2、tar.xz）。」
  - 加密 zip（任一条目 `encrypted()`）→ 「暂不支持修改已加密的归档。」
- 重命名规则：
  - 只改叶子名，不能跨目录（名称不含 `/ \ : * ? " < > |` 与控制字符，不以点/空格结尾，非空，非 `.`/`..`）。
  - 同文件夹内同名冲突（大小写不敏感）→ 「这个文件夹中已存在同名条目。」
  - 重命名目录时，所有 `target/**` 子条目一并改前缀（保留各自尾段）。
- 删除规则：
  - 删除目录时，连同 `target/**` 子条目一并移除。
  - 条目不存在 → 「归档中不存在该条目。」
  - 归档文件不存在 → 「找不到这个归档文件。」；内部路径非法 → 「这个归档条目的路径无效。」
  - 底层读写失败统一映射为「写入归档失败，请检查文件权限或磁盘空间。」（原始错误写 stderr 日志 `[archive-write]`，不直出 UI）。
- 不引入新依赖（zip 8.6 / tar 0.4 / flate2 / bzip2 / xz2 已在 Cargo.toml）。

## 实现

### 1. 后端 `src-tauri/src/archive/write.rs`（新文件，`archive/mod.rs` 加 `pub mod write;`）

公开 API：

```rust
pub fn rename_archive_entry(archive_path: &Path, inner_path: &str, new_name: &str) -> Result<(), String>;
pub fn delete_archive_entry(archive_path: &Path, inner_path: &str) -> Result<(), String>;
```

- `browse.rs` 的 `split_inner_segments` / `decode_entry_name` 改为 `pub(crate)` 供复用。
- 公共前置：`require_supported`（文件存在 + `ArchiveFormat::detect_from_path` 白名单）、
  `normalize_inner_path`（`split_inner_segments` 非空）、`validate_new_name`、`EntryChange { Rename { parent, new_name }, Delete }`。
- zip 重写：`ZipArchive::by_index_raw` 逐条原样搬运（`ZipWriter::raw_copy_file_rename`，不解压不重压缩），
  第一遍收集 `(name_raw, is_dir)`、检测加密、解码文件名（沿用 `detect_zip_entry_encoding` + `decode_entry_name`），
  校验存在/冲突，再逐条决定跳过或改名写入临时文件；`finish()` + `sync_all()`，关掉句柄后 `fs::rename` 覆盖。
- tar 重写：读端按格式套 `GzDecoder` / `BzDecoder` / `XzDecoder`（`Box<dyn Read>`）；
  写端自定义 `TarSink` 枚举（Plain/Gz/Bz2/Xz，统一实现 `Write` 与 `finish()`）；
  遍历 `tar::Archive::entries()`，克隆 header 后改路径（目录补尾 `/`），链接条目走 `append_link`，其余 `append_data(&mut header, path, &mut entry)`；
  校验至少命中一条（否则 `ENTRY_MISSING`），结束后 `builder.into_inner()` → `sink.finish()` 再 `fs::rename` 覆盖。
- 临时文件同目录 `.fluxfile-write-<pid>-<nanos>.tmp`；任何失败都删除临时文件，不碰原归档。
- 中文错误常量统一 `pub const`，单测直接断言字符串。

### 2. 单测（`write.rs` 内 `#[cfg(test)]`，`tempfile::tempdir`）

- zip：重命名文件与目录、删除文件与目录、冲突/非法名/不存在条目、7z 与单文件 `.gz` 不支持、缺失文件、加密 zip（AES）拒绝；
- tar 四后缀（`.tar/.tar.gz/.tar.bz2/.tar.xz`）：重命名、删除目录（子项全消失、其它条目完好）、冲突、不存在条目。

### 3. 界面

- `src-tauri/ui/components/archive-page.slint`：
  - 新增 `callback entry-rename(); entry-delete();`
  - 顶栏「解压到同名文件夹」左侧加「重命名」（64 宽）与「删除」（64 宽）按钮，`button-enabled: root.selected-index >= 0`；标题/路径宽度让出 460px。
  - 「只读」徽标文案改「归档」，注释补 batch 204。
- `src-tauri/ui/app-shell.slint`：
  - 新增 root props：`archive-selected-index: -1`、`archive-delete-open/name/is-dir`；新增 callbacks：`archive-entry-rename/delete`、`archive-delete-confirmed/cancelled`。
  - `ArchivePage` 实例绑定 `selected-index <=> root.archive-selected-index` 并转发新回调。
  - 新增 `RemoteDeleteConfirm` 实例「删除归档条目」（文案「删除后无法恢复」），Escape 与焦点归还各补一条分支。

### 4. 原生壳 `src-tauri/src/native_ui.rs`

- `LocalNameOperation` 增 `ArchiveRename { archive_path, inner_path }`（复用 `local-name-*` 对话框）。
- 新增 `ArchivePendingDelete { archive_path, inner_path, name }` 与 `NavState::archive_pending_delete`。
- 新回调：`on_archive_entry_rename`（预填叶子名）、`on_archive_entry_delete`（弹确认）、`on_archive_delete_confirmed`（调删除 → 重载当前目录 → toast）、`on_archive_delete_cancelled`。
- `confirm_local_name`：命中 `ArchiveRename` 走 `rename_archive_entry`，成功关闭对话框并重载列表 + toast「已重命名」，失败保留对话框显示中文错误。
- `open_archive_path` 成功、`on_archive_back`/`on_archive_up` 回 navigator 时清零 `archive_selected_index`。

## 验证与收口

1. `scripts\build-release.cmd cargo-test reports\b204-cargo-test.log archive` → exit 0。
2. `scripts\build-release.cmd preflight` → `cargo-build-release reports\b204-build-release.log`（后台、不挂 stdout 管道），记录新 exe 指纹。
3. 真机验收 `.superpowers/sdd/b204-rounds.ps1`（纯 ASCII，沙箱自动备份/恢复用户数据）：
   - zip 重命名（成功 + 空名/非法名/冲突拒绝）、删除（确认后消失、其它条目完好）；
   - tar 重命名/删除；7z 拒绝提示；Esc 取消删除。
4. `npm run check` → exit 0。
5. 文档：spec §6.12 归档行与只读行、open-items 末尾三行、handoff-2026-12-28-fluxfile-b204-archive-write.md。
