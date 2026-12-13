# 批次 63 · 删除 10 万条目目录时界面「无响应」· 根因与修复交接

- 日期：2026-12-12
- 上一棒：`docs/handoff-2026-12-12-b62-w19c-single-dir-entries.md`（批次 62）
- 台账：`docs/open-items-2026-11-24.md`（§0 最近更新 / §1 已闭合 / 变更记录）
- 本棒范围：用户报障「在 FluxFile 里删 `.superpowers/sdd/w19c/fixture-bad`（10 万条目）与 `fixture-good`（200 条目）两个目录，界面无响应」⇒ 排查并修复。

---

## 一、症状与根因

### 1.1 用户看到的现象

在 FluxFile 内删除两个目录后，界面无响应，随后弹出原生框「界面渲染进程已崩溃，是否重启应用？」。

### 1.2 根因（已坐实，日志逐条可查）

**不是删除作业失败，而是看门狗把「心跳迟到」误判成了「渲染进程崩溃」。**

事故窗口（`%LOCALAPPDATA%\com.fluxfile.app\logs\FluxFile.log`，已抽到 `.superpowers/sdd/w19c/log-window-02xx.txt`）：

| 时刻 | 事件 | 含义 |
| --- | --- | --- |
| 02:15:31 | 应用启动 | |
| 02:15:35 | `[global-search] falling back to a full rescan, blocker=WatcherNotReady` | 启动后对 E:/ 做全盘重扫 |
| 02:24:56 | 删除作业开始（2 路径，`use_trash=false`，预扫 334 ms / items=100202） | 用户发起永久删除 |
| 02:29:44 | 删除作业结束 **288.05 s、cancelled=false、deleted_items=100202、failed=false** | **后端完全正常** |
| 02:30:49 | `window-hung detected for window main (no heartbeat for 77450 ms), reloading it` | 看门狗误判 ⇒ reload |
| 02:31:51 | `recovery failed for window main; prompting the user` | 升级为原生 MessageBox |
| 02:32:09 | `the frontend is alive again; the native prompt latch is released` | 界面其实一直活着 |

同窗并发的第二股压力：**E:/ 全盘重扫 1814,804 ms / 750,918 条**（02:15:35 → 02:45:53），跨越整个删除窗口。

看门狗节律（`.superpowers/sdd/w19c/log-guard-cadence.txt`）：30 次 tick 耗时 375 s（~12.2 s/tick，**6 倍慢**）⇒ 连独立线程都排不上队；心跳最长断流 **174,293 ms**（历史正常 5,000 ms、历史最大 4,982 / 7,416 / 4,973 ms）。

⇒ **因果链**：批量删除（10 万文件）+ 全盘索引重扫（75 万文件）双重 IO 压满主机 ⇒ 主线程派发不出心跳 ⇒ 心跳断 174 秒 ⇒ 看门狗按「无进程旁证 + 超时 ⇒ 判卡死」旧规则 reload ⇒ 60 秒恢复未完成 ⇒ 弹原生崩溃框。**界面并未崩溃。**

### 1.3 本机量级佐证

`.superpowers/sdd/w19c/bench-delete.report.txt`：F: 盘上创建 100,000 个空文件耗时 174,436 ms、删除耗时 151,818 ms（~1.5–1.7 ms/文件）⇒ 288 秒的删除属**正常量级**，不是异常。

### 1.4 已排除的假设

| 假设 | 排除依据 |
| --- | --- |
| 渲染进程真的崩了 | `.superpowers/sdd/w19c/log-vanish.txt`：全天仅 00:32:32 一条子进程消失，**在事故窗口之前** |
| 10 万条 IPC 洪水 | `DeleteOutcome.deleted_paths` 只记顶层路径；进度事件 1,350 条只写 `statusCenterStore`，无 IPC |
| 标签页预先打开夹具目录 | `user-workspaces.json` 无相关标签页 |
| 索引写入（tantivy）抢资源 | 删除窗口内 tantivy 零活动 |
| 目录监听器递归爆量 | `dir_watcher` 非递归 + 有界队列（8192 通道 / 100,000 缓冲，溢出置 `overflowed`） |
| 同步命令堵主线程 | `delete_job.rs` 走 `tokio::spawn` + `spawn_blocking`，扫描/删除全程不在主线程 |

---

## 二、修复方案（两侧同时覆盖）

只做一侧都不够：只放宽判定会削弱真崩溃兜底；只降压仍会在别的重负载下误判。

### 2.1 别误判

**新增 `src-tauri/src/busy.rs`**（纯 `std::sync::atomic`，**刻意不依赖 tauri** —— 测试二进制一旦链接 `tauri::AppHandle` 会在加载阶段以 `STATUS_ENTRYPOINT_NOT_FOUND` 崩掉，故该模块必须可单测）：

