# 计划 · 批次 189–191（2026-12-27）：原生壳多标签栏 / 变更日志只读页 / 归档只读浏览

## §1 背景与目标

接批次 188 交接 §6（`docs/handoff-2026-12-27-fluxfile-b188-native-settings-extensions-experimental.md`）
与批次 185 缺口清单（`docs/handoff-2026-12-27-fluxfile-b185-native-ui-memory-and-gap.md` §3.2）的 P1 项：

1. **b189 多标签栏**：导航器页顶部 32px 通栏标签栏，芯片标题取目录末段（盘符根回退全路径），
   芯片关闭按钮 + 右侧 44px `+` 新建按钮；最后一个标签不可关闭；新建标签复制当前目录、历史清空。
2. **b190 变更日志只读页**：原关于卡「更新日志」按钮改为进入原生 `ChangelogPage`，
   内嵌 `public/changelog/ch/changelog.md`（`include_str!`，不联网），左侧 280px 版本列表、右侧所选版本正文；
   「返回」回到设置页「关于」分类。
3. **b191 归档只读浏览**：双击导航器中的可浏览归档文件（`archive::browse::BROWSABLE_ARCHIVE_SUFFIXES`，11 个后缀）
   进入原生 `ArchivePage`，只读列出归档内目录（复用 `archive::browse::read_archive_dir`）；
   点目录进入子目录、点文件 toast「暂不支持预览」；「返回」回导航器、「上级」逐层回退（根目录再点回导航器）；
   解析失败弹错误 toast 且不切页。

## §2 约束与边界

- 只做原生壳（`--native-ui`），不动 Vue 前端；不 commit / 不 push / 不升版 / 不发布。
- 新增 `.slint` 文件需同步：
  - `docs/ui-parity-spec-slint-rewrite.md` §6.12.4 元素表、§6.12.7 机器清单；
  - `scripts/__tests__/slint-ui-gate.test.mjs`（files 48 → 50，components 41、icons 43 持平）；
  - `scripts/__tests__/scrim-coverage.test.mjs`（files 37 → 39、touchareas 106 → 110、inventory 37 → 39）。
- 门禁规则：`for` 重复块内不得出现 `root.height`（改用组件独立长度属性或 `parent.height`）。
- 真机验收取隔离桌面沙箱（`.superpowers/sdd/b186-accept.ps1` + `b186-probe.ps1`，逻辑 1280×720 @ scale 1.75），
  不杀用户运行中的 FluxFile 实例；恢复真实数据前确认自有进程已退出。

## §3 任务拆解

- [x] b189：`models.slint` 加 `TabRow`；新建 `tab-bar.slint`；`navigator-page.slint` 顶部挂载并下移三列；
  `app-shell.slint` 透传 `tabs` / `tab-count` 与三个回调；`native_ui.rs` 加 `TabSnapshot`、`NavState` 三字段、
  `tab_title` / `tab_rows` / `sync_active_tab` / `tab_after_close`、`select_tab` / `open_new_tab` / `close_tab`、
  `refresh_view` 同步、启动初始化首标签、三个回调注册、三条单测。
- [x] b190：`models.slint` 加 `ChangelogEntry`；新建 `changelog-page.slint`；`settings-page.slint`
  新增 `callback open-changelog()` 并改「更新日志」按钮；`app-shell.slint` 加属性 / 回调 / 挂载 / placeholder 条件；
  `native_ui.rs` 加 `BUNDLED_CHANGELOG`、`format_changelog_title`、`clean_changelog_body`、`parse_changelog`、
  `apply_changelog_entry`、`show_changelog_page`、三个回调与两条单测。
- [x] b191：`models.slint` 加 `ArchiveRow`；新建 `archive-page.slint`；`app-shell.slint` 加属性 / 回调 / 挂载；
  `native_ui.rs` 加 `ArchiveBrowse`、`NavState.archive`、`archive_suffix_matches`、`is_browsable_archive`、
  `archive_rows`、`open_archive_path`、`on_entry_activated` 分支、三个归档回调与两条单测。
- [x] 门禁：`verify-slint-ui.mjs`、`verify-scrim-coverage.mjs`、两个脚本单测期望值同步。
- [x] `cargo test --lib native_ui` 全绿：`59 passed; 0 failed; 0 ignored; 2129 filtered out`（`reports/b190-cargo-test-native_ui-rerun2.log`）。
- [x] `release` 构建（`scripts/build-release.cmd cargo-build-release`）成功：`Finished release profile [optimized] target(s) in 5m 27s`；`src-tauri/target/release/fluxfile.exe` 106,921,984 B / mtime 2026-12-28T00:52:01.9835472+08:00 / SHA256 `5092D6A6A19430AFDAF6E6E8806C5FAFEE04792272116958E85614489CD5DFC3`（`reports/b191-build-release.log`）。
- [x] 隔离桌面沙箱真机取证：标签栏（`_acceptance/b189-native-tabs/`，14 张 PRINT=True）、关于页更新日志（`_acceptance/b190-changelog/`）、归档双击（`_acceptance/b191-archive/`，14 张 PRINT=True）；三轮均 `PROBE_EXIT=0`、`OWN_PID_GONE check=True`、`OTHER_FLUXFILE_AFTER pids=34620`、`APP_ERR_BYTES=0`、`DATA_RESTORED files=222 mismatches=0`、`ACCEPT_DONE`。
- [x] `npm run check` 全绿：退出码 0（`reports/b191-npm-check.log`；`Test Files 399 passed (399)` / `Tests 4509 passed (4509)` ＋串行 `Test Files 3 passed (3)` / `Tests 32 passed (32)`；`SLINT_UI_OK files=50 components=41 icons=43`、`SCRIM_OK files=39 touchareas=110 shell=13 inventory=39 rail=54 rightEdge=138`）。
- [x] 收口：规格 §6.12.4 三行证据 / §6.12.5 批次 189–191 证据段 / §6.12.6 边界三行、handoff 文档 `docs/handoff-2026-12-27-fluxfile-b189-b191-native-tabs-changelog-archive.md`、`docs/open-items-2026-11-24.md` 末尾九行。

## §4 验收判据

- `node ./scripts/verify-slint-ui.mjs` → `SLINT_UI_OK files=50 components=41 icons=43`
- `node ./scripts/verify-scrim-coverage.mjs` → `SCRIM_OK files=39 touchareas=110 shell=13 inventory=39 rail=54 rightEdge=138`
- `cargo test --lib native_ui` 全部通过（含新增 7 条单测：3 条标签 + 2 条变更日志 + 2 条归档）
- 真机每轮 `PROBE_EXIT=0`、`OWN_PID_GONE check=True`、`APP_ERR_BYTES=0`
- `npm run check` 退出码 0
