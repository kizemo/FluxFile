# 批次 72 交接：PSD 预览 + 空格键图片查看器增强

> 上一棒：`docs/handoff-2026-12-13-fluxfile-b71-cloud-scope-cn-acceptance.md`
> 本文件自带完整背景、目标、进度与计划，接手时无需回翻上一棒即可开工。
> 唯一未完成台账：`docs/open-items-2026-11-24.md`。

---

## 一、本批目标（用户原话拆解）

用户在两处提出要求：

1. **增加 psd 文件的预览支持**。
2. **空格键打开图片查看器时的交互增强**：
   - 可以放大、缩小图片；
   - 可以设为全屏查看；
   - 可以用左右方向键查看上一张、下一张图片；
   - **通过空格退出查看时，要定位到最后一张查看的图片**（回到文件列表并选中它）。

---

## 二、已完成的改动（均已落盘）

### 2.1 Rust 后端：独立的 PSD 预览通道

文件：`src-tauri/src/psd_thumbnails.rs`

- **不复用 `generate_image_thumbnail`**：那条通道的尺寸被 `normalize_thumbnail_max_dimension`
  硬钳在 `THUMBNAIL_MAX_DIMENSION = 384`，全屏显示会成马赛克；抬高它会连带改变整个
  文件网格的缩略图内存与磁盘预算。因此新增一条独立通道。
- 新增常量：`PSD_PREVIEW_MAX_DIMENSION = 2560`、`PSD_PREVIEW_CACHE_DIR = "psd-previews"`、
  `MAX_PSD_PREVIEW_CACHE_FILES = 64`、`TEMPORARY_PSD_PREVIEW_COUNTER: AtomicU64`。
- 新增纯函数 `render_psd_preview_png(bytes, max_dimension)`：复用既有
  `decode_psd_thumbnail_bytes`，把合成结果编码成 PNG 字节。
- 新增 `psd_preview_cache_key(path, modified_time, size, max_dimension)`（sha256，前缀
  `b"psd-preview"`）与 `enforce_psd_preview_cache_limits(cache_dir)`（按 mtime 最旧优先删到 64 个）。
- 新增 `generate_psd_preview_file(cache_dir, path, max_dimension)`：校验 `is_psd_path` →
  `fs::metadata` 取 size/mtime → `create_dir_all` → 命中缓存直接返回 → 写 `<counter>.tmp` 后 `rename`。
- 新增命令 `#[tauri::command] pub async fn generate_psd_preview(app, path, max_dimension: Option<u32>)`，
  在 `spawn_blocking` 内执行上述函数。
- 新增 5 个单测：`renders_psd_preview_png_with_requested_max_dimension`、
  `renders_psd_preview_png_at_full_canvas_size_when_under_the_limit`、
  `rejects_non_psd_bytes_for_preview`、`writes_and_reuses_psd_preview_cache_file`、
  `rejects_non_psd_paths_for_preview_generation`。

**关键决定（别改回去）**：命令签名是 `(path, max_dimension)`，**不接受前端传入的
`modified_time` / `size`**。快速查看页手里只有一个路径，让前端去猜修改时间会让缓存键失真，
表现为「改了 PSD 还看到旧预览」。修改时间与字节数一律由后端 `fs::metadata` 自己取。

文件：`src-tauri/src/lib.rs` —— `image_edit_commands::apply_image_edit,` 之后注册
`psd_thumbnails::generate_psd_preview,`。

### 2.2 前端 store：图片语境与关闭事件

文件：`src/stores/runtime/quick-view.ts`

- `IMAGE_EXTENSIONS` 末尾加入 `'psd'`（PSD 走图片查看器而不是外部程序）。
- 新增 `isPsdPath(path)`。
- 新增 `filterSiblingPathsForNavigation(siblingPaths, referencePath)`：当前文件是图片时收窄到
  图片列表；收窄后不含当前文件则退回全量列表（避免左右键变成死键）。
- 新增 `QUICK_VIEW_CLOSED_EVENT = 'quick-view:closed'`，`path` 是「最后看的那张」。
  与 `QUICK_VIEW_DISPLAYED_PATH_CHANGED_EVENT` 的区别写在源码注释里：后者关闭时发 `null`，
  主窗口无从反推关闭前停在哪。

### 2.3 图片缩放算术（纯函数，可单测）

新文件：`src/modules/quick-view/utils/image-zoom.ts`
- `IMAGE_ZOOM_MIN = 0.25`、`IMAGE_ZOOM_MAX = 8`、`IMAGE_ZOOM_STEP = 1.25`、
  `clampImageZoom`、`stepImageZoom`、`wheelImageZoom`（`deltaY < 0` 放大）、`formatImageZoomPercent`。
- 单测：`src/modules/quick-view/utils/__tests__/image-zoom.test.ts`。

### 2.4 快速查看页

文件：`src/modules/quick-view/pages/quick-view.vue`

- 新增状态：`imageZoom`、`imagePan`、`isImageFullscreen`、`imageDragState`、`psdPreviewSrc`、
  `psdPreviewLoading`、`psdPreviewError`、`psdPreviewRequestId`、`PSD_PREVIEW_MAX_DIMENSION = 2560`。
- 新增 computed：`isPsdImage`、`imageViewSrc`（PSD 走 `psdPreviewSrc`，否则 `fileAssetUrl`）、
  `imageZoomPercent`、`imageTransformStyle`。
- 新增交互：滚轮缩放（`@wheel.prevent`）、指针拖拽平移（pointer capture，1 倍时不抢指针）、
  缩放上下限、复位。
- 快捷键（仅当 `fileType === 'image'` 且焦点不在可编辑元素上）：
  `KeyF` 全屏、`Equal`/`NumpadAdd` 放大、`Minus`/`NumpadSubtract` 缩小、`Digit0`/`Numpad0` 复位。
- 工具栏：底部居中胶囊，含 缩小 / 百分比 / 放大 / 适应 / 全屏 五个控件。
- PSD 预览失败与云端 PSD 各有明确文案，不假装能预览：`psdPreviewFailed`、
  `psdPreviewUnsupportedRemote`（http(s) 一律走后者）。
- `watch(currentFilePath)` 切换文件时复位缩放并触发 PSD 预览。
- `resetQuickViewWindowState` 先捕获 `lastViewPath = currentFilePath.value`，发
  `displayed-path-changed {path: null}`，再发 `QUICK_VIEW_CLOSED_EVENT {path: lastViewPath}`。
  空格 / Esc / 关窗按钮三条路径都经过这里，因此三种退出方式都能定位。
- `closeWindow` 增加退出全屏（`setFullscreen(false)`，失败只吞注释级错误，窗口马上要隐藏）。
- `goToSibling` 改为 `filterSiblingPathsForNavigation(await ensureResolvedSiblingPaths(), currentFilePath.value)`。

### 2.5 回到列表并定位

文件：`src/modules/navigator/components/file-browser/file-browser.vue`
- 新增 `revealEntryByPath(path)`：取父目录 → 与 `fb.currentPath` 不同则 `await fb.navigateToPath(parentDirectoryPath)`
  → `fb.requestFocusEntryAfterRefresh(parentDirectoryPath, path, { shouldFocus: true })`。
- `defineExpose` 中透出 `revealEntryByPath`。

