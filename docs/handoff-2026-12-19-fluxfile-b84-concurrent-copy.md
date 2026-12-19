# 交接文档：多文件并发复制队列（批次 84 · 12 月产品序列）

> 上一棒：`docs/handoff-2026-12-19-fluxfile-b83-everything-search-syntax.md`（批次 83 · Everything 兼容搜索语法层）
> 差异分析（本棒依据）：`docs/arke-comparison-2026-12-18.md` 第四节「建议的落地顺序」**第 3 项**（P0-2 多文件并发复制）
> 批次号说明：台账 `docs/open-items-2026-11-24.md` 里 11 月 relay 链也有「批次 83」条目，与本序列**不是同一批次**。本棒属 12 月产品序列，接在批次 83 之后。
> 收口时间：2026-12-19 上午

---

## 1. 本轮事

按 `docs/arke-comparison-2026-12-18.md` 第四节「建议的落地顺序」第 3 项，实施**多文件并发复制队列**：

- 有界并发（≤ 4 worker）；
- 大文件单流（≥ 8 MiB 进独立车道）、小文件多并发；
- 保留「按条目计量 + 100ms/500 条目节流」的进度语义与取消语义。

本棒范围只有后端 `copy_dir_recursive_with_progress` 这一条链路，不动前端、不动 IPC 契约、不改版本号。

---

## 2. 依据与边界（刻意没做）

差异分析 P0-2 原文要点：FluxFile 现为 `copy_move_job.rs` 的 `tokio::spawn` + `spawn_blocking` 单流复制；建议引入有上限的并发复制队列——大文件单流、小文件多并发；取消语义与进度语义沿用已有「按条目计量 + 100ms 节流」模式，别丢。

本棒边界：

1. **不引入新依赖**：用标准库 `std::thread::scope` + `AtomicUsize` 抢任务 + `mpsc` 回传事件（`rayon` 仍只用于 `dir_size.rs`）。
2. **只改目录递归复制**：`copy_dir_recursive_with_progress` 改为「先收集任务 → 再并发排队执行」。**顶层多 `source_paths` 的循环、`copy_merge` / `move_merge` 仍串行**（未纳入本棒）。
3. **进度回调只在调用线程执行**：上层签名是 `&mut dyn FnMut`（非 `Send`），worker 线程不能直接回调；worker 只发 mpsc 事件，调用线程统一节流后回调。
4. **取消只在每个文件任务开始前检查**：正在复制的大文件中途取消要等该文件复制完（不是逐块中断）。
5. **大文件车道**：存在 ≥ 8 MiB 任务时，小文件 worker 上限降到 3（总并发仍 ≤ 4），保证大文件至少占一条车道；无大文件时最多 4 个 worker 并行小文件。
6. **目录遍历先收集后复制** ⇒ `read_dir` 失败会比旧行为更早中止（收集阶段就失败）。
7. **SMB 压缩协商不做**（差异分析注明它是服务端能力，需实测后再决定是否写进承诺）。

---

## 3. 实现

### 3.1 新增：`src-tauri/src/concurrent_copy.rs`（546 行 / 19,935 B）

- 常量：`MAX_COPY_WORKERS = 4`、`LARGE_FILE_THRESHOLD_BYTES = 8 MiB`、`PROGRESS_INTERVAL = 100 ms`、`PROGRESS_ITEM_INTERVAL = 500`。
- 类型：`CopyTask`、`CopyProgress`、`CopyOutcome`。
- 入口：`run_copy_queue(&tasks, cancel, copy_one, on_progress)`：
  - `std::thread::scope` 派生 worker，`AtomicUsize::fetch_add` 抢任务下标（动态负载均衡）；
  - worker 只往 `mpsc` 发事件（开始 / 条目完成 / 失败 / 结束），**调用线程**是唯一消费者，负责节流并调用 `on_progress`；
  - 6 条单测：`worker_count_is_bounded_and_gives_a_slot_to_the_large_lane`、`cancellation_before_start_copies_nothing`、`copies_small_and_large_tasks_and_records_failures`、`cancellation_mid_run_stops_before_all_tasks`、`progress_is_throttled_and_final_event_reports_total` 等（`cargo test --lib concurrent_copy` 6 passed）。

### 3.2 改：`src-tauri/src/file_operations.rs`

- 顶部引入 `use crate::concurrent_copy::{run_copy_queue, CopyProgress, CopyTask};`。
- `copy_dir_recursive_with_progress` 改为两阶段：
  - 阶段 A `collect_copy_tasks(...)`（14 参，带 `#[allow(clippy::too_many_arguments)]`）收集所有文件的 `CopyTask`；
  - 阶段 B `run_copy_queue(&tasks, cancel.map(|flag| flag.as_ref()), copy_file_resilient, &mut on_progress)`。
