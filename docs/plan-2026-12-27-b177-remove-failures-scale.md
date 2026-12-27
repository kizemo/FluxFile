# 批次 177 计划：部分删除失败对话框的规模压力轮（上百条失败）

> 接批次 176 handoff §8（「上百条」未验）与 §9 第 2 项（推荐）。
> 交接文档：`docs/handoff-2026-12-27-fluxfile-b177-remove-failures-scale.md`；台账：`docs/open-items-2026-11-24.md` 末尾三行；规格：`docs/ui-parity-spec-slint-rewrite.md` §6.12.5 / §6.12.6。
> 版本 5.1.3（**未升版、未提交、未推送、未发布**）。本批**产品代码零改动**（只改验收装置与测试用 SFTP 服务端夹具），**复用批次 176 的 release 产物**。

## 1. 背景

批次 176 把「部分删除失败」对话框的三条遗留边界闭合：22 条失败时滚动可用、并发第二次删除的失败行合并追加（`merge_removal_failures`）、长路径省略。但批次 176 §8 明确留了一条没验：

- 面板**不设「仅显示前 N 条」**、全部行进 `Flickable` 是产品裁决而非已验事实；只验过 22 条，**没有验过上百条**时的滚动与面板存活。
- 批次 176 §9 第 2 项建议：做「上百条」的压力轮（扩大 `b176-hold-many.py` 的文件数、缩短服务端重试），确认滚动与面板在大清单下仍活着，并决定要不要引入分页或虚拟列表。

## 2. 目标与范围裁决

| 项 | 裁决 | 理由 |
| --- | --- | --- |
| 规模 | q1 单次删除 **120** 个被占文件；q2 两次重叠删除 **100 + 40 = 140** 条失败清单 | 上百级；q2 同时验证「大清单下合并追加」 |
| 产品代码 | **零改动**，不重打包、不重跑 `npm run check` | 本批只改 `.superpowers/sdd/*`（eslint 忽略）与测试用 SFTP 服务端；沿用批次 176 产物（`INSTALL_SKIP installed exe matches the built exe sha=C840A1B4…`） |
| 分页 / 虚拟列表 | **不引入**；维持全量行进 `Flickable` | 120 / 140 条下滚轮四段与关闭均有帧差、`panics=0`；触发重评条件：失败清单进入千级或大清单滚动出现卡顿 / 内存异常 |
| 服务端重试 | 默认值保持 `20 × 50 ms` 不变；新增 `--remove-retry` / `--remove-retry-ms` 参数，验收传 `2 × 20 ms`（q1）/ `5 × 20 ms`（q2） | 不缩短会让 120 个被占文件要等 ~2 分钟；q2 需把首轮删除拉长到 ~6 s，让第二次删除的确认在失败对话框弹出前落地 |
| 打包 | 不重打 | 产品代码零改动 |

## 3. 技术前提

- `remote-remove-failures-dialog.slint`：面板 560×440、列表 `Flickable` `list-height: 300px` / `row-height: 56px`、`viewport-height: failures.length * row-height`、`interactive: len*row-height > height`、路径 `overflow: elide`、原因 `wrap: word-wrap`、按钮「知道了」在 panel x+432..536 / y+388..420。
- 后端无失败数上限：`src-tauri/src/native_ui.rs` 的 `merge_removal_failures` / `finish_remote_write` 全量合并回写；`src-tauri/src/remote/remove_tree.rs` 只限深度 `REMOTE_REMOVE_MAX_DEPTH`。
- 占位夹具 `b176-hold-many.py`（`CreateFileW` 不带 `FILE_SHARE_DELETE`）⇒ 服务端 `os.remove` 触发 `PermissionError` ⇒ 重试耗尽后记 `REMOVE_FAIL`、应用侧记 `remote removal left behind`。
- 失败顺序是目录遍历顺序（非排序）：q1 截到的尾行是 `/many/held-010..014.txt` 等。

## 4. 装置

- 驱动 `.superpowers/sdd/b177-accept.ps1`（19,234 B）：`$Root = _acceptance\b177-remove-failures-scale`；复用 `b176-probe.ps1`（70,533 B）与 `b176-hold-many.py`（1,693 B）；每轮 `Stop-Servers` → `Build-Fixture` → `Start-Sftp` → `Start-HoldMany`；连接 id `b177sftp01` / 名称 `ProbeSFTP`；进远程页用 `mclick:rail-remote`（b176 §7 第 1 条）两次点 `remote-page-conn-name`；`Start-Sftp` 支持 `$script:SftpRetry`（按轮设置，q1=2 / q2=5，`--remove-retry-ms 20` 固定）。
- runner `.superpowers/sdd/b177-run-accept.ps1`（3,148 B）：安装 exe sha 与产物相同则 `INSTALL_SKIP`；收尾 `finally` 先杀进程再 restore。
- 测试服务端 `.superpowers/sdd/b159-sftp-server.py`（16,259 B）：`_state` 新增 `remove_retry` / `remove_retry_ms`，`remove()` 改为 `range(_state["remove_retry"])` 与 `time.sleep(_state["remove_retry_ms"] / 1000.0)`；argparse 新增 `--remove-retry`（默认 20）/ `--remove-retry-ms`（默认 50）。
- 沙箱装置沿用：私有桌面 `WinSta0\FluxFileB172`、全程 `PostMessage`、`PrintWindow(hwnd,hdc,2)` 截图。

