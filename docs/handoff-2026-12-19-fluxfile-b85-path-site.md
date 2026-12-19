# 交接文档：统一 `site_of` 路径抽象（批次 85 · 12 月产品序列）

> 上一棒：`docs/handoff-2026-12-19-fluxfile-b84-concurrent-copy.md`（批次 84 · 多文件并发复制队列）
> 差异分析（本棒依据）：`docs/arke-comparison-2026-12-18.md` 第四节「建议的落地顺序」**第 4 项**（P1-2 统一 `site_of` 路径抽象）
> 批次号说明：台账 `docs/open-items-2026-11-24.md` 里 11 月 relay 链也有「批次 85」条目，与本序列**不是同一批次**。本棒属 12 月产品序列，接在批次 84 之后。
> 收口时间：2026-12-19 上午

---

## 1. 本轮事

按 `docs/arke-comparison-2026-12-18.md` 第四节「建议的落地顺序」第 4 项（P1-2，标注高风险：影响面广），落地**第一增量**：

- 新增纯函数模块 `src-tauri/src/path_site.rs`，把「一条路径属于本地磁盘 / 远程空间 / 虚拟位置」的判定收口为 `site_of(path) -> PathSite`；
- 把 `src-tauri/src/file_lock.rs` 的 `is_force_delete_candidate` 从裸 `starts_with("sfm://")` 改走 `site_of`，补齐其注释早已声明的「虚拟位置不进强制删除通道」——旧实现漏挡 `//wsl.localhost`、`//wsl$`；
- 用单测（`path_site` 7 条 + `file_lock` 1 条）为后续继续收编散落判定提供测试兜底。

本棒不改前端、不改 IPC 契约、不改版本号、不改 `CHANGELOG.md`（无用户可见变化）。

---

## 2. 依据与边界（刻意没做）

差异分析 P1-2 原文要点：把散落各处的路径站点判断统一成 `site_of` 抽象（借鉴 Arke 的 `site_of` / `off_disk` 设计）；它被标注为**高风险、影响面广**，需在「有测试兜底」时推进。

本棒边界：

1. **不做 `Fs` trait 大重写**：只落纯函数抽象 + 收编一处有明确注释依据的调用点，不触碰读写、列举、删除主链路。
2. **不复制 Arke（AGPL-3.0）代码**：只借鉴「按站点分类、判断是否离盘」的行为与设计，clean-room 重实现（FluxFile 许可为 GPL-3.0-or-later，与 AGPL 不兼容；本模块头注释已注明来源）。
3. **暂定三态** `Local` / `Remote` / `Virtual`：FluxFile 目前不存在归档内路径协议（`archive://` 只出现在对比文档），待第四节第 5 项「归档作为可浏览文件夹」落地时再加 `Archive`。
4. **空串约定返回 `Local`**：调用方若需要区分「空路径」须先自行判空（`file_lock.rs` 已先判空）。
5. **不扩虚拟位置名单**：与前端 `src/utils/virtual-path-constants.ts` 对齐——`sfm://locations`、`//wsl.localhost`、`//wsl$`。
6. **不收编语义不等价的 `contains("://")`**：`clipboard_source.rs:123`、`system_icons.rs:134` 表达的是「任意 URL scheme（含 `https://` 等）」，与三态站点分类不是一回事；`dir_reader/read.rs:483` 是 unix 符号链接目标判断；`global_search/query.rs:1849` 继续走 `remote::is_remote_path`（行为等价，本轮不强制改）。
7. **不打包、不真机验收**：纯函数抽象 + 后端路径判定收口，无界面/IPC 变化，无真机判据；由单测与门禁兜底。

---

## 3. 实现

### 3.1 新增：`src-tauri/src/path_site.rs`（125 行 / 4,543 B）

- `pub enum PathSite { Local, Remote, Virtual }`。
- `pub fn site_of(path: &str) -> PathSite`：
  - `trim()` 后空串 ⇒ `Local`；
  - `crate::remote::is_remote_path(trimmed)`（`sfm://remote` 或 `sfm://remote/...`）⇒ `Remote`；
  - 归一化（反斜杠转正斜杠、剥尾部斜杠、转小写）后按边界匹配 `VIRTUAL_PREFIXES = ["sfm://locations", "//wsl.localhost", "//wsl$"]` ⇒ `Virtual`（`//wsl$backup` 这类不误判）；
  - 其余 ⇒ `Local`。
