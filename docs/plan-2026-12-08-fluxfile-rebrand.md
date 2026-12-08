# FluxFile 更名实施计划（Alpha File Manager → FluxFile）

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
>
> 本文件是**自足文档**：执行会话不需要回读任何历史会话或外部交接卡。读完本文即可开工。

**Goal:** 把 Alpha File Manager（仓库内代号 `sigma-file-manager`）整体更名为 FluxFile，仓库迁移到 `F:\soft\00selfmade\FluxFile`，同步更新 GitHub 项目名/简介/图标、站点路径、升级检测路径、安装路径，实现旧版（4.0.6）就地升级与个人资料自动迁移，并让新目录内的接力链能自举推进。

**Architecture:** 三段式改造。①**标识层**：Tauri `identifier`、产品名、可执行文件名、安装目录名、站点路径、升级检测常量、winget/GitHub 元数据统一改为 FluxFile，旧值全部下沉为 `legacy_paths.rs` 里的只读 legacy 常量。②**兼容层**：NSIS 安装器加一段「跨品牌升级补丁」——在调用旧卸载器**之前**把旧 `%APPDATA%`/`%LOCALAPPDATA%` 数据备份到 `$TEMP`，卸载旧版、安装新版后，由 Rust 侧 `data_migration` 模块在首次启动时把 legacy 数据复制进新目录（复制而非移动，旧目录保留可回退）。③**分发层**：站点新旧路径并存（旧路径 manifest 指向新安装包，让 4.0.6 用户也能升级），GitHub 仓库改名（GitHub 自动重定向旧链接），winget 清单换标识符。

**Tech Stack:** Tauri 2.11（Rust 2021 + React/TypeScript 前端）、NSIS（vendored 模板 `src-tauri/installer/installer.nsi` + `hooks.nsh`）、Node 18+ 脚本（`scripts/release-publish.mjs`、`scripts/sync-version.js`）、GitHub Actions、winget-pkgs、Python 3 + SFTP（站点上传）。

---

## Global Constraints

以下约束对**所有任务**生效，任何任务都不得违反：

1. **输出语言**：面向用户的文本、计划/交接文档一律简体中文；仓库根 `README.md`（英文版）**严禁出现中文**（`npm run verify:readme`）；根 `CHANGELOG.md` **严禁出现中文**（`npm run verify:changelog-language`）；Git 提交标题**必须英文**（`npm run verify:commit-subject-language`）。
2. **门禁**：一条命令 `npm run check`（ts + lint + 单测 + changelog + readme + 语言 + 沙箱）必须全绿才算一个任务完成。
3. **Rust 测试**：`cargo test --lib` 必须在 `src-tauri/` 目录下执行（不是仓库根）。
4. **打包**：真机验收只认 `npm run tauri:build` 的产物；本仓库**只允许**用 `.superpowers/sdd/build-fb4.cmd` 打包（纯 ASCII、内部锁 Rust 1.90、内部重定向日志、判 `BUILD_EXIT=` 而不是退出码）。`tauri dev` 的界面结论一律作废。
5. **打包前置**：打包前先 `taskkill /F /T /IM alpha-file-manager.exe`（改名后为 `fluxfile.exe`），确认旧进程已死再打。
6. **改图标**：必须改 SVG/母版并跑 `npm run tauri:gen-icons` 重生成 `src-tauri/icons/`，**禁止手绘/手改 PNG**。注意 `logo-32x32.png` 实际是 64×64 画布。
7. **发版元数据先于打包**：Tauri 会先跑 `vite build`，所以版本号、manifest、站点元数据必须在启动打包**之前**写完。
8. **站点上传顺序**：**先传安装包，最后翻 version.json**；改单个文件用 `--only`（`scripts/release/upload-one.py`），全量 SFTP 重传会中途截断且远端半截文件仍返回 200。
9. **接力**：必须走 `docs/relay/start-relay.ps1` 启动器，**禁止手写 `session_create`**；起环只传 `workspace_dir`，且它必须与宿主 `project_list` 中某行**逐字相等**（反斜杠绝对路径），**禁止传 `project`**。退出码契约：0 成功 / 2 工作区非法 / 3 已有链在跑 / 4 锁拿不到。
10. **跨项目隔离**：严禁读取 `maintenance\task-state\LATEST.md` 等其它项目的交接卡；结论一律写进本仓库 `docs/`。
11. **浏览器调试**：一律用 Edge，不用 Chrome。
12. **调用预算**：单轮工具调用 ≤ 10 次；超过 20 次立刻停止试探，改为一次取齐。中间产物一律落文件，对话里只留「路径 + 结论」。
13. **提交粒度**：每个 Task 结束时提交一次，提交标题英文（例：`feat: rebrand to FluxFile`）。
14. **破坏性操作**：删除/覆盖用户数据、付费、对外发布三类动作必须先取得用户明确授权；其余按本计划直接执行。

---

## 0. 事实基线与口径纠正（2026-12-08 勘察确认）

执行前请核对以下事实是否仍成立；凡与本节冲突的，以**盘上实测**为准并在本文件里就地订正。

| 项 | 事实 |
| --- | --- |
| 真实仓库根 | `F:\soft\00selfmade\filemanager\sigma-file-manager`（是 git 仓库）；外层 `F:\soft\00selfmade\filemanager` 只是父目录，不是仓库 |
| 目标目录 | `F:\soft\00selfmade\FluxFile` 已存在且为空（本计划文件写入后为 `docs/plan-2026-12-08-fluxfile-rebrand.md`） |
| 域名口径 | 用户口中的「aie.fun」**不解析**；真实站点是 `https://www.aiec.fun`。本计划一律按 `aiec.fun` 写 |
| 站点现状 | `https://www.aiec.fun/alpha-file-manager/version.json` → **200**（旧路径必须保留）；`https://www.aiec.fun/fluxfile/version.json` → **404**（新路径待建） |
| 站点源目录 | `E:\办公文件\L1网站\alpha-file-manager\`（含 `index.html`/`download.php`/`.htaccess`/`version.json`/40+ 安装包/`_upload_alpha_files.py`） |
| GitHub | `origin` = `kizemo/alpha-file-manager`（fork），`upstream` = `aleksey-hoffman/sigma-file-manager`（上游，改名**不涉及**） |
| 版本 | `package.json` = `4.0.6`（`scripts/sync-version.js` 会同步到 3 个 `Cargo.toml`） |
| 品牌字符串规模 | `alpha-file-manager` / `Alpha File Manager` 合计 **3941 处 / 467 文件**（含 `AGENTS.md` 27、`CHANGELOG.md` 34、`README.md` 39、17 个语言包各 7–8 处） |
| 升级检测常量 | `src-tauri/src/app_updater.rs`：`UPDATE_MANIFEST_URL` L22、`GITHUB_RELEASES_API_URL` L26、`GITHUB_RELEASES_PAGE_URL` L30、`SOURCE_SITE` L32、`USER_AGENT` L35 |
| 下载白名单 | `validate_download_url` 已允许 `aiec.fun` / `www.aiec.fun` / `github.com` / `*.github.com` / `*.githubusercontent.com` —— **无需改动** |
| 旧版可升级性 | 4.0.6 的 updater 只要求资产名是 `.exe` 且含 `setup`/`nsis` ⇒ 新资产名 `FluxFile_5.0.0_x64-setup.exe` **能被旧版识别** |
| 安装器数据删除 | `installer.nsi` L960–974：仅当「删除应用数据」复选框勾选 **且** 非更新模式时，才 `RmDir /r "$APPDATA\${BUNDLEID}"` 与 `RmDir /r "$LOCALAPPDATA\${BUNDLEID}"` ⇒ **跨品牌升级时必须主动备份**，不能指望旧卸载器保留数据 |
| 注册表键 | `UNINSTKEY` = `Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCTNAME}`（旧值 `...\Uninstall\Alpha File Manager`）；`MANUPRODUCTKEY` = `Software\kizemo\${PRODUCTNAME}`（旧值 `Software\kizemo\Alpha File Manager`） |
| 安装目录 | `perMachine` ⇒ `C:\Program Files\<PRODUCTNAME>`；改名后新目录为 `C:\Program Files\FluxFile` |
| 旧二进制名 | Cargo `[package] name = "alpha-file-manager"` ⇒ 主 exe `alpha-file-manager.exe`；另有 `sigma-file-manager-launcher.exe`（默认文件管理器启动器）与 MSIX 别名 `sigma-file-manager.exe`（**WindowsApps 应用执行别名，属外部契约**） |
| 数据目录 | `src-tauri/src/app_dirs.rs` 全走 Tauri path resolver ⇒ Windows 下 `%APPDATA%\com.sigma-file-manager.app` 与 `%LOCALAPPDATA%\com.sigma-file-manager.app`；另有硬编码 legacy 目录 `src-tauri/src/batch_rename/history.rs` L77、`src-tauri/src/startup_probe.rs` L49、`src-tauri/src/system_icons.rs` L40 |

---

## 1. 裁决表（本计划采用的默认方案）

以下 10 条是本次更名必须正面处理的冲突点。**C1–C8 已按用户需求定稿**，执行时直接照做；若与用户后续明确指示冲突，以用户指示为准并在 `docs/` 留一条裁决记录。

| 编号 | 冲突点 | 裁决 | 理由 |
| --- | --- | --- | --- |
| C1 | Tauri `identifier` 属 AGENTS.md 受保护常量，但不改就无法把个人资料迁到新目录 | **改为 `com.fluxfile.app`**；旧值降级为 `legacy_paths.rs` 里的只读 legacy 常量，只用于「读旧目录 / 迁移」，不得用于新写入 | 用户明确要求「升级后个人资料自动迁移」；identifier 不变则新目录名仍带旧品牌，迁移无意义 |
| C2 | 迁移时是否删除旧数据目录 | **只复制、不移动**，旧目录原地保留；新目录写迁移标记 `migration-v1.json` | 可回退。旧目录清理由用户在验收通过后手动执行（写进验收清单，不代劳） |
| C3 | 可执行文件名 | 主 exe `alpha-file-manager.exe` → **`fluxfile.exe`**；启动器 `sigma-file-manager-launcher.exe` → **`fluxfile-launcher.exe`**；**MSIX 应用执行别名 `sigma-file-manager.exe` 保持不变** | 别名是 Windows 商店侧契约，改了会打断已安装的商店版；主 exe 与启动器是自有产物，改名只影响本仓内引用 |
| C4 | 版本号 | `4.0.6` → **`5.0.0`** | 品牌 + 安装目录 + identifier 全变，属 breaking |
| C5 | 站点路径 | **新旧并存**：新建 `https://www.aiec.fun/fluxfile/`（当前 404）为主路径；`https://www.aiec.fun/alpha-file-manager/` 保留为兼容路径，其 `version.json` 继续指向新安装包 | 4.0.6 及更早用户只会读旧路径，删旧路径 = 断掉老用户的升级通道 |
| C6 | 旧版升级兼容 | **靠旧 manifest 指新安装包**（旧路径 `version.json` 的 `platforms['windows-x86_64'].url` 改成新安装包 URL）+ **新安装器加跨品牌卸载补丁** | 二者缺一不可：前者让老版本「看得见」新版本，后者让新安装器能正确清掉旧安装 |
| C7 | GitHub 仓库改名 | `gh repo rename FluxFile --repo kizemo/alpha-file-manager`（GitHub 自动重定向旧链接），`origin` URL 同步改，简介改为 FluxFile 口径 | 改名不动 fork 关系，`upstream` 不动 |
| C8 | winget 标识 | `kizemo.AlphaFileManager` → **`kizemo.FluxFile`**，清单目录 `docs/winget/manifests/k/kizemo/AlphaFileManager/` → `.../FluxFile/5.0.0/` | winget 包标识变更等于新包，符合 breaking 版本策略 |
| C9 | AGENTS.md 铁律「品牌名固定 Alpha File Manager，命名与图标已全部锁定，不再讨论」 | **显式改写**为 FluxFile，并把「受保护常量」清单收敛为：mDNS 服务名（不变）+ `legacy_paths.rs` 内的旧值（只读） | 旧铁律与本次任务直接冲突，不改写会让后续会话按旧锁执行 |
| C10 | 内部标识符（NSIS `Var`/函数名、Rust crate lib 名 `sigma_file_manager_lib`、测试夹具） | **统一改名**（`sigma_file_manager_lib` → `fluxfile_lib`，`Alpha*` 前缀钩子 → `Flux*`），但**保留白名单**见 §2.3 | 品牌一致是用户明确诉求；机械替换 + 门禁兜底风险可控 |

