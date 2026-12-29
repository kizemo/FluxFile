# 批次 194 计划：原生壳远程页双击自检 ＋ `.7z` / `.tar` 归档真机样本

> 接 `docs/handoff-2026-12-28-fluxfile-b192-native-extension-page.md` §6 第 2 项
> 与 `docs/handoff-2026-12-27-fluxfile-b185-native-ui-memory-and-gap.md` §6 第 6 项
> （b185 §3.2 缺口清单 P1 行「归档只读浏览」）。
> 前序：b191 已建归档只读浏览页并给**本地**文件列表 ＋ 网格卡片做了 400ms 双击自检。

## 1. 目标与边界

**目标两件事**：

1. **把 `remote-page.slint` 的行双击从 Slint 原生 `double-clicked` 迁到 TouchArea 内自检**（与 b191 的本地列表 / 网格卡片同一套实现），消掉「远程列表里双击打不开」这一类与本地列表不一致的缺陷；
2. **补 `.7z` / `.tar` 的真机样本**：后端早已支持这两种格式（见 §2），但至今没有在真机上跑过一份真实样本，本批把样本做出来并验通。

**边界**：

| 不做 | 理由 |
| --- | --- |
| 改后端归档解析 | `archive::formats::BROWSABLE_ARCHIVE_SUFFIXES` 已含 `.tar/.7z/.rar` 等 11 种后缀，`archive::browse` 的 `collect_tar_entries` / `collect_sevenz_entries` / `collect_rar_entries` 分支已在位。本批是**接线与样本验证**，不是新写解析器。 |
| 加密归档 | `archive::browse` 明写「加密归档（7z 加密头 / rar 加密头）无法只凭元数据列出条目」，本批样本**一律不加密**。 |
| 解压 / 提取 / 预览文件内容 | 归档页是只读的目录树浏览页（b191 设计），本批不改。 |
| 改 Vue 端 / 升版 / 发版 / 提交推送 | 同 b193：需用户授权，本批不执行。 |

## 2. 现状盘点（读码结论）

- `src-tauri/ui/components/remote-page.slint:530-538` 是**全仓最后一个**还在用原生 `double-clicked` 的地方：
  ```
  file-area := TouchArea {
      mouse-cursor: pointer;
      clicked => { root.entry-selected(file.path); }
      double-clicked => { root.entry-activated(file.path); }
  }
  ```
  b191 已在 `components/file-browser-list-view.slint:65-106` 与 `components/file-browser-grid-card.slint` 用「400ms 窗口自检」替换了原生双击，**远程页漏改**。
- 为什么原生 `double-clicked` 不可靠：Slint 的延迟按压转发会在每次按压时 `click_state.reset()`，Flickable 内的行拿不到双击事件（b191 真机已实证）。
- 后端归档能力：
  - `src-tauri/src/archive/formats.rs` 的 `BROWSABLE_ARCHIVE_SUFFIXES`（11 种，含 `.tar` / `.7z` / `.rar`），注释声明与前端 `src/utils/archive-paths.ts` 对齐，是**单一来源**；
  - `src-tauri/src/archive/browse.rs` 已有 `collect_tar_entries` / `collect_sevenz_entries` / `collect_rar_entries` 分支（`sevenz-rust2 = 0.20.2`，**纯 Rust 解析，运行期不依赖外部 7-Zip**）；
  - `native_ui.rs` 的 `is_browsable_archive` / `archive_suffix_matches` / `open_archive_path`（走 `crate::archive::browse::read_archive_dir(&full, false, true)`）与 `on_entry_activated` 的归档分支都已就位。
- ⇒ **后端不缺能力，缺的是真机样本**（本批补齐）。

## 3. 实现方案

### 3.1 `components/remote-page.slint`

1. 组件根加三个属性：`click-window` / `last-click-index` / `last-click-path`；
2. 加两个交替 `Timer`（`interval: 400ms`，分别在 `click-window == 1/2` 时运行，到期清状态）；
3. 加 `function handle-row-click(index: int, path: string)`：同窗口内同索引 ＋ 同路径的第二次 `clicked` ⇒ 清状态并 `root.entry-activated(path)`，否则记录并翻转窗口；
4. 行内的 `file-area`：`clicked` 改为「先 `entry-selected(file.path)` ＋ 再 `root.handle-row-click(i, file.path)`」，**删掉 `double-clicked` 绑定**。

**不新增 `TouchArea` 声明**（`file-area` 原地改）⇒ §6.12.7 inventory 的声明数不变（`remote-page.slint` 仍为 9，全仓仍 112）。

### 3.2 真机样本

在沙箱夹具目录（`_acceptance\b194-archive\fixture`）下放：

| 文件 | 生成方式 | 内容 |
| --- | --- | --- |
| `sample.7z` | `7z.exe a sample.7z payload\*`（choco 的 7-Zip） | `payload/docs/readme.txt`、`payload/data/notes.txt` |
| `sample.tar` | `tar.exe -cf sample.tar payload` | 同上（同一棵目录树） |

两条样本刻意用**同一棵目录树**，这样归档页里的行数、条目名可以逐字对比。

## 4. 验证装置

| 环节 | 命令 / 装置 | 判据 |
| --- | --- | --- |
| Slint 单测 | `scripts\build-release.cmd cargo-test reports\b194-cargo-test-native_ui.log native_ui` | 退出码 0 |
| 全量门禁 | `npm run check` | 退出码 0（`SLINT_UI_OK files=51 components=41 icons=43`、`SCRIM_OK files=40 touchareas=112 shell=13 inventory=40 rail=54 rightEdge=138` 计数不变） |
| 打包 | `scripts\build-release.cmd cargo-build-release reports\b194-build-release.log`（后台，**不挂 stdout 管道**） | 退出码 0 |
| 真机验收 | `.superpowers\sdd\b186-accept.ps1 -Exe <release exe> -OutDir _acceptance\b194-archive -Tag b194 -Actions "..." -Active navigator` | `PROBE_EXIT=0` / `OWN_PID_GONE=True` / `OTHER_FLUXFILE_AFTER pids=34620` / `APP_ERR_BYTES=0` / `RESTORE mismatches=0` |

真机验收要证明的：

1. 远程/本地列表里的行**双击能打开**（`dclickxy` 动作一次，两次按压 400ms 内落在同一行）⇒ 归档页出现、条目树可见；
2. `.7z` 与 `.tar` 两份样本**都能进归档页**且条目名一致；
3. 「返回」能回到原目录；
4. 全程不碰用户正在运行的实例（pid 34620），用户数据零残留。

> 坐标口径提醒：`-Actions` 的 `clickxy` / `dclickxy` 用**逻辑 CSS 像素**，探针内部 ×1.75；且**含左侧 48px rail 偏移**（设置页分类项中心 `(154, 128 + 36·i)`，例如 `about` i=10 → y=488）。

## 5. 收口清单

1. 新建 `docs/handoff-2026-12-28-fluxfile-b194-native-remote-double-click-archive-samples.md`；
2. 规格 `docs/ui-parity-spec-slint-rewrite.md`：§6.12.4 归档浏览页行补 `.7z` / `.tar` 证据、§6.12.5 增批次 194 证据段、§6.12.6 增未闭合边界（加密归档不支持 / 归档页只读）、§6.12.7 inventory 复核；
3. 台账 `docs/open-items-2026-11-24.md` 末尾三行；
4. plan / handoff 随文档落盘（**未获授权前不 commit**）。
