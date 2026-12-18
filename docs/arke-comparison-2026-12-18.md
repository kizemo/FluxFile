# Arke × FluxFile 差异分析与借鉴清单

- 日期：2026-12-18
- 对象仓库：<https://github.com/Koimsurai/Arke>（AGPL-3.0，Rust + GPUI，17.7k star，Windows 文件管理器）
- 本仓库：FluxFile 5.1.2（GPL-3.0-or-later，Tauri 2 + Vue 3 + Rust 后端）
- 取证方式：Arke 侧浅克隆（仅树结构，1552 个文件）+ 官方文档 `docs/architecture.md`、`docs/features.md`、`docs/search.md`、README；FluxFile 侧直接读 `src-tauri/src` 源码与 `docs/open-items-2026-11-24.md` 台账。**未在本机安装 Arke 做实机对比。**

> **许可红线（先看这条）**
> Arke 是 **AGPL-3.0**，FluxFile 是 **GPL-3.0-or-later**。直接移植 Arke 代码会强制本项目升为 AGPL-3.0；
> 而 AGPL 的网络条款对本项目的**内置 MCP 服务器**（对外提供交互）尤其敏感。
> 因此本清单全部按「**只借鉴行为与设计，不复制代码（clean-room 重实现）**」给出，落地时需在提交信息与文档中标注来源。

---

## 一、体量与架构对照

| 维度 | Arke | FluxFile | 差异含义 |
|---|---|---|---|
| UI 框架 | GPUI（Zed 的框架），**原生自绘** | Tauri 2 + WebView2 + Vue 3 | Arke 的一切「快」都建立在原生渲染上；FluxFile 无法低成本对标 |
| 语言/形态 | 纯 Rust，单 exe | TS/Vue 前端 + Rust 后端 | 逻辑分层不同 |
| 仓库规模 | 1552 文件 / 11 个 crate：app 478、ui 251、platform 142、core 140、indexd 26、remote 26、formats 13、video 6、video-host 6、lang 2、notes 2 | `src-tauri/src` 约 60 个模块；`global_search` 一个子系统就 13 个文件（约 600 KB 源码） | FluxFile 搜索子系统已相当重 |
| 平台 | Windows 为主，Linux 预览中，macOS 未定 | Windows + Linux | 平台覆盖 FluxFile 更广 |
| GPUI 的代价 | 自带 `third_party/gpui-pre-windows`（27 个文件）等补丁，靠 `cargo xtask gpui-patches check` 校验 | — | 说明「换 GPUI」不是一条捷径 |
| 依赖方向 | `core ← remote/ui/platform ← app`，单向且由 Cargo 强制 | 前端/后端/扩展三层，边界靠约定 | Arke 的依赖方向检查值得抄 |

Arke 的分层（`docs/architecture.md`）：`arke-core`（目录模型/排序/过滤/索引/归档）、`arke-remote`（SFTP/WebDAV/FTP/手机，统一在 `Fs` trait 后面）、`arke-ui`（设计系统）、`arke-platform`（系统调用，跨系统用同一份中立类型）、`arke-indexd`（**可选搜索服务**：Windows 走 NTFS MFT + USN journal，Linux 走 fanotify）、`arke-app`（界面与粘合）。

---

## 二、可借鉴项（按 收益/成本 排序，逐条给出证据）

### P0-1 删除路径：整目录一次提交给 Windows shell 引擎

- **Arke**：README 明确「Big folders go to the Recycle Bin at once on local drives, since Windows doesn't check every file first」，实测 20,011 个文件进回收站 **0.2 s**（资源管理器 22.0 s）。
- **FluxFile 现状**：`src-tauri/src/delete_tree.rs`（自研逐条删除 + 预扫描计量），`utils.rs:542` 走 `trash::delete`（Rust `trash` crate，逐文件）。`delete_job.rs` 只在列举/还原时用 `trash::os_limited`。
- **差距**：FluxFile 的预扫描让进度条准确（好），但预扫描 + 逐条删除让 25 万文件的树删除进入分钟级；Arke 靠「Windows 自己那份实现」拿到秒级。
- **可借鉴**：删除/送回收站改走 `SHFileOperation` / `IFileOperation` 的 Delete（带 `FOF_ALLOWUNDO`），整棵目录**一次提交**；现有预扫描降级为「仅用于显示规模与预估耗时」，不进删除热路径。保留现有 `use_trash` 开关与「文件被占用 → Delete anyway」的既有语义。

### P0-2 多文件并发复制