- 结算：`*inner_failed += outcome.failed as u32`、`*last_inner_error = Some(error)`、`outcome.cancelled ⇒ Err("Operation cancelled")`。
- 该函数原有 **4 处调用点零改动**。

### 3.3 改：`src-tauri/src/lib.rs` 与 `CHANGELOG.md`

- `src-tauri/src/lib.rs`：新增 `mod concurrent_copy;`（`mod compare;` 与 `mod copy_move_job;` 之间）。
- `CHANGELOG.md`：5.1.2 段 `What changed` 末尾新增英文条目（`**Changed**` **Copying a folder uses a small pool of workers**）。

### 3.4 改动规模（盘上回读）

- `git diff --stat`（不含未跟踪新文件）：**3 files changed, 105 insertions(+), 44 deletions(-)**（`CHANGELOG.md` +2、`src-tauri/src/file_operations.rs` 146 变更行、`src-tauri/src/lib.rs` +1）。
- 新文件 `src-tauri/src/concurrent_copy.rs`：**19,935 B / 546 行**。

---

## 4. 门禁终值（全部盘上回读）

| 装置 | 终值 |
|---|---|
| `cargo test --lib concurrent_copy`（定向） | **6 passed / 0 failed**（1.98 s），日志 `.superpowers/sdd/b84-cargo-test-3.log` |
| `cargo test --lib`（全量，**不在** `npm run check` 内） | **2008 passed / 0 failed / 7 ignored**（21.54 s），日志 `.superpowers/sdd/b84-cargo-test-full.log` |
| 基线对照 | 批次 83 基线 **2002** ⇒ 本棒 +6 条新测试 |
| `npm run check` | **`CHECK_EXIT=0`**：vitest 轻量批次 **385 文件 / 4193 用例全过**（385.60 s）+ PowerShell 重批次 **3 文件 / 32 用例全过**（88.99 s）；ts / eslint / stylelint 无输出即通过；`verify-changelog` / `verify:readme` / `verify:changelog-language` / `verify:commit-subject-language` / `verify:sandbox` / `verify:tokens`（`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`）/ `verify:icons`（`ICON_AUDIT total=139 named=118 unnamed=21 known=21 new=0`）/ `verify:sliders`（`SLIDER_NAMES_OK sliders=10 named=10`）全部 EXIT=0；日志 `reports/b84-check.log`（20,130 B） |

---

## 5. 真机验收

### 5.1 产物（盘上回读）

| 产物 | 终值 |
|---|---|
| 新 exe | `src-tauri/target/release/fluxfile.exe` **90,254,848 B** @ 2026-12-19 10:04:10（`reports/build-guarded.log`：`Finished release profile [optimized] target(s) in 8m 49s`） |
| 首次打包失败与根因 | `makensis` 封装 `FluxFile_5.1.2_x64-setup.exe` 时报 `failed to bundle project: 另一个程序正在使用此文件，进程无法访问。 (os error 32)` —— 根因是**我方在 10:04:53 提前启动了 `fluxfile.exe` 做验收**，占用了正在被打包的同名 exe。**不是代码问题**。当时 `bundle/nsis/FluxFile_5.1.2_x64-setup.exe` 为 47,611,117 B 的**失败残留，不可信、不可当产物**。 |
| 重打安装包 | 杀进程 pid 207712 后重跑 `scripts/build-release.cmd`：**`BUILD_EXIT=0`**（`reports/b84-build-wrapper.log`）；`reports/build-guarded.log` 尾 `Finished 1 bundle at: ...\bundle\nsis\FluxFile_5.1.2_x64-setup.exe (45.42 MiB)` |
| 安装包终值（盘上回读） | `src-tauri/target/release/bundle/nsis/FluxFile_5.1.2_x64-setup.exe` **47,623,142 B** @ 2026-12-19 10:18:42；`release/FluxFile_5.1.2_x64-setup.exe` 仍是 12-16 旧包 47,516,226 B（`publish-bundle` 不覆盖已有不同内容的文件），新包写入 `release/local-builds/FluxFile_5.1.2_x64-setup.exe` **47,623,142 B** @ 2026-12-19 10:18:42 |
| 打包命令 | `scripts/build-release.cmd`（已入库、纯 ASCII）；`reports/b84-build-wrapper.log` 显示 `cargo 1.90.0` / `rustc 1.90.0` / `[build] preflight ok` |

### 5.2 验收路线与装置