---

## 2. 文件结构总览

### 2.1 新建文件

| 路径 | 职责 |
| --- | --- |
| `src-tauri/src/legacy_paths.rs` | 旧品牌只读常量集合（旧 identifier / 旧产品名 / 旧卸载注册表键 / 旧安装目录名 / 旧二进制名 / 旧 mDNS 服务名） |
| `src-tauri/src/data_migration.rs` | 首次启动时把 legacy 数据目录复制进新目录；迁移标记读写；结果结构体 |
| `src-tauri/src/tests/` 目录内 `data_migration` 相关测试（若仓库测试习惯为模块内 `#[cfg(test)] mod tests`，则放在 `data_migration.rs` 文件尾部，**二选一，不要两处都放**） | 迁移逻辑的可判别性测试 |
| `src-tauri/installer/__tests__/fluxfile-cross-brand.test.ts` | 跨品牌升级补丁的静态断言（补丁必须在调用旧卸载器之前） |
| `E:\办公文件\L1网站\fluxfile\` | 新站点目录（镜像旧目录结构，不含安装包） |
| `docs/winget/manifests/k/kizemo/FluxFile/5.0.0/` | 新 winget 清单 4 个 yaml |

### 2.2 主要修改文件

| 路径 | 改什么 |
| --- | --- |
| `src-tauri/tauri.conf.json` | `productName`、`identifier`、三个窗口 `title` |
| `src-tauri/Cargo.toml` | `[package] name`、`[lib] name`、`version` |
| `src-tauri/default-file-manager-common/Cargo.toml`、`src-tauri/default-file-manager-launcher/Cargo.toml` | `version`（由 sync-version.js 同步） |
| `package.json` | `name`、`version`、`description`、`homepage`、`repository` |
| `src-tauri/src/app_updater.rs` | 3 个 URL 常量 + `USER_AGENT` |
| `src-tauri/src/lib.rs` | 新增 `mod legacy_paths;`、`mod data_migration;`；在 `run()` 启动早期调用迁移 |
| `src-tauri/src/main.rs` | `use fluxfile_lib::...` |
| `src-tauri/src/windows_installation.rs` | 启动器名、别名注释文案 |
| `src-tauri/src/batch_rename/history.rs`、`src-tauri/src/startup_probe.rs`、`src-tauri/src/system_icons.rs`、`src-tauri/src/orphan_webview.rs` | legacy 目录引用改用 `legacy_paths::LEGACY_IDENTIFIER` |
| `src-tauri/src/default_file_manager/*` | 文案与常量 |
| `src-tauri/installer/installer.nsi` | 跨品牌升级补丁 + 备份 + 旧键清理 |
| `src-tauri/installer/hooks.nsh` | 备份 hook（`Flux*` 前缀）、变量改名 |
| `src-tauri/installer/__tests__/nsis-template-patch.test.ts` | 保留原断言，新增跨品牌断言指向新测试文件 |
| `scripts/release-publish.mjs` | `AFM_SITE_DIR`/`AFM_SITE_URL`/`siteFileName()`/双写逻辑 |
| `scripts/release/upload-one.py` | 默认站点路径参数 |
| `scripts/sync-version.js` | 三个 Cargo.toml 路径不变（文件名不变），无需改 |
| `.github/workflows/ci.yml` | 硬编码 `alpha-file-manager.exe` → `fluxfile.exe`（L135/L141 附近） |
| `.github/workflows/winget.yml` | `identifier: kizemo.AlphaFileManager` → `kizemo.FluxFile`（L38 附近） |
| `.github/workflows/release.yml`、`msix.yml`、`sign-windows.yml` | 品牌串与产物名 |
| `flatpak/com.sigma-file-manager.app.metainfo.xml` | 改名 `flatpak/com.fluxfile.app.metainfo.xml` + 内容 |
| `index.html`、`public/startup-recovery.js` | 品牌串 |
| `src/localization/messages/*.json`（17 个语言包） | 品牌串（每包 7–8 处） |
| `README.md`、`README.zh-CN.md`、`NOTICE.md` | 品牌/仓库/站点链接 |
| `CHANGELOG.md` | **新增 5.0.0 条目**（历史条目不改） |
| `AGENTS.md` | C9 铁律改写 + 旧路径引用 |
| `docs/relay.json` | `workspace_dir`/`host_workspace_dir`/`status`/`max_stages`/`chain_id` |
| `docs/relay/*.ps1`、`docs/AGENT-RELAY.md`、`docs/RELAY-ADAPTATION.md` | 旧路径引用 |
| `src/assets/icons/logo-1024x1024.png`、`logo-1024x1024-dark.png` | 由 `FluxFile图标.png` 降采样生成 |
| `src-tauri/icons/**` | 由 `npm run tauri:gen-icons` 重新生成（**产物目录，不手改**） |
| `extensions/kizemo.git/**`、`extensions/kizemo.focus-sync/**` | 品牌文案（扩展 id `kizemo.git`/`kizemo.focus-sync` **不改**） |

### 2.3 替换白名单（**不得**被批量替换改写）

- `https://github.com/aleksey-hoffman/sigma-file-manager.git`（上游 remote）
- `docs/` 与 `CHANGELOG.md` 里的**历史记录**（历史事实不改写）；例外：`CHANGELOG.md` 顶部新增 5.0.0 条目、`docs/` 里的「当前口径」文档（AGENTS.md、README、relay 协议、handoff）必须更新
- mDNS 服务名（AGENTS.md §0.2 铁律，**保持上游不变**）
- `legacy_paths.rs` 中的所有 legacy 常量值本身（否则迁移会找错源）
- `src-tauri/installer/__tests__/` 里断言旧行为的**历史**用例，只允许新增不改旧
- `src-tauri/patches/**`、`src-tauri/gen/**`（上游生成物，除 `gen/windows/bundle.config.json` 的别名项需复核）

---

## 3. 任务清单

### Task 1: 基线快照与工作树收口

**Files:**
- Modify: `F:\soft\00selfmade\filemanager\sigma-file-manager` （工作树整体）
- Create: `docs/plan-2026-12-08-fluxfile-rebrand.md` 的执行记录段落（追加，不覆盖）

**Interfaces:**
- Consumes: 无
- Produces: 一个**干净**的 git 工作树（`git status --porcelain` 为空）+ 基线标签 `pre-fluxfile-rebrand` + 一条记录基线门禁数字的 `docs/` 文件

- [ ] **Step 1: 记录基线状态（写文件，不刷屏）**

```powershell
$ErrorActionPreference='Stop'
$root='F:\soft\00selfmade\filemanager\sigma-file-manager'
$out = Join-Path $root 'docs\rebrand-baseline-2026-12-08.md'
$remotes = git -C $root remote -v
$branches = git -C $root branch -vv
$status  = git -C $root status --porcelain=v1 -uall
$log     = git -C $root log --oneline -5
@(
 "# Rebrand baseline (pre-FluxFile)",
 "",
 "- captured: 2026-12-08",
 "- HEAD: $(git -C $root rev-parse HEAD)",
 "",
 "## remotes", '```', $remotes, '```',
 "## branches", '```', $branches, '```',
 "## status (porcelain -uall)", '```', $status, '```',
 "## last 5 commits", '```', $log, '```'
) | Set-Content -Path $out -Encoding UTF8
Write-Host "WROTE $out"
```

Expected: `docs\rebrand-baseline-2026-12-08.md` 生成，文件里含完整 status。

- [ ] **Step 2: 提交所有当前未提交改动（含未跟踪文件）**

```powershell
$root='F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $root add -A
git -C $root commit -m "chore: snapshot working tree before FluxFile rebrand"
```

Expected: 提交成功，`git status --porcelain` 输出为空。

- [ ] **Step 3: 打基线标签**

```powershell
$root='F:\soft\00selfmade\filemanager\sigma-file-manager'
git -C $root tag -f pre-fluxfile-rebrand
git -C $root rev-parse pre-fluxfile-rebrand
```

Expected: 输出一个 40 位 sha。

- [ ] **Step 4: 跑一次基线门禁，把数字写进基线文件**

```powershell
$root='F:\soft\00selfmade\filemanager\sigma-file-manager'
Push-Location $root
npm run check 2>&1 | Tee-Object -FilePath "$root\reports\rebrand-baseline-check.log"
$code=$LASTEXITCODE
Pop-Location
Add-Content -Path "$root\docs\rebrand-baseline-2026-12-08.md" -Value "`n## baseline npm run check exit code: $code"
```

Expected: 记录真实退出码（**照抄数字，不要写「通过」这种话**）。若基线就不绿，把失败项写进基线文件并在最终报告里说明——那是**迁移前就存在**的问题，不算本次改动引入。

- [ ] **Step 5: 提交基线记录**

```powershell
git -C $root add docs/rebrand-baseline-2026-12-08.md
git -C $root commit -m "docs: record pre-rebrand baseline"
```

---

### Task 2: 仓库迁移到 `F:\soft\00selfmade\FluxFile`

**Files:**
- Move: `F:\soft\00selfmade\filemanager\sigma-file-manager` → `F:\soft\00selfmade\FluxFile`
- Create: `F:\soft\00selfmade\FluxFile\docs\`（已存在，含本计划文件）

**Interfaces:**
- Consumes: Task 1 产出的干净工作树
- Produces: 位于 `F:\soft\00selfmade\FluxFile` 的 git 仓库（HEAD 与 `pre-fluxfile-rebrand` 一致），旧路径**保留为可回退副本**

- [ ] **Step 1: 量一下旧目录体积（决定搬运策略）**

```powershell
$root='F:\soft\00selfmade\filemanager\sigma-file-manager'
$sum = (Get-ChildItem $root -Recurse -Force -File -ErrorAction SilentlyContinue |
        Measure-Object -Property Length -Sum).Sum
"repo total bytes: $sum"
```

Expected: 一个具体字节数（`node_modules`/`target` 可能占绝大部分）。

- [ ] **Step 2: 用 robocopy 复制（排除可重建的重型目录，保留 `.git`）**

```powershell
$src='F:\soft\00selfmade\filemanager\sigma-file-manager'
$dst='F:\soft\00selfmade\FluxFile'
robocopy $src $dst /E /COPY:DAT /DCOPY:DAT /R:1 /W:1 /XD node_modules target release dist .cache /XF *.log
if ($LASTEXITCODE -ge 8) { throw "robocopy failed with code $LASTEXITCODE" }
```

Expected: 退出码 < 8（0–7 都算成功）。`node_modules`/`target`/`release`/`dist` **不搬**，在新路径重建。

- [ ] **Step 3: 校验新仓库一致性**

```powershell
$src='F:\soft\00selfmade\filemanager\sigma-file-manager'
$dst='F:\soft\00selfmade\FluxFile'
"src HEAD: " + (git -C $src rev-parse HEAD)
"dst HEAD: " + (git -C $dst rev-parse HEAD)
git -C $dst status --porcelain=v1 -uall
git -C $dst tag --list
```

Expected: 两个 HEAD 相同；`git status` **为空**（说明 `.git` 搬运完整）；`pre-fluxfile-rebrand` 标签存在。

- [ ] **Step 4: 旧目录改名保留为回退副本（不要删）**

```powershell
$src='F:\soft\00selfmade\filemanager\sigma-file-manager'
$bak='F:\soft\00selfmade\filemanager\sigma-file-manager.pre-fluxfile'
if (Test-Path $bak) { throw "backup already exists: $bak" }
Rename-Item -LiteralPath $src -NewName 'sigma-file-manager.pre-fluxfile'
Test-Path 'F:\soft\00selfmade\filemanager\sigma-file-manager.pre-fluxfile'
```

Expected: `True`。**旧目录不删除**，直到 Task 11 真机验收全绿且用户确认。

- [ ] **Step 5: 在新路径重建依赖并跑一次门禁**

```powershell
$dst='F:\soft\00selfmade\FluxFile'
Push-Location $dst
npm ci
npm run check 2>&1 | Tee-Object "$dst\reports\rebrand-postmove-check.log"
$code=$LASTEXITCODE
Pop-Location
"post-move check exit: $code"
```

Expected: 与 Task 1 Step 4 的基线退出码一致（若 `cargo test --lib` 需要 `src-tauri` 目录，单独跑）：

```powershell
Push-Location "$dst\src-tauri"; cargo test --lib; $c=$LASTEXITCODE; Pop-Location; "cargo test exit: $c"
```

- [ ] **Step 6: 把「仓库根已变更」写进 AGENTS.md 的路径引用（此步只改路径，不改品牌）**

```powershell
$dst='F:\soft\00selfmade\FluxFile'
(Get-Content "$dst\AGENTS.md" -Raw) -replace 'F:\\soft\\00selfmade\\filemanager\\sigma-file-manager','F:\soft\00selfmade\FluxFile' |
  Set-Content "$dst\AGENTS.md" -Encoding UTF8
```

Expected: AGENTS.md 里旧绝对路径出现次数降为 0。

- [ ] **Step 7: 提交**

```powershell
git -C $dst add -A
git -C $dst commit -m "chore: relocate repository to F:/soft/00selfmade/FluxFile"
```

---

### Task 3: 品牌标识常量改造（产品名 / identifier / 语言包 / 站点常量）

**Files:**
- Modify: `src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml`、`src-tauri/src/lib.rs`、`src-tauri/src/main.rs`、`package.json`、`index.html`、`src/localization/messages/*.json`、`src-tauri/src/app_updater.rs`、`src-tauri/src/extensions/http.rs`
- Create: `src-tauri/src/legacy_paths.rs`

**Interfaces:**
- Consumes: Task 2 产出的新路径仓库
- Produces:
  - `legacy_paths::LEGACY_IDENTIFIER: &str = "com.sigma-file-manager.app"`
  - `legacy_paths::LEGACY_PRODUCT_NAME: &str = "Alpha File Manager"`
  - `legacy_paths::LEGACY_UNINSTALL_KEY: &str`（HKLM/HKCU 双份）
  - `legacy_paths::LEGACY_MANU_KEY: &str = r"Software\kizemo\Alpha File Manager"`
  - `legacy_paths::LEGACY_INSTALL_DIR_NAME: &str = "Alpha File Manager"`
  - `legacy_paths::LEGACY_MAIN_BINARY: &str = "alpha-file-manager.exe"`
  - `legacy_paths::LEGACY_MDNS_SERVICE: &str`（值 = 盘上现值，保持不变）

- [ ] **Step 1: 先把 legacy 常量固化到独立文件**

新建 `src-tauri/src/legacy_paths.rs`：

```rust
// SPDX-License-Identifier: GPL-3.0-or-later
// 本文件集中存放**旧品牌**的只读常量。
//
// 规则（AGENTS.md C9）：
//   - 这里的值只允许用于「读旧位置」和「迁移」，绝不允许用于新写入。
//   - 新代码一律不得再出现 "com.sigma-file-manager.app" 这类旧串字面量。
//
// 为什么要单独成文件：identifier 改名后，旧数据目录名、旧卸载注册表键、
// 旧安装目录名、旧二进制名只在这一个文件里出现，删除兼容逻辑时只需删这一个文件。

pub const LEGACY_IDENTIFIER: &str = "com.sigma-file-manager.app";
pub const LEGACY_PRODUCT_NAME: &str = "Alpha File Manager";
pub const LEGACY_UNINSTALL_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Alpha File Manager";
pub const LEGACY_MANU_KEY: &str = r"Software\kizemo\Alpha File Manager";
pub const LEGACY_INSTALL_DIR_NAME: &str = "Alpha File Manager";
pub const LEGACY_MAIN_BINARY: &str = "alpha-file-manager.exe";
pub const LEGACY_LOG_DIR_NAME: &str = "logs";
```

**Step 1b: 找出 mDNS 服务名的盘上真值再补进本文件**

```powershell
$root='F:\soft\00selfmade\FluxFile'
rg -n --hidden -g '!node_modules' -g '!target' -g '!.git' -e '\.local' -e '_sigma' -e 'mdns' "$root\src" "$root\src-tauri\src" | Out-File "$root\reports\mdns-name-search.txt" -Encoding UTF8
```

把命中的服务名（形如 `xxx.local`）填成 `pub const LEGACY_MDNS_SERVICE: &str = "<盘上真值>";`，并在注释里写「AGENTS.md §0.2 受保护常量，改名保持不变」。若确实搜不到 mdns 服务名，则本条常量不写，并在 AGENTS.md 里保留原描述即可——**不要臆造一个值**。

- [ ] **Step 2: 改 `src-tauri/tauri.conf.json`**

```json
{
  "productName": "FluxFile",
  "identifier": "com.fluxfile.app",
  "app": {
    "windows": [
      { "label": "main", "title": "FluxFile", ... },
      { "label": "quick-view", "title": "FluxFile | Quick View", ... },
      { "label": "print-view", "title": "FluxFile | Print", ... }
    ]
  }
}
```

注意：**只改这三个 title 与 productName/identifier**，其余字段（`installMode`、`template`、`installerHooks`、`resources`、`icon`）原样保留。

- [ ] **Step 3: 改 `src-tauri/Cargo.toml` 与 lib 名**

```toml
[package]
name = "fluxfile"
version = "5.0.0"

[lib]
name = "fluxfile_lib"
```

然后全仓替换 crate 引用：

```powershell
$root='F:\soft\00selfmade\FluxFile'
rg -l --hidden -g '!node_modules' -g '!target' -g '!.git' 'sigma_file_manager_lib' "$root" |
  ForEach-Object { (Get-Content $_ -Raw) -replace 'sigma_file_manager_lib','fluxfile_lib' | Set-Content $_ -Encoding UTF8 -NoNewline }
```

以及 `src-tauri/src/main.rs` 的 `use fluxfile_lib::startup_probe;`。

- [ ] **Step 4: 改 `package.json`**

```json
{
  "name": "fluxfile",
  "version": "5.0.0",
  "description": "FluxFile — a fast, keyboard-driven file manager for Windows, macOS and Linux.",
  "homepage": "https://github.com/kizemo/FluxFile#readme",
  "repository": { "type": "git", "url": "git+https://github.com/kizemo/FluxFile.git" }
}
```

`package.json` 的 `name` 变了会影响 npm 脚本里的路径引用吗？本仓脚本均用相对路径，不受影响；但 `npm ci` 需要重新执行一次（lock 文件里 `name` 字段也要改）：

```powershell
$root='F:\soft\00selfmade\FluxFile'
(Get-Content "$root\package-lock.json" -Raw) -replace '"name": "sigma-file-manager"','"name": "fluxfile"' |
  Set-Content "$root\package-lock.json" -Encoding UTF8 -NoNewline
Push-Location $root; npm install --package-lock-only; Pop-Location
```

- [ ] **Step 5: 改升级检测常量（`src-tauri/src/app_updater.rs`）**

```rust
const UPDATE_MANIFEST_URL: &str = "https://www.aiec.fun/fluxfile/version.json";
const GITHUB_RELEASES_API_URL: &str =
    "https://api.github.com/repos/kizemo/FluxFile/releases?per_page=100";
const GITHUB_RELEASES_PAGE_URL: &str = "https://github.com/kizemo/FluxFile/releases";
const SOURCE_SITE: &str = "aiec.fun";
const USER_AGENT: &str = "fluxfile";
```

`validate_download_url` 的白名单**保持不动**（已含 `www.aiec.fun` / `github.com` / `api.github.com` / `*.githubusercontent.com`）。

- [ ] **Step 6: 改语言包与前端品牌串**

```powershell
$root='F:\soft\00selfmade\FluxFile'
$targets = @(
  "$root\src\localization\messages",
  "$root\index.html",
  "$root\public\startup-recovery.js"
)
$files = foreach ($t in $targets) {
  if (Test-Path $t -PathType Container) { Get-ChildItem $t -Recurse -File -Filter *.json }
  else { Get-Item $t }
}
foreach ($f in $files) {
  $c = Get-Content $f.FullName -Raw
  $c = $c -replace 'Alpha File Manager','FluxFile' -replace 'AlphaFileManager','FluxFile' -replace 'alpha-file-manager','fluxfile'
  Set-Content $f.FullName $c -Encoding UTF8 -NoNewline
}
```

- [ ] **Step 7: 把 Rust 里的旧目录字面量换成 legacy 常量**

```powershell
$root='F:\soft\00selfmade\FluxFile\src-tauri\src'
(Get-Content "$root\batch_rename\history.rs" -Raw) -replace '"com\.sigma-file-manager\.app"','crate::legacy_paths::LEGACY_IDENTIFIER' |
  Set-Content "$root\batch_rename\history.rs" -Encoding UTF8 -NoNewline
(Get-Content "$root\startup_probe.rs" -Raw) -replace '"com\.sigma-file-manager\.app"','crate::legacy_paths::LEGACY_IDENTIFIER' |
  Set-Content "$root\startup_probe.rs" -Encoding UTF8 -NoNewline
(Get-Content "$root\system_icons.rs" -Raw) -replace '"com\.sigma-file-manager\.app"','crate::legacy_paths::LEGACY_IDENTIFIER' |
  Set-Content "$root\system_icons.rs" -Encoding UTF8 -NoNewline
(Get-Content "$root\orphan_webview.rs" -Raw) -replace '"com\.sigma-file-manager\.app"','crate::legacy_paths::LEGACY_IDENTIFIER' |
  Set-Content "$root\orphan_webview.rs" -Encoding UTF8 -NoNewline
```

并在 `src-tauri/src/lib.rs` 顶部加 `mod legacy_paths;`（`mod` 声明与现有模块声明放在一起）。

- [ ] **Step 8: 验证替换没有漏网（排除白名单 §2.3）**

```powershell
$root='F:\soft\00selfmade\FluxFile'
rg -n --hidden -g '!node_modules' -g '!target' -g '!.git' -g '!docs/**' -g '!CHANGELOG.md' -g '!src-tauri/src/legacy_paths.rs' `
  -e 'alpha-file-manager' -e 'Alpha File Manager' -e 'AlphaFileManager' -e 'com\.sigma-file-manager\.app' "$root" |
  Out-File "$root\reports\rebrand-leftover-scan.txt" -Encoding UTF8
Get-Content "$root\reports\rebrand-leftover-scan.txt" -TotalCount 60
```

Expected: 输出里剩下的每一处都要能归到 §2.3 白名单（上游 URL、patch/gen 目录、测试历史夹具、扩展 id）。**逐条确认，不允许「大概没事」**。

- [ ] **Step 9: 门禁**

```powershell
Push-Location 'F:\soft\00selfmade\FluxFile'; npm run check; $c=$LASTEXITCODE; Pop-Location; "check exit: $c"
Push-Location 'F:\soft\00selfmade\FluxFile\src-tauri'; cargo test --lib; $c2=$LASTEXITCODE; Pop-Location; "cargo test exit: $c2"
```

Expected: 两者退出码均为 0。

- [ ] **Step 10: 提交**

```powershell
git -C 'F:\soft\00selfmade\FluxFile' add -A
git -C 'F:\soft\00selfmade\FluxFile' commit -m "feat: rebrand core identity to FluxFile"
```

---

### Task 4: 可执行文件名、安装器产物名与默认文件管理器命名

**Files:**
- Modify: `src-tauri/Cargo.toml`（已完成 package rename，此处确认）、`src-tauri/src/windows_installation.rs`、`src-tauri/src/default_file_manager/launcher.rs`、`src-tauri/src/default_file_manager/registry.rs`、`src-tauri/default-file-manager-common/src/**`、`src-tauri/default-file-manager-launcher/src/**`、`.github/workflows/ci.yml`
- Modify: `src-tauri/gen/windows/bundle.config.json`（别名项复核）

**Interfaces:**
- Consumes: Task 3 的 `fluxfile_lib` / `com.fluxfile.app`
- Produces:
  - 主 exe：`fluxfile.exe`（`Cargo.toml` 的 `[package] name = "fluxfile"` 决定）
  - 启动器：`fluxfile-launcher.exe`
  - MSIX 应用执行别名：**保持 `sigma-file-manager.exe`**
  - 默认文件管理器数据目录名：`FluxFile`

- [ ] **Step 1: 改启动器与别名常量**

`src-tauri/src/windows_installation.rs`：

```rust
#[cfg(windows)]
pub const DEFAULT_FILE_MANAGER_LAUNCHER_FILE_NAME: &str = "fluxfile-launcher.exe";

/// MSIX 应用执行别名：**保持旧名不变**。
/// 它是 Windows 商店侧对外发布的契约（WindowsApps\<alias>），
/// 改名会打断已安装的商店版用户的启动与「设为默认」入口。
#[cfg(windows)]
pub const APP_EXECUTION_ALIAS_FILE_NAME: &str = "sigma-file-manager.exe";
```

- [ ] **Step 2: 改默认文件管理器数据目录名**

```powershell
$root='F:\soft\00selfmade\FluxFile\src-tauri'
rg -n -e 'Sigma File Manager' -e 'DEFAULT_FILE_MANAGER_DATA_DIR_NAME' -e 'LEGACY_DEFAULT_FILE_MANAGER_DATA_DIR_NAME' "$root\default-file-manager-common" "$root\src" |
  Out-File 'F:\soft\00selfmade\FluxFile\reports\default-file-manager-names.txt' -Encoding UTF8
Get-Content 'F:\soft\00selfmade\FluxFile\reports\default-file-manager-names.txt' -TotalCount 40
```

按输出把「新目录名」改成 `FluxFile`；`LEGACY_DEFAULT_FILE_MANAGER_DATA_DIR_NAME = "Sigma File Manager"` **保持不变**（那是 legacy 读路径）。

- [ ] **Step 3: 改 CI 里的硬编码 exe 名**

`.github/workflows/ci.yml` L135/L141 附近的 `alpha-file-manager.exe` → `fluxfile.exe`（两处都要改，含 WebView2 调试策略注册表键名）。

- [ ] **Step 4: 复核 MSIX 生成配置**

```powershell
Get-Content 'F:\soft\00selfmade\FluxFile\src-tauri\gen\windows\bundle.config.json' -Raw
```

`appExecutionAliases` 若写的是 `sigma-file-manager.exe`，**保持不变**（与 C3 一致）；其余带品牌名的字段按 FluxFile 改。

- [ ] **Step 5: 门禁 + 提交**

```powershell
Push-Location 'F:\soft\00selfmade\FluxFile'; npm run check; $c=$LASTEXITCODE; Pop-Location; "check exit: $c"
Push-Location 'F:\soft\00selfmade\FluxFile\src-tauri'; cargo test --lib; $c2=$LASTEXITCODE; Pop-Location; "cargo test exit: $c2"
git -C 'F:\soft\00selfmade\FluxFile' add -A
git -C 'F:\soft\00selfmade\FluxFile' commit -m "feat: rename binaries and default file manager assets"
```

---

### Task 5: 个人资料自动迁移模块（Rust 侧）

**Files:**
- Create: `src-tauri/src/data_migration.rs`
- Modify: `src-tauri/src/lib.rs`（`mod data_migration;` + 在 `run()` 早期调用）
- Test: `src-tauri/src/data_migration.rs` 尾部 `#[cfg(test)] mod tests`（若 `Cargo.toml` 的 `[dev-dependencies]` 里没有 `tempfile`，先加 `tempfile = "3"`）

**Interfaces:**
- Consumes: `legacy_paths::LEGACY_IDENTIFIER`、`app_dirs` 现有目录解析
- Produces:
  ```rust
  pub struct MigrationOutcome {
      pub migrated: bool,          // 是否真的执行了复制
      pub sources_used: Vec<PathBuf>, // 实际使用的源目录
      pub targets: Vec<PathBuf>,   // 实际写入的目标目录
      pub skipped_reason: Option<&'static str>,
      pub failures: Vec<String>,
  }
  pub fn legacy_data_dirs() -> Vec<PathBuf>;                    // Roaming + Local 的 legacy 目录
  pub fn backup_data_dirs() -> Vec<PathBuf>;                    // 安装器备份目录（若存在）
  pub fn migrate_legacy_data(pairs: &[(PathBuf, PathBuf)]) -> MigrationOutcome; // (源目录, 目标目录) 配对数组
  pub fn write_marker(target: &Path, outcome: &MigrationOutcome) -> std::io::Result<()>;
  pub fn marker_exists(target: &Path) -> bool;
  ```
  迁移标记文件名固定为 `migration-v1.json`。

- [ ] **Step 1: 写失败测试（先红）**

在 `src-tauri/src/data_migration.rs` 里先写测试骨架：

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn write_file(p: &std::path::Path, rel: &str, body: &str) {
        let f = p.join(rel);
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(&f, body).unwrap();
    }

    #[test]
    fn copies_legacy_tree_into_new_dir() {
        let legacy = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(legacy.path(), "settings.json", "{\"theme\":\"dark\"}");
        write_file(legacy.path(), "user-data/index/0/a.bin", "x");

        let outcome = migrate_legacy_data(&[(legacy.path().to_path_buf(), newdir.path().to_path_buf())]);

        assert!(outcome.migrated);
        assert_eq!(fs::read_to_string(newdir.path().join("settings.json")).unwrap(), "{\"theme\":\"dark\"}");
        assert_eq!(fs::read_to_string(newdir.path().join("user-data/index/0/a.bin")).unwrap(), "x");
    }

    #[test]
    fn skips_when_target_already_populated() {
        let legacy = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(legacy.path(), "settings.json", "old");
        write_file(newdir.path(), "settings.json", "new");

        let outcome = migrate_legacy_data(&[(legacy.path().to_path_buf(), newdir.path().to_path_buf())]);

        assert!(!outcome.migrated);
        assert_eq!(outcome.skipped_reason, Some("target-not-empty"));
        assert_eq!(fs::read_to_string(newdir.path().join("settings.json")).unwrap(), "new");
    }

    #[test]
    fn falls_back_to_backup_when_legacy_was_wiped() {
        let legacy = tempdir().unwrap();   // 旧目录还在，但已被旧卸载器清空
        let backup = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(backup.path(), "settings.json", "from-backup");

        let outcome = migrate_legacy_data(&[
            (legacy.path().to_path_buf(), newdir.path().to_path_buf()),
            (backup.path().to_path_buf(), newdir.path().to_path_buf()),
        ]);

        assert!(outcome.migrated);
        assert_eq!(fs::read_to_string(newdir.path().join("settings.json")).unwrap(), "from-backup");
    }
}
```

- [ ] **Step 2: 跑测试确认失败**

```powershell
Push-Location 'F:\soft\00selfmade\FluxFile\src-tauri'; cargo test --lib data_migration; Pop-Location
```

Expected: 编译失败（`migrate_legacy_data` 未定义 / `tempfile` 未找到）。

- [ ] **Step 3: 写最小实现**

```rust
// SPDX-License-Identifier: GPL-3.0-or-later
//! 旧品牌 → FluxFile 的个人资料迁移。
//!
//! 触发时机：进程启动最早期（在任何读取 app_data_dir 的逻辑之前）。
//! 语义：**只复制，不删除**。旧目录原地保留，便于回退。

use std::fs;
use std::path::{Path, PathBuf};

pub const MIGRATION_MARKER_FILE: &str = "migration-v1.json";

#[derive(Debug, Default, Clone)]
pub struct MigrationOutcome {
    pub migrated: bool,
    pub sources_used: Vec<PathBuf>,
    pub targets: Vec<PathBuf>,
    pub skipped_reason: Option<&'static str>,
    pub failures: Vec<String>,
}

fn dir_has_entries(path: &Path) -> bool {
    fs::read_dir(path).map(|mut it| it.next().is_some()).unwrap_or(false)
}

fn copy_tree(src: &Path, dst: &Path, failures: &mut Vec<String>) {
    let entries = match fs::read_dir(src) {
        Ok(e) => e,
        Err(err) => {
            failures.push(format!("read_dir {}: {}", src.display(), err));
            return;
        }
    };
    for entry in entries.flatten() {
        let from = entry.path();
        let to = dst.join(entry.file_name());
        let kind = match entry.file_type() {
            Ok(k) => k,
            Err(err) => {
                failures.push(format!("file_type {}: {}", from.display(), err));
                continue;
            }
        };
        if kind.is_dir() {
            if let Err(err) = fs::create_dir_all(&to) {
                failures.push(format!("create_dir {}: {}", to.display(), err));
                continue;
            }
            copy_tree(&from, &to, failures);
        } else if kind.is_file() {
            if to.exists() {
                continue; // 目标已存在 → 不覆盖用户新数据
            }
            if let Err(err) = fs::copy(&from, &to) {
                failures.push(format!("copy {} -> {}: {}", from.display(), to.display(), err));
            }
        }
    }
}

pub fn legacy_data_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(roaming) = dirs::data_dir() {
        dirs.push(roaming.join(crate::legacy_paths::LEGACY_IDENTIFIER));
    }
    if let Some(local) = dirs::data_local_dir() {
        dirs.push(local.join(crate::legacy_paths::LEGACY_IDENTIFIER));
    }
    dirs
}

pub fn backup_data_dirs() -> Vec<PathBuf> {
    let base = std::env::temp_dir().join("FluxFileLegacyBackup");
    vec![base.join("Roaming"), base.join("Local")]
}

pub fn migrate_legacy_data(pairs: &[(PathBuf, PathBuf)]) -> MigrationOutcome {
    let mut outcome = MigrationOutcome::default();
    let mut migrated_any = false;
    for (src, dst) in pairs {
        // 源不存在或为空 → 试下一个候选源（例如旧目录已被旧卸载器清空，改用安装器备份）
        if !src.exists() || !dir_has_entries(src) {
            continue;
        }
        // 目标已有内容 → 不覆盖用户新数据
        if dst.exists() && dir_has_entries(dst) {
            if !migrated_any {
                outcome.skipped_reason = Some("target-not-empty");
            }
            continue;
        }
        if let Err(err) = fs::create_dir_all(dst) {
            outcome.failures.push(format!("create_dir {}: {}", dst.display(), err));
            continue;
        }
        let mut failures = Vec::new();
        copy_tree(src, dst, &mut failures);
        if failures.is_empty() {
            migrated_any = true;
            outcome.sources_used.push(src.clone());
            outcome.targets.push(dst.clone());
        } else {
            outcome.failures.extend(failures);
        }
    }
    if !migrated_any && outcome.failures.is_empty() && outcome.skipped_reason.is_none() {
        outcome.skipped_reason = Some("no-legacy-source");
    }
    outcome.migrated = migrated_any;
    outcome
}

pub fn write_marker(target: &Path, outcome: &MigrationOutcome) -> std::io::Result<()> {
    fs::create_dir_all(target)?;
    let body = format!(
        "{{\"version\":\"v1\",\"migrated\":{},\"sources\":{:?},\"failures\":{:?}}}",
        outcome.migrated, outcome.sources_used, outcome.failures
    );
    fs::write(target.join(MIGRATION_MARKER_FILE), body)
}

pub fn marker_exists(target: &Path) -> bool {
    target.join(MIGRATION_MARKER_FILE).exists()
}
```

> 配对规则由调用方（`lib.rs`）负责，模块本身不认识「Roaming / Local」概念：
> `%APPDATA%\com.sigma-file-manager.app` → `%APPDATA%\com.fluxfile.app`，
> `%LOCALAPPDATA%\com.sigma-file-manager.app` → `%LOCALAPPDATA%\com.fluxfile.app`，
> 安装器备份 `%TEMP%\FluxFileLegacyBackup\Roaming` → Roaming 目标，
> `%TEMP%\FluxFileLegacyBackup\Local` → Local 目标。
> 四个候选源按「legacy 原目录优先、备份兜底」的顺序放进 `pairs` 数组。

- [ ] **Step 4: 跑测试确认变绿**

```powershell
Push-Location 'F:\soft\00selfmade\FluxFile\src-tauri'; cargo test --lib data_migration; Pop-Location
```

Expected: 3 个测试全 PASS。

- [ ] **Step 5: 接入启动流程**

在 `src-tauri/src/lib.rs` 的 `run()` 里，**在任何读取 `app_data_dir()` / `app_local_data_dir()` 的逻辑之前**插入：

```rust
// FluxFile 品牌迁移：把旧目录的数据复制到新目录（只复制，不删除）。
{
    let app_data = app.path().app_data_dir().ok();
    let app_local = app.path().app_local_data_dir().ok();
    let targets: Vec<PathBuf> = [app_data, app_local].into_iter().flatten().collect();
    let mut pairs: Vec<(PathBuf, PathBuf)> = Vec::new();
    if let Some(roaming) = dirs::data_dir() {
        if let Some(t) = targets.first() { pairs.push((roaming.join(legacy_paths::LEGACY_IDENTIFIER), t.clone())); }
    }
    if let Some(local) = dirs::data_local_dir() {
        if let Some(t) = targets.get(1) { pairs.push((local.join(legacy_paths::LEGACY_IDENTIFIER), t.clone())); }
    }
    let backup = data_migration::backup_data_dirs();
    if let Some(roaming) = dirs::data_dir() {
        if let Some(t) = targets.first() { pairs.push((backup.join("Roaming"), t.clone())); }
    }
    if let Some(local) = dirs::data_local_dir() {
        if let Some(t) = targets.get(1) { pairs.push((backup.join("Local"), t.clone())); }
    }
    let outcome = data_migration::migrate_legacy_data(&pairs);
    if outcome.migrated {
        for t in &outcome.targets {
            let _ = data_migration::write_marker(t, &outcome);
        }
    }
    log::info!("FluxFile data migration outcome: migrated={} skipped={:?} failures={:?}",
        outcome.migrated, outcome.skipped_reason, outcome.failures);
}
```

- [ ] **Step 6: 门禁 + 提交**

```powershell
Push-Location 'F:\soft\00selfmade\FluxFile'; npm run check; $c=$LASTEXITCODE; Pop-Location; "check exit: $c"
Push-Location 'F:\soft\00selfmade\FluxFile\src-tauri'; cargo test --lib; $c2=$LASTEXITCODE; Pop-Location; "cargo test exit: $c2"
git -C 'F:\soft\00selfmade\FluxFile' add -A
git -C 'F:\soft\00selfmade\FluxFile' commit -m "feat: migrate legacy user data into FluxFile directories"
```

---

### Task 6: NSIS 跨品牌升级（备份旧数据 + 调用旧卸载器 + 旧键清理）

**Files:**
- Modify: `src-tauri/installer/installer.nsi`、`src-tauri/installer/hooks.nsh`
- Test: `src-tauri/installer/__tests__/fluxfile-cross-brand.test.ts`（新建）

**Interfaces:**
- Consumes: `legacy_paths` 的旧产品名/旧注册表键/旧安装目录名/旧二进制名
- Produces: 新安装包能完成「4.0.6 已安装状态 → FluxFile 5.0.0」的原地升级

**旧版现状（必须先读懂再改）**：
- `installer.nsi` L86 `UNINSTKEY` = `Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCTNAME}` ⇒ 改名后读不到旧键
- `installer.nsi` L367 `reinst_uninstall:` 段用 `ExecWait` 调旧卸载器
- `installer.nsi` L987 `RestorePreviousInstallLocation` 从 `${MANUPRODUCTKEY}` 恢复旧安装位置 ⇒ 改名后读不到旧位置
- `installer.nsi` L960–974：旧卸载器勾选「删除应用数据」时会 `RmDir /r` 旧 AppData ⇒ **必须提前备份**

- [ ] **Step 1: 写跨品牌补丁的静态测试（先红）**

新建 `src-tauri/installer/__tests__/fluxfile-cross-brand.test.ts`：

```ts
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';

const templatePath = join(__dirname, '..', 'installer.nsi');
const template = readFileSync(templatePath, 'utf8');

describe('FluxFile cross-brand upgrade patch', () => {
  it('detects the legacy uninstall registry key', () => {
    expect(template).toContain('Alpha File Manager');
  });

  it('backs up legacy app data before the legacy uninstaller runs', () => {
    const backupIdx = template.indexOf('FluxFileLegacyBackup');
    const uninstallIdx = template.indexOf('reinst_uninstall');
    expect(backupIdx).toBeGreaterThan(-1);
    expect(uninstallIdx).toBeGreaterThan(-1);
    expect(backupIdx).toBeLessThan(uninstallIdx);
  });

  it('keeps the legacy data directory name as a literal in the installer', () => {
    expect(template).toContain('com.sigma-file-manager.app');
  });
});
```

- [ ] **Step 2: 跑测试确认失败**

```powershell
Push-Location 'F:\soft\00selfmade\FluxFile'; npm run test -- src-tauri/installer/__tests__/fluxfile-cross-brand.test.ts; Pop-Location
```

（若 `npm run test` 不是本仓脚本名，先 `Get-Content package.json` 找到实际单测脚本名再执行。）

Expected: 至少一条断言失败（`FluxFileLegacyBackup` 还不存在）。

- [ ] **Step 3: 在 `installer.nsi` 加跨品牌升级补丁**

补丁分三处插，**顺序不能颠倒**（备份 → 识别旧键 → 调旧卸载器 → 清旧键）：

**(a) 备份旧数据 + 读旧安装位置**，插在 `Function PageLeaveReinstall` **内部**、`reinst_uninstall:` 标签**之前**（同一函数作用域内，`$R7/$R8/$R9` 才能跨段传递）：

```nsis
  ; -----------------------------------------------------------------------
  ; FluxFile 跨品牌升级补丁（2026-12-08）
  ;
  ; 背景：PRODUCTNAME 从 "Alpha File Manager" 改成 "FluxFile" 之后，
  ;   - UNINSTKEY 指向新键 `...\Uninstall\FluxFile`，读不到旧版安装记录；
  ;   - 旧卸载器在「删除应用数据」勾选时会把 %APPDATA%\com.sigma-file-manager.app
  ;     与 %LOCALAPPDATA%\com.sigma-file-manager.app 整个删掉。
  ;
  ; 因此在调用旧卸载器之前：先把旧数据备份到 $TEMP\FluxFileLegacyBackup，
  ; 再调用旧卸载器清理旧程序，最后由新版应用启动时把备份/旧目录复制进新目录。
  ; -----------------------------------------------------------------------
  StrCpy $R9 "$TEMP\FluxFileLegacyBackup"
  CreateDirectory "$R9\Roaming"
  CreateDirectory "$R9\Local"
  IfFileExists "$APPDATA\com.sigma-file-manager.app\*" 0 +3
    CopyFiles "$APPDATA\com.sigma-file-manager.app\*" "$R9\Roaming"
  IfFileExists "$LOCALAPPDATA\com.sigma-file-manager.app\*" 0 +3
    CopyFiles "$LOCALAPPDATA\com.sigma-file-manager.app\*" "$R9\Local"

  ; 读取旧版安装记录（旧 UNINSTKEY + 旧 MANUPRODUCTKEY）
  ReadRegStr $R8 HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Alpha File Manager" "UninstallString"
  ReadRegStr $R7 HKLM "Software\kizemo\Alpha File Manager" ""
  ${If} $R7 != ""
    StrCpy $INSTDIR $R7
  ${EndIf}
```

**(b) 识别旧品牌的卸载记录**，插在 `reinst_uninstall:` 标签**之下**、`ExecWait` 调用旧卸载器**之前**：

```nsis
  ; 跨品牌：旧品牌的卸载记录（新 UNINSTKEY 读不到）
  ${If} $R8 == ""
    ReadRegStr $R8 HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Alpha File Manager" "UninstallString"
    ReadRegStr $R8 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Alpha File Manager" "UninstallString"
  ${EndIf}
```

**(c) 清理旧品牌注册表键**，插在旧卸载器执行完成之后、写入新键之前：

```nsis
  ; 跨品牌：清掉旧品牌的卸载/安装位置记录，避免「已安装程序」里出现两个条目
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Alpha File Manager"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Alpha File Manager"
  DeleteRegKey HKLM "Software\kizemo\Alpha File Manager"
  DeleteRegKey HKCU "Software\kizemo\Alpha File Manager"
```

- [ ] **Step 4: 在 `hooks.nsh` 加备份 hook（可选但推荐）**

在 `AlphaPrepareLegacyUninstall` 旁边加一个 `FluxBackupLegacyAppData` 函数，并在 `NSIS_HOOK_PRELEGACY_UNINSTALL` 宏里调用它（该宏由模板在调用旧卸载器前触发）：

```nsis
; -----------------------------------------------------------------------
; FluxBackupLegacyAppData — 跨品牌升级：把旧品牌 AppData 复制到备份目录。
; 必须在旧卸载器运行之前执行，否则用户勾选「删除应用数据」时资料会被抹掉。
; -----------------------------------------------------------------------
Function FluxBackupLegacyAppData
  SetOutPath "$TEMP\FluxFileLegacyBackup"
  CreateDirectory "$TEMP\FluxFileLegacyBackup\Roaming"
  CreateDirectory "$TEMP\FluxFileLegacyBackup\Local"
  DetailPrint "==> [FLUX-BACKUP] Backing up legacy profile data ..."
  CopyFiles "$APPDATA\com.sigma-file-manager.app\*" "$TEMP\FluxFileLegacyBackup\Roaming"
  CopyFiles "$LOCALAPPDATA\com.sigma-file-manager.app\*" "$TEMP\FluxFileLegacyBackup\Local"
FunctionEnd
```

- [ ] **Step 5: 跑测试确认变绿 + 原补丁测试不回退**

```powershell
Push-Location 'F:\soft\00selfmade\FluxFile'; npm run test -- src-tauri/installer/__tests__; Pop-Location
```

Expected: 新测试全 PASS，`nsis-template-patch.test.ts` 原断言仍 PASS。

- [ ] **Step 6: 提交**

```powershell
git -C 'F:\soft\00selfmade\FluxFile' add -A
git -C 'F:\soft\00selfmade\FluxFile' commit -m "feat: support in-place upgrade from Alpha File Manager"
```

---

### Task 7: 站点双路径与发布脚本

**Files:**
- Modify: `scripts/release-publish.mjs`、`scripts/release/upload-one.py`
- Create: `E:\办公文件\L1网站\fluxfile\`（目录 + `index.html`/`download.php`/`.htaccess`/`count-lib.php`/`download-count.php`/`version.json`）

**Interfaces:**
- Consumes: Task 3 的新 manifest URL 口径
- Produces:
  - `AFM_SITE_DIR` 默认值 = `E:\办公文件\L1网站\fluxfile`
  - `AFM_SITE_URL` 默认值 = `https://www.aiec.fun/fluxfile`
  - `siteFileName(version)` = `FluxFile_${version}_x64-setup.exe`
  - 新增 `LEGACY_SITE_DIR` / `LEGACY_SITE_URL` 常量，指向旧路径，用于「双写 version.json」

- [ ] **Step 1: 改 `scripts/release-publish.mjs` 常量与文件名**

```javascript
const AFM_SITE_DIR = process.env.AFM_SITE_DIR ?? 'E:\\办公文件\\L1网站\\fluxfile';
const AFM_SITE_URL = process.env.AFM_SITE_URL ?? 'https://www.aiec.fun/fluxfile';
const LEGACY_SITE_DIR = process.env.LEGACY_SITE_DIR ?? 'E:\\办公文件\\L1网站\\alpha-file-manager';
const LEGACY_SITE_URL = process.env.LEGACY_SITE_URL ?? 'https://www.aiec.fun/alpha-file-manager';
```

`siteFileName()` 改为：

```javascript
function siteFileName(version) {
  return `FluxFile_${version}_x64-setup.exe`;
}
```

- [ ] **Step 2: 加「双写 version.json」步骤**

在 `upload` 阶段，新路径上传完成后，额外把**同一份** manifest 内容写进旧路径的 `version.json`（使 4.0.6 用户从旧路径也能看到 5.0.0）：

```javascript
// 旧路径兼容：4.0.6 及更早版本只认 https://www.aiec.fun/alpha-file-manager/version.json。
// 这里把新 manifest 复制一份到旧路径，让老版本也能发现新安装包。
// 上传顺序铁律：先安装包，后 version.json。
```

实现要求：
1. 先上传新安装包到新路径（`FluxFile_5.0.0_x64-setup.exe`）与旧路径（同名文件）。
2. 确认两个远端文件都能下载且大小/哈希一致后，再写 `version.json`（两个路径都写）。
3. 旧路径 manifest 里的 `platforms['windows-x86_64'].url` 指向**新路径**的安装包 URL，`release_url` 指向 `https://github.com/kizemo/FluxFile/releases`。

- [ ] **Step 3: 新建站点目录并铺文件**

```powershell
$old='E:\办公文件\L1网站\alpha-file-manager'
$new='E:\办公文件\L1网站\fluxfile'
New-Item -ItemType Directory -Force -Path $new | Out-Null
foreach ($f in @('index.html','download.php','.htaccess','count-lib.php','download-count.php')) {
  if (Test-Path (Join-Path $old $f)) { Copy-Item (Join-Path $old $f) (Join-Path $new $f) -Force }
}
Get-ChildItem $new | Select-Object Name, Length
```

然后在新目录的 `index.html` / `download.php` 里把 `alpha-file-manager` 改为 `fluxfile`（路径与文案），并把下载按钮指向 `FluxFile_5.0.0_x64-setup.exe`。

- [ ] **Step 4: 改 `scripts/release/upload-one.py` 的默认站点路径**

把默认目录参数改为 `E:\办公文件\L1网站\fluxfile`，并保留 `--only` 单文件模式（远端 md5sum + size 校验逻辑不动）。

- [ ] **Step 5: 提交（站点本地目录不入库时，只提交脚本）**

```powershell
git -C 'F:\soft\00selfmade\FluxFile' add scripts/
git -C 'F:\soft\00selfmade\FluxFile' commit -m "feat: publish FluxFile assets to the new site path"
```

---

### Task 8: 图标重制

**Files:**
- Create/Modify: `src/assets/icons/logo-1024x1024.png`、`src/assets/icons/logo-1024x1024-dark.png`
- Read: `src/assets/icons/FluxFile图标.png`（1536×1536，用户已提供，未跟踪 → 需要 `git add`）
- Regenerate: `src-tauri/icons/**`

**Interfaces:**
- Consumes: `src/assets/icons/FluxFile图标.png`
- Produces: `src-tauri/icons/` 下全套尺寸（32/64/128/icns/ico/Square*/StoreLogo/android/ios）

