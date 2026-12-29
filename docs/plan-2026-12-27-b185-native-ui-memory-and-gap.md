# 计划 · 批次 185（2026-12-27）：原生壳 `--native-ui` 隔离沙箱实测与功能缺口评估

## §1 背景与目标

接批次 184 交接 §6 与用户指令：

1. 在隔离桌面沙箱用已装 5.1.4 启动 `--native-ui`（Slint 原生壳）实例，实测其进程数与内存（WS / Private），与 WebView2 模式对比；
2. 产出原生壳 vs Vue 界面功能缺口清单；
3. 评估是否切换默认入口。

本轮产品代码零改动，不打包、不提交、不推送、不发版。

## §2 约束

- 用户运行中的 `fluxfile.exe` pid 34620 不得被杀（该实例命令行无参数，走默认 Vue + WebView2 入口）。
- 不直接运行会 `Stop-Process -Name fluxfile` 的既有脚本（`b159-userdata.ps1` / `b180-probe.ps1` / `b180-run-accept.ps1`）。
- 只停自己启动的沙箱进程树；沙箱结束后核对真实用户数据快照，有变化立即从备份恢复。
- `.superpowers/sdd/*.ps1` 必须纯 ASCII；中间产物落 `_acceptance/b185-native-memory/` 与 `.superpowers/sdd/`。
- 不读跨项目交接卡 `LATEST.md`。

## §3 执行步骤与结果

1. **自写沙箱测量脚本** `.superpowers/sdd/b185-measure.ps1`（纯 ASCII）：
   - 用 `CreateDesktopW('FluxFileB185')` 建私有桌面，`CreateProcessW`（`lpDesktop=WinSta0\FluxFileB185`）启动
     `D:\Program Files\FluxFile\fluxfile.exe --native-ui --native-ui-dir="F:\soft\00selfmade\FluxFile\_acceptance\b185-native-memory\fixture"`；
   - 启动前快照并备份 `%APPDATA%\com.fluxfile.app` / `com.sigma-file-manager.app` 的根级文件与 `user-data` 目录（114 个文件）；
   - 进程树按 `Win32_Process.ParentProcessId` BFS 取全部后代，采样 WS / Private / Handles，共 3 次（启动后 4 s 首采，间隔 8 s）；
   - 只停自己启动的进程树（跳过启动前已存在的别家 pid），关闭私有桌面；
   - 结束时比对数据快照，有变化则从备份恢复。
2. **首跑收尾缺陷与修复**：首跑采样数据已经拿到（pid 166008，1 进程，WS 78.1 MB / Private 24.3 MB），但收尾 `$treeIds.ToArray()` 在「只有一个进程」时因 `Get-DescendantIds` 返回标量 `Int32` 而抛错，`trap` 未停进程、数据恢复未执行。
   修复：`@(Get-DescendantIds ...)` 包数组、`trap` 中补「只停自己进程树」、`Copy-Item -LiteralPath (Join-Path $bk '*')` 改为 `-Path`。
   随后人工只停沙箱 pid 166008（命令行匹配 `b185-native-memory`），并把唯一变化的 `user-extensions.json` 从备份恢复。
3. **干净重跑**：`pwsh -NoProfile -File .superpowers/sdd/b185-measure.ps1 *> .superpowers/sdd/b185-measure.out.txt`，`EXIT=0`，日志尾行 `MEASURE_DONE`。
4. **缺口清单取证**：只读检索 `src/router/routes.ts`、`src-tauri/src/native_ui.rs`、`src-tauri/ui/**/*.slint`、`src/modules/*`、`src/localization/messages/ch.json`。

## §4 实测结果（已装 5.1.4，日志 `.superpowers/sdd/b185-measure.out.txt`）

