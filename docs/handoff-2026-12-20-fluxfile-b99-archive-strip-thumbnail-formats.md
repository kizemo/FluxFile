# 交接文档：归档 strip 缩略图格式覆盖真机验收（批次 99）

> 上一棒：`docs/handoff-2026-12-20-fluxfile-b98-archive-readonly-open-with-7z.md`（批次 98 · 归档只读策略 / 归档条目打开方式 / 7z 默认打开修复）
> 依据：批次 98 handoff §5 第 1 项——归档 strip 缩略图格式覆盖（tar / tar.gz / tar.bz2 / tar.xz / 7z / rar 内 PNG 与 PSD 的缩略图真机复核，zip 作对照）
> 收口时间：2026-12-20 下午（真机验收 16:13–16:24，用户数据恢复 16:25:19）
> 范围：纯真机验收；无代码改动、不新增 IPC / 权限、不改 UI 文案与语言包、不升版本号、不发布、不动受保护常量

---

## 1. 本轮事

| 阶段 | 结果 | 说明 |
|---|---|---|
| 范围选择 | 已完成 | 批次 98 handoff §5 第 1 项：归档 strip 缩略图格式覆盖 |
| 夹具 | 已完成 | `C:\Users\Duanyi\b99-fixture\` 7 个归档（统一 3 条目 `docs/readme.txt`、`images/photo.png`、`images/sample.psd`）；清单 `.superpowers/sdd/b99-fixture-manifest.json` |
| 代码改动 | 无 | 纯真机验收；未新增 IPC / 权限 |
| 单测与门禁 | 文档门禁已完成 | 未重跑 `cargo test` / `npm run check`（无代码改动）；仅跑 `readme-markdown-table.test.ts` 验证新文档表格合规（见 §3） |
| release 打包 | 未重做 | 复用批次 98 release 产物（盘上回读 sha256 与 b98 §3 一致，见 §3） |
| 真机验收 | 已完成（16:13–16:24） | 7 格式 × 7 张截图 = **49 张 PNG** 落 `_acceptance/b99/`；7 个 `FORMAT_RESULT` 全部 `png=YES psd=YES note=` |
| 用户数据快照与恢复 | 已完成 | 快照 `.superpowers/sdd/b99-userdata-snapshot/`（47 数据文件 / 4,385,578 B）；恢复见 §4.6 |

---

## 2. 代码改动

**无。** 本批只做真机验收，未改源码、测试、依赖、i18n 与版本号；复用的实现为批次 95 落地的归档缩略图通道（后端 `src-tauri/src/image_thumbnails.rs` 的 `generate_archive_image_thumbnail_file`，前端 `src/composables/use-image-thumbnails.ts` 对 `isArchivePath` 走真实缩略图请求）。本轮新增的仅是本地被 gitignore 的验收脚本与夹具：

- `.superpowers/sdd/b99-prep.py`：生成 7 个归档夹具（含自造 RAR5 stored、`sample.7z` 启用 solid `-ms=on`）。
- `.superpowers/sdd/b99-accept.ps1`：单格式验收辅助（UIA 查找、双击、截图、快速查看窗口定位与取帧）。
- `.superpowers/sdd/b99-aux.ps1`：空格键注入（`KEYEVENTF_UNICODE`）与快速查看窗口 `WM_CLOSE` 关闭。
- `.superpowers/sdd/b99-userdata.ps1`：真实用户数据 `snapshot` / `restore`（restore 前先杀 `fluxfile` 并核对）。
- `.superpowers/sdd/b99-drive.ps1`：7 格式顺序驱动（恢复快照 → 启动 release exe → 双击归档 → 进 `images` → PNG / PSD 快速查看取帧 → 杀进程），日志 `reports/b99-drive.log`。

---

## 3. 门禁、测试与打包

- 代码无改动 ⇒ 未重跑 `cargo test`、`npm run check`、`npm run tauri:build`；沿用批次 98 的门禁与单测结论（`cargo test --lib` 2055 passed / 0 failed / 7 ignored；`npm run check` `CHECK_EXIT=0`，见 `docs/handoff-2026-12-20-fluxfile-b98-archive-readonly-open-with-7z.md` §3）。
- 文档表格门禁：`node ./scripts/vitest-run.mjs run src/utils/__tests__/readme-markdown-table.test.ts` 单跑 → **1 文件 / 599 用例 passed**（exit 0，2026-12-20 16:27:58；本 handoff 与 `docs/open-items-2026-11-24.md` 均在扫描范围内）。
- **release 产物（盘上回读，未重新打包）**：
  - `src-tauri\target\release\fluxfile.exe`：**90,625,536 B**，2026-12-20 12:34:47，sha256 `47742CFB46B15D76E6D76A0E3FBD086AA886D8153DF8911C2A0E49F6A7E9EF9A`
  - 安装包沿用 b98 §3 记录：`release\local-builds\FluxFile_5.1.3_x64-setup.exe` 47,755,061 B，sha256 `04387F2DE9A3576F4AD8B9842F426D0DB99A0AE45651586BD05E093DABDD5AD7`

---

## 4. 真机验收（2026-12-20 16:13–16:24）

- **环境**：本机 Default 桌面、DPI 144（物理像素）；脚本开头 `SetProcessDPIAware()`；主窗口 `HWND=330008 RECT=-12,-12 3864x2100`；取帧 `PrintWindow(hwnd, hdc, 2)`。
- **夹具目录**：`C:\Users\Duanyi\b99-fixture`（7 个归档，内部条目统一为 `docs/readme.txt` 70 B → `images/photo.png` 34,155 B → `images/sample.psd` 9,256 B）。
- **每格式流程**（`.superpowers/sdd/b99-drive.ps1`）：恢复用户数据快照 → 启动 release exe 并打开夹具目录 → 等 10 s → 双击归档 → 截图 `02-archive` → 进入 `images` → 截图 `03-images` → 选中 `photo.png` 按空格 → 等 4.5 s 拍 `04-kv-png`，再拍 `04-kv-png-b` 第二帧 → 关窗 → 选中 `sample.psd` 按空格 → 等 5 s 拍 `05-kv-psd`，再拍 `05-kv-psd-b` → 关窗 → 杀进程进入下一格式。

### 4.1 夹具清单

| 归档 | 格式说明 | 字节 | sha256 |
|---|---|---|---|
| `preview.zip` | zip | 43,827 | `18DF7E3E3A4E41DDC77A03B7CC3744FE106F3166E38F1CEAE4BAF8B426E92D72` |
| `sample.7z` | 7z（solid `-ms=on`） | 17,325 | `1F88BBC5BBB13A75EE76AAD49F399E307206A304A5C73FEEDB223F4073CF55D6` |
| `sample.rar` | RAR5（自造 stored） | 43,613 | `8F1F5260D35EC381190E5FE4E0513E56B390DABD8048705A0D3E055D7A602A21` |
| `sample.tar` | tar | 51,200 | `10FA34A7F102DB28AC7AC29139DE9A486A1A0DFC2BD89AC48B5F1DDE3AEECD28` |
| `sample.tar.gz` | tar.gz | 17,828 | `5E68C7997D30832674C9FCECC051497D83EB9AA67591363D51F4C8591DE94848` |
| `sample.tar.bz2` | tar.bz2 | 18,590 | `94DC870C715554A7627F4B15CBF3919B5FA852648CAEE46A63E2A54E133D5C51` |
| `sample.tar.xz` | tar.xz | 17,280 | `1C5E90EAB73F47956CF14090D1DDC88693DA577943E52ABC0EA2179A5194DEF2` |

内部条目：`docs/readme.txt` 70 B（sha256 `90D48CD3EF9324BDF8EFF175CC79C59E93838627AB3B0B4AD83CD039D17F7243`）、`images/photo.png` 34,155 B（sha256 `E3ECAB3690F21B68C98A7D4669DDBF2D434A17CB786CA748FA8100B24D802C82`）、`images/sample.psd` 9,256 B（sha256 `759B50FB1A708082C8104E998E43A940F2094C24219B9911EAB7BFFF40C36538`）。

### 4.2 7 格式结果总表

| 格式 | 归档 | `03-images` 截图 sha256 前 16 位 | PNG 快速查看 | PSD 快速查看 | `FORMAT_RESULT` | note |
|---|---|---|---|---|---|---|
| zip（对照） | `preview.zip` | `11FE3558DD6690E9` | 通过 | 通过 | 16:14:47 `png=YES psd=YES` | 空 |
| 7z | `sample.7z` | `3DCCE2513C357358` | 通过 | 通过 | 16:16:59 `png=YES psd=YES` | 空 |
| rar | `sample.rar` | `5AE0CFB16882211A` | 通过 | 通过 | 16:18:26 `png=YES psd=YES` | 空 |
| tar | `sample.tar` | `5201650C882BF65F` | 通过 | 通过 | 16:19:54 `png=YES psd=YES` | 空 |
| tar.gz | `sample.tar.gz` | `7CA1AB9E7A9604CF` | 通过 | 通过 | 16:21:19 `png=YES psd=YES` | 空 |
| tar.bz2 | `sample.tar.bz2` | `D1839F9D0774938A` | 通过 | 通过 | 16:22:58 `png=YES psd=YES` | 空 |
| tar.xz | `sample.tar.xz` | `7D277465F0DDA446` | 通过 | 通过 | 16:24:39 `png=YES psd=YES` | 空 |

- 每格式截图 7 张：`01-root`、`02-archive`、`03-images`、`04-kv-png`、`04-kv-png-b`、`05-kv-psd`、`05-kv-psd-b`；共 **49 张 / 11,520,130 B**。
- 辅助日志反向标记全部 0 命中：`UIA_MISS`、`TARGET_NOT_FOUND`、`CLOSE_TARGET_NOT_FOUND`、`NO_MAIN`、`RESTORE_FAIL`、`IMAGES_DIR_FAIL`、`ARCH_OPEN_FAIL`、`WINDOW_NOT_FOUND`、`CAPTURE_FAIL`、`CLOSE_FAIL`；`COMBO=space` 14 次。

### 4.3 截图逐字节一致的证据

- **PNG 快速查看**：7 个格式的 `04-kv-png.png` 全部 **282,666 B**，sha256 全部为 `DE447BC8A79BD02B868289259136A0211EC6525568D9EB7641DE5B368722DFB0`；7 个 `-b` 第二帧同大小同哈希。
- **PSD 快速查看**：7 个格式的 `05-kv-psd.png` 全部 **118,647 B**，sha256 全部为 `4B912AE5C1663A2147231244F6B5A704729B72D2C1845540B99557427C5DD8B2`；7 个 `-b` 第二帧同大小同哈希。
- **进入各自归档的证明**：7 个 `03-images.png` 大小与哈希各不相同（247,614 / 244,232 / 248,124 / 249,447 / 249,455 / 248,378 / 250,596 B），说明每个格式进的确实是自己的归档，而非复用了同一画面。
- **人工查看**：`b99-zip-04-kv-png.png` 底部 strip 同时渲染渐变 FluxFile PNG 与条纹 PSD 两张缩略图；`b99-zip-05-kv-psd.png` 同；`b99-7z-03-images.png` 面包屑为 `b99-fixture > sample.7z > images`（列出 `photo.png` 33.4 KB、`sample.psd` 9.0 KB）；`b99-rar-03-images.png`、`b99-tarxz-03-images.png` 面包屑分别为各自归档路径。

### 4.4 UIA 证据

- 驱动日志 `UIA_HIT` 共 **28 次**（7 格式 × 4：归档、`images`、`photo.png`、`sample.psd`）。
- 快速查看窗口 UIA：每次出现主图元素——`EL type=ControlType.Image name=photo.png rect=1500,675 840x526`（7 次）或 `EL type=ControlType.Image name=sample.psd rect=1864,896 112x85`（7 次）；`TabItem 112x112` 共 28 次（每次 2 个，对应 strip 上 PNG 与 PSD 两个缩略图标签）。
- 关窗：`CLOSE_SENT ... ok=True` **14 次**（7 格式 × 2），随后即进入下一条目。

### 4.5 旁证缓存目录（`%APPDATA%\com.fluxfile.app`）

- 验收后观察：`image-thumbnails` 2004 文件、`psd-previews` 18 文件、`user-data` 47 文件（其余目录未变）。缩略图与 PSD 预览缓存属派生数据，不在 user-data 快照恢复范围内。

### 4.6 用户数据快照与恢复

- 快照（16:12:40，先杀 `fluxfile`，`LEFT_PROC=0`）：`.superpowers\sdd\b99-userdata-snapshot\` 含 **47 个数据文件 / 4,385,578 B**，另加脚本生成的 `manifest.json` 10,152 B（目录合计 48 文件 / 4,395,730 B）。
- 恢复（16:25:19，先确认 `Get-Process fluxfile` 为空 → `b99-userdata.ps1 -Mode restore`）：`KILLED=0 LEFT=0`、`EXTRAS_REMOVED=0`、`RESTORED ok=47 bad=0 total=47`、`AFTER_FILES=47`、`AFTER_BYTES=4385578`（`reports\b99-restore.log`）。
- 收口复核：`%APPDATA%\com.fluxfile.app\user-data` 盘上 **47 文件 / 4,385,578 B**；`Get-Process fluxfile` 0 个。

---

## 5. 诚实边界、遗留与下阶段建议

**未覆盖 / 已确认遗留（均非阻断）**：

1. 只验证了「按空格打开快速查看时底部 strip 渲染两张缩略图」，未做缩略图条上的鼠标点击切换、左右键切换。
2. 首帧与第二帧（`-b`）逐字节一致只说明画面稳定；未单独区分缓存命中与重新解码的路径。
3. 本批只覆盖 PNG 与 PSD 两种图片；GIF / WebP / 大图 / 透明图等在归档 strip 的缩略图未验。
4. 归档浏览后续能力未验：归档内搜索与目录大小统计、归档右键「解压到…」、加密 / 分卷归档错误提示、tar 变体子目录（多层嵌套）展开、`Alt+Up` 返回上级在归档路径上的行为、关闭「显示隐藏文件」后归档内隐藏项行为。
5. 批次 98 遗留仍在：归档内目录「打开方式…」的关联程序判定（目录不应列出无扩展名提示）；多选归档条目「属性」（各条目缓存目录 key 不同可能触发同目录校验失败）。
6. 缩略图缓存目录（`image-thumbnails` 2004 文件、`psd-previews` 18 文件）未纳入快照恢复，属派生缓存。

**下阶段建议（按优先级）**：

1. **归档浏览后续能力**（批次 98 §5 第 2 项）：归档内搜索与目录大小统计；归档右键「解压到…」；加密 / 分卷归档错误提示（涉 i18n）；tar 变体子目录展开真机复核；`Alt+Up` 返回上级；隐藏项行为。
2. **批次 98 遗留收尾**（批次 98 §5 第 3 项）：归档内目录「打开方式…」关联程序判定；多选归档条目「属性」。
3. **批次 89 §5 剩余项与 flaky**：进度条全局计数 / 取消、合并模式走查、shell 引擎删除界面；W-22 历史占位键；`merge_index_segments_collapses_segments_above_limit` 与 `file_lock` 真机测试 flakiness 继续观察；SMB 压缩协商需真实共享；winget 上游 PR #506020。
4. **发布节奏**：本批未升版本号、未推送、未发布；打包产物版本号仍为 5.1.3（本地构建），是否随下一版发布由用户决定。

---

## 6. 工具坑

1. **7 格式顺序驱动约 10 分钟**：zip 单跑约 95 s，其余 6 格式约 8 分钟（总 16:13:27–16:24:41）；后台运行并只查同一个任务号，不要并发重型构建。
2. **快速查看窗口关闭用 `b99-aux.ps1 -Mode Close`**（`PostMessage WM_CLOSE`），不要发 `esc`（焦点与吞键不可靠）；关闭结果看日志 `CLOSE_SENT ... ok=True`（14 次），驱动日志里没有 `CLOSE_OK` 这个标记。
3. **启动应用**用 `Start-Process '<exe>' '"C:\Users\Duanyi\b99-fixture"'` 后等 9–10 s 再找主窗（`RECT=-12,-12 3864x2100`）；不要用 `b96-accept.ps1 -Mode Launch`（前台超过 60 s 会被转成新的后台任务）。
4. **恢复用户数据的顺序**：先杀进程再 restore；`b99-userdata.ps1 -Mode restore` 自带先杀并校验，恢复后必须核对 `AFTER_FILES=47` / `AFTER_BYTES=4385578` 并回读盘上 `user-data`。
5. **快照目录里的 `manifest.json` 不是 user-data 文件**：统计快照时要扣掉它（47 数据文件 4,385,578 B；含清单 48 文件 4,395,730 B），别拿 48 / 4,395,730 去对恢复后的 47 / 4,385,578。
6. **`reports/b99-drive.log` 每行带时间戳与 ANSI 色码**：`Select-String 'FORMAT_RESULT'` 可命中 7 行；按 `^SHOT=` 这种行首正则会得 0，要用 `'SHOT='` 子串匹配。
7. **`.superpowers/sdd/*.ps1` 必须纯 ASCII**；`reports/`、`_acceptance/`、`.superpowers/sdd/` 均被 `.gitignore` 忽略，证据与脚本留本地盘，入库的只有本 handoff 与 `docs/open-items-2026-11-24.md` 条目。
8. **docs 下 markdown 表格受门禁**：表格单元格内不要出现未转义的管道符；窗口标题如需入表须写成转义形式 `\|`。

---

## 7. 证据索引

| 类别 | 路径 |
|---|---|
| 上一棒交接 | `docs/handoff-2026-12-20-fluxfile-b98-archive-readonly-open-with-7z.md` |
| 本交接 | `docs/handoff-2026-12-20-fluxfile-b99-archive-strip-thumbnail-formats.md` |
| release 产物 | `src-tauri\target\release\fluxfile.exe`（90,625,536 B，2026-12-20 12:34:47，sha256 `47742CFB46B15D76E6D76A0E3FBD086AA886D8153DF8911C2A0E49F6A7E9EF9A`）；安装包见 b98 §3 |
| 夹具 | `C:\Users\Duanyi\b99-fixture\`（7 归档）；清单 `.superpowers/sdd/b99-fixture-manifest.json`；生成脚本 `.superpowers/sdd/b99-prep.py` |
| 驱动与辅助脚本 | `.superpowers/sdd/b99-drive.ps1`、`b99-accept.ps1`、`b99-aux.ps1`、`b99-userdata.ps1` |
| 真机日志 | `reports/b99-drive.log`（2,223 行 / 165,718 B）；`_acceptance/b99/b99-accept.log`（1,148 行 / 69,761 B）；`_acceptance/b99/b99-aux.log`（868 行 / 47,920 B） |
| 截图 | `_acceptance/b99/`：`b99-<zip\|7z\|rar\|tar\|targz\|tarbz2\|tarxz>-{01-root,02-archive,03-images,04-kv-png,04-kv-png-b,05-kv-psd,05-kv-psd-b}.png` 共 49 张 / 11,520,130 B |
| 用户数据 | `.superpowers/sdd/b99-userdata-snapshot/`（47 数据文件 / 4,385,578 B + `manifest.json` 10,152 B）；恢复日志 `reports/b99-restore.log` |
| 文档门禁 | `node ./scripts/vitest-run.mjs run src/utils/__tests__/readme-markdown-table.test.ts` → 1 文件 / 599 用例 passed（exit 0） |
| 提交 | 见 `git log`（文档 `docs: record the batch 99 archive strip thumbnail format acceptance handoff and ledger entry`） |
