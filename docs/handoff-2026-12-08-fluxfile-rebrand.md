# FluxFile 更名链 · 交接文档（2026-12-08）

> 本文是**自足文档**：新会话读完本文即可开工，不需要回翻任何历史会话、其它项目交接卡或压缩摘要。
> 配套计划真源：`F:\soft\00selfmade\FluxFile\docs\plan-2026-12-08-fluxfile-rebrand.md`（14 个 Task，本文 §5 只给索引与起手细节，**细节以计划为准**）。

---

## 1. 背景与目标

用户（kizemo）要求把本项目 **Alpha File Manager**（仓库内代号 `sigma-file-manager`，上游 fork 自 `aleksey-hoffman/sigma-file-manager`）整体更名为 **FluxFile**，并明确 8 项落地要求：

1. 本地项目路径迁移到 `F:/soft/00selfmade/FluxFile`
2. GitHub 项目名称、项目介绍、软件图标更新
3. 站点的文件路径更新（用户口述「aie.fun」，**实测口径纠正为 `www.aiec.fun`**）
4. 升级检测路径更新
5. 软件安装路径更新
6. 兼容旧版本升级（in-place upgrade）
7. 升级后个人资料自动迁移
8. 支持任务接力（relay）

额外要求：新项目开新会话后，能完成**文件迁移 + 任务接力**，并把上述 8 项全部做完。

本轮（2026-12-08）已完成的是**只读勘察 + 计划与交接文档落盘**，**未执行任何改动**。

---

## 2. 当前状态

### 2.1 仓库（迁移前，2026-12-08 盘上回读）

| 项 | 值 |
| --- | --- |
| 仓库根（旧） | `F:\soft\00selfmade\filemanager\sigma-file-manager` |
| 新目录 | `F:\soft\00selfmade\FluxFile`（已存在，现含本 handoff + plan 两份文档；迁移后成为仓库根） |
| 分支 | `main` |
| HEAD | `bd9d7de1` |
| 与 origin 差距 | ahead `origin/main` **52** 笔 |
| 工作树 | **248** 项未提交改动（含未跟踪文件） |
| 推送状态 | **未 push、未打 tag** |
| origin | `https://github.com/kizemo/alpha-file-manager.git`（fork） |
| upstream | `https://github.com/aleksey-hoffman/sigma-file-manager.git`（上游，**不改名**） |

### 2.2 已验证（本轮盘上实测，可直接引用）

- 站点：`https://www.aiec.fun/alpha-file-manager/version.json` → **200**（旧路径必须保留）；`https://www.aiec.fun/fluxfile/version.json` → **404**（新路径待建）；`aie.fun` → **DNS 不解析**。
- 品牌串规模：`alpha-file-manager` / `Alpha File Manager` 合计 **3941 处 / 467 文件**。
- `src-tauri/tauri.conf.json`：`productName` = "Alpha File Manager"（L3）、`identifier` = `com.sigma-file-manager.app`（L5）、三个窗口 title 含品牌名、`nsis.installMode` = `perMachine`、`template` = `installer/installer.nsi`、`installerHooks` = `installer/hooks.nsh`。
- `src-tauri/Cargo.toml`：`[package] name = "alpha-file-manager"`（⇒ 主 exe `alpha-file-manager.exe`）、`[lib] name = "sigma_file_manager_lib"`、`version` = 4.0.6。
- 升级检测常量（`src-tauri/src/app_updater.rs`）：`UPDATE_MANIFEST_URL` L22、`GITHUB_RELEASES_API_URL` L26、`GITHUB_RELEASES_PAGE_URL` L30、`SOURCE_SITE` L32、`USER_AGENT` L35。`validate_download_url` 白名单已含 `aiec.fun` / `www.aiec.fun` / `github.com` / `api.github.com` / `*.githubusercontent.com` ⇒ **无需改动**。
- 旧版可升级性：4.0.6 的 updater 只要求资产名是 `.exe` 且含 `setup`/`nsis` ⇒ 新资产名 `FluxFile_5.0.0_x64-setup.exe` 能被旧版识别。
- **旧卸载器会删个人资料**：`src-tauri/installer/installer.nsi` L972–973 `RmDir /r "$APPDATA\${BUNDLEID}"` / `RmDir /r "$LOCALAPPDATA\${BUNDLEID}"`，触发条件为「删除应用数据」勾选 **且** 非更新模式（L960–961）⇒ 跨品牌升级必须**主动备份**。
- NSIS 注册表键：`UNINSTKEY` L86 = `Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCTNAME}`；`MANUPRODUCTKEY` L88 = `Software\kizemo\${PRODUCTNAME}`；`reinst_uninstall:` 标签 L367（位于 `Function PageLeaveReinstall` L330 内）；`RestorePreviousInstallLocation` L987。
- 安装目录：`perMachine` ⇒ `C:\Program Files\<PRODUCTNAME>`。
- 数据目录：`src-tauri/src/app_dirs.rs` 全走 Tauri path resolver ⇒ `%APPDATA%\com.sigma-file-manager.app` 与 `%LOCALAPPDATA%\com.sigma-file-manager.app`；硬编码 legacy 目录另有 `src-tauri/src/batch_rename/history.rs` L77、`src-tauri/src/startup_probe.rs` L49、`src-tauri/src/system_icons.rs` L40、`src-tauri/src/orphan_webview.rs` L39。
- 可执行名耦合点：`src-tauri/src/windows_installation.rs` L21 `DEFAULT_FILE_MANAGER_LAUNCHER_FILE_NAME = "sigma-file-manager-launcher.exe"`、L24 `APP_EXECUTION_ALIAS_FILE_NAME = "sigma-file-manager.exe"`（后者是 **MSIX 应用执行别名**，属 Windows 商店侧契约）。
- 接力装置现状：`docs/relay.json` = `status: "done"`、`current_stage: 5`、`max_stages: 5`、`chain_id: relay-chain-20261201-151519`、`workspace_dir` / `host_workspace_dir` 均指向旧路径、`host_project_mode: parent`。
- 接力装置文件清单（**五个文件带旧绝对路径**，迁移后必须同改）：`docs/relay/host-project.txt`、`docs/relay/next-relay-prompt.txt`、`docs/relay/ACTIVATION-PROMPT.txt`、`docs/relay/chain-context.md`、`docs/relay.json`。
- 接力台账写入门 `docs/relay/relay-ledger.ps1` 是 **append-only + CAS**（`-ExpectSha256`），台账**禁止手工编辑**。
- 启动器闸门 `host_project_gate`：`docs/relay/install-dryrun.txt` 实测记录显示，宿主 project 以**精确 workspace 路径**为键，不一致时 dryrun 只 `WARN`、正式起链拒绝；`-AllowHostMismatch` 可改用父目录托管。
- 站点源目录 `E:\办公文件\L1网站\alpha-file-manager\`：含 `index.html` / `download.php` / `.htaccess` / `count-lib.php` / `download-count.php` / `version.json`(51,121 B) + 40+ 个 `Alpha_File_Manager_<ver>_x64-setup.exe` + `_upload_alpha_files.py`。
- 发布脚本 `scripts/release-publish.mjs`：`AFM_SITE_DIR` L50、`AFM_SITE_URL` L51、`PLATFORM_KEY` L57、`siteFileName()` L131、`upload` 阶段 L346 调 `_upload_alpha_files.py`。
- winget：`docs/winget/manifests/k/kizemo/AlphaFileManager/<版本>/` 四份 yaml，`PackageIdentifier: kizemo.AlphaFileManager`；`.github/workflows/winget.yml` L38 硬编码该 identifier。
- CI：`.github/workflows/ci.yml` L135/L141 硬编码 `alpha-file-manager.exe`（Edge WebView2 调试策略注册表键）。
- 版本同步：`scripts/sync-version.js` 以 `package.json` 为真源，同步 3 个 `Cargo.toml`（主 crate + `default-file-manager-common` + `default-file-manager-launcher`）⇒ 改版本号**只改 `package.json`**。

### 2.3 推断（源码级推断，**未真机验证**）

- wry `0.57.0` 的 `webview2/mod.rs:300-333` 会**无条件** `set_additional_browser_arguments()`，覆盖 msedgedriver 依赖的 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` ⇒ `--remote-debugging-port` 到不了 WebView2。这是 W-23 的根因假设，**尚未被源码级实证**。
- NSIS `CopyFiles "src\*" "dst"` 递归复制语义正确、且 `IfFileExists "dir\*"` 能命中目录内任意文件 —— 未在真实安装包上验证。
- 新旧 `version.json` 双写后，4.0.6 用户升级链路端到端可通 —— 未实测。

### 2.4 未做 / 未验证（**诚实边界**）

- 未移动任何文件、未改 remote、未改 GitHub、未改站点、未换图标、未打包、未起链、未提交任何 git 改动。
- 本轮只读勘察的**仓库体积**至今未测出（`node_modules` / `target` 扫全仓太慢，已放弃）⇒ 迁移步骤按「可能很大」设计，用 robocopy 排除可重建目录。
- 跨品牌 NSIS 补丁在真实 4.0.6 机器上的行为、`gh repo rename` 的重定向、winget 社区接受度 —— **均未验证**。
- macOS / Linux 产物（appimage/deb/dmg）的品牌一致性、MSIX 发布管线 —— 未逐项验收。

---

## 3. 本轮产出（已落盘）

| 文件 | 大小/行数 | 说明 |
| --- | --- | --- |
| `F:\soft\00selfmade\FluxFile\docs\plan-2026-12-08-fluxfile-rebrand.md` | 77,862 B / 1,569 行（Task 14 补丁后已增长，以盘上为准） | **计划真源**：14 个 Task，含 Files/Interfaces/编号 checkbox 步骤、裁决表、风险登记、20 条验收清单 |
| `F:\soft\00selfmade\FluxFile\docs\handoff-2026-12-08-fluxfile-rebrand.md` | 本文件 | 交接与接力指令 |

迁移完成后，这两份文件自然成为新仓库 `docs/` 的一部分（Task 2 的 robocopy 会合并 `docs/`）。

---

## 4. 裁决（C1–C10，已定稿；与用户后续指示冲突时以用户为准，并在 `docs/` 留裁决记录）

| 编号 | 裁决 | 关键理由 |
| --- | --- | --- |
| C1 | Tauri `identifier` 改为 `com.fluxfile.app`；旧值下沉为 `src-tauri/src/legacy_paths.rs` 里的**只读** legacy 常量 | 用户要求「个人资料自动迁移」；identifier 不变则新目录名仍带旧品牌，迁移无意义 |
| C2 | 迁移**只复制、不删除**，旧目录原地保留，新目录写 `migration-v1.json` 标记 | 可回退；旧目录清理由用户验收通过后手动执行 |
| C3 | 主 exe `alpha-file-manager.exe` → `fluxfile.exe`；启动器 → `fluxfile-launcher.exe`；**MSIX 别名 `sigma-file-manager.exe` 保持不变** | 别名是 Windows 商店侧对外契约，改了打断已装商店版 |
| C4 | 版本 `4.0.6` → `5.0.0` | 品牌 + 安装目录 + identifier 全变，属 breaking |
| C5 | 站点**新旧并存**：新路径 `/fluxfile/` 为主，旧路径 `/alpha-file-manager/` 保留 | 删旧路径 = 断掉 4.0.6 及更早用户的升级通道 |
| C6 | 跨品牌兼容 = **旧 manifest 指新安装包** + **新安装器加跨品牌卸载补丁** | 二者缺一不可：前者让老版本看得见，后者让新安装器能清掉旧安装 |
| C7 | `gh repo rename FluxFile`（GitHub 自动重定向旧链接），origin 同步改；upstream 不动 | fork 关系不变 |
| C8 | winget `kizemo.AlphaFileManager` → `kizemo.FluxFile`（视为新包） | 与 breaking 版本策略一致 |
| C9 | **显式改写** AGENTS.md 的品牌铁律与受保护常量清单 | 旧铁律「品牌名固定 Alpha File Manager…不再讨论」与本任务直接冲突，不改写会让后续会话按旧锁执行 |
| C10 | 内部标识符统一改名，但保留白名单（上游 URL、mDNS 服务名、legacy 常量、扩展 id、历史文档） | 品牌一致是明确诉求；机械替换 + 门禁兜底 |

---

## 5. 下阶段：14 个 Task（索引，细节以计划为准）

| # | Task | 产出 | 关键门禁 |
| --- | --- | --- | --- |
| 1 | 基线快照与工作树收口 | `docs/rebrand-baseline-2026-12-08.md`、标签 `pre-fluxfile-rebrand`、提交全部 248 项改动 | 记录**真实**退出码，不写「通过」 |
| 2 | 仓库迁移到 `F:\soft\00selfmade\FluxFile` | 新路径仓库；旧目录改名保留为 `sigma-file-manager.pre-fluxfile` | 两处 HEAD 一致、`git status` 为空 |
| 3 | 品牌标识常量改造 | `legacy_paths.rs`、`productName`/`identifier`/语言包/升级检测常量 | `npm run check` + `cargo test --lib` 双绿 |
| 4 | 可执行名与安装器产物名 | `fluxfile.exe` / `fluxfile-launcher.exe`（MSIX 别名不动） | CI 里的硬编码 exe 名同步 |
| 5 | 个人资料自动迁移模块 | `src-tauri/src/data_migration.rs` + 3 条测试 | 复制 / 目标非空则跳过 / 旧目录被清空时用备份兜底 |
| 6 | NSIS 跨品牌升级补丁 | 备份 → 读旧卸载键 → 调旧卸载器 → 清旧键 | 补丁必须在调旧卸载器**之前**（有静态测试钉住） |
| 7 | 站点双路径与发布脚本 | 新站目录 + 双写 manifest | 安装包先、version.json 最后 |
| 8 | 图标重制 | 1024 母版 + `npm run tauri:gen-icons` | 不手绘 PNG |
| 9 | GitHub 改名 / 简介 / Release | 仓库 `kizemo/FluxFile` | **对外发布，需用户授权** |
| 10 | winget 清单 | `docs/winget/manifests/k/kizemo/FluxFile/5.0.0/` 四份 yaml | SHA256 当场回读，勿抄 |
| 11 | 文档口径 | AGENTS.md 铁律改写、README 双版、CHANGELOG 顶部新增 | `verify:readme` / `verify:changelog-language` |
| 12 | 打包与真机验收 | `reports/rebrand-acceptance-2026-12-08.md` | 4.0.6 → 5.0.0 就地升级 + 资料迁移逐条判定 |
| 13 | 站点发布 + GitHub Release | 线上可下载 | **对外发布，需用户授权** |
| 14 | 接力链自举 | `docs/relay.json` + 五个路径文件 + 阶段说明 + 收口台账 | DryRun exit 0 → 正式起链 exit 0 |

**起手（Task 1）第一个动作**：把 248 项未提交改动**全部提交**到 `main`（提交标题英文），再打标签 `pre-fluxfile-rebrand`。理由：迁移要搬的是干净树，且用户「未 push、不打 tag」的现状要在迁移后仍然成立 —— **迁移过程中不 push、不打 tag**，除非用户另行授权。

**Task 12 可复用的现成物料**：W-24 轮已产出 4.0.6 安装包 `Alpha File Manager_4.0.6_x64-setup.exe`（46,985,975 B），其完整 SHA256 记在 `.superpowers\sdd\2026-12-03-ui-design-tokens-theme-unification\progress.md` 的 W-24 条目里 —— **必须当场回读，勿抄截断值**。

---

## 6. 接力链：装置现状与起环口令

### 6.1 装置文件（本项目自带，起环权在项目内）

| 文件 | 作用 |
| --- | --- |
| `docs/relay/start-relay.ps1` | 启动器（唯一入口）：`-Target` / `-PlanDoc` / `-MaxStages` / `-ExpectedHostProject` / `-InitiatorSession` / `-AllowHostMismatch` / `-EphemeralWorkspace` / `-DryRun` |
| `docs/relay/relay-lock.ps1` | 锁协议：`prespawn` → 拿 `SPAWN_PERMIT` + nonce → 起下一环 → `verify -SessionId -Nonce` → 失败则 `release` |
| `docs/relay/relay-ledger.ps1` | 台账写入门（append-only + CAS），**台账禁止手工编辑** |
| `docs/relay/relay-spawn.ps1` | spawn 驱动 |
| `docs/relay.json` | 台账真源（status / current_stage / max_stages / chain_id / workspace_dir / host_workspace_dir / stages / sessions / notes） |
| `docs/relay/host-project.txt` | 宿主 project 行（逐字，迁移后要改） |
| `docs/relay/next-relay-prompt.txt` | 每环 prompt（WORKSPACE + 11 条 READ FIRST） |
| `docs/relay/ACTIVATION-PROMPT.txt` | 起链口令模板（含完整命令与 SPAWN_RULE） |
| `docs/relay/chain-context.md` | CONTEXT 段 |
| `docs/relay/install-report.md` / `install-dryrun.txt` / `archive/**` | **历史记录，不得改写** |

### 6.2 台账写入配方（从 `start-relay.ps1` 打印的规则原文抄）

1. `pwsh -NoProfile -File docs\relay\relay-ledger.ps1 -Action status`，读 `LEDGER_STATE` 行里的 `sha256=`；
2. 在 `docs\relay\` 下写 **ASCII JSON patch**，只用这些 append-only 动作：`stage_done` / `stage_fields` / `append_stage` / `sessions_append` / `notes_append` / `ledger_docs_append` / `blocked_on_append` / `set_status` / `bump_current_stage` / `next_session_id`；
3. 同一命令加 `-DryRun` 先校验；
4. 加 `-Action commit` 并附上**同一个** sha256 提交。sha 变了说明台账被挪动 → 重读 status、重建 patch、重试一次。
   退出码：`0` committed / `2` bad argument / `3` refused（CAS 冲突或规则违反）/ `4` lock timeout / `5` unreadable patch。
   `status=running` 专留给起链的人。门禁拒绝且满足不了 ⇒ **停下报告，不要手改台账**。

### 6.3 起环口令（迁移完成后用；逐字照抄，路径按盘上实况替换）

```powershell
# ① 先把新仓库注册成宿主 project（F:\soft\00selfmade\FluxFile），再改 docs\relay\host-project.txt
# ② 干跑
pwsh -NoProfile -ExecutionPolicy Bypass -File "F:\soft\00selfmade\FluxFile\docs\relay\start-relay.ps1" `
  -Target "FluxFile rebrand" `
  -PlanDoc "F:\soft\00selfmade\FluxFile\docs\plan-2026-12-08-fluxfile-rebrand.md" `
  -MaxStages 14 `
  -ExpectedHostProject "<docs\relay\host-project.txt 的内容，逐字复制>" `
  -InitiatorSession "<本会话 id>" `
  -DryRun

# ③ 去掉 -DryRun 正式起链
```

闸门与硬规则：
- 起链**必须走启动器**，**禁止手写 `session_create`** 起链；若启动器要求人工 spawn，按 `docs/relay/ACTIVATION-PROMPT.txt` 的 `SPAWN_RULE` 段执行，并紧接 `relay-lock.ps1 -Action prespawn -Stage <n>` → `-Action verify -SessionId <id> -Nonce <nonce>`；失败则 `-Action release` 后诚实报告，**不重试**。
- `workspace_dir` 必须与宿主 `project_list` 某行**逐字相等**（反斜杠绝对路径、大小写一致），**禁传 `project`**（宿主会小写该参数并新建第二个几乎空的侧栏项目）。
- 退出码契约：`0` 成功 / `2` 工作区非法（含宿主 project 不匹配）/ `3` 已有链在跑 / `4` 锁拿不到。
- 迁移期间**先不启动新链**：旧链 `relay-chain-20261201-151519` 状态为 `done`（5/5），但 `docs/relay/.relay.lock` 与 `.spawn-permit.json` 可能仍留有旧路径 —— 起新链前先确认锁已释放。

---

## 7. 携带遗留项（更名**不得**吞掉这些）

这些是上一条 UI 规范统一链（`handoff-2026-12-03-ui-design-tokens-theme-unification.md`）的未结项，迁移后继续在 `docs/open-items-2026-11-24.md` 里：

| 编号 | 状态 | 内容 |
| --- | --- | --- |
| W-22 | 未决 | 20 个新增 i18n key 在 15 个非中英文语言包里仍是英文兜底，待人工翻译（17 包 key 集合已与 `en.json` 一致、无空串） |
| W-23 | **未解决·阻塞真机视觉层** | WebDriver 真机视觉层在 Windows 上无法建立会话（`session not created: DevToolsActivePort file doesn't exist`）；两处 `DevToolsActivePort` 均不存在；2026-12-08 17:19 那次曾绿（`task17-wdio-run8b.log` `6 passing`、5 帧 `DIFF pixels=0`），红跑均伴随 `orphan webview cleanup: killing 5 / killed 1`；根因假设见 §2.3 |
| W-24 | ③已修，①②待裁决 | axe 违规 3 条：① `color-contrast`（serious，3 节点）② `image-alt`（critical，2 节点，target 含 `.settings-header__logo--light`）③ `aria-input-field-name`（serious，10 节点=settings 页滑块拇指）—— ③ 已用 `aria-labelledby` 修完（提交 `ce920300`，零新增 i18n key），真机 UIA 复验 `SLIDERS total=10 unnamed=0`；**①②仍待用户裁决** |
| W-25 | 待裁决 | gate4 对 base 两主题实测对比度 `4.249 / 4.098 / 3.013` 低于 GC#4 的 4.5:1 阈值；base 两主题的 `--brand-steel` 无渲染消费点，而 `docs/brand/DESIGN.md:9` 要求「每套主题至少一处渲染精确钢蓝」⇒ base 不得读作已豁免 |

**与更名的交叉影响（必须留意）**：
- W-24② 的 target 含 `.settings-header__logo--light` ⇒ **图标更名后 axe 报告需重跑**，旧报告 `docs/brand/axe-report.json`（26,169 B，mtime 2026-12-08 17:19:11）在换标识后即失效。
- W-23/W-24 的取证路径 `%APPDATA%\com.sigma-file-manager.app\...` 在更名后变为 `%APPDATA%\com.fluxfile.app\...`；取证脚本与文档里的旧路径要同步（Task 5 的 legacy 兼容只保证**旧数据还在**，不保证**新路径下旧脚本还能跑**）。
- W-25 的裁决依赖 `docs/brand/DESIGN.md` 的主题口径；品牌更名若顺带改主题命名/品牌色 token，会扩大 W-25 的影响面 —— **本次更名不要顺手动主题观感**。

---

## 8. 证据路径（全部绝对路径，迁移后前缀变为 `F:\soft\00selfmade\FluxFile`）

