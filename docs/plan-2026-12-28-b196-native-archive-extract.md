# b196 · 归档页写操作闭环（目标目录选择 + 选区/整包解压）

> 批次：196
> 日期：2026-12-28
> 上游：批次 195（原生壳归档页只读文本预览）
> 状态：计划已定，待实现 → 门禁 → 打包 → 真机验收 → 收口

---

## 1. 背景

批次 195 把原生壳归档页推进到「单击选中 / 双击打开 / 只读文本预览」，归档页仍然**只能看**。
后端 `archive::extract_selection::extract_archive_selection_to_directory()` 早已就位
（目录选区递归展开、`safe_relative_path` 路径安全校验），但原生壳没有入口，也没有目标目录的挑法。

按 b195 交接 §8 第 1 项，本批做 P2「归档预览 / 写操作」的**写操作闭环**：
先补目标目录选择器，再把「整包解压 / 选区解压 / 解压到同名文件夹」三条路径接上。

## 2. 目标

1. 归档页能选目标目录并把归档内容写到本机磁盘。
2. 三条路径都通：**整包解压**（无选区时）、**选区解压**（有选区时）、**解压到同名文件夹**。
3. 写操作必须带**确认**（目标目录不存在 ⇒ 报错且不写；目标已有同名文件 ⇒ 先确认再覆盖）与**失败回报**（toast）。
4. release 打包产物上真机验通，靶子全部是自造夹具。

## 3. 范围

### 3.1 本批做

- 目标目录选择：复用原生壳**已有的共享路径对话框**（`modal-dialog.slint`），新增用途
  `DialogPurpose::ExtractTarget`（标题「解压到」、确认键「解压」、预填归档所在目录）。
- 归档页顶栏两个按钮：「解压到…」与「解压到同名文件夹」。
- 页内**覆盖确认条**（目标目录已有同名文件时出现，「覆盖」/「取消」）。
- 解压执行放后台线程，结果用 toast 回报（成功条数 / 失败原因）。
- 后端新增「解压计划」：写哪些文件、哪些会覆盖同名文件。

### 3.2 本批不做（留给 b197）

- 真正的**系统文件夹选择器**浮层：Rust 侧已有 `native_ui::file_picker::pick_folder`
  （批次 157 为本地复制/粘贴做的），本批只走应用内路径对话框；把系统选择器接到归档页留到下一批。
- 拖拽目标目录、覆盖策略（跳过/全部覆盖）、解压进度条、取消。
- 压缩（写入新归档），归档内二进制预览。

### 3.3 为什么目标目录用路径对话框而不是系统选择器

原生壳已有三种窗口层对话框的既有模式（`modal-dialog.slint` 就是「打开路径 / 默认目录」的载体），
路径输入框在本项目已真机验过多轮（批次 146 / 148 / 149 / 151）。系统文件夹选择器是另一个
COM 模态窗口，接进隔离桌面沙箱的验收成本高，放到 b197 单独做一轮更稳。

## 4. 交互设计

| 操作 | 结果 |
| --- | --- |
| 归档页顶栏「解压到…」 | 打开共享路径对话框，预填归档所在目录；输入目标目录后回车 |
| 目标目录不存在 | error toast「解压失败 / 目标目录不存在」，**对话框不关**（可改正路径） |
| 目标目录已有同名文件 | 归档页底部出现确认条「目标目录已有 N 个同名文件，覆盖它们？」→「覆盖」/「取消」 |
| 「取消」 | 确认条消失，不写任何文件 |
| 「覆盖」 | 后台线程执行解压，覆盖同名文件 |
| 归档页顶栏「解压到同名文件夹」 | 目标目录＝<归档所在目录>/<归档名去扩展名>，不走对话框，直接走计划与确认 |
| 无选区时「解压到…」 | **整包解压**（归档内全部文件，保留内层结构） |
| 有选区时「解压到…」 | **选区解压**（选中文件或目录；目录递归展开） |

## 5. 后端设计

### 5.1 `src-tauri/src/archive/extract_selection.rs`（新增）

```rust
pub struct ExtractionPlan {
    pub files: Vec<String>,       // 会被写出的归档内路径
    pub collisions: Vec<String>,  // 目标目录里已经存在的同名文件
}

pub fn archive_file_inner_paths(archive_path: &str) -> Result<Vec<String>, String>;   // 整包清单
pub fn plan_archive_extraction(
    archive_path: &str,
    inner_paths: &[String],
    destination_dir: &Path,
) -> Result<ExtractionPlan, String>;
```

- `archive_file_inner_paths` 走 `collect_archive_descendants`（格式无关，zip / tar / 7z / rar 通用）。
- `plan_archive_extraction` 复用 `collect_selection_files` + `safe_relative_path`，
  只多一步「目标文件是否已存在」的判断。**不写盘**。

### 5.2 `src-tauri/src/native_ui.rs`

- `DialogPurpose` 增加 `ExtractTarget`。
- `NavState` 增加 `archive_selected: Option<String>`（选区，归档内路径）与
  `pending_extract: Option<PendingExtract>`。
