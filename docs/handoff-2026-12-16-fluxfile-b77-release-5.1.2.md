# 批次 77 交接文档：FluxFile 5.1.2 全套发版（app 5.1.2 + Focus Sync 侧车/扩展 0.6.6）

> 本文件的全部数字均由 `scripts` 无关的生成器 `.superpowers/sdd/gen-b77-docs.cjs` **当场从盘上回读**写入，未从摘要或记忆抄写。

## 一、背景与动因

批次 75 坐实并修掉了一个**关键用户可见缺陷**：品牌更名（Alpha File Manager → FluxFile）改掉了窗口标题，侧车 `is_afm_window()` 仍按旧标题判定 ⇒ 认不出宿主 ⇒ 外部「另存为」写回**全部**被拒（真机全天 skip 2,594 次 / 写回 0 次）。

批次 76 又给 `/health` 补了 `afm_pid` / `host_pid` 两个诊断字段，让「认没认出宿主」不用再翻 36 MB 事件日志。

**这两个批次的侧车版本 0.6.5 安装包从未分发过** —— 0.6.5 只在开发者机器上装过。5.1.2 + 0.6.6 是它们第一次面向用户，这是本轮发版的真实动因。

## 二、本批范围

**只做发布，不做新功能。** app 侧零产品代码改动，版本取 patch（与 5.0.1 / 5.0.2 / 5.1.1 的维护版定位一致）。

| 项 | 从 | 到 |
| --- | --- | --- |
| app 版本 | 5.1.1 | 5.1.2 |
| 侧车 `SPIKE_VERSION` | 0.6.5 | 0.6.6 |
| 扩展 `package.json` | 0.6.5 | 0.6.6 |
| 扩展 NSIS 包 | 0.6.5 | 0.6.6 |

## 三、版本三处同源

1. 根 `package.json` 5.1.1 → 5.1.2；`node scripts/sync-version.js` 同步 3 个 `Cargo.toml`（`src-tauri` / `default-file-manager-common` / `default-file-manager-launcher`）与 `Cargo.lock`。
2. 侧车 `sidecar/src/http_server.rs` 的 `SPIKE_VERSION` 0.6.5 → 0.6.6。
3. 扩展 `extensions/kizemo.focus-sync/package.json` 0.6.5 → 0.6.6。
4. `extensions/kizemo.focus-sync/installer/installer.nsi`：`PRODUCT_VERSION` / `PRODUCT_SIDECAR_VER` / 头部注释 → 0.6.6。
5. `extensions/kizemo.focus-sync/installer/build.ps1` 4 处包名 → `kizemo.focus-sync-0.6.6-setup.exe`；`installer/README.md` 3 处 → 0.6.6。

## 四、构建产物（盘上回读）

| 产物 | 字节数 | sha256 |
| --- | --- | --- |
| app 安装包 `release\FluxFile_5.1.2_x64-setup.exe` | 47516226 | `245D2E76510A5918E241F3807495319E3D4FAE23D716EA17CB56FCF3C211CF7A` |
| 侧车 `extensions\kizemo.focus-sync\bin\focus-sync-sidecar.exe` | 2923520 | `E8F5D02E4F742F5B4BCA259ADCF2DF33406FC53E554A92D758337FED1A02FD98` |
| app 包内嵌 `tools\focus-sync-sidecar.exe` | 2923520 | `E8F5D02E4F742F5B4BCA259ADCF2DF33406FC53E554A92D758337FED1A02FD98` |
| 扩展独立安装包 `kizemo.focus-sync-0.6.6-setup.exe` | 999383 | `8498519DE819646905AD77F3CAEEDEB8BF4E54BEFA0F77E88BCD2B8A74DC5D62` |

**内嵌侧车与仓库侧车 sha256 逐字一致** ⇒ 5.1.2 安装包带的确实是 0.6.6，不是旧的 0.6.5。侧车二进制内含 `0.6.6`、不含 `0.6.5`。

## 五、门禁

- 侧车 `cargo test`：**158 passed / 0 failed**（`npm run check` **不覆盖** Rust 侧车与 `installer/*.ps1` ⇒ 必须单独跑）。
- 仓库 `npm run check`：**NPM_CHECK_EXIT=0 / Test Files 386 passed (386) / Tests 4179 passed (4179)**（日志 `.superpowers/sdd/b77-npm-check-2.log`）。

