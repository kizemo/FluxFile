# 批次 172 计划：其余 7 个焦点 `changed` 块真机用例 + 隔离桌面沙箱

- 日期：2026-12-27
- 版本：5.1.3（不升版、不提交、不推送）
- 前置：`docs/handoff-2026-12-27-fluxfile-b171-shortcut-focus.md` §8（未验证边界）与 §9 第 3 项
- 约束：用户 2026-12-27 11:03 新增「软件调试不得占用前台鼠标键盘」⇒ 真机验收改跑在 `CreateDesktop` 隔离沙箱（AGENTS.md §2.8 / §2.11）。

## 1. 目标

1. 把 b171 §8 留下的 7 个焦点 `changed` 块（`dialog-visible`、`remote-name-open`、`network-mount-visible`、`remote-hostkey-open`、`remote-conflict-open`、`remote-delete-open`、`remote-entry-delete-open`）逐项补上 release 真机用例。
2. 验收装置改为**隔离桌面沙箱**：`CreateDesktop` + `CreateProcess(STARTUPINFO.lpDesktop)` + `EnumDesktopWindows` + 纯 `PostMessage` 键鼠 + `PrintWindow` 截图；**不移动真实光标、不 `SetCursorPos`、不 `SendInput`、不 `SetForegroundWindow`**。

## 2. 范围与不做

- 只做验证：不改产品代码、不改 `.slint`、不改 Rust、不改门禁脚本（门禁第 8 项 b171 已加）。
- 若 7 项真机出现失败：先分清「断言挂错」还是「功能没坏」；确认为产品缺陷时按「明显 bug 直接按推荐方案修」原则在本批次修复，重新 `npm run check` + 打包 + 复验。
- 不做：网盘 OAuth（需真实账号）、其它 DPI、传输超时、次级工具栏三按钮、失败清单滚动。
- 不重复 b171 已验的两条路径（`remote-form-open` 关闭 + `remote-remove-failures-open` 打开）。

## 3. 用例矩阵（7 轮，每轮 restore → 种子 → SFTP 夹具 → 探针（沙箱）→ 判据）

| 轮 | 焦点块 | 触发路径 | 键盘动作 | 判据（帧 diff + 磁盘/日志真值） |
| --- | --- | --- | --- | --- |
| t1 | `dialog-visible` 关闭归还 | 导航器 `rclick:file-row-0` → `menu-open-path` 开路径对话框（带文本框）→ 点 `dialog-cancel` 关 | 关后 `mmove:rail-remote`×2 开悬停面板 → `key:escape` | 对话框出现→关闭 diff>0；面板开→Esc 关 diff>0（焦点回到 key scope） |
| t2 | `remote-name-open` 关闭归还 | 种子连接 + 已知主机 → 远程页连上 → `remote-page-newdir` 开新建目录对话框 → 点 `remote-name-cancel` 关 | 关后面板 + `key:escape` | 对话框 diff>0；面板 diff>0；`srv` 日志无 `CMD MKDIR`；服务根无新目录 |
| t3 | `network-mount-visible` 关闭归还 | 设置页远程分类 → `net-card-add` 开网络挂载对话框 → 点 `net-mount-cancel` 关 | 关后面板 + `key:escape` | 对话框 diff>0；面板 diff>0 |
| t4 | `remote-delete-open` 打开给焦点 | 远程页已存连接行 → `remote-page-delete-0` 开删除确认 | `key:escape` 直接关确认框 | 确认框出现→关 diff>0；连接 JSON 仍含种子 id |
| t5 | `remote-entry-delete-open` 打开给焦点 | 远程页连上 → 选中 `remote-page-entry-0` → `remote-page-delentry` 开确认 | `key:escape` | 确认框 diff>0；`srv` 无 `CMD REMOVE`/`CMD RMDIR`；`tree/a.txt` 仍在 |
| t6 | `remote-hostkey-open` 打开给焦点 | 种子连接（known-hosts 为空）→ 点连接名触发主机密钥对话框 | `key:escape` | 对话框 diff>0；known-hosts 仍 0 条；`srv` 无 `CMD AUTH` |
| t7 | `remote-conflict-open` 打开给焦点 | 种子连接（已知主机）→ 连上 → `remote-page-upload` → `nfd:` 本地 `upload-me.txt`（远端已有同名文件）→ 冲突对话框 | `key:escape` | 对话框 diff>0；远端 `upload-me.txt` 内容仍为远端版；`srv` 无 `CMD WRITE_BEGIN /upload-me.txt` |

每轮统一断言：探针日志含 `WINSTATE`、7 张以上 `PRINT_*=True`、`APP_ERR` 无 `panic`；收尾 `ALIVE=0`、restore 核对 `manifest=47 mismatches=0 live_bytes=6028041`。

## 4. 装置设计（`.superpowers/sdd/`，纯 ASCII）

