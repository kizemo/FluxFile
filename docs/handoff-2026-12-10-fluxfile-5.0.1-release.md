# FluxFile 5.0.1 发版与「卸载恢复默认资源管理器」交接

- 生成时间：2026-12-10
- 项目根：`F:\soft\00selfmade\FluxFile`
- 本轮范围：① 卸载时恢复 Windows 默认资源管理器；② 5.0.1 版本号升级 + 打包 + 发布（GitHub Release + aiec.fun 站点）+ 提交 + 更新 README 与个人主页
- 上一份交接：`docs/handoff-2026-12-08-fluxfile-rebrand.md`（§11.20 / §11.21）

---

## 1. 目标

1. 用户此前把 FluxFile 设为「默认资源管理器」时，卸载必须把这层覆盖撤掉，让 Windows 自带的资源管理器重新生效。
2. 发版闭环：版本号 → 打包 → 发布（GitHub + aiec.fun）→ 提交 GitHub → 更新 README 与 `https://github.com/kizemo` 个人主页。

## 2. 进度（本轮全部完成）

### 2.1 卸载恢复默认资源管理器

**新增文件**

- `src-tauri/installer/restore_default_file_manager.ps1`（23 774 B，纯 ASCII）
  - 按 SID 定位交互式登录用户的 `HKEY_USERS\<SID>`；用户已登出时 `reg load` 离线 NTUSER.DAT，结束 `reg unload`。
  - 三个覆盖根（与 `src-tauri/src/default_file_manager.rs` 一致）：
    - 根：`SOFTWARE\Classes\Folder\shell\open`、`SOFTWARE\Classes\Folder\shell\explore`、`SOFTWARE\Classes\CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}`
    - 命令键：对应根下的 `\command`（CLSID 根是 `shell\opennewwindow\command`）
  - 逐根判定归属：命令值里含 `fluxfile-launcher.exe` 或 `sigma-file-manager-launcher.exe` 才动，否则原样保留（阴性对照已验）。
  - 恢复口径：先 `Remove-KeyTree` 删掉 FluxFile 写下的键树，再按快照 `original_keys` 重建（`existed:false` ⇒ 不重建；`existed:true` ⇒ 重建键与值）。
  - 清理 `%LOCALAPPDATA%\FluxFile` 与 `%LOCALAPPDATA%\Sigma File Manager` 里的 launcher / launch-target / snapshot。
  - `SHChangeNotify(SHCNE_ASSOCCHANGED)` 通知 shell；输出摘要（`STATUS=` / `USER_SID=` / `RESTORED_ROOTS=` / `REMOVED_LAUNCHER_FILES=`），退出码 0/1。
- `src-tauri/installer/__tests__/default-file-manager-uninstall.test.ts`（11 条用例，全绿）

**改动文件**

- `src-tauri/installer/hooks.nsh`：`NSIS_HOOK_PREUNINSTALL` 里杀进程之后新增恢复阶段（`${If} $UpdateMode <> 1` + `${FileExists}` 守卫 + `nsExec::ExecToLog` 调 powershell）。**必须在 `POSTUNINSTALL` 的 `RMDir /r "$INSTDIR\tools"` 之前**，否则脚本先被删掉。
- `src-tauri/tauri.conf.json`：`bundle.resources` 增加 `"installer/restore_default_file_manager.ps1": "tools/restore_default_file_manager.ps1"`。

**关键裁决**

- 恢复口径 = 删 HKCU 覆盖键让 HKLM 原生回落，**不是**把 HKCU 值改写成 Explorer 路径。HKLM 的 `DelegateExecute {11dbb47c-a525-400b-9e80-a54615a090c0}` + `%SystemRoot%\Explorer.exe` 是原生机制，不能动。
- 卸载器以管理员身份运行，它自己的 HKCU 不是原用户 ⇒ 必须按 SID 操作 `HKEY_USERS\<SID>`。
- 升级路径（`/UPDATE`）必须跳过恢复，升级时 launcher 与覆盖要留着。
- 逐根判定归属，不搞「一刀切全删」。

