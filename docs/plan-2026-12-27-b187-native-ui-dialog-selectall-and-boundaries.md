# 计划 · 批次 187（2026-12-27）：名称对话框打开即全选 + b186 遗留边界真机复验 + cargo test

## §1 背景与目标

接批次 186 交接 §6（`docs/handoff-2026-12-27-fluxfile-b186-native-ui-file-ops-and-search.md`）：

1. **产品小改进**：`remote-name-dialog.slint`（重命名 / 新建目录共用）打开并聚焦输入框后，**自动全选预填文本**（沿用 `modal-dialog.slint` 批次 148 的 `select-all()` 模式），这样直接键入就能替换旧名，不必先手动全选/退格。b186d 实测中重命名旧名清不掉就是这个问题。
2. **b186 遗留边界工程收尾**：`cargo test --lib native_ui`（b186 未跑）。
3. **沙箱真机复验**（新构建）：
   - 名称对话框「直接键入替换旧名」→ 磁盘改名成功（不再需要手动 Ctrl+A）；
   - 新建文件夹回归（空输入框 `select-all()` 无副作用）；
   - 空剪贴板粘贴提示 toast；
   - 粘贴到不可写目录的失败 toast。
4. 收尾：计划 / 交接 / 规格 §6.12.5、§6.12.6 / 台账末尾三行与下一棒接力 prompt。

本轮未获授权：不 `commit` / `push` / 发版 / 升版。

## §2 约束

- 用户运行中的 `fluxfile.exe` pid 34620 不得被杀；不运行会 `Stop-Process -Name fluxfile` 的既有脚本。
- 真机验收走隔离桌面沙箱，只停自己进程树；恢复真实数据「先杀自有进程 → 再 restore」；不覆盖 `user-extensions.json`。
- 不读跨项目交接卡。
- `.superpowers/sdd/*.ps1|*.cmd` 纯 ASCII；中间产物落 `_acceptance/b187-native-boundaries/` 与 `reports/`。
- `.slint` 改动必须过 `node ./scripts/verify-slint-ui.mjs` 与 `node ./scripts/verify-scrim-coverage.mjs`；不改 `TextInput` 包裹结构（只加方法调用），不改 TouchArea 数量。
- 后台构建不挂 stdout 管道；长编用 `scripts/build-release.cmd cargo-build-release`（纯 ASCII、内部重定向、锁定 1.90 工具链）。
- bash 工具命令里不要 `Set-Location`（工作目录切换后写目标校验会被安全策略拦截）。

## §3 执行步骤与结果

### 3.1 探针取证（b187a，旧 b186 构建）

- 新建验收目录 `_acceptance/b187-native-boundaries/fixture`（`alpha/`、`alpha.txt`、`beta.txt`、`gamma.txt`、`alpha/inside.txt`）。
- 轮次 b187a 动作串：`rclickxy:400,297;clickxy:474,477;wait:700;mshot:dlg;hkey:ctrl+a;wait:300;utext:delta.txt;wait:300;mshot:typed;clickxy:782,410;wait:1200;mshot:after`
- 结果：磁盘 `gamma.txt` → **`deltatxt`**（整段替换），证明：
  - `hkey:ctrl+a` 在 Slint TextInput 里**有效**（全选）；
  - 探针 `utext` 的 `Type-Text` 路径**打不出 `"."`**（OEM 句点键经合成 `WM_KEYDOWN` 的 `ToUnicodeEx` 不出字符）⇒ 探针限制，非产品缺陷；
  - b186d 的「旧名清不掉」是**未全选**导致：光标停在文本首部，退格删不到字。
- 证据：`_acceptance/b187-native-boundaries/b187a-typed.png`、`b187a-after.png`、`b187a-probe.out.txt`、`reports/b187a-accept.out.txt`（`DATA_RESTORED files=222 mismatches=0`、`OTHER_FLUXFILE_AFTER pids=34620`）。

### 3.2 `cargo test --lib native_ui`

- 命令：`scripts\build-release.cmd cargo-test F:\soft\00selfmade\FluxFile\reports\b187-cargo-test-native_ui.log native_ui`
- 结果：`test result: ok. 50 passed; 0 failed; 0 ignored`（2129 filtered out），退出码 0。

### 3.3 产品改动

- `src-tauri/ui/components/remote-name-dialog.slint` 的 `focus-timer` triggered 块追加 `name-input.select-all();`（`name-input.focus()` 之后），并把批次 187 的注释写清。
- 不改结构 ⇒ `verify-slint-ui` `files=47 components=41 icons=43`、`verify-scrim-coverage` `files=36 touchareas=103 shell=13 inventory=36 rail=54 rightEdge=138` 维持不变（本地已过）。

### 3.4 构建

- `scripts\build-release.cmd cargo-build-release F:\soft\00selfmade\FluxFile\reports\b187-build-release.log`：成功（`Finished release profile [optimized]`，`reports/b187-build-release.log`）。
- 产物 `src-tauri\target\release\fluxfile.exe`：**106,088,448 B**，mtime 2026-12-27 22:02:46。

### 3.5 沙箱真机复验（新构建）