- `BusyGuard::host()`：后台重 IO 登记（如全盘索引扫描）；`BusyGuard::foreground()`：用户发起的重 IO 登记（如批量删除）；`Drop` 自动注销。
- `host_busy()` / `foreground_io_active()` / `host_busy_count()` / `foreground_io_count()`。
- 4 条单测：空闲、foreground 计数、host 不标 foreground、嵌套计数。

**`src-tauri/src/webview_guard.rs`**：

- 新增 `BUSY_HUNG_TIMEOUT_MS = 300_000` 与纯函数 `hung_timeout_ms(host_busy: bool)`（繁忙 ⇒ 300 s；否则仍是 `20_000 × 3 = 60 s` 旧口径）。
- `decide_health(...)` 增加第 6 个参数 `host_busy: bool`，`WindowHung` 判定改用 `hung_timeout`。
- **`RendererCrashed`（有「进程消失」旁证）路径不放宽** ⇒ 真崩溃的兜底能力不变。
- 新增单测：`hung_timeout_switches_on_busy`、`busy_host_defers_the_hung_verdict`（61 s 不忙⇒卡死 / 61 s 忙⇒Healthy / 174 s 忙⇒Healthy / 301 s 忙⇒卡死）、`busy_host_does_not_weaken_the_crash_evidence_path`。

**`src-tauri/src/webview_guard_runtime.rs`**：

- `tick()` 内用**三个互相独立的信号**判定「主机繁忙」，任一成立即算繁忙：
  1. **看门狗自身 tick 超时**（`overrun_ms ≥ 5_000`）—— 连独立线程都排不上队 ⇒ 机器被压满；
  2. **主线程往返探针**（`probe_main_thread_latency`：`run_on_main_thread` + `recv_timeout(2 s)`，超时返回 `u64::MAX`）—— 直接证明主线程是否被堵 ⇒ 把「心跳迟到」与「主线程被堵」这两件事从间接旁证变成直接读数；
  3. **显式登记**（`busy::host_busy()`）。
- 周期 alive 日志增列 `busy=` 与三个分项读数（`busy={} (explicit={} overrun_ms={} main_thread_ms={})`），下次再出同样的事不必再猜。
- **恢复超时且仍繁忙 ⇒ 推迟原生提示框**（保留 `RecoveryState`，不 `reset_recovery`），等机器闲下来再升级 ⇒ 用户正删 10 万文件时不会看到「渲染进程已崩溃」的框。

### 2.2 别压满

- `src-tauri/src/delete_job.rs:425`：`spawn_blocking` 闭包内登记 `crate::busy::BusyGuard::foreground()`（覆盖预扫 + 永久删除 / 回收站搬运全程）。
- `src-tauri/src/global_search/scan.rs:907`：`scan_drive` 内登记 `crate::busy::BusyGuard::host()`；walk 循环每 128 项检查 `crate::busy::foreground_io_active()`，为真则 `sleep(100 ms)` 给用户发起的删除让路。
- 让路判据只看 `foreground_io_active()` ⇒ 扫描不会因为「自己」被判定成前台而自锁。

### 2.3 被否决的方案（附理由，防重开）

- **前端心跳改 Web Worker**：Worker 的消息同样要主线程派发才能 `invoke`，对「主线程 / 渲染器被饿死」不对症 ⇒ 取消。改为后端侧解决，**前端零改动**。
- **只做一侧**：见上。

---

## 三、验证

### 3.1 Rust 单测（已过）

`.superpowers/sdd/build-fb4.cmd cargo-test`（本机 `~/.cargo/bin` 无 `cargo.exe` shim 且 stable 工具链标准库是残缺桩，**必须**走 `.superpowers/sdd/build-fb4.cmd`，它注入 MSVC + 锁 1.90.0 工具链 + 预检 `libcore` 残缺）：

```
test result: ok. 1948 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 31.35s
```

日志：`.superpowers/sdd/cargo-test-guarded.log`。
首次失败是自身漏改：`webview_guard.rs` 两处多行测试调用（16 空格缩进、`false` 后无逗号）漏补 `host_busy` 参数，已用 `replace_all` 补齐后复跑全绿。

### 3.2 门禁与打包（盘上回读）

**打包**：`.superpowers/sdd/build-fb4.cmd` → **exit 0**（日志 `reports/build-guarded.log`）。

