# 交接：FluxFile 5.1.0 发版 + 英文 README 截图刷新（批次 72 收尾）

> 日期：2026-12-14（本地）｜上一棒：`docs/handoff-2026-12-13-fluxfile-b72-psd-preview-image-viewer.md`
> 本轮性质：**定版 → 写内容 → 打包 → 门禁 → 提交 → 推送 → 打 tag → 站点双路径发布 → GitHub Release → winget 上游 PR → 英文 README 6 张截图刷新 → 收口**。
> 用户指令：「接手 FluxFile 的批次 72 收尾（发版 + 英文 README 截图刷新）……完成本轮任务后，使用非技术语言简要描述任务进度和下一阶段要完成的任务目标。」

## 一、本轮目标

1. 把批次 72 的成果（PSD 快速查看预览通道 + 空格图片查看器缩放/平移/全屏/左右键切换/退出定位）**正式发版**。
2. 版本号定 **5.1.0**（新功能 ⇒ 按 semver 升 minor；5.0.2 是纯修复才是 patch）。
3. 把英文 README 里 6 张 2026-11-01 的旧截图换成 2026-12-14 release 真机新图（中文版 6 张已在批次 72 收口换过，本轮补齐英文版）。

## 二、这一版对用户意味着什么（背景自足，不依赖前文）

- **PSD 也能直接看了**：以前双击 PSD 只会进外部编辑器，现在内置查看器能直接出预览图。
- **图片可以放大看**：在文件浏览器里选中图片按空格，查看器里能缩放、平移、一键适应窗口，也能全屏。
- **翻图更顺手**：查看器里左右方向键直接翻上一张/下一张，不再只看一张。
- **关掉还记得位置**：退出查看器后，文件浏览器会重新定位到最后看的那张图。

## 三、发版闭环（全部已验证）

| 项 | 值 |
| --- | --- |
| 版本号 | **5.1.0**（`package.json` 5.0.2 → 5.1.0；`npm run sync-version` 把 `src-tauri/Cargo.toml`、`src-tauri/default-file-manager-common/Cargo.toml`、`src-tauri/default-file-manager-launcher/Cargo.toml` 同步到 5.1.0） |
| 提交 | `b333dc112c80008c5081ce3a2ec1d352f0ed4f1a`，标题 `release: 5.1.0 - PSD preview and a zoomable image quick view`，**19 files changed / 174 insertions / 7 deletions** |
| 推送 | `main` `2af17175..b333dc11`；远端 `git ls-remote origin refs/heads/main` 回读 = `b333dc112c80008c5081ce3a2ec1d352f0ed4f1a`（与本地 HEAD 逐字相同） |
| tag | **v5.1.0**（annotated），tag 对象 `7ca92d29f16e8cdb6ed3a840f076b5090816816c` → 提交 `b333dc11`；`git ls-remote --tags origin v5.1.0` 有命中 |
| 打包 | `.superpowers\sdd\build-fb4.cmd` → **BUILD 成功（任务退出码 0）**；日志 `reports\build-guarded.log`；`[build] preflight ok`，cargo/rustc 1.90.0 |
| 产物 | `release\FluxFile_5.1.0_x64-setup.exe` —— **47,522,933 B**，sha256 `4202C7352757D9784CE4A68FA146FF4ABF41B5DEB0F235D4CD1F9C2622B53A24`；`src-tauri\target\release\fluxfile.exe` **89,987,072 B**，盘上回读 `ProductVersion=5.1.0 / FileVersion=5.1.0` |
| 门禁 | `npm run check` → **CHECK_EXIT=0**；日志 `reports\check-510.log`；vitest **386 文件 / 4173 用例** + 串行重批次 **3 文件 / 32 用例**；`OK CHANGELOG.md 覆盖当前版本，条目顺序正确`；`OK CHANGELOG.md 全文没有中文`；`TOKENS_OK root=81 dark=54`；`ICON_AUDIT total=138 named=117 unnamed=21 known=21 new=0`；`SLIDER_NAMES_OK sliders=10`；`[sandbox-gate] OK` |
| 站点（新路径） | `https://www.aiec.fun/fluxfile/version.json` → **5.1.0**、sha256 `4202c735…b53a24`、`pub_date=2026-12-14T07:45:54Z`；安装包 `HEAD 200 / Content-Length 47522933` |
| 站点（旧路径） | `https://www.aiec.fun/alpha-file-manager/version.json` → **5.1.0**，sha256 同上，`platforms.windows-x86_64.url` 指向新路径的安装包 |
| GitHub Release | `https://github.com/kizemo/FluxFile/releases/tag/v5.1.0` —— id `481275232`，`draft=False`、`prerelease=False`、`publishedAt=12/14/2026 07:58:01Z`，body **2968 chars**；资产 `FluxFile_5.1.0_x64-setup.exe` id `878512464` size `47522933`（与本地逐字一致）；资产数 = 1 |
| winget 本地 | `npm run check:winget` → **EXIT=0**，9 项全绿，含 `installer: InstallerSha256 matches release\FluxFile_5.1.0_x64-setup.exe (47522933 bytes)`；清单落 `docs\winget\manifests\k\kizemo\FluxFile\5.1.0\`（4 份，UTF-8 无 BOM / LF / 带尾换行） |
| winget 上游 | **PR #506020 已开**：`https://github.com/microsoft/winget-pkgs/pull/506020`（head `kizemo:fluxfile-5.1.0` → base `master`，tree `cccfe6d8…`、commit `6c5e6c67…`，4 份清单，`InstallerSha256` 与 5.1.0 资产逐字一致）；旧的 5.0.2 PR #505142 已加「已被 #506020 取代」评论（comment id `7691691698`） |

