# 批次 170 计划：远程递归删除「部分失败清单」抬进原生界面

- 创建：2026-12-27
- 状态：**已实施并真机验收通过（2026-12-27）**
- 上游：`docs/handoff-2026-12-27-fluxfile-b169-ftp-ftps-recursive-delete.md` §6 第 1 项（候选 B）
- 前置批次：b168（`remove_tree` 返回 `RemoteRemoveReport`）、b169（FTP/FTPS 真机点验）

## 1. 背景（为什么做）

`src-tauri/src/native_ui.rs` 的 `finish_remote_write`（约 L3704）在 `RemoteWriteOutcome::Removed(report)` 且 `!report.is_complete()` 时：

- 逐条 `eprintln!("[native-ui] remote removal left behind: {} — {}", path, message)` —— 只进 stderr，用户看不见；
- 界面只弹一个 warning toast，正文是 `removal_partial_message`（`已删除 {n} 项，{m} 项没删掉。第一项：{path}（{message}）`）—— 只有**第一项**，且 toast 卡固定 360×72、`overflow: elide`、5 秒自动关闭（`src-tauri/ui/components/toast-card.slint`）。

结果：递归删除目录部分失败时，「哪些没删掉、各自为什么」只有第一条能读，其余全丢。这是 b168 留下的可见性缺口。

## 2. 目标

部分失败时，在原生壳窗口层弹出一个**模态清单对话框**，完整列出全部失败项（路径 + 原因），可滚动；同时保留现有 warning toast 作为轻提示。关闭后回到目录重载后的状态。

## 3. 设计（定稿）

### 3.1 新组件 `src-tauri/ui/components/remote-remove-failures-dialog.slint`

照 `src-tauri/ui/components/remote-hostkey-dialog.slint` / `remote-delete-confirm.slint` 的结构：

- 根 `component RemoteRemoveFailuresDialog`，属性：`in property <[RemoteRemoveFailureItem]> failures`、`in property <int> removed-count`、`in property <bool> visible`、`callback dismissed()`。
- 结构（**恰好 3 个 `TouchArea`**）：
  1. scrim `Rectangle` 铺满 + 全窗 `TouchArea`（点击遮罩 → `dismissed()`）；
  2. panel `Rectangle`（`x:(parent.width-panel-width)/2; y:(parent.height-panel-height)/2; background: Theme.palette.overlay-surface; border-width:1px; border-color: Theme.palette.border; border-radius: Theme.radius-lg`）内的吞点击空 `TouchArea {}`；
  3. 底部「知道了」按钮（`Rectangle` + `TouchArea` → `dismissed()`）。
- 内容：标题「删除部分失败」、汇总行「已删除 N 项，M 项没删掉。」、失败清单区（建议 `ScrollView`/`Flickable` 限高约 320px，`for fail[i] in root.failures` 两行：路径用 body 字体 `overflow: elide`、原因用次要色 `wrap: word-wrap`）、按钮行。
- 颜色/圆角/字号全部走 `Theme.palette.*` / `Theme.radius-*`，不得写死色值（`verify:tokens` 会抓）。

### 3.2 `src-tauri/ui/models.slint`

在 `ToastItem`（约 L40）附近新增全局结构体：

```slint
export struct RemoteRemoveFailureItem {
    path: string,
    message: string,
}
```

### 3.3 `src-tauri/ui/app-shell.slint`

- 属性区（remote 相关段，约 L269-290 之间）新增：
  - `in-out property <[RemoteRemoveFailureItem]> remote-remove-failures: [];`
  - `in-out property <int> remote-remove-failures-removed: 0;`
  - `in-out property <bool> remote-remove-failures-open: false;`
  - `callback remote-remove-failures-dismissed();`
- 窗口层挂载（放在 `RemoteHostkeyDialog` 之后，约 L1501 之后）：
  ```slint
  RemoteRemoveFailuresDialog {
      visible: root.remote-remove-failures-open;
      failures: root.remote-remove-failures;
      removed-count: root.remote-remove-failures-removed;
      dismissed => { root.remote-remove-failures-dismissed(); }
  }
  ```
