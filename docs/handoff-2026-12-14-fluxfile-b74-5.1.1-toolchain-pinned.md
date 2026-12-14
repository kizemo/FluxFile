# 批次 74 handoff —— 5.1.1 小版本收口（工具链固化 + README 细节修订）

> 生成时间：2026-12-14
> 仓库：`F:\soft\00selfmade\FluxFile`（FluxFile，origin `https://github.com/kizemo/FluxFile.git`，upstream `sigma-file-manager`）
> 上一棒：批次 73（`docs/handoff-2026-12-14-fluxfile-b73-four-decisions-closed.md`）
> 台账：`docs/open-items-2026-11-24.md`

## 一、本轮目标与边界

用户指令原文：

> 请先读 F:/soft/00selfmade/FluxFile/AGENTS.md（重点 §0、§2、§A9）、F:/soft/00selfmade/FluxFile/docs/handoff-2026-12-14-fluxfile-b73-four-decisions-closed.md 与 F:/soft/00selfmade/FluxFile/docs/open-items-2026-11-24.md 首行，自行掌握背景、目标、进度与下一阶段计划后再动手；禁止用 tauri dev 做界面验收，release 验收必须备份、灌夹具、先杀进程再 restore。
> 做一次小版本收口（含工具链固化 + README 细节修订）。commit push，提交到 Github 和 aiec

**边界（刻意不做）**：零产品代码改动 —— 不碰 `src/`、`src-tauri/src/`；不动受保护常量（mDNS 服务名、legacy 数据目录名、identifier `com.fluxfile.app`）；不改品牌名（FluxFile 已锁定）。因此**本轮没有界面可验收 ⇒ 未做真机界面验收**（详见 §五 诚实边界）。

## 二、本轮做了什么

### 2.1 定版：5.1.0 → 5.1.1（patch）

- `package.json` 5.1.0 → **5.1.1**；`node scripts/sync-version.js` 同步 3 个 `Cargo.toml`（`src-tauri/`、`default-file-manager-common/`、`default-file-manager-launcher/`），`src-tauri/Cargo.lock` 随之更新。
- 版本取 patch 的理由：本轮内容是**工程/文档层收口**，零产品代码改动，与 5.0.1 / 5.0.2 的维护版定位一致。

### 2.2 工具链固化（三处同源）

| 位置 | 落地内容 |
|---|---|
| 仓库根 `rust-toolchain.toml`（**新增**） | `channel = "1.90.0"`、`profile = "minimal"`、`components = ["rustfmt", "clippy"]`，注释写明「三处同源」 |
| CI（`ci.yml` 3 处 / `msix.yml` 1 处 / `release.yml` 2 处 / `sign-windows.yml` 1 处，共 **7 处**） | `dtolnay/rust-toolchain@stable` → `dtolnay/rust-toolchain@1.90.0` |
| `scripts/build-release.cmd`（**新增，已入库**） | 受控构建脚本：MSVC 多路径探测 → `RUSTUP_TOOLCHAIN=1.90.0` + PATH 前置 → `libcore-*.rlib < 20 MB` 预检（不达标退出码 3）→ 日志 `> log 2>&1` 重定向到文件（不挂 stdout 管道）；模式：`preflight` / `cargo-test` / `cargo-build` / `cargo-build-prod` / `cargo-build-release` / `e2e-debug` / 默认打包 |
| `src-tauri/Cargo.toml` | 早已有 `rust-version = "1.90.0"` ⇒ **无需再加**，与上面两处同源 |

`scripts/build-release.cmd` 是原先只存在于本机、且被 gitignore 的 `.superpowers/sdd/build-fb4.cmd` 的**入库版本**（路径相对仓库、MSVC 多路径探测）；`.superpowers/sdd/build-fb4.cmd` 仍作为本机工作副本存在。`AGENTS.md` §0.2 铁律、§0.3 验证装置表、§2.17 与 §197 行已同步指向新脚本。

### 2.3 README 细节修订（中英各 5 处，顺序铁律未破）

