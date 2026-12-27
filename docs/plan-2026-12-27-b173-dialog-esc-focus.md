# 批次 173 计划：带文本框窗口层对话框 Esc 关闭修复（FocusScope 收键）

- 日期：2026-12-27
- 版本：5.1.3（不升版、不提交、不推送）
- 前置：`docs/handoff-2026-12-27-fluxfile-b172-focus-blocks-sandbox.md` §8（未验证边界）与 §9 第 1 项
- 约束：用户 2026-12-27 新增「软件调试不得占用前台鼠标键盘」⇒ 真机验收继续跑 `CreateDesktop` 隔离沙箱（AGENTS.md §2.8 / §2.11）。

## 1. 目标与根因

1. **现象（本轮沙箱实测）**：4 个带文本框的窗口层对话框——路径 / 默认目录对话框（`ModalDialog`）、远程连接表单（`RemoteConnectionForm`）、远程条目名称对话框（`RemoteNameDialog`）、网络驱动器挂载对话框（`NetworkMountDialog`）——打开后直接按 Esc **不会关闭**，而规格 §6.12.6 表格明确写网络挂载对话框「取消、X、点遮罩或 Esc 关闭」，app-shell 也早就写了 `network-mount-visible` / `remote-form-open` / `remote-name-open` 的 Esc 分支（批次 155/156/165），但实际不生效。
2. **根因**：Slint `process_key_input` 只从**焦点元素沿父链向上**冒泡（`i-slint-core` `window.rs`）。这 4 个对话框打开后会把焦点放进内部 `TextInput`，而 Esc 处理写在窗口层兄弟节点 `shortcut-scope` 的 `key-pressed` 上 ⇒ 输入框持有焦点时事件永远到不了 `shortcut-scope`。规格 §6.9 第 4 条早有结论：「Escape 必须由 `FocusScope` 收：`TextInput` 不处理 Escape ⇒ 键入区包一层 `FocusScope` 才能收到（`combobox.slint:84-129`）」；这 4 个对话框没有照做。
3. **修复**：给这 4 个对话框里的每一个 `TextInput`（共 14 个：1 + 7 + 1 + 5）包一层 `FocusScope`（`focus-on-click: false`，与输入框同尺寸），`key-pressed` 收到 Escape 时调用所属对话框的既有取消回调（`dialog-cancel` / `form-cancel` / `name-cancelled`），其余键 `reject` 继续冒泡。不改 Rust、不改 Vue；取消语义与 X / 取消按钮 / 点遮罩完全一致。

## 2. 范围与不做

- 改 4 个 `.slint` 组件（新增 `.superpowers/sdd/b173-apply-esc.mjs` 一次性脚本，幂等标记 `b173-esc-scope`）。
- 不做：网络驱动器其它边界（盘符留空自动分配、挂载失败错误行字段保留、X/点遮罩关闭已有真机记录）、次级工具栏三按钮、其它 DPI、超时按大小缩放、网盘 OAuth、右引号字形。
- 行为变更说明：批次 149 记录的「默认目录对话框 Esc 不关闭」是同一根因的表现，本批一并修掉，规格里作为已被 173 取代的观察项回写。

## 3. 用例矩阵（4 轮，沙箱，每轮 restore → 种子 → SFTP 夹具 → 探针 → 判据）

原则：**截屏会打断 `TextInput` 键盘焦点**（b156 结论），所以每轮先「开框 → 不截屏 → Esc → 截 Esc 后帧」，随后再开一次截开框帧当「触发确实能开框」的证据，最后点取消关掉。

| 轮 | 对话框 | 动作 | 判据 |
| --- | --- | --- | --- |
| r1 | `dialog-visible`（路径对话框） | `rclick:file-row-0` → `menu-open-path` → `key:escape` → `mshot:pd-esc` → 再开 → `mshot:pd-open` → `dialog-cancel` → `mshot:pd-closed` | `base vs pd-esc` 小（≈回到基线）且 `base vs pd-open` 大（对话框真开过）；Esc 关后焦点归还：`file-row-0` 选中 → `key:escape` 清选中往返 diff>40 |
| r2 | `remote-name-open`（新建目录） | 种子 SFTP + 起服务 → 远程页连上 → `remote-page-newdir` → `key:escape` → `mshot:nd-esc` → 再开 → `mshot:nd-open` → `remote-name-cancel` → `mshot:nd-closed` | `listed vs nd-esc` 小、`listed vs nd-open` 大；服务端日志无 `CMD MKDIR`；服务根无新目录 |
| r3 | `remote-form-open`（远程连接表单） | `rail-remote` → `remote-page-add` → `key:escape` → `mshot:rf-esc` → 再开 → `mshot:rf-open` → `form-cancel` → `mshot:rf-closed` | `base vs rf-esc` 小、`rf-open vs rf-closed` 大；连接表仍只有种子 id、无新增连接 |
| r4 | `network-mount-visible`（网络挂载对话框） | `rail-settings` → `settings-cat-remote` → `net-card-add` → `key:escape` → `mshot:nm-esc` → 再开 → `mshot:nm-open` → `net-mount-cancel` → `mshot:nm-closed` | `base vs nm-esc` 小、`nm-open vs nm-closed` 大；`APP_ERR_BYTES=0`、无 panic |

## 4. 门禁与装置