| 指标 | 原生壳 `--native-ui`（批次 185 实测） | 默认 Vue + WebView2（批次 184 实测） |
| --- | --- | --- |
| 进程数 | **1**（仅 `fluxfile.exe`，无 `msedgewebview2` 子进程） | 7（主进程 + WebView2 browser / gpu / network / storage / renderer / crashpad） |
| WS 合计 | **78.1 MB**（三次采样 78.0 / 78.1 / 78.1） | 约 785.6 MB |
| Private 合计 | **24.3 MB**（24.2 / 24.2 / 24.3） | 约 728.3 MB |
| Handles | 479 | 未采 |
| 其它 | stderr 0 字节；沙箱桌面存在可见窗口（`Window Class:vis=1`）；启动前 pid 34620 未动，`TREE_STOPPED left=0 other_fluxfile_after=34620`；数据变化 1 个文件（`user-extensions.json`，626,485 B 注册表缓存重写）已恢复 | — |

按 b184 数值对比：WS 约减少 **707.5 MB（约 90.0%）**，Private 约减少 **704.0 MB（约 96.7%）**，进程数 7 → 1。

## §5 缺口清单（对照 `src/router/routes.ts`、`native_ui.rs`、`src-tauri/ui/`、`src/modules/*`）

| 能力域 | Vue 界面现状（证据） | 原生壳现状（证据） | 优先级 |
| --- | --- | --- | --- |
| 基础文件操作（新建文件夹 / 重命名 / 删除 / 复制 / 剪切 / 粘贴） | `src/modules/navigator`（2,330,971 B / 258 文件）具备完整文件管理 | `native_ui.rs` `menu_items()` 只有 4 项（打开 / 复制路径 / 打开路径… / 刷新）；关键词 `new_folder` 0、`paste` 0；`SHORTCUT_IDS` 仅 6 个（前进/后退/上一级/刷新/全选/取消选择） | P0 |
| 全局搜索界面 | `src/modules/global-search`（98,251 B / 10 文件） | 工具栏 `search-clicked()` 回调未接到 Rust（规格 §6.12.6 已记 #4 分享 / #5 状态中心 / #6 搜索无回调）；只落盘 5 个 `globalSearch.*` 设置键，无搜索 UI / 索引调用 | P0 |
| 工具栏分享 #4 / 状态中心 #5 / 搜索 #6 | `lan-share`（19,464 B，工具条按钮 + 替换对话框）、`status-center`（38,040 B） | `window-toolbar.slint` 有按钮外观，`app-shell.slint` 只接线拖拽 / 最小化 / 最大化 / 关闭；无 lan-share / status-center 模块 | P1 |
| 多标签 / 工作区 | `tab-bar`（38,373 B / 7 文件）；设置「选项卡」分类 `tabsWorkspaces` | 设置 `tabs` 分类只覆盖「默认启动目录」（更改 / 重置按钮），无标签栏、无多标签回调 | P1 |
| 扩展系统与设置「拓展功能」 | `extensions`（1,042,630 B / 186 文件）+ 路由 `/extension/:fullPageId`；设置页「拓展功能」分类 | 设置侧栏有 `extensions` / `experimental` 两个分类名，但 `settings-page.slint` 的 `visible: root.category ==` 仅覆盖 general / appearance / shortcuts / tabs / search / storage / stats / remote / about（无 extensions / experimental 内容区，仍是占位） | P1 |
| 应用更新与变更日志 | `app-updater`（25,004 B / 3 文件）、`changelog`（28,733 B / 3 文件） | 原生壳回调只有 `open-link` / `copy-version-info`，无更新检查 / 下载 / 变更日志页面 | P1 |
| 快捷预览 / 打印视图 / 主页 | 隐藏路由 `/quick-view`（60,352 B）、`/print-view`（18,796 B）、`/home`（158,477 B） | `ACTIVE_PAGES` 仅 navigator / dashboard / remote / settings 四页，无对应页面 | P2（快捷预览可升 P1） |
| 归档只读浏览（5.1.4 新增功能） | Vue 侧 5.1.4 已提供（CHANGELOG 5.1.4「归档只读浏览」） | `native_ui.rs` 中 `zip` / `archive` / `extract` / `compress` 命中均为 0，无压缩包处理 | P1 |
| 本地化 / 语言切换 | 17 个语言包 `src/localization/messages/**`，设置含语言分类 | `native_ui.rs` 中 `locale` / `language` / `i18n` 命中 0；Slint 文案硬编码中文（如设置分类 `"常规"`） | P2 |
| 外观（图标主题 / 缩放 / 字体 / 视觉效果） | `themes`（105,365 B）、`icon-theme`（30,012 B）、settings 98 文件 | 原生壳有主题 id、密度、列表/网格视图、隐藏文件开关与固定 43 图标（`icons.slint`） | P2 |
| 设置持久化 | `user-settings.json` | 已写 23 个共享键 `NATIVE_SHELL_SETTING_KEYS`（`native_ui.rs:1445`）到 `user-settings.json`，覆盖 nativeShell.* / globalSearch.* 等；Vue 其余设置键未接 | P2（非缺口但需逐键对齐） |
| 远程管理 | `src/modules/remote`（214,269 B / 31 文件） | 原生壳已有独立 remote 页（SFTP / FTP / FTPS + SMB 网络驱动器、表单 / 冲突 / 删除失败 / 主机密钥对话框） | 非缺口（本轮未逐项复验） |