| 位置 | 修订 |
|---|---|
| `README.md:472` / `README.zh-CN.md:440` | 「当前版本 **3.24.1**」→ **5.1.1**（下载段落后半句 `3.24.1 is there as well.` → `5.1.1 is there as well.`） |
| `README.md` 4.0.6 条 / `README.zh-CN.md` 同条 | winget 行改为**过去时**（`at the time` / `was not available yet`），事实不被改写；当前状态写进 5.1.1 段落 |
| 两份 README「Build from source / 从源码构建」 | 补一句 `rust-toolchain.toml` 说明（构建落在同一编译器） |
| 两份 README | 新增 `### What changed in 5.1.1` / `### 5.1.1 改了什么`，**插在 5.1.0 之前** |

**顺序铁律复核**：「AFM vs SFM vs Windows 资源管理器」对比章节仍在「版本升级说明（`What changed in x.y.z` / `x.y.z 改了什么`）」**之前** —— 中英文两份一起改，`npm run verify:readme` EXIT=0。

### 2.4 CHANGELOG（中英各一段）

- 根 `CHANGELOG.md` 新增 `## [5.1.1] - December 2026`（Summary + What changed 三条：工具链固定 / README 当前版本错 / winget PR 说明过时），**全英文无 CJK**（`npm run verify:changelog-language` EXIT=0）。
- `public/changelog/ch/changelog.md` 新增中文 `## [5.1.1] - 2026 年 12 月` 段（摘要 + 三条「变更/修复」）。

### 2.5 winget 清单（5.1.1）

`docs/winget/manifests/k/kizemo/FluxFile/5.1.1/` 四份清单（`kizemo.FluxFile.yaml` / `.installer.yaml` / `.locale.en-US.yaml` / `.locale.zh-CN.yaml`）由 5.1.0 派生：`PackageVersion` / tag / 安装包文件名 / `ReleaseDate` / `InstallerSha256` / 描述段落。生成脚本 `.superpowers/sdd/b74-winget.mjs`（一次性，不入库）。

`npm run check:winget` → **EXIT=0**（9 项全绿，含 `InstallerSha256` 与 `release\FluxFile_5.1.1_x64-setup.exe` 的逐字比对）。

### 2.6 提交 / 推送 / tag

- 提交 **`3862559b`**（21 files / +368 / −24），标题 `release: 5.1.1 - pinned Rust toolchain and refreshed release notes`（英文，`npm run verify:commit-subject-language` EXIT=0）。
- 已推送 `main`：`378f6b8a..3862559b`；远端 `refs/heads/main` 回读 = `3862559b0fbd30f7306ae5678c00f455e6263087`。
- tag **`v5.1.1`**（annotated，对象 `5f81bda3eb2dc1592d91f3cdfe8d0b314efcdc2e` → `3862559b`）已推远端。

### 2.7 站点双通道发布（aiec.fun）

顺序严格按铁律：**安装包 → 页面文件 → version.json**（新旧两路都写）。

- 源站直连回读：`/fluxfile/version.json` = **5.1.1**、pub_date `2026-12-14T10:19:53Z`、sha256 `188549b3f6caad97c0aeada661445c3eb669e0d7616ef2b7da60942724e94e10`。
- 边缘包大小 **47,519,745 B**（`CF-Cache-Status=MISS`），与源站一致 ⇒ 版本号 / 大小 / sha256 **三项一致**。
- 旧路径 `/alpha-file-manager/version.json` 同步 5.1.1（安装包地址仍指向新路径）。
- 说明文件 `E:\办公文件\L1网站\fluxfile\_release-notes-v5.1.1.md` = 英文正文 + 中文「构建信息」块（与 5.1.0 同款惯例）。

### 2.8 GitHub Release 兜底通道

`node scripts/release-publish.mjs github` → `https://github.com/kizemo/FluxFile/releases/tag/v5.1.1`

- id `RE_kwDOUpjqr84cslsK`、name `FluxFile v5.1.1`、`isDraft=false`、`isPrerelease=false`、`publishedAt=2026-12-14T10:22:00Z`、body 2129 chars。
- 资产 `FluxFile_5.1.1_x64-setup.exe`，size **47,519,745**、state `uploaded`、**digest `sha256:188549b3f6caad97c0aeada661445c3eb669e0d7616ef2b7da60942724e94e10`**（与本地产物逐字一致）。

## 三、关键数字（盘上回读）

