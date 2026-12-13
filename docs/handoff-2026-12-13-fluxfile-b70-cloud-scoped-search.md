# FluxFile 批次 70 交接文档（云盘目录递归检索 · UI 范围标注）

- 生成时间：2026-12-13
- 基线提交：`9829b277`
- 本轮工作副本状态：**已改未提交**（清单见 §四）
- 上一批交接：`docs/handoff-2026-12-13-fluxfile-ci-winget-fix.md`（批次 69）
- 待办台账：`docs/open-items-2026-11-24.md`

## §一 背景

W-18「云盘目录递归检索」这条链在前面两个批次只落了两段：

1. **后端**（批次 59）：`src-tauri/src/global_search/query.rs` 的 `search_remote_directory_scoped`，云盘作用域内按目录做递归检索，走的是云盘**索引**。
2. **前端报错透传**（批次 65）：云盘作用域检索失败时给用户看得见的错误提示，不再静默无反应。

中间还缺一段：**当这次检索实际上只在「已经建过索引的范围」里生效时，界面必须把这件事说出来**。否则用户搜不到某个文件，会误判成「云盘里没有这个文件」，而不是「这棵树还没被索引过」。

口径在批次 69 收口时已经拍板：**走云盘索引**（不做全量实时列举），并且**必须在 UI 上标注「仅覆盖已建索引范围」**。批次 70 就是补这段 UI 声明 + 单测 + 真机取证。

## §二 本轮目标

1. 在文件浏览器状态栏给出「云盘搜索仅覆盖已建索引范围」的可见声明。
2. 声明的可见性规则与批次 67「隐藏只对无事发生生效」同源：用户手动隐藏了状态栏，只要在云盘作用域做了目录内搜索，声明仍然要露面。
3. 声明与批次 65 的错误提示**互斥**：后端报错时只显示错误，不显示声明。
4. **不改任何检索口径**，不动 IPC 契约，不动 Rust 后端；范围判定全部放在前端。
5. 真机取证：拿到「声明上屏」的像素证据。

**本轮这 5 条全部完成**（证据见 §五、§六）。

## §三 口径裁决

- **只加声明，不改检索**。声明是告知用户边界，不是补救检索能力不足。
- **范围判定放前端**：判定条件只有三条 —— 当前路径是远程路径（`isRemotePath`）、过滤词非空（`filterQuery.trim()`）、本轮检索没有报错。三条同时成立才显示声明。这样后端契约一行不动。
- **15 个非中英语言包写英文占位**：与批次 65 已有的 `recursiveSearchUnavailableTitle` 做法一致，只在 `ch.json` 写中文，其余先用英文占位，后续由翻译流程补齐（`npm run sync-i18n` 负责把英文占位同步到其余语言包）。
- **声明用中性色**：批次 65 的错误提示是红色警示，本轮声明不是错误，用中性灰蓝，避免用户把「说明」误读成「报错」。
- **真机取证改走 CDP**：OS 级「真实鼠标 + 真实键盘」注入进不去 WebView2 文档（判定为装置限制，见 §八·8），第三轮改用 **CDP 驱动 WebView2**（批次 56 已验证可行）。

## §四 改动清单（文件级）

前端 composable：

- `src/modules/navigator/components/file-browser/composables/use-file-browser-recursive-search.ts`
  新增 `isRemoteScope`（= `isRemotePath(currentPath)`）与 `recursiveSearchIndexedScope`
  （= 远程作用域 && `filterQuery.trim()` 非空 && `recursiveSearchError === null`），并从 composable 返回。
- `src/modules/navigator/components/file-browser/composables/use-file-browser-entries.ts`
  透出 `recursiveSearchIndexedScope`。
- `src/modules/navigator/components/file-browser/composables/use-file-browser.ts`
  `DataSource` 接口新增 `recursiveSearchIndexedScope: ComputedRef<boolean>`；导航模式与外部模式各有一份 computed；最外层 `return` 补上该字段。

组件：

- `src/modules/navigator/components/file-browser/file-browser.vue`
  状态栏调用处传入 `:recursive-search-indexed-scope="fb.recursiveSearchIndexedScope.value"`。
