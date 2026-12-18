# 交接文档：删除改走 Windows shell 引擎（批次 82 · 12 月产品序列）

> 上一棒：`docs/handoff-2026-12-18-launch-dismissed-seed-and-aumid-pin.md`（批次 80/81）
> 差异分析（本棒依据）：`docs/arke-comparison-2026-12-18.md` 第四节「建议的落地顺序」第 1 项
> 批次号说明：台账里另有一条 11 月 relay 链序列也叫「批次 82」（`docs/open-items-2026-11-24.md` 第 555 行），两者**不是同一批次**。本棒属 12 月产品序列，接在批次 80/81 之后。

---

## 1. 背景与目标

用户给出 `docs/arke-comparison-2026-12-18.md`（Arke × FluxFile 差异分析，2026-12-18）后，要求从第四节「建议的落地顺序」的**第 1 项**开始实施：

| 序 | 事项 | 理由 | 预估风险 |
|---|---|---|---|
| 1 | **删除/回收站改走 Windows shell 引擎（整目录一次提交）** | 数量级差距（0.2 s vs 分钟级），改动集中在 `delete_tree.rs`/`utils.rs` | 中：需与既有「文件被占用 → Delete anyway」语义对齐 |

本棒目标：把**永久删除**从「Rust 逐条目删除」改成「整棵目录一次提交给 Windows shell 引擎（`IFileOperation`）」，并保住既有的取消、进度与「文件被占用 → Delete anyway」语义。

### 1.1 边界（哪些刻意没做）

1. **不复制 Arke 代码**。Arke 是 AGPL-3.0（且内置 MCP 对外交互），FluxFile 是 GPL-3.0-or-later ⇒ 只对齐**公开可观察的行为**（「整目录一次提交给 shell」），实现为 clean-room 重写，文件头与提交信息标注来源与许可差异。
2. **回收站路径本轮不动**。`trash` crate 5.2.6 的 Windows 实现内部**已经**用 `IFileOperation`（`FOF_ALLOWUNDO`）⇒ 回收站路径本就合规，差距只在永久删除。`utils.rs::delete_path_to_trash` / `delete_paths_to_trash` 保持原样。
3. **预扫描降级为「显示规模与预估耗时」**，不进删除热路径。
4. **旧删除命令 `file_operations.rs:2652-2697` 本轮范围外**，留作 open item。

---

## 2. 实现（本棒改动）

### 2.1 新增：`src-tauri/src/delete_shell.rs`（864 行 / 31,580 B）

Windows shell 引擎层。要点：

- **COM 必须在独立 STA 线程**：`windows-core 0.58` 的 COM 对象要求外层 `'static` ⇒ sink 不能持借用回调 ⇒ **shell 操作跑后台 STA 线程，进度经 `mpsc` 回调用线程**。
- **标志位**：`FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT | FOF_NORECURSEREPARSE`。
  - **绝不带 `FOF_ALLOWUNDO`** —— 永久删除不能进回收站。
  - **必带 `FOF_NORECURSEREPARSE`** —— junction / 目录符号链接只删链接本身，不递归进去。
- **回执（ack）机制**：sink 的 `PostDeleteItem` 递完进度后**阻塞等调用线程回执**（`ack_rx.lock().recv_timeout(ACK_TIMEOUT)`，`ACK_TIMEOUT = 1 s`），调用线程处理完进度（含置位取消标志）才 `ack_tx.send(())` ⇒ 保证「用户取消」在下一个条目生效，而不是删完一整批才发现。
- `ShellFailure` / `ShellDeleteOutcome` / `shell_engine_available()` / `delete_tree_with_shell()`（`cfg(windows)` 与非 Windows 两个版本）。

### 2.2 改：`src-tauri/src/delete_tree.rs`（+450 行量级，见 `git diff --stat`）

| 符号 | 作用 |
|---|---|
| `delete_paths_permanently_rust`（`:911`） | **原逐条目实现改名保留**（非 Windows 平台 + Windows 引擎级失败时的单路径回退） |
| `delete_paths_permanently`（`:1026`） | 新入口：Windows → shell，非 Windows → rust |
| `delete_paths_permanently_with_shell`（`:1053`） | shell 路径主体：预扫描 → 提交 → 结算 |
| `raise_counter`（`:1283`） | 计数**只升不降**（结算写回不能把进度往回拉） |
| `shell_is_retryable`（`:1299`） | 判定「引擎级失败 → 能否回退逐条目」 |
| `shell_failure_message`（`:1311`） | 把 `ShellFailure` 翻成用户可读文案 |