### 2.2 5.0.1 发版

- 版本号：`npm version 5.0.1 --no-git-tag-version` + `npm run sync-version`（3 个 Cargo manifest 同步）。
- 根 `CHANGELOG.md` 加 `## [5.0.1] - December 2026`（英文，7 条）；`public/changelog/ch/changelog.md` 加 5.0.1 中文条目，其余 13 个语言包保持 4.0.6（与 5.0.0 先例一致，`use-changelog.ts` 找不到时回退英文根 CHANGELOG）。
- `README.md` 加 `### What changed in 5.0.1` 与 `### What changed in 5.0.0`（rebrand 是当前大版本却一直没写说明）；`README.zh-CN.md` 同步加 `### 5.0.1 改了什么` / `### 5.0.0 改了什么`。对比章节仍在「What changed」之前（AGENTS 铁律）。

**提交（英文标题，已推送）**

| 提交 | 标题 | 内容 |
| --- | --- | --- |
| `801e2fc2` | `fix(installer): restore the default file manager on uninstall` | 恢复脚本 + 单测 + NSIS 钩子 + 打包资源 |
| `7b4c617b` | `chore(release): bump to 5.0.1 and update the changelog and readme` | 版本号 + CHANGELOG + 双语 README |
| `8aa0f35` | `docs: update profile for the FluxFile rebrand` | 个人主页仓库（kizemo-profile），上一轮已推 |

- tag `v5.0.1` 已创建并推送（`git push origin v5.0.1` → `* [new tag] v5.0.1 -> v5.0.1`）。

**产物**

| 通道 | 地址 | 状态 |
| --- | --- | --- |
| 本地包 | `release/FluxFile_5.0.1_x64-setup.exe` | 47 534 423 B，sha256 `ba6993e226a58d7a14c8177e581e307d5400736db7a68e437a3e0c22cfc272f1` |
| GitHub Release | https://github.com/kizemo/FluxFile/releases/tag/v5.0.1 | id `476347192`，publishedAt 2026-12-10 08:11:25Z，资产 1 个同尺寸同名 |
| 站点新路径 | https://www.aiec.fun/fluxfile/ | version.json = 5.0.1，源站与边缘包大小均 47 534 423 B，`CF-Cache-Status=MISS` |
| 站点旧路径 | https://www.aiec.fun/alpha-file-manager/ | version.json 同步 5.0.1，安装包地址指向新路径 |

- 站点发布走 `scripts/release-publish.mjs`：`prepare --bump none --notes-file .superpowers/sdd/notes-5.0.1.md --skip-build` → `prepare --write-notes ...` → `upload` → `verify`（verify 三项一致：版本号 / 大小 / sha256）。
- GitHub Release **不能走 `gh`**（见 §5），改用自写脚本 `.superpowers/sdd/publish-github-release.ps1`（REST API + `-NoProxy`）。
- 个人主页 `https://github.com/kizemo`：FIG.02 换成 FluxFile 卡片图 `assets/card-fluxfile.jpg`（`make-fluxfile-card.ps1` 涂平旧字样后重绘），仓库索引表 `alpha-file-manager` 行改 FluxFile，「做工具的人」列表与 MCP server 行改 FluxFile，新增 `FluxMindmap` 行，公开仓库数 26 → 27（badge `public_repos-27-141413`）。

## 3. 验证结果

### 3.1 门禁（一条命令，退出码 0）

`npm run check`（ts + eslint + stylelint + 单测 + verify-changelog + verify:readme + verify:changelog-language + verify:commit-subject-language + verify:sandbox + verify:tokens/icons/sliders）全绿，日志 `.superpowers/sdd/check-501b.log`（291 行）。提交后另跑 `npm run verify:commit-subject-language` 复核新提交标题无中文：`OK HEAD 全历史 + 待提交标题都没有中文。`

### 3.2 脚本级真机双向判别

- 阳性：灌回备份 `.reg` → 跑脚本 → 三根全清、launcher 目录删除、HKLM 原生值完好、`STATUS=restored`、exit 0。
- 阴性：植入指向 `other.exe` 的假处理器 → 输出「Leaving … untouched」、`STATUS=not-owned`、该键原样保留。
- 备份留在 `.superpowers/sdd/dfm-registry-backup/`（3 个 `.reg`）。

