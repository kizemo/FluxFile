# 批次 71 交接：云盘作用域声明的中文界面取证 + 报错互斥取证 + 批次 70 提交

> 交接文档。接手前请先读 `AGENTS.md`（项目宪章）与 `docs/open-items-2026-11-24.md`（未完成事项台账），再读本文件。
> 上一棒：`docs/handoff-2026-12-13-fluxfile-b70-cloud-scoped-search.md`。

---

## 〇、一句话结论

批次 70 的代码**已提交**（`dbdf9d1a`，26 files / +626 / −29），批次 70 遗留的**两条真机空缺本轮全部闭合**：① **中文界面**下的云盘作用域声明**实拍上屏**（`htmlLang="ch"`，声明文字 13 个汉字，矩形 `{1739,1155,198×21}`）；② **声明与报错互斥**在真机上坐实（取消该连接的「加入全局检索」勾选 ⇒ 只显示后端中文错误、**不显示**声明）。两轮取证后**用户真实数据 4 个文件逐字节复原**（`RESTORE_ALL_MATCH=true`），临时调试旗标**已回滚**，交付用干净包**正在重打**。

---

## 一、背景

批次 70 给「云盘目录递归检索」这条链补上了最后一段 UI 声明：文件浏览器状态栏在「云盘作用域 + 有检索词 + 无报错」三条件同时成立时显示「云盘搜索仅覆盖已建索引范围」。

批次 70 的 handoff「下一阶段」给了 4 条落点：

| # | 落点 | 本轮状态 |
|---|---|---|
| ① | 提交批次 70 | ✅ 已提交 `dbdf9d1a` |
| ② | 补两条真机空缺（中文文案 / 报错互斥） | ✅ 本轮闭合（见 §六） |
| ③ | 发版（待用户拍板） | ⏸ 未做（对外发布，需用户拍板） |
| ④ | 不得把检索改成网盘实时遍历 | ✅ 未改（仍走云盘索引） |

两条真机空缺的由来：批次 70 那台机器的界面语言是**英文**，所以**中文文案从未在真机上出现过**；而「声明与报错互斥」当时只是代码层面的推断，没有同屏证据。

---

## 二、目标

1. 把批次 70 的改动提交（不夹带任何临时装置与调试旗标）。
2. 在**中文界面**下真机验证声明上屏。
3. 在真机上验证「有报错时**不**显示声明」——不依赖用户重新登录阿里云盘，改用**自造夹具**（把百度网盘连接的 `includeInGlobalSearch` 置 false，后端必返错误）。
4. 取证结束后**把用户真实数据复原到字节级一致**，并**回滚调试旗标 + 重打干净交付包**。
5. 更新台账与本交接文档。

---

## 三、本轮改动清单

| 对象 | 改动 | 说明 |
|---|---|---|
| 产品代码 | **无** | 本轮**不改任何产品代码**；批次 70 的改动原样提交 |
| 提交 | `dbdf9d1a`（`dbdf9d1a0c5142354d1f076e1271e7d89ad5c05f`）`feat: label the cloud search scope in the file browser status bar` | 26 files changed / **626 insertions(+)** / **29 deletions(-)**；含新单测 `src/modules/navigator/components/file-browser/__tests__/file-browser-status-bar-indexed-scope-note.test.ts` 与新交接文档 `docs/handoff-2026-12-13-fluxfile-b70-cloud-scoped-search.md` |
| 提交范围 | 显式路径 `git add`（**不用 `-A`**） | 确保临时旗标 `src-tauri/tauri.conf.json` 与 `.superpowers/` 下的装置脚本不入库 |
| 临时旗标 | `src-tauri/tauri.conf.json` 的 `app.windows[0].additionalBrowserArgs` | 取证期临时加 `--remote-debugging-port=9333 --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection`；**已回滚**（`git diff` 为空） |
| 装置（不入库） | `.superpowers\sdd\b71-seed-env.cjs`、`.superpowers\sdd\b71-cdp-drive.mjs`、`.superpowers\sdd\b71-accept-cn.ps1` | 见 §十 |

> **已推送**：`origin = https://github.com/kizemo/FluxFile.git`（`upstream = https://github.com/aleksey-hoffman/sigma-file-manager.git`，上游 fork 源）；`git -c http.proxy= -c https.proxy= push origin main` → **`9829b277..4c3aaf28`**（全局代理 `127.0.0.1:7897` 会打断 remote-curl，须临时禁用，见 AGENTS O-5），远端 `git ls-remote origin main` 回读 = **`4c3aaf28c2e8f95b27a8f395fc8f2e4fe4017ea0`**。**用户拍板：只推送，不发版。**