- **Arke**：README「Copies run several files at once」「到 Windows 网络共享是 4 个一批，并请求 SMB 压缩（对未压缩的文本/代码最有效）」；20,011 文件复制 22.2 s vs 资源管理器 208.1 s。
- **FluxFile 现状**：`copy_move_job.rs` 只有 `tokio::spawn` + `spawn_blocking` 的**单流**复制；`rayon` 全仓仅用于 `dir_size.rs` 的扫描线程池。
- **可借鉴**：引入有上限的并发复制队列——大文件单流、小文件多并发；取消语义与进度语义沿用 `delete_tree.rs` 已有的「按条目计量 + 100ms 节流」模式（这一段是 FluxFile 比 Arke 好的地方，别丢）。
- **注意**：SMB 压缩是**服务端**协商能力，客户端侧可控性有限，需实测后再决定是否写入文档承诺。

### P0-3 Everything 兼容搜索语法层

- **Arke**：`docs/search.md` 给的是完整语法表——`type:`（folder/document/image/audio/video/archive/code/app）、`ext:` 或 `*.`、`size:>10mb` / `size:1mb..10mb` / `size:large`、`dm:today|7d|2026-11`（且**日期关键字跟随界面语言**：今天/本周）、`file:` / `folder:`、`folder\name`、`content:"..."`（含 PDF 与 Office 全文）、`*` `?` 通配、`'精确匹配` 前缀。Everything 风格是明说的设计目标。
- **FluxFile 现状**：`global_search/query.rs`（181 KB）+ `scoring.rs` + `substring_scan.rs` 已有打分、中文词内匹配与过滤；README 承诺「全盘搜索带容错」「按名称/大小/日期/类型过滤」。
- **差距**：FluxFile 的过滤是自研词法，**未见** `type:` / `ext:` / `size:>10mb` / `dm:7d` 这类可组合操作符语法。
- **可借鉴**：在现有 `query.rs` 之上加一层 Everything 语法解析（成本低、纯前端/后端 query 解析改动、用户迁移成本几乎为零），并补 `content:` 全文检索（含 PDF/Office，Arke 用 `arke-formats` 解析 OOXML/EXIF/编码）。

### P1-1 NTFS 日志级索引（USN Journal + MFT）

- **Arke**：独立 crate `arke-indexd`，源码有 `mft.rs`、`usn.rs`、`changes.rs`、`service.rs`、`install.rs`（做成**可选的 Windows 服务**，可在设置里开关）。README：索引 130 万项 ReFS 盘 **10.2 s**（Everything 1.4.1 为 118 s）；C: 全盘找 `mintty.exe`（在 Windows Search 索引范围之外）**3.4 s**。
- **FluxFile 现状**：全仓 grep —— `USN` / `UsnJournal` / `MFT` / `FILE_USN` / `ChangeJournal` **0 命中**，`ReadDirectoryChangesW` 仅 1 处。即：**目录遍历 + 监听增量**，不是 NTFS 日志级。
- **可借鉴（三步走，可中断）**：
  1. 先把现有扫描器的增量做扎实（`incremental.rs` / `index_watcher.rs` 已有基础）；
  2. 加 **USN Journal 增量**：读变更日志流水（`FSCTL_READ_USN_JOURNAL` / `FILE_USN_DATA`），把「目录监听」换成「内核变更流水」，断线可回补；
  3. 加 **MFT 冷启动全量**：秒级铺满整盘，解决「刚装完 / 重启后索引为空」。
- **风险与前提**：MFT/USN 读取需要管理员或相应特权 ⇒ 必须做成**可选服务 + 明确系统改动清单 + 一键还原**。Arke 把这份清单放在 `docs/system-changes.md` 并在卸载时逐项回收 —— 这个「可审计的系统改动」做法应整体照搬（**行为与文档可借鉴，代码不可抄**）。

### P1-2 统一「路径站点」抽象（site_of）

- **Arke**：`docs/architecture.md` 的核心设计——一个 `PathBuf` 可能是三种东西：本地盘路径、远端地址（`sftp://me@host/docs`）、归档内位置（`archive://C:/docs/pack.zip!/photos`）。`off_disk(path)` / `site_of(path)` 判定种类，`RoutingFs` 分发到磁盘/服务器/归档，`RemoteShell` 只把本地路径交给系统。
- **FluxFile 现状**：后端**已经**同时处理本地、SFTP/FTP/FTPS、百度/夸克/阿里/OneDrive 网盘、归档，但这些分支散在 `file_operations.rs`、`archive/`、`remote/`、网盘登录模块里，缺一个统一概念。
- **可借鉴**：引入 `site_of(path)`（本地 / 远端 / 网盘 / 归档 四态）与统一的 `Fs` trait，把「复制、删除、预览、拖放、属性」全部按站点分派。**这是 FluxFile 当前复杂度最该收编的结构**，直接减少「网盘内不能 XX」「归档内不能 XX」这类长尾缺陷。

