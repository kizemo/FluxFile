# 计划 · 批次 188（2026-12-27）：原生壳设置页「拓展功能 / 实验性」两个占位分类接入真实内容

## §1 背景与目标

接批次 187 交接 §6（`docs/handoff-2026-12-27-fluxfile-b187-native-ui-dialog-selectall-and-boundaries.md`）：
原生壳（`--native-ui`）设置页左分类列表有 11 项，其中 `experimental`（实验性）与 `extensions`（拓展功能）
此前只显示一张「该分类暂未接入原生界面」的占位卡（`settings-page.slint` 末段）。
本轮把这两类接入**真实、只读**的内容：

1. **拓展功能（`extensions`）**
   - 列出已安装扩展（数据源 `%APPDATA%\com.fluxfile.app\user-data\user-extensions.json` 的
     `installedExtensions` 对象）：名称（`manifest.name`，缺省回退扩展 id）、`id · 版本 x.y.z`（缺省 `unknown`）、
     描述（`manifest.description`，缺省 `localSourcePath`）、右侧「已启用 / 已停用」徽标。
   - 头部展示「共 N 个扩展 · 扩展目录标签」；提供「刷新」（重读注册表）与「打开扩展目录」
     （若 `%APPDATA%\com.fluxfile.app\extensions` 存在则在导航器里 `navigate_to` 打开并弹 toast，
     不存在则弹错误 toast「扩展目录不存在」）。
   - **只读**：不写 `user-extensions.json`（避免与运行中的主界面 Vue 进程抢写），不提供启用/停用开关。
2. **实验性（`experimental`）**
   - 默认文件管理器**只读状态**：`default_file_manager_available()` 决定「可用/不可用（Microsoft Store 版本不可用）」，
     `is_current_default_file_manager()` 决定「已是默认 / 尚未设为默认」。原生壳在 Tauri 启动前接管进程、
     没有 `AppHandle`，因此不做写入/切换（开关留给主界面）。
   - MCP 档位**只读状态**：读 `%APPDATA%\com.fluxfile.app\mcp-access.json` 的 `mode`
     （`readOnly`→只读、`writable`→可写、`askEachTime`→每次审批，其余/缺省→关闭），文案注明
     「原生界面不启动 MCP 服务，档位来自主界面保存的配置」。
   - 提供「刷新」按钮重读上述状态。
3. 分类切换时自动刷新（`category-selected(cat)` 里对 `extensions` / `experimental` 各触发一次刷新），
   启动初始化时也刷新一次（`refresh_extensions` / `refresh_experimental_status`，接在 `refresh_known_hosts` 之后）。
4. 验收：Slint 两道门禁、`cargo test --lib native_ui`、release 构建、隔离桌面沙箱真机取证
   （打开设置页 → 切到「拓展功能」与「实验性」两分类截图核对），再跑完整 `npm run check`。
5. 收尾：本计划、交接文档 `docs/handoff-2026-12-27-fluxfile-b188-native-settings-extensions-experimental.md`、
   规格 §6.12.5 证据段与 §6.12.6 行、台账 `docs/open-items-2026-11-24.md` 末尾三行、下一棒接力 prompt。

本轮未获授权：不 `commit` / `push` / 发版 / 升版。

## §2 约束

- 用户运行中的 `fluxfile.exe` pid 34620 不得被杀；不运行会 `Stop-Process -Name fluxfile` 的既有脚本。
- 真机验收走隔离桌面沙箱（`b186-accept.ps1` + `b186-probe.ps1`），只停自己进程树；恢复真实数据
  「先杀自有进程 → 再 restore」；不覆盖 `user-extensions.json`。
- 不读跨项目交接卡。
- `.superpowers/sdd/*.ps1|*.cmd` 纯 ASCII；中间产物落 `_acceptance/b188-native-settings/` 与 `reports/`。
- `.slint` 改动必须过 `node ./scripts/verify-slint-ui.mjs` 与 `node ./scripts/verify-scrim-coverage.mjs`；
  本轮只复用既有 `ActionButton`（自带 TouchArea），**不新增 TouchArea 声明** ⇒ 计数应与 b187 持平
  （slint-ui files=47 components=41 icons=43；scrim files=36 touchareas=103）。