| 内容 | 路径 |
| --- | --- |
| 计划真源 | `F:\soft\00selfmade\FluxFile\docs\plan-2026-12-08-fluxfile-rebrand.md` |
| 本交接 | `F:\soft\00selfmade\FluxFile\docs\handoff-2026-12-08-fluxfile-rebrand.md` |
| 上一链交接（UI 规范） | `docs\handoff-2026-12-03-ui-design-tokens-theme-unification.md` |
| 未结项台账 | `docs\open-items-2026-11-24.md`（W-22 / W-23 / W-24 / W-25） |
| 上一链进度 | `.superpowers\sdd\2026-12-03-ui-design-tokens-theme-unification\progress.md`（末尾 W-24 条目） |
| 项目宪章 | `AGENTS.md`（§0.2 铁律 —— 本次需按 C9 改写；末尾「自动接力（Relay）—— 硬规则」） |
| 接力协议 | `docs\AGENT-RELAY.md`、`docs\RELAY-ADAPTATION.md`、`docs\RELAY-SOP.md` |
| 接力台账 / 装置 | `docs\relay.json`、`docs\relay\*` |
| 唯一允许的打包脚本 | `.superpowers\sdd\build-fb4.cmd`（纯 ASCII、Rust 1.90、判 `BUILD_EXIT=`） |
| 站点源目录 | `E:\办公文件\L1网站\alpha-file-manager\`（新：`E:\办公文件\L1网站\fluxfile\`） |
| 新图标素材（未跟踪，需 `git add`） | `src\assets\icons\FluxFile图标.png`（1536×1536）、`src\assets\icons\FluxFile图标.psd`（10,302,021 B） |

---

## 9. 本轮工具坑（勿重试）

1. `Select-String` 的 pattern 里同时出现 `Delete` / `RMDir` / `Run\b` 会被权限门判成删除类命令并拦截 ⇒ 拆成多条独立命令，或改用 `grep` 工具（ripgrep）搜内容。
2. `Select-String -Path (Get-ChildItem ... | Select -Expand FullName)` 配 `-ExcludeDirectory node_modules,.git,dist,release,reports,target` 过滤后**命中 0 条**（过滤过头）⇒ 用 `grep` 工具（ripgrep）更可靠。
3. `Get-ChildItem .github -Recurse -File` 返回空（隐藏目录需 `-Force`）⇒ 改用 `cmd /c dir /b /s`。
4. `Get-ChildItem docs\winget -Recurse -File` 顶层显示同名重复文件，实际结构是 `docs/winget/manifests/k/kizemo/AlphaFileManager/<版本>/`。
5. `Get-ChildItem -Recurse` 扫 `node_modules`/`target` 会让命令跑很久并被转后台 ⇒ 仓库体积至今未测出，迁移按「可能很大」处理（robocopy 排除可重建目录）。
6. axe 报告顶层是**数组**（元素即 violation），`$axe.violations` 恒为空 ⇒ 上一轮「不能为空数组建立索引」即此坑。
7. `task_output` 的 `wait_ms` 必须传 JSON 整数，传字符串 `"30000"` 直接校验失败。
8. hook 的「调用预算」计数为**会话累计值**，未见重置。

---

## 10. 禁止事项（执行期红线）

1. 禁止读取 `maintenance\task-state\LATEST.md` 等**其它项目**的交接卡；结论一律写进本仓库 `docs/`。
2. 禁止手写 `session_create` 起接力链（必须走 `docs/relay/start-relay.ps1`）。
3. 禁止把 `tauri dev` 的界面结论当验收依据（只认 `npm run tauri:build` 产物）。
4. 禁止手工编辑 `docs/relay.json` 台账（必须走 `relay-ledger.ps1` 门禁）。
5. 禁止删除旧仓库副本 `sigma-file-manager.pre-fluxfile`（保留到 Task 12 全绿且用户确认）。
6. 禁止删除 legacy 数据目录（`%APPDATA%\com.sigma-file-manager.app` / `%LOCALAPPDATA%\com.sigma-file-manager.app`）—— 迁移只复制。
7. 禁止在未获用户明确授权时执行对外发布（GitHub Release、站点上传、winget 提交）。
8. 禁止改 mDNS 服务名、禁止改 `upstream` remote、禁止改扩展 id（`kizemo.git` / `kizemo.focus-sync`）。
9. 禁止在更名过程中顺带修改主题观感（会扩大 W-25 的影响面）。
10. 禁止把压缩摘要 / 旧报告里的数字当成实测值抄进台账（字节数、SHA、节号、行号一律当场回读盘上产物）。

---

---

## 11. 执行进展台账（2026-12-09 起，逐 Task 追加）

> 本节自带完整背景、目标、进度、计划与裁决：新会话读到这里即可继续，**不需要回翻派工书或摘要**。
> 所有数字均为 2026-12-09 当场从盘上产物回读，非抄自历史报告。

### 11.1 总目标（背景）

把桌面文件管理器 **Alpha File Manager** 改名 **FluxFile**，并把改名后所有对用户可见的东西（窗口标题、任务栏、开始菜单、安装程序、任务栏图标、更新通道、仓库链接、界面文案、局域网分享页）一并换掉；同时保证三件事：① 老用户的个人资料（主题、语言、默认目录、收藏夹、批量重命名历史、搜索索引、扩展设置）不丢；② 4.0.6 能**原地升级**到 5.0.0；③ 受保护常量（mDNS 服务名、MSIX 应用执行别名、legacy 数据目录名、Tauri identifier 之外的旧身份只读档案）不被误改。计划真源：`F:\soft\00selfmade\FluxFile\docs\plan-2026-12-08-fluxfile-rebrand.md`（§3 Task 1–14）。

### 11.2 已完成 Task 1–6（含验证证据）

| Task | 内容 | 提交 | 验证 |
| --- | --- | --- | --- |
| 1 | 改名前快照：提交 248 项改动 + 打标签 `pre-fluxfile-rebrand` | `dc363164` → 基线记录 `25cbc0fe` | `npm run check` 退出码 0；基线文档 `docs/rebrand-baseline-2026-12-08.md`（13,449 B） |
| 2 | 仓库迁移到 `F:\soft\00selfmade\FluxFile`（旧目录改名保留为回退副本，未删除） | `d61e2685` | `npm run check` 退出码 0；`cargo test --lib` 1901 passed / 0 failed / 6 ignored；迁移记录 `docs/migration-2026-12-09-repository-relocation.md`（6,813 B） |
| 3 | 核心身份改造（见 11.3） | `15a1458e` | `npm run check` 退出码 0（382 个测试文件 / 4113 个用例全过）；`cargo test --lib` 1901 passed / 0 failed / 6 ignored |
| 4 | 可执行文件名、安装器产物名与默认文件管理器命名（见 11.4） | `0d1e1125` | `npm run check` 退出码 0（382 个测试文件 / 4113 个用例全过）；`cargo test --lib` 1901 passed / 0 failed / 6 ignored（退出码 0） |
| 5 | 个人资料自动迁移模块（Rust 侧，见 11.9） | `3a05a276` → 修复 `34716346` → 复审后修复 `0cc9c779` | `cargo test --lib` 退出码 0（**1912** passed / 0 failed / 6 ignored；迁移测试 11 个全过）；`npm run check` 退出码 0；任务级复审 **PARTIAL**（2 Important + 5 Minor）→ 已逐条修完；**未做真机验收**（见 11.9 遗留项） |
| 6 | NSIS 跨品牌升级（备份旧数据 → 调旧卸载器 → 清旧键，见 11.10） | `3e0bb08f` | `npm run check` 退出码 0（**383** 个测试文件 / **4124** 个用例全过）；`cargo test --lib` 退出码 0（**1912** passed / 0 failed / 6 ignored）；`npm run tauri:build` 退出码 0（makensis 用改后脚本编出安装包，46,998,398 B / SHA256 `B177CBE9…1CFA4`）；**未做真机安装验收**（见 11.10 遗留项） |

### 11.3 Task 3 做了什么（细节）

- 新增 `src-tauri/src/app_identity.rs`：`IDENTIFIER = "com.fluxfile.app"`、`PRODUCT_NAME = "FluxFile"`（单一真源）。
- 新增 `src-tauri/src/legacy_paths.rs`：旧品牌**只读档案**（`com.sigma-file-manager.app` / `Alpha File Manager` / 卸载键 / MANU 键 / 安装目录名 / 旧主二进制名 / `sfm.local`），注释标注每个值的盘上实测来源；只允许读旧位置与迁移，禁止用于新写入。
- `tauri.conf.json`：`productName`、三窗口 title、`identifier` 全部换新。
- `src-tauri/Cargo.toml`：包名 `alpha-file-manager` → `fluxfile`、lib 名 `sigma_file_manager_lib` → `fluxfile_lib`、版本 4.0.6 → 5.0.0；`npm run sync-version` 已把 3 个 Cargo.toml 同步到 5.0.0。
- `package.json`：name `sigma-file-manager` → `fluxfile`、版本 → 5.0.0、补 description、仓库链接 → `kizemo/FluxFile`。
- 前端：17 个语言包、`src/**` 其余 17 个文件、`index.html`、`public/startup-recovery.js` 全部替换；`CHANGELOG.md` 顶部新增 `## [5.0.0] - December 2026` 英文条目（`verify:changelog` 强制要求当前版本有条目）。
- 更新链路：`app_updater.rs` 的站点地址 / GitHub API / Release 页 / UA 全部换新，下载域名白名单（`www.aiec.fun`、`aiec.fun`、`github.com`、`api.github.com`、`objects.githubusercontent.com`）**未放宽**。
- 后续补修：MCP 三处中文提示语、渲染崩溃对话框、阿里云 / OneDrive 的 UA、局域网分享页标题与页头、剪贴板临时目录名、终端哨兵名、`version_json.rs` 站点注释、MS Store 版默认文件管理器提示语。
- 只读回退：`batch_rename/history.rs` 增加 `legacy_history_file()`，当前品牌目录没有历史文件时**只读**旧品牌目录，不删不迁。

### 11.4 Task 4 做了什么（细节）

提交 `0d1e1125 feat: rename binaries and default file manager assets`，19 files changed / 329 insertions(+) / 71 deletions(-)。

- **主 exe**：`fluxfile.exe`。由 Cargo `[package] name = "fluxfile"` 决定（`tauri.conf.json` 无 `mainBinaryName`，不需要额外配置）。
- **启动器**：`src-tauri/default-file-manager-launcher/Cargo.toml` 的 `[package] name` 与 `[[bin]] name` 改成 `fluxfile-launcher`，产物 `fluxfile-launcher.exe`；`src-tauri/build.rs` 5 处（产物名 / `-p` 参数 / panic 文案）同步改。
- **启动器新旧名分离（本轮关键裁决）**：原代码里「当前部署路径」与「legacy 部署路径」**共用同一个启动器文件名常量**。只改共用常量会让老安装（`LauncherRegistryOwner::Legacy`）指向不存在的文件名，连带 legacy 迁移与「恢复原默认文件管理器」失效。因此**新增** `LEGACY_DEFAULT_FILE_MANAGER_LAUNCHER_FILE_NAME = "sigma-file-manager-launcher.exe"`（`src-tauri/src/windows_installation.rs`），`legacy_deployed_launcher_path()` 改用该常量，`DEFAULT_FILE_MANAGER_LAUNCHER_FILE_NAME` 改为 `"fluxfile-launcher.exe"`。
- **默认文件管理器数据目录名**：`src-tauri/default-file-manager-common/src/lib.rs` 的 `DEFAULT_FILE_MANAGER_DATA_DIR_NAME`：`com.sigma-file-manager.default-file-manager` → `FluxFile`；`LEGACY_DEFAULT_FILE_MANAGER_DATA_DIR_NAME = "Sigma File Manager"`（legacy 读路径）**保持不变**。crate 名 `sfm-default-file-manager-common` 不改（内部 crate，改名会扩散写集），只改 description。
- **MSIX 应用执行别名**：`src-tauri/gen/windows/bundle.config.json` 的 `appExecutionAliases[0].alias = "sigma-file-manager.exe"` **保持不变**（计划 C3 裁决：商店侧对外契约）；同文件 `executable` → `fluxfile.exe`、`identifier` → `6609AlekseyHoffman.FluxFile`。Rust 侧 `APP_EXECUTION_ALIAS_FILE_NAME` 未动。
- **进程名 / MCP 键名**：`src-tauri/src/orphan_webview.rs` 5 处 `alpha-file-manager.exe` → `fluxfile.exe`；`src-tauri/src/lib.rs` 7 处 argv[0] 测试夹具；`src-tauri/src/webview_guard.rs` 1 处注释；`src-tauri/src/mcp/clients.rs` 14 处（`SERVER_NAME` → `fluxfile`，`BACKUP_SUFFIX = ".alpha-mcp.bak"` 保留为内部存储键）；`src-tauri/src/mcp/auth.rs` 2 处。
- **设备事件名**：`src-tauri/src/device_events.rs` 的 `AlphaFileManagerDeviceEvents` → `FluxFileDeviceEvents`。
- **文案**：启动器 MessageBox 4 处、`src-tauri/src/default_file_manager.rs` 6 处当前产品文案 → FluxFile。**legacy 语义文案一律保留**：`default_file_manager.rs` L201 / L208 / L359 的 "Legacy Sigma File Manager ..."、L641 的 `C:\Program Files\Sigma File Manager\sigma-file-manager.exe` 夹具、`windows_installation.rs` 的 legacy 目录名与 MSIX 路径夹具、`src-tauri/src/legacy_paths.rs` 全部旧身份只读档案、`src-tauri/src/startup_probe.rs:9` 的历史崩溃分析注释、`src-tauri/src/lan_share/types.rs` 的 `MDNS_INSTANCE_NAME`（受保护常量）。
- **CI**：`.github/workflows/ci.yml` 2 处 exe 名 → `fluxfile.exe`；**另修 2 处 `com.sigma-file-manager.app` → `com.fluxfile.app`**（Task 3 改 identifier 后遗留的死检查，改前 e2e 泄漏检查恒空）。
- **`.gitignore`**：新增 `/release/FluxFile_*.exe`（旧的 Alpha/Sigma 规则保留）。
- **残留扫描产物**：`reports/default-file-manager-names.txt`（236 条命中，计划 Step 2 要求）。
- **无需改动**：handoff 旧 §11.6 点名的 `src-tauri/src/default_file_manager/registry.rs` 实测**无任何品牌串或 exe 名引用**（启动器路径只存在于 `windows_installation.rs`），故本轮未动。

### 11.5 残留品牌串归类（Task 3 Step 8 证据）

- 原始扫描：`reports/rebrand-leftover-scan.txt`（996 行，git grep，排除 `docs/`、`CHANGELOG.md`、`legacy_paths.rs`）。
- 归类表：`reports/rebrand-leftover-classification.md`，12 个桶：KEEP（上游致谢 / 受保护常量 / 历史发版说明 / 验收留证 / 内部包名与存储键）87+3+199+143+14 行；Task 4（可执行名、默认文件管理器命名）61+3 行；Task 6（NSIS 与安装器脚本）105 行；Task 7/10（站点、发布脚本、CI、winget、flatpak、snap）66 行；Task 11（文档、扩展侧车、E2E 配置）187+6+106 行；另有 16 行归入「待人工确认」桶，逐条处置已记录在 `reports/rebrand-leftover-classification.md` 的 M 段（分别是：内部存储键、MSIX 别名、Cargo.lock 子 crate 名、旧站点路径夹具、旧 identifier 路径夹具、历史崩溃分析注释、内部包名路径别名）。
- **判定口径**：核心代码（`src/`、`src-tauri/src/`、`src-tauri/assets/`、`tauri.conf.json`、`build.rs`）中已无 `Alpha File Manager` / `AlphaFileManager` / `alpha-file-manager` 残留；剩下的都在下面这些桶里。

### 11.6 对外发布授权（用户已给出）

**2026-12-09 用户在会话内明确授权**：Task 9 / Task 13 涉及的对外发布动作——`gh repo rename FluxFile`、更新仓库简介、`git push origin main` + 打 `v5.0.0` 标签、创建 GitHub Release、上传安装包到站点并双写 `version.json`——**到了就执行，无需再次询问**。授权仅覆盖上述四类动作；其它不可逆操作（删用户数据、付费、其它对外发布）仍需单独确认。

当前 `origin` 仍是 `https://github.com/kizemo/alpha-file-manager.git`、`upstream` 仍是 `https://github.com/aleksey-hoffman/sigma-file-manager.git`（红线：upstream 不得改）。GitHub 改名后 origin 的 URL 会自动跟随，但本地 remote 需在 Task 9 一并核对。

### 11.7 当前状态与下一步

- 仓库根：`F:\soft\00selfmade\FluxFile`。**代码 HEAD = `3e0bb08f`**（Task 6 跨品牌升级）；前序代码提交：`0cc9c779` = Task 5 第二轮修复、`34716346` = Task 5 修复轮、`3a05a276` = Task 5 实现轮、`0d1e1125` = Task 4。
- 旧仓回退副本：`F:\soft\00selfmade\filemanager\sigma-file-manager.pre-fluxfile`（**保留，不删**，红线第 5 条）。
- **Task 6 已完成**（细节见 11.10）：写集 = `src-tauri/installer/installer.nsi`、`src-tauri/installer/hooks.nsh`、`src-tauri/installer/kill-app-tree.ps1`、`src-tauri/src/legacy_paths.rs`（顺带修 2 个漏反斜杠常量）、新建 `src-tauri/installer/__tests__/fluxfile-cross-brand.test.ts`、`CHANGELOG.md`（5.0.0 新增 1 条用户可见说明）；提交 `3e0bb08f`；`npm run check` / `cargo test --lib` / `npm run tauri:build` 三项全绿。
- **Task 4 遗留的「安装器旧 exe 名」硬依赖已随 Task 6 一并处理**：`kill-app-tree.ps1` 的 `$AppImages` / `$toVerify` 增加 `fluxfile.exe`；`hooks.nsh` 清理老 exe 的前置条件由 `$INSTDIR\alpha-file-manager.exe` 改为 `$INSTDIR\${MAINBINARYNAME}.exe`，并保留 `alpha-file-manager.exe` / `sigma-file-manager.exe` 两个删除分支（升级后不残留双 exe）。`src-tauri/installer/__tests__/focus-sync-standalone-installer.test.ts` 的旧名断言仍然成立（全量单测已验证）。
- **仍属 Task 11 的旧名残留**：`extensions/kizemo.focus-sync` 侧的 `kill-sigma.ps1` / `reopen-sigma.ps1` 仍指向旧 exe 名与旧品牌文案；本轮按计划未越界改扩展目录。
- 下一步：**Task 7 站点双路径与发布脚本** —— 计划真源 `docs/plan-2026-12-08-fluxfile-rebrand.md` §3 Task 7（L999 起）。写集：`scripts/release-publish.mjs`、`scripts/release/upload-one.py`，新建站点目录 `E:\办公文件\L1网站\fluxfile\`（`index.html` / `download.php` / `.htaccess` / `count-lib.php` / `download-count.php` / `version.json`）。**属 §11.6 已获授权的对外发布动作，到点直接执行、无需再问。**

### 11.8 本轮新增工具坑（勿重试）

1. **bash 里 `Set-Location` / `cd` 之后再写文件会被权限门拦**（`write/delete targets cannot be verified safely after a command working directory change`）⇒ 一律用绝对路径、`git -C`、`npm --prefix`，不要在命令里切换工作目录。
2. `npm run sync-version` 会把 **3 个** Cargo.toml 的版本一起同步（两个子 crate 也升到 5.0.0），不是只改主 crate。
3. 改了 Cargo 包名后 `Cargo.lock` 会被 cargo 自动改写；`cargo test --lib` 复用旧 target 目录时**不需要**再 `cargo clean -p tauri`（tauri build 缓存已按新路径重建过）。
4. 批量替换脚本会对「每个文件 × 每个模式」各打一行 SKIP，报告会有 3700+ 行噪声；真正要看的只有 `MISS`（文件不存在）与改完后的残留扫描结果。
5. 改名后 `tauri.conf.json` 的 `identifier` 与 Rust 侧常量必须**逐字一致**（`orphan_webview.rs` 有单测直接比对文件内容），改任一侧都要同步改另一侧。
6. `git commit` 前会提示 `reports/*.txt` 的 CRLF→LF 转换警告（无害），但 `reports/` 下的大扫描文件会一并进版本库（本次提交含 3 个报告文件）。
7. **`.cmd` 里不能用括号块包住需要读 `%ERRORLEVEL%` / `%LOG%` 的命令**：cmd 块内变量在解析期展开 ⇒ 读到的永远是块外的旧值。本轮给 `.superpowers/sdd/build-fb4.cmd` 加 `cargo-test` 模式时用 `goto :cargo_test` 标签避开。
8. **本机 `cargo` 不在 PATH**：`C:\Users\Duanyi\.cargo\bin` 里只有 `rustup.exe` 与 tauri CLI，真实 cargo 在 `C:\Users\Duanyi\.rustup\toolchains\1.90.0-x86_64-pc-windows-msvc\bin\cargo.exe`；stable 工具链的标准库是残缺桩，必须走 `build-fb4.cmd` 锁 1.90 + 注入 MSVC。
9. **命令根本没启动时，`*>` 重定向不会留下任何输出、`$LASTEXITCODE` 也是空**（不是 0，是空）⇒ 判断「命令没跑起来」要看日志文件大小 + `Get-Command cargo` 是否为空，不要拿 `$LASTEXITCODE` 判。
10. `read` 工具读大文件会截断（handoff 33,937 B 截断在 240 行前、plan 60,318 B 截断在 302 行前）⇒ 用 `offset` / `limit` 分段读。
11. `grep` 工具搜整个仓库会命中大量历史文档 / README / CHANGELOG 且输出被截断 ⇒ 必须按目录 + 精确 pattern 搜。
12. **`grep` 的命中数要逐条数**：`src-tauri/src/mcp/clients.rs` 我先数成 13、实际 14（多出的是 L492）⇒ 用带命中数断言的脚本替换，命中数不符即退出码 1 且不写文件，不要靠肉眼数。
13. `task_output` 的 `wait_ms` 必须传 JSON 整数（上限 30000）；等长任务只查**同一个** task_id，前台等待超过 60 秒会被系统转成**新的**后台任务，越等越多、收不了尾。
14. **子代理可能被 Token Plan 配额掐断**（错误文本形如「已达到 Token Plan 用量上限：请升级 Token Plan 套餐或购买积分补充用量。(2056)」）⇒ 它可能在调查阶段就退出、**一个文件都没落**。派发后立刻跑 `git status --porcelain` 验工作区：为空即「没落任何文件」，此时**由控制者自己实施**（重派大概率再撞同一上限，别在同一堵墙上撞第二次）。
15. **Tauri v2 的 `.setup()` 回调在 `.build()` 内部执行** ⇒ `.build()` 返回的 `App` 句柄在 setup 之后才可用；任何需要 `App` 句柄的初始化（目录解析、迁移、preload）必须放进 `setup_handler`，**不能挂在 `.build()` 之后**。`setup_handler` 内的调用顺序即启动顺序：`startup_storage_bootstrap::start_preload`（生成前端首屏快照）若排在资料迁移之前 ⇒ 首屏快照里就是迁移前的旧资料。
16. `*>` 重定向只重定向输出、**不写退出码** ⇒ 日志末尾要自己追加一行 `check exit code: N`（用 `$LASTEXITCODE` 取），否则事后无法从日志判断门禁是否通过。
17. **派发评审子代理前先把评审包（`git diff <base>..<head>`）落成文件，并把绝对路径写进 prompt**；只给提交号的话子代理会自己翻 git history，容易跑偏到无关提交上。

### 11.9 Task 5 做了什么（个人资料自动迁移模块，细节）

**背景与目标**：老用户（4.0.6 已装）原地升级到 FluxFile 5.0.0 后，主题、语言、默认目录、收藏夹、批量重命名历史、搜索索引、扩展设置**不丢**；旧品牌目录**原地保留**可回退；目标已有文件**不得覆盖**；**禁止删除** legacy 数据目录。

**写集**：恰 2 个文件 —— 新建 `src-tauri/src/data_migration.rs`（465 行）、改 `src-tauri/src/lib.rs`。实现提交 `3a05a276`，修复提交 `34716346`。

**跨 Task 硬契约（Task 6 依赖，不得改动）**：

- 迁移标记文件名固定 `migration-v1.json`；`write_marker` / `marker_exists` / `migrate_legacy_data` / `legacy_data_dirs` / `backup_data_dirs` 的公开签名逐字不变。
- `legacy_data_dirs()` / `backup_data_dirs()` 返回顺序固定 **[Roaming, Local]**；备份根固定 `%TEMP%\FluxFileLegacyBackup\{Roaming,Local}`。
- 旧品牌只读来源：`%APPDATA%\com.sigma-file-manager.app`、`%LOCALAPPDATA%\com.sigma-file-manager.app`（`legacy_paths::LEGACY_IDENTIFIER = "com.sigma-file-manager.app"`）。
- **Task 6 必须把旧品牌数据写进上面的备份目录，且必须在旧卸载器清空旧 AppData 之前** —— 否则 backup 兜底源永远不存在，老用户资料全丢。

**迁移语义**：**只复制、不删除**；旧目录原地保留；目标已存在文件不覆盖；排除可重建物（目录 `EBWebView/`、`icon-probes/`，文件 `*.log`）；**要迁** `user-data/`、`extensions*/`、`global-search/`、`image-thumbnails/`、各 `*-login-profile/`、`logs/batch-rename-history.json`、`remote-credentials.json`、`remote-known-hosts.json`（后两者落在 app-data 目录**根**，新旧品牌同构；DPAPI 按用户加密、不绑路径）。

**行为矩阵**（`migrate_one()`，每对目录独立判定）：

| 情形 | 结果 | 是否写标记 |
| --- | --- | --- |
| 源目录不存在 / 无用户资料 | `no-legacy-source` | 否 |
| 标记 `migrated:true` | `already-migrated` | 已有 |
| 标记 `migrated:false` | **续传**（只补缺失文件，不受占用检查阻挡） | 续写 |
| 无标记 + 目标被占用 | `target-not-empty`，跳过 | **否**（不把「未迁」记成「已迁」） |
| 复制了 0 个文件 | `nothing-to-migrate` | 否 |
| 有失败项 | `partial:true` + `failures` 明细 | 是（可续传） |
| 全部成功 | `migrated:true` | 是 |

- **「占用」判定**（`target_is_occupied()`）：目标里除下列**应用自造脚手架**以外的任意条目 ⇒ 判占用并跳过。脚手架豁免：目录 `EBWebView`、目录 `icon-probes`、直接子项全是 `*.log` 的目录（如 `logs/`）、文件 `*.log`。不豁免的话，应用每次启动自建的 `logs/`、`icon-probes/` 会让真机迁移**永远被跳过**。
- **标记按配对写**（legacy 与 backup 可能指向同一目标），不是全局聚合。
- 符号链接 / 特殊文件**不再静默跳过**，记进 `failures`。

**调用点与顺序（F6，顺序本身就是契约）**：`src-tauri/src/lib.rs` 的 `setup_handler()` 内 `run_legacy_data_migration(app);`，排在 `startup_storage_bootstrap::migrate_legacy_user_storage_filenames()` 之前、且在 `start_preload`（生成前端首屏快照）之前；**同步执行**，不得后台线程化（否则首屏快照拿不到迁移后的资料）。`app_dirs::is_isolated()` 为真时整段跳过（隔离模式不碰任何真实目录）。

**日志**：迁移开始 / 每条失败 / 结束汇总各有 `log::` 输出（此前失败完全不可见，是本轮修复的重点之一）。

**测试**（`cargo test --lib` 退出码 0，1910 passed / 0 failed / 6 ignored；其中 `data_migration::tests::*` 9 个）：`copies_legacy_tree_into_new_dir`、`skips_when_target_already_populated`、`falls_back_to_backup_when_legacy_was_wiped`、`marker_round_trip_is_valid_json`、`scaffold_only_target_is_not_occupied`、`excludes_rebuildable_caches_and_runtime_logs`、`partial_failure_writes_resumable_marker`、`resumes_after_partial_failure`、`backup_takes_over_after_partial_failure`。「确定性制造失败」不用符号链接 / ACL / 只读目录（Windows 上不稳），改为给内部 `copy_tree()` 传仅内部可见的复制预算 `budget: &mut Option<usize>`（生产恒 `None`，测试 `Some(1)`）。

**未做 / 遗留（下一阶段需知）**：

1. **未做真机验收**：本轮只改 Rust 侧逻辑，未打包、未启动应用、未碰真实 `%APPDATA%\com.fluxfile.app`。真机会把约 518 MB 写进真实目录，属破坏性操作，需单独授权。
2. **首启一次性同步复制约 518 MB**：旧品牌 Roaming 半边实测 517,934,006 B / 2858 文件（`global-search` 258 MB、`image-thumbnails` 157 MB、各 `*-login-profile` 67 MB、`extensions*` 16 MB 等）⇒ 首启窗口出现前有一次拷贝耗时。取舍理由：同步才能保证首屏快照包含迁移后的资料；缓存重建要扫盘 / 重渲染，迁过来更稳；只发生一次（标记保证）。候选后续优化：排除可重建缓存，或改成后台复制 + 前端等待迁移完成信号。
3. 符号链接 / 特殊文件的 failure 分支无单测（Windows 建符号链接需特权）。
4. 源目录里只有 `EBWebView` 时会空转一次（`copied == 0` ⇒ `nothing-to-migrate`、不写标记），不影响正确性。
5. Task 6 的 installer 侧旧 exe 名硬依赖见 §11.7，本轮写集之外未动。

#### Task 5 第二轮修复（任务级复审 PARTIAL 之后，提交 `0cc9c779`）

任务级复审（独立 verifier 子代理、只读范围化复审）判定 **PARTIAL**：F1–F7、F9 成立，**F8 只满足一半**，另有 1 个 **Important 级假绿测试** 与 2 处日志字段缺失。第二轮修完（写集仍只有那 2 个文件）：

- **F8 补全**：`MigrationOutcome` 增 `copied_files` / `pairs_migrated` / `pairs_skipped`，`migrate_one()` 回填；`lib.rs` 汇总日志打印「配对成功数 / 配对跳过数 / 复制文件总数 / 跳过条目数」；开始日志**逐条打印源目录**（`pair planned: source='…' target='…'`）⇒ 事后能分辨这次是从旧品牌原目录迁的、还是从安装器备份迁的。
- **假绿测试修掉**：`backup_takes_over_after_partial_failure` 原写法里 legacy 配对自己先续传成功、backup 随后被 `already-migrated` 挡掉，断言在「backup 被完全堵死」的实现下同样成立；现改成「legacy 源被改名移走 ⇒ 这一对无源可用」，**必须**由 backup 补齐缺失文件才算过。
- **标记损坏不再当续传**：`read_marker()` 改为「缺 `migrated` 字段 / 解析失败 ⇒ `None`」，`migrate_one()` 按**非续传**处理并 `log::warn!`（否则会把旧数据合并进可能已有真实用户数据的目录）；新增回归测试 `corrupted_marker_is_not_treated_as_resume`。
- **符号链接不再永久 partial**：符号链接 / 不支持的文件类型改记进**独立的 `skipped` 列表**（写进标记 + 出现在汇总日志 ⇒ 仍然不静默），**不计入 `failures`** ⇒ 标记不会永远停在 `migrated:false`、不会每次启动重扫 518 MB 源树。
- **目录名排除大小写不敏感**：`eq_ignore_ascii_case` ⇒ 旧目录里是 `ebwebview/`（小写）时也不会把 487 MB WebView2 profile 拖进来；新增测试 `excluded_dir_names_are_case_insensitive`。
- **有意不改的两项**：① 首启 518 MB 同步复制会阻塞事件循环 —— F6 明文要求同步（后台化会让首屏快照早于落盘），留作真机观察项；② 排除清单作用于任意深度 —— `.log` 与缓存目录任意深度排除更安全，代价（用户自建同名文件被跳过）已在模块文档登记。
- **门禁**：`cargo test --lib` 退出码 0（**1912** passed / 0 failed / 6 ignored；迁移测试 9 → **11** 个全 ok；编译告警仍 27 条、无一条指向本模块）；`npm run check` 退出码 0。

---

### 11.10 Task 6 做了什么（NSIS 跨品牌升级，细节）

**背景与目标**：机器上已装 4.0.6（Alpha File Manager）时，用 FluxFile 5.0.0 的安装包完成**原地升级**；旧 AppData 必须在旧卸载器清空前备份（Task 5 ↔ Task 6 硬契约）。

**写集（5 改 1 增 1 文档）**：`src-tauri/installer/installer.nsi`（+188 行）、`src-tauri/installer/hooks.nsh`（+20 行）、`src-tauri/installer/kill-app-tree.ps1`（+2 行）、`src-tauri/src/legacy_paths.rs`（修 2 个常量）、新建 `src-tauri/installer/__tests__/fluxfile-cross-brand.test.ts`（215 行 / 11 条断言）、`CHANGELOG.md`（5.0.0 新增 1 条英文条目）。提交 `3e0bb08f`（6 files changed, 428 insertions(+), 4 deletions(-)）。

**实现要点（全部在 `installer.nsi` 模板内，顺序可被单测钉住）**：

1. **旧品牌常量集中定义**：6 个 `!define`（`LEGACYPRODUCTNAME` / `LEGACYUNINSTKEY` / `LEGACYMANUPRODUCTKEY` / `LEGACYDATADIRNAME` / `LEGACYMAINBINARYNAME` / `LEGACYBACKUPDIRNAME`）+ 5 个 `Var`（`FluxLegacyInstalled` / `FluxLegacyUninstallString` / `FluxLegacyInstDir` / `FluxLegacyVersion` / `FluxLegacyUninstalling`）。模板是**未渲染的 handlebars**，推导不出旧值 ⇒ 必须硬编码，并由单测与 Rust `legacy_paths.rs` 逐字比对。
2. **`FluxDetectLegacyInstall`**（L249）：旧卸载键 HKLM 优先 / HKCU 兜底，读 `UninstallString` 与 `DisplayVersion`，再读旧 MANU 键拿旧安装目录。
3. **`FluxBackupLegacyAppData`**（L297）：`CreateDirectory` + `IfFileExists` 守卫 + `nsExec::ExecToLog 'robocopy ... /E /NFL /NDL /NJH /NJS /NP /R:1 /W:1'`；退出码 ≥8 记 WARNING 但**不阻断安装**。布局 `%TEMP%\FluxFileLegacyBackup\{Roaming,Local}`，与 Rust `data_migration.rs::backup_data_dirs()` 逐字一致（Task 5 的 backup 兜底源）。
4. **备份点**（L584–586）：旧卸载器 `ExecWait '$R1' $0`（L588）**之前**，且在 `NSIS_HOOK_PRELEGACY_UNINSTALL`（杀进程，L574–576）**之后** ⇒ 先关应用、再备份、最后才让旧卸载器有机会清空 AppData。
5. **重装页**（L324–366）：旧品牌有安装也算「已安装」（`${If} "$R0$R1" == "" ${AndIf} $FluxLegacyInstalled = 0 → Abort`），否则重装页被跳过 ⇒ 旧产品原地留存、机器上出现两个产品两个数据目录；版本比较用旧 `DisplayVersion` 回退（L376–381）。
6. **旧键清理**（L620–625）：只在旧卸载器**成功之后**（`reinst_done:` 之前）清 4 个旧键（HKLM/HKCU × `LEGACYUNINSTKEY` / `LEGACYMANUPRODUCTKEY`），并由 `$FluxLegacyUninstalling` 守卫 ⇒ 卸载失败走 `Abort`（键保留可重试）、用户选「不卸载」也不清键。
7. **旧安装目录沿用**（`RestorePreviousInstallLocation` L1156–1174）：`${MANUPRODUCTKEY}` 读不到时回退旧 MANU 键，**仅当旧品牌确实装过**（旧卸载键存在 `UninstallString`）才生效 ⇒ 避免旧卸载残留的 MANU 键把全新安装导向旧目录。该函数由 `.onInit`（L776）调用，**早于**重装页与旧键清理 ⇒ 回退时旧键仍在。
8. **旧 exe 清理**：`hooks.nsh` 清理老 exe 的前置条件由 `$INSTDIR\alpha-file-manager.exe` 改为 `$INSTDIR\${MAINBINARYNAME}.exe`，并保留 `alpha-file-manager.exe` 与 `sigma-file-manager.exe` 两个删除分支；`kill-app-tree.ps1` 的 `$AppImages` 与 `$toVerify` 增加 `fluxfile.exe`。
9. **Rust 常量修正**：`legacy_paths.rs` 的 `LEGACY_UNINSTALL_KEY` / `LEGACY_MANU_KEY` 此前漏了反斜杠（实际值是 `SoftwareMicrosoftWindowsCurrentVersionUninstallAlpha File Manager`）⇒ 按「根因明确 + 代价可逆 + 有判别性测试兜底」直接修（该文件无任何调用点，零运行时风险），并由新增单测逐字钉住。

**关键裁决**：

- **为什么用 `robocopy /E` 而不是 NSIS `CopyFiles`**：计划与交接里「`CopyFiles "src\*" "dst"` 递归语义正确」只是**推断**，从未在真实安装包上验证；旧配置目录有子目录（`user-data\`、`logs\`、`extensions\`），必须递归复制。
- **为什么 LogicLib 块内不 `Goto`**：从 `${If}` 块内 `Goto` 会让条件栈失衡 ⇒ 改成「不满足才 Abort」的自然落点写法。
- **为什么不把补丁放 `hooks.nsh`**：计划给的 `hooks.nsh` 变体与 `installer.nsi` 变体是**两条互斥路径**（同时生效会备份两次），且计划自己的测试骨架断言的是 `installer.nsi` ⇒ 统一放模板内，顺序可测。

**验证（全部当场回读盘上产物）**：

- 新单测先红后绿：红灯 `Tests 11 failed (11)` → 绿灯 `Test Files 1 passed (1) / Tests 11 passed (11)`，退出码 0（`node ./scripts/vitest-run.mjs run src-tauri/installer/__tests__/fluxfile-cross-brand.test.ts`）。
- `npm run check` **退出码 0**：`Test Files 383 passed (383)` / `Tests 4124 passed (4124)`（较 Task 5 的 382/4113 增 1 文件 11 用例）；`verify-changelog` / `verify:readme` / `verify:changelog-language` / `verify:commit-subject-language` / `verify:sandbox`（扩展 2 个入口各 0 violations）/ `verify:tokens` / `verify:icons` / `verify:sliders` 全绿。
- `cargo test --lib` **退出码 0**：**1912** passed / 0 failed / 6 ignored（22.24 s）。
- `npm run tauri:build` **退出码 0**：`Finished release profile [optimized] target(s) in 14m 06s` → `Running makensis to produce ...FluxFile_5.0.0_x64-setup.exe` → `Finished 1 bundle`（44.82 MiB）⇒ **改后的 `installer.nsi` + `hooks.nsh` 真正通过 NSIS 编译**。产物已复制到 `release/`：`FluxFile_5.0.0_x64-setup.exe`，**46,998,398 B**，SHA256 `B177CBE9ACCA55BA28A21BBAB0B733B5220BE9C67D7F41E5DDA4EBFD6301CFA4`。
- NSIS 结构静态校验（node 脚本）：`installer.nsi` 的 `${If}` / `${EndIf}` 增量 +15/+15 配平、`hooks.nsh` +2/+2；`Call FluxBackupLegacyAppData` 落在 `reinst_uninstall:` 与最后一个 `ExecWait` 之间；`ExecWait '$R1' $0` 仍为 2 处（WiX 分支 + NSIS 分支）。

**未做 / 遗留（下一阶段需知）**：

1. **未做真机安装验收**：本轮只到「编译通过 + 单元测试钉住源码顺序」，**没有**在装有 4.0.6 的机器上真跑一遍升级链（备份 → 旧卸载器 → 清旧键 → 新安装 → 首启迁移）。真机验收属 **Task 12**，且是破坏性操作（会动真实 `%APPDATA%` 约 518 MB）⇒ 需用户单独授权。
2. **release 构建下 `SFM_E2E_DATA_DIR` 覆盖被编译掉**（`app_dirs.rs` 的覆盖是 `#[cfg(debug_assertions)]`）⇒ 真机验收必须「备份真实文件 → 灌夹具 → 验收 → 恢复」，且 restore 前先确认 `Get-Process alpha-file-manager` 为空。
3. **已知的边界情形**：机器上**同时**存在 FluxFile 与 Alpha File Manager 时，`PageLeaveReinstall` 走的是当前品牌卸载路径（`$R1` 非空），旧品牌**不会**被清理 —— 本补丁只覆盖「当前品牌未装、仅旧品牌在装」这一主路径。
4. **用户选「不卸载」时不备份、不清键**（`$FluxLegacyUninstalling` 守卫）⇒ 此时旧产品与旧数据原样保留，属用户显式选择。
5. `hooks.nsh` 里 `com.sigma-file-manager.app` 的扩展部署路径属 Task 11 范围，本轮未动。

