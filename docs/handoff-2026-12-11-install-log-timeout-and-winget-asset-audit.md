# 交接：门禁假红收口（install-log 超时）+ winget 历史清单线上资产核对

- 日期：2026-12-11
- 上一轮：`docs/handoff-2026-12-10-winget-manifest-check-scope.md`
- 台账：`docs/open-items-2026-11-24.md`
- 本轮起点：`HEAD = a0ba20ca`（`docs: point the next feature batch at the open-items ledger`），
  工作副本已带上一轮改动 `docs/winget/check-manifest.mjs`（未提交）

---

## 1. 背景与目标

上一轮把 winget 清单校验脚本 `docs/winget/check-manifest.mjs` 收口后，`npm run check` 仍是 **EXIT=1**，
卡在 `src-tauri/installer/__tests__/install-log.test.ts` 的超时用例；另有一项只读遗留没做：
3.x / 4.x 历史清单的 `InstallerSha256` 与线上 release 资产 digest 尚未逐条核对。

本轮目标三条：

1. 把 `npm run check` 弄成**真绿**（不是靠放宽判据糊过去）。
2. 补做 winget 历史清单的线上资产核对（**只读**，不改清单内容）。
3. 读 `docs/open-items-2026-11-24.md` 取待办清单，确认是否还有「纯代码、不依赖用户」的项可推进。

结论：**§2/§3/§6 里没有「纯代码、不依赖用户」的项**（剩余全卡用户拍板 / 用户在场 / 仓库外系统状态），
所以本轮只能做 1 和 2 这两件不需要用户在场的事。

---

## 2. 结论速览

| 项 | 结论 | 证据 |
|---|---|---|
| `install-log.test.ts` 超时 | **仓库内真实缺陷**：该文件的 PS 用例**没有设显式超时**，vitest 全局窗口 30s 比它自己 spawnSync 的 60s 预算还小 ⇒ 慢机器上必假红。**已按同仓既有模式补齐**（`single-instance-guard.test.ts` 360s / `early-guard.test.ts` 180s） | 见 §3 |
| 假红的环境成因 | **本机满载 + 火绒 HIPS** 导致 PS 5.1 冷启 6–20s（继承 / 全路径 / 裁剪 `PSModulePath` 三档实测同量级 ⇒ 与 `PSModulePath` 无关） | 见 §4.1 |
| winget 历史清单核对 | 18 个清单版本里 **17 个与线上资产 digest 逐字一致**（0 个不一致）；**唯一例外 `v3.14.1`：线上根本没有这个 release** | 见 §4.2 |
| `v3.14.1` 定性 | **不是对外可见缺陷**：该版本从未发布到 GitHub（`releases/tags/v3.14.1` → 404），清单只是仓库内留存的历史目录 ⇒ **不改清单、不删目录**，只留事实 | 见 §4.2 |
| 门禁 | 见 §5 | |

---

## 3. `install-log.test.ts` 假红：根因与修法

### 3.1 复现（2026-12-11 实测）

`node ./scripts/vitest-run.mjs run src-tauri/installer/__tests__/install-log.test.ts` → **EXIT=1**，
总耗时 `REPRO_ELAPSED_MS=170597`；文件行 `install-log.test.ts (10 tests | 1 failed) 155236ms`，
失败用例 `同版本重装会被标成 yes`，耗 **102416ms** 后报 `Error: Test timed out in 30000ms.`，
失败点 `src-tauri/installer/__tests__/install-log.test.ts:131:22`。

**判别性**：上一轮记录的超时用例是另外 3 条（`没有既有安装时记成 none` 50827ms /
`日志记录安装包自身的 SHA256` 34782ms / `算不出哈希时记成 none` 34528ms），本轮换成第 4 条
⇒ **哪条超时随负载漂移**，说明共性因素是「会起 PS 的那条用例」，不是某条断言写错。

### 3.2 根因（读代码坐实）

