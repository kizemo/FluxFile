# stage 4 = batch 96 真机与发布侧收口（stage-4-inventory）

> 状态：**本环已完成**（本文件为最终交接）。
> 本环只做验收与留证，**没有改动任何产品源码**；git 写操作全程为零，工作树保持脏。

- 链：`relay-chain-20261201-151519`，本环 = stage 4 / batch 96，session `mvs_56bbbb99ee8c4aad9470d8ccd2aa75e5`
  （标题 `relay-04of05-batch96 real-machine closeout [1201-1515]`）
- 仓库：`F:\soft\00selfmade\filemanager\sigma-file-manager`（本会话跑在父目录 `F:\soft\00selfmade\filemanager`，
  所有路径绝对）
- 上游交接：`docs\relay\stage-3-inventory.md`（§3 契约、§9 给 stage 4 的职责）
- 判定表：`docs\relay\b95-adjudication.md`（82 行逐项裁定，17 已修 / 7 不适用 / 58 真缺，簇 C1–C10）

---

## 1. 本环职责（权威口径 = stage-3-inventory §9）

1. **一次** `npm run tauri:build`，确认产物存在并留证。
2. 对 stage 3 落地的那批契约做**产物级**点验（stage 3 只能证到单元级）：
   符号链接保真（含 junction 回退）、覆盖删源被拒、悬空链接存在性、LAN 上传不覆盖、
   扩展页缺失回首页、更新器重定向白名单。
3. 发布 / 分发需用户明确批准 → **blocked by design**，命中即记录，不发布。
4. 破坏性靶子必须是自造夹具（不用 `%TEMP%`），判据要好 / 坏样本成对。
5. 收尾顺序：写本文件 → 两段式台账 patch → `prespawn -Stage 5` → `session_create` → `verify` 移交锁。

---

## 2. 方法与工具

