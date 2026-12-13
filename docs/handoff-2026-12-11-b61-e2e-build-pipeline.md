# 交接 · 批次 61（2026-12-11）· 把 W-23 的 WebDriver 真机视觉层通道固化成仓库内可复现流程

> 本文件是**自包含**的交接：背景、目标、改动、根因、验证数字、未做边界、下一轮计划全部写在正文里，
> 新会话不需要回翻派工书或摘要。文中每个具体数字都当场回读过盘上产物。

## 1. 一句话结论

上一轮修好的「WebDriver 真机视觉层通道」本轮被**固化成仓库内的可复现流程**：新增
`scripts/build-e2e-binary.mjs`（自带工具链解析 + `custom-protocol` feature + 前端产物过期检测），
`e2e-webdriver/wdio.conf.js` 的构建入口改走它、跑完统一收进程；顺带修掉一个**上一轮就存在、本轮才暴露**的
e2e 顺序依赖型红用例。门禁 `npm run check` EXIT=0，e2e **7 spec 全绿**（含 5 套主题像素比对 `ratio=0`）。

## 2. 背景与目标

上一轮（批次 60，handoff `docs/handoff-2026-12-11-w23-webview2-debug-port-forwarding.md`）的 §10 给了 6 条下一轮待办：

| # | 待办 | 本轮处置 |
|---|---|---|
| 1 | 把 W-23 的通道固化成仓库内可复现流程（上一轮 e2e 7/7 依赖手工 `cargo build --features tauri/custom-protocol`） | **已完成**（§3.1 / §3.2） |
| 2 | 修 `npm run tauri -- build --debug --no-bundle` 秒退零输出 | **根因坐实 + 换构建入口**（§4.1）。CLI 本身没坏，坏的是本机缺 `cargo.exe` shim；改为让仓库脚本自带解析 |
| 3 | 修 `wdio.conf.js` 里 `buildApplicationIfNeeded()` 仍走坏掉的 CLI 路径 | **已完成**（§3.2） |
| 4 | 在 `src-tauri/Cargo.toml` 补 `custom-protocol` feature | **已完成**（§3.3） |
| 5 | e2e 跑完统一收进程（避免遗留 `fluxfile.exe` 锁住自己的二进制 → 下次构建 `os error 32`） | **已完成**（§3.2） |
| 6 | 用 release 打包产物复核「release 不开调试端口」 | **本轮做了二进制级复核**（§5.3），不是安装包验收；安装包级复核仍未做（§7） |

另外，本轮**主动**做的一件事：上一轮 §10 第 1 条说的「用修好的通道验 W-19 残留②（全局搜索大结果集渲染停摆）」
本轮**没有**做——它需要构造大结果集夹具，属于独立批次，本轮先把通道本身做稳（§9 第 1 条）。

## 3. 本轮改动（按文件）

### 3.1 新增 `scripts/build-e2e-binary.mjs`（仓库内可复现的 e2e 二进制构建入口）

行为（全部读脚本，不要凭记忆复述）：

1. 从 `src-tauri/Cargo.toml` 读 `rust-version`（当前 `1.90.0`），在 `~/.rustup/toolchains/` 下挑
   `<version>-*msvc` 目录，**要求目录名带完整 target triple 后缀**（`-pc-windows-msvc`），
   拼出 `cargo.exe` 的绝对路径并前置到 PATH；
2. 自动探测 MSVC 环境：优先 `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat`
   （另两个候选：Program Files 下的 BuildTools / Community）；
3. 前端产物过期检测：比较 `dist/index.html` 的 mtime 与 `src/**`（`.vue/.ts/.css/.js`）和 `package.json` 的 mtime，
   过期才跑 `npm run build`；