### 2.3 改：`src-tauri/src/delete_job.rs` / `lib.rs` / `CHANGELOG.md`

- `delete_job.rs`：调用点切到新入口（带批次 82 注释）。
- `lib.rs`：`mod delete_shell;`。
- `CHANGELOG.md`：`## [5.1.2] - December 2026` 段新增**英文**条目（根 CHANGELOG 无中文豁免）：
  `**Changed** **Permanent deletion is handed to the Windows shell engine**`。

---

## 3. 实测取证（两轮诊断，结论都是测出来的、不是猜的）

用 `#[cfg(test)]` 诊断计数器 + 诊断用例，在真实目录上跑出来的行为事实：

| 事实 | 证据 | 影响 |
|---|---|---|
| shell **逐条回调多报** | 41 个条目报成 81 | 实时进度必须**封顶到预扫描规模**，否则进度出现 81 → 41 的**倒退** |
| `PreDeleteItem` **只对排队的那一项**回调 | `DIAG pre_calls=1 reported=1`（300 个文件的目录） | 只靠 `PreDeleteItem` 取消 **等于没有取消** |
| `PostDeleteItem` 是**逐条目**的 | MSDN：其返回错误值 ⇒「all subsequent operations pending … are canceled」 | 取消闸门必须放在 `PostDeleteItem` |
| 取消在 shell 层**有效** | `DIAG2 aborted=true error=None failures=1 reported=1 gone=false`；300 个文件**一个没删**、目录还在 | shell 侧没问题 |
| 坏的是**我们的结算** | `DIAG2 test cancelled=true deleted_items=301 remaining=300 root_exists=true` | 见下 |

### 3.1 结算口径（根因 + 修法）

**根因**：取消后代码仍去做「残余扫描」（重扫残骸算「实际删掉了多少」），但**扫描本身被取消标志打断 ⇒ 返回空集**。拿这份空结果当残余，就会把「没删的」全算成「删掉的」—— 300 个文件一个没删，却报成删了 301 项。

**修法**（`delete_tree.rs` 的 `delete_paths_permanently_with_shell`）：

- 取消时（`cancel || shell.aborted`）**不做残余扫描**，`residual = None`；
- 取消时 `accounted_items = shell.reported_items`（只信 shell 逐条回调报告的数）、`accounted_bytes = 0`；
- 非取消时仍按 `expected − residual`（以文件系统实况为准）；
- 取消后**不会回退到逐条目引擎**：引擎级失败（`error`）与取消（`aborted`）在实现上**互斥** —— `PerformOperations` 返回 `E_ABORT` 时被单独识别成 `aborted=true`（`error` 恒为 `None`，`delete_shell.rs:612-619`），所以取消路径根本进不了 `if shell.error.is_some()` 的回退分支；即便两者同时发生，逐条目引擎自身也认取消标志。

---

## 4. 门禁与构建（盘上回读）

| 门禁 | 结果 | 证据 |
|---|---|---|
| `cargo test --lib`（Rust 全量） | **1966 passed / 0 failed / 7 ignored**，31.69 s | `reports\cargo-test-lib.log` |
| `npm run check`（前端 + 沙盒 + tokens + 语言等） | **EXIT=0**（最终树上的那次，日志 `reports\b82-check-final.log`）；vitest 385 文件 / 4192 用例 + 3 文件 / 32 用例；`verify-commit-subject-language` OK（HEAD 全历史 + 待提交标题都没有中文）；`[sandbox-gate] OK 全部扩展入口通过`；`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`；`ICON_AUDIT total=138 named=117 unnamed=21 known=21 new=0`；`SLIDER_NAMES_OK sliders=10 named=10` | `reports\b82-check-final.log` |
| `npm run tauri:build`（真机验收产物） | 见 §5 | `reports\b82-build.log` |
| 提交 | `7904d352`（`feat: hand permanent deletion to the Windows shell engine`，8 files / +1623 / −33，**未推送**） | `git log --oneline -1` |