---

*交接文档生成时间：2026-12-08（初始） ｜ 最近更新：2026-12-09（追加第 11 节：Task 1–6 完成 + 发布授权 + §11.9 Task 5 迁移模块细节与第二轮修复 + §11.10 Task 6 NSIS 跨品牌升级细节） ｜ 落盘位置：`F:\soft\00selfmade\FluxFile\docs\handoff-2026-12-08-fluxfile-rebrand.md`*

### 11.11 「Unable to uninstall」真机故障闭环（2026-12-09，用户报障）

**用户症状**：在已装 AFM 4.0.6 的机器上安装 FluxFile 5.0.0，Reinstall 步骤选 `Uninstall before installing` 后弹 `Unable to uninstall`，安装中止。

**三层根因（逐层实测坐实）**

1. NSIS 全局错误标志误判：`reinst_uninstall` 段在 `ExecWait` 之前残留了上一段的 `SetErrors`，卸载明明成功也被判失败。修复 = `ExecWait` 前后各一个 `ClearErrors`（`installer.nsi` 现 L865 / L975）。
2. `_?=` 立即返回假设：**实测排除**。`CHILD_EXITED_IN_9S=False`，子进程停在确认页 hwnd 3609994，说明 `_?=` 并不会让旧卸载器立即退出。`StrCpy $R1 "$R1 _?=$4"` 仍收紧为仅当 `$4 != ""` 时追加（L918–920），但这不是根因。
3. **自家日志埋点 `FileOpen $0` 覆盖卸载退出码**（真凶）：`FileOpen` 把 `$0` 写成文件句柄、`FileClose` 不清空，模板随后按 `$0 <> 0` 判卸载失败。修复走**寄存器卫生重构**而不是删日志：所有 `Flux*` 函数只用专用 `Var Flux*`（现 18 个，L121–144），不碰 `$0`–`$9` / `$R0`–`$R9`。

**判据改造**：卸载成功从「退出码决定一切」改为「被卸载安装的主二进制 `$R8` 是否消失」，退出码降级为辅助（仅 1602 WiX 取消、1 NSIS 取消、`$R8` 为空时退回旧语义，L1047–1070）。备份改为自证式（计数相等才 `status=complete`），备份源对调为 `$PROFILE\AppData\Roaming\...` 主、`$APPDATA\...` 兜底。

**改动落盘**：`src-tauri/installer/installer.nsi` 66401 B → **68692 B**（`patch-installer-regs.mjs` 第二次运行 `PATCH_OK`，19 组替换全命中；该脚本刻意不幂等，勿重跑）。单测同步：`src-tauri/installer/__tests__/fluxfile-cross-brand.test.ts` L242/L244 断言 `$R8` 与 `${If} ${FileExists} "$R8"`，并新增 `it('keeps the Flux helpers out of the shared template registers', ...)`。

**门禁**：`npm run check` → `CHECK_EXIT=0`，`Test Files 383 passed / Tests 4129 passed`（较上一版 +1，即新增寄存器专项断言），日志 `.superpowers\sdd\check-after-regs.log`。

**产物**：`F:\soft\00selfmade\FluxFile\release\local-builds\FluxFile_5.0.0_x64-setup.exe`，**47,004,704 B，mtime 2026-12-09 12:35:03**（`[publish-bundle]` 因 `release\` 已有同名的已发布资产副本且内容不同，改写入 `local-builds\`，不覆盖原文件）。

**真机复验（PASS）**：脚本 `.superpowers/sdd/verify-upgrade-afm406.ps1`（22580 B，纯 ASCII），控制台日志 `.superpowers/sdd/verify-console-3.log`。链路：
- stage1 提权 True / 桌面 `Default` / setup mtime 12:35:03 与产物一致；stage2 基线 roaming 2858 文件 499,542,071 B、local 3855 文件 489,759,816 B；stage3 三件套移入 `.pre-verify-20261209-123835`；stage4 静默装回 AFM 4.0.6（**exit=2 但注册表键 / MANU 键 / exe 均在，exit=2 不能当失败**）。
- stage5：Reinstall 页出现（`id=1037 'Already Installed'`、`id=1200/1201/1202`），12:38:55 **真实鼠标点击驱动旧 4.0.6 卸载器确认页** `hwnd=6298392 text='&Uninstall' result=OK`；12:39:06 `[PREINSTALL HOOK]`；12:39:24–31 安装阶段（0.5a 删 legacy 计划任务、0.5 杀 legacy sidecar、9 校验任务已删）→ `Installation Complete` → 点 `&Finish`；`setup-exitcode=0`。
- stage6：`uninstall probe=gone path='D:\Program Files\Alpha File Manager\alpha-file-manager.exe'`；`backup-report.txt` 的 roaming 源已修正为真实路径 `C:\Users\Duanyi\AppData\Roaming\com.sigma-file-manager.app`，`src_files=2311 dst_files=2311 status=complete`（local 1/1 complete）；`after roaming 2858 / 499,542,071 B` 与 stage2 基线**逐字相同**；`new-key FluxFile 5.0.0`；**`stage6 VERDICT=PASS`**。
- stage7：`manu-key HKLM:\SOFTWARE\kizemo\FluxFile = 'D:\Program Files\Alpha File Manager'`、`window-up hwnd=2825076 title='FluxFile'`。

**证据链裁定（诚实口径，勿拔高）**

- 上一轮记的 `legacy-detect=False / uninstall-called=False` **不是「走了上游模板分支」**。本轮把日志原文字节读出来看：`%TEMP%\fluxfile-upgrade.log` 共 408 B，首行就是 `uninstall probe=gone path='D:\Program Files\Alpha File Manager\alpha-file-manager.exe'`。这一行只可能由 L1020–1024 的探针写出 ⇒ **我新增的 Flux 卸载路径确实被执行过**。
- 但 `legacy-detect ...`（L298）与 `uninstall legacy=... exit=... cmd='...'`（L997）两行**不见了**，文件里留着一段残片 `TE _?=D:\Program Files\Alpha File Manager'`（正是 L997 命令行里 `_?=` 的尾部）。⇒ 日志通道出现了**跨实例并发追加互相覆盖**：`FileOpen ... a` 每次在打开时定位 EOF，两个写入者在同一 EOF 上各写各的，后写的覆盖先写的。
- 定性：**产品修复成立**（用户报的 `Unable to uninstall` 不再复现，卸载真实完成、探针写出、备份自证 complete、profile 前后一致、5.0.0 能起真实窗口）；**取证装置有缺陷**（日志会丢行），不影响安装行为。修法（未做）：日志文件名带进程 id，或改为「读全量+重写」；需重打包再复验一轮才有意义，故列为遗留。

**遗留（已知、未修）**

1. 安装目录沿用 `D:\Program Files\Alpha File Manager` 而非 `D:\Program Files\FluxFile`：`InstallDirRegKey` 读到旧 MANU 键即原地升级。对用户是「文件不用搬家」的好处，但 5.0.0 的 `uninstall.exe` 会落在带旧品牌名的路径里，属品牌残留观感。
2. `fluxfile-upgrade.log` 并发覆盖（见上）。
3. 复验脚本 stage5 verdict 口径：setup 正常退出时被改写为 `EXITED_$ExitCode`，不会归为 `PASS`，只能靠 stage6 `VERDICT=PASS` 兜底；属脚本口径，不是产品问题。
4. 备份兜底源仍指向 `C:\ProgramData`（错误源），仅当 `$PROFILE` 路径不存在时触发，本轮未改。
5. `installer.nsi` L309–454 有 5 份重复的 `FluxCountProfileFiles` 说明注释块（纯注释，不影响编译）。

**Task 7（站点双路径与发布脚本）本轮未开工**：只做过只读勘察 —— 新站点目录 `E:\办公文件\L1网站\fluxfile` 尚不存在，旧目录 `E:\办公文件\L1网站\alpha-file-manager` 存在（`index.html` 6848 B、`download.php` 4848 B、`.htaccess` 1449 B、`count-lib.php` 2096 B、`download-count.php` 783 B、`version.json` 51121 B + 90 多个历史安装包与 50 多个 `_release-notes-*.md`）。下一轮从这里接。
## §11.12 Task 7 中途落盘（2026-12-09 · 本轮工具预算耗尽，非完成态）

### 已完成（本轮真正落盘的改动）

- `scripts/release-publish.mjs` 的**语法损坏已修复**：此前常量块里 `GH_REPO` 被声明两次
  （L59 `'kizemo/FluxFile'` + L61 `process.env.AFM_GH_REPO ?? 'kizemo/alpha-file-manager'`），
  `node --check` 直接 `SyntaxError: Identifier 'GH_REPO' has already been declared`。
  现已合并为单条：**L59 `const GH_REPO = process.env.AFM_GH_REPO ?? 'kizemo/FluxFile';`**。
- 同文件常量块已改为双路径模型（上一轮写入、本轮复核仍在）：
  `SITE_DIR`（默认 `E:\办公文件\L1网站\fluxfile`）、`SITE_URL`（`https://www.aiec.fun/fluxfile`）、
  `LEGACY_SITE_DIR`、`LEGACY_SITE_URL`，各自可用 `AFM_SITE_DIR` / `AFM_SITE_URL` /
  `LEGACY_SITE_DIR` / `LEGACY_SITE_URL` 覆盖。
- `siteFileName()` 已改：**L138 `return `FluxFile_${version}_x64-setup.exe`;`**
  （原 `Alpha_File_Manager_${version}_x64-setup.exe`），全文件已无 `Alpha_File_Manager_` 残留。
- 自检命令与结果：`node --check scripts/release-publish.mjs` → **EXIT=0**。

### 未做（Task 7 剩余全部）

1. **Step 2 双写 version.json 未实现**：`prepare()` 仍只读写 `SITE_DIR/version.json` 一份，
   不碰 `LEGACY_SITE_DIR`；`LEGACY_SITE_*` 两组常量目前**被声明但没有消费者**。
2. **`upload()` 未改为两趟**：仍是单次 `run(SFTP_PYTHON, [path.join(SITE_DIR, '_upload_alpha_files.py')])`，
   全量上传，顺序不由脚本控制（`SITE_FILES` 里 `version.json` 排第三，exe 在白名单之后追加）
   ⇒ 仍可能「清单先于安装包上线」。
3. **`verify()` 未增加旧路径回读**：只校验 `SITE_URL/version.json`。
4. **Step 3 站点目录未建**：`E:\办公文件\L1网站\fluxfile` 尚不存在。
   ⇒ 现在跑 `prepare` 会在 L266 `fail('站点源目录不存在')` **提前退出**，
   不会写出任何半成品清单，这是当前唯一的安全兜底。