- 后台构建不挂 stdout 管道；长编用 `scripts/build-release.cmd cargo-build-release`（纯 ASCII、内部重定向、锁定 1.90 工具链）。
- bash 工具命令里不要 `Set-Location`。

## §3 改动清单

### 3.1 `src-tauri/ui/models.slint`

`NetworkShareRow` 之后新增：

```slint
export struct ExtensionRow {
    id: string,
    name: string,
    version: string,
    detail: string,
    enabled: bool,
}
```

### 3.2 `src-tauri/ui/components/settings-page.slint`

- import 增加 `ExtensionRow`；
- 新增属性：`in property <[ExtensionRow]> extension-rows;`、`in property <int> extension-count: 0;`、
  `in property <string> extensions-dir-label: "";`、`in property <bool> default-file-manager-available: false;`、
  `in property <bool> default-file-manager-active: false;`、`in property <string> mcp-mode-label: "";`；
- 新增回调：`extensions-refresh();`、`open-extensions-dir();`、`experimental-status-refresh();`；
- 在占位卡片之前新增两张卡片：
  - `category == "extensions"`：标题「已安装的扩展」、副标题 `共 \{root.extension-count} 个扩展 · \{root.extensions-dir-label}`、
    两个 `ActionButton`（「刷新」「打开扩展目录」）、空态文案、`Flickable` 列表（行高 64 / 间距 72），
    行内 name / `\{row.id} · 版本 \{row.version}` / detail / 右侧「已启用 / 已停用」徽标；
  - `category == "experimental"`：标题「实验性功能」、说明文字、「刷新」`ActionButton`、
    默认文件管理器状态（三元表达式）、分隔线、MCP 档位文案
    `当前档位：\{root.mcp-mode-label}（原生界面不启动 MCP 服务，档位来自主界面保存的配置）`；
- 占位卡片 `visible` 追加 `&& root.category != "extensions" && root.category != "experimental"`。

### 3.3 `src-tauri/ui/app-shell.slint`

- import 增加 `ExtensionRow`；
- 挂到 `SettingsPage`：6 个属性绑定 + 3 个回调转发；
- `category-selected(cat)` 增加 `if (cat == "extensions") root.extensions-refresh();` 与
  `if (cat == "experimental") root.experimental-status-refresh();`。

### 3.4 `src-tauri/src/native_ui.rs`

- `slint!` import/export 增加 `ExtensionRow`；
- 新增函数：
  - `extensions_registry_file_path()` = `user_data_directory()` + `user_storage_files_config().file_names.extensions`；
  - `extensions_directory()` = `app_data_base_directory().join("extensions")`；
  - `extension_rows_from_registry(text: &str) -> Vec<ExtensionRow>`：解析 `installedExtensions` 对象，
    name 空回退 id、version 缺省 `unknown`、detail 取 description 否则 `localSourcePath`、enabled 默认 false，
    按 name（小写）再按 id 排序（纯函数，便于单测）；
  - `refresh_extensions(app)`：读注册表 → `set_extension_rows` / `set_extension_count` / `set_extensions_dir_label`；
  - `refresh_experimental_status(app)`：Windows 下取默认文件管理器两项状态；MCP 档位用
    `crate::mcp::auth::load_mode_in(&base)`，映射 readOnly/writable/askEachTime/其余→关闭；
  - `open_extensions_directory(app, state)`：目录不存在 → 错误 toast「扩展目录不存在」；
    存在 → 切导航器 + `navigate_to` + toast「已打开扩展目录」；
- 回调接线：`on_extensions_refresh`、`on_open_extensions_dir`、`on_experimental_status_refresh`；
- 启动初始化：`refresh_known_hosts(&ui);` 之后追加 `refresh_extensions(&ui); refresh_experimental_status(&ui);`；
- 单测新增 2 条：`extension_rows_follow_the_installed_registry`、`extension_rows_tolerate_an_empty_or_broken_registry`。

## §4 验证记录

