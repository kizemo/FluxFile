# 交接文档 · 批次 79：关掉的标签页不再回来（关闭记忆）+ 项目中间文件清理 + README 渲染核对

> 仓库：`kizemo/FluxFile`（本地 `F:\soft\00selfmade\FluxFile`）
> 交接日期：2026-12-17
> 上一棒交接：`docs/handoff-2026-12-17-readme-restructure.md`（批次 78，README 中英文重构）
> 本文件是本轮的**权威台账**：背景、目标、进度、裁决、证据路径、工具坑都在这里，新会话不需要回翻派工书。

---

## 1. 本轮背景与目标

用户在本轮给出三件事：

1. **修 bug**：关闭 FluxFile 或重启电脑后再次打开 FluxFile，会自动恢复上次会话（**预期功能，保留**），
   但同时会**重新打开上次已经关闭掉的路径标签页**（用户举例：「火流猩输入法」）。要求找出 bug 所在并修复。
2. **清理中间文件**：项目目录堆积大量中间产物，占盘约 42 GB。要求**极其谨慎**地清理已无用的中间文件；
   **不得删除项目目录以外的文件**（可以列清单）；清理后**不得影响项目继续开发**。
3. **结清上一棒未结项**：在 GitHub 页面实看 README 渲染效果（README 已推 `origin/main` = `4a50e713`，但当时没打开页面核对）。

---

## 2. Bug：根因与证据链（已坐实）

### 2.1 现象

运行中的实例（release 版，`D:\Program Files\FluxFile\fluxfile.exe`）**命令行带路径参数**：

```
"D:\Program Files\FluxFile\fluxfile.exe" "C:\ProgramData\Microsoft\Windows\Start Menu\Programs\Startup\火流猩输入法"
```

每次启动都会把「火流猩输入法」这个目录**重新开成新标签页**，哪怕用户上次已经关掉过。

### 2.2 证据链（逐条可复核）

| # | 事实 | 取证方式 |
| --- | --- | --- |
| 1 | 实例命令行带上面那个路径参数 | `Get-CimInstance Win32_Process -Filter "Name='fluxfile.exe'"` |
| 2 | 参数来源**不在 FluxFile 内部**：所有用户启动文件夹下的子目录 `火流猩输入法` 里 11 个 `.lnk` 目标全是 `D:\Program Files\fluxing\weasel\*`，没有一个指向 FluxFile；HKCU/HKLM `Run` 键无 FluxFile；注册表无目录关联 | 读启动文件夹 + 注册表 |
| 3 | 启动链路：`use-init.ts` → `openDirectoriesFromLaunchArgs()` → `resolveLaunchTargetsFromArgs()`（`src/utils/launch-directories.ts`）→ `workspacesStore.openOrFocusTabGroup(path)` | 读源码 |
| 4 | 路径不在会话里 ⇒ **新建标签页** ⇒ 被 `persistedWorkspaces` 监听器写回 `user-workspaces.json` | 读源码 |
| 5 | **决定性证据**：旧数据目录里该标签 id = `b4a356f1-2d16-4af8-80a3-992d359d8d76`，新目录里 id = `ddf8bfa6-1fb3-431d-be48-db08a9cbc90c` ⇒ **每次启动都重新创建**，不是会话恢复 | 对比两份 `user-workspaces.json` |
| 6 | 关标签**确实**会落盘（12-14 的 7 组里 5 个已关闭且未出现在新文件里）⇒ 不是「关不掉」，是「关了又被启动参数重建」 | 同上 |

### 2.3 根因一句话

> 用户「关掉标签页」这个动作只作用于**会话文件**，压不住**启动参数**：
> 外部程序（开机自启 / 启动文件夹 / 资源管理器双击 / Windows「重启应用」机制）每次都带同一个路径参数启动 FluxFile，
> 于是那个目录每次都被重新开成新标签页。

> 附带观察：命令行里的参数在用户**没有**手动双击目录的情况下也存在，
> 与 Windows「重启应用 / 登录后重启应用」会**原样复用原命令行**的行为吻合（本轮未进一步取证，仅作推断）。

---

## 3. 修复方案（已落地）