- 7 条单测：本地盘符、普通 UNC、远程前缀（含根/子路径/前后空白）、`sfm://locations`（含子路径/大写/尾斜杠）、WSL 虚拟位置（正反斜杠、大写、两种根）、边界不误判、空串约定。

### 3.2 改：`src-tauri/src/file_lock.rs`

- `is_force_delete_candidate` 内 `if trimmed.starts_with("sfm://") { return false; }` 改为 `if crate::path_site::site_of(trimmed) != crate::path_site::PathSite::Local { return false; }`；
- 注释更新为明确列出三类虚拟位置；
- 新增单测 `force_delete_candidate_rejects_virtual_locations`（`sfm://locations`、`sfm://locations/downloads`、`\\\\wsl.localhost\\Ubuntu\\home`、`//wsl$/Ubuntu` 全部 `false`）；
- 盘符 / 普通 UNC 仍为 `true`（既有单测保持通过）。

### 3.3 改：`src-tauri/src/lib.rs`

- 新增 `mod path_site;`（`mod open_with;` 与 `mod process_runner;` 之间）。

### 3.4 改动规模（盘上回读）

- `git diff --stat`（不含未跟踪新文件）：**2 files changed, 14 insertions(+), 3 deletions(-)**（`src-tauri/src/file_lock.rs` +13 / −3、`src-tauri/src/lib.rs` +1）。
- 新文件 `src-tauri/src/path_site.rs`：**4,543 B / 125 行**。

---

## 4. 门禁终值（全部盘上回读）

| 装置 | 终值 |
|---|---|
| `cargo test --lib path_site`（定向） | **7 passed / 0 failed**（2016 filtered out，0.00 s）；输出在会话终端（未落独立日志） |
| `cargo test --lib`（全量，**不在** `npm run check` 内） | **2016 passed / 0 failed / 7 ignored**（28.18 s）；日志 `reports/b85-cargo-test.log`（187,196 B） |
| 基线对照 | 批次 84 基线 **2008** ⇒ 本棒 +8 条新测试（`path_site` 7 + `file_lock` 1） |
| `npm run check` | **`CHECK_EXIT=0`**：vitest 主批次 **385 文件 / 4194 用例全过**（266.24 s）+ PowerShell 重批次 **3 文件 / 32 用例全过**（85.15 s）；ts / eslint / stylelint 无输出即通过；`verify-changelog` / `verify:readme` / `verify:changelog-language` / `verify:commit-subject-language` / `verify:sandbox`（`[sandbox-gate] OK`）/ `verify:tokens`（`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`）/ `verify:icons`（`ICON_AUDIT total=139 named=118 unnamed=21 known=21 new=0`）/ `verify:sliders`（`SLIDER_NAMES_OK sliders=10 named=10`）全部 EXIT=0；日志 `reports/b85-check.log`（20,481 B） |

---

## 5. 真机验收

**不适用**：本棒只做纯函数抽象与后端路径判定收口，没有界面、IPC 或安装器改动；无真机判据。未打包、未发版。

---

## 6. 诚实边界与遗留

1. **只完成 P1-2 第一增量**：未引入 `Fs` trait 抽象；散落判定未全量收编——`clipboard_source.rs:123` / `system_icons.rs:134` 的 `contains("://")`、`dir_reader/read.rs:483` 的符号链接目标判断、`global_search/query.rs:1849` 的 `remote::is_remote_path`、以及 `remote::is_remote_path` 自身仍是独立判定。
2. **行为变化只有一处**：`file_lock::is_force_delete_candidate` 现在拒绝 `//wsl.localhost` 与 `//wsl$` 路径（旧实现只挡 `sfm://`）；这是补齐注释早已声明的语义，没有真机取证，仅有单测。
3. **`PathSite` 只有三态**：归档路径态待第四节第 5 项。
4. **未改 `CHANGELOG.md`、未改版本号、未发版**；5.1.2 段仍堆着批次 82 / 83 / 84 的改动待发版拍板。
5. **上一棒遗留仍在**：15 个非中文语言包英文回填（批次 83）；偶发 `merge_index_segments_collapses_segments_above_limit`（本轮全量 `cargo test --lib` 未复现）；并发复制未推广到 `copy_merge` / `move_merge` / 顶层多 `source_paths`；真机吞吐对比与大文件取消取证未做。

