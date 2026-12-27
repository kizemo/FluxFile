# 批次 176 计划：部分删除失败对话框的三条遗留边界

> 接批次 175 handoff §8 / §9 第 1 项。批次 175 是纯门禁批次（`verify:slint-ui` 第 9 项），无真机项；它 §8 指向的 b170 遗留边界在本批处理。
> 交接文档：`docs/handoff-2026-12-27-fluxfile-b176-remove-failure-boundaries.md`；台账：`docs/open-items-2026-11-24.md` 末尾三行；规格：`docs/ui-parity-spec-slint-rewrite.md` §6.12.5 / §6.12.6。

## 1. 背景

批次 170 把「部分删除失败」的完整清单抬进了窗口层对话框（`src-tauri/ui/components/remote-remove-failures-dialog.slint`，面板 560×440、列表 `Flickable`、`list-height: 300px`、`row-height: 56px`、路径行 `overflow: elide`、原因行 `wrap: word-wrap`），真机 p1–p3 验过按钮 / Esc / 点遮罩关闭。但批次 170 的 handoff §8 明确留了三条没做的边界：

1. **失败清单达到几十条时的滚动性能与面板上限**：面板没有「仅显示前 N 条」的截断，全部行进 `Flickable`；清单变长时是否还能滚、滚动是否可用、面板是否还活着，从未真机点过。
2. **并发第二次 `finish_remote_write` 覆盖清单**：远程页每次写操作各起一个线程（批次 168）。用户在第一次删除的失败对话框还开着时又确认第二次删除，第二次的报告到达后会 `set_remote_remove_failures(...)` **整体替换**模型，于是第一次的失败行连同它的 `removed` 计数一起被丢掉。这是明显 bug。
3. **长路径在窄面板里的换行 / 省略表现**：`overflow: elide` 的路径行与 `wrap: word-wrap` 的原因行，在真实长路径下是什么表现，只有代码阅读、没有真机证据。

## 2. 目标与范围裁决

本批只做上面三条，其余边界（网盘 provider 递归删除、传输进度百分比、其它 DPI、悬停交互）一律不动。

| 项 | 裁决 | 理由 |
| --- | --- | --- |
| 并发覆盖清单 | **按明显 bug 直接修**（用户偏好：根因明确 + 代价可逆 ⇒ 不发问卷） | 修法：新增纯函数 `merge_removal_failures(dialog_open, existing, existing_removed, report)`：对话框未打开时整体替换（保持原行为），已打开时把本次报告的失败行**追加**到现有行并把 `removed` 计数**累加**。不引入「忙碌标志」守卫——那会改变交互语义并牵动多个回调 |
| 面板上限 | **不设「仅显示前 N 条」**，全部行进 `Flickable` | 截断会让用户看不到「还剩多少没删掉」，与摘要里的 `failures.length` 口径不一致；本批只验收「清单更长时仍可滚动、面板仍活着」 |
| 面板尺寸 / 行高 | 预设零改动 | 只有当 p3 截图显示原因行被裁切、读不全时才动 `.slint`，届时需二次打包 |
| 打包 | 必须重打 | 本批改了 Rust（`src-tauri/src/native_ui.rs`），不能复用批次 173 的旧产物 |

## 3. 技术前提

- `run_remote_write` 每写操作一个线程；`finish_remote_write` 的部分失败分支原本直接 `set_remote_remove_failures(...)` 替换 `ModelRc`。
- `on_remote_entry_delete_confirmed` 不设任何忙碌标志 ⇒ 第二次删除随时可发起 ⇒ 并发路径真实存在。
- `remote::remove_tree` 返回 `RemoteRemoveReport{removed, failures}`，`failures[i].message` 是 provider 原文（SFTP 权限拒绝 ⇒ 短文本「远端拒绝了访问：…」），预计原因行 1 行放得下。
- SFTP 夹具服务端 `.superpowers/sdd/b159-sftp-server.py` 的 `remove()` 对被占用的文件重试 20 次 × 50 ms 后报 `REMOVE_FAIL`（≈1 s/个），⇒ 22 个被占文件 ≈ 22 s，删除操作全程阻塞在后台线程里。

## 4. 装置

- 沙箱探针：`.superpowers/sdd/b176-probe.ps1`（由 `.superpowers/sdd/b176-make-probe.mjs` 从 `b172-probe.ps1` 生成，新增 `wheel:<x>,<y>,<delta>` 动作，发 `WM_MOUSEWHEEL=0x020A`）。全程 `PostMessage`，不占前台鼠标键盘；私有桌面 `WinSta0\FluxFileB172`。
- 占位夹具：`.superpowers/sdd/b176-hold-many.py`（`CreateFileW` 不带 `FILE_SHARE_DELETE`，让服务端 `os.remove` 触发 `PermissionError`）。
- 驱动：`.superpowers/sdd/b176-accept.ps1`；runner：`.superpowers/sdd/b176-run-accept.ps1`（安装新 exe → 备份/灌夹具 → 验收 → 恢复真实数据）。
- 连接播种：沿用批次 170 的 `Write-SeedSftp`（直接写 `user-remote-connections.json` / `remote-credentials.json` / `remote-known-hosts.json`），绕开沙箱键入丢标点的问题。

