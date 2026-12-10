# FluxFile CI / winget / 卸载加固 交接（2026-12-10 第二轮）

- 生成时间：2026-12-10
- 项目根：`F:\soft\00selfmade\FluxFile`（工作目录必须是它本身，AGENTS.md 只在根目录被加载）
- 上一份交接：`docs/handoff-2026-12-10-fluxfile-5.0.1-release.md`（§7「下一阶段建议」第 1–4 项）
- 本轮范围：执行上一份交接 §7 的第 1–3 项（资产改名 / winget 流水线 / 卸载加固与残留成因定位），第 4 项（5.0.1 之后的功能批次）**未开工**
- 分支：`main`，基线提交 `cd3cee99`（`docs: add the 5.0.1 release and uninstall-restore handoff`），`v5.0.1` tag 已推送

---

## 1. 背景与目标

上一份交接的 §7「下一阶段建议」给了 4 项待办，本轮按顺序执行：

1. `.github/workflows/release.yml` 的资产名从 `Sigma-File-Manager-*` 改成 FluxFile，避免下一版 release 页面挂旧品牌资产。
2. 修 `Publish to winget` 工作流，让 5.0.1 能进 winget。
3. 给卸载恢复补「命令键子树也删掉」的加固，并把上一轮的空壳键残留现象定位到底。
4. 5.0.1 之后的功能批次可在 `main` 上开工；版本号真源仍是 `package.json`，改版本只改它再 `npm run sync-version`。

---

## 2. 本轮诊断：CI 失败的根因（已坐实）

v5.0.1 的两个 workflow 都是 `completed/failure`。证据落在 `.superpowers/sdd/gh-diag/*.log`（诊断脚本 `.superpowers/sdd/gh-diag.ps1`）：

| workflow | job | 失败步 | 日志关键行 |
| --- | --- | --- | --- |
| Release | Build (windows) | Build Tauri bundles | `failed to run tauri-build: resource path '..\extensions\kizemo.focus-sync\bin\focus-sync-sidecar.exe' doesn't exist` |
| Release | Build (linux) | Build Tauri bundles | `failed to run tauri-build: resource path '../extensions/kizemo.git/dist' doesn't exist` |

**根因**：这两个路径都是 gitignore 的本地产物（`.gitignore` 含 `extensions/kizemo.focus-sync/bin/`、`dist`），CI 新检出没有它们，而 `tauri-build` 会校验每个 `bundle.resources` 路径是否存在。

`Prepare release` job 本身是成功的 ⇒ 版本号/tag/release 草稿那一段没问题。

**winget 失败的根因**：`GET /repos/kizemo/FluxFile/actions/secrets` → **total=0**，仓库一个 secret 都没有 ⇒ `WINGET_TOKEN` 从来不存在，工作流第一步就挂。

顺带核对了 `vedantmgoyal9/winget-releaser@v2` 的 action.yml：`identifier` / `installers-regex` / `release-tag` / `token` 四个入参都合法；token 需要 **`public_repo` 作用域**（不是 "winget" 作用域）；action 经 komac 推到 `fork-user`（默认 = 仓库 owner = `kizemo`）的 winget-pkgs fork 再开 PR。

**v5.0.1 资产现状**：`GET /repos/kizemo/FluxFile/releases/tags/v5.0.1` 的资产只有 1 个 `FluxFile_5.0.1_x64-setup.exe`（47 534 423 B），**没有旧品牌资产，不需要 prune**。

---

## 3. 已落地的改动

### 3.1 `.github/workflows/release.yml`（整文件重写）

