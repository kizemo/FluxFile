# 批次 76 交接文档：Focus Sync 侧车 `/health` 补 `afm_pid` / `host_pid` 诊断字段

- 日期：2026-12-15
- 仓库：`F:\soft\00selfmade\FluxFile`
- 上一棒：`docs/handoff-2026-12-15-fluxfile-focus-sync-brand-rename-fix.md`（批次 75）
- 台账：`docs/open-items-2026-11-24.md`（§2 OPEN 第 4 行「批次 75 残留待办」已被本批闭合）
- 接力链：`docs/relay.json` 本轮**未改**（`status=done`、5 个 stage 全 done ⇒ 本轮**不是**接力链的一环，按普通会话收尾）

---

## 一、背景

批次 75 坐实并修复了 Focus Sync 侧车「因品牌更名而整体失效」的根因：侧车 `sidecar/src/uia_event.rs` 的 `is_afm_window()` 硬编码旧品牌标题 `starts_with("Alpha File Manager")`，2026-12-08 改名后主窗口标题变成 `FluxFile` ⇒ 侧车永远认不出宿主 ⇒ `afm_pid ≡ 0` ⇒ 从未记录「宿主 → 外部对话框」的交接 ⇒ 外部「另存为」写回**全部**被 `opened_write_back_skip_no_afm_visit` 拒绝（真机全天 skip 2,594 / 写回 0）。

批次 75 收口时留下一项**零授权、零发布风险、可逆**的技术残留：**`/health` 不暴露 `afm_pid`**。也就是说，「侧车到底认没认出宿主」这个决定性字段，出事时只能去翻 36 MB 的事件日志 `%LOCALAPPDATA%\kizemo\focus-sync\logs\spike.log` 才能知道。台账 §2 OPEN 第 4 行与批次 75 handoff §九 均指向这一项。

本轮 = **批次 76**：只做**观测字段**，不动任何行为。

---

## 二、目标与边界

**目标**：`/health` 同时暴露两个 pid 字段

- `afm_pid` —— **当前生效**的宿主 pid
- `host_pid` —— **启动时**按父进程身份认下的 pid

**明确不做**（逐条说明理由）：

| 不做的事 | 理由 |
|---|---|
| 不动写回逻辑、闸门、逃逸阀 | `FOCUS_SYNC_AFM_GATE=0` 是行为契约变更，**禁作解决方案**；本批只加观测 |
| 不升版本号 | 升版会牵连侧车 `SPIKE_VERSION` + 扩展 `package.json` + `installer` 4 处 + README 3 处 + NSIS 重打 + 真机重装（动真实 `user-extensions.json`）⇒ 属**发版**范畴（对外发布 = 需用户拍板） |
| 不重打 NSIS 安装包、不真机重装扩展 | 同上；且当前 NSIS 包 `kizemo.focus-sync-0.6.5-setup.exe`（998,374 B）未分发 |
| 不碰 `src-tauri/src/webview_guard.rs` | 本轮与看门狗无关；`browser_alive` 口径由「零 false 计数」固化 |
| 不跑 `webview_guard_probe`（`#[ignore]` 档） | 本轮零改动该模块，跑它价值低、成本高（需整轮 `cargo test --lib` + 拉真机） |

---

## 三、改动清单

### 3.1 `extensions/kizemo.focus-sync/sidecar/src/state.rs`

- `AppState` 新增 `host_pid: AtomicU32`（启动时父进程身份认下的宿主 pid）
- `new()` 中初始化
- `adopt_host_pid()` 改为**同时**写 `host_pid` 与 `afm_pid` 两槽
- 新增 `host_pid()` getter
- `health_snapshot()` 填充 `afm_pid` / `host_pid`
- `HealthSnapshot` 结构体新增两个字段

### 3.2 `extensions/kizemo.focus-sync/sidecar/src/http_server.rs`

- `HealthResponse` 新增 `afm_pid: u32` / `host_pid: u32`
- `handle_health` 填充两字段
- 3 个测试构造点补字段

### 3.3 一次性补丁脚本（不入库）

- `.superpowers/sdd/patch-b76-health-pid.cjs`（node 脚本，逐锚点断言命中数，命中不符即 `PATCH_ABORTED` 退出码 1）。`.superpowers/` 被 eslint 忽略且不入 git。

### 3.4 字段语义（关键设计）

| 字段 | 含义 | 取值 0 的含义 |
|---|---|---|
| `afm_pid` | 当前**生效**的宿主 pid | **认不出宿主 ⇒ 写回必被全拒**（批次 75 故障期的形态） |
| `host_pid` | **启动时**按父进程身份认下的 pid（`host_pid_by_parent_process()` + `Tauri Window` 窗口类校验） | 启动时就没认出来 |