4. 把构建步骤写进一个**生成的纯 ASCII `.cmd`**（`.superpowers/sdd/build-e2e-binary.cmd`），
   再用 `cmd.exe /d /c <脚本>` 执行，cwd = `src-tauri`，stdout/stderr **重定向到
   `.superpowers/sdd/build-e2e-binary.log`**（不挂 stdout 管道）；
5. 成功时打印 `E2E_BINARY=<路径>` 与 `E2E_BINARY_BYTES=<字节数>`，并校验二进制确实存在；失败 exit 1。

> **为什么必须生成 `.cmd` 而不是把命令塞给 `cmd.exe /c`**：见 §4.2，这是本轮踩实的一个真坑。

### 3.2 `e2e-webdriver/wdio.conf.js`

- `buildApplicationIfNeeded()`：从 `spawnSync('npm', ['run','tauri','--','build','--debug','--no-bundle'])`
  改为 `spawnSync(process.execPath, ['<repo>/scripts/build-e2e-binary.mjs'])`；
  `SFM_SKIP_TAURI_BUILD_FOR_WEBDRIVER=1` 分支的报错文案也改成指向新脚本。
- 新增收进程：`applicationProcessCount()` / `killStrayApplicationProcesses()` / `stopStrayApplicationProcesses()`，
  在 `onComplete`（先于删隔离数据目录）和 `onShutdown` 里调用。
  **按完整可执行路径匹配**（`Get-Process -Name 'fluxfile' | Where-Object { $_.Path -eq '<repo>\src-tauri\target\debug\fluxfile.exe' }`），
  避免误杀用户已安装的 FluxFile；杀完轮询到进程消失（最多 20 × 500 ms）。

### 3.3 `src-tauri/Cargo.toml`

`[features]` 从只有 `devtools = []` 变为：

```toml
[features]
devtools = []
# FORK-MODIFICATION 2026-12-11: Tauri decides "dev mode vs. embedded assets"
# by this cargo feature, not by a command line switch:
# `tauri-2.13.0/build.rs` prints `cargo:dev = !custom_protocol`.
# Without it a plain `cargo build` produces a binary that loads
# `build.devUrl` (http://localhost:1420) -> the WebDriver e2e run gets a
# blank page and `window.__TAURI_INTERNALS__` never appears.
# Exposing it under this crate's own name makes both spellings work:
#   cargo build --features custom-protocol
#   tauri build --features custom-protocol
# The `tauri/custom-protocol` spelling stays valid for the Tauri CLI.
custom-protocol = ["tauri/custom-protocol"]
```

### 3.4 `e2e-webdriver/test/specs/navigator-page.e2e.js`（修一条顺序依赖型红用例）

**症状**：本轮第一次 e2e 跑出 `6 passed, 1 failed` —— 失败的是 `navigator-page` 的
「opens on a real folder and shows a directory listing or empty state」，
报错 `Timed out waiting for navigator address bar to show a resolved filesystem path`（耗时 35.7 s）。

**根因（用留证坐实，不是猜）**：失败留证 `e2e-webdriver/artifacts/Navigator-page-opens-on-a-real-folder-and-shows-a-directory-listing-or-empty-state.html`
里地址栏的 `data-e2e-current-path` 是 **`sfm://locations`** —— 导航器停在**虚拟的「位置」页**，
不是文件系统路径，所以 `looksLikeFilesystemPath()` 恒假。

**为什么会停在「位置」页**：一次 e2e 运行里**所有 spec 共用同一个隔离数据目录**，
上一个 spec 把窗口停在哪里会写进 `user-workspaces.json`，新起的实例从那里继续 ⇒
**导航器的落地位置不是固定的**，而这条 spec 假设了「落地一定是真实目录」。
上一轮的两份日志（`wdio-w23-baseline-update-20261211.log` / `wdio-w23-baseline-verify-20261211.log`）
都是 7/7 通过，说明这依赖**当轮的落地状态**，属于脆弱断言。

