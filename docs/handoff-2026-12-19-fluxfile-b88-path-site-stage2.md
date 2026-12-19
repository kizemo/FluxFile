# 交接文档：路径站点判定收口（P1-2 第二阶段）（批次 88 · 12 月产品序列）

> 上一棒：`docs/handoff-2026-12-19-fluxfile-b87-top-level-parallel.md`（批次 87 · 顶层多条目复制 / 移动分波并发）
> 依据：批次 87 §7 下阶段建议第 4 项 / 差异分析第四节第 4 项（P1-2 路径站点抽象）
> 收口时间：2026-12-19 晚间

---

## 1. 本轮事

批次 85 已建 `src-tauri/src/path_site.rs`（`PathSite { Local, Remote, Virtual }` + `site_of(path)`）并把 `file_lock.rs` 的 `is_force_delete_candidate` 切到 `site_of`。本棒（P1-2 第二阶段）把站点判定的**唯一权威**坐实到 `path_site::site_of`：

- `path_site.rs` 内部新增私有 `has_remote_scheme`（`REMOTE_SCHEME` 整段或后紧跟 `/`，与旧 `is_remote_path` 逐字等价），`site_of` 不再反向调用 `remote::is_remote_path`；
- `remote::path::is_remote_path` 改为 `site_of(path) == PathSite::Remote` 的派生薄判定，既有调用点（`global_search/query.rs:1849`、`remote/path.rs:134`）自动走统一站点判定；
- 全仓评估剩余散落路径判定，逐条给出保留理由（见 §2）。

本棒不改前端、不改 IPC 契约、不改版本号、不改 `CHANGELOG.md`。

---

## 2. 依据与边界（刻意没做 + 剩余散落判定评估）

1. **只改两个文件**：`src-tauri/src/path_site.rs`、`src-tauri/src/remote/path.rs`（含新增 3 条单测）。
2. **`is_remote_path` 语义变化只有一条**：与 `site_of` 一致地**先剥首尾空白** —— `"  sfm://remote/conn-a/  "` 现在判为远程（旧实现是 `false`）。大小写敏感、`sfm://remote/` 斜杠边界、`sfm://remotex` 不匹配、`sfm://locations` 是虚拟位置均保持不变。依据：批次 85 `file_lock.rs` 切 `site_of` 时同样采用「接受归一化」的口径。
3. **未改 `SFM://REMOTE` 大小写行为**：`site_of("SFM://REMOTE/conn-a")` 仍是 `Local`（远程前缀大小写敏感，与 `REMOTE_SCHEME` 契约一致）；而 `SFM://LOCATIONS/...` 归 `Virtual`（虚拟前缀本身大小写不敏感）。这处既有不对称本棒不扩权（不让远程前缀猜测大小写），在 `path_site.rs` 测试 `remote_scheme_needs_a_slash_boundary` 中显式锁住。
4. **剩余散落判定逐条评估（本棒不动的理由）**：
   - `clipboard_source.rs:123`、`system_icons.rs:134` 的 `trimmed.contains("://")`：语义是「任何带协议头的 URL 都不当本地文件路径查进程图标」，不是 FluxFile 的站点分类（含 `http://`/`https://`）；同处还有 `::{` / `shell:` 单独判定，保留。
   - `dir_reader/read.rs:483`（unix `.desktop` 链接）：通用 URL scheme 目标 → `Unsupported`，与站点无关，保留。
   - `utils.rs:457` `is_unc_recycle_path`：回收站/UNC 规则（含 `//?/unc`、`//./unc` 扩展前缀），答的是「能不能进回收站」而非「落在哪个站点」，保留。
   - `dir_reader/path_volume.rs:129` `path_is_on_network_volume`：真实卷类型查询（`GetDriveTypeW`）+ UNC 前缀，答的是「网络卷」而非站点，保留。
   - `lib.rs:125` 与 `dir_reader/shell_namespace.rs:24` 的 `is_shell_namespace_path`（`::{` / `shell:`）：Windows shell namespace 是**另一族不透明路径**，不在 `PathSite` 三态内；两份实现重复，若将来给 `PathSite` 加 `ShellNamespace` 态再统一（列入 §7）。
   - `remote/path.rs` 的 `parse_remote_path` / `is_remote_connection_root_path` / `build_remote_path`：远程路径解析与形状契约，不是站点分类，保持原样。
   - 前端 TS 镜像（`src/utils/remote-paths.ts`、`src/utils/virtual-path-constants.ts`）：跨语言契约，本棒不动。
5. **不打包、不真机验收**：纯后端路径谓词统一 + 单测兜底，无界面 / IPC / 安装器改动，无真机判据（沿用批次 85 / 86 / 87 口径）；未打包、未发版。
6. **未动 `file_lock.rs`**：批次 85 已改走 `site_of`，本棒只让它变成唯一权威后受益。

---

## 3. 实现

### 3.1 `src-tauri/src/path_site.rs`（+52 / −2）