| 产物 | 盘上实测 |
| --- | --- |
| `src-tauri\target\release\fluxfile.exe` | **89,792,000 B**，mtime 2026-12-12 11:17:07 |
| `src-tauri\target\release\bundle\nsis\FluxFile_5.0.1_x64-setup.exe` | **47,575,142 B**，mtime 11:18:12 |
| `release\local-builds\` | 11:18:15（`publish-bundle-to-release.mjs` 只复制、不上传） |

**门禁**：`cmd /c "npm run check > .superpowers\sdd\w19c\check.log 2>&1"` → **exit 0**（后台任务 `bg_3bf9d9c2` 终态 succeeded）。
日志 `.superpowers/sdd/w19c/check.log` = **20,012 B**，mtime 12:46:47。链序（从 `package.json` 读出，共 11 道）：

| # | 闸门 | 盘上实测 |
| --- | --- | --- |
| 1 | `ts`（`vue-tsc --build`） | 无 error |
| 2 | `lint:eslint:check`（`eslint . --max-warnings 0`） | 0 warning / 0 error |
| 3 | `lint:stylelint:check` | 0 warning |
| 4 | `test:unit:run`（vitest **两趟**，见 `scripts/vitest-run.mjs`） | 第一趟（轻量并发）：`Test Files 384 passed (384)` / `Tests 4140 passed (4140)` / `Duration 285.72s`；第二趟（三个拉 PS 5.1 的重文件串行）：`Test Files 3 passed (3)` / `Tests 32 passed (32)` |
| 5 | `verify-changelog` | 通过 |
| 6 | `verify:readme` | 通过 |
| 7 | `verify:changelog-language` | 通过 |
| 8 | `verify:commit-subject-language` | 通过 |
| 9 | `verify:sandbox` | `[sandbox-gate] OK  全部扩展入口通过` |
| 10 | `verify:tokens` | `TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6` |
| 11 | `verify:icons` | `ICON_AUDIT total=134 named=113 unnamed=21 known=21 new=0` |
| 12 | `verify:sliders` | `SLIDER_NAMES_OK sliders=10 named=10` |

补充口径：全日志 `ERR!|FAIL |Error:|error TS|npm ERR` 命中 **0** 行。
**门禁与真机验收是串行的**（守卫验收测试要独占应用实例）：门禁被 `finish-chain.ps1` 串在「等 `PHASE3_DONE` → 停本仓 release 实例 → 跑 `npm run check」` 之后；门禁跑完后 `Get-CimInstance Win32_Process Name='fluxfile.exe'` = **NONE**（无残留实例）。

---

## 四、真机验收装置

| 装置 | 路径 | 说明 |
| --- | --- | --- |
| 夹具生成 | `.superpowers/sdd/w19c/make-fixture.ps1` | 10 万空文件 / 10 子目录；200 文件 / 2 子目录。靶子根 `...\w19c\repro\` **只含 `fixture-bad` 与 `fixture-good` 两个目录** ⇒ Ctrl+A 恰好选中这两个，与事故的「2 路径 / items=100202」同形 |
| 验收脚本 | `.superpowers/sdd/w19c/accept-del-hang-v4.ps1` | **当前唯一可用的版本（v4）**。纯 ASCII（中文按钮名用码点构造，规避 PS 5.1 无 BOM 按 ANSI 读坏的坑）；**每个点击目标都必须由 UIA 矩形解析出来，找不到就 dump 并退出，绝不猜坐标**；流程 = 点 `fixture-bad` 行 → 底部「全选」→ 底部「菜单」→ 菜单浮层**图标行最右的垃圾桶** → 下拉里「从驱动器中删除」→ 确认框「删除」→ 观察 600 s → 导出日志增量与截图 |
| 产物目录 | `.superpowers/sdd/w19c/accept4/` | `accept-run.txt`（逐步日志）、`app-log-delta.txt`（应用日志增量）、`app-log-marks.txt`（命中 `delete/hung/recovery/busy/heartbeat/watchdog` 的行）、`0*.png` / `obs-*.png`（屏幕合成实拍） |

### 4.1 验收脚本版本史（**前三个版本都失败了，不要重试**）

| 版本 | 做法 | 为什么不行 |
| --- | --- | --- |
| v1 `accept-del-hang.ps1` | 键盘注入：Alt+2 → Ctrl+L 输路径 → Ctrl+A → Shift+Delete | 只调了 `SetForegroundWindow` 没验证前台归属；文件列表也没有 DOM 焦点 ⇒ **按键根本没送达应用**，却看起来像「删除没反应」 |
| v2 `accept-del-hang-v2.ps1` | UIA 按名字找文件行 | **Chromium 不把文件列表的表格行暴露成 `ListItem`**；按名搜只能命中同名散散元素 ⇒ 行定位失败 |
| v3 `accept-del-hang-v3.ps1` | 窗口相对偏移点击行 + 期待确认框 | 脚本**误判**：它以为「从驱动器中删除」确认框已打开，实际盘上截图 `accept3/04-dialog.png` 证明**根本没有对话框**（行被选中、状态栏显示「已选择 1 个项目」，Ctrl+A 与 Shift+Delete 都没生效）⇒ v3 的「退出码 8 / 对话框保留」结论**作废** |
| **v4 `accept-del-hang-v4.ps1`** | 改走**真实用户路径**（底部「菜单」→ 图标行垃圾桶 → 下拉「从驱动器中删除」→ 确认框「删除」） | **可用**（见 §六） |

### 4.2 界面事实（读源码 + UIA 实测确认，改脚本前先看这张表）

- **永久删除的入口在「菜单」浮层的图标行里**（`src/modules/navigator/components/file-browser/file-browser-actions-menu.vue:388-399`）：该 `<Button>` 内只有 `<Trash2Icon>`，**没有 aria-label、没有 title** ⇒ UIA `Name` 是**空串**，只能靠位置定位（实测 `1427,393,56x49`）。
- 该垃圾桶是 `DropdownMenu` 的触发器，**下拉里两项**：第 1 项「移至垃圾箱」= **回收站**（**绝不能点**：10 万文件进回收站会污染用户磁盘），第 2 项「从驱动器中删除」= **永久删除**（`emitAction('delete-permanently')`）。
- 动作映射：`delete` → `deleteItems(entries, true)`（回收站）；`delete-permanently` → `deleteItems(entries, false)`（永久删除 + 弹确认框）（`src/composables/use-dir-entry-actions.ts:763-768`）。
- 确认框文案：标题「从驱动器中删除」、按钮「删除」（`src/localization/messages/ch.json:1118-1124`）。
- **文字菜单项里没有删除**（菜单共 13 个文字项：复制 / 打开方式… / Shell 扩展 / 在终端中打开 / 压缩 / 在新标签页中打开 / 复制路径到剪贴板 / 新的 / 局域网共享 / 属性 / 添加到收藏 / Git 两项）⇒ 只搜「删除」二字必然落空。
- 快捷键（`src/stores/runtime/shortcuts.ts:358-397`）：`selectAll`=Ctrl+A、`deletePermanently`=Shift+Delete，监听挂在 `document` capture 阶段。


### 关键事实（验收用）

- 永久删除的对话框按钮文案：`deleteIrreversibly.delete` = 「删除」，标题「从驱动器中删除」（`src/localization/messages/ch.json`）。
- 快捷键：`Ctrl+L` 地址栏、`Alt+2` 导航器页、`Ctrl+A` 全选、`Shift+Delete` 永久删除（`src/stores/runtime/shortcuts.ts`）。
- 界面语言：`user-settings.json` 的 `language.locale = "ch"`（中文），中文 locale code 是 `ch` 不是 `zh`。

---

## 五、本轮工具坑（供下棒复用）

1. **`cd /d` 是 cmd 语法，在本会话的 PowerShell shell 下报 `Set-Location: 找不到接受自变量`** ⇒ 跑 `.cmd` 时不要在前面加 `cd /d`，脚本内部自己会切目录。
2. **`.superpowers/sdd/*.cmd` 必须纯 ASCII**（cmd.exe 按系统 ANSI 代码页解析）；**`.ps1` 同理不能带中文注释**（PS 5.1 无 BOM 按 ANSI 读）⇒ 本轮验收脚本全 ASCII，中文按钮名用 `[char]0x5220 + [char]0x9664` 构造。
3. **看门狗「alive」日志每 30 个 tick 才打一条** ⇒ 判据要挑对行（`busy=` 字段就在那行）。
4. `PrintWindow(hwnd, hdc, 2)` **不渲染 overlay 层** ⇒ 对话框必须用屏幕 DC `CopyFromScreen` 实拍。
5. **Chromium 把文件列表的行暴露成 `Button`**（不是 `ListItem`），`Name` 是整行单元格文本拼接（如 `fixture-bad 10 个项目 0 B 27分钟前 …`）⇒ 行定位用「**名称前缀匹配 + 矩形**」，不要按 ControlType 找 ListItem。
6. **Radix 菜单打开时，Chromium 只暴露浮层子树**，状态栏按钮（「显示项目 / 全选 / 取消全选 / 菜单」）会**全部消失** ⇒ ① 脚本开头必须先点列表空白处**关掉上一轮遗留的菜单**，否则永远找不到「全选」；② **菜单开着时再点「菜单」按钮是把它点关** ⇒ 点完要轮询 `MenuItem` 数量确认菜单真的开着。
7. **Radix 菜单/浮层的 UIA 枚举有竞态** ⇒ 枚举菜单项必须**轮询重试**，一次 `count=0` 不能判「不存在」（本轮首跑正是被这个坑成假阴性）。
8. **向 WebView2 送 Ctrl+A / Shift+Delete 无效**（v3 实测：行选中成功但两项都没发生，状态栏仍是「已选择 1 个项目」）⇒ 别再依赖键盘快捷键，走真实鼠标点击菜单路径。
9. **Radix 菜单里的图标按钮没有可访问名**（垃圾桶按钮 `Name` 为空串）⇒ 只能按「**浮层内、第一行文字项上方、最右一个**」定位；同时必须排除标题栏（放大镜也在右上方）⇒ 判据加「Top 不低于第一行文字项 140 px 以上、宽高 ≤ 120 px」。
10. **按钮「删除」在状态栏与确认框里同名** ⇒ 确认框按钮要按「**在窗口中部**且**不在底部 20%**」二次筛选，不能只按名字找第一个。
11. **设置页入口按钮在 UIA 树里的真名是「打开设置」**（码点 `0x6253 0x5F00 0x8BBE 0x7F6E`），**不是「设置」** ⇒ 第二轮验收脚本按「设置」精确匹配必然 `NOT_FOUND` 并中止整轮（`start-rescan.ps1` 已按真名修好）。**教训：拿名字之前先把 UIA dump 落盘看真名，别按界面直觉猜。**
12. **`SFM_E2E_SCAN_ROOTS` 只在 debug 构建生效**（`src-tauri/src/global_search/scan.rs:996` 的 `#[cfg(debug_assertions)]`，`:1036` 的 release 分支恒 `None`）⇒ release 产物不能靠它触发扫描。release 下可用的确定性负载源是**启动自动扫描**（前端启动即触发一次全盘扫描，后端落 `[global-search] falling back to a full rescan, blocker=WatcherNotReady`）⇒ 第三轮改用它当事故同形负载，不再依赖设置页点按钮。
13. **看门狗的「浏览器进程还在吗」依赖「WebView2 浏览器进程是宿主的后代」**（`webview_guard.rs:259` 的 `scan_webview_processes()` → `collect_webview_pids(&entries, host_pid)`）。**release 产物被重启**（先杀旧实例、再起新实例）时，WebView2 可能**复用上一实例遗留的浏览器进程**（旧宿主已死 ⇒ 父进程消失）⇒ 新实例的 webview2 不再是它的后代 ⇒ `snapshot.has_browser()` 恒为 `false` ⇒ `inner.browser_seen` 永为 `false` ⇒ `expect_browser=false` ⇒ **`BrowserProcessGone` 这条崩溃检测通道在该实例内整体失效**。实测：第三轮 8 条 alive 行全是 `browser_alive=false`，而第一轮**同一个 release 二进制** 8 条全是 `true`。这是**既有实现的弱点，不是本批改动引入**（本批没碰进程扫描），但它会让「零崩溃框」这类结论变弱 ⇒ 判读时必须区分「判定通过」与「判定通道没开」。
14. **验收时应用挂在 Agent 后台任务树下 ⇒ 可能被外部 `TerminateProcess` 收掉，且不留任何痕迹**。第三轮实测：应用在 **12:27:41** 静默消失（删除已完成 5.5 分钟后、tantivy 合并 134 MB 索引期间）。排除过程：Windows Application 日志无 Id 1000/1001/1026/1002、无 WER 报告目录、`Microsoft-Windows-Resource-Exhaustion-Detector` 无 Event 2004/2019/2020、`user-stats.json` 未回写（⇒ **非优雅退出**）、Rust panic 文本未出现在任务输出里 ⇒ 判为「**外部强杀，未定性**」。教训：拉起应用时把 stdout/stderr **落盘到文件**，否则产品崩溃与被环境回收无法区分。
15. **机器压到 97.5% CPU 时，Agent 的新 shell 会起不来**：`bash` 工具报 `AGENT_SHELL_UNAVAILABLE: pwsh (unexpected-shell-version)` 与 `Parent-death guardian target registration timed out` ⇒ 压载轮里**别指望能临时起新进程取数**，取数要在压载前备好（脚本一次性把日志增量、marks、SUMMARY、截图全部落盘）。
16. **同一 PowerShell 进程里 `Add-Type` 同名类会炸**（`Cannot add type. The type name 'Native' already exists.`）⇒ 不同脚本用不同类型名（本轮：`NativeUiReady` / `NativeRescan`）。**UIA 查应用窗口不能只查一次**：进程启动后窗口约 10 s 才出现 ⇒ 必须轮询等待。
17. **应用日志里的扫描标记会跨实例残留**：旧实例的 `scan root timings` 行落在同一字节窗口内会被误配 ⇒ 取日志偏移必须取在**杀完旧实例之后**（本轮已改为 `LOG_START_BYTES_AFTER_KILL`）。

---

## 六、验收结论

（本节全部数字由**盘上产物回读**，未从任何摘要抄写。）

### 6.1 第一轮 · 空载基线（产物目录 `.superpowers/sdd/w19c/accept4/`）

| 判据 | 盘上实测 | 结论 |
| --- | --- | --- |
| 删除作业 | `scan finished in 172.2518ms: cancelled=false items=100214 files=100200 directories=14 bytes=0` → `finished in 33.5304075s: cancelled=false deleted_items=100214 freed_bytes=0 total_items=100214 files=100200 directories=14 failed=false error=None` | 10 万条目 **33.53 s** 删完、零失败、后端完全正常 |
| 看门狗误判 | `accept4/accept-run.txt` 末行 `SUMMARY hung=0 recoveryFailed=0 busyTrue=5 deleteLines=56` | **零 `window-hung detected`、零 `recovery failed`、零原生崩溃框** |
| 繁忙分支是否真被走到 | alive 行 5 处 `busy=true (explicit=true overrun_ms=798 main_thread_ms=0)` / `496` / `382, main_thread_ms=5` / `793` / `667`；对应 `windows=[main:988ms / 1640ms / 3613ms / 0ms / 0ms]` | 新诊断列已生效，繁忙分支**确实被走到**（空载轮靠「显式登记」+「tick 超时」两个信号） |

### 6.2 第三轮 · 事故同形重负载（产物目录 `.superpowers/sdd/w19c/accept6/`）

**负载形态（与事故同形）**：release 产物启动即触发全盘重扫（`falling back to a full rescan, blocker=WatcherNotReady`，12:17:35，**启动后 10 s**），与「10 万条目永久删除」同窗并发，再叠 20 个 CPU burner（12:18:11 实测 `CPU_LOAD=97.5%`）。

| 判据 | 盘上实测 | 结论 |
| --- | --- | --- |
| 事故同形负载确实同窗发生 | `scan root timings: root=E:/ elapsed=485420ms indexed=750906 depth=9 enumerate_ms=474736 index_write_ms=10684`（12:17:35→12:25:36）+ `root=F:/ elapsed=245401ms indexed=408807 depth=9 enumerate_ms=236643 index_write_ms=8758`（12:17:35→12:21:35） | **E:/ 75 万条目全盘重扫**与 10 万条目删除同窗并发 ⇒ 与事故（E:/ 750,918 条目 / 1814.8 s）同形 |
| 删除作业 | `scan finished in 137.7474ms: cancelled=false items=100214 files=100200 directories=14 bytes=0` → `finished in 55.163732s: cancelled=false deleted_items=100214 freed_bytes=0 total_items=100214 files=100200 directories=14 failed=false error=None` | 10 万条目 **55.16 s** 删完、零失败（空载轮 33.53 s；压载下变慢但仍然正常） |
| 事故的两个症状是否复现 | `phase3-run.txt` 末行 `SUMMARY hung=0 recoveryFailed=0 busyTrue=6 aliveLines=8 maxHeartbeatGapMs=3948 oldThresholdWouldFire=False deleteFinishedLines=2 scanTimingLines=2`；`accept6/accept-run.txt` 末行 `SUMMARY hung=0 recoveryFailed=0 busyTrue=6 deleteLines=77` | 全窗 **`window-hung detected` 0 条**、**`recovery failed` 0 条**、**原生崩溃框 0 次** ⇒ 用户看到的「无响应 + 界面渲染进程已崩溃」两个症状**都没有复现** |
| 繁忙分支是否真被走到 | alive 行 6 处 `busy=true (explicit=true overrun_ms=651 / 387 / 383 / 412 / 346 / 434 main_thread_ms=0)`，2 处 `busy=false (explicit=false overrun_ms=581 main_thread_ms=4)` | 繁忙分支**确实被走到**（显式登记 + tick 超时两个信号同时成立） |
| **判别性强度（诚实边界）** | `maxHeartbeatGapMs=3948`、`oldThresholdWouldFire=False` | **本轮心跳最大断流只有 3.9 s，从未越过旧的 60 s 阈值** ⇒ **本轮本身不构成「旧阈值会误判」的判别性证据**；判别性证据来自 ① 事故日志本身（心跳断流 **174,293 ms**）② Rust 单测（空闲 61 s 判卡死 / 繁忙 61 s 与 174 s 均不判 / 繁忙 301 s 才判）。**不能把本轮说成「旧阈值在同样负载下也会弹框」—— 那是没有证据的说法。** |
| 应用存活窗口 | 应用 12:17:25 启动 → **12:27:41 静默消失**（日志最后一行是 tantivy `Starting merge`；`obs-027.png`（12:27:00）拍到窗口，`obs-030`（12:28:00）缺失） | 覆盖窗到 12:27:41 为止；**终止原因未定性**（无 Application 事件、无 WER、无资源耗尽事件、`user-stats.json` 未回写 ⇒ 非优雅退出 ⇒ 判为外部强杀，见 §五 坑 14） |
| 崩溃检测通道是否开着 | 8 条 alive 行**全部** `browser_alive=false`（第一轮同一 release 二进制 8 条全 `true`） | 该实例的 `BrowserProcessGone` 通道**整体失效**（`expect_browser` 恒 false，既有实现弱点，见 §五 坑 13）⇒ **「零原生崩溃框」这一条必须叠加这个限定读**：它证明「看门狗没有误判成卡死」，但该实例同时也没法通过「浏览器进程消失」这条路判崩溃 |

> **本轮到底证明了什么、没证明什么（收口口径）**
> **证明了**：在事故同形负载（E:/ 75 万条目全盘重扫 + 10 万条目永久删除 + 97.5% CPU）下，界面**没有**再出现「无响应 + 弹原生框」，删除作业正常完成、零失败，看门狗的繁忙分支确实被走到。
> **没证明**：① 没有证明旧阈值在同样负载下会误判（本轮心跳断流只有 3.9 s，未过 60 s；判别性证据来自事故日志与 Rust 单测）；② 没有证明「WebView2 浏览器进程真的没了」这条崩溃检测路径在重负载下仍然可用（该实例该通道是关着的，见 §五 坑 13）；③ 没有覆盖 12:27:41 之后的观察窗（应用已被外部终止）。

### 6.3 门禁（`npm run check`，exit 0）

盘上回读，日志 `.superpowers/sdd/w19c/check.log`（20,012 B，mtime 12:46:47）：

| 判据 | 盘上实测 | 结论 |
| --- | --- | --- |
| 前端类型 + lint | `ts`（`vue-tsc --build`）无 error；`eslint . --max-warnings 0` 0 warning / 0 error；`stylelint "src/**/*.{css,vue}" --max-warnings 0` 0 warning | 全绿（**前端零改动**，本批只动 Rust） |
| 单元测试（vitest 两趟） | 第一趟 `Test Files 384 passed (384)` / `Tests 4140 passed (4140)` / `Duration 285.72s`；第二趟（三个拉 PS 5.1 的重文件串行）`Test Files 3 passed (3)` / `Tests 32 passed (32)` | **4140 + 32 = 4172 条用例全绿** |
| 错误行 | 全日志 `ERR!\|FAIL \|Error:\|error TS\|npm ERR` 命中 **0** 行 | 无失败、无隐藏报错 |
| 文档与语言闸门 | `verify-changelog` / `verify:readme` / `verify:changelog-language` / `verify:commit-subject-language` 均通过 | 中文提交标题 / 英文 README 里混中文 ⇒ 0 命中 |
| 沙箱 / token / 图标 / 滑杆 | `[sandbox-gate] OK  全部扩展入口通过`；`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`；`ICON_AUDIT total=134 named=113 unnamed=21 known=21 new=0`；`SLIDER_NAMES_OK sliders=10 named=10` | 四道均 OK（`new=0` ⇒ 本批没引入新的无名图标按钮） |
| 串行性与残留 | 门禁由 `finish-chain.ps1` 串在 `PHASE3_DONE` 之后执行；跑完 `Get-CimInstance Win32_Process Name='fluxfile.exe'` = **NONE** | 门禁与真机验收不重叠（守卫验收测试要独占应用实例），收尾无残留实例 |

