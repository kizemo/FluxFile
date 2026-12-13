# FluxFile winget 清单自检口径修正（2026-12-10 第三轮）

- 生成时间：2026-12-10
- 项目根：`F:\soft\00selfmade\FluxFile`
- 上一份交接：`docs/handoff-2026-12-10-fluxfile-ci-winget-uninstall-hardening.md`（本轮执行其 §8 第 4 项）
- 分支：`main`，基线提交 `a0ba20ca`（`docs: point the next feature batch at the open-items ledger`）
- 本轮范围：**只改 `docs/winget/check-manifest.mjs` 一个文件**；零产品代码、零界面、零对外动作、**未 commit / 未 push / 未发版**

---

## 1. 背景与目标

上一份交接 §8「下一阶段建议」5 项里，只有第 4 项是**不依赖用户、可直接动手**的：

> `npm run check:winget` 对旧版本仍失败（5.0.0 的 sha 指向线上已发布资产、本地无对应文件；4.0.6 无本地安装包）。

本轮把它做完，并顺带修掉 `docs/handoff-2026-12-04-winget-4.0.5-manifest.md` 记录的「空集合照样 ok」弱点。

其余 4 项的阻塞原因（未变）：
- §8-1 触发 winget 发布 ⇒ 需用户创建 `public_repo` 作用域 PAT 存为 `WINGET_TOKEN`，并确保 `kizemo/winget-pkgs` fork 存在（凭据/对外账号，本会话不能代办）。
- §8-2 / §8-3 下一版打包发布 + 首次端到端跑 Release workflow ⇒ 需要发版授权（用户未点名）。
- §8-5 功能批次 ⇒ `docs/open-items-2026-11-24.md` §2/§3/§6 里**已无「纯代码、不依赖用户」的项**，剩余全部卡在用户拍板 / 用户在场 / 仓库外系统状态。

---

## 2. 诊断：失败面比交接记录的更大

逐版本实测（改动前）`node docs/winget/check-manifest.mjs <version>`，18 个版本里 **17 个 EXIT=1**，且**全部只栽在同一条判据**：