---

## 四、门禁

`npm run check` 跑成**一条命令**（不拆后台任务），日志 `.superpowers\sdd\b71\check-full.log`，**EXIT=0**：

| 装置 | 结果 |
|---|---|
| `vue-tsc --build` | 无 error |
| `eslint . --max-warnings 0` | 0 error / 0 warning |
| `stylelint` | 0 warning |
| Vitest 主批次 | **Test Files 385 passed (385) / Tests 4162 passed (4162)**，Duration 324.27 s |
| Vitest PowerShell 串行重批次 | **3 passed (3) / 32 passed (32)**，Duration 58.68 s |
| `verify-changelog` / `verify:readme` / `verify:changelog-language` / `verify:commit-subject-language` | 全 OK |
| `verify:sandbox` | 2 个扩展入口全 PASS |
| `verify:tokens` | `TOKENS_OK root=81 dark=54 exempt=20 alias=6` |
| `verify:icons` | `ICON_AUDIT total=134 named=113 unnamed=21 known=21 new=0` |
| `verify:sliders` | `SLIDER_NAMES_OK sliders=10 named=10` |

---

## 五、打包（两轮）

**打包入口只用** `.superpowers\sdd\build-fb4.cmd`（注入 MSVC、锁 1.90 工具链、标准库残缺预检、内部 `> log 2>&1` 重定向、**不挂 stdout 管道**）。

### 5.1 取证件包（**不是交付包**）

带 `--remote-debugging-port=9333` 的二进制，**只用于取证**：

- `BUILD_CMD_EXIT=0`，Rust `Finished release profile in 5m 14s`
- `src-tauri\target\release\fluxfile.exe` = **89,672,192 B**，`hasFlag=true`（比干净包多 15,872 B）
- NSIS `FluxFile_5.0.2_x64-setup.exe` = **47,554,213 B**，**`hasFlag=false`**（安装器不内嵌 exe 字节 ⇒ 无旗标）

### 5.2 干净交付包（回滚后重打）

- 旗标回滚：`git checkout -- src-tauri/tauri.conf.json` → `git diff -- src-tauri/tauri.conf.json` **为空**
- 干净基线（回滚前核对过）：上一份干净 exe **89,656,320 B** / sha256 `A59453FB77DEBB3BBBADC25B5225484F630FFA7CA4932FEC7768F9430BEC8C79` / mtime 2026-12-13 16:41:17；干净 NSIS **47,564,585 B** / mtime 16:41:15
- **重打完成**（`BUILD_CMD_EXIT=0`）：`src-tauri\target\release\fluxfile.exe` = **89,656,320 B**（与上一份干净包**字节数完全相同**；sha256 不同 —— Rust 重编不保证逐字节可复现，本次 `75FD397C8098978BAB94A6927574AC4A4714B12F86EE26F100AECF0CA873C9DE`）/ **hasFlag=false**；NSIS `FluxFile_5.0.2_x64-setup.exe` = **47,559,577 B** / sha256 `5C4EC5D5EDE5C6F36AA0FF695035EAD6CB3C1861427D4B6E33AF14D446C00ECC` / **hasFlag=false**；`release\local-builds\FluxFile_5.0.2_x64-setup.exe` = **47,559,577 B**（与 NSIS 产物 sha256 **逐字相同**）/ **hasFlag=false**
- **已发布资产未被覆盖**：`release\FluxFile_5.0.2_x64-setup.exe` 仍是 **47,558,297 B** / sha256 `83001B68797148446AB68A6C2E39FE085B8A5E297D238D20BB96802414D1E4CC`（回读确认未变）
- **旗标回滚确认**：`git diff -- src-tauri/tauri.conf.json` **为空**
- **不得覆盖** `release\FluxFile_5.0.2_x64-setup.exe`（**47,558,297 B** / sha256 `83001b68797148446ab68a6c2e39fe085b8a5e297d238d20bb96802414d1e4cc`）—— 那是**已发布资产**；构建脚本写的是 `release\local-builds\`（本地构建产物位，可被覆盖）

---

## 六、真机取证：两轮 A/B

### 6.1 装置与变量

- **驱动方式**：**CDP 驱动 WebView2**（批次 70 已定性：OS 级 `SendInput` 键鼠注入进不去 WebView2 文档 ⇒ 装置限制，非产品缺陷）。
- **判别锚点**：`data-file-browser-recursive-search-indexed-scope`（声明）/ `data-file-browser-recursive-search-error`（错误）两个 data 属性 —— **与界面语言无关**，因此中文界面下照样可判。
- **界面语言切换**：改盘上 `user-settings.json` 的 `language.locale`（`en` → `ch`；中文 locale code 是 `ch` 不是 `zh`），应用启动时由 `src/stores/storage/user-settings.ts:772` 读入 ⇒ 无需动任何代码或重新登录。
- **夹具**：把百度网盘连接（`0f0696babf4f42d1aef22c61aa89b0a9`）的工作区标签页指向 `sfm://remote/0f0696babf4f42d1aef22c61aa89b0a9`，检索词 `mp4`。
- **窗口**：`class = Tauri Window`、可见、面积最大者；`SetProcessDPIAware()` 后实测 `RECT = -12,-12 3864×2100`（物理像素）；`FOCUS_OK=True`。