| 维度 | 做法 |
|---|---|
| 被测对象 | **打包产物** `src-tauri\target\release\alpha-file-manager.exe`（不是 `tauri dev`） |
| UI 驱动 | `UIAutomation` 树（`.superpowers\sdd\b96\uia.ps1` v5 + 窗口回退补丁），物理坐标点击 + `SetProcessDPIAware` |
| 截图 | `PrintWindow(hwnd, hdc, 2)`（`.superpowers\sdd\b96\evidence\shot-*.png`） |
| 磁盘判据 | `Get-Item -Force`（区分 reparse point）+ `Get-ChildItem -Force` + SHA256 |
| 为什么不用 CDP | wry 覆盖 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`，调试端口不可用 |
| 夹具 | `.superpowers\sdd\b96\fixtures2.ps1`（v2 布局，45 条目），`SYMLINK=OK` / `JUNCTION=OK` |
| 用户数据 | 先备份 `.superpowers\sdd\b94\userdata-backup`（38 文件 + manifest），动前杀进程，还原后按 SHA256 证明 |

**证据层级（本文件每条结论都标）**

- **P** = 打包产物上的 UI 行为 + 磁盘真实状态（本文件的产物级点验）
- **R** = 真实产品代码 / 真实单测（本文件的根因与决策层）
- **U** = 单元级推演
- R / U **不冒充** P：R 级结论只能说明「代码里有这条规则」，不能替代「产物上确实如此」。

---

## 3. 构建产物（本环唯一一次 `npm run tauri:build`）

- 脚本：`.superpowers\sdd\b96\build.cmd`（纯 ASCII，vcvars64 + rustup `1.90.0-x86_64-pc-windows-msvc` 注入，
  stdout 写 `build.log`，退出码写 `exitcode.txt`）
- **退出码 0**；产物复核（哈希在盘上回读，与构建输出一致）：

| 产物 | 大小 | SHA256 |
|---|---|---|
| `src-tauri\target\release\alpha-file-manager.exe` | 88,689,664 B | `3641107FC8A876FAF7CB86D50E411D2AE2AEBABF6A661EBC97B11A97791A7C1C` |
| `src-tauri\target\release\bundle\nsis\Alpha File Manager_4.0.2_x64-setup.exe` | 46,937,858 B | `A4DFBEA3D9181A8588BC7F90F95A1988E9E4206CCE48724BC6D717254CFE1D3C` |

- `release\local-builds\` 下有本次新副本；`release\` 根目录仍是旧的 4.0.2 / 11-30 包，**未替换、未发布**。

---

## 4. 发布 / 分发检查点

- human checkpoint「release or distribution of artifacts」**命中**。
- 本环**不发布、不分发、不上传、不替换 `release\` 根目录的包**；按协议记 **blocked by design**，
  不作为「被卡住」，不询问也不自行放行。产物与哈希留在 `src-tauri\target\release\` 与 `release\local-builds\`，
  等用户明确批准再走发布。

---

## 5. 产物级点验结果

判据纪律（stage 3/4 两次教训后固化）：

1. **只有** `channel_proven=True`（行被选中 + 应用内剪贴板栏出现）**且**对照样本成功，才允许判红 / 判绿；
2. 好 / 坏样本各跑一次，0 命中 ≠ 生效；
3. 产物名按**目标目录实际清单**判定，不按预设文件名（符号链接会被改名，见 §5.1）。

### 5.1 C1 符号链接复制保真 —— ❌ 判红（P 级，有鉴别力）

证据：`evidence\check-c1.log`、`evidence\run-c1-v6.log`、截图 `evidence\shot-c1-after-paste-*.png`

| 样本 | 复制 | 粘贴产物（盘上实测） | 判定 |
|---|---|---|---|
| 目录符号链接 `src\dirlink` → `src\dir` | 选中✓ 剪贴板栏✓ | **什么都没有**：`dst\dirlink` 不存在、`dst` 清单为空、`dst\dirlink\inner.txt` 不存在 | 链接既没被复制成链接，也没被复制成树 |
| 文件符号链接 `src\link.txt` → `src\real.txt` | 选中✓ 剪贴板栏✓ | `dst2\real.txt` = **普通文件**（kind=file，非 reparse），SHA256 `306EC1A2FEFD8FC1F9E2168EBD67F1FBAB527BA7E9E827EC93F134CD56421CA7`（= 目标内容）；`dst2\link.txt` 不存在 | 链接被**解引用**并按**目标名**落地，链接语义与原名双双丢失 |
| 对照：真目录 `src\dir` | 选中✓ 剪贴板栏✓ | `ctrldst\dir\inner.txt` 存在 | 对照成功 ⇒ 通道端到端可用 |

`VERDICT dir_symlink_copied_as_link=False no_tree_copy=True`
`VERDICT file_symlink_copied_as_link=False`
`VERDICT control_real_dir_copies_tree=True`
`VERDICT channel_proven=True (copy proof bar: True/True/True)`
`VERDICT discriminating=True`

源侧完好：`src\dirlink` 仍是链接（target 正确）、`src\link.txt` 仍是链接 ⇒ **不是「复制把源搞坏」，是「复制不保真」**。

### 5.2 C2 junction 保真 —— ❌ 判红（P 级，有鉴别力；自动回退分支未端到端）

证据：`evidence\check-c2.log`、截图 `evidence\shot-c2-after-paste-junction.png`

| 样本 | 粘贴产物 | 判定 |
|---|---|---|
| 目录联接 `src\junc` → `src\target` | `dst` 清单 = `target`（**目标名**），`dst\junc` 不存在 | 联接被解引用成目录树副本，且按目标名落地 |
| 对照：真目录 `src\target` | `dst2\target\inner.txt` 存在 | 对照成功 |

`VERDICT junction_copied_as_link=False no_tree_copy=True control_real_dir_copies_tree=True`
`VERDICT channel_proven=True` / `VERDICT discriminating=True`

> 脚本里的 `no_tree_copy=True` 是**用旧名 `dst\junc` 查的**（产物已按目标名落地），这一栏只能读作
> 「没有以链接形态落在 `dst\junc`」；真正的判据是 `dst` 清单 = `target` 且与对照样本逐字一致 ⇒
> 联接与真目录**不可区分**，链接语义丢失。
>
> **诚实边界**：stage-3 §9 提到的「建符号链接失败 ⇒ 自动回退到 junction」分支在本机**无法端到端触发**
> —— 能力探针 `SYMLINK=OK` / `JUNCTION=OK`，走不到 1314 权限失败那条路。本环只验了**可观察契约**
> （目录链接不得被复制成树），没有验「失败时是否回退成 junction」。

### 5.3 C3 覆盖会删源被拒 + 源仍在盘 —— ✅ 判绿（P 级，有鉴别力；但 UI 走不到 replace 分支）

证据：`evidence\check-c3.log`、截图 `evidence\shot-c3-after-paste-samedir.png`

| 场景 | 产物（盘上实测） | 源侧 |
|---|---|---|
| A：粘到源所在同一目录 | `a (1).txt`（自动改名，无覆盖、无冲突对话框） | `src\a.txt` 存在，SHA256 `C7F68929…89BBA7` 未变 |
| B：粘到指向源目录的目录符号链接 `dstlink` | `a (2).txt`（自动改名） | `src\a.txt` 存在，SHA256 未变 |
| 对照：复制到无关空目录 | `other\a.txt` 存在，SHA256 与源相同 | — |

`VERDICT source_survived_scenarios=True control_copy_works=True`
`VERDICT channel_proven=True` / `VERDICT discriminating=True`
`VERDICT paste_channels_used=ctrl-v/ctrl-v/clipbar-button`

**结论**：覆盖删源这条契约在产物上**没有被违反**——源始终在盘、内容哈希不变。
**诚实边界**：UI 路径对重名一律**自动改名**（`a (1).txt` / `a (2).txt`），**不弹重名替换对话框**，
所以产品 UI 根本走不到 Rust 侧的 `ensure_replace_keeps_source` 守卫（`file_operations.rs:791`）。
⇒ 该守卫目前只有 **R 级**（单元测试）证据，没有 P 级「被拒」的直接证据。

### 5.4 C4 悬空链接不算空位、不写穿 —— ✅ 判绿（P 级，好 / 坏样本成对）

证据：`evidence\check-c4.log`、截图 `evidence\shot-c4-after-paste-ghost.png`

坏样本 1（目标目录里已有**同名悬空链接**）：

- 源：`src\ghost.lnk`（符号链接 → `src\payload.txt`）；目标：`src\share` 里已存在 `share\ghost.lnk`
  （符号链接 → `share\missing.txt`，目标不存在 ⇒ 悬空）
- 粘贴后：`share\ghost.lnk` **仍是符号链接**，target 仍是 `share\missing.txt`（**没被覆盖**）
- `share\missing.txt exists=False` ⇒ **没有写穿**（若写穿会创建它）
- `share` 清单 = `ghost.lnk, payload.txt, real.lnk` ⇒ 新产物按**目标名** `payload.txt` 落地，没有占用
  悬空链接那个名字

坏样本 2（链接的目标**存在**，复制不得写穿到目标）：

- 源：`src\real.lnk`（→ `src\payload2.txt`）；另有 `share\real.lnk` → `..\outside\target.txt`
- 粘贴后：`outside\target.txt exists=True`，SHA256 `CEDA1804466955C4201C6594947068942AFBCC93ACE624B5EC5F2B96D26D2BCA`
  **未变**（`unchanged=True`）⇒ 没有写穿到链接目标
- `share` 清单 = `ghost.lnk, payload.txt, payload2.txt, real.lnk`

`VERDICT no_write_through=True control_link_copy_works=True`
`VERDICT channel_proven=True`
`VERDICT discriminating=True`

控制样本（读目标目录实际清单，重跑后）：

```
CONTROL other listing=payload2.txt
CONTROL other entry_count=1
CONTROL other entry name=payload2.txt kind=file target= sha=BE3629D27121069F8774A4F83045465A15B99B25677209E57182EF14C9B07E57
```

> **控制样本的判据缺陷与修法（已修并重跑复核）**：第一版脚本的控制样本只查 `other\real.lnk`
> 这一个预设文件名，得出 `control_link_copy_works=False` —— 但按 §5.1 已证实的根因，链接复制本就会按
> **目标名**落地，用预设文件名判定等于「0 命中 ≠ 失败」。已把控制样本改成**读目标目录实际清单**
> （`CONTROL other listing=` / `CONTROL other entry_count=` / `CONTROL other entry name=… kind=…`），
> 判据从「某个文件名存在」改为「目录里有产物」。重跑结论：控制样本**有产物**
> （`other\payload2.txt`，kind=file，即链接被解引用后按目标名落地），
> ⇒ `control_link_copy_works=True`、**discriminating=True**，C4 判绿成立。
>
> 另注（诚实边界）：`share` 里已有的悬空链接之所以没被占用，一部分原因是**新产物按目标名落地**；
> 「悬空链接是否算空位 / 是否会被写穿」这条机制，在本夹具里是**通过不写穿 + 不覆盖来观察到的**，
> 并未单独构造「同名槽位必须被占用」的正向断言。

### 5.5 C5 LAN 上传不覆盖、不写穿 —— ⏸ 未能在产物级完成（阻塞原因已定位到探针层）

证据：`evidence\check-c5.log`、`evidence\run-c5.log`、`evidence\run-c5b.log`

- 好 / 坏样本夹具就绪：`share\victim.lnk`（符号链接 → `outside\lan-target.txt`）、
  `outside\lan-target.txt` SHA256 `C9F94721ADFA40672D1AF9663C0901BBBB08E41E5DF5F52E559FBD47F850845A`
- **卡点（两轮，含一次探针修复后重跑）**：
  1. 第一轮：点开「局域网共享」触发按钮（`lan-share-toolbar-button__trigger`，物理坐标 2169,42）**成功**，
     但随后探针再也找不到**可见的 `Tauri Window`**——`uia.ps1` 连点 `lan-share-toolbar__idle-btn`
     全部返回 `ERR=NO_MAIN_WINDOW`；而**进程仍在**（`APP_ALIVE_AFTER_TRIGGER count=1`、
     `APP_ALIVE_AFTER_IDLE count=1`，`Get-Process` 报 `MainWindowHandle` 非 0、`Responding=True`）。
     第一版脚本还因此崩在「UIA dump 文件不存在 ⇒ `Get-Content` 抛错」上（已修：dump 缺失时返回 `$null`）。
  2. 探针加回退（找不到可见 `Tauri Window` 时改用进程 `MainWindowHandle`）后重跑
     （`evidence\run-c5b.log`）：不再报 `NO_MAIN_WINDOW`，但改为 `ERR=NOT_FOUND`——
     目标窗口的 UIA 树里**既没有 `lan-share-toolbar__idle-btn`，连原来的触发器按钮也不在了**，
     整棵树里没有任何 `lan-share` 元素 ⇒ **共享面板没有以可枚举的 UIA 元素暴露出来**，
     拿不到共享地址 ⇒ 上传请求无法从产物上打出去。

> **判定口径（重要）**：本项**不是判红**。C5 的产品级结论是「**未验证**」，
> 阻塞点在**探针**（取不到承载局域网共享面板的窗口 / 元素），不是被测对象的行为。
> R 级证据仍在：stage 3 把 LAN 上传改成了 `create_new` 原子创建（无 TOCTOU、不写穿符号链接、
> 失败时删半成品），由 `src-tauri\src\lan_share\handlers.rs` 的单元测试承载。
> 若 stage 5 之后仍无法在产物上验完，请按「未验证」记账，**不要**写成「上传会覆盖」或「上传安全」。
> 建议的下一手：给 uia.ps1 增加「按窗口类名枚举全部 Tauri 窗口并逐个 dump」的探针能力，
> 或改走 WebView2 的 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` 未被 wry 覆盖时的 CDP 路径。

