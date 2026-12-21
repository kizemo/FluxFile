# 批次 104 handoff — 归档内条目「解压到…」补验 rar / tar.bz2 / tar.xz 与目录选择框取消路径

- 日期：2026-12-21（00:0x–00:12）
- 上一棒：`docs/handoff-2026-12-20-fluxfile-b103-gate-build-and-extract-to-accept.md`
- 依据：`docs/handoff-2026-12-20-fluxfile-b103-gate-build-and-extract-to-accept.md` §6 第 3 项（可选补验：rar / tar.bz2 / tar.xz 各一轮 + 取消对话框路径）
- 范围：纯真机验收批次，**无产品代码改动**、未新增 IPC / 权限、不改 UI 文案与语言包、不升版本号（仍 5.1.3）、不发布、未提交。复用批次 103 release 产物 `src-tauri\target\release\fluxfile.exe`（90,705,408 B，2026-12-20 22:09:46，sha256 `3B0222219602DB99F3050F2E605C7E07EF9557158B7463A9347742AC09D111B3`）。
- 状态：**4 个用例（rar / tarbz2 / tarxz / cancel）全部 `DRIVE_DONE=1`、`EXIT=0`；每例末先杀进程再 restore，`RESTORED ok=47 bad=0 total=47`、`AFTER_BYTES=4381817`；收口 `FLUXFILE_PROC=0`。b100–b104 工作区改动仍未提交（`DIRTY=44`，HEAD `a22f4168`）。**

## 1. 本轮事

| 阶段 | 结果 | 说明 |
|---|---|---|
| 验收前状态核查 | 发现安装版在跑、旧快照已过期 | 安装版 `D:\Program Files\FluxFile\fluxfile.exe`（PID 481196，23:13:30 启动）在跑；实时 user-data 为 47 文件 / **4,381,817 B**，b100 旧快照（22:19）是 4,385,578 B（b100 之后有文件变化，`user-extensions.json` 约每 30 s 刷新） |
| 结束安装版进程 | `Stop-Process -Name fluxfile -Force`，`LEFT=0` | 为一致快照，同时告知用户：安装版未自动重启 |
| b104 新鲜快照 | `SNAPSHOT files=47 bytes=4381817 dir=.superpowers\sdd\b104-userdata-snapshot` | `manifest.json` 10,152 B；用新脚本 `.superpowers\sdd\b104-userdata.ps1`，不覆盖/不复用 b100 旧快照 |
| 驱动脚本 | 新建 `.superpowers\sdd\b104-drive.ps1` + `.superpowers\sdd\b104-accept.ps1` | `b104-accept.ps1` 从 `b103-accept.ps1` 复制，新增 `DialogWinCancel` 模式（EnumChildWindows 定位 `Button id=2`「取消」并真实点击）；`-notin` 收口检查列表加入 `DialogWinCancel` |
| 用例 rar | 通过（00:08:06–00:09:04，`EXIT=0`） | 见 §2 |
| 用例 tarbz2 / tarxz | 通过（00:09:19–00:10:16 / 00:10:17–00:11:13，`EXIT=0`） | 见 §2 |
| 用例 cancel | 通过（00:11:14–00:12:15，`EXIT=0`） | 见 §3 |
| 用户数据恢复 | 全部 `ok=47 bad=0` | 末次 restore 00:12:15：`RESTORED ok=47 bad=0 total=47`、`AFTER_FILES=47`、`AFTER_BYTES=4381817`；收口 `FLUXFILE_PROC=0` |
| 提交 / 推送 / 发版 | 未做 | 由用户决定；工作区 `DIRTY=44`（b100–b103 改动 + 本轮 docs 改动） |

## 2. 三格式「解压到…」真机验收（`_acceptance\b104\`）

流程（与 b103 相同）：`b104-userdata.ps1 -Mode restore` → 前置检查 Default 桌面（`INPUT_DESKTOP=ok=True name=Default`）→ 启动 release exe（参数=夹具目录）→ 双击归档 → 选 `docs` → 右键 → InvokePattern 调用「解压到…」→ `#32770`「选择解压目标文件夹」→ Win32 `Edit id=1152` 写目标目录 + 真实点击 `Button id=1`「选择文件夹」→ 落盘校验 → 截图 → 杀进程 → restore。