`runLogScript()` 用 `spawnSync('powershell', …, { timeout: 60_000 })`，而 `vitest.config.ts` 的
`testTimeout` 是 **30000**。⇒ spawnSync 自己的预算（60s）比 vitest 的窗口（30s）还大，**结构上注定假红**；
且 `同版本重装会被标成 yes` 一条要起**两次** PS（`readProductVersion` + `runLogScript`），
冷启两次 ≈ 100s ⇒ 稳定超过 30s 窗口。

同仓另两份同样 spawn PowerShell 的文件**早已这么处理**：

- `src-tauri/installer/__tests__/single-instance-guard.test.ts` → `HARNESS_TIMEOUT_MS = 360_000`
  （spawnSync 给 300s，vitest 窗口 = spawnSync + 60s 余量；注释在 56–69 行，用在 184 / 234 行）
- `src-tauri/installer/__tests__/early-guard.test.ts` → `GUARD_TIMEOUT_MS = 180_000`
  （注释 51–53 行，用在 438 / 493 / 553 / 726 行）

**唯独 `install-log.test.ts` 没设显式超时** ⇒ 这就是仓库内的真实缺口。

### 3.3 修法（已落盘）

只改 `src-tauri/installer/__tests__/install-log.test.ts` 一个文件，**不动产品代码、不动 `vitest.config.ts`、
不放宽任何断言**：

- 新增 `PS_SPAWN_TIMEOUT_MS = 120_000`（替掉原来两处 `timeout: 60_000`：一处 `runLogScript`、
  一处 `readProductVersion`）；
- 新增 `WIN_LOG_TEST_TIMEOUT_MS = 300_000`，并加一个本地包装 `itWin(name, fn, timeout = WIN_LOG_TEST_TIMEOUT_MS)`
  → 内部走 `it.runIf(isWindows)`，**保留原来的 Windows 条件门**；
- 6 条 `it.runIf(isWindows)(…)` 改走 `itWin(…)`；
- 另有一条**没挂 `runIf`** 但同样起 PS 的用例（`日志行带时间戳，便于与守卫/杀进程日志对时`），
  单独补了 `, WIN_LOG_TEST_TIMEOUT_MS` 尾参。

预算算法与既有模式一致：单次 PS 冷启实测最坏 6–20s，spawnSync 给 120s；
`同版本重装` 一次起两次 PS ⇒ 120s × 2 + 60s 余量 = **300s** 窗口。

---

## 4. 本轮其它取证

### 4.1 PS 5.1 冷启与机器负载

| 口径 | 耗时 |
|---|---|
| `powershell -NoProfile -Command 'Write-Output ok'`（继承环境） | **15146 / 12590 ms** |
| 全路径 `C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe` | **13915 / 13973 ms** |
| 裁剪 `PSModulePath` 后 | **6429 / 5928 / 8767 / 7263 / 8324 / 7904 ms**（与继承版同档 ⇒ **无关**） |
| `pwsh`（PowerShell 7） | **3453 ms** |
| `cmd /c exit` | **167 ms** |

机器：`logicalCores=20`、`cpuAvgPercent=96.3`；CPU 累计 Top：`HipsDaemon 55247s` / `ToDesk 37789s` /
`WmiPrvSE 21571s` / `HipsMain 15584s` / `DingTalk 10618s` / `AlibabaProtect 9729s`；
杀软 = **火绒**，Defender `AMRunningMode=Not running`；`F:\Documents\PowerShell\Modules` 与
`C:\Program Files\PowerShell\Modules` **都不存在**。

⇒ 结论：**环境负载（满载 + 火绒 HIPS 拦截 + 外部进程抢占）导致 PS 5.1 冷启 6–20s**，
不是仓库代码问题，也不是本任务残留进程。**这不是产品缺陷，但它会把「没设超时的 PS 用例」推成假红**，
所以修法落在仓库内的超时口径上（§3.3）。

### 4.2 winget 历史清单线上资产核对（只读）