- `src/modules/navigator/components/file-browser/file-browser-status-bar.vue`
  新增 prop `recursiveSearchIndexedScope?: boolean`（默认 `false`）；根节点 `v-if` 由 `!hiddenByUser` 改为
  `!hiddenByUser || recursiveSearchError || recursiveSearchIndexedScope`（隐藏状态栏时声明仍露面）；
  新增范围声明节点 `data-file-browser-recursive-search-indexed-scope`（`InfoIcon` + `t('fileBrowser.recursiveSearchIndexedScopeNote')`，
  渲染条件 `recursiveSearchIndexedScope && !recursiveSearchError`，带 Tooltip）；
  新增样式 `__recursive-scope-note` / `__recursive-scope-note-text`（中性色）。

语言包（17 个）：

- `src/localization/messages/en.json` → `fileBrowser.recursiveSearchIndexedScopeNote` = "Cloud search covers only the indexed scope"
- `src/localization/messages/ch.json` → 「云盘搜索仅覆盖已建索引范围」
- 其余 15 个语言包由 `npm run sync-i18n` 写入英文占位。

单测：

- 新增 `src/modules/navigator/components/file-browser/__tests__/file-browser-status-bar-indexed-scope-note.test.ts`（5 例）：
  声明节点在「远程作用域 + 有查询词 + 无报错」时出现；本地作用域不出现；报错时只出现错误不出现声明；用户隐藏状态栏时声明仍露面；无查询词时不出现。
- 追加 `src/modules/navigator/components/file-browser/composables/__tests__/use-file-browser-recursive-search.test.ts`（批次 70 describe，5 例）：
  覆盖远程/本地作用域判定、查询词为空、报错态三种边界。

文档：

- `docs/open-items-2026-11-24.md`：第 70 行表格列数修复（见 §五 门禁 4）；顶部「最近更新」、§0、§1、§2、§4 的 W-18 行、§6 全部同步批次 70。
- `docs/handoff-2026-12-13-fluxfile-b70-cloud-scoped-search.md`：本文件。

**本轮没有动的**：`src-tauri/**`（Rust 后端、IPC 契约、检索口径一字未改）、`README.md`、`CHANGELOG.md`、版本号（仍 5.0.2）。

## §五 验证

### 5.1 门禁

`npm run check`（ts + eslint + stylelint + 单测 + changelog/readme/commit-subject 语言校验 + sandbox 校验）本轮连续跑了 4 轮才全绿，前三轮都是真实失败，没有绕过一次：

1. **TS2339**（`file-browser.vue:487`）：`useFileBrowser` 最外层 `return` 漏了 `recursiveSearchIndexedScope`，组件取不到字段。→ 补字段。
2. **eslint** `@stylistic/object-curly-newline`（新增测试文件 244/246 行）：解构换行不合规。→ 改成单行解构。
3. **stylelint** `rule-empty-line-before`（`file-browser-status-bar.vue:727`）：注释与规则之间缺空行。→ 补空行。
4. **vitest** `src/utils/__tests__/readme-markdown-table.test.ts` 失败：第 384 号文件里只有这一例红，报的是 `docs/open-items-2026-11-24.md` **第 70 行有 4 列、表头只有 3 列**（GFM 会丢弃多余列）。
   根因是**批次 69 给台账 §2 的表加了一格**，属于上一批遗留缺陷，与本轮代码无关；按「根因坐实 + 代价可逆」直接修（把该行第 3、4 格的 `|` 改成句号连接，恢复 3 列），不另开问卷。

另外，本轮新增两组单测**定向跑**（只占 2 个 worker，不与打包抢核）：

```
node ./scripts/vitest-run.mjs run \
  src/modules/navigator/components/file-browser/__tests__/file-browser-status-bar-indexed-scope-note.test.ts \
  src/modules/navigator/components/file-browser/composables/__tests__/use-file-browser-recursive-search.test.ts
```

结果：**Test Files 2 passed / Tests 17 passed / EXIT=0**（10 例是批次 70 新增，其余 7 例是该文件原有）。

台账改动后单独复跑表格列数门禁：`src/utils/__tests__/readme-markdown-table.test.ts` → **566 passed / EXIT=0**（README 两份 + `docs/` 全部 markdown 的每一张表）。