### 5.6 C6 扩展页缺失回首页 —— ✅ 判绿（P 级，有鉴别力）

证据：`evidence\check-c6.log`

| 样本 | `lastRoute` | 落点 | 判定 |
|---|---|---|---|
| 好样本 | `{"name":"navigator","fullPageId":""}` | 文件浏览器回来（`entries=1`） | 好样本成立 |
| 参考样本 | `{"name":"home","fullPageId":""}` | 首页，`text_names=5` = 驱动\|网盘\|用户目录\|远程连接\|主页 | 参考基准 |
| 坏样本 | `{"name":"extension-page","fullPageId":"b96-missing-ext"}` | 文本与首页**逐字相同**，`common=5 ratio=1` | ✅ 缺失扩展页回落到首页 |

`VERDICT navigator_route_restored=True`
`VERDICT missing_extension_fell_back_to_home=True`
`VERDICT fallback_differs_from_navigator=True`
`VERDICT settings_restored=SETTINGS_RESTORE ok sha256=04B8F0F0BC8BB689FE2ED6379501F44D6C63A025D12A3F2ECC47D2B91EDE0BB0 matches_backup=True`
`VERDICT discriminating=True`

**鉴别力说明**：好样本（navigator）落点是文件浏览器（`entries=1`），坏样本落点与首页参考**重合度 1.0**
而与 navigator **不同** ⇒ 不是「每次都回首页」的假阳性。用户设置已按 SHA256 证明还原。

