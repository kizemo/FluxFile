# 交接：批次 66 —— 孤儿浏览器进程判别性复现（缺口 3）

> 日期：2026-12-13（本地）｜上一棒：`docs/handoff-2026-12-12-b65-webview-guard-gap3.md`
> 本轮**未改动** `collect_webview_pids` / `scan_webview_processes`（机制未坐实 ⇒ 按铁律不动）。
> 另落地一条**与机制无关**的可见性修复（见 §四），验证状态见 §五。
> 工作树仍带批次 63/64 的 34 个文件改动，**未提交 / 未推送 / 未发版**。

## 一、本轮目标

按批次 65 §六·1：构造**判别性**复现 —— 让上一个实例在「重负载 / 卡死」态被强杀，
**杀后不 sleep** 立刻枚举**全部** `msedgewebview2.exe` 的 ppid 是否指向已死 pid（孤儿），
再**立刻**启动新实例，看它是否接上这个孤儿 ⇒ `browser_alive=false`。

## 二、装置

- 脚本：`F:\soft\00selfmade\FluxFile\.superpowers\sdd\w19c\probe-orphan.ps1`（纯 ASCII）
- 产物：`F:\soft\00selfmade\FluxFile\.superpowers\sdd\w19c\probe-orphan.txt`（结束标记 `PROBE_DONE`）、
  控制台 `probe-orphan.console.txt`
- 补齐上一棒三条缺口口径：
  1. 枚举**全部** `msedgewebview2.exe`（不限本应用 marker），每条标注 `ppid` 与「父进程是否还活着」；
  2. 杀宿主后**不再固定 sleep 8 s**，改为 **400 ms 轮询 15 s**；
  3. 三种杀法对照：**R1 健康杀** / **R2 先 `NtSuspendProcess` 挂起宿主 + 20 个 CPU 燃烧器再杀**（模拟事故当时的卡死态）/ **R3 仅 20 个燃烧器高负载杀**；
     每轮杀完**立刻**重启新实例，再读应用日志与进程树。
- 每轮只有等到 `heartbeat established` 之后才采样（上一棒踩过「9 s 采样得 `webview_ours=0`」的假阴性）。
- **装置前置**：机器上若已装有 `C:\Program Files\Alpha File Manager\fluxfile.exe` 实例在跑，
  单实例守卫会让探针启动的仓库 release exe 直接起不来 ⇒ 首次运行被卡死（每轮干等 240 s 超时）后中止；
  关掉已安装版实例后重跑才拿到数据。

## 三、结果（三轮，数字均取自 `probe-orphan.txt`）

| 轮 | 杀法 | 杀后孤儿 | 孤儿存活 | 立刻重启后的浏览器进程 | `browser_alive` |
| --- | --- | --- | --- | --- | --- |
| R1 | 健康杀（宿主 pid 53720，12:08:16.100） | 本应用浏览器进程 **54420** 变孤儿 | **约 1 s**（12:08:16.642 `orphans=1` → 12:08:17.488 `orphans=0`） | 新宿主 64896 → 浏览器 **64660**（ppid=64896） | 无 false |
| R2 | 挂起（`SUSPENDED pid=64896 / 5324`，ntstatus=0）+ 20 燃烧器后杀（12:09:50.466） | 本应用浏览器进程 **64660** 变孤儿 | **≥ 15 s**（12:10:05.422 起 `orphans=1`，12:10:06.707 `ORPHAN_OURS[R2] pids=64660`） | 新宿主 81296 → 浏览器 **81304**（ppid=81296）；孤儿 64660 **未被复用** | 无 false |
| R3 | 20 燃烧器高负载杀（宿主 88036，12:11:27.201） | 本应用浏览器进程 **87088** 变孤儿 | **≥ 16 s**（12:11:27.719 → 12:11:43.303 `ORPHAN_OURS[R3] pids=87088`） | 新宿主 94652 → 浏览器 **94704**（ppid=94652）；孤儿 87088 **未被复用** | 无 false |

判别性条件确实被满足了：R2 / R3 里孤儿在**重启那一刻仍然活着**（R2 12:10:06.707 存活 → 12:10:07.243 重启；
R3 12:11:43.303 存活 → 12:11:43.819 重启），而新实例**仍然自己拉起了新的浏览器进程**，且新浏览器进程的
`ppid` = 新宿主。

应用日志侧：`FluxFile.log` 全历史 `browser_alive=false` 仍是 **15 条**（全部是 2026-12-12 事故那两段），
本轮（2026-12-13 04:07–04:13 UTC）**新增 0 条 false**。

## 四、结论：机制假设状态变化

- **「孤儿浏览器进程被新实例复用 ⇒ 父链断裂 ⇒ 认不出后代」这一主假设，本轮在三种杀法下均未成立**，
  且本轮已经满足了它此前从未被正确测过的判别条件（孤儿在重启瞬间仍存活）。
  ⇒ 该假设从「未验证」降级为「**在健康 / 挂起 / 高负载三种杀法下均未复现**」。
- **新坐实的事实（对后续设计有直接影响）**：
  - 杀宿主后**确实会留下父进程已死的本应用浏览器进程**；健康杀只活约 1 s，
    **挂起态 / 高负载态杀可活 15 s 以上**（R2/R3）。
  - ⇒ 若按批次 65 预选方向把识别口径改成「命令行 marker 匹配」，**这些残留孤儿会被当成「自己的 webview2」**
    ⇒ 可能掩盖真正的浏览器进程消失。改口径时必须同时处理「父进程已死的同 marker 残留进程」。