- 顶部模块文档补「批次 88：本站点判定是唯一权威，`has_remote_scheme` 私有，`remote::is_remote_path` 派生」。
- `use crate::remote::is_remote_path` → `use crate::remote::REMOTE_SCHEME`。
- 新增私有 `has_remote_scheme(path: &str) -> bool`：`path == REMOTE_SCHEME || path.strip_prefix(REMOTE_SCHEME).is_some_and(|rest| rest.starts_with('/'))`。
- `site_of` 的远程分支改用 `has_remote_scheme(trimmed)`。
- 新增 2 条单测：
  - `remote_scheme_needs_a_slash_boundary`：`sfm://remote/` 是 Remote、`sfm://remotex/...` / `sfm://remote-backup` 是 Local、`SFM://REMOTE/conn-a` 是 Local。
  - `derived_is_remote_path_agrees_with_site_of`：13 个样例上 `crate::remote::is_remote_path(p)` 与 `site_of(p) == PathSite::Remote` 逐一相等（含首尾空白、locations、wsl、UNC、空串、`sfm://remotex`）。

### 3.2 `src-tauri/src/remote/path.rs`（+14 / −1）

- `is_remote_path` 改为 `crate::path_site::site_of(path) == crate::path_site::PathSite::Remote`；文档注明派生口径、首尾空白剥离、边界与大小写规则不变。
- 新增 1 条单测 `remote_detection_follows_site_of_boundary_and_trims_whitespace`：`sfm://remote/` 与 `"  sfm://remote/conn-a/  "` 为真；`sfm://remotex/conn-a`、`SFM://REMOTE/conn-a` 为假。

### 3.3 改动规模（盘上回读）

- `git diff --stat`：**2 files changed, 66 insertions(+), 3 deletions(-)** —— `src-tauri/src/path_site.rs`（+52 / −2）、`src-tauri/src/remote/path.rs`（+14 / −1）。
- 盘上终态：`src-tauri/src/path_site.rs` **6,384 B / 176 行**；`src-tauri/src/remote/path.rs` **20,459 B / 521 行**。
- 未跟踪/新增源文件：无。

---

## 4. 门禁终值（全部盘上回读）

| 装置 | 终值 |
|---|---|
| `cargo test --lib path_site`（定向） | **9 passed / 0 failed**（2031 filtered out，0.00 s）；日志 `reports/b88-directed-path-site.log` |
| `cargo test --lib remote::path::tests`（定向） | **18 passed / 0 failed**（2022 filtered out，0.00 s）；日志 `reports/b88-directed-remote-path.log` |
| `cargo test --lib`（全量，**不在** `npm run check` 内） | **2033 passed / 0 failed / 7 ignored**（running 2040 tests，31.28 s）；基线批次 87 的 **2030 passed** ⇒ 本棒 +3 条新测试；日志 `reports/b88-cargo-test.log`（189,064 B）、退出码 `reports/b88-cargo-full-exit.txt`（`0`） |
| `npm run check` | **`CHECK_EXIT=0`**：vitest 主批次 **385 文件 / 4197 用例全过**（287.99 s）+ PowerShell 重批次 **3 文件 / 32 用例全过**（84.34 s）；ts / eslint / stylelint 与 `verify-changelog`（`OK CHANGELOG.md 覆盖当前版本，条目顺序正确。`）/ `verify:readme`（`OK README.md 的语言切换条之外没有中文。`）/ `verify:changelog-language`（`OK CHANGELOG.md 全文没有中文。`）/ `verify:commit-subject-language`（`OK HEAD 全历史 + 待提交标题都没有中文。`）/ `verify:sandbox`（`[sandbox-gate] OK 全部扩展入口通过`）/ `verify:tokens`（`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`）/ `verify:icons`（`ICON_AUDIT total=139 named=118 unnamed=21 known=21 new=0`）/ `verify:sliders`（`SLIDER_NAMES_OK sliders=10 named=10`）全部通过；日志 `reports/b88-check.log`（20,487 B）、退出码 `reports/b88-check-exit.txt`（`CHECK_EXIT=0`） |

---

## 5. 真机验收

**不适用**：纯后端路径谓词统一 + 单测，无界面 / IPC / 安装器改动；无真机判据，未打包、未发版。`is_remote_path` 的唯一语义变化（首尾空白容忍）只影响 Rust 内部调用点（`global_search/query.rs:1849` 的目录作用域根路径分流、`remote/path.rs:134` 的父级计算），由单测等价性测试兜底。

---

## 6. 诚实边界与遗留