最终门禁 `npm run check` → **CHECK_EXIT=0**（日志 `.superpowers\sdd\b70\check-full.log`，以下数字均为盘上回读）：

| 环节 | 结果 |
| --- | --- |
| `vue-tsc --build` | 无 error |
| eslint + stylelint | 0 error / 0 warning |
| vitest 主批次 | **Test Files 385 passed (385) / Tests 4162 passed (4162)** |
| vitest PowerShell 重批次（串行，`maxWorkers=1`） | **Test Files 3 passed (3) / Tests 32 passed (32)** |
| `verify-changelog` | `OK    CHANGELOG.md 覆盖当前版本，条目顺序正确。` |
| `verify:readme` | `OK    README.md 的语言切换条之外没有中文。` |
| `verify:changelog-language` | `OK    CHANGELOG.md 全文没有中文。` |
| `verify:commit-subject-language` | 无输出即通过 |
| `verify:sandbox` | 扩展入口 2 个全部 PASS，`[sandbox-gate] OK  全部扩展入口通过` |
| `verify:tokens` | `TOKENS_OK root=81 dark=54` / `TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6` |
| `verify:icons` | `ICON_AUDIT total=134 named=113 unnamed=21 known=21 new=0` |
| `verify:sliders` | `SLIDER_NAMES_OK sliders=10 named=10` |

单测条数另有一次独立落盘（`.superpowers\sdd\b70\check-unit.log`，同批 385 文件 / 4162 用例，Duration 224.93 s），两次数字一致。

### 5.2 打包

用受保护的 `.superpowers\sdd\build-fb4.cmd` 打包（内部 `> logfile 2>&1` 重定向、锁 1.90 工具链、预检标准库残缺），后台跑、未挂 stdout 管道。**本轮一共打了三个**：

| 轮次 | 用途 | 产物（盘上回读） |
| --- | --- | --- |
| ① 干净基线 | 批次 70 代码改动后的第一份包 | exe **89,656,320 B** / 16:09:07；NSIS **47,566,053 B** / 16:09:06 |
| ② **取证件** | 临时给 `app.windows[0]` 加 `additionalBrowserArgs`（`--remote-debugging-port=9333`）⇒ 只用于 CDP 取证 | exe **89,672,192 B** / 16:32:30 |
| ③ **干净交付包** | 回滚旗标后重打（`ROLLBACK_OK=1` + `BUILD_CMD_EXIT=0`） | exe **89,656,320 B** / 16:41:17；NSIS **47,564,585 B** / 16:41:15 |

**干净交付包的三项校验（盘上回读）**：

- `src-tauri\target\release\fluxfile.exe` = **89,656,320 B**，时间戳 **2026-12-13 16:41:17**。
- NSIS 安装器 `src-tauri\target\release\bundle\nsis\FluxFile_5.0.2_x64-setup.exe` = **47,564,585 B**，时间戳 **2026-12-13 16:41:15**。
- 发布脚本把它复制到 `release\local-builds\FluxFile_5.0.2_x64-setup.exe`（**47,564,585 B / 16:41:15**）；
  `release\FluxFile_5.0.2_x64-setup.exe`（**47,558,297 B / 13:52:54**）是**已发布资产**，本轮**未被覆盖**。
- **旗标校验**：对 exe 与安装器两个二进制逐字节搜 `remote-debugging-port` ⇒ **两个都是 `false`**；
  另外 exe 的字节数与「第一份干净包」**逐字相同**（89,656,320 B），而带旗标的取证件是 **89,672,192 B**（多 15,872 B）⇒ 旗标确已从二进制里消失。


> **取证件不是交付包**：带 `--remote-debugging-port=9333` 的二进制只服务于取证，绝不能发出去。
> 回滚纪律（沿用批次 45 / 56）：改完 `src-tauri/tauri.conf.json` 必须 `git diff` 确认该文件**零残留**。
> 本轮回滚时脚本自带守卫：`git checkout -- src-tauri/tauri.conf.json` 后再跑一次 `git diff`，非空即中止构建（脚本打印 `ROLLBACK_OK=1` 才继续）。
> 本轮打包的末步 `publish-bundle-to-release.mjs` 检测到 `release\FluxFile_5.0.2_x64-setup.exe` 已存在且内容不同（是**已发布资产**的副本），
> 按脚本自身规则**改写到 `release\local-builds\FluxFile_5.0.2_x64-setup.exe`，没有覆盖已发布资产**。