## 5. 两轮设计与判据

| 轮 | 夹具 | 动作 | 判据 |
| --- | --- | --- | --- |
| q1 | `many/` 120 个被占 + 2 个自由（`free-1.txt` / `free-2.txt`）+ 根 `keep.txt` | 删 `many` → 等 14 s → 截对话框 → 滚轮 `-600` / `-1800` / `-30000` / `+40000` 四段（各截 crop rows2/3/4）→ 点「知道了」→ 截关闭帧 | 对话框截图与摘要/列表裁图存在；`REMOVE_FAIL`=120；app stderr `remote removal left behind`=120；摘要「已删除 2 项，120 项没删掉。」；三段滚动帧差 > 0；关闭后帧差 > 0；被占文件仍在、自由文件已删、`keep.txt` 未动；`panics=0` |
| q2 | `d1/` 100 个被占 + `free-a.txt`；`d2/` 40 个被占 + `free-b.txt`；根 `keep.txt` | 删 `d1` → 600 ms → 选 `d2` 删 → 等 16 s → 截对话框 → 滚轮 `-1200` | `REMOVE_FAIL`=140；app stderr 行数=140；摘要「已删除 2 项，140 项没删掉。」（合并追加 + `removed` 累加为 2）；滚动帧差 > 0；两目录仍在（部分失败未删目录）、140 个被占文件仍在、两个自由文件已删、`keep.txt` 未动；`panics=0` |

## 6. 收口义务

- 收工更新：规格 §6.12.5 批次 177 证据段 + §6.12.6 对应行；本计划文档；handoff 文档；台账 `docs/open-items-2026-11-24.md` 末尾三行；回答正文给下一轮接力 prompt（只给全路径指针，不复述 handoff 内容）。
- 每轮与收尾恢复真实数据必须核对 `RESTORE manifest=47 mismatches=0 … live_files=47 live_bytes=6028041`，顺序「先杀进程 → 再 restore」。
- 本批可选顺带：把批次 176 §7 的 7 条坑并进 `AGENTS.md`（§2.28）。

## 7. 执行结果与偏差（2026-12-27 收工时回填）

### 7.1 结论

两轮全过（q1 / q2），产品代码零改动、复用批次 176 产物；面板维持全量行进 `Flickable`，**不引入分页 / 虚拟列表**。

| 项 | 结果 |
| --- | --- |
| 门禁 / 打包 | 未重跑、未重打（产品代码零改动；`INSTALL_SKIP installed exe matches the built exe sha=C840A1B4…`） |
| q1 | `VERDICT q1 ok=True auth_ok=True remove_fail=120 leftovers=120 dialog_shot=True crop_dlg=True crop_summary=True rows1=True rows2=True rows3=True rows4=True many_there=True held_there=120 free_gone=True keep_there=True scroll1_diff=189 scroll2_diff=155 scroll3_diff=180 closed_diff=368 list_reloads=3`，`panics=0`；摘要「已删除 2 项，120 项没删掉。」 |
| q2 | `VERDICT q2 ok=True auth_ok=True remove_fail=140 leftovers=140 dialog_shot=True crop_dlg=True crop_summary=True rows1=True rows2=True d1_there=True d2_there=True held_a=100 held_b=40 held_there=140 free_gone=True keep_there=True scroll1_diff=156 list_reloads=4`，`panics=0`；摘要「已删除 2 项，140 项没删掉。」 |
| 收尾 | `ALIVE=0 ACCEPT_DONE ACCEPT_RUNNER_DONE`；每轮与收尾 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0` |

### 7.2 与计划的偏差

1. **q2 首跑 `ok=False`**：`retry=2 × 20 ms` 下 `d1` 的 100 文件删除不到 3 s 就结束，失败对话框在脚本点第二次删除确认（`confirm2`）之前弹出并遮住界面 ⇒ 第二次删除根本没发到服务端（`remove_fail=100 leftovers=100 held_there=140 free_gone=False`，`srv-q2.log` 里 `held-b` 命中 0、`free-b` 未删；截图 `out-q2/b177q2-confirm2.png` 已经是「已删除 1 项，100 项没删掉。」的失败对话框）。**这是装置时序，不是产品缺陷。**
2. **修法**：`Start-Sftp` 读 `$script:SftpRetry`（按轮设置：q1=`2`、q2=`5`，`--remove-retry-ms` 固定 20）；q1 不动、重跑 q2 全过。另外把「改多行字符串漏 `+`」的坑写进 §2.28 防复发。

### 7.3 收口清单（均已落盘）

- 规格 §6.12.5 批次 177 证据段 + §6.12.6「目录内容的写操作与传输」行。
- handoff `docs/handoff-2026-12-27-fluxfile-b177-remove-failures-scale.md`。
- 台账 `docs/open-items-2026-11-24.md` 末尾三行。
- `AGENTS.md` §2.28（批次 176 §7 的 7 条坑 + 批次 177 的 2 条新坑）。
- 版本状态：**5.1.3 未升版**；工作区**未提交、未推送、未发布**。