| 用例 | 夹具 / 选区 | 目标目录 | 落盘结果 |
|---|---|---|---|
| `rar`（00:08:06–00:09:04） | `C:\Users\Duanyi\b99-fixture\sample.rar`（43,613 B，自造 RAR5 stored），选 `docs` | `C:\Users\Duanyi\b102-extract-out\b104-rar-000809` | `docs\readme.txt` **70 B**，sha256 `90D48CD3EF9324BDF8EFF175CC79C59E93838627AB3B0B4AD83CD039D17F7243`；`TOTAL_FILES=1`；`ABSENT_OK=True`（`images` 未出现） |
| `tarbz2`（00:09:19–00:10:16） | `C:\Users\Duanyi\b99-fixture\sample.tar.bz2`（18,590 B），选 `docs` | `C:\Users\Duanyi\b102-extract-out\b104-tarbz2-000921` | 同上（70 B，同 sha256，1 文件，`images` 未出现） |
| `tarxz`（00:10:17–00:11:13） | `C:\Users\Duanyi\b99-fixture\sample.tar.xz`（17,280 B），选 `docs` | `C:\Users\Duanyi\b102-extract-out\b104-tarxz-001019` | 同上（70 B，同 sha256，1 文件，`images` 未出现） |

三例共同标志位（全部 True）：`READY / OPEN_ARCHIVE / ROOT_HAS_FIRST / MENU_TARGET_FOUND / MENU_INVOKED / AFTER_WIN_HAS_DIALOG / DIALOG_FOUND / EDIT_SET_OK / BTN_CHOSEN / BTN_CLICKED / DIALOG_CLOSED / FILE0_OK / FILE0_SHA_MATCH / TOTAL_FILES_OK / ABSENT_OK`；`MENU_TARGET_DISABLED=False`；菜单项 `解压到…`（InvokePattern）位置 `center=1294,510`（rar/tarbz2/tarxz 一致）；`DIALOG_FOUND hwnd=… class=#32770 title=选择解压目标文件夹`；`BTN_CHOSEN class=Button id=1 text=[选择文件夹]`。每例 `FINAL_RESTORE_OK=True`、`DRIVE_DONE=1`。

## 3. 目录选择框「取消」路径真机验收（用例 `cancel`，00:11:14–00:12:15）

- 夹具：`C:\Users\Duanyi\b100-fixture\search.zip`，选 `docs`，目标目录 `C:\Users\Duanyi\b102-extract-out\b104-cancel-001116`（预建空目录）。
- 流程：restore → 启动 release exe → 双击 `search.zip` → `docs` 选中 → 右键 →「解压到…」→ 出现 `#32770`「选择解压目标文件夹」（hwnd=42013160，pid=672740，rect=0,0,1920,1080）→ `DialogWinCancel` 模式 `EnumChildWindows` 44 个子窗口，选中 `Button id=2 text=[取消]`（hwnd=591450，vis=True，rect=1722,992,154x46）→ `ClickCenterOf` 真实鼠标点击 `(1799,1015)`，`events=4`。
- 标志位（全部 True）：`DIALOG_FOUND / CANCEL_CHOSEN / CANCEL_CLICKED / DIALOG_CLOSED / NO_DIALOG_WINDOW / TARGET_EMPTY / TOTAL_FILES=0 / STILL_HAS_DOCS`。其中 `NO_DIALOG_WINDOW=True` 指点击后 `ListWindows` 不再出现 `class=#32770`；`TOTAL_FILES=0` 确认目标目录仍为空（未解压任何文件）；`STILL_HAS_DOCS=True` 确认退出对话框后仍停留在归档视图 `search.zip`、`docs` 仍可见可选（截图 `screen-after-b104-cancel-02-dialog.png` 可见归档根 `docs/images/nested/hidden_note.txt/visible_marker.txt`、`docs` 选中、无对话框、无报错提示）。
- 观察（非缺陷）：`#32770` 目录选择框会记住上一次确认的目录——本次地址栏显示 `C:\Users\Duanyi\b102-extract-out\b104-tarxz-001019`（上一个用例 tarxz 的目标目录），对话框「文件夹:」编辑框初值为空（`CHILD class=Edit id=1152 text=[]`）。取消后目标目录 `b104-cancel-001116` 未被写入。
- 收口：`FINAL_RESTORE_OK=True`、`DRIVE_DONE=1`。

## 4. 用户数据快照与恢复

