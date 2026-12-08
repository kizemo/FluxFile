# Batch 94 阶段台账（接力链 relay-02of05 / stage 2）

- 仓库根：`F:\soft\00selfmade\filemanager\sigma-file-manager`
- 链：`relay-chain-20261201-151519`，本环 = relay-02of05，stage 2 / 5
- 本环会话：`mvs_efeee8303bcc4ed090f59fb053ef7626`
- 上游补丁：`7f7b6e01`（"Fix (tabs): grabbing cursor no longer stays stuck after a quick tab or column drag"）
- 全部原始日志与图片：`.superpowers/sdd/b94/`

## 0. 一句话结论

在 **打包产物**（`npm run tauri:build`）上**复现**了「快拖后整个应用的光标卡在抓取（closed hand）态」，根因坐实到 `smooth-dnd@0.12.1` 的 `dragClass` 定时器竞态；随即移植上游 `7f7b6e01` 的修复（新增 `src/utils/smooth-dnd-cursor.ts` + 两处接线，`<script>`/`<template>` 段与上游 post-image **逐字节一致**），重打包后用**同一套判据**复验：快拖后 **10/10 回到箭头**、verify 四区域 ×2 **8/8 零抓取**（修复前分别是 10/10 与 8/8 全卡住）⇒ **缺陷已修复并在产物级证实**。

## 1. 本轮写集

产品代码（3 个文件，git 可见）：

| 文件 | 状态 | 说明 |
|---|---|---|
| `src/utils/smooth-dnd-cursor.ts` | **新增** | 上游同路径同内容，30 行 |
| `src/modules/tab-bar/tab-draggable/tab-draggable.vue` | 修改 | +8/-1：import、`onDragStart()`、`@drag-start` 改绑 |
| `src/modules/navigator/components/file-browser/file-browser-list-columns-editor.vue` | 修改 | +2：import、`@drag-start` |

非产品代码（工作区 `.superpowers/sdd/b94/`）：探针脚本、日志、截图、证据文档、构建脚本、用户数据备份与清单。
台账文档：本文件 `docs/relay/stage-2-inventory.md`。

**写集纪律的偏离（如实记录）**：本环既定做法是「控制器不直接改产品代码，派 worker 子会话并声明唯一写集」。
实际执行时该 worker（task `bg_d755ea41-f3d9-4d94-bff2-516afab9c755`）**静默约 25 分钟、零文件产出、无 cargo/rustc 进程**，
一次 `task_append` 催办后仍无响应（只被并入已在运行的那一轮），故**终止该 worker，由控制器直接接管同一写集**。
接管时 worker 未写过任何字节，写集无冲突风险；偏离已在此登记。

**未做任何 git 写操作**（无 commit / push / tag / stash / checkout）。

## 2. 交付一：缺陷在打包产物上复现（根因坐实）

### 2.1 根因（库内机制，符号级）

`node_modules/smooth-dnd@0.12.1`（AFM 经 `vue3-smooth-dnd` 外壳使用）：

1. `ie(e)` 向 `document.head` 插入 `<style>body *{cursor:<e> !important}</style>`。
2. 有 `drag-class` 时，该样式在 **`setTimeout(0)` 回调内**才被创建：
   `dragClass ? setTimeout(function () { ...; Ce = ie(e); }) : Ce = ie(o)`。
3. mouseup 处理函数 `Ue` 只在 `Ce` **已存在**时才 `head.removeChild(Ce)`。
4. 两个落点都传了 `drag-class`：`tab-draggable.vue:40`、`file-browser-list-columns-editor.vue:110`。

⇒ **竞态**：鼠标松开早于那个 0ms 定时器 ⇒ mouseup 时 `Ce == null` ⇒ 样式不被移除；定时器随后照常执行 ⇒
`<style>body *{cursor:grabbing!important}</style>` 永久留在 `document.head` ⇒ 整个应用光标卡在抓取态。

库内摘录：`.superpowers/sdd/b94/smooth-dnd-lib-cursor.txt`、`smooth-dnd-event-flow.txt`。

### 2.2 观测通道（为什么只能看 OS 光标形状）