### 内容侧改动（本轮写的东西）

| 文件 | 改动 |
| --- | --- |
| `package.json` | 版本 5.0.2 → 5.1.0 |
| `CHANGELOG.md` | 新增 `## [5.1.0] - December 2026`（Summary + `### What changed`，5 条 **Added**） |
| `public/changelog/ch/changelog.md` | 新增 `## [5.1.0] - 2026 年 12 月` 中文同结构 5 条 |
| `README.md` | 在 `### What changed in 5.0.2` 之前插入 `### What changed in 5.1.0` 表格（5 行） |
| `README.zh-CN.md` | 在 `### 5.0.2 改了什么` 之前插入 `### 5.1.0 改了什么` 表格（5 行） |
| `docs/screenshots/*-en.png` | 6 张英文旧图 → 2026-12-14 真机新图 |
| `docs/winget/manifests/k/kizemo/FluxFile/5.1.0/` | 4 份新清单（版本目录新建） |

发布说明源文件：`.superpowers\sdd\notes-5.1.0.md`；站点生成物 `E:\办公文件\L1网站\fluxfile\_release-notes-v5.1.0.md`（3004 B，含构建信息）。

## 四、英文 README 6 张截图刷新（真机 release 产物采集）

### 采集路线（沿用批次 72 已坐实的硬事实）

- 窗口**最大化**拍全窗 **3864×2100**（缩窗会让 Chromium AX 树停在旧布局 ⇒ 坐标失效）；裁切与缩放**离线**做（`HighQualityBicubic`），输出 1931×1055 / 1600×1014 / 1464×507。
- **目录树在不在一律看像素探针**（树开 ≈ 18,000 / 树关 ≈ 5,000，分隔 10,000）；工具栏开关是**切换**，判定必须按像素不能按点击次数。
- 采集前**先杀干净 `fluxfile`**（本机装的是 `C:\Program Files\Alpha File Manager\fluxfile.exe`，会挡住真机 exe 的单实例守卫）；每轮「杀进程 → 等进程空 → restore」。
- 三轮：① `themes3`（3 张主题图）② `picker`（主题下拉展开）③ `dash`（仪表盘）；每轮自带 snapshot → seed → 采集 → 杀进程 → restore。

### 结果

| 图 | 新字节 | 说明 |
| --- | --- | --- |
| `afm-theme-vivid-light-en.png` | 123,217 | 文件浏览器，Vivid Energy 主题，目录树收起 |
| `afm-theme-cool-light-en.png` | 96,869 | Cool Pine 主题，目录树收起 |
| `afm-theme-warm-dark-en.png` | 92,499 | Warm Paper · Dark 主题，目录树收起 |
| `afm-theme-picker-en.png` | 254,515 | 设置 → UI appearance，主题下拉展开（Warm Paper · Light / · Dark ✓ / Vivid Energy） |
| `afm-dashboard-hero-light-en.png` | 337,649 | Quick Access 仪表盘（Work files / Design assets / Media collection 英文分类） |
| `afm-dashboard-card-enrichment-en.png` | 111,857 | 仪表盘卡片区特写 |