- [ ] **Step 1: 确认素材在位**

```powershell
$root='F:\soft\00selfmade\FluxFile'
Get-Item "$root\src\assets\icons\FluxFile图标.png" | Select-Object Name, Length
Get-Item "$root\src\assets\icons\logo-1024x1024.png" | Select-Object Name, Length
```

- [ ] **Step 2: 生成 1024 母版（不手绘，用现有母版尺寸降采样）**

```powershell
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
$root='F:\soft\00selfmade\FluxFile'
$src = [System.Drawing.Image]::FromFile("$root\src\assets\icons\FluxFile图标.png")
$bmp = New-Object System.Drawing.Bitmap 1024,1024
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.InterpolationMode = 'HighQualityBicubic'
$g.DrawImage($src, 0, 0, 1024, 1024)
$g.Dispose(); $src.Dispose()
$bmp.Save("$root\src\assets\icons\logo-1024x1024.png", [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()
(Get-Item "$root\src\assets\icons\logo-1024x1024.png").Length
```

暗色版 `logo-1024x1024-dark.png` 用同一张源图按同样尺寸生成（若母版需要深色背景变体，则在 `DrawImage` 前先铺深色底：`$g.Clear([System.Drawing.Color]::FromArgb(36,34,39))`）。

- [ ] **Step 3: 重生成全套图标**

