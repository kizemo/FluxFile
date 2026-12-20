# 交接文档：归档内视频 / 音频 / PDF 预览补测（批次 96）

> 上一棒：`docs/handoff-2026-12-20-fluxfile-b95-archive-strip-thumbnails.md`（批次 95 · 快速查看缩略图条接归档图片）
> 依据：批次 95 handoff §5「下阶段建议」第 1 项——归档内视频 / 音频 / PDF 预览补测
> 收口时间：2026-12-20 上午（真机验收 10:28–10:32）
> 范围：**纯真机验收批次，无代码改动**。使用批次 95 的 release 打包产物（`src-tauri/target/release/fluxfile.exe`，90,653,184 B，09:24:56，sha256 `9764A1360499F8EF8F5D25E2B1890FF8A8C9CADA5425E1F2C61834D006ABD1AA`）在真机取证；不升版本号、不发布、不改 UI 文案与语言包、不动受保护常量

---

## 1. 本轮事

| 阶段 | 结果 | 说明 |
|---|---|---|
| 范围选择 | 已完成 | 选批次 95 §5 第 1 项「归档内视频 / 音频 / PDF 预览补测」；夹具补入 mp4 / mp3 / pdf，验证信息栏与快速查看的播放 / 渲染控件，以及打印视图归档 PDF 全链路 |
| 代码核对（只读） | 已完成 | 打印链路：`src/composables/use-dir-entry-actions.ts:648-654` 的 `printEntry` → `quickViewStore.openPrintViewFromMainWindow`；打印窗口标题 `FluxFile \| Print - ${fileName}`（`src/stores/runtime/quick-view.ts:302-320`）；打印短键位 `print` 默认 **Ctrl+O**（`src/stores/runtime/shortcuts.ts:437-440`，单测 `src/stores/runtime/__tests__/shortcuts.test.ts:188` 断言 `Ctrl+O`；`openEntry` 才是 Ctrl+P）；快捷键注册在 `src/modules/navigator/pages/navigator.vue:1780`；`print-view.vue` 对 PDF 使用 `<iframe class="print-view-mount__pdf">` |
| 夹具 | 已完成 | `.superpowers/sdd/b96-fixture.ps1` 生成 `C:\Users\Duanyi\b96-fixture\preview.zip`：**83,719 B**，sha256 `E58F4B4CEBC86DFFC3AC941E8D70A8F9CC0AC1AC57660AA9A518BD59CEC16ECB`；6 个条目（均带真实字节，非空壳）：`docs/readme.txt` 172 B、`docs/sample.pdf` 643 B（含 “FluxFile B96 PDF” 页面）、`images/photo.png` 34,155 B、`images/sample.psd` 9,256 B、`media/sample.mp4` 37,258 B（彩条测试画面）、`media/sample.mp3` 33,062 B；清单 `.superpowers/sdd/b96-fixture-manifest.json` |
| 真机取证 | 已完成（2026-12-20 10:28–10:32） | 10 张截图全部落在 `_acceptance/b96/`：信息栏 mp4 / mp3 / pdf 3 张、快速查看 mp4 / mp3 / pdf 3 张、打印视图 PDF 1 张、目录 3 张；详见 §4 |
| 用户数据快照与恢复 | 已完成 | 快照 `.superpowers/sdd/b96-userdata-snapshot/`（**47 文件 / 4,320,856 B**，`SNAP_EXIT=0`）；验收后先杀 `fluxfile`（`PROC_BEFORE_RESTORE=0`）再 restore：`KILLED=0 LEFT=0`、`EXTRAS_REMOVED=0`、`RESTORED ok=47 bad=0 total=47`、`AFTER_FILES=47`、`TIME=2026-12-20 10:32:57`（`reports/b96-restore.log`，`RESTORE_EXIT=0`）；收口复核 `AFTER_FILES=47 AFTER_BYTES=4320856`、`PROC_AFTER=0` |

---

## 2. 代码改动

**无。** 本批次为验收批次，未改源码、未改测试、未新增 IPC / 权限、未改语言包、未改版本文档。相关代码位置见 §1 的只读核对。

---

## 3. 门禁、测试与打包