- `shortcut-scope := FocusScope`（约 L1543）的 Escape 分支顺序里，在 `remote-hostkey-open`（约 L1563）之后、`remote-conflict-open`（约 L1570）之前插入一支：`if root.remote-remove-failures-open { root.remote-remove-failures-dismissed(); }`（分支顺序须与视觉层级一致：同一时刻只可能开一个，但保持与挂载顺序呼应）。

### 3.4 `src-tauri/src/native_ui.rs`

- `finish_remote_write`（约 L3704）的 `Ok(Removed(report))` 分支：
  - 完整删除 → 保持现状；
  - 部分失败 → 保留现有逐条 `eprintln!` 与 warning toast，**新增**：把 `report.failures` 映射为条目数组，`set_remote_remove_failures(...)`、`set_remote_remove_failures_removed(report.removed)`、`set_remote_remove_failures_open(true)`；随后照旧 `open_remote_directory` 重载。
- 新增纯函数 `fn removal_failure_rows(report: &RemoteRemoveReport) -> Vec<RemoteRemoveFailureItem>`（`#[derive(Debug, Clone, PartialEq)]` 的本地 struct 或直接用 slint 生成的类型，按可行做法定），便于单测断言条目数/顺序/文案。
- 回调注册（约 L6550 `on_remote_hostkey_confirmed` 附近）：`ui.on_remote_remove_failures_dismissed({ ... set_remote_remove_failures_open(false); set_remote_remove_failures(Vec::new().into()); })` —— 注意 `ModelRc` 的构造方式按 slint 版本 `VecModel`/`ModelRc::from` 现有用法照抄（参考 `toasts` 的赋值方式）。
- 单测（约 L7461 附近）新增：`a_partial_removal_lists_every_failure_for_the_ui` —— 构造 `RemoteRemoveReport { removed: 4, failures: [两/三条] }`，断言条目数、`path`/`message` 原样透传、`removed` 正确。

### 3.5 门禁同步（缺一不可）

| 文件 | 改法 |
| --- | --- |
| `scripts/verify-slint-ui.mjs` L24 `REQUIRED_FILES` | 加入 `remote-remove-failures-dialog.slint`（放 `remote-hostkey-dialog.slint` 之后） |
| `scripts/verify-scrim-coverage.mjs` | 无需改逻辑；确认 C1–C8 对新文件通过 |
| `scripts/__tests__/scrim-coverage.test.mjs` | `files 34 → 35`、`touchareas 97 → 100`、`inventory 34 → 35`（若最终 TouchArea 数不同，按实测改） |
| `docs/ui-parity-spec-slint-rewrite.md` §6.12.4 表 | 新增一行「远程删除部分失败清单」 |
| `docs/ui-parity-spec-slint-rewrite.md` §6.12.7 机器清单 | 在 `remote-name-dialog.slint` 与 `remote-nav-panel.slint` 之间（字母序）插入一行：文件 / TouchArea 数 / 覆盖类别 / 对应条目（`§6.12.4` 开头 + 该行标签文本） |
| 同上 §6.12.5 约束 | 若涉及「同一时刻只开一个 remote 弹层」之类的说明，补一句 |

## 4. 验证步骤（实施后按序跑）

