# b195 · 归档页只读文本预览（原生壳 P2 首个可验收闭环）

> 批次：195
> 日期：2026-12-28
> 上游：批次 194（远程页双击迁移 + `.7z` / `.tar` 真机样本）
> 状态：计划已定，待实现 → 门禁 → 打包 → 真机验收 → 收口

---

## 1. 背景

原生 Slint 壳在批次 191 有了「归档只读浏览页」：能列出归档内的目录与文件，能逐级进入、能返回，
但**文件条目点了只弹一句「暂不支持预览」**。也就是说，归档页目前只能看目录结构，看不到内容。

批次 194 已经在远程页上把「单击选中 / 双击打开」的语义跑通（双击用 TouchArea 内的 400ms 窗口自检，
不用 Slint 原生 `double-clicked`）。归档页还停留在「单击就打开目录」的老语义上，与远程页、文件浏览器、
旧 Vue 端都不一致。

按 P2（归档只读增强 → 归档预览 / 写操作）的路线，本批要交付**第一个可验收闭环**。

## 2. 目标

1. 归档页行语义统一为「**单击选中 / 双击打开**」，与远程页（批次 156 / 194）一致。
2. 双击归档内的**文件条目**能打开一个**只读文本预览面板**，显示解码后的正文。
3. 双击**目录条目**仍进入子目录（既有行为不变）。
4. 预览面板可关闭；关闭后回到列表，选中态仍在。
5. 全流程在 release 打包产物上真机验通，并留下截图与日志。

## 3. 范围

### 3.1 本批做

- 归档内**文本**条目的只读预览（不落盘、不解压到临时目录）。
- 多编码解码：UTF-8 严格 → GB18030 → Shift_JIS → Big5 → Windows-1252。
- 二进制判定与提示、超长文本截断提示。
- 行选中高亮 + 双击自检。

### 3.2 本批不做（留给 b196）

- **写操作**：把选区解压到目标目录。`extract_archive_selection_to_directory()` 已经就位，
  但原生壳目前**没有目录选择器**（`DialogPurpose` 只有 `OpenPath` / `DefaultDirectory`），
  需要另设计「解压到…」的入口与目标目录选择，属于下一个闭环。
- 图片 / 音视频等二进制预览。
- 归档内文件的「用系统默认程序打开」。
- `.rar` 真机样本（仍只有后缀匹配与单测）。

### 3.3 为什么不把写操作放进本批

写操作要写用户磁盘，且目标目录没有选择器 ⇒ 一旦点错就可能把文件落到意外位置。
预览是纯只读、零破坏风险，可以先闭环、先验收；写操作留到有目录选择器之后做。

## 4. 交互设计

### 4.1 行语义

| 操作 | 结果 |
| --- | --- |
| 单击行 | 选中该行（`Theme.palette.state-selected` 高亮），**不打开** |
| 双击目录行 | 进入该目录（列表换成子目录内容，选中态清空） |
| 双击文件行 | 打开只读预览面板 |
| 预览面板「关闭」 | 关闭面板，回到列表，选中态保留 |

单击 / 双击的区分沿用批次 194 的做法：TouchArea 内自检 **400ms 窗口**，
两个 `Timer` 交替使用，每来一次点击就重开窗口；窗口内第二次点击命中同一行即判为双击。

> 不用 Slint 原生 `double-clicked`：`Flickable` 内的滚动会让 `click_state` 被 reset，
> 原生双击在列表里不可靠（批次 194 已验证）。

### 4.2 预览面板

- 位置：覆盖列表区右侧（宽度 `min(640px, 62% 宽)`），左侧仍能看到列表。
- 顶栏：文件名（13px / 600）、副标题（大小 · 编码，11px / muted）、右侧「关闭」按钮。
- 主体：可滚动文本（`Flickable` + `wrap: word-wrap`），范式照抄 `extension-page.slint`。
- 底部提示行：
  - 超长 ⇒ 「内容较长，仅显示前 512 KB。」
  - 二进制 ⇒ 「这是二进制文件，无法预览文本内容。」
  - 空文件 ⇒ 正文区显示「（空文件）」。

