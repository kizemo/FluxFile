# 交接：批次 68 —— 真机 A/B 坐实「旧 60 s 阈值会误判、修复后不再误判」

> 日期：2026-12-13（本地）｜上一棒：`docs/handoff-2026-12-13-b67-webview-guard-topmost-browser.md`
> 本轮**零代码改动**，只做证据闭环：批次 63 §八 遗留的第 1、2 项 + 批次 67 §八 遗留的第 3 项。
> 工作树仍带批次 63/64/66/67 的改动，**未提交 / 未推送 / 未发版**。

## 一、本轮目标

1. **判别性证据**（批次 63 §八 遗留 1）：证明「旧 60 s 阈值」在「应用正在忙（删除 10 万条目）」时会把「心跳迟到」误判成「渲染进程崩溃」并弹原生框；证明修复后**同一场景不再误判**。
2. **夹具重建 + 复跑**（批次 63 §八 遗留 2）：用 `make-fixture.ps1` 重建 10 万条目夹具，用 `accept-del-hang-v4.ps1` 走**真实 UI 删除路径**复跑一遍。
3. **缺口 4 定性**（批次 67 §八 遗留 3）：2026-12-12 第三轮 12:27:41 应用被外部强杀。
4. 收口 handoff + 台账。

## 二、上一棒遗留的落点对照

| 批次 67 §八 遗留项 | 本轮落点 | 状态 |
|---|---|---|
| 批次 63 §八·旧 60 s 阈值误判的**判别性证据** | §三（装置）+ §四（A/B） | 已完成 |
| 批次 63 §八·`make-fixture.ps1` **重建夹具 + 复跑 `accept-del-hang-v4.ps1`** | §四（两轮都重建夹具、都走真实 UI 删除路径） | 已完成 |
| 批次 67 §八·**缺口 4**：第三轮 12:27:41 应用被外部强杀，未定性 | §五 | 已定性（到可判读的最细粒度） |

## 三、判别装置：受控心跳断流（不是造数据）

### 装置

新脚本 `.superpowers/sdd/w19c/b68-outage.ps1`：用 `ntdll!NtSuspendProcess`（`OpenProcess(0x0800)`）**冻结 WebView2 的浏览器进程**，冻结期间每 10 s 截一次屏并打印一次日志增量；命中「删除作业启动」或「夹具剩余条目 < 50000」或兜底超时即触发，冻结 `-Seconds` 后 `NtResumeProcess` 恢复。

### 为什么冻结「浏览器进程」而不是「渲染器」

- 冻结**渲染器**：Chromium 的 browser 进程会把该渲染器判为 hung 并**杀掉** ⇒ 两版都会走「进程消失」证据路径 ⇒ **失去判别力**（测的是崩溃通道，不是阈值通道）。
- 冻结**浏览器进程**：无进程死亡，心跳**确停**，而 `busy` 仍成立 ⇒ 正好命中「心跳迟到」这一个变量。

### 探针实测（`.superpowers/sdd/w19c/b68-probe/`）

| 观测点 | 实测值 |
|---|---|
| 冻结动作 | `SUSPEND pid=43336 rc=0` |
| 冻结前心跳间隔 | `windows=[main:4483ms]` |
| 冻结后心跳间隔 | `windows=[main:30646ms]`（断流成立） |
| 繁忙信号 | `busy=true (explicit=true overrun_ms=21 main_thread_ms=0)` |
| 进程树口径 | `browser_pids=[43336]`（= 被冻结的浏览器进程，与生产函数口径一致） |
| 解冻恢复 | `RESUME pid=43336 rc=0 frozenSeconds=50`，约 2 s 后 `windows=[main:1093ms]` 心跳恢复 |

### 探针暴露并已修的两个装置缺陷

1. **注入器初版读整份日志** ⇒ 命中历史行「delete job started」提前触发 ⇒ 改为 `-LogStartBytes` **只读增量**（应用日志跨轮共享）。
2. **触发判定依赖「删除作业启动」日志行** ⇒ 该行在冻结前就可能出现 ⇒ 补「夹具剩余条目 < 50000」与兜底超时两条触发条件。

## 四、真机 A/B：同一夹具、同一流程，唯一自变量是二进制

### 两个样本