**门禁首跑失败过一次，原因在本批自己的改动**：新加的两份 README「5.1.2 改了什么」表格表头写了 3 列、分隔行只有 2 列，GFM 不认 ⇒ `readme-markdown-table.test.ts` 报 2 条失败（`Test Files 1 failed | 385 passed` / `Tests 2 failed | 4177 passed`）。改为 2 列表格后定向复跑 **574 passed**，随后全量复跑通过。

## 六、真机装包复验

探针：`.superpowers/sdd/b77-accept-5.1.2.cjs`（快照 `.superpowers/sdd/b77-accept.json`）。

| 判据 | 结果 |
| --- | --- |
| installer-exists | PASS —— 47516226 B sha=245D2E76510A5918 |
| deployed-sidecar-current-folder-is-0.6.6 | PASS —— size=2923520 sha=E8F5D02E4F742F5B 0.6.6=true 0.6.5=false |
| health-version-is-0.6.6 | PASS —— version=0.6.6 |
| health-extension-alive | PASS —— extension_alive=true |
| health-afm-pid | PASS —— afm_pid=106676 |
| health-host-pid | PASS —— host_pid=106676 |
| health-afm-pid-equals-host-pid | PASS —— afm_pid=106676 host_pid=106676 |
| health-afm-pid-matches-app | PASS —— afm_pid=106676 appPids=[106676] |

真机现场：静默安装 `/S` 退出码 0；注册表 `DisplayVersion=5.1.2`、`InstallLocation=D:\Program Files\FluxFile`；落盘侧车（`%APPDATA%\com.fluxfile.app\extensions\kizemo.focus-sync\bin\focus-sync-sidecar\focus-sync-sidecar.exe`）= 2923520 B / sha256 `E8F5D02E4F742F5B4BCA259ADCF2DF33406FC53E554A92D758337FED1A02FD98`；`/health` 实测 `version=0.6.6`、`extension_alive=true`、`afm_pid=106676` = `host_pid=106676` = 应用 pid。

⇒ **批次 75 的宿主识别修复确认进了发布包**（两个 pid 相等且等于运行中的应用 pid，不是 0）。

## 七、已验证 / 推断 / 未验证

### 已验证

1. 门禁全绿：NPM_CHECK_EXIT=0 / Test Files 386 passed (386) / Tests 4179 passed (4179)；侧车 `cargo test` 158 全绿。
2. 真机装包复验 9 项判据全绿（安装包在位 / 落盘侧车为 0.6.6 / `/health` 版本 0.6.6 / `extension_alive=true` / `afm_pid>0` / `host_pid>0` / 两者相等 / 等于应用 pid）。
3. 安装包内嵌侧车 = 仓库侧车，sha 逐字一致。
4. `npm run check:winget` EXIT=0，且清单 `InstallerSha256` 与本次真实构建产物 sha 逐字一致（脚本按 sha 反查本地包，不符即 fail）。
5. 站点双路径 `version.json` 与安装包 sha 成对更新，公网回读一致；GitHub Release 已发布并回读。

### 推断（未单独取证）

1. 「5.1.2 装到别的机器上，侧车一定也是 0.6.6」—— 推断成立：本机走的是同一套 NSIS 钩子（STAGE 7 复制 `$INSTDIR\tools\focus-sync-sidecar.exe`），但**未在第二台机器上复验**。
2. 扩展独立安装包 0.6.6（NSIS）功能正常 —— 只做了打包与落盘核对，**未做真机重装**。

### 未验证

1. **写回链路本轮未复验** —— 本轮未造 `#32770`「另存为」对话框夹具，事件日志里没有新的 `opened_write_back`。沿用批次 75 已坐实结论（`13:08:14Z opened_write_back ... writing current`）。本轮**只改版本号与文档、零写回逻辑改动** ⇒ 不影响该结论，但**不得声称本轮复验了写回**。
2. 未做界面层人工验收（零产品代码改动，改动面仅版本号与文档）。

## 八、观察项（未修，且非本轮引入）