- 夹具：`C:\Users\Duanyi\b84-fixture\src`（**64 文件 / 5 目录 / 27,771,049 B**；生成器 `.superpowers/sdd/b84-fixture.mjs`，清单 `.superpowers/sdd/b84-fixture-manifest.json`）；目标目录 `C:\Users\Duanyi\b84-fixture\dst`。
- 验收脚本 `.superpowers/sdd/b84-accept.ps1` 本棒扩展：
  - 模式 `Click` / `PmClick` / `PmClick2` / `RealClick`，参数 `-X -Y -X2 -Y2 -GapMs`；
  - C# 内 `DoPmClick`：`SetCursorPos` → `WindowFromPoint` → `ScreenToClient` → `PostMessage` `WM_MOUSEMOVE(0x0200)` / `WM_LBUTTONDOWN(0x0201)` / `WM_LBUTTONUP(0x0202)` 发到 `Chrome_RenderWidgetHostHWND`；
  - C# 内 `DoKeyCombo`：在 C# 端构造 `INPUT` 结构（`MapVirtualKey` 填 `wScan`）发 `SendInput`，支持 `ctrl/shift/alt` + `a/c/v/x/z/f/t/w/l/r/n/enter/esc/delete`；
  - C# 内 `DoRealClick`。
- 环境：`DESKTOP=Default`；`HWND=2691408`；`RECT=-12,-12 3864x2100`；`FOCUS_OK=True`。

### 5.3 实跑序列与判据（全部落 `_acceptance/b84/`，日志 `b84-accept.log`）

| 步 | 动作 | 观察 | 证据 |
|---|---|---|---|
| 1 | `Launch -Arg 'C:\Users\Duanyi\b84-fixture\src' -Shot b84-01-open.png` | 应用打开 `src`，可见 5 项：`empty-inside`、`mixed`、`small`、`large-a.bin`、`large-b.bin` | `_acceptance/b84/b84-01-open.png` |
| 2 | `PmClick -X 1045 -Y 344`（点首行） | `empty-inside` 选中；状态栏「已选择 1 个项目 · 0 B (1 个文件夹)」；底栏出现「显示项目 / 全选 / 取消全选 / 菜单」 | `b84-05-pmclick.png` |
| 3 | `PmClick -X 1045 -Y 344 -Combo 'ctrl+a'` | 底栏「已选择 5 个项目 · 26.5 MB (2 个文件, 3 个文件夹)」 | `b84-14-ckeys.png` |
| 4 | `Combo 'ctrl+c'` | 左下「准备复制 5 个项目」 | `b84-15-copy.png` |
| 5 | `Open -Arg 'C:\Users\Duanyi\b84-fixture\dst'` | 新标签页 `dst` 打开（空目录），底栏仍「准备复制 5 个项目」 | `b84-16-dst-open.png` |
| 6 | `Combo 'ctrl+v' -WaitMs 2500` | 粘贴完成；盘上统计 `DST files=64 dirs=5 bytes=27771049`（与源字节数完全一致） | `b84-17-paste.png` |
| 7 | `node .superpowers/sdd/b84-fixture.mjs verify` | `{"ok":true,"expectFiles":64,"actualFiles":64,"expectDirs":5,"actualDirs":5,"missing":[],"extra":[],"mismatch":[],"sizeMismatch":[],"dirsMissing":[]}`（**逐文件 SHA-256 全部一致**） | `b84-accept.log` |

**结论**：在 release 打包产物上，通过真实界面（选中 5 个顶级项 → Ctrl+C → 打开目标目录 → Ctrl+V）把混合大小目录树完整复制到 `dst`，64 个文件 SHA-256 逐一吻合、目录数与字节数一致。

### 5.4 用户数据恢复