| 轮次 | 夹具 / 动作 | 结果 |
| --- | --- | --- |
| b187b | 新夹具（`alpha/`、`alpha.txt`、`beta.txt`、`gamma.txt`、`alpha/inside.txt`）。动作串：`rclickxy:400,297;clickxy:474,477;wait:700;utext:delta;wait:300;mshot:renameTyped;clickxy:782,410;wait:1200;mshot:renamed;rclickxy:400,147;clickxy:474,199;wait:600;utext:newfolder;wait:300;clickxy:782,410;wait:1200;mshot:newfolder;rclickxy:400,147;clickxy:474,295;wait:900;mshot:emptypaste` | ① 重命名 `gamma.txt` 对话框**未手动全选**直接键入 `delta` + 确认 ⇒ 磁盘 `gamma.txt` → **`delta`**，证明「打开即全选」生效（`b187b-renameTyped.png` / `b187b-renamed.png`）；② 右键 `alpha` → 新建文件夹 → 键入 `newfolder` + 确认 ⇒ 磁盘 `alpha\newfolder` 出现、toast「已新建文件夹 newfolder」（`b187b-newfolder.png`），空输入框 `select-all()` 无副作用；③ 右键 `alpha` → 粘贴（未复制/剪切任何东西）⇒ 截图 `b187b-emptypaste.png` 右下 toast「剪贴板为空 / 先复制或剪切项目」，列表无变化 |
| b187d | 试图在 ACL 拒写目录粘贴（`icacls locked /deny "<user>:(OI)(CI)(W)"`） | **未命中目标分支**：拒写同时使应用列目录为空（`b187d-pastefail2.png` 显示 0 项），右键空区无行可点，粘贴未发生；此轮作废（属夹具构造问题，非产品缺陷）。夹具 `_acceptance/b187-native-boundaries-d` 与 `locked-tpl` 的拒绝 ACL 会让 ESLint 扫描目录报 `EPERM: operation not permitted, scandir` ⇒ 首跑 `npm run check` 退出码 1（`reports/b187-check.log` 1,759 B）；已 `icacls <dir> /remove:d <user>` 撤掉两处拒绝 ACE（目录恢复可枚举），随后重跑（见 §3.6） |
| b187e | 新夹具（`alpha/`、`alpha.txt`、`beta.txt`、`gamma.txt`、`alpha/inside.txt`）。动作串：`rclickxy:400,247;clickxy:474,331;wait:500;rclickxy:400,247;clickxy:474,459;wait:700;mshot:delconfirm;clickxy:762,400;wait:1400;mshot:deleted;rclickxy:400,147;clickxy:474,295;wait:1500;mshot:pastefail;wait:1000;mshot:pastefail2` | 行序修正：文件行 `alpha.txt`=197 / `beta.txt`=247 / `gamma.txt`=297，本轮实际操作对象是 `beta.txt`：复制 → 删除（确认后进回收站，toast「已移到回收站 / 1 个项目」）→ 粘贴 ⇒ toast「粘贴失败 / Source path does not exist: …」（`b187e-pastefail2.png`），`beta.txt` **未恢复**、目录无残留（终态 3 项 40 B）；粘贴失败分支的 toast 与错误详情路径验证通过 |

- 三轮共同：`PROBE_EXIT=0`、`OWN_PID_GONE check=True`、`OTHER_FLUXFILE_AFTER pids=34620`（用户实例未动）、`APP_ERR_BYTES=0`、`DATA_RESTORED files=222 mismatches=0`；唯一数据变化是运行中用户实例自己的 `user-extensions.json`（`RESTORE_SKIP_USERDATA`，按约定不回滚）。
- 观察项（未修）：`file_operations.rs` 的错误详情为英文（如 `Source path does not exist: …`），toast 标题是中文；文案统一留待后续批次。

### 3.6 门禁

- 改 `.slint` 后：`verify-slint-ui` → `SLINT_UI_OK files=47 components=41 icons=43`；`verify-scrim-coverage` → `SCRIM_OK files=36 touchareas=103 shell=13 inventory=36 rail=54 rightEdge=138`（`TextInput` 包裹结构未动、未新增 TouchArea，计数不变）。
- `cargo test --lib native_ui`：`50 passed; 0 failed; 0 ignored; 2129 filtered out`（`reports/b187-cargo-test-native_ui.log`，退出码 0）。
- 完整 `npm run check` 首跑退出码 1：唯一原因是 ESLint 扫描到上面两个拒绝 ACL 目录报 `EPERM`（`reports\b187-check.log` 1,759 B：`ts` 已过、`lint:eslint:check` 退出 2）；撤掉拒绝 ACE 后重跑 **退出码 0**（`reports\b187-check.log` 21,053 B / `reports\b187-check.exit` = 0，22:13:30）：`Test Files 399 passed (399)` / `Tests 4506 passed (4506)`（279.65 s）＋串行 `Test Files 3 passed (3)` / `Tests 32 passed (32)`（33.51 s）；`verify:changelog` / `verify:readme` / `verify:changelog-language` / `verify:commit-subject-language` / `sandbox-gate OK` / `TOKENS_OK` / `SLINT_TOKENS_OK` / `SLINT_ICONS_OK` / `TOKENS_VERIFY_OK` / `SLIDER_NAMES_OK` 全绿；`SLINT_UI_OK files=47 components=41 icons=43`、`SCRIM_OK files=36 touchareas=103 shell=13 inventory=36 rail=54 rightEdge=138`。

## §4 未做 / 结转

- 拒绝 ACL 目录粘贴失败轮（b187d）未命中，如需覆盖应改用可枚举但不可写的方式（例如只拒绝 `WD` 而非 `(W)`，或让目标为只读卷），或直接接受 b187e（源不存在失败分支）已覆盖「粘贴失败 toast」路径。
- 探针 `utext` 打不出 `"."`（OEM 句点键经合成 `WM_KEYDOWN` 的 `ToUnicodeEx` 不出字符）；未修探针，重命名用无扩展名 `delta` 验证。
- 未覆盖：多选 / 拖拽 / 快捷键触发菜单、搜索页分页与超大结果集、回收站还原、气泡打开时三按钮被遮罩吃掉（沿用批次 141/143 证据）；`file_operations.rs` 英文错误串未本地化。
- 未提交 / 未推送 / 未升版 / 未发版（需用户授权）。