- 运行时窗口学习**不会覆盖** `host_pid`。
- 两者**不相等** ⇒ 运行时学到的是**别的实例**的窗口 ⇒ 闸门认错宿主 —— 这类现场此前完全不可见。

### 3.5 app 侧兼容性（已核代码）

`src-tauri/src/focus_sync_health.rs::parse_health` 用 `serde_json::Value` 手工取字段，**无 `deny_unknown_fields`** ⇒ 新增字段不会破坏 app 解析。`version_skew(sidecar_version, extension_version)` 只写日志、不改行为。

---

## 四、新增单测

- `state.rs`：`adopting_a_host_pid_fills_both_the_startup_and_the_effective_slot`
- `state.rs`：`the_runtime_window_learn_does_not_rewrite_the_startup_host_pid`
- `http_server.rs`：`health_response_shows_a_zero_host_pid_instead_of_hiding_it`
  —— **关键口径**：证明 `afm_pid=0` 这个**故障态**必须**显形**，不能与「没有该字段」混淆。

---

## 五、门禁（盘上回读）

| 装置 | 结果 |
|---|---|
| 侧车 `cargo test`（`npm run check` **不覆盖** Rust 侧车） | **158 passed / 0 failed / 0 ignored**（日志 `.superpowers/sdd/build-sidecar-test.log`） |
| 侧车 `cargo build --release --bin spike` | EXIT=0 |
| 仓库 `npm run check` | CHECK_EXIT=0（日志 `.superpowers/sdd/b76-npm-check.log`） |

> **版本标记说明**：代码注释里的 `v0.6.6` 标签指的是**下一个发版号**（发版批次会把侧车 `SPIKE_VERSION` + 扩展 `package.json` + NSIS 包统一提到 0.6.6），**当前二进制仍自报 `version=0.6.5`** —— 两者不矛盾，但读日志、看 `/health` 或核对版本时，别把注释标签当成运行时版本。

---

## 六、真机验收

### 6.1 部署

新二进制 **2,923,520 B** / sha256 `8AA0B6EB26AD7B5AD25C07BC772B8114C751E21C9E6EDA4A4B616759E67153EB`，三份**逐字一致**：

- 仓库 `extensions/kizemo.focus-sync/bin/focus-sync-sidecar.exe`
- `%APPDATA%/com.fluxfile.app/extensions/kizemo.focus-sync/bin/focus-sync-sidecar/focus-sync-sidecar.exe`
- `%APPDATA%/com.sigma-file-manager.app/extensions/kizemo.focus-sync/bin/focus-sync-sidecar/focus-sync-sidecar.exe`

停旧侧车 → 双投 → 监管进程重拉 ⇒ 侧车 **pid 270964（ppid 481796）**，二进制来自 `com.fluxfile.app` 目录。

### 6.2 决定性证据：`/health`

```
{"status":"ok","uptime_secs":107,"uia_healthy":true,"session_id":1,"version":"0.6.5",
 "mode":"spawn","first_push_received":true,"extension_alive":true,"afm_visit_latched":false,
 "afm_pid":481796,"host_pid":481796}
```

⇒ `afm_pid` = 应用真实 pid、`host_pid` = 启动时父进程身份，**两者相等** ⇒ 未认错实例。

对照批次 75 故障期：`afm_pid` 恒为 0，skip 2,594 次 / 写回成功 0 次。

### 6.3 事件日志

```
15:22:12Z  host_pid_learned  host process identified by parent pid=481796 (owns a 'Tauri Window' top-level window)
```

---

## 七、已验证 / 推断 / 未验证

### 已验证

1. `/health` 已暴露 `afm_pid` / `host_pid`，真机实测两者均为 **481796**（= 应用真实 pid）。
2. 侧车 `cargo test` **158 全绿**；release build EXIT=0。
3. 新二进制部署到**两处**已安装扩展目录 + 仓库 bin，三份 sha256 逐字一致；监管重拉后 `ppid=481796`。
4. app 侧 `parse_health` 用 `serde_json::Value` 手工取字段、无 `deny_unknown_fields` ⇒ 新增字段不破坏 app 解析（已核代码）。
5. 本轮真机应用日志里 `browser_alive=false` 计数 **0**、`browser_pids=[481316]` 正常列出 ⇒ 批次 67 的 webview 口径持续有效（本轮零改动 `webview_guard.rs`）。
6. `version_skew()` 不告警：侧车 `SPIKE_VERSION` 与扩展 `package.json` 同为 0.6.5。

### 推断（未单独取证）

1. `host_pid ≠ afm_pid` ⇒ 认错宿主：逻辑上成立（两者写入口不同、运行时学习不覆盖启动槽），但本轮**未构造出**该现场。
2. `/health` 的 `version` 字段仍是 0.6.5 ⇒ **无法区分新旧构建**；**新字段的存在性本身即版本标识**。

