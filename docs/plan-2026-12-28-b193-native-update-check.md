# 批次 193 计划：原生壳「关于」页在线更新检查 ＋ 变更日志联动

> 接 `docs/handoff-2026-12-27-fluxfile-b185-native-ui-memory-and-gap.md` §6 第 5 项
> 与 `docs/handoff-2026-12-28-fluxfile-b192-native-extension-page.md` §6 第 1 项
> （b185 §3.2 缺口清单 P1 行「应用更新 / 变更日志」）。
> 前序：b190 已建内嵌变更日志页，b191 已建归档只读页，b192 已建扩展详情页；本批只做「更新检查」这一侧。

## 1. 目标与边界

**目标**：原生壳设置页「关于」分类接入后端已有的在线更新检查能力，让用户在原生界面里能问一句「有没有新版本」，并且**问完一定看得见结果**（成功 / 已是最新 / 失败三种结局都要有可见反馈）。

**边界（本批明确不做）**：

| 不做 | 理由 |
| --- | --- |
| 自动检查更新（启动即查 / 定时查） | Vue 端有 6 小时轮询 ＋ 10 分钟冷却；原生壳接入自动轮询需要额外的持久化状态与退避逻辑，收益不足以在本批承担风险。本批只做**手动「检查更新」按钮**，状态行如实显示「尚未检查」。 |
| 下载并安装更新包 | 后端 `download_release_installer` 已有下载 ＋ sha256 校验，但它依赖 Tauri 的事件发射（`tauri::Emitter`）向前端推进度；原生壳在 Tauri 启动前接管进程、没有 `AppHandle`，推不了进度事件。本批给出「查看发布页」入口，由用户在浏览器里下载。 |
| 改动 Vue 端 | 本批只动原生壳（Slint ＋ Rust）。 |
| 升版 / 打 tag / 发版 / 提交推送 | 需用户授权，本批不执行。 |

**与变更日志的联动**：更新区新增「查看更新说明」按钮（仅在检测到新版本时出现），直达 b190 已建的**内嵌变更日志页**；「更新日志」入口因此从「项目链接」区的一个普通链接，升级成「检查结果 → 说明」的一条通路。

## 2. 现状盘点（读码结论）

- 后端已完备：`src-tauri/src/app_updater.rs` 的 `check_for_updates(current_version)`（L601，`#[tauri::command] pub async fn`）实现「主源 `www.aiec.fun/fluxfile/version.json` → 失败回落 GitHub releases API」，返回 `UpdateCheckResult`（L43）：`update_available` / `latest_version` / `release_url` / `installer_download_url` / `installer_file_name` / `notes` / `pub_date` / `sha256` / `source`。
- **原生壳尚未接线**：`native_ui.rs` 里没有任何更新检查调用；`lib.rs:549` 只把命令注册给 Vue 端。
- 关于卡现状：`components/settings-page.slint` 的 about 卡（L1151）高 304px，已有 `app-version-label` / 三个项目链接按钮 / 「复制版本信息」；**没有任何更新相关控件**。
- 原生壳与 Tauri 无耦合：`native_ui.rs` 全文**没有一处 `tauri::`**（grep 验证），因此更新检查必须自己起异步运行时，不能借 `tauri::async_runtime`。
- 链接白名单现状：`on_open_link`（`native_ui.rs:6932`）只放行 `https://github.com/kizemo/FluxFile` 前缀与 `https://www.aiec.fun` **完全相等**；而站点清单的 `release_url` 是 `https://www.aiec.fun/fluxfile/` ⇒ 放行规则必须扩到该站前缀，否则「查看发布页」点了没反应。

## 3. 实现方案

### 3.1 Slint 侧（`components/settings-page.slint`）

1. 新增 5 个 `in property` ＋ 1 个 `callback`：
   `update-status-label` / `update-notes-label` / `update-release-url` / `update-available` / `update-checking`，回调 `check-for-update()`。
2. about 卡高度 304px → 452px，底部新增「在线更新」区：
   - 分隔线 ＋ 标题「在线更新」；
   - 状态行（`update-status-label`，单行 elide）；
   - 按钮行：`检查更新`（始终可见，标签在检查中切成「检查中…」）／`查看发布页`（`update-available` 时可见，调用 `open-link(update-release-url)`）／`查看更新说明`（`update-available` 时可见，调用 `open-changelog()`）；
   - 更新说明正文（`update-notes-label`，两行 wrap ＋ elide）。
