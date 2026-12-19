# 交接文档：合并复制 / 合并移动接入并发复制队列（批次 86 · 12 月产品序列）

> 上一棒：`docs/handoff-2026-12-19-fluxfile-b85-path-site.md`（批次 85 · 统一 `site_of` 路径抽象第一增量）
> 依据：批次 85 交接 §7 下阶段建议**第 1 项**（批次 84 §7 第 2 项）：并发复制推广到剩余串行链路 `copy_merge` / `move_merge` / 顶层多 `source_paths` 循环（复用 `run_copy_queue`）
> 收口时间：2026-12-19 下午

---

## 1. 本轮事

批次 84 只把 `copy_dir_recursive_with_progress`（普通多文件复制）接入了有界并发队列 `concurrent_copy::run_copy_queue`；**合并模式**（带逐路径冲突决议 `per_path_resolutions` 的复制/移动）仍走 `copy_merge` / `move_merge` 的**逐文件串行递归 + 单流 `copy_file_resilient`**。本棒把这两条链路也改成「阶段 A 收集 `CopyTask` → 阶段 B 复用 `run_copy_queue`」，并保留原有冲突决议（Skip / Replace / AutoRename）与取消语义。

本棒不改前端、不改 IPC 契约、不改版本号、不改 `CHANGELOG.md`。

---

## 2. 依据与边界（刻意没做）

1. **只改 `src-tauri/src/file_operations.rs` 一个文件**：`copy_merge` / `move_merge` 及新增的收集器、移动回退单文件执行函数；`concurrent_copy.rs` 零改动（直接复用 `run_copy_queue` / `CopyTask` / `CopyProgress`）。
2. **顶层多 `source_paths` 循环仍串行**（`copy_items_impl` / `move_items_impl` 的外层 `for (index, source_path_str)`）：每个顶层目录内部已是并发队列；跨顶层条目的合并统一会改动逐条目进度口径（`source_index` / `source_count` 的 `processed_count` / `total_count` 语义），本棒作为第一增量刻意不动，留待下棒。
3. **合并模式的进度粒度保持原样**：仍只在每个顶层条目开始/结束各报一次（`report_progress_for_item`），队列 `on_progress` 目前是空回调；未把合并内部逐文件进度接到 UI（避免改动现有进度契约）。
4. **错误语义变化（与批次 84 队列对齐）**：旧的 `copy_merge` / `move_merge` 遇到第一个文件失败即 `?` 中止整棵子树；现在任务全部进队列执行，单文件失败记入 `outcome.failed` / `last_error`，队列跑完后返回最近一次错误给上层（上层仍按该顶层条目 `failed_count += 1` 计）。⇒ 某一个文件失败后，其余文件仍会被复制/移动（与普通复制路径队列行为一致）。
5. **取消语义**：收集阶段每进入一项检查取消标志（已取消返回 `Err("Operation cancelled")`）；队列阶段沿用批次 84 的「每个文件开始前检查」，不中断已开始的单个文件 `fs::copy`。上层 `copy_items_impl` / `move_items_impl` 的合并分支识别 `"Operation cancelled"` 并置 `cancelled = true`。
6. **`move_merge` 保留整目录改名快路径**：目标目录不存在时先 `fs::rename` 整棵目录（同卷瞬间完成）；只有当改名失败且属于跨卷回退（`should_fallback_to_copy_delete`）时，才创建目标目录并逐文件收集为移动任务（经队列并发执行），队列成功后按收集顺序清理已空的源目录。
7. **单文件移动任务** `move_file_via_rename_or_copy_delete(source, dest) -> io::Result<u64>`：先 `fs::rename`，失败且属于跨卷回退时 `copy_file_resilient` + `fs::remove_file`，与既有 `try_rename_or_copy_delete` 的文件分支语义一致。
8. **不打包、不真机验收**：纯后端实现替换 + 单测兜底，无界面 / IPC / 安装器改动，无真机判据（沿用批次 85 口径）；未打包、未发版。

