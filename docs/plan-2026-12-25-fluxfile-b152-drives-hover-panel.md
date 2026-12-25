# 批次 152 计划：原生壳「驱动」侧栏悬停面板（首批页面覆盖）

- 日期：2026-12-25
- 仓库：`F:/soft/00selfmade/FluxFile`，版本 5.1.3（未升版）
- 上游：`docs/handoff-2026-12-25-fluxfile-b151-ctrl-a-pass.md` §6 第 1 项
- 裁决来源：`docs/ui-parity-spec-slint-rewrite.md` §9.0（用户 2026-12-25 逐组确认）

## 1. 目标

把原生壳左轨「驱动」从**整页占位卡**改成**侧栏悬停面板**，与旧版形态一致。
判定标准：**功能等价、布局接近即可**，不逐像素对齐。

## 2. 范围（已裁决，不要扩大）

做：

- 悬停左轨「驱动」图标展开面板；移出面板与左轨后收起。
- 面板内容：标题「驱动」＋ 数量；盘符行（图标 / 盘符短标签 / 名称，空名称退回挂载点）；空态文案。
- 行为：点击某行 ⇒ 在导航器页打开该盘符；中键 ⇒ 新标签打开；Esc / 左方向键 ⇒ 关闭面板。
- 面板内的点击**不能**被 §6.12 的气泡遮罩吃掉（遮罩只覆盖左轨带与标题栏带，面板属于内容区浮层）。
- **地址栏建议气泡打开时不展开面板**（两个浮层互斥）。

不做（明确排除）：

- 容量条 / 已用总量、挂载对话框、网络共享扫描（`scan_network_shares`）、设备热插拔事件监听。
- 其它三个占位（dashboard / personal / remote）本棒不动。
- 整页形态。

## 3. 已知事实（探查已确认，不必重查）

- 占位现状：`src-tauri/ui/app-shell.slint:404-425`，单个 `Rectangle` 覆盖四个未改写页面分支（`:410` 的 `visible` 条件、`:418` 的居中 `Text`）。
- 页面切换：`components/nav-sidebar.slint:31` 已登记 `{ page: "drives", label: "驱动", commands: Icons.hard-drive }`；`active-index` 在 `:33`；`select-page` 在 `app-shell.slint:456-460`。
- 数据源：Rust 侧已有 `dir_reader::drives::get_system_drives() -> Result<Vec<DriveInfo>, String>`（`src-tauri/src/dir_reader/drives.rs:21`），`DriveInfo` 含 `path` / `mount_point` / `name` / `drive_type`（含 `"Network"` / `"WSL"`）/ `is_removable`。**直接调函数，不必走 tauri command**。
- 旧版参考实现：`src/modules/nav-sidebar/components/drives-nav-panel.vue`（226 行）。显示名口径 = `stripDriveLetterSuffix(name) || mount_point`；短标签 = `getDriveShortLabel(mount_point)`；图标 = WSL 专用图标 / 网络 / 可移动 / 普通硬盘。
- 写法套路：页面不持有状态，数据由 Rust 经 `in property <[T]>` 模型传入（`navigator-page.slint:26-38`），回调逐级转发给 `AppShell` 同名 `callback`（`navigator-page.slint:46-66`、`app-shell.slint:165-178`）；Rust 侧 `ui.set_entries(slint::ModelRc::new(slint::VecModel::from(entries)))`（`native_ui.rs:1842`），回调绑定是 `run_native_ui` 内一整段扁平 `ui.on_xxx(...)`（`native_ui.rs:2134` 起）。**没有 per-page 注册点**，本棒不要顺手重构这层结构（避免扩大风险面）。
- 图标：`src-tauri/ui/icons.slint:13` 已有 `hard-drive` 路径数据；网络 / U 盘 / WSL 图标若缺，按现有 `icons.slint` 的路径数据风格补。

## 4. 实施步骤

1. `models.slint` 增加 `DriveEntry` struct（`path` / `mount-point` / `short-label` / `display-name` / `icon-kind`），字段命名沿用现有 struct 风格。
2. 新增 `src-tauri/ui/components/drives-nav-panel.slint`：标题＋数量＋行列表＋空态；行是 `TouchArea`（**每个 `TouchArea` 都要同步规格 §6.12.7 机器清单，否则 `npm run verify:scrim` 会红**）；暴露 `callback drive-clicked(string)` / `drive-middle-clicked(string)` / `close-requested()`。
3. `nav-sidebar.slint`：给「驱动」项加悬停展开/移出收起的回调（`drives-hover-changed(bool)`）；保持 `select-page` 行为不变（悬停不切路由）。
4. `app-shell.slint`：挂载面板（放在占位 `Rectangle` 之外、左轨右侧），把回调转发到 `AppShell`；面板可见时置一个 `in-out property <bool> drives-panel-open`；**气泡打开时不展开**（在气泡开合处加互斥判断）。占位卡对 `drives` 分支不再显示（或显示但被面板覆盖——以「不出现整页占位文案」为准）。
5. `native_ui.rs`：启动时调 `get_system_drives()` 填模型；接 `on_drive_clicked`（导航到该路径，沿用导航器现有打开目录的通路）、`on_drive_middle_clicked`（新标签）、`on_close_requested`。
6. 门禁：`npm run check`（含 `verify:scrim`）全绿；`cargo test --lib native_ui::tests` 不退步。
7. **统一打包一次**：`scripts/build-release.cmd`（日志重定向到文件、不挂 stdout 管道），产物落 `release/`。
8. 真机验收（复用 `.superpowers/sdd/b149-probe.ps1` ＋ `b151-accept.ps1` 的模式）：悬停展开 / 移出收起 / 点行打开 / 中键新标签 / Esc 关闭 / 气泡开时不展开 / 空态（空态可用「把盘符列表置空」的夹具或跳过并在文档记为未验）。**用户数据按「先杀进程 → 再 restore」处理，备份看字节数。**

