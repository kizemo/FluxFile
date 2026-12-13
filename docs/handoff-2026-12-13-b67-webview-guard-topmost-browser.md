# 交接：批次 67 —— 坐实「结构性口径缺口」并改掉 `has_browser()` 的口径

> 日期：2026-12-13（本地）｜上一棒：`docs/handoff-2026-12-13-b66-orphan-probe.md`
> 本轮**先坐实、后改口径**：判别性复现成立之前，`collect_webview_pids` / `scan_webview_processes` 一行未动。
> 工作树仍带批次 63/64/66 的改动，**未提交 / 未推送 / 未发版**。

## 一、本轮目标

1. 按批次 66 §五 回读 `browser_never_seen_alarm` 改动的单测结果（红则先修）；
2. **首要项**：构造「浏览器进程是后代但不是宿主直接子进程」的**判别性复现**，坐实 `has_browser()` 的结构性口径缺口；
3. 改口径时**同时**处理「父进程已死的同 marker 残留浏览器进程」；
4. 补可观测性 —— 2026-12-12 那次事故之所以无法回溯，根因就是日志里一条进程树信息都没有；
5. 门禁 + 打包 + 真机验收 + 收口 handoff 与台账。

## 二、§五 回读：批次 66 的 Rust 改动全绿

回读 `F:\soft\00selfmade\FluxFile\.superpowers\sdd\w19c\cargo-test-b66-guard.log`：

- `running 17 tests` → `test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 1938 filtered out`；
- 含 `browser_never_seen_alarm_only_fires_after_the_startup_window ... ok`；
- 编译 `Finished test profile ... in 3m 06s`，`fluxfile (lib test) generated 29 warnings`（存量）。

⇒ **批次 66 的 Rust 改动全绿，本轮不返工**，直接进入 §三。

## 三、判别性复现（口径缺口坐实）

### 装置（真实进程树 + 生产函数，不造假数据）

新文件 `src-tauri/src/webview_guard_probe.rs`（**只在测试构建里存在**，`lib.rs` 里 `#[cfg(test)] mod webview_guard_probe;`）：

1. 测试进程 P 拉起**真实的** `fluxfile.exe`（应用）⇒ 应用是 P 的**直接子进程**；
2. WebView2 自己把浏览器进程拉成应用的直接子进程 ⇒ 浏览器是 **P 的孙进程**；
3. 读整张**真实**进程表，用**生产函数** `collect_webview_pids` 以两个不同的 `host_pid` 各算一次：
   - **好样本** `host_pid = 应用 pid`：浏览器是直接子进程 ⇒ `browser_pids` 非空、`has_browser() == true`；
   - **坏样本** `host_pid = P 的 pid`：浏览器是后代但不是直接子进程
     ⇒ `all_pids` 非空、`browser_pids` 空、`has_browser() == false`。
4. 两次调用读的是**同一张进程表**，唯一变量是「宿主是谁」
   ⇒ 差异只可能来自「必须是直接子进程」这一条假设。

跑法：`.superpowers\sdd\build-fb4.cmd cargo-test <log> "webview_guard_probe -- --ignored --nocapture"`
产物：`.superpowers\sdd\w19c\probe-grandchild.txt`（末尾 `PROBE_DONE`）。

### 第一轮（**旧口径**，改代码之前）

| 项 | 值 |
| --- | --- |
| 真实进程树 | 测试进程 `30680` → 应用 `14964` → 浏览器 `36348` |
| 浏览器 marker | `--webview-exe-name=fluxfile.exe --user-data-dir=.../probe-userdata/webview/EBWebView`（`MARKER ours? true`） |
| 好样本 `host_pid=14964` | `browser_pids=[36348]` `all_pids=[36348, 33216]` `has_browser=true` |
| 坏样本 `host_pid=30680` | `browser_pids=[]` `all_pids=[36348, 33216]` **`has_browser=false`** |
| 判据 | `APP_IS_DIRECT_CHILD true` / `BROWSER_IS_GRANDCHILD true` / **`GAP_CONFIRMED true`** |
| 测试结果 | `test result: ok. 1 passed; 0 failed` |

⇒ **结构性口径缺口坐实**：浏览器进程确实活着、确实在宿主进程树里，只是**不是宿主的直接子进程**，
旧口径就让 `browser_pids` 恒空 ⇒ `browser_alive` 从第一轮起永久 false、心跳照常新鲜、不自愈
—— 与 2026-12-12 事故特征完全吻合。

