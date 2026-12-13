# 交接：FluxFile CI 发版通道修复 + winget 上游入库（批次 69）

> 日期：2026-12-13（本地）｜上一棒：`docs/handoff-2026-12-13-fluxfile-5.0.2-release.md`
> 本轮性质：**修 CI → 打通 winget 上游 → 开进程终止审计 → 4 项拍板落账 → 收口**。
> **本轮没碰产品代码、没发版、没升版本号。**
> 用户指令：「待拍板事宜，按你推荐的方案执行」（2026-12-13）。

---

## 一、本轮目标（背景自足，不依赖前文）

5.0.2 已经发布，但**「发版」这条路目前完全是手工的**，而且普通用户装不到 FluxFile：

- 仓库的 GitHub Actions 工作流坏了 —— 每次推送都显示失败，而且失败发生在**「连一个任务都没建起来」**的阶段，所以界面上连失败原因都查不到；
- `winget install kizemo.FluxFile`（让用户一条命令装上软件的正规路子）**还没通**；
- 2026-12-12 那次「应用被外部强杀」的事故查不到施杀进程 —— 因为 **Windows 的进程终止审计（4689）当时是关的**；
- 台账里还压着 4 项要用户拍板的事。

本轮四件事：

1. **修好 GitHub Actions 的发版工作流**，并用 GitHub 自己的接口证明它现在能被解析、能建出 job；
2. **把 winget 上游清单 PR 提交上去**（走手工 API 路径，不依赖 CI token）；
3. **开启 Windows 4689 进程终止审计**（为「应用被强杀」留证据）；
4. **台账 4 项待拍板按推荐方案执行并落账**。

---

## 二、CI 为什么坏（根因坐实 + 已修 + 已验证）

### 2.1 症状

`release.yml` 在 5.0.0 / 5.0.1 / 5.0.2 每次推送后都显示 failed；查 job 列表返回**空**（连 job 和失败步骤都查不到）⇒ 失败发生在 **workflow 级别**，早于任何 job 被创建。

### 2.2 根因

GitHub 对工作流文件的校验原文：

```
Invalid Argument - failed to parse workflow:
(Line: 390, Col: 5): Unexpected value 'shell',
(Line: 391, Col: 5): Unexpected value 'run'
```

`publish` job 把 `shell:` / `run:` 写在 **job 层**、**漏了 `steps:` 列表** ⇒ 整个文件结构非法，GitHub 直接拒绝加载。引入回归的提交 = **`0cab4fe2`**（2026-12-10）。工作流名在 GitHub 上显示成文件路径，就是这个症状的外部表现。

### 2.3 修法

`.github/workflows/release.yml`（**本轮唯一改动的代码文件**）：把 `publish` job 改回 `steps:` + 单 step `Publish the draft release`，`env:` 下沉到 step 内，并留了 FORK-MODIFICATION 注释说明回归原因。

- 提交：**`f60358a5`**（`f60358a50bea42e27d67cc81a3c9f6eea82dcc94`），标题 `fix(ci): restore the release workflow job structure so GitHub can parse it`，**1 file changed / 24 insertions / 18 deletions**
- 推送：`main` `8a2bf9c9..f60358a5`
- 本地复验：`node` + `js-yaml` 解析 ⇒ `YAML_OK`、`jobs = prepare, sidecar, build, publish`、`publish.steps = 1`、job 层无 `shell`/`run`

### 2.4 验证（判别性，不是「看起来对」）

用 GitHub 自己的 dispatch 接口触发该工作流（GitHub 在 dispatch 时才解析工作流文件；解析失败会返回 **422** 并附原文）：

| 口径 | 修复前 | 修复后 |
|---|---|---|
| dispatch HTTP | 422（解析失败，带行号原文） | **204**（接受） |
| 建出的 job 数 | **0** | **4**（Prepare release / Build the Focus Sync sidecar / Build (matrix) / Publish the release） |
| 失败位置 | workflow 级（无 step） | job 级，步骤名可查 |