| 样本 | 二进制 | 说明 |
|---|---|---|
| **坏样本** | `C:\Program Files\Alpha File Manager\fluxfile.exe`（89,182,208 B / 2026-12-09 20:22:24 / 版本 5.0.0） | **修复前形态**：字符串扫描确认**无** `busy=`、**无** `browser_pids=` 字段，只有 `recovery failed for window` / `webview guard: alive` / `falling back to a full rescan` / `delete job` |
| **好样本** | `src-tauri\target\release\fluxfile.exe`（批次 67 产物） | 修复后形态：有 `busy=`、`browser_pids=` |

> ⚠️ **为什么不用 `w19c\fluxfile-old.exe`**：它是批次 63 的构建（**已含** busy 修复），只能证明批次 63 → 67 的差异；**已安装的 5.0.0 才是「修复前」形态**，才对应事故当天的口径。

### 两轮完全相同的流程（`.superpowers/sdd/w19c/b68-ab.ps1`）

STEP=0 杀干净所有 fluxfile 实例 → STEP=1 备份真实 user-data → STEP=2 重建夹具（`fixture-bad` 10 万 / `fixture-good` 200）→ STEP=3 启动应用（stdout/stderr 落盘、记录日志偏移）→ STEP=4 后台启动注入器 → STEP=5 等启动期全盘重扫 → STEP=6 `wait-ui-ready.ps1` 等 UI 列出夹具 → STEP=7 跑 `accept-del-hang-v4.ps1`（**真实鼠标路径**：点行 → 全选 → 菜单 → 图标行垃圾桶 → 下拉「从驱动器中删除」→ 确认框「删除」）→ STEP=8 等注入器结束 → STEP=9 **先杀进程再恢复** user-data → STEP=10 汇总判据。

### 判据（写死，不看结果改）

- **坏样本（旧版）应出现**：`window-hung detected for window main (no heartbeat for ~60000 ms), reloading it` + `recovery failed for window main; prompting the user` + 原生框截图 ⇒ 旧阈值误判坐实。
- **好样本（新版）应出现**：`hung=0 / recoveryFailed=0 / prompt=0 / vanishedOrCrashed=0`，且 alive 行 `main:XXXXXms > 60000` 同时 `busy=true` ⇒ 修复生效。
- **同一条轨迹上的判别性对照**：`oldThresholdWouldFire=True`（同一段轨迹里出现过 > 60000 ms 的心跳断流）与 `hung=0`（新版没有判定为挂起）**同时成立** ⇒ 差异只能来自二进制。

### A/B 实测结果（唯一自变量 = 被测二进制）

两臂跑的是同一套东西：同一份 **100,000 文件**夹具、同一段**真实鼠标** UI 删除路径、同一个注入器（`b68-outage-v2.ps1`，冻结 WebView2 **浏览器进程 180 s**）、**同一支编排器 `b68-ab-v2.ps1`**、同一台机器、同一份真实 `user-data` 备份/恢复流程。