---

## 3. 实现（全部在 `src-tauri/src/file_operations.rs`）

### 3.1 合并复制 `copy_merge`（收集 + 队列）

- 新增 `merge_cancelled`、`merge_task_size`、`unique_destination_for`、`push_merge_task` 小工具。
- 新增 `collect_copy_merge_tasks` + `collect_copy_merge_children`：按原 `copy_merge` 的全部分支逐条复刻冲突决议语义 —— 同路径（`normalize_path` 相等）文件 Skip/Replace/AutoRename、同路径目录递归子项、源文件对「目标不存在 / 目标是文件 / 目标是目录」三种情况下的 Skip/Replace（`ensure_replace_keeps_source` + 复制或 `remove_dir_all`）/AutoRename（`get_unique_destination_path`）、源目录对「目标不存在 / 目标是文件 / 目标是目录」三种情况的建目录、删旧、递归；所有需要真正写数据的文件被推入 `tasks: Vec<CopyTask>`（`size` 取 `fs::metadata().len()`，历史失败兜底 0）。
- `copy_merge` 新签名加 `cancel: Option<&Arc<AtomicBool>>`：调用收集器 → 有任务则 `run_copy_queue(&tasks, cancel.map(|flag| flag.as_ref()), copy_file_resilient, &mut |_progress: CopyProgress| {})`；`outcome.cancelled` ⇒ `Err("Operation cancelled")`；`outcome.failed > 0` ⇒ `Err(last_error)`；否则 `Ok(())`。

### 3.2 合并移动 `move_merge`（改名快路径 + 文件任务队列）

- 新增 `move_file_via_rename_or_copy_delete`（与 `run_copy_queue` 的 `fn(&Path, &Path) -> std::io::Result<u64>` 回调签名匹配）。
- 新增 `collect_move_merge_tasks` + `collect_move_merge_children`：源片段按原 `move_merge` 语义处理冲突（Skip/Replace/AutoRename）；源目录在目标不存在时先整目录 `fs::rename`，跨卷回退时才递归收集文件任务并把源目录记入 `dirs_to_cleanup`；目标已存在目录或需替换为目录时递归并记录待清理源目录。
- `move_merge` 新签名加 `cancel`：收集 → 文件任务经 `run_copy_queue(..., move_file_via_rename_or_copy_delete, ...)` 执行 → 取消/失败返回 Err → 成功后按收集顺序（子目录先于父目录）对 `dirs_to_cleanup` 逐个 `is_dir_empty` 后 `fs::remove_dir`。

### 3.3 调用点（2 处）

- `copy_items_impl` 合并分支：`copy_merge(source, &dest_path, map, &mut merge_skipped, cancel)`，`Err("Operation cancelled")` ⇒ `cancelled = true`，其余错误仍 `failed_count += 1; last_error = Some(error)`。
- `move_items_impl` 合并分支：`move_merge(source, &dest_path, map, &mut merge_skipped, cancel)`，同样处理取消。

### 3.4 新增单测（文件末尾 `mod b86_merge_queue_tests`，4 条）

| 测试 | 锁住什么 |
|---|---|
| `copy_merge_collects_tasks_and_honors_conflict_resolutions` | 源目录树（含嵌套目录）经收集 + 队列后：新文件落位、嵌套文件落位、`Replace` 覆盖旧内容、`Skip` 保留旧内容并 `skipped_count == 1`、未在决议表里的冲突文件走 AutoRename 且原文件不被改、自动改名恰好产出一个新文件 |
| `copy_merge_cancels_before_collecting_any_task` | 取消标志已置位时 `copy_merge` 返回 `"Operation cancelled"`，且目标目录都不会被创建 |
| `move_merge_moves_tasks_and_removes_emptied_source_dirs` | 目标目录已存在时的合并移动：`Replace` 覆盖嵌套冲突文件、非冲突文件移动到目标、被搬空的源目录树最终被清理 |
| `move_merge_cancels_before_moving_anything` | 取消标志已置位时 `move_merge` 返回 `"Operation cancelled"`，源文件仍在原位、目标没有多出文件 |

