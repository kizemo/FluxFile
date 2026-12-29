# 批次 198 计划：归档预览分页

> 日期：2026-12-28
> 承接：批次 197（归档预览边界支持）
> 状态：实现中，收口数字见 `docs/handoff-2026-12-28-fluxfile-b198-native-archive-preview-paging.md`

## 1. 背景

批次 195–197 把归档浏览页做成了「只读浏览 + 只读预览」：归档内的一个文件可以双击打开预览抽屉，
正文直接从归档流里读出来再解码，不落盘、不解压到临时目录。

批次 197 的收尾文档 §7.3 自己登记了一条限制：

> 预览正文不做分页：超长文本只能看前 8 K 字符 / 500 行。

这条限制当时是**故意**加的：批次 197 实测把 64 K 字符的正文丢进带 `word-wrap` 的 `Text` 控件，
Slint 在 `euclid-0.22.14/src/vector.rs:698` 的 `cast().unwrap()` 上 panic，窗口随即变成 0×0。
所以当时的做法是「读一点、显示一点、并且照实告诉用户只显示了这么多」。

限制带来的后果是：归档里一份 3 万行的日志文件，用户只能看到开头 500 行，
**看不到后面的内容，也没有任何办法看到**。本批次就是消掉这条限制。

## 2. 目标

1. 归档预览抽屉加**翻页条**：上一页 / 下一页 / 「第 X/Y 页 · 共 N 行」。
2. 后端**按字符预算切页**（必要时在行中间切），一页的排版规模与批次 197 已验证的安全值一致。
3. 翻页**不重新读归档**：解码结果缓存在导航状态里，只重新切页。
4. 读取上限从 512 KB 提到 **4 MB**：能翻页的文件才算真的能翻；读不满的条目照实提示。
5. 门禁、release 打包、隔离沙箱真机验收、规格与台账落盘、handoff 文档。

## 3. 范围

### 3.1 要改的文件

| 文件 | 改动 |
| --- | --- |
| `src-tauri/src/archive/preview.rs` | 拆成「解码结果」与「分页结果」两层；新增切页与字节数文案 |
| `src-tauri/src/native_ui.rs` | `NavState` 缓存解码结果；新增翻页回调；抽出统一的下发函数 |
| `src-tauri/ui/components/archive-page.slint` | `PageButton` 支持禁用态；预览抽屉顶部加翻页条 |
| `src-tauri/ui/app-shell.slint` | 新增页码属性与翻页回调，并接到 `ArchivePage` |

### 3.2 明确不做

- 不做归档内条目的重命名 / 删除写操作（另一批次）。
- 不新增归档格式支持（`.zip` / `.rar` 样本另排）。
- 不 commit / push / 升版 / 打 tag / 发版。

## 4. 关键裁决

1. **翻页条放抽屉顶部，不放底部。**
   批次 197 实测：窗口越屏时抽屉**底部**的提示行会被黑带裁掉（批次 191 已知采集伪影），
   底部文案要拍全得加长等待重跑一轮。翻页条放顶部（标题下方）取证稳定。

2. **按字符预算切页，允许在行中间切。**
   批次 197 的崩溃正是「一行 756 KB」的正文触发的 —— 如果只按行切页，这种文件整行进界面，
   排版照样算崩。切页必须以字符预算为准，行只是优先的切点。

3. **一页的预算沿用批次 197 已验证的安全值：8 K 字符 / 500 行。**
   字符预算先到就在行中间切，行预算先到就在行尾切。

4. **翻页按钮复用已有的 `PageButton` 组件，只给它加一个禁用态。**
   `PageButton` 内部已经声明了一个 `TouchArea`，**新增按钮用法不会增加 `TouchArea {` 声明数**
   ⇒ `archive-page.slint` 仍是 2、全仓仍是 112 ⇒ 规格 §6.12.7 的 inventory 与
   `scripts/verify-scrim-coverage.mjs` 都不用改（与批次 195 / 196 同一策略）。

5. **读取上限 512 KB → 4 MB，读不满照实提示。**
   新文案：「内容较长，仅预览了前 4.0 MB 的内容。」（单位写法与 `native_ui::format_size` 一致）。

6. **文案变更需要登记。**
   批次 197 的「内容较长，仅显示前 8192 个字符。」在批次 198 的语义下不再适用 ——
   截断变成了翻页，只有**读不满**才需要提示。这属于对外文案的变更，写进规格 §6.12.4 / §6.12.6。

7. **解码与分页拆两层。**
   `PreviewContent`（name / path / text / encoding / size / truncated / binary）是解码结果，
   `ArchivePreview`（多出 page / page_count / total_lines / total_chars / note）是一页的视图。
   翻页时只做 `paginate(&content, page)`，不碰归档。