### 6.2 A 轮 —— 中文界面 + 检索成功（期望：有声明、无错误）

| 判据 | 实测 |
|---|---|
| `htmlLang` | **`"ch"`**（界面确为中文） |
| 过滤框 | `filterPopoverPresent=true`、`filterInputValue="mp4"` |
| 声明 | `noteFound=true`、`noteVisible=true`、`noteText` = **13 个汉字**（「云盘搜索仅覆盖已建索引范围」）、`noteRect={x:1739, y:1155, w:198, h:21}` |
| 声明文字判别 | `noteTextMatchesPattern=true`、`bodyTextHasNote=true` |
| 错误 | `errorFound=false`、`errorVisible=false` |
| 互斥 | `mutuallyExclusive=true` |
| 检索本身 | 同一画面里云盘 `.mp4` **确实命中**：50 项 / 3.8 GB，路径前缀 `sfm://remote/0f0696babf4f42d1aef22c61aa89b0a9/...` |

**基线对照（BEFORE）**：`filterPopoverPresent=false` / `noteFound=false` / `noteVisible=false` ⇒ 声明**随检索出现、不是常驻**，判据有鉴别力。

截图 `_acceptance\b71-cn-ok\cdp-after-search.png`，报告 `_acceptance\b71-cn-ok\cdp-report.json`。

### 6.3 B 轮 —— 报错与声明互斥（期望：有错误、无声明）

**做法（自造夹具，不等用户重新授权阿里云盘）**：把百度网盘连接的 `includeInGlobalSearch` 置 `false`。后端必然报错 —— `src-tauri/src/global_search/query.rs:1416-1421` 返回「云盘目录递归检索失败（{root_path}）：该连接当前没有勾选「加入全局检索」，索引层不可见。请先在设置的云盘连接里勾选它。」（`allowed_connection_ids` 来自 `remote_index::enabled_connection_ids`，读连接表的 `includeInGlobalSearch`）。

| 判据 | 实测 |
|---|---|
| 声明 | `noteFound=false`、`noteVisible=false`、`noteText=null` |
| 错误 | `errorFound=true`、`errorVisible=true`、`errorRect={x:1038, y:1155, w:899, h:21}`；`errorText` 原文（UTF-8 原样）：**「递归搜索不可用，仅搜索当前层云盘目录递归检索失败（sfm://remote/0f0696babf4f42d1aef22c61aa89b0a9）：该连接当前没有勾选「加入全局检索」，索引层不可见。请先在设置的云盘连接里勾选它。」** |
| 互斥 | `mutuallyExclusive=true` |
| 检索通道确实被关掉 | 结果只剩 **2 项本地文件**（`916….mp4` / 166.6 MB），云盘条目**不再命中** ⇒ 证伪「错误只是装饰、通道照常工作」 |

截图 `_acceptance\b71-cn-err\cdp-after-search.png`，报告 `_acceptance\b71-cn-err\cdp-report.json`。

> A 轮与 B 轮**除 `includeInGlobalSearch` 这一个变量外全部相同**（同一 exe、同一界面语言、同一检索词、同一夹具连接、同一判据脚本）⇒ 归因干净。

---

## 七、用户真实数据：备份与复原