探针 run = **`49083077176`**（event=`workflow_dispatch`，2026-12-13T07:41:08Z）。它最终是 `failure`，**唯一失败点是 `actions/checkout@v5` 报「A branch or tag with the name 'v0.0.0-ci-parse-check' could not be found」** —— 因为探针故意用了一个**不存在的假 tag**（工作流的 checkout 步骤 `ref:` 取的是输入的 tag）。**这是探针的必然产物，不是工作流缺陷**；日志逐字：`##[error]A branch or tag with the name 'v0.0.0-ci-parse-check' could not be found`。

**副作用已清理并复核**：探针跑完后**没有留下任何假 release、没有假 tag**（`NO_FAKE_RELEASE` / `NO_FAKE_TAG http=404`）；**已发布的 v5.0.2 release 未被触碰**（id `480134620`、`draft=False`、`body` 仍 **3097 chars**、`assets=1`）。

### 2.5 诚实边界

**没有跑通一条完整的 tag 流水线**。跑通它会**真实创建并发布一个 release**（含三平台构建、上传资产），属于对外发布动作，本轮刻意不做 —— 留到下一次真发版时顺带验证。

---

## 三、winget 上游入库（PR 已开，待微软审核）

### 3.1 路径与结果

走**手工 API 路径**（不依赖 CI token，与上一棒 handoff §六·2「修好 token 后自动提 PR（**或手工提 PR**）」一致）：

1. fork `kizemo/winget-pkgs`（base = `master`，base commit `2b6b9f46094853f111bce9409047a2f3857060f5`）；
2. 4 份清单以 blob → tree（`5a6a48bdfb7ebbd93b3031f29b61c024205e9480`）→ commit（`98372d3d8600024bc1773236846e98dbac6ef888`）→ 分支 **`fluxfile-5.0.2`** 推入 fork；
3. **上游 PR 已开**：https://github.com/microsoft/winget-pkgs/pull/505142

| 项 | 值 |
|---|---|
| PR 状态 | `open`、`draft=False`、`mergeable=True`、`mergeable_state=blocked`（等审核）、`commits=1`、`changed_files=4` |
| head / base | `kizemo:fluxfile-5.0.2` → `master` |
| CLA | `license/cla` 检查 = **success**（机器人提示语已在评论里，但检查已过） |
| 标题 | `Add new package: kizemo.FluxFile 5.0.2` |

### 3.2 清单与实情核对（逐项过）

| 清单字段 | 实情 | 结论 |
|---|---|---|
| `productName` = `FluxFile` | 品牌已更名 FluxFile | ✅ |
| `installMode` = `perMachine` | NSIS 装到 `%ProgramFiles%\FluxFile` | ✅ 与清单 `DefaultInstallLocation` 一致 |
| `ProductCode` = `FluxFile` | NSIS 卸载注册表键 = `${PRODUCTNAME}` = `FluxFile` | ✅ 与卸载键一致 |
| `InstallerSha256` = `83001B68797148446AB68A6C2E39FE085B8A5E297D238D20BB96802414D1E4CC` | 与 5.0.2 发布资产逐字一致（47,558,297 B） | ✅ |

本地 winget 清单自检 `npm run check:winget` → **EXIT=0**（9 项全绿）。

### 3.3 诚实边界

- **`winget install kizemo.FluxFile` 现在仍然不能用** —— 上游 PR 要等微软 reviewer 批准。这一条**不要对外承诺**。
- **CI 的 winget 自动通道仍然缺 secret**：仓库 secret 数 = **0**；`winget.yml` 的第一个 step `Check the winget token` 要 `secrets.WINGET_TOKEN`（带 `public_repo` scope 的 PAT）。本机没有 NaCl 库（`tweetnacl` / `libsodium` / `sodium` 均为 False）⇒ **无法用 API 加密 secret**，必须由用户在 GitHub 网页里加。
  - 用户一次性操作：`Settings → Secrets and variables → Actions → New repository secret`，名字 `WINGET_TOKEN`，值 = 带 `public_repo` scope 的 PAT。
  - **副作用提醒**：配好 secret 后，`release` 事件会自动触发 winget 提交，而上游 PR **已经存在** ⇒ 重复提交可能被拒；自动通道实际在**下一个版本**发版时才真正用得上。

---

## 四、4 项待拍板（用户授权「按推荐方案执行」→ 逐条落账）