```powershell
Push-Location 'F:\soft\00selfmade\FluxFile'; npm run tauri:gen-icons; $c=$LASTEXITCODE; Pop-Location; "gen-icons exit: $c"
```

Expected: 退出码 0，`src-tauri/icons/` 下文件时间戳更新。

- [ ] **Step 4: 校验尺寸**

```powershell
$root='F:\soft\00selfmade\FluxFile'
Add-Type -AssemblyName System.Drawing
foreach ($f in @('src-tauri\icons\32x32.png','src-tauri\icons\128x128.png','src-tauri\icons\icon.png')) {
  $p = Join-Path $root $f
  if (Test-Path $p) {
    $img = [System.Drawing.Image]::FromFile($p)
    "{0} => {1}x{2}" -f $f, $img.Width, $img.Height
    $img.Dispose()
  }
}
```

Expected: 尺寸符合预期；注意 `logo-32x32.png` 是 64×64 画布（历史事实，不是 bug）。

- [ ] **Step 5: 提交**

```powershell
git -C 'F:\soft\00selfmade\FluxFile' add src/assets/icons src-tauri/icons
git -C 'F:\soft\00selfmade\FluxFile' commit -m "feat: replace brand icons with FluxFile artwork"
```

---

### Task 9: GitHub 仓库改名、简介与发布物