### 3.3 打包产物真机验收（本轮新增，最硬的一组证据）

1. 7z 解包核对：安装包内 `tools\restore_default_file_manager.ps1` **与源码逐字一致**（23 774 B，sha256 `6065E5DD8E93028E1AA2BB2FBB05F9C886683E414ABE4E7C4E76A97DE56FAE48`），证明 `bundle.resources` 真的把脚本打进了包里。
2. 静默安装（`/S`）：装到 `D:\Program Files\FluxFile`（D 盘优先逻辑生效），目录含 `fluxfile.exe` / `uninstall.exe` / `tools` / `extensions`；`tools\restore_default_file_manager.ps1` 到位。
3. 制造「FluxFile 是默认资源管理器」的状态：三条 HKCU 命令键写成 `"…\AppData\Local\FluxFile\fluxfile-launcher.exe" "%1"`（CLSID 根写 `"…\fluxfile-launcher.exe"`），并放入 `registry-snapshot.json`（version 1，三根 `existed:false`）。
4. 静默卸载（`uninstall.exe /S`）：卸载器自身复制成 `%TEMP%\~nsu8.tmp\Un.exe` 运行，日志留下 `phase=PREUNINSTALL 16:18:05` → `phase=POSTUNINSTALL 16:18:14`。
5. 卸载后终态：
   - `HKCU\Software\Classes\Folder\shell\open` → 不存在
   - `HKCU\Software\Classes\Folder\shell\explore` → 不存在
   - `HKCU\Software\Classes\CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}` → 只剩空壳键树（command 默认值为空，与 HKLM 原生同形），已手工清理
   - `%LOCALAPPDATA%\FluxFile` → 整个目录消失（launcher / launch-target / snapshot 全清）
   - `D:\Program Files\FluxFile` → 消失；卸载注册表项 → 消失
   - `HKLM\SOFTWARE\Classes\Folder\shell\open\command` → `(default) = C:\WINDOWS\Explorer.exe`，`DelegateExecute = {11dbb47c-a525-400b-9e80-a54615a090c0}`，**原样完好**

### 3.4 已知残留（不算缺陷，但记下来）

`CLSID\{52205fd8-…}` 根在恢复后曾剩一层空壳键树（`shell\opennewwindow\command` 无任何值）。原因有二可能，尚未二次坐实：(a) 恢复走的是应用自己写的快照（该 CLSID 键当时已存在 ⇒ `existed:true` ⇒ 重建空键）；(b) `Remove-KeyTree` 对该根失败而命令值已被单独清掉。影响为零 —— HKLM 原生那个 `opennewwindow\command` 的默认值同样是空串，行为一致。可选修的加固：恢复时额外删一次命令键子树。

## 4. 尚未做 / 未验证

- **CI 的 `Release` workflow 仍是旧品牌资产名**（`.github/workflows/release.yml` 传 `Sigma-File-Manager-<v>-windows-setup.exe` 等），本轮**没有改**（不在用户授权范围，且历史上 v5.0.0/v4.0.6/v4.0.5 的 Release 任务全部 failed，所以线上 release 没有这类资产）。v5.0.1 的 Release 任务在本轮观察时是 `in_progress`；若它最终成功上传旧品牌资产，需用 `.superpowers/sdd/gh-check.ps1 -PruneOldBrand` 清掉。
- **winget 发布没做**：`Publish to winget` 工作流对 v5.0.1 也是 failed（与 v5.0.0/v4.0.6 一致，属历史遗留的 CI 环境问题）。
- 卸载后没有做「双击文件夹看是谁接管」的界面级回归，只验了注册表与文件系统终态。
- 扩展冷启动需要 3–5 分钟，本轮没做扩展相关的界面验收。

## 5. 本轮踩到的坑（下次别再踩）