文件：`src/modules/navigator/pages/navigator.vue`
- `FileBrowserInstance` 接口新增 `revealEntryByPath?: (path: string) => Promise<void>;`。
- 新增 `listen<{ path: string | null }>(QUICK_VIEW_CLOSED_EVENT, ...)`：
  `handleQuickViewClosed` 忽略空值与 http(s) URL（云端文件不在本地列表里），
  `findPaneShowingPath` 按父目录挑窗格，挑不到回落 `getNavigatorPaneRef()`，然后
  `await pane.revealEntryByPath(closedPath)`。
- 注册放在 `onMounted` 最前（`onMounted` 后面有 early return，放后面会漏注册）；
  `onUnmounted` 里 `quickViewClosedUnlisten?.()` 并置 null。

**复用而非新写**：滚动定位走既有的 `pendingFocusRequest` + `focusEntryInView`
（`use-file-browser-focus.ts` 的 `attemptFocusPending` 会 `selectEntryByPath` + `scrollToPath(path,'center')`
+ `scrollIntoView({block:'center'})`），没有另写一套滚动逻辑。

### 2.6 i18n

`src/localization/messages/en.json` 与 `ch.json` 的 `quickView` 在 `closeHint` 之后新增：
`zoomIn` / `zoomOut` / `zoomReset` / `enterFullscreen` / `exitFullscreen` / `fullscreenFailed` /
`psdPreviewFailed` / `psdPreviewUnsupportedRemote`。已跑 `npm run sync-i18n`，17 个语言包同步更新。

---

## 三、验证状态（区分已验与未验）

| 项 | 状态 | 证据 |
| --- | --- | --- |
| `npm run ts` | 通过 | 本批三轮门禁中 `vue-tsc --build` 均无 error |
| `npm run lint:eslint:check` | 通过 | 首轮 3 处 `object-property-newline` + 3 处 `indent` 已修 |
| `npm run lint:stylelint:check` | 通过 | 1 处 `alpha-value-notation`（`0.88` → `88%`）已修 |
| `npm run check` 全量 | 见 §四「门禁终值」 | 终端输出 |
| `npm run tauri:build` | 成功 | `reports/build-guarded.log` 末尾「Finished `release` profile [optimized] target(s) in 13m 04s」 |
| 真机界面取证（缩放 / 全屏 / 左右切换 / 退出定位 / PSD 预览） | **未做** | 见 §五 |

---

## 四、门禁终值

结论：**分步通过 —— 项目自带 `npm run check` 未整条跑完，原因与替代口径见本节末尾。**

| 步骤 | 结果 |
| --- | --- |
| `npm run ts`（`vue-tsc --build`） | 通过（无 error） |
| `npm run lint:eslint:check` | 通过（0 warning） |
| `npm run lint:stylelint:check` | 通过（0 warning） |
| 单测（等价直跑 `npx vitest run`） | **389 文件 / 4205 用例：1 失败 / 4204 通过** |
| `verify-changelog` | OK（覆盖当前版本，条目顺序正确） |
| `verify:readme` | OK（语言切换条之外没有中文） |
| `verify:changelog-language` | OK |
| `verify:commit-subject-language` | OK |
| `verify:sandbox` | PASS（全部扩展入口） |
| `verify:tokens` | TOKENS_VERIFY_OK（root=81 dark=54 exempt=20 alias=6） |
| `verify:icons` | ICON_AUDIT total=138 named=117 unnamed=21 known=21 new=0 |
| `verify:sliders` | SLIDER_NAMES_OK sliders=10 named=10 |

**唯一失败的用例**：`src/localization/__tests__/quick-access-rename.test.ts >
dashboard board rename to "quick access" > leaves no reference to the old board name in any user-facing string`。
**单跑该文件 = 4 用例全绿（耗时 6.2 s）** ⇒ 判为并行高负载下的不稳定用例，不是本批引入
（它扫描全仓用户可见字符串，而本批新增的是 `zoomIn` / `zoomOut` / `zoomReset` /
`enterFullscreen` / `exitFullscreen` / `fullscreenFailed` / `psdPreviewFailed` /
`psdPreviewUnsupportedRemote` 八个 quickView 键，与「旧看板名」无关）。

**为什么没整条跑完**：项目脚本 `scripts/vitest-run.mjs` 在「轻量批次」里把 `maxWorkers` 定为 2
（`cpus=20`），378 个单测文件跑了约 40 分钟仍未出结果，被主动停止；随后改用等价直跑
（`npx vitest run`，默认并发）拿到上表数字。下一棒时间充裕时仍应整条跑一次 `npm run check` 归档。

**本批新增单测**：`src/modules/quick-view/utils/__tests__/image-zoom.test.ts` —— 9 用例全绿。

**首跑红过的三处（已修，留痕备查）**：
1. `quick-view.vue:131/705/714` —— `@stylistic/object-property-newline`（对象属性必须换行）。
2. `quick-view.vue:721-723` —— `@stylistic/indent`（嵌套处缩进，上一条的修法留下的）。
3. `quick-view.vue:1824` —— `stylelint alpha-value-notation`，`hsl(... / 0.88)` 要写 `88%`。

---

## 五、本轮明确未做 / 未验证（下一棒接手点）

1. **真机界面取证全部未做**。缩放、全屏、左右切换、空格退出定位、PSD 预览这五项都属
   「缺界面证据」的功能，必须在 `npm run tauri:build` 的打包产物上验，`tauri dev` 的界面结论一律作废
   （`RouterView` 挂载但不渲染子组件是 dev 构建的已知特性，不是缺陷）。
2. **PSD 预览需要一份真实 PSD 夹具**。本批只有 Rust 单测用的合成 PSD（`minimal_rgb_psd`），
   真机需要一张真实的、带图层的 PSD 才能看出「预览不是空白/不是缩略图放大」。
3. **缓存的 64 个上限没有在真机上压过**。逻辑在 `enforce_psd_preview_cache_limits`，
   单测只覆盖「写入 + 复用」，没覆盖「超限删最旧」。
4. **左右键的边界未验**：只有一个图片的目录里按左右键应当无反应；混排目录里应当只在图片间步进。
5. 发版（版本号 + 根 `CHANGELOG.md` + 双通道发布）**仍未拍板**，本批未做。

---

## 六、装包位置与坑

- 本轮安装包：`release\local-builds\FluxFile_5.0.2_x64-setup.exe`，
  47,573,305 B，sha256 `6d6f1bf116d0e66654fd405d0b59cf943c61818bd75eb9bca3be493d86ac59c2`。
- **为什么在 `local-builds` 而不是 `release` 根**：`publish-bundle-to-release.mjs` 发现
  `release\FluxFile_5.0.2_x64-setup.exe` 已存在且内容不同（那是已发布资产的副本），
  按「不覆盖原文件」的规则改写到 `local-builds\`。这是预期行为，不是打包失败。
- 打包入口只用 `.superpowers/sdd/build-fb4.cmd`（锁 1.90 工具链、预检标准库残缺、
  内部 `> log 2>&1` 不挂 stdout 管道）。本轮耗时约 13 分钟（Rust release 全量编译）。
- 用户真实数据在 `%APPDATA%\com.fluxfile.app\user-data\`。要在 release 产物上验又不想动真实数据，
  只能「备份 → 灌夹具 → 验收 → 恢复」，**恢复顺序必须是先杀进程 → 再 restore**。

---

## 七、第二轮取证尝试（2026-12-13 晚）：CDP 路线失败，走回 OS 注入

### 7.1 结论

**五项界面验收仍未取证**。失败原因不是被测功能，而是取证通道把被测对象弄坏了，详见 7.3。

### 7.2 本轮做了什么

1. 用 `.superpowers/sdd/b72-patch-flag.cjs` 给 `src-tauri/tauri.conf.json` 的三个窗口声明
   各注入 `"additionalBrowserArgs": "--remote-debugging-port=9333"`，重新打包出取证二进制
   （`src-tauri/target/release/fluxfile.exe`，89,843,712 B）。
2. 取证版启动成功，**主窗 CDP 可用**（`http://127.0.0.1:9333`，唯一 page 目标
   `http://tauri.localhost/navigator`），主窗功能正常：夹具目录列出 12 行、点选后 `[data-selected]` 生效。