**Files:**
- Modify: `.git/config`（origin URL）、`package.json`（homepage/repository，已在 Task 3 改）
- Create: GitHub Release `v5.0.0`（资产 `FluxFile_5.0.0_x64-setup.exe`）

**Interfaces:**
- Consumes: Task 8 之后的图标、Task 7 的站点目录
- Produces: 仓库 `kizemo/FluxFile`、简介更新、Release 资产

- [ ] **Step 1: 确认 gh 可用且已登录**

```powershell
gh --version
gh auth status
```

Expected: 已登录的账号能访问 `kizemo/alpha-file-manager`。若未登录，**停下来向用户要授权**，不要用别的账号。

- [ ] **Step 2: 改仓库名（GitHub 自动重定向旧链接）**

```powershell
gh repo rename FluxFile --repo kizemo/alpha-file-manager --yes
gh repo view kizemo/FluxFile --json name,description,url
```

Expected: `name` = `FluxFile`；旧链接 `https://github.com/kizemo/alpha-file-manager` 仍可访问（重定向）。

- [ ] **Step 3: 更新简介**

```powershell
gh repo edit kizemo/FluxFile --description "FluxFile — a fast, keyboard-driven file manager for Windows, macOS and Linux. Download: https://www.aiec.fun/fluxfile/"
gh repo view kizemo/FluxFile --json name,description
```