- release 构建忽略 `SFM_E2E_DATA_DIR`，验收跑在真实用户数据目录 `%APPDATA%\com.fluxfile.app\user-data\` 上：验收期间应用新增了 `src` / `dst` 两个标签页（`user-workspaces.json` 从 7 组变为 8 组）并改写了若干用户数据文件。
- 恢复方式：应用启动时（10:04:55）自己写下了 `.backup` 快照（内容即验收前状态），**先杀进程**（pid 207712）→ 再把 5 份 `.backup` 覆盖回原文件 → 逐文件 SHA-256 核对 `match=True`：
  - `user-workspaces.json` 2,433 B、`user-settings.json` 8,716 B、`user-stats.json` 32,514 B、`user-remote-connections.json` 2,373 B、`user-extensions.json` 586,670 B；
  - 恢复后回读 `user-workspaces.json`：`currentTabGroupIndex=6`、`groups=7`（验收前口径）。
- 验收后（未恢复时）的用户数据留档：`_acceptance/b84/userdata-after/`。

---

## 6. 诚实边界与遗留

1. **顶层多 `source_paths` 循环、`copy_merge`、`move_merge` 仍串行**（只改了 `copy_dir_recursive_with_progress` 这一条链路）。
2. **取消语义未做真机取证**：只有 Rust 单测（`cancellation_before_start_copies_nothing`、`cancellation_mid_run_stops_before_all_tasks`）；且实现上大文件中途取消需等当前文件复制完，不是逐块中断。
3. **未做吞吐对比实测**：没有在真机上量「旧串行 vs 新并发」的耗时差，也没有量 Arke 提到的 8× 差距是否缩小；并发度、车道分配的正确性只由 6 条 Rust 单测与代码走查保证。
4. **目录遍历改为先收集后复制**：`read_dir` 失败会比旧行为更早中止（收集阶段就失败，不是复制到一半才失败）。
5. **本棒未发版**：只打包 + 直接跑 `target/release/fluxfile.exe` 验收；版本号未动（5.1.2 段就地追加 `CHANGELOG.md`，批次 82 / 83 / 84 的改动都在 5.1.2 段内）；未打 tag、未推 GitHub Release。
6. **上一棒遗留仍在**：15 个非中文语言包 16 个新 i18n 键仍为英文回填（属批次 83）；偶发 `merge_index_segments_collapses_segments_above_limit` 本轮全量 `cargo test --lib` 未复现。
7. **`docs/arke-comparison-2026-12-18.md` 第四节第 4 项及以后未开始**。

---

## 7. 下阶段建议

1. **差异分析第四节第 4 项「统一 `site_of` 路径抽象」**（P1-2，高风险：影响面广）——开工前先读 `docs/arke-comparison-2026-12-18.md` 第 4 节与 P1-2 原文，并评估「有测试兜底」的前置条件。
2. **并发复制推广到剩余串行链路**：`copy_merge` / `move_merge` / 顶层多 `source_paths` 循环（复用 `run_copy_queue`）。
3. **补真机取证**：① 大文件中途取消的界面行为与最终计数；② 对同一夹具做串行/并发两版耗时对比（说明是否接近 Arke 的加速效果）。
4. **SMB 压缩协商**：差异分析 P0-2 注明是服务端能力，需在真实 SMB 共享上实测后再决定是否写进文档承诺。
5. **发版 5.1.2 待用户拍板**：批次 82 / 83 / 84 都堆在 5.1.2 段，至本轮仍未发版。
6. **上棒遗留**：15 个非中文语言包英文回填键统一处理；flaky `merge_index_segments_collapses_segments_above_limit` 若再现两次以上单开一批。

---

## 8. 证据路径清单（全部在本仓）

| 类型 | 路径 |
|---|---|
| 本棒交接文档 | `docs/handoff-2026-12-19-fluxfile-b84-concurrent-copy.md` |
| 未完成事项台账 | `docs/open-items-2026-11-24.md` |
| 差异分析（本棒依据） | `docs/arke-comparison-2026-12-18.md` |
| 上一棒交接 | `docs/handoff-2026-12-19-fluxfile-b83-everything-search-syntax.md` |
| 新增 Rust 源 | `src-tauri/src/concurrent_copy.rs`（546 行 / 19,935 B） |
| 改动的 Rust 源 | `src-tauri/src/file_operations.rs`、`src-tauri/src/lib.rs` |
| 变更记录 | `CHANGELOG.md`（5.1.2 段 + 英文 `**Changed**` 条目） |
| 门禁日志 | `reports/b84-check.log`（`CHECK_EXIT=0`）、`.superpowers/sdd/b84-cargo-test-3.log`（定向 6 passed）、`.superpowers/sdd/b84-cargo-test-full.log`（2008 passed / 0 failed / 7 ignored） |
| 打包日志 | `reports/build-guarded.log`（含首次失败 `os error 32` 尾）、`reports/b84-build-wrapper.log`（重跑） |
| 夹具 | `C:\Users\Duanyi\b84-fixture\src`（64 文件 / 5 目录 / 27,771,049 B）、`C:\Users\Duanyi\b84-fixture\dst`；生成器 `.superpowers/sdd/b84-fixture.mjs`、清单 `.superpowers/sdd/b84-fixture-manifest.json` |
| 验收脚本 | `.superpowers/sdd/b84-accept.ps1`（纯 ASCII，gitignored） |
| 真机截图与日志 | `_acceptance/b84/`（`b84-01-open.png`、`b84-05-pmclick.png`、`b84-14-ckeys.png`、`b84-15-copy.png`、`b84-16-dst-open.png`、`b84-17-paste.png`、裁剪 `b84-crop-*.png`、`b84-accept.log`、`userdata-after/`） |

---

## 9. 本棒提交与推送状态

- 代码笔：`43d7913d`（`43d7913dccf103d1bcab63848cbdcf185485186a`），标题 `feat: copy small files through a bounded worker pool`，**4 files / +651 / −44**（`CHANGELOG.md` +2、`src-tauri/src/concurrent_copy.rs` +546 新文件、`src-tauri/src/file_operations.rs` +102 / −44、`src-tauri/src/lib.rs` +1）。
- 文档笔：`52f791c6`（`52f791c64f5946d24d910f489f15ba7a373284cb`），标题 `docs: record the batch 84 concurrent copy handoff and ledger entry`，**2 files / +191 / −1**（`docs/handoff-2026-12-19-fluxfile-b84-concurrent-copy.md` 新增 184 行、`docs/open-items-2026-11-24.md` +7 / −1）。
- 推送：`git push origin main` **`PUSH_EXIT=0`**（`809ba66c..52f791c6`）；远端 `refs/heads/main` 回读 `52f791c64f5946d24d910f489f15ba7a373284cb`，与本地 HEAD 逐字相同。之后有一次补记提交回填本行与台账的文档笔哈希 / 推送终值（不改动代码）。

---

## 10. 本棒新增工具坑（均由真机验收实测坐实）

1. **PowerShell 里给嵌套结构体字段赋值只改副本**：`$down.ki.wVk = ...`、`$down.ki.wScan = ...`、`$down.mi.dwFlags = ...` 都不会回写到原结构体；`[ref]$p` 传结构体给 `ScreenToClient` 的 P/Invoke 也不生效。结果 `SendInput` 发出的是全 0 事件、键盘与鼠标注入全部静默无效。**必须把 `SendInput` 与坐标换算放进 C# 静态方法里做**（`DoKeyCombo` / `DoRealClick` / `DoPmClick`）。
2. **底栏按钮坐标不能靠肉眼估算**：必须从截图按暗色像素（`GetPixel` 阈值 `R,G,B < 170`）扫描墨迹边界定位。基于 `b84-09-rowclick.png` 的 PNG 坐标（屏幕 = PNG − 12）：`全选` x=3075..3116 y=1960..1979；`取消全选` x=3186..3273 y=1960..1980；`菜单` x=3314..3386 y=1960..1980。实测肉眼估算的 `(3186,1964)` 点到了「取消全选」、`(3127,1955)` 点到了「显示项目」、`(3083,1958)` / `(3087,1971)` 未命中按钮，均把选区清空，表现为「点全选反而没了选区」的假象。
3. **`PmClick2` 连点两次要小心第二下**：`WindowFromPoint` + `PostMessage` 点击列表行有效（能选中），但第二次若落到网格空白或相邻按钮会触发 `clearSelection`，看起来像「功能失效」。键盘 `Ctrl+A` / `Ctrl+C` / `Ctrl+V` 走 C# `SendInput` 是可靠的，验收主路径可只用键盘。
4. **`makensis` 打包期间不得启动被它封装的 exe**：`bundle/nsis/FluxFile_5.1.2_x64-setup.exe` 正被写入时启动 `fluxfile.exe`（同一 target 目录）或占用同一文件，会导致打包报 `os error 32` 并留下**不完整残留包**（本轮 47,611,117 B，**不可信**）。判断打包完成前不要启动 `fluxfile.exe`；重跑前先 `Get-Process fluxfile` 确认为空。
5. **用户数据恢复可借助应用自写的 `.backup` 快照**：`%APPDATA%\com.fluxfile.app\user-data\*.backup` 为应用启动时刻的快照（本轮 mtime 10:04:55，即验收前状态）。恢复顺序仍是**先杀进程 → 再覆盖 → 再核对 SHA-256**；恢复后回读 `user-workspaces.json` 的 `currentTabGroupIndex` / 组数确认回到验收前口径，并把验收后的文件留档到 `_acceptance/b84/userdata-after/`。
6. **`-Mode Shot`（不是 `ShotOnly`）会执行 `ShowWindow(SW_MAXIMIZE)` + `SetForegroundWindow`**：只是截屏时注意它会改变窗口状态。
7. **本机坐标口径**：3840×2160 @ 175%（DPI-aware 物理像素）；窗口 rect `(-12,-12,3864,2100)`；`Chrome_RenderWidgetHostHWND` 的 client 原点就是屏幕 (0,0)；`Save-AfmShot` 类整窗截图 PNG 坐标 = 屏幕坐标 + 12。
