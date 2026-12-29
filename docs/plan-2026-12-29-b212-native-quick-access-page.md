# 批次 212 计划：原生壳「快速访问」页（修掉左轨入口内容区空白）

> 批次编号 212 ｜ 日期 2026-12-29 ｜ 版本不变（5.1.4 已发布，本批不改版本号）
> 上一棒：批次 211（`docs/handoff-2026-12-29-fluxfile-b211-winget-and-tar-regression.md`）
> 触发：用户 2026-12-29 指令「继续推进下一阶段任务，如需要进行方向选择，不要询问，自动采用你的推荐方案」＋「更换 webview2 的完成进度如何了？」

## 1. 背景：「更换 WebView2」这条主线的进度盘点

项目里「更换 WebView2」指的是**把默认界面从 Vue + WebView2 换成原生 Slint 壳**（原生壳 1 进程 / WS 78.1 MB，Vue 侧 7 进程 / WS 785.6 MB，见 §6.12.6 批次 185 实测）。用户本轮直接问这条线的进度，因此本轮先做**盘上事实盘点**，再补其中一项真实缺口。

盘上核对 `src-tauri/src/native_ui.rs` 与 `src-tauri/ui/**` 后的结论：

| 批次 185 清单项 | 现状 | 证据 |
| --- | --- | --- |
| P0 基础文件操作 | **已闭合** | `menu_items()` 10 项：打开 / 新建文件夹 / 复制 / 剪切 / 粘贴 / 重命名 / 删除 / 复制路径 / 打开路径… / 刷新 |
| P0 全局搜索界面 | **已闭合** | `run_global_search` + `search-page.slint` + 工具栏搜索按钮（批次 186） |
| P1 工具栏 #4/#5/#6 | **已闭合** | `toolbar-share-clicked` / `toolbar-status-center-clicked` / `toolbar-search-clicked`（批次 186） |
| P1 多标签 / 工作区 | **已闭合** | `NavState.tabs` + `tab-bar.slint`（批次 189） |
| P1 扩展页 | **已闭合** | `extension-page.slint` + `set_extension_rows`（批次 192） |
| P1 应用更新 / 变更日志 | **已闭合** | `run_update_check` + `changelog-page.slint`（批次 190 / 193） |
| P1 归档只读浏览 + 写操作 | **已闭合** | `archive-page.slint` + `archive/write.rs`（批次 191–208） |
| P2 快捷预览 / 打印视图 / 主页 | 未闭合 | Vue `quick-view.vue` 56 KB、`print-view.vue` 18 KB、`home.vue` |
| P2 本地化 / 外观扩展 | 未闭合 | 原生壳文案硬编码中文 |
| **默认入口指向原生壳** | **未闭合** | 仍需 `--native-ui` |

⇒ 批次 185 的清单已经**明显过期**，P0 与绝大部分 P1 都已闭合。但盘上核对时发现**一处批次 185 没记的真实缺陷**：

## 2. 本批的真实缺陷：左轨「快速访问」点进去内容区空白

- `src-tauri/ui/components/nav-sidebar.slint` 的左轨第 2 项是 `{ page: "dashboard", label: "快速访问" }`。
- `app-shell.slint` 的 `select-page` 只把 `drives` / `personal` 提前 return（它们是悬停面板），`dashboard` 会正常走 `root.active-page = "dashboard"`。
- 但 `app-shell.slint` 的页面区**没有任何 `active-page == "dashboard"` 的分支** ⇒ 点「快速访问」后内容区整个空白。
- 同时 `native_ui.rs` 的 `ACTIVE_PAGES` 里含 `"dashboard"` ⇒ `--native-ui-active=dashboard` 同样落到空白页。

这是「原生壳替代 WebView2」这条主线上的**真实可见缺陷**：Vue 侧 `/dashboard` 是一个完整页面（54 KB 的收藏 / 快速访问 / 标签页），原生壳点了却什么都没有。