### 3.1 设计：启动参数的「关闭记忆」（dismissed paths）

用户关掉某个路径的标签页 ⇒ 把这个路径记进持久化名单 ⇒ 之后**启动期**的启动参数再命中它就**跳过**。

配套规则（都是有意为之，不是遗漏）：

| 规则 | 理由 |
| --- | --- |
| 只在**启动期**过滤；运行期 `app-launch-args` 事件**不**过滤 | 运行期那是用户当下的显式请求，不该拦 |
| 用户在**应用里手动打开**该路径 ⇒ 解除记忆 | 否则用户会觉得「打不开」 |
| `source='launch'` 开出来的标签页**不**解除记忆 | 启动参数自己开的标签不该抹掉自己的关闭记忆 |
| U 盘拔出导致的关标签**不**记名单（`dismissPaths: false`） | 设备再插回时路径不能被永久屏蔽 |
| 关闭重复标签页时，若该路径**还有别的标签开着**，不记名单 | 否则会把用户仍开着的目录记成「关掉过」 |
| 名单上限 200 条，去重、盘符路径大小写不敏感 | 存储文件不无限增长 |

### 3.2 落点：与工作区会话**同一个存储文件**（`user-workspaces.json`）的新键 `dismissedLaunchPaths`

不新增存储文件、不改 Rust、不动受保护常量（mDNS 服务名、legacy 目录名、identifier `com.fluxfile.app`）。

### 3.3 改动清单

| 文件 | 改动 |
| --- | --- |
| `src/utils/launch-dismissed.ts`（**新增**） | `DISMISSED_LAUNCH_PATHS_STORAGE_KEY`、`MAX_DISMISSED_LAUNCH_PATHS=200`、`getLaunchPathKey`、`isLaunchPathDismissed`、`addDismissedLaunchPath`、`removeDismissedLaunchPath`、`filterDismissedLaunchTargets`、`parseDismissedLaunchPaths` |
| `src/stores/storage/workspaces.ts` | 新增 `dismissedLaunchPaths` ref、`persistDismissedLaunchPaths()`、`dismissClosedTabGroupPaths(groups, {ignoreStillOpen})`、`undismissLaunchPath(path, source)`；`closeTabGroup` 增 `dismissPaths` 选项（**在标签页移除之后**记名单）；`closeAllTabGroups`（含 closeWindow 分支）、`closeOtherTabGroups` 记名单；`closeTabsOnDrive` 传 `dismissPaths:false`；`openNewTabGroup` / `openNewTabGroupWithPaths` / `openPathInCurrentTab` / `openOrFocusTabGroup` 增 `source?: 'user'\|'launch'` 并解除记忆；`saveWorkspaces` 追加写新键；`loadWorkspaces` 读回；`loadWorkspacesFromBootstrap` 从**引导里已带的整份 JSON** 取（**不额外读盘**，保住启动快路径）；store 返回值新增 `dismissedLaunchPaths` |
| `src/composables/use-init.ts` | 新增 `getDismissedLaunchPaths()`、`getEffectiveLaunchCandidates()`、`hasEffectiveLaunchTargets()`；`openDirectoriesFromLaunchArgs(ctx, {respectDismissedPaths})` 在启动期过滤已解析目标；开标签传 `{ source: 'launch' }`；`applyStartupPage` 与 `persistLastRoute` 的判定改用 `hasEffectiveLaunchTargets`；两处启动调用点传 `{ respectDismissedPaths: true }` |
| `src/utils/__tests__/launch-dismissed.test.ts`（**新增**） | 7 个纯函数用例 |
| `src/stores/storage/__tests__/workspaces.test.ts` | 追加 `describe('workspaces 关闭记忆')`：关标签记名单 / 关重复标签不记 / 手动打开解除 |
| `src/composables/__tests__/use-init.test.ts` | 新增用例 `does not reopen a launch path the user already closed`；设备启动用例的断言跟进 `openOrFocusTabGroup(path, { source: 'launch' })` 新签名；新用例的 `get_app_dirs` mock 返回隔离目录 |

### 3.4 改码脚本（本机工作副本，可重放）