| # | 事项 | 裁决 | 本轮是否动手 |
|---|---|---|---|
| 1 | **云盘索引配额最终口径** | **沿用 A「每连接 20k + 合计随连接数伸缩」**（真机已验证：百度 20000 + 夸克 1870 = 21870 条） | 否（不改实现） |
| 2 | **云盘目录递归检索口径** | **走云盘索引**（快、零 API 配额）；UI 需标注「仅覆盖已建索引范围」 | **只落账、不实现**（下一批做） |
| 3 | **本机 `stable` 工具链损坏** | **本轮不跑 `rustup`** —— 打包走 `.superpowers/sdd/build-fb4.cmd` 锁 1.90 工具链，不受影响；`rustup` 修复属「大量耗时」项 | 否 |
| 4 | **Windows 4689 进程终止审计** | **开启** | **是**（策略已开，见 §五） |

台账对应落点：`docs/open-items-2026-11-24.md` §0 / §1 / §2 / §6 / §7 / 变更记录。

---

## 五、4689 审计（策略已开，事件待重启）

会话是管理员（`IS_ADMIN=True`），`auditpol /set` 执行成功：

| 子类别 | GUID | 变化 |
|---|---|---|
| Process Termination | `{0CCE923C-69AE-11D9-BED3-505054503030}` | No Auditing → **Success** |
| Process Creation | `{0CCE923B-69AE-11D9-BED3-505054503030}` | No Auditing → **Success** |

判据取自 `auditpol /backup` 导出的策略文件（逐字两行 = `Success`），不用 `auditpol /list`（中文 Windows 上输出编码错乱）。Security 日志通道 `enabled: true`。

**但正向对照仍是 4689_COUNT=0**：跑完「起进程 → 杀进程」后，Security 日志里最近 200 条**连 4688 都没有新记录**（最新 4688 仍是 12:00:20 的开机事件）⇒ 判断**内核侧的进程审计标志需要重启后才生效**。

**本轮没有擅自重启用户机器**（这属于打断在用系统的动作，需用户自己决定）。重启后跑一次「起进程 → 杀进程」就能确认事件落地；之后若应用再被外部强杀，日志里能直接读出施杀进程与主体。

---

## 六、已验证（数字全部盘上/接口回读）

| 项 | 值 |
|---|---|
| CI 修复提交 | `f60358a5`（+24 / -18，1 file），已推送 `main` |
| 工作流解析 | dispatch **204**；探针 run `49083077176` 建出 **4 个 job**（修复前 0 个） |
| 探针副作用 | 无假 release / 无假 tag；v5.0.2 release `body=3097 chars`、`assets=1`、未被动 |
| 门禁 | `npm run check` → **EXIT=0**；vitest **384 文件 / 4150 用例** + **3 文件 / 32 用例**；`[sandbox-gate] OK`、`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`、`ICON_AUDIT total=134 new=0`、`SLIDER_NAMES_OK sliders=10`；日志 `.superpowers/sdd/w19c/check-ci-fix.log` |
| winget 上游 | PR https://github.com/microsoft/winget-pkgs/pull/505142 open / files=4 / CLA success |
| winget 本地自检 | `npm run check:winget` → **EXIT=0** |
| 审计策略 | Process Creation / Process Termination = Success（`auditpol /backup` 逐字确认） |

---

## 七、未做 / 未验证（诚实边界）

1. **`winget install kizemo.FluxFile` 仍不可用**（等微软审核上游 PR）。
2. **CI 的 winget 自动通道仍缺 `WINGET_TOKEN` secret**（需用户建 PAT 并在网页添加）。
3. **4689 事件未落地**（策略生效需重启机器）。
4. **未跑通完整 tag 发版流水线**（会真实创建并发布 release，刻意不做）。
5. **本轮未跑真机、未打包、未改任何产品代码、未升版本号**（改动只有 `.github/workflows/release.yml` + 两份文档）。
6. **事故真实机制仍未坐实**（2026-12-12 那 15 条 `browser_alive=false` 当时日志里没有进程树信息，无法回溯；本轮只是把「下次再发生时有证据」这件事准备好）。

---

## 八、下一阶段（建议顺序）