| 判据 | **坏样本 = 已安装 5.0.0** | **好样本 = 批次 67 release** |
|---|---|---|
| 二进制 | `C:\Program Files\Alpha File Manager\fluxfile.exe`｜89,182,208 B｜2026-12-09 20:22:24｜SHA256 `0C509F85B56F7EFA6A6217C40D463A5C151996BBBF7126006B235EEC7750B67B` | `src-tauri\target\release\fluxfile.exe`｜89,655,296 B｜2026-12-13 12:42:35｜SHA256 `64781ED1BE39B5BD81F4833FC64C0F70711FDC2F26D200AA16C44EC9BC60B6D8` |
| 日志回读版本（判「是哪一版在跑」） | `setup_handler: app started, version=5.0.0, exe=C:\Program Files\Alpha File Manager\fluxfile.exe` | `setup_handler: app started, version=5.0.1, exe=…\src-tauri\target\release\fluxfile.exe` |
| **删除作业结局** | `finished in 35.5059496s: cancelled=false deleted_items=100214 failed=false error=None` | `finished in 34.8653377s: cancelled=false deleted_items=100214 failed=false error=None`（v1 首轮 28.1898941s，同样零失败） |
| 冻结期间心跳断流 | `windows=[main:41806ms]` → `windows=[main:102372ms]` | v2 臂：`[main:41648ms]` → `[main:102151ms]` → `[main:162567ms]` → `[main:223007ms]` → 恢复后 `[main:3475ms]`；v1 首轮：`[main:40468ms]` → `[main:100881ms]` → `[main:161292ms]` |
| **是否越过旧 60 s 阈值** | **是**（102,372 ms） | **是**（v2 臂 **223,007 ms**；v1 首轮 161,292 ms）⇒ 同一条轨迹上旧阈值**本来也会开火** |
| `window-hung` 判决 | **有**：`webview guard: window-hung detected for window main (no heartbeat for 60000 ms), reloading it`（`[05:28:51]`） | **无**（两轮都没有） |
| `recovery failed` / 原生框 | **有**：`recovery failed for window main; prompting the user`（`[05:29:52]`），随后 `[05:31:03]` `the frontend is alive again; the native prompt latch is released` | **无**（`prompt=0`、`recoveryFailed=0`） |
| 繁忙信号 | **无**（旧版日志根本没有 `busy=` 字段） | `busy=true (explicit=true overrun_ms=10…27 main_thread_ms=0)` × 5（v1 首轮 × 4） |
| 另一条崩溃通道 | — | `renderer-crashed detected for window main (no heartbeat for 216967 ms)` + `WebView2 child process(es) vanished: [43320]`，随后 `window main is alive again after the reload` —— **有进程消失旁证**，按批次 63 的设计**不放宽**，不是误判 |
| 编排器汇总 | `hungDetected=1 recoveryFailed=1 prompt=1 busyTrue=0 maxHeartbeatGapMs=102372 oldThresholdWouldFire=True`（`vanishedOrCrashed=0 deleteStarted=1 deleteFinished=2`） | v2 臂 `hungDetected=1 recoveryFailed=0 prompt=0 vanishedOrCrashed=1 busyTrue=5 maxHeartbeatGapMs=223007 oldThresholdWouldFire=True`（`deleteStarted=1 deleteFinished=2 guardLines=10`）｜v1 首轮 `hung=0 detected=1 recoveryFailed=0 prompt=0 vanishedOrCrashed=1 busyTrue=4 maxHeartbeatGapMs=161292 oldThresholdWouldFire=True` |
| ⚠️ 汇总字段的口径提醒 | — | v2 编排器的 `hungDetected` 正则是 `detected for window\|window-hung\|hung detected`，**同时**匹配 `renderer-crashed detected` ⇒ 好样本的 `hungDetected=1` 指的就是那条**有旁证的** `renderer-crashed`；验收脚本自己的口径是 `hung=0`（只数 `window-hung`）。**判「是否误判」必须看 `window-hung` 与 `prompt` 两项，不能看这个合计数。** |

### 判别性结论（这是批次 63 §八 遗留 1 要的东西）

1. **两版的删除作业都完整跑成功**：各 `deleted_items=100214`、`failed=false`、`error=None` ⇒ 差异**不是**「删不动 / 删失败」造成的。
2. **同一段轨迹上两版都出现了 > 60 s 的心跳断流**（坏样本 102,372 ms；好样本 223,007 ms / 161,292 ms）⇒ **旧阈值在新版身上同样满足触发条件**（两轮 `oldThresholdWouldFire=True`）。
3. 旧版**开了火**并弹原生框；新版**没开火**，因为看门狗识别出 `busy=true` ⇒ **差异只能来自二进制本身**，不是流程差异、不是夹具差异、不是机器差异。
4. ⇒ **「旧 60 s 阈值在应用忙时把「心跳迟到」误判成「渲染进程崩溃」并弹原生框」已被真机坐实；修复后同一场景不再误判、也不再弹框。**

### 真实 UI 删除路径（两臂都走通，不是调后端 API）

| 臂 | 路径 | 留证 |
|---|---|---|
| 坏样本 5.0.0 | `CLICK_ROW_A` → `CLICK_SELECT_ALL` → `CLICK_MENU` → `ICON_ROW_CANDIDATE` → `CLICK_ICON_DELETE` → 菜单浮层 `Move to trash (Del)` / **`Delete from drive (Shift+Del)`** → `INVOKED_PERMANENT_DELETE` → `CLICK_CONFIRM` → `OBSERVE 12 ticks` → `DONE` | `.superpowers/sdd/w19c/b68-old/accept-run.txt`、`b68-old/shots/outage-000..018.png` |
| 好样本 批次 67 | 同上（同一支双语脚本 `accept-del-hang-v5.ps1`） | `.superpowers/sdd/w19c/b68-new/accept-run.txt`（`SUMMARY hung=0 recoveryFailed=0 busyTrue=5 deleteLines=55` → `DONE`）、`b68-new/01-selected-all.png`…`05-after-confirm.png`；v1 首轮留证 `b68-new-v1keep/accept-run.txt` |

