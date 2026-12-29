# 计划 · 批次 184（2026-12-27）：5.1.4「内存超 300M / 未用新 UI 架构 / 仍有多个 WebView2 进程」原因核查与下一步行动

## 1. 触发

用户在 5.1.4 升级后检查测试时提出：内存占用量仍然超过 300M，没有采用新 UI 架构，仍然有多个 webview2 进程；要求检查并解释原因、分析进一步行动。

## 2. 约束

- 不改产品代码；不杀用户正在运行的 5.1.4 实例（本轮实测 pid 34620）；不动用户真实数据；不 commit / push / 发版。
- 真机验收一律走 `npm run tauri:build` 产物 + 隔离桌面沙箱；本轮只做只读取证，未起新实例。
- 收工须更新：本计划、`docs/handoff-2026-12-27-fluxfile-b184-default-entry-and-memory-diagnosis.md`、规格 §6.12.5 / §6.12.6、台账 `docs/open-items-2026-11-24.md` 末尾三行。

## 3. 核查方法与证据（只读）

| 项 | 方法 | 结果 |
| --- | --- | --- |
| 已装版本 | 安装目录 `D:\Program Files\FluxFile\fluxfile.exe` 文件版本 + SHA256 | 5.1.4，SHA256 `18C9FE2FE4573080C7C4A2B243B5E53CE26170CA288BC10875D4A7CA8AB172CE` |
| 用户实例启动方式 | `Win32_Process` 取 pid 34620 命令行 | `"D:\Program Files\FluxFile\fluxfile.exe"` **无参数** |
| 进程树与内存 | `Win32_Process` 过滤 `fluxfile.exe` / `msedgewebview2.exe` 取 `WorkingSetSize` / `PrivatePageCount` | 共 7 个进程（主进程 + WebView2 browser / gpu / network / storage / renderer / crashpad）；主进程 113.4 MB WS，**renderer 344.4 MB WS / 284.8 MB Private**，合计约 785.6 MB WS / 728.3 MB Private |
| WebView2 参数 | browser 进程命令行 | 已带 `--js-flags=--max-old-space-size=128 --disable-background-networking --disable-component-update --disable-sync --no-first-run` |
| 开始菜单快捷方式 | `WScript.Shell.CreateShortcut` 读两个 `.lnk` | `FluxFile.lnk` 无参数；`FluxFile 原生界面.lnk` 参数 `--native-ui` |
| 入口代码 | `src-tauri/src/main.rs:21`、`src-tauri/src/native_ui.rs:249-336` | 只有参数含 `--native-ui` 才进 Slint 原生壳（否则 line 313 `if !enabled { return false; }` 回退默认 `fluxfile_lib::run()`） |
| 原生壳覆盖面 | `native_ui.rs:163`、`src/router/routes.ts`、规格 §6.12.5 / §6.12.6 | `ACTIVE_PAGES = navigator / dashboard / remote / settings`；Vue 可见路由 navigator / dashboard / settings，另有隐藏路由 home / quick-view / print-view / extension-page；设置页曾记录有占位分类（选项卡 / 搜索 / 实验性 / 拓展功能，见批次 124 / 128 台账） |

## 4. 结论（根因）

1. **「没采用新 UI 架构」**：5.1.4 的 Slint 原生壳（`--native-ui`）是**可选第二入口**，不是默认入口。用户通过普通快捷方式 / exe 直接启动，参数为空 ⇒ 走 Tauri + WebView2 的 Vue 界面。「FluxFile 原生界面」快捷方式才带 `--native-ui`。
2. **「仍然有多个 WebView2 进程」**：WebView2（Chromium）本身就是多进程架构，只要走 Vue 界面就必然有 browser / GPU / network / storage / renderer / crashpad 等进程；只有进入 Slint 原生壳才不会拉起 WebView2。
3. **「内存仍超 300M」**：Vue 界面下单个渲染进程就约 344 MB（工作集），整棵进程树约 786 MB。`--max-old-space-size=128` 只约束 JS 堆，不约束 Chromium 原生内存 / 图片解码 / DOM 等；5.1.4 的「隐藏到托盘挂起主 webview」只降低**后台**占用，窗口可见时不会挂起，也不改变内存结构。

## 5. 进一步行动（待下一棒执行 / 判断）

- **A（建议先做，b185）**：在隔离桌面沙箱用已装 5.1.4 启动一次 `--native-ui`（独立 PID，测完只杀自己启动的进程），记录进程数、各进程 WS / Private，与 WebView2 模式同机对比；同时产出「原生壳 vs Vue 界面能力缺口清单」（逐项核对设置页占位分类、全局搜索、标签页、扩展功能、快速预览 / 打印视图、归档浏览、设置持久化是否与 Vue 共用同一份 `user-settings.json`）。**在拿到实测数字与缺口清单之前，不切换默认入口。**
- **B（治本，待 A 通过后）**：把默认入口切到原生壳（普通 `FluxFile.lnk` 加 `--native-ui`，旧 Vue 界面保留为可选入口「经典界面」快捷方式），并补齐缺口。
- **C（治标，不推荐单独采用）**：继续压缩 WebView2 内存（已有 JS 堆上限 / 挂起 / 缩略图缓存上限等），无法消除多进程与渲染进程的数百 MB 底噪，只能作为过渡。

## 6. 本轮产出

- 本计划
- `docs/handoff-2026-12-27-fluxfile-b184-default-entry-and-memory-diagnosis.md`
- `docs/ui-parity-spec-slint-rewrite.md`：§6.12.5 新增批次 184 证据段、§6.12.6 边界表新增行
- `docs/open-items-2026-11-24.md` 末尾三行
