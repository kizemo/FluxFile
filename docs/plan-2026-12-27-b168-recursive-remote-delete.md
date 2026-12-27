# 计划 · 批次 168：原生远程页支持非空目录递归删除（后序递归 + 部分失败如实汇总）

- 日期：2026-12-27
- 版本：FluxFile 5.1.3（**未提交 / 未升版 / 未发版**）
- 前置：批次 167 交接 `docs/handoff-2026-12-26-fluxfile-b167-sftp-e2e-auth.md` §6 第 4 项「若需要产品增量：可规划『非空目录递归删除（带确认与部分失败如实报出）』」。
- 起始状态：`RemoteProvider::remove_path` 对目录要求「必须为空」（SFTP `rmdir` / FTP `RMD` 的协议约束），原生远程页对非空目录点删除只能得到一条错误；Vue 版同样没有递归删除。

## 1. 目标

在原生远程页点删除一个**非空目录**时：

1. 确认框明确告知「将删除文件夹及其全部内容，且无法恢复」；
2. 确认后按**后序**（先子项、后目录自身）把整棵子树删干净；
3. 任何一条删不掉时**不吞失败**：继续删其余兄弟项，最后如实汇总「已删除 N 项、M 项没删掉、第一项路径与原因」，绝不把删了一半报成成功；
4. 远端根目录 `/` 与带 `.`/`..` 的不合法路径一律拒绝；
5. 符号链接一律按一条非目录条目删除，**不进入、不触碰链接目标**（防环、防越界删除）。

范围只覆盖原生 Slint 壳（`--native-ui`）的远程页；Vue 版不动。

## 2. 方案

### 2.1 递归编排 `src-tauri/src/remote/remove_tree.rs`（新文件）

- 只依赖 `RemoteProvider` 的 `read_dir` 与 `remove_path`，FTP / FTPS / SFTP 共用；**不改**各 provider 的 `remove_path` 语义（保留「目录必须为空」，使 `FakeRemoteProvider` 的拒删行为继续可用于测失败路径）。
- 公开 API：
  - `pub const REMOTE_REMOVE_MAX_DEPTH: usize = 64;`
  - `pub struct RemoteRemoveFailure { path, message }`、`pub struct RemoteRemoveReport { removed, failures }`（`is_complete()` / `first_failure()`）。
  - `pub async fn remove_tree(provider, connection_id, remote_path) -> RemoteRemoveReport`：先 `normalize_remote_path`（失败记「远端路径含有不合法的段」）；逻辑路径根 `normalized == "/"` 拒绝（**不是** `is_remote_root_path`，后者判的是 URL 形态）；再进入 `remove_directory`。
- `remove_directory`（`Pin<Box<dyn Future<Output = bool> + Send + 'a>>` 装箱异步递归）：
  - 深度 ≥ 64 ⇒ 记失败「目录层级超过 64 层，已跳过这一支。」返回 false；
  - `read_dir` 失败 ⇒ 原样记失败，返回 false；
  - 子项 `entry.is_dir && !entry.is_symlink` 才递归，否则 `remove_path(..., false)`；
  - 某子项删不掉继续删其余兄弟项；本层有子项没删掉 ⇒ 不再尝试删目录本身、也不给父目录重复记失败；
  - 本层清空后 `remove_path(dir, true)`，成功 `removed += 1`（`removed` 含目录本身）。
- 模块注释写明三条硬规则（不吞失败 / 不跟符号链接走 / 不碰远端根）；不得出现 `tauri::` 路径。

### 2.2 原生壳接线 `src-tauri/src/native_ui.rs`

- `RemoteWriteAction::Remove` 语义扩为「删文件，或删目录及其全部内容」。
- 新增 `enum RemoteWriteOutcome { Done, Removed(RemoteRemoveReport) }`。
- `run_remote_write`：`Remove { is_dir: true }` 调 `crate::remote::remove_tree(...)` 返回 `Ok(Removed(report))`；`Remove { is_dir: false }` / `MakeDir` / `Rename` 返回 `Ok(Done)`。
- `finish_remote_write`：
  - `Ok(Removed(report))` 且 `is_complete()` ⇒ 成功 toast「已删除 N 项。」+ 刷新当前远端目录；
  - 部分失败 ⇒ 逐条 `eprintln!("[native-ui] remote removal left behind: {path} — {message}")`，弹 `warning` 级 toast，标题「<动作>部分失败」，正文「已删除 N 项，M 项没删掉。第一项：路径（原因）」，同样刷新当前远端目录；
  - 其余分支保持原逻辑。
- `on_remote_delete_entry_requested` 记下 `set_remote_entry_delete_is_dir(row.is_dir)`；确认/取消时复位为 `false`。

### 2.3 Slint 确认文案 `src-tauri/ui/app-shell.slint`

- 新增 `in-out property <bool> remote-entry-delete-is-dir: false;`（属性名与回调不重名，避免 Slint 编译期硬错）。
- `RemoteDeleteConfirm` 的 `question` 改为三元表达式：目录 ⇒「确定要删除文件夹「…」及其中全部内容吗？删除后无法恢复。」；否则保持原文案「确定要删除「…」吗？删除后无法恢复。」。**不新增 TouchArea**（不改变 scrim 清单计数）。

### 2.4 单测

- `remove_tree.rs` 7 条 `#[tokio::test]`：三层树后序删除（`removed == 6`、无失败）、空目录（`removed == 1`）、根目录拒绝 + `/pub/..` 不合法、列目录失败原样报出、单个条目被拒后继续删其余（`removed == 3`、`failures == 1`）、目录符号链接不进目标、超过 64 层停止并报层级失败。
- `native_ui.rs` 1 条：成功文案「已删除 4 项。」与部分失败文案包含项数 / 第一项路径 / 原因。

## 3. 不做

- 不动 Vue 版远程页；不动各 provider 的 `remove_path` 语义；
- 不加批量选择删除 / 进度条 / 取消；不加「回收站」语义（远端无回收站，确认框已明示不可恢复）；
- 不改网盘 provider（它们不提供统一的目录递归删除接口，留待后续批次）；
- 不改版本号、不提交、不推送、不发版。

## 4. 验收

- `cargo test --manifest-path src-tauri/Cargo.toml --lib --offline`（新增 8 条全绿；w20 环境性失败另有记录）；
- `npm run check` 全绿（含 `verify-slint-ui` / `verify:scrim`）；
- `scripts/build-release.cmd` 重新打包（改了 `.rs` 与 `.slint`），产物落 `release/local-builds/`；
- 视真机环境可行度做 release 真机验收（本地 SFTP 夹具：非空目录递归删除 + 部分失败路径）；不可行则如实记录未验证边界。