- **为何另建快照**：b100 旧快照采于 2026-12-20 22:19（47 文件 / 4,385,578 B），而 22:20 之后用户长期开着安装版 FluxFile（约每 30 s 写一次 `user-extensions.json`），实时 user-data 为 47 文件 / 4,381,817 B。若用 `b100-userdata.ps1` 的 restore 会把 user-data 覆盖回 22:19 旧内容 ⇒ 本轮改为结束 fluxfile 进程后新建 `.superpowers\sdd\b104-userdata-snapshot`（47 文件 / 4,381,817 B + `manifest.json` 10,152 B）。
- b104 用户数据脚本 `.superpowers\sdd\b104-userdata.ps1`：`-Mode snapshot` 写 b104 快照目录（已存在则抛错），`-Mode restore` 先杀 fluxfile、删除快照之外的额外文件、逐文件 Copy + sha256 核对，日志落 `reports\b104-restore.log`。
- 每用例末 restore 均 `RESTORED ok=47 bad=0 total=47`（4 个用例 × 前/后各一次，共 8 条 restore 行）；末次日志：`RESTORED ok=47 bad=0 total=47` / `AFTER_FILES=47` / `AFTER_BYTES=4381817` / `TIME=2026-12-21 00:12:15`。
- 收口独立核对：`Get-Process fluxfile` 为空（`FLUXFILE_PROC=0`）；`C:\Users\Duanyi\AppData\Roaming\com.fluxfile.app\user-data` 递归 47 文件 / 4,381,817 B，与快照 / manifest 一致。

## 5. 诚实边界 / 未覆盖

1. 未提交、未推送、未升版本号（仍 5.1.3）、未发布；b100–b103 产品改动仍在工作区（`DIRTY=44`，HEAD `a22f4168`），目录中另有本轮 docs 改动（本 handoff + `docs/open-items-2026-11-24.md`）。
2. 未改产品代码，未重跑 `npm run check`（本轮只新增 `.superpowers/sdd` 脚本（gitignore 忽略）、验收日志/截图（gitignore 忽略）与 docs）。若提交，提交前需跑 `npm run check`（`verify:readme` / `verify:changelog-language` / `verify:commit-subject-language` 已并入）。
3. b100 §5 第 3 项剩余仍未做：状态中心进度条全局计数 / 取消、合并模式走查、shell 引擎删除界面；W-22 历史占位键（用户此前已裁决不做语言遗留项）；flaky 观察；SMB 压缩协商需真实共享（本机仅 `IPC$`）；winget 上游 PR #506020 仍 open（等外部）。
4. 未在验收后删除目标目录：`C:\Users\Duanyi\b102-extract-out\` 下保留本轮 4 个目录 `b104-rar-000809`、`b104-tarbz2-000921`、`b104-tarxz-001019`、`b104-cancel-001116`（前三个各 1 文件 70 B，cancel 为空）。
5. 验收开始时结束的用户安装版 `D:\Program Files\FluxFile\fluxfile.exe`（PID 481196，23:13:30 启动）**未自动重启**，用户可自行重新打开；其数据未被夹具污染（用户数据恢复为原实时内容 47 文件 / 4,381,817 B）。
6. 「解压到…」目前真机覆盖格式：zip（docs / 多选）、tar.gz、7z、rar、tar.bz2、tar.xz；`sample.tar`（纯 tar）与嵌套 `.zip` 条目（设计上不触发「解压到…」）未单独验；同名文件覆盖行为、目录选择框「新建文件夹」路径未验。

## 6. 下一步建议

1. 向用户确认提交 / 推送 / 发版节奏（b100–b104 全部改动都在工作区，44 项未提交；提交标题须英文；提交前跑 `npm run check`）。
2. b100 §5 第 3 项剩余（进度条全局计数与取消、合并模式走查、shell 引擎删除界面）——需 release 产物 + 用户数据备份恢复流程，按 b104 的 `b104-userdata.ps1` / `b104-drive.ps1` 套路做。
3. 可选补验：`sample.tar` 的「解压到…」；目标目录同名文件覆盖行为；目录选择框「新建文件夹」路径。
4. SMB 压缩协商（需真实共享）与 winget 上游 PR（外部）继续挂起。

## 7. 本轮工具坑

1. **旧快照会悄悄过期**：`b100-userdata.ps1 -Mode snapshot` 语义是「目录已存在就抛错」，而 `-Mode restore` 会用旧快照**覆盖**当前 user-data。本轮实测 22:19 旧快照 4,385,578 B 与实时 4,381,817 B 已不一致（安装版在跑时 `user-extensions.json` 每约 30 s 刷新）。⇒ 每批验收前先 `Stop-Process -Name fluxfile -Force`，再用当批专属 `bNNN-userdata.ps1` 新建快照；`restore` 日志要逐次回读 `RESTORED ok=.. bad=0` 与 `AFTER_BYTES` 是否等于当批快照。
2. **取消路径点在 `Button id=2`**：`#32770` 目录框底部「取消」为 `class=Button id=2 text=[取消]`（本次 `rect=1722,992,154x46`，物理像素中心 `1799,1015`）；`EnumChildWindows` 清单里 `id=1` 是「选择文件夹」、`id=2` 是「取消」、`id=1152` 是「文件夹:」编辑框。`DialogWinCancel` 模式用 `ClickCenterOf` 真实点击，`events=4` 正常。
3. **目录框会记忆上次目标目录**：取消用例打开对话框时地址栏显示上一个用例（tarxz）的目标目录，但「文件夹:」编辑框仍为空；这属于系统对话框行为，不是产品缺陷。取消后业务侧无任何落盘、无提示（截图确认）。
4. **复制 b103-accept.ps1 时内部 C# 类名仍为 `b103`**（`b104-accept.ps1` 未改名），不影响运行；`b104-accept.ps1` 末尾 `-notin` 白名单已加入 `DialogWinCancel`，否则会被判 `UNEXPECTED`。
5. **3 用例串跑耗时约 2 分钟**（tarbz2 00:09:19–00:10:16、tarxz 00:10:17–00:11:13、cancel 00:11:14–00:12:15），适合一条后台命令 `foreach ($c in @('tarbz2','tarxz','cancel')) { pwsh -NoProfile -File …\b104-drive.ps1 -CaseName $c *> reports\b104-run-$c.out }`，输出重定向到文件再 `Select-String` 取标志位。
6. 验收脚本日志里 `EDIT_SET ok=True value=[]` 的 `value=[]` 是 `GetWindowTextW` 立即回读为空（与 b103 记录一致），点击确认后生效，不是写入失败。

