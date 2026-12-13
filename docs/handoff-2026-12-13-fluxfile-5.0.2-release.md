# 交接：FluxFile 5.0.2 发布（批次 61–68 收口发版）

> 日期：2026-12-13（本地）｜上一棒：`docs/handoff-2026-12-13-b68-webview-guard-ab-60s-threshold.md`
> 本轮性质：**定版 → 写内容 → 打包 → 门禁 → 提交 → 推送 → 打 tag → 站点发布 → GitHub Release → winget 清单 → 收口**。
> 用户指令：「先定版提交并发版」（发版授权已取得）。
> 本轮把批次 61/62/63/64/65/66/67/68 的**全部未提交改动**一次性发出去。

## 一、本轮目标

1. 把工作树（批次 61–68 共 **61 个文件**）定版为 **5.0.2**（纯修复 + 可观测性 + 内部测试装置，无新功能 ⇒ 补丁号，不升 minor）。
2. 写发版内容：根 `CHANGELOG.md`、`public/changelog/ch/changelog.md`、`README.md`、`README.zh-CN.md`、站点发布说明。
3. 打包（`.superpowers/sdd/build-fb4.cmd`）→ 门禁（`npm run check`）→ 提交 → 推送 → 打 tag `v5.0.2` → 站点上传 → GitHub Release → winget 清单。
4. 收口：本 handoff + 台账 `docs/open-items-2026-11-24.md`。

## 二、这一版对用户意味着什么（背景自足，不依赖前文）

5.0.0 是更名版，5.0.1 是维护版（PSD 缩略图、标签页双击关闭、卸载归还默认资源管理器…）。**5.0.2 的主线是：不再把「机器忙」误认成「界面崩了」。**

- **2026-12-12 事故**：在 FluxFile 里删两个目录（10 万条目 + 200 条目）时界面「无响应」，随后弹出原生框「界面渲染进程已崩溃，是否重启应用？」。后端删除作业其实**完全正常**（288 秒删完 100,202 项，`failed=false`）；界面像死掉，是因为**看门狗误判** —— 那段时间机器被「批量删除」+「全局搜索对 E:/ 的 75 万文件全盘重扫」压满，心跳断了 **174 秒**（历史正常值 5 秒、历史最大 7.4 秒），看门狗把「心跳迟到」当成了「渲染进程崩溃」。
- **修法两侧同时覆盖**：
  ① **别误判** —— 繁忙期把「卡死」阈值从 60 s 放宽到 300 s（`BUSY_HUNG_TIMEOUT_MS = 300_000`），繁忙时**没有进程旁证就不判死**，原生崩溃框在繁忙期**推迟**而不取消；
  ② **别压满** —— 删除作业登记前台繁忙（`BusyGuard::foreground()`），全盘索引扫描登记后台繁忙（`BusyGuard::host()`）并每 128 项给前台删除让路 100 ms。
- **批次 67（口径缺口）**：崩溃检查原口径只认「浏览器进程的父进程 == 宿主 pid」⇒ 浏览器进程挂在中间进程下时**整场静默失效**（`has_browser()` 恒 false）。新口径 = **webview 子树最顶层 + 父链完整**：父进程是宿主或宿主树里活着的非 webview 进程 ⇒ 认作浏览器；**父进程已死 ⇒ 排除** ⇒ 批次 66 坐实的「同 marker 残留孤儿」天然被排除，浏览器真死之后的孤儿渲染进程也不会顶替它。
- **批次 64（日期语言）**：界面是英文时，文件列表的「修改时间 / 创建时间」两列显示中文月日 —— 因为「自动检测区域格式」直接返回 `navigator.language`，而 WebView2 的语言跟操作系统走（本机 `zh-CN`）。现在**日期的语言永远跟界面语言走**，自动检测只在同一门语言内借用系统区域变体（`en-US` / `en-GB` 先后顺序保留）；`dateTime.regionalFormat` 默认由 `{code:"en"}` 改为 `{code:""}`（含义「未指定」＝跟界面）。
- **可观测性（事故当时最缺的东西）**：周期存活日志增列 `browser_pids` / `webview_pids`；新增「从没认出过浏览器进程」告警（`BROWSER_NEVER_SEEN_WARN_TICKS = 30`）⇒ 下次再出现认不出浏览器，日志里一眼能定性。