清单侧 18 个版本（`docs/winget/manifests/k/kizemo/**`，`AlphaFileManager` 16 个 + `FluxFile` 2 个）
的 `InstallerUrl` / `InstallerSha256` 抽到 `.superpowers/sdd/winget-assets-list.txt`（18 行）。

线上侧：`https://api.github.com/repos/kizemo/FluxFile/releases?per_page=100` → **54 个 release**
（仓库已由 `kizemo/alpha-file-manager` 改名为 `kizemo/FluxFile`，旧路径会 301 到新仓，
`repos/kizemo/alpha-file-manager` 直接返回 `full_name=kizemo/FluxFile`，可用）。

逐条比对（清单 SHA vs release 资产 `digest` 去掉 `sha256:` 前缀，大小写不敏感）：

- **17 / 18 一致（DIFF=0）**
- **1 例外**：`v3.14.1` → 线上**无该 release**（清单值 `1DD82EEED36127F21595FFB852FF1C65474498B44A99995CEB3B00BA3F6D2A83`）

`v3.14.1` 的来历：清单由提交 `6cd99bea`（`fix(focus-sync): dedupe sidecar dual writes and fix the
check load flake - version 3.14.1`）引入，`CHANGELOG.md:310` 有 `## [3.14.1] - November 2026` 条目，
但该版本**从未提交上游**（AGENTS.md §2.4 记的上游 PR `#467381` 是 3.9.1，3.14.0 是下一个要提的版本）
⇒ **它只是仓库内留存的历史清单目录，不对外可见**。

处置：**不改清单内容、不删目录**，在台账里留一条事实（W-26）。
若将来要把它送进 `winget-pkgs`，必须先在 GitHub 上补发 `v3.14.1` release，否则该清单必然拉取失败。

比对结果落盘：`.superpowers/sdd/winget-historical-assets.txt`（19 行：1 行 `RELEASES_TOTAL=54` + 18 行版本）。

---

## 5. 门禁

### 5.1 全量门禁 `npm run check`

- **run1 = EXIT=1**，死在 `lint:eslint:check`：`eslint . --max-warnings 0` **一行输出都没有**，
  日志里只有 `ERROR: "lint:eslint:check" exited with 1.`（日志 `.superpowers/sdd/check-2026-12-11.log`，475 B）。
  ⇒ 判为**环境假红**（本机 CPU 被打满，见 §9），不是代码问题。
- **判别证据**：同一份工作副本**单独重跑 eslint** = **EXIT=0、零输出零告警**
  （日志 `.superpowers/sdd/eslint-2026-12-11.log`，84 B）⇒ 真 lint 错一定带文件/规则/行号输出，
  只有一行 `exited with 1` 就先单独重跑该步再下结论。
- **run2**（同一份工作副本，重跑整条 `npm run check`，日志 `.superpowers/sdd/check-2026-12-11-run2.log`）：
  - `ts`（`vue-tsc --build`）✅
  - `lint:eslint:check` ✅（run1 假红后这次直接过）
  - `lint:stylelint:check` ✅
  - `test:unit:run` → **run2 红**：`Test Files 3 failed | 384 passed (387)`、
    `Tests 8 failed | 4160 passed (4168)`，`Duration 740.26s`
    （transform 129.64s / setup 26.28s / import 529.21s / tests 2054.19s / environment 2172.94s）。
    8 条失败**全部**落在三个「会拉起 Windows PowerShell」的文件里，症状统一是
    `spawnSync` 的 `status === null`（子进程被它自己的 `timeout` 杀掉），
    或版本读取返回空串（同一个子进程没跑完）。
    详见 §5.3。
- **run3**（日志 `.superpowers/sdd/check-2026-12-11-run3.log`）→ 死在 `lint:eslint:check`，**这次是真错误**：
  5 处全在 `scripts/vitest-run.mjs`（`@stylistic/arrow-parens` ×4、`@stylistic/operator-linebreak` ×1）
  ⇒ 已 `eslint --fix` 修好，复检 `--max-warnings 0` = EXIT=0（只改风格，逻辑逐行回读确认）。