**修法（改断言的前置条件，不改产品行为）**：落地路径不是文件系统路径时，
规格自己从当前列表里挑一个**真实且可列出**的目录条目双击进去，再断言地址栏。
「位置」页渲染的就是列表视图（留证里 13 个 `file-browser-list-view__entry--dir`），
条目带真实路径（`C:/`、`C:/Users/Duanyi`、`D:/`、`F:/…`），
其中第一个是 shell 目录 GUID（`::{20D04FE0-…}`）—— 用 Node 侧 `fs.readdirSync` 试列来跳过列不出的项。

### 3.5 `AGENTS.md`

新增 **§2.24「仓库内构建 e2e 二进制的三个硬事实」**（PATH 键名大小写 / `cmd.exe` 引号规则 / 收进程按全路径），
并在 §0.3 验证装置地图里登记 `node scripts/build-e2e-binary.mjs` 这一装置。

### 3.6 `.superpowers/sdd/build-fb4.cmd`（**本机局部文件，不进版本库**）

- `e2e-debug` 模式：原来调 `npm run tauri -- build --debug --no-bundle`（**本机必失败的 CLI 路径**），
  改为调 `node scripts/build-e2e-binary.mjs`；
- 新增 `cargo-build-release` 模式：`cargo build --release --bin fluxfile --features custom-protocol`（不打包安装器）；
- `cargo-build-prod` 的 feature 写法从 `--features tauri/custom-protocol` 改成 `--features custom-protocol`（新别名）。

## 4. 根因与证据

### 4.1 「Tauri CLI 秒退零输出」不是 CLI 坏了

`npm run tauri -- build --debug --no-bundle` 的实际输出（382 B，退出码 1）：

```
failed to run 'cargo metadata' command to get workspace directory:
failed to run command cargo metadata --no-deps --format-version 1: program not found
```

根因：本机 `~/.cargo/bin` 里**没有 `cargo.exe` shim**，只有 `cargo-audit.exe` / `cargo-tauri.exe` /
`rustup.exe` / `tauri-driver.exe` / `tauri.exe`。CLI 自己要跑 `cargo metadata` 收集工作区 ⇒ 直接死。

**顺带核实（免得下轮又查）**：CLI 二进制里 `custom-protocol` 命中 2 次、`tauri/custom-protocol` 命中 1 次，
且 `tauri build --help` 确认有 `-f, --features [<FEATURES>...]` / `--no-bundle` / `-d, --debug`
⇒ **CLI 本身支持 `--features custom-protocol`**，只是缺 cargo shim 时起不来。
所以本轮的修法不是修 CLI，而是**让构建路径自带 cargo 解析**（§3.1）。

### 4.2 本轮新踩的两个真坑（已进 AGENTS.md §2.24）

1. **`{ ...process.env }` 展开后 PATH 键名大小写不定**（Windows 上通常是小写 `Path`）
   ⇒ 在这个**普通对象**上读 `environment.PATH` 得到 `undefined`
   ⇒ 「把工具链目录前置到 PATH」写成 `environment.PATH = dir + delimiter + (environment.PATH ?? '')`
   就等于把 PATH **重写成只剩一条** ⇒ 随后 `spawnSync('cmd.exe', ...)` 报 **`ENOENT`**
   （表象是「找不到 cmd.exe」，不是「命令失败」）。PATH 键必须大小写不敏感地找再原地改写。
2. **不要把带引号的多段命令塞进 `cmd.exe /d /s /c "…"`**：
   cmd 有自己的引号规则（`/s` 会剥掉首尾两个引号），Node 用的是 C 运行时转义规则（`\"`），
   两边互不相识 ⇒ 命令根本没到达 cargo，表现为**日志 0 字节 + 退出码 1**，
   看起来像「cargo 秒退」。正解：写进纯 ASCII 的 `.cmd` 让 cmd 自己解析。

## 5. 验证结果（数字全部盘上回读）

### 5.1 门禁