3. **快速查看窗一次都没有被创建**，两条入口都试过：
   - 空格键：探针实测按键确实送达页面（`{key:' ',code:'Space',keyCode:32,trusted:true,def:false}`），
     合成 `KeyboardEvent` 也送达；
   - 右键菜单「快速查看 Space」项（共 18 项中确实存在）：点了同样没有 quick-view 窗口。
   - 已排除：`[role="dialog"]` 计数为 0、`activeElement` 是 DIV、selected=1、只有一个 `.file-browser` 窗格。
4. 现场已复原：进程先杀（`PROC_EMPTY=True`）再 restore，四个 json 的 sha256 与备份逐字一致
   （`user-workspaces.json` 2022 B `f41d4263…996d`、`user-settings.json` 8705 B `cafedee2…02f6`、
   `user-remote-connections.json` 2373 B `8571def7…219f`、`user-stats.json` 30846 B `74133af4…cddb`）；
   `psd-previews` 目录**不存在**，证明本轮没有产生任何 PSD 缓存；
   `tauri.conf.json` 已回滚到零改动（`FLAG_LINES=0`、`git diff` 为空）。
   交付安装包曾被取证构建覆盖（47,506,842 B），已用副本还原并回读 `MATCH=True`（47,573,305 B）。

### 7.3 根因（有代码依据，非猜测）

快速查看窗不是配置文件创建的，而是前端动态创建：
`src/utils/auxiliary-windows.ts:311` 用 `new WebviewWindow(label, options)`。
`tauri.conf.json` 里 `quick-view` / `print-view` 都是 `create:false`。

⇒ 我在配置里加的 `additionalBrowserArgs` **不会继承给动态创建的辅助窗**。
更关键的是创建流程本身（`auxiliary-windows.ts:288-334`）：创建后要**等子窗回发
`quick-view:window-ready` 事件**，超时（`AUXILIARY_WINDOW_READY_TIMEOUT_MS`）就
`reject` → `catch` 里把已经建出来的窗口**主动关掉** → `throw`。

⇒ 所以「窗口不存在」有两种可能，肉眼无法区分：①WRY 直接拒绝创建；②窗口建了但 ready 事件没来，
被这段代码自己关掉。**取证旗标让子窗 webview 初始化异常，触发②是最省事的解释**（推断，未取到显式报错）。
⇒ 教训：**验收装置绝不能改变被测进程的启动参数**。CDP 这条路线与「验辅助窗」天然冲突。

### 7.4 下一棒怎么做（推荐路线，零构建成本）

**不要另打取证包**，直接装交付的安装包 `release/local-builds/FluxFile_5.0.2_x64-setup.exe`
（它就是最终产物，装它就是真机验收），然后：

1. 备份真实数据（**别用 `b71-seed-env.cjs backup`**，它在旧备份存在时不会覆盖；
   直接按 LIVE 复制到 `.superpowers/sdd/b72/userdata-live/` 并逐文件记 sha256，本轮已这样做）。
2. 灌夹具：`node .superpowers/sdd/b71-seed-env.cjs seed-workspace C:\Users\Duanyi\b72-fixture\mix`，
   再 `set-locale ch`。
3. 取证手段改用 **OS 级**：`.superpowers/sdd/app-key.ps1` 的 `SendInput`
   （文本走 `KEYEVENTF_UNICODE`，普通键走 VK）+ `PrintWindow(hwnd,hdc,2)` 截图。
   辅助窗起来后重新 `EnumWindows` 取 class `Tauri Window`、可见、面积第二大者（主窗最大）。
4. **给足等待**：ready 超时可能到十几秒，不能「按完键立刻枚举」就判失败；
   枚举时不要过滤 `IsWindowVisible`，`visible:false` 的窗口也要算。
5. 五项判据见 `.superpowers/sdd/b72-cdp-drive.mjs` 里的断言文本，可照搬到截图判读。
6. 收尾：先杀进程 → 再 restore → 核对四个 sha256 → 删掉本次新生成的 `psd-previews`。

### 7.5 可复用装置（都在 `.superpowers/sdd/`）

| 文件 | 用途 |
| --- | --- |
| `b72-patch-flag.cjs` | `apply` / `revert` / `check` 三态注入 CDP 旗标（保留 CRLF，revert 后 diff 为空） |
| `b72/make-fixtures.py` | 生成 4 张 1800×1200 PNG + 0 图层 PSD（6,480,050 B）+ 2 图层 PSD（23,760,218 B） |
| `b72/userdata-live/` | 真实用户数据逐字副本（4 个 json + sha256） |
| `b72/delivery-clean-5.0.2.exe` | 交付安装包干净副本（被构建覆盖后用它还原） |
| `b72/STATUS.md` | 本轮完整状态与证据清单 |
| `b72-eval.mjs` | 主窗 CDP 通用求值（`node b72-eval.mjs navigator '<js>'`） |
| `b72-probe-key.mjs` / `b72-probe-menu.mjs` | 按键送达 / 右键菜单项探针 |

夹具（已在盘上，可直接复用）：`C:\Users\Duanyi\b72-fixture\mix`（4 PNG + 1 TXT + 2 个 PSD）、
`C:\Users\Duanyi\b72-fixture\single\b72-only.png`（单图目录，验左右键边界用）。

### 7.6 门禁终值（本轮补齐，§四 的「未跑完」已作废）

`npm run check` 整条跑完，**`CHECK_EXIT=0`**（日志 `.superpowers/sdd/b72/check.log`，20,418 B）：

| 步骤 | 结果 |
| --- | --- |
| `ts`（`vue-tsc --build`） | 通过 |
| `lint:eslint:check`（`--max-warnings 0`） | 通过 |
| `lint:stylelint:check`（`--max-warnings 0`） | 通过 |
| `test:unit:run` 轻量批次 | **386 文件 / 4173 用例全过**，241.31 s |
| `test:unit:run` 重批次 | **3 文件 / 32 用例全过**，30.43 s |
| `verify-changelog` / `verify:readme` / `verify:changelog-language` / `verify:commit-subject-language` | 全 EXIT=0 |
| `verify:sandbox` | EXIT=0 |
| `verify:tokens` | `TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`（另 3 条对比度 REPORT，非失败） |
| `verify:icons` | `ICON_AUDIT total=138 named=117 unnamed=21 known=21 new=0` |
| `verify:sliders` | `SLIDER_NAMES_OK sliders=10 named=10` |

⇒ **本批代码侧门禁无缺口**；未完成的只剩 §五 那五项真机界面取证。