真实数据目录：`%APPDATA%\com.fluxfile.app\user-data\`。

**备份**（备份名 `<file>.b71-backup`，**已存在则不覆盖** —— 沿用 `dash-accept-data.cjs` 规则，**跑完必须看它打印的字节数**）：

| 文件 | 字节 | sha256 |
|---|---|---|
| `user-workspaces.json` | 2045 | `a4f3bc6ed9b2ab23abe009bd45f4b6428e46aab2c1c1e79dfdd2059bc60dac91` |
| `user-settings.json` | 8705 | `6a1b9f58ccf30dea1b1ccc7329c1a64340bf17c20d925a78070fdd30f5301714` |
| `user-remote-connections.json` | 2373 | `8571def7b5b4463cb0a44928af46faca8baf969822c886698fb1df783abb219f` |
| `user-stats.json` | 30863 | `d3812d1c843b0f341f5d87fad57aeaaf3a09eddc651a597fcf284f3fc2f42f4e` |

**复原顺序**（AGENTS 铁律）：**先杀进程 → 再 restore**。

- 两轮结束后 `CASE_A_PROCESSES_LEFT=0`、`CASE_B_PROCESSES_LEFT=0`（`Get-Process` 无残留）
- `restore` 逐文件回读：4 个文件 sha256 **逐字一致**，**`RESTORE_ALL_MATCH=true`**
- `verify` 二次盘上回读：LIVE 与 BACKUP 四对 sha256 全等

> **残留**：4 个 `.b71-backup` 备份文件留在用户数据目录内（本轮故意保留作保险，未清理）。确认无误后可删。

---

## 八、已验证 / 未验证

**已验证**

1. 批次 70 改动已提交 `dbdf9d1a`，提交范围干净（临时旗标与装置脚本未入库）。
2. 完整门禁 `npm run check` EXIT=0（数字见 §四，盘上回读）。
3. **中文界面**下云盘作用域声明实拍上屏（`htmlLang="ch"`，13 汉字，`noteRect={1739,1155,198×21}`）。
4. **声明与报错互斥**在真机同屏坐实（B 轮 `errorVisible=true` 且 `noteVisible=false`；A 轮反之）。
5. 云盘检索通道真被 `includeInGlobalSearch` 开关控制（B 轮云盘条目消失，只剩 2 项本地结果）。
6. 用户真实数据 4 文件字节级复原（`RESTORE_ALL_MATCH=true`）。
7. **干净交付包已重打并复核**（`BUILD_CMD_EXIT=0`）：exe / NSIS / `release\local-builds\` 副本 / 已发布资产**四处 `hasFlag=false`**；`git diff -- src-tauri/tauri.conf.json` 为空；已发布资产字节数与 sha256 未变。

**未验证 / 未做**

1. **阿里云盘分支未取证** —— 其凭据已过期（HTTP 400 `InvalidParameter.ClientId`），需用户重新授权（走「编辑 → 打开登录窗口 → **再点保存**」）。因此 B-2 / B-6 与阿里云盘专属分支仍开。
2. **已推送**（`9829b277..4c3aaf28`，用户拍板「只推送、不发版」）、**未发版**、**未升版本号**、**未改根 CHANGELOG**。
3. **未做多语言包实机走查** —— 其余 15 个语言包仍是英文占位（批次 70 起的老问题，W-22）。
4. 干净交付包重打与三处旗标复核 —— **已完成**（见 §五 5.2：`BUILD_CMD_EXIT=0`、四处 `hasFlag=false`、已发布资产未变）。

---

## 九、本轮踩坑（装置层）

1. **OS 级 `SendInput` 键鼠注入进不去 WebView2 文档**：hover 有效、点击与按键**零画面变化**。这是**装置限制**，不是产品缺陷（批次 70 已定性）。⇒ 一律走 CDP。
2. **PowerShell 逐字节扫 90 MB 二进制查旗标太慢**（被转成后台任务后取消）⇒ 改用 node `fs.readFileSync` + `toString('latin1').includes(...)`。
3. **`Get-ChildItem -Recurse` 列 `%APPDATA%\com.fluxfile.app` 会输出巨量 EBWebView 缓存行** ⇒ 不要递归列该目录。
4. **备份脚本的「已存在则不覆盖」语义**：上一轮遗留的备份可能才是真数据，磁盘上的可能已是夹具残留 ⇒ 跑完 backup 必须看打印的字节数。
5. **ASCII 日志里的中文是 `?`**：日志/JSON 落盘按 ANSI 码页，中文会变问号。判中文文案要用**字符数 + 正则命中**，不能眼看日志（判定方式：CJK 码点数 + `noteTextMatchesPattern`）。
6. **改带中文注释的 Markdown 禁用 `Get-Content -Raw` / `Set-Content`**：无 BOM 的 UTF-8 会被按 ANSI 读坏 ⇒ 走 node 脚本 + 「必须唯一命中」断言。

---

## 十、装置清单（均在 `.superpowers\sdd\`，不入版本库）

| 文件 | 作用 |
|---|---|
| `b71-seed-env.cjs` | 管理 4 个真实文件的 `backup` / `seed-workspace` / `set-locale` / `set-search-flag` / `restore` / `verify` |
| `b71-cdp-drive.mjs` | 参数化 CDP 驱动（`<outDir> [noteRegex] [query]`）：采 `htmlLang` / `filterPopoverPresent` / `filterInputValue` / `noteFound` / `noteText` / `noteVisible` / `noteRect` / `errorFound` / `errorText` / `errorVisible` / `rows`，打 `Input.dispatchKeyEvent` 键入，`Page.captureScreenshot` 存 PNG，输出 `VERDICT` + `cdp-report.json`（UTF-8） |
| `b71-accept-cn.ps1` | 一条跑完整链：backup → set-locale ch → seed-workspace → A 轮（flag=true）→ kill → B 轮（flag=false）→ kill → restore → verify；日志 `.superpowers\sdd\b71\accept-cn.log` |
| `build-fb4.cmd` | 打包入口（锁 1.90 + 预检 + 重定向） |
| 复用（批次 70） | `b70-cloud-scope-accept.ps1`（`-Mode Launch -Exe <exe> -OutDir <dir> -WaitMs 8000 -Shot <file>`，含 `DESKTOP=Default` 守卫 + `SetProcessDPIAware()` + 取 `Tauri Window` 面积最大窗口 + 置前）、`b70-seed-ws.cjs`、`b70-cdp-drive.mjs` |

**日志与产物**

- `.superpowers\sdd\b71\check-full.log`（门禁）
- `.superpowers\sdd\b71\accept-cn.log`（真机两轮）
- `.superpowers\sdd\b71\build-flagged.log`（取证件打包）/ `.superpowers\sdd\b71\build-clean.log`（干净包打包）
- `_acceptance\b71-cn-ok\{cdp-report.json, cdp-after-search.png, 00-launch.png}`
- `_acceptance\b71-cn-err\{cdp-report.json, cdp-after-search.png, 00-launch.png}`（`_acceptance/**` 已 gitignore）

---

## 十一、下一阶段

1. ~~收尾义务（干净包重打 + 旗标复核）~~ —— **本轮已完成**：`BUILD_CMD_EXIT=0`、四处 `hasFlag=false`、`git diff -- src-tauri/tauri.conf.json` 为空、已发布资产 sha256 未变（见 §五 5.2）。
2. ~~推送 `dbdf9d1a` 到 `origin main`~~ —— **已完成**：`9829b277..4c3aaf28`（用户拍板「只推送、不发版」）。
3. **发版（需用户拍板；本轮用户拍板「暂不发版」）**：定下一版版本号（5.0.3 补丁 / 5.1.0 功能版）+ 根 `CHANGELOG.md` 条目 → `npm run check` → `npm run tauri:build` → `npm run check:winget` → 站点 + GitHub Release 双通道 → tag。
4. **阿里云盘分支取证**（需用户重新授权后）：补 B-2 / B-6 与阿里云盘专属分支的真机证据。
5. **W-22 收尾**：其余 15 个语言包仍是英文占位（可选，低优先）。

---

## 十二、仍需用户配合

| # | 事项 | 说明 |
|---|---|---|
| 1 | **下一版是否发版**（版本号 + CHANGELOG 条目） | 台账 §2「版本号与 CHANGELOG（下一版）」仍开 |
| 2 | **配 `WINGET_TOKEN` secret** | GitHub `Settings → Secrets and variables → Actions` → 新建仓库 secret，值 = 带 `public_repo` scope 的 PAT |
| 3 | **重启机器** | 验 4689 进程终止审计落地（策略已开，正向对照仍 `4689_COUNT=0`） |
| 4 | **授权修本机 `stable` 工具链** | `~/.cargo/bin` 缺 `cargo.exe` shim + stable 标准库是残缺桩；打包暂借 1.90 不受影响 |
| 5 | **阿里云盘重新授权** | 凭据过期（400 `InvalidParameter.ClientId`），用于补阿里云盘分支真机取证 |
| 6 | ~~是否推送 `dbdf9d1a`~~ | **已完成**（2026-12-13）：用户拍板「只推送、不发版」⇒ 已推送 `9829b277..4c3aaf28` |