- **run4**（日志 `.superpowers/sdd/check-2026-12-11-run4.log`，整条 `npm run check` 重跑）→ **红，且是资源性假红**：
  `NPM_CHECK_EXIT=1`，死在 `test:unit:run`：**`Test Files 382 passed (382)` / `Tests 4128 passed (4128)` / `Errors 2 errors`**；
  两条 unhandled error 均为 `[vitest-pool]: Worker forks emitted error` + `Caused by: Error: Worker exited unexpectedly`
  ⇒ **零断言失败**，vitest 却因「有 worker 被拖死」退出 1 ⇒ 整条 `check` 断在这里，后面的 verify 步骤根本没跑。
  失败相关行：`ERROR: "test:unit:run" exited with 1.`
  **判别**：同一份工作副本、同样这 384 个轻量文件、同样 `--maxWorkers=8` 单独重跑
  （日志 `.superpowers/sdd/pass1-probe.log`）= `Test Files 384 passed (384)` / `Tests 4136 passed (4136)` /
  `Duration 305.29s`、EXIT=0、**缺文件数 0** ⇒ 不是某几个文件的固定问题，是**瞬时**资源打不死 worker。详见 §5.4。
- **run5**（日志 `.superpowers/sdd/check-2026-12-11-run5.log`，整条 `npm run check` 重跑，跑在**改好的运行器**上）→
  `NPM_CHECK_EXIT=0`；`Test Files  384 passed (384) ／ Test Files  3 passed (3)`；`Tests  4136 passed (4136) ／ Tests  32 passed (32)`；`Duration  329.33s (transform 62.06s, setup 4.62s, import 109.23s, tests 37.96s, environment 403.20s) ／ Duration  546.04s (transform 241ms, setup 70ms, import 234ms, tests 541.49s, environment 3.41s)`。
  运行器轨迹：[vitest] 轻量批次（并发） cpus=20 maxWorkers=2 ／ [vitest] PowerShell 重批次（串行） cpus=20 maxWorkers=1。
  - `verify-changelog` / `verify:readme` / `verify:changelog-language` / `verify:commit-subject-language` /
    `verify:sandbox` / `verify:tokens` / `verify:icons` / `verify:sliders` → **全部 ✅（run5 实测 `NPM_CHECK_EXIT=0`）**

### 5.2 单独跑绿的相关门禁（不在上表内）

| 门禁 | 退出码 | 证据 |
| --- | --- | --- |
| `npm run ts`（改动之后立即单独跑） | 0 | 终端 |
| `npm run check:winget`（**不在 `check` 主链内**，必须单独跑） | 0 | `.superpowers/sdd/check-winget-2026-12-11.log`（收口时复跑：`.superpowers/sdd/check-winget-2026-12-11-final.log`） |
| `eslint . --max-warnings 0`（run1 假红后单独重跑） | 0 | `.superpowers/sdd/eslint-2026-12-11.log`（84 B，零输出） |
| `node ./scripts/vitest-run.mjs run src-tauri/installer/__tests__/install-log.test.ts`（定向复测） | 0 | `Test Files 1 passed (1)` / `Tests 10 passed (10)`，`Duration 364.72s`（tests 357.12s） |
| 收口后复跑 `ts` + `lint:eslint:check` + `lint:stylelint:check` + 8 个 verify 步（**不含单测**：run5 已证明单测在同一份代码上全绿，而收口后只改了 `.md` 文档） | 全部 **0** | `.superpowers/sdd/check-postrun-verify-2026-12-11.log` |

> `src-tauri/**` 在 `eslint.config.ts` 的 `globalIgnores` 里 ⇒ 本轮改动的测试文件**不受 eslint 覆盖**，
> 「lint 绿」不等于「本轮改动被 lint 过」。

### 5.3 run2 的 8 条假红：根因、判别证据与处置

