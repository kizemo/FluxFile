# 批次 171 计划：表单输入后 `shortcut-scope` 焦点丢失修复

- 创建：2026-12-27
- 状态：**已实施并真机验收通过（2026-12-27）**
- 上游：`docs/handoff-2026-12-27-fluxfile-b170-remove-failures-ui.md` §7 工具坑 1、§8、§9 第 1 项（推荐）
- 前置批次：b170（远程递归删除「部分失败清单」抬进原生界面）

## 1. 背景（为什么做）

批次 170 真机验收 p2 暴露：探针先用表单新建 SFTP 连接（点击 `TextInput` 并输入），表单关闭后 Esc 到不了应用外壳的 `key-pressed`（PostMessage `key:escape` 与 SendInput `realkey:escape` 都得到 `dialog_diff=0`）。根因：`app-shell.slint` 的键盘快捷键挂在 `shortcut-scope := FocusScope`（L1565），初始焦点靠 Window 的 `forward-focus: shortcut-scope` 给到；带文本输入的窗口层对话框（`modal-dialog`、`remote-connection-form`、`remote-name-dialog`、`network-mount-dialog`）打开时把焦点抢到自己的输入框，关闭时没有归还 ⇒ `shortcut-scope` 的 `key-pressed` 失活，Esc / F5 / Backspace / Alt+方向 / Ctrl+A 等快捷键全部失效。

这是既有现象（非 b170 引入），但真实使用里「在表单存一次连接，随后快捷键全死」影响面大，b170 handoff §9 把它列为推荐项。

## 2. 目标

关闭带文本输入的窗口层对话框时把焦点还给 `shortcut-scope`；打开不带文本输入的窗口层对话框时把焦点主动交给 `shortcut-scope`（保证 Esc 在这些模态上可用）。不重构焦点层级、改动最小可逆；补静态门禁与 release 真机用例（表单新建连接 → 递归删除部分失败 → Esc 关闭失败清单）。

## 3. 设计（定稿）

### 3.1 `src-tauri/ui/app-shell.slint`

`shortcut-scope`（L1565）之后（L1682–1733）新增 9 个 `changed` 焦点块：

- **关闭时归还**（`if (!root.<prop>) { shortcut-scope.focus(); }`）：`dialog-visible`（L1689）、`remote-form-open`（L1694）、`remote-name-open`（L1699）、`network-mount-visible`（L1704）—— 这 4 个对话框打开时会把焦点放进自己的文本输入框，关闭时必须还。
- **打开时给焦点**（`if (root.<prop>) { shortcut-scope.focus(); }`）：`remote-remove-failures-open`（L1709）、`remote-hostkey-open`（L1714）、`remote-conflict-open`（L1719）、`remote-delete-open`（L1724）、`remote-entry-delete-open`（L1729）—— 这 5 个对话框没有文本输入框，打开时主动把焦点给 key scope，保证 Esc 可用。

Escape 分支顺序（L1578–L1622）不改：`network-mount-visible` → `remote-hostkey-open` → `remote-remove-failures-open` → `remote-conflict-open` → `remote-name-open` → `remote-entry-delete-open` → `remote-delete-open` → `remote-form-open` → 悬停面板 → `clear_selection` / F5 / Backspace / Alt+方向 / Ctrl+A。

### 3.2 门禁 `scripts/verify-slint-ui.mjs`

第 8 项（L192–226）：「每个窗口层对话框把焦点还给 key scope」。

- `FOCUS_RETURN_ON_CLOSE = ['dialog-visible', 'remote-form-open', 'remote-name-open', 'network-mount-visible']`
- `FOCUS_ON_OPEN = ['remote-remove-failures-open', 'remote-hostkey-open', 'remote-conflict-open', 'remote-delete-open', 'remote-entry-delete-open']`
- 用正则 `/changed\s+([a-z0-9-]+)\s*=>\s*\{([\s\S]*?)\n\s{4}\}/g` 收集 `changed` 块，逐项断言块内同时出现 `shortcut-scope.focus()` 与 `!root.<name>`（关闭归还）或 `if (root.<name>)`（打开给焦点），缺一即 `SLINT_UI_FAIL`。

### 3.3 真机用例（release）