- 新回调：
  - `on_archive_entry_select(int)`：单击某行时记下选区（归档内路径）。
  - `on_archive_extract_to_dialog()`：记下待解压的选区，打开共享路径对话框。
  - `on_archive_extract_same_folder()`：目标＝<归档目录>/<归档名>，直接进计划。
  - `on_archive_extract_confirm_accept()` / `on_archive_extract_confirm_cancel()`：覆盖确认。
- 新函数：
  - `open_archive_extract_target_dialog`：填对话框标题 / 提示 / 确认键 / 预填路径。
  - `confirm_archive_extract_target`：校验目标目录（不存在 ⇒ 报错且**不关对话框**）→ 计划。
  - `plan_archive_extract`：算碰撞；有碰撞 ⇒ 显示确认条；无碰撞 ⇒ 直接执行。
  - `run_archive_extract`：后台线程执行 `extract_archive_selection_to_directory`，
    结果经 `slint::invoke_from_event_loop` 写 toast。

## 6. 前端（Slint）设计

### 6.1 `src-tauri/ui/components/archive-page.slint`

- 顶栏右侧加两个 `PageButton`：「解压到…」「解压到同名文件夹」（右对齐，「只读」徽标左边）。
- 行 `TouchArea` 的 `clicked` 追加 `root.entry-select(i)`（单击即把选区告诉 Rust）。
- 底部覆盖确认条：`if root.extract-confirm-visible : Rectangle { ... }`，两个 `PageButton`
  「覆盖」「取消」。
- **不新增 `TouchArea` 声明**（按钮全部复用本页已有的 `PageButton` 组件）⇒
  本文件声明数仍为 **2**、全仓仍 **112** ⇒ §6.12.7 inventory 本批无改动。

### 6.2 `src-tauri/ui/app-shell.slint`

- 新属性：`archive-extract-confirm-visible` / `archive-extract-confirm-text`。
- 新回调：`archive-entry-select(int)` / `archive-extract-to-dialog()` /
  `archive-extract-same-folder()` / `archive-extract-confirm-accept()` / `archive-extract-confirm-cancel()`。

### 6.3 规格 §6.12.7 inventory

本批不新增 `TouchArea` 声明 ⇒ inventory 区块无需改动（收口时复核一次即可）。

## 7. 验收方案

### 7.1 夹具（自造，不建在 `%TEMP%` 下）

```
_acceptance/b196-archive/fixture/sample.7z    （复用 b194/b195 同树样本，264 B）
_acceptance/b196-archive/fixture/out/          （目标目录，验收前先建好）
```

包内结构：`payload/data/notes.txt`（26 B）、`payload/docs/readme.txt`（27 B）。

### 7.2 动作串（四轮，每轮一个独立沙箱实例）

| 轮次 | 动作 | 判据 |
| --- | --- | --- |
| r1 整包 | 进归档页 → 「解压到…」 → 直接回车（预填＝夹具目录） | `fixture/payload/data/notes.txt` 落盘且内容一致 |
| r2 选区 | 进归档页 → 单击 `payload` 行 → 「解压到…」 → 键入 `…\fixture\out` → 回车 | `fixture/out/payload/data/notes.txt` 落盘 |
| r3 同名文件夹 | 进归档页 → 「解压到同名文件夹」 | `fixture/sample/payload/data/notes.txt` 落盘 |
| r4 覆盖确认 | 再跑一次 r1（目标已有同名） | 页内出现覆盖确认条；点「取消」后文件内容不变 |

坐标口径：客户端坐标含左侧 48px rail；归档页行 0 命中点 y ≈ 118；
顶栏按钮右对齐，实际坐标在跑动时按测量宽度换算。

### 7.3 门禁

- `npm run check` ⇒ 退出码 0（含 `verify-scrim-coverage` / `verify-slint-ui`）。
- `cargo test --lib archive` ⇒ 新增单测全绿。
- `scripts\build-release.cmd cargo-build-release` ⇒ 退出码 0，日志重定向到文件，
  **不挂 stdout 管道**，同一 task_id 用 `task_output` 跟到终态。

## 8. 收口清单

1. `docs/plan-2026-12-28-b196-native-archive-extract.md`（本文件）。
2. `docs/handoff-2026-12-28-fluxfile-b196-native-archive-extract.md`。
3. 规格 `docs/ui-parity-spec-slint-rewrite.md` §6.12.4（归档浏览页行）、§6.12.5（批次 196 证据段）、
   §6.12.6（归档页行状态）、§6.12.7（inventory 复核，预期无改动）。
4. 台账 `docs/open-items-2026-11-24.md` 末尾三行。
5. 任何 commit / push / 升版 / 打 tag / 发版**须先获用户授权**，本批不执行。

## 9. 风险与已知坑

| 风险 | 处置 |
| --- | --- |
| 目标目录选错 ⇒ 文件写到意外位置 | 目标必须已存在；同名文件必须二次确认；「解压到…」预填归档所在目录 |
| 大归档阻塞界面 | 解压放后台线程 |
| 选区路径穿越 | 复用 `safe_relative_path`（拒绝 `..`、绝对路径、盘符） |
| 探针在隔离桌面里打不出路径标点 | 用 `utext`（KEYEVENTF_UNICODE）逐字符键入，不用 `type` |
| 共享路径对话框被别的用途复用 | `DialogPurpose` 新增枚举值，行为按用途分支 |