- **仍未排除的两条**（下一棒落点）：
  1. **结构性口径缺口**：`has_browser()` 只认 `parent == host_pid` 的 webview2
     （`src-tauri/src/webview_guard.rs:93-98` + `collect_webview_pids` 的 `if *parent == Some(host_pid)`）。
     若某次启动里浏览器进程**不是宿主的直接子进程**（仍是后代），则 `all_pids` 非空而 `browser_pids` 恒空
     ⇒ `browser_alive` **从第一轮起就永久 false、心跳照常新鲜、且不会自愈** —— 与事故特征完全吻合。
     本轮所有样本的浏览器进程都是宿主直接子进程，**该场景本轮未构造出来**。
  2. **进程表刷新竞态**：`scan_webview_processes()` 每 tick `System::new()` + `ProcessRefreshKind::nothing()`；
     宿主刚启动时读到 `name` / `parent` 与真实不符的窗口仍未验证（本轮 S1/R1/R2/R3 样本下读数均正常）。
- 已排除（沿用批次 65）：繁忙；双实例并存。

## 五、本轮代码改动（与机制无关的那一条，handoff 65 §六·2）

问题：`expect_browser` 取自 `browser_seen`，一次都没认到浏览器进程时 `BrowserProcessGone` 崩溃检测通道
**整场运行静默失效**（`webview_guard_runtime.rs` 的 `inner.browser_seen` / `expect_browser`）。

改动：

- `src-tauri/src/webview_guard.rs`：新增 `BROWSER_NEVER_SEEN_WARN_TICKS: u64 = 30` 与纯函数
  `browser_never_seen_alarm(tick_count, browser_seen)`；新增单测
  `browser_never_seen_alarm_only_fires_after_the_startup_window`
  （启动窗口内不告警 / 越阈值且从未认到必告警 / 认到过永不告警）。
- `src-tauri/src/webview_guard_runtime.rs`：`GuardInner` 新增闩锁字段 `browser_never_seen_warned`；
  每轮 tick 在算完 `tick_count` 之后检查一次，首次越阈值时打一条 WARN：
  `webview guard: never saw our WebView2 browser process in {tick} ticks; the BrowserProcessGone crash detection channel is DISABLED for this run`。

**验证状态**：Rust 单测已用 `.superpowers\sdd\build-fb4.cmd cargo-test <log> webview_guard` 提交执行
（后台任务 `bg_59696a95-c7ff-4703-925a-46be60c24152`，日志
`F:\soft\00selfmade\FluxFile\.superpowers\sdd\w19c\cargo-test-b66-guard.log`）。
**验证结果（2026-12-13 回读 `cargo-test-b66-guard.log` 终值）**：
`running 17 tests` → `test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 1938 filtered out; finished in 0.00s`；
其中 `browser_never_seen_alarm_only_fires_after_the_startup_window ... ok`。
编译 `Finished test profile ... in 3m 06s`，`fluxfile (lib test) generated 29 warnings`（均为既有存量）。
`npm run check` / release 打包 / 真机验收**均未跑**。

## 六、下一棒可直接接手的落点

1. ~~先回读 `cargo-test-b66-guard.log`~~ **已完成**：17 passed / 0 failed（含新单测），见 §五。
   下一棒先跑 `npm run check`，再走 §六·2。
2. 针对 §四「结构性口径缺口」构造判别性复现：让浏览器进程**不是宿主的直接子进程**（例如经由中间进程拉起 /
   换一种启动方式），验证 `all_pids` 非空而 `browser_pids` 空 ⇒ 复现「从第一轮起永久 false」。
   坐实后再改 `collect_webview_pids` 的 browser 判定（候选：后代中**没有 `--type=` 的那个**即浏览器进程，
   而非「父进程等于宿主」）。
3. 若改口径，**必须**同时处理 §四 新坐实的「父进程已死的同 marker 残留浏览器进程」——
   不能把它算作自己的浏览器进程。
4. `npm run check` + release 打包 + 真机验收（本轮无界面改动，但 §五 改了 Rust 代码）。
5. 批次 63 §八 其余遗留项仍未做：旧 60 s 阈值误判的判别性证据；`make-fixture.ps1` 重建夹具复跑
   `accept-del-hang-v4.ps1`；缺口 4（第三轮 12:27:41 被外部强杀未定性）。

## 七、已验证 / 推断 / 未验证

- **已验证（盘上可复查）**：§三 三轮结果与时间戳（`probe-orphan.txt`）；日志 false 总数 15 条未增长。
- **推断**：§四 结构性口径缺口是「从第一轮起永久 false 且不自愈」的最佳解释，**未坐实**。
- **未验证**：`browser_alive=false` 的真实机制；`npm run check`；release 打包；真机验收。

## 八、本轮工具坑

- **已安装版实例会挡住探针**：`C:\Program Files\Alpha File Manager\fluxfile.exe` 在跑时，
  仓库 release exe 被单实例守卫顶掉，探针每轮干等 `HeartbeatTimeoutSeconds`（240 s）⇒ 表现为「卡住」。
  判据：进程表里没有仓库 release exe，而日志尾部仍是另一个长跑实例的 `tick=NNNN`。
  跑探针前先确认没有任何 `fluxfile.exe`。
- **R2 里同时存在两个仓库 release exe 宿主**（64896 与 5324），`Kill-Ours` 两个都杀；
  写脚本时不要假设只有一个宿主。
- 杀后**不要**固定 sleep：本轮孤儿在健康杀下只活约 1 s，sleep 8 s 必然错过（这正是上一棒「已证伪」结论的来源）。
- 本机 `~/.cargo/bin` **没有 `cargo.exe`**（只有 `rustup.exe` 等）⇒ 直接 `cargo test` 不存在，
  必须走 `.superpowers\sdd\build-fb4.cmd cargo-test [logfile] [filter]`（它注入 MSVC + 锁 1.90 工具链 + 预检标准库）。
