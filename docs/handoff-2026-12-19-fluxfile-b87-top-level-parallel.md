# 交接文档：顶层多条目复制 / 移动按目标 `file_name` 分波并发执行（批次 87 · 12 月产品序列）

> 上一棒：`docs/handoff-2026-12-19-fluxfile-b86-merge-concurrent-copy.md`（批次 86 · 合并复制 / 合并移动接入并发复制队列）
> 依据：批次 85 §7 下阶段建议第 1 项（批次 84 §7 第 2 项）：并发复制推广到剩余串行链路 —— `copy_items_impl` / `move_items_impl` 外层按 `source_paths` 串行的顶层循环
> 收口时间：2026-12-19 下午

---

## 1. 本轮事

批次 84 落地了有界并发复制队列 `concurrent_copy::run_copy_queue`；批次 86 把合并模式（`copy_merge` / `move_merge`）接入队列。但 `copy_items_impl` / `move_items_impl` 的**外层循环**仍是「按 `source_paths` 逐条目串行、每个条目内部各自起一次队列」—— 多选几十个小文件从 A 目录复制到 B 目录时，每一条目都要单独跑一次队列，并发度被条目边界切碎。

本棒把外层循环改成 **按顶层目标 `file_name` 贪心分波**：波内所有不同名顶层级目的任务合并进一次 `run_copy_queue_tracked`；同名顶层条目进入后续波（等前一波落盘后再按磁盘状态做冲突决议），保持原串行的冲突语义。进度口径同步改为 **全局复制单元计数**（`processed_count` / `total_count` 全局单调）。

本棒不改前端、不改 IPC 契约、不改版本号、不改 `CHANGELOG.md`。

---

## 2. 依据与边界（刻意没做）

1. **只改两个文件**：`src-tauri/src/concurrent_copy.rs`（只增补、不改既有行为）与 `src-tauri/src/file_operations.rs`（外层分波 + 新 helper + 新增单测）。
2. **并发粒度 = 顶层 `file_name` 贪心分波**：顶层目标路径是 `destination.join(file_name)`，因此**不同 `file_name` 的顶层条目目标路径必不重叠**，可安全同波并发；**同名**顶层条目进后续波，先让前一波落盘，再按磁盘状态做冲突决议（复制默认 `AutoRename`、移动默认 `Skip`、逐路径决议 `per_path_resolutions` 优先）—— 与原串行语义等价。
3. **进度口径改为全局复制单元计数**：`total_units` = 所有顶层条目源树单位之和（有进度回调时目录先 `count_copy_units_with_progress` 预扫并上报「Preparing」事件：pct 0、`processed=Some(0)`、`total=None`；`progress.is_none()` 不做预扫，units 恒 1）。`percent = clamped * 100 / total`。单目录场景与旧口径一致；**多顶层条目**从「逐条目切片 `1/N…N/N`」改为全局 `1/total…total/total`；已取消不发 100%。
4. **`concurrent_copy.rs` 只增补**：新增 `CopyTaskOutcome { NotStarted, Copied, Failed(String) }` 与 `run_copy_queue_tracked(...) -> (CopyQueueOutcome, Vec<CopyTaskOutcome>)`；原 `run_copy_queue` 改为薄封装，既有调用点与既有测试零改动。
5. **旧串行辅助不物理删除**：`report_progress_for_item`、`emit_item_progress`、`collect_copy_tasks`、`copy_dir_recursive_with_progress`、`copy_merge`、`move_merge`、`copy_dir_recursive`、`try_rename_or_copy_delete` 统一加 `#[allow(dead_code)]` 保留（`copy_merge` / `move_merge` 仍被批次 86 单测直接调用）。
6. **移动的同卷快路径仍在**：波准备阶段按条目顺序尝试 `fs::rename`（同卷 O(1) 瞬间完成），失败且属于跨卷回退（`should_fallback_to_copy_delete`）才把文件收集为 CopyTask 进波内队列。**同目录移动**保持旧语义 early-continue（no-op，不计 `skipped_count`）。
7. **取消语义**：收集阶段检测到取消即 `break 'waves`，未执行任务不计结果；`queue_outcome.cancelled` 置 `cancelled = true`，`cancelled = true` 时 `error = None`、`success = false`，结尾不强制补发 100%。
8. **不打包、不真机验收**：纯后端实现替换 + 单测兜底，无界面 / IPC / 安装器改动，无真机判据（沿用批次 85 / 86 口径）；未打包、未发版。

---

## 3. 实现

### 3.1 `src-tauri/src/concurrent_copy.rs`（+71 行改动）