### 第二轮（**新口径**，同一张真实树形状）

`host_pid=4928`（拉起者）时：`browser_pids=[71324]`、`has_browser=true` ⇒ 缺口已被堵住。

### 第三轮（探针改成双向断言，常驻回归闸门）

探针里保留了**旧口径的参考实现** `legacy_browser_pids()`，同一张进程表同时算两遍：

- `LEGACY_GAP` = 旧口径在坏样本上恒空（缺口仍可复现，用来证明装置本身没坏）；
- `CURRENT_FIXED` = 新口径在好样本与坏样本上**都**认得出来。

⇒ 以后谁把口径改回「必须是直接子进程」，这个 `#[ignore]` 用例就会红。

**第三轮实测数字**（`.superpowers\sdd\w19c\cargo-test-b67-probe3.log`）：

| 项 | 值 |
| --- | --- |
| 真实进程树 | 测试进程 `114832` → 应用 `114932` → 浏览器 `115076` |
| 好样本 `host_pid=114932`（应用） | `browser_pids=[115076]` `legacy=[115076]` `has_browser=true` |
| 坏样本 `host_pid=114832`（拉起者） | `browser_pids=[115076]` `legacy=[]` **`has_browser=true`** ← 新口径把坏样本救回来了 |
| 判据 | `APP_IS_DIRECT_CHILD true` / `BROWSER_IS_GRANDCHILD true` / **`LEGACY_GAP true`** / **`CURRENT_FIXED true`** |
| 测试结果 | `test result: ok. 1 passed; 0 failed; 0 ignored; 1958 filtered out` |

## 四、口径怎么改的（以及为什么不用命令行 marker）

### 新口径：webview 子树的最顶层 + 父链完整

`collect_webview_pids` 现在这样认浏览器进程（`src-tauri/src/webview_guard.rs`）：

1. 候选 = 宿主进程树里所有 `msedgewebview2.exe`（`all_pids`，口径不变）；
2. 浏览器进程 = 其中**父进程还活着、且父进程不是 webview 进程**的那一个
   （父进程是宿主 ⇒ 常见情形；父进程是宿主树里别的活进程 ⇒ 浏览器被挂到了中间进程下面）；
3. 父进程**不在进程表里**（已死）⇒ 一律排除。

### 为什么这一条同时解决「父进程已死的同 marker 残留」

批次 66 已坐实：强杀宿主后会留下**父进程已死的本应用浏览器进程**（挂起 / 高负载态可活 15 s 以上）。
本口径按**父链完整性**判断，不看命令行 marker ⇒

- 残留进程的父进程已不在进程表里 ⇒ **自动排除**，不会被误当成自己的浏览器进程；
- 真正的浏览器进程死掉之后，它的渲染 / GPU / utility 子进程**不会顶替它**
  （父链断在已死的浏览器 pid 上 ⇒ 同样被排除）⇒ 崩溃检测通道不会被自己堵死。

### 为什么不用「命令行 marker」口径（批次 65 的预选方向）

1. **会把残留孤儿算成自己的浏览器** ⇒ 可能掩盖真正的浏览器进程消失（批次 66 §四 已警示）；
2. **要拿到命令行就得刷新 cmdline**：看门狗每 2 秒一轮，2026-12-12 那次事故正是机器被压满的时候
   ⇒ 扫描成本必须保持廉价；
3. 纯 ancestry + 父链完整的规则**已经足够**，且天然排除残留。

### 单测（3 条新增，均在 `webview_guard::tests`）

| 用例 | 断言 |
| --- | --- |
| `collect_webview_pids_accepts_a_browser_that_is_not_a_direct_child` | 浏览器挂在中间进程下 ⇒ `browser_pids=[12]`、`has_browser()` 为真 |
| `collect_webview_pids_excludes_webview_processes_whose_parent_is_dead` | 父进程已死的残留（含其子进程）**不进** `browser_pids` |
| `collect_webview_pids_does_not_promote_an_orphaned_renderer_to_browser` | 浏览器死后的孤儿渲染进程**不被顶替**成浏览器 |

## 五、可观测性（事故当时缺的就是这个）

- 周期存活日志新增 `browser_pids={:?}` 与 `webview_pids={:?}`
  ⇒ 下次再出现「认不出浏览器进程」，一眼能看到「webview 后代在、浏览器不在」；