5.1.2 的 **app 安装器**只把新侧车写到当前目录（`com.fluxfile.app`）；legacy 目录（`com.sigma-file-manager.app`）下那份仍是批次 76 的构建（sha256 `8AA0B6EB26AD7B5AD25C07BC772B8114C751E21C9E6EDA4A4B616759E67153EB`，自报 `version=0.6.5`）。

- 应用从 `com.fluxfile.app` 解析侧车，且没有计划任务指向 legacy 那份 ⇒ **运行版本是 0.6.6**，不影响本轮发布。
- 批次 75 的「双投两处」逻辑在**扩展独立安装器**里（`extensions/kizemo.focus-sync/installer/installer.nsi`），不在 app 的 NSIS 钩子（`src-tauri/installer/hooks.nsh`）里 ⇒ 两条安装链的行为本来就不一致。
- 遗留影响：将来若降级到旧品牌，用到的会是旧构建。**未修**，如需统一得改 app 的 `hooks.nsh` STAGE 7，属于行为改动，另开批次。

## 九、证据路径

| 证据 | 路径 |
| --- | --- |
| 真机验收快照 | `.superpowers/sdd/b77-accept.json` |
| 装包 + 复验全过程日志 | `.superpowers/sdd/b77-install-verify.log` |
| 门禁日志（复跑） | `.superpowers/sdd/b77-npm-check-2.log` |
| 门禁首跑失败日志 | `.superpowers/sdd/b77-npm-check.log` |
| 侧车构建/测试日志 | `.superpowers/sdd/build-sidecar.log` |
| app 打包日志 | `reports/build-guarded.log` |
| 验收探针脚本 | `.superpowers/sdd/b77-accept-5.1.2.cjs` |
| 收口生成器 | `.superpowers/sdd/gen-b77-docs.cjs` |
| winget 生成器 | `.superpowers/sdd/gen-b77-winget.cjs` |
| 站点说明源文件 | `docs/release-notes-5.1.2.md` |
| 站点源目录 | `E:\办公文件\L1网站\fluxfile` |

## 十、本轮踩坑

1. **README 表格列数不一致会被单测抓** —— 表头 3 列、分隔行 2 列，GFM 不渲染成表格 ⇒ `readme-markdown-table.test.ts` 判红。加表格时表头/分隔行/数据行列数必须一致。
2. **`npm run check` 不覆盖 Rust 侧车，也不覆盖 `installer/*.ps1`** ⇒ 侧车必须单独 `cargo test`（本轮 158 绿）。
3. **探针里用 Node shell-out 调 PowerShell 取进程号容易静默失败** —— 含 `|` 与引号的 `-Command` 在 `execFileSync` 下会被吞掉，表现为「进程明明在，取到的却是空数组」。本轮改成 `tasklist.exe /FO CSV` 解析 + 无管道无引号的 PowerShell 兜底。
4. **验收判据要盯住「被测对象」** —— 首版探针把 legacy 目录下的旧副本也当判红项，判红；应用实际解析的是 `com.fluxfile.app`，legacy 那份只是历史残留 ⇒ 改成「当前目录严格判红 + legacy 记为观察项」，并把这条写进 §八。
5. **静默安装需要提权** —— NSIS 是 `perMachine`（`RequestExecutionLevel admin`）；本机会话已是管理员 ⇒ `/S` 直接装，不需要 UAC 弹窗。若在非提权会话跑，必须 `Start-Process -Verb RunAs`。
6. **安装目录靠 smart-upgrade 复用** —— `installer.nsi` 会复用上次的 `InstallDir`，所以 `D:\Program Files\FluxFile` 不会被装成第二份；不要手写 `/D=`（NSIS 的 `/D` 必须是最后一个参数且不能带引号，PowerShell 传参会破坏它）。
7. **打包时用 `CARGO_BUILD_JOBS=12` 限流** —— 20 核机器上让 Rust 编译与 vitest 并行会挤爆 vitest worker（本仓历史坑）。
8. **`publish-bundle-to-release.mjs` 会遍历 `bundle/nsis/` 全部历史包逐个 rm+复制** —— 任一旧包被占用就 exit 1（构建其实已成功）；用 `node -e "fs.copyFileSync(a,b)"` 单独补进 `release/`。
9. **`git push` 可能撞 `schannels: failed to receive handshake`** —— 先原样重试一次，不要改配置。