### 3.5 改动规模（盘上回读）

- `git diff --stat`：**1 file changed, 412 insertions(+), 165 deletions(-)**（`src-tauri/src/file_operations.rs`）。
- 未跟踪/新增源文件：无（探针脚本 `.superpowers/sdd/b86-*.txt|mjs` 被 gitignore）。

---

## 4. 门禁终值（全部盘上回读）

| 装置 | 终值 |
|---|---|
| `cargo test --lib b86_merge_queue_tests`（定向） | **4 passed / 0 failed**（2023 filtered out，0.06 s）；日志 `reports/b86-cargo-merge-test.log` |
| `cargo test --lib`（全量，**不在** `npm run check` 内） | **2020 passed / 0 failed / 7 ignored**（22.59 s）；基线批次 85 的 **2016 passed** ⇒ 本棒 +4 条新测试；日志 `reports/b86-cargo-test.log`（188,057 B）；退出码落 `reports/b86-cargo-full-exit.txt`（`CARGO_FULL_EXIT=0`） |
| `npm run check` | **`CHECK_EXIT=0`**：vitest 主批次 **385 文件 / 4195 用例全过**（264.52 s）+ PowerShell 重批次 **3 文件 / 32 用例全过**（77.21 s）；ts / eslint / stylelint 与 `verify-changelog` / `verify:readme` / `verify:changelog-language` / `verify:commit-subject-language` / `verify:sandbox`（`[sandbox-gate] OK`）/ `verify:tokens`（`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`）/ `verify:icons`（`ICON_AUDIT total=139 named=118 unnamed=21 known=21 new=0`）/ `verify:sliders`（`SLIDER_NAMES_OK sliders=10 named=10`）全部通过；日志 `reports/b86-check.log`（20,425 B）、退出码 `reports/b86-check-exit.txt`（`CHECK_EXIT=0`） |

---

## 5. 真机验收

**不适用**：本棒只替换后端合并复制 / 合并移动的执行方式并补单测，没有界面、IPC 或安装器改动；无真机判据，未打包、未发版。合并模式的实际界面行为（冲突弹窗选「逐项决议」后的合并路径）**未做真机走查**，仅由上述 4 条 Rust 单测与全量既有 Rust 单测兜底。

---

## 6. 诚实边界与遗留

1. **顶层多 `source_paths` 循环仍串行**（`copy_items_impl` / `move_items_impl` 外层循环）：本棒只完成「合并模式」两条串行链路的并发化。
2. **合并模式进度未细到文件级**：队列进度回调目前为空闭包，界面在每个顶层条目内仍只看到开始/结束两次进度；长合并树期间进度条可能显得停住（旧行为亦然，非回归）。
3. **错误语义变化如上 §2.4**：合并模式单文件失败后不再中止后续文件，总体上更宽容，但与旧版「首个失败即停」不同；无真机行为对比记录。
4. **跨卷移动目录**走 `should_fallback_to_copy_delete` 时逐文件任务经队列并发（每个文件先 `rename` 失败再 copy+delete），不是逐块中断式取消；同卷整目录移动仍是 `fs::rename` 快路径。
5. **无真机取证**：同卷 / 跨卷、逐项冲突决议弹窗后的真实界面结果未在打包产物上验证；未打包。
6. **未改 `CHANGELOG.md`、未改版本号、未发版**；5.1.2 段仍堆着批次 82 / 83 / 84 的改动待用户拍板。
7. **上一棒遗留仍在**：P1-2 只完成第一增量（剩余散落路径判定未全量收编）；15 个非中文语言包英文回填（批次 83）；偶发 `merge_index_segments_collapses_segments_above_limit`；并发复制真机吞吐对比与取消取证未做；SMB 压缩协商未做。