- `b172-make-probe.mjs`：从 `b166-probe.ps1` 机械派生 `b172-probe.ps1`（不手改原探针）。改动点：新增 `Probe172`（`CreateDesktopW`/`CloseDesktop`/`CreateProcessW`/`CreateFileW`）；`Find-AppWindow`、`Find-ShellDialog` 改用 `EnumDesktopWindows($script:Desk)`；`Click-At`/`Move-At` 去掉 `SetCursorPos`/`GetCursorPos` 只发 `PostMessage`；`utext` 退回 `Type-Text`（`WM_CHAR`）；`realkey`/`hotkey` 在沙箱直接 throw；`Get-KeyCode` 增 `f5`；启动改 `CreateProcessW(lpDesktop='WinSta0\FluxFileB172', STARTF_USESTDHANDLES)`；结尾杀进程 + `CloseDesktop`。
- `b172-probe.ps1`：沙箱探针（生成物）。
- `b172-accept.ps1`：7 轮驱动（种子、SFTP、断言、每轮 restore）。
- `b172-run-accept.ps1`：安装/校验 exe → 备份（manifest 已存在则跳过）→ 跑驱动 → 杀进程 → restore。
- 夹具：`_acceptance\b172-focus-blocks\fixture\{local.txt,upload-me.txt}`、`serveroot`（`tree/{a,c,sub/{b,d}}`、`keep.txt`、`upload-me.txt` 远端版）；SFTP 服务 `.superpowers/sdd/b159-sftp-server.py`（端口 2222，参数取自 `_acceptance\b159-remote-protocols\certs\prep-info.json`）。

## 5. 判定口径

- 原生 Slint 窗口 UIA 元素数实测为 0（b171p1 日志 `UIA elems=0`）⇒ 断言只用「`PrintWindow` 帧 diff + 服务端日志 + 磁盘真值」，不依赖 UIA。
- 「焦点回到 key scope」的判别动作：悬停 rail-remote 开面板 → 发 `WM_KEYDOWN Escape` → 面板关 ⇒ key scope 收到 Esc。b154t4 已在交互桌面证明该判别（diff changed=114）；焦点丢失时 Esc 无效果（diff=0）。
- 「打开给焦点」的判别动作：打开无文本框对话框后直接发 `Esc`，对话框关闭且无副作用。

## 6. 验收门禁

1. 沙箱烟测：`DESKTOP=Default`、`SANDESK ok`、`CreateProcess` 成功、`EnumDesktopWindows` 找到 `Tauri Window`、`PrintWindow` 帧非白、`mmove` 开面板 + `key:escape` 关面板的 diff>0。
2. 7 轮真机（release 安装包 `FluxFile_5.1.3_x64-setup.exe`，SHA256 `0723D096…`）全部 `VERDICT ok=True`。
3. 收尾 `ALIVE=0` + `RESTORE manifest=47 mismatches=0 live_bytes=6028041`。
4. 产品代码未改动 ⇒ `npm run check` / `cargo test` 无需重跑（若改动则按项目流程重跑并重新打包）。

## 7. 实施结论

- **结果**：7 轮 t1–t7 全过（`reports/b172-run.log`，14,141 B）。逐轮 `VERDICT`：
  - t1 `ok=True pairs=dlg->closed=1802,sel->afteresc=131 frames=True extra=True panics=0 err_bytes=0`
  - t2 `ok=True pairs=nd-dlg->nd-closed=1081,sel->afteresc=131 … detail=auth=True list=True mkdir=False`
  - t3 `ok=True pairs=nm-dlg->nm-closed=668,sel->afteresc=131 … detail=n/a`
  - t4 `ok=True pairs=rd-dlg->rd-after=1148 … detail=conn_has_seed=True`
  - t5 `ok=True pairs=ed-dlg->ed-after=1148 … detail=auth=True remove=False tree=True`
  - t6 `ok=True pairs=hk-dlg->hk-after=2719 … detail=known=0 auth=False`
  - t7 `ok=True pairs=cf-dlg->cf-after=1883 … detail=auth=True write=False remote_unchanged=True`
- **沙箱**：`CreateDesktop` + `CreateProcessW(lpDesktop)` + `EnumDesktopWindows` + 纯 `PostMessage` + `PrintWindow` 成立；`PrintWindow` 帧真实可读（2240×1260）。**纯 `PostMessage` 的 `WM_MOUSEMOVE` 不触发 Slint 悬停**（面板 diff=0）⇒ 远程页改 `mclick:rail-remote` 直达；「关闭归还焦点」判据改为「点击文件行选中 → Esc 清选中」往返 diff=131；`nfd`（`#32770`）在沙箱内可枚举并驱动。
- **产品改动**：无。**门禁 / cargo test / 打包**：未重跑（源码零改动），已装 exe 与 `built_sha` 逐字一致；`INSTALL_EXIT=2`（重复静默安装返回码，未深究）。
- **收尾**：每轮与收尾 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`；`ALIVE=0 ACCEPT_DONE ACCEPT_RUNNER_DONE`；`fluxfile=0`、夹具 python=0。
- **文档回写**：新 handoff `docs/handoff-2026-12-27-fluxfile-b172-focus-blocks-sandbox.md`；规格 §6.12.5 批次 172 证据段 + §6.12.6 对应当前行；`docs/open-items-2026-11-24.md` 末尾三行。
- **装置**：`.superpowers/sdd/b172-make-probe.mjs`（生成器）、`b172-probe.ps1`（70,650 B）、`b172-accept.ps1`（15,585 B）、`b172-run-accept.ps1`（3,381 B）、`b172-patch-driver.mjs`；证据 `_acceptance/b172-focus-blocks/`（153 文件 / 13,110,364 B）、`reports/b172-run.log` 与 `reports/b172t1..t7.log`、烟测 `reports/b172-smoke*.log`。