`npm run check`（一条命令：ts + eslint + stylelint + 单测 + changelog/readme/commit-subject/sandbox/tokens/icons/sliders 校验）
→ **EXIT=0**，日志 `.superpowers/sdd/gate-check-b61.log`（同目录 `gate-check-b61.log` 是本轮唯一门禁日志）。

盘上回读自同一份日志的逐项结果：

| 闸门 | 结果 |
|---|---|
| vue-tsc / eslint `--max-warnings 0` / stylelint | 全绿（`lint:check` 链整体通过） |
| 单测 · 轻量批次 | `Test Files 384 passed (384)` / `Tests 4137 passed (4137)` |
| 单测 · PowerShell 重批次（`--maxWorkers=1` 串行） | `Test Files 3 passed (3)` / `Tests 32 passed (32)` |
| `verify-changelog` / `verify:readme` / `verify:changelog-language` / `verify:commit-subject-language` | 全通过（各自脚本段在日志 `:214`–`:258`） |
| `verify:sandbox` | `[sandbox-gate] PASS` ×2 入口（`kizemo.focus-sync` / `kizemo.git`）+ `OK 全部扩展入口通过` |
| `verify:tokens` | `TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6` |
| `verify:icons` | `ICON_AUDIT total=134 named=113 unnamed=21 known=21 new=0` |
| `verify:sliders` | `SLIDER_NAMES_OK sliders=10 named=10` |

> 单测用例数、文件数见 §5.5（回读自同一份日志）。

### 5.2 e2e（WebDriver 真机）

- **完整路径**（`npm run test:e2e:webdriver`，**含新的构建入口**）：
  `Spec Files: 7 passed, 7 total (100% completed) in 00:02:24`（构建 `dev` profile 2m07s 另计），
  日志 `.superpowers/sdd/wdio-b61-full.log`。
- 5 套主题像素比对全部 `DIFF pixels=0 ratio=0`，`COLOR_SHIFT shift=0 ratio=0`（同一份日志里逐行可见）。
- 收进程生效：e2e 结束后 `Get-Process fluxfile` 计数 **0**（此前会遗留进程锁住 `src-tauri/target/debug/fluxfile.exe`）。

### 5.3 二进制指纹

| 项 | 值 |
|---|---|
| e2e 二进制 | `F:\soft\00selfmade\FluxFile\src-tauri\target\debug\fluxfile.exe` |
| 字节数 | `134,923,264` |
| mtime | `2026-12-11 13:57:23`（**盘上现值**；早先一次记录 13:48:36 是 e2e 完整路径重建前的旧 mtime，字节数两轮一致） |
| 工具链 | `1.90.0-x86_64-pc-windows-msvc`（`stable` 的 `libcore-*.rlib` 是残缺桩，见 AGENTS.md §2.17） |
| debug 二进制里的 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` | **命中 1 次**（阳性对照：debug 确实带调试端口转发代码） |

### 5.4 release 不开调试端口（**二进制级**，不是安装包级）

`src-tauri/src/lib.rs` 的 `forward_webview2_browser_args()` 由 `#[cfg(debug_assertions)]` 门控，
`#[cfg(not(debug_assertions))]` 下是 `let _ = context;` 空操作。
本轮用 `build-fb4.cmd cargo-build-release`（`cargo build --release --bin fluxfile --features custom-protocol`，
工具链 `1.90.0-x86_64-pc-windows-msvc`）产出 release 二进制后做**字符串扫描**复核：

- 构建结果：`Finished \`release\` profile [optimized] target(s) in 7m 43s`，
  `cargo build (release) exit code: 0`，`RELEASE_BUILD_EXIT=0`，
  日志 `.superpowers/sdd/cargo-build-release.log`（`fluxfile` lib 47 warnings，均为既有 unused 类，未阻断）。

**扫描判据（含阳性对照，避免「扫不出来 = 扫不动」）**：