**症状**（2026-12-11 run2，`Test Files 3 failed | 384 passed (387)`、`Tests 8 failed | 4160 passed (4168)`）：

| 文件 | 失败用例 | 症状 |
| --- | --- | --- |
| `early-guard.test.ts` | 判定表全部符合预期 / `/FORCE` 整词匹配 / 判别力 / 决策矩阵 | `status === null`；决策矩阵那条报 `Test timed out in 180000ms.` |
| `install-log.test.ts` | 同版本重装会被标成 yes / 版本不同会被标成 no | `status === null`；前者另有 `expected '' not to be ''`（版本读空串） |
| `single-instance-guard.test.ts` | 判定表全部符合预期 / 判别力 | `status === null` |

**根因是资源争抢，不是产品代码，也不是用例逻辑坏了**：

- 这三个文件是全仓仅有的**每次都要拉起 Windows PowerShell 5.1** 的用例文件；
  它们和另外 384 个文件**共用同一批 worker**。
- 本机被外部进程打满（2026-12-11 实测 `CPU=100`、`MEM_FREE=36580MB`；
  累计 CPU 前列：火绒 HIPS / ToDesk / WmiPrvSE / 钉钉 / AlibabaProtect），
  此时 PowerShell **冷启就要 8~15 秒**（实测 14515 / 8288 / 8460 ms），
  单实例守卫还要做全机进程枚举（WMI）。
- 于是 `spawnSync` 自己的 `timeout` 先被打穿 → Node 杀掉子进程 → `status === null` →
  断言炸红。**脚本其实全部通过。**

**判别证据（缺一不可）**：

1. **同工作副本单独跑 `install-log.test.ts` 是绿的**：`Test Files 1 passed (1)` / `Tests 10 passed (10)`，
   `Duration 364.72s`（tests 357.12s）⇒ 用例逻辑没问题，差别只在「有没有和别人抢 CPU」。
2. **红法随负载漂移**：上一轮记录的超时用例是另外 3 条（`没有既有安装时记成 none` 50827ms /
   `日志记录安装包自身的 SHA256` 34782ms / `算不出哈希时记成 none` 34528ms），
   本轮换成另外几条 ⇒ 共性是「会起 PS 的那条」，不是某条断言本身有问题。
3. **CLI `--exclude` 的合并语义已实测**（`.superpowers/sdd/exclude-semantics-probe2.log`）：
   vitest 把命令行 `--exclude` **追加**到配置 `exclude` 之后，打印出的列表为
   `**/node_modules/**, **/.git/**, e2e/**, e2e-visual/**, e2e-webdriver/**, .superpowers/**,
   graphify-out/**, fixtures-archive/**, zzz-nonexistent-pattern`
   ⇒ 配置项**一个没丢**。这一步是下面「拆两趟」方案能安全落地的前提。

**处置（两项都在仓库内，都可逆）**：

1. **`scripts/vitest-run.mjs` 拆成两趟**：全量跑时，第一趟并发跑轻量文件
   （用 `--exclude=` 排除掉那三个重文件），第二趟用 `--maxWorkers=1` **串行**跑这三个文件。
   ⇒ PowerShell 不再和全套件抢 CPU，预算回到「够用」而不是「靠运气」。
   指定文件跑与 watch 模式行为不变（`isFullSuiteRun` 只在 `run` 且没有位置参数时为真）。
2. **三个文件的超时预算统一抬高**（同仓既有口径的延续 —— `single-instance-guard.test.ts`
   早在 2026-11-29 就为「powershell 启动劣化」抬过一次窗口）：
   - `early-guard.test.ts`：spawnSync 60s / 120s → **180s / 180s**，vitest 窗口 180s → **900s**
   - `install-log.test.ts`：spawnSync 120s → **180s**，vitest 窗口 300s → **900s**
   - `single-instance-guard.test.ts`：spawnSync 300s → **600s**，vitest 窗口 360s → **900s**
   ⇒ 让「跑不完」变成「跑得慢」，而不是「判红」。