- **未改代码 ⇒ 未重跑 `npm run check` / `cargo test`**；门禁与单测沿用批次 95 的记录（vitest 主批次 387 files / 4239 tests + PowerShell 3 files / 32 tests，`cargo test --lib` 2054 passed / 0 failed / 7 ignored；见 `docs/handoff-2026-12-20-fluxfile-b95-archive-strip-thumbnails.md` §3）。
- **未重新打包**：复用批次 95 的 release 产物 `fluxfile.exe`（90,653,184 B，09:24:56，sha256 `9764A1360499F8EF8F5D25E2B1890FF8A8C9CADA5425E1F2C61834D006ABD1AA`）。
- 真机验收全部基于该 release 产物（非 dev 构建）。

---

## 4. 真机验收（2026-12-20 10:28–10:32）

- **环境**：本机 Default 桌面、DPI 144（物理像素），脚本开头 `SetProcessDPIAware()`；主窗口 `3864x2100`，快速查看 / 打印窗口 `2264x1324`；取帧用 `PrintWindow(hwnd, hdc, 2)`。
- **夹具目录**：`C:\Users\Duanyi\b96-fixture`（内含 `preview.zip`）。
- **取证结果（截图均在 `_acceptance/b96/`）**：

| # | 截图（大小 / 时间） | 操作 | 观察到的结果 |
|---|---|---|---|
| 1 | `b96-01-fixture-dir.png`（317,473 B，10:28:20） | 启动 release exe 带夹具参数 | 主窗显示 `C:\Users\Duanyi\b96-fixture`，`preview.zip` 卡片 81.8 KB |
| 2 | `b96-02-zip-root.png`（238,130 B，10:29:05） | 双击 `preview.zip` | 进入归档根，列出 `docs` / `images` / `media` 三个目录；UIA 命中 `preview.zip — 81.8 KB`（`ControlType.Button`） |
| 3 | `b96-03-media-dir.png`（238,991 B，10:29:27） | 进入 `media` 目录 | 列出 `sample.mp4`（36.4 KB）与 `sample.mp3`（32.3 KB） |
| 4 | `b96-04-info-mp4.png`（294,453 B，10:29:36） | 选中 `sample.mp4` | 信息栏渲染出彩条测试视频画面 + 播放控件 / 全屏按钮；类型 `video/mp4`，路径 `sfm://archive/...` |
| 5 | `b96-05-info-mp3.png`（249,491 B，10:29:57） | 选中 `sample.mp3` | 信息栏出现 `<audio>` 控件（0:00 / 0:02、播放、音量、更多）；类型 `audio/mpeg` |
| 6 | `b96-08-kv-mp4.png`（138,830 B，10:30:25） | 选中 `sample.mp4` 按空格 | 快速查看 `FluxFile \| Quick View - sample.mp4`：视频播放到 0:02 / 0:02，控件齐全，底部有音频 / 视频切换按钮，底栏提示「按空格或Esc关闭。左右方向键: 上一个或下一个文件。」 |
| 7 | `b96-09-kv-mp3.png`（45,013 B，10:30:55） | 选中 `sample.mp3` 按空格 | 快速查看 `FluxFile \| Quick View - sample.mp3`：音频控件 0:02 / 0:02、进度条、音量、更多，音频按钮高亮 |
| 8 | `b96-06-info-pdf.png`（237,940 B，10:31:30） | 进入 `docs` 选中 `sample.pdf` | 信息栏 iframe 渲染出 “FluxFile B96 PDF” 页面文案 `archive pdf preview fixture`；类型 `application/pdf`，643 B |
| 9 | `b96-07-kv-pdf.png`（77,960 B，10:31:54） | 选中 `sample.pdf` 按空格 | 快速查看 `FluxFile \| Quick View - sample.pdf`：Chromium PDF 阅读器工具栏（1 / 1 页、缩放、打印、保存），渲染 `FluxFile B96 PDF` |
| 10 | `b96-10-print-pdf.png`（63,915 B，10:32:39） | 选中 `sample.pdf` 发 `ctrl+o` | 打印窗口 `FluxFile \| Print - sample.pdf`（2264x1324）全窗渲染归档 PDF（含打印 / 保存工具栏） |