| 二进制 | 字节数 | mtime | `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` | 阳性对照 `com.fluxfile.app` | `forward_webview2_browser_args` 符号 |
|---|---|---|---|---|---|
| `src-tauri/target/release/fluxfile.exe` | **94,750,208** | 2026-12-11 14:16:59 | **0 命中** | **3 命中**（扫描确实在扫） | 0 命中 |
| `src-tauri/target/debug/fluxfile.exe` | **134,923,264** | 2026-12-11 13:57:23 | **1 命中**（阳性对照） | 5 命中 | 0 命中 |

⇒ **release 不含调试端口转发代码，debug 含** ⇒ release 不开调试端口这条语义**成立**。
两侧 `--remote-debugging-port` 与 `DevToolsActivePort` 均为 **0 命中**（这两个串本来就只存在于运行时参数与临时文件里，
不是判据项；**判据项是 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` 这个字面量**）。

> ⚠️ 仍然是**二进制级**复核，**不是安装包级**：没有走 `tauri build` 出安装包再验（见 §7.1，本机这条路当前是坏的）。

### 5.5 盘上回读汇总

| 项 | 值 | 回读来源 |
|---|---|---|
| 门禁 | `npm run check` **EXIT=0**；`Test Files 384 passed (384)` / `Tests 4137 passed (4137)`（轻量批次）+ `Test Files 3 passed (3)` / `Tests 32 passed (32)`（PowerShell 重批次） | `.superpowers/sdd/gate-check-b61.log` |
| 门禁 · 其它闸门 | `TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`；`ICON_AUDIT total=134 named=113 unnamed=21 known=21 new=0`；`SLIDER_NAMES_OK sliders=10 named=10`；`[sandbox-gate] OK 全部扩展入口通过` | 同上 |
| e2e（完整路径，含新构建入口） | `Spec Files: 7 passed, 7 total (100% completed) in 00:02:24` | `.superpowers/sdd/wdio-b61-full.log` |
| e2e · 像素门禁 | 5 套主题 `DIFF pixels=0 ratio=0 size=2208x1200` | 同上 `:59,:64,:69,:74,:79` |
| e2e · 色移门禁 | 5 套主题 `COLOR_SHIFT shift=0 ratio=0 minChannelDelta=12` | 同上 `:60,:65,:70,:75,:80` |
| e2e 首次跑（修红用例前） | `6 passed, 1 failed, 7 total`（红在 navigator-page） | `.superpowers/sdd/wdio-b61.log` |
| e2e 收进程 | 跑完 `Get-Process -Name fluxfile` 计数 **0** | 独立复核（进程表） |
| release 二进制 | `src-tauri/target/release/fluxfile.exe` **94,750,208 B** / mtime 2026-12-11 14:16:59 | `.superpowers/sdd/cargo-build-release.log` + 盘上 |
| release 字符串指纹 | `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` **0 命中**（阳性对照 `com.fluxfile.app` 3 命中） | 盘上扫描 |
| debug 二进制 | `src-tauri/target/debug/fluxfile.exe` **134,923,264 B** / mtime 2026-12-11 13:57:23 | 盘上 |
| debug 字符串指纹 | `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` **1 命中**（阳性对照 `com.fluxfile.app` 5 命中） | 盘上扫描 |
| release 构建 | `Finished \`release\` profile [optimized] target(s) in 7m 43s`，`RELEASE_BUILD_EXIT=0` | `.superpowers/sdd/cargo-build-release.log` |
| 工具链 | `cargo 1.90.0 (840b83a10 2025-07-30)` / `rustc 1.90.0 (1159e78c4 2025-09-14)`，`preflight ok` | 同上（`build-fb4.cmd` 头部输出） |
| 工作树 | 相对 HEAD `a0ba20ca`：**26 个已改 + 5 个未跟踪 = 31 条** | `.superpowers/sdd/git-status-b61.txt`（本轮落盘） |