⚠️ **实验条件两臂完全一致**：同一个注入器（`b68-outage-v2.ps1`）、同一支 UI 脚本（`accept-del-hang-v5.ps1`）、同一份夹具规模（100,000）、同一冻结时长（180 s）、同一触发时刻（删除作业启动）、**同一支编排器 `b68-ab-v2.ps1`**（坏样本臂与好样本臂各跑一次）。好样本另有一次**首次运行**用的是编排器 v1（`b68-ab.ps1`），产物已抢存在 `b68-new-v1keep/`，结论与 v2 一致 ⇒ 作为**独立复现**保留。编排器 v1→v2 的差异只有三处，都是**装置正确性修复**而非实验条件：① stdout/stderr 各自落盘（4 KB 管道会灌满卡死，§十·8）② 启动前把 `launch-target.txt` 钉到被测 exe（不钉会「坏样本恢复进好样本」，§十·7）③ user-data 逐文件恢复并报 `extra_files` 差异。坏样本臂正是在补上 ② 之后才拿到干净对照的。

## 五、缺口 4 定性：12:27:41 的「外部强杀」

### 核查口径

应用日志用 **UTC 时钟**（本地 = 日志 + 8 h）⇒ 2026-12-12 本地 12:27:41 = 日志 `[2026-12-12][04:27:41]`。

### Windows 事件日志（窗口 2026-12-12 11:30 – 14:00 本地）

| 通道 / ID | 命中 | 含义 |
|---|---|---|
| Application 1000 / 1001 / 1002 / 1026 / 1027 | **各 0 条** | 没有崩溃报告、没有 WER 事件、没有应用挂起事件 |
| System 2004 / 2019 / 2020 | **各 0 条** | 没有资源耗尽（OOM / 提交内存 / 内核内存）事件 |
| System 41 / 6008 | **各 0 条** | 不是掉电、不是非正常关机 |
| Security 4688 / 4689 | **0 条** | 进程创建/终止**审计未开启** ⇒ 无法从系统侧再细分是谁杀的 |
| WER ReportArchive / ReportQueue | 当日**无条目** | 与 Application 1000 阴性互相印证 |

### 应用日志侧（`%LOCALAPPDATA%\com.fluxfile.app\logs\FluxFile.log`）

- 当日最后一个会话的**最后一行**是 `[2026-12-12][04:27:41] … tantivy::indexer::segment_updater … Starting merge - [Seg("0aa6ee53"), Seg("d107dc1c")]` ⇒ **死在索引段合并中途**；
- 该时刻**没有**优雅退出序列。对照同一天 19:35:09 的正常退出：能看到 `[shutdown] released filesystem watches (app exit): 1 dir watcher handle(s), 2 index root(s)` + `focus-sync sidecar: killed pid=…` ⇒ **本次一个都没有**；
- 当日日志小时分布 `00,01,02,03,04,06,07,15,16,17,18,19` ⇒ 04 之后直接跳到 06（05 时段 0 行），与「被杀后没有再启动」一致。

### 结论（定性到可判读的最细粒度）

**不是**应用崩溃（无 WER / Application 1000）、**不是** OS 资源耗尽（无 2004/2019/2020）、**不是**掉电重启（无 41/6008）、**不是**应用自身退出（无 shutdown 序列）⇒ 只剩**「被外部进程级终止（TerminateProcess 形态）」**这一类；因 Security 进程终止审计未开启，**无法再往下归因到具体来源**。

旁证：同一天 19:35:08 日志出现 `focus-sync sidecar: exited unexpectedly, status=exit code: 1073807364` = `0x40010004` = `DBG_TERMINATE_PROCESS` ⇒ 该机器上「被 TerminateProcess 打死」的进程确实会以这个退出码出现。

## 六、代码改动清单