- `.superpowers/sdd/apply-launch-dismissed.mjs`（源码改动，已执行）
- `.superpowers/sdd/apply-launch-dismissed-tests.mjs`（测试改动，已执行）
- `.superpowers/sdd/fix-use-init-tests.mjs`（跟进新签名 + 消除后台任务噪声，已执行）
- 完整 diff 留证：`.superpowers/sdd/launch-dismissed.diff`

---

## 4. 中间文件清理（已执行）

### 4.1 删除方式

**全部走可恢复删除**（运行时受信任的 mavis-trash 启动器 → Windows 回收站），
一次 `rm -- "<绝对路径>" …` 顶层命令，**只删项目目录内**。

> ⚠️ 回收站在 **F:** 上 ⇒ 磁盘空间要**清空回收站**后才真正释放；
> 本轮实测 F: 可用空间已从 77.79 GB 回到 108.7 GB（说明被删的大件没有留在 F: 的回收站里），
> `F:\$Recycle.Bin` 现占 **31.4 GB**：其中最后一笔 4.5 GB 是本轮刚删的 `target/release` + `dist`（可恢复删除走回收站），
> 其余大部分是本轮之前用户自己删的东西。**清空回收站才会真正释放 F: 空间 ⇒ 属用户决定项，本轮未动。**

### 4.2 已删清单（项目目录内，全部可恢复）

**第一轮（打包前，约 35.3 GB）**

| 路径 | 体积 | 说明 |
| --- | --- | --- |
| `src-tauri/target/debug` | 33 393.8 MB | Rust debug 产物（`cargo build` 可再生） |
| `src-tauri/target/default-file-manager-launcher` | 296.1 MB | 独立 target 目录 |
| `extensions/kizemo.focus-sync/sidecar/target` | 818.0 MB | Focus Sync 侧车 Rust 产物 |
| `reports/clean-fixture-20261209` | 516.4 MB | 旧验收夹具（**git 未跟踪**） |
| `reports/pre-accept-fluxfile-20261209-145118` | 274.8 MB | 旧验收夹具（**git 未跟踪**） |
| `release/local-builds` | 181.3 MB | 发布脚本的中间副本 |
| `.superpowers/sdd/w19c` | 188.2 MB | 旧探针工作区（含 85 MB 旧 exe） |
| `.superpowers/sdd/nsis-full-new` / `nsis-full-old` / `nsis-scan-new` / `nsis-scan-old` | 88.8 + 87.9 + 88.8 + 87.9 MB | NSIS 扫描副本（各含一份 85 MB 的 fluxfile.exe） |
| `.superpowers/sdd/b72` | 45.4 MB | 批次 72 的旧安装包 |
| `.superpowers/sdd/afm-4.0.6-setup.exe` | 44.8 MB | 旧版本安装包 |

**第二轮（打包 + 真机验收完成后，约 4.6 GB）**

| 路径 | 体积 | 说明 |
| --- | --- | --- |
| `src-tauri/target/release` | 4 530.6 MB | Rust release 产物（`cargo build --release` 可再生）；**删前已确认新安装包已复制到 `release/local-builds/`**（47,523,078 B，两边大小与时间戳逐字一致） |
| `dist` | 40.5 MB | 前端构建产物（`npm run build` 可再生） |

**两轮合计约 39.9 GB。**

### 4.3 刻意保留（不要删）

| 路径 | 体积 | 保留理由 |
| --- | --- | --- |
| `node_modules` / `e2e-webdriver` | 374.6 + 116.2 MB | 继续开发要用 |
| `.git` | 417.7 MB | 历史 |
| `docs` / `src` | 75.0 + 45.8 MB | 源码与文档 |
| `release/FluxFile_5.0.0…5.1.2_x64-setup.exe` | 271.5 MB | 已发布版本的安装包，用户还要用 |
| `release/local-builds/FluxFile_5.1.2_x64-setup.exe` | 45.3 MB | **本轮修复后的新安装包**（`target/release` 已删，这一份是唯一副本） |
| `_acceptance` | 19.9 MB | 验收留证（体积小，留着） |
| `reports/` 里**被 git 跟踪**的 157 个文件 | 43.9 MB | 仓库内容，不能删 |
| `.superpowers/sdd` 里的**脚本**（`patch-*.mjs`、`*.ps1` 等） | 58.2 MB（含旧日志） | 探针脚本是「坑」的载体，下一批还要用 |