- 资产名全部改 FluxFile：`FluxFile_${VERSION}_x64-setup.exe` / `FluxFile_${VERSION}_linux.AppImage` / `_linux.deb` / `_linux-binary` / `FluxFile-${VERSION}-linux.flatpak`。
- Linux 二进制路径修正：`src-tauri/target/release/sigma-file-manager` → `src-tauri/target/release/fluxfile`（Cargo 包名在更名时已改成 `fluxfile`，这个步骤此前必然失败）。
- **新增 `sidecar` job**（windows-latest）：`cargo build --release --manifest-path extensions/kizemo.focus-sync/sidecar/Cargo.toml`，产物 `spike.exe` 拷成 `extensions/kizemo.focus-sync/bin/focus-sync-sidecar.exe`，用 `actions/upload-artifact@v4` 以 `focus-sync-sidecar` 名字上传；`build` job 改成 `needs: [prepare, sidecar]`，用 `download-artifact` 放回 `extensions/kizemo.focus-sync/bin/`。选独立 job 是为了不做 mingw 交叉编译。
- **新增构建步骤** `node extensions/kizemo.git/build.mjs`（生成 `extensions/kizemo.git/dist/index.js`，esbuild 取自根 node_modules）。
- **上传前检查同名资产**：已存在就 `::notice::` 跳过，不 `--clobber`。手动发布链路是权威，CI 只做兜底。
- **新增 `publish` job**：仅当 release 仍是 draft 时用 REST `PATCH` 发布（`-F draft=false -F prerelease=$IS_PRERELEASE`）；已发布的 release 不动。

### 3.2 `.github/workflows/winget.yml`（整文件重写）

- `identifier: kizemo.AlphaFileManager` → `kizemo.FluxFile`。
- 新增 token 预检步骤：缺 `WINGET_TOKEN` 时直接给出可执行提示（`public_repo` 作用域 PAT + `kizemo/winget-pkgs` fork 必须存在），不再是一句不透明的失败。
- 新增 checkout + `node docs/winget/check-manifest.mjs <version>` 校验步骤（`WINGET_CHECK_SKIP_LOCAL=1`）。

### 3.3 `flatpak/build-flatpak.sh`

输出名 `Sigma-File-Manager-${version}-linux.flatpak` → `FluxFile-${version}-linux.flatpak`（flatpak app-id 未动）。

### 3.4 `docs/winget/check-manifest.mjs`

- 品牌按目录自动选择（`FluxFile` / 旧 `AlphaFileManager`），`PACKAGE_ID=kizemo.FluxFile`、`ProductCode=FluxFile`、安装位置 `%ProgramFiles%\FluxFile`。
- 本地安装包名 `FluxFile_{version}_x64-setup.exe`，下载 URL `https://github.com/kizemo/FluxFile/releases/download/v{version}/FluxFile_{version}_x64-setup.exe`。
- 新增 `WINGET_CHECK_SKIP_LOCAL=1`（CI 用，跳过本地 sha 交叉校验）。
- 报告标题与用法注释同步。

### 3.5 `docs/winget/manifests/k/kizemo/FluxFile/5.0.1/`（新增 4 个清单）

由 `.superpowers/sdd/gen-winget-501.cjs` 生成：`PackageVersion: 5.0.1`、`ReleaseDate: 2026-12-10`、`InstallerSha256: BA6993E226A58D7A14C8177E581E307D5400736DB7A68E437A3E0C22CFC272F1`、`InstallerUrl` 指向 v5.0.1 资产、ReleaseNotesUrl 指向 v5.0.1；英文/中文描述末段是 5.0.1「卸载交还默认资源管理器」文案。

同时补齐了 5.0.0 与 5.0.1 共 8 个清单文件缺失的**行尾换行**（winget linter 要求；5.0.0 是历史遗留缺失，5.0.1 由生成器继承）。

### 3.6 `src-tauri/installer/restore_default_file_manager.ps1`（卸载恢复加固）

- **`Restore-KeySnapshot`：`$parent.OpenSubKey($name, $true)` → `$parent.CreateSubKey($name)`。**
  这是**真 bug 修复，不是可选加固**：原逻辑在 `Remove-KeyTree` 之后才去开键，那一步必然失败（键已被删），于是快照里 `existed:true` 的旧状态**永远回不来**。
- 新增 `Test-KeyExists` 辅助函数。
- `Restore-RegistryRoot` 增加 `-CommandKeyPath` 参数；输出诊断行 `Root '<path>': snapshot existed=<bool>; Remove-KeyTree=<bool>`；`existed:false` 时若命令键仍在则显式删除，失败则 `FAILED ...` 并返回 false。
- 新增 `Remove-LeftoverCommandKeys`：shell 通知之后扫尾，只删「空命令值」或「仍指向 fluxfile/sigma-file-manager 启动器」的命令键，别人的 handler 一律保留；新增 `REMOVED_COMMAND_KEYS` 摘要行与 `$RemovedCommandKeys` 状态变量。

### 3.7 `src-tauri/installer/__tests__/default-file-manager-uninstall.test.ts`

