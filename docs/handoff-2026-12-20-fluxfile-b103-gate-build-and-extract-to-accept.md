# 批次 103 handoff — 全量门禁修复 + release 打包 + 归档内条目「解压到…」真机验收

- 日期：2026-12-20（22:03–22:2x）
- 上一棒：`docs/handoff-2026-12-20-fluxfile-b102-b101-accept-and-archive-extract.md`
- 依据：用户指令「按 b102 handoff §7 推进（先过全量门禁再打包真机验收『解压到…』）」
- 范围：① 修 b101/b102 工作区改动的全量门禁失败；② `scripts\build-release.cmd` 重新打包 release 产物；③ 归档内条目右键「解压到…」真机验收（4 用例）。不升版本号（仍 5.1.3）、不发布、未提交。
- 状态：**全量门禁 `CHECK_EXIT=0`；打包 `BUILD_EXIT=0`；4 个真机验收用例全部通过；用户数据恢复 `RESTORED ok=47 bad=0`；b101/b102/b103 改动仍在工作区未提交（`GIT_DIRTY_LINES=43`，HEAD `a22f4168`）。**

## 1. 本轮事

| 阶段 | 结果 | 说明 |
|---|---|---|
| 门禁第 1 轮 | 失败（`CHECK_EXIT=1`，21:50:59） | 仅 ESLint 9 条格式错误（`@stylistic` 对象属性换行规则）：`src/utils/archive-selection-extract.ts` 7 条 + `src/utils/__tests__/archive-selection-extract.test.ts` 2 条；均为 `--fix` 可自动修。日志 `reports/b103-check-try1.log` |
| 门禁修复 | `npx eslint --fix` 对上述 2 文件，退出码 0 | 仅格式改动，无逻辑变化 |
| 门禁第 2 轮 | 通过（`CHECK_EXIT=0`，22:02:29） | `reports/b103-check.log`（20,471 B）。见 §2 |
| 打包 | 通过（`BUILD_EXIT=0`，22:09:47） | `scripts\build-release.cmd`；见 §3 |
| 真机验收 4 用例 | 全部通过 | zipdocs / zipmulti / targz / 7z；见 §4 |
| 用户数据 | 已恢复 | 末次 restore（22:19:04）：`RESTORED ok=47 bad=0 total=47`、`AFTER_FILES=47`、`AFTER_BYTES=4385578`；`PROC_COUNT=0` |
| 提交 / 推送 / 发版 | 未做 | 由用户决定 |

## 2. 全量门禁（`npm run check`，第 2 轮 `CHECK_EXIT=0`，22:02:29）

- `ts`（vue-tsc --build）：通过
- `lint:eslint:check`（`eslint . --max-warnings 0`）：通过（首轮 9 错已修）
- `lint:stylelint:check`：通过
- `test:unit:run`：vitest 主批次 **389 files / 4261 tests passed**；PowerShell 重批次 **3 files / 32 tests passed**
- `verify-changelog` / `verify:readme` / `verify:changelog-language` / `verify:commit-subject-language`：通过
- `verify:sandbox`：`RESULT: VALID (0 violations / 20 patterns)`
- `verify:tokens`：`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`
- `verify:icons` / `verify:sliders`：通过

## 3. 打包（`scripts\build-release.cmd`，`BUILD_EXIT=0`，22:09:47）

- preflight ok：cargo 1.90.0 / rustc 1.90.0（日志 `reports/b103-build-wrapper.log`、`reports/build-guarded.log`）
- vite build 14.40 s；Rust release `Finished ... in 5m 05s`
- release exe：`src-tauri\target\release\fluxfile.exe` **90,705,408 B / 2026-12-20 22:09:46 / sha256 `3B0222219602DB99F3050F2E605C7E07EF9557158B7463A9347742AC09D111B3`**（含 b101 + b102 改动）
- 本地安装包：`release\local-builds\FluxFile_5.1.3_x64-setup.exe` **47,697,447 B / 22:09:45**（`publish-bundle` 未覆盖 `release\FluxFile_5.1.3_x64-setup.exe` 已发布副本）
- 打包前已确认无 `fluxfile.exe` 占用目标目录（当时只有安装版 `D:\Program Files\FluxFile\fluxfile.exe` 在跑，验收 restore 时按流程结束）

## 4. 「解压到…」真机验收（`_acceptance\b103\`，驱动 `.superpowers\sdd\b103-drive.ps1` + helper `.superpowers\sdd\b103-accept.ps1`）

流程（4 个用例相同）：`b100-userdata.ps1 -Mode restore` → 启动 release exe（参数=夹具目录）→ 双击归档 → 选卡片（可 Ctrl 多选）→ 右键 → 菜单出现「解压到…」→ InvokePattern 调用 → 系统目录选择框 `#32770`「选择解压目标文件夹」→ Win32 写入目标目录并点「选择文件夹」→ 落盘校验（字节 + sha256 + 总文件数 + 非选中条目不存在）→ 截图 → 杀进程 → restore。