- 新增 `pub enum CopyTaskOutcome { NotStarted, Copied, Failed(String) }`（`Default = NotStarted`）。
- `run_one_task` 增加 `task_index: usize` 与 `outcomes: &Mutex<Vec<CopyTaskOutcome>>`（加 `#[allow(clippy::too_many_arguments)]`）：成功写 `Copied`，失败写 `Failed(format!("{}: {}", task.destination.display(), error))`。
- 原 `run_copy_queue` 主体改名 `pub fn run_copy_queue_tracked(...) -> (CopyQueueOutcome, Vec<CopyTaskOutcome>)`；新增薄封装 `pub fn run_copy_queue(...) -> CopyQueueOutcome` 丢弃 outcomes，保持既有调用点不变。

### 3.2 `src-tauri/src/file_operations.rs` 新增 helper

- `emit_wave_progress`：全局进度节流上报 —— `total == 0` 直接返回；`!force && clamped < total && pct <= *last_pct` 跳过；否则写 `*last_pct = pct` 并回调 `progress_fn(pct, detail, Some(clamped), Some(total))`。
- `prefix_task_labels`：给波内任务 label 加顶层条目前缀。
- `TopLevelEntry` + `build_top_level_entries`：把所有 `source_paths` 归一为顶层条目（含目标 `file_name`、源路径、是否目录、单位数、是否 merge、冲突决议）。
- `partition_top_level_waves`：按 `file_name` 贪心分波（首次出现的名字进当前波；重复名字进后续波）。
- `collect_copy_tree_tasks`（`#[allow(clippy::too_many_arguments)]`）：目录按复制树收集 `CopyTask` 列表（复用原有遍历语义）。

### 3.3 `copy_items_impl` / `move_items_impl` 外层分波

- destination 校验 → 已取消快速返回 → `build_top_level_entries` → `total_units` 预扫与 `partition_top_level_waves` → `'waves` 循环：
  - 波首 / 条目首取消检查；
  - merge 分支走 `collect_copy_merge_tasks` / `collect_move_merge_tasks`；
  - copy 冲突默认 `AutoRename`；move 冲突默认 `Skip`；
  - move 同卷 `fs::rename` 快路径，失败且 `should_fallback_to_copy_delete` 才进队列；
  - 目录用 `collect_copy_tree_tasks` 收集任务；
  - 波内全部条目合并进一次 `run_copy_queue_tracked`（回调接 `emit_wave_progress`）。
- 队列跑完后的归因循环：按 `CopyTaskOutcome` 切片逐条目结算 —— `NotStarted` / 取消置 `cancelled`；失败消息汇总到 `last_error`；merge 条目清理空目录（`is_dir_empty` 后 `remove_dir`，清理失败计 `failed_count`）；move FallbackDir 仅无内层失败且 `record_completed_move_after_copy_delete` 成功时计入 `moved_count` 并 push `moved_paths`。
- 结尾非取消且 `progress.is_some()` 强制 `emit_wave_progress(total, total, ..., force=true)`。
- 修复遗漏：`move_items_impl` 非 merge 分支补回旧语义的同目录 early-continue（`source_and_destination_same_directory` → 推进 `finished_units` 并上报、不记 `skipped_count`）。

### 3.4 新增单测（文件末尾 `mod b87_top_level_parallel_tests`，10 条）

| 测试 | 锁住什么 |
|---|---|
| `copy_runs_multiple_top_level_files_and_reports_global_progress` | 多顶层文件一次复制全落位；进度回调按全局计数单调上报 |
| `copy_same_named_entries_from_different_sources_land_in_later_wave` | 不同源目录的同名顶层文件进后续波，自动改名不互相覆盖 |
| `move_same_named_entries_keep_the_first_and_skip_the_later_wave` | 移动同名顶层项默认 `Skip`，先到者保留、后者不覆盖 |
| `move_replace_resolution_lets_the_later_wave_win` | 逐路径 `Replace` 决议下后波覆盖前波结果 |
| `move_into_same_directory_is_a_noop_without_skipped_count` | 同目录移动 no-op 且不计 `skipped_count` |
| `move_multiple_top_level_files_reports_counts_and_moved_paths` | 多顶层文件移动的计数、`moved_paths` 与全局进度 |
| `copy_mixed_top_level_directory_and_file_tracks_tree_units` | 目录 + 文件混合时按树单位计数 |
| `cancelled_copy_and_move_return_cancelled_without_creating_destination_files` | 预先取消返回 `cancelled` 且目标不产生文件 |
| `copy_merge_handles_same_named_directories_in_sequential_waves` | 合并复制同名目录按波串行、决议生效 |
| `move_merge_handles_same_named_directories_in_sequential_waves` | 合并移动同名目录按波串行、决议生效 |