## 5. 后端设计

### 5.1 新模块 `src-tauri/src/archive/preview.rs`

```rust
pub const MAX_PREVIEW_BYTES: usize = 512 * 1024;   // 预览上限
const BINARY_SNIFF_BYTES: usize = 8 * 1024;        // 二进制嗅探只看开头

pub struct ArchivePreview {
    pub name: String,      // 条目名
    pub path: String,      // 归档协议路径
    pub text: String,      // 解码后的正文（二进制为空）
    pub encoding: String,  // 编码名称
    pub size: u64,         // 原始大小
    pub truncated: bool,   // 是否被上限截断
    pub binary: bool,      // 是否二进制
}

pub fn preview_archive_entry(path: &str) -> Result<ArchivePreview, String>;
```

- 读取复用 `archive::browse::read_archive_entry_bytes(path, Some(MAX_PREVIEW_BYTES))`
  （格式无关：zip / tar / tar.gz / tar.bz2 / tar.xz / 7z / rar 全部可用）。
- 大小复用 `archive::browse::stat_archive_entry(path)`；失败则退回已读字节数。
- 解码顺序：UTF-8 严格 → GB18030 → Shift_JIS → Big5 → Windows-1252；
  UTF-8 因「末尾被截断」失败时，只截到 `valid_up_to()` 再收尾，不误判成别的编码。
  用 `encoding_rs::Encoding::decode()`，`had_errors == false` 才接受。
- 二进制判定：前 8 KB 内出现 `0x00` ⇒ 二进制。
- `archive/mod.rs` 加 `pub mod preview;`。

### 5.2 `native_ui.rs`

- `on_archive_entry_open(index)` 语义改为「双击打开」：
  - 目录 ⇒ 原有逻辑，进入子目录；
  - 文件 ⇒ 调 `open_archive_preview()`，**替换掉原来的「暂不支持预览」toast**。
- 新增 `on_archive_preview_close()` ⇒ `set_archive_preview_visible(false)`。
- 新增 `fn open_archive_preview(app, state, index)`：
  - 取 `NavState.archive` 里该索引的行，取其协议路径 `entry.path`；
  - 调 `preview_archive_entry()`；成功 ⇒ 填标题 / 副标题 / 正文 / 提示并显示面板；
  - 失败 ⇒ `push_toast(app, state, "无法预览", &message, "error")`。

## 6. 前端（Slint）设计

### 6.1 `src-tauri/ui/components/archive-page.slint`

- 新属性：`selected-index: int`（页内状态，`in-out`）、`preview-visible: bool`、
  `preview-title` / `preview-subtitle` / `preview-body` / `preview-note`（`string`）。
- 新回调：`preview-close()`。
- 行 `TouchArea` 的 `clicked` 改为：先 `root.selected-index = i;`，再 `root.handle-row-click(i, row.path);`。
- 新增批次 194 同款双击自检：`click-window` / `last-click-index` / `last-click-path` +
  两个交替 `Timer` + `function handle-row-click(index, path)`，命中时调 `root.entry-open(index)`。
- 行背景：`hover` 优先，其次 `selected-index` 命中用 `state-selected`。
- 预览面板整体用 `if root.preview-visible : Rectangle { ... }` 条件渲染。
- **不新增 `TouchArea` 声明**：预览面板的「关闭」按钮复用本文件已有的 `PageButton` 组件
  （该组件自身已含 1 个 `TouchArea` 声明，实例化不新增声明）⇒ 本文件声明数仍为 2。

### 6.2 `src-tauri/ui/app-shell.slint`

- 新属性：`archive-preview-visible` / `archive-preview-title` / `archive-preview-subtitle` /
  `archive-preview-body` / `archive-preview-note`。