- **操作链与日志**：主窗口驱动用 `b96-accept.ps1`（`Shot` / `OpenItem` / `Select`），键盘与快速查看 / 打印窗口用 `b96-aux.ps1`（`Key` / `Capture` / `Close`）。`_acceptance/b96/b96-accept.log`（11,265 B）记录 6 条 `SHOT=... printwindow=True` 与 6 条 `UIA_HIT`（含 `sample.mp4 — 36.4 KB`、`sample.mp3 — 32.3 KB`、`sample.pdf — 643 B`）；`_acceptance/b96/b96-aux.log`（4,633 B）记录 `COMBO=space` / `COMBO=ctrl+o vk=0x4F`、`TARGET hwnd=... title=FluxFile \| Quick View - sample.mp4|mp3|pdf`、`TARGET hwnd=7148188 title=FluxFile \| Print - sample.pdf`、`CLOSE_SENT ... ok=True`（3 次关闭快速查看）。
- **未覆盖 / 未验证**：① 视频播放的连续运动帧未用录屏验证（静态截图只能确认解码帧与控件到位）；② 音频未做实际发声取证（只能确认控件与进度走到 0:02 / 0:02）；③ PDF 只验到「进入打印视图并渲染」，未真正点打印或保存对话框；④ 归档根 `docs` / `images` 目录中本身含 txt / png / psd 的预览在批次 94/95 已验，但 tar / tar.gz / 7z / rar 内的视频 / 音频 / PDF 未验；⑤ 快速查看中音频 / 视频切换按钮点击、左右方向键切换条目未验。

---

## 5. 下阶段建议（按优先级）

1. **归档内条目「打开方式」与壳右键菜单**（批次 95 §5 第 2 项 / 批次 93 §5 第 3 项）：真机验证右键菜单对归档条目的禁用 / 可用项，以及系统默认程序打开在更多归档格式上的表现。
2. **归档 strip 缩略图格式覆盖**（批次 95 §5 第 3 项）：tar / tar.gz / 7z / rar 内图片与 PSD 的缩略图真机复核（目前只验 zip）。
3. **归档浏览后续能力**（批次 95 §5 第 4 项）：归档内搜索与目录大小统计；归档右键「解压到…」；加密 / 分卷归档错误提示（涉 i18n）；tar 变体子目录展开真机复核；Alt+Up 返回上级在归档路径上的行为；关闭「显示隐藏文件」后归档内隐藏项不可见。
4. **批次 89 §5 剩余项与 flaky**：进度条全局计数 / 取消、合并模式走查、shell 引擎删除界面；W-22 历史占位键；`merge_index_segments_collapses_segments_above_limit` 与 `file_lock` 真机测试 flakiness 继续观察；SMB 压缩协商需真实共享；winget 上游 PR #506020。

---

## 6. 诚实边界与工具坑

- **本批次没有新的门禁数字**：未改代码、未重新打包，验收复用的是批次 95 release 产物（sha256 见 §3）。
- **本轮工具坑**：
  1. **`b96-accept.ps1 -Mode Launch` 撞启动瞬态**：前台运行超过 60 s 被转后台任务，120 s 后任务超时失败，且当时 `fluxfile` 进程数为 0；改用 `Start-Process -FilePath '...\fluxfile.exe' -ArgumentList '"C:\Users\Duanyi\b96-fixture"' -PassThru` 直接启动（PID 510028，标题 `FluxFile`），再用 `b96-accept.ps1` 分步驱动即可命中。**不要再用 Launch 模式做长等待。**
  2. **首次 `OpenItem preview.zip` 报 `UIA_MISS`**，重试即命中（卡片名 `preview.zip — 81.8 KB ...`，`ControlType.Button`，`rect=872,233 2497x118`）；属界面重绘瞬态，重试即可。
  3. **打印视图快捷键是 `ctrl+o`，不是 `ctrl+p`**：`ctrl+p` 在默认配置里是 `openEntry`；`ctrl+o` 发出后 UIA 确认新窗口标题 `FluxFile \| Print - sample.pdf`。
  4. **快速查看窗口标题带文件名**：实际为 `FluxFile \| Quick View - sample.mp4` 等，`b96-aux.ps1` 的 `-Title` 通配 `*<Title>*` 可命中；关闭一律用 `Close` 模式（`PostMessage(hwnd, WM_CLOSE=0x0010, 0, 0)`，日志 `CLOSE_SENT ... ok=True`），不要给快速查看窗口发 `esc`（`Focus-Window` 会最大化它，干扰主窗识别）。
  5. **bash 工具里 `Remove-Item` 被安全策略拦截**（`Local hard safety policy blocked`）；本轮不清理旧日志，直接追加即可。
  6. **`node -e "..."` 在 pwsh 里做长字符串替换因引号转义报 `Invalid string escape`**；改写成 `.cjs` 文件用 `node file.cjs` 执行（本轮 `b96-make-scripts.cjs`、`b96-ledger-update.cjs` 即用此方式）。
  7. **脚本须纯 ASCII**：`.superpowers/sdd/b96-*.ps1` 已校验 `ASCII_ONLY=True`；`.cmd` / `.ps1` 中不可出现中文。