---

## 7. 下阶段建议

1. **顶层多 `source_paths` 循环并发化**（批次 85 §7 第 1 项残留）：需先定「跨顶层条目合并收集」与逐条目进度口径（`processed_count` / `total_count`）。
2. **合并模式文件级进度**（可选）：把 `copy_merge` / `move_merge` 的队列 `on_progress` 接到 `emit_item_progress`，避免合并大树进度停在 0%。
3. **补真机取证**（批次 84 §7 第 3 项）：① 大文件中途取消的界面行为与最终计数；② 串行 / 并发两版耗时对比；③ 合并模式（逐冲突决议）在打包产物上的界面走查。
4. **P1-2 第二阶段（可选）**：把 `remote::is_remote_path` 收为 `path_site::site_of` 的派生判定；评估剩余散落判定。
5. **SMB 压缩协商**：需真实 SMB 共享实测后再决定是否写进承诺。
6. **发版 5.1.2 待用户拍板**：批次 82 / 83 / 84（及本棒，如需）都堆在 5.1.2 段，仍未发版。
7. **差异分析第四节第 5 项「归档作为可浏览文件夹」**：落地时给 `PathSite` 加 `Archive` 态。
8. **上棒遗留**：15 个非中文语言包英文回填键统一处理；flaky `merge_index_segments_collapses_segments_above_limit` 若再现两次以上单开一批。

---

## 8. 证据路径清单（全部在本仓）

| 类型 | 路径 |
|---|---|
| 本棒交接文档 | `docs/handoff-2026-12-19-fluxfile-b86-merge-concurrent-copy.md` |
| 未完成事项台账 | `docs/open-items-2026-11-24.md` |
| 上一棒交接 | `docs/handoff-2026-12-19-fluxfile-b85-path-site.md` |
| 上一棒（并发复制来源） | `docs/handoff-2026-12-19-fluxfile-b84-concurrent-copy.md` |
| 差异分析 | `docs/arke-comparison-2026-12-18.md` |
| 改动的 Rust 源 | `src-tauri/src/file_operations.rs`（合并复制 / 合并移动 + 4 条单测） |
| 定向测试日志 | `reports/b86-cargo-merge-test.log` |
| 全量 Rust 单测日志 | `reports/b86-cargo-test.log`、`reports/b86-cargo-full-exit.txt` |
| 门禁日志 | `reports/b86-check.log`、`reports/b86-check-exit.txt` |

---

## 9. 本棒提交与推送状态

- 代码笔：`0a5d03a4`（`0a5d03a43643fd0c5ffa394b15f9940eda086261`），标题 `perf: run merge copy and move through the bounded copy queue`，**1 file / +412 / −165**（`src-tauri/src/file_operations.rs`）。
- 文档笔：`321a4e08`（`321a4e08a7658af159a56b49ce1608671b890fac`），标题 `docs: record the batch 86 merge queue handoff and ledger entry`，**2 files / +137 / −1**（`docs/handoff-2026-12-19-fluxfile-b86-merge-concurrent-copy.md` 新增、`docs/open-items-2026-11-24.md` 更新）。
- 推送：`git -c http.proxy= -c https.proxy= push origin main` **`PUSH_EXIT=0`**（`98f4068b..321a4e08`）；远端 `refs/heads/main` 回读 `321a4e08a7658af159a56b49ce1608671b890fac`，与本地 HEAD 逐字相同。之后有一次补记提交回填本行与台账的推送终值（不改动代码）。

---

## 10. 本棒新增工具坑

1. 无新增产品 / 验收类坑；沿用批次 85 §10：`bash` 工具里带 `Set-Location` 后写相对输出路径会被本地硬安全策略拦截，后台命令一律用绝对路径重定向到 `reports\`，再读日志文件。