- 新增 WARN（带闩锁，状态成立时只打一条、恢复后重新武装）：
  `webview guard: webview descendants exist but no browser process was recognized: webview_pids=[...] webview_parents=[...]`
  —— 这条正是 2026-12-12 事故当时**完全没有**的现场证据；
- `WebviewProcessSnapshot` 新增诊断字段 `webview_parents: Vec<(u32, Option<u32>)>`（pid → 父 pid）。

## 六、代码改动清单（本轮）

| 文件 | 性质 | 内容 |
| --- | --- | --- |
| `src-tauri/src/webview_guard_probe.rs` | **新增** | 判别性复现探针（`#[cfg(test)]`，`#[ignore]` 用例 + 旧口径参考实现） |
| `src-tauri/src/webview_guard.rs` | 改 | `collect_webview_pids` 口径（webview 子树最顶层 + 父链完整）；`WebviewProcessSnapshot` 加 `webview_parents`；3 条新单测 |
| `src-tauri/src/webview_guard_runtime.rs` | 改 | `GuardInner` 加闩锁 `browser_unrecognized_warned`；新增 WARN；周期日志加 `browser_pids` / `webview_pids` |
| `src-tauri/src/lib.rs` | 改 | 加 `#[cfg(test)] mod webview_guard_probe;`（2 行） |
| `AGENTS.md` | 改 | 新增 §2.25「判『浏览器进程是否还在』的四条硬事实」（口径 + sysinfo API + cargo 锁 + 探针约定） |
| `docs/handoff-2026-12-12-b64-date-locale.md` | 改 | **顺手修表**：第 46 行 `` `regionalFormat.code \|\| locale.value` `` 的竖线未转义 ⇒ 该行被切成 4 列（表头只有 2 列）⇒ 多余列会被 GFM 静默丢弃。本轮 `npm run check` 的表格门禁报红指向的正是这份**批次 64 的**文档 |
| `docs/open-items-2026-11-24.md` | 改 | §2 OPEN 里「看门狗 `browser_alive` 通道失效」一行改写为本轮口径与落点 |

前端**零改动**。

## 七、验证结果

数字一律盘上回读。

| 验证项 | 结果 | 产物 / 判据 |
| --- | --- | --- |
| 批次 66 改动回读（Rust 单测） | `running 17 tests` → `17 passed; 0 failed; 0 ignored` | `.superpowers\sdd\w19c\cargo-test-b66-guard.log` |
| 看门狗模块单测（含本轮 3 条新用例） | `running 21 tests` → `20 passed; 0 failed; 1 ignored`（那 1 个 ignored = 探针） | `.superpowers\sdd\w19c\cargo-test-b67-guard.log` |
| 判别性探针（真实进程树 + 生产函数） | `1 passed`；`LEGACY_GAP true` / `CURRENT_FIXED true` | `.superpowers\sdd\w19c\cargo-test-b67-probe3.log` |
| 门禁 `npm run check` | **`CHECK_EXIT=0`**：vitest `Test Files 384 passed (384)` / `Tests 4148 passed (4148)`；重批次 `Test Files 3 passed (3)` / `Tests 32 passed (32)`；`[sandbox-gate] OK 全部扩展入口通过`；`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`；`ICON_AUDIT total=134 named=113 unnamed=21 known=21 new=0`；`SLIDER_NAMES_OK sliders=10 named=10`；README / CHANGELOG 语言门禁 OK | `.superpowers\sdd\w19c\check-b67b.log`（首跑 `check-b67.log` 曾报红，见本节下方） |
| release 打包 | `BUILD_EXIT=0`：`fluxfile.exe` **89,655,296 B** / SHA256 `64781ED1BE39B5BD81F4833FC64C0F70711FDC2F26D200AA16C44EC9BC60B6D8`；安装包 `FluxFile_5.0.1_x64-setup.exe` **47,549,250 B** / SHA256 `9597ADC92CBB1BE7852AD3B9157747320A4F0ABA8CAB021610BB758868482D87` | `reports\build-guarded.log` |
| 二进制级校验（新字段确实进了包） | `browser_pids=` / `webview_pids=` / `webview descendants exist but no browser process was recognized` / `never saw our WebView2 browser process` / `browser_alive=` **各 ≥1 命中**（阳性对照 `com.fluxfile.app` 5 命中） | release exe 字节扫描 |
| 真机验收（release 产物，非 dev） | **`ACCEPT_OK=True`**：`browser_alive=true`、`browser_pids=[43880]`、`webview_pids=[42944, 43880, 43448, 44604, 42752, 42992]`；`NEVER_SEEN_WARN count=0`、`UNRECOGNIZED_WARN count=0`、`VANISHED_WARN count=0`；真实 user-data before/after 均 **38 文件 / 8,966,525 B**，逐文件 SHA256 比对 `USERDATA_DIFF_COUNT=0` | `.superpowers\sdd\w19c\accept-b67-guard.txt`（脚本 `accept-b67-guard.ps1`）；应用日志 `%LOCALAPPDATA%\com.fluxfile.app\logs\FluxFile.log` |