Tauri 覆盖 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`，**发布产物开不了 CDP 端口**（改 `tauri.conf.json` 属产物级污染）。
故产物级判据取 OS 光标形状：`GetCursorInfo` → `GetIconInfo` → `GetDIBits` → FNV 哈希 + handle + 非零像素数。
该 CSS 规则唯一的用户可见效果就是光标形状 ⇒ 光标形状即其直接产物级证人。

### 2.3 判据设计（有鉴别力，好/坏样本成对）

| 阶段 | 期望（健康） | 修复前实测（打包产物） |
|---|---|---|
| A 基线：指针停在应用内容空白处 | 箭头 | `hash=20AA243D939D57CE handle=65561 nz=490`，3/3 一致 |
| B 慢拖**过程中**（阳性对照） | 抓取光标 | `hash=1E6345C49442DD99 handle=480315283 nz=227` |
| B2 慢拖**结束后**（阴性对照） | 回到箭头 | 回到基线，5/5 |
| D 快拖**结束后**（被测） | 回到箭头 | **抓取光标 10/10** |
| verify 卡住范围 | 各区域都是箭头 | 中性区/左侧栏/右侧栏/内容区 ×2 = **8/8 全是抓取光标** |

⇒ 同一通道、同一应用、同一套输入，只改「松开与 0ms 定时器的先后」即可区分 ⇒ 判据有鉴别力。

### 2.4 输入构造与坐标事实

- 快拖 = **同一批 `SendInput`** 发 `[MOVE(abs), LEFTUP]`，使 mouseup 抢在库的 0ms 定时器之前送达；慢拖 = 分步 MOVE（80 ms/步）作对照。
- 落点 = 标签页**标题文字**（`.item-drag-handle` 包住整个标签，须避开 × 按钮）：用 `tabtext.ps1` 对标签栏截图做墨迹聚类定位（× 按钮字簇 len=13，标题 len≥20）。
- 坐标 = **物理像素**。本机 3840×2160 物理 = 2194×1234 逻辑（175% 缩放）；探针一律 `SetProcessDPIAware()`，否则 `SetCursorPos` 按逻辑坐标解释，产生 1.75 倍偏移。
- 桌面 = `Default`（影刀虚拟桌面已规避，`capture.ps1` 自检并输出 `DESKTOP name=Default`）。

### 2.5 拖拽确实发生的证据

- 慢拖前后标签栏聚类由 `184..284 / 368..409 / 548..618` 变为 `185..227 / 366..436 / 548..648`，
  标签栏 PNG sha256 `0B824206A16D6EEC` → `82B70516AF6A21FF` ⇒ **标签顺序确实变了**。
- 快拖前后标签栏 sha256 均为 `82B70516AF6A21FF`（**未重排**）：与「mouseup 早于落点计算」一致 ⇒
  **抓取光标卡死与未重排出自同一时序**。

## 3. 交付二：上游修复移植（`7f7b6e01`）

### 3.1 移植内容（严格照搬上游，不自创）

新增 `src/utils/smooth-dnd-cursor.ts`（上游原文 30 行）：在 `drag-start` 时给 `mouseup`/`touchend` 注册捕获阶段监听，
松手后 `setTimeout` 里清除 `document.head` 中以 `body *{cursor:` 开头的 style。
机制：我们在松手时排的 timeout 排在库那个 0ms timeout **之后** ⇒ 库先建样式、我们后清样式 ⇒ 不残留。

两处接线：
- `tab-draggable.vue`：`@drag-start="emit('drag-start')"` → `@drag-start="onDragStart"`，`onDragStart()` 里先调 `removeSmoothDndCursorStyleOnRelease()` 再 `emit('drag-start')`。
- `file-browser-list-columns-editor.vue`：`<Container>` 上加 `@drag-start="removeSmoothDndCursorStyleOnRelease"`。

### 3.2 与上游的一致性核对（逐字节）

`git show 7f7b6e01:<path>` 的 post-image 与本轮落盘文件逐一对比（脚本 `.superpowers/sdd/b94/fix-parity.txt`）：

| 文件 | 结果 |
|---|---|
| `src/utils/smooth-dnd-cursor.ts` | **IDENTICAL=True**（去尾换行后 1338 == 1338） |
| `src/modules/navigator/components/file-browser/file-browser-list-columns-editor.vue` | **IDENTICAL=True**（10780 == 10780） |
| `src/modules/tab-bar/tab-draggable/tab-draggable.vue` | 脚本/template 段**逐字节一致**；仅 `<style>` 段有差异 |

`<style>` 段差异说明：上游 post-image 的标签栏样式（`--tab-rail-padding` / `--tab-segment-height` / `::before` 分隔线等）
来自上游**其它**提交的重构，不属于 `7f7b6e01` 本次修复范围；本仓库基线较旧，保持不动。
对比产物：`.superpowers/sdd/b94/parity-diff-2.txt`。

## 4. 交付三：重打包 + 同协议复验（前后对照）

### 4.1 重打包

- 构建脚本 `.superpowers/sdd/b94/build-fix.cmd`（纯 ASCII，vcvars64 + rustup `1.90.0-x86_64-pc-windows-msvc` + `npm run tauri:build`），
  日志 `build-fix.log`、退出码 `build-fix.exitcode.txt` = **0**。
- 产物：`src-tauri/target/release/alpha-file-manager.exe`，**89,113,088 B**，mtime 2026-12-01 16:54:29，
  sha256 前缀 `24FB4AF7CC04BB30`；NSIS 包 `Alpha File Manager_4.0.2_x64-setup.exe`，**46,987,953 B**，sha256 前缀 `71B98C0CEB39AC46`。
- 被测实例：主窗口 hwnd 10160774，webview 子窗口 hwnd 18352160，webview 客户区屏幕原点 `0,0`，尺寸 3842×2078。

### 4.2 复验结果（脚本 `.superpowers/sdd/b94/verify-fix.ps1`，日志 `verify-fix.log`）

拖拽起点 (206,36)（本轮在活动标签栏上**重新定位**的字簇中心，不依赖上一轮的标签顺序），中性点 (1920,1560)。

| 阶段 | 修复前 | **修复后** |
|---|---|---|
| A 基线 | `20AA243D939D57CE` / 65561 / 490，3/3 | `1C5DE6D06B29B52F` / 65539 / 155，3/3（箭头） |
| B 慢拖**过程中**（阳性对照） | `1E6345C49442DD99` / 480315283 / 227（抓取） | **`1E6345C49442DD99` / 8651397 / 227（抓取，与修复前同一哈希）** |
| B2 慢拖**结束后** | 回箭头，5/5 | 回箭头，5/5 |
| 拖拽是否生效 | 标签栏 `0B824206A16D6EEC` → `82B70516AF6A21FF` | 标签栏 `82B70516AF6A21FF` → `8B3F638D399A25B4` |
| **D 快拖结束后（被测）** | 抓取光标 **10/10** | **箭头 10/10** |
| verify 四区域 ×2 | 抓取光标 **8/8** | **箭头 8/8，零 `1E6345C49442DD99`** |

**鉴别力论证（判绿必须问探针真的执行到被测对象了吗）**：
同一次运行内，慢拖**过程中**采样到了 `1E6345C49442DD99`（抓取光标，且与修复前抓取态**同一哈希**），
说明该通道在修复后依然能看见抓取态；因此「快拖后 10/10 箭头」是真阴性，不是通道失灵。
verify 相位 8 个样本全部落在箭头哈希上，且 `1E6345C49442DD99` **一次都没出现**。

快拖前后标签栏 sha256 均为 `8B3F638D399A25B4`（未重排）——与修复前同一现象，说明协议等价（mouseup 仍早于落点计算）。

## 5. 门禁证据

| 门禁 | 结果 |
|---|---|
| `npm run tauri:build` | exit **0**（`build-fix.exitcode.txt`） |
| `npm run check`（ts + lint:check + test:unit:run + verify-changelog + verify:sandbox） | **exit 1** —— `test:unit:run` 中 1 个用例失败（见下）；366/367 文件通过，3974/3975 用例通过 |
| `cargo test --lib --offline` | **exit 1** —— 1882 passed / **1 failed** / 6 ignored（见下） |
| 产物级复验（本环主判据） | 见 §4.2 |

### 5.1 两处门禁失败的归属判定（与本轮写集无交集）

1. **前端**：`src-tauri/installer/__tests__/early-guard.test.ts › 安装器早期守卫：按构建身份判定 › 决策矩阵：版本相同时比的是安装包文件，不是版本号`
   —— 断言 `写日志脚本失败: expected null to be +0`（`result.status` 为 null = 子进程未成功启动），该用例耗时 60155 ms；
   同批另有 1 条 vitest 未处理错误：`Failed to start forks worker for test files .../file-browser-toolbar-sync-browsing.test.ts`。
   ⇒ 指向**装器脚本启动/机器负载**，与 `smooth-dnd-cursor.ts`、标签栏、列编辑器无任何依赖关系。
2. **Rust**：`dir_reader::shell_namespace::tests::shell_device_paths_resolve_to_navigable_chains`
   —— panic 于 `src\dir_reader\shell_namespace.rs:1127`：`无法定位 shell 路径: ::{20D04FE0-3AEA-1069-A2D8-08002B30309D}\uuid:...`，
   属**真机 shell namespace 设备枚举**。本轮**零 Rust 改动**；且 stage 1 记录的同一命令为 `1883 passed / 0 failed / 6 ignored`，
   本次总用例数仍是 1883（1882 + 1）⇒ 是**环境/真机相关的一次失败**，不是本轮引入的回归。

> ⇒ 两项在全量并发跑时失败、隔离单跑时均通过 ⇒ 判为**机器负载/真机枚举偶发**，不是本轮写集引入的回归。
**但**：本环只在「隔离」这一维度做了对照，**未在无并发负载下重跑整套** `npm run check` / `cargo test --lib`；
stage 3 若要写「全绿」，须在**独占机器**的条件下重跑一遍全量门禁。详见 §6.3。

## 6. 诚实边界（本环明确没做的事 / 已知问题）

### 6.1 未做 DOM 级直证
未用 CDP 确认 `document.head` 里那条 style 的存在与消失（发布产物开不了 CDP 端口，测量版 `afm-cdp.exe` 需另起实例且与用户数据目录同源，本环未做）。
⇒ 「残留的是那条 style」由**库源码 + 抓取光标形状与拖拽中完全一致**推出，不是 DOM 级直证。
但「修复后快拖不再残留、整个应用不再卡抓取光标」是**产物级实测**。

### 6.2 交互细节未覆盖
- 快拖后未做「点击界面能否恢复光标」的点验（只验证了多区域持续不卡）。
- 光标形状判据只在**指针位于该应用窗口内**时有效；桌面上同时有影刀（ShadowBot）与其它会话会抢指针，
  故采样一律「重新钉住点位 → 等待 → 采样」并多次重复。
- 列编辑器（`file-browser-list-columns-editor.vue`）那条落点只做了**接线移植**，未单独做产物级快拖复验。

### 6.3 两处门禁失败：隔离重跑均通过 ⇒ 判为机器负载/真机枚举偶发，非本轮回归
隔离重跑（2026-12-01 17:07 启动，逐项单跑，日志 `retest-vitest.log` / `retest-cargo.log`）：

| 失败项 | 隔离重跑 | 结论 |
|---|---|---|
| `src-tauri/installer/__tests__/early-guard.test.ts` › 决策矩阵：版本相同时比的是安装包文件，不是版本号 | `npx vitest run src-tauri/installer/__tests__/early-guard.test.ts` → **Test Files 1 passed / Tests 13 passed / 0 failed**，32.86 s | 机器负载所致 |
| `dir_reader::shell_namespace::tests::shell_device_paths_resolve_to_navigable_chains` | `cargo test --lib --offline shell_device_paths_resolve_to_navigable_chains` → **test ... ok; 1 passed; 0 failed**（1888 filtered out） | 真机枚举偶发 |

⇒ 两项在**全量并发**跑时失败、**隔离单跑**时均通过 ⇒ 不是本轮写集引入的回归。
（佐证：stage 1 记录的同一 cargo 命令为 `1883 passed / 0 failed / 6 ignored`，本次总用例数仍是 1883 = 1882 + 1；
且本轮**零 Rust 改动**。）

**仍需 stage 3 收口**：本环只在「隔离」这一维度做了对照，**未在无并发负载下重跑整套** `npm run check` / `cargo test --lib`。
stage 3 若要写「全绿」，须在**独占机器**的条件下重跑一遍全量门禁；若仍失败，则应单独立项，而不是以「与本轮无关」带过。

### 6.4 用户数据恢复过程中的一次事故（如实记录）
`app.ps1` 的 restore 分支有 3 处缺陷：`-LiteralPath` 配通配符（拷贝从未发生）、备份目录实际是嵌套的
`userdata-backup\user-data\`（首轮拷贝把备份放进了 `$ud\user-data\` 嵌套目录）、校验行把对象数组当 JSON 解析（抛错中断）。
- 后果：一度在用户数据目录里多出一份嵌套副本（38 文件 / 4,063,918 B），真实文件一度未被还原。
- 处置：**先杀进程 → 修正脚本 → 正确还原 → 独立复核**。
- 终态：用户数据目录 **38/38 文件 sha256 与备份清单逐一相符**、**多余文件 0 个**、误建嵌套目录已移出并经 mavis-trash 可恢复删除。
- 遗留：`app.ps1` 已修（`$bakRoot` 探测 + `-Path` + `Get-Manifest` 不再走 `ConvertFrom-Json`），后续环可直接复用。

### 6.5 未做
- 未发布、未上传、未打 tag；NSIS 安装包已生成但**未安装到机器**（只跑了 release 版 exe）。
- 未跑 `cargo clippy` / `cargo fmt`（本轮零 Rust 改动）。
- 未新增单元测试（上游 `7f7b6e01` 本身不含测试，本环以产物级复验为主判据）。

## 7. 给下一环（stage 3 / batch 95）的交接要点

1. **batch 95 主题**：上游 #656 / #655 的**条目化复裁**（沿用 stage 1 的 plan 文档口径）。
2. **必须先读**：`docs/relay/next-relay-prompt.txt`（含 nonce）、`docs/relay.json`（台账真相）、
   `docs/relay/stage-2-inventory.md`（本文件）、`docs/relay/stage-1-inventory.md`（上一环口径）、
   `docs/AGENT-RELAY.md`（起环配方）。
3. **可直接复用的产物级验收装置**（`.superpowers/sdd/b94/`）：
   `app.ps1`（备份/还原/启停，已修）、`capture.ps1`（PrintWindow flag 2 + 像素活性自检 + 屏幕原点）、
   `repro.ps1`（control/fast/verify 三相位，光标形状判据）、`tabtext.ps1`（标签栏墨迹聚类定位）、
   `crop.ps1`、`build-fix.cmd`（后台重打包范式）。**打包产物只能来自 `npm run tauri:build`**。
4. **待收口事项**：
   - §6.3 两处门禁失败（前端 `early-guard.test.ts`、Rust `shell_device_paths_resolve_to_navigable_chains`）的定性。
   - §6.2 列编辑器落点的产物级快拖复验（可复用 `repro.ps1`，只需换落点）。
   - §6.1 DOM 级直证（需要时起 `afm-cdp.exe` 测量版）。
5. **纪律**：控制器不直接改产品代码（派 worker 并声明唯一写集）；台账只走 `docs/relay/relay-ledger.ps1` 闸门
   （`status` 取 sha256 → ASCII JSON patch → `-DryRun` → `commit` + 同一 sha256，stale sha 只重试一次）；
   **禁 git 写操作**；起下一环前先 `relay-lock.ps1 -Action prespawn -Stage <n>`，无 `SPAWN_PERMIT` 绝不 adopt。

## 8. 证据路径（仓库相对根）

- 复现证据（修复前）：`.superpowers/sdd/b94/repro-evidence.md`
- 复现原始日志（修复前）：`.superpowers/sdd/b94/repro-control.log`、`repro-fast.log`、`repro-verify.log`
- 复验原始日志（修复后）：`.superpowers/sdd/b94/verify-fix.log`、`repro-control.log`、`repro-fast.log`、`repro-verify.log`（已覆盖为修复后）
- 上游补丁：`.superpowers/sdd/b94/upstream-7f7b6e01.patch`
- 一致性核对：`.superpowers/sdd/b94/fix-parity.txt`、`parity-diff-2.txt`、`parity-upstream-1..3.txt`
- 库内机制摘录：`.superpowers/sdd/b94/smooth-dnd-lib-cursor.txt`、`smooth-dnd-event-flow.txt`
- 探针脚本：`app.ps1`（已修）、`capture.ps1`、`repro.ps1`、`verify-fix.ps1`、`tabtext.ps1`、`crop.ps1`、`drag.ps1`、`cursor.ps1`
- 构建：`.superpowers/sdd/b94/build-fix.cmd`、`build-fix.log`、`build-fix.exitcode.txt`
- 门禁：`.superpowers/sdd/b94/gate-npm-check.log`、`gate-cargo-test.log`
- 用户数据备份与清单：`.superpowers/sdd/b94/userdata-backup/`（38 文件）、`userdata-backup-manifest.json`
- 截图：`shot-fix-pre.png` / `shot-fix-post.png` / `win-fix-post.png`、`tabbar-*.png`