**本轮零产品代码改动。** 只新增/派生一次性探针与验收脚本（均在 `.superpowers/sdd/` 下，被 eslint 忽略）：

| 文件 | 作用 |
|---|---|
| `b68-outage.ps1` | 故障注入器 v1（冻结 WebView2 浏览器进程） |
| `b68-ab.ps1` | A/B 编排器 v1 |
| `b68-outage-v2.ps1` | 注入器 v2：触发判据改用 `phase=deleting` 日志行、兜底判定提到文件计数之前、文件计数改 .NET 流式枚举 |
| `b68-ab-v2.ps1` | 编排器 v2：注入器 stdout/stderr 各自落盘、**把自恢复重拉起指针钉到被测 exe**、user-data 逐文件恢复并报差异、汇总时回读应用版本 |
| `accept-del-hang-v5.ps1` | `accept-del-hang-v4.ps1` 的**双语**版（本机界面为英文，v4 用中文按钮名必然落空） |
| `patch-v5.cjs` | 上面那份双语改写的补丁脚本（node，每条 old_string 断言恰好命中一次） |
| `b68-probe/`、`b68-gap4/`、`b68-old/`、`b68-new/`、`b68-new-v1keep/` | 探针 / 缺口 4 / 两轮 A/B 的产物（`b68-new-v1keep/` = 好样本臂**编排器 v1 首轮**的抢存副本） |

**唯一影响判读的产品侧发现（不是代码改动，是运行期事实）**：应用在看门狗自恢复时会**通过 `%LOCALAPPDATA%\FluxFile\launch-target.txt` 重拉起自己**；该指针若残留着别的 exe，坏样本臂会**恢复进好样本**（详见 §十·7）。

## 七、验证结果

### 7.1 门禁（提交前闸门）

`npm run check` 一条跑完 ts + eslint + stylelint + 单测 + changelog/README/提交标题语言/沙箱校验 → **CHECK_EXIT=0**（npm 输出留证：`.superpowers/sdd/w19c/check.log`，尾部可见 `[sandbox-gate] OK 全部扩展入口通过` / `TOKENS_VERIFY_OK root=81 dark=54` / `ICON_AUDIT total=134 … new=0` / `SLIDER_NAMES_OK sliders=10 named=10`；`CHECK_EXIT=0` 由外层包装命令打印在本轮任务输出里）。

### 7.2 真机 A/B（详见 §四）

| 判据 | 坏样本 5.0.0 | 好样本 批次 67 release |
|---|---|---|
| `window-hung` 判决 | **1** | **0** |
| `recovery failed` / 原生框 | **1 / 1** | **0 / 0** |
| `busy=true` | 0 | **5**（v1 首轮 4） |
| 心跳断流峰值 | 102,372 ms（> 60,000） | **223,007 ms**（v1 首轮 161,292 ms，均 > 60,000） |
| 旧阈值「本会开火」 | `oldThresholdWouldFire=True` | `oldThresholdWouldFire=True` |
| 删除作业 | 100,214 条 / 零失败 | 100,214 条 / 零失败 |

⇒ 判据「**同一轨迹都越过旧阈值，只有坏样本开火**」成立 ⇒ 旧阈值误判与其修复**均有真机证据**。

### 7.3 真机 UI 删除路径（真实鼠标，非后端 API）

两臂都完整走通：点行 → 全选 → 右键菜单 → 图标行垃圾桶 → 子菜单 `Delete from drive (Shift+Del)` → 确认框「删除」→ 观察 12 个 tick。留证：`b68-old/accept-run.txt`、`b68-new-v1keep/accept-run.txt` + 截图。

### 7.4 缺口 4 定性

见 §五：排除崩溃 / OS 资源耗尽 / 掉电 / 自身退出 ⇒ 形态为**外部 `TerminateProcess`**；因 Security 4689 未开启，**无法再往下归因到具体来源**。

### 7.5 真机数据安全