## 5. 实现要点

### 5.1 后端（`src-tauri/src/archive/preview.rs`）

- `MAX_PREVIEW_BYTES`：512 KB → **4 MB**。
- `MAX_DISPLAY_CHARS` / `MAX_DISPLAY_LINES`：从「整篇的显示上限」改成「**一页的预算**」。
- `read_preview_content(path) -> Result<PreviewContent, String>`：读 + 解码，不分页。
- `preview_archive_entry_page(path, page)`：读 + 解码 + 切第 `page` 页。
- `paginate(content, page) -> ArchivePreview`：越界落最后一页。
- `split_into_pages(text) -> Vec<&str>`：字符预算先到就在行中间切，行预算先到就在行尾切。
- `human_bytes(bytes) -> String`：KB / MB，一位小数。

### 5.2 原生壳（`src-tauri/src/native_ui.rs`）

- `NavState` 新增 `archive_preview: Option<PreviewContent>`。
- `open_archive_preview` 改成「读内容 → 存状态 → 切第 0 页 → 下发」。
- 新增 `apply_archive_preview(app, &preview)`：标题、副标题、正文、提示、页码、页码标签一次性下发。
- 新增 `archive_preview_page_label(preview)`：单行正文按字符计数，多行正文按行计数。
- 新增 `on_archive_preview_page_set(int)` 回调：取缓存 → 切页 → 下发。
- 清空时机：关闭预览、返回上一页、离开归档页、切换归档内目录。

### 5.3 界面（`archive-page.slint` / `app-shell.slint`）

- `PageButton` 新增 `button-enabled`（默认 `true`）；禁用时文字变灰、点击不触发。
- 预览抽屉内、标题下方新增翻页条（高 36px）：左「上一页」、右「下一页」、中间页码标签。
- 正文 `Flickable` 的起点随 `preview-page-count > 1` 下移 36px；只有一页时位置不变。

## 6. 验收

| 项 | 判据 |
| --- | --- |
| 编译与单测 | `cargo test --manifest-path src-tauri/Cargo.toml --lib archive` 全绿 |
| 门禁 | `npm run check` 退出码 0（含 `SLINT_UI_OK` / `SCRIM_OK`） |
| 打包 | `scripts\build-release.cmd cargo-build-release` 成功，安装包落到 `release/` |
| 真机 | 隔离沙箱 `.superpowers\sdd\b186-accept.ps1`：翻页条可见、翻页后正文变化、页码标签正确、用户实例 pid 不受影响、用户数据还原 |
| 文档 | 规格 §6.12.4–§6.12.6、台账末尾三行、handoff 文档 |

### 6.1 验收夹具

`_acceptance/b198-archive/fixture/paged.tar`（tar 内的条目按「目录优先 + 名称小写」排序）：

| 条目 | 内容 | 预期 |
| --- | --- | --- |
| `binary.bin` | 256 B，含 `0x00` | 提示「这是二进制文件，无法预览文本内容。」 |
| `empty.txt` | 0 B | 提示「这个文件是空的。」 |
| `gbk.txt` | GBK 字节 + ASCII 后缀 | 正常显示，编码 GBK |
| `huge.txt` | 4 MB + 64 KB 单行 | 提示「内容较长，仅预览了前 4.0 MB 的内容。」 |
| `paged.txt` | 1200 行 × 每行 18 字符 | **字符预算先到 ⇒ 3 页**（实测 455 / 455 / 290 行） |
| `wide.txt` | 300 行 × 每行 42 字符 | **字符预算先到 ⇒ 2 页**（本批未真机取证） |

行预算路径的样本单独装在 `_acceptance/b198-archive/fixture/lines.tar` 里（只含 `lines.txt`），
这样每一轮沙箱的归档列表只有一份夹具，取证不会串味：

| 条目 | 内容 | 期望 |
| --- | --- | --- |
| `lines.txt` | 1200 行，每行 1 个字符 | **行预算先到 ⇒ 3 页**（500 / 500 / 200 行） |

## 7. 风险

- **翻页条与「关闭」按钮的坐标接近**：「关闭」在抽屉右上角（屏幕 x ≈ 1228，y ≈ 74），
  「下一页」在翻页条右端（屏幕 x ≈ 1228，y ≈ 114）。两者 x 相同但 y 相差 40px，
  真机截图必须确认点中的是哪一个。
- **行中切页的观感**：一行被切断时，下一页的开头没有行首提示，可能不易看出是同一行。
  本批次不做行首标记，先保证功能成立。
- **读取上限提到 4 MB**：单个超大条目的解压与解码耗时变长（秒级），
  验收时的等待时间要留够。