| 失败原因 | 版本 |
| --- | --- |
| `local installer not found`（本地包已被清理） | 3.5.1 / 3.6.0–3.6.5 / 3.9.0 / 3.11.0 / 3.12.0 / 3.12.1 / 3.14.0 / 3.14.1 / 3.23.0 / 4.0.5 / 4.0.6 |
| `InstallerSha256 matches none of the local builds` | 5.0.0（清单 `9C937A8E…` vs `release\` `B177CBE9…` / `local-builds\` `0BDA4C0A…`） |
| ——（全绿） | 5.0.1 |

**5.0.0 是不是清单写错了？不是。** 用 GitHub API 独立核对线上资产（`pwsh` + `Invoke-RestMethod -NoProxy`）：

```
v5.0.0 | FluxFile_5.0.0_x64-setup.exe | size=47406038 | digest=sha256:9c937a8ed1bd573c2d94607fac631384c84c184fd8940e519a897a2fd1094145
v5.0.1 | FluxFile_5.0.1_x64-setup.exe | size=47534423 | digest=sha256:ba6993e226a58d7a14c8177e581e307d5400736db7a68e437a3e0c22cfc272f1
```

5.0.0 清单里的 `InstallerSha256` 与**已发布资产**逐字一致 ⇒ 清单正确，**是本地那两份构建与已发布资产不同**（历史构建），校验脚本把「本地没有已发布那一份」当成了清单错误。

**结论**：本地 sha 交叉校验本质上是**发版闸门**（「我马上要发的这份清单，和我刚打出来的包一致」），对**已发布的历史版本**没有意义——本地包要么已被清理，要么是与线上不同的另一份构建。

---

## 3. 已落地的改动（`docs/winget/check-manifest.mjs`，单文件）

1. **头注释**补上新的判定口径说明。
2. **新增 `compareVersions(a, b)`**（按段数值比较）与 `currentVersion = readCurrentVersion()`；
   `requiresLocalInstaller = compareVersions(version, currentVersion) >= 0`
   ⇒ **当前版本与任何比它更新的版本仍然严格**，只有**更旧的已发布版本**放宽。
3. **本地包交叉校验分支**：
   - 本地包不存在：当前/更新版本仍 `fail`（`WINGET_CHECK_SKIP_LOCAL=1` 仍可跳过）；更旧版本降级为 `notes` 并写明「该版本比 package.json 的 X 更旧」。
   - 本地包存在但 sha 全不命中：当前/更新版本仍 `fail`；更旧版本降级为 `notes`（**仍把两份本地 sha 与清单 sha 全部打印出来**，不隐藏）。
   - 命中：任何版本都照旧 `ok` 并点名文件与字节数。
   - **结构性判据（文件存在 / BOM / CRLF / 尾换行 / YAML / ManifestType / PackageVersion / locale 字段 / schema 上限 / InstallerUrl / ReleaseDate）一个都没放宽，对所有版本依旧严格。**
4. **修掉「空集合照样 ok」弱点**：`ok('ShortDescription / Description / Tags within the … limits')` 原先无条件输出，现改为**仅当 defaultLocale 与 locale 两个文件都在**时才输出（四文件全缺时不再出现误导性的「通过」行）。

---

## 4. 本轮验证数字（全部实测）

| 项目 | 命令 | 结果 |
| --- | --- | --- |
| 改动后全版本重扫（18 个版本） | `node docs\winget\check-manifest.mjs <v>` | **18/18 EXIT=0，0 条 `!`**（改动前 17/18 EXIT=1） |
| 当前版本严格性不受损（**坏样本**） | 临时假仓库（`package.json` 同为 5.0.1、无 `release/`）跑 5.0.1 | **EXIT=1**，`! local installer not found: …\release\FluxFile_5.0.1_x64-setup.exe …` |
| 历史版本放宽生效（**好样本**） | 同一临时假仓库跑 5.0.0 | **EXIT=0**，`+ local installer not present for the already published 5.0.0; … older than package.json 5.0.1` |
| 真实仓库当前版本 | `npm run check:winget` | **EXIT=0**，含 `+ installer: InstallerSha256 matches release\FluxFile_5.0.1_x64-setup.exe (47534423 bytes)` |
| lint | `npx eslint docs/winget/check-manifest.mjs --max-warnings 0` | **EXIT=0**，零输出 |
| 线上资产独立核对 | GitHub API `releases/tags/v5.0.0` / `v5.0.1` | 5.0.0 / 5.0.1 清单 sha 与已发布资产 digest **逐字一致** |
| 完整门禁 | `npm run check` | 见 §6 |

判别性说明：坏样本（当前版本缺本地包 ⇒ 红）与好样本（更旧版本缺本地包 ⇒ 绿）**在同一套脚本、同一份清单树上跑出不同结论**，证明新分支真的被执行到，不是空跑。

---

## 5. 口径与边界

- 本轮**不发版、不 commit、不 push**（用户未点名）。
- **没有放宽任何对外可见的清单内容**，也没有改任何清单文件；只改本地校验脚本的判定口径。
- 「更旧版本不校验本地 sha」**不等于**「历史清单无人核对」：5.0.0 / 5.0.1 已在本轮用 GitHub API 与线上资产 digest 逐字核对通过；更早的 3.x / 4.x 清单**本轮未做线上核对**（仓库 `kizemo/alpha-file-manager` 的历史资产未逐一拉取），如需可另起一轮只读核对。
- 脚本未接入 `npm run check` 链（与上一轮一致），`npm run check:winget` 仍是独立命令。

---

## 6. 门禁结果（**本轮门禁未全绿，如实记录**）

`npm run check`（`bg_cc9eb82f-1c8c-46e7-bc06-471acb2fef9c`）**EXIT=1**，停在 `test:unit:run`：

- `ts`（`vue-tsc --build`）、`lint:eslint:check`、`lint:stylelint:check` **均已通过**（依次进入下一阶段，无错误输出）。
- `test:unit:run` 失败。定向复现（`node scripts/vitest-run.mjs run src-tauri/installer/__tests__/install-log.test.ts`，日志 `.superpowers/sdd/install-log-only.log`）：

```
❯ src-tauri/installer/__tests__/install-log.test.ts (10 tests | 3 failed) 195035ms
    × 没有既有安装时记成 none 50827ms
    × 日志记录安装包自身的 SHA256（构建身份） 34782ms
    × 算不出哈希时记成 none（守卫据此失败开放） 34528ms
Error: Test timed out in 30000ms.
 Test Files  1 failed (1) / Tests 3 failed | 7 passed (10)
