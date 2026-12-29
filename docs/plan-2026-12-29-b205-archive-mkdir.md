# 批次 205 计划：归档内新建目录 + 名称对话框错误换行

## 背景

批次 204 补齐了归档内重命名与删除（写回归档本体）。归档页仍缺「新建目录」，
用户没法在不解压的前提下把一个空目录直接写进 zip / tar 家族归档。
同时 `RemoteNameDialog` 的错误行原本是 `height: 16px; overflow: elide` 单行省略，
归档写操作的长中文错误（如「暂不支持修改此格式的归档（仅支持 zip、tar、tar.gz、tar.bz2、tar.xz）。」）
被截断，用户看不到完整原因。

## 范围

- 支持格式与 b204 一致：`zip`、`tar`、`tar.gz`、`tar.bz2`、`tar.xz`（含 `.tgz/.tbz2/.tbz/.txz` 别名）。
- 明确拒绝（中文错误，不改归档）：
  - `7z` / `rar` / 单文件 `.gz/.bz2/.xz` → 「暂不支持修改此格式的归档（仅支持 zip、tar、tar.gz、tar.bz2、tar.xz）。」
  - 加密 zip → 「暂不支持修改已加密的归档。」
- 新建目录规则：
  - 父路径可为空串（归档根）或已有的归档内目录路径；非法父路径 → 「这个归档条目的路径无效。」
  - 目录名规则复用 `validate_new_name`（不含 `/ \ : * ? " < > |` 与控制字符，不以点/空格结尾，非空，非 `.`/`..`）。
  - 冲突检测大小写不敏感，且覆盖「仅以子项前缀存在的隐式目录」（例如 zip 里只有 `docs/readme.txt` 而无 `docs/` 目录条目，新建 `DOCS` 仍应冲突）→ 「这个文件夹中已存在同名条目。」
  - zip：写入 `<target>/` 目录条目（`SimpleFileOptions::default()`）；重写走 `rewrite_zip` 原样搬运其它条目。
  - tar 家族：写入 `Header::new_gnu()`，size 0、mode 0o755、`EntryType::Directory`、mtime 当前秒，`append_data(..., io::empty())`；重写走 `rewrite_tar`。
  - 目标目录条目不存在时 `CreateDirectory` 不触发 `ENTRY_MISSING`（只有 Delete / Rename 才要求命中）。
- 不引入新依赖。
- `RemoteNameDialog` 错误行改为 `wrap: word-wrap; height: 42px;`，错误非空时隐藏「名称」标签腾出竖向空间；
  面板尺寸、输入框与确定/取消按钮坐标保持不变（兼容既有探针坐标 640,375 / 782,410）。

## 实现

### 1. 后端 `src-tauri/src/archive/write.rs`

- `EntryChange` 新增 `CreateDirectory { parent: &'a [String], new_name: &'a str }`。
- 新增公开 API：

```rust
pub fn create_directory_in_archive(archive_path: &Path, parent_inner: &str, new_name: &str) -> Result<(), String>;
```

- 新辅助：`normalize_parent_path(parent_inner) -> Result<Vec<String>, String>`（空串 = 根，其余走
  `split_inner_segments`，`None` 映射 `ARCHIVE_WRITE_PATH_INVALID`）；
  `has_folder_conflict(entries, parent, new_name)`（目录自身大小写不敏感比对 + 子项前缀隐式目录）。
- `rewrite_zip`：CreateDirectory 跳过 `ensure_target_exists`；冲突检查按 change 分派（Rename→`has_name_conflict`，
  CreateDirectory→`has_folder_conflict`）；映射 arm 保留原名；循环后 `writer.add_directory("<target>/", SimpleFileOptions::default())`。
- `rewrite_tar`：`write_name` 按 change 分派（CreateDirectory 用原名）；`!matches!(change, CreateDirectory) && !found`
  才报 `ENTRY_MISSING`；CreateDirectory 用 `tar::Header::new_gnu()` 写目录条目。

### 2. 单测（`write.rs` 内 `#[cfg(test)]`，新增 4 条）

- `zip_creates_directory_at_root_and_inside_folder`
- `zip_create_directory_rejects_conflicts_invalid_names_and_encryption`（含隐式目录 `DOCS` 冲突、AES 加密 zip 拒绝、`../docs` 非法父路径、6 种非法名）
- `tar_formats_create_directory_and_reject_conflicts`（4 种后缀，`docs/nested` 冲突、`docs/a/b` 非法）
- `create_directory_rejects_unsupported_and_missing_archives`

### 3. 界面

- `src-tauri/ui/components/archive-page.slint`：
  - 新增 `callback entry-new-folder();`
  - 顶栏新增 `PageButton`「新建目录」（`x: parent.width - 532px; width: 80px`，屏幕坐标中心约 `(788,72)`）；
    重命名 `-444`、删除 `-372`、解压到同名文件夹 `-300`、解压到… `-180`、只读/归档徽标 `-84` 保持不变；
    标题/位置两处宽度让出改为 `- 548px`。
- `src-tauri/ui/app-shell.slint`：新增 `callback archive-entry-new-folder();` 并在 `ArchivePage` 实例转发。
- `src-tauri/ui/components/remote-name-dialog.slint`：错误行 `height: 42px; wrap: word-wrap;`；「名称」label
  加 `visible: root.error-text == "";`；面板尺寸与按钮坐标不变。

### 4. 原生壳 `src-tauri/src/native_ui.rs`

- `LocalNameOperation` 新增 `ArchiveMkdir { archive_path, parent_inner }`。
- 新增 `ui.on_archive_entry_new_folder`：取当前归档 `(archive_path, inner_path)`，无归档时 toast
  「未打开归档 / 请先打开一个归档再新建目录。」；否则设 `LocalNameOperation::ArchiveMkdir`、标题「新建归档目录」、
  清空输入与错误、打开对话框。
- `confirm_local_name` 新增 ArchiveMkdir 分支：调 `create_directory_in_archive`，失败 `set_local_name_error`；
  成功清 `local_name_operation` / `archive_pending_delete`、关闭对话框、重载当前目录并 `set_active_page("archive")`、
  toast「已新建目录」。

## 验证与收口

1. `scripts\build-release.cmd cargo-test <绝对日志路径> archive` → exit 0（113 passed / 1 ignored）。
2. `scripts\build-release.cmd preflight` → `cargo-build-release <绝对日志路径>`（后台、不挂 stdout 管道），记录新 exe 指纹。
3. 真机验收 `.superpowers/sdd/b205-rounds.ps1`（纯 ASCII，沙箱自动备份/恢复用户数据）：
   - r1 `sample.zip`：根新建 `newdir` 成功，条目列表出现 `newdir/`，toast 可见；
   - r2 `sample.zip`：进入 `docs` 新建 `sub` 成功；再新建 `nested`（已存在）被拒绝，对话框显示中文错误，Esc 关闭；
   - r3 `sample.tar.gz`：根新建 `tdir`、进入 `docs` 新建 `tsub`，`tar -tf` 列出两条新目录；
   - r4 `sevenz-header.7z`：带密码打开后新建 `xdir` 被拒绝，长中文错误在对话框内换行显示。
4. `npm run check` → exit 0。
5. 文档：spec §6.12 归档行/只读行/§6.12.5 证据段、open-items 末尾三行、
   `docs/handoff-2026-12-29-fluxfile-b205-archive-mkdir.md`、`reports/b205-facts.txt`。