## 8. 证据索引

| 类别 | 路径 |
|---|---|
| 上一棒交接 | `docs/handoff-2026-12-20-fluxfile-b103-gate-build-and-extract-to-accept.md` |
| 本交接 | `docs/handoff-2026-12-21-fluxfile-b104-extract-extra-formats-and-cancel.md` |
| 验收驱动 | `.superpowers\sdd\b104-drive.ps1`、`.superpowers\sdd\b104-accept.ps1`（新增 `DialogWinCancel` 模式）、`.superpowers\sdd\b104-userdata.ps1` |
| 用户数据快照 | `.superpowers\sdd\b104-userdata-snapshot\`（47 文件 / 4,381,817 B）、`manifest.json`（10,152 B） |
| 验收日志 | `reports\b104-drive-rar.log`、`reports\b104-drive-tarbz2.log`、`reports\b104-drive-tarxz.log`、`reports\b104-drive-cancel.log`、`reports\b104-run-{tarbz2,tarxz,cancel}.out`、`reports\b104-restore.log` |
| 验收截图 / 交互日志 | `_acceptance\b104\` 29 个文件（每例 `b104-<case>-00-root.png`、`pre-b104-<case>-01-menu.png`、`pw-b104-<case>-01-menu.png`、`screen-b104-<case>-01-menu.png`、`screen-b104-<case>-02-dialog.png`、`screen-after-b104-<case>-02-dialog.png`、`b104-<case>-03-done.png`；`b104-accept.log` 141,275 B） |
| 解出产物 | `C:\Users\Duanyi\b102-extract-out\b104-rar-000809`、`b104-tarbz2-000921`、`b104-tarxz-001019`（各 `docs\readme.txt` 70 B）、`b104-cancel-001116`（空） |
| release 产物 | `src-tauri\target\release\fluxfile.exe`（90,705,408 B，2026-12-20 22:09:46，sha256 `3B0222219602DB99F3050F2E605C7E07EF9557158B7463A9347742AC09D111B3`，b103 构建） |