- [ ] **Step 4: 更新本地 origin**

```powershell
$root='F:\soft\00selfmade\FluxFile'
git -C $root remote set-url origin https://github.com/kizemo/FluxFile.git
git -C $root remote -v
```

Expected: `origin` = `https://github.com/kizemo/FluxFile.git`，`upstream` 不变。

- [ ] **Step 5: 推送当前进度并打标签**

```powershell
$root='F:\soft\00selfmade\FluxFile'
git -C $root push origin main
git -C $root tag -a v5.0.0 -m "FluxFile 5.0.0"
git -C $root push origin v5.0.0
```

Expected: push 成功（若远端有保护分支策略导致拒绝，**停下来报告**，不要强推）。

- [ ] **Step 6: 发布 Release（Task 11 打包完成后再执行本步）**

⚠️ 本步是**对外发布**，必须先得到用户明确授权。授权后：

```powershell
gh release create v5.0.0 "F:\soft\00selfmade\FluxFile\release\FluxFile_5.0.0_x64-setup.exe" --repo kizemo/FluxFile --title "FluxFile 5.0.0" --notes-file "F:\soft\00selfmade\FluxFile\release\notes-5.0.0.md"
```

---

### Task 10: winget 清单

**Files:**
- Create: `docs/winget/manifests/k/kizemo/FluxFile/5.0.0/kizemo.FluxFile.yaml`、`kizemo.FluxFile.installer.yaml`、`kizemo.FluxFile.locale.en-US.yaml`、`kizemo.FluxFile.locale.zh-CN.yaml`
- Modify: `.github/workflows/winget.yml`（identifier）

**Interfaces:**
- Consumes: 安装包 URL 与 SHA256（Task 11 产出）
- Produces: `PackageIdentifier: kizemo.FluxFile`

- [ ] **Step 1: 复制旧清单目录结构**

```powershell
$root='F:\soft\00selfmade\FluxFile'
$old = Get-ChildItem "$root\docs\winget\manifests\k\kizemo\AlphaFileManager" -Directory | Sort-Object Name | Select-Object -Last 1
$new = "$root\docs\winget\manifests\k\kizemo\FluxFile\5.0.0"
New-Item -ItemType Directory -Force -Path $new | Out-Null
Copy-Item "$($old.FullName)\*.yaml" $new -Force
Get-ChildItem $new | Select-Object Name
```

- [ ] **Step 2: 改清单内容**

四份 yaml 里的字段改动：
- `PackageIdentifier: kizemo.FluxFile`
- `PackageName: FluxFile`
- `PackageVersion: 5.0.0`
- installer yaml 的 `InstallerUrl` → `https://github.com/kizemo/FluxFile/releases/download/v5.0.0/FluxFile_5.0.0_x64-setup.exe`
- `InstallerSha256` → Task 11 打包后回读的真实哈希（**不要抄别处的数字**）

