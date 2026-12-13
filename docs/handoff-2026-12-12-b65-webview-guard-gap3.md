# 交接：批次 65 —— 缺口 3（看门狗 `browser_alive=false`）复现与机制收窄

> 日期：2026-12-12（本地）｜上一棒：`docs/handoff-2026-12-12-b64-date-locale.md`
> 本轮**未改动任何生产代码**（遵守「先坐实机制再改 `collect_webview_pids`」）。
> 工作树仍带着批次 63/64 的 34 个文件改动，**未提交 / 未推送 / 未发版**，HEAD 仍 `b6f49440`。

## 一、本轮目标

批次 63 §八 缺口 3：`scan_webview_processes()` / `collect_webview_pids()` 认不出自己的 webview2 后代
⇒ `browser_alive=false` ⇒ `BrowserProcessGone` 崩溃检测通道整体失效（`expect_browser` 从未置真）。

## 二、**重要订正（推翻上一棒台账里的一条结论）**

台账 `docs/open-items-2026-11-24.md` §2 写着：

> 「WebView2 浏览器进程复用导致父链断裂」这一假设已被两轮探针证伪
> （`.superpowers/sdd/w19c/probe-webview-tree.ps1`：两轮父进程链均正常、`browser_alive=true`）

**该「已证伪」结论证据不足，本轮作废，改为「未验证」。** 理由：旧探针每次杀进程后**固定
`Start-Sleep -Seconds 8` 才重启**，此时上一个实例残留的 webview2 早已退出 ⇒ 它从未在
「残留 / 被复用的浏览器进程仍在」的正确条件下测过。两轮 `browser_alive=true` 只能说明
「干净场下健康」，不能否定复用假设。

## 三、本轮装置与结果（`probe-reuse.ps1`）

- 脚本：`F:\soft\00selfmade\FluxFile\.superpowers\sdd\w19c\probe-reuse.ps1`（纯 ASCII，5269 B）
- 产物：`F:\soft\00selfmade\FluxFile\.superpowers\sdd\w19c\probe-reuse.txt`（结束标记 `PROBE_DONE`）
- 口径：按命令行 marker `com.fluxfile.app\EBWebView` 过滤**属于本应用**的 webview2；打印每条的
  父进程链；只杀 `ExecutablePath` 等于本仓 release exe 的实例；每场景读应用日志增量。
- 环境事实：本机同时有 **25 个** `msedgewebview2` 进程，其中属于本应用的只有 **6 个**
  （1 个浏览器进程 + 5 个子进程）⇒ 按 marker 过滤是必要前提。

| 场景 | 做法 | 结果 |
| --- | --- | --- |
| S1 对照 | 杀实例 → 等 8 s → 启动 | 浏览器进程 pid=778120，**ppid=861044 = 应用 exe**；日志 `tick=30 browser_alive=true` |
| S2 立刻重启 | 杀实例 → **立刻**启动 | 启动 9 s 时 `webview_ours=0`（webview 尚未创建，非缺陷）；约 100 s 时浏览器进程 pid=914292 **ppid=911708 = 新实例**；`tick=30 browser_alive=true` ⇒ **未复现** |
| S3 双实例并存 | 第一个实例存活时再起一个 | 第二个实例**根本没起来**（无 `setup_handler: app started`）⇒ **单实例守卫生效**，该场景在本机无法构造；第一个实例仍 `browser_alive=true` |

结论：**S1/S2 均为 true，本轮未能复现 `browser_alive=false`。**

## 四、事故时序的精确化（本轮从日志新取得的事实）

`C:\Users\Duanyi\AppData\Local\com.fluxfile.app\logs\FluxFile.log`（时间戳为 UTC，本地 = UTC+8）：

- 启动记录（同一 exe 路径 `F:\soft\00selfmade\FluxFile\src-tauri\target\release\fluxfile.exe`，version=5.0.1）：
  `03:58:51` / `04:09:04` / `04:13:48` / `04:17:27`。
- **不存在「两个实例同时打 tick」的交错**（本轮逐条核对）：
  - `04:09:04` 实例最后一条是 `04:13:20 tick=90`；下一条 `04:13:50 heartbeat established` 属于
    `04:13:48` 启动的新实例；旧实例 `tick=120`（约 04:14:35）**缺失** ⇒ 旧实例在新实例启动前后被脚本杀掉。
  - `04:13:48` 实例最后一条是 `04:16:30 tick=60`；`04:17:29 heartbeat established` 属于 `04:17:27` 新实例；
    旧实例 `tick=90`（约 04:17:45）**缺失** ⇒ 同上，**是「杀完立刻重启」，不是并存**。
  - 与台账旧说法「与第三轮实例重启时刻重合 / 两个实例并存」相比：**「并存」不成立，改为「上一次实例刚被强杀就立刻重启」**。
