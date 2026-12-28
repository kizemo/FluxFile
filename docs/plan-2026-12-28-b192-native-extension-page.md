# b192 原生壳扩展详情页（只读）计划

- 日期：2026-12-28
- 基线：`f9b23082`（b182–b191 原生壳批次已提交）
- 依据：`docs/handoff-2026-12-27-fluxfile-b185-native-ui-memory-and-gap.md` §3.2 / §6；`docs/handoff-2026-12-27-fluxfile-b189-b191-native-tabs-changelog-archive.md` §6；`docs/handoff-2026-12-27-fluxfile-b188-native-settings-extensions-experimental.md`。

## 1. 目标

在原生 Slint 壳（`src-tauri/ui/`）里补上「拓展功能」卡片的下钻只读详情页：点击扩展行进入 `active-page == "extension"` 页面，展示该扩展的 manifest 元数据（描述 / 发布者 / 许可证 / 分类 / 权限 / 激活事件 / 贡献命令 / 仓库 / 本地来源 / 安装时间 / 自动更新），点「返回」回到设置页的「拓展功能」分类。

Vue 端 `/extension/:fullPageId`（`src/modules/extensions/pages/extension-page.vue`）是 iframe 宿主；原生壳没有 WebView iframe 与扩展运行时，因此定位为**只读详情页**，不改写 `user-extensions.json`、不启停扩展、不安装/卸载。

## 2. 范围

### 2.1 新增

- `src-tauri/ui/components/extension-page.slint`：
  - SPDX 头 + 注释；`import { Theme } from "../theme.slint";`；
  - 文件内私有 `component PageButton inherits Rectangle`（1 个 `TouchArea`，复用 changelog-page 写法）；
  - `export component ExtensionPage inherits Rectangle`：
    - 属性 `extension-name` / `extension-id` / `extension-version` / `extension-enabled` / `extension-body`；
    - 回调 `back()`；
    - 顶部 48px 栏：`PageButton`「返回」、扩展名（13px 600）、`id · 版本 x` 副标题（11px muted）、右侧「已启用 / 已停用」徽标（64x24）；
    - 下方 `Flickable` 内 `body-text := Text { wrap: word-wrap; }`，`viewport-height: body-text.height`、`interactive: body-text.height > self.height`。
  - 不新增 Slint struct（不碰 `models.slint` 与 `native_ui.rs` 的两处 import/export 列表）。

### 2.2 修改

- `settings-page.slint`：新增 `callback extension-selected(string);`；扩展行 `Rectangle` 加 hover 背景与行内 `row-touch := TouchArea`（`clicked => root.extension-selected(row.id)`）。TouchArea 声明 4 → 5。
- `app-shell.slint`：import `ExtensionPage`；新增 5 个 `in property`（`extension-name` / `extension-id` / `extension-version` / `extension-enabled` / `extension-body`）；新增 `callback extension-selected(string)` / `callback extension-back()`；SettingsPage 转发；挂载 `ExtensionPage`（`visible: root.active-page == "extension"`）；占位页 `visible` 追加 `&& root.active-page != "extension"`。
- `native_ui.rs`：
  - 新增 `struct ExtensionDetail { name, id, version, enabled, body }` 与纯函数 `extension_detail_from_registry(text: &str, id: &str) -> Option<ExtensionDetail>`；
  - 新增 `show_extension_page(app, state, id)`：注册表读不到 / 找不到 id 时 toast 报错并保持当前页；成功则写 5 个属性并 `set_active_page("extension")`；
  - 回调接线：`on_extension_selected` → `show_extension_page`；`on_extension_back` → 回设置页 `extensions` 分类；
  - 单测 +2（正常解析 + 空/缺失容忍）。

### 2.3 门禁与规格同步

- `scripts/verify-slint-ui.mjs`：`REQUIRED_FILES` 不加 `extension-page.slint`（与 changelog/archive/tab-bar 做法一致）⇒ components 仍 41；files 50 → 51。
- `scripts/__tests__/slint-ui-gate.test.mjs`：`info.files` 50 → 51。
- `scripts/__tests__/scrim-coverage.test.mjs`：按 `node ./scripts/verify-scrim-coverage.mjs --report` 实测改 `info.files` / `info.touchareas` / `inventory` 期望。
- `docs/ui-parity-spec-slint-rewrite.md`：§6.12.4 新增「扩展详情页」行；§6.12.5 追加批次 192 证据段；§6.12.6 追加边界行；§6.12.7 inventory 新增 `extension-page.slint | 1` 并把 `settings-page.slint` 4 → 5。

## 3. 验收判据

1. `node ./scripts/verify-slint-ui.mjs` 与 `node ./scripts/verify-scrim-coverage.mjs` 通过。
2. `scripts/__tests__/{slint-ui-gate,scrim-coverage}.test.mjs` 通过。
3. `cargo test native_ui` 通过（含新增扩展详情单测）。
4. `cargo build --release`（`scripts/build-release.cmd cargo-build-release`）成功。
5. 隔离沙箱真机验收：设置页 →「拓展功能」→ 点第一行扩展 → 详情页出现（扩展名 / id·版本 / 已启用徽标 / 正文含多段字段）→ 点「返回」回到设置页「拓展功能」。
6. `npm run check` 全绿。

## 4. 不动项

- 不改 `models.slint`、不新增 struct。
- 不写 `user-extensions.json`、不启停扩展、不启动扩展运行时。
- 不触碰用户正在运行的 FluxFile 实例（pid 34620）。
- 不做 commit / push / 升版 / 打 tag / 发版（需用户再次授权）。