### 4.4 项目目录**以外**的候选（**本轮只列、未动**）

| 路径 | 体积 | 建议 |
| --- | --- | --- |
| `C:\Users\Duanyi\AppData\Roaming\com.sigma-file-manager.app` | 473.8 MB | **legacy 数据目录**（品牌更名前的），当前版本已停用；含 `user-workspaces.json` 旧布局与几十个 `*-backup`/`*.bak`/`*.userstate` 历史备份 ⇒ 可归档，但里面是用户历史数据，**由用户决定** |
| `C:\Users\Duanyi\AppData\Roaming\com.fluxfile.app` | 403.2 MB | **当前真实数据目录**（含 `user-data\`），**不能删** |
| `C:\Users\Duanyi\AppData\Local\com.fluxfile.app` | 142.3 MB | 日志 + 缓存（`logs\FluxFile.log` 2 MB 等），**不能删** |
| `D:\Program Files\FluxFile` | 88.9 MB | 已安装的程序本体，**不能删** |
| `F:\soft\00selfmade\_trash-2026-11-10` | 已不存在 | AGENTS.md 登记的旧回退副本，本轮实测已被清掉 |
| `F:\soft\00selfmade\filemanager\sigma-file-manager.pre-fluxfile` | 未测（外层目录） | 旧仓回退副本，AGENTS.md 说「待用户确认后可删」 |

---

## 5. README 渲染核对（已完成，结论：通过）

在 Edge 打开 `https://github.com/kizemo/FluxFile` 与 `.../blob/main/README.zh-CN.md`，用页面 DOM 实测：

| 检查项 | 英文 `README.md` | 中文 `README.zh-CN.md` |
| --- | --- | --- |
| H2 章节数 / 顺序 | 10 个，与本地文件**逐字一致** ⇒ 线上就是重构后的版本 | 10 个，与本地一致 |
| 对比章「FluxFile vs Sigma File Manager vs Windows 资源管理器」位置 | H2[1] | H2[1] |
| 版本升级章位置 | H2[5]「What's new in 3.8.0」 | H2[5]「3.8.0 新增了什么」 |
| **对比章在版本升级章之前**（AGENTS.md 硬规则） | ✅ | ✅ |
| 图片 | 16 张，**0 张破图** | 15 张，**0 张破图** |
| 表格 | 40 张（首表 21 行） | 39 张 |
| 代码块 | 1 | 1 |
| 英文版 CJK 字符 | 2 个（= 语言切换条里的「中文」，豁免） | — |

> 本地 `README.md` 与 `README.zh-CN.md` 的 H2 顺序完全一致 ⇒ 中英文两份是同步的。

---

## 6. 门禁与真机验收

| 项 | 状态 |
| --- | --- |
| `npm run ts`（vue-tsc） | ✅ 通过（第一轮就过） |
| `npm run lint:eslint:check` | ✅ 通过（第一轮 6 条 `@stylistic/object-curly-newline` 错误，`eslint --fix` 自动修好；第二轮又暴露 1 处单测断言未跟上新签名，已修） |
| `npm run test:unit:run` | 见下方「终值」 |
| 其余 verify（changelog / readme / changelog-language / commit-subject-language / sandbox / tokens / icons / sliders） | 由 `npm run check` 一条命令串跑 |
| 真机验收 | 见下方「终值」 |

> 终值（门禁 / 真机）在收口时由本文件末尾的「收口记录」补齐；
> 数字一律**盘上回读**，不从摘要抄。

---

## 7. 本轮踩到的坑（勿重试）

1. **本机 `rm` 在 PowerShell 里有两个解析**：`rm` 是 `Remove-Item` 的别名（永久删除，被安全策略拦），
   同时存在 Git 的 `rm.exe`。**要可恢复删除必须走顶层 `rm -- "<绝对路径>" …`**（运行时路由到 mavis-trash 启动器）。
2. **可恢复删除走 Windows 回收站** ⇒ 空间要清空回收站才真正释放；
   本轮 `src-tauri/target/debug`（33.4 GB）**第一次调用失败**、**第二次调用成功** ⇒ 这类大目录要重试一次。
