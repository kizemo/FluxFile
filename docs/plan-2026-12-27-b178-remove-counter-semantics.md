# 批次 178 计划：`removed` 计数在混合序列下的语义

> 批次编号 178 ｜ 日期 2026-12-27 ｜ 版本 5.1.3（**未升版、未提交、未推送、未发布**）
> 上一棒：批次 177（`docs/handoff-2026-12-27-fluxfile-b177-remove-failures-scale.md` §9 第 2 项）

## 1. 背景

批次 177 的 q2 只验了「两次都是部分失败」的合并累加（`removed` 累加为 2）。批次 176 / 177 留下的边界是：**混合序列**下「已删除 N 项，M 项没删掉。」里的 N（`removed`）是否严格等于本次失败对话框对应的那一次操作，而不把此前整目录成功的计数带进来、也不把上一次已关闭对话框的旧计数带进来。

## 2. 目标

用隔离桌面沙箱真机验证三条组合：

1. **r1**：第一次整目录删除**成功**（不弹失败对话框）→ 第二次部分失败时，对话框「已删除 N 项」只算第二次。
2. **r2（a）**：第一次部分失败弹框 → 点「知道了」关闭 → 回到干净状态再部分失败，`removed` 从空重新计数（不被上一次残留污染）。
3. **r2（b）**：r2 的第二次部分失败与第一次失败行互不残留（失败清单只显示第二次的 3 条）。

## 3. 源码核实（裁决：产品代码零改动）

- `src-tauri/src/native_ui.rs:3724` `merge_removal_failures(dialog_open, existing, existing_removed, report)`：`dialog_open == false` 时直接返回 `(fresh, report.removed as i32)` ⇒ 新一次失败总是整体替换 `removed`，不累加上一次的值。
- `src-tauri/src/native_ui.rs:3745` `finish_remote_write`：成功分支不触碰失败对话框；部分失败分支读当前模型并合并回写（:3782–3807）。整目录成功时不会残留计数。
- `src-tauri/src/native_ui.rs:6641` `on_remote_remove_failures_dismissed`：只 `set_remote_remove_failures_open(false)` 并清空失败行模型；`removed` 虽未清零，但下次 `open=false` 时被整体替换。
- 单测 `src-tauri/src/native_ui.rs:7636` 已断言「关闭后新框从空开始」。

⇒ 语义由构造成立，**本批不改产品代码、不重打、不重跑 `npm run check`**，复用批次 176 release 产物。

## 4. 验收装置

- 驱动：`.superpowers/sdd/b178-accept.ps1`（19,002 B）；runner：`.superpowers/sdd/b178-run-accept.ps1`（3,154 B，`-Tags` 默认 `r1,r2`）。
- 复用：`.superpowers/sdd/b176-probe.ps1`（70,533 B，动作坐标表）、`b176-hold-many.py`（1,693 B）、`b159-sftp-server.py`（16,259 B）。
- 连接：id `b178sftp01` / 名称 `ProbeSFTP`；`Start-Sftp` 读 `$script:SftpRetry`（r1 / r2 均 `Retry=1`，`--remove-retry-ms 20` 固定）⇒ 失败列表约 3–5 秒收敛，避开批次 177 §7 的模态遮罩时序坑。
- 隔离桌面沙箱 `WinSta0\FluxFileB172`，全程 `PostMessage` + `PrintWindow`；真实数据备份 → 灌夹具 → 验收 →（先杀进程）恢复，收尾核对 `RESTORE` 行与 `proc_final=0`。

## 5. 夹具

| 轮 | 夹具结构 | 动作串 |
| --- | --- | --- |
| r1 | `okone/`（`ok-1.txt`、`ok-2.txt`）+ `part1/`（3 个被占 `held-001..003.txt`）+ `free-1.txt` + 根 `keep.txt`；`okone` 排在 `part1` 前（初始 entry-0 = okone） | 删 entry-0（okone）→ 确认 → `wait:5000` → `afterok` 截图 → 删 entry-0（此时 part1）→ 确认 → `wait:6000` → `dialog` 截图 + crop `dlg` / `summary` / `rows1` |
| r2 | `p1/`（2 个被占）+ `free-1.txt`；`p2/`（3 个被占）+ `free-a.txt` / `free-b.txt`；根 `keep.txt` | 删 entry-0（p1）→ `wait:6000` → `dialog1` / crop → `mclick:remote-remove-ok`（关闭）→ `wait:1500` → `closed1` 截图 + 帧差 → 删 entry-1（p2，p1 部分失败留在列表里所以 p2 在 entry-1）→ `wait:6000` → `dialog2` / crop → `winstate` |

## 6. 通过判据

- r1：`Left=3 Held=3`（`remove_fail=3`、`leftovers=3`）；`okone_gone=True`、`part1_there=True`、`free_gone=True`、`keep_there=True`；摘要截图显示「已删除 1 项，3 项没删掉。」；`afterok` 截图无失败对话框。
- r2：`remove_fail=5`、`leftovers=5`；`closed1_diff > 0`（点「知道了」后画面有变化）；`held_p1=2`、`held_p2=3`；`p1_there=True`、`p2_there=True`、`free_gone=True`、`keep_there=True`；摘要1「已删除 1 项，2 项没删掉。」、摘要2「已删除 2 项，3 项没删掉。」。
- 每轮 `panics=0`；收尾 `RESTORE manifest=47 mismatches=0 … proc_final=0`、`ALIVE=0 ACCEPT_DONE ACCEPT_RUNNER_DONE`。

## 7. 执行结果

两轮真机一次通过（后台任务 `bg_4b6d6ce3-ab01-4ca9-b9d8-26259daea0c8`，退出码 0，日志 `reports/b178-run.log` 5,905 B，全程单 attempt）：

- r1 `ok=True auth_ok=True remove_fail=3 leftovers=3 afterok_shot=True dialog_shot=True crop_dlg=True crop_summary=True okone_gone=True part1_there=True held_there=3 free_gone=True keep_there=True list_reloads=4`，`APP_ERR b178r1 bytes=318 leftovers=3 panics=0`。
- r2 `ok=True auth_ok=True remove_fail=5 leftovers=5 dialog1_shot=True crop_dlg1=True crop_summary1=True closed1_shot=True closed1_diff=349 dialog2_shot=True crop_dlg2=True crop_summary2=True p1_there=True p2_there=True held_p1=2 held_p2=3 free_gone=True keep_there=True list_reloads=4`，`APP_ERR b178r2 bytes=515 leftovers=5 panics=0`。

## 8. 裁决

- 「第一次整目录成功 → 第二次部分失败」只算第二次（r1：1 项 / 3 项）——通过。
- 「失败对话框关闭后再部分失败」从空重新计数（r2：1 项 2 条 → 关闭 → 2 项 3 条）——通过。
- 产品代码零改动，语义由 `merge_removal_failures` / `finish_remote_write` / `on_remote_remove_failures_dismissed` 的构造保证；本批只补真机证据。

## 9. 未验证边界

- 「第一次部分失败对话框**仍开着** → 第二次整目录成功」这一组合：对话框是窗口层模态，会遮住底下界面，无法经 UI 触发；只在源码口径记录（`finish_remote_write` 成功分支不动对话框）。
- 成功率不是 100% 的混合序列、其它 provider 文案的宽度复验、千级失败清单等，沿用批次 176 / 177 的未验项。