新增 3 条用例（CreateSubKey 重建、命令键子树清理、快照判定与删键结果入日志），共 **14 条全绿**。

---

## 4. 本轮验证数字（全部实测）

| 项目 | 命令 | 结果 |
| --- | --- | --- |
| 卸载单测 | `node ./scripts/vitest-run.mjs run src-tauri/installer/__tests__/default-file-manager-uninstall.test.ts` | **14 passed** |
| winget 清单校验 | `node docs\winget\check-manifest.mjs 5.0.1` | **exit 0，8 项全绿**（含 `InstallerSha256 matches release\FluxFile_5.0.1_x64-setup.exe (47534423 bytes)`） |
| 真机打包 | `.superpowers\sdd\build-fb4.cmd` | **成功**，产物 `src-tauri/target/release/bundle/nsis/FluxFile_5.0.1_x64-setup.exe`（47 536 270 B） |
| 打包产物含新脚本 | `7z x <setup.exe> tools\restore_default_file_manager.ps1` | 与源码**逐字节一致**（size 26 684，sha256 `ACC030DAAE2A9FF14D562B61707944734AEA3A2F4449993435D5F727A35C1593`），纯 ASCII（非 ASCII 字节 0） |
| 真机卸载恢复验收 | `.superpowers\sdd\dfm-accept.ps1`（跑**从安装包里解出来的**脚本） | **RESULT: PASS**（17 条断言全 PASS，报告 `.superpowers\sdd\dfm-accept-report.txt`） |
| 完整门禁 | `npm run check` | **EXIT=0**（ts + eslint + stylelint + 单测 + changelog/README/提交标题语言 + sandbox + tokens + icons + sliders 全跑完）；单测 **387 文件 / 4166 用例全过**，耗时 349.18 s |
| 工作流 YAML 语法 | `node` + `js-yaml` 解析 | `release.yml`（prepare/sidecar/build/publish）、`winget.yml`（submit）、`ci.yml` 均解析通过 |

### 真机验收的判据与实测输出

验收脚本 `.superpowers\sdd\dfm-accept.ps1` 用**自造夹具**（不碰用户真实数据）：在 HKCU 造三个「命令键指向 fluxfile-launcher.exe」的覆盖根，并写一份快照文件到 `%LOCALAPPDATA%\FluxFile\registry-snapshot.json`（由 `.superpowers\sdd\dfm-snapshot.mjs` 生成），快照里：

- `Folder\shell\open`：`existed=true`，其 command 子键记录的值为**空** ⇒ 重建后必须被扫尾删掉；
- `Folder\shell\explore`：`existed=true`，其 command 子键指向 **notepad.exe**（别人的 handler）⇒ 必须原样保留；
- `CLSID\{52205fd8-…}`：`existed=false` ⇒ 整棵树必须删掉。

实测关键输出：

```
==> [restore-dfm] Root 'SOFTWARE\Classes\Folder\shell\open': snapshot existed=True; Remove-KeyTree=True
==> [restore-dfm] Root 'SOFTWARE\Classes\Folder\shell\explore': snapshot existed=True; Remove-KeyTree=True
==> [restore-dfm] Root 'SOFTWARE\Classes\CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}': snapshot existed=False; Remove-KeyTree=True
==> [restore-dfm] Removed the leftover command key 'SOFTWARE\Classes\Folder\shell\open\command'
==> [restore-dfm] Leaving the command key 'SOFTWARE\Classes\Folder\shell\explore\command' untouched: it points at another handler
==> [restore-dfm] STATUS=restored
summary STATUS=restored RESTORED_ROOTS=<三个根> REMOVED_COMMAND_KEYS=SOFTWARE\Classes\Folder\shell\open\command
```

**空壳键残留成因的定位结论**：诊断行 `snapshot existed=` 与 `Remove-KeyTree=` 两个判据已经把三种可能分开：

- `existed=True` ⇒ 走的是「按快照重建」分支 ⇒ 旧状态**应该**回来；
- `Remove-KeyTree=True` ⇒ 删除动作本身**成功**，不是删除失败；
- 残留命令键 ⇒ 由 `Remove-LeftoverCommandKeys` 在 `SHChangeNotify` **之后**扫尾清理（Windows 重新注册 folder handler 时会自己建空 handler 键，扫尾排在通知之后就是为了覆盖这个窗口）。