| 项 | 值 |
|---|---|
| 版本 | 5.1.1（`package.json` + 3 个 `Cargo.toml` + `Cargo.lock`） |
| Rust 工具链 | 1.90.0（`rust-toolchain.toml` / CI 7 处 / `rust-version` 三处同源） |
| 门禁 | `npm run check` → **CHECK_EXIT=0**；vitest **386 文件 / 4175 用例**（主跑）+ **3 文件 / 32 用例**（PS 重批次串行复跑）；ts / eslint / stylelint / changelog / readme / changelog-language / commit-subject-language / sandbox / tokens / icons / sliders 全绿 |
| 打包 | `scripts\build-release.cmd` → **BUILD_EXIT=0**（预检 ok：cargo 1.90.0 / rustc 1.90.0） |
| 安装包 | `release\FluxFile_5.1.1_x64-setup.exe` **47,519,745 B**，sha256 `188549B3F6CAAD97C0AEADA661445C3EB669E0D7616EF2B7DA60942724E94E10` |
| 提交 | `3862559b`（21 files / +368 / −24） |
| tag | `v5.1.1`（annotated `5f81bda3` → `3862559b`） |
| 站点 | 线上 5.1.1、pub_date `2026-12-14T10:19:53Z`、history 20 条 |
| GitHub Release | id `RE_kwDOUpjqr84cslsK`、publishedAt `2026-12-14T10:22:00Z`、body 2129 chars |

## 四、证据路径

- `reports/b74-check.log` —— 门禁全量日志（`CHECK_EXIT=0`）。
- `reports/build-guarded.log` —— 受控打包日志（`BUILD_EXIT=0`）。
- `reports/b74-notes-5.1.1.md` —— 对外发布说明源文（英文）。
- `reports/b74-read.txt` —— 本轮只读取证摘录（README 版本错位、CI toolchain 分布、Cargo rust-version 等）。
- `.superpowers/sdd/b74-docs.mjs` —— 本轮文档改动脚本（每处断言锚点命中数 = 1）。
- `.superpowers/sdd/b74-winget.mjs` / `b74-winget-check.mjs` —— winget 清单生成与「替换正则预检」脚本。
- `.superpowers/sdd/b74-ledger.mjs` —— 台账更新脚本。
- `docs/winget/manifests/k/kizemo/FluxFile/5.1.1/` —— 四份 5.1.1 清单。
- `E:\办公文件\L1网站\fluxfile\version.json` + `_release-notes-v5.1.1.md` —— 站点源（外层目录既有发版通道，非本仓文件）。

## 五、已验证 / 推断 / 未验证

### 已验证（盘上或线上回读）

1. 门禁 `npm run check` **CHECK_EXIT=0**（日志 `reports\b74-check.log`，逐项脚本头齐全）。
2. 打包 **BUILD_EXIT=0**，安装包大小与 sha256 已回读。
3. winget 自检 **EXIT=0**；生成集里 `5.1.0` 残留计数 = 0（4 份文件逐份查）。
4. 提交标题语言校验 EXIT=0；提交 / 推送 / tag 的远端回读逐字一致。
5. 站点：线上版本 5.1.1、sha256 与安装包一致、源站与边缘包大小一致（`CF-Cache-Status=MISS`）；旧路径同步。
6. GitHub Release：非草稿、非预发布、有 `publishedAt`、标题正确、资产 digest 与本地产物一致。

### 推断（未单独取证）

1. `gh release view v5.1.1` 在 `github` 子命令执行时**已存在** ⇒ 走的是「替换资产 + 改标题/说明」分支；最可能是**推 tag 触发了 `release.yml`（CI）先建好了 release**。最终状态已独立回读确认正确，但「到底谁先创建的」未取证。
2. `rust-toolchain.toml` 对**构建机**的强制力：本地 `rustup` 已用目录 override 锁 1.90.0，效果一致；CI 侧靠 `dtolnay/rust-toolchain@1.90.0` 显式安装。两条路径都验证过版本号，但「在无 override 的干净机上是否被 `rust-toolchain.toml` 自动接管」本轮**未实测**。

### 未验证 / 刻意不做