- 门禁：`npm run check`（含 slint / scrim / ts / lint / vitest / changelog / readme 等）。
- 打包：`scripts/build-release.cmd`（后台、日志重定向文件、不挂 stdout 管道）；新安装包落 `release/local-builds/`。
- 验收装置复用 b172 沙箱探针 `b172-probe.ps1`（`CreateDesktop`、`EnumDesktopWindows`、纯 `PostMessage`、`PrintWindow` 帧 diff），驱动新建 `b173-accept.ps1` + runner `b173-run-accept.ps1`（纯 ASCII，结构从 b172 复制）。
- 收尾：先杀进程 → `.superpowers/sdd/b159-userdata.ps1 -Mode restore`，核对 `manifest=47 mismatches=0 live_bytes=6028041`。

## 5. 判定口径

- `base vs pd-esc` 小：`< 40`；`base vs pd-open` 大：`> 500`。
- `listed vs nd-esc` 小：`< 40`；`listed vs nd-open` 大：`> 500`。
- `base vs rf-esc` 小：`< 80`（远程页本身渲染不同，需按实际基线）；`rf-open vs rf-closed` 大：`> 300`。
- `base vs nm-esc` 小：`< 80`（设置页远程分类渲染不同）；`nm-open vs nm-closed` 大：`> 300`。
- 每轮 `APP_ERR` 无 `panic`、探针含 `WINSTATE`、`DONE`。

## 6. 验收门禁

1. `npm run check` 全绿（0 error / exit 0）。
2. `scripts/build-release.cmd` 成功出新 exe，记录安装包与 exe 的字节数 / SHA256。
3. 4 轮沙箱真机全过 + 焦点归还往返 diff>40。
4. 收尾 `ALIVE=0`、`RESTORE manifest=47 mismatches=0 live_bytes=6028041`、`fluxfile=0`、夹具 python=0。

## 7. 实施结论

- **结果**：4 轮 r1–r4 全过（`reports/b173-run.log`，9,226 B）。逐轮 `VERDICT`：
  - r1 `dialog-visible`：`ok=True pairs=base->pd-open>=500(1798),pd-open->pd-closed>=300(1798),sel->afteresc>=40(131),base->pd-esc<=40(0) err_bytes=0`
  - r2 `remote-name-open`：`ok=True pairs=listed->nd-open>=500(1081),nd-open->nd-closed>=300(1081),listed->nd-esc<=40(0) detail=auth=True list=True mkdir=False extra_dirs=0 tree=True`
  - r3 `remote-form-open`：`ok=True pairs=page->rf-open>=300(586),rf-open->rf-closed>=300(586),page->rf-esc<=40(0) detail=conn_has_seed=True conn_count=1`
  - r4 `network-mount-visible`：`ok=True pairs=page->nm-open>=300(759),nm-open->nm-closed>=300(759),page->nm-esc<=40(0) err_bytes=0`
- **修复前对照**（复用 b172 旧 exe 沙箱实测，`reports/b173-probe1.log` / `reports/b173-probe2.log`）：4 个对话框按 Esc 后都保持打开——路径对话框 `base vs pd-esc changed=1802`、网络挂载 `base vs nm-esc changed=716`、连接表单 `rf-esc vs rf-closed changed=586`、名称对话框 `nd-esc vs nd-closed changed=1079`。
- **产品改动**：4 个 `.slint` 组件（`modal-dialog.slint` 1 处、`remote-connection-form.slint` 7 处、`remote-name-dialog.slint` 1 处、`network-mount-dialog.slint` 5 处 = 14 个 `TextInput` 各包一层 `FocusScope`，Escape 走既有取消回调）；一次性脚本 `.superpowers/sdd/b173-apply-esc.mjs`；不改 Rust / Vue / 门禁。
- **门禁**：`npm run check` 退出码 0（`reports/b173-check.log`，21,054 B：vitest 398 files / 4467 tests ＋ 串行 3 files / 32 tests；`SLINT_UI_OK files=46 components=40 icons=43`、`SCRIM_OK files=35 touchareas=100 shell=13 inventory=35 rail=54 rightEdge=138`）。
- **打包**：`scripts/build-release.cmd` 退出码 0（`Finished \`release\` profile [optimized] target(s) in 4m 30s`）；新 exe `105,905,664 B` / SHA256 `6AA17A5E30D3ECCCF08B329B69A5EB7DF5842160C4296D47FEE598F3803867C3`；新安装包 `release\local-builds\FluxFile_5.1.3_x64-setup.exe` `51,949,791 B` / SHA256 `42BF0462A60048871C71678DA5E576CAA55A936CDADC6784F6A80AE559235FF9`；安装 `INSTALL_EXIT=0`，随后 `INSTALL_FALLBACK=copy-from-target`（安装器未替换 exe，按 runner 兜底拷贝，sha 与 built_sha 一致）。
- **收尾**：每轮与收尾 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`；`ALIVE=0 ACCEPT_DONE ACCEPT_RUNNER_DONE`；`fluxfile=0`、夹具 python=0。
- **文档回写**：`AGENTS.md` §2.8（b172 沙箱模板登记 + 旧模板标注失效 + 5 条沙箱新事实）；规格 §6.12.5 批次 173 证据段 + §6.12.6 焦点行与网络驱动器行；`docs/open-items-2026-11-24.md` 末尾三行；新 handoff `docs/handoff-2026-12-27-fluxfile-b173-dialog-esc-focus.md`。
- **装置 / 证据**：`.superpowers/sdd/b173-apply-esc.mjs`（3,538 B）、`b173-accept.ps1`（13,895 B）、`b173-run-accept.ps1`（3,372 B），复用 `b172-probe.ps1`；证据 `_acceptance/b173-dialog-esc/`（59 文件 / 4,950,569 B）；日志 `reports/b173-run.log`、`b173r1..r4.log`、`b173-check.log`、`b173-probe1/2.log`、`build-guarded.log`、`b173-build-wrapper.log`。