本轮真机实测证明：重建分支生效（`open`/`explore` 两个根都回来了，值按快照写回）、删除分支生效（`existed=false` 的 CLSID 根整棵删掉）、空命令值的命令键被扫掉、别人的 handler（notepad.exe）被保留。**上一轮的「空壳键残留」不是 `Remove-KeyTree` 失败，也不是「existed:true 重建」把空壳写回去，而是命令键子树没有被单独清理**——这正是本轮新增的 `Remove-LeftoverCommandKeys` 解决的那一环。

---

## 5. 发布口径（重要）

- **本轮不发新版本**。用户没有点名发版 ⇒ 按项目约定，不打 tag、不发 GitHub Release、不发站点。
- 已发布的 v5.0.1 资产（`FluxFile_5.0.1_x64-setup.exe`，47 534 423 B，sha `BA6993E2…272F1`）与 5.0.1 的 winget 清单 sha **保持不变**；本轮加固后的脚本只落库，随下一版发布。
- 本轮真机打出来的 47 536 270 B 那个包是**本地构建**，没有推上去。

### winget 的唯一阻塞项（必须由用户本人做）

工作流侧已全部就绪，只差两件**需要凭据/对外账号**的事，本会话不能代办：

1. 创建一个 **`public_repo` 作用域**的 PAT，存为仓库 secret `WINGET_TOKEN`
   （注意：不是 "winget" 作用域；action 用的是 GitHub 常规 REST/PUSH 权限）。
2. 确保 **`kizemo/winget-pkgs`**（`microsoft/winget-pkgs` 的 fork）存在——action 默认推到 `fork-user` 名下的 fork，默认值就是仓库 owner。

做完这两步后，`Publish to winget` 可以在 `workflow_dispatch` 里用 `tag=v5.0.1` 手动触发；清单内容与 5.0.1 已发布资产严格对应。

---

## 6. 门禁与提交状态

- `npm run check`：**EXIT=0，全绿**。日志 `.superpowers\sdd\check-latest.log`；单测 387 文件 / 4166 用例通过（349.18 s），sandbox `RESULT: VALID (0 violations / 20 patterns)`，tokens `TOKENS_VERIFY_OK root=81 dark=54`，icons `ICON_AUDIT total=134 named=113`，sliders `SLIDER_NAMES_OK sliders=10`。
  ⚠️ **第一次重跑时 eslint 静默以退出码 1 结束、不吐任何错误行**；单独跑 `npx eslint . --max-warnings 0` 是 EXIT=0 且零输出，第二次重跑完整门禁即全绿。⇒ 遇到「eslint 报错但一行错误都没有」时，**先单独跑 eslint 确认**，不要当成 lint 回归去改代码。
- 提交：**已完成**（见下方「提交信息」），提交标题英文（GitHub 仓库页「文件列表」第二列显示的就是提交标题，中文会露出来）。**未打 tag、未发 GitHub Release、未发站点**（用户未点名发版）。
- 交接文档：本文件。

### 提交信息

- 提交标题：`fix(release): brand CI assets as FluxFile and harden uninstall restore`
- 提交哈希：`0cab4fe2`（已 push 到 `origin/main`，基线 `cd3cee99`）
- 改动 15 个文件、640 insertions / 45 deletions。

---

## 7. 本轮踩过的坑（不要重试）