## §六 真机取证

### 6.1 前两轮为什么失败：OS 级输入注入进不去 WebView2

前两轮（产物落 `_acceptance\b70\` / `_acceptance\b70v2\`）用「真实鼠标 + 真实键盘」操作：

- **鼠标 hover 有效**：点工具栏过滤按钮时 tooltip「Quick search  Ctrl+F」确实出现（帧字节数 482,784 → 520,956）。
- **点击与按键零效果**：Ctrl+F 与 2 个汉字的 `KEYEVENTF_UNICODE` 键入之后，截图**字节数完全相同**（画面一动不动）；`SendInput` 返回值正常。
- 第二轮还查出 **「fluxlog（知行日志）」窗口整屏压住 FluxFile**：我们的点击与按键大量被那个窗口吃掉；屏幕级 BitBlt 实拍证实了遮挡关系。

**判定为装置限制，不是产品缺陷**，依据有三条（都是读码 + 读日志得到的，不是猜的）：

1. `use-file-browser-filter.ts` 里**打字即 `openFilter()`**（过滤框是打字触发的，不是靠按钮）；守卫 `hasBlockingDismissalLayers()` / `hasBlockingRekaDismissableLayers()` **只对 `drag` / `filter` 两种层生效**，而全仓 `registerLayer` 仅 3 处 ⇒ 没有阻塞点。
2. **播种过滤词这条路被封死**：`pendingFilterQuery` 是**纯运行期字段**（`types/workspaces.ts:33-41` 明确不在持久化名单）；`tab.filterQuery` 虽持久化（`schemas/workspaces.ts:53`），但 `setTabFilterQuery` 是死代码、无人读取 ⇒ 夹具带不进过滤词。
3. 应用真身早已在**同一段代码**上被 CDP 键盘验证过（批次 56：`hotkeyOpenedSearch=true`、`typingReachesInput=true`）⇒ 代码路径本身没问题。

### 6.2 第三轮：改走 CDP 驱动 WebView2（批次 56 已验证可行的路）

1. **打取证件**：给 `src-tauri/tauri.conf.json` 的 `app.windows[0]` 临时加
   `"additionalBrowserArgs": "--remote-debugging-port=9333 --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection"`
   （Tauri v2 里 `additionalBrowserArgs` 是 **WindowConfig 顶层属性、类型是 string**，不是数组）。
2. **播种夹具**：`node .superpowers\sdd\b70-seed-ws.cjs backup` → `seed 'sfm://remote/0f0696babf4f42d1aef22c61aa89b0a9'`（把百度网盘 tab 置首）。
   备份与真身**逐字一致**：`user-workspaces.json` = **2045 B**、sha256 `a4f3bc6ed9b2ab23abe009bd45f4b6428e46aab2c1c1e79dfdd2059bc60dac91`。
3. **启动应用**：`b70-cloud-scope-accept.ps1 -Mode Launch`（桌面守卫 + `SetProcessDPIAware()` + 取 class=`Tauri Window` 主窗口 + 置前）⇒ `DESKTOP=Default`、`FOCUS_OK=True`、窗口 3864×2100。
4. **CDP 驱动**：`node .superpowers\sdd\b70-cdp-drive.mjs`（Node 内置 `WebSocket`，零 npm 依赖）——
   目标 `http://127.0.0.1:9333/json/list` 里 `type==='page'` 的目标（`url=http://tauri.localhost/navigator`、`title=FluxFile`）⇒
   `Runtime.enable` / `Page.enable` ⇒ `Runtime.evaluate` 采 DOM 诊断 ⇒ `Input.dispatchKeyEvent` 打入 `m` `p` `4` ⇒ 等 6 s ⇒ 复采诊断 ⇒ `Page.captureScreenshot` 存 PNG。