## 3. 本批目标与范围

给原生壳补上「快速访问」页，读的是 Vue 侧同一份数据（`user-stats.json` 的 `favorites` ＋ `favoriteCategories`）⇒ 两边看的是同一批收藏。

- 左侧 220px 分类列：「全部」＋用户自建的收藏分类，每行带条目数。
- 「未分类」虚拟分区：分类被删掉后落在这儿的收藏（`categoryId` 为空），**有内容时才出现**（与 Vue 侧 `dashboard.vue` 的 `favoriteSections` 口径一致）。
- 右侧收藏条目列：图标＋名称，顶部显示「共 N 项」/「没有收藏项」。
- 点左侧分类行切换右列；点右侧收藏条目 ⇒ 导航器页跳到该目录 ＋ success toast「已打开收藏」；目标不是目录 ⇒ error toast「打开失败」。
- 收藏名的口径与 Vue 侧一致：`alias` 为空串或纯空白时回退成文件名（`src/utils/favorite-display-name.ts`），不显示空名。
- **只读**：不做增删改，不写 `user-stats.json`，不动用户数据。

## 4. 执行项

1. `src-tauri/ui/models.slint`：新增 `FavoriteCategoryRow`（id / name / count / selected）与 `FavoriteRow`（name / path / is-dir）。
2. `src-tauri/ui/components/dashboard-page.slint`（新文件）：两栏页面，2 处 `TouchArea` 声明（分类按钮组件 ＋ 条目行）。
3. `src-tauri/ui/app-shell.slint`：导入组件与两个模型；新增 4 个属性（`favorite-categories` / `favorite-category-count` / `favorites` / `favorite-count`）＋ 2 个回调（`favorite-category-selected` / `favorite-activated`）；页面区挂载 `DashboardPage`，`visible: root.active-page == "dashboard"`。
4. `src-tauri/src/native_ui.rs`：
   - `slint!` 块导入/导出两个新模型；
   - `parse_favorites`（解析 `user-stats.json`；会探磁盘判断条目是目录还是文件，因此**不是纯函数**，已在注释里写明）、`load_favorites`（读文件）、`favorite_category_rows` / `favorite_rows`（构造两栏的行）、`refresh_favorite_models`（填模型）；
   - `DashboardState` 记住选中的分类；
   - 启动时读一次收藏；两个回调接线（选分类重填模型；打开收藏跳导航器页）；
   - 6 条单测：解析顺序、「全部」行与计数、按分类过滤、空 alias 回退文件名、无分类条目进「未分类」行、坏 JSON 不 panic。
5. 规格书 `docs/ui-parity-spec-slint-rewrite.md`：§6.12.4 补「快速访问页」行；§6.12.7 机器清单补 `dashboard-page.slint`（2 处 TouchArea）；§6.12.6 的缺口清单行按盘上事实重估并标注批次 212 闭合项。
6. 收口：全量门禁 → 台账 → 交接文档 → 事实快照 → 提交并推送。

## 5. 通过判据

- `cargo test --lib` 全量通过，退出码 0（用例数应从 2231 增至 2237）。
- `npm run check` 全绿（含 `verify:scrim` 对账与 `verify:slint-ui`）。
- 原生壳左轨点「快速访问」不再空白：页面显示「全部」行 ＋ 用户收藏条目。
- 台账与 `docs/ui-parity-spec-slint-rewrite.md` 与盘上状态一致。

## 6. 已知边界

- 本批只做**只读**的快速访问页：新增 / 删除 / 拖拽排序收藏仍是缺口（Vue 侧有完整实现）。
- 原生壳仍**不是默认入口**（需 `--native-ui`）：切默认入口要等 P2 缺口（快捷预览 / 打印视图 / 主页 / 本地化）闭合后再评估。
- 真机验收需要 `tauri build` 打包产物（原生壳界面改动必须走打包产物验收）；本批先过门禁与 Rust 单测，真机取证视打包耗时安排。