## §6 评估结论

- **不建议现在把默认入口切换到原生壳**。内存收益明确（1 进程、78.1 MB WS，对比 7 进程、785.6 MB WS），但 P0 缺口（基础文件操作、全局搜索）会让日常文件管理不可用；P1 缺口（多标签、扩展、更新、工具栏三按钮、归档浏览）也会造成能力回退。
- **建议**：5.1.4/5.1.5 保持 `FluxFile.lnk`（默认 Vue + WebView2）与 `FluxFile 原生界面.lnk`（`--native-ui` 可选入口）并存；先按缺口清单补 P0 + P1（建议顺序：基础文件操作 → 全局搜索 → 工具栏分享/状态中心/搜索接线 → 多标签 → 扩展与设置占位分类 → 更新/变更日志 → 归档只读浏览），全部真机验收通过后再评估把默认入口切到原生壳（或首次启动提供入口选择）。
- 备注：原生壳启动同样会重写共享用户数据里的注册表缓存 `user-extensions.json`，切换入口不改变数据目录契约（`com.fluxfile.app`，legacy `com.sigma-file-manager.app`）。

## §7 未验证 / 风险

- 本次只测「空闲启动后 4 s / 12 s / 20 s」三个采样点，未测大目录浏览、远程传输、归档浏览等负载下的内存，也未做长时间泄漏观察。
- 本机 DPI 168（×1.75）；只测了默认渲染器（未传 `--native-ui-renderer`，按 `native_ui.rs` 注释默认 software），未测 femtovg。
- 未在沙箱桌面截图留证；窗口存在由 `EnumDesktopWindows` 的 `Window Class:vis=1` 与 stderr 0 字节推断。
- 缺口清单基于静态代码检索（回调 / 关键词 / 模块体积），未逐项在沙箱中点击对照。
- 无产品代码改动，未重跑 `npm run check`。

## §8 收口清单

- 计划：本文件。
- 交接：`docs/handoff-2026-12-27-fluxfile-b185-native-ui-memory-and-gap.md`。
- 规格：`docs/ui-parity-spec-slint-rewrite.md` §6.12.5 新增批次 185 证据段；§6.12.6 边界表更新「原生壳内存与进程数未实测」并新增「默认入口评估结论 / 缺口清单」两行。
- 台账：`docs/open-items-2026-11-24.md` 末尾追加三行（批次 185 记录 / 交接 / 产物与日志）。
- 证据：`.superpowers/sdd/b185-measure.ps1`、`.superpowers/sdd/b185-measure.out.txt`、`_acceptance/b185-native-memory/`（fixture / backup-b185）。