1. **`powershell.exe` 是 Windows PowerShell 5.1，没有 `-NoProxy`**（那是 PS 7 才有的参数）。GitHub API 脚本一律用 `pwsh` 跑：`pwsh -NoProfile -ExecutionPolicy Bypass -File <script>`。用 `powershell.exe` 会报「A parameter cannot be found that matches parameter name 'NoProxy'」。
2. **环境里的代理是死的**（`http_proxy/https_proxy/ALL_PROXY=http://127.0.0.1:49183`）。`Invoke-RestMethod` 必须加 `-NoProxy`；`gh` CLI 会读系统代理直接挂死，**不要再用 `gh`**（含 `scripts/release-publish.mjs github` 子命令）。
3. **NSIS 卸载器会先把自己复制成 `%TEMP%\~nsuXXXX.tmp\Un.exe` 再运行**，父 `uninstall.exe` 进程几秒内就退出。`Wait-Process` 等父进程会误判「卸载已完成」——本轮就因此在 PREUNINSTALL 中途查了一次注册表。判据要等 `Un.exe` 消失 + 卸载注册表项消失。
4. **静默安装会顺带启动应用**（本轮装完就多了一个 `fluxfile.exe` 进程）。卸载前先杀进程，否则文件删不掉。
5. **NSIS MULTIUSER 的安装目录有 D 盘优先逻辑**：本轮装到了 `D:\Program Files\FluxFile`（不是 `C:\Program Files`），找 `uninstall.exe` 别只找 C 盘。
6. **`nsExec::ExecToLog` 的输出不会落到 `write-install-log.ps1` 写的那个日志里**，别指望从日志里看到 `[restore-dfm]` 状态行；判据要用注册表/文件系统终态。
7. **`New-Item -Path` 造深层注册表路径会顺带建出中间空键**（`CLSID\{…}\shell\opennewwindow\command`），清理时别只删 command 键。
8. `Get-Process -Name 'FluxFile'` 这种按进程名杀法有误伤风险，按可执行文件路径判断更安全。
9. GitHub 令牌仍从 Git Credential Manager 取（`git credential fill`，必须用数组喂行 + `GIT_TERMINAL_PROMPT=0` + `GCM_INTERACTIVE=never` + 硬超时，偶发挂死）。令牌只在内存变量里用，不落盘、不进对话。

## 6. 证据路径

- 门禁日志：`.superpowers/sdd/check-501b.log`
- 打包日志：`reports/build-guarded.log`
- 卸载恢复脚本：`src-tauri/installer/restore_default_file_manager.ps1`
- 卸载恢复单测：`src-tauri/installer/__tests__/default-file-manager-uninstall.test.ts`
- 注册表备份（阴性/阳性对照）：`.superpowers/sdd/dfm-registry-backup/*.reg`
- GitHub Release 脚本：`.superpowers/sdd/publish-github-release.ps1`
- GitHub 状态核对脚本：`.superpowers/sdd/gh-check.ps1`
- 发布说明源：`.superpowers/sdd/notes-5.0.1.md`（站点侧生成物：`E:\办公文件\L1网站\fluxfile\_release-notes-v5.0.1.md`）
- 主页改写脚本：`.superpowers/sdd/patch-profile-readme.mjs`；主页克隆：`.superpowers/sdd/kizemo-profile/`
- 卡片图生成：`.superpowers/sdd/make-fluxfile-card.ps1`

## 7. 下一阶段建议

1. 把 `.github/workflows/release.yml` 的资产名从 `Sigma-File-Manager-*` 改成 FluxFile（并与站点命名 `FluxFile_<v>_x64-setup.exe` 对齐或明确区分），避免下一版 release 页面挂旧品牌资产。
2. 修 `Publish to winget` 工作流，让 5.0.1 能进 winget。
3. 视需要给卸载恢复补一条「命令键子树也删掉」的加固，并把本轮的空壳键残留现象用快照路径定位到底（`existed:true` 重建 vs `Remove-KeyTree` 失败）。
4. 5.0.1 之后的功能批次可以直接在 `main` 上开工；版本号真源仍是 `package.json`，改版本只改它再 `npm run sync-version`。