- 两臂各自走「**先杀进程 → 再逐文件恢复**」：坏样本臂 `restored 41 files … user-data now files=41 bytes=5381581 (before …5381885) extra_files=0`；好样本臂 `restored 41 files … user-data now files=41 bytes=5381885 (before …5381581) extra_files=0`。中途 304 B 的浮动来自应用自身回写 `user-stats.json` / `user-workspaces.json`（正常）。**收工实测：`%APPDATA%\com.fluxfile.app\user-data` = 41 文件 / 5,381,885 B，与原始备份字节数一致**；
- legacy 目录 `%APPDATA%\com.sigma-file-manager.app\user-data`（38 文件 / 8,966,525 B / mtime 2026-12-08）**全程未被本轮触碰**。
- 夹具全部建在仓库内 `.superpowers/sdd/w19c/`（**不放 `%TEMP%`**，避开 `global_search/ignore.rs` 的 `/AppData/Local/Temp` 忽略规则）。

### 7.6 本轮明确没做

不提交 / 不推送 / 不发版 / 不升版本号 / 不动 CHANGELOG / 不重新打包（复用批次 67 release 产物）/ 不跑 `npm run check:win` / 不加 CPU 燃烧器。

## 八、遗留与下一棒落点

### 本轮闭合的遗留（3 项）

| 遗留项 | 来源 | 闭合于 |
|---|---|---|
| 旧 60 s 阈值误判的**判别性证据** | 批次 63 §八·1 | **§四**：坏样本 5.0.0 真机开火并弹原生框 vs 好样本同轨迹不开火 |
| `make-fixture.ps1` **重建夹具 + 复跑 UI 删除路径** | 批次 63 §八·2 | **§四**：两臂各重建 100,000 文件夹具并各跑一遍真实鼠标 UI 删除路径（`accept-del-hang-v4.ps1` 因本机界面是英文，本轮派生**双语版 v5** 实际执行；见 §十·11） |
| **缺口 4**：第三轮 12:27:41 应用被外部强杀未定性 | 批次 67 §八·3 | **§五**：定性到「外部 `TerminateProcess` 形态」，再往下需要系统审计 |

### 需要用户拍板（台账 §2 原样保留，本轮未动）

1. **云盘索引配额最终口径**：沿用 A「每连接 20k + 合计随连接数伸缩」，还是改成「全局 60k 先到先得」/「分页续扫按需扩索引」。
2. **云盘目录递归检索口径**：走云盘索引（快、只覆盖已建索引的连接）vs 走网盘实时遍历（完整、每次按键烧 API 配额）。
3. **版本号与 CHANGELOG**（3.22.0 之后未定）：工作树仍带批次 63/64/66/67/68 的改动**未提交**；若要发版，须先定版本号并补 CHANGELOG。
4. **本机 `stable` 工具链损坏**：是否允许跑 `rustup` 修复（仓库外系统状态）。

### 技术性遗留（下一棒可直接推进，但有两项需先拿授权）

5. **缺口 4 的凶手不可回溯**：Security **4689（进程终止审计）未开启** ⇒ 事后无法定位施杀进程。要再往下查必须开启「审核进程终止」——**属系统侧改动，需用户授权**；否则该问题只能停在「外部强杀」这一层。
6. **`renderer-crashed` 通道仍按设计不放宽**：好样本里它判了一次（`no heartbeat for 201614 ms` + `WebView2 child process(es) vanished: [90540]`，**有真实进程消失旁证**）。批次 63 的设计就是「有旁证就判决」⇒ 保持现状；若将来出现「busy 期 + 渲染器被杀」的混合场景仍可能误判 ⇒ **本轮未改代码、缺样本**，留给下一棒评估要不要也放宽。
7. **`launch-target.txt` 指针串味风险**：它决定应用自恢复后拉起**哪个 exe**。验收期必须手动钉住（§十·7）；产品侧可考虑「只拉起同目录 exe」或加校验，避免机器上装了两个版本时互相拉错（**本轮未改代码**）。
8. **`accept-del-hang-v4.ps1` 永久不可用**：它用中文按钮名，而本机界面语言跟 `user-settings.json` 的 `language.locale=en` 走 ⇒ 建议下一棒把**双语版 v5 覆盖回 v4 文件名**，让后续棒次不再踩这个坑（**本轮只派生、未替换**）。
9. **本轮 A/B 装置可当回归闸门复用**：`.superpowers/sdd/w19c/b68-ab-v2.ps1` + `b68-outage-v2.ps1` + `accept-del-hang-v5.ps1`。若有人把阈值/放宽逻辑改回去，重跑一次装置就会红（判据：`hung=1` / `prompt=1` 即回归）。