### 未验证

1. **写回链路本轮未复验** —— 本轮 e2e（`#32770` 对话框夹具）之后，事件日志除心跳外**无任何对话框事件** ⇒ 夹具未被侧车识别为可写回对话框 ⇒ 没有产生新的 `opened_write_back`。沿用批次 75 已坐实结论（`13:08:14Z opened_write_back ... writing current`）。本批只加观测字段、不触碰写回逻辑 ⇒ 不影响该结论，但**不得声称本轮 e2e 复验了写回**。
2. 未升版、未重打 NSIS 包、未真机重装 ⇒ 装到别的机器上的 0.6.5 包**仍不带**这两个字段。
3. 未跑 `webview_guard_probe`（`#[ignore]` 档）：本轮零改动该模块，改以「零 false 计数」作为口径仍生效的证据。

---

## 八、证据路径

| 证据 | 路径 |
|---|---|
| 侧车单测（158 全绿） | `.superpowers/sdd/build-sidecar-test.log` |
| 侧车 release build | `.superpowers/sdd/build-sidecar.log` |
| 真机部署（字节数 + sha256 + 重拉 pid/ppid） | `.superpowers/sdd/deploy-focus-sidecar.log` |
| `/health` 部署后快照 | `.superpowers/sdd/b76-health-after-deploy.log` |
| `/health` e2e 后快照 | `.superpowers/sdd/b76-health-after-e2e.log` |
| 仓库门禁 | `.superpowers/sdd/b76-npm-check.log` |
| 一次性补丁脚本（锚点断言） | `.superpowers/sdd/patch-b76-health-pid.cjs` |
| 侧车事件日志 | `%LOCALAPPDATA%/kizemo/focus-sync/logs/spike.log` |
| 应用日志（`browser_alive` 计数） | `%LOCALAPPDATA%/com.fluxfile.app/logs/FluxFile.log` |

---

## 九、本轮踩到的坑（下一棒别再试）

1. `build-sidecar.cmd test` 与 release build **共用同一个日志路径** `build-sidecar.log` ⇒ 后跑的那个覆盖前一个 ⇒ 要留测试数字**必须另存**（本轮存为 `build-sidecar-test.log`）。
2. Bash 工具里 `cd <目录>` 之后再写文件会被本地安全策略拦（`write/delete targets cannot be verified safely after a command working directory change`）⇒ 用**绝对路径**，别 `cd`。
3. 含中文的文档批量改要用 node `.cjs` 脚本，**不要** PowerShell `Get-Content -Raw` / `Set-Content`（无 BOM UTF-8 会被按 ANSI 读坏）。
4. PowerShell 函数名别用 `cp` / `CP`（内置别名 `Copy-Item` 优先级更高，会**静默劫持**调用）。
5. 侧车日志 `spike.log` 有 35 万行 ⇒ 别全量 grep；按**时间窗 + kind** 过滤，否则只看得到 2026-10 的旧记录。

---

## 十、下一步计划

1. **发版由用户拍板（唯一待拍板的技术项）**：若发 5.1.2，必须把侧车 `SPIKE_VERSION` + 扩展 `package.json` + `installer` 4 处 + README 3 处 **统一提到 0.6.6**，重打 NSIS 包并**真机重装**（会改真实 `user-extensions.json`）⇒ 本轮刻意未做。
2. 台账 §2 剩余三项分别需要外部条件：① `browser_alive` 通道 —— 等下一次真机出现 `browser_alive=false` 现场才能定性；② 版本号与 CHANGELOG —— 等用户拍板；③ winget `WINGET_TOKEN` —— 等用户在 GitHub 网页建 secret。
3. `docs/relay.json` 本轮**未改**（`status=done`、5 个 stage 全 done ⇒ 本轮不是接力链的一环，按普通会话收尾，不起链）。
4. 若将来要坐实「写回链路在带新字段的二进制上仍然成立」，**正确的 e2e 顺序是：先拉对话框夹具、再让应用置前**（应用置前会推 path update ⇒ 侧车在活动对话框上写回）；本轮顺序相反 ⇒ 推 path 时对话框还没出现 ⇒ `set_path_no_dialog`。

---

## 十一、提交与推送记录

- 代码笔：`5e132396` —— `fix(focus-sync): expose the host pid in the sidecar health response`
- 台账 + 交接文档笔：本笔（哈希以 `git log --oneline -1` 盘上回读）—— `docs: record the batch 76 focus sync health diagnostics`
- 推送：`git -c http.proxy= -c https.proxy= push origin main`（本机全局代理 `127.0.0.1:7897` 需临时禁用；若遇 `schannels: failed to receive handshake` 先原样重试一次）