## 三、本版写了哪些发版内容（4 份 + 1 份）

| 文件 | 写了什么 | 约束 |
|---|---|---|
| `CHANGELOG.md`（根） | `## [5.0.2] - December 2026` + Summary + `### What changed`（5 条：修复/变更/修复/修复/变更） | 全英文，根 CHANGELOG **零 CJK**（`npm run verify:changelog-language`） |
| `public/changelog/ch/changelog.md` | `## [5.0.2] - 2026 年 12 月` 中文同结构 5 条 | 中文 locale code 是 `ch` 不是 `zh`；其余 13 个语言包按 5.0.1 先例**不动**（门禁对本地化包只提示不判红） |
| `README.md` | 在 `### What changed in 5.0.1` **之前**插入 `### What changed in 5.0.2`（3 列表格 5 行，带 emoji） | 语言切换条以外**零 CJK**（`npm run verify:readme`） |
| `README.zh-CN.md` | 在 `### 5.0.1 改了什么` **之前**插入 `### 5.0.2 改了什么`（同结构中文） | 中英两份一起改，顺序保持一致 |
| `.superpowers/sdd/notes-5.0.2.md` | 站点发布说明正文（Summary + `### What changed` + 5 条），与 `notes-5.0.1.md` 同形 | 站点侧生成物 = `E:\办公文件\L1网站\fluxfile\_release-notes-v5.0.2.md`（额外带「构建信息」段） |

## 四、已验证（下列数字全部盘上回读）

| 项 | 值 |
|---|---|
| 版本号 | **5.0.2**（真源 `package.json`；`npm run sync-version` 同步 3 个 Cargo manifest，`Cargo manifests are already synced to 5.0.2`） |
| 提交 | `020603ff`（完整 `020603ffbbe746c5d7b08e7b7ce02e9e73cdfc80`），标题 `release: 5.0.2 - busy-aware crash watchdog and locale-aware dates`；**61 files changed / 4530 insertions / 492 deletions** |
| 推送 | `main`：`b6f49440..020603ff`；tag `v5.0.2`（annotated，tag 对象 `f8d14f81cf56821192cd72c958029f5092bcadb5`）已推远端（`git ls-remote --tags origin v5.0.2` 有命中） |
| 门禁 | `npm run check` → **CHECK_EXIT=0**；日志 `F:\soft\00selfmade\FluxFile\.superpowers\sdd\w19c\check-502.log`；尾部可见 `TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`、`ICON_AUDIT total=134 named=113 unnamed=21 known=21 new=0`、`SLIDER_NAMES_OK sliders=10 named=10`、`[sandbox-gate] OK` |
| 打包 | `.superpowers/sdd/build-fb4.cmd` → **BUILD_CMD_EXIT=0**；日志 `F:\soft\00selfmade\FluxFile\reports\build-guarded.log`；工具链 cargo 1.90.0 / rustc 1.90.0，`[build] preflight ok` |
| 产物 | `F:\soft\00selfmade\FluxFile\release\FluxFile_5.0.2_x64-setup.exe` —— **47,558,297 B**，sha256 `83001b68797148446ab68a6c2e39fe085b8a5e297d238d20bb96802414d1e4cc`；`src-tauri\target\release\fluxfile.exe` 的 ProductVersion 回读 = **5.0.2** |
| winget | `npm run check:winget` → **EXIT=0**，9 项全绿，含 `installer: InstallerSha256 matches release\FluxFile_5.0.2_x64-setup.exe (47558297 bytes)`；清单落 `docs\winget\manifests\k\kizemo\FluxFile\5.0.2\`（4 份，UTF-8 无 BOM / LF / 带尾换行） |
| 站点（新路径） | `https://www.aiec.fun/fluxfile/` 线上版本 **5.0.2**，发布日期 `2026-12-13T05:56:20Z`；**版本号 / 大小 / sha256 三项一致**，源站包 47,558,297 B、边缘包 47,558,297 B（`CF-Cache-Status=HIT`） |
| 站点（旧路径） | `https://www.aiec.fun/alpha-file-manager/` 的 `version.json` 同步 5.0.2，安装包地址指向新路径 |
| GitHub Release | `https://github.com/kizemo/FluxFile/releases/tag/v5.0.2` —— id `480134620`，`draft=False`、`prerelease=False`、`publishedAt=12/13/2026 05:57:49Z`，body 3097 chars；资产 `FluxFile_5.0.2_x64-setup.exe` id `873287073` size `47558297`（与本地逐字一致） |