5. **Step 4 未做**：`scripts/release/upload-one.py` 的默认 `REMOTE_BASE`
   仍是 `/var/www/wordpress/alpha-file-manager`。
6. **`github()` 的 `expectedTitle` 未复核、未改**：按改前摘要仍在 L482 为
   `'Alpha File Manager ${tag}'`，与 Task 9 的 `FluxFile ${tag}` 冲突。本轮没有回读该区段，**结论待下一轮验证后再说**。

### 下一轮接手要点（照此顺序，别跳）

1. 先读 `scripts/release-publish.mjs` L345–605（`upload()` / `verify()` / `github()`），
   再动 Step 2 —— 双写逻辑必须落在 `prepare()` 里，`upload()` 只负责顺序。
2. Step 3 的复制清单**必须含 `_upload_alpha_files.py`**（plan Task 7 Step 3 漏列）：
   漏了它 `upload()` 会直接 `fail('上传脚本不存在')`。
3. 旧站目录**绝不能跑 `--files-only`，也绝不能全量跑**：`_upload_alpha_files.py` 在非
   files-only 时会把目录内 90 多个历史 `*.exe` 一起上传。旧路径只用
   `--only version.json`（必要时加 `--only <新包名>`）。
4. `download.php` 的 `INSTALLER_PATTERN` 目前只认 `Alpha_File_Manager_*`，
   而 `siteFileName()` 已产出 `FluxFile_*` ⇒ **Step 3 完成前不要跑真实 upload**，
   否则新目录装好包也扫不出来。

### 口径

本轮**没有**执行 Task 7 的 Step 2–5，也**没有**跑门禁、没有重新打包、没有对外发布。
本文件与 `scripts/release-publish.mjs` 当前处于「语法可跑、功能只做了一半」的中间态。

## §11.13 Task 7 完成（Step 2–5 全部落地，2026-12-09）

上一节「未做」六条与本轮「下一轮接手要点」四条**已全部处理完毕**。本节是终态记录，
新会话不需要回读 §11.12 的中间态描述。

### 一、`scripts/release-publish.mjs`（Step 2 + Step 5 脚本侧）

行号为本轮实测（`Select-String` 读取），文件 `node --check` **EXIT=0**。

1. **常量块 L55–57**：`LEGACY_SITE_DIR`（默认 `E:\办公文件\L1网站\alpha-file-manager`）、
   `LEGACY_SITE_URL`（`https://www.aiec.fun/alpha-file-manager`，末尾斜杠已 strip）；
   可分别用同名环境变量覆盖。`GH_REPO` 已收敛为**单条声明**（`process.env.AFM_GH_REPO ?? 'kizemo/FluxFile'`）。
2. **L67 `SITE_PAGE_FILES`** = `['index.html', '.htaccess', 'download.php', 'download-count.php', 'count-lib.php']`
   —— **刻意不含 `version.json`**，清单由 `upload()` 单独放在最后一步发。
3. **L139–141 `siteFileName(version)`** 返回 `FluxFile_${version}_x64-setup.exe`。
4. **`prepare()`**：L307 `manifest.release_url = ${SITE_URL}/`；
   L311 `platforms[PLATFORM_KEY].url = ${SITE_URL}/${siteFileName(newVersion)}`；
   L315 把新清单写进 `SITE_DIR/version.json`；L318–322 复制安装包到新站并校验 sha256；
   末尾调 `publishLegacy()`。
5. **`publishLegacy()`**（L345–373）：新清单**浅拷贝**派生旧清单（单一事实源），
   **只覆盖** `release_url` 为 `https://github.com/${GH_REPO}/releases`（L357），写到旧站
   `version.json`（L359）。旧站目录不存在 ⇒ L347 `console.warn` 跳过并说明「存量用户收不到更新」。
   旧站安装包已存在且 sha256 相同 ⇒ 跳过复制；复制后校验，不一致即 `fail`。
6. **`uploadOnly(dir, files, label)`**（L389–399）：先校验该目录下 `_upload_alpha_files.py` 存在
   （否则 `fail('上传脚本不存在：…')`），再拼重复的 `--only <file>` 参数，**绝不 `--files-only`、绝不全量**。
7. **`assertRemoteInstaller(url, expectedSize)`**（L402–410）：HEAD 带 `?_=Date.now()`，非 200 或
   `content-length` 不符即 `fail`。
8. **`upload()`**（L412–452）执行顺序（顺序本身即门禁）：
   新站传安装包 → HEAD 校验 → 旧站传安装包（`legacyActive` 由旧站有无上传脚本决定）→ HEAD 校验 →
   新站传 `SITE_PAGE_FILES` → 新站传 `version.json` → 旧站传 `version.json` → `await verify()`。
9. **`verify()`**（L454–493）：先校验新路径；若旧站 `version.json` 本地存在（L473），
   请求 `${LEGACY_SITE_URL}/version.json?_=` 并断言 version 相同、
   `platforms[PLATFORM_KEY].url` 与**新路径逐字一致**，不符即 `fail`。
10. **`github()`** 的 `expectedTitle` 已是 `` `FluxFile ${tag}` ``（此前待复核项，已确认）。
11. **`status()`**（L675 起）额外打印旧路径的清单版本与安装包地址。

### 二、Step 3：新站目录（不在仓库内，**不入库**）

`E:\办公文件\L1网站\fluxfile` 七个文件（字节数为盘上回读）：

| 文件 | 字节 | 处理方式 |
| --- | --- | --- |
| `_upload_alpha_files.py` | 8066 | 整体重写：`LOCAL_BASE`=`…\fluxfile`、`REMOTE_BASE`=`/var/www/wordpress/fluxfile`、`SITE_FILES` 顺序 `index.html, .htaccess, download.php, download-count.php, count-lib.php, version.json`（**清单最后**）、用法补 `--only` |
| `.htaccess` | 1515 | 整体重写：标题 FluxFile、nginx 示例路径 `/fluxfile/version.json`、白名单补 `download.php`/`download-count.php`/`count-lib.php` |
| `count-lib.php` | 2086 | 注释改 FluxFile（`afm_*` 函数名保留） |
| `download-count.php` | 763 | 注释改 FluxFile（同上） |
| `download.php` | 5335 | 新写：`INSTALLER_PATTERN = '/^(?:FluxFile\|Alpha_File_Manager)_(\d+\.\d+(?:\.\d+)?)_x64-setup\.exe$/i'`，扫描循环加**显式 tie-break**（同版本两前缀并存时保留 `FluxFile_`，用 `stripos($existing,'FluxFile_') === 0` 判断，不依赖 `scandir` 字母序）；无参 404 文案改「没有找到任何 FluxFile 安装包。」 |
| `index.html` | 7542 | 新写：title `FluxFile 下载`、h1 `FluxFile`、sub `Windows 文件管理器 · 原名 Alpha File Manager`；`afm_download_link` → `download_link`，含 `/alpha-file-manager/` 的历史条目仍指向**旧目录** `download.php`（保计数、文件确实在旧目录），含 `/fluxfile/` 或相对路径走本目录，其余绝对 URL（GitHub Release）原样返回 |
| `version.json` | 51121 | 从旧站**原样复制**（12-03 形成，仍是 4.0.6 内容），未手改 |

行尾：两份 PHP 与 `index.html` 实测 **LF**（CRLF=0），写入亦用 LF。

### 三、Step 4：`scripts/release/upload-one.py`

`REMOTE_BASE` 改 `/var/www/wordpress/fluxfile`（diff 仅 1 行）。

### 四、自检（本轮实际跑过，非推断）

- `node --check scripts/release-publish.mjs` → **EXIT=0**。
- 新站 `_upload_alpha_files.py` 用 `ast.parse` 语法检查 → **PY_SYNTAX_OK / EXIT=0**
  （不用 `py_compile`，避免生成 `__pycache__`）。
- `npm run check` → **CHECK_EXIT=0**，全绿（ts / eslint / stylelint / vitest / verify-changelog /
  verify:readme / verify:commit-subject-language / verify:sandbox / verify:tokens / verify:icons / verify:sliders）。
  日志：`.superpowers/sdd/check-task7-step3.log`。
- 旧品牌残留检索（`alpha-file-manager|Alpha_File_Manager|Alpha File Manager|afm_`）：
  只剩三类**刻意保留**项（见下）。

### 五、刻意保留与已知限制

- `count-lib.php` / `download-count.php` 的 `afm_*` 函数名不改：三文件共用、纯内部标识符、无用户可见影响。
- `download.php` 保留 `Alpha_File_Manager_*` 兼容前缀：让旧包名仍可下载、升级不断链。
- 新站 `version.json` 的 20 条 history 仍是旧绝对 URL 与旧 notes 正文：属历史数据，不篡改。
- **已知限制**（按「只改脚本、不动旧站任何文件」的约束）：5.0.0 发布后，旧站人类下载页会 400
  —— 旧 `download.php` 只认 `Alpha_File_Manager_*`，旧 `index.html` 会把 `/fluxfile/` 绝对 URL
  也改写成自己的 `download.php`。**旧版应用的更新器直接用 `platforms.url` 下载，升级链路不受影响。**

### 六、本轮未做

- **没有**执行任何真实站点上传（`prepare` / `upload` / `verify` 未对线上跑）。
- **没有**打包 5.0.0、**没有** `gh repo rename`、**没有**开 GitHub Release。
- 因此新站 `version.json` 仍是复制来的 4.0.6 内容（`platforms.url` 仍指旧路径绝对 URL）；
  这是**有意留白**，下一次 `prepare()` 会整体改写，不要手工填 5.0.0（安装包未上传，填了必 404）。

### 七、下一轮起点

plan 的 Task 7 已收口，后续是 **Task 8（图标重制，plan L1072–1140）** 与
**Task 9（GitHub 仓库改名、简介与发布物，plan L1144–1208）**。
Task 9 的发布链路现在才具备前提：先 `npm run tauri:build` 出 5.0.0 安装包 → `prepare` →
`upload` → `verify` → 再动仓库改名/Release。

### 八、口径

Task 7 的**代码与站点源文件**已全部落地、自检通过；**对外发布动作一个都没执行**。
本节的字节数、行号、退出码均为本轮盘上回读值，不是从上文摘要转录。

---

## §11.14 图标修复 + 重打包 + 装机 + 运行时取证（2026-12-09，HEAD=804766f5）

**触发**：用户报「软件左上角图标和任务栏图标还是 AFM，没换成新 FF」。按「明显 bug 直接修」原则全程未做选择题。

**根因与修复（已坐实）**：
- 左上角根因＝`src/assets/icons/logo-32x32.png` 漏改（`src/modules/nav-sidebar/nav-sidebar.vue:575` 引用，width=20）。用新 `logo-1024x1024.png` HighQualityBicubic 降采样覆盖：1677→1604 B，blob `d44700a0e4ad9d3bf7fbb11f2df7f7bc60c18038`。
- `public/favicon.ico`（`index.html:6`）4286→42068 B，blob `6b99a8560e6aff6214cdbcea02a22df6efffb90f`＝`src-tauri/icons/icon.ico`。
- 提交 `517e334c`「fix: replace legacy AFM sidebar logo and favicon with FluxFile brand」。
- 任务栏**不是 exe 资源缺陷**：exe 图标像素哈希三重对照＝新 FF（`c6fa0529a6f6e911d2905fdccaef91e9971ba47197f86d6ebdd52c4a7986df7a`），旧观感归因 Windows 图标缓存 / 仍在 C 盘的旧 4.0.6 / 固定快捷方式。
- `logo-copying-32x32.png`（714 B）死资产不动；logo-1024 light/dark 同 blob 未当缺陷。

**门禁修复**：首跑 `npm run check` exit 1，206 errors 全来自 `reports/pre-accept-fluxfile-20261209-145118/`（验收用户数据备份含扩展源码副本），与图标无关。把 `reports/**` 加进 `eslint.config.ts` globalIgnores（附中文注释），提交 `f2b7e3ad`。复跑 `reports/check-iconfix2.log` 尾 `CHECK_EXIT=0`。

**重打包**：`build-fb4.cmd` 全量构建，`BUILD_WRAPPER_EXIT=0`（`reports/build-result3-20261209.txt`）+ 日志尾 cargo release 4m54s→NSIS 45.21 MiB→publish-bundle 末步完成双信号。新包 `release/local-builds/FluxFile_5.0.0_x64-setup.exe`＝47,406,038 B @15:31:30，SHA256 `9C937A8ED1BD573C2D94607FAC631384C84C184FD8940E519A897A2FD1094145`。publish-bundle 因顶层旧副本（B177CBE9…，46,998,398 B）已存在且内容不同而改写 local-builds、不覆盖。**发布必须用 local-builds 新包，不是顶层旧副本。**
- 修复进包证据：新 logo 1604 B<assetsInlineLimit⇒base64 内联进 `dist/assets/*.js`（`LOGO_B64_IN_DIST_JS=True`，无独立 dist 文件）；`dist/favicon.ico` blob=6b99a856… 对上。

**winget 对齐**：installer YAML 的 InstallerSha256 旧 7B880F…→新 9C937A8E…，回读一致；提交 `804766f5`「feat: add winget manifests for FluxFile 5.0.0」。四件套字节 installer 651/en-US 2663/zh-CN 1807/version 263，ManifestVersion 1.12.0、PackageVersion 5.0.0；三个非 zh-CN YAML CJK=0。`npm run check:winget` 校验器硬编码 `AlphaFileManager/5.0.0/`（不存在）⇒无法直接校验新 FluxFile 清单，已用镜像模板+CJK 扫描+关键行回读替代（证据 `reports/winget-fluxfile-5.0.0-check.txt`）。上游 #467381（3.9.1 OPEN）合并前不提新 PR。

**装机 + 运行时取证**：单文件备份 `user-stats.json`（fluxfile 31120 B / sigma 32031 B）到 `reports/icon-accept-backup/`。`Start-Process … '/S' -Wait` INSTALLER_EXIT=0，就地升级到 `D:\Program Files\Alpha File Manager\fluxfile.exe`＝89,182,208 B（旧 89,141,248）；`ExtractAssociatedIcon`→Get-PixHash＝`c6fa0529…` NEW_FF=True。4.0.6 仍在 C 盘（88,771,072 B，静默安装未触发跨品牌卸载）；`C/D:\Program Files\FluxFile` 仍不存在（NSIS 沿用旧目录名，观察项）。启动应用（PID=210008 HWND=102630802，DESKTOP=Default，SCREEN=3840x2160），`PrintWindow` 截主窗口→`reports/icon-runtime-app.png`（596,479 B，含左上角 logo）；屏幕 BitBlt 任务栏条→`reports/icon-runtime-taskbar.png`（267,667 B，拍于杀进程前）。`Stop-Process fluxfile`→APP_PROCS_FINAL=0；stats 启动后仍 31120 B validJSON=True（未变，无需 restore）。**本模型不能读图，最终视觉确认靠用户肉眼复核两张 PNG。**

**提交链**：abced85a（迁移 TDD 修复）→517e334c（图标资产）→f2b7e3ad（eslint）→804766f5（winget）。HEAD=804766f5（main），工作区除 reports/ 未跟踪取证文件外干净。

**仍未做（下一轮起点）**：
- 跨品牌升级验收仍 INCONCLUSIVE（夹具被预装 5.0.0 污染）：需卸载现有 5.0.0（保数据）、只留 C 盘 4.0.6 的洁净夹具重跑判绿；迁移探针 match=30 diff=8 missing=0 的 diff=8 未逐一解释。
- 发布链未执行：prepare（`--bump none --skip-build`）→upload→verify→`gh repo rename FluxFile`＋简介＋origin＋push main＋tag v5.0.0＋GitHub Release＋发后三查。**发布用 local-builds 新包 9C937A8E。** 旧站严禁 --files-only/全量，只 --only 逐文件；顺序安装包先、version.json 后。
- 收口：handoff 追加发布结果＋docs/relay/ 台账＋回答正文一句话接力 prompt。
- `reports/pre-accept-fluxfile-20261209-145118/` 未 gitignore，restore 需要它、不可删；将来 `git add -A` 有误提交用户数据风险（未处理）。

**本轮工具坑（新增）**：① 桌面名校验 `GetUserObjectInformationW` 必须 `CharSet=CharSet.Unicode`（否则宽字节按 ANSI 读成 "D" 假 abort）；② EnumWindows 枚举放进 C# 内部（FindMainWindow）规避 PS 委托作用域/Write-Output 坑；③ 递归 robocopy 备份（动态路径/工作区外）触发硬安全门⇒改单文件 Copy-Item 字面量路径；④ 纯看图标不灌夹具⇒只单文件备份 stats 作保险、不做 restore。

### 11.15 洁净夹具重跑跨品牌验收判绿 + 迁移 diff 解释 + 站点双路发布 + GitHub 改名（2026-12-09 晚）

**起点**：HEAD=`804766f5`（`feat: add winget manifests for FluxFile 5.0.0`），工作区只有本文件 §11.14 的追加未提交。

**① 洁净夹具**（`.superpowers/sdd/clean-fixture-20261209.ps1`，纯 ASCII，`CLEAN_FIXTURE_VERDICT=PASS`）
- 先杀 `fluxfile` / `alpha-file-manager`（`procs-left count=0`）。
- **只移动不删除**：`%APPDATA%\com.fluxfile.app`、`%LOCALAPPDATA%\com.fluxfile.app`、`D:\Program Files\Alpha File Manager` 全部 Move 到 `reports\clean-fixture-20261209\`；`HKLM\...\Uninstall\FluxFile` 与 `HKLM\SOFTWARE\kizemo\FluxFile` 先 `reg export` 再删（导出件 `uninstall-FluxFile.reg` / `manu-FluxFile.reg` 留档）。
- 旧 4.0.6 原样保留：`C:\Program Files\Alpha File Manager\alpha-file-manager.exe`＝88,771,072 B，`UninstallString="C:\Program Files\Alpha File Manager\uninstall.exe"`，`DisplayVersion=4.0.6`。
- 旧 profile 前后逐字相同：Roaming `2858 文件 / 499,542,071 B`、Local `3855 文件 / 489,759,816 B`。
- 另存旧 profile 语义载荷 38 文件 → `reports\clean-fixture-20261209\sigma-user-data-backup\`。

**② 跨品牌升级验收判绿**（`.superpowers/sdd/verify-upgrade-afm406.ps1`，EXIT=0，日志 `.superpowers\sdd\verify-upgrade-afm406.log` 37,524 B）
- stage1：`elevated=True`、`desktop='Default'`、安装包 `release\local-builds\FluxFile_5.0.0_x64-setup.exe` 47,406,038 B @15:31:30 晚于模板 `installer.nsi` 12:25:06。
- stage4：静默装 4.0.6 成功且 `UninstallString` 非空（否则 exit 15）——跨品牌分支的判据成立。
- stage5：旧卸载器「Alpha File Manager Uninstall」被真实鼠标点击 `&Uninstall`（result=OK）；「删除应用数据」复选框读回**未勾选**（不删用户数据）；setup 退出码 0。
- stage6：**VERDICT=PASS** —— `uninstall probe=gone path='C:\Program Files\Alpha File Manager\alpha-file-manager.exe'`（旧二进制真的没了）、`backup-report.txt` 两行均 `status=complete`（Roaming 2311 文件/432,148,096 B、Local 1 文件/20,734 B）、旧 profile 前后仍 2858/499,542,071 与 3855/489,759,816。
- stage7：真窗口 `title='FluxFile'` 起来，截图 `.superpowers\sdd\verify-app-launched-20261209-183821.png`（3864×2100）。
- **新 5.0.0 落在 `C:\Program Files\Alpha File Manager`**：这是 `installer.nsi` 的 `RestorePreviousInstallLocation` 设计（跨品牌升级就地装进旧品牌目录，避免出现第二个安装目录），不是缺陷。
- ⚠️ `stage6 trace legacy-detect=False uninstall-called=False` 只是探针正则没匹配上升级日志那两行的措辞（该行另有编码坏字），判绿依据是 `probe=gone` + `backup-report` 两件套。

**③ 迁移 diff 解释**（`reports\accept-migration-check-20261209-184134.txt`）
- 洁净夹具下重跑：**`USERDATA_COMPARE match=34 diff=4 missing=0`**（上一轮夹具污染时是 match=30 diff=8 missing=0）。
- **4 处 diff 全是 `.backup` 旁挂快照**，四个主文件全部 MATCH（与旧品牌逐字节相同）：`user-extensions.json`、`user-settings.json`、`user-stats.json`、`user-workspaces.json`。
- 判据（逐条读盘，不靠摘要）：每个 diff 的 flux 侧 `.backup` 的 sha256 **等于**对应 flux 侧主文件的 sha256 —— `user-settings.json.backup`=E1A44692…＝`user-settings.json`=E1A44692…；`user-workspaces.json.backup`=4C34DCAA…＝`user-workspaces.json`=4C34DCAA…；`user-stats.json.backup`=613C5F86…＝`user-stats.json`=613C5F86…；`user-extensions.json.backup`=A8689E57…＝`user-extensions.json`=A8689E57…。⇒ 应用迁移后首次写盘把 `.backup` 刷成了「迁移后的当前内容」，旧品牌那边还留着迁移前的旧快照。**差的是旁挂快照，不是主载荷。**
- 上一轮 diff=8 = 4 主文件 + 4 旁挂：那次应用被长时间运行过，主文件被改写（统计/工作区/扩展注册）；本轮应用只启动约 12 秒，主文件未被改写，于是回到 MATCH。**8→4 是夹具差异，不是新缺陷。**
- 迁移标记：Roaming 741 B `copied_files=2207`、Local 496 B `copied_files=1`，两边 `failures=[]`、`partial=false`、`skipped` 只有 EBWebView×3 / icon-probes / `*.log`（设计内排除的缓存）；`MARKER_TMP_EXISTS=False`，无 `.migration-part` 残留。flux 侧 ROOT_TOTAL：Roaming 2312 文件/433,115,820 B、Local 183/7,057,558 B。**missing=0 ⇒ 迁移完整性成立。**

**④ 还原用户真实数据**（`.superpowers\sdd\restore-fixture-20261209.ps1`，`RESTORE_VERDICT=PASS`）
- 顺序：**先杀进程**（fluxfile / alpha-file-manager 均为 0）→ 迁移出来的 profile 停放到 `reports\clean-fixture-20261209\migrated-flux-Roaming|Local` → 原 profile 搬回 `%APPDATA%` / `%LOCALAPPDATA%`。
- 回读：Roaming `2314 文件 / 411,178,847 B`、Local `405 / 51,139,736 B`，搬回前后逐字相同（基准取自盘上 stash，不抄上一轮摘要）。
- 旧 5.0.0 安装目录仍在 `reports\clean-fixture-20261209\installD-AlphaFileManager`（**未删**）；旧 profile 与迁移 profile 都留了档，全程可逆。
- 旧品牌数据目录 `%APPDATA%\com.sigma-file-manager.app` 与 legacy 目录一律没删（迁移只复制）。

**⑤ 站点双路发布**（`scripts/release-publish.mjs`）
- `prepare --bump none --skip-build --notes-file release/notes-5.0.0.md`：版本 5.0.0→5.0.0（不改版本号、不重新打包），安装包 **47,406,038 B / sha256 `9C937A8ED1BD573C2D94607FAC631384C84C184FD8940E519A897A2FD1094145`**（＝ local-builds 新包）；站点上的旧版本 4.0.6 已归档进 `history[]`；新站与旧站清单都写好、两站安装包都复制且 sha256 一致。
- `prepare --write-notes release/notes-5.0.0.md` → `E:\办公文件\L1网站\fluxfile\_release-notes-v5.0.0.md`（GitHub Release 正文用）。
- `upload`：新站 `/fluxfile` 与旧站 `/alpha-file-manager` **各**上传 安装包 → 页面文件（index.html/.htaccess/download.php/download-count.php/count-lib.php）→ version.json，**安装包先、清单最后**；每次上传都有远端 md5+size 回读，全部「md5+size 均一致」。
- `verify`（独立再跑一次）：线上版本 5.0.0、`pub_date=2026-12-09T10:40:17Z`、清单 sha256＝本地包 sha256、源站与边缘包大小均 47,406,038 B（`CF-Cache-Status` MISS 与 HIT 各验过）→ **通过**。
- 清单口径：新站 `version=5.0.0`、`sha256=9c937a8e…4145`、`release_url=https://www.aiec.fun/fluxfile/`、`platforms['windows-x86_64'].url=https://www.aiec.fun/fluxfile/FluxFile_5.0.0_x64-setup.exe`；旧站清单内容一致，只有 `release_url` 换成 `https://github.com/kizemo/FluxFile/releases`。
- ⚠️ 与计划书的一处**字面差异**：plan Task 13 Step 1 写的是「`release_url`＝GitHub release 地址、history 追加 5.0.0 条目」。实际实现是：新站 `release_url`＝站点下载页、旧站＝GitHub releases 页；`history[]` 存**历史版本**（本次归档 4.0.6），当前版本在顶层 `version`，`history` 里**不应**出现 5.0.0。清单语义自洽，本轮未改脚本。