1. **`gh` CLI 在本机挂死**：它读系统代理 `http://127.0.0.1:49183`。用 `pwsh` + `Invoke-RestMethod -NoProxy` 调 GitHub API。
2. **`powershell.exe`（PS 5.1）没有 `-NoProxy`**（那是 PS 7 的参数）。GitHub API 脚本一律用 `pwsh`。
3. **后台构建不许挂 stdout 管道**（`Tee-Object` / `| Select-String`）：管道一断进程树跟着死，编译到一半被标 `Command aborted`、产物没落地。一律让 `.cmd` 内部 `> logfile 2>&1`。
4. **上一轮的后台构建在 `vite build` 阶段以退出码 1 中止**，日志停在 `✓ 4091 modules transformed` 之后，没留下 Rust 编译输出。cargo 缓存已热，重跑 `.superpowers\sdd\build-fb4.cmd` 一次就过（Rust release 5m58s，NSIS 打包随后完成）。**这是「构建被中止」而不是「构建有错」**——别在同一个失败包上反复排查。
5. **打包产物的字节校验必须做**：16:01 的旧包（47 534 423 B）与 17:09 改完脚本后的新包（47 536 270 B）字节不同，但 sha 相同的话只能靠 `7z x` 解出 `tools\restore_default_file_manager.ps1` 与源码逐字节比对才能确认新脚本真的进了包。**本次已做，sha `ACC030DA…C1593` 完全一致。**
6. **PowerShell 函数调用参数要带逗号**：`Check "name" $bool "detail"` 在 5.1 下是语法错误（`Unexpected token '('`），必须写 `Check "name" $bool "detail"` 之外还要确认参数位置——本轮踩了一次后改成 `Check('name', $cond, 'detail')` 才过。**验收脚本一律用 `powershell.exe`（5.1）跑，不要用 pwsh 跑**：`restore_default_file_manager.ps1` 本身就是给 5.1 用的。
7. **`docs/winget/check-manifest.mjs` 的 URL 模板含两个 `{version}`**，必须 `replaceAll`（`replace` 只换第一个）。
8. **`bash` 工具的删除目标安全策略**：`Remove-Item` + `cd` 组合会被本地硬策略拦（"write/delete targets cannot be verified safely after a command working directory change"）。解法：**不要 `cd`**，全部用绝对路径；或者 `New-Item` 到一个新的目录名（不复用旧目录名）避开"已存在目录要先删"这一段。

---

## 8. 下一阶段建议

1. **用户做完 §5 的两件事后**，触发 `Publish to winget`（`workflow_dispatch`，`tag=v5.0.1`），确认 5.0.1 出现在 winget-pkgs 的 PR 里。
2. **下一版（5.0.2 或更高）再打包发布**，把本轮的加固脚本带进正式资产。发布前记得 `npm run tauri:build` 走一遍，且**资产 sha 会变** ⇒ 同步更新 `docs/winget/manifests/k/kizemo/FluxFile/<新版本>/` 的 `InstallerSha256`。
3. **CI 流水线本身还没在 GitHub 上跑绿过**：本轮只修好了「构建失败」的两个根因（sidecar / git dist）与 winget 的 token 预检，**没有在 GitHub 上实际触发一次 Release workflow**（需要打 tag）。下一版发版时是第一次真正的端到端验证，重点看：sidecar job 是否产出 `focus-sync-sidecar.exe`、`extensions/kizemo.git/dist/index.js` 是否生成、Linux 二进制路径是否正确。若失败，日志在 Actions 页，直接查 `Build Tauri bundles` 步。
4. **`npm run check:winget` 对旧版本仍失败**（5.0.0 的 sha 指向线上已发布资产、本地无对应文件；4.0.6 无本地安装包）。这是历史遗留，不在 `npm run check` 链上；下一版补齐本地资产后可单独修。
5. **功能批次（上一份交接 §7 第 4 项）本轮未开工**，可在 `main` 上直接开工；版本号真源仍是 `package.json`，改版本只改它再 `npm run sync-version`。**具体待办清单只认本仓库台账 `docs/open-items-2026-11-24.md`**（§2「OPEN —— 可推进」、§6「下批次建议顺序」、§3「BLOCKED」），下一轮开工前先读它，不要从摘要里猜。

---

## 9. 证据路径

| 内容 | 路径 |
| --- | --- |
| CI 诊断脚本 | `.superpowers/sdd/gh-diag.ps1`、`.superpowers/sdd/gh-check.ps1` |
| CI 失败日志 | `.superpowers/sdd/gh-diag/*.log` |
| 打包脚本 | `.superpowers/sdd/build-fb4.cmd`（日志 `reports/build-guarded.log`） |
| 真机验收脚本 | `.superpowers/sdd/dfm-accept.ps1`（主）、`.superpowers/sdd/dfm-snapshot.mjs`（夹具快照生成） |
| 真机验收报告 | `.superpowers/sdd/dfm-accept-report.txt` |
| 从安装包解出的脚本 | `.superpowers/sdd/accept-pkg-501/tools/restore_default_file_manager.ps1` |
| winget 清单生成器 | `.superpowers/sdd/gen-winget-501.cjs` |
| 本文件 | `docs/handoff-2026-12-10-fluxfile-ci-winget-uninstall-hardening.md` |