1. **未做真机界面验收** —— 本轮零产品代码改动，没有新增界面可验；也没有触发 release 夹具灌入 / 真实数据备份恢复流程（无需要）。
2. **未新开第二个 winget 上游 PR** —— 上游 PR **#506020**（描述 5.1.0）仍 **open** 等版主审核；5.1.1 清单只在仓库内维护，等 5.1.0 PR 落地或被取代后再决定是否补 PR（避免重复 / 冲突）。
3. **未修历史隐患** —— `.github/workflows/sign-windows.yml:71` 仍写旧品牌文件名 `Sigma-File-Manager-${version}-windows-setup.exe`（与本轮无关，留待下一批）。
4. **CI 历史仍全 failed** —— 与本轮无关；本次发布不依赖 CI（走站点 SFTP + `gh` 双通道）。

## 六、本轮踩到的坑（照抄可用）

1. **`git push` 撞 `schannel: failed to receive handshake`** —— 本机 git 配了本地代理 `http://127.0.0.1:7897`。诊断顺序：`Test-NetConnection 127.0.0.1 -Port 7897`（代理活着）+ `curl.exe` 直连 / 走代理各打一次 `https://api.github.com/`（两条都 200）+ `gh api rate_limit`（可用）⇒ 说明网络通、只是 git 自己的 TLS 握手被掐。**换 `http.sslBackend=openssl` 与直连都失败，原样重试一次即成功**（`378f6b8a..3862559b`）。⇒ 结论：git 推送握手失败**先重试一次**，不要立刻改配置。
2. **`release-publish.mjs prepare --write-notes <路径>` 的参数是「源说明文件」，不是输出路径** —— 输出路径恒为 `SITE_DIR/_release-notes-v<version>.md`；传绝对路径会被 `path.resolve(repoRoot, …)` 解析成仓库下的假路径 ⇒ 报「未能生成 release 说明」。正确用法：`prepare --write-notes reports/b74-notes-5.1.1.md`（**仓库相对路径**）。
3. **`prepare --write-notes` 与 `prepare --bump none` 是互斥的两条分支** —— 带 `--write-notes` 时**只**生成说明文件，不升版本、不写 version.json；写站点清单必须另跑 `prepare --bump none --skip-build --notes-file <源说明>`。
4. **`npm run check` 的 run-s 首行会回显整条命令行**（含 `verify:sliders`）⇒ 用「日志里出现 `verify:sliders`」判门禁结束会**假阳性**；正确判据是「出现以 `> fluxfile@5.1.1 verify:sliders` **开头**的行」且日志停增。
5. **winget 清单的 `InstallerSha256` 行有两个空格缩进** —— 正则 `^InstallerSha256:`（行首）**匹配不到**；要写 `^(\s*)InstallerSha256:`。本轮若不复核替换正则，生成的清单会**静默保留 5.1.0 的旧哈希**（`check:winget` 只比对清单内部一致性，不比对来源哈希）。
6. **`docs/open-items-2026-11-24.md` 的行长极长**（单行数千字符）—— 不要用 PowerShell `Get-Content -Raw` / `Set-Content` 处理，用 node 脚本按行定位替换（`write`/`edit` 工具读全文会爆上下文）。

## 七、下一阶段建议（按可执行性排序）

1. **上游 winget PR #506020 的落定**：等版主审核；若被取代，则用仓库里已就绪的 `docs/winget/manifests/k/kizemo/FluxFile/5.1.1/` 直接开 5.1.1 的 PR（清单已过 `check:winget`）。
2. **修 `sign-windows.yml:71` 的旧品牌文件名**（顺手可修，风险低）。
3. **看门狗 `browser_alive` 通道**（台账 §2 长期挂项）：下一棒若再出现 `browser_alive=false`，直接照日志里的 pid / ppid 定性。
4. **CI 的 `WINGET_TOKEN` secret**（台账 §2 长期挂项）：需要用户在 GitHub 网页建仓库 secret，一次操作。
5. **CI 全 failed 的历史性原因**（失败在 workflow 级别、早于 job 创建）：如要修，需单独立项。

## 八、本轮没有留下的后台任务

打包、门禁、等待器三个后台任务均已到终态并被回收（`bg_927cd196` 成功 / `bg_31b0f294` 成功 / `bg_0908fc2e`、`bg_e6132ba2` 主动取消）。
