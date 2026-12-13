# 交接 · 批次 62（2026-12-12）· 用仓库内 e2e 通道验 W-19 残留② 候选③「单目录病态条目数」

> 本文件自包含：背景、目标、做法、验证数字（全部盘上回读）、未做边界、下一轮待办、证据路径。
> 上一轮交接：`docs/handoff-2026-12-11-b61-e2e-build-pipeline.md`（§8 第 1 条就是本轮要做的事）。
> 待办台账：`docs/open-items-2026-11-24.md`（W-19 行尾已追加本轮结论，§变更记录已加批次 62 行）。

## 1. 一句话结论

**候选③「单目录病态条目数」判死**：在 **100,000 条目的单目录**上，渲染进程 CDP 回包**全程 0 超时**（171 次心跳、p50=3ms / p95=32ms / max=566ms），
与对照组 200 条目（115 次心跳、0 超时、p50=2ms / p95=34ms / max=661ms）**同量级**，造不出批次 56 记录的「>30s 回包停摆」。
残留②**仍不写「已闭合」**，候选面收窄为**只剩 ② commit 阶段**。本轮未改产品代码、未提交、未发版。

## 2. 背景与目标

上一轮（批次 61）把「WebDriver 真机视觉层通道」固化成仓库内可复现流程后，§8 第 1 条要求：
用这条通道验 W-19 残留②（全局搜索大结果集渲染停摆）。台账上剩余候选为
**② commit 阶段（`is_committing=true`）** 与 **③ 单目录病态条目数**（候选①「已渲染大结果集布局开销」已在批次 72 判死）。
本轮选 **③**，因为它是唯一能**自造夹具、完全受控**的候选（② 在批次 73 因 commit 以 I/O 错误中止而「没测到」）。

## 3. 本轮做法（全部在本仓内，未动版本库内任何产品代码）

### 3.1 探针 `.superpowers/sdd/w19c/probe.mjs`（新增，本机工作区，不入库）

一次跑完的完整链路（读脚本，不要凭记忆复述）：

1. **前置守卫**：若已有 `fluxfile` 进程则**拒绝启动**（避免抢单实例锁 / 干扰用户实例）；
2. **自造夹具**：`<tag>` 目录，条目数不等于目标值就重建（空文件 `entry-0000000.txt`）；
3. **隔离数据目录**：`SFM_E2E_DATA_DIR=<work>/data-<tag>`（debug 构建才生效），
   并在 `<root>/data/user-data/` 下种子 `user-workspaces.json`（单 tabGroup、`type=directory`、
   `path=<夹具>`、`currentTabGroupIndex=0`）与 `user-settings.json`（复制既有夹具）⇒ **落地目录确定**；
4. **启动**：`src-tauri/target/debug/fluxfile.exe` + `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9371`
   （debug 构建的应用侧转发，见 `src-tauri/src/lib.rs` 的 `forward_webview2_browser_args`）；
5. **接 CDP**：`http://127.0.0.1:9371/json/list` 找 `type=page` 且 url 含 `tauri.localhost` 的 target，Node 内置 `WebSocket` 直连；
6. **采样**：每 500ms 一次 `Runtime.evaluate('1')`（单次超时 30s，记 lag / 超时 / 错误），
   每 10 次取一次页面快照（地址栏 `data-e2e-current-path`、渲染条目数 `data-entry-path`、
   `file-browser-loading` 是否存在、rAF 缺口、定时器缺口、区间 fps）。**页面重载会冲掉采样器 ⇒ 快照点按需重装并按区间重置计数**；
7. **收尾**：杀子进程 + 按**完整可执行路径**收 `src-tauri/target/debug/fluxfile.exe`，写 `<tag>.json` / `<tag>.log`。

判据：`timeouts > 0` 或 `p95 > 2000ms` ⇒ `STALL_OBSERVED`，否则 `NO_STALL`。

### 3.2 台账写入脚本 `.superpowers/sdd/w19c/update-ledger.mjs`

用 node 改 `docs/open-items-2026-11-24.md`（W-19 行尾追加、§变更记录表尾加一行、头部「最近更新 / 上一更新」轮换），
避免用 PowerShell 改带中文的源文件。

## 4. 验证结果（数字全部盘上回读自 `.superpowers/sdd/w19c/{good,bad}.json`）

| 项 | good（对照） | bad（压力） |
|---|---|---|
| 单目录条目数 | 200 | **100,000** |
| 采样时长 | 60 s | 90 s |
| 心跳成功数 | 115 | 171 |
| **超时数** | **0** | **0** |
| 错误数 | 0 | 0 |
| 回包 p50 / p95 / max | 2 / 34 / 661 ms | 3 / 32 / 566 ms |
| 最大 rAF 缺口 | 683.4 ms | 566.7 ms |
| 最大定时器缺口 | 723.3 ms | 828.6 ms |
| 区间 fps（末次） | 56.4 | 60 |
| 地址栏落地 | `…/w19c/fixture-good` | `…/w19c/fixture-bad` |
| 渲染条目数（虚拟列表） | 30 | 30 |
| 判定 | `NO_STALL` | `NO_STALL` |

### 4.1 判据的鉴别力（必须一起读，否则会误判）

- **有效判据 = 心跳超时 / 回包延迟**：两组 0 超时、p95 同量级（34ms vs 32ms）⇒ 10 万条目**不产生**回包停摆。
- **无鉴别力的判据 = rAF / 定时器缺口**：对照组启动期 683ms **≥** 压力组 567ms ⇒ 这项**不能**用来区分，
  已在本文件与台账里标注「不得当判据」。
- **附带观察（不是停摆）**：bad 侧目录**加载态持续约 52–57 s**（`loading=true` 期间心跳照常返回，路径在加载完成后才落定），
  属**目录列举耗时**，与「渲染进程回包停摆」是两回事；可作为独立性能项另议，本轮不动。

## 5. 未做 / 未验证（诚实边界）

1. **残留② 未闭合**：候选③判死 ≠ 成因已知；**② commit 阶段仍未验**（批次 73 的 C-bad 是 commit 以 I/O 错误中止 ⇒ 「没测到」）。
2. **未构造 commit 窗口**：本轮没有让扫描进入 `is_committing=true` 并采样。
3. **未验证「已安装实例与 debug 实例并存」的行为**：bad 跑开始时前置守卫读到 0 个 `fluxfile` 进程，
   但盘上现有一个 `C:\Program Files\Alpha File Manager\fluxfile.exe`（PID 554208，StartTime 2026-12-12 10:15:29）——
   即**用户已自行重开已安装版**。两次采样期间未出现端口/单实例冲突（debug 实例正常拿到 CDP 端口），
   但**没有专门验证**单实例守卫在隔离数据目录下的语义。
4. **未改产品代码、未提交、未推送、未发版、未升版本号、未动 CHANGELOG**（沿用前几轮的人工检查点）。
5. **夹具未清理干净**：`fixture-bad`（100,000 个空文件）与 `fixture-good`（200 个）仍在
   `.superpowers/sdd/w19c/` 下（可恢复删除被本机策略拦下，`mavis-trash` 报失败）。**可手工删除**；
   探针在条目数不符时会自动重建。
6. **未跑门禁**：本轮未改任何入库代码，故未跑 `npm run check`（上一轮 EXIT=0 的日志仍是
   `.superpowers/sdd/gate-check-b61.log`）。
7. 台账里的 **P0 / P1 待拍板项**（winget `v3.14.1`、5.0.1 发版授权、`WINGET_TOKEN`、`stable` 工具链是否允许 `rustup` 修复、
   云盘配额与云盘目录递归检索口径、W-17 / W-24 / W-25）**本轮一律未动**。

## 6. 下一轮待办（承接）

1. **验残留② 最后一个候选 ② commit 阶段**（唯一剩余）：需要让一次扫描**真正进入并完成 commit**，
   采样窗口落在 `is_committing=true`；批次 73 记录的 commit I/O 错误
   （`Failed to open file for read: …\.index.staging.<ts>.<rand>\<hash>.fieldnorm (FileDoesNotExist)`，
   伴随 `last_scan_outcome=failed` / `index_is_valid=false`）**本身值得先定性**：是装置/夹具导致，还是真实缺陷。
2. **（可选，性能项）** 10 万条目目录加载约 52–57 s 的目录列举耗时：是否需要分页 / 增量渲染，属产品调优，需用户拍板。
3. **P0 待用户拍板**：`v3.14.1` winget 清单处置；5.0.1 发版授权；winget 发布前置（`WINGET_TOKEN` + `kizemo/winget-pkgs` fork）。
4. **P1 待用户拍板**：本机 `stable` 工具链是否允许 `rustup` 修复（**同时卡着 release 安装包产出**）；
   云盘索引配额最终口径；云盘目录递归检索口径（W-18）。
5. **P2**：W-17 外语包代笔授权；W-24 / W-25 裁决。

## 7. 证据路径（全部在本仓内）

| 证据 | 路径 |
|---|---|
| 探针脚本 | `.superpowers/sdd/w19c/probe.mjs` |
| 台账写入脚本 | `.superpowers/sdd/w19c/update-ledger.mjs` |
| good 结果 / 日志 | `.superpowers/sdd/w19c/good.json` / `good.log` |
| bad 结果 / 日志 | `.superpowers/sdd/w19c/bad.json` / `bad.log` |
| 夹具（未清理） | `.superpowers/sdd/w19c/fixture-good`（200）、`fixture-bad`（100,000） |
| 隔离数据目录 | `.superpowers/sdd/w19c/data-good`、`data-bad` |
| 上一轮交接 | `docs/handoff-2026-12-11-b61-e2e-build-pipeline.md` |
| 待办台账 | `docs/open-items-2026-11-24.md` |