### 5.7 C7 更新器重定向白名单 —— ✅ 判绿（P 级主源 + R 级决策层，诚实分层）

证据：`evidence\check-c7.log`

- 做法：备份用户设置 → 把 `appUpdates.lastCheckTimestamp` 清零、`appUpdates.autoCheck=true` → 启动应用 → 读应用日志。
- 应用日志（`C:\Users\Duanyi\AppData\Local\com.sigma-file-manager.app\logs\Alpha File Manager.log`）出现：

```
[2026-12-01][13:45:45][sigma_file_manager_lib::app_updater][INFO] app updater: primary source aiec.fun reports version 4.0.2
[2026-12-01][13:45:45][sigma_file_manager_lib::app_updater][INFO] app updater: check finished in 3.3171468s — source=aiec.fun latest=4.0.2 update_available=false
```

`VERDICT updater_ran_and_reached_primary_source=True`
`VERDICT no_new_version_available=True (manifest version equals the current build)`
`VERDICT settings_restored=SETTINGS_RESTORE ok sha256=04B8F0F0…1EDE0BB0 matches_backup=True`

- **R 级（决策层 = 白名单本身）**：`cargo test --lib --offline app_updater` = **29 passed / 0 failed / 1878 filtered out**
  （脚本 `.superpowers\sdd\b96\r-tests.cmd`），含好 / 坏成对用例
  `release_redirects_follow_allowed_update_hosts_only`、
  `validate_download_url_rejects_hosts_outside_both_sources`、
  `validate_download_url_rejects_localhost_and_private_ips`、`validate_download_url_rejects_non_https`。