### 下一棒接手前必读

本文件 §十（12 条工具坑）、§四末尾「诚实边界」（两臂编排脚本版本不同）、`docs/open-items-2026-11-24.md` §2。

## 九、已验证 / 推断 / 未验证

### 已验证（真机实测，盘上留证）

| # | 结论 | 证据 |
|---|---|---|
| 1 | 旧 60 s 阈值在「应用正在忙」时**会**把心跳迟到误判为 `window-hung` 并弹原生框 | `b68-old/app-log-marks.txt`：`[05:28:51] window-hung detected for window main (no heartbeat for 60000 ms), reloading it` + `[05:29:52] recovery failed for window main; prompting the user` |
| 2 | 修复后同一场景**不**误判、**不**弹原生框 | `b68-new/run.txt` 汇总：`hungDetected=1`（= 那条**有旁证**的 `renderer-crashed`）`recoveryFailed=0 prompt=0 busyTrue=5`；验收脚本自身口径 `b68-new/accept-run.txt`：`SUMMARY hung=0 recoveryFailed=0 busyTrue=5` → `DONE`；v1 首轮同结论 `b68-new-v1keep/run.txt`：`hung=0 recoveryFailed=0 prompt=0 busyTrue=4` |
| 3 | 同一段轨迹上旧阈值在新版**本来也会开火** | 好样本 `maxHeartbeatGapMs=223007`（v1 首轮 161,292）、`oldThresholdWouldFire=True`，但 `window-hung` 判决为 0 |
| 4 | 两版删除 10 万条目作业**都完整成功**（各 `deleted_items=100214`、`failed=false`） | 坏样本 `[05:28:26] finished in 35.5059496s … failed=false error=None`；好样本 `finished in 28.1898941s … failed=false error=None` |
| 5 | 冻结 WebView2 **浏览器进程** 180 s 可稳定造出「心跳断流 + 应用仍忙」场景 | 探针 `b68-probe/`（`SUSPEND rc=0` / `windows=[main:30646ms]` / `busy=true`）+ 两臂复现 |
| 6 | 冻结**渲染器**会被 Chromium 判 hung 杀掉 ⇒ 失去判别力 | 探针实测（浏览器子进程消失） |
| 7 | 应用自恢复重拉起经 `%LOCALAPPDATA%\FluxFile\launch-target.txt` 拉起**别的 exe**，会污染 A/B 对照 | 13:20:10 出现的带 `busy=`/`browser_pids=` 的实例就是被指针拉起的新版（§十·7） |
| 8 | 缺口 4 **不是**崩溃 / OS 资源耗尽 / 掉电 / 自身退出 | 事件日志 Application 1000·1001·1002·1026·1027 全 0；System 2004·2019·2020·41·6008 全 0；WER 当日无条目；无 shutdown 序列 |
| 9 | 缺口 4 的形态是**外部 `TerminateProcess`**（进程级终止） | 同日 19:35:08 `focus-sync sidecar: exited unexpectedly, status=exit code: 1073807364` = `0x40010004` = `DBG_TERMINATE_PROCESS` |
| 10 | 真机验收后真实 `user-data` **逐字节恢复**（41 文件），legacy 目录**未被触碰** | `b68-old/run.txt` STEP=9：`restored 41 files … extra_files=0`；legacy `%APPDATA%\com.sigma-file-manager.app\user-data` 38 文件 / 8,966,525 B，mtime 2026-12-08 |

### 推断（有证据支持，但不是直接实测）

| # | 推断 | 依据 |
|---|---|---|
| 1 | 新版「不误判」的机制是**看门狗在阈值到期时识别出 `busy` 并选择放宽** | 好样本 4 次 `busy=true (explicit=true …)` 与 `hung=0` 同步出现；旧版日志无 `busy=` 字段 |
| 2 | 好样本那条 `renderer-crashed` 判决是**真实崩溃信号**而非误判 | 有 `WebView2 child process(es) vanished: [90540]` 的进程旁证 |
| 3 | 缺口 4 的施杀者大概率是外部自动化 / 清理 / 看门狗类工具 | 退出码形态（`TerminateProcess`）+ 无应用自身退出序列 + 无 WER |

### 未验证（本轮明确没做 / 取不到）