- [ ] **Step 3: 改 workflow identifier**

`.github/workflows/winget.yml` L38 附近：`identifier: kizemo.AlphaFileManager` → `identifier: kizemo.FluxFile`；注释里 `repos/kizemo/alpha-file-manager/releases/latest` → `repos/kizemo/FluxFile/releases/latest`。

- [ ] **Step 4: 提交**

```powershell
git -C 'F:\soft\00selfmade\FluxFile' add docs/winget .github/workflows/winget.yml
git -C 'F:\soft\00selfmade\FluxFile' commit -m "feat: publish FluxFile winget manifests"
```

---

### Task 11: 文档口径（AGENTS.md / README / CHANGELOG / NOTICE / docs）

**Files:**
- Modify: `AGENTS.md`、`README.md`、`README.zh-CN.md`、`NOTICE.md`、`CHANGELOG.md`、`docs/AGENT-RELAY.md`、`docs/RELAY-ADAPTATION.md`、`docs/relay/*.ps1`

**Interfaces:**
- Consumes: 前序任务的最终命名
- Produces: 「当前口径」文档与实现一致；历史记录保持原貌

- [ ] **Step 1: 改 AGENTS.md 的品牌铁律（C9）**

把 §0.2 中的

> 品牌名固定 Alpha File Manager，命名与图标已全部锁定，不再讨论

改为

> 品牌名固定 **FluxFile**（2026-12-08 起，原 Alpha File Manager / sigma-file-manager 一律作废）。
> 命名与图标已全部锁定，不再讨论。

把「受保护常量」清单改为：

> 受保护常量：
> 1. **mDNS 服务名** —— 与上游保持一致，改名期间**不得改动**。
> 2. **legacy 兼容常量** —— `src-tauri/src/legacy_paths.rs` 内的旧 identifier、旧产品名、旧卸载注册表键、旧安装目录名、旧二进制名。
>    这些值**只允许**用于「读旧位置」与「迁移」，**禁止**用于任何新写入路径。

- [ ] **Step 2: 改 AGENTS.md 里的旧绝对路径**

```powershell
$root='F:\soft\00selfmade\FluxFile'
(Get-Content "$root\AGENTS.md" -Raw) -replace 'F:\\soft\\00selfmade\\filemanager\\sigma-file-manager','F:\soft\00selfmade\FluxFile' |
  Set-Content "$root\AGENTS.md" -Encoding UTF8 -NoNewline
```

- [ ] **Step 3: 改 README 双版与 NOTICE**

- `README.md`（英文版）：标题 `Alpha File Manager` → `FluxFile`；仓库链接 → `kizemo/FluxFile`；下载链接 → `https://www.aiec.fun/fluxfile/`；**全篇不得出现中文**（`npm run verify:readme` 门禁会拦）。
- `README.zh-CN.md`：同上（中文版）。
- `NOTICE.md`：品牌名与上游版权声明保持原样（上游版权事实不变），只改本 fork 的产品名。

- [ ] **Step 4: 新增 CHANGELOG 5.0.0 条目**

在 `CHANGELOG.md` **顶部**新增一节（**英文**），内容覆盖：品牌更名为 FluxFile、identifier 与安装目录变更、站点新路径、旧版升级兼容、个人资料自动迁移、旧数据目录保留不删除、winget 包标识变更。

- [ ] **Step 5: 改 docs 里的「当前口径」文件**

`docs/AGENT-RELAY.md`、`docs/RELAY-ADAPTATION.md`、`docs/relay/*.ps1` 中的旧仓库路径 → 新路径；`docs/relay/start-relay.ps1` 若含旧路径默认值，必须改。

**不要动**：`docs/` 下历史批次报告、`docs/relay/` 的历史台账记录、既有 `handoff-*.md` 的历史内容。

- [ ] **Step 6: 门禁 + 提交**

```powershell
Push-Location 'F:\soft\00selfmade\FluxFile'; npm run check; $c=$LASTEXITCODE; Pop-Location; "check exit: $c"
git -C 'F:\soft\00selfmade\FluxFile' add -A
git -C 'F:\soft\00selfmade\FluxFile' commit -m "docs: update documentation for the FluxFile rebrand"
```

---

### Task 12: 打包与真机验收（4.0.6 → 5.0.0 就地升级 + 个人资料迁移）

**Files:**
- Read: `src-tauri/target/release/bundle/nsis/*.exe`、`release/` 输出
- Create: `reports/rebrand-acceptance-2026-12-08.md`（验收记录，逐条写实测结果）

**Interfaces:**
- Consumes: Task 1–11 的全部产物
- Produces: 验收结论 + 安装包 + SHA256

- [ ] **Step 1: 杀掉旧进程**

```powershell
taskkill /F /T /IM alpha-file-manager.exe 2>$null
taskkill /F /T /IM fluxfile.exe 2>$null
```

- [ ] **Step 2: 打包（唯一允许入口）**

```powershell
$root='F:\soft\00selfmade\FluxFile'
cmd /c "$root\.superpowers\sdd\build-fb4.cmd" 2>&1 | Tee-Object "$root\reports\rebrand-build.log"
```

判读日志里的 `BUILD_EXIT=`（**不是** PowerShell 退出码）。`BUILD_EXIT=0` 才算成功。

Expected: 产出 `src-tauri\target\release\bundle\nsis\FluxFile_5.0.0_x64-setup.exe`（若文件名仍为 `Alpha_File_Manager_...`，说明 `siteFileName`/产物名未改全，回到 Task 4/7 修）。

- [ ] **Step 3: 回读安装包的真实大小与哈希**

```powershell
$exe = Get-ChildItem 'F:\soft\00selfmade\FluxFile' -Recurse -Filter '*_x64-setup.exe' -ErrorAction SilentlyContinue |
       Sort-Object LastWriteTime -Descending | Select-Object -First 1
$exe.FullName
$exe.Length
(Get-FileHash $exe.FullName -Algorithm SHA256).Hash
```

把三个值抄进验收记录（**当场回读，不要从别处抄**）。

- [ ] **Step 4: 真机验收 —— 旧版升级路径（关键）**

准备：在一台 Windows 机器上**先安装旧版 4.0.6**（从 `https://www.aiec.fun/alpha-file-manager/version.json` 里取 4.0.6 的安装包 URL 下载），并制造可辨识的个人资料：
1. 在旧版里改主题/语言/默认目录，添加书签，打开一次「全局搜索」建立索引，做一次批量重命名。
2. 记录这些资料在磁盘上的落点（Roaming / Local 目录内容）。
3. 运行新安装包 `FluxFile_5.0.0_x64-setup.exe` 完成**就地升级**。
4. 验收判据（逐条写实测）：
   - 安装完成，程序从 `C:\Program Files\FluxFile\fluxfile.exe` 启动（任务管理器进程名 `fluxfile.exe`）。
   - 「已安装的应用」里只剩 FluxFile 一条，旧条目消失。
   - 主题/语言/默认目录/书签与升级前一致。
   - 全局搜索索引可用（或已重建，但旧索引文件已在新目录出现）。
   - 批量重命名历史可见。
   - `%APPDATA%\com.sigma-file-manager.app` 与 `%LOCALAPPDATA%\com.sigma-file-manager.app` **仍然存在**（只复制不删除）。
   - `%APPDATA%\com.fluxfile.app` 与 `%LOCALAPPDATA%\com.fluxfile.app` 存在且含迁移过来的内容。
   - 旧版深链/文件关联仍能唤起新程序（如旧 scheme 仍注册）。
5. 若旧版升级失败，**不要手工补做**——保留失败现场（安装日志、注册表快照、目录快照）写进验收记录，作为未完成项。

- [ ] **Step 5: 真机验收 —— 全新安装路径**

在干净机器上直接装 FluxFile：首次启动不报错、不弹迁移提示（无 legacy 数据时）、图标为新图标、开始菜单/桌面快捷方式名为 FluxFile。

- [ ] **Step 6: 写验收记录并提交**

```powershell
$root='F:\soft\00selfmade\FluxFile'
# 验收记录写入 reports/rebrand-acceptance-2026-12-08.md，逐条写「实测结果」
git -C $root add reports/rebrand-acceptance-2026-12-08.md
git -C $root commit -m "test: record FluxFile in-place upgrade acceptance results"
```

---

### Task 13: 站点发布与 GitHub Release（对外动作，需授权）

**Files:**
- Modify: `E:\办公文件\L1网站\fluxfile\version.json`、`E:\办公文件\L1网站\alpha-file-manager\version.json`
- Create: `release/notes-5.0.0.md`

**Interfaces:**
- Consumes: Task 12 的安装包与哈希、Task 7 的脚本
- Produces: 线上可下载的 FluxFile 5.0.0

⚠️ **本任务含对外发布动作，执行前必须取得用户明确授权。**

- [ ] **Step 1: 准备两个站点的 version.json**

两处 manifest 内容一致：
- `release_url` = `https://github.com/kizemo/FluxFile/releases/tag/v5.0.0`
- `platforms['windows-x86_64'].url` = `https://www.aiec.fun/fluxfile/FluxFile_5.0.0_x64-setup.exe`
- `history[]` 追加 5.0.0 条目；`notes` 写 5.0.0 更新说明

- [ ] **Step 2: 先传安装包（铁律：安装包先，version.json 最后）**

```powershell
$root='F:\soft\00selfmade\FluxFile'
python "$root\scripts\release\upload-one.py" --file "<安装包绝对路径>" --site-dir 'E:\办公文件\L1网站\fluxfile' --only
```

对旧站点目录同样传一份同名安装包（供 4.0.6 用户从旧路径下载）。

- [ ] **Step 3: 远端校验（md5 + size）**

用 `upload-one.py` 自带的远端校验输出确认；若支持远端校验命令，额外跑一次 `md5sum` 与本地对比。**半截文件也会返回 200，必须做哈希比对。**

- [ ] **Step 4: 最后翻 version.json**

两个站点的 `version.json` 都在安装包校验通过后才上传。

- [ ] **Step 5: 线上可达性验证**

```powershell
(Invoke-WebRequest 'https://www.aiec.fun/fluxfile/version.json' -UseBasicParsing).StatusCode
(Invoke-WebRequest 'https://www.aiec.fun/alpha-file-manager/version.json' -UseBasicParsing).StatusCode
$h = Invoke-WebRequest 'https://www.aiec.fun/fluxfile/FluxFile_5.0.0_x64-setup.exe' -Method Head -UseBasicParsing
$h.StatusCode; $h.Headers['Content-Length']
```

Expected: 三个都是 200，且 `Content-Length` 与本地安装包字节数一致。

- [ ] **Step 6: 发 GitHub Release（Task 9 Step 6 的延续，需已授权）**

见 Task 9 Step 6。

---

### Task 14: 接力链自举

**Files:**
- Modify: `docs/relay.json`、`docs/relay/start-relay.ps1`（若含旧路径默认值）
- Create: `docs/relay/plan-2026-12-08-fluxfile-rebrand-stage-plan.md`（阶段说明，供每环读取）

**Interfaces:**
- Consumes: 前 13 个任务
- Produces: 位于 `F:\soft\00selfmade\FluxFile` 的自举接力链

- [ ] **Step 1: 把 `docs/relay.json` 指向新工作区**

```json
{
  "status": "pending",
  "current_stage": 0,
  "max_stages": 13,
  "chain_id": "fluxfile-rebrand-<YYYYMMDD-HHMMSS>",
  "workspace_dir": "F:\\soft\\00selfmade\\FluxFile",
  "host_workspace_dir": "F:\\soft\\00selfmade\\FluxFile",
  "host_project_mode": "root"
}
```

