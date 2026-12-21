# 批次 101 handoff — 归档内目录「打开方式…」与归档多选条目「属性」

- 日期：2026-12-20
- 范围：`docs/handoff-2026-12-20-fluxfile-b100-archive-browse-followups.md` §5 第 1 项「批次 98 遗留收尾」（两个子问题）
- 状态：**代码修复完成并通过 Rust 定向单测 / `npm run check` / release 打包；真机界面验收两次均未取得有效证据（如实记为未验证）**。未提交、未推送、未升版、未发布、未动受保护常量。

## 1. 问题与根因

### 1.1 归档内目录「打开方式…」报「无扩展名 / File has no extension」
- 根因：`get_associated_programs(file_path)` 只根据路径字符串判断扩展名；归档内条目路径是 `sfm://archive/<归档路径>::<内部路径>`，目录条目没有扩展名 ⇒ Windows 分支走 `association_types_for_path` 落进 `Err("File has no extension")`，弹错误提示；同时也不该对目录取 default program 或追加「File Explorer」。
- 修复：
  - `src-tauri/src/open_with/mod.rs`
    - 新增 `resolve_associated_programs_is_directory(file_path)`：归档路径用 `stat_archive_entry(...).is_dir` 判定，本地路径用 `Path::new(file_path).is_dir()`。
    - `get_associated_programs(file_path, is_directory: Option<bool>)`：缺省用上述函数回落。
    - 新增单测 `resolves_is_directory_for_archive_entries_and_local_paths`。
  - `src-tauri/src/open_with/windows/associated_programs.rs`
    - 新增 `association_types_for_path(path, is_directory)`：目录 ⇒ `["Folder", "Directory"]`；文件 ⇒ 走扩展名；无扩展名文件 ⇒ `Err("File has no extension")`。
    - `get_associated_programs_impl(file_path, is_directory)` 改用之；目录不取 default program；「File Explorer」只在 `is_directory && !is_archive_path && is_current_default_file_manager()...` 时追加。
    - 新增单测 `association_types_for_directories_archive_paths_and_files`。
  - `src/modules/navigator/components/file-browser/file-browser-open-with-submenu.vue`
    - invoke 传 `isDirectory: isDirectory.value`；模板 `loadError` 显示后端错误、无程序显示 `openWith.noProgramsFound`；`showNativeOpenWith = !isDirectory && !isLinux`；目录隐藏分隔符 / 「选择其他应用...」 / 「带参数的自定义命令...」。

### 1.2 多选归档条目「属性」报「所选项目必须在同一文件夹中」
- 根因：归档条目打开缓存 key（`archive_open_cache_key`）包含完整 `inner_path`（文件名），同目录两个不同条目得到两个不同缓存目录 ⇒ Windows Shell 多选属性校验 `Selected items must be in the same folder for combined properties` 失败。
- 修复（不放宽 Windows Shell 的同父目录校验，改为同父目录共享缓存目录 key）：
  - `src-tauri/src/archive/browse.rs`
    - `archive_open_cache_key` 只哈希 `archive_path + "\0" + inner_parent + "\0" + len + mtime`，其中 `inner_parent = parsed.inner_path.rsplit_once('/').map(|(p, _)| p).unwrap_or("")`。
    - 更新两处 `FORK-MODIFICATION` 注释。
    - 新增单测 `sibling_archive_entries_in_same_directory_share_cache_parent`。
  - 已知低风险：同目录不同名条目在提取净化后若撞成同名，会共用同一缓存路径（已在注释中说明）。

### 1.3 已知遗留（不在本轮范围、未修）
- 归档内**目录**的「属性」仍会因为 `read_archive_entry_bytes` 对目录返回 `Err` 而失败（批次 100 已记录，本轮只处理上述两项）。

## 2. 已验证（代码与构建）

以下数字均为 2026-12-20 盘上回读：