### 6.3 判据与结果（全部满足）

| 判据 | 实测值 |
| --- | --- |
| 过滤框收到输入 | `filterPopoverPresent=true`、`filterInputValue="mp4"` |
| 声明节点存在 | `noteFound=true` |
| 声明文案正确 | `noteText="Cloud search covers only the indexed scope"` |
| 声明**真的上屏**（有几何尺寸） | `noteVisible=true`，`noteRect={x:1650,y:1155,w:287,h:21}` |
| 与错误提示**互斥** | `errorFound=false`、`errorText=null` |
| 页面可见该文案 | `bodyTextHasIndexedScope=true` |

对照（同一份脚本采的「打字前」基线）：`filterPopoverPresent=false`、`filterInputValue=null`、`noteFound=false`、`noteVisible=false`、`bodyTextHasIndexedScope=false` ⇒ **声明是随检索一起出现的，不是常驻元素**。

**像素证据**：`_acceptance\b70v3\cdp-after-search.png` —— 面包屑 `Remote › 百度网盘`、右上过滤框内容 `mp4`、列表命中大量 `.mp4` 云盘文件、状态栏右下角实拍显示 **「☁ Cloud search covers only the indexed scope」**。
原始数据：`_acceptance\b70v3\cdp-report.json`（before / after 两组完整 DOM 采样 + 截图路径）。

⇒ **批次 70 的核心目标（声明上屏）真机坐实**：声明在「云盘作用域 + 有检索词 + 无报错」时可见，且**不影响检索本身**（同一画面里云盘 mp4 结果确实命中、状态栏显示 `1 items selected  3.8 GB (1 file)`）。

### 6.4 用户真实数据已复原

按 AGENTS 纪律「**先杀进程 → 再 restore**」：

- `PROCESSES_LEFT=0`（应用已全部退出，不会在 restore 后把夹具状态写回去）。
- `RESTORED bytes=2045 sha256=a4f3bc6ed9b2ab23abe009bd45f4b6428e46aab2c1c1e79dfdd2059bc60dac91`、`MATCH=true`；备份文件与真身逐字一致。

## §七 已验证 / 未验证

### 已验证（盘上可复现）

- 门禁 `npm run check` 全绿（见 §5.1）。
- release 二进制与 NSIS 安装器均构建成功，大小/时间戳已盘上回读（见 §5.2）。
- UI 范围声明的代码路径：composable 判定 → `DataSource` → 组件 prop → 状态栏 DOM，单测 10 例覆盖。
- **声明上屏的像素证据**（见 §六）：`noteVisible=true` + 实拍截图，且与错误提示互斥。
- 应用**真实数据目录是 `%APPDATA%\com.fluxfile.app\`**（不是 legacy 的 `com.sigma-file-manager.app`）——证据：`com.fluxfile.app\user-data\user-workspaces.json` 的 mtime 随本次运行更新，legacy 那份不被应用改动；legacy 目录里的 `remote-index` / `user-remote-connections.json` 都是旧副本。
- 云盘索引与连接表的真实位置：`%APPDATA%\com.fluxfile.app\remote-index\`（`meta.json` 2046 B、`max_doc=23334`、`opstamp=23335`）与 `com.fluxfile.app\user-data\user-remote-connections.json`（2373 B，6 个连接；`includeInGlobalSearch=true` 的是百度网盘 `0f0696babf4f42d1aef22c61aa89b0a9` 与阿里云盘 `646dacdb6ff34af4b26f88dd802baf02`）。
- 百度网盘目录作用域检索**确实能出结果**（不是空转）：截图里列表全是 `.mp4` 云盘文件，右栏显示 `PATH sfm://remote/0f0696babf4f42d1aef22c61aa89b0a9`、`EXTENSION mp4`、`MODIFIED Sep 22, 2026, 09:02`。

### 未验证 / 未做