### P1-3 归档作为「可浏览的文件夹」

- **Arke**：`core/src/archive*`（`archive_path.rs`、`archive_fs.rs`、`edit.rs`、`zip_parallel.rs`、`sevenz.rs`、`libarchive.rs`、`bsdtar.rs`、`split.rs`）。zip/7z/tar(.gz/.xz/.bz2/.zst)/RAR **当文件夹打开**，路径栏显示 `archive://…!/photos`，有独立的标签页/历史/收藏；zip **可写**（新写一份到旁边 → 读回校验 → 才替换旧文件，所以满盘/取消/崩溃都留旧文件完好）；格式**按文件头嗅探**，扩展名只在文件头不说话时才用（`.tar` 里装 gz 也能打开）。
- **FluxFile 现状**：`src-tauri/src/archive/` 有 `compress.rs` / `extract.rs` / `formats.rs`（35 KB）/ `encoding.rs` / `jobs.rs` —— 压缩解压与格式识别齐全，但压缩包是「一次性任务」，**不是可导航的目录树**。
- **可借鉴**：落地 P1-2 的站点抽象后，把归档做成站点之一，即可让「压缩包内直接浏览 / 预览 / 拖出 / 解压单文件」成立。Arke 的「先写新文件再原子替换」是可直接照搬的**行为规范**。

### P2-1 布局编辑器（拖拽工具栏按钮与侧栏区块、可隐藏）

- **Arke**：`features.md`「Arrange the window」——把按钮和侧栏区块拖到想要的位置、藏掉不用的，`Reset all` 复原；源码 `explorer/bar_layout.rs`、`layout.rs`、`menu_layout.rs`，并有 `tests/edit_layout.rs`。
- **FluxFile 现状**：`src/modules/window-toolbar`、`nav-sidebar`、`themes` 可定制主题与背景效果，但**没有**布局编辑器；`open-items` 台账 grep「layout」仅 1 命中。
- **可借鉴**：先做轻量版（侧栏区块折叠 + 工具栏按钮显隐），再上拖拽。收益集中在重度用户。

### P2-2 Photos 视图 / 列视图

- **Arke**：Photos 视图（按原始比例不裁剪、月份在顶部、年份沿滚动条）、columns 视图（路径每一级一列）、List 视图（横向流式列）。这是 Arke 视觉辨识度最高的一张截图。
- **FluxFile 现状**：每个位置 list / grid 二选一。
- **可借鉴**：Photos 视图实现成本中等、观感收益大；columns 视图与现有「永久文件夹树」功能重叠，优先级低。

### P2-3 无障碍等价可达性

- **Arke**：原生 HWND ⇒ UI Automation 可用，`features.md` 声明文件列表/侧栏/标签/路径栏/工具栏/搜索/设置/菜单/属性窗口全部可键盘到达、F6/Shift+F6 切换区域、已用 NVDA 验证。
- **FluxFile 现状**：WebView2 技术栈下屏幕阅读器支持天然受限；`open-items` 台账 grep「accessib」「screen reader」**0 命中**，尚未进入视野。
- **可借鉴（等价可达，而非复刻 NVDA）**：所有命令有快捷键 + 命令面板可枚举（现有 command palette 已有）+ Vue 侧 aria 标注与焦点顺序 + **对外暴露一棵可枚举的无障碍/命令树**（MCP 已有雏形，可复用同一棵树给 AI 助手）。

### P2-4 第三方扩展的进程隔离

- **Arke**：`architecture.md` —— 菜单宿主与缩略图宿主是**独立进程**，把第三方 shell 扩展与解码器挡在主程序之外，「有 bug 的扩展带不走 Arke」。
- **FluxFile 现状**：有 `webview_guard`（防 WebView 挂死）、自有扩展市场（`extensions/`）、MCP 子系统；第三方扩展与 WebView 的故障域仍与主界面耦合。
- **可借鉴**：把第三方扩展/插件放进独立子进程（或 WebView + 超时熔断 + 自动拉起），延续现有 webview_guard 的工程思路。

### P2-5 给「人类键盘流」的集成 API

- **Arke**：`docs/integration.md` —— Listary / ALTRun / AutoHotkey / PowerShell 通过一个 JSON 接口读取窗口、标签页、选中项，全盘搜索并打开文件夹。
- **FluxFile 现状**：MCP 服务（6 个**只读**工具：drives / listing / search / size / favourites / devices）+ 一键接入六个助手。
- **可借鉴**：两条独立增量 —— ① MCP 从只读扩到写（复制/移动/打开），配合现有权限检查；② 额外暴露一个**本地 HTTP/JSON 端点**给 Listary 这类启动器（现有 MCP 走 stdio，不适合这类常驻小工具）。