| 项 | 结果 | 证据 |
| --- | --- | --- |
| Rust 定向单测 `open_with` | `test result: ok. 11 passed; 0 failed; 0 ignored; 2056 filtered out` | `reports/b101-cargo-open-with.log`（12,452 B） |
| Rust 定向单测 `archive::browse::tests` | `test result: ok. 18 passed; 0 failed; 0 ignored; 2049 filtered out` | `reports/b101-cargo-browse.log`（12,640 B） |
| 命令 | `.\scripts\build-release.cmd cargo-test <绝对日志路径> <filter>`（锁定 1.90 工具链） | 同上 |
| `npm run check` | `CHECK_EXIT=0`；主批次 `Test Files 388 passed (388)` / `Tests 4254 passed (4254)`，串行重批次 `Test Files 3 passed (3)` / `Tests 32 passed (32)`；`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6` 等校验全过 | `reports/b101-check.log`（20,497 B / 303 行） |
| release 打包 | `BUILD_WRAPPER_EXIT=0`；编译 `Finished release profile [optimized] target(s) in 6m 57s`；NSIS 产出 45.57 MiB | `reports/b101-build-wrapper.log`、`reports/build-guarded.log` |
| release exe | `src-tauri\target\release\fluxfile.exe` 90,746,880 B / 2026-12-20 21:07:21 | 盘上回读 |
| 新安装包 | `release\local-builds\FluxFile_5.1.3_x64-setup.exe` 47,780,699 B / 2026-12-20 21:07:19（另存在 `FluxFile_5.1.2_x64-setup.exe`） | 盘上回读 |
| warning 核对 | `src\archive\browse.rs:125`（`TreeNode::as_dir` dead_code）与 `:170`（`DecodedZipEntry` never constructed）均为既有代码，与本轮改动无关 | 构建日志 |

## 3. 真机界面验收 —— **未通过，无有效证据**

装置（均纯 ASCII、PowerShell Parser 0 errors）：
- `.superpowers\sdd\b101-accept.ps1`（25,513 B）：由 `b97-accept.ps1` 前段 + `b101-tail.txt` 生成；新增 `OpenItem` / `OpenWithSub` / `MultiProps` / `DumpNames` / `ListWindows` / `Dump-AllText` 等模式；`Move-At` 修掉了 PowerShell 值类型嵌套字段赋值问题；中文标签由码点 hex 构造。
- `.superpowers\sdd\b101-drive.ps1`：`B101DeskProbe`（`OpenInputDesktop` + `GetUserObjectInformationW`，锁屏即 `FLAG DESKTOP_LOCKED=true` + `DRIVE_ABORT=LOCKED` + `exit 4`，不碰用户数据）；`Open-Item` 判据收紧为 `FASTDBL .* events=[1-9]`；`ROOT_HAS_DOCS_CARD` 判据收紧为 `type=ControlType\.(Button|ListItem|DataItem) name=docs`；流程 restore → 启动 `fluxfile.exe "C:\Users\Duanyi\b100-fixture"` → READY → `Open-Item search.zip` → ShotOnly + DumpNames → Case A `OpenWithSub -Name docs` → Case B `Open-Item docs` → `MultiProps -Name readme.txt -Menu guide.txt` → Stop-Process → restore → SUMMARY。

### 3.1 第一次运行（21:07–21:09）
- 桌面在 21:02:43 被锁（`LogonUI` 启动），`INPUT_DESKTOP=OPEN_FAIL err=5`、`FG=0`、`SetCursorPos` 失败、`FASTDBL events=0`，全部输入静默失效 ⇒ 用例无效。
- 驱动仍完成收尾：前后各一次 `RESTORED ok=47 bad=0 total=47`、`FINAL_RESTORE_OK=True`、`DRIVE_DONE=1`，fluxfile 已退出。该轮还暴露并修复了一处中文 hex 少一位导致的 `Substring` 非终止错误、以及锁屏下的两个假阳性判据。