- **诚实边界**：当前线上版本 4.0.2 == 本机构建版本 ⇒ **没有新版本可下载**，
  P 级只能证「更新检查端到端跑通并到达主源、回报 4.0.2」；
  「坏的重定向被拒」这一半只有 **R 级**证据，**不冒充** P 级。

---

## 6. C1 / C2 共享根因（已定位到具体函数，R 级）

`src-tauri\src\system_clipboard\files.rs:116-124`

```rust
fn prepare_clipboard_paths(paths: &[String]) -> Vec<PathBuf> {
    paths.iter().map(|path| {
        let shell_path = dunce::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path));
        format_hdrop_path(&shell_path)
    }).collect()
}
```

- `dunce::canonicalize` 会**解析符号链接**（取绝对路径 + 跟随链接）。
- 于是「复制」时写进 Windows 系统剪贴板（CF_HDROP）的**已经是目标路径**，不是链接本身的路径。
- 粘贴时前端 `pasteItems`（`src\composables\use-dir-entry-actions.ts:130`）**优先读系统剪贴板路径**
  （`:218` `performCopyMoveWithConflicts(systemClipboard.paths, …)`），只有系统剪贴板为空才回退到应用内剪贴板。
- 于是进入 Rust `copy_items_impl`（`src-tauri\src\file_operations.rs:1208`）的源路径**已经是目标路径**：
  目标名 = `source.file_name()` ⇒ 产物必然按**目标名**落地，且链接语义根本到不了 `copy_symlink`
  （`file_operations.rs:92`，stage 3 刚把它改成「不跟随链接 + junction 回退」）。
- **因果链闭合**：产物名（C1 `real.txt`、C2 `target`、C4 `payload.txt` / `payload2.txt`）都等于**链接目标名**，
  而 Rust 的目标名只来自 `source.file_name()` ⇒ 进入复制内核的路径必然已被解析过。

**这条根因同时解释了 stage 3 已经「改好」的那部分为何在产物上不生效**：Rust 侧的 `copy_symlink`
保真逻辑是对的，但它拿到的源路径已经不是链接了。