**⑥ GitHub 改名与简介**（已执行）
- `gh repo rename FluxFile --repo kizemo/alpha-file-manager --yes` → exit 0；`gh repo view kizemo/FluxFile` → `name=FluxFile`、`url=https://github.com/kizemo/FluxFile`。
- 简介已改：`FluxFile — a fast, keyboard-driven file manager for Windows, macOS and Linux. Download: https://www.aiec.fun/fluxfile/`。
- `git remote set-url origin https://github.com/kizemo/FluxFile.git`；**`upstream` 未动**（仍 `https://github.com/aleksey-hoffman/sigma-file-manager.git`）。

**⑦ 门禁**：`npm run check` → **CHECK_EXIT=0**（ts + eslint + stylelint + 单测 + changelog / README / commit-subject / sandbox 各闸门全绿；日志 `reports\npm-check-20261209.txt`）。

**⑧ 本轮其它改动**：`.gitignore` 新增 `/reports/`（本仓 `reports/` 装着验收用户数据备份，**不可删**，加忽略以防 `git add -A` 误提交真实用户数据）。

**仍未做（下一轮起点）**
- push main / tag `v5.0.0` / GitHub Release / 发后三查：本节落盘后立即执行，结果见 §11.16。
- `docs/relay.json` 仍指向旧仓 `F:\soft\00selfmade\filemanager\sigma-file-manager`（status=done、current_stage=5/5）；`docs/relay\` 下 15 个文件（`next-relay-prompt.txt`、`ACTIVATION-PROMPT.txt`、`chain-context.md`、`host-project.txt` 等）仍写旧绝对路径 ⇒ plan Task 14「接力链自举」未做。
- `docs/relay.json` **禁止手工编辑**（须走 `relay-ledger.ps1` 闸门）；该闸门只有 `notes_append` 一类追加动作，**没有**「新建一条链」的动作 ⇒ 新链台账应由 `docs\relay\start-relay.ps1` 起环时生成；本轮只往旧台账追加本轮记录（干跑 `LEDGER_RULES_OK notes=27->28` 已验证闸门接受）。
- `docs/relay\patch-dryrun-probe-20261209.json` 是干跑探针文件，**未**提交。

**本轮工具坑（新增）**：① 夹具洁净化必须「移动不删除」：注册表两键先 `reg export` 再删，目录全 Move 进 `reports\clean-fixture-20261209\`，这样任何一步都能回退；② 迁移 diff 的判据要落到「sha256 相等关系」上（flux 侧 `.backup` 是否等于 flux 侧主文件），不能只数 diff 个数，否则 8 与 4 都解释不了；③ 探针正则要对着**日志里实际写的措辞**写，`stage6 trace legacy-detect=False` 是正则没匹配上，不是分支没执行，真正的判据是 `probe=gone`；④ `npm run check` 的 `verify:commit-subject-language` 会扫暂存区标题 ⇒ 提交标题必须英文。

### 11.16 发布链收口：push main + tag v5.0.0 + GitHub Release + 发后三查（2026-12-09 19:00）

本节是**发布链的终态记录**（§11.15 之后的全部动作）。新会话读到这里即可掌握当前状态，不必回翻 §11.15 的过程描述。

**① push main 遇到的一次分歧（已解决，不是冲突）**
- 首次 `git push origin main` 被拒：`! [rejected] main -> main (fetch first)`。**这不等于本地缺 fetch**——先 `git fetch origin main` 再看两边差异，结论是：远端 `main` 只比本地多**一个**提交 `310adaaf`（2026-12-04，Kizemo，「README: insert user-uploaded top image above the title (byte-identical .jpg)」），merge-base = `eac94e17`。
- 该提交只做两件事：新增 `.github/media/readme-top.jpg`（96,002 B）、`README.md` 加 2 行（顶部图片）。**本地 `README.md` 自 `eac94e17` 起一个字都没改**（`git diff --stat eac94e17 HEAD -- README.md` 为空）⇒ 合并零冲突。
- 处理方式：`git merge origin/main --no-ff` ⇒ 合并提交 `2a06b915`，标题 `merge: integrate remote main before FluxFile 5.0.0 push`（**英文**，满足提交标题语言闸门）；随后 `git push origin main` 输出 `310adaaf..2a06b915  main -> main`，**PUSH_EXIT=0**。
- 远端现状：`refs/heads/main` = `2a06b915`，`refs/tags/v5.0.0` = `2b3de0d1`（tag 对象），`refs/tags/v5.0.0^{}` = `2a06b915`（标签指向的提交）。

**② 门禁（跑了两次，都是绿）**
- 提交态 `5b874d85`：`npm run check` → **CHECK_EXIT=0**，`Test Files 385 passed (385)` / `Tests 4133 passed (4133)`，日志 `reports\npm-check-20261209-postcommit.txt`。
- 合并远端提交后（`2a06b915` 树）**再跑一次** → 仍 **CHECK_EXIT=0**，385/4133，日志 `reports\npm-check-20261209-merged.txt`。
- 其它闸门读数：`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`、`ICON_AUDIT total=134 named=113 unnamed=21 known=21 new=0`、`SLIDER_NAMES_OK sliders=10 named=10`。

**③ tag 与 GitHub Release（已发布）**
- `git tag -a v5.0.0 -m "FluxFile 5.0.0"` ⇒ tag 对象 `2b3de0d1`；`git push origin v5.0.0` ⇒ `* [new tag] v5.0.0 -> v5.0.0`。
- `node scripts/release-publish.mjs github` → **EXIT=0**。脚本取的是 `SITE_DIR` 里那份新包作资产（`E:\办公文件\L1网站\fluxfile\FluxFile_5.0.0_x64-setup.exe` = **47,406,038 B**，sha256 `9C937A8ED1BD573C2D94607FAC631384C84C184FD8940E519A897A2FD1094145`），与 `release\local-builds` 那份逐字一致（顶层 `release\` 里那份 46,998,398 B / `B177CBE9…` 是过时旧副本，**没有**被上传）。
- 回读到的发布状态：`name="FluxFile v5.0.0"`、`isDraft=false`、`isPrerelease=false`、`publishedAt=2026-12-09T10:56:40Z`、`url=https://github.com/kizemo/FluxFile/releases/tag/v5.0.0`；资产 `FluxFile_5.0.0_x64-setup.exe` 47,406,038 B、`digest=sha256:9c937a8ed1bd573c2d94607fac631384c84c184fd8940e519a897a2fd1094145`。
- Release 正文非空：回读 body 长度 **2,134** 字符（脚本的 `github()` 在正文文件缺失时会**静默**发空 release，所以这条是必查项）。

**④ 发后三查：PASS**（`.superpowers\sdd\post-release-check-20261209.ps1`，EXIT=0，`POST_RELEASE_VERDICT=PASS`，日志 `reports\post-release-check-20261209.txt`）
- **check1 仓库重定向**：`kizemo/alpha-file-manager` 旧地址仍可解析，返回 `name=FluxFile`、`url=https://github.com/kizemo/FluxFile`；新地址同名同简介。
- **check2 Release 资产**：`tagName=v5.0.0`、`isDraft=false`、`publishedAt` 存在、资产名 `FluxFile_5.0.0_x64-setup.exe`、字节数 `47406038`、`digest` 与本地包 sha256 逐字一致。
- **check3 站点 + 清单**：新旧两站 `version.json` 均 `version=5.0.0`、`sha256=9c937a8e…4145`、`platforms['windows-x86_64'].url=https://www.aiec.fun/fluxfile/FluxFile_5.0.0_x64-setup.exe`；`release_url` 新站 `https://www.aiec.fun/fluxfile/`、旧站 `https://github.com/kizemo/FluxFile/releases`；`history[]` 含 `4.0.6` 且**不含** `5.0.0`（当前版本在顶层 `version`）；两站 HEAD 安装包均 `200` 且 `content-length=47406038`。
- git 标签：本地 `v5.0.0` 在、远端 `refs/tags/v5.0.0` 在。
- ⚠️ **首跑三查判过 FAIL，根因是探针脚本自身的 bug，不是产品缺陷**：PowerShell 7 的 `Invoke-WebRequest.Headers` 值类型是 `String[]`，`[int64]$h.Headers['Content-Length']` 直接抛「无法将类型 System.String[] 转换为 System.Int64」。当时 check1/check2 与 check3 的清单断言**全部已过**，只有 HEAD 长度那一行没跑到，且异常被站级 `catch` 记成「request failed」。已把该行改为 `[int64](@($h.Headers['Content-Length'])[0])` 后重跑判绿；首跑日志留档 `reports\post-release-check-20261209-attempt1.txt`，通过日志 `reports\post-release-check-20261209.txt`（脚本本体 `.superpowers\sdd\post-release-check-20261209.ps1` 仍纯 ASCII，NON_ASCII=0）。

**⑤ 台账（走闸门，未手工编辑）**
- 补丁文件：`docs\relay\patch-fluxfile-5-0-0-release-20261209.json`（`notes_append` + `ledger_docs_append`）。
- 干跑：`relay-ledger.ps1 -Action commit -DryRun` → `LEDGER_CAS_OK sha256=4EBBAB6C…`、`LEDGER_RULES_OK stages=5->5 sessions=5->5 notes=27->28`、**DRYRUN_EXIT=0**。
- 正式执行：`-ExpectSha256 4EBBAB6C66DD269C19387A855C02A0DF3A6ED2C0950A76662F0A6366E5B4FE8B` → `LEDGER_COMMITED before=4EBBAB6C… after=79ADD4F9A6A3E3F3136C431332DFC76B6D88D09390A39022258EC7D5DBD48240 notes=27->28`，**EXIT=0**。
- 回读 `docs\relay.json`：`status=done`、`current_stage=5/5`、`notes=28`、`ledger_docs=10`、`updated_at=2026-12-09 18:58:25`。
- ⚠️ 台账仍属于**旧链**（`workspace_dir=F:\soft\00selfmade\filemanager\sigma-file-manager`、goal=`batch93-97 upstream roadmap`）。闸门只有追加动作、**没有**「新建链」动作 ⇒ 新链台账只能由 `docs\relay\start-relay.ps1` 起环时生成。

**仍未做（下一轮起点，按优先级）**
1. **Task 11「文档口径」整块未做 —— 发布后最高优先级遗留**：仓库已改名上线，但 GitHub 首页的 README 仍是旧品牌。实测品牌残留：`README.md` = `Alpha File Manager` **16** 处 + `alpha-file-manager` **24** 处 + `Sigma File Manager` 6 处 + `sigma-file-manager` 4 处、**`FluxFile` 0 处**；`README.zh-CN.md` 同量级（16/23/6/4，FluxFile 0）；`NOTICE.md` 1+2；`AGENTS.md` 5+16+2+12（`§0.2` 仍写「品牌名固定 Alpha File Manager」，**FluxFile 3 处**）。`CHANGELOG.md` 已有 `## [5.0.0] - December 2026` 条目（第 3 行，FluxFile 6 处），历史条目保留旧品牌属设计内（历史事实不改写）。
   计划书 Task 11 Step 1–3 是这块的验收标准：README 标题 → `FluxFile`、仓库链接 → `kizemo/FluxFile`、下载链接 → `https://www.aiec.fun/fluxfile/`、英文版禁中文（`npm run verify:readme` 会拦）、`NOTICE.md` 只改本 fork 产品名、`docs/AGENT-RELAY.md` 与 `docs/RELAY-ADAPTATION.md` 与 `docs/relay/*.ps1` 口径同步。