### 3.2 第二次运行（21:23:45–21:25:17，任务 `bg_f6a0b901-ac63-4355-bea5-61ad94f30a41`，`DRIVE_EXIT=0`）
- 桌面已解锁：`INPUT_DESKTOP=ok=True name=Default`；`FG=18683420 TARGET=18683420 FOCUS_OK=True`。
- 启动前 restore：`RESTORED ok=47 bad=0 total=47`、`AFTER_FILES=47`、`AFTER_BYTES=4385578`；收尾同值，`FINAL_RESTORE_OK=True`。
- 21:24:00 `READY=True`：`DumpNames` 显示窗口 `RECT=-12,-12 3864x2100`，地址栏为 `C:\Users\Duanyi\b100-fixture`，列表含 `search.zip — 34.3 KB ... rect=872,1522 2497x118`（`ControlType.Button`），标签栏 10 个标签。
- 21:24:08 `OpenItem search.zip`：`UIA_HIT` 命中、`FASTDBL screen=1072,1581 events=6`、`OPEN_SEARCH_ZIP=True`（判据只代表事件已发出，不代表已进入归档）。
- 21:24:12 截图 `_acceptance\b101\b101-00-root.png`（332,383 B，3864x2100）：**画面显示活动标签已变为 `Umi-OCR`，标签栏只剩 5 个标签（`00数据汇总分析` / `L1网站` / `output` / `dist` / `Umi-OCR`），地址栏为 `D:\Program Files\Umi-OCR`**。
- 21:24:16 `DumpNames`：`ROOT_HAS_DOCS_CARD=False`（列表只有 `UmiOCR-data`、`Umi-OCR.exe`；`name=docs` 仅命中标题栏标签文字 `ControlType.Text rect=721,27`）。
- Case A `OpenWithSub -Name docs`：`UIA_MISS name=docs` × 4 → `CARD_MISS` → `A_MENU_TARGET_FOUND=False`、`A_SHOT=False`；`A_NO_EXTENSION_ERROR_TEXT=True` / `A_NO_EXTENSION_ERROR_STDOUT=True` 属**空真**（菜单根本没打开，无判据价值）；`A_NO_PROGRAMS_MSG_UIA=False`。
- Case B `Open-Item docs` 连续 5 次均 `UIA_MISS name=docs` → `B_OPEN_DOCS=False`；后续 `B_MULTI_CLICK` / `B_MENU_TARGET_FOUND` / `B_PROPS_DIALOG_WINDOW` / `B_NO_SAME_FOLDER_ERROR` / `B_NO_PROPS_FAIL_TITLE` / `B_CACHE_FILES_LISTED` 均未产生（或 False）。
- 结论：**双击 `search.zip` 后应用切到了另一个标签页/工作区（`Umi-OCR`），没有进入归档视图；Case A 与 Case B 的界面证据均为 0**。驱动本身按设计跑完并恢复用户数据（`DRIVE_DONE=1`、`FINAL_RESTORE_OK=True`，日志 443 行 / 32,933 B：`reports\b101-drive.log`；accept 日志 `_acceptance\b101\b101-accept.log` 24,382 B；截图仅 `_acceptance\b101\b101-00-root.png`）。

### 3.3 第二次失败的现象与待查方向（推断，未坐实）
- 现象：21:24:00 与 21:24:16 是同一个 HWND（18683420），但标签集合从 10 个（`00数据汇总分析` / `L1网站` / `output` / `docs` / `10ecommercial` / `output` / `dist` / `Umi-OCR` / `books` / `b100-fixture`）变成 5 个（`00数据汇总分析` / `L1网站` / `output` / `dist` / `Umi-OCR`），地址栏从 fixture 变为 `D:\Program Files\Umi-OCR`。
- 推断：这更像「**工作区/标签组切换**」而不是「归档没有打开」——恢复的用户快照里可能同时存在多组标签；或双击坐标在 3864x2100 窗口（屏幕物理 3840x2160）下命中了别的可交互区域。**尚未坐实**，需要下一步先抓「双击后 0–1.5 s 内多次 DumpNames + 截屏」定位是哪一个动作触发了切换。
- 若继续验收，建议：① 启动后先 `DumpNames` 记录活动标签与地址栏，再单独做一次点击并立刻（500 ms 内）截图对照；② 换用更稳的入口（例如先在树/面包屑确认当前工作区，再双击归档）；③ 或复用 `b100-drive.ps1` / `b100-accept.ps1` 已验证过的归档打开序列，把 b101 的两个用例插在其后；④ 不要在 dev 构建上验证（已知路由页空白）。