---

## 三、明确**不该**借鉴的

1. **不换 GPUI、不重写前端**。GPUI 在 Windows 上需要 Arke 自己维护 27 个文件的平台补丁；FluxFile 的 WebView2 方案已经解决了跨平台、体积与打包问题。为性能而重写前端，收益/成本比不成立。
2. **不复制任何 Arke 代码**。AGPL-3.0 传染 + 网络条款（内置 MCP 对外交互）。只借鉴可观察的行为与设计，落地时做 clean-room 重实现并在提交里标注来源。
3. **不追求「打开文件夹就接管 Explorer」这类全量替换**。Arke 自己的接管也是实验特性且要写注册表；FluxFile 已有 `default_file_manager` 能力，保持现状。
4. **不丢弃 FluxFile 已领先的三处**（Arke 做不到或没做）：
   - **网盘直连**（百度/夸克/阿里/OneDrive 原生 API，非 alist/WebDAV 桥接）——Arke 只有 OneDrive 同步状态与 SFTP/WebDAV/FTP；
   - **目录对比与同步**（mtime→size→校验和，含「方向未决」状态）——Arke 只有「同目录两栏对比浏览」；
   - **内置 MCP + 一键接入六个 AI 助手**——Arke 明确不做 AI 集成。
   另外 FluxFile 的**逐条目计量进度 + 可随时取消**（`delete_tree.rs`）比 Arke 的做法更细，别在抄并发时丢掉。

---

## 四、建议的落地顺序

| 序 | 事项 | 理由 | 预估风险 |
|---|---|---|---|
| 1 | 删除/回收站改走 Windows shell 引擎（整目录一次提交） | 数量级差距（0.2 s vs 分钟级），改动集中在 `delete_tree.rs`/`utils.rs` | 中：需与既有「文件被占用 → Delete anyway」语义对齐 |
| 2 | Everything 兼容搜索语法层 | 纯解析层改动，用户迁移成本近零 | 低 |
| 3 | 多文件并发复制队列 | 直接对上 Arke 的 8× 复制差距 | 中：取消/进度语义要重做校验 |
| 4 | 统一 `site_of` 路径抽象 | 收编已有复杂度，减少长尾缺陷 | 高：影响面广，需排在有测试兜底时做 |
| 5 | 归档作为可浏览文件夹 | 依赖第 4 项 | 高 |
| 6 | USN 增量 + MFT 冷启动（可选服务） | 全盘搜索秒回 | 高：特权、稳定性、系统改动可审计性 |
| 7 | 布局编辑器（轻量版）→ Photos 视图 | 体验增量 | 低–中 |
| 8 | 无障碍等价可达性、扩展进程隔离、MCP 写操作 + 启动器端点 | 补齐能力面 | 低–中 |

---

## 五、已验证 / 未验证（诚实标注）

**已验证（读源码或官方文档取证）**
- Arke 仓库结构、11 个 crate 的职责与依赖方向（`docs/architecture.md` + 克隆树）
- Arke 索引服务基于 NTFS MFT + USN journal（`crates/indexd/src/{mft,usn}.rs` 存在 + README 基准）
- Arke 的删除走「不逐个文件检查」的整目录提交（README 明述 + 0.2 s 基准）
- Arke 搜索语法全集（`docs/search.md`）
- Arke 归档能力（`core/src/archive*` + features.md）
- FluxFile 无 USN/MFT 级索引（grep 0 命中）、复制为单流（`copy_move_job.rs`）、删除走 `trash` crate（`utils.rs:542`）、`rayon` 仅用于目录尺寸扫描
- FluxFile 技术栈（Tauri 2 + Vue 3 + Pinia）、许可证 GPL-3.0-or-later、当前版本 5.1.2

**未验证**
- Arke 的复制并发具体线程数与调度策略（只读到文档描述，未逐行读实现）
- Arke 读取 USN/MFT 所需的权限模型与提权路径（只读到文档描述）
- FluxFile 现有搜索是否已支持部分 Everything 操作符（只核到 `query.rs`/`scoring.rs` 的存在与 README 承诺，未逐操作符核对）
- 未在本机安装 Arke 做实机对拍；**两边的性能数字来自各自官方基准，硬件不同，不可直接互比**
- Arke 的 `docs/search.md` 未逐字校对中文版，语法细节以英文版为准

---

## 六、本轮未改动任何代码

本轮为纯调研与方案分析：未修改 `src/`、`src-tauri/`、`packages/`，未提交，未发布。