- 新回调：`archive-preview-close()`；`archive-entry-open(int)` 复用为「双击打开」。
- `ArchivePage` 实例接线新增属性与回调。

### 6.3 规格 §6.12.7 inventory

本批**不新增 `TouchArea` 声明** ⇒ `archive-page.slint` 的声明数仍为 2、全仓仍为 112，
inventory 区块**无需改动**（收口时复核一次即可）。

## 7. 验收方案

### 7.1 夹具

沿用批次 194 的样本（同一棵目录树、同一份正文，便于对比）：

```
_acceptance/b195-archive/fixture/sample.7z     (264 B)
_acceptance/b195-archive/fixture/sample.tar    (4,608 B)
```

包内结构：`payload/data/notes.txt`（26 B）、`payload/docs/readme.txt`（27 B），
正文分别是 `b194 archive sample\nnotes\n` 与 `b194 archive sample\nreadme\n`。

### 7.2 动作串（归档轮）

```
wait:8000; mshot:b195-base; dclickxy:390,180; wait:2500; mshot:b195-7z-root;
dclickxy:300,118; wait:1500; mshot:b195-7z-payload;
dclickxy:300,118; wait:1500; mshot:b195-7z-data;
dclickxy:300,118; wait:2000; mshot:b195-preview;
clickxy:940,72; wait:1200; mshot:b195-preview-closed;
clickxy:186,72; wait:1200; clickxy:106,72; wait:1000; winstate
```

判据：

| 断言 | 含义 |
| --- | --- |
| `b195-7z-root` | 归档根列表出现 `payload` |
| `b195-preview` | 预览面板出现，正文含 `b194 archive sample` |
| `b195-preview-closed` | 面板消失，回到列表 |

> 坐标口径（批次 194 实测）：客户端坐标含左侧 48px rail；列表行 0 的命中点 y ≈ 118，
> 行高 44px；「返回」= (106,72)、「上级」= (186,72)。

### 7.3 门禁

- `npm run check` ⇒ 退出码 0（含 `verify-scrim-coverage` / `verify-slint-ui`）。
- `scripts\build-release.cmd cargo-build-release` ⇒ 退出码 0，日志重定向到文件，
  **不挂 stdout 管道**，同一 task_id 用 `task_output` 跟到终态。

## 8. 收口清单

1. `docs/plan-2026-12-28-b195-native-archive-preview.md`（本文件）。
2. `docs/handoff-2026-12-28-fluxfile-b195-native-archive-preview.md`。
3. 规格 `docs/ui-parity-spec-slint-rewrite.md` §6.12.4（归档浏览页行）、§6.12.5（批次 195 证据段）、
   §6.12.6（归档页行状态）、§6.12.7（inventory 复核，预期无改动）。
4. 台账 `docs/open-items-2026-12-24.md`（实际文件名 `docs/open-items-2026-11-24.md`）末尾三行。
5. 任何 commit / push / 升版 / 发版**须先获用户授权**，本批不执行。

## 9. 风险与已知坑

| 风险 | 处置 |
| --- | --- |
| 双击自检把「双击」误判成两次单击 | 400ms 窗口 + 同索引同路径才判双击；验收截图逐帧确认 |
| 预览正文很长把面板撑爆 | `Flickable` 滚动 + 512 KB 上限 + 截断提示 |
| `Flickable` 内双击被 `click_state.reset()` 打断 | 不用原生 `double-clicked`，页内自检（批次 194 已验证） |
| Windows-1252 兜底把乱码当文本 | 先判二进制（前 8 KB 有 `0x00`），再解码 |
| 验收夹具建在 `%TEMP%` 下会被全局搜索忽略规则剪掉 | 夹具放在 `_acceptance/` 下（仓库内） |
| release 构建把 `SFM_E2E_DATA_DIR` 编译掉 | 真机验收走「备份 → 夹具 → 验收 → 恢复」 |