---

## 八、第三轮：真机界面验收（2026-12-14，只用已安装 5.0.2 产物，不打包 / 不用 CDP）

### 8.1 结论速览

| 项 | 状态 | 硬证据 |
| --- | --- | --- |
| ① 滚轮 / 加减号缩放 0.25–8 边界 | **成立** | `shots/uia-qv-zoommax.txt:12`（`800%`）、`uia-qv-zoommin.txt:12`（`25%`）、`uia-qv-open.txt:11`（`100%`→`125%`→`100%`） |
| ② F 全屏 / 退出 | **成立**（失败提示无法构造） | `RECT_BEFORE_F=788,381 2264x1324` → `0,0 3840x2160` → 精确回原位；`shots/g04-fullscreen-on.png`(834,252 B)、`g05-fullscreen-off.png` |
| ③ 左右键只在同目录图片间步进、首尾停住 | **成立** | `shots/run-i.log`：`a10`→`a24`→`zz-psd.psd`（跳过 `zz-note.txt`），`T_R16`–`T_R20` 全 `zz-psd.psd`；`T_L24=a01.png`，`T_L25`–`T_L30` 全 `a01.png` |
| ④ 空格退出后主窗定位并居中 | **定位成立 / 居中未坐实** | `T_AT_CLOSE=a22.png`、`QV_GONE=True`、`FG=FluxFile`；列表整体上移 713 px（`a22` `2177→1464`），全部行位移一致 |
| ⑤ PSD 真渲染 + 缓存落 `psd-previews` | **失败（真实缺陷）** | UIA 文本 `Failed to render the PSD preview.`；两候选缓存根均不存在，`%APPDATA%`/`%LOCALAPPDATA%` 深度 4 全盘扫描零命中 |

### 8.2 ③ 的根因（本轮的实质发现）

「左右键无反应」**不是**业务逻辑缺陷，而是注入侧的缺陷：`keybd_event` 打方向键时**必须带 `KEYEVENTF_EXTENDEDKEY`**（`VK_LEFT=0x25` / `VK_RIGHT=0x27` 是扩展键），否则应用收不到。补上后（按下 `flags=0x1`、抬起 `flags=0x3`；Space / Esc / F 等非扩展键仍是 `0` / `2`）导航立刻恢复正常。

判定链（当时怎么排除业务缺陷的）：同一次运行里 `F`（全屏）与 `Space`（关窗）都生效 ⇒ 按键确实进了页面，`handleKeydown`（`quick-view.vue:1207-1242`）也在跑；`IMAGE_EXTENSIONS`（`src/stores/runtime/quick-view.ts:23`）含 `psd` ⇒ 步进进入 PSD 不算越界。

⚠️ **这条经验要写进装置规范**：任何用 `keybd_event` / `SendInput` 打方向键、Home/End、Insert/Delete 等扩展键的探针，都必须带扩展位，否则会得到「功能坏了」的假结论（本批为此白跑了一整轮 `run-g.ps1`）。

### 8.3 ④ 差在哪一步

实现意图是「居中」：`registerQuickViewClosedListener` → `file-browser.revealEntryByPath` → `scrollToPath(path, 'center')`，而 `use-file-browser-focus.ts:74-75` 确实用的是 `scrollIntoView({ block: 'center' })`。

实测只证明「滚过去了」：26 行夹具里 `a22.png` 打开前 `top=2177`（已在窗口可视区之外），关闭后 `top=1464`，位移 713 px；同时 `a01.png` 从 `303 → -410`，**所有行位移量完全一致**（不是布局重排，是真滚动）。但 `1464` 行中心（≈1508）与主窗几何中心（窗口 `-12,-12 3864x2100` ⇒ 约 1038）对不上。

⇒ 下一棒补两条判据之一即可定论：**(a)** 关闭后立刻 `PrintWindow(hwnd,hdc,2)` 截图，肉眼/像素确认该行是否在列表视口中央；**(b)** 用 UIA 取文件列表容器的 `BoundingRectangle`，与目标行中心比对（注意列表容器可能是虚拟滚动容器，`BoundingRectangle` 会报 `-∞`，需逐元素 try/catch）。

### 8.4 ⑤ 的根因边界（下一棒从这里接手）

已坐实的**排除项**：
- 命令存在：`src-tauri/src/lib.rs:613` 在 `generate_handler!` 里；exe 内可查到 Rust 字面量 `generate_psd_preview` 与 `psd-previews`，而前端资源是压缩打包（`Failed to render the PSD preview`、`psdPreviewFailed`、`render_psd_preview_png` 在 exe 里都查不到）⇒ 这两条命中**只能来自 Rust**。
- 参数对齐：前端 `maxDimension: PSD_PREVIEW_MAX_DIMENSION`，`PSD_PREVIEW_MAX_DIMENSION = 2560`（number，`quick-view.vue:155`）；Rust 侧 `max_dimension: Option<u32>`，Tauri v2 默认 camelCase 映射，能对上。
- 前端确实走到了 `invoke`：屏幕上出现的是 `quickView.psdPreviewFailed` 的**值**，即 `catch` 分支，说明 promise 被 reject，不是「没调用」。

由此推出：**reject 来自 Rust 侧 `Err` 或 IPC 层**，而 `fs::create_dir_all`（`psd_thumbnails.rs:423`）之前的候选只有五个 —— `is_psd_path`（`:399`）、`fs::metadata`（`:403`）、`is_file`（`:406`）、`MAX_PSD_FILE_SIZE_BYTES = 256 MB` 闸门（`:412`，实测文件仅 286,488 B 必过）、`app_dirs::app_data_dir`（`:464`，release 下 `isolated_root()` 为 `None`，走 Tauri `app_data_dir()`）。