- 像素判据：`TREE_PIXELS_AFTER_CLICK1=5395`（树关，基线树开 = 18,123）⇒ 三张主题图判定为 `TREE_OFF`。
- **画面无私人数据**：路径只有夹具 `C:/Users/Public/afm-demo-390`；界面语言确认为英文（已肉眼复核 4 张：主题图 / 主题下拉 / 仪表盘）。
- **数据纪律**：三轮采集的 `RESTORE … match=False` 命中数 = **0**（真实用户数据字节级复原）。

## 五、诚实边界（未做 / 未验证）

1. **Cloudflare 边缘 HTTPS 回读在本机做不了**：本地代理 `127.0.0.1:49183` 已死（`TcpTestSucceeded=False`），直连 Cloudflare IP（172.67.165.46 / 104.21.11.54）10 s 超时 ⇒ `release-publish.mjs upload` 在第一次安装包上传成功后**崩在 HTTPS 回读断言**上，旧路径安装包 / 页面文件 / version.json 一度没上传。改走**两条已验证的替代通道**补齐：① 直接调站点自己的 `_upload_alpha_files.py`（SFTP，每步 md5+size 服务端校验一致）；② `curl --resolve www.aiec.fun:443:47.120.26.175` **源站直连回读**（绕开 Cloudflare）—— 两条路径的 version.json 都读到 5.1.0、sha256 一致，安装包 `HEAD 200 / 47522933`。**边缘缓存命中后的表现本轮未验证**。
2. **CI 通道仍是历史性 failed**：本次推送上 `Publish to winget` 仍 failure（卡在 `Check the winget token`，仓库缺 `WINGET_TOKEN` secret）；`Release` job 在本轮收尾时仍 `in_progress`。**发布不依赖 CI**，走的是站点 SFTP + GitHub REST API 两条手动通道。
3. **winget 上游要等微软审核** ⇒ `winget install kizemo.FluxFile` 在 PR #506020 合并前**仍不可用**；对外不要承诺「winget 可装」。
4. **本轮没有对 5.1.0 安装包重跑真机 A/B**：批次 72 的用户可见行为此前已在真机上坐实；本轮新增的是「这个版本被正确打出来、发到三个通道、并被各通道回读验证」。
5. **其余 13 个语言包的 changelog 仍停在 4.0.6**（既有状态，`verify-changelog` 已确认并按英文条目回退，不影响本版）。
6. **个人主页 `github.com/kizemo` 未改**（5.0.2 先例：补丁/小版本不需要改主页索引表）。
7. **本轮改的 `.superpowers/sdd/winget-submit.ps1` 不入库**（`.superpowers/` 被 gitignore）：把写死的 `$ManifestDir` 与 PR 正文里的 sha256 改成按 `-Version` / `-Sha256` 取值，否则 5.1.0 会把 5.0.2 的清单和哈希提上去。

## 六、下一阶段（建议顺序）

1. **等 winget 上游审核** PR #506020；微软批准后 `winget install kizemo.FluxFile` 才可用。在此之前对外不要承诺 winget 可装。
2. **给仓库配一次 `WINGET_TOKEN` secret**，让 `Publish to winget` 自动通道在下一个版本可用；顺带查 `Release` job 为什么仍失败。
3. **修站点回读通道**：本机代理已死导致站点 HTTPS 回读不可用 ⇒ 要么修代理，要么把 `release-publish.mjs` 的 `assertRemoteInstaller` / `verify` 改成「源站直连 + SFTP 回读」双口径，别再让它在上传成功之后崩掉。
4. **台账里 4 项待用户拍板**仍等用户（云盘索引配额口径 / 云盘目录递归检索口径 / 是否允许跑 `rustup` 修 stable 工具链 / 是否保持 Windows 4689 审计开启）。
5. 下一批功能建议从「**减少发版手工环节**」与「**剩余 13 个语言包 changelog 补齐**」里挑，不再堆新功能。

## 七、证据文件路径