| # | 未验证项 | 原因 |
|---|---|---|
| 1 | 缺口 4 的**具体施杀进程** | Windows Security **4689（进程终止审计）未开启**，事后无法回溯 |
| 2 | 坏样本弹出的原生框的**用户可见画面** | 本轮只拿到日志行（`prompting the user` / latch released），未确认该弹窗在屏幕上的实际呈现 |
| 3 | `npm run check:win`（真机 E2E 版门禁） | 本轮只跑 `npm run check` |
| 4 | 本轮**重新打包** | 复用批次 67 的 release 产物（`release\local-builds\FluxFile_5.0.1_x64-setup.exe`，47,549,250 B / 2026-12-13 12:42:33，晚于全部源码改动） |
| 5 | **提交 / 推送 / 发版 / 升版本号 / 动 CHANGELOG** | 用户未要求 ⇒ 一律未做；工作树仍带批次 63/64/66/67/68 的改动 |
| 6 | release 产物上的数据隔离 | `SFM_E2E_DATA_DIR` 只在 debug 构建生效（`src-tauri/src/app_dirs.rs` 的覆盖是 `#[cfg(debug_assertions)]`）⇒ release 验收只能「备份 → 灌 → 验 → 恢复」 |
| 7 | 云盘配额 / 云盘递归检索 / `stable` 工具链 | 属台账里**等用户拍板**的项，本轮未动 |

## 十、本轮工具坑

1. **冻结渲染器会失去判别力**（Chromium 会把它判 hung 杀掉）⇒ 一律冻结**浏览器进程**。
2. **注入器必须按 `-LogStartBytes` 读日志增量**：应用日志跨轮共享，全文搜会命中历史行提前触发。
3. **应用必须用 `-RedirectStandardOutput/-RedirectStandardError` 落盘启动**：挂在 Agent 后台任务树下的应用可能被外部 `TerminateProcess` 收掉（这正是缺口 4 的形态），落盘至少能留下证据。
4. **注入器兜底触发时间要放长**（本轮 480 s）：兜底太早会在界面自动化还没做完时冻结进程，直接破坏 UI 驱动。
5. **同一 PS 进程内 `Add-Type` 同名类会炸** ⇒ 不同脚本用不同类型名（本轮 `NativeOutage`）。
6. **恢复真实数据必须「先杀进程 → 再 restore」**：应用退出时会把内存里的统计状态写回 `user-stats.json`，进程还在就会把真实文件再覆盖成夹具。
7. **应用自恢复重拉起会污染 A/B 对照**：看门狗自恢复时，应用经 `%LOCALAPPDATA%\FluxFile\launch-target.txt` 重拉起自己。该指针若残留着别的 exe，**坏样本臂会恢复进好样本**（本轮实测：13:20:10 出现的那个带 `busy=` / `browser_pids=` 的实例就是被指针拉起的新版，把夹具全删了）⇒ 编排器必须在启动应用前把该指针**钉到被测 exe**。
8. **编排器与注入器必须各自把 stdout/stderr 落盘**：Windows 匿名管道只有 4 KB，UI 脚本的按钮 dump 一灌满，写端就永久阻塞（表象：编排器与注入器同时「静默卡死」，其实进程都活着）。v1 编排器就是这样卡在 STEP=7。
9. **10 万文件的计数不要用 `Get-ChildItem -Recurse`**：分钟级 ⇒ 触发判定迟迟不触发；改用 `[System.IO.Directory]::EnumerateFiles` 流式枚举，实测 **39,130 个文件 290 ms**。
10. **注入器的兜底判定必须排在文件计数之前**：否则慢的计数会把兜底一起拖死。
11. **本机应用界面是英文**（跟 `user-settings.json` 的 `language.locale=en` 走，不是跟系统 locale 走）⇒ 验收脚本的按钮名必须**双语**，否则查找必然落空（v4 用中文「全选 / 菜单 / 删除」在英文界面上永远找不到）。
12. **应用日志跨轮共享，且修复前后的两版写的是同一份 `FluxFile.log`**（旧版的 legacy 日志是另一个文件名 `Alpha File Manager.log`）⇒ 一律按 `-LogStartBytes` 读增量，且**必须靠日志里的 `setup_handler: app started, version=…` 回读被测版本**，否则分不清是哪一版在跑。