- **未提交、未推送、未发版**：本轮沿用批次 69「先真机确认，暂不提交」的状态；版本号仍是 5.0.2，`CHANGELOG.md` 未动。
- **未做中文界面取证**：真机那台机器的界面语言是英文（`user-settings.json` 里 `language.locale="en"`），所以拍到的声明是英文文案；中文文案（`ch.json`「云盘搜索仅覆盖已建索引范围」）**只有单测覆盖，未在真机上出现过**。
- **未验证阿里云盘连接**：本轮只坐实了百度网盘（`0f0696ba…`）这一个连接的目录作用域；阿里云盘（`646dacdb…`）的凭据早已过期，目录列举很可能直接报错（报错时按设计只显示错误、不显示声明）⇒ 该分支**未取证**。
- **未在真机上验证「声明与错误提示互斥」与「状态栏被手动隐藏时声明仍露面」**：这两条只有单测覆盖，真机只跑了「无报错、状态栏可见」这一侧。
- **未验证安装器**：本轮真机用的是 `target\release\fluxfile.exe`（与安装器同源），**没有真的装一遍 NSIS 安装器**。
- **取证件不是交付包**：带调试端口的二进制只用于取证，已回滚并重打干净包（见 §5.2）。

## §八 本轮踩的坑（装置层）

1. **桌面守卫误报**：`GetUserObjectInformationW` 的 P/Invoke 没声明 `CharSet.Unicode`，ANSI 编组把 `"Default"` 截成 `"D"` ⇒ 误判「当前不在 Default 桌面」而中止。声明 `CharSet = CharSet.Unicode` 后 `DESKTOP=Default` 正常通过。
2. **真实数据目录搞错**：在 legacy 目录 `com.sigma-file-manager.app` 下播种工作区文件对当前应用**完全无效**（应用读 `com.fluxfile.app`）；legacy 里的 `remote-index` 也是旧索引。⇒ 播种脚本已改指 `com.fluxfile.app`。
3. **`PrintWindow` 抓不到 Radix 浮层**，而且大列表平滑滚动动画未结束时会把未绘制的黑块拍进来 ⇒ 判定浮层/提示一律改用屏幕 DC `BitBlt`（新增 `.superpowers\sdd\b70-screen-shot.ps1`，带桌面守卫 + 遮挡探针）。
4. **`SendInput` 键入没进 WebView2 文档**：窗口已置前（`FOCUS_OK=True`）时，Ctrl+F 与 2 个汉字的 `KEYEVENTF_UNICODE` 键入在两套截图里都**没有任何画面变化**（三张图字节数完全相同）⇒ 推断是 webview 内部焦点未获得，不是功能缺陷。
5. **工具栏按钮坐标是推断值**：工具栏右侧裁剪图（`_acceptance\b70\crop-toolbar-right.png`）里第三个图标是「横线 + 放大镜」（Lucide `text-search`），与代码里 `file-browser-toolbar-filter.vue` 用的 `TextSearchIcon` 吻合 ⇒ 过滤按钮物理坐标取 **(3365, 134)**。
6. **bash 工具的本地硬安全策略**：`cd` 到别处再带输出重定向的命令会被拦（报「write/delete targets cannot be verified safely after a command working directory change」）⇒ 改成用绝对路径直接调脚本。
7. **恢复真实数据的顺序**：先杀进程再 restore。本轮 restore 后核对：`user-workspaces.json` = **2045 B**、sha256 `a4f3bc6ed9b2ab23abe009bd45f4b6428e46aab2c1c1e79dfdd2059bc60dac91`、`MATCH=true`、`PROCESSES_LEFT=0`。
8. **OS 级输入注入这条路的终点**（本轮最大的坑）：鼠标 hover 有效、点击与按键**完全无效**，且很容易被别的窗口（`fluxlog`）抢焦点后误判成「产品坏了」。⇒ **判定顺序**：先读代码确认没有阻塞点（`use-file-browser-filter.ts` 的守卫、`registerLayer` 的 3 处调用）→ 再读持久化字段确认夹具带不进状态（`pendingFilterQuery` / 死代码 `setTabFilterQuery`）→ 两条都排除后，才把结论判给**装置**并换路（CDP），而不是判给产品。
9. **Tauri v2 的 `additionalBrowserArgs` 是 string 不是数组**：它是 **WindowConfig 顶层属性**，写成数组会被 schema 拒掉。
10. **带调试端口的取证件必须回滚后重打**：交付包绝不能带 `--remote-debugging-port`。回滚要 `git diff` 逐字确认（批次 45 / 56 的纪律）。
11. **改带中文的 Markdown 不要用 PowerShell**：`Get-Content -Raw` / `Set-Content` 会按 ANSI 读坏无 BOM 的 UTF-8。⇒ 本轮台账改动走 node 脚本（`.superpowers\sdd\b70-ledger-apply.cjs`，逐处「必须唯一命中」断言，命中数不对直接抛错退出）。