- **Slint 门禁（改后即刻跑）**：`node ./scripts/verify-slint-ui.mjs` → `SLINT_UI_OK files=47 components=41 icons=43`（exit 0）；
  `node ./scripts/verify-scrim-coverage.mjs` → `SCRIM_OK files=36 touchareas=103 shell=13 inventory=36 rail=54 rightEdge=138`（exit 0）。
  计数与 b187 持平（未新增 TouchArea 声明）。
- **`cargo test --lib native_ui`**：`reports/b188-cargo-test-native_ui.log` → `test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; 2129 filtered out`（b187 为 50，本轮 +2）。
- **release 构建**：`reports/b188-build-release.log` → `Finished release profile [optimized] target(s) in 8m 46s`；
  `src-tauri\target\release\fluxfile.exe` **106,270,208 B**（mtime 2026-12-27 22:39:25）。
- **沙箱真机验收**（`_acceptance/b188-native-settings/` 与 `_acceptance/b188-native-settings-b/`；日志 `reports/b188-accept.out.txt`、`reports/b188b-accept.out.txt`）：
  - b188：`-Active settings` 进设置页 → 点「拓展功能」(154,452) ⇒ `b188-extensions.png`：3 个扩展（Clipboard History `sigma.clipboard · 版本 1.0.1`、Focus Sync `kizemo.focus-sync · 版本 0.6.6`、Git Tools `kizemo.git · 版本 0.1.0`，全部「已启用」），副标题「共 3 个扩展 · C:\Users\Duanyi\AppData\Roaming\com.fluxfile.app\extensions」，按钮「打开扩展目录」「刷新」；
    点「实验性」(154,416) ⇒ `b188-experimental.png`：默认文件管理器「当前状态：FluxFile 不是默认文件管理器」、MCP「当前档位：只读（原生界面不启动 MCP 服务，档位来自主界面保存的配置）」，带「刷新」按钮。
  - b188b：实验性点「刷新」(1187,156) ⇒ `b188b-exprefresh.png`；拓展功能点「刷新」(1187,156) ⇒ `b188b-extrefresh.png`（列表仍 3 项、按钮悬停态、无报错）；点「打开扩展目录」(1075,156) ⇒ `b188b-openeddir.png`：导航器地址栏为扩展目录、列出 5 项（`.temp`、`hetima.light-themes`、`kizemo.focus-sync`、`kizemo.git`、`sigma.clipboard`）、toast「已打开扩展目录」+ 路径。
  - 两轮共同：`PROBE_EXIT=0`、`OWN_PID_GONE check=True`、`OTHER_FLUXFILE_AFTER pids=34620`（用户实例未动）、`APP_ERR_BYTES=0`、`DATA_RESTORED files=222 mismatches=0`。
  - 数据变化：`user-extensions.json` 每轮被 `startup_storage_bootstrap.rs`（既有启动迁移引导）改写，包装脚本按设计跳过不恢复（`RESTORE_SKIP_USERDATA`）；验收后核对该文件 653,015 B、JSON 合法、`installedExtensions` 仍 3 项。
- **完整门禁 `npm run check`**：**退出码 0**（`reports/b188-check.log` 21,252 B、`reports/b188-check.exit` = 0，22:49:08）：
  `Test Files 399 passed (399)` / `Tests 4508 passed (4508)` ＋ 串行 `Test Files 3 passed (3)` / `Tests 32 passed (32)`；
  `SLINT_UI_OK files=47 components=41 icons=43`、`SCRIM_OK files=36 touchareas=103 shell=13 inventory=36 rail=54 rightEdge=138`、`SLIDER_NAMES_OK sliders=10 named=10`，各 verify 全绿。

## §5 未验证 / 遗留

- 扩展目录不存在时的错误 toast「扩展目录不存在」（未构造缺失场景）。
- 零扩展 / 注册表损坏的拓展功能空态渲染（仅单测覆盖解析层）。
- 主界面改动默认文件管理器 / MCP 档位后，原生壳实验性分类点的「刷新」是否即时反映（只验证了当前真实值：不是默认、readOnly）。
- 只读设计下未接入：扩展启停 / 安装 / 卸载、市场源、扩展设置、MCP 开关、默认文件管理器切换。