---

## 7. 下阶段建议

1. **并发复制推广到剩余串行链路**（批次 84 §7 第 2 项）：`copy_merge` / `move_merge` / 顶层多 `source_paths` 循环（复用 `run_copy_queue`）。
2. **补真机取证**（批次 84 §7 第 3 项）：① 大文件中途取消的界面行为与最终计数；② 串行/并发两版耗时对比。
3. **P1-2 第二阶段（可选）**：把 `remote::is_remote_path` 收为 `path_site::site_of` 的派生判定；逐个评估剩余散落判定是否需要按站点语义收编（`contains("://")` 需先厘清是否要把任意 URL 也归为非本地站点，扩名单须同步前端常量）。
4. **SMB 压缩协商**：需真实 SMB 共享实测后再决定是否写进承诺。
5. **发版 5.1.2 待用户拍板**：批次 82 / 83 / 84 都堆在 5.1.2 段，仍未发版。
6. **差异分析第四节第 5 项「归档作为可浏览文件夹」**：落地时给 `PathSite` 加 `Archive` 态。
7. **上棒遗留**：15 个非中文语言包英文回填键统一处理；flaky `merge_index_segments_collapses_segments_above_limit` 若再现两次以上单开一批。

---

## 8. 证据路径清单（全部在本仓）

| 类型 | 路径 |
|---|---|
| 本棒交接文档 | `docs/handoff-2026-12-19-fluxfile-b85-path-site.md` |
| 未完成事项台账 | `docs/open-items-2026-11-24.md` |
| 差异分析（本棒依据） | `docs/arke-comparison-2026-12-18.md` |
| 上一棒交接 | `docs/handoff-2026-12-19-fluxfile-b84-concurrent-copy.md` |
| 新增 Rust 源 | `src-tauri/src/path_site.rs`（125 行 / 4,543 B） |
| 改动的 Rust 源 | `src-tauri/src/file_lock.rs`、`src-tauri/src/lib.rs` |
| 门禁日志 | `reports/b85-check.log`、`reports/b85-cargo-test.log` |

---

## 9. 本棒提交与推送状态

- 代码笔：`a39be1ee`（`a39be1ee7d831b45bbd1f87aa34b09d5f31f75a6`），标题 `refactor: unify path site detection behind path_site::site_of`，**3 files / +139 / −3**（`src-tauri/src/path_site.rs` +125 新文件、`src-tauri/src/file_lock.rs` +13 / −3、`src-tauri/src/lib.rs` +1）。
- 文档笔：`b1c7f7eb`（`b1c7f7eb6c11a65847e000955ad3937f2af6489a`），标题 `docs: record the batch 85 path site handoff and ledger entry`，**2 files / +140 / −1**（`docs/handoff-2026-12-19-fluxfile-b85-path-site.md` 新增 133 行、`docs/open-items-2026-11-24.md` +7 / −1）。
- 推送：`git push origin main` **`PUSH_EXIT=0`**（`2fb221bc..b1c7f7eb`）；远端 `refs/heads/main` 回读 `b1c7f7eb6c11a65847e000955ad3937f2af6489a`，与本地 HEAD 逐字相同。之后有一次补记提交回填本行与台账的推送终值（不改动代码）。

---

## 10. 本棒新增工具坑

1. **`bash` 工具里带 `Set-Location` 再写相对输出路径会被本地硬安全策略拦截**（`Local hard safety policy blocked bash: write/delete targets cannot be verified safely after a command working directory change`）：把目录切换与重定向输出拆开也会被拦。改成**不切目录**、用绝对路径的 `cargo test --lib --manifest-path F:\soft\00selfmade\FluxFile\src-tauri\Cargo.toml > F:\soft\00selfmade\FluxFile\reports\... 2>&1` 与 `npm run check > F:\soft\00selfmade\FluxFile\reports\... 2>&1` 即可正常后台运行。
2. **`reports/` 被 gitignore，`glob` 默认搜不到该目录下的日志文件**；核对日志存在与体积请直接用绝对路径 `Get-Item` / `read`。
3. **Rust 私有模块里的 `pub fn` 若仅测试使用会触发 `dead_code` 警告**：本棒只暴露实际被 `file_lock.rs` 用到的 `site_of` 与 `PathSite`，未加仅测试使用的辅助函数。