## §九 装置清单（本轮新增，全部落在 `.superpowers\sdd\`，纯 ASCII）

| 文件 | 作用 |
| --- | --- |
| `b70-cloud-scope-accept.ps1` | helper：桌面守卫 + `SetProcessDPIAware()` + 取 class=`Tauri Window` 主窗口 + `SendInput` 鼠标点击 + `KEYEVENTF_UNICODE` 键入 + `PrintWindow` 存 PNG；`-Mode Launch\|Act\|Shot` |
| `b70-seed-ws.cjs` | `backup\|seed\|restore\|verify`：播种/备份/恢复应用真实数据目录里的工作区文件；seed 把云盘 tab unshift 到第 0 位并把 workspace 级与根级 `currentTabGroupIndex` 置 0 |
| `b70-run-accept.ps1` / `b70-run-accept2.ps1` | 一条跑完整链：backup+seed → launch → 点行取焦 → 直接键入 → 无变化则 Ctrl+F → 仍无变化则点工具栏按钮 → 二次键入 → 稳定截图 → **finally 先杀进程再 restore** |
| `b70-screen-shot.ps1` | 屏幕级 BitBlt 抓图（含桌面守卫 + 遮挡探针），用于抓 overlay 层 |
| `b70-cdp-drive.mjs` | **CDP 驱动**（零依赖，Node 内置 `WebSocket`）：轮询 `http://127.0.0.1:9333/json/list` → `Runtime.evaluate` 采 DOM 诊断 → `Input.dispatchKeyEvent` 打字 → 复采 → `Page.captureScreenshot` → 写 `cdp-report.json` |
| `b70-ledger-apply.cjs` | 台账改动脚本（逐处唯一命中断言；改中文 Markdown 不用 PowerShell 的原因） |

用法（CDP 取证链）：

```powershell
cd F:\soft\00selfmade\FluxFile
node .superpowers\sdd\b70-seed-ws.cjs backup
node .superpowers\sdd\b70-seed-ws.cjs seed 'sfm://remote/0f0696babf4f42d1aef22c61aa89b0a9'
pwsh -NoProfile -ExecutionPolicy Bypass -File .superpowers\sdd\b70-cloud-scope-accept.ps1 -Mode Launch -Shot 01-launch.png -WaitMs 5000
node .superpowers\sdd\b70-cdp-drive.mjs 'F:\soft\00selfmade\FluxFile\_acceptance\b70v3'
# 收尾：先杀进程，再 restore
node .superpowers\sdd\b70-seed-ws.cjs restore
```

## §十 下一阶段建议

1. **提交批次 70**（本轮唯一的代码变更）：按批次 69 的口径「先真机确认，暂不提交」，**真机已确认通过** ⇒ 下一棒可以 `git add` + 英文提交标题（例如 `feat: label cloud search scope in status bar`），提交前再跑一次 `npm run check`。
2. **补两条真机空缺**（可选，不阻塞）：① 切中文界面再验一次「云盘搜索仅覆盖已建索引范围」；② 阿里云盘重新授权后，验「报错时只显示错误、不显示声明」这条互斥关系。
3. **发版**：是否把下一版发出去仍待用户拍板（见 §十一）。
4. **不要顺手改成网盘实时遍历**：那会烧 API 配额，口径已由用户在批次 69 拍板钉死。

## §十一 仍需用户配合（与批次 69 相同，本轮未推进）

1. 配置 `WINGET_TOKEN` secret（winget 上游 PR 还在等微软审核）。
2. 重启机器后验证 winget 4689 是否生效。
3. 授权修本机 `stable` Rust 工具链（标准库是残缺桩，见 AGENTS.md §2.17）；以及定下一版是否发版。