**要拿到确切错误串，只能一次带日志的 debug 构建**（`console.warn` 落在拿不到的 webview console 里；本项目 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` 不透传，CDP 路线上一轮已定性失败）。做法建议：在 `generate_psd_preview` 的每个 `map_err` 前加一行 `log::warn!`，或直接把 `Result` 的 `Err` 文本回显到 UI 上跑一次，再回滚。**这一步需要用户解锁一次打包**（本批约束是「不再打包」）。

### 8.5 本轮装置与踩坑

装置在 `.superpowers/sdd/b72b/`：`run-g.ps1`（首轮，②④ + 缩放）、`run-h.ps1`（方向键扩展位验证）、`run-i.ps1`（长夹具 26 项，③ 边界 + ⑤ 缓存探测）。注入配方与上一轮相同（`PostMessage` 鼠标、`keybd_event` 键盘、`ScreenToClient` 换算），全部 `SetProcessDPIAware()` 开头。

两个新坑，**已钉进 `docs/open-items-2026-11-24.md` 同一行**：

1. **PowerShell 变量名不区分大小写**：`param([string]$Src)` 给 `$Src` 加了类型约束，循环里再写 `$src = $pngs[$i]`（`FileInfo`）会被强转成字符串 ⇒ `$src.FullName` 恒为 null ⇒ `Copy-Item` 24 次全失败、夹具只建出 1 个文件（`LONG_FILES=1`），而脚本**不中断**，整轮跑完才看出无效。改名 `$pf` 后正常（`LONG_FILES=26`）。
2. **UIA 遍历 Chromium 树会遇到 `-∞`**：`BoundingRectangle.Width` 对虚拟滚动容器报 `-∞`，`[int]` 强转抛 `Cannot convert value "∞" to type "System.Int32"`，把整段取证吞进 `catch` ⇒ 逐元素 try/catch 并记 `-1`。

### 8.6 数据纪律执行情况（本轮三次运行，每次都核）

- 顺序恒为 **先 `Stop-Process` → 等 4 s → 确认 `PROC_ALIVE=0` → 再 restore**（应用退出时会把内存里的统计写回，进程没死透就 restore 等于白做）。
- 4 个 json 在**两个**数据目录各写一遍：`%APPDATA%\com.fluxfile.app\user-data` 与遗留 `%APPDATA%\com.sigma-file-manager.app\user-data`，**8 项全部 `match=True`**（`user-remote-connections.json` 2,373 B / `user-settings.json` 8,705 B / `user-stats.json` 30,846 B / `user-workspaces.json` 2,022 B）。
- 真值备份 `.superpowers/sdd/b72b/userdata-live2`（`backup` 语义是「不存在才建」，**不要**被旧备份顶掉）。
- `psd-previews` 因 ⑤ 的缺陷根本不会被创建，本轮**无缓存残留可删**。

### 8.7 还没做的

1. **⑤ 根因取证**（需一次带日志的 debug 构建，待用户裁决）。
2. **④ 的居中判据**（补一张关闭后主窗截图或量列表容器矩形）。
3. **② 的全屏失败提示**（不构造特殊环境无法触发）。
4. **README 中英两套全屏截图**：`README.md:23` 用 `docs/screenshots/afm-main-window-en.png`（1,626,746 B，与 `afm-browser-en.png` 字节数相同，疑为同一张），中文版 `README.zh-CN.md` 首图是海报 `fluxfile-poster-zh.jpg`、泳道图用 `afm-theme-*-zh.png` 与 `afm-dashboard-*-zh.png`；`docs/screenshots/` 里 `afm-main-window-en.png` / `afm-main-window-zh.png` 均停留在 2026-11-01。
5. 批次 72 全部改动**仍未提交 / 未推送 / 未发版**。

---

## 九、第四轮：⑤ 根因坐实并修复（2026-12-14，用户授权「打包一次查根因」）

> 本节**取代 §8.1 的 ⑤ 行与 §8.4 全文**。⑤ 不是「待查」而是**两处真实缺陷**，都已修复并在真机上复验通过。

### 9.1 结论速览

| 项 | 结论 | 硬证据 |
| --- | --- | --- |
| ⑤-a 命令被 ACL 拒 | **已修**：`src-tauri/permissions/app-commands.toml` 补 `"generate_psd_preview",` | 修复前界面回显 `Failed to render the PSD preview. [[DIAG generate_psd_preview not allowed. Command not found]]` |
| ⑤-b 渲染器把画布放大 | **已修**：`render_psd_preview_png` 只缩不放 | 单测 `renders_psd_preview_png_at_full_canvas_size_when_under_the_limit` 修前 `left: 2560 / right: 4` |
| ⑤ 真机复验 | **成立** | `DIAG\| generate_psd_preview path=.../logo_ec_4ch_rle.psd max_dimension=Some(2560) result=Ok("C:\Users\Duanyi\AppData\Roaming\com.fluxfile.app\psd-previews\abc1fe8...png")`、`CACHE_B=True`、`shots/j01-qv-psd.png`(163,017 B) 显示 EC logo 真渲染 + 100% + 底部缩略图条 |
| 单测 | **全绿** | `cargo test --lib`：`1957 passed; 0 failed; 7 ignored`（`build-fb4.cmd cargo-test`，`b72b\psd-acl-test.log`） |

### 9.2 ⑤-a：Tauri v2 ACL 漏授权（根因链，可复现）

1. `src-tauri/build.rs` 用 `tauri_build::try_build(Attributes::new().app_manifest(AppManifest::new()))` ⇒ **所有**自定义命令（含本地来源）都要过 ACL。
2. 白名单在 `src-tauri/permissions/app-commands.toml` 的 `commands.allow`，通过 `permissions/default.toml`（`[default] permissions = ["allow-app-commands"]`）被 `capabilities/default.json` 的 `"default"` 条目引用，覆盖窗口 `main` / `quick-view` / `print-view`。
3. 该列表**漏了 `generate_psd_preview`**（修前在该文件里 `psd` 命中 0 次，`generate_image_thumbnail` 命中 1 次）⇒ 前端 `invoke` 直接以 `... not allowed. Command not found` reject。
4. 守卫测试 `src-tauri/src/remote/commands.rs:1453 app_acl_commands_cover_generate_handler`（`include_str!("../lib.rs")` 截 `generate_handler![...]` 与 `commands.allow` **逐项比对 `assert_eq!`**）在修前是红的，补白名单后转绿 ⇒ **以后同类漏授权会被单测拦住**。

**为什么不是「注入没生效」**：修复前 `%TEMP%\fluxfile-psd-diag.log` 不存在（`DIAG_LOG_EXISTS=False`），但 exe 内可查到字符串 `fluxfile-psd-diag`（二进制搜索命中）⇒ 代码编进去了、命令体没执行，正好对应 ACL 拒绝。

### 9.3 ⑤-b：缩略图解码器把 4×2 画布拉到 2560 宽

`decode_psd_thumbnail_bytes` 用 `DynamicImage::resize(max, max, Triangle)`，语义是「等比塞进方框」，**不分方向也不判大小**，小画布会被**上采样**到上限。

修复点选在预览入口 `render_psd_preview_png`（**不动共享函数**，因为缩略图通道有既有测试契约要求 `2x2 → 384` 上采样）：

```rust
let header = parse_psd_header(bytes)?;
let canvas_longest = header.width.max(header.height).max(1);
let image = decode_psd_thumbnail_bytes(bytes, clamped.min(canvas_longest))?;
```

即「只缩不放」。`cargo test --lib` 随之全绿。

### 9.4 ④ 居中的判定（本轮终值：**仍只到「定位成立」，居中未坐实**）

- 目标必须是**可视区内的行**：虚拟列表里 `a22.png` 的 UIA 矩形是 `T=2107`（窗高 2100）⇒ 行在树里但屏幕外，`PostMessage` 点在客户区之外，**选不中 ⇒ 参数没选中 ⇒ 空格不开快速查看**（`ROW_BEFORE a22.png T=2107` 后 `QV_NOT_OPEN_A`）。
- 下一棒复测的正确取法：挑**当前可视区最上面那一行**（`T` 最小且 `T > 主窗T+150`），开 QV 再关，若它**下移**到列表带中央即「居中」成立；用「最底一行是否上移」亦可。可视带用同名夹具行的 `min(T)..max(T+H)` 近似（`k-uia-after-close.txt` 记录格式 `name|L= T= W= H=`）。
- 已有旁证（§8.3）：关闭后列表整体上移 713 px、所有行位移一致 ⇒ 是真滚动，不是重排。

### 9.5 本轮装置与两个新坑

装置：`b72b\build5.cmd`（`cargo-build-prod` 成功后**串接**验收）、`b72b\run-k.ps1`（④ + 中英全屏截图）。

1. **后台封装任务会在 `cargo test` 后被标 failed**（本轮两次：`build3.cmd` 的 `build3.out` 停在 `cargo test exit code: 0`，`build4` 停在编译告警，`build3.wrap.out` 反复报 `The process cannot access the file because it is being used by another process`）⇒ **构建与验收一律写进同一个 `.cmd`、内部 `>> logfile 2>&1` 重定向**，外层不再加 `>` 到同一个文件；判断成败只看 `.cmd` 自己打印的 `[b5] build rc=0` **加** `fluxfile.exe` 的 mtime。
2. **本机 `powershell.exe` 没有 `Get-FileHash`**（`run-j.ps1` 的 8 次哈希比对全部 `CommandNotFoundException`，但脚本不中断）⇒ 探针里**不要用 cmdlet 做完整性判据**，改比字节数 + 事后用 `pwsh` 复核 sha256。

### 9.6 README 全屏截图（本轮已换）

- `README.md:23` 的首图指向 `docs/screenshots/afm-main-window-en.png`，已用本轮**全屏（`-12,-12 3864x2100`）英文界面**实拍替换：`531,625 B`（原 1,626,746 B，实际拍的是搜索页）。
- `docs/screenshots/afm-main-window-zh.png` 同步替换为**中文界面**实拍：`521,742 B`。⚠️ `README.zh-CN.md` 的首图是海报 `fluxfile-poster-zh.jpg`，**未引用** `afm-main-window-zh.png`；中文版里的 `afm-theme-*-zh.png` / `afm-dashboard-*-zh.png` 仍是 2026-11-01 的旧图（要换需按主题 / 仪表盘逐个切换状态再拍，属独立一轮）。
- 实拍装置：`run-k.ps1` 的 phase B（`set-locale en|ch` → 重启 → 等 9 s + 6 s → `PrintWindow(hwnd,hdc,2)`）。

### 9.7 数据纪律（本轮 3 次运行，每次必核）

`run-j`（⑦ 复验）+ `run-k` 两次：每次都是**先杀进程 → 等 4 s → `PROC_ALIVE=0` → 再 restore**；两目录 4 文件共 8 项 `bytes_match=True`，事后用 `pwsh` 复核 **sha256 两目录全 `True`**；`psd-previews` 缓存两候选根均已清理、进程数 0。

### 9.8 还没做的

1. **④ 居中复测**（按 §9.4 的取法，约一轮 3 分钟）。
2. **中文 README 的主题 / 仪表盘旧图**（2026-11-01）未换。
3. **release 打包未跑**：本轮 ⑤ 的复验用的是 `build-fb4.cmd cargo-build-prod`（debug + `custom-protocol`，前端内嵌、与 `scripts/build-e2e-binary.mjs` 同路线，不覆盖已安装产物）。发布前仍需 `npm run tauri:build` 在安装包上再确认一次 ⑤。
4. **诊断代码未回滚**：`psd_thumbnails.rs` 的 `psd_diag` + `generate_psd_preview` 包装层仍在（只追加写 `%TEMP%\fluxfile-psd-diag.log`），提交前要撤掉；Vue 侧的 `[[DIAG ...]]` 回显已撤（`quick-view.vue` 9:03:31 版本已无 `DIAG`）。
5. 批次 72 全部改动**仍未提交 / 未推送 / 未发版**。

## 十、第五轮：release 打包 + release 产物复验 ⑤ + 门禁全绿（2026-12-14，用户指令「打 release 包并跑门禁」）

> 本节 10.1–10.3 **取代 §9.8 的第 3、4 条**（release 打包已跑、诊断代码已回滚）。

### 10.1 打包结论

- 走 `build-fb4.cmd` **默认模式**（它本身就是 `npm run tauri:build`）：`cargo 1.90.0 (840b83a10 2025-07-30)` / `rustc 1.90.0 (1159e78c4 2025-09-14)`，preflight ok，Rust release 编译 **7m20s**，`[rel2] build-fb4 rc=0`。
- 安装包：`src-tauri\target\release\bundle\nsis\FluxFile_5.0.2_x64-setup.exe`，**47,516,703 B**，2026-12-14 **10:16:09**。
- `release\FluxFile_5.0.2_x64-setup.exe`（47,558,297 B，12-13 13:52:54）**未被覆盖属预期**：`scripts/publish-bundle-to-release.mjs` 判定那是已发布资产的副本，新包改写进 `release\local-builds\FluxFile_5.0.2_x64-setup.exe`。版本号本轮未 bump，仍是 5.0.2。

### 10.2 release 产物上 ⑤ 成立

应用 `src-tauri\target\release\fluxfile.exe`（**89,981,952 B**），脚本 `b72b\run-j.ps1 -AppExe <release exe> -Src C:\Users\Duanyi\b72b-psd`，日志 `b72b\shots\run-l2.out`：

| 项 | 值 |
| --- | --- |
| 目标行 | `ROW logo_ec_4ch_rle.psd try=2 top=411`（可视区内） |
| 快速查看 | `QV_TITLE=FluxFile \| Quick View - logo_ec_4ch_rle.psd` |
| 后端执行 | `CACHE_A=False CACHE_B=True` ⇒ `generate_psd_preview` 在 release 构建里真执行并写出预览 PNG（ACL 修复同样生效） |
| 诊断日志 | `DIAG_LOG_EXISTS=False` 属预期（诊断代码已回滚） |
| 截图 | `b72b\shots\j01-qv-psd.png` **130,494 B**：EC logo 真渲染、控件显示 `100%`、底部缩略图条、底部提示「按空格或 Esc 关闭。左右方向键：上一个或下一个文件。」，**无错误回显** |

### 10.3 门禁全绿

`npm run check` → `[rel3] check rc=0`，日志 `b72b\rel3-check.out`：

- ts / eslint / stylelint 无 error；
- 单测 `Test Files 386 passed (386)`、`Tests 4173 passed (4173)`（另有第二批 3 files / 32 tests）；
- `verify-changelog`、`verify:readme`、`verify:changelog-language`、`verify:commit-subject-language`、`verify:sandbox`、`verify:tokens`（`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6`）、`verify:icons`（`ICON_AUDIT total=138 named=117 unnamed=21 new=0`）、`verify:sliders`（`SLIDER_NAMES_OK sliders=10 named=10`）全过。

### 10.4 数据纪律（release 构建读真实 user-data，两次运行）

两次都以「先 `Stop-Process` → `PROC_ALIVE=0` → 再 restore」收尾；`com.fluxfile.app` 与 `com.sigma-file-manager.app` 两处 4 文件共 **8 项 `bytes_match=True`**（2373 / 8705 / 30846 / 2022 B）；`psd-previews` 缓存已清、`fluxfile` 进程数 0。

### 10.5 本轮新坑

1. **`build-fb4.cmd` 的工具链注入被 `setlocal` 限制在它自己的调用内**：`rel1.cmd` 里 `call build-fb4.cmd cargo-test` 之后**直接** `call npm run tauri:build`，`cargo` 已不在 PATH ⇒ `failed to run 'cargo metadata' ... program not found`（且失败会短路后面的门禁）。正解：用 `build-fb4.cmd` **默认模式**，或把注入与 npm 调用放在同一个 cmd 作用域里。
2. **虚拟列表里「行存在」不等于「行可点」**：`ROW` 的 `top=2732` 超过窗高 2100 时 `PostMessage` 落在客户区外 ⇒ `QV_NOT_OPEN`。验收必须保证目标行在可视区内（本轮改用只有 3 个文件的夹具目录 `C:\Users\Duanyi\b72b-psd`，PSD 行 `top=411`）。
3. **markdown 表格里的裸 `|` 会被 GFM 当列分隔符**：`DIAG| generate_psd_preview ...` 让该行变 4 列，`readme-markdown-table.test.ts` 直接红（`headerLine: 370`）。表格单元格内竖线写 `\|`。
4. **`bgtask_ack.json` 的 schema 是 `{"acks": {"<session_id>": {"task_ids": [...], "until_ms": ...}}}`**：只在顶层写 `task_ids`，闸门不认。
5. **并发跑真机验收 + 全量单测会让 vitest worker 被拖死**（`failedFiles=0`、零断言失败，但 `Worker exited unexpectedly`，降并发重试两次仍红）。独占重跑即绿（280s → 约 6 分钟）。

## 十一、第六轮：④「关闭快速查看后目标行居中」在 release 产物上成立（2026-12-14，用户指令「先补 ④ 居中复测」）

> 本节**取代 §9.4 的终值**（那里写的是「居中原值未坐实、判据缺失」）。结论：④ 成立，且本轮把「居中判据」从行带改成了真正的列表视口。

### 11.1 结论

- 判据：目标行中心与**列表滚动容器**中心的偏差 `|DELTA| <= TOL`，`TOL = max(60, 行高 × 0.6) = 60` px。
- 实测：`TARGET_TOP=1109`、`TARGET_CENTER=1154`、`VIEWPORT=233..2012`、`VPC=1122` ⇒ **`DELTA=+32` px = 0.36 行高（`ROW_H=90`）**，`CENTERED=True`。
- 判别对照（这条是本轮的实质内容，专门排除「本来就在中间」的假通过）：点行打开快速查看**之前**，同一目标行是「可视区最下一行」、`DELTA_BEFORE=762`；按空格关闭后回到 `+32` ⇒ 列表真的发生了约 **730 px 的定位滚动**，不是静止画面。
- 两次独立运行给出**逐字相同的 TOP**：上一轮目标 `a20.png` `T=1109`、本轮 `a19.png` `T=1109`，偏差恒为 `+32`。⇒ 这是 `scrollToPath(path,'center')` 之后再 `scrollIntoView({block:'center'})` 的取整/行高对齐产生的**常量偏移**，不是噪声。源码判据见 `src\modules\navigator\components\file-browser\composables\use-file-browser-focus.ts:65-82`。

### 11.2 装置必须怎么改（`b72b\run-k.ps1`）

1. **视口只能取列表滚动容器，不能取 render widget**。容器实测 `ControlType.Group L=837 T=233 W=2567 H=1779`（即 233..2012）；render widget 是 `0..2078`（中心 1039）。取错时同一帧数据会从 `DELTA=+32 / CENTERED=True` 变成 `DELTA=+115 / CENTERED=False` —— **一个成立的结论被判成不成立**。
   - 修正：pass1 只收 `W>2000 && W<3400 && H>1000 && H<1950 && L<900`（把满宽满高的 render widget 排除），取面积最大者；找不到才回落旧口径并打印 `VP_FALLBACK render-widget`。
   - 正向副作用：行过滤复用同一 `VpBot` 后，「可视区最下一行」从 `a20`(T=1928，底 2018 已溢出 2012) 纠正为 `a19`(T=1839)。
2. 输出口径：`TARGET_TOP / TARGET_CENTER / VIEWPORT / VPC / VPL / VPW / DELTA / DELTA_BEFORE / DELTA_AFTER_CLICK / ROW_H / TOL / CENTERED`。

### 11.3 留证

| 项 | 值 |
| --- | --- |
| 应用 | `src-tauri\target\release\fluxfile.exe`，**89,981,952 B**（release 产物，非 dev） |
| 命令 | `run-k.ps1 -AppExe <release exe> -Src C:\Users\Duanyi\b72b-real -SkipReadme` |
| 关键日志行 | `VIEWPORT=233..2012 VPC=1122 BEFORE_CENTER=1884 DELTA_BEFORE=762`；`AFTER_CLICK_CENTER=1884 ... DELTA_AFTER_CLICK=762`；`TARGET_TOP=1109 TARGET_CENTER=1154 VIEWPORT=233..2012 VPC=1122 VPL=837 VPW=2567 DELTA=32 ... ROW_H=90 TOL=60 CENTERED=True` |
| 截图 | `b72b\shots\k01-main-after-close.png` **579,424 B**（12-14 11:15:10） |
| UIA 行档 | `b72b\shots\k-uia-after-close.txt` **25 行**；`a19.png\|L=872 T=1109 W=2497 H=90`，`a01..a06` 为负 T（已被滚出视口上方） |
| 夹具 | `C:\Users\Duanyi\b72b-real`（31 文件：a01..a24 + b72-img-01.png + logo_ec_4ch_rle.psd + zz-*） |

### 11.4 数据纪律（release 构建读真实 user-data，本轮两轮）

两轮都以「先 `Stop-Process` → `PROC_ALIVE=0` → 再 restore」收尾；`com.fluxfile.app` 与 `com.sigma-file-manager.app` 两处 4 文件共 **8 项 `bytes_match=True`**（2373 / 8705 / 30846 / 2022 B）；两轮之间无残留 `fluxfile` 进程。中途被取消的一轮已手工 PRE_RESTORE，同样 8 项 match。

### 11.5 本轮新坑（已并入 AGENTS.md §5）

6. **Tauri 应用不止本项目一个**：只按 class=`Tauri Window` 枚举会抓到 Clash Verge（`MAIN TITLE=Clash Verge RECT=369,176 3033x1752`）。必须 `GetWindowThreadProcessId` 后按**进程名**过滤，`TITLE=FluxFile` 才算对。
7. **UIA 全扫主窗拿不到 WebView 内容**：`FromHandle(主窗)` + `Descendants` + `TrueCondition` 只回 **33 个空 Pane**；先 `FromHandle(Chrome_RenderWidgetHostHWND)` 强制开 AX 后 `TOTAL=760`、`NAMEHITS=29`。
8. **PowerShell 函数名撞内置别名会静默改行为**：`Measure` 撞 `measure`(=`Measure-Object`) 报 `A positional parameter cannot be found`、`CP` 撞 `cp`(=`Copy-Item`) 直接复制文件。一律用 `RowBand` 这类非内置名。
9. **UIA 行名是整合串**：`a19.png — 240.6 KB 昨天 21:51 …`，正则带 `$` 锚点匹配不到 ⇒ 前缀匹配 + `$matches[0]` 取短名（顺带避开非 ASCII 破折号）。
10. **同名元素污染度量**：右侧详情面板里也有名为 `a19.png`/`a20.png` 的元素（`L=3436 W=385 H=317`），会被当成目标行。按宽度过滤（列表行 `W=2497`）比按 `ControlType` 稳。
11. **行带（band）中心 ≠ 视口中心**：虚拟列表会渲染视口外的缓冲行，判据一律用滚动容器矩形。

## 十二、批次 72 收口：中文 README 旧截图替换（2026-12-14）

### 12.1 做了什么

中文版 README 里 6 张 2026-11-01 的旧截图，全部换成 2026-12-14 的真机新图（release 产物 `src-tauri\target\release\fluxfile.exe`，**89,981,952 B**）。英文双胞胎 `*-en.png` 本轮不动。README 正文只改了 1 行文案，图片全是**普通 markdown 图片（无 width/height 属性）** ⇒ 换图不改版式。

| README 位置 | 图片 | 旧字节（2026-11-01） | 新字节（盘上回读） | 新图尺寸 |
| --- | --- | --- | --- | --- |
| `README.zh-CN.md:151` | `afm-theme-picker-zh.png` | 1,233,253 | **230,708** | 1931×870 |
| `README.zh-CN.md:152` | `afm-theme-vivid-light-zh.png` | 1,046,790 | **120,179** | 1931×1055 |
| `README.zh-CN.md:153` | `afm-theme-cool-light-zh.png` | 1,008,171 | **94,139** | 1931×1055 |
| `README.zh-CN.md:154` | `afm-theme-warm-dark-zh.png` | 1,160,656 | **89,870** | 1931×1055 |
| `README.zh-CN.md:208` | `afm-dashboard-hero-light-zh.png` | 1,520,539 | **332,444** | 1600×1014 |
| `README.zh-CN.md:209` | `afm-dashboard-card-enrichment-zh.png` | 658,958 | **110,827** | 1464×507 |

### 12.2 取证路线（为什么这么绕）

- **不缩窗**：改窗口尺寸 ⇒ Chromium AX 树停在旧布局、渲染面也不重排；**最大化 ⇒ AX 树新鲜**。⇒ 定案「保持最大化拍全窗（3864×2100）→ 离线 System.Drawing 裁切 + `HighQualityBicubic` 缩放」。
- **目录树在不在不看 AX，看像素**：新增 `TreePixels()`，对树所在带 `x=210..900 / y=140..1980` 每 6 px 采样，统计与主色不同的像素数。实测基线 **树开 ≈ 18,000 / 树关 ≈ 5,000**，分隔线取 10,000。
- **开关是「切换」不是「开/关」**：点一次关、再点又开，所以判定必须以像素为准，不能按点击次数推断。
- **点击前必须先让窗口取得焦点**：窗口非前台时第一次点击只用于激活窗口，开关根本没被触发（第三轮 cool 连点 3 次，像素数纹丝不动 = 18,073）。⇒ 点击前先在空白标签栏点一下做焦点预热，第四轮三张全部 1 次点击通过。

### 12.3 本轮新坑（装置级）

1. **`PrintWindow` 会拍到未绘制的纯黑块**：半张图没画完时，黑区被当成「非背景」，像素探针把半帧判成「树还在」（17,250 / 20,230）。⇒ 探针**跳过纯黑 (0,0,0)**，且点击后**连拍两帧取后一帧**。
2. **失败分支写同名文件会毁掉好帧**：第三轮失败时把 `theme-<t>-tree.png` 写成「树开着」的帧，覆盖掉了第二轮那张干净的 cool 帧（137,895 B → 278,080 B）。⇒ 失败分支改写 `theme-<t>-fail.png`；`theme-<t>.png` **只在判定干净时才落盘**。
3. **AX 树在启动后是陈旧的**：树明明在屏幕上，AX 里 `TreeHit=0`（假阴性）⇒ 树在不在一律看像素。
4. **`user-settings.json` 里的 `navigator.showFolderTree=false` 灌进去 UI 不生效**：种子已写该键，启动后树照样在 ⇒ 这条路走不通，只能点工具栏开关。

### 12.4 留证

| 项 | 值 |
| --- | --- |
| 应用 | `src-tauri\target\release\fluxfile.exe`，**89,981,952 B**（release 产物，非 dev） |
| 采集装置 | `.superpowers\sdd\b72c\capture-readme2.ps1`（模式 `themes3`）+ 像素探针 `.superpowers\sdd\b72c\treepix.ps1` |
| 离线出图 | `.superpowers\sdd\b72c\make-images.ps1` + `image-spec.json`（6 条） |
| 原始帧 | `raw\theme-afm-vivid-light.png` **177,461 B** / `theme-afm-cool-light.png` **137,895 B** / `theme-afm-warm-dark.png` **133,494 B**（均 3864×2100） |
| 像素判定 | `TREE_OFF`：**5,587 / 5,388 / 4,628**（树开基线 ≈ 18,000） |
| 运行日志 | `.superpowers\sdd\b72c\capture5-run.log` … `capture8-run.log`（第四轮 = 最终采用） |
| 门禁 | `npm run verify:readme` → **EXIT=0**（语言切换条之外 0 个 CJK） |
| 数据纪律 | 四轮采集均以「先杀进程 → 再 restore」收尾，`match=False` 计数 = **0** |

### 12.5 未做 / 诚实边界

1. **主题下拉第 6 项「冷杉」被视口折叠**（List 视口 H=350，冷杉在 T=1033 之下），图里只能看到 5 项 ⇒ README 文案已从「一次看全所有内置主题」改成「**搜索并切换内置主题**」以与现状相符；要露出第 6 项需加滚轮 P/Invoke，本轮没做。
2. **英文 README 的 6 张同款旧图（2026-11-01）本轮未刷新**（装置已具备，成本约一次采集轮）。
3. 画面里出现的是夹具目录 `C:/Users/Public/afm-demo-390` 与假收藏数据（收藏 8 / 已标记 9 / 常用 6 / 历史 8），**不是用户真实数据**；目录树已用像素判定确认关闭。
4. 仪表盘 hero 裁切高度由 1180 放宽到 **1350**（输出 1600×1014），第三排卡片（Photos / Music / Downloads）不再被下缘切掉。
5. 本节的**截图工作产品源码零改动**，只动了 `README.zh-CN.md` 1 行文案 + 6 个 PNG 二进制 + 本 handoff 与台账；批次 72 的产品源码改动来自 §十 及更早的阶段。

### 12.6 提交与推送（用户指令「提交并推送 main」）

| 项 | 值 |
| --- | --- |
| 提交 | `bc06fe1c00052c757c6a12acce63402009c05f4c`（短号 `bc06fe1c`） |
| 标题 | `feat: add PSD preview thumbnails and a zoomable image quick view`（**纯英文**，提交前 `npm run verify:commit-subject-language` → EXIT=0） |
| 规模 | **39 files changed / +1682 / −27**；新增 3 个文件（本 handoff 文档、`src/modules/quick-view/utils/image-zoom.ts`、`src/modules/quick-view/utils/__tests__/image-zoom.test.ts`） |
| 暂存方式 | **显式路径 `git add`**（`AGENTS.md` / `README.zh-CN.md` / `docs` / `src-tauri` 的 3 个文件 / `src/localization/messages` / `src/modules/navigator` / `src/modules/quick-view` / `src/stores/runtime/quick-view.ts`）⇒ `.superpowers/` 装置脚本与 `src-tauri/tauri.conf.json`（差异为空，**无 CDP 旗标**）均未入库 |
| 推送 | `06951cc9..bc06fe1c  main -> main`，**PUSH_EXIT=0** |
| 远端回读 | `git ls-remote origin refs/heads/main` = `bc06fe1c00052c757c6a12acce63402009c05f4c`，与本地 `git rev-parse HEAD` **逐字相同**；推送后工作区干净（`git status --porcelain` 为空） |
| 发版 | **未发版** —— 版本号、是否改根 `CHANGELOG.md`、双通道发布均待用户明确指令 |