> **门禁口径**：本批**只改 Rust**（前端 0 行、17 个语言包 0 行 ⇒ 无需 `npm run sync-i18n`）；工作树相对 HEAD 共 30 个文件有改动，其中**本批的 Rust 足迹 = 5 个已跟踪文件 302 insertions / 11 deletions**（`delete_job.rs` +9、`global_search/scan.rs` +20、`lib.rs` +54、`webview_guard.rs` +136、`webview_guard_runtime.rs` +94）**+ 新增 `src-tauri/src/busy.rs`（untracked，5,045 B）**；其余改动是上一批遗留，**本批未动**。

---

## 七、证据路径

| 产物 | 路径 |
| --- | --- |
| 事故窗口日志 | `.superpowers/sdd/w19c/log-window-02xx.txt` |
| 看门狗节律 | `.superpowers/sdd/w19c/log-guard-cadence.txt` |
| 渲染进程消失排查 | `.superpowers/sdd/w19c/log-vanish.txt` |
| 删除性能基准 | `.superpowers/sdd/w19c/bench-delete.report.txt` |
| Rust 单测日志 | `.superpowers/sdd/cargo-test-guarded.log` |
| 打包日志 | `reports/build-guarded.log` |
| 门禁日志 | `.superpowers/sdd/w19c/check.log` |
| 夹具生成脚本 | `.superpowers/sdd/w19c/make-fixture.ps1` |
| 真机验收脚本（唯一可用版本） | `.superpowers/sdd/w19c/accept-del-hang-v4.ps1` |
| 第三轮编排脚本 | `.superpowers/sdd/w19c/phase3-overload.ps1` |
| UI 就绪门 | `.superpowers/sdd/w19c/wait-ui-ready.ps1` |
| 压载（20 worker） | `.superpowers/sdd/w19c/host-load.ps1` / `host-load-run.txt` |
| 收尾链（等 PHASE3_DONE → 停实例 → 跑门禁） | `.superpowers/sdd/w19c/finish-chain.ps1` / `finish-chain-run.txt` |
| 第一轮产物（空载基线） | `.superpowers/sdd/w19c/accept4/`（`accept-run.txt` / `app-log-delta.txt` / `app-log-marks.txt` / `0*.png` / `obs-*.png`） |
| 第三轮产物（重负载） | `.superpowers/sdd/w19c/accept6/` / `phase3-run.txt` / `phase3-log-marks.txt` |
| 第二轮产物（失败轮，留作反例） | `.superpowers/sdd/w19c/accept5/` / `phase2-run.txt` |
| 验收产物（首版，已废弃） | `.superpowers/sdd/w19c/accept/` |
| 本轮进度快照 | `.superpowers/sdd/w19c/progress-2026-12-12.md` |