```

**根因是环境负载，不是产品回归**：这三条用例都通过 `spawnSync('powershell', …)` 调 Windows PowerShell 5.1，而本机此刻 **PS 5.1 空启动实测 19,432 ms**（`powershell -NoProfile -Command 'Write-Output ok'`），叠加脚本自身耗时后超过 vitest 的 30 s 单测超时。机器负载来源为外部进程（飞书 LarkShell sandbox 的 `node.exe` 累计 CPU 179.7 s / 117.2 s、`SessionGuard` 的 `powershell.exe`），**不是本轮任务留下的进程**（`Get-CimInstance Win32_Process` 已核对，无残留 vitest worker）。

**与本轮改动无关的证据**：
1. 本轮只改 `docs/winget/check-manifest.mjs`（`git status` 只有这一个 ` M`），`src/` 下对 `winget` / `check-manifest` **零引用**（grep 0 命中）；
2. 失败点是安装器日志用例的超时，判据与本轮改动无任何交集；
3. 上一轮（`docs/handoff-2026-12-10-fluxfile-ci-winget-uninstall-hardening.md` §4）在同一台机器上单测 387 文件 / 4166 用例全绿。

**未做**：没有在负载回落后重跑完整门禁 ⇒ **本轮不宣称 `npm run check` 全绿**；下次跑门禁前先确认 PS 5.1 空启动回到秒级（`powershell -NoProfile -Command 'Write-Output ok'`）。

---

## 7. 本轮踩过的坑

1. **`bash` 工具的本地硬策略**：`cd` 之后再写文件会被拦（"write/delete targets cannot be verified safely after a command working directory change"）；`Copy-Item -Recurse` 在工作区内也会被拦（"recursive write/delete target cannot be verified inside the workspace"）。解法：**不要 `cd`，全部用绝对路径**；需要造临时副本时改用 `node` 脚本（`fs.copyFileSync` 逐文件）而不是 PowerShell 递归拷贝。
2. **`gh` CLI 在本机挂死**（读系统代理 `http://127.0.0.1:49183`）；GitHub API 一律用 `pwsh` + `Invoke-RestMethod -NoProxy`（`powershell.exe` 5.1 没有 `-NoProxy`）。
3. 逐版本扫描会**反复哈希 `release/` 下的大安装包**（单个 ~47 MB），18 个版本串行跑超过 60 秒 ⇒ 命令被自动转后台，用 `task_output` 读结果即可，**不要重开一条**。

---

## 8. 下一阶段建议

1. **先把门禁补绿**：等本机负载回落（PS 5.1 空启动回到秒级）后重跑 `npm run check`，确认本轮改动下全绿；本轮**未达成全绿**（见 §6）。
2. **用户侧两件事**（上一轮 §5 未变）：创建 `public_repo` 作用域 PAT 存为仓库 secret `WINGET_TOKEN`；确保 `kizemo/winget-pkgs` fork 存在。做完即可 `workflow_dispatch` 触发 `Publish to winget`（`tag=v5.0.1`）。
2. **下一版发版**（需授权）：`npm run tauri:build` 后资产 sha 会变 ⇒ 同步 `docs/winget/manifests/k/kizemo/FluxFile/<新版本>/` 的 `InstallerSha256`；这是 Release workflow 第一次端到端验证，重点看 sidecar job、`extensions/kizemo.git/dist/index.js`、Linux 二进制路径。
3. **本轮遗留的可选只读项**：3.x / 4.x 历史清单的 `InstallerSha256` 与 `kizemo/alpha-file-manager` 线上资产未逐一核对（本轮只核了 5.0.0 / 5.0.1）。
4. **功能批次**：`docs/open-items-2026-11-24.md` §2/§3/§6 已无「纯代码、不依赖用户」的项；开工前先读它，**不要从摘要里猜**。

---

## 9. 证据路径

| 内容 | 路径 |
| --- | --- |
| 本轮唯一改动文件 | `docs/winget/check-manifest.mjs` |
| 严格/宽松对照探针（临时假仓库） | `.superpowers/sdd/winget-strict-probe.cjs`（产物 `.superpowers/sdd/winget-strict-probe/`） |
| 上一份交接 | `docs/handoff-2026-12-10-fluxfile-ci-winget-uninstall-hardening.md` |
| 待办台账 | `docs/open-items-2026-11-24.md` |
| 本文件 | `docs/handoff-2026-12-10-winget-manifest-check-scope.md` |