## 5. 风险与回退

- 遮罩冲突：面板在左轨右侧展开，属于内容区浮层；验收必须确认「气泡开时点面板行」不会被遮罩吃掉。
- `verify:scrim` 对账：新增 `TouchArea` 必须同步 §6.12.3 / §6.12.4 / §6.12.7 三处，否则门禁红。
- 回退：本棒只动 `src-tauri/ui/**` 与 `src-tauri/src/native_ui.rs`；不涉及用户数据格式，出问题直接 `git checkout` 这两处即可。

## 6. 收尾

- 规格 §6.12 补本批证据；台账 `docs/open-items-2026-11-24.md` 追加批次行；产出 `docs/handoff-2026-12-25-fluxfile-b152-*.md`。
- 未验边界要写清（如空态、WSL 盘符、中键新标签在真机上是否验到）。

## 7. 实施中的偏差与补充（2026-12-25 记录，代码定稿前）

### 7.1 Slint 1.16 的 `changed` 处理器不接受元素路径

原写法 `changed drives-panel.hovered => {}` / `changed ta.has-hover => {}` **解析直接失败**（`i-slint-compiler-1.16.1/parser/element.rs` 的 `parse_changed_callback` 只接受单个标识符），连带 `slint!` 宏产出的 `FileEntry` / `PopupItem` 类型消失 ⇒ Rust 侧 73 个编译错误。

**采用的替代**（已落地、已编译通过）：

| 位置 | 做法 |
| --- | --- |
| `components/nav-rail-item.slint` | 叶子组件自持 `out property <bool> hovered: item-area.has-hover;`，80ms `Timer` 轮询，变化时抛 `callback item-hover-changed(string, bool)` |
| `components/drive-row.slint` | 同构，25ms `Timer` 轮询（指针从左轨跳到行上并立刻点击时不能丢点击），抛 `callback row-hover-changed(int, bool)` |
| `components/drives-nav-panel.slint` | 面板级 `out property <bool> hovered`（行悬停或面板空白区命中即为真），40ms `Timer` 轮询上报 `callback hover-changed(bool)` |
| `components/nav-sidebar.slint` | 聚合为 `out property <string> hovered-page` 并向上抛 `callback nav-item-hover-changed(string, bool)` |
| `app-shell.slint` | 消费回调；面板开合用 `in-out property <bool> drives-panel-open` + 400ms `drives-close-timer`（跨越左轨与面板之间的 5px 间隙） |

**已确认可用**：`PointerEvent` 只有 `button` / `kind` / `modifiers` / `is_touch`，**没有位置字段** ⇒ 不能靠坐标判定点了哪一行；`TouchArea.has-hover` 存在（Slint 自带 widgets 大量使用）。

### 7.2 与旧版口径对齐后的三处修正

1. **点「驱动」不能切页**：旧版 Vue 的驱动按钮挂在 `Tooltip` 里、**没有点击行为**；原生壳若照旧 `select-page("drives")`，而内容区的整页占位卡已对 `drives` 分支隐藏 ⇒ **点一下就白屏**。已在 `app-shell.slint` 的 `select-page` 里对 `page == "drives"` 直接 `return`（不改当前页）。
2. **`--native-ui-active=drives` 同步作废**：`ACTIVE_PAGES` 去掉 `"drives"`，该值退回 `navigator`，避免命令行启动进白屏页。
3. **中键不在本棒开新标签**：原生壳**还没有标签页条**（`NavState` 里只有目录 / 前进后退历史），故 `on_drive_middle_clicked` 等价于左键（同样在导航器打开），并在本文件与台账记为「新标签属后续批次」。

### 7.3 验收探针新增「只移鼠标不点」动作

旧探针 `.superpowers/sdd/b149-probe.ps1` 没有「移动指针不点击」的动作，悬停面板无从触发。新增：

- `Probe140` 增 `SetCursorPos` / `GetCursorPos` P/Invoke；
- `Move-At(X, Y)`：客户区物理像素 → `ClientToScreen` → 真实光标移动 ＋ 再补一条 `WM_MOUSEMOVE`（winit 只在位置真的变化时才发 `CursorMoved`）；
- 动作 `mmove:<命名点>` 与 `mmovexy:<逻辑x>,<逻辑y>`；
- 命名点新增 `away-panel`（移出面板用）、`drives-panel` / `drives-row-0` / `drives-row-1`。

### 7.4 面板几何（逻辑像素，供探针与文档共用）

左轨项：`panel` 在 `x/y = 6`，项在 `y = 56 + 40*i`，故「驱动」（i=4）绝对 `y = 222`、`x = 13..41`（折叠态 28px 宽）⇒ 探针点 `(27,236)` 正好命中。面板：`x = sidebar-width + 4 = 46`、`y = 222`、宽 `260`；表头 `228..258`，第 i 行 `y = 258 + 34*i`（行高 32 + 间距 2）⇒ 行 0 中心 `274`、行 1 中心 `308`。左轨右缘 `41` 与面板左缘 `46` 之间有 **5px 间隙**，靠 160ms 宽限期跨越。