3. **权限门禁会按命令文本判定**：我的排查命令里出现了 `Remove-Item` 字面量（来自 grep 模式），
   整条命令被直接拒掉并提示「不要用别的永久删除命令绕过」。⇒ **排查命令里也不要出现永久删除的字面量**。
4. **同一条 bash 里先 `Set-Location` 再写文件会被拒**（「write/delete targets cannot be verified safely after a command working directory change」）
   ⇒ 用 `git -C <root>` 与绝对路径，不要 `cd`。
5. **`npm run check` 单测约 5.8–8.5 分钟**（本次 Duration 348 s，4188 个用例）；
   只能用**同一个 task_id** 反复 `task_output` 看进度，前台等超过 60 s 会被转成新后台任务。
6. **单测日志里出现 `[init-trace] FAIL background:applyLaunchAtStartupPreference … isolatedRoot`**：
   这是**应用自己的初始化追踪**输出（`runInBackgroundWithTrace` 捕获后打日志），**不是 vitest 用例失败**；
   根因是测试里 `invoke('get_app_dirs')` 的 mock 返回 `null` ⇒ `(await getAppDirs()).isolatedRoot` 空指针。
   本轮给新增用例补了「隔离目录」返回值，消掉了自己引入的那一份；**其余同名噪声在旧用例里本来就有**（未改生产代码）。
7. **改了 `openOrFocusTabGroup` 的签名就会打破既有断言**：`toHaveBeenCalledWith(devicePath)` 与
   `toHaveBeenCalledWith(devicePath, { source: 'launch' })` **不匹配** ⇒ 改签名后必须回头扫断言。
8. **`src/utils/app-dirs.ts` 的 `getAppDirs()` 走 `invoke('get_app_dirs')`**，
   `appDirsPromise` 是模块级缓存 ⇒ 测试里第一次拿到的值会一直复用。
9. **PowerShell 的 `-not` 与 `-contains` 优先级**：`if (-not (Get-TabPaths $state) -contains $Path)`
   实际解析成 `(-not $paths) -contains $Path` ⇒ 「列表里已经没有该路径」永远判不出来（首轮误判 `STEP2_closed=False`）。
   正确写法：`if (-not ((Get-TabPaths $state) -contains $Path))`。
10. **验收的「写入→读取→断言」必须在 restore 备份之前做完**：本轮首轮脚本在结尾（已 restore）才读
    `dismissedLaunchPaths` ⇒ 读到原始文件 ⇒ 恒为 False，误判产品失败。
11. **后台跑 `powershell -File` 结束时可能报 `ResourceUnavailable … 0xE9`（设置控制台窗口标题失败）**：
    是后台 stdout 管道收尾的噪声，**与脚本自身判定无关**；以脚本自己打的 `VERDICT=` 行为准。
12. **可恢复删除走 Windows 回收站 ⇒ 「磁盘占用」会骗人**：`F:\$Recycle.Bin` 同步变大，
    真正释放空间要清空回收站（属用户决定项）；统计磁盘时同时看 `DriveInfo.AvailableFreeSpace` 与回收站体积。

---

## 8. 收口记录

### 8.1 门禁终值（盘上回读，`.superpowers/sdd/gate-check.log`）

| 项 | 终值 |
| --- | --- |
| `npm run check` 总退出码 | `CHECK_EXIT=0`（全绿） |
| `npm run ts`（vue-tsc） | 通过，无 error |
| `npm run lint:eslint:check` | 通过，`ESLINT_EXIT=0`（第一轮 6 条 `@stylistic/object-curly-newline` 已由 `eslint --fix` 自动修好） |
| `npm run test:unit:run` | `Test Files 385 passed (385)`、`Tests 4188 passed (4188)`、`Duration 274.72s` |
| `npm run verify:readme` | OK（README 语言切换条之外无中文） |
| `npm run verify-changelog` | OK（CHANGELOG 覆盖当前版本 5.1.2，条目顺序正确） |
| 其余 verify（changelog-language / commit-subject-language / sandbox / tokens / icons / sliders） | 由同一条 `npm run check` 串跑通过 |