| 项 | 路径 |
| --- | --- |
| 本 handoff | `F:\soft\00selfmade\FluxFile\docs\handoff-2026-12-14-fluxfile-5.1.0-release.md` |
| 台账 | `F:\soft\00selfmade\FluxFile\docs\open-items-2026-11-24.md`（首行「最近更新」） |
| 打包日志 | `F:\soft\00selfmade\FluxFile\reports\build-guarded.log` |
| 门禁日志 | `F:\soft\00selfmade\FluxFile\reports\check-510.log` |
| 站点上传日志（node，崩在 HTTPS 回读） | `F:\soft\00selfmade\FluxFile\reports\publish-upload-510.log` |
| 站点直传日志（SFTP 四步全绿） | `F:\soft\00selfmade\FluxFile\reports\sftp-direct-510.log` |
| GitHub Release 日志 | `F:\soft\00selfmade\FluxFile\reports\gh-release-510.log` |
| winget 提交日志 | `F:\soft\00selfmade\FluxFile\reports\winget-submit-510.log` |
| 英文采集运行日志 | `reports\en-themes3-run.log` / `en-picker-run.log` / `en-dash-run.log`；脚本内日志 `.superpowers\sdd\b72c\en\log-<mode>.txt` |
| 英文采集装置 | `.superpowers\sdd\b72c\en\`（`capture-readme-en.ps1` / `seed-readme-en.cjs` / `make-images-en.ps1` / `en-labels.json` / `image-spec-en.json`）；生成器 `make-en-device.cjs` |
| 英文出图 | `.superpowers\sdd\b72c\en\out\*.png`（6 张）；原始帧 `.superpowers\sdd\b72c\en\raw\*.png` |
| 发布说明源 / 站点生成物 | `.superpowers\sdd\notes-5.1.0.md`、`E:\办公文件\L1网站\fluxfile\_release-notes-v5.1.0.md` |
| 安装包 | `F:\soft\00selfmade\FluxFile\release\FluxFile_5.1.0_x64-setup.exe` |
| winget 清单 | `F:\soft\00selfmade\FluxFile\docs\winget\manifests\k\kizemo\FluxFile\5.1.0\` |
| 上一棒（批次 72） | `docs\handoff-2026-12-13-fluxfile-b72-psd-preview-image-viewer.md` |
| 再上一棒（5.0.2 发版） | `docs\handoff-2026-12-13-fluxfile-5.0.2-release.md` |

## 八、本轮踩到的坑（别重试）

1. **发布脚本的 HTTPS 回读会害死已经成功的上传**：`release-publish.mjs upload` 上传完第一个文件就 `fetch` 站点自检，本机直连 Cloudflare 超时 ⇒ 整个进程抛异常退出，**后面的文件一个没传**。补救办法是**直接调站点自己的 `_upload_alpha_files.py`**（逐个 `--only`）+ `curl --resolve` 源站直连回读。
2. **本机代理 `127.0.0.1:49183` 已死**（`Test-NetConnection` 失败）⇒ `gh` CLI 不可用（GitHub Release 走 `pwsh` + REST API + `-NoProxy`）、站点 HTTPS 直读不可用。
3. **PowerShell 脚本里 `Set-Location` 之后再写文件会被本地安全策略拦掉**（"write/delete targets cannot be verified safely after a command working directory change"）⇒ 用绝对路径，或 `git -C` / `node` 脚本，不在同一条命令里先 cd 再写。
4. **`powershell.exe` 5.1 与 pwsh 7 混用要分清**：UIA（`UIAutomationClient`）只在 5.1 里有 ⇒ 采集脚本用 `powershell.exe -NoProfile -ExecutionPolicy Bypass -File`；`-NoProxy`（`Invoke-RestMethod`）只有 pwsh 7.4+ 支持 ⇒ GitHub 相关脚本用 `pwsh -NoProfile -File`。
5. **本机装着的 `fluxfile.exe` 会挡住真机采集**：单实例守卫会把新进程让位给旧实例（窗口就不是被测的那个）⇒ 采集前必须 `Get-Process fluxfile` 杀干净。
6. **winget 提交脚本里版本目录与 sha256 写死**：复用前必须改成按版本取值，否则提上去的是上一版的清单和哈希。
7. `navigator.showFolderTree=false` 灌进 `user-settings.json` **不生效**，只能点工具栏开关。

## 九、变更清单（本轮提交 `b333dc11` 含 19 个文件）

- 版本与清单：`package.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/default-file-manager-common/Cargo.toml`、`src-tauri/default-file-manager-launcher/Cargo.toml`。
- 文档：`CHANGELOG.md`、`README.md`、`README.zh-CN.md`、`public/changelog/ch/changelog.md`。
- 图片：`docs/screenshots/` 6 张 `*-en.png`。
- 新增：`docs/winget/manifests/k/kizemo/FluxFile/5.1.0/`（4 份清单）。