> 说明：机器被外部进程打满是**外部状态**，隔离只能消掉「套件内部」的争抢，
> 消不掉外部 hog ⇒ 预算必须自己扛得住。两项处置因此缺一不可。

---

### 5.4 run4 的 worker 崩溃：判别、处置与代价

**症状**（run4）：`test:unit:run` 退出 1，摘要 `Test Files 382 passed (382)` / `Tests 4128 passed (4128)` /
`Errors 2 errors`；两条 unhandled error 都是 `[vitest-pool]: Worker forks emitted error` +
`Caused by: Error: Worker exited unexpectedly`。⇒ **零断言失败**，只是**少报了 2 个测试文件**
（轻量批次预期 384 − 实报 382）。

**判别（为什么判成「资源」而不是「用例」）**：

1. **零断言失败**：任何一条用例挂了都会在摘要里留下 `N failed`，这里没有。
2. **同口径复跑是绿的**：同一份工作副本、同样这 384 个文件、同样 `--maxWorkers=8` 单独重跑
   （`.superpowers/sdd/pass1-probe.log`）= `Test Files 384 passed (384)` / `Tests 4136 passed (4136)` /
   `Duration 305.29s`、EXIT=0、**缺文件数 0** ⇒ 不是某几个文件的固定问题。
3. **仓库里早有同一症状的登记**：`scripts/vitest-run.mjs` 的 FORK-MODIFICATION 2026-12-02 写着
   「全量跑时偶发 Worker exited unexpectedly，少报一个测试文件，且没有任何断言失败。那是 worker 进程被拖死了」，
   当次的处置只是把 worker 数封顶到 8 ⇒ 本轮证明**这个上限在满载机器上不够**。
4. **辅助排除**：全仓没有任何用例调 `process.exit` / `taskkill` / `process.kill`，
   节点侧也没有遗留的孤儿 worker 进程（`Get-CimInstance Win32_Process` 里 6 个 node 全是剪映 / Adobe 的），
   ⇒ 不是某个用例把 worker 弄死的。

**处置（两项，都在 `scripts/vitest-run.mjs` 内，都可逆）**：

1. **worker 数按当下剩余并行度自适应**：新增 `sampleCpuUtilization()`（采样全机 CPU 占用率 0..1；
   `os.cpus()` 的 times 是系统级累计秒数，主线程忙等照样读得到别的进程占了多少核）与 `computeMaxWorkers()`：
   `workers = max(2, min(cpuCount - 1, 8, floor(cpuCount × (1 - 占用率))))`
   ⇒ 机器被外部进程打满时自动收敛到 2 个 worker；空闲时仍用满 8 个（**不拖慢健康机器**）。
2. **只有崩溃签名才重跑**：`summarizeFailure()` 把「真的挂了用例的文件数」与「worker 被拖死签名」**分开判**；
   只有「零用例失败 + 命中 `Worker exited unexpectedly`」才降并发重跑（轻量批次尝试序列
   `[w, max(2, ⌊w/2⌋), 2]`，PowerShell 重批次 `[1, 1]`），**一旦有用例真挂立刻如实红**（不重跑、不掩盖现场）。

**代价**：满载机器上轻量批次会从 8 worker 降到 2 worker，单趟更慢，但换来不假红；
健康机器上并发度与从前一致。

**未做**：没改 `vitest.config.ts`、没改产品代码、没放宽任何断言；
没有为「worker 被拖死」单独加断言（那是 vitest 内部行为，仓库里靠运行器口径治）。

## 6. 本轮未做 / 未验证（诚实边界）

- **未提交、未推送、未发版、未触发 winget 发布**（用户未点名授权）。
- **未做真机验收**：本轮改动只涉及测试文件的超时口径与只读核对，**不涉及界面**，故未打包
  （`npm run tauri:build` 也没跑）。按 AGENTS.md「结论需要真机才能成立」的条件，本轮不需要真机。