| 用例 | 夹具 / 选区 | 目标目录 | 结果（全部 True） |
|---|---|---|---|
| `zipdocs`（22:15:25–22:16:18） | `C:\Users\Duanyi\b100-fixture\search.zip`，选 `docs` | `C:\Users\Duanyi\b102-extract-out\zipdocs-221525` | 菜单 7 项含 `解压到…`（enabled=True，InvokePattern）；`docs\readme.txt` **37 B** sha `21A6E6F637165F0EA726B7DC9751C61A738E46949DA03C95AFAE7B6830C80BA5`；`docs\guide.txt` **26 B** sha `A8C6049CED065448E399CA14CD72FCD1F430B8F63DCC460AF73511AB620943B6`；`TOTAL_FILES=2`、`ABSENT_OK=True`（`visible_marker.txt` / `images` / `nested` / `.hidden_note.txt` 未出现） |
| `zipmulti`（22:16:20–22:17:14） | 同 `search.zip`，Ctrl 多选 `docs` + `visible_marker.txt` | `…\b102-extract-out\zipmulti-221620` | 3 个文件：`docs\readme.txt` 37 B、`docs\guide.txt` 26 B、`visible_marker.txt` **15 B** sha `A8DAD1EB8952837937DF2367613D0CBC1F24205ACD1ED0215A12A3F7545B51E0`；`TOTAL_FILES=3`、`ABSENT_OK=True`（`images` / `nested` / `.hidden_note.txt` 未出现）；`CTRL_MULTI_CLICK_DONE` 命中 |
| `targz`（22:17:17–22:18:09） | `C:\Users\Duanyi\b100-fixture\sample.tar.gz`，选 `docs` | `…\b102-extract-out\targz-221717` | `docs\readme.txt` **34 B** sha `31B7D5DB75DBEC81ECBDBD8AA6301374CE2E1D4354AEE048C5C5A8BBA4E3B6DD`；`TOTAL_FILES=1`、`ABSENT_OK=True`（`nested` 未出现） |
| `7z`（22:18:12–22:19:04） | `C:\Users\Duanyi\b99-fixture\sample.7z`（solid `-ms=on`），选 `docs` | `…\b102-extract-out\7z-221812` | `docs\readme.txt` **70 B** sha `90D48CD3EF9324BDF8EFF175CC79C59E93838627AB3B0B4AD83CD039D17F7243`；`TOTAL_FILES=1`、`ABSENT_OK=True`（`images` 未出现） |

每用例公共标志位：`READY / OPEN_ARCHIVE / ROOT_HAS_FIRST / MENU_TARGET_FOUND / MENU_INVOKED / AFTER_WIN_HAS_DIALOG / DIALOG_FOUND / EDIT_SET_OK / BTN_CHOSEN / BTN_CLICKED / DIALOG_CLOSED` 全 True；`MENU_TARGET_DISABLED=False`。
另有 live 探针一轮（22:14:50–22:14:54）：`zipdocs-live-221450` 落盘 2 文件、字节/sha 同上（`reports/b103-live-zipdocs.txt`）。