> ⚠️ debug 二进制的 mtime 在 §5.3 早先记的是 **13:48:36**，**盘上现值是 13:57:23** ——
> 原因是 e2e 完整路径（`npm run test:e2e:webdriver`）在跑之前**又重建了一次** debug 二进制。
> 引用时以 **13:57:23** 为准（§5.3 表已同步订正）。字节数两轮一致（134,923,264 B）。

## 6. 工作树状态（未提交）

本轮**未提交、未推送、未发版、未升版本号、未动 CHANGELOG / winget 清单 / vitest.config.ts、未放宽任何断言**
（沿用批次 60 的范围限定；git 写操作是本项目的人工检查点）。

本轮新增/修改（相对 HEAD `a0ba20ca`）：

- `scripts/build-e2e-binary.mjs`（**新增**，仓库内 e2e 构建入口）
- `src-tauri/Cargo.toml`（新增 `custom-protocol` feature）
- `e2e-webdriver/wdio.conf.js`（构建入口 + 收进程）
- `e2e-webdriver/test/specs/navigator-page.e2e.js`（顺序依赖型红用例的修法）
- `AGENTS.md`（新增 §2.24 + 装置地图登记）
- `docs/open-items-2026-11-24.md`（§4 台账 + §变更记录新增批次 61 行）
- `docs/handoff-2026-12-11-b61-e2e-build-pipeline.md`（本文件）

连同上一轮未提交的工作树改动（`src-tauri/src/lib.rs`、`docs/brand/axe-report.json`、
`e2e-webdriver/test/baselines/*.png`、`e2e-webdriver/test/helpers/*`、`scripts/vitest-run.mjs`、
`src-tauri/installer/__tests__/*.test.ts`、`docs/relay/*` 等）仍在工作树里，**一起等人工检查点**。

> ⚠️ `docs/brand/axe-report.json` 会被 `visual-baseline` spec **自动写回**（`e2e-webdriver/test/specs/visual-baseline.e2e.js:363-366`）
> ⇒ 跑一次 e2e 就会改这个入库证据文件，别当成手改。

## 7. 未做 / 未验证（诚实边界）

1. **release 安装包级复核未做**：本轮只做了 release **二进制**的字符串扫描，没有走 `tauri build` 出安装包再验。
   ⚠️ 而且 `npm run tauri:build` 这条路径**在本机当前是坏的**（同 §4.1 的 cargo shim 缺失），
   `build-fb4.cmd` 的默认模式走的就是它 ⇒ **要出安装包，必须先解决 shim**（台账里的 P1「本机 `stable` 工具链是否允许 `rustup` 修复」）。
2. **未提交 / 未推送 / 未发版 / 未升版本号 / 未动 CHANGELOG**（人工检查点）。
3. **W-19 残留②（全局搜索大结果集渲染停摆）本轮未验**：通道已通，但还没构造大结果集夹具。
4. **登录子 webview**（`baidu_login` / `quark_login` / `aliyun_login` / `onedrive_oauth` / `baidu_probe`）
   的调试端口一致性**仍未处理**（debug-only，release 不受影响）。
5. **`msedgedriver` 不支持 `debuggingAddress`**（该二进制字符串里 0 命中），只能靠 `DevToolsActivePort` 文件。
6. **OS→窗口焦点链的 OS 级 `SendInput` 键盘注入仍未做**：e2e 目前只有 WebDriver 层的元素交互。
7. **W-24 / W-25 仍未裁决**（台账 §4）。
8. **e2e 隔离数据目录仍是「一次运行共用一个」**：本轮修的是**断言**的前置条件，
   没改「spec 之间共享应用状态」这个装置级设计（改动会碰数据隔离守卫，风险高，不在本轮范围）。
   ⇒ 其它 spec 若也假设「落地位置固定」，仍可能同类红。