1. **未搬 `Fs` trait / 未改分派结构**：P1-2 的「统一站点概念」只到谓词层；`file_operations.rs` / `archive/` / `remote/` / 网盘模块里的站点分支尚未按 `site_of` 分派（仍为后续大工程）。
2. **未给 `PathSite` 加 `Archive` / `ShellNamespace` 态**：差异分析第四节第 5 项「归档作为可浏览文件夹」待单开一批；shell namespace 路径不在三态内。
3. **`is_remote_path` 的空白容忍是有意扩权**：`"  sfm://remote/x  "` 由 `false` 变 `true`；`global_search/query.rs:1849` 在带空白根的输入上会改走云盘检索分支（随后 `parse_remote_path` 失败并明确报错），不再静默返回空结果。无真机取证。
4. **大小写不对称保留**：`SFM://REMOTE/...` 仍为 `Local`（远程前缀大小写敏感），`SFM://LOCATIONS/...` 为 `Virtual`。
5. **无真机取证、未打包、未发版**；5.1.2 段仍堆着批次 82 / 83 / 84 / 86 / 87 / 88 的改动待用户拍板。
6. **上一棒遗留仍在**：合并模式真机进度观感未验；15 个非中文语言包英文回填（批次 83）；偶发 flaky `merge_index_segments_collapses_segments_above_limit`；并发复制真机吞吐对比与取消取证未做；SMB 压缩协商未做；差异分析第四节第 5 项「归档作为可浏览文件夹」未做。

---

## 7. 下阶段建议

1. **发版 5.1.2 待用户拍板**：批次 82 / 83 / 84 / 86 / 87 / 88 已积压，建议先打包 + 真机走查关键路径后发版。
2. **补真机取证**：① 多选顶层条目并发复制的进度条（全局计数 `processed_count / total_count`）与取消行为；② 大文件中途取消的界面行为与最终计数；③ 串行 / 并发两版耗时对比；④ 合并模式（逐冲突决议）界面走查。
3. **归档作为可浏览文件夹（差异分析第四节第 5 项）**：落地时给 `PathSite` 加 `Archive` 态，并让路径谓词按 `site_of` 分派。
4. **shell namespace 纳入统一站点（可选）**：`lib.rs` 与 `dir_reader/shell_namespace.rs` 的 `is_shell_namespace_path` 两份重复实现可收口；需先定 `PathSite` 是否加第四态。
5. **SMB 压缩协商**：需真实 SMB 共享实测后再决定是否写进承诺。
6. **上棒遗留**：15 个非中文语言包英文回填键统一处理；flaky `merge_index_segments_collapses_segments_above_limit` 若再现两次以上单开一批。

---

## 8. 证据路径清单（全部在本仓）

| 类型 | 路径 |
|---|---|
| 本棒交接文档 | `docs/handoff-2026-12-19-fluxfile-b88-path-site-stage2.md` |
| 未完成事项台账 | `docs/open-items-2026-11-24.md` |
| 上一棒交接 | `docs/handoff-2026-12-19-fluxfile-b87-top-level-parallel.md` |
| 路径站点首增量 | `docs/handoff-2026-12-19-fluxfile-b85-path-site.md` |
| 差异分析 | `docs/arke-comparison-2026-12-18.md` |
| 改动的 Rust 源 | `src-tauri/src/path_site.rs`、`src-tauri/src/remote/path.rs` |
| 定向测试日志 | `reports/b88-directed-path-site.log`、`reports/b88-directed-remote-path.log` |
| 全量 Rust 单测日志 | `reports/b88-cargo-test.log`、`reports/b88-cargo-full-exit.txt` |
| 门禁日志 | `reports/b88-check.log`、`reports/b88-check-exit.txt` |

---

## 9. 本棒提交与推送状态

- 代码笔：`939bf550`（`939bf550ce4ae47ea79cc9f8dd6c2b2de4313798`），标题 `refactor: derive remote path detection from path_site::site_of`，**2 files / +66 / −3**（`src-tauri/src/path_site.rs`、`src-tauri/src/remote/path.rs`）。
- 文档笔：`0ff198f5`（`0ff198f5acb9ab9985ea0de91b7e75286143f1db`），标题 `docs: record the batch 88 path site stage two handoff and ledger entry`，**2 files / +143 / −1**（新增 `docs/handoff-2026-12-19-fluxfile-b88-path-site-stage2.md`、更新 `docs/open-items-2026-11-24.md`）。
- 推送：`git -c http.proxy= -c https.proxy= push origin main` **`PUSH_EXIT=0`**（`7ca70fbc..0ff198f5`）；远端 `refs/heads/main` 回读 `0ff198f5acb9ab9985ea0de91b7e75286143f1db`，与本地 HEAD 逐字相同。之后有一次补记提交回填本行与台账的推送终值（不改动代码）。

---

## 10. 本棒新增工具坑

1. 无新增产品 / 验收类坑；沿用批次 87 §10：`cargo` 不在默认 PATH，需注入 `C:\Users\Duanyi\.rustup\toolchains\1.90.0-x86_64-pc-windows-msvc\bin`；`bash` 工具不要先 `Set-Location` 再重定向输出，用 `--manifest-path` + 绝对路径重定向到 `reports\`。
2. `cargo test --lib` 本轮输出 32 条既有编译警告（unused 等），非本轮引入、不阻断。

---

## 11. 一句话接力 prompt（供复制）

见本轮收口回答正文末尾。