- **恢复纪律**：恢复真实数据前必须确认 `Get-Process fluxfile` 为空（应用退出时会把内存状态写回 `user-stats.json`）；恢复后核对 `AFTER_FILES` 与 `AFTER_BYTES`。
- **范围**：只做批次 95 §5 第 1 项；不新增代码、不改 UI 文案与语言包、不升版本号、不发布。
- **`reports/`、`_acceptance/`、`.superpowers/sdd/` 均被 `.gitignore` 忽略**，本轮证据全部留本地盘，不入库；入库的是本 handoff 与 `docs/open-items-2026-11-24.md` 的台账条目。
- **未推送远端**：本批只做本地提交（文档笔见 §7 末尾）。

---

## 7. 证据索引

| 类别 | 路径 |
|---|---|
| 上一棒交接 | `docs/handoff-2026-12-20-fluxfile-b95-archive-strip-thumbnails.md` |
| 本交接 | `docs/handoff-2026-12-20-fluxfile-b96-archive-media-preview.md` |
| 验收产物 | 批次 95 release 产物 `src-tauri/target/release/fluxfile.exe`（90,653,184 B，09:24:56，sha256 `9764A1360499F8EF8F5D25E2B1890FF8A8C9CADA5425E1F2C61834D006ABD1AA`） |
| 夹具与清单 | `C:\Users\Duanyi\b96-fixture\preview.zip`（83,719 B，sha256 `E58F4B4CEBC86DFFC3AC941E8D70A8F9CC0AC1AC57660AA9A518BD59CEC16ECB`）；`.superpowers/sdd/b96-fixture-manifest.json` |
| 真机取证截图 | `_acceptance/b96/b96-01-fixture-dir.png`（317,473 B）、`b96-02-zip-root.png`（238,130 B）、`b96-03-media-dir.png`（238,991 B）、`b96-04-info-mp4.png`（294,453 B）、`b96-05-info-mp3.png`（249,491 B）、`b96-06-info-pdf.png`（237,940 B）、`b96-07-kv-pdf.png`（77,960 B）、`b96-08-kv-mp4.png`（138,830 B）、`b96-09-kv-mp3.png`（45,013 B）、`b96-10-print-pdf.png`（63,915 B） |
| 真机日志 | `_acceptance/b96/b96-accept.log`（11,265 B）、`_acceptance/b96/b96-aux.log`（4,633 B） |
| 用户数据快照 | `.superpowers/sdd/b96-userdata-snapshot/`（47 文件 / 4,320,856 B） |
| 恢复日志 | `reports/b96-restore.log`（`RESTORED ok=47 bad=0 total=47`，`AFTER_FILES=47`，`TIME=2026-12-20 10:32:57`） |
| 脚本 | `.superpowers/sdd/b96-fixture.ps1`、`b96-fixture-manifest.json`、`b96-userdata.ps1`、`b96-accept.ps1`、`b96-aux.ps1`、`b96-make-scripts.cjs`、`b96-ledger-update.cjs` |
| 文档笔 | 见 `git log`（`docs: record the batch 96 archive media preview acceptance handoff and ledger entry`） |