1. **等上游审核**：跟踪 https://github.com/microsoft/winget-pkgs/pull/505142 ；微软批准后即可 `winget install kizemo.FluxFile`。在此之前对外不要承诺「winget 可装」。
2. **用户配一次 `WINGET_TOKEN` secret**（让自动通道在下一个版本发版时可用）。
3. **重启机器后验证 4689**（一次即可）。
4. **实现云盘目录递归检索**（口径已拍板：走云盘索引 + UI 标注「仅覆盖已建索引范围」）。
5. **CI 完整 tag 流水线**放到下一次真发版时顺带验证，不要单独造演练 release。
6. **本机 `rustup` 修复**仍等用户授权（打包链路不依赖它）。

---

## 九、产物路径（指针，全路径可解析）

| 是什么 | 路径 |
|---|---|
| 本轮交接 | `F:\soft\00selfmade\FluxFile\docs\handoff-2026-12-13-fluxfile-ci-winget-fix.md` |
| 台账 | `F:\soft\00selfmade\FluxFile\docs\open-items-2026-11-24.md` |
| 修复的工作流 | `F:\soft\00selfmade\FluxFile\.github\workflows\release.yml` |
| 门禁日志 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\w19c\check-ci-fix.log` |
| CI 探针脚本 | `.superpowers\sdd\w19c\verify-release-workflow.ps1`（dispatch）、`.superpowers\sdd\w19c\cleanup-dispatch-probe.ps1`（取消 + 清理） |
| CI 探针日志 | `.superpowers\sdd\w19c\workflow-dispatch-check.log` |
| winget 提交脚本 | `.superpowers\sdd\winget-submit.ps1`（`-Stage fork` / `-Stage pr`） |
| winget 本地清单 | `F:\soft\00selfmade\FluxFile\docs\winget\manifests\k\kizemo\FluxFile\5.0.2\`（4 份） |
| 审计策略导出 | `.superpowers\sdd\w19c\auditpol-after.txt` |
| 台账更新脚本 | `.superpowers\sdd\w19c\update-ledger-b69.mjs`（每个锚点都断言「恰好命中一次」） |
| 上一棒 | `F:\soft\00selfmade\FluxFile\docs\handoff-2026-12-13-fluxfile-5.0.2-release.md` |

---

## 十、本轮踩到的坑

1. **工作流「0 job 全 failed」= 文件结构非法**，不是 action 挂了、不是 runner 问题、不是 token 问题。查法：GitHub 只在 **dispatch 时**才吐校验原文（422 + 行号）。
2. **dispatch 探针要用假 tag ⇒ checkout 必然失败**（`ref:` 取的是输入 tag）。这是探针的必然产物，不是工作流缺陷；用真 tag 会**真发布 release**（别为了验证去用真 tag）。假 tag 跑完记得查残留（release + tag），并核对已发布的 release 没被改。
3. **`git credential fill` 必须用 Process 重定向 stdin**：PowerShell 管道喂 stdin 会 exit 128（拿不到 token）。`gh` CLI 不可用（系统代理 `127.0.0.1:49183` 是死的）；一律 `Invoke-RestMethod -NoProxy` + `pwsh`（`powershell.exe` 5.1 没有 `-NoProxy`）。
4. **PS7 的 `ConvertFrom-Json` 会把 ISO 时间串转成 `[DateTime]` 对象** ⇒ `created_at -gt '字符串'` 这种比较会**永远为假**（我第一版探针因此没找到 run、报了 `RUN_NOT_FOUND`）。要比较就显式 `[DateTimeOffset]::Parse(...)`。
5. **Actions 的 run 里 `head_branch` 对 tag 推送显示的是 tag 所在分支**（看着像 `ev=push br=main`），排查时别被它误导成「推 main 触发的」。
6. **`auditpol /list` 在中文 Windows 上输出编码错乱**；`/get /subcategory:"Process Termination"` 报 `0x57`；`/effective` 的开关顺序也容易报错 ⇒ **用 `auditpol /backup` 导出策略文件读**。
7. **不能用 `Set-Location` 后再写文件**（宿主安全策略会拦），写文件一律用绝对路径。
8. **`auditpol` 要管理员会话**才生效；本机会话是管理员。
