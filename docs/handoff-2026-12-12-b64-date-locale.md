# 批次 64 handoff —— 非中文界面下文件列表时间列显示中文月日（根因坐实并修复，已真机判别性复验）

> 本文件是本批次的完整交接正文：背景、目标、根因、修复、验证数字、未做项、下一棒落点、证据路径、本轮踩到的坑。
> 新会话请先读 `F:\soft\00selfmade\FluxFile\AGENTS.md`，再读本文件，最后读 `F:\soft\00selfmade\FluxFile\docs\open-items-2026-11-24.md` 的 §0 / §2 / §4 与 §「变更记录」最后一行。
> **不要**去读 `maintenance\task-state\LATEST.md`（那是别的项目的卡）。

---

## 一、一句话结论

英文界面下文件列表的「修改时间 / 创建时间」两列显示中文月日，**根因是日期格式化的语言取自 `navigator.language`（跟操作系统走，本机 `zh-CN`）而不是界面语言**；已改为「语言永远跟界面语言走，自动检测只在同一门语言内借用系统区域变体」，单测 +4 条判别性用例全绿，release 真机判别性对照（旧 exe 出中文月日 / 新 exe 出 `Mar 26, 2026, 17:25`）通过，真实用户数据已逐字节恢复。

---

## 二、背景与目标

- 用户报障（2026-12-12）：**在非中文界面下，导航器中目录的文件列表，「文件建立时间」与「修改时间」两列显示的是中文月日**，要求改为「对应语言格式」或「标准的 yyyy-mm-dd hh:mm 格式」。
- 批次 63（删除 10 万条目目录时界面「无响应」+ 原生框「界面渲染进程已崩溃」）的代码改动**尚未提交、未推送、未发版**；本批次是在同一工作树上叠加的一次**前端**修复，两批改动仍混在一起未入库。
- 本机真实环境：OS locale = `zh-CN`（`Get-Culture` / `Get-UICulture` / `CurrentCulture` 三项一致），而应用界面语言用户设为 `en` ⇒ 这是「英文界面 + 中文系统」这一最容易复现的组合。

---

## 三、根因（链路完整，已坐实）

1. `src/utils/date-time.ts` 的 `resolveFormattingLocale(options, appLocale)`：**旧实现**在 `options.autoDetectRegionalFormat` 为真时**直接返回 `navigator.language`**，完全不参考界面语言；为假时才去读 `options.regionalFormat.code`。
2. `dateTime.autoDetectRegionalFormat` 的**默认值是 `true`**（`src/stores/storage/user-settings.ts` 的 `DEFAULT_USER_SETTINGS`）。
3. WebView2 的语言跟**操作系统**走：本机 OS locale = `zh-CN`，真机实测 FluxFile 的 WebView2 子进程命令行带 `--lang=zh-CN` ⇒ `navigator.language === 'zh-CN'`。
4. 用户装机的 `%APPDATA%\com.fluxfile.app\user-data\user-settings.json`：`language.locale = "en"`，且**没有 `dateTime` 键**（顶层只有 `dateTime.showRelativeDates` / `dateTime.showRelativeModifiedInFileList`）⇒ 走默认值 ⇒ 自动检测开启 ⇒ `Intl.DateTimeFormat('zh-CN')` ⇒ 英文界面里出现「2026年3月26日 17:25」。
5. 消费链：
   - 文件列表：`src/modules/navigator/components/file-browser/file-browser-list-view.vue` 的 `getDateDisplay()` → `src/utils/relative-date-display.ts` 的 `formatAbsoluteDateDisplay` / `formatRelativeDateDisplay` → `formatDateTimeDisplay` → `resolveFormattingLocale`；
   - 信息面板：`src/modules/navigator/components/info-panel/info-panel-properties.vue` 的 `formatPropertyDate()` 同源 ⇒ 两处一起坏。

### 判别原则（本轮的关键裁决）

**「自动检测区域格式」承诺的是「区域」（日期先后顺序、12/24 小时制），不是「语言」。**
所以正确口径是：**日期的语言永远跟界面语言走**；自动检测只负责在**同一门语言内**借用系统的区域变体（`en-US` 与 `en-GB` 的先后顺序差别必须保留，否则这个设置就白设了）。系统语言与界面语言**不同族**时（界面英文、系统中文）⇒ 直接用界面语言。

---

## 四、修复（4 个文件，前端改动）

| 文件 | 改动 |
| --- | --- |
| `src/utils/date-time.ts` | 新增纯函数 `baseLanguage(tag)`（`zh-CN`→`zh`、`en-GB`→`en`）；重写 `resolveFormattingLocale()`：`uiTag = toIntlLocale(appLocale)` 为基准 → 自动检测开启时，若 `baseLanguage(detected) === baseLanguage(uiTag)` 则用系统标签（保住区域差异），否则用 `uiTag`；自动检测关闭时优先 `regionalFormat.code`，为空串则回落 `uiTag` |
| `src/stores/storage/user-settings.ts` | `DEFAULT_USER_SETTINGS.dateTime.regionalFormat` 由 `{code:'en', name:'English'}` 改为 **`{code:'', name:''}`** —— 含义是「没指定」而不是「指定成英文」；否则中文界面关掉自动检测后会变成英文日期，只是把同一个毛病掉了个头。**存量装机不受影响**：该项只有用户手动选过才会落盘 |
| `src/modules/settings/ui/categories/general/date-time.vue` | `selectedRegionalLanguage` 的 getter 改为 `regionalFormat.code \|\| locale.value`（空值时回显当前界面语言） |
| `src/utils/__tests__/date-time.test.ts` | 新增 **4 条判别性用例**；import 由 `{ describe, expect, it }` 补成 `{ afterEach, describe, expect, it }`（`afterEach` 缺失会报 `afterEach is not defined`） |

**刻意不动**：`src/stores/runtime/view-filter.ts` —— 它的日期 `processing` 走 dayjs 且默认 locale 为 `'en'`，且仅在 `isDeepProperty` 为真时才被调用，而日期属性没有该标记 ⇒ 非用户可见路径。

---

## 五、验证（数字均为盘上回读）

### 1. 判别性直算（node）

```
OLD(navigator.language=zh-CN): 2026年3月26日 17:25
NEW(ui=en, detected=zh-CN)  : Mar 26, 2026, 17:25
NEW(ui=ch, detected=zh-CN)  : 2026年3月26日 17:25
```

### 2. 单测

`npx vitest run src/utils/__tests__/date-time.test.ts src/utils/__tests__/relative-date-display.test.ts` → **Test Files 2 passed (2) / Tests 27 passed (27)**，Duration 3.29 s。
（注意：本机 vitest 4.1.10 **没有 `basic` reporter**，`--reporter=basic` 会报 `Failed to load custom Reporter`，用默认 reporter。）

### 3. 门禁

`npm run check`（一条命令跑完 ts + eslint + stylelint + 单测 + changelog/readme/语言/提交标题/sandbox/tokens/icons/sliders）。
- 第一趟：`.superpowers/sdd/w19c/check-b64.log` —— 14 个 section 全部执行完毕，vitest 第一趟 **Tests 4144 passed (4144)**（批次 63 的 4140 + 本轮 4），Duration 347.11 s，日志内 **0 条 ERROR / failed**。
- 第二趟（补跑、带**进程退出码**）：`.superpowers/sdd/w19c/check-b65.log` → **`CHECK_EXIT=0`**（ts + eslint + stylelint + 单测 + changelog/readme/语言/提交标题/sandbox/tokens/icons/sliders 全链跑完，日志内 0 条 ERROR / failed）。

### 4. release 打包

`.superpowers/sdd/build-fb4.cmd`（纯 ASCII、锁 1.90 工具链、内部 `> logfile 2>&1`）→ **BUILD_EXIT=0**（第一次跑失败见 §八坑 1）。
- `src-tauri/target/release/fluxfile.exe` **89,792,000 B**，SHA256 `CA4D1B699DBA2A8C3F591E398C2261ACF9DD3A57AA3A20E016800B4C28FC22A6`（mtime 2026-12-12 14:56:42）
- `src-tauri/target/release/bundle/nsis/FluxFile_5.0.1_x64-setup.exe` **47,562,571 B**（14:5x）
- 打包日志：`F:\soft\00selfmade\FluxFile\reports\build-guarded.log`
- `release/` 下另有两份 `local-builds\FluxFile_5.0.0/5.0.1_x64-setup.exe`（脚本只复制、不上传）

### 5. 真机判别性对照（本轮最硬的证据）

- 装置：`.superpowers/sdd/w19c/probe-date-ui.ps1`（自带「按 CIM 进程名清场 → 起应用 → 等夹具行 → 截图 → 导 UIA 名字 → 再清场」）。
- 夹具：`C:\Users\Duanyi\afm-date-fixture`，三个文件，时间戳**故意都放成过去**（相对时间不生效，强制走绝对日期）：
  - `dateprobe-a.txt` 创建/修改 = **2026-03-26 17:25**
  - `dateprobe-b.txt` = **2025-11-05 09:08**
  - `dateprobe-c.txt` = **2026-12-01 08:00**
- 界面：英文（`language.locale = "en"`），列表布局，关闭相对时间（`dateTime.showRelativeDates=false` / `dateTime.showRelativeModifiedInFileList=false`），当前标签页指向夹具目录。
- **坏样本 = 批次 63 的旧 exe**（`.superpowers/sdd/w19c/fluxfile-old.exe`，89,792,000 B，SHA256 `A2F2C6D6…`，含旧日期代码）：
  ```
  dateprobe-a.txt — 23 B 2026年3月26日 17:25 2026年3月26日 17:25   ← CJK=True
  dateprobe-b.txt — 23 B 2025年11月5日 09:08 2025年11月5日 09:08
  dateprobe-c.txt — 23 B 2026年12月1日 08:00 2026年12月1日 08:00
  ```
- **好样本 = 本次新产物**：
  ```
  dateprobe-a.txt — 23 B Mar 26, 2026, 17:25 Mar 26, 2026, 17:25   ← CJK=False
  dateprobe-b.txt — 23 B Nov 5, 2025, 09:08 Nov 5, 2025, 09:08
  dateprobe-c.txt — 23 B Dec 1, 2026, 08:00 Dec 1, 2026, 08:00
  ```
  截图：`.superpowers/sdd/w19c/dateaccept/new-printwindow.png` —— 英文界面，MODIFIED / CREATED 两列为 `Mar 26, 2026, 17:25` 等；右侧信息面板 `MODIFIED CONTENTS` / `CREATED` 同样为英文日期。
- ⇒ **同一界面语言、同一份设置、同一夹具，只换二进制 ⇒ 结果相反 ⇒ 判据有鉴别力。**

### 6. 真实用户数据的备份与恢复

- 真实数据：`%APPDATA%\com.fluxfile.app\user-data\user-settings.json`、同目录 `user-workspaces.json`。
- 备份目录：`.superpowers/sdd/w19c/datesave/`（seed 时建立，**不覆盖旧备份**）。
- 恢复后**逐字节核对**：`user-settings.json` 8,705 B、`user-workspaces.json` 1,436 B，两者 sha256 与备份**完全一致**；标签页回到原来的四个目录（`F:/soft/00selfmade`、`E:/Users/Duanyi/.claude`、`.../w19c`、`.../gh-diag`），`language.locale` 仍为 `en`，`dateTime.showRelativeDates` 仍为 `true`。
- 顺序遵守铁律：**先确认无 fluxfile 进程 → 再 restore**。

---

## 六、未做 / 未验证（诚实边界）

1. **未提交、未推送、未发版、未升版本号、未动 CHANGELOG**（沿用前几轮约定）。HEAD 仍是 `b6f49440`，工作树累计 **34 个文件有改动**（含批次 63 的 Rust 改动 + 本轮 4 个前端文件），是否入库待用户裁决。
2. **release 产物下 `SFM_E2E_DATA_DIR` 不生效**（`src-tauri/src/app_dirs.rs` 的隔离覆盖是 `#[cfg(debug_assertions)]`）⇒ 本轮验收走「备份 → 灌夹具 → 验收 → 恢复」，没有用隔离目录。
3. **屏幕 DC 实拍失败**：本机窗口 rect 为 `-12,-12 3864x2100`，`CopyFromScreen` 抛「句柄无效」⇒ 只拿到 `PrintWindow` 截图（overlay 层不渲染，但本例看的是列表正文，不影响结论）。
4. **桌面名检查返回空**（`GetUserObjectInformationW(UOI_NAME)` 未取到名字，len=0）⇒ 「不在影刀虚拟桌面」这条约束本轮**没有拿到机器判据**；不过截图内容是本应用窗口，未见 RPA 画面，判断不构成影响，但**别把它当成已验证项**。
5. **只验了英文界面 + `en` 区域**；`en-US` / `en-GB` 的先后顺序差异由单测覆盖，未在真机上分别验证。
6. 批次 63 §八 其余项仍未做（见 §七）。

---

## 七、下一棒可直接接手的落点

### A. 批次 63 §八 缺口 3（挂起，优先级最高）

**问题**：`scan_webview_processes()` / `collect_webview_pids()`（`src-tauri/src/webview_guard.rs:259` / `:211`）在**实例重启后认不出自己的 webview2 后代** ⇒ 日志 `browser_alive=false` ⇒ `BrowserProcessGone` 崩溃检测通道整体失效。

**已坐实的事实**：
- 全历史仅 **15 条** `browser_alive=false`，集中在 **2026-12-12 04:00:08–04:08:27（7 条）** 与 **04:18:58–04:27:35（8 条）**；其余 2,170 条为 true。
- 第二组 8 条 false **紧跟在 04:15:05 / 04:16:30（true）之后** ⇒ 与**第三轮实例重启时刻**重合。
- **启动初期 tick=30 就已经 false** ⇒ 新实例一开始就认不出自己的 webview2 后代，而非运行中漂移。
- **「WebView2 浏览器进程复用导致父链断裂」这一假设已被证伪**：两轮探针（`.superpowers/sdd/w19c/probe-webview-tree.ps1`，产物 `probe-webview-tree.txt`）的父进程链都正常，`browser_alive=true`。
- 日志时间戳是 **UTC**，本地时间 = UTC+8（按本地时间过滤会捞到别的日期的行）。

**下一步**：先构造「启动后第一轮 tick 就认不出自己 webview2 后代」的场景（例：同窗口内先跑过另一个实例 / 残留 webview2 占用），坐实机制后再改 `collect_webview_pids`。
**判据**：重启实例后 `scan_webview_processes()` 仍能认出自己的 webview2 后代。
**警告**：不要依据「浏览器进程复用」假设直接改代码 —— 该假设已证伪。

### B. 批次 63 §八 其余项

- 拿「旧 60 s 阈值确实会误判」的判别性证据（本轮两轮真机心跳最大断流仅 3,948 ms，**未越过旧阈值** ⇒ 不构成判别性证据；判别性证据目前来自事故日志的 174,293 ms + Rust 单测）。
- 用 `make-fixture.ps1` 重建同形夹具复跑 `accept-del-hang-v4.ps1`，复验用户自己的那两个目录。
- §八 缺口 4：第三轮应用 12:27:41 被外部强杀，**未定性**。

### C. 入库决策

- 工作树累计 34 个文件改动（批次 63 Rust + 本轮前端），**待用户裁决是否 commit / push / 发版**。

---

## 八、本轮踩到的坑（别重试）

1. **release 打包第一次失败**：cargo 编译成功，但替换 `target\release\fluxfile.exe` 时报 `failed to remove file … 拒绝访问 (os error 5)` —— 根因是**上一轮遗留的 fluxfile 实例仍占着该 exe**（`Get-Process` 里还挂着一个 `HasExited=True` 的僵尸进程）。⇒ 打包前必须先杀掉所有 `fluxfile*` 实例并确认 `EXE_LOCK=FREE`（用 `File.Open(exe,'Open','ReadWrite','None')` 试锁）。
2. **单实例守卫是「真机验收的头号杀手」**：只要还有一个 fluxfile 实例活着，**后续每个实例都会秒退**（单实例插件让它把窗口让给已有实例然后退出）。表现为「窗口找得到、UIA 里 0 个按钮、应用日志一行不出」。本轮因此空转了 4 轮（551968 / 584160 / 603456 / 626516 四个 pid 全部秒退），真凶是首轮遗留的 `fluxfile-old.exe` pid 550448。
   ⇒ **装置必须以「按 CIM 进程名 `Name LIKE 'fluxfile%'` 清场」开头和结尾**，并且 `FindAppWindow` 要用 `GetWindowThreadProcessId` 校验**窗口属主进程仍存活且名字是 fluxfile\***，否则会拿到僵尸 hwnd（`FromHandle` 抛「无法识别的错误」）。
3. **不要用 `Stop-Process` 批量杀 `msedgewebview2`**：那会把应用自己的 webview 打死，看门狗随即报「the WebView2 browser process is gone; every webview of this app is dead」，应用直接废掉（本轮 14:56:16 的一次误杀造成 14:56:20 的 `WebView2 child process(es) vanished` + 14:56:22 的 wry 错误 0x8007139F）。要杀就按命令行里含 `fluxfile` / `com.fluxfile.app` 精确过滤。
4. **WebView2 profile 被强杀搞坏时，应用会起窗口但内容区全空**：本轮把 `%LOCALAPPDATA%\com.fluxfile.app\EBWebView` 整体改名备份为 `EBWebView.bak-20261212` 后重建（现役目录是新建的，旧的留在 `.bak-20261212`，**可随时删**）。
5. **node 脚本里 `raw.length` 是字符数不是字节数**：中文文件上 `Buffer.byteLength(raw,'utf8')` 才是字节数（8,705 B 的设置文件 `raw.length` 只有 8,389）。本轮一度因此误判「恢复没生效」。
6. `npx vitest --reporter=basic` 在本机 vitest 4.1.10 **不存在**（报 `Failed to load custom Reporter`），用默认 reporter。
7. `cd /d` 是 cmd 语法，本会话 pwsh 下会报 `Set-Location: 找不到接受自变量`；`.cmd` 脚本自己切目录，调用时别加 `cd /d`。
8. `bash` 工具在 `cd` 之后又挂 `*>` 重定向会被硬安全策略拦（"write/delete targets cannot be verified safely after a command working directory change"）⇒ 用绝对路径 + 不改工作目录，或用 `Start-Process -WorkingDirectory`。
9. 应用日志 `%LOCALAPPDATA%\com.fluxfile.app\logs\FluxFile.log` 的时间戳是 **UTC**；`startup-probe.log` 里的 `setup_handler: entered` 行可以判断实例走到了哪一步（秒退的实例只到 `run: builder built, entering .run()`）。
10. 本机 `~/.cargo/bin` 没有 `cargo.exe` shim ⇒ `npm run tauri:build` 直连会死，必须走 `.superpowers/sdd/build-fb4.cmd`（纯 ASCII、锁 1.90 工具链、预检标准库残缺、内部重定向日志，**不要挂 stdout 管道**）。

---

## 九、证据路径（全部在 `F:\soft\00selfmade\FluxFile` 内）

| 用途 | 路径 |
| --- | --- |
| 本棒 handoff | `docs/handoff-2026-12-12-b64-date-locale.md` |
| 唯一权威台账 | `docs/open-items-2026-11-24.md`（§0 最近更新 / §2 OPEN / §「变更记录」最后一行） |
| 上一棒 handoff | `docs/handoff-2026-12-12-b63-delete-100k-ui-hang.md` |
| 日期格式化（主修复文件） | `src/utils/date-time.ts` |
| 相对日期显示 | `src/utils/relative-date-display.ts` |
| 日期单测 | `src/utils/__tests__/date-time.test.ts`、`src/utils/__tests__/relative-date-display.test.ts` |
| 设置默认值 | `src/stores/storage/user-settings.ts` |
| 设置页日期时间 UI | `src/modules/settings/ui/categories/general/date-time.vue` |
| 文件列表时间列 | `src/modules/navigator/components/file-browser/file-browser-list-view.vue` |
| 信息面板属性 | `src/modules/navigator/components/info-panel/info-panel-properties.vue` |
| 真机探针 | `.superpowers/sdd/w19c/probe-date-ui.ps1` |
| 夹具灌入/恢复 | `.superpowers/sdd/w19c/date-seed.cjs`（`seed` / `restore` / `inspect`） |
| 真机报告 | `.superpowers/sdd/w19c/dateaccept/new-report.txt`、`old-report.txt`、`new-buttons.txt`、`old-buttons.txt` |
| 真机截图 | `.superpowers/sdd/w19c/dateaccept/new-printwindow.png`、`old-printwindow.png` |
| 门禁日志 | `.superpowers/sdd/w19c/check-b64.log`、`check-b65.log` |
| 打包日志 | `reports/build-guarded.log`、`.superpowers/sdd/w19c/build-b65-console.txt` |
| 坏样本旧 exe | `.superpowers/sdd/w19c/fluxfile-old.exe`（89,792,000 B，SHA256 `A2F2C6D6…`） |
| 好样本新 exe | `src-tauri/target/release/fluxfile.exe`（89,792,000 B，SHA256 `CA4D1B69…`） |
| 数据备份 | `.superpowers/sdd/w19c/datesave/`（`user-settings.json` 8,705 B、`user-workspaces.json` 1,436 B） |
| 夹具目录 | `C:\Users\Duanyi\afm-date-fixture`（自造，可删） |
| WebView2 profile 旧档 | `%LOCALAPPDATA%\com.fluxfile.app\EBWebView.bak-20261212`（可删） |
| 应用日志 | `%LOCALAPPDATA%\com.fluxfile.app\logs\FluxFile.log`（**UTC**）、`startup-probe.log` |