- 上一轮曾失败的 `global_search::index::tests::w20_serial_commit_merge_preserves_all_segment_files`（与本棒改动无关，未碰 `global_search`）本轮 **ok** ⇒ 属并行跑时的**既有偶发**，非回归。**若再复现两次以上需单独排查。**
- `cargo test --lib` 红线遵守：被测试链接到的代码不碰 `tauri::AppHandle` / `tauri::async_runtime::*`。

---

## 5. 构建产物（真机验收用）

`npm run tauri:build` 一次跑通（Rust release 编译 8m43s + NSIS 打包），日志 `reports\b82-build.log`：

| 产物 | 字节数 | sha256 | 落盘位置 |
|---|---|---|---|
| `fluxfile.exe` | 90,083,840 | `CD19EE34973C831C1E2C13667E9216A910C61FE0E6B4F4963ACF0258717A21FD` | `src-tauri\target\release\fluxfile.exe`（mtime 2026-12-18 19:28:34） |
| `FluxFile_5.1.2_x64-setup.exe` | 47,651,074 | `0761D882B36891E42E83AFECA24931E20D0140DA7C6A3F7DA595BB8DA7B8648F` | `src-tauri\target\release\bundle\nsis\` → 复制到 `release\local-builds\`（mtime 19:28:31） |

**已发布资产未被覆盖**：`release\FluxFile_5.1.2_x64-setup.exe`（47,516,226 B / 2026-12-16 09:04:34）**逐字未动** —— 构建脚本的既定行为就是「已发布资产与新包内容不同则改写 `release\local-builds\`，不覆盖原文件」。

---

## 6. 已验证 / 推断 / 未验证

### 6.1 已验证（有证据）

- shell 引擎逐条回调**多报**（41 → 81）、`PreDeleteItem` **只对排队项**回调（`pre_calls == 1`）—— 实测。
- 取消在 shell 层**有效**：中止整批、目录与文件原封不动（`aborted=true` / `gone=false` / 目录仍在）。
- 结算口径修复后：取消场景不再把没删的算成删掉的（`delete_tree::tests::cancel_during_delete_stops_early` 转绿）；`delete_shell.rs` 回归用例 `shell_delete_cancels_midway_and_keeps_the_rest` 钉住「取消之后剩下的文件必须还在」。
- Rust 全量单测 1966 passed / 0 failed / 7 ignored；`npm run check` EXIT=0。
- 永久删除**不带** `FOF_ALLOWUNDO`；**带** `FOF_NORECURSEREPARSE`。

### 6.2 推断（未实测，但有依据）

- 「回收站路径本就合规」：依据 `trash` crate 5.2.6 的 Windows 实现内部使用 `IFileOperation`（`FOF_ALLOWUNDO`）—— **读源码取证**，未在本棒跑装机回归。
- 「整目录一次提交比逐条目快一个数量级」：来自 Arke 的 0.2 s 基准与差异分析；**FluxFile 侧未做同机计时对比**。

### 6.3 未验证（诚实标注）

- **真机界面验收未做**：本棒只打包，**未安装、未在界面上点删除**。进度条显示、取消按钮手感、错误文案均未肉眼复核。
- 「文件被占用 → Delete anyway」的**界面级**回归未做（本棒只保住 `shell_is_retryable` 的后端语义：认不出的 HRESULT 也按可重试处理）。
- 超长路径（> 260）、网络盘、超大目录（十万级条目）下的 shell 表现未测。
- 回收站路径未做装机回归（代码未动，但也没跑）。
- 差异分析第四节第 2 项及以后**未开始**。

---

## 7. 证据路径

| 产物 | 路径 |
|---|---|
| 差异分析（本棒依据） | `F:\soft\00selfmade\FluxFile\docs\arke-comparison-2026-12-18.md` |
| 新增引擎层 | `F:\soft\00selfmade\FluxFile\src-tauri\src\delete_shell.rs` |
| 删除主逻辑 | `F:\soft\00selfmade\FluxFile\src-tauri\src\delete_tree.rs` |
| 作业编排 | `F:\soft\00selfmade\FluxFile\src-tauri\src\delete_job.rs` |
| Rust 单测日志 | `F:\soft\00selfmade\FluxFile\reports\cargo-test-lib.log` |
| 前端门禁日志 | `F:\soft\00selfmade\FluxFile\reports\b82-check-final.log`（最终树，EXIT=0；早先那次在 `reports\b82-check.log`，那次**红**在台账表格的裸竖线 `\|`，已修） |
| 打包日志 | `F:\soft\00selfmade\FluxFile\reports\b82-build.log` |
| 机械改写脚本（5 个） | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\patch-b82-shell-fixes.cjs` / `patch-b82-shell-diag.cjs` / `patch-b82-diag2.cjs` / `patch-b82-cancel-gate.cjs` / `patch-b82-settlement.cjs` |
| 定向测试脚本 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\cargo-test-shell.cmd`（转发 `%*`，cargo 参数要 `--` 分隔） |
| 全量测试脚本 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\cargo-test-lib.cmd`（**不转发参数**，固定跑全量） |