## 八、本棒未做 / 未验证

**未做（对外动作）**

- **未提交、未推送、未发版、未升版本号、未动 `CHANGELOG.md`、未改 winget 清单**（沿用前几轮约定；HEAD 仍 = `b6f49440`，工作树有 30 个文件改动待用户裁决是否入库）。
- 台账里 P0/P1 待用户拍板项（winget `v3.14.1`、5.0.1 发版授权、`WINGET_TOKEN`、stable 工具链是否 rustup 修复、云盘配额与云盘目录递归检索口径、W-17 / W-24 / W-25）本轮一律未动。
- **未把安装包装到系统**：产物在 `release\local-builds\` 与 `src-tauri\target\release\bundle\nsis\`，但**没有**执行安装 ⇒ 用户自己机器上的正式安装版仍是旧版本，**要拿到修复必须先装这个包**。

**未验证 / 已知缺口**

1. **未对用户原始那两个目录做删除复验**：开工时 `.superpowers\sdd\w19c\fixture-bad` 与 `fixture-good` **已经不在盘上**，`repro\` 下的同形夹具也被验收轮删空 ⇒ 本轮所有删除复验用的都是**自造同形夹具**（`repro\fixture-bad` 10 万条目 + `repro\fixture-good` 200 条目，**2 个路径**，与事故的 `items=100202` 同形）。
2. **本轮不构成「旧 60 s 阈值在同样负载下会误判」的判别性证据**：实测 `maxHeartbeatGapMs=3948`，从未越过 60 s ⇒ 判别性证据只来自 ① 事故日志本身（心跳断流 **174,293 ms**）② Rust 单测（空闲 61 s 判卡死 / 繁忙 61 s 与 174 s 均不判 / 繁忙 301 s 才判）。**不要把本轮说成「旧阈值在同样负载下也会弹框」**——那是没有证据的说法。
3. **「浏览器进程消失」这条崩溃检测通道在第三轮实例里是关着的**（8 条 alive 行全 `browser_alive=false`）⇒ 该实例「零原生崩溃框」这条结论要叠加这个限定读（证明「看门狗没有误判成卡死」，但同时也没法靠这条路判崩溃）。这是**既有实现弱点**（WebView2 浏览器进程可能复用上一实例遗留进程 → 父进程链断裂 → `expect_browser` 恒 false），**本批未修**，建议单开一批处理（判据：重启实例后 `scan_webview_processes()` 仍能认出自己的 webview2 后代）。
4. **第三轮应用 12:27:41 静默消失，未定性**：无 Windows Application 事件（1000/1001/1026/1002）、无 WER 报告、无资源耗尽事件、`user-stats.json` 未回写 ⇒ 判为**外部 TerminateProcess**，非产品崩溃，但**没查清是谁杀的**。
5. **未覆盖的场景**：并发删除 2 个以上目录；删除进行中切标签页 / 开新窗口；删除到一半手动退出；跨盘符删除；回收站路径（永久删除与回收站是两条代码路径，本轮只验了永久删除）。
6. **未做性能回归对照**：没有「修复前 vs 修复后」的删除耗时基准对照表（第一轮 33.53 s / 第三轮 55.16 s 只有修复后的数据）；本机基准（F: 盘 10 万空文件创建 174.4 s / 删除 151.8 s）说明 33–55 s 在正常量级。
7. **已知无害项**：`webview_guard_runtime.rs:558` 的 `app.run_on_main_thread(...)` 返回值未消费 ⇒ cargo `unused Result that must be used` 警告（与 `remote/quark_api.rs`、`global_search/query.rs` 同类），**刻意不改**（会牵动无关改动面）。

**下一棒可直接接手的落点**

- 要拿判别性证据（让旧阈值确实会误判）：用 `BUSY_HUNG_TIMEOUT_MS` 之前的行为做 A/B，或直接构造「心跳断流 > 60 s 且主机繁忙」的用例；现有 Rust 单测已覆盖该判据。
- 要复验「用户自己的那两个目录」：用 `make-fixture.ps1` 重建同形夹具，跑 `accept-del-hang-v4.ps1`（**当前唯一可用的验收脚本**，见 §四）。
- 要修 §八 缺口 3（`browser_alive=false`）：从 `webview_guard.rs:259` 的 `scan_webview_processes()` 与 `collect_webview_pids(&entries, host_pid)` 入手。