1. `cargo test --lib`（目标：全绿；若命中既有 W-20 偶发，单跑复测并留日志）。
2. `npm run check`（一条命令跑完 ts + eslint + stylelint + 单测 + 各 verify；重点看 `verify:slint-ui` 与 `verify:scrim` 打印的新数字，以及 `SLINT_UI_OK files=… components=… icons=…`）。
3. `scripts\build-release.cmd` 后台打包（前后不得同时跑编译/测试；`.cmd` 内部已重定向日志，不挂 stdout 管道），产出 `release\local-builds\FluxFile_5.1.3_x64-setup.exe`（新字节数/SHA256 需回读）。
4. **release 真机验收（部分失败路径）**：
   - 需先读 `.superpowers/sdd/b168-accept.ps1`、`b168-hold-open.py`、`b168-run-accept.ps1`，确认 b168 如何制造「目录内部分条目删不掉」的场景（可能是往服务器侧注入拒删 / 持有句柄），照其手法写 `b170-accept.ps1` / `b170-run-accept.ps1`（**纯 ASCII**）。
   - 夹具仍用 `.superpowers/sdd/b159-sftp-server.py`（SFTP，端口 2222）或 `b159-ftps-server.py`；凭据只从 `_acceptance\b159-remote-protocols\certs\prep-info.json` 读。
   - 判据：删除后窗口层出现失败清单对话框截图（`PrintWindow`/`mshot:` 抓窗，坐标先 `SetProcessDPIAware()`）、面板内能读出「已删除 N 项，M 项没删掉。」与失败条目的路径/原因、按按钮或 Esc 后对话框消失且目录重载显示残留项。
   - 用户数据：先 `dash-accept-data.cjs backup`（看它打印的字节数！备份不存在才建，旧备份可能是真数据）→ 灌夹具 → 验收 → 杀进程 → `.superpowers\sdd\b159-userdata.ps1 -Mode restore` → 核对 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 proc_final=0`。
5. 回写：`docs/plan-…-b170…md` 结论、新建 `docs/handoff-…-b170….md`、`docs/ui-parity-spec-slint-rewrite.md` §6.12.5 新增「批次 170 证据段」并更新 §6.12.6 边界（部分失败清单已可见）、`docs/open-items-2026-11-24.md` 追加 b170 三行（数字回读磁盘后再写）。

## 5. 已敲定的取舍

- **不用 toast 承载清单**：卡片 360×72 固定、描述单行 `overflow: elide`、5 秒自动消失，多条失败读不完。
- **不用 `remote-error` 横幅**：只在 stepper 页显示、与可滚动清单比可读性差。
- **用窗口层模态对话框**：与 `remote-hostkey-dialog.slint` 同构，改动面小、可同步门禁（3 个 TouchArea）。
- 对话框关闭只清空清单并关面板，不清 toast（toast 自行超时消失）。

## 6. 未验证边界（留到实施后填）

- 失败条目达到几十条时的滚动性能与面板上限（是否需要「仅显示前 N 条 + 还有 K 条」）。
- 对话框打开时后台是否可能再次触发 `finish_remote_write` 覆盖清单（并发删除场景）。
- 长路径在窄面板里的换行/省略表现（真机截图为唯一判据）。

## 7. 实施结论（2026-12-27）

**已按 §3 全部实施，单测 / 门禁 / 打包 / release 真机验收（p1 / p2 / p3）全过。**

- **产品改动**：新增 `src-tauri/ui/components/remote-remove-failures-dialog.slint`（面板 560×440，恰好 3 个 `TouchArea`：遮罩 / 面板吞点击 / 「知道了」；`Flickable` 限高 300px；`models.slint` 新增 `RemoteRemoveFailureItem`）；`app-shell.slint` 新增 `remote-remove-failures` / `remote-remove-failures-removed` / `remote-remove-failures-open`、回调 `remote-remove-failures-dismissed`、窗口层挂载（`RemoteHostkeyDialog` 之后）、Esc 分支（hostkey 之后 conflict 之前）；`native_ui.rs` 新增 `removal_failure_rows`、`finish_remote_write` 部分失败分支设模型并打开对话框（保留逐条 `eprintln!` 与 warning toast、照旧重载）、`on_remote_remove_failures_dismissed` 关面板并清空清单（不动 toast）、单测 `a_partial_removal_lists_every_failure_for_the_ui`。
- **门禁同步**：`scripts/verify-slint-ui.mjs` 加入新文件（`REQUIRED_FILES`）；`scripts/__tests__/scrim-coverage.test.mjs`（files 34→35、touchareas 97→100、inventory 34→35）；规格 §6.12.4 新增「远程删除部分失败清单」行、§6.12.7 清单插入新行、§6.12.5 新增第 10 条约束。
- **测试与门禁**：`cargo test --lib` = **2170 passed / 1 failed / 7 ignored**（`reports/b170-cargo-test.log`；唯一失败是既有 W-20 偶发 `w20_serial_commit_merge_preserves_all_segment_files`，单跑复测 1 passed / 12.50 s，`reports/b170-w20-rerun.log`；新单测 passed）；`npm run check` 退出码 0（`reports/b170-check.log`：vitest 398 files / 4461 tests ＋ 串行 3 files / 32 tests；`SLINT_UI_OK files=46 components=40 icons=43`；`SCRIM_OK files=35 touchareas=100 shell=13 inventory=35 rail=54 rightEdge=138`；`TOKENS_VERIFY_OK root=81 dark=60 exempt=15 alias=7 slint=7 slintTokens=572`；`ICON_AUDIT total=140 named=119 unnamed=21 known=21 new=0`；`SLIDER_NAMES_OK sliders=10 named=10`）。
- **打包**：`scripts\build-release.cmd` 成功（`reports/b170-build-wrapper.log` EXIT=0；`reports/build-guarded.log` `Finished release profile [optimized] target(s) in 4m 21s`）；新 exe **105,943,552 B** / SHA256 `DFE239A77804639CF0C454326D4D6BA8F737DFCF359B6940ADE18113F68CC2C6`（mtime 2026-12-27 10:06:52）；新安装包 `release\local-builds\FluxFile_5.1.3_x64-setup.exe` **51,960,199 B** / SHA256 `89CDB9C8C030FE418FAAAAD1AC7351A76E8A77171F61BA065C66FAB1DF05AC47`（mtime 2026-12-27 10:06:50）。
- **真机验收（SFTP，三轮全过）**：驱动 `.superpowers/sdd/b170-accept.ps1`、runner `b170-run-accept.ps1`（纯 ASCII）；探针 `b166-probe.ps1` 新增点位 `remote-remove-ok`（844,544）与 `remote-remove-scrim`（150,150）。夹具每轮 `tree/a.txt`、`tree/c.txt`、`tree/sub/b.txt`、`tree/sub/d.txt`、`keep.txt`，占住 `a.txt` 与 `b.txt`；结果 `REMOVE_FAIL /tree/a.txt`、`REMOVE /tree/c.txt`、`REMOVE_FAIL /tree/sub/b.txt`、`REMOVE /tree/sub/d.txt`、结尾 `CMD LIST / (2 entries)`，磁盘剩 `tree/a.txt`、`tree/sub/b.txt`、`keep.txt`（c/d 已删）。**p1**（按「知道了」）`VERDICT p1 ok=True … leftover_log=2 dialog_shot=True crop_shot=True afterdismiss_shot=True dialog_diff=350`；**p2**（Esc）首轮与复跑因探针用表单新建连接（`TextInput` 夺走 `shortcut-scope` 焦点，Esc 到不了 `key-pressed`）失败，改为直写种子连接且不经过表单后 `VERDICT p2 ok=True … dialog_diff=350`（`reports/b170-run3.log`）；**p3**（点遮罩）`VERDICT p3 ok=True … dialog_diff=350`（`reports/b170-run.log`）。每轮 `APP_ERR bytes=200 panics=0`（两条 `remote removal left behind`），每轮与收尾 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`，收尾 `ALIVE=0`、`ACCEPT_DONE`、`ACCEPT_RUNNER_DONE`。截图 `out-p1/b170p1-dlg.png` 肉眼确认标题「删除部分失败」、汇总「已删除 2 项，2 项没删掉。」、两条路径与原因（「远端拒绝了访问：Permission denied」）、按钮「知道了」；`out-p1/b170p1-afterdismiss.png` 显示对话框消失且列表只剩 `tree` 与 `keep.txt`（残留可见）。
- **§6 未验证边界对应结论**：多条失败清单真机已见 2 条；几十条滚动性能、并发第二次 `finish_remote_write` 覆盖清单、长路径换行/省略仍未验证（见 handoff §8）；新发现「经过表单输入后 `shortcut-scope` 失去焦点」的既有现象未修（见 handoff §7 工具坑 1）。