3. **不新增 `TouchArea` 声明**：按钮一律用本文件既有的 `ActionButton` 组件 ⇒ §6.12.7 inventory 的声明数不变（`settings-page.slint` 仍为 5，全仓仍 112）。

### 3.2 外壳侧（`app-shell.slint`）

新增同名 5 个 `in property` ＋ `callback check-for-update()`，绑定到 `SettingsPage` 并把子页回调转给根；Rust 侧通过 `AppShell` 的 setter 回写状态。

### 3.3 Rust 侧（`native_ui.rs`）

- 纯函数（便于单测）：
  - `update_status_text(check, current_version) -> String`：已是最新 / 发现新版本 / 失败三种文案；
  - `update_notes_preview(notes) -> String`：更新说明截断到 220 字符并补省略号；
  - `is_allowed_external_url(url) -> bool`：把 `on_open_link` 的白名单提成可测函数，并**把 `https://www.aiec.fun` 扩成前缀放行**（站点 `release_url` 带路径）。
- 异步检查：`start_update_check(app, state)` → 立刻把状态行写成「正在检查更新…」并置 `update-checking` ⇒ 后台 `std::thread::spawn` 里建 `tokio::runtime::Builder::new_current_thread().enable_all()` 并 `block_on(check_for_updates(版本号))`（**不碰 `tauri::async_runtime`**，避免 `cargo test --lib` 的 `STATUS_ENTRYPOINT_NOT_FOUND` 红线），结果用 `slint::invoke_from_event_loop` 回写 UI ＋ `push_toast`。
- **失败必须让用户看见**（AGENTS.md 铁律）：网络失败 / 双源失败都走 error toast ＋ 状态行写「检查失败：…」，绝不静默。

## 4. 验证装置

| 环节 | 命令 / 装置 | 判据 |
| --- | --- | --- |
| 类型 + lint + 单测 + 校验 | `npm run check` | 退出码 0 |
| Slint 单测 | `cargo test native_ui` | 0 failed（b192 基线 61 passed） |
| 门禁计数 | `node scripts/verify-slint-ui.mjs` / `verify-scrim-coverage.mjs` | `SLINT_UI_OK files=51 components=41 icons=43` / `SCRIM_OK files=40 touchareas=112 shell=13 inventory=40 rail=54 rightEdge=138` |
| 打包 | `scripts\build-release.cmd cargo-build-release`（后台，**不挂 stdout 管道**，日志重定向到 `reports/b193-build-release.log`） | 退出码 0，产物落到 `src-tauri\target\release\fluxfile.exe` |
| 真机验收 | `.superpowers\sdd\b186-accept.ps1`（隔离沙箱，`-OutDir _acceptance\b193-update`，`-Actions` 用逻辑像素） | `PROBE_EXIT=0` / `OWN_PID_GONE=True` / `OTHER_FLUXFILE_AFTER pids=34620`（**不碰用户实例**）/ `APP_ERR_BYTES=0` / `RESTORE mismatches=0` |

真机验收要证明的三件事：
1. 「关于」分类里点「检查更新」→ 状态行变成真实结果（本机当前 5.1.4 vs 站点 5.1.3 ⇒ 预期「已是最新版本」）；
2. 同一动作弹 toast（成功或失败都要看得见）；
3. 整个过程不碰用户正在运行的实例，用户数据零残留。

## 5. 收口清单

1. 新建 `docs/handoff-2026-12-28-fluxfile-b193-native-update-check.md`；
2. 规格 `docs/ui-parity-spec-slint-rewrite.md`：§6.12.4 增「关于页更新区」行、§6.12.5 增批次 193 证据段、§6.12.6 增未闭合边界（自动检查 / 下载安装包 / 自动触发时机）、§6.12.7 inventory 计数与条目对齐；
3. 台账 `docs/open-items-2026-11-24.md` 末尾三行；
4. 本文件（plan）随交接一并入库（**未获授权前不 commit**）。