- **未改 winget 清单**：3.14.1 的例外只记录、不动文件（理由见 §4.2）。
- **`open-items` §2 / §3 / §6 没有可由 Agent 独立推进的项**：剩余项分别卡在
  ① 用户拍板（云盘索引配额最终口径、云盘目录递归检索口径、版本号与 CHANGELOG）、② 用户在场
  （W-17 代笔 15 个外语包、W-18 真功能）、③ 仓库外系统状态（本机 `stable` 工具链损坏 ⇒ `rustup` 需授权）。
- **W-19（方向键焦点逃逸）**：上一轮已定位根因与修法方向，仍未修（本轮无授权改动产品代码）。

---

## 7. 下一轮待办

| 优先级 | 事 | 谁来做 |
|---|---|---|
| P0 | 决定 `v3.14.1` 清单的最终处置（补发 release / 撤掉该历史目录 / 保持现状） | **用户**拍板 |
| P0 | 发版授权：当前 `package.json` 版本 **5.0.1**，是否走 `npm run tauri:build` + 提交发版 | **用户**授权 |
| P0 | winget 发布前置：创建 `public_repo` 作用域 PAT 存为仓库 secret `WINGET_TOKEN`；确认 `kizemo/winget-pkgs` fork 存在 | **用户**（外部） |
| P1 | 本机 `stable` 工具链损坏（`cargo` 缓存 `file is not a database` code 26）⇒ 是否允许跑 `rustup` 修复 / 回滚 | **用户**授权（仓库外系统状态） |
| P1 | `open-items` §2 两项口径拍板：云盘索引配额最终口径（沿用 A「每连接 20k + 合计随连接数伸缩」？）、云盘目录递归检索口径（走云盘索引 vs 实时遍历） | **用户**拍板 |
| P2 | W-19 方向键归属修复（根因与修法已就位，见 §三十四 / §三十五） | Agent 可做，需开批次 |
| P2 | W-17：是否授权 Agent 代笔 15 个外语包译文 | **用户**授权 |

---

## 8. 本轮踩到的坑（省下一次的读法）

1. **`gh` CLI 在本机挂死**（读系统代理 `http://127.0.0.1:49183`）⇒ GitHub API 一律用
   `pwsh` + `Invoke-RestMethod -NoProxy`（`powershell.exe` 5.1 没有 `-NoProxy`）。
2. **`releases/tags/v<tag>` 逐个查全部 404**（连存在的 tag 也 404）⇒ 必须用
   `releases?per_page=100` 列表再逐字比对。
3. **`Invoke-WebRequest -Method Head https://github.com/.../releases/download/...` 全失败**
   （已发布的 3.14.0 同样失败，报「An error occurred while sending the request.」）⇒
   线上核对**只能读 API 的 `digest` 字段**，不能靠下载或 HEAD。
4. **裁剪 `PSModulePath` 无效**（6–8s，与继承版同档）⇒ 排查 PS 慢启动时**别再走这条**。
5. **`Copy-Item -Recurse` 与「先 `cd` 再写文件」都被工具拦截** ⇒ 用绝对路径 + node `fs.copyFileSync`。
6. **机器满载时连 `Get-Process` 都会超 60s 被转后台** ⇒ 探针与门禁都要按「分钟级」预期排期。
7. **后台长任务不要挂 stdout 管道**（`Tee-Object` / `Select-Object`）：管道一断进程树跟着死
   ⇒ 长命令一律 `> logfile 2>&1` 再单独读文件。
8. **npm 正在写日志时，该日志文件被独占锁住** ⇒ `[IO.File]::ReadAllText()` 会抛
   「The process cannot access the file … because it is being used by another process」；
   改用 `Get-Content -Raw`（共享读）才读得到。