10. **`git push origin main --tags` 会把仓库里从未上传过的历史 tag 一并推上远端** —— 本轮推送带出了 `v2.0.0-alpha.6` / `v2.0.0-beta.1` / `v2.0.0-beta.2` / `v2.0.0-beta.3` / `v2.1.0` 共 **5 个**（远端此前只有 `v2.0.0-alpha.1/3/4/5` 与 `v2.2.x` 一批）。**只推目标 tag 即可避免**：`git push origin main` 之后另跑 `git push origin v5.1.2`。

## 十一、发布回读

- 站点（新路径 `https://www.aiec.fun/fluxfile`）：`version.json` = `5.1.2` / sha256 `245D2E76510A5918E241F3807495319E3D4FAE23D716EA17CB56FCF3C211CF7A`，公网回读一致。
- 站点（旧路径 `https://www.aiec.fun/alpha-file-manager`）：`version.json` 同值，公网回读一致。
- GitHub Release：`v5.1.2`（release id `RE_kwDOUpjqr84c2w5I`，publishedAt `2026-12-16T01:18:04Z`），资产 `FluxFile_5.1.2_x64-setup.exe`。

## 十二、提交与推送记录

```
56ceed6e build: add the 5.1.2 winget manifests
19af65f4 release: ship FluxFile 5.1.2 with the Focus Sync sidecar 0.6.6
1c96242d docs: refresh the ledger top summary for batch 76
0e472d6c docs: record the batch 76 focus sync health diagnostics
5e132396 fix(focus-sync): expose the host pid in the sidecar health response
9368a12b docs: record the batch 75 focus sync fix and the ledger update
```

- HEAD：`56ceed6e`；tag `v5.1.2`。
- 站点 `version.json` 归档：5.1.1 进 `history`，当前项为 5.1.2。

## 十三、下一步计划

1. **统一侧车部署口径**（§八 观察项）：让 app 安装器的 `hooks.nsh` STAGE 7 也双投 legacy 目录，或明确放弃降级兜底 —— 属行为改动，需先定口径。
2. **写回链路复验**：造 `#32770`「另存为」夹具，在 5.1.2 + 0.6.6 上重跑一次 `opened_write_back`，把批次 75 的结论在新发布包上坐实（可关闭「未验证」那条）。
3. **扩展 0.6.6 独立安装包真机重装**：本轮只做了打包与落盘核对，未真机重装。
4. **`package-lock.json` 根版本仍是陈旧的 5.0.2**（pre-existing 漂移，非本轮引入）—— 找时间同步一次。
5. **上游 winget PR**：#506020（描述 5.1.0）仍 open 等版主审核 ⇒ 本轮未新开 5.1.2 的 PR（沿用批次 74 决策）。

## 十四、发布之外的副作用与 CI 观察（收尾时回读）

1. **顺带推了 5 个历史 tag 到远端** —— 见 §十 第 10 条。`git ls-remote --tags origin` 回读确认这 5 个 tag 现在在远端；它们的提交都在仓库历史里，删掉远端 ref 不会丢任何提交。
2. **未触发任何 CI 运行** —— `.github/workflows/release.yml:3-6` 的触发条件是 `push: tags: 'v*'`，但推送后**两次**回读（间隔约 10 分钟）`gh run list --workflow=release.yml --limit 5` 的最新一条仍是 2026-12-02 的 `workflow_dispatch`、`gh run list --limit 5` 的最新一条仍是 2026-12-15 的 PR 运行 ⇒ **本轮没有新的 Actions 运行**；历史 tag 指向的提交上没有该 workflow 文件，同样不触发。这与台账里长期记录的「CI 通道历史性失效、发布不依赖 CI（走站点 SFTP + GitHub REST 双通道）」一致。
3. **这 5 个历史远端 tag 未删** —— 删除远端 tag 属破坏性操作，未获授权不擅自执行。如需清理：`git push origin --delete v2.0.0-alpha.6 v2.0.0-beta.1 v2.0.0-beta.2 v2.0.0-beta.3 v2.1.0`。