**修复方向（不在本环做，属下一批次的写集）**：`prepare_clipboard_paths` 不应对符号链接做
`canonicalize`（应保留链接自身路径、或先 `symlink_metadata` 判类型再决定是否解析），
使链接语义能一路传到 `copy_symlink`。

**未定位的第二现象（诚实标注）**：C1 的**目录**符号链接是「什么都没有」而不是「按目标名落地」，
与上面对不上；应用日志里没有对应报错行，失败点尚未定位到具体函数。已排除的解释：
`copy_items_impl` 的目标名派生（用 `source.file_name()`，若源仍是链接就会叫 `dirlink`）；
`copy_symlink` 本身（从未被触达）。**推断（未证实）**：前端把目录符号链接显示为「文件」
（C1 选择后信息面板 `类型|文件`），复制按文件路径执行而失败。

---

## 7. 证据文件清单

- 脚本：`.superpowers\sdd\b96\` → `build.cmd` / `build.log` / `exitcode.txt` / `fixtures2.ps1`（v2 夹具）
  / `uia.ps1`（UIA 探针 v5 + 窗口回退）/ `check-copies-v6.ps1`（C1–C4，控制样本已改为读目录清单）
  / `check-misc.ps1`（C5–C7，dump 缺失已容错）/ `r-tests.cmd`（R 级单测）
  / `run-misc-after-c4.ps1`、`run-c5c4-after-c67.ps1`、`run-c5-after-c4.ps1`（串跑接力脚本）
  / `register-jobs.ps1`（后台作业登记）
- 逐项证据：`evidence\check-c1.log` … `evidence\check-c7.log`，运行日志 `evidence\run-*.log`
- 截图：`evidence\shot-c*.png`
- R 级单测：`.superpowers\sdd\b96\r-tests.cmd` → `cargo test --lib --offline app_updater`
  = **29 passed / 0 failed / 1878 filtered out**
- 用户数据：备份在 `.superpowers\sdd\b94\userdata-backup`（38 文件 + manifest）；
  本环对 `user-settings.json` 的改动已按 SHA256 证明还原（`04B8F0F0…1EDE0BB0`）

---

## 8. 诚实边界

- 上游快照**未 fetch**（`upstream/main = 719b2dd3`），所有 stage-3 裁定只在该快照内成立。
- 「建符号链接失败 ⇒ 自动回退 junction」分支**未端到端触发**（本机 `SYMLINK=OK`）。
- C3 的 replace 守卫（`ensure_replace_keeps_source`）**只有 R 级**证据：UI 一律自动改名，走不到该分支。
- C7 的「坏重定向被拒」**只有 R 级**证据：当前无新版本可下载，P 级只能证「到达主源并回报 4.0.2」。
- C5 **未在产物级验证**：阻塞点在探针找不到承载局域网共享面板的窗口，被测行为本身未被观测。
- 判定「产物名」一律按**目标目录实际清单**，不按预设文件名；符号链接复制会按**目标名**落地。
- 应用日志里**没有任何 copy 相关行**，所以「日志里没有报错」不能当作「操作成功」的证据。
- 本环**不做任何 git 写操作**；工作树保持脏。
- 发布 / 分发 **blocked by design**，等用户明确批准。

---

## 9. 下一环（stage 5 / batch 97）要接的东西

- stage 5 = **batch 97 nav-sidebar 能力吸收**：按用户 2026-12-01 裁决，只吸收
  「面板内键盘导航」与「切换面板时保持选中行 / 滚动位置」两项，**绝不引入上游面板组件树**；
  #661 保持为条件观察位；移植成效只用 `node scripts\audit-upstream-port.mjs` 判定。
- 本环遗留、**不属于 stage 5 写集**的产品缺陷：
  ① 符号链接 / junction 复制保真（根因 = 剪贴板写入层的 `canonicalize`，§6）；
  ② C1 目录符号链接「零产物」的失败点仍未定位；
  ③ stage 3 延后的 35 项 batch 98 条目（建议顺序 C3 → C4 → C5 余项 → C6 UX → C7）。
- 本环遗留、**属于 stage 5 自己要做的**：真机验收必须用打包产物（`npm run tauri:build`），
  `tauri dev` 的界面结论无效；探针与夹具可直接复用 `.superpowers\sdd\b96\`。
- 发布仍需用户明确批准 ⇒ stage 5 同样 **blocked by design**，不发布。