## 5. 三轮设计与判据

| 轮 | 夹具 | 动作 | 判据 |
| --- | --- | --- | --- |
| p1 | `many/` 下 22 个被占文件 + 2 个自由文件 + 根 `keep.txt` | 删 `many` → 等 36 s → 截对话框 → 滚轮下滚两次、上滚一次 | 对话框截图存在；服务端 `REMOVE_FAIL` = 22；app stderr `remote removal left behind` = 22；摘要显示「已删除 2 项，22 项没删掉。」；滚动前后列表区帧差异 > 0（`DIFF … changed=N`）；被占文件仍在、自由文件已删、`keep.txt` 未动 |
| p2 | `d1/` 14 个被占 + `d2/` 2 个被占（两目录） | 先删 `d1` → 1 s 后删 `d2` → 等 30 s | 两批报告都在对话框打开时到达 ⇒ 摘要应为「已删除 2 项，16 项没删掉。」（旧代码只会显示「已删除 1 项，12 项没删掉。」）；`REMOVE_FAIL` = 16；清单行数 = 16 |
| p3 | `long/` 下四层深目录 + 长文件名（被占） | 删 `long` → 等 12 s | 路径行出现省略号、原因行完整可读（截图肉眼核对） |

## 6. 收口义务

- `npm run check`（本批改了 Rust，前端门禁也要全绿留证）。
- 打包走 `scripts/build-release.cmd`（后台、日志重定向到文件、不挂 stdout 管道）。
- 收工更新：规格 §6.12.5 批次 176 证据段 + §6.12.6 对应行；本计划文档；handoff 文档；台账 `docs/open-items-2026-11-24.md` 末尾三行；回答正文给下一轮接力 prompt（只给全路径指针，不复述 handoff 内容）。
- 恢复真实数据必须核对 `RESTORE manifest=47 mismatches=0 … live_files=47 live_bytes=6028041`，顺序「先杀进程 → 再 restore」。

## 7. 执行结果与偏差（2026-12-27 收工时回填）

### 7.1 结论

三轮全过（p1 / p2 / p3），计划里的三条边界全部闭合；产品代码只改了 `src-tauri/src/native_ui.rs`（并发合并），`.slint` 零改动，因此只打了一次包。

| 项 | 结果 |
| --- | --- |
| 门禁 | `npm run check` 退出码 0（`reports/b176-check.log`，21,058 B：vitest 399 files / 4482 tests ＋ 串行 3 files / 32 tests） |
| Rust 单测 | `cargo test --lib a_second_removal_appends` 退出码 0（`reports/b176-cargo-test.log`，12,324 B：1 passed / 0 failed） |
| 打包 | 成功（`reports/build-guarded.log`，258,504 B，5m 45s）；exe 105,978,368 B / SHA256 `C840A1B41F…072BED`；安装包 51,938,266 B / SHA256 `A4D7D77E…A05315` |
| p1 | `ok=True`（22 条失败、滚轮三段帧差 162 / 219 / 134、摘要「已删除 2 项，22 项没删掉。」） |
| p2 | `ok=True`（16 条失败＝14＋2 合并、摘要「已删除 2 项，16 项没删掉。」） |
| p3 | `ok=True`（1 条失败、长路径省略、原因行完整） |
| 收尾 | `ALIVE=0 ACCEPT_DONE ACCEPT_RUNNER_DONE`；`RESTORE manifest=47 mismatches=0 … live_files=47 live_bytes=6028041` |

### 7.2 与计划的偏差

1. **导航到远程页的方式改了**：计划里沿用批次 170 的 `mmove:rail-remote` + `mclick:remote-panel-settings`，实测**左轨悬停面板在纯 `PostMessage` 下根本不弹出**（探路截图 `out-x/b176x-x1-hover.png` 与基线逐字节相同），点击落到本地目录树 ⇒ 应用停在本地页 ⇒ 服务端没有 `CMD AUTH`。改成 `mclick:rail-remote`（直接点云图标切页）后正常。
2. **批次 170 的播种串依赖应用残留状态**：它每轮只恢复一次数据，`p2` 继承了 `p1` 结束时的远程页状态；本批每轮都恢复数据 ⇒ 必须显式切页。
3. **改动作串时漏掉行尾 `+`**：后半段动作串被当成独立语句打印、没进动作列表，症状是探针日志里两次 `remote-page-conn-name` 点击凭空消失。
4. **占位进程与夹具重建的顺序**：每轮必须先 `Stop-Servers` 再 `Build-Fixture`，否则 `Remove-Item` 报文件被占用；python 重定向的 stdout 要用 `FileShare.ReadWrite` 共享读。
5. **面板上限仍是「不设上限」的产品裁决**，本批只验到 22 条 ⇒ 「上百条」的压力轮留到下一批。

### 7.3 收口清单（均已落盘）

- 规格 §6.12.5 批次 176 证据段 ＋ §6.12.6「目录内容的写操作与传输」行。
- handoff `docs/handoff-2026-12-27-fluxfile-b176-remove-failure-boundaries.md`。
- 台账 `docs/open-items-2026-11-24.md` 末尾三行。
- 版本状态：**5.1.3 未升版**；工作区**未提交、未推送、未发布**。