2. **Task 14「接力链自举」未做**：`docs\relay.json` 仍指向旧仓路径；`docs\relay\` 下**实测 21 个文件**仍写旧绝对路径（去重后 17 个文件名：`ACTIVATION-PROMPT.txt`、`chain-context.md`、`next-relay-prompt.txt`、`host-project.txt` 相关的 `PARENT-STATUS.md`、`stage-1..5-inventory.md`、`stage-7-inventory.md`、`b95-adjudication.md`、`batch73-stage-3-verification.md`、`chain-start-*.md`、`install-dryrun.txt`、`install-report.md` 等）。
3. `docs\relay\patch-dryrun-probe-20261209.json` 是上一轮的干跑探针文件，**未提交**（正式补丁已提交）。
4. §11.15 遗留未修：`fluxfile-upgrade.log` 并发覆盖（安装目录沿用旧品牌名 `Alpha File Manager`）、备份兜底源仍指向 `C:\ProgramData`、`installer.nsi` L309–454 五份重复注释块。

**本轮工具坑（新增）**
① `git push` 被拒不等于「没 fetch」：先 `git fetch origin main` + `git log --oneline HEAD..origin/main` 看差多少。本轮只差一个提交 ⇒ `git merge origin/main --no-ff` 零冲突解决（比 rebase 一百多个提交安全得多）；合并前先确认该提交改的文件本地有没有动（`git diff --stat <base> HEAD -- <file>`），没动才不会撞。
② PowerShell 7 的 `Invoke-WebRequest.Headers` 是 `Dictionary<string,string[]>` ⇒ 取响应头要 `@($h.Headers['Content-Length'])[0]` 再转数值；而且**别用一个大 try 包住整站检查**，否则一行类型错会把已经通过的断言一起记成 FAIL（本轮就发生了）。
③ 门禁必须**在最终推送的那棵树上**再跑一次：跑完 check 后又发生了合并远端提交这种写操作，就在合并后的树复跑了一次（两处都 `CHECK_EXIT=0`）。
④ `relay-ledger.ps1 -Action commit` 只改 `docs\relay.json` 文件，**不代做 git 提交** ⇒ 追加完仍要自己 `git add docs/relay.json` 并用**英文标题**提交（提交标题语言闸门会扫暂存区）。
⑤ GitHub Release 走脚本 `github` 子命令而不是手写 `gh release create`：脚本会强制 `expectedTitle='FluxFile v5.0.0'`、`--draft=false`，并回读 `isDraft/name/publishedAt` —— 上一版 4.0.4 就是因为手写命令漏了 `--draft=false` 而长期停在草稿态。

---

### 11.17 默认安装路径落到 D 盘 + 导航器双击关标签 + 旧品牌目录守卫根因（2026-12-09 晚）

**背景与目标**

5.0.0 改名为 FluxFile 后，装出来的程序却躺在 `C:\Program Files\Alpha File Manager`（旧品牌目录）。用户本轮提了两条具体改动要求：

1. 默认安装路径改成 `D:\Program Files\FluxFile`；**D 盘不存在则装 C 盘**；用户配置文件也要迁到指定路径。
2. 导航器页面**双击标签页**＝关闭该标签页打开的目录；**如果是最后一个标签页，退回「位置页」**（`/home` 路由）。

同时承接原链的 Task 11（文档品牌口径）与 Task 14（接力链自举）。

**代码改动（全部已落盘）**

| 文件 | 改了什么 |
| --- | --- |
| `src-tauri/installer/installer.nsi` | 新增 `PREFERREDINSTALLDRIVE "D:"` / `PREFERREDINSTALLROOT "D:\Program Files"`；`.onInit` 调 `FluxComputePreferredInstallDir` 算默认目录：**驱动探测用 `IfFileExists "${PREFERREDINSTALLDRIVE}\*.*"`**（原写法 `System::Call kernel32::GetDriveTypeA` 的 `i.r0` 从不把返回值写回寄存器 ⇒ 真机上每次都回落 C 盘），命中则 `D:\Program Files\FluxFile`，否则 `$PROGRAMFILES64\FluxFile` |
| `src-tauri/installer/installer.nsi` | `Section Install` 里 **`!insertmacro NSIS_HOOK_PREINSTALL` 之后**再补一道守卫：`Call FluxRejectLegacyInstallDir` + `SetOutPath $INSTDIR`（钩子会改 `$INSTDIR`，第一道守卫会被绕过，详见下方根因） |
| `src-tauri/installer/installer.nsi` | `RestorePreviousInstallLocation` 重写：**只读当前品牌 MANU key**（`Software\kizemo\FluxFile`），末段等于旧品牌名 `Alpha File Manager` ⇒ 拒绝复用；其余（含用户自选目录）原地保留。旧品牌 MANU key 完全不再读 —— 它正是把 FluxFile 带进旧目录的真凶 |
| `src-tauri/installer/hooks.nsh` | 新增 `!define CURRENTDATADIRNAME "com.fluxfile.app"`，18 处扩展部署 / 卸载清理路径由 `com.sigma-file-manager.app` 改为当前品牌目录 |
| `src/stores/storage/workspaces.ts` | `closeTabGroup(tabGroup, options?)`；最后一个标签页时按 `options.navigateHomeIfLast` 走 `navigateToHomePage`；`closeAllTabGroups(behaviorOverride?)` 支持强制回位置页 |
| `src/modules/tab-bar/tab/tab.vue` | 新增 `handleTabDoubleClick`：`closest('.tab__close-button')` 时不重复触发；`preventDefault` + `stopPropagation`；emit `close-tab` 带 `{ navigateHomeIfLast: true }` |
| `src/modules/tab-bar/tab-bar.vue` | `@close-tab="(group, options) => closeTabGroup(group, options)"` 透传选项 |

**测试**

- `src-tauri/installer/__tests__/fluxfile-cross-brand.test.ts`：默认 D 盘目录 + C 盘回落、不再读旧品牌 MANU key、拒绝末段为旧品牌名的目录、扩展落到 `com.fluxfile.app`。
- `src-tauri/installer/__tests__/kill-app-tree-embed.test.ts`：随 hooks.nsh 改用 `!define` 同步断言。
- `src/modules/tab-bar/__tests__/tab-double-click.test.ts`（新文件，4 条静态守卫）+ `src/stores/storage/__tests__/workspaces.test.ts`（新增 2 条：最后一个标签页 → `router.push({ name: 'home' })`；不带标记时不走 home）。

**本轮最重要的根因（踩到了必须记下来）**

真机静默安装**仍然**把文件写进 `C:\Program Files\Alpha File Manager`。**不是** `${GetFileName}` 参数顺序（那个错在首版修复里确实存在、也已改正：FileFunc 签名是 `GetFileName <path> <resultVar>`，路径在前、结果变量在后，写反只会静默拿到空串），**也不是** `GetDriveTypeA` 探测（已改成 `IfFileExists`）。

真凶是 `hooks.nsh` 的 `NSIS_HOOK_PREINSTALL` 钩子 —— 它在模板自己的守卫**之后**动了 `$INSTDIR`：

```
ReadRegStr $0 HKLM "${MANUPRODUCTKEY}" ""      ; 取到的正是旧品牌目录
Call AlphaNormalizeInstDir
StrCpy $INSTDIR "$1"                             ; ← 把 $INSTDIR 改回旧目录
SetOutPath "$INSTDIR"                            ; ← 重新发一次 SetOutPath
```

模板里 `Section Install` 的顺序是 `Call FluxRejectLegacyInstallDir` → `SetOutPath $INSTDIR` → `!insertmacro NSIS_HOOK_PREINSTALL` → `File ...`。钩子读的是**当前品牌** MANU key，而那把 key 的值恰好是上一轮装歪时写下的 `C:\Program Files\Alpha File Manager` ⇒ 钩子把 `$INSTDIR` 又改回旧目录并重新 `SetOutPath`，模板层的三层守卫全部被绕过。

**这正好解释了真机上的全部现象**：`D:\Program Files\FluxFile` 被创建成**空目录**（模板的 `SetOutPath` 先建的；NSIS `SetOutPath` 会创建目录），而文件落在旧目录（钩子发的 `SetOutPath`）；`HKLM\SOFTWARE\kizemo\FluxFile` 默认值 = 旧目录（注册表在钩子之后写，读的是被改回的 `$INSTDIR`）。

**修复**：钩子之后再拒绝一次旧品牌目录，并重新发一次 `SetOutPath`（`installer.nsi` 的 `Section Install`，`!insertmacro NSIS_HOOK_PREINSTALL` 之后）：

```
!insertmacro NSIS_HOOK_PREINSTALL
Call FluxRejectLegacyInstallDir
SetOutPath $INSTDIR
```

判据补充（两条都是踩出来的）：

- 静默安装 `INSTALL_EXIT=0` **不代表装对了位置**；必须回读 `HKLM\SOFTWARE\kizemo\FluxFile` 的默认值和磁盘上的实际目录。
- 判「文件有没有被重写」要看 **`uninstall.exe` 的 mtime**（安装时刻现写），不能看 `fluxfile.exe`（NSIS `File` 保留源文件时间戳 ⇒ mtime = 构建时间）。
- **空目录 ≠ 装成功**：`D:\Program Files\FluxFile` 存在但里面没文件，说明 `$INSTDIR` 曾经指向过它而已。

**「用户配置文件也要迁移到指定路径」的口径**

按字面把用户数据搬进 `D:\Program Files\FluxFile` 本轮**未实施**，原因是 Program Files 对普通用户不可写、破坏 per-user 数据模型，并会让 Task 5/6 已验证的 518 MB 迁移链失效。实际落地口径是：**数据留在 per-user AppData（`%APPDATA%\com.fluxfile.app`），安装器写出的扩展/用户配置一律落到当前品牌目录**（`com.fluxfile.app`，不再写旧品牌目录），并修好了跨品牌升级时的目录继承。

**本轮工具坑（新增）**

① `makensis` **没有 `/I` 选项**（也没有 `-I`），传了会把整段用法打印出来并中止；NSIS 头文件路径由 `$NSISDIR\Include` 自动提供，不用传。
② 自造 NSIS 夹具脚本里带中文注释时，必须给 makensis 加 `/INPUTCHARSET UTF8`，否则报 `Bad text encoding`（tauri 打包器自己就带这个开关，所以正式构建不受影响）。
③ 静默安装前**先杀掉 `fluxfile` 进程**，否则文件被占用；安装后要回读注册表与目录，别只看退出码。
④ FileFunc 宏（`${GetFileName}` 等）参数顺序是「输入在前、输出在后」，写反不会编译报错，只会静默拿到空串。
⑤ bash 里 `cd` 之后再写文件会被权限门拦（重申）：一律用绝对路径或依赖会话默认工作目录。
⑥ **NSIS 的守卫要放在「所有能改 `$INSTDIR` 的东西」之后**：`hooks.nsh` 的 `NSIS_HOOK_PREINSTALL` 会在模板守卫之后 `StrCpy $INSTDIR "$1"` + `SetOutPath "$INSTDIR"`。本轮就因为守卫写在钩子前面而被绕过（真机落回旧品牌目录），改成「钩子后再拒绝一次 + 再发一次 `SetOutPath`」才成立。
⑦ **NSIS `SetOutPath` 会创建目录** ⇒ 安装后出现空目录只说明 `$INSTDIR` 曾经指向过它，不代表文件写进去了；判「装成功」要看文件与注册表，不看目录是否存在。
⑧ **NSIS `File` 保留源文件时间戳** ⇒ 安装目录里 `fluxfile.exe` 的 mtime = 构建时间；判断「这次安装有没有真的写文件」要看 `uninstall.exe`（安装时刻现写）的 mtime。

**未完成 / 下一阶段**

- **Task 11（文档品牌口径）**：全仓 "Alpha File Manager" 共 **1583 处 / 339 文件**（`README.md` 16、`README.zh-CN.md` 16、`AGENTS.md` 5、`NOTICE.md` 1、`public/changelog/**` 多语言历史、`extensions/kizemo.focus-sync/**` 侧车与安装脚本）。本轮**未动**，下一阶段处理。
- **Task 14（接力链自举）**：`docs\relay\` 下仍有 **21 个文件**写旧绝对路径，需要改成仓内相对/自举写法。本轮**未开工**。
- 下一阶段建议顺序：Task 14 接力链自举 → Task 11 文档口径（两者都会改大量文件，串行做，便于门禁与提交标题管控）。

<!-- INSTALL-VERIFICATION -->

**真机验收（release 产物静默安装，2026-12-09 晚）**

产物：`src-tauri\target\release\bundle\nsis\FluxFile_5.0.0_x64-setup.exe` 与 `release\local-builds\FluxFile_5.0.0_x64-setup.exe` **同哈希** —— 47,409,846 B，SHA256 `D45C567BD0225A87A630A167246B53C9288DB305382B36434898E8065565DF22`，mtime 20:37:54。静默安装 `/S`（提权）：`INSTALL_EXIT=0`，耗时 27 s。

| 判据 | 结果 |
| --- | --- |
| `D:\Program Files\FluxFile\fluxfile.exe` 存在 | **True** |
| 安装目录内容 | `extensions,tools,fluxfile.exe,uninstall.exe` |
| `HKLM\SOFTWARE\kizemo\FluxFile` 默认值 | **`D:\Program Files\FluxFile`**（修复前是 `C:\Program Files\Alpha File Manager`） |
| 卸载记录 `InstallLocation` | `D:\Program Files\FluxFile`（ver 5.0.0） |
| 旧品牌目录 `C:\Program Files\Alpha File Manager` | 仍在（**未删，属未授权操作**），但内容 mtime 全部停在旧值：`extensions@18:40:08`、`tools@20:24:14`、`fluxfile.exe@20:22:24`、`uninstall.exe@20:23:56` ⇒ **本轮安装没有再写旧目录** |
| `%APPDATA%\com.fluxfile.app` | files=2970 bytes=524715348（安装前后逐字相同） |
| `%LOCALAPPDATA%\com.fluxfile.app` | files=447 bytes=54985872（安装前后逐字相同） |
| 扩展 | `ext(current)=True`、`ext(legacy)=True` |

门禁：`npm run check` → **CHECK_EXIT=0**（386 个测试文件 / 4145 条用例全绿，含本轮新增的 1 条「钩子之后再守卫」用例）。

NSIS 语法快检：对**渲染后的**安装器副本打同一份补丁后 `makensis /INPUTCHARSET UTF8` → `MAKENSIS_EXIT=0`（打包前 10 秒级拦住语法错，不浪费 10 分钟编译）。

---

**导航器双击关标签的真机验收（debug 产物 + CDP，2026-12-09 夜）**

取证方式：`npm run tauri -- build --debug --no-bundle` 的 debug 产物（**带内嵌前端**）＋ 窗口配置临时开 CDP 端口 9333 ＋ 隔离数据目录 `SFM_E2E_DATA_DIR`（仅 debug 生效，不碰用户真实数据）。**插桩已回滚**：`src-tauri/tauri.conf.json` 的 `additionalBrowserArgs` 已删除（`git diff` 对该文件现为空），交付产物不含调试端口；注意盘上 `src-tauri\target\debug\fluxfile.exe`（133,881,344 B，mtime 21:12:34）**仍是带端口那一版**，下次重建才会去掉。

| 判据 | 结果 |
| --- | --- |
| 进 `/navigator` 后标签数 | 1 |
| 更新日志对话框 | `overlay-dismissed`（Escape 关闭；其遮罩会吞掉所有点击） |
| 双击目录条目后标签标题 | `位置` → `C:`（`titleChanged=true`，标签确实指向真实目录） |
| 加第二个标签后标签数 | 2 |
| **双击第一个标签（标题 `C:`）** | **标签数 2 → 1**，路由仍 `/navigator` |
| 再双击到只剩最后一个 | `one-tab-left`（count=1，path=`/navigator`） |
| **双击最后一个标签** | **路由 → `/home`，标签数 0**（位置页「主页」） |

证据：`_acceptance\tab-dblclick-cdp\cdp-summary.json`（探针摘要）、`04-after-first-double-click.png`（只剩一个标签、仍在导航器）、`05-after-last-double-click.png`（已回到位置页）；日志 `.superpowers\sdd\cdp-dblclick3.log`。探针 `.superpowers\sdd\fluxfile-cdp-dblclick.mjs`，运行器 `.superpowers\sdd\fluxfile-cdp-run.ps1`。

收尾门禁：`npm run check` 在**回滚 CDP 插桩之后的最终树**上复跑 → **CHECK_EXIT=0**（386 个测试文件 / 4145 条用例全绿，日志 `.superpowers\sdd\check-final.log`）。

**这一轮新踩到的三个坑（决定了上面的取证路线）**

⑨ **首次启动的「更新日志」对话框是后台异步弹的**（`use-init.ts` 用 `runInBackgroundWithTrace('background:changelog.checkAndShow')` 调起），遮罩 `.sigma-ui-dialog-overlay` 是 `position: fixed` 全屏门户，**会吞掉标签栏上的所有点击** —— SendInput 与 CDP `Input.dispatchMouseEvent` 一样落空。此前「双击没反应」的假阴性就是这么来的（CDP 事件计数显示 trusted `dblclick` 确实派发了，但 `targetClasses = "sigma-ui-dialog-overlay"`）。⇒ **探针必须在每次真实点击前先关遮罩**（Escape 即可，本轮实测有效），否则一切「点击无反应」的结论都不可信。
⑩ **`cargo build` 产出的二进制不带 custom-protocol**（页面只有 about:blank），**只有 `npm run tauri -- build --debug --no-bundle` 的产物带内嵌前端** ⇒ E2E / CDP 取证只能用后者。
⑪ **WebDriver 套件在本项目建不了会话**：`tauri-driver` + msedgedriver 158.0.4370.61 报 `session not created: DevToolsActivePort file doesn't exist` / `POST /session` 超时（与「wry 不透传 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`」同源）。`e2e-webdriver/wdio.conf.js` 里 `alpha-file-manager.exe` → `fluxfile.exe` 的失配已修（更名后一直失配），用例 `e2e-webdriver/test/specs/navigator-tab-double-click.e2e.js` 已写好，**但目前跑不通，只能当代码资产留档，不得声称通过**。

### 11.18 Task 11 文档品牌口径收口 + Task 14 装置重指向（2026-12-09 夜，接力会话）

**身份与入口**：本会话按 §11.17 与 `docs/plan-2026-12-08-fluxfile-rebrand.md` 的 Task 11 / Task 14 接手；仓库根 `F:\soft\00selfmade\FluxFile`，开工时 HEAD `b1067faa`。

**本轮改动（一次脚本执行 + 三处补正）**。批量改写脚本：`.superpowers/sdd/rebrand-copy-sweep.cjs`（UTF-8 无 BOM，一次跑完，`EXIT=0`）。

| 文件 | 字节（sweep 后） | 改动 |
| --- | --- | --- |
| `README.md` | 53,756 → 53,356 | `kizemo/alpha-file-manager` 17 处、`www.aiec.fun/alpha-file-manager` 5 处、`alpha-file-manager-logo.png` 1 处、`cd alpha-file-manager` 1 处、`Alpha File Manager` 16 处 |
| `README.zh-CN.md` | 46,973 → 46,583 | 同上（slug 类 16 处） |
| `NOTICE.md` | 1,241 → 1,231 | `Alpha File Manager is an independent fork` → `FluxFile is an independent fork` |
| `AGENTS.md` | 157,266 → 157,515 | 6 处当前口径：品牌名（19 行）、受保护常量两处加 `com.fluxfile.app` 注记（20 / 140 行）、外层目录保留条件（43 行）、§2 品牌（139 行）、relay 段（1222 行） |
| `docs/RELAY-ADAPTATION.md` | 7,027 → 7,023 | 项目名 → `FluxFile（原 sigma-file-manager）`；工作区 → `F:\soft\00selfmade\FluxFile` |
| `.github/media/alpha-file-manager-logo.png` | 删除（31,145 B） | 改名 `fluxfile-logo.png`，内容未动 |
| `docs/relay.json` | 60,473 → 60,964 | `workspace_dir` / `host_project` / `host_workspace_dir` → 新仓库；`host_project_mode` `parent` → `root`；`status` 保持 `done`；新增 `chain_closed_at` 与 `chain_closeout_note` |
| `docs/relay/host-project.txt` | 31 → 25 B | 单行 `F:\soft\00selfmade\FluxFile` |

补正（sweep 之后二次排查发现，不在 Task 11 原清单，但同属「当前口径」）：

1. `AGENTS.md:967`（§2.22 第 3 条）：`--title "Alpha File Manager v<版本>"` → `--title "FluxFile v<版本>"`。该条是**今后**发版要遵守的家规，不是历史记录，必须与 5.0.0 实际标题 `FluxFile v5.0.0` 一致。
2. `.github/workflows/release.yml:104`：`--title "Sigma File Manager v$VERSION"` → `--title "FluxFile v$VERSION"`。发版工作流里唯一会被用户看到的品牌串。
3. `scripts/release-publish.mjs:27-28`：头部注释把默认站点写成旧路径，实际第 50/51 行早已是 `E:\办公文件\L1网站\fluxfile` 与 `https://www.aiec.fun/fluxfile`。只改注释、不动常量；`LEGACY_SITE_DIR` / `LEGACY_SITE_URL`（55/56 行）是**故意保留**的双写兼容，供旧客户端读旧路径，不得删。

**验证证据**

- `npm run verify:readme` → `OK    README.md 的语言切换条之外没有中文。`（`EXIT=0`）。
- 残留复核（脚本改完即测）：`README.md` Alpha File Manager=0 / alpha-file-manager=0 / AFM=0 / FluxFile=34；`README.zh-CN.md` 0/0/0、FluxFile=33；`NOTICE.md` 0/0/0、FluxFile=1；`docs/RELAY-ADAPTATION.md` 0/0/0、FluxFile=2。
- `git diff --stat`：sweep 后 18 文件 / 578 插入 / 135 删除；加上上述 2 个补正文件共 20 文件（另含上一轮遗留的安装器、标签栏、E2E 改动）。
- 未跟踪：`.github/media/fluxfile-logo.png`、`docs/relay/patch-dryrun-probe-20261209.json`、`e2e-webdriver/test/specs/navigator-tab-double-click.e2e.js`、`src/modules/tab-bar/__tests__/tab-double-click.test.ts`。
- 站点可达性：`https://www.aiec.fun/fluxfile/` 返回 200，标题「FluxFile 下载」，正文首行「Windows 文件管理器 · 原名 Alpha File Manager」。

**Task 14 决策：只重指向，不起新链**。计划原文的「按 `-MaxStages 13`、`current_stage 0` 起新链」**不执行**：Task 1–13 已完成、5.0.0 已发布，归零会让新会话重跑全部工作，属有害操作。实际做法是①三个路径字段指向新仓库、`host_project_mode=root`；②`status` 保持 `done`、`max_stages` 保持 `5`，并写入 `chain_closed_at` / `chain_closeout_note`（note 里明写「不要把 current_stage/max_stages 改成 0/13」）；③干跑验证装置可用。

**干跑结果**（`start-relay.ps1 -Target <新仓库> -PlanDoc <plan> -MaxStages 13 -WorkspaceDir <新仓库> -DryRun`，日志 `.superpowers/sdd/relay-dryrun-20261209.log`）：

```
OK workspace=F:/soft/00selfmade/FluxFile
OK head=b1067faa dirty_files=24
OK runtime=mcode source=descriptor
OK host_project_expected_matches expected=F:\soft\00selfmade\FluxFile
OK host_project_value value=F:\soft\00selfmade\FluxFile source=expectation mode=exact
OK ledger_sha256=5A690CCBD2490930712113022BEE397A9D47B7497A92FD0EAACC6CB1BEBE8854 status=done current_stage=5 stages=5 sessions=5
FAIL reason=chain_exhausted current_stage=5 max_stages=5
EXIT=3
```

解读：**工作区与宿主 project 闸门都逐字认新路径**，随后按设计以 `chain_exhausted` 拒绝重跑已完成链——期望行为，不是故障。

**下一轮真要起新链的前置动作（实测）**：`-MaxStages 13` **不能**抬开 `chain_exhausted`（账本里的 `max_stages=5` 优先）。可靠路径是先把 `docs/relay.json` 归档到 `docs/relay/archive/`，再跑启动器重建账本。退出码契约：`0` 成功 / `2` 工作区非法或 host project 闸门拒 / `3` 已有链在跑或台账不可起 / `4` 锁拿不到。**禁止手写 `session_create` 起链**。

**有意保留、未改的旧品牌串（判读结论）**

- `AGENTS.md` 其余 `alpha-file-manager` 命中（33、145、351、492、494、499、503、685、695、802、923、1022、1024、1123、1206 行）全部是历史实测事实或历史路径（旧 exe 名、旧站点目录、旧 API 路径）⇒ 按「历史保持原貌」保留。
- `docs/relay/next-relay-prompt.txt`（23,407 B）与 `chain-context.md` 是旧链 batch 93-97 的快照，**不可 sed 替换路径**（会产出自称 stage 5 of batch93-97 的错误 prompt），留作历史。
- `.github/workflows/release.yml` 232–288 行的 `Sigma-File-Manager-…` 是同一工作流内自产自用的资产名（258 行二进制名同理），改名牵动 linux 打包链，未动。
- `scripts/verify-publish-bundle-quarantine.mjs:76-78` 的 `Alpha File Manager_9.9.x_x64-setup.exe` 是隔离校验夹具名，改名会改测试语义，未动。
- `docs/archive/**`、`docs/marketing/drafts/**`、`docs/winget/README.md`、`extensions/**` 的 README 不在 Task 11 范围（历史归档 / 包名事实 / 侧车自述），未动；`docs/screenshots/afm-main-window-*.png` 属历史验收资产，不重命名。

**旧目录盘点（供删除决策）**：`F:\soft\00selfmade\filemanager` 共 **491,291 个文件 / 104,286,754,513 B（约 97.1 GiB）**。内含回退副本 `sigma-file-manager.pre-fluxfile`（工作区干净、`DIRTY_LINES=0`，HEAD `25cbc0fe` 在新仓库存在，20 个本地分支 tip 全在、`MISSING_IN_NEW=0`）、`_trash-2026-11-10`、`.superpowers` 探针与日志、若干 `afm-*` 夹具、`node_modules`、Rust `target`。旧副本的保留条件（Task 12 全绿 + 5.0.0 已发布）**已满足**，技术上可删；删除不可逆，用户拍板前**未删**。

**旧目录复核补正（2026-12-09 本轮实测，推翻上段的两个默认读法）**：① `_trash-2026-11-10` 在**旧目录内部**（`F:\soft\00selfmade\filemanager\_trash-2026-11-10`），`F:\soft\00selfmade` 下**没有**同名同级目录 —— `AGENTS.md` §0.2 那句「外层只保留 `_trash-2026-11-10` 与旧仓回退副本」易被读成同级，实际是 `filemanager\` 内的两级。② 旧目录**顶层不是 git 仓库**（`git -C … rev-parse --show-toplevel` → `fatal: not a git repository`，exit 128）；顶层内容是探针脚本 / `afm-*` 夹具 / 截图 / `node_modules`，源码只在子目录回退副本里，回退副本已复核为干净（`COPY_DIRTY_LINES=0`、HEAD `25cbc0fe`、`cat-file -e` 在新仓库 exit 0）。
③ **回收站是另一个项目的独立仓库，且只此一份**：2,131 条目 / 1,748 文件 / 719,610,566 B，内含 `.git`（629 文件 / 36,328,512 B），HEAD `90e87e6`、**84 个提交**、14 个 ref（`main` + `v0.1.0`、`v0.2.0`、`v0.5.7-verified-20261008`、`v0.5.8`、`v0.5.8-packaging-baseline-20261008`、`v0.5.8-user-verified-20261008`、`v0.5.9`、`v0.5.9-packaging-20261009`、`focus-sync-ctrl-l-2026-10-13`、`focus-sync-v0.5.7-working`、`bug1-three-gate-20261008`、`bug1-two-gate-20261008`、`dedup-direct-20261008`）。与同盘 `F:\soft\00selfmade\focus-sync`（`0c18680`、**仅 5 个提交**、只有 `main`）**完全不相交**：14 个 ref 的提交对象在活副本 `cat-file -e` **全部不存在**，回收站 `main` 也不是活副本 `main` 的祖先（`merge-base --is-ancestor` exit 128）。⇒ **删旧目录会连带销毁这份 84 提交的 Focus Sync 历史**；要留历史就先 `git bundle create` 再删，只删 `sigma-file-manager.pre-fluxfile` 与探针目录可保全它。`_trash-2026-11-10` 名称里的「trash」在这里是误导性命名。

**删回收站会不会影响内置的 Focus Sync —— 结论：不会（2026-12-09 实测判定）**。判据四条：① 内置扩展就是 `extensions/kizemo.focus-sync` 本身，**41 个文件被 FluxFile 仓库直接跟踪**，`git ls-files -s` 全部是 `100644`（普通文件，**不是** `160000` 子模块），扩展目录内 `Test-Path .git` = False，仓库根 `.gitmodules` 不存在 ⇒ 它是 FluxFile 内的普通目录，没有任何外部仓库指针。② 扩展顶层只有 `bin` / `dist` / `installer` / `locales` / `sidecar` / `icon.png` / `kizemo.focus-sync-0.5.9-setup.exe` / `LICENSE` / `package.json`，构建与运行读的是这些；`extensions` 下只有 `kizemo.focus-sync` 与 `kizemo.git` 两个目录，无外链。③ 全仓 `00selfmade` 命中里落在扩展源码内的 6 处**全是测试夹具或文档注释字面量，不是生产读盘**：`state.rs:1108` 在 `mod v516_write_back_tests` 内的 `const AFM_PATH`、`writer.rs:345`/`431` 两个 `#[test]` 的 `let target = "…"`、`uia_inject.rs:1768-1792` 的 `folder_readback_matches` 断言样例、`reader.rs:21` 的 UIA 抓样 doc 注释、`reader.rs:273-274` 的 `parse_address_label` 断言 —— 这类字符串指向不存在的目录也照常编译、照常通过。④ 这 6 处指向的是 `…\filemanager\sigma-file-manager`（**回退副本**），不是 `_trash-2026-11-10`（**回收站**）⇒ 回收站与内置扩展之间零引用。**唯一真实损失**是回收站里那份 84 提交的 Focus Sync 历史（≈686 MiB，占旧目录 0.7%）不可再生；要留就先 `git bundle create` 再删。附带判读：内置安装包名是 `0.5.9`，与回收站 `v0.5.9` / `v0.5.9-packaging-20261009` 两个 tag 对得上，说明两者同源快照 —— 但当前 sidecar 源码**已在 FluxFile git 里**（那 41 个文件），回收站的增量价值只是提交演进史，不是可构建产物。

**门禁（收口前跑的整条 `npm run check`，日志 `.superpowers/sdd/check-1118.log`）**：`CHECK_EXIT=0`，11 个阶段全过 —— `ts`；`lint:eslint:check` + `lint:stylelint:check`（`--max-warnings 0`，0 warning）；`test:unit:run` **386 文件 / 4145 用例全过**（`Duration 133.30s`，`maxWorkers=8`）；`verify-changelog`；`verify:readme`；`verify:changelog-language`；`verify:commit-subject-language`；`verify:sandbox`（`RESULT: VALID (0 violations / 20 patterns)` + `[sandbox-gate] OK 全部扩展入口通过`）；`verify:tokens`（`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`，另附 3 条对比度 < 4.5 的 `REPORT` 行，属脚本既有豁免项、非本轮回归）；`verify:icons`（`total=134 named=113 unnamed=21 known=21 new=0`）；`verify:sliders`（`sliders=10 named=10`）。
补一条口径：`package.json` 的 `check` 实为 **11** 步，比 `AGENTS.md` §0.3 表格列出的 9 项多 `verify:tokens` / `verify:icons` / `verify:sliders`（表格未列全，非本轮引入，后续改表格时一并补）。

**本轮工具坑**：① 计划与摘要里出现的路径不一定真实存在——`scripts/registry.json` 本轮 `Test-Path` 为 False（只有 `registry.schema.json`），动笔前先 `Test-Path` 一次可避免误改。② 启动器干跑要重定向到文件再 `Get-Content -Tail` 读，不挂管道。③ 干跑返回 `EXIT=3` 时先看 `FAIL reason=`，`chain_exhausted` 属正常闸门，不要当故障去删锁。

### 11.19 用户三项报障修复：大像素 JPG 缩略图 / PSD 缩略图 / 网盘登录态不刷新（2026-12-10，接力会话）

#### 一、用户提的三个问题与对应根因（全部已坐实，非推断）

1. **`G:\study\蒋鹏11月份\第二天\第二天上午\照片\` 里的 jpg 不显示缩略图。**
   该目录 23 个文件（`2026_11_27_*_IMG_*.JPG`，11.6–15.1 MB），.NET 实测尺寸 **5712×4284 = 24,470,208 像素（24.5 MP）**。
   根因：`src-tauri/src/image_thumbnails.rs` 的 `validate_image_thumbnail_source()` 里 `MAX_THUMBNAIL_SOURCE_PIXELS = 16_777_216`（16 MP）把整张图直接判死 ⇒ 缩略图请求返回 Err，界面上只出占位图。
   **这是「像素上限误杀合法照片」，不是照片坏了** ⇒ 修法是引入 IDCT 缩放解码，不是让用户改图。
2. **要支持 psd 缩略图**（用户明确要求「尽量不从头创建，引用 GitHub 开源项目」）。
   根因：`image` crate 不认 PSD，此前完全没有 PSD 解码通道。
3. **夸克网盘、阿里云盘显示「会话已过期，需要重新登录」，扫码登录成功后状态不更新。**
   根因（前端回显缺口）：`src/modules/settings/ui/categories/remote/connection-form.vue` 的 `handleSubmit()` 保存成功后只 `reset(); emit('saved', saved)`，**不刷新**四家网盘的 auth status；watch（1298 行）只在 `props.connection?.id` 或 `protocol` 变化时才刷新 ⇒ 编辑既有连接时 id 不变，状态卡永远停在「会话已过期」。
   后端侧其实是成功的：`%APPDATA%\com.fluxfile.app\quark-login.log` 有成功轮（`login state ready: __pus(len=120) + __puus(len=248)`），阿里云盘后端日志有 `login completed: credential stored` + `emit kind=ready`。

#### 二、本轮改动（全部已落盘）

**新增依赖**（`src-tauri/Cargo.toml`，Cargo.lock 已更新，`cargo fetch` exit=0）

| crate | 版本 | 选型理由（已写进 Cargo.toml 中文注释） |
| --- | --- | --- |
| `jpeg-decoder` | 0.3.2 | 提供 `Decoder::scale(requested_width, requested_height)`，可在 IDCT 阶段降采样后解码，是救回超像素 JPEG 的唯一现成路径 |
| `psd` | 0.3.5 | crates.io 上停更于 2024-01 的最新版，零运行时依赖（仅 thiserror），MIT OR Apache-2.0，上游 `github.com/chinedufn/psd` |

**Rust 侧**

- **新增** `src-tauri/src/psd_thumbnails.rs`（12,797 B）：`is_psd_path()`；`parse_psd_header()`（26 字节头预检：`8BPS` 签名 / 版本 1=PSD、2=PSB 拒绝 / 通道数 / 宽高 / 位深 / 色彩模式；上限 30,000 边长、40 MP 画布、256 MB 文件）；`read_psd_compression()`（自己按段序跳到图像数据段读 2 字节压缩方式，**在解析之前**判定 ZIP=2/3 直接拒绝）；`decode_psd_thumbnail_bytes()`（`catch_unwind(AssertUnwindSafe(...))` 包住 `Psd::from_bytes` 与 `rgba()`）；`decode_psd_thumbnail(path, max_dimension)`；含 8 个 `#[cfg(test)]` 单测。
- `src-tauri/src/lib.rs`：新增 `mod psd_thumbnails;`。
- `src-tauri/src/image_thumbnails.rs`：
  - 新常量 `MAX_THUMBNAIL_JPEG_SOURCE_PIXELS: u64 = 67_108_864`（64 MP）；`MAX_THUMBNAIL_SOURCE_PIXELS`（16 MP）保留但语义收窄为「**非 JPEG 整图解码**上限」，文档注释已同步改写。
  - 新函数 `is_jpeg_path()`、`validate_jpeg_scaled_thumbnail_source()`、`decode_jpeg_thumbnail_scaled()`、`jpeg_pixels_to_rgba()`（L8/L16/RGB24/CMYK32 → RGBA）、`decode_and_resize_thumbnail()`（PSD / 超预算 JPEG / 常规三条路径的统一入口）、`persist_image_thumbnail()`（临时文件 + 原子 rename + 并发下认现成那份）。
  - `generate_image_thumbnail_file()` 重写：PSD 走独立通道（**不调 `image_dimensions`**，因为 `image` crate 认不出这个格式）；非 PSD 按像素数分流；`should_use_original_image_thumbnail()` 原图直出判定保留。
  - `stage_and_scale_remote_thumbnail()` 重写：同样走 `decode_and_resize_thumbnail` + `persist_image_thumbnail` ⇒ 远程 PSD 与远程大 JPEG 一并支持。
  - 新增 `#[cfg(test)] mod jpeg_scaled_thumbnail_tests`（7 个用例，含 `generates_a_thumbnail_for_an_oversized_phone_photo`）。
- `src-tauri/src/quark_login.rs`：① Destroyed 分支的 `!SETTLED.swap(false, …)` 改为 `!SETTLED.swap(true, …)`；② poller 的「登录窗已不在」分支由「只写日志就 return」改为 `if !SETTLED.swap(true, Ordering::SeqCst) { emit_event(&app, "closed", None, Some("登录窗口已关闭。")); }` ⇒ poller 与 Destroyed 事件互斥、只发一次终态。

**前端侧**

- `src/constants/index.ts`：`FILE_EXTENSIONS.IMAGE` 增加 `'psd'`（第 28 行）。**不加** `src/stores/runtime/quick-view.ts` 的 `IMAGE_EXTENSIONS`（浏览器渲染不了 PSD）。
- `src/modules/navigator/utils/resolve-image-display-src.ts`：新增 `THUMBNAIL_ONLY_IMAGE_EXTENSIONS = new Set(['psd'])`，`shouldUseImageThumbnail()` 对 psd **永远**返回 true（否则 `preferOriginal` 为真时会把原图塞进 `<img src>` 只会得到破图图标）。
- `src/modules/settings/ui/categories/remote/connection-form.vue`：新增 `refreshRemoteAuthStatuses()`（四家统一刷新），watch 改调它；`handleSubmit()` 在 `emit('saved', saved)` **之前**调用它；阿里云盘 `case 'ready'`、夸克 `payload.status === 'ready'`、百度 `payload.status === 'ready'` 三处各加一次对应 `refresh*Status()`。
- `src/modules/navigator/utils/__tests__/resolve-image-display-src.test.ts`：新增 2 个用例（psd 恒走缩略图；psd 永不返回 originalSrc）。

#### 三、验证（数字全部盘上回读，可直接引用）

- **`cargo test --lib`**（`.superpowers/sdd/build-fb4.cmd cargo-test`，日志 `.superpowers/sdd/cargo-test-psd3.log`）：**1931 passed / 0 failed / 6 ignored / 0 measured**，`finished in 16.85s`，exit=0。其中本轮新增的 15 个用例逐条通过：`jpeg_scaled_thumbnail_tests` 7 个（`accepts_oversized_jpeg_within_the_scaled_budget`、`detects_jpeg_paths`、`keeps_the_whole_image_budget_at_16_megapixels`、`rejects_jpeg_beyond_the_scaled_budget`、`rejects_oversized_jpeg_file`、`rejects_zero_dimensions`、`generates_a_thumbnail_for_an_oversized_phone_photo`）+ `psd_thumbnails::tests` 8 个（`detects_psd_paths`、`parses_minimal_psd_header`、`rejects_non_psd_bytes`、`rejects_oversized_canvas`、`rejects_psb_documents`、`rejects_truncated_header`、`rejects_zip_compression_without_panicking`、`decodes_minimal_raw_psd`）。
- **`npm run check`**（日志 `.superpowers/sdd/check-1119.log`）：**exit=0，11 步全绿** —— `ts`；`lint:eslint:check` + `lint:stylelint:check`（`--max-warnings 0`）；`test:unit:run` **386 files / 4147 tests 全过**（`Duration 131.45s`）；`verify-changelog`；`verify:readme`；`verify:changelog-language`；`verify:commit-subject-language`；`verify:sandbox`（`RESULT: VALID (0 violations / 20 patterns)`）；`verify:tokens`（`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`）；`verify:icons`（`ICON_AUDIT total=134 named=113 unnamed=21 known=21 new=0`）；`verify:sliders`（`SLIDER_NAMES_OK sliders=10 named=10`）。

#### 四、PSD 压缩通道的现状与已知限制（下一轮别重复调研）

- **本机 12 个真实 PSD 样本全部是 comp=1（RLE）**，色彩模式 mode=3（RGB）、depth=8。样本：`F:\soft\00selfmade\FluxFile\src\assets\icons\FluxFile图标.psd`（10,302,021 B / 5 通道 / 1536×1536 / imageResourcesLen=4084 / layerAndMaskLen=7,384,132）、`F:\soft\00selfmade\ecclaw\src\logo_ec.psd`（286,488 B / 4 通道 / 600×600）、`F:\soft\00selfmade\cpp-handbook\…\cover-2nd.psd`（9,518,962 B / 3 通道 / 2469×3237）、`F:\soft\00selfmade\fluxlog\fLog.psd`（910,050 B / 4 通道 / 1000×1000）。
- **`psd` 0.3.5 对 ZIP（方式 2/3）是 `unimplemented!()`（panic，不是 Err）**：`sections/image_data_section.rs:202/206`，另有 `blend.rs` 11 处 `unimplemented!()`、`layer_and_mask_information_section/mod.rs:290` 图层级 ZIP `unimplemented!()`。本轮**在解析之前**就自己按段序读出压缩方式并对 ZIP 直接返回错误 ⇒ **ZIP 文件表现为「无缩略图」，不会崩溃、不会 panic**（有单测 `rejects_zip_compression_without_panicking` 守着）。
- **crates.io 上能解 ZIP 的 PSD crate 全部不理想**（已调研，不必再查）：`ag-psd` 0.3.0（2026-06，18,559 下载，自述「vibe-coded port」）、`zune-psd` 0.5.1（111k 下载，但源码确认 `if compression > 1 { return Err(UnknownCompression) }` ⇒ **不支持 ZIP**）、`tinypsd` 0.1.0（2026-11，57 下载）、`effectcraft-psd` 0.9.2（433 下载）。⇒ **决定不换 crate**；若下一轮要补 ZIP，优先自研一条基于**已在依赖树里的 `flate2 = "1.1"`**（`src-tauri/Cargo.toml:86`）的通道，不新增依赖。
- **`psd` crate 的 RLE 分支按 `channel_count == 4` 才读 alpha 字节计数**（`image_data_section.rs:130`），但数据起点 `channel_data_start = 2 + channel_count * height * 2` 是按真实通道数算的 ⇒ 5 通道 PSD 不会错位，只是 alpha 退化为不透明（RGB 预览正确）。
- **PSD 压缩方式不能用固定字节偏移 38 读**（会读到 imageResources 里的随机值，得到 1005/1028 这种假值）——必须按段序逐段跳过（26 字节头 → colorModeData → imageResources → layerAndMask，各为「4 字节长度 + 内容」），最后一段起点的 2 字节才是压缩方式。

#### 五、本轮新增探针与夹具（`.superpowers/sdd/`，该目录 gitignore 为 `*`）

- `.superpowers/sdd/psd-inspect.cjs`：按段序解析 PSD 压缩方式/通道数/宽高/位深/色彩模式。用法 `node psd-inspect.cjs <root…>`，输出 `FILE=… comp=N(NAME) ch=.. WxH depth=.. mode=..`。
- `.superpowers/sdd/make-psd-fixture.cjs`：生成 PSD 夹具。用法 `node make-psd-fixture.cjs <out.psd>`，已生成 `C:\Users\Duanyi\fluxfile-acceptance\psd-fixture.psd`（320×240 RGB/RawData，**230,440 B**）。
- 验收目录 `C:\Users\Duanyi\fluxfile-acceptance\` 现含 6 个文件：3 张真实大像素照片副本（`2026_11_27_09_36_21_IMG_1338.JPG` 13,811,966 B / `…_1339.JPG` 13,877,353 B / `…_1340.JPG` 12,653,525 B）+ `psd-fixture.psd`（230,440 B）+ `logo_ec_4ch_rle.psd`（286,488 B，真实 4 通道 RLE）+ `fluxfile_icon_5ch_rle.psd`（10,302,021 B，真实 5 通道 RLE）。
- `.superpowers/sdd/seed-accept-ws.cjs`：把 `%APPDATA%\com.fluxfile.app\user-data\user-workspaces.json`（及 `.userstate`）的 directory 标签页 path 改指验收目录，用法 `node seed-accept-ws.cjs seed|restore`（restore 从 `.acc1210-backup` 复原）。**必须改工作区 JSON 才切得到目标目录**（只改 `user-settings.json` 的 `navigator.defaultDirectory` 无效，见 AGENTS.md 坑位库）。
- ⚠️ **`seed-accept-ws.cjs` / `seed-accept-settings.cjs` 的 `seed` 每次都会覆盖 `.acc1210-backup`**（`copyFileSync(p, p+suffix)`）⇒ 第二轮灌夹具之后 `restore` 恢复回来的是**夹具**、不是原值（本轮就是这么把用户真实工作区顶掉的，第八节有完整回滚记录）。**灌夹具前先把原文件另存一份到仓库内**，别依赖脚本自带的 backup 槽。
- ⚠️ **`user-settings.json` 的 schema v35 是「扁平点号键」**：顶层键就叫 `navigator.layout.type` / `navigator.thumbnailSize` / `navigator.showFolderTree`，**不是**嵌套的 `navigator` 对象（旧 schema v31 才是嵌套对象）⇒ 按嵌套写会 `TypeError: Cannot read properties of undefined`。
- `.superpowers/sdd/restore-userdata-1210.cjs`：从 legacy 目录取真值回滚用户数据（用法 `node restore-userdata-1210.cjs`，先杀进程再跑），报告落 `.superpowers/sdd/fixture-userdata-1210/restore-report.txt`。
- `.superpowers/sdd/thumb-key-map.cjs`：按 `thumbnail_cache_key()` 公式反查缓存 PNG 归属，用法 `node thumb-key-map.cjs <目录> <hash…>`；**本轮 0/6 命中**，算法或路径口径待查。
- `.superpowers/sdd/thumb-accept.ps1`：真机验收探针（纯 ASCII）——杀进程、启动 release 产物、`EnumWindows` 取 class=`Tauri Window` 可见且面积最大者、`PrintWindow(hwnd, hdc, 2)` 截两帧、比对缩略图缓存目录新增条目数与尺寸。日志 `.superpowers/sdd/thumb-accept.log`，截图 `.superpowers/sdd/accept-1210/thumb.png` / `thumb2.png`。

#### 六、真机验收结果（`npm run tauri:build` 打包产物，2026-12-10 01:02–01:09）

**打包产物**：`release\local-builds\FluxFile_5.0.0_x64-setup.exe`（**47,513,216 B**，2026-12-10 01:02；日志 `reports/build-guarded.log`，Rust release `Finished in 5m 36s`）；静默安装 `/S` → **EXIT=0**，`D:\Program Files\FluxFile\fluxfile.exe`（**89,543,680 B**，01:01:44）。

**验收目录**：`C:\Users\Duanyi\fluxfile-acceptance\`（6 个文件：3 张真实 24.5 MP 手机照片副本 + `psd-fixture.psd` RawData 320×240 + `logo_ec_4ch_rle.psd` 真实 4 通道 RLE + `fluxfile_icon_5ch_rle.psd` 真实 5 通道 RLE 1536×1536）。

**探针与日志**：`.superpowers/sdd/thumb-accept.ps1`（纯 ASCII）→ 日志 `.superpowers/sdd/thumb-accept-run.log`（第 1 轮 01:04）与 `.superpowers/sdd/thumb-accept-run2.log`（第 2 轮 01:07，探针自身再写一份 `thumb-accept.log`）；截图 `.superpowers/sdd/accept-1210/thumb.png` / `thumb2.png`（**476,262 B**）。

**视觉证据（已人工查看截图）**：应用停在设置页时截图 260,997 B；切到文件浏览器后 476,262 B ⇒ 确已渲染验收目录。**画面里 6 个文件全部有缩略图**：3 张 JPG 显示彩色小图（24.5 MP 不再被 16 MP 上限拒掉）；`fluxfile_icon_5ch_rle.psd` 显示黑白「FF」图标；`logo_ec_4ch_rle.psd` 显示「EC」；`psd-fixture.psd` 显示彩色渐变方块 ⇒ **大像素 JPG 与 PSD 缩略图在真机上均已生效**。

**问题 3（网盘登录态刷新）验收**：用户于 **2026-12-10 12:31** 本人扫码后确认 —— **「已扫码，状态已刷新」**，状态卡从「会话已过期」正常翻成已登录 ⇒ 前端刷新缺口修复成立，**问题 3 验收通过**（阿里云盘后端此前已有 `login completed: credential stored`，前端这轮补的正是保存后与 `ready` 事件的回显刷新）。

**缓存增量（盘上回读）**：缓存目录是 `%APPDATA%\com.fluxfile.app\image-thumbnails`（**不在** `user-data\` 下）。本轮 12-10 新增 **6 个 PNG**（mtime 01:04:11 三个：3857 / 3342 / 1823 B；01:07:49–50 三个：3778 / 403 / 3884 B），文件头均为 `89 50 4e 47`。缓存总数 **2002 → 2003 → 2003** ⇒ 新增时按 LRU 顶掉了旧条目（缓存总数有上限），不是「只生成了 3 个」。

**未做（不影响上述结论）**：6 个新 PNG 的逐文件哈希归属**没反查成功** —— 用 `image_thumbnails.rs:172` 的 `thumbnail_cache_key()` 公式（`SHA256(path + 0x00 + u64le(modified_time) + u64le(size) + u32le(max_dimension))`）写脚本 `.superpowers/sdd/thumb-key-map.cjs` 暴力枚举路径分隔符 / 时间单位 / 量化尺寸，**0/6 命中**（应用实际传给后端的 path 字符串或归一化方式与磁盘绝对路径不一致）⇒ 归属结论以截图视觉证据 + 文件尺寸为准，别再当「已坐实」引用。

#### 七、本轮工具坑

① 本机 `cargo` **不在 PATH**，真身在 `C:\Users\Duanyi\.rustup\toolchains\1.90.0-x86_64-pc-windows-msvc\bin\cargo.exe`；`stable` 工具链标准库是残缺桩，构建必须走 `.superpowers/sdd/build-fb4.cmd`（锁 1.90 + `libcore-*.rlib < 20 MB ⇒ exit 3` 预检）。
② `cargo fetch` 会打印 `warning: failed to auto-clean cache data / file is not a database` —— 噪音，不影响成功（exit=0）。
③ **Rust 侧没有扩展名白名单会挡住 `.psd`**：`image_thumbnails.rs:548` 的 `is_browser_renderable_image_path()` 只在 `should_use_original_image_thumbnail()`（583 行）里用，作用是「原图直出」判定，不拦截 PSD；`#[tauri::command] generate_image_thumbnail`（1197 行）也不按扩展名过滤。前端 `use-image-thumbnails.ts` 的 `canGenerateImageThumbnail()`（94 行）只排除 `svg` ⇒ psd 能一路走到 PSD 解码通道。
④ **PSD 压缩方式不能用固定偏移 38 读**（见第四节末条）。
⑤ `bash` 工具里 `Set-Location` 之后再做写/删操作会被本地安全策略拦 ⇒ 写文件用 `write` 工具的绝对路径；跨目录复制用 `Copy-Item -LiteralPath` + 绝对目标路径且**不**先 `Set-Location`。
⑥ PowerShell 里 `$lines += $_` 累积数组会失效，改 `$lines = Get-Content -LiteralPath $f -Encoding utf8` 再按索引循环。
⑦ `image` crate 0.25 的 JPEG 编码器 API（供新单测参考）：`image::codecs::jpeg::JpegEncoder::new_with_quality(file, 70)` + `encoder.encode_image(&image)`（`encoder` 需 `mut`）。
⑧ `cargo test --lib` 在本项目可跑（1931 用例 / 16.85s）；AGENTS 里「测试二进制链 tauri 会崩」的坑只针对直接引用 `tauri::async_runtime` 的模块。
⑨ crates.io API 用 `web_fetch` 直取 JSON 可用（`https://crates.io/api/v1/crates/<name>`、`/crates?q=…&per_page=25`）；`raw.githubusercontent.com` 的 psd-tools `compression.py` 那次请求超时，别再试；`web_fetch` 读 docs.rs 的 `src/…/decoder.rs.html` 能拿到完整源码正文（`zune-psd` 的 ZIP 限制就是这么坐实的）。
⑩ `PrintWindow` 抓到的是整窗（含边框），本轮真机窗口 rect 起点 `(-12,-12)`（验收日志 `RECT=-12,-12 3864x2100`）⇒ 屏幕坐标 = PNG 坐标 − 12；`PrintWindow` 不渲染 hover/overlay 层。

#### 八、验收夹具污染了用户真实数据：本轮已回滚并校验（下一轮务必先读这一节）

**事故经过**：为把真机切到验收目录，本轮灌了 `%APPDATA%\com.fluxfile.app\user-data\` 的 `user-workspaces.json`（+`.userstate`）与 `user-settings.json`。**灌夹具的脚本 `seed-accept-ws.cjs` / `seed-accept-settings.cjs` 的 `seed` 每次都执行 `copyFileSync(p, p+suffix)`，所以第二轮灌夹具把 `.acc1210-backup` 覆盖成了「已灌夹具的版本」** ⇒ 原来的 `restore` 恢复回来的是夹具、不是原始数据。再叠加一条：应用退出时会把内存里的状态写回 `user-settings.json` ⇒ **恢复前必须先杀进程**（`Get-Process fluxfile` 为空），否则恢复完还会被写回一次。

**真实原值的来源（已坐实）**：`%APPDATA%\com.sigma-file-manager.app\user-data\`（legacy 目录，identifier 改名前的老家）。判据：legacy 的 `user-workspaces.json`（**2,315 B**，12-09 11:04）里的 7 个 tab id 与被夹具顶掉后残留在 live 文件里的 4 个 tab id **逐一对应**（`9e9acb76…` / `1eee3395…` / `238c17aa…` / `b0300648…`）⇒ legacy 那份就是灌夹具前的原值，不是另一份无关数据。另外 `src-tauri/src/app_dirs.rs` 走 Tauri 路径解析（`app_data_dir()`）⇒ **当前 identifier `com.fluxfile.app` 只读 `com.fluxfile.app` 目录**，legacy 目录本轮只被当作「原值来源」读取，未被写入。

**回滚动作**（脚本 `.superpowers/sdd/restore-userdata-1210.cjs`，顺序：杀进程 → 再恢复）：

- `user-workspaces.json` ← legacy 同名文件（字节级复制，**2,315 B**，sha `4C34DCAA0A45`）⇒ 7 个真实标签页：`sfm://locations` / `E:/办公文件/G1销售管理/00数据汇总分析` / `F:/soft/00selfmade` / `G:/study/蒋鹏11月份/第二天/第二天下午` / `F:/resourse_study/智篆` / `G:/study/老六线上课` / `F:/resourse_study/智篆/老六线上课`，`currentTabGroupIndex=3`。
- `user-workspaces.json.userstate` ← legacy 同名文件（**1,640 B**，sha `CEA7EDF0CCE8`）。
- `user-settings.json`：**只反向改动夹具写过的 4 个键**（schema v35 扁平点号键）：`navigator.layout.type` `"grid"` → `{"name":"list","title":"listLayout"}`；`navigator.thumbnailSize` `"medium"` → `"small"`；`navigator.showFolderTree` `false` → `true`；`settingsCurrentTab` `"remote"` → `"appearance"`。**保留** live 文件里 legacy 没有的真实新数据：`navigator.folderSettings` 比 legacy 多 2 条真实目录（`g:/study/蒋鹏11月份/第二天/第二天下午/照片`、`…/第二天上午/照片`）、`theme="afm-vivid-light"`、`navigator.listColumnWidths={name:440}`、`appUpdates.lastCheckTimestamp`。回滚后 **8,666 B**，sha `20B55E5D6831`。
- 应用自己写的滚动备份槽与本轮的 `.acc1210-backup` 槽也一并换回真值（否则夹具会留在 `.backup` 里被回滚）：`user-settings.json.backup` ← legacy 的 `.backup`（8,473 B / sha `A8E815DE0691`）、`user-workspaces.json.backup` ← legacy 的 `.backup`（3,224 B / sha `9A5B0B3C56D0`）、三个 `.acc1210-backup` ← 真值。

**回滚后校验（盘上回读，2026-12-10 01:14）**：8 个相关文件全部 `fixtureMarker=False`（既无 `fluxfile-acceptance`、也无 `"name": "accept"`），`RESULT CLEAN`，脚本退出码 0。**全程没有删除任何用户文件**；夹具原貌留证在仓库内 `.superpowers/sdd/fixture-userdata-1210/`（`user-workspaces.json` 1,443 B / `user-workspaces.json.userstate` 1,715 B / `user-settings.json` 8,618 B + `restore-report.txt`）。

**遗留物（可手动清理，未删）**：验收目录 `C:\Users\Duanyi\fluxfile-acceptance\`（6 个夹具文件）、`_acceptance/thumbcheck/`（3 个缩略图副本，3778 / 403 / 3884 B）；缩略图缓存里本轮生成的 6 个 PNG 留在 `%APPDATA%\com.fluxfile.app\image-thumbnails`（属正常缓存，不必清）。

#### 九、下一轮可以直接接手的四件事（第 1 项已由用户确认完成，其余三项未做、非阻塞）

1. ~~**用户扫码验证网盘登录态刷新**~~ —— **已于 2026-12-10 12:31 由用户本人扫码确认「状态已刷新」，本项完成**（详见第六节「问题 3 验收」段）。
2. **夸克登录窗「build 后 2 秒即消失」的关闭方仍未定位**：已排除自家 `close_login_window`（全仓 `grep '\.close()'` 只有 `aliyun_login.rs:781` / `baidu_login.rs:304` / `baidu_probe.rs:163,252` / `quark_login.rs:322`）与看门狗；本轮已让 poller 在窗口消失时补发 `closed` 终态（前端能收场），但「谁关的窗」仍是未坐实的外部行为（`%APPDATA%\com.fluxfile.app\quark-login.log` 里成功轮与失败轮并存）。
3. **PSD ZIP 压缩通道**（可选）：现状只覆盖 RLE + RawData，本机 12 个真实样本全部 comp=1；ZIP（方式 2/3）当前表现为「无缩略图」而不是崩溃。要补就自研基于**已在依赖树里的 `flate2 = "1.1"`**（`src-tauri/Cargo.toml:86`）的通道，不新增依赖。
4. **本轮改动尚未提交**：`git status --porcelain` 共 **34 项**（其中本轮触及 11 个路径：`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/src/lib.rs`、`src-tauri/src/psd_thumbnails.rs`（新增）、`src-tauri/src/image_thumbnails.rs`、`src-tauri/src/quark_login.rs`、`src/constants/index.ts`、`src/modules/navigator/utils/resolve-image-display-src.ts`、`src/modules/navigator/utils/__tests__/resolve-image-display-src.test.ts`、`src/modules/settings/ui/categories/remote/connection-form.vue`、`docs/handoff-2026-12-08-fluxfile-rebrand.md`；其余为上一会话遗留），HEAD 仍是 `b1067faa`；提交时标题必须英文（`npm run verify:commit-subject-language` 守着这条）。

---

### 11.20 本轮（2026-12-10 下午）：§11.19 九节推进 + 用户两个提问的结论

#### 一、两个提问的结论（先看这一节）

**提问 1：之前遇到过的 AFM 卸载失败，错误是否已经纠正？**

**答：代码层已经纠正，并且真机复验 PASS；但线上已发布的 5.0.0 安装包不含这个修复。**

- **三层根因**（§11.11 记录的真机闭环，本轮未改动）：
  1. NSIS 全局错误标志残留 —— 脚本里 `SetErrors` 之后没有复位，后续命令的 `if errorlevel 1` 读到的是**上一条**命令留下的标志；
  2. `_?=` 假设（用同一安装器卸载自己）—— 实测**排除**，不是真凶；
  3. **自家日志埋点 `FileOpen $0` 覆盖了 `ExecWait` 的退出码** —— 这才是真凶：判断「旧版有没有卸干净」的那一行，拿到的是日志文件自己的打开结果，不是卸载器的退出码。
- **修复**：卸载判定前后各一个 `ClearErrors`；所有 `Flux*` 自家函数改用专用 `Var Flux*`（18 个），不再碰 `$0-$9` / `$R0-$R9`；判据从「卸载器退出码」改成「**被卸载的那个主二进制 `$R8` 是否消失**」。
- **修复提交**：`98102281`（2026-12-09 13:29:14，`feat: support in-place upgrade from Alpha File Manager`），**已在 HEAD 祖先链上**（`git merge-base --is-ancestor 98102281 HEAD` → exit 0）。
- **真机复验 PASS**：脚本 `.superpowers/sdd/verify-upgrade-afm406.ps1`，日志 `.superpowers/sdd/verify-console-3.log`，stage6 `VERDICT=PASS`（AFM 4.0.6 → FluxFile 5.0.0；备份自证 `src_files=2311 dst_files=2311 status=complete`；profile 前后逐字相同；`setup-exitcode=0`）。
- **⚠️ 线上产物不含该修复**：对 `release/FluxFile_5.0.0_x64-setup.exe`（46,998,398 B，mtime 2026-12-09 11:00:15，早于修复提交 13:29）做 ASCII 全字节扫描，四个标记 `FluxFileLegacyBackup` / `Alpha File Manager` / `Unable to uninstall` / `fluxfile-upgrade.log` **全部 False** ⇒ 这个已经发出去的包里**没有**跨品牌升级链。

**提问 2：从旧版有卸载问题的 AFM 升级到 FF（FluxFile），是否能克服卸载问题？**

**答：能 —— 但必须用含修复的产物；线上已发布的 5.0.0 那个包不行。**

- 当前工作树里的升级链实际行为：**备份旧版用户数据 → 调旧版卸载器（带 `ClearErrors` + 专用变量 + 按主二进制消失判定） → 清理旧品牌注册表键 → 装入 `D:\Program Files\FluxFile`（D 盘不存在回落 C 盘） → 拒绝旧品牌安装目录**（`FluxRejectLegacyInstallDir` 在 Install 段写盘前拒绝 + PREINSTALL 钩子之后再拒一次；`RestorePreviousInstallLocation` 不再读旧品牌 MANU 键）。
- 用户可用的产物：`release/local-builds/FluxFile_5.0.0_x64-setup.exe`（47,513,216 B，2026-12-10 01:02:42，§11.19 真机验收产物，**含**跨品牌修复），或下一版正式包。
- **诚实边界**：线上 5.0.0（`release/FluxFile_5.0.0_x64-setup.exe`）**不含**修复 ⇒ 从 AFM 升级到**线上那个 5.0.0**，仍会遇到旧的卸载失败；要克服卸载问题，**必须装 `release/local-builds/` 里的那个包或后续版本**。

#### 二、升级后默认不显示升级说明（用户新增需求）

- **改默认值**：`src/stores/storage/user-settings.ts` 的 `changelog.showOnUpdate` `true` → `false`。
- **运行时兜底**：`src/modules/changelog/composables/use-changelog.ts` 的 `shouldAutoShow`：`?? true` → `?? false`（缺键时不再回落成「自动弹」）。
- **⚠️ 只改默认值对存量装机无效**（`showOnUpdate` 已经落盘成 `true`）⇒ 加了 **user-settings schema 35 → 36 迁移**（`src/stores/schemas/user-settings.ts`）：**值恰为旧默认 `true` 才改写成 `false`**；已经是 `false` 的保持；**缺键不动**（让新默认自己生效）。
  - 口径与前几轮同款：`scanDepth` 31→32、`startupPage` 34→35 都是「改默认值必须配迁移」。
- **单测 3 条**（`src/stores/schemas/__tests__/user-settings.test.ts`）：`true → false` / `false 保持 false` / `缺键不动`，并断言 `USER_SETTINGS_SCHEMA_VERSION` 升到 36。
- **不需要改 17 个语言包**：`changelog.showOnUpdate` 这个设置项的标签文案没变，只是默认值变了。

#### 三、夸克登录窗「build 后 2 秒即消失」：本轮补埋点（关闭方**仍未坐实**）

**旧日志读数**（`%APPDATA%\com.fluxfile.app\quark-login.log`，全文 69 行已逐行读过）：

- 失败轮形态：`login_start requested` → `login profile 清扫：删掉 1 个旧 session 目录` → `login profile: 本轮独立 cookie 罐 …session-<ms>` → `login window built` → `poller started (generation=N)` → `purge: jar 里没有 __pus 残留` → `poller exit: 登录窗已不在（2s）`。
- 成功轮在同一位置接的是 `login 尚未 Ready：__pus 还没出现在 cookie 罐里，继续等`（继续跑下去）。
- 失败轮共 5 次、成功轮共 4 次。
- **「2 秒」不是窗口死亡时刻**：`POLL = Duration::from_secs(2)`（`quark_login.rs` 常量段），`poll_loop` 是「先 `sleep(POLL)` 再查窗口还在不在」⇒ `poller exit` 只说明**第一次检查时窗口已经不在了**，2 秒只是轮询周期。
- **旧日志里没有任何「谁关的窗」的记录点**：窗口的 `on_window_event` 当时只处理 `WindowEvent::Destroyed`（而且 `Destroyed` 分支也不写日志）⇒ 关闭方在旧日志里**不可判定**。
- 自家关闭点只有 `close_login_window`（唯一 `.close()`），调用点三个：`remote_quark_login_cancel`（用户取消）、`give_up_unreadable`（读不到 cookie 放弃）、timeout 分支。`settle()` 只置 `SETTLED`，不关窗。

**本轮新增埋点**（`src-tauri/src/quark_login.rs`）：

- 新增 `CloseSource` 枚举：`Unknown` / `Success` / `UserCancel` / `Unreadable` / `Timeout` / `CloseRequested` / `Destroyed`，带 `code()` 与 `label()`。
- 新增静态量 `CLOSE_SOURCE: AtomicU32`（当前关闭来源）、`WINDOW_BUILT_AT_MS: AtomicU64`（窗口建成时刻）+ `now_ms()` + `close_source_label()`。
- `close_login_window(app, source)` 改为**带来源参数**：先写 `CLOSE_SOURCE` 再写日志 `close_login_window: source=<label>`，最后才 `.close()`（窗口已经不在时也记一条日志）。
- 三个既有调用点分别传来源；**登录成功的收窗路径**（`poll_loop` 里 `login state ready` 之后）传 `CloseSource::Success`。
- `on_window_event` 从「只认 Destroyed」改成 **match**：
  - `CloseRequested` —— 用 `compare_exchange` 保证「来源仍是 `Unknown` 时才记」，写日志 `window event: CloseRequested`（⇒ 区分「页面/用户请求关闭」与「窗口直接没了」）；
  - `Destroyed` —— 写日志 `window event: Destroyed（活了 {alive_ms}ms，close_source={label}）`，然后保留原有 `SETTLED.swap(true)` 互斥发 `closed` 终态的逻辑。
- `remote_quark_login_start` 开头把 `CLOSE_SOURCE` / `WINDOW_BUILT_AT_MS` 归零（避免上一轮的结论被误读成这一轮的）。
- `poll_loop` 的窗口消失分支日志改为 `poller exit: 登录窗已不在（{secs}s，close_source={label}）`。
- 依据：tauri-runtime 2.12 的 `WindowEvent` 变体是 `Resized / Moved / CloseRequested{signal_tx} / Destroyed / Focused / ScaleFactorChanged / DragDrop / ThemeChanged / Suspended / Resumed`（在 `tauri-runtime-2.12.0/src/window.rs`，**不是** `lib.rs`）。

**⚠️ 诚实边界**：本轮的埋点**还没有任何真机证据** —— 必须出包（`npm run tauri:build`）→ 真机点一次夸克登录 → 读新 `quark-login.log`，才能给出「是自家程序化收场 / 页面或用户请求关闭（CloseRequested）/ 无人关而直接 Destroyed」的结论。**在拿到新日志之前，任何关于关闭方的断言都是推断。**

#### 四、PSD ZIP 压缩通道：本轮自研落地（不新增任何依赖）

- **为什么不能用现成 crate**：`psd` 0.3.5 对 ZIP 压缩方式 2/3 是 `unimplemented!()` —— **panic 而不是 Err**（`sections/image_data_section.rs:202/206`），另外 `layer_and_mask_information_section/mod.rs:290` 还有一处图层级 ZIP 的 `unimplemented!()`；crates.io 上能解 ZIP 的 PSD crate 全部不理想（§11.19 第四节已调研，不必重复）。
- **做法**：完全绕开 `psd` crate 的 `from_bytes()` / `rgba()`，**自己解 ZIP 容器**。依赖只用**仓库里已经有的** `zip = "8.6"` 与 `flate2 = "1.1"`（`src-tauri/Cargo.toml` 已有），**Cargo.toml / Cargo.lock 无新增依赖**。
- **PSD 的 ZIP 图像数据格式**（本轮实装）：
  - 图像数据段 = 2 字节压缩方式（2 = ZIP 无预测，3 = ZIP 带预测）+ 一整个 ZIP 容器；
  - 容器里**每个通道一个条目**，条目名是通道号的十进制 ASCII（`"0"`、`"1"`、`"2"`…）；
  - 通道数据**平面**存放：通道 0 的全部像素，然后通道 1，依此类推；
  - 压缩方式 3 对**每一行**做水平差分（8 位逐字节累加、16 位按样本累加），必须逐行还原；
  - 通道顺序：RGB 模式 0/1/2 = R/G/B、3 = 透明度；灰度模式 0 = 灰度、1 = 透明度。
- **代码**：
  - 新增 `src-tauri/src/psd_zip.rs`（`mod psd_zip;` 挂到 `src-tauri/src/lib.rs`）：`decode_psd_zip_bytes()`（出缩略图）、`decode_psd_zip_rgba()`（出 RGBA8）、`read_zip_channels()`（按条目名映射通道号 + 逐通道限量解压，ZIP 炸弹兜底 256 MB）、`undo_prediction()`（预测还原）、`sample_u8()`（16 位取高字节）。
  - `src-tauri/src/psd_thumbnails.rs`：新增 `psd_image_data_offset()`（按段序定位图像数据段），`read_psd_compression()` 改为复用它；`decode_psd_thumbnail_bytes()` 在**进 `psd` crate 之前**分流 —— 方式 2/3 直接走自研 ZIP 通道，方式 0/1 仍走 `psd` crate。
  - 明确拒绝并报错（不静默失败、不 panic）：CMYK / Lab 等色彩模式、1 位与 32 位位深、缺通道、条目与通道数对不上、坏 ZIP 容器。
- **夹具**（真实文件，供真机验收）：新增 `.superpowers/sdd/make-psd-zip-fixture.cjs`（手写 ZIP 容器 + `zlib.deflateRawSync` + 自算 CRC32），用法 `node make-psd-zip-fixture.cjs <out.psd> [zip|zip-predicted] [w] [h]`；已生成
  - `C:\Users\Duanyi\fluxfile-acceptance\psd-fixture-zip.psd`（**2,165 B**，comp=2，320×240 RGB/8bit）
  - `C:\Users\Duanyi\fluxfile-acceptance\psd-fixture-zip-predicted.psd`（**2,014 B**，comp=3，320×240 RGB/8bit）
  - 两个文件的压缩方式已用「按段序跳过三段再读 2 字节」的方式**盘上回读确认**（comp=2 / comp=3，压缩方式落在 offset=38）。

#### 五、§11.19 的 34 项工作树改动 → 分组英文提交（标题禁 CJK）

| # | 提交标题 | 主要路径 |
| --- | --- | --- |
| 1 | `feat: add PSD thumbnail decoding with ZIP compression support` | `src-tauri/src/psd_thumbnails.rs`、`src-tauri/src/psd_zip.rs`（新增）、`src-tauri/src/lib.rs`、`src-tauri/src/image_thumbnails.rs`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src/constants/index.ts`、`src/modules/navigator/utils/resolve-image-display-src.ts`（+ 单测） |
| 2 | `feat: keep the changelog dialog closed after updates by default` | `src/stores/storage/user-settings.ts`、`src/stores/schemas/user-settings.ts`（+ 单测）、`src/modules/changelog/composables/use-changelog.ts` |
| 3 | `feat: record which actor closes the quark login window` | `src-tauri/src/quark_login.rs` |
| 4 | `feat: close a tab directory when the tab is double-clicked` | `src/modules/tab-bar/**`、`src/stores/storage/workspaces.ts`（+ 单测）、`e2e-webdriver/test/specs/navigator-tab-double-click.e2e.js`（新增）、`e2e-webdriver/wdio.conf.js` |
| 5 | `feat: harden the cross-brand upgrade installer paths` | `src-tauri/installer/installer.nsi`、`src-tauri/installer/hooks.nsh`（+ 两个 installer 单测） |
| 6 | `feat: refresh netdisk auth status after saving a connection` | `src/modules/settings/ui/categories/remote/connection-form.vue` |
| 7 | `chore: finish the FluxFile rebrand` | `.github/media/fluxfile-logo.png`（新增，删旧 logo）、`.github/workflows/release.yml`、`NOTICE.md`、`README.md`、`README.zh-CN.md`、`scripts/release-publish.mjs`、`docs/RELAY-ADAPTATION.md`、`docs/relay.json`、`docs/relay/host-project.txt`、`docs/relay/patch-dryrun-probe-20261209.json`（新增） |
| 8 | `docs: record the FluxFile rebrand handoff and project rules` | `docs/handoff-2026-12-08-fluxfile-rebrand.md`、`AGENTS.md` |

**发布口径**：本轮用户只点名「英文提交」⇒ **只 commit**；`git tag` / GitHub Release / 站点发布**未授权**，没有做。

#### 六、验证装置与本轮数字（全部盘上回读）

| 装置 | 结果 | 数字 |
| --- | --- | --- |
| `npm run check`（ts + eslint + stylelint + vitest + changelog/readme/提交标题/sandbox/tokens/icons/sliders 校验） | **PASS**（exit 0） | vitest **386 文件 / 4150 用例全过**，Duration **316.68s**（上一轮是 4147 ⇒ **+3 条 = 本轮新增的 35→36 迁移单测**）；`TOKENS_VERIFY_OK root=81 dark=54`；`ICON_AUDIT total=134 named=113 unnamed=21 new=0`；`SLIDER_NAMES_OK sliders=10` |
| `cargo test --lib`（受保护脚本 `build-fb4.cmd cargo-test`） | **本轮新增用例全过；3 个既有网络用例失败（环境性，非本轮回归）** | 1947 用例 = **1938 passed / 3 failed / 6 ignored**（上一轮 1931 passed / 0 failed ⇒ **+10 条 = 本轮新增的 PSD ZIP 用例（psd_zip 9 条 + psd_thumbnails 1 条），全部通过**） |
| `npm run verify:commit-subject-language`（提交后复跑） | **PASS**（exit 0） | `OK    HEAD 全历史 + 待提交标题都没有中文。` |
| `npm run tauri:build`（受保护脚本 `build-fb4.cmd`） | 见 §八 | 本轮已启动，产物落 `release/` |

**3 个失败用例的归因（重要，别误判成回归）**：

- 失败项：`extensions::http::remote_client_tests::remote_client_blocks_redirect_to_ip_literal`、`…_to_ipv6_literal`、`…_follows_redirect_between_public_hosts`。
- 失败原因：这些用例会起一个本地 HTTP 服务，客户端把 `public.test` 解析到 `127.0.0.1` 后连过去，拿到 **`ConnectionRefused`（错误号 10061，目标计算机积极拒绝）** ⇒ 连测试自己的服务都没连上。
- **判别依据**：① 用 `build-fb4.cmd cargo-test <log> extensions::http::remote_client_tests` **单独复跑，3 条同样失败**（不是并发负载抖动）；② `git diff HEAD --stat -- src-tauri/src/extensions/http.rs` **输出为空** ⇒ 本轮**没有碰过**这个文件；③ 同批的 PSD / 夸克 / 安装器 / 标签页用例全绿。⇒ **环境性问题**（本机的 `public.test` 解析 / 本地监听环境），不是本轮代码回归。
- 上一会话记录的「1931 passed / 0 failed」说明**当时环境允许**；引用旧数字时要说清这一点。

#### 七、本轮工具坑（新增）

① **`zip` crate 8.6 的 API 与 2.x 不同**：`ZipArchive::by_index()` 在 8.x 返回 `ZipResult<ZipFile>`（不是直接给 `ZipFile`）；写入选项是 `zip::write::SimpleFileOptions`（= `FileOptions<'static, ()>`）的 `.compression_method(...)` 链式 builder（`const fn`，在 `src/write.rs:523`）。默认特性已含 `deflate`，读 deflate 条目不用额外开 feature。
② **PSD 的水平差分编码器必须拿「原始」上一字节去减**（本轮踩到并修掉）：差分是「当前字节 − **同一行的前一个原始字节**」；如果拿**已经改写过的**字节去减，编出来的不是解码器累加的逆运算 ⇒ 解出来整片错（实测绿通道第 2 像素解出 16、应为 9）。写编码器时保留一份只读的原始数组。
③ **`git add -- 'a','b'` 在 PowerShell 里会被当成**一个** pathspec**（逗号串成了一整个字符串）⇒ 报 `did not match any files`。要么用函数参数 `@($paths)` 展开，要么逐个路径传。
④ `cargo test --lib` 的失败清单里，**既有网络用例失败要与本轮改动分开归因**：先单独复跑（`build-fb4.cmd cargo-test <log> <filter>`），再 `git diff HEAD --stat -- <file>` 看碰没碰过。
⑤ 受保护脚本 `build-fb4.cmd` 有 `cargo-test` 模式：`build-fb4.cmd cargo-test <logfile> [filter]` —— 复用同一套工具链契约（MSVC + 1.90 + 标准库残缺预检 + 日志重定向），不用自己拼 `cargo` 全路径。

#### 八、真机验收（夸克关闭方）：打包产物 + 人工一步

- 本轮已用 `build-fb4.cmd` 启动 `npm run tauri:build`（日志 `reports/build-guarded.log`），产物落在 `release/`。
- **验收步骤（需要人点一下，扫码那一步本来就必须人来）**：
  1. 安装新包（静默 `/S` 或双击）并启动；
  2. 设置 → 网盘 → 添加 → **夸克网盘** → 触发登录窗（会弹出夸克扫码页）；
  3. 观察登录窗是「自己没了」还是「扫完码才收」；
  4. 关掉应用后读 `%APPDATA%\com.fluxfile.app\quark-login.log`。
- **本轮新增的日志长什么样**：
  - `close_login_window: source=<user-cancel|cookies-unreadable|timeout|success>` —— 自家主动关；
  - `window event: CloseRequested` —— 页面或用户请求关闭；
  - `window event: Destroyed（活了 {alive_ms}ms，close_source={label}）` —— 窗口直接没了，`alive_ms` 就是它到底活了多久；
  - `poller exit: 登录窗已不在（{secs}s，close_source={label}）` —— 轮询发现窗口已不存在，并带上关闭来源。
- **判定表**：`close_source=success` ⇒ 登录成功后自己收的（正常）；`close_source=unknown` + 有 `CloseRequested` ⇒ 页面/用户请求关的；`close_source=unknown` + 直接 `Destroyed` 且 `alive_ms` 很小 ⇒ **有人/有代码在我们不知道的地方关了它**（这才是要追的「2 秒消失」）。
- **⚠️ 本轮还没拿到这条日志** ⇒ 关闭方**仍未坐实**，不要在结论里写死。

#### 九、下一轮待办

1. **夸克关闭方真机取证**：按 §八 走一遍，把新 `quark-login.log` 贴进本节（带时间戳），然后给结论。
2. **PSD ZIP 通道的真机验收**：把 `C:\Users\Duanyi\fluxfile-acceptance\psd-fixture-zip.psd` 与 `…-zip-predicted.psd` 拷进验收目录，在文件浏览器里确认这两张**有缩略图**（此前 ZIP 压缩的 PSD 是「无缩略图」）。
3. **3 个 http 网络用例的环境问题**：查清 `public.test` 在本机解析到 127.0.0.1 但连接被拒的原因（本地监听 / DNS / 代理），或给这 3 条加环境跳过标记，避免每次 `cargo test --lib` 都挂 3 条。
4. **发布**：本轮只 commit，**未 tag、未发 Release、未推站点**；要发 5.0.1 时记得 `scripts/verify-changelog.mjs` 要求根 `CHANGELOG.md` 与 `public/changelog/<locale>/changelog.md` 同步，且两个文件都禁 CJK。

### §11.21 打包落地 + 判据纠正（2026-12-10 收口）

#### 一、本轮打包结果

- 打包命令：`.\.superpowers\sdd\build-fb4.cmd`（受保护脚本，注入 MSVC + 锁 1.90 工具链 + 标准库残缺预检 + 日志重定向）。
- 日志：`F:\soft\00selfmade\FluxFile\reports\build-guarded.log`（Rust release 编译 7m14s，`Finished 1 bundle`）。
- 产物：`release\local-builds\FluxFile_5.0.0_x64-setup.exe`，**47,525,059 B**，时间戳 **2026-12-10 14:42:58**。
  `release\FluxFile_5.0.0_x64-setup.exe`（46,998,398 B，2026-12-09 11:00:15）**是已发布资产，未被覆盖**（`publish-bundle-to-release.mjs` 检测到内容不同 ⇒ 改写入 `local-builds\`）。
- 包内 `fluxfile.exe`：**89,779,712 B**，mtime **2026-12-10 14:42:06**，二进制内明文命中 `close_source` / `poller exit` / `close_login_window` / `cookies-unreadable` ⇒ **夸克埋点确实编进了本轮产物**。

#### 二、判据纠正（重要坑位，上一轮结论的依据是无效的）

⚠️ **上一轮「线上 5.0.0 安装包不含跨品牌修复」当时用的 ASCII 全字节扫描判据是无效的**，本轮已换判据重判，结论虽不变但依据换了：

- NSIS-3 Unicode 安装包内部是 **LZMA:23 + Solid**（`7z l` 实测：`Method = LZMA:23, Solid = +`），脚本与字符串表在压缩块内 ⇒ **直接对 `.exe` 扫 ASCII 标记必然全 False**，扫不出 ≠ 不含。
- NSIS-3 Unicode 的字符串表是 **UTF-16LE**，ASCII 编码搜索同样无效；即便改成 UTF-16 扫，解出来的 `uninstall.exe`（新旧两版都是）仍全 False ⇒ **对编译后的安装包做内容级标记扫描这条路整体不可用**，不要再试。
- `7z x` 能完整解出 setup.exe 里的**文件数据流**（`fluxfile.exe` / `uninstall.exe` / `$PLUGINSDIR\*` / `extensions\*` / `tools\*`），但**不导出编译后的 `.nsi` 脚本**（完整列表里没有该条目）。

#### 三、线上包 vs 本轮包：正反对照（结论坐实）

| 样本 | 包内 `fluxfile.exe` mtime | `close_source` 命中 | 判定 |
| --- | --- | --- | --- |
| 线上 `release\FluxFile_5.0.0_x64-setup.exe` | 2026-12-09 **10:59:38** | False | **不含**跨品牌升级修复 |
| 本轮 `release\local-builds\FluxFile_5.0.0_x64-setup.exe` | 2026-12-10 14:42:06 | True | 含埋点、含全部 8 组提交 |

- 修复提交 `98102281472327db1407422c7e95285408e8ad10`（`feat: support in-place upgrade from Alpha File Manager`）时间 **2026-12-09 13:29:14 +0800**。
- 线上包内二进制时间 **10:59:38**，**早于修复提交 2.5 小时** ⇒ 打包产物不可能包含提交后才写入的代码 ⇒ **线上包确定不含跨品牌卸载修复**（时间线是硬证据，不依赖任何字符串扫描）。
- 旁证：新旧包 `uninstall.exe` 体积 **101,634 B → 121,084 B（+19,450 B）**，与新增的跨品牌备份/清理/日志逻辑规模相符。
- 打包时 HEAD = `e90100b711e8589ff489c1cfadd91d3428dfea72`（`docs: record the FluxFile rebrand handoff and project rules`）。

#### 四、本轮最终提交清单（8 组，全部英文标题，HEAD = e90100b7）

| # | 提交 | 内容 |
| --- | --- | --- |
| 1 | `7be09e0c` | `feat: keep the changelog dialog closed after updates by default` |
| 2 | `300552e1` | `feat: record which actor closes the quark login window` |
| 3 | `5faaa0a3` | `feat: close a tab directory when the tab is double-clicked` |
| 4 | `ba44e7b7` | `feat: harden the cross-brand upgrade installer paths` |
| 5 | `998c3063` | `feat: refresh netdisk auth status after saving a connection` |
| 6 | `d214d98c` | `chore: finish the FluxFile rebrand` |
| 7 | `aef320fa` | `feat: add PSD thumbnail decoding with ZIP compression support` |
| 8 | `e90100b7` | `docs: record the FluxFile rebrand handoff and project rules` |

工作树在 `e90100b7` 之后**干净**。本轮**未 push、未 tag、未发 Release、未发站点**（用户只点名「英文提交」）。

#### 五、下一轮待办（继承 §11.20 第九节）

1. **夸克关闭方真机取证**（未坐实）：装 `release\local-builds\FluxFile_5.0.0_x64-setup.exe` → 设置 → 网盘 → 添加 → 夸克网盘 → 触发登录窗 → 扫码 → 关应用 → 读 `%APPDATA%\com.fluxfile.app\quark-login.log`，判定表见 §11.20 第八节。
2. **PSD ZIP 通道真机验收**（未做）：两张夹具 `C:\Users\Duanyi\fluxfile-acceptance\psd-fixture-zip.psd`（2,165 B，comp=2）与 `psd-fixture-zip-predicted.psd`（2,014 B，comp=3）已在验收目录；装包后在文件浏览器里确认这两张**有缩略图**（此前 ZIP 压缩的 PSD 是「无缩略图」）。
3. **3 个 http 网络用例的环境问题**：`extensions::http::remote_client_tests` 里 3 条因 `public.test` 解析到 127.0.0.1 且 `ConnectionRefused (10061)` 失败，单独复跑同样失败、`git diff HEAD --stat -- src-tauri/src/extensions/http.rs` 为空 ⇒ 环境性问题；需查清或加环境跳过标记。
4. **发布**：要发 5.0.1 时按上面的 CHANGELOG 双文件同步要求处理。