## 五、未做 / 未验证（诚实边界）

1. **CI 仍全 failed**（与 5.0.0/5.0.1 同因，属历史性问题）：`Publish to winget` 的失败步骤 = **`Check the winget token`**；`.github/workflows/release.yml` 在本次推送上失败两次，且 **jobs 查询返回空**（连 job 与失败步骤都查不到 ⇒ 失败发生在 workflow 级别、早于 job 创建）。**发布不依赖 CI** —— 走的是站点 SFTP + GitHub REST API 两条手动通道。
2. **winget 上游仓库仍进不去**：本地清单齐了且自检绿，但上游 PR 需要另一个能过 token 检查的通道 ⇒ `winget install kizemo.FluxFile` 暂时仍不能用。
3. **本轮没有再对 5.0.2 安装包重跑真机 A/B**：5.0.2 的用户可见行为此前已由批次 63/64/67/68 分别在**真机**上坐实（批次 68 用同一夹具、同一真实鼠标 UI 删除路径、同一编排器做过「坏样本 = 已安装 5.0.0」vs「好样本 = 批次 67 release」的判别性 A/B）。本轮**新增**的是「这个版本被正确打出来、发到三个通道、并被各通道回读验证」。
4. **个人主页 `github.com/kizemo` 未改**：5.0.1 改主页是因为更名；5.0.2 是补丁版，主页的仓库索引表不列版本号 ⇒ 无需改（按 5.0.1 先例推断，**未向用户确认**）。
5. **台账里 4 项待用户拍板的事本轮未动**：① 云盘索引配额最终口径（沿用 A / 全局 60k / 分页续扫）；② 云盘目录递归检索口径（云盘索引 vs 网盘实时遍历）；③ 是否允许跑 `rustup` 修本机 `stable` 工具链；④ 是否开启 Windows 进程终止审计（4689）以追查 12:27:41 的施杀进程。
6. **事故真实机制仍未坐实**：2026-12-12 那 15 条 `browser_alive=false` 当时的日志里一条进程树信息都没有，无法回溯；批次 67/68 只把**检测口径**修对了。

## 六、下一阶段（建议顺序）

1. **修 CI**（本轮新遗留，优先级最高，因为「发版」这条路目前完全靠人工）：
   - `release.yml`：失败在 job 创建之前 ⇒ 先查 workflow 语法与第三方 action 依赖；
   - `Publish to winget`：卡在 `Check the winget token` ⇒ 查仓库 secret 是否缺失 / 工作流期望的 secret 名是否对得上。
2. **winget 上游**：本地清单已就绪，修好 token 后即可自动提 PR（或手工提 PR 到 `microsoft/winget-pkgs`）。
3. **开启 4689 进程终止审计**：下一次再出现应用被外部强杀 / `browser_alive=false`，就能直接定性到施杀进程。
4. **台账 4 项待拍板**仍等用户（不急，属产品口径）。
5. 批次 61–68 的产物已全部发版，工作树干净 ⇒ 下一个批次建议从「修 CI」起步，而不是继续加功能。

## 七、产物路径（指针，全路径可解析）