测试辅助：`write_file` / `read_string` / `source_string`、`type ProgressRecord = (u32, Option<u64>, Option<u64>)`、`run_with_progress(is_move, sources, destination, conflict, per_path, cancel) -> (FileOperationResult, bool, Vec<ProgressRecord>)`（用 `RefCell` 收集回调）。

### 3.5 改动规模（盘上回读）

- `git diff --stat`：**2 files changed, 1524 insertions(+), 448 deletions(-)** —— `src-tauri/src/concurrent_copy.rs`（71 行改动）、`src-tauri/src/file_operations.rs`（1901 行改动）。
- 盘上终态：`src-tauri/src/concurrent_copy.rs` **21,999 B / 598 行**；`src-tauri/src/file_operations.rs` **175,714 B / 5,091 行**。
- 未跟踪/新增源文件：无（`reports/b87-*` 为临时产物，未纳入提交）。

---

## 4. 门禁终值（全部盘上回读）

| 装置 | 终值 |
|---|---|
| `cargo test --lib b87_top_level_parallel_tests`（定向） | **10 passed / 0 failed**（2027 filtered out，0.12 s）；日志 `reports/b87-directed.log` |
| `cargo test --lib`（全量，**不在** `npm run check` 内） | **2030 passed / 0 failed / 7 ignored**（running 2037 tests，21.44 s）；基线批次 86 的 **2020 passed** ⇒ 本棒 +10 条新测试；日志 `reports/b87-cargo-test.log`（188,896 B）、退出码 `reports/b87-cargo-full-exit.txt`（`0`） |
| `npm run check` | **`CHECK_EXIT=0`**：vitest 主批次 **385 文件 / 4196 用例全过**（273.81 s）+ PowerShell 重批次 **3 文件 / 32 用例全过**（80.88 s）；ts / eslint / stylelint 与 `verify-changelog`（`OK CHANGELOG.md 覆盖当前版本，条目顺序正确。`）/ `verify:readme` / `verify:changelog-language` / `verify:commit-subject-language` / `verify:sandbox`（`[sandbox-gate] OK 全部扩展入口通过`）/ `verify:tokens`（`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`）/ `verify:icons`（`ICON_AUDIT total=139 named=118 unnamed=21 known=21 new=0`）/ `verify:sliders`（`SLIDER_NAMES_OK sliders=10 named=10`）全部通过；日志 `reports/b87-check.log`（20,490 B）、退出码 `reports/b87-check-exit.txt`（`CHECK_EXIT=0`） |

---

## 5. 真机验收

**不适用**：本棒只替换后端顶层多条目复制 / 移动的执行方式（分波并发 + 全局进度口径）并补单测，没有界面、IPC 或安装器改动；无真机判据，未打包、未发版。多选顶层条目在打包产物上的进度条观感与取消行为**未做真机走查**，仅由上述 10 条 Rust 单测 + 全量既有 Rust 单测兜底。

---

## 6. 诚实边界与遗留

1. **跨顶层条目的「不同名但目标重叠」**：顶层目标路径是 `destination.join(file_name)`，不同 `file_name` 不会在同一目标目录直接同名；但若某源项本身是目录且内部子项与另一顶层项同名，目标位置不同（`dest/A/x` vs `dest/x`），不存在冲突 —— 原先串行实现同样按此落盘。真正需要保序的同名冲突已由分波覆盖。
2. **合并模式文件级进度**：队列 `on_progress` 已接到 `emit_wave_progress` 上报全局单元（受队列 100 ms 节流），但界面上的实际观感未在真机验证。
3. **移动同卷目录仍是顺序 `fs::rename` 快路径**（O(1)），不走并发队列；只有跨卷回退的文件级任务进波内队列。
4. **取消不是逐字节中断**：沿用队列语义，在每个文件任务开始前检查取消，不中断已开始的单个 `fs::copy`。
5. **错误语义**：单文件失败不中断其余任务，跑完后汇总 `failed_count` / `last_error`（与批次 84 / 86 一致）。
6. **无真机取证、未打包、未发版**；5.1.2 段仍堆着批次 82 / 83 / 84 / 86 / 87 的改动待用户拍板。
7. **上一棒遗留仍在**：P1-2 只完成第一增量（剩余散落路径判定未全量收编）；15 个非中文语言包英文回填（批次 83）；偶发 flaky `merge_index_segments_collapses_segments_above_limit`；并发复制真机吞吐对比与取消取证未做；SMB 压缩协商未做；差异分析第四节第 5 项「归档作为可浏览文件夹」未做。

---

## 7. 下阶段建议