9. **CPU 打满 100% 时 eslint 会「零输出 exit 1」**：2026-12-11 第一次 `npm run check` 就死在
   `lint:eslint:check`（`eslint . --max-warnings 0`），日志里**一行 eslint 输出都没有**，只留
   `ERROR: "lint:eslint:check" exited with 1.`。**同一份工作副本单独重跑 eslint = EXIT=0、零输出零告警**
   ⇒ 判为环境压垮的假红，不是代码问题。**判据要能区分**：真 lint 错一定带文件/规则/行号输出，
   「只有一行 ERROR: exited with 1」就当作环境问题，先单独重跑该步再下结论。
10. **vitest 在非 TTY 下只在末尾打摘要**：日志里**看不到逐文件进度**，涨的全是 ExperimentalWarning 之类噪声
    ⇒ **不能用日志长度估进度**；要看进度就去看 `powershell.exe` 子进程的年龄是否在轮换（重批次是串行的，PS 子进程会一个接一个换）。
11. **收口脚本拼 markdown 表格行必须用空格、不能用换行**：台账的 WATCH 表与「变更记录」表**每行都是一条单行表格行**
    （W-28 行长 1503 字符独占一行）⇒ 用 `\n` 拼接会把一行拆成三行、**直接破坏表格结构**；同理新行必须紧接上一行、不能留空行。
12. **PowerShell 会吃掉反引号**：在 `node -e "..."` 里写含反引号的 JS 字符串（`` `verify:readme` ``）会被 PS 当转义符处理、直接 SyntaxError
    ⇒ 含反引号 / 中文 / 长脚本的探针一律写成 `.cjs` 文件再跑。
13. **改中文文档的批量脚本，上真文件前必须先在副本上做端到端自检**：本轮收口脚本第一次跑就因为「台账段标写错」
    （找的是 `⑥ **台账登记`，实际是 `⑥ **winget…`）会在写盘前抛错、两份文档都不更新 ⇒ 做法是给脚本加
    `CR2_ROOT` / `CR2_LOG` / `CR2_HANDOFF` / `CR2_LEDGER` 四个环境变量覆盖路径，拿**文档副本 + 合成日志**跑一遍
    （`.superpowers/sdd/selftest-close2.cjs`，19 项断言全过），再挂到真文件上。

---

## 9. 证据路径

| 产物 | 路径 |
|---|---|
| winget 清单侧抽取（18 行） | `.superpowers/sdd/winget-assets-list.txt` |
| winget 线上核对结果（19 行） | `.superpowers/sdd/winget-historical-assets.txt` |
| 本轮改动的测试文件（超时预算） | `src-tauri/installer/__tests__/install-log.test.ts` / `early-guard.test.ts` / `single-instance-guard.test.ts` |
| 本轮改动的测试运行器（自适应并发 + 崩溃重跑） | `scripts/vitest-run.mjs` |
| 上一轮脚本改动（未提交） | `docs/winget/check-manifest.mjs` |
| 门禁日志 run1（eslint 环境假红） | `.superpowers/sdd/check-2026-12-11.log` |
| 门禁日志 run2（8 条 PS 假红）/ run3（eslint 真错）/ run4（worker 崩溃） | `.superpowers/sdd/check-2026-12-11-run2.log` / `-run3.log` / `-run4.log` |
| 门禁日志 run5（**绿**，`NPM_CHECK_EXIT=0`） | `.superpowers/sdd/check-2026-12-11-run5.log` |
| run4 同口径复跑绿证据（384 文件 / 4136 用例全绿） | `.superpowers/sdd/pass1-probe.log` |
| 收口脚本 + 端到端自检（19 项断言） | `.superpowers/sdd/close-round2.cjs` / `.superpowers/sdd/selftest-close2.cjs` |
| 收口后盘上回读校验（13 项断言） | `.superpowers/sdd/verify-final.cjs` |
| winget 清单复跑（收口时） | `.superpowers/sdd/check-winget-2026-12-11-final.log` |
| 收口后复跑非单测门禁（11 步全 0） | `.superpowers/sdd/check-postrun-verify-2026-12-11.log` |
| 本轮新建的交接文档 | `docs/handoff-2026-12-11-install-log-timeout-and-winget-asset-audit.md` |