复用 b170 装置：驱动 `.superpowers/sdd/b171-accept.ps1`（参数化三轮 p1 / p2 / p3）、runner `.superpowers/sdd/b171-run-accept.ps1`；夹具 `.superpowers/sdd/b159-sftp-server.py`（端口 2222）＋ `.superpowers/sdd/b168-hold-open.py`（同时占住 `tree/a.txt` 与 `tree/sub/b.txt` 制造 2 条失败）。三轮：

- p1：表单新建连接（`Seed=$false`）→ 递归删除部分失败 → PostMessage `key:escape` 关闭失败清单（即 b170 失败的路径）。
- p2：表单新建连接 → 递归删除部分失败 → SendInput `realkey:escape`（真实键盘路径）。
- p3：直写种子连接（`Seed=$true`）→ 递归删除部分失败 → PostMessage Esc（回归对照，确认改动未破坏 b170 已有行为）。

判据：每轮 `VERDICT ok=True`、`dialog_diff > 0`、`leftover_log=2`、`APP_ERR` 200 B / panics=0；每轮与收尾 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`，收尾 `ALIVE=0`、`ACCEPT_DONE`、`ACCEPT_RUNNER_DONE`。

## 4. 验证步骤（实施后按序跑）

1. `scripts\build-release.cmd cargo-test F:\soft\00selfmade\FluxFile\reports\b171-cargo-test.log`（日志参数必须是绝对路径，脚本先 `cd src-tauri`）—— 目标全绿。
2. `npm run check`（后台 `> reports\b171-check.log 2>&1`，一条跑完；重点看 `SLINT_UI_OK` 数字与新增第 8 项通过）。
3. `cmd /c "scripts\build-release.cmd > reports\b171-build-wrapper.log 2>&1"` 后台打包（不挂 stdout 管道）；回读 exe 与安装包字节数 / SHA256。
4. release 真机验收 p1 / p2 / p3：杀进程 → 安装 → 备份检查 → 灌夹具 → 验收 → **先杀进程再 restore** → 核对 manifest / live_bytes / 进程归零。
5. 回写：本计划 §7、新建 handoff、规格 §6.12.5 第 11 条与批次 171 证据段、§6.12.6 边界行、open-items 末尾 b171 三行。

## 5. 已敲定的取舍

- **不重构焦点层级**：不把整窗内容包进持久 `FocusScope`（会让输入时快捷键误触发），也不给所有控件加 `focus-on-click`；只在模态开关的 `changed` 里显式 `shortcut-scope.focus()`。
- **关闭时归还 vs 打开时给焦点**：有文本输入的对话框在**关闭**时还（打开时焦点本就要给输入框）；无文本输入的对话框在**打开**时给（保证 Esc 可用）。
- **回归约束进门禁**：Slint 焦点行为无法在 Rust 侧单测，改为 `verify-slint-ui.mjs` 第 8 项静态断言（随 `npm run check` 默认执行）。
- **不改版本号 / 不提交 / 不推送**（与 b170 一致）。

## 6. 未验证边界

- 其余 7 个 `changed` 块（`dialog-visible`、`remote-name-open`、`network-mount-visible`、`remote-hostkey-open`、`remote-conflict-open`、`remote-delete-open`、`remote-entry-delete-open`）仅有门禁静态断言与编译保证，未逐项真机点验（本轮真机验的是 `remote-form-open` 关闭 + `remote-remove-failures-open` 打开两条路径）。
- 表单 / 模态打开期间 `shortcut-scope` 是否误触发快捷键未做专项真机验（打开期间焦点在输入框，理论上不会冒泡到 key scope）。
- 其它 DPI 未验（仍为本机缩放 ×1.75）。
- b170 遗留边界照旧：几十条失败滚动性能、并发第二次 `finish_remote_write` 覆盖清单、长路径换行 / 省略。
- 确认框右引号缺字形观察项（b169）未定位。

## 7. 实施结论（2026-12-27）

**已按 §3 全部实施，门禁 / cargo test / 打包 / release 真机验收 p1 / p2 / p3 全过。**

- **产品改动**：`src-tauri/ui/app-shell.slint` L1682–1733 新增 9 个 `changed` 焦点块（关闭归还：`dialog-visible` L1689、`remote-form-open` L1694、`remote-name-open` L1699、`network-mount-visible` L1704；打开给焦点：`remote-remove-failures-open` L1709、`remote-hostkey-open` L1714、`remote-conflict-open` L1719、`remote-delete-open` L1724、`remote-entry-delete-open` L1729）；`shortcut-scope` 仍在 L1565，Escape 分支顺序（L1578–L1622）未动。
- **门禁同步**：`scripts/verify-slint-ui.mjs` 新增第 8 项（L192–226，`FOCUS_RETURN_ON_CLOSE` 4 项 / `FOCUS_ON_OPEN` 5 项静态断言）；`npm run verify:slint-ui` 输出 `SLINT_UI_OK files=46 components=40 icons=43`。
- **测试与门禁**：`cargo test`（`reports/b171-cargo-test.log`，201,257 B）退出码 0：`running 2178 tests` / `test result: ok. 2171 passed; 0 failed; 7 ignored; 0 measured; 0 filtered out; finished in 27.29s`；wrapper `reports/b171-cargo-test-wrapper.log`（327 B）记 `[build] cargo test exit code: 0`。`npm run check` 退出码 0（`reports/b171-check.log`，20,738 B）：vitest 398 files / 4462 tests（368.67 s）＋ 串行 3 files / 32 tests（38.65 s）；`SLINT_TOKENS_OK themes=7 fields=98 default=afm-soft-light`、`SLINT_ICONS_OK icons=44`、`TOKENS_VERIFY_OK root=81 dark=60 exempt=15 alias=7 slint=7 slintTokens=572`、`ICON_AUDIT total=140 named=119 unnamed=21 known=21 new=0`、`SLIDER_NAMES_OK sliders=10 named=10`、`SLINT_UI_OK files=46 components=40 icons=43`、`SCRIM_OK files=35 touchareas=100 shell=13 inventory=35 rail=54 rightEdge=138`；verify-changelog / verify:readme / verify:changelog-language / verify:commit-subject-language 均通过。
- **打包**（`scripts\build-release.cmd` 后台、无 stdout 管道）：`reports/b171-build-guarded.log`（258,538 B）含 `Finished \`release\` profile [optimized] target(s) in 5m 33s`、NSIS `FluxFile_5.1.3_x64-setup.exe (49.55 MiB)`、`[publish-bundle] 已发布到 release/`；新 exe `src-tauri\target\release\fluxfile.exe` **105,950,720 B** / SHA256 `5C4DA1C1245E1E59753CB8B7FE3F7B936274393B426BF621E62A27A19589C3AB`（mtime 2026-12-27 10:39:00）；新安装包 `release\local-builds\FluxFile_5.1.3_x64-setup.exe` **51,953,822 B** / SHA256 `0723D0967CA44225100371D1291421061B3FABF8E644833FD06350105639D1D3`（mtime 2026-12-27 10:38:59）。
- **真机验收（SFTP，三轮全过）**：runner 日志 `reports/b171-run.log`（12,705 B）、`reports/b171-run.err.log`（0 B）；桌面 `Default`、session 1 Active console；`INSTALL_EXIT=0`、`INSTALL_FALLBACK=copy-from-target sha=5C4DA1C1…`、`EXE_BYTES=105950720 sha=5C4DA1C1245E1E59753CB8B7FE3F7B936274393B426BF621E62A27A19589C3AB built_sha=同`、`PHASE accept tags=p1,p2,p3`。三轮 `VERDICT ok=True` 且 `dialog_diff=350`（`DIFF dialog vs afterdismiss rect=360,140,920,580 step=16 samples=980 changed=350 mean=38.11 max=650`）、`leftover_log=2`、`APP_ERR b171pN bytes=200 panics=0`（两条 `[native-ui] remote removal left behind`）；p1 表单路径 + PostMessage Esc、p2 表单路径 + SendInput Esc、p3 种子连接 + PostMessage Esc 回归对照；逐轮探针日志 `reports/b171p1.log`（5,712 B）、`b171p2.log`（5,711 B）、`b171p3.log`（2,780 B）。截图肉眼核对 `_acceptance/b171-shortcut-focus/out-p1/b171p1-dlg.png`（标题「删除部分失败」、汇总「已删除 2 项，2 项没删掉。」、两条路径 `/tree/a.txt` 与 `/tree/sub/b.txt`（原因均为「远端拒绝了访问：Permission denied」）、按钮「知道了」）与 `out-p1/b171p1-afterdismiss.png`（对话框消失，远程页只剩 `tree` 与 `keep.txt`）。每轮与收尾 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`，收尾 `ALIVE=0`、`ACCEPT_DONE`、`ACCEPT_RUNNER_DONE`，夹具 python 进程归零。