1. **发版 5.1.2 待用户拍板**：批次 82 / 83 / 84 / 86 / 87 已积压，建议先打包 + 真机走查关键路径后发版。
2. **补真机取证**：① 多选顶层条目并发复制的进度条（全局计数 `processed_count / total_count`）与取消行为；② 大文件中途取消的界面行为与最终计数；③ 串行 / 并发两版耗时对比；④ 合并模式（逐冲突决议）界面走查。
3. **合并模式文件级进度**（可选）：若真机观感发现合并大树进度滞后，再细化队列回调到文件级标签。
4. **P1-2 第二阶段（可选）**：把 `remote::is_remote_path` 收为 `path_site::site_of` 的派生判定；评估剩余散落判定。
5. **SMB 压缩协商**：需真实 SMB 共享实测后再决定是否写进承诺。
6. **差异分析第四节第 5 项「归档作为可浏览文件夹」**：落地时给 `PathSite` 加 `Archive` 态。
7. **上棒遗留**：15 个非中文语言包英文回填键统一处理；flaky `merge_index_segments_collapses_segments_above_limit` 若再现两次以上单开一批。

---

## 8. 证据路径清单（全部在本仓）

| 类型 | 路径 |
|---|---|
| 本棒交接文档 | `docs/handoff-2026-12-19-fluxfile-b87-top-level-parallel.md` |
| 未完成事项台账 | `docs/open-items-2026-11-24.md` |
| 上一棒交接 | `docs/handoff-2026-12-19-fluxfile-b86-merge-concurrent-copy.md` |
| 并发复制来源 | `docs/handoff-2026-12-19-fluxfile-b84-concurrent-copy.md` |
| 差异分析 | `docs/arke-comparison-2026-12-18.md` |
| 改动的 Rust 源 | `src-tauri/src/concurrent_copy.rs`、`src-tauri/src/file_operations.rs`（分波 helper + 外层循环 + 10 条单测） |
| 定向测试日志 | `reports/b87-directed.log` |
| 全量 Rust 单测日志 | `reports/b87-cargo-test.log`、`reports/b87-cargo-full-exit.txt` |
| 门禁日志 | `reports/b87-check.log`、`reports/b87-check-exit.txt` |

---

## 9. 本棒提交与推送状态

- 代码笔：`243d5532`（`243d553293f2f45a00517d79dca479b7a87b0fe2`），标题 `perf: run top-level copy and move items through the bounded queue`，**2 files / +1524 / −448**（`src-tauri/src/concurrent_copy.rs`、`src-tauri/src/file_operations.rs`）。
- 文档笔：`617880a1`（`617880a1e3b83324b087e91fb4dbc3b5ae0efd9e`），标题 `docs: record the batch 87 top-level parallel handoff and ledger entry`，**2 files / +169 / −1**（新增 `docs/handoff-2026-12-19-fluxfile-b87-top-level-parallel.md`、更新 `docs/open-items-2026-11-24.md`）。
- 推送：`git -c http.proxy= -c https.proxy= push origin main` **`PUSH_EXIT=0`**（`b1450a8a..617880a1`）；远端 `refs/heads/main` 回读 `617880a1e3b83324b087e91fb4dbc3b5ae0efd9e`，与本地 HEAD 逐字相同。之后有一次补记提交回填本行与台账的推送终值（不改动代码）。

---

## 10. 本棒新增工具坑

1. **`Set-Location` 后带重定向的命令被硬安全策略拦截**：`bash` 工具里 `Set-Location ...; & cargo ... *> 相对或绝对路径` 报 `write/delete targets cannot be verified safely after a command working directory change` ⇒ 不切目录，用 `cargo --manifest-path F:\soft\00selfmade\FluxFile\src-tauri\Cargo.toml` 或让默认 cwd 生效（沿用批次 85 / 86 坑）。
2. **`cargo` 不在默认 PATH**：需先注入 `C:\Users\Duanyi\.rustup\toolchains\1.90.0-x86_64-pc-windows-msvc\bin`；固定 1.90.0 工具链（AGENTS.md §2.17）。
3. **`#[allow(clippy::too_many_arguments)]`**：`run_one_task` 增加 `task_index` 与 `outcomes` 后参数超限，需加该属性；`collect_copy_tree_tasks` 同理。
4. **闭包是 `Copy`**：测试 helper 里 `let callback = |...| ...;` 不必 `drop(callback)`（否则 produces `dropping_copy_types` 警告）。
5. **未读取赋值警告**：`emitted_done = emitted_done.max(total_units);` 在有 `force` 上报后成为 dead assignment，删掉即可。
6. **台账文件行内文本超长**：`read` 工具单行截断 2000 字符，读长行用 node 脚本或定位唯一子串做 `edit`，不要靠肉眼看截断内容。

---

## 11. 一句话接力 prompt（供复制）

见本轮收口回答正文末尾。