**门禁首跑报红的处理（诚实留档）**：首跑 `npm run check` 红在 `src/utils/__tests__/readme-markdown-table.test.ts`
⇒ 指向 `docs\handoff-2026-12-12-b64-date-locale.md` 第 46 行：单元格里的 `||` 竖线**未转义**
⇒ 该行被切成 4 列而表头只有 2 列 ⇒ GFM 会**静默丢弃多余列**。
这是**批次 64 留下的文档缺陷**，与本轮 Rust 改动无关；按仓库既有写法转义成 `\|\|` ⇒
复跑该文件 `562 passed` ⇒ 再复跑整条门禁得 `CHECK_EXIT=0`。

## 八、遗留与下一棒落点

1. **事故的真实机制仍未坐实**：本轮坐实的是「结构性口径缺口」这个**盲区**并把它堵上，
   但 2026-12-12 那 15 条 `browser_alive=false` 的**具体成因**仍然未知
   （当时日志里没有任何进程树信息，无法回溯）。现在这条链路补上了可见性，
   ⇒ **下一棒若再出现 `browser_alive=false`，日志会直接给出 pid 与父 pid**，可据此定性。
2. 批次 63 §八 其余遗留项仍未做：旧 60 s 阈值误判的判别性证据；
   `make-fixture.ps1` 重建夹具复跑 `accept-del-hang-v4.ps1`；缺口 4（第三轮 12:27:41 被外部强杀未定性）。
3. 探针文件 `webview_guard_probe.rs` 是取证装置，**留在仓库里**当常驻回归闸门
   （`#[ignore]`，不进 `npm run check`，需要时用 `-- --ignored --nocapture` 显式触发）。

## 九、已验证 / 推断 / 未验证

- **已验证（盘上可复查）**：§三 三轮判别性复现的数字与探针产物；
  §四 三条新单测；§五 日志字段改动（源码可查）；§七 门禁 / 打包 / 真机验收三项。
- **推断**：结构性口径缺口是 2026-12-12 事故「从 tick=30 起永久 false 且不自愈」的**最佳解释**，
  但事故本身**没有**复现 ⇒ 仍是推断。
- **未验证**：事故的真实机制；**真机上是否真的发生过「浏览器不是直接子进程」**
  —— 本轮真机只验到**正常情形**（浏览器恰是直接子进程）下新口径工作正常；
  坏样本那一侧只有**探针 + 单测**覆盖，**没有真机复现**。

## 十、本轮工具坑

- **sysinfo 0.38 的 `process.cmd()` 返回 `&[OsString]`（不是 `Option<&[OsString]>`）**
  ⇒ 直接 `.map()` 编译不过，要 `.iter()`；`ProcessRefreshKind::everything()` 才有命令行。
- **`filter(|&(pid, parent, is_webview)| ...)` 的解引用层数**：闭包参数是 `&(&u32, &Option<u32>, &bool)`，
  match ergonomics 已经拆过一层 ⇒ 用 `*is_webview` / `*parent == Some(host_pid)`，写成 `**` 会报 E0614。
- **`cargo test --lib` 会与 `cargo build --release` 抢同一个 target 目录锁**
  ⇒ 后台并行跑时后者会静默等待（`Blocking waiting for file lock on build directory`），日志里看不出来。
- **探针跑前必须确认没有任何 `fluxfile.exe` 在跑**（批次 66 §八 同款坑）：
  已安装版 `C:\Program Files\Alpha File Manager\fluxfile.exe` 会挡住仓库 exe（单实例守卫）。
- **debug 二进制的 `SFM_E2E_DATA_DIR` 隔离生效**（release 会被编译掉）
  ⇒ 探针优先用 `target\debug\fluxfile.exe` + 隔离目录，不碰真实 user-data。
- **后台跑 `npm run check` 时输出重定向到文件**（`> file 2>&1`），不要挂管道。
