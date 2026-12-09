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