# 交接：W-23 真机视觉层解锁（把 msedgedriver 的调试端口参数转交给 WebView2）

> 本文是 2026-12-11 这一轮的交接。上一轮见 `docs/handoff-2026-12-11-install-log-timeout-and-winget-asset-audit.md`（§5 门禁轨迹 / §6 未做边界 / §7 下一轮待办 / §8 坑 / §9 证据路径）。
> 台账：`docs/open-items-2026-11-24.md`（§4 待办表 W-1…W-29，§7 证据路径，§变更记录每行单行）。

## 1. 背景与目标

台账高优先项 **W-23**：「WebDriver 真机视觉层在 Windows 上无法建立会话」。
本轮目标有二：

1. **把 W-23 从「源码级推断」推进到「源码 + 现场 + 驱动二进制」三向坐实**，让根因不再有第二种解释；
2. **实施修复**，让 `npm run test:e2e:webdriver` 这条真机视觉层通道真正可用（这是本项目后续所有「界面级像素 / 键盘」验收的唯一合法通道，W-19 也卡在同一件事上）。

范围限定：本轮**不提交、不推送、不发版、不升版本号、不动 `CHANGELOG.md`、不改 winget 清单、不改 `vitest.config.ts`、不放宽任何断言**（git 写操作是本项目的人工检查点）。

## 2. 结论速览

**W-23 已从「会话根本建不起来」推进到「会话可建立、真机视觉层开箱可用」，e2e 通道 7/7 全绿。**

- **根因（源码 + 现场 + 驱动二进制，三向坐实）**：`wry-0.57.0/src/webview2/mod.rs:333` **无条件**调用 `options.set_additional_browser_arguments(...)`（`:300` 先用 wry 默认值填充）；而 WebView2 只在**未**显式设置 `CoreWebView2EnvironmentOptions.AdditionalBrowserArguments` 时才读 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` ⇒ **该环境变量在 wry 上永远不生效** ⇒ WebView2 从不打开 `--remote-debugging-port` ⇒ 用户数据目录里永远没有 `DevToolsActivePort` 文件 ⇒ msedgedriver（该二进制里 `debuggingAddress` **0 命中**，只认 `DevToolsActivePort`）建不出会话，报 `session not created: DevToolsActivePort file doesn't exist`。
- **修复**：新增 `forward_webview2_browser_args()`，在 `#[cfg(debug_assertions)]` 下读 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` 并并进**每个**窗口的 `additional_browser_args`（wry 默认参数 `--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required` 原样保留）；`#[cfg(not(debug_assertions))]` 下编译为空操作 ⇒ **release 包既不开调试端口、也不被本地进程接管**。
- **硬证据**：手动带 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9334` 启动 debug 二进制 ⇒ CDP 端口打开、页面 `TITLE=[FluxFile] URL=[http://tauri.localhost/navigator]`。
- **e2e 复跑结果：7 个 spec 全 PASS**（`Spec Files 7 passed, 7 total`）——会话可建立、页面可交互、截图可抓（`FRAME_OK w=2208 h=1200 desktop=Default`）、5 个主题的像素与颜色门禁全绿（`COLOR_SHIFT shift=0 ratio=0` × 5）。**关键前提**：这一轮复跑**不带** `AFM_VISUAL_UPDATE` ⇒ 走的是真比对路径，不是「复制即过」。
- **视觉基线的那次红是「基线过期」，不是 UI 回归**：存量 5 张基线是 2026-12-08 16:21（更名前）拍的；像素级定位证明差异 **100% 落在首页横幅**（FF 图标 + 品牌名 + 仓库链接 `github.com/kizemo/fluxfile`），其余区域零差异（详见 §5.4）。已用 `AFM_VISUAL_UPDATE=1` 重取基线，并在不带该变量的复跑中确认像素门禁转绿。
- **通道打通过程中另坐实三个测试资产缺陷**（均在 `e2e-webdriver/test/` 层，**不是产品缺陷**）：① `helpers/print-window.ps1` 找的是更名前的进程名 `alpha-file-manager`；② `browser.url('/home')` 是整文档导航，而 Tauri 生产模式只提供 `index.html`、`tauri-utils-2.10.0/src/assets.rs` 的 `EmbeddedAssets::get` **没有 index.html 回退** ⇒ 深路径必然 404；③ `Process.MainWindowHandle` 会落到 15×15 的托盘窗。三处已改：`navigateInApp()` 走 `history.pushState` + `popstate` 做 **SPA 内路由切换**（断言不变）、截图 helper 改为 `EnumWindows` + class `Tauri Window` + 可见 + 面积最大。
- **另一个必须记住的构建前提**：`tauri-2.13.0/build.rs:258-265` 决定 dev/prod 的是 **`custom-protocol` cargo feature** ⇒ plain `cargo build` 产出的是 dev 模式二进制（加载 `devUrl` 空白页）⇒ e2e 必须用 `--features tauri/custom-protocol` 构建。

## 3. W-23 复现（现场取证）

### 3.1 失败形态

后台跑 `npm run test:e2e:webdriver:skip-build`，日志 `F:\soft\00selfmade\FluxFile\.superpowers\sdd\wdio-w23-20261211.log`：
worker 0-0 的 `home-page-content.e2e.js` 以 1 retries 失败，错误原文：

```
session not created: DevToolsActivePort file doesn't exist when running "http://127.0.0.1:4444/session" with method "POST"
```

三个 worker 的失败完全同构（同一条错误、同一阶段），据此提前终止剩余 5 个 spec（避免把同构失败重复烧 8 次）。
残留进程（`fluxfile` / `msedgedriver` / `tauri-driver`）已全部清理，4444 / 4445 端口已释放。

### 3.2 现场：端口与参数都没出现

- 本次运行数据目录 `C:\Users\Duanyi\AppData\Local\Temp\sfm-e2e-20261211011028-0b874f8e` 下**没有** `DevToolsActivePort` 文件；
- 本次运行的 `msedgewebview2.exe` 命令行只有 `--embedded-browser-webview=1 --webview-exe-name=fluxfile.exe …`，**没有** `--remote-debugging-port`。

⇒ 调试端口自始至终没被打开过，不是「端口开了但 msedgedriver 找不到」。

### 3.3 驱动侧：msedgedriver 靠什么找端口

对 `e2e-webdriver/.drivers/msedgedriver.exe` 做字节串扫描（ASCII + UTF-16 双口径）：

| 字符串 | ASCII 命中 | UTF-16 命中 |
| --- | --- | --- |
| `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` | 1 | 1 |
| `remote-debugging-port` | 5 | 0 |
| `DevToolsActivePort` | 1 | 1 |
| `webviewOptions` | 1 | 0 |
| `userDataFolder` | 1 | 0 |
| `WEBVIEW2_USER_DATA_FOLDER` | 0 | 1 |
| `webview2` | 1 | 0 |
| `debuggingAddress` | **0** | **0** |

⇒ msedgedriver 的定位方式是**读用户数据目录里的 `DevToolsActivePort` 文件**；它**不支持** `debuggingAddress`。
⇒ 它确实会设置 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`（内含 `--remote-debugging-port=…`），但指望应用把这个环境变量交给 WebView2。

## 4. 根因（三向坐实）

### 4.1 源码侧：wry 0.57.0 无条件设置 `AdditionalBrowserArguments`

`wry-0.57.0/src/webview2/mod.rs`：

- `:300` `pl_attrs.additional_browser_args.unwrap_or_else(|| { default_args = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection"; … })`
- `:333` **无条件** `options.set_additional_browser_arguments(additional_browser_args)`

WebView2 只在**没有**显式设置 `CoreWebView2EnvironmentOptions.AdditionalBrowserArguments` 时才读 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`。
wry 永远显式设置 ⇒ **这个环境变量在 wry 0.57.0 上永远不生效**。
佐证：`wry-0.57.0` 与 `tauri-runtime-wry-2.13.0` 两个 crate 全量 grep `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` / `remote-debugging-port` = **0 命中**。

### 4.2 链路侧：配置字段本身是通的

- `tauri-runtime-2.12.0/src/webview.rs:455` `impl From<&WindowConfig> for WebviewAttributes` → `:492-493` 把 `config.additional_browser_args` 搬进 builder（字段声明在 `:358`，setter 在 `:661`）；
- `tauri-2.13.0/src/webview/mod.rs:533` `webview_attributes: WebviewAttributes::from(&config)`；
- `tauri-runtime-wry-2.13.0/src/lib.rs:5302-5303` 下传 wry；
- `tauri-utils-2.10.0/src/config.rs:2137` `pub additional_browser_args: Option<String>`（`WindowConfig`，`:1947` `rename_all = "camelCase"` ⇒ JSON 键 `additionalBrowserArgs`）；
- `tauri-2.13.0/src/lib.rs:440` `pub fn config_mut(&mut self) -> &mut Config`（位于 `:413 impl<R: Runtime> Context<R>` 内，**公开**）。

⇒ 能力齐全，缺的只是「把环境变量里的参数搬进这个字段」这一步。

### 4.3 排除掉的三个候选解释

| 候选 | 排除依据 |
| --- | --- |
| orphan cleanup 把 WebView2 进程提前杀了 | 清理逻辑确实执行，但打印 `killed 0` |
| 单实例锁把应用顶掉 | 应用已启动并打出启动日志 |
| 4444 端口没通 | tauri-driver 收到了请求并转发给 msedgedriver，报错就是 msedgedriver 发的 |

### 4.4 已放弃的两条替代路径（不要重试）

1. **靠 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` 直接生效** —— wry 0.57.0 不读、且无条件设置 `AdditionalBrowserArguments` 使 WebView2 忽略该 env var（见 4.1）。
2. **走 `tauri.conf.json` 的 `additionalBrowserArgs` + CLI `--config` 合并** —— 需要构建期注入，会波及 release 语义；且 `--config` 对 `app.windows` **数组**的按 label 合并语义未验证。

第三条放弃的是「用 `Context::config_mut()` 改内存配置」这条 —— 能力上可行，但它会让**正式包**也带调试端口；本轮改成在 debug 构建下才读环境变量，release 零影响。

## 5. 修复（本轮落地）

### 5.1 应用侧转发（`src-tauri/src/lib.rs`）

新增 `forward_webview2_browser_args<R: tauri::Runtime>(context: &mut tauri::Context<R>)`：

- `#[cfg(debug_assertions)]` 下读 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`；空 / 未设置 ⇒ 直接返回；
- 把参数并进**每个**窗口的 `additional_browser_args`；
- 设置该字段会**整段替换** wry 的默认参数 ⇒ 默认参数原样带上：
  `--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required`；
- `#[cfg(not(debug_assertions))]` 下 `let _ = context;` 空操作 ⇒ **release 包既不开调试端口、也不被本地进程接管**。

`.build({ … })` 块改为先 `let mut app_context = tauri::generate_context!();` → `forward_webview2_browser_args(&mut app_context);` → 交出 `app_context`。
`startup_probe::mark("run: builder built, entering .run()")` 的位置与语义**未变**。

### 5.2 构建脚本（`.superpowers/sdd/build-fb4.cmd`）

新增 `e2e-debug` 模式（纯 ASCII）：注入 MSVC → 锁定 Rust `1.90.0-x86_64-pc-windows-msvc` → core-lib 残缺预检 → `npm run tauri -- build --debug --no-bundle`，日志重定向到 `F:\soft\00selfmade\FluxFile\.superpowers\sdd\build-e2e-debug.log`。

另加 `cargo-build-prod` 模式（纯 ASCII）：同样注入 MSVC / 锁定 1.90 工具链 / core-lib 残缺预检 / 日志重定向到文件，
但走 `cargo build --bin fluxfile --features tauri/custom-protocol`，产出**加载内嵌前端资源**的二进制。

**为什么必须带 `custom-protocol`**：`tauri-2.13.0/build.rs:258-265` 里 `let dev = !custom_protocol; println!("cargo:dev={dev}")`，
也就是说「这次构建是 dev 模式还是生产模式」由 **`custom-protocol` cargo feature** 决定，而不是由命令行参数决定。
本仓 `src-tauri/Cargo.toml` 的 `[features]` 只有 `devtools = []` ⇒ plain `cargo build` 产出的是 dev 模式二进制，
它去加载 `http://localhost:1420/`（`src-tauri/tauri.conf.json` 的 `build.devUrl`）⇒ 没有 dev server 时就是一张空白页，
`window.__TAURI_INTERNALS__` 不存在 ⇒ e2e 的 `assertRunningAppUsesIsolatedDataDirectory()`（`e2e-webdriver/wdio.conf.js:335-366`，超时 30 s）
报 `The app did not report its data folders`。带 `--features tauri/custom-protocol` 后 `cargo:dev=false`，二进制才会走内嵌资源分支。

**构建期踩到的坑（同一个错误两次）**：`build.rs:24` 的 `tauri_build::try_build` panic 在 `os error 32`（文件被占用）。
真正被锁的是 `src-tauri/target/debug/fluxfile.exe` —— **上一轮 e2e 遗留的 `fluxfile.exe` 进程（PID 128792）还在跑**，
cargo 无法覆盖正在运行的二进制。杀掉遗留进程后同一份输入立即构建通过。
⇒ **e2e 跑完必须杀掉被测应用进程**，否则下一次构建会被自己的产物锁死。
定位手法（无需 handle.exe）：用 .NET `File.Open(path, Open, ReadWrite, None)` 逐个试独占打开，锁住的那个会抛异常并把路径写在异常里。

### 5.3 已知副作用（未处理，已记入台账）

主窗口的 `additional_browser_args` 现在含调试端口，但各**登录窗口**（`src-tauri/src/{baidu_login,quark_login,aliyun_login,onedrive_oauth,baidu_probe}.rs`）是程序化 `WebviewWindowBuilder::new(...)` 创建、**不带**该参数。
WebView2 对同一 profile 目录要求参数一致 ⇒ 子 webview 可能创建失败。
release 构建不受影响（该特性 debug-only）；e2e 若触发登录窗口可能失败。

### 5.4 视觉基线差异的像素级定位（把「是否重取基线」从猜测变成事实）

`visual-baseline` 失败时只给出 ratio（0.0057–0.0068）对照阈值 0.001，**不足以判断是「UI 回归」还是「基线过期」**。本轮补了像素级定位：

- 脚本 `F:\soft\00selfmade\FluxFile\.superpowers\sdd\visual-diff-locate.cjs`（自算掩码，只依赖 `pngjs`；逐通道差 > 10 判定），逐主题算 changed 像素数、bbox、10 px 行带分布；产物 `F:\soft\00selfmade\FluxFile\.superpowers\sdd\visual-diff\summary.txt` + 5 张 diff 裁剪图。
- 5 个主题 changed 像素 25,786–29,869，ratio 0.0097–0.0113（**本脚本比 pixelmatch 的 0.001 阈值更敏感**，故 ratio 高于 spec 报出的 0.0057–0.0068）。
- **bbox 在 5 个主题上高度一致**：x 从 41/42 起、宽 2,166–2,167 px（**几乎整个窗口宽**），y 43–364（高 322 px）；像素集中在 y 260–330 的行带。
- 目检裁剪带（`.superpowers\sdd\visual-diff\dark.band.current.png` 与 `dark.band.diff.png`）：该区域是**首页右上角的横幅**（FF 图标 +「FluxFile 基于 Sigma File Manager 二次开发…」+ 仓库链接 `github.com/kizemo/fluxfile`）；diff 掩码着色的**只有图标、品牌名、仓库链接这三处**，左侧栏图标与「鸣谢原作者 Aleksey Hoffman」等行**零差异**。

⇒ **差异 100% 来自 2026-12-08 的更名（品牌字样 / logo / 仓库 URL），不是 UI 回归。** 存量基线 `e2e-webdriver/test/baselines/*.png` 是更名前拍的（2026-12-08 16:21），**已过期**。

顺带确认一件事：`visual-baseline` spec 会把 axe 结果**写回入库的** `docs/brand/axe-report.json`（`e2e-webdriver/test/specs/visual-baseline.e2e.js:363-366`）⇒ **跑一次 e2e 就会改写这个入库证据文件**。本轮跑完后它变成**更名后的新报告**：violations = **2**（`color-contrast` serious **3 节点**、`image-alt` critical **2 节点**），与台账 W-24 的 ①② 完全一致；③（`aria-input-field-name`，10 个滑块节点）因 `ce920300` 已修而**消失**。

## 6. 更名遗留订正（接力装置）

仓库更名后 `docs/relay/` 的 5 个**操作性**文件仍写死旧仓库根 ⇒ 起链会指向不存在的目录。已统一改指 `F:\soft\00selfmade\FluxFile`：

| 文件 | 处数 |
| --- | --- |
| `docs/relay/ACTIVATION-PROMPT.txt` | 11 |
| `docs/relay/next-relay-prompt.txt` | 24 |
| `docs/relay/chain-context.md` | 1 |
| `docs/relay/PARENT-STATUS.md`（`workspace_dir` 指令） | 1 |
| `docs/relay/adaptation-questions.json`（`repo` 字段） | 1 |

脚本回读残留旧引用 = **0**（`STALE_REFS_TOTAL=0` / `FIX2_EXIT=0`）。

**历史记录一律未动**（那是当时事实的证据）：`chain-start-*.md`、`stage-*-inventory.md`、`b95-adjudication.md`、`install-report.md`、`install-dryrun.txt`、`patch-stage*.json`、`archive/*`、`.spawn-permit.json`、`docs/relay.json` 的历史 notes。

横幅刻意用**英文**：这三个文件由 `relay-spawn.ps1` 当 prompt 读，PowerShell 代码页读中文会坏。

## 7. 台账订正（W-19 编号撞车）

批次 59 记的「W-19 焦点逃逸（方向键归属）」**已随 `e1e0a506`（`fix(global-search): keep arrow keys owned by the result list`）落地并闭合**：

- `git merge-base --is-ancestor e1e0a506 HEAD` → EXIT=0（HEAD `a0ba20ca` 的祖先）；
- 源码命中：`global-search-view.vue:311 function ownsArrowNavigation()`、`:498` expose；`navigator.vue:132 ownsArrowNavigation?: () => boolean;`、`:1640` 守卫调用；
- 两条守卫测试在库内：`src/modules/navigator/pages/__tests__/navigator-arrow-ownership-global-search.test.ts`（8073 B）、`src/modules/global-search/components/__tests__/global-search-result-list-keyboard-navigation.test.ts`（11541 B）。

⇒ `docs/handoff-2026-12-11-install-log-timeout-and-winget-asset-audit.md` §6/§7 把方向键缺陷写成「仍未修 / 需开批次」属**过期记载**。
台账 §4 的 W-19 行**不改编号**，只加「编号撞车订正」子句（该行的 W-19 专指「界面级像素 / 键盘复验通道不可用」）；闭合事实登记在 §变更记录批次 60 行。

## 8. 门禁

**`npm run check` 一条命令跑完，`CHECK_EXIT=0`**（日志：`F:\soft\00selfmade\FluxFile\.superpowers\sdd\gate-check-20261211.log`，20,297 B）。

| 环节 | 结果 |
| --- | --- |
| `ts`（`vue-tsc --build`） | 通过，无 error |
| `lint:eslint:check`（`eslint . --max-warnings 0`） | 通过，**0 error / 0 warning**（步骤无任何输出） |
| `lint:stylelint:check` | 通过，0 warning |
| `test:unit:run` 轻量批次（并发，`maxWorkers=2`） | **384 个测试文件 / 4137 个用例全通过**（duration 320.17 s） |
| `test:unit:run` PowerShell 重批次（串行，`maxWorkers=1`） | **3 个文件 / 32 个用例全通过**（duration 88.24 s） |
| `verify-changelog` | 通过（应用版本 5.0.1 / CHANGELOG 80 条） |
| `verify:readme` / `verify:changelog-language` / `verify:commit-subject-language` | 通过 |
| `verify:sandbox` | `VALID (0 violations / 20 patterns)`、`全部扩展入口通过` |
| `verify:tokens` | `TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`（同时 REPORT 了 W-25 那三条 base 主题对比度 4.249 / 4.098 / 3.013 —— **只报告、不失败**，属待裁决项） |
| `verify:icons` | `ICON_AUDIT total=134 named=113 unnamed=21 known=21 new=0` |
| `verify:sliders` | `SLIDER_NAMES_OK sliders=10 named=10` |

三点说明：

1. 这条门禁跑的是**含本轮改动的工作树**（`src-tauri/src/lib.rs` 的 W-23 转发、e2e 三个测试资产、台账与 `docs/relay/` 的改动），**未提交**。
2. e2e 通道**不在** `npm run check` 里，它单独跑 `npm run test:e2e:webdriver:skip-build`（结果见 §5.4 与 §9）。
3. `verify-changelog` 额外打了一条**提示**（不是失败）：`public/changelog/de/changelog.md` 与 `public/changelog/es/changelog.md` 停在 4.0.6、尚未覆盖 5.0.1，`use-changelog.ts` 会回退到英文条目。

## 9. 本轮未做 / 未验证（诚实边界）

- **未提交、未推送、未发版、未升版本号、未动 `CHANGELOG.md`、未改 winget 清单、未改 `vitest.config.ts`、未放宽任何断言。**
  本轮工作树仍带上一轮的 6 个未提交改动 + 本轮新增的 `src-tauri/src/lib.rs`、e2e 三个测试资产、5 张视觉基线与 `docs/brand/axe-report.json` 的改动，以及 3 份未跟踪交接文档。
- **未做真机（release 安装包）验收**：本轮的验证对象是 debug 二进制（e2e 专用）。`npm run tauri:build` 的 release 打包本轮**没有重跑**，
  因为 `forward_webview2_browser_args` 在 release 下编译成空操作，release 产物行为与改动前一致 —— 但这是**推断**，未用打包产物复核。
- **e2e 用例已全绿（7/7）**，但这条通道目前只覆盖 7 个 spec；界面级 **OS→窗口焦点链的键盘注入**仍未做 ——
  现有键盘证据是 WebDriver 层的元素交互（点、输入框取值），不是 AGENTS.md §2 记的 OS 级 `SendInput` 注入。
- **5 张入库视觉基线已被重取**（2026-12-11，更名后的 UI）：这动的是**入库参考产物**，依据是 §5.4 的像素级定位（差异 100% 来自品牌横幅）；
  若认为基线应当保留「更名前的历史 UI」，可 `git checkout -- e2e-webdriver/test/baselines/` 回退。
- **`docs/brand/axe-report.json` 被 e2e 跑批改写**（`visual-baseline.e2e.js:363-366` 有写副作用）：本轮跑完它是更名后的新报告（violations=2）。
  ⇒ **任何跑 e2e 的动作都会改这个入库证据文件**，review diff 时别误判成手改。
- **登录子窗口的调试端口一致性未处理**：主窗口带调试端口、各登录窗口不带（`src-tauri/src/{baidu_login,quark_login,aliyun_login,onedrive_oauth,baidu_probe}.rs`），
  WebView2 对同一 profile 目录要求参数一致 ⇒ 子 webview 可能创建失败。debug-only，release 不受影响。
- **`msedgedriver` 仍不支持 `debuggingAddress`**：端口只能靠用户数据目录里的 `DevToolsActivePort` 文件被发现，没有改成「指定端口」方案。
- **`npm run tauri -- build --debug --no-bundle`（tauri CLI 路径）仍然是秒退且零输出**：根因未定位。本轮改走 `cargo build --features tauri/custom-protocol`，
  绕开了 CLI；CLI 那条路留作下一轮。
- **台账里 W-24（axe `color-contrast` 3 节点 / `image-alt` 2 节点）与 W-25（base 主题对比度 4.249/4.098/3.013）未裁决**，本轮不碰。

## 10. 下一轮待办

1. **用修好的通道去验 W-19 残留②**（最该做的一件事）：全局搜索大结果集渲染停摆的成因仍未验（候选①「已渲染大结果集布局开销」已判死，
   剩下 ② commit 阶段 / ③ 单目录病态条目数）。以前做这件事要临时改 `tauri.conf.json` 再重打 release 包，现在 debug 构建 + `cargo-build-prod` 就能起带端口的实例。
2. **修 `npm run tauri -- build --debug --no-bundle` 秒退零输出**（W-23 的「CLI 路径」仍坏）：
   `node node_modules/@tauri-apps/cli/tauri.js --version` 正常（`tauri-cli 2.12.0`），原生插件在 `node_modules/@tauri-apps/cli-win32-x64-msvc/cli.win32-x64-msvc.node`；
   已排除 Defender、WER、磁盘、残留进程、`.bin/tauri.cmd`。
3. **把 `custom-protocol` 这条路固化进 e2e 流程**：`e2e-webdriver/wdio.conf.js` 的 `buildApplicationIfNeeded()` 目前调 `npm run tauri -- build --debug --no-bundle`，
   需要改成（或新增一条）走 `build-fb4.cmd cargo-build-prod` 的路径，否则 e2e 仍会拿到 dev 模式二进制。
4. **在 `src-tauri/Cargo.toml` 的 `[features]` 补 `custom-protocol = ["tauri/custom-protocol"]`**（Tauri v2 官方模板形状）：
   这样 `cargo build --features custom-protocol` 与 CLI 的 `--features custom-protocol` 两种写法都成立，也不再依赖「直接点名依赖 crate 的 feature」这种写法。
5. **e2e 跑完统一收进程**：把「杀被测应用」写进 e2e 的 after 钩子，避免再出现「遗留进程锁住自己的二进制」（本轮两趟 e2e 都是脚本外手动杀的）。
6. **用 release 打包产物复核一次**（`npm run tauri:build`）：确认 release 包既不开调试端口、也不被本地进程接管（当前是 `#[cfg(debug_assertions)]` 的推断）。
7. **台账待用户拍板项**（本轮未动）：P0 `v3.14.1` winget 清单处置、P0 5.0.1 发版授权、P0 winget 发布前置（`WINGET_TOKEN` PAT + `kizemo/winget-pkgs` fork）、
   P1 本机 `stable` 工具链是否允许 `rustup` 修复、P1 云盘索引配额与递归检索口径、P2 W-17 外语包代笔授权、W-24 / W-25 裁决。

## 11. 本轮踩到的坑（省下一次的读法）

1. **PowerShell 函数名别用 `H`**：内置别名 `h`（`Get-History`）优先级高于函数，函数根本不执行 ⇒ 产出空结果。同类坑还有 AGENTS.md 记的 `CP`（被 `cp` 劫持）。改用 `Show-Hits` 之类长名字。
2. **grep 错 crate 会得出「字段是死的」这种错误结论**：`additional_browser_args` 在 `tauri-runtime-wry` 里只有一处下传，真正的 `WindowConfig → WebviewAttributes` 转换在 **`tauri-runtime`** 里；本轮先只 grep 了 `tauri` / `tauri-runtime-wry`，一度误判配置字段未被使用，后在 `tauri-runtime-2.12.0/src/webview.rs` 找到。**结论落地前要把整条依赖链的每个 crate 都 grep 一遍。**
3. **读 cargo registry 的 crate 要按 Cargo.lock 的精确版本取目录**：本仓锁的是 `tauri-runtime 2.12.0`，registry 里同时存在 2.11.3 / 2.12.0 / 2.13.0 三个版本；`Sort-Object Name -Descending | Select -First 1` 会取错版本。
4. **`bash` 后台任务里用 `Set-Location` + 相对重定向目标会被本地安全策略拦下** ⇒ 一律用**绝对**日志路径，且不要先 cd。
5. **`Select-String` / PowerShell 改写含中文的仓库文件有编码风险** ⇒ 批量改写走 node `.cjs`（`fs.readFileSync/writeFileSync`, `'utf8'`）。
6. **后台构建不许挂 stdout 管道**（`Tee-Object` / `| Select-String`）：管道一断进程树跟着死；一律让 `.cmd` 内部 `> logfile 2>&1` 重定向到文件，再单独读文件看进度。
7. **`Get-ChildItem -Recurse` 扫 `src-tauri/` 会超时转后台** ⇒ 用 `grep` 工具或限定目录。
8. **msedgedriver 不支持 `debuggingAddress`**（二进制里 0 命中）⇒ 端口只能靠 `DevToolsActivePort` 文件被发现，别再设计基于 `debuggingAddress` 的方案。
9. **`link.exe` 可能「静默失败」：退出码 1 且一行错误都不吐**，rustc 只能给出 `the Visual Studio build tools may need to be repaired` 这种通用提示。2026-12-11 实测踩到一次（编译 `fluxfile` **build script** 时）。排查顺序（本次按此定位到「同一份输入 12-09 成功、今日失败」⇒ 判为瞬时）：① 磁盘余量（C: 76 GB / F: 37 GB）；② 内存（48 GB 空闲）；③ 事件日志 Application Error（无 ⇒ 不是崩溃）；④ Defender Operational 日志（无 ⇒ 不是杀软拦截）；⑤ 输入库完整性（`windows.0.52.0.lib` 5.2 MB、`kernel32.lib` 311 KB、`legacy_stdio_definitions.lib` 475 KB、相关 `.rlib` 均正常）；⑥ 工具链本身（写一个 hello-world 探针 crate 在同一 vcvars + 1.90 环境里 `cargo build`，1.31 s 链接成功 ⇒ 工具链无恙）；⑦ **失败产物恰好 2 MiB（2,097,152 B）被截断**，而 12-09 那次是完整的 10,684,416 B —— 2 MiB 的整数边界是「写到一半被掐断」的典型特征。**结论：同一份输入重跑即可通过，不必深挖。**（为此给 `build-fb4.cmd` 加了 `cargo-build` 模式，跳过 vite 的 48 s 前端构建，便于快速迭代。）
10. **`cargo` 全局缓存库损坏只是噪声**：`~/.cargo/.global-cache`（192 KB，2026-09-27）不是有效 SQLite，每次 cargo 调用都会打印 `file is not a database / Error code 26` + `warning: failed to save last-use data`。**它不影响构建结果**，不要因此去重装工具链。

## 12. 证据路径

| 内容 | 路径 |
| --- | --- |
| W-23 复现日志 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\wdio-w23-20261211.log` |
| debug 构建日志 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\build-e2e-debug.log` |
| 判定文本 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\w23-verdict.txt` |
| 台账收口脚本 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\close-batch60.cjs` |
| 旧路径订正脚本 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\fix-relay-repo-paths.cjs` / `fix-relay-repo-paths2.cjs` |
| 源码取证笔记 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\w23-*.txt` |
| 接力装置文件 | `F:\soft\00selfmade\FluxFile\docs\relay\` |
| 本轮改动（Rust） | `F:\soft\00selfmade\FluxFile\src-tauri\src\lib.rs` |
| 本轮改动（构建脚本） | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\build-fb4.cmd` |
| 本轮改动（e2e 资产） | `F:\soft\00selfmade\FluxFile\e2e-webdriver\test\helpers\main-window.js` / `helpers\print-window.ps1` / `specs\home-page-content.e2e.js` / `specs\nav-sidebar.e2e.js` |
| 本轮改动（入库参考产物） | `F:\soft\00selfmade\FluxFile\e2e-webdriver\test\baselines\*.png`（5 张重取）、`F:\soft\00selfmade\FluxFile\docs\brand\axe-report.json`（更名后新报告） |
| e2e 基线重取日志 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\wdio-w23-baseline-update-20261211.log` |
| e2e 像素门禁复验日志（不带 `AFM_VISUAL_UPDATE`） | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\wdio-w23-baseline-verify-20261211.log` |
| 像素差异定位脚本 / 产物 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\visual-diff-locate.cjs`、`visual-band-crop.cjs`、`visual-diff\summary.txt`、`visual-diff\*.png` |
| 门禁日志 | `F:\soft\00selfmade\FluxFile\.superpowers\sdd\gate-check-20261211.log`（`CHECK_EXIT=0`） |