| 是什么 | 路径 |
|---|---|
| 本轮交接 | `F:\soft\00selfmade\FluxFile\docs\handoff-2026-12-13-fluxfile-5.0.2-release.md` |
| 台账 | `F:\soft\00selfmade\FluxFile\docs\open-items-2026-11-24.md` |
| 安装包（本地产物） | `F:\soft\00selfmade\FluxFile\release\FluxFile_5.0.2_x64-setup.exe`（47,558,297 B） |
| 打包日志 | `F:\soft\00selfmade\FluxFile\reports\build-guarded.log` |
| 门禁日志 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\w19c\check-502.log` |
| 站点上传 / 核验日志 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\w19c\site-upload-502.log`、`site-verify-502.log` |
| GitHub Release 日志 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\w19c\gh-release-502.log` |
| 发布说明源 / 站点生成物 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\notes-5.0.2.md`、`E:\办公文件\L1网站\fluxfile\_release-notes-v5.0.2.md` |
| winget 清单 | `F:\soft\00selfmade\FluxFile\docs\winget\manifests\k\kizemo\FluxFile\5.0.2\`（4 份） |
| GitHub Release 脚本 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\publish-github-release.ps1` |
| GitHub 状态核对脚本 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\gh-check.ps1` |
| CI 失败步骤探针（本轮新增） | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\gh-runs.ps1` |
| 上一棒（批次 68） | `F:\soft\00selfmade\FluxFile\docs\handoff-2026-12-13-b68-webview-guard-ab-60s-threshold.md` |
| 5.0.1 发版交接（流程先例） | `F:\soft\00selfmade\FluxFile\docs\handoff-2026-12-10-fluxfile-5.0.1-release.md` |

## 八、本轮踩到的坑

1. **`gh` CLI 不可用**：环境代理 `http://127.0.0.1:49183` 是死的，`gh` 会读系统代理直接挂死 ⇒ GitHub Release 走 `.superpowers/sdd/publish-github-release.ps1`（REST API + `-NoProxy`）。`release-publish.mjs github` 子命令同因不可用。
2. **`powershell.exe`（5.1）没有 `-NoProxy`**（PS 7 才有）⇒ GitHub 相关脚本一律 `pwsh -NoProfile -ExecutionPolicy Bypass -File`。
3. **宿主安全策略**：`cd` 之后再写文件会被拦（"write/delete targets cannot be verified safely after a command working directory change"）⇒ 写文件用绝对路径、命令里不要先切目录。
4. **`git` 会打 `sh: warning: setlocale: LC_ALL: cannot change locale (zh-CN)`** —— 无害，忽略。
5. **build-fb4.cmd 编译主 crate 时日志会长时间不动**：codegen 阶段不产出日志，判进度要看 **rustc 的 CPU 累计是否持续增长**（本轮 rustc 累计 1153 s 仍在跑）⇒ 别误判成卡死，更别因此重跑构建。
6. **门禁与打包可以并行**（门禁只跑 node，不碰 cargo），但要各自把输出**重定向到文件**，不要挂 stdout 管道。

## 九、变更清单（本轮提交 `020603ff` 含 61 个文件）

代码侧：`src-tauri/src/busy.rs`（新）、`src-tauri/src/webview_guard_probe.rs`（新）、`src-tauri/src/webview_guard.rs`（+284）、`src-tauri/src/webview_guard_runtime.rs`（+147）、`src-tauri/src/lib.rs`（+56）、`src-tauri/src/delete_job.rs`（+9）、`src-tauri/src/global_search/scan.rs`（+20）、`src/utils/date-time.ts`（+41）、`src/stores/storage/user-settings.ts`（+13）、`src/modules/settings/ui/categories/general/date-time.vue`（+5）。

工具与装置侧：`scripts/vitest-run.mjs`（+213，vitest worker 上限）、`scripts/build-e2e-binary.mjs`（新）、`e2e-webdriver/`（基线 / helpers / specs / wdio.conf）、`src-tauri/installer/__tests__/`（3 份）、`docs/winget/check-manifest.mjs`。

文档侧：根 `CHANGELOG.md`、`public/changelog/ch/changelog.md`、`README.md`、`README.zh-CN.md`、`AGENTS.md`（+26）、`docs/open-items-2026-11-24.md`、`docs/relay/*`、`docs/brand/axe-report.json`、11 份新增 handoff、本文件。