截图证据（`_acceptance\b103\`，35 个文件）：每用例 `pre-/pw-/screen-b103-<case>-01-menu.png`（右键菜单）、`screen-b103-<case>-02-dialog.png`（目录选择框）、`screen-after-b103-<case>-02-dialog.png`（确认后）、`b103-<case>-00-root.png` / `b103-<case>-03-done.png`（PrintWindow）；另有 `screen-b103-dlg-inspect.png`、`probe-zipdocs-dialog.png`、`dlg-b103-zipdocs-02-dialog.png`、`screen-b103-zipdocs-02-dialog-filled.png`。完整交互日志 `_acceptance\b103\b103-accept.log`（214,880 B，含目录框 UIA 树与 44 行 Win32 子窗口清单）与 `reports\b103-drive-{zipdocs,zipmulti,targz,7z}.log`。

## 5. 诚实边界 / 未覆盖

1. 未提交、未推送、未升版本号（仍 5.1.3）、未发布；b100–b103 改动在工作区（`GIT_DIRTY_LINES=43`，HEAD `a22f4168`）。
2. 「解压到…」逐格式真机只验了 **zip / tar.gz / 7z**；rar / tar / tar.bz2 / tar.xz 未单独验（后端走同一 `read_archive_entry_bytes` 读通道）。
3. 未验：归档内嵌套 `.zip` 条目（按期初设计不再触发「解压到…」）、状态中心进度条 / 取消、目标目录同名文件覆盖行为、目录选择框「取消」路径。
4. 验收开始时安装版 `D:\Program Files\FluxFile\fluxfile.exe`（PID 1212640，21:47:20 启动）在跑：首次 restore 按流程结束了它；之后全部由 release exe 与 restore 接管。用户数据与快照逐字节一致（`AFTER_BYTES=4385578`）。
5. 未在验收中对目标目录做删除清理（`b102-extract-out\` 下保留 6 个目录：`zipdocs-221003`（首轮失败空目录）、`zipdocs-live-221450`、`zipdocs-221525`、`zipmulti-221620`、`targz-221717`、`7z-221812`）。

## 6. 下一步建议

1. 提交 / 推送 / 发版节奏（b100–b103 全部改动都在工作区；由用户决定）。
2. b100 §5 第 3 项剩余（进度条全局计数 / 取消、合并模式走查、shell 引擎删除界面、W-22 历史占位键、flaky 观察、SMB 压缩协商、winget 上游 PR）。
3. 可选补验：「解压到…」rar / tar.bz2 / tar.xz 各一轮；取消对话框路径。

## 7. 本轮工具坑

1. **UIA 对 `#32770` 目录选择框只暴露列表/列头层**：`AutomationElement.FromHandle(dialog).FindAll(Descendants, TrueCondition)` 只有 **54** 个元素（含列表列头的 `ControlType.Edit`，如 `名称` aid=`System.ItemNameDisplay`、`搜索框` aid=`SearchEditBox`、若干按钮 `帮助(&H)` / `视图滑块` / `组织` / `新建文件夹` / `筛选器下拉列表`），**底部「文件夹:」编辑框与「选择文件夹」按钮不在其中**。
   - 误把列头 `Edit 名称`（System.ItemNameDisplay）当文件夹编辑框 `ValuePattern.SetValue(带 \ 和 : 的路径)` → 被当成重命名文件名，弹出标题「重命名」的报错框（"文件名不能包含下列任何字符: \ / : * ? \" < > |"），UIA `SetValue` 挂起约 100 s 后抛 `Operation timed out. (0x80131505)`；随后打分又选中了 `帮助(&H)` 按钮。
   - 正解（已落进 `b103-accept.ps1` 的 `DialogInspect` / `DialogWinFill`）：`EnumChildWindows(dialogHwnd)` 拿 Win32 子窗口，底部 `class=Edit id=1152`（「文件夹:」编辑框，位于对话框高度 75% 以下）、确认按钮 `class=Button id=1 text=[选择文件夹]`、取消 `Button id=2`；`SendMessageW(hEdit, WM_SETTEXT=0x000C, 0, path)` 写入（`GetWindowTextW` 立即回读为空属正常，点击后生效），再用真实鼠标点击 `Button id=1` 中心 → 对话框关闭（`DIALOG_CLOSED=True`）。
2. **校验目录选择框控件清单用 `reports/b103-probe-children.txt`**（44 行 CHILD 清单）比反复猜 UIA 树快。
3. 驱动里 `DialogChoose` 旧模式（UIA SetValue + Invoke）已保留但不要再用，统一用 `DialogWinFill`。
4. 屏幕已是 3840×2160（此前记录是 2560×1440），窗口矩形 `-12,-12 3864x2100`；坐标全物理像素不变。

## 8. 证据索引

| 类别 | 路径 |
|---|---|
| 上一棒交接 | `docs/handoff-2026-12-20-fluxfile-b102-b101-accept-and-archive-extract.md` |
| 本交接 | `docs/handoff-2026-12-20-fluxfile-b103-gate-build-and-extract-to-accept.md` |
| 门禁 | `reports/b103-check-try1.log`（首轮 ESLint 失败）、`reports/b103-check.log`（第 2 轮通过）、`reports/b103-check-exit.txt` |
| 打包 | `reports/b103-build-wrapper.log`、`reports/build-guarded.log`、`reports/b103-build-exit.txt`、`release\local-builds\FluxFile_5.1.3_x64-setup.exe` |
| 验收驱动 | `.superpowers\sdd\b103-drive.ps1`、`.superpowers\sdd\b103-accept.ps1`（模式：DumpNames / ShotOnly / OpenItem / RightMenu / DialogInspect / DialogWinFill）、`.superpowers\sdd\b100-userdata.ps1` |
| 验收日志 | `reports/b103-drive-zipdocs.log`、`reports/b103-drive-zipmulti.log`、`reports/b103-drive-targz.log`、`reports/b103-drive-7z.log`、`reports/b103-live-zipdocs.txt`、`reports/b103-probe-children.txt`、`_acceptance\b103\b103-accept.log` |
| 验收截图 | `_acceptance\b103\` 35 个 PNG（`screen-b103-*-01-menu.png` / `pw-b103-*-01-menu.png` / `screen-b103-*-02-dialog.png` / `screen-after-b103-*-02-dialog.png` / `b103-*-00-root.png` / `b103-*-03-done.png` 等） |
| 解出产物 | `C:\Users\Duanyi\b102-extract-out\zipdocs-221525`、`zipmulti-221620`、`targz-221717`、`7z-221812`、`zipdocs-live-221450` |
| 夹具 | `C:\Users\Duanyi\b100-fixture`（`search.zip` 35,118 B、`sample.tar.gz` 221 B）、`C:\Users\Duanyi\b99-fixture`（`sample.7z` 17,325 B） |
| 用户数据恢复 | `reports/b100-restore.log`（末次 22:19:04 `RESTORED ok=47 bad=0`） |