---

## 8. 本轮踩的坑（写给下一棒）

1. **`std::sync::mpsc::Sender` 没有 `try_send`** —— 那是 crossbeam 的 API。Windows 通道用无界 `send`。
2. **COM 对象要求外层 `'static`**（`windows-core 0.58`）⇒ sink 不能持借用回调 ⇒ 进度必须经通道回调用线程，不能在 COM 线程里直接调上层闭包。
3. **HRESULT 掩码还原 Win32 码要自己处理** `0x80070000..0x80080000` 区间（`from_win32` 只有正向）。
4. **`GetDisplayName` 返回的 `PWSTR` 必须 `CoTaskMemFree` 归还。**
5. **机械改写脚本是纯文本子串替换** ⇒ 新写的用例里若有同名 `let scan =` / `let cancel =` 会被**误伤**（对策：局部变量改名 `scan_result` / `cancel_flag`）。所有脚本都带**命中次数断言**，命中数不对直接抛错、文件不会被写。
6. **`Set-Location` 之后写文件被本地安全策略拦截** ⇒ 用 `npm --prefix '<绝对路径>'` + `Tee-Object -FilePath '<绝对路径>'`。
7. **`cargo-test-lib.cmd` 不转发 `%*`** —— 想跑定向测试必须用 `cargo-test-shell.cmd`，且 cargo 参数要用 `--` 分隔，否则报 "unexpected argument"。
8. **shell 引擎逐条回调会多报（约 2 倍）** ⇒ 实时进度必须封顶到预扫描规模；结算写回必须**只升不降**，否则进度条会倒退。
9. **取消标志要放在 `PostDeleteItem` 里生效**，不是 `PreDeleteItem`（后者只对排队项回调）；并且要有 ack 机制，否则上层置位取消时 shell 还在往下删。
10. **取消后不能做残余扫描**（扫描被取消标志打断 ⇒ 空集 ⇒ 把没删的算成删掉的）。这条坑的表征是「报 301 删了 300 个文件」，根因在结算不在 shell。
11. **`docs/` 下的 markdown 表格有门禁**（`src/utils/__tests__/readme-markdown-table.test.ts`，`docs/` 里每个 `.md` 各一条用例）：**表格单元格里不能出现裸 `|`** —— 会被当成列分隔符，多出来的列会被 GFM 静默丢弃。本棒往台账里写 `FOF_NOCONFIRMATION|FOF_NOERRORUI|FOF_SILENT|FOF_NORECURSEREPARSE` 时踩了这条，门禁直接红（`Test Files 1 failed | 384 passed`）；改成 `\|` 转义即通过（门禁自己的解析器认 `\|`）。台账/文档里写 `|` 一律转义。

---

## 9. 下一步建议

1. **真机验收（本棒唯一硬缺口）**：装 `npm run tauri:build` 出的包，删一个含嵌套子目录的目录 —— 看①进度条单调递增不回退 ②点取消后剩余文件确实还在 ③占用文件时「Delete anyway」仍可用。脚本/证据落在 `.superpowers/sdd/b82-accept/`。
2. **差异分析第四节第 2 项**（Everything 兼容搜索语法层，纯解析层，风险低）作为下一棒主线。
3. 若 `w20_serial_commit_merge_preserves_all_segment_files` 再现两次以上，单独开一批排查（与本棒无关）。
4. `file_operations.rs:2652-2697` 的旧删除命令是否也要切 shell 引擎，待评估后决定（可能是同一份逻辑的两条入口）。