- false 的两个实例（`03:58:51` 起、`04:17:27` 起）**都是「上一个实例刚消失时启动」的**，且从 `tick=30` 起就 false。
- false 期间 `windows=[main:0–4075ms]` 心跳新鲜；`04:26:20` / `04:27:35` 两条 `busy=false` 仍 false ⇒ **繁忙不是原因**。
- `04:17:27` 那个实例**持续 false 直到本地 12:27:41 被外部强杀**（约 9.5 小时）⇒ 一旦进入 false 态就不会自愈。

## 五、机制假设的当前状态

- **已排除**：繁忙（busy=true/false 都出现过 false）；「双实例并存」（日志证明是顺序重启，且 S3 被守卫挡住）。
- **本轮未能复现**：干净杀进程后立刻重启（S2）⇒ 上一实例的 webview2 在约 10 s 内全部退出，新实例自己拉起浏览器进程。
- **仍存活的主假设（未验证）**：**上一个实例是在「重负载 / 卡死」状态下被强杀的**（事故当时是 10 万条目删除 + 全盘重扫），
  其 WebView2 浏览器进程**没有随宿主一起退出**（成为父进程已死的孤儿），新实例以**同一 user-data-dir** 启动后
  **接上了这个仍在运行的浏览器进程** ⇒ 浏览器进程不是新实例的后代 ⇒ `collect_webview_pids`（要求
  `parent == host_pid` / `is_descendant`）认不出 ⇒ `browser_alive=false` 且 `expect_browser` 恒 false（通道静默失效）；
  而心跳经由该浏览器进程照常到达 ⇒ `windows=[main:...]` 新鲜。持久 false 与「接上的孤儿进程一直活着」自洽。
- **另一条尚未排除的次要假设**：sysinfo 在该时机读到的 `name` / `parent` 与真实不符（`scan_webview_processes`
  用 `System::new()` + `ProcessRefreshKind::nothing()`，每 tick 重建）。
  本轮 S1/S2 证明 `nothing()` 下 name/parent **正常**，但未覆盖「宿主刚启动、进程表刷新竞态」的窗口。

## 六、下一棒可直接接手的落点（按优先级）

1. **构造判别性复现**：让上一个实例在**重负载 + 卡死**状态下被强杀，并**在杀后立刻**检查是否留下
   **父进程已死的 `msedgewebview2.exe` 孤儿**（关键判据，不要再固定 sleep 8 s）；然后立刻启动新实例，
   观察其 `browser_alive`。可选手法：先让实例进入全盘重扫 / 10 万条目删除，再 `Stop-Process` 宿主，
   **杀后 1–2 s 内**枚举 webview2 的 ppid 是否指向已死 pid。
   - **若坐实**：按预选方向改 `scan_webview_processes()` —— 改用
     `ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always)`，按命令行 marker（本应用 user-data-dir /
     `--webview-exe-name=fluxfile.exe` / `--embedded-browser-webview=1`）识别「自己的 webview2」，
     **后代关系作为优先口径、命令行匹配作为回落**；`collect_webview_pids` 保持纯函数以便单测。
     判据 = 重启实例后 `scan_webview_processes()` 仍能认出自己的 webview2 后代。
   - **若仍不成立**：转向「进程表刷新竞态」，改为每 tick 复用同一个 `System` / 放宽到「名字 + 命令行双口径」。
2. **无论机制是否坐实都值得单独修的一条**：`expect_browser` 依赖 `browser_seen`，从未认到浏览器进程时
   `BrowserProcessGone` 通道**静默失效**（`webview_guard_runtime.rs:405-408`）⇒ 至少要让「长期认不到浏览器进程」
   本身可见（日志告警 / 走另一条兜底判据），而不是静默关闭崩溃检测。
3. 批次 63 §八 其余遗留项仍未做：旧 60 s 阈值误判的判别性证据；`make-fixture.ps1` 重建夹具复跑
   `accept-del-hang-v4.ps1`；缺口 4（第三轮 12:27:41 被外部强杀未定性）。

## 七、已验证 / 推断 / 未验证

- **已验证（盘上可复查）**：S1/S2/S3 三场景结果见 `probe-reuse.txt`；事故时序见上述日志行号区间。
- **推断**：第五节「主假设」是由时序 + 代码口径推出的，**未坐实**。
- **未验证**：`browser_alive=false` 的真实机制；`collect_webview_pids` 的任何修改（本轮零改动）；真机打包验收（本轮无代码改动，未打包）。

## 八、本轮工具坑

- `probe-reuse.ps1` 的 S3 会被单实例守卫挡掉 ⇒ 想测「双实例并存」得先找到绕过守卫的办法，否则该场景不可构造。
- S2 启动后 9 s 采样会得到 `webview_ours=0`（webview 尚未创建）⇒ **不要把它当成「认不出后代」的证据**，
  必须等到 `heartbeat established` 之后再采样（本轮约 100 s 处的采样才有效）。
- 探针只打印「属于本应用」的 webview2，**没有打印非本应用的 webview2 父链** ⇒ 想确认「孤儿浏览器进程」必须
  额外枚举全部 `msedgewebview2.exe` 及其 ppid（本轮缺这一项，是下一棒第一个要补的口径）。