`chain_id` 用**实际生成时刻**填（不要抄示例）。

- [ ] **Step 1b: 同步接力装置里带旧绝对路径的五个文件**

接力装置的路径不是只在 `relay.json` 里 —— 下面五个文件**都**写着旧仓库根，迁移后必须一起改，否则链起在旧路径上（或 `host_project_gate` 逐字比对失败）：

| 文件 | 必改内容 | 改法 |
| --- | --- | --- |
| `docs/relay/host-project.txt` | 宿主 project 行 | 内容必须**逐字**等于宿主 `project_list` 里 `F:\soft\00selfmade\FluxFile` 那一行的 `workspace_dir`（大小写、反斜杠、盘符全一致） |
| `docs/relay/next-relay-prompt.txt` | `WORKSPACE:` 行 + 11 条 `READ FIRST` 全路径 | 全部换成新根 |
| `docs/relay/ACTIVATION-PROMPT.txt` | 起链命令、`repo/runtime/ledger/launcher/lock/spawn/prompt file` 七行路径、示例命令里的 `-ExpectedHostProject` | 全部换成新根 |
| `docs/relay/chain-context.md` | `workspace_dir`、CONTEXT 段的绝对路径 | 全部换成新根 |
| `docs/relay.json` | `workspace_dir` / `host_workspace_dir` / `host_project_mode` | 见 Step 1；`host_project_mode` 由 `parent` 改为 `root`（新仓库自成一个 project 行） |

**不得改**（历史事实，不是当前口径）：`docs/relay/install-report.md`、`docs/relay/install-dryrun.txt`、`docs/relay/archive/**`、`docs/relay/chain-start-*.md` 的历史记录。

闸门说明：启动器的 `host_project_gate` 会把 `-ExpectedHostProject` 与宿主 project 行的 `workspace_dir` 逐字比对，不一致时 dryrun 阶段只 `WARN`、正式起环会拒（exit 2）。因此新仓库必须**先在宿主应用里注册成 project**，再改 `host-project.txt`。

- [ ] **Step 2: 确认宿主 project 已注册新路径**

新会话必须先在宿主应用里把 `F:\soft\00selfmade\FluxFile` 注册为 project（可用 `sidebar.project` 工具或应用界面）。校验：

```powershell
Get-ChildItem 'F:\soft\00selfmade\FluxFile' -Force | Select-Object -First 5 Name
```

然后用 `sidebar.project` 列出宿主 project，确认有一行**逐字等于** `F:\soft\00selfmade\FluxFile`（反斜杠、大写 F、绝对路径）。**不逐字相等 ⇒ 起环会 exit 2。**

- [ ] **Step 3: 干跑（DryRun）**

```powershell
$root='F:\soft\00selfmade\FluxFile'
pwsh -NoProfile -ExecutionPolicy Bypass -File "$root\docs\relay\start-relay.ps1" `
  -Target 'F:\soft\00selfmade\FluxFile' `
  -PlanDoc 'F:\soft\00selfmade\FluxFile\docs\plan-2026-12-08-fluxfile-rebrand.md' `
  -MaxStages 13 `
  -WorkspaceDir 'F:\soft\00selfmade\FluxFile' `
  -DryRun
```

Expected: 打印将要执行的下一环信息并以退出码 0 结束，**不真正起会话**。

- [ ] **Step 4: 正式起链**

同命令去掉 `-DryRun`。退出码契约：0 成功 / 2 工作区非法 / 3 已有链在跑 / 4 锁拿不到。

**禁止**手写 `session_create` 起链。

- [ ] **Step 5: 写链的阶段说明**

`docs/relay/plan-2026-12-08-fluxfile-rebrand-stage-plan.md`：把本文档 §3 的 13 个 Task 映射成 13 个 stage，每段写清「本环做什么、产出什么文件、怎么判定完成」。内容自带完整背景与判据，不依赖读者回翻其他文档。

- [ ] **Step 6: 收口台账**

在 `docs/` 下写 `handoff-fluxfile-rebrand-<日期>.md`，正文自带：背景、目标、已完成阶段、未完成阶段、已验证 vs 推断 vs 未验证、证据路径、下一阶段计划、裁决记录（含 C1–C10 与用户后续指示）。**台账里的每个具体数字（版本、字节数、SHA、节号、行号）都要当场回读盘上产物再写。**

---

## 4. 验收清单（全部逐条勾选才算完成）

| # | 验收项 | 判据 | 对应 Task |
| --- | --- | --- | --- |
| 1 | 仓库路径 | 仓库在 `F:\soft\00selfmade\FluxFile`，`git remote -v` 的 origin = `kizemo/FluxFile` | 2 / 9 |
| 2 | 旧目录保留 | `F:\soft\00selfmade\filemanager\sigma-file-manager.pre-fluxfile` 存在且未被删除 | 2 |
| 3 | 门禁 | `npm run check` 退出码 0 | 3–11 |
| 4 | Rust 测试 | `src-tauri` 下 `cargo test --lib` 退出码 0 | 3–5 |
| 5 | 品牌字符串 | §2.3 白名单之外无 `alpha-file-manager` / `Alpha File Manager` 残留（用 Task 3 Step 8 的扫描结果佐证） | 3 / 8 |
| 6 | 产品标识 | `tauri.conf.json`：`productName = FluxFile`、`identifier = com.fluxfile.app` | 3 |
| 7 | 版本号 | `package.json` = `5.0.0`，三个 `Cargo.toml` 与之一致（`npm run sync-version` 幂等） | 3 / 12 |
| 8 | 可执行名 | 产物为 `fluxfile.exe`；`sigma-file-manager.exe`（MSIX 别名）保持不变 | 4 / 12 |
| 9 | 安装路径 | 新装落在 `C:\Program Files\FluxFile` | 12 |
| 10 | 旧版升级 | 4.0.6 → 5.0.0 就地升级成功，无残留旧条目 | 12 |
| 11 | 个人资料迁移 | 主题/语言/默认目录/书签/批量重命名历史在升级后保持；旧数据目录仍在；新目录含迁移内容 | 5 / 12 |
| 12 | 升级检测 | 新版指向 `https://www.aiec.fun/fluxfile/version.json` 与 `api.github.com/repos/kizemo/FluxFile/...`；白名单未放宽 | 3 / 13 |
| 13 | 站点双路径 | `/fluxfile/version.json` 与 `/alpha-file-manager/version.json` 均 200，且都指向新安装包 | 7 / 13 |
| 14 | 站点可下载 | 新安装包 URL 200，`Content-Length` 与本地字节数一致，哈希一致 | 13 |
| 15 | GitHub | 仓库名 `FluxFile`、简介已改、旧链接仍可重定向、Release 资产名 `FluxFile_5.0.0_x64-setup.exe` | 9 / 13 |
| 16 | winget | `docs/winget/manifests/k/kizemo/FluxFile/5.0.0/` 4 份 yaml，`PackageIdentifier: kizemo.FluxFile` | 10 |
| 17 | 图标 | `src-tauri/icons/` 由 `npm run tauri:gen-icons` 重生成；任务栏/安装包图标为新图标 | 8 / 12 |
| 18 | 文档 | AGENTS.md 品牌锁已改；README 双版品牌与链接已改；`npm run verify:readme` 与 `npm run verify:changelog-language` 通过 | 11 |
| 19 | 接力链 | `docs/relay.json` 指向新路径；DryRun 退出码 0；正式起链退出码 0 | 14 |
| 20 | 台账 | `docs/handoff-fluxfile-rebrand-*.md` 自带完整背景/进度/裁决/证据路径 | 14 |

---

## 5. 风险登记

| 风险 | 影响 | 处置 |
| --- | --- | --- |
| 旧卸载器删掉 `%APPDATA%\com.sigma-file-manager.app` | 个人资料全丢 | Task 6 在调旧卸载器**之前**备份到 `$TEMP\FluxFileLegacyBackup`；Task 5 迁移时以备份为备选源 |
| 新旧 `UNINSTKEY` 不匹配导致旧版不被识别为「已安装」 | 升级后出现两个条目 / 旧程序残留 | Task 6 显式读旧键并清理；Task 12 验收项 10 |
| `CopyFiles` 递归语义理解错误 | 备份只拷到第一层 | Task 12 Step 4 用「深层目录文件是否存在」判定，不靠肉眼看 |
| 3941 处替换误伤上游 URL / 历史文档 | 上游 remote 失效、历史记录被篡改 | §2.3 白名单 + Task 3 Step 8 逐条确认 |
| `npm run check` 因 `package.json` 的 `name` 变更而失败 | 门禁红 | Task 3 Step 4 同步 `package-lock.json` 的 `name` |
| 17 个语言包 JSON 被批量替换后语法损坏 | 前端白屏 | Task 3 Step 9 的 `npm run check` 兜底（ts + 单测） |
| 站点全量 SFTP 重传中途截断 | 远端半截文件仍返回 200 | 只用 `--only` 单文件上传 + 远端 md5/size 校验（铁律 8） |
| winget 包标识变更被当成「同一个包」而失效 | 用户装不上 | 视为新包（`kizemo.FluxFile`），旧标识保持失效状态 |
| `tauri dev` 的界面结论被当真 | 结论无效 | 铁律 4：只认打包产物 |
| 接力链起环时 `workspace_dir` 与宿主 project 逐字不等 | 起环 exit 2 | Task 14 Step 2 逐字校验 |
| `docs/relay.json` 的 `host_project_mode` 仍为 `parent` | 新会话不在正确工作区 | Task 14 Step 1 改为 `root` |

---

## 6. 诚实边界（本计划**未**覆盖的事项）

- 本计划只写方案，**未**执行任何改动：截至落盘时，仓库仍在 `F:\soft\00selfmade\filemanager\sigma-file-manager`，未移动、未改 remote、未改 GitHub、未改站点、未换图标、未打包、未起链。
- 未验证：NSIS 跨品牌补丁在真实 4.0.6 机器上的实际行为（Task 12 才会验证）；`gh repo rename` 的重定向在真实账号下的表现（Task 9）；winget 清单被 winget 社区接受的结果（Task 10）。
- 未覆盖：macOS / Linux 打包产物的品牌一致性（`appimage`/`deb`/`dmg` 的包名与图标随 Tauri 配置变化，本计划未逐项列出验收）；MSIX 发布管线（`msix.yml`）的完整验收。
- 未覆盖：已安装的旧版商店版（MSIX）用户在改名后的升级路径。

---

## 7. 执行交接

**第一步（唯一入口）**：新会话在 `F:\soft\00selfmade\FluxFile` 打开后，先读本文件全文，再读 `AGENTS.md`（含 §0.2 铁律与末尾 Relay 硬规则），然后从 §3 Task 1 开始按顺序执行。**每个 Task 结束提交一次**，每个 Task 的验收命令必须真跑并把真实退出码/数字写进记录。

**禁止**：手写 `session_create` 起接力链（必须走 `docs/relay/start-relay.ps1`）；跨项目读取 `maintenance\task-state\LATEST.md`；把 `tauri dev` 的界面结论当验收依据；删除旧仓库副本 `sigma-file-manager.pre-fluxfile`（保留到 Task 12 全绿且用户确认后再处理）。

**台账**：每完成一个 Task，在 `docs/relay/` 台账里追加一条自带完整内容的记录（背景/目标/进度/计划/裁决/证据路径/已验证 vs 推断 vs 未验证），数字必须当场回读盘上产物再写。

---

*计划落盘时间：2026-12-08 ｜ 落盘位置：`F:\soft\00selfmade\FluxFile\docs\plan-2026-12-08-fluxfile-rebrand.md` ｜ 本文件在 Task 2 迁移后成为仓库内 `docs/` 的一部分*