> 单元测试全绿数来自门禁日志盘上回读，非摘要转抄。

### 8.2 打包与真机验收终值

| 项 | 终值 |
| --- | --- |
| `scripts/build-release.cmd` | `BUILD_EXIT=0`（构建日志 `reports/build-guarded.log`） |
| 新安装包 | `src-tauri/target/release/bundle/nsis/FluxFile_5.1.2_x64-setup.exe`（47,523,078 B） |
| 发布落点 | `release/local-builds/FluxFile_5.1.2_x64-setup.exe`（`release/` 根目录同名文件是**已发布资产**，发布脚本按设计不覆盖） |
| 真机验收 | `.superpowers/sdd/verify-launch-dismissed.ps1` → **`VERDICT=PASS`** |
| 验收三步 | STEP1 启动参数开出的标签出现 = True；STEP2 Ctrl+W 关掉后 `dismissedLaunchPaths` 记入 `c:/users/duanyi/fluxfile-verify-launch` = True；STEP3 **同参数重启后标签未复现** = False（reopened=False） |
| 验收后真实数据 | 已还原为备份原件（2,023 B），顺序为「先杀进程 → 再 restore」 |

验收脚本本身踩过两个判定 bug（**已在脚本里修好并重跑**才拿到上面的干净结论）：

1. `if (-not (Get-TabPaths $state) -contains $Path)` —— PowerShell 优先级问题，实际解析成
   `(-not $paths) -contains $Path` ⇒ 「标签已消失」永远判不出来（首轮误报 `STEP2_closed=False`）。
2. 「关闭记忆是否命中夹具」原本在**还原备份之后**才读状态文件，读到的是原始文件 ⇒ 恒为 False（首轮误报 False）。

> 首轮这两处都是**脚本误判，不是产品缺陷**：首轮日志里 `dismissedLaunchPaths` 已经写入夹具路径、
> STEP3 也已经是 `reopened=False` ⇒ 产品行为当时就是对的。

### 8.3 清理终值（盘上回读）

| 项 | 终值 |
| --- | --- |
| 项目目录总体积 | **1.64 GB**（本轮开始时约 42 GB） |
| 第一轮已删 | 约 35.3 GB（清单见 §4.2） |
| 第二轮已删 | 约 4.6 GB（`src-tauri/target/release` 4 530.6 MB + `dist` 40.5 MB） |
| F: 可用空间 | **108.46 GB**（本轮开始时 77.79 GB） |
| C: / D: 可用空间 | 71.03 GB / 929.78 GB |
| `F:\$Recycle.Bin` | **31.4 GB**（最后一笔 4.5 GB 仍在回收站；**清空回收站才会真正释放 F: 空间** ⇒ 属用户决定项，本轮未动） |
| 项目内最大剩余 | `release` 498.1 MB / `.git` 417.7 MB / `node_modules` 374.6 MB / `e2e-webdriver` 116.2 MB |
| 清理后自检 | `npm run ts` 复跑通过（vue-tsc 无 error，退出码 0）⇒ 清理未影响继续开发 |

> 体积/空间数字全部盘上回读（`Get-ChildItem` 统计 + `[System.IO.DriveInfo]`），不从摘要抄。

### 8.4 本轮未做 / 留给用户裁决

- **代码改动尚未提交**（工作区有 7 个改动文件 + 本 handoff 新文件；`git status` 见 §5 之外的当前状态）——
  AGENTS 要求提交标题用英文，`npm run verify:commit-subject-language` 已在门禁中通过。
- **项目目录以外**的候选一律只列未动，清单与建议见 **§4.4**：
  `C:\Users\Duanyi\AppData\Roaming\com.sigma-file-manager.app`（473.8 MB，legacy 数据目录，含历史备份）、
  `F:\soft\00selfmade\filemanager\sigma-file-manager.pre-fluxfile`（旧仓回退副本）、
  `F:\$Recycle.Bin`（31.4 GB，清空才能释放 F: 空间）。
- **本轮修复尚未提交、尚未发布**；新安装包在 `release/local-builds/FluxFile_5.1.2_x64-setup.exe`，
  安装到本机即可复现「关掉的标签不再回来」。