## 4. 工具与环境坑（本轮新增）
- 锁屏判定：`OpenInputDesktop` 返回 0 且 `GetLastWin32Error()==5`、`LogonUI` 进程存在、`GetForegroundWindow()==0`、`SendInput` 返回 0 都是「桌面已锁」；此时 `query session` 仍可能显示 console Active，不可信。本次实测 `Dsk3::Name()` 解锁时返回 `ok=True name=Default`。
- 驱动/脚本里的中文常量（判据、hex）必须用 `($s.ToCharArray() | % { '{0:X4}' -f [int]$_ }) -join ''` 生成并做 round-trip 校验；少一位会导致 `Substring` 异常（非终止错误，污染日志但不中止）。
- `Dump-Names` 会列出标题栏标签等 `ControlType.Text`，按 `name=docs` 判定「归档内有 docs 卡片」会假阳性；判据必须限定 `ControlType.(Button|ListItem|DataItem)` 并配合坐标区域。
- PowerShell 对值类型嵌套字段直接赋值（`$a.mi.dx = ...`）不可靠：先用中间变量构造整个子结构，再整体赋给外层字段。
- 用户数据恢复顺序：先 `Stop-Process fluxfile` → 确认无进程 → `b100-userdata.ps1 -Mode restore`；本轮两次 restore 均 `ok=47 bad=0 total=47` / `AFTER_BYTES=4385578`。
- `reports\b101-build-wrapper.log` 仅 226 B（包装器本身短日志），详细编译日志在 `reports\build-guarded.log`。

## 5. 证据路径汇总
- 日志：`reports\b101-cargo-open-with.log`、`reports\b101-cargo-browse.log`、`reports\b101-check.log`、`reports\b101-build-wrapper.log`、`reports\build-guarded.log`、`reports\b101-drive-wrapper.log`、`reports\b101-drive.log`
- 截图与 accept 日志：`_acceptance\b101\b101-00-root.png`、`_acceptance\b101\b101-accept.log`
- 装置：`.superpowers\sdd\b101-accept.ps1`、`.superpowers\sdd\b101-tail.txt`、`.superpowers\sdd\b101-drive.ps1`、`.superpowers\sdd\b100-userdata.ps1`、`.superpowers\sdd\b100-userdata-snapshot\`（47 文件）
- 夹具：`C:\Users\Duanyi\b100-fixture`（`search.zip` 35,118 B，条目 `docs/readme.txt`、`docs/guide.txt`、`nested/sub/deep/{data.json,report.txt}`、`visible_marker.txt`、`.hidden_note.txt`、`images/photo.png`）
- 产物：`src-tauri\target\release\fluxfile.exe`（90,746,880 B）、`release\local-builds\FluxFile_5.1.3_x64-setup.exe`（47,780,699 B）

## 6. 下一步
1. 先把 b101 真机界面验收跑通（见 §3.3）：优先排查「双击 search.zip 后切到 Umi-OCR 标签」的原因，取得 Case A 子菜单无「无扩展名」提示 + Case B 多选属性系统对话框两张有效证据。
2. 若真机验收发现修复本身还有缺口，再回到 `open_with/mod.rs`、`associated_programs.rs`、`archive/browse.rs` 调整并补测试。
3. 真机通过后再考虑提交（提交标题用英文）与 b100 handoff §5 其余项（2 归档右键「解压到…」、3 批次 89 §5 剩余项与 flaky、4 发布节奏由用户决定）。

## 8. 补记（批次 102，2026-12-20 21:32–21:41）：真机界面验收已补齐通过

§3 的「未通过」已被后续三次运行推翻，详见 `docs/handoff-2026-12-20-fluxfile-b102-b101-accept-and-archive-extract.md`：

- 21:24「切到 Umi-OCR 标签」未能复现：同构建 / 同夹具 / 同坐标 21:33:05、21:34:51、21:37:07 三次全部正常进入归档（10 标签保留，第 10 个改为 `search.zip`）。全量扫描找不到含该 5 标签集合的任何 workspace/存储文件 ⇒ 判为一次性环境干扰（观察项）。
- Case A 通过：归档根右键 `docs` →「打开方式...」子菜单展开（`fluxfile-launcher.exe`），无 `File has no extension`；`_acceptance/b101/screen-b101-01-openwith-docs.png`。
- Case B 通过：多选 `readme.txt`+`guide.txt` → 属性 → 系统多选属性窗 `readme.txt, ... 属性`，缓存同父目录 2 文件；`_acceptance/b101/screen-b101-03-multiprops.png`。