9. **`stable` 工具链仍是坏的**（cargo 缓存报 `file is not a database` code 26），门禁与构建都借 1.90.0。

## 8. 下一轮待办（承接）

1. **用这条通道验 W-19 残留②**（handoff §10 第 1 条）：全局搜索大结果集渲染停摆的成因仍未验，
   候选只剩 **② commit 阶段** 与 **③ 单目录病态条目数**（候选①「已渲染大结果集布局开销」已在批次 72 判死）。
   现在有仓库内脚本 + 带调试端口的实例，起夹具不用再临时改 `tauri.conf.json` 重打 release 包。
2. **P0 待用户拍板**（本轮不动）：`v3.14.1` winget 清单处置；5.0.1 发版授权；
   winget 发布前置（`WINGET_TOKEN` PAT + `kizemo/winget-pkgs` fork）。
3. **P1 待用户拍板**：本机 `stable` 工具链是否允许 `rustup` 修复
   （**这条同时卡着 release 安装包产出**，见 §7.1）；云盘索引配额最终口径
   （A「每连接 20k + 合计随连接数伸缩」/ 全局 60k 先到先得 / 分页续扫）；
   云盘目录递归检索口径（走云盘索引 vs 网盘实时遍历，W-18）。
4. **P2**：W-17 外语包代笔授权；W-24（axe `color-contrast` 3 节点 / `image-alt` 2 节点）
   与 W-25（base 主题对比度 4.249 / 4.098 / 3.013）裁决。
5. **可选**：把 `scripts/build-e2e-binary.mjs` 扩出 `--release` 模式，
   让 release 二进制构建也走仓库内脚本（当前 release 走 `.superpowers/sdd/build-fb4.cmd`，**不进版本库**）。

## 9. 证据路径（全部在本仓内）

| 证据 | 路径 |
|---|---|
| e2e 构建日志 | `.superpowers/sdd/build-e2e-binary.log` |
| 生成的构建脚本 | `.superpowers/sdd/build-e2e-binary.cmd`（运行时生成，不入库） |
| e2e 第一次跑（6/7，红在 navigator-page） | `.superpowers/sdd/wdio-b61.log` |
| e2e 第二次跑（7/7，完整路径含构建入口） | `.superpowers/sdd/wdio-b61-full.log` |
| 门禁日志 | `.superpowers/sdd/gate-check-b61.log` |
| 红用例留证（地址栏 = `sfm://locations`） | `e2e-webdriver/artifacts/Navigator-page-opens-on-a-real-folder-and-shows-a-directory-listing-or-empty-state.html` |
| 上一轮 handoff | `docs/handoff-2026-12-11-w23-webview2-debug-port-forwarding.md` |
| 待办台账 | `docs/open-items-2026-11-24.md` |
| 上一轮 e2e 日志（对照） | `.superpowers/sdd/wdio-w23-baseline-update-20261211.log`、`…-verify-…log`（均 7/7） |

## 附录 A · 本轮盘上回读数字

全部数字见 §5.5（同一份回读，附录不重复抄写，避免两处漂移）。对应的盘上产物：

| 产物 | 路径 |
|---|---|
| 门禁日志 | `.superpowers/sdd/gate-check-b61.log` |
| e2e 首次跑日志（6/7，红在 navigator-page） | `.superpowers/sdd/wdio-b61.log` |
| e2e 完整路径日志（7/7，含构建入口） | `.superpowers/sdd/wdio-b61-full.log` |
| e2e 构建日志 | `.superpowers/sdd/build-e2e-binary.log` |
| release 构建日志 | `.superpowers/sdd/cargo-build-release.log` |
| 工作树状态快照 | `.superpowers/sdd/git-status-b61.txt` |

> 收口纪律：§5.5 与本附录的数字**全部是当场回读盘上产物**后写入的；
> 若某项与早先记录不一致，以**盘上现值**为准并在该处标注订正（本次订正了 debug 二进制 mtime）。
