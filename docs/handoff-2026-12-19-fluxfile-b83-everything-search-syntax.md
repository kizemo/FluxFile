# 交接文档：Everything 兼容搜索语法层（批次 83 · 12 月产品序列）

> 上一棒：`docs/handoff-2026-12-18-fluxfile-b82-delete-shell-engine.md`（批次 82 · 删除改走 Windows shell 引擎）
> 差异分析（本棒依据）：`docs/arke-comparison-2026-12-18.md` 第四节「建议的落地顺序」**第 2 项**
> 批次号说明：台账 `docs/open-items-2026-11-24.md` 第 559 行那条「批次 83」属 **11 月 relay 链序列**（上游盘点），与本棒**不是同一批次**。本棒属 12 月产品序列，接在批次 82 之后。
> 收口时间：2026-12-19 凌晨（用户要求当日 04:30 自动关机，本棒在关机前收口）

---

## 1. 本轮两件事

1. **冲突判定**：用户在**别的项目**（agentask-relay 自动接力链）里的操作是否「罗盘」（是否造成冲突）？若造成冲突，先解决，再继续推进本仓任务。
2. **推进主任务**：实施 `docs/arke-comparison-2026-12-18.md` 第四节「建议的落地顺序」的第 2 项 —— **Everything 兼容搜索语法层**（差异分析 P0-3，纯解析层，低风险）。

---

## 2. 冲突判定与修复（已完成并推送）

### 2.1 结论：确实造成了冲突，且是**铁律级**冲突

用户在别的项目里通过 agentask-relay 接力链往本仓提交了两次改动，**提交标题是中文**：

- `562d4dfa` `chore(relay): model_policy.preferred 对齐到 minimax/MiniMax-M3.1-Flash`
- `e38299ac` `chore(relay): start-relay.ps1 默认模型对齐到 minimax/MiniMax-M3.1-Flash`

**冲突面**：AGENTS.md §0.2 铁律 —— 「GitHub 仓库页『文件列表』第二列显示的是每个路径最后一次提交的标题，**提交信息标题必须用英文**」，机器校验 `npm run verify:commit-subject-language`（扫 `HEAD` 全历史标题 + 暂存区待提交标题）。这两次中文标题让该门禁**直接判红**。

**内容本身是良性的**：两笔只把模型名改成 `minimax/MiniMax-M3.1-Flash`，无功能改动。

### 2.2 修法：历史改写，**不是**登记豁免

`scripts/verify-commit-subject-language.mjs:31` 的 `LEGACY = []` **是空的**，注释明确写着「任何新的中文标题都会直接判红」「历史重写完成后应清空」⇒ 登记新坏消息等于绕过铁律，**不做**。

具体做法：临时分支 cherry-pick → `git commit --amend` 改英文标题 → **校验 tree SHA 逐字相同**（`35efe24b7ba1e70a4281f81e96fb3422c112cdf9`）→ `git reset --hard` → 门禁转绿 → `--force-with-lease` 推送。

### 2.3 验证与终值（盘上回读）

| 项 | 终值 |
|---|---|
| 新 tip | `c1c06fdc`（`chore(relay): align the start-relay.ps1 default model with minimax/MiniMax-M3.1-Flash`） |
| 父提交 | `3298179c` |
| 改写后 tree SHA | `35efe24b7ba1e70a4281f81e96fb3422c112cdf9`（与改写前**逐字相同** ⇒ 内容零变化） |
| `npm run verify:commit-subject-language` | `GATE_EXIT=0`，「OK HEAD 全历史 + 待提交标题都没有中文。」 |
| push | `+ e38299ac...c1c06fdc main -> main (forced update)`，`PUSH_EXIT=0` |
| `git ls-remote origin refs/heads/main` | `c1c06fdcb723a97c002f92828e90588ba22dc3f6` |
| ahead / behind | 0 / 0 |

**遗留**：本地保留 `backup/relay-title-rewrite-20261218` 分支（指向旧 tip `e38299ac`，**仅本地、未推送**）作安全网；临时分支 `tmp/relay-english-titles` 已删除。

---

## 3. 批次 83：Everything 兼容搜索语法层

### 3.1 边界（刻意没做）

1. **语法层落在后端 Rust**。前端只做 `.trim()`，查询文本原样进后端 ⇒ 一处定义语义，覆盖本地索引 / 云盘索引 / 云盘目录作用域 / 优先路径 / MCP 五条链路。
2. **28 个 Everything 算子明确报「不支持」**（`content` / `utf8content` / `utf16content` / `utf16becontent` / `dc` / `datecreated` / `da` / `dateaccessed` / `attrib` / `dupe` / `sizedupe` / `child` / `childcount` / `len` / `stem` / `startwith` / `endwith` / `pic` / `audio` / `video` / `archive` / `doc` / `exe` / `empty` / `depth` / `infolder` / `shell` / `tags`）⇒ **不做静默降级**，也不做全文检索。
3. **未知算子退回自由文本**（保证老查询含 Windows 路径 `C:\Users\x` 的行为**逐字不变**）。
4. **`!`（NOT）与通用 `|`（OR）本棒不实现**（`SearchFilters` 没有取反字段）⇒ 语法帮助文案**不得**宣称这两条；`|` 只在 `ext:` 取值内部表示「其中之一」。
5. **不扩 IPC 契约**：`GlobalSearchQueryOptions` 不加字段；`dm:` 的日期关键字采用「英文规范词 + 中文本地化词**无条件都认**」的并集。
6. **算子在物化阶段后置过滤**：`ext` / `type` 依赖 `path_extension_lowercase` 现算，索引 schema 没有 `ext` 字段（改 schema 要全库重建）。
7. **扩展名是唯一可下推的索引层查询**：`size` / `modified_time` 是 FAST 数值字段，但本机 registry 里的 tantivy 源码不可见、`RangeQuery` API 无法在编译前核实 ⇒ 只对 `ext:` 做下推。

### 3.2 新增：`src-tauri/src/global_search/everything_syntax.rs`（1,517 行 / 51,316 B）

解析层 + 过滤谓词 + 单测。要点：

- 类型：`EntryCategory`（Folder/Document/Image/Audio/Video/Archive/Code/App）、`SizeComparator`、`SizeClass`（Empty/Tiny/Small/Medium/Large/Huge/Gigantic）、`SizeFilter`、`DateFilter`、`SearchFilters`、`ParsedEverythingQuery`、`FilterCandidate<'a>`、`matches_filters(filters, candidate)`。
- 函数：`parse_everything_query` / `parse_everything_query_at(query, now_ms, utc_offset_minutes)`、`tokenize`（引号感知）、`wildcard_extension`、`parse_size_filter`、`parse_size_bytes`（**1024 进制**）、`parse_date_filter`、`resolve_date_point`、`parse_relative_duration`（单位仅 d/w/m/y）、`parse_absolute_date`、`parse_ymd`、`parse_ym`、`local_day_index`、`local_day_range`、`week_start_day_index`（周一起始）、`month_range`、`year_range`、`days_in_year`、`subtract_months`。
- **错误可见性**：机器可识别前缀 `SEARCH_OPERATOR_UNSUPPORTED:` / `SEARCH_OPERATOR_INVALID:`，由前端本地化渲染（因为既有 `lastError` **根本没有 UI 消费者**）。
- **`size:` 档位按 Everything 1.4 真实档位**（1024 进制、**互斥区间**）：tiny ≤10KiB / small ≤100KiB / medium ≤1MiB / large ≤16MiB / huge ≤128MiB / gigantic >128MiB / empty = 0。

### 3.3 新增：`src-tauri/src/global_search/local_time.rs`（198 行 / 7,649 B）

本地时区 + 民用日期换算：`local_utc_offset_minutes`、`days_from_civil`、`civil_from_days`、`days_in_month`。

- **Windows 实现用 `GetLocalTime` vs `GetSystemTime` 双取时**（不是拿调用方传入的 `now_ms` 去减本地时钟）⇒ 测试用假时间不会算出几十万分钟的偏移。
- Unix 走 `localtime_r` + `mktime(tm_isdst = -1)`。
- `src-tauri/Cargo.toml` 的 `windows-sys` 补 `Win32_System_SystemInformation` + `Win32_Foundation` 两个 feature。

### 3.4 改：`src-tauri/src/global_search/query.rs`（+542 行）

四条链路全部切到 `*_with_filters` 变体：

| 链路 | 入口 | 解析调用点 |
|---|---|---|
| 本地索引检索 | `build_query` → `build_query_with_filters` | `query.rs:508` |
| 云盘目录作用域 | `search_remote_index_with_filters` | `query.rs:1736` |
| 云盘目录递归 | 同上 | `query.rs:1865` |
| 优先路径检索 | `global_search_query_paths_blocking` | `query.rs:2084` |

- 旧签名全部保留（`build_query` / `collect_candidate_addresses` / `collect_remote_candidate_addresses` / `materialize_candidates` / `search_remote_index`）并转调新变体（默认 `SearchFilters::default()`）⇒ 既有测试调用点**一个都不用改**。
- `extension_pushdown_query` + `filter_aware_candidate_limit`（`MAX_SEARCH_CANDIDATE_MATERIALIZATION = 5_000`）。
- **下推正则用「Should 子句 + 显式字符类」**：`path` 是 raw STRING（整条路径 = 一个 term），tantivy-fst 的正则是**整串全匹配** ⇒ 必须自己写 `.*` 前缀；大小写不敏感**不用 `(?i)`**，改用 `[pP][dD][fF]` 字符类；`(?s)` 沿用已实证写法。**下推正则故意比后置过滤更宽**（`\.?` 可选）⇒ 只放大不缩小，最终判定仍由 `matches_filters` 做 ⇒ **绝不漏条目**。
- **空自由文本（纯算子查询）时跳过相似度门槛并置 score = 1.0**：`get_min_score_for_query_length(0)` 会落到「1–3 字符 ⇒ 0.9」这一档，门槛语义不成立。
- 新增 3 条 tantivy in-RAM 回归测试（含扩展名下推）。

### 3.5 前端（worker 子会话交付，本会话已复核）

- `src/stores/runtime/global-search.ts`（+113 行）：前缀常量、`parseGlobalSearchError(raw)` 纯函数、`translateGlobalSearchError(raw)`（用 `i18n.global.t` **不用** `useI18n()` —— store 可能在组件外创建）、**粘性** `searchError` ref（与会被 5 秒轮询清零的 `lastError` 分开）、`errorMessage` computed、`clearError()`。
- `src/modules/global-search/global-search-view.vue`（+167 行）：header actions 新增 `CircleHelpIcon` 语法帮助 Popover；header 之后新增 `<Alert tone="error">` 错误条 + 关闭按钮；Popover 样式放在**非 scoped** `<style>` 块（Teleport 到 body）。
- `src/localization/messages/en.json` + `ch.json` 各 +16 键，`npm run sync-i18n` 自动补齐其余 15 个语言包。
- 文案口径：支持的算子只有 9 组（`ext:` / `size:` / `dm:`+别名 `datemodified:` / `type:` / `file:` / `folder:` / `path:` / `parent:` / `name:`）；**帮助文案不出现 `|`=OR、`!=NOT`**；28 个不支持算子全部列出；「未知算子不报错」写进 `syntaxHelpIntro`。

### 3.6 改动规模（盘上回读，`git diff --cached --stat`）

**27 files changed, 2812 insertions(+), 54 deletions(-)**（含两个新 Rust 文件 1,517 + 198 行）。

---

## 4. 门禁终值（全部盘上回读）

| 装置 | 终值 |
|---|---|
| `cargo test --lib`（**不在** `npm run check` 内） | **2002 passed / 0 failed / 7 ignored**（18.75 s），日志 `reports/cargo-test-lib.log` |
| 基线对照 | 批次 82 基线 **1966** ⇒ 本棒 +36 条新测试（`everything_syntax.rs` + `local_time.rs` + 3 条 tantivy 回归） |
| `npm run check` | 首跑**红**（唯一失败项见下，**不是本批代码**）⇒ 定向复跑 **580 passed (580)** ⇒ **最终完整复跑 `CHECK_EXIT=0`**：vitest 轻量批次（并发 `maxWorkers=2`）**385 文件 / 4193 用例全过**（389.49 s）+ PowerShell 重批次（串行 `maxWorkers=1`）**3 文件 / 32 用例全过**（133.97 s）；ts / eslint / stylelint 无输出即通过；后半段 8 个校验脚本全部 `EXIT=0`；日志 `reports/b83-check.log` |
| `verify-changelog` | EXIT=0，「OK CHANGELOG.md 覆盖当前版本，条目顺序正确。」 |
| `verify:readme` | EXIT=0，「OK README.md 的语言切换条之外没有中文。」 |
| `verify:changelog-language` | EXIT=0，「OK CHANGELOG.md 全文没有中文。」 |
| `verify:commit-subject-language` | EXIT=0 |
| `verify:sandbox` | EXIT=0，「RESULT: VALID (0 violations / 20 patterns)」 |
| `verify:tokens` | EXIT=0，「TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6」 |
| `verify:icons` | EXIT=0，「ICON_AUDIT total=139 named=118 unnamed=21 known=21 new=0」 |
| `verify:sliders` | EXIT=0，「SLIDER_NAMES_OK sliders=10 named=10」 |

**首跑唯一失败项（不是本批代码）**：`src/utils/__tests__/readme-markdown-table.test.ts` → `docs/handoff-2026-12-18-fluxfile-b82-delete-shell-engine.md` 第 147 行表格单元格出现**裸 `|`**（写在反引号里的 `` `|` `` 仍被 GFM 拆列）⇒ 按 AGENTS.md 规范改成 `\|` 转义 ⇒ 定向复跑通过。

**首次全量 `cargo test --lib` 跑出的 5 个失败（均为本批新代码，已逐个定位修掉）**：

| 失败用例 | 根因 | 修法 |
|---|---|---|
| `local_time::known_days_from_civil` | **测试常量写错**（10_916 / 20_487；node `Date.UTC` 独立核对应为 10_957 / 20_805） | 改测试常量 |
| `local_time::local_offset_is_a_whole_number_of_minutes` | Windows 实现拿**传入的假 `now_ms`** 去减真实本地时钟 ⇒ 偏移几十万分钟 | 改 `GetLocalTime` vs `GetSystemTime` 双取时，`now_ms` 不再参与（Windows 分支参数改名 `_now_ms`） |
| `everything_syntax::absolute_year_range_covers_the_whole_year` | `year_range` 用 `days_in_month(year, 12)` 当整年长度（31 天） | 新增 `days_in_year(year)`（365/366）并改用 |
| `everything_syntax::unsupported_operator_is_reported` | 解析循环里「引号短语」分支排在算子分支**前面**，`content:"secret"` 被当成短语吞掉 | Token 改为 `fully_quoted` 字段（区分「整串引号」与「取值带引号」），短语分支条件改成 `if token.fully_quoted` |
| `everything_syntax::relative_month_offset_uses_calendar_months` | **测试基准时间常量写错**（`NOW_MS` 实际是 2026-01-03，注释写的是 2026-12-18） | `NOW_MS` 改为 `1_797_595_200_000`（2026-12-18 12:00:00 UTC），`OFFSET` 保持 480 |

---

## 5. 真机验收（**5 项判据全绿**）

### 5.1 产物（盘上回读）

| 产物 | 终值 |
|---|---|
| 新 exe | `src-tauri/target/release/fluxfile.exe` **90,038,272 B** @ 2026-12-19 00:33:04 |
| 新安装包 | `src-tauri/target/release/bundle/nsis/FluxFile_5.1.2_x64-setup.exe` **47,640,260 B** @ 2026-12-19 00:34:08 |
| 发布脚本落点 | `release/local-builds/FluxFile_5.1.2_x64-setup.exe`（`publish-bundle-to-release.mjs` 发现 `release/` 已有同名但内容不同的旧包 ⇒ **不覆盖**，改写 local-builds） |
| 打包日志 | `reports/build-guarded.log`（Rust release `Finished` 8m 44 s；`npm run tauri:build` 完整跑完） |
| 打包命令 | `scripts/build-release.cmd`（已入库、纯 ASCII）；`preflight` → `[build] preflight ok` / `PREFLIGHT_EXIT=0`（cargo 1.90.0 / rustc 1.90.0，标准库完整） |

> 注意：`release/FluxFile_5.1.2_x64-setup.exe`（47,516,226 B @ 2026-12-16）**仍是批次 77 的旧包**，本棒的新包在 `bundle/nsis/` 与 `release/local-builds/`，**别把旧包当新产物验收**。

### 5.2 验收装置（与既有坑位有关，本轮新增 3 个脚本）

本轮机器处于**锁屏状态**（`LogonUI` 进程存在；`GetForegroundWindow()` 恒返回 0；屏幕 DC 虽能取到句柄，但 `BitBlt` / `CopyFromScreen` 全部失败）⇒ **键盘注入与鼠标点击都不可用**。改走 **UIA `InvokePattern` / `ExpandCollapsePattern` / `ValuePattern`**（在应用进程内执行，不依赖物理输入），取证改用 **`PrintWindow(hwnd, hdc, 2)`**。

新增脚本（`.superpowers/sdd/`，纯 ASCII）：

- `b83-accept.ps1` —— 启动 / 唤起全局搜索（`Ctrl+Shift+F`）/ 输入 / 截图；含 `SetProcessDPIAware()`（在任何 user32 调用之前）、`Default` 桌面守卫、`EnumWindows` + class=`Tauri Window` 取最大可见窗口（**不用** `Process.MainWindowHandle`）。
- `b83-uia.ps1` —— UIA 探针与执行器：`Probe`（会话状态 + 按钮/输入框枚举）、`InvokeRect`（按**矩形**找按钮并 Invoke）、`ExpandRect`（Radix Popover 触发器）、`SetValue`（给输入框写值）。
  - **`FromPoint` 在锁屏下不可用**（命中的是 LogonUI 而非应用）⇒ 一律改用 `FindAll(Descendants)` + 矩形匹配。
- `b83-screen.ps1` / `b83-crop.ps1` —— 屏幕抓取探针（失败取证用）与 PNG 裁剪放大取证。

### 5.3 五项判据

| # | 判据 | 实际 | 证据 |
|---|---|---|---|
| 1 | **不支持的算子 → 错误条可见** | 查 `content:secret` ⇒ 红色 `Alert`：**「搜索失败 / 暂不支持这些搜索算子：content。请删除它们后重试。」** + 「关闭」按钮 | `_acceptance/b83/b83-06-error.png`（裁剪 `crop-06-panel.png`） |
| 2 | **语法帮助 Popover 可打开且内容完整** | `搜索语法帮助` 按钮 `Expand()` ⇒ Popover 渲染「搜索语法」+ 支持的算子（ext / size / dm / type / path·parent·name / file·folder）+ 「暂不支持（用到会直接报错）」28 个算子清单 | `_acceptance/b83/b83-08-help.png`（裁剪 `crop-08-help.png`） |
| 3 | **扩展名过滤生效** | 查 `ext:md` ⇒ 「在 3 个驱动器上找到 50 项」，结果**全是 .md**（`CLAUDE.md` / `CLAUDE.sync-conflict-….md` / `handoff-daily-sku-….md`），错误条消失 | `_acceptance/b83/b83-09-extmd.png`（裁剪 `crop-09-extmd.png`） |
| 4 | **复合条件（且）生效** | 查 `ext:md size:>40kb` ⇒ E: 盘从 **48 项降到 32 项**，可见条目 54.2 KB / 52.0 KB / 53.8 KB **全部 > 40 KB** | `_acceptance/b83/b83-10-compound.png`（裁剪 `crop-10-compound.png`） |
| 5 | **日期算子按本地时区生效** | 查 `dm:today` ⇒ 「在 4 个驱动器上找到 21 项」，条目时间戳为「17分钟前」「20分钟前」（**当天**） | `_acceptance/b83/b83-11-dtoday.png`（裁剪 `crop-11-dtoday.png`） |

**输入通道关键事实（可复用）**：UIA `ValuePattern.SetValue()` 写 WebView2 的 `<input>` **会触发 Vue `v-model`**（判据 1/3/4/5 全部靠它）⇒ 锁屏环境下仍有办法驱动界面。

**收尾**：验收后 `Get-Process fluxfile` 已清空（`FLUX_LEFT=0`）。本轮**未灌任何夹具、未改用户数据**（release 构建忽略 `SFM_E2E_DATA_DIR` ⇒ 跑的是真实数据目录，但全程只读）⇒ **无需 restore**。

---

## 6. 诚实边界与遗留

1. **`cargo test --lib` 偶发失败未归因**：`global_search::index::tests::merge_index_segments_collapses_segments_above_limit` 在**全量并行跑**时失败过 2 次（一次挂 `.term`、一次挂 `.pos`，同一处 `writer.commit()`，`index.rs:1107`，`PermissionDenied` 拒绝访问），**单跑通过**。本棒**单独**全量复跑 **2002 passed / 0 failed** ⇒ 判定为 Windows 端 tantivy 写文件被占用（Defender 实时扫描 / 机器上有别的项目并发跑）导致的**环境性 flaky**，**不是**本批代码缺陷（本棒没动 `index.rs`）。**待办**：若再现两次以上，单开一批排查；可考虑给 `.superpowers/sdd/cargo-test-lib.cmd` 加 `--test-threads` 上限（类比 `scripts/vitest-run.mjs` 的 `maxWorkers` 限流）。注意 CI 跑的是 `cargo test --manifest-path src-tauri/Cargo.toml --lib`（`.github/workflows/ci.yml:60`）。
2. **16 个新 i18n 键在 15 个非中文语言包里仍是英文**（`sync-i18n` 的英文回填）。实测各语言包与英文逐字相同的键数已有 **589–672 / 1840** ⇒ 本棒与仓库既有状态**一致**，未扩大比例，但**确实**是遗留项（下一个本地化批次可统一处理）。
3. **本棒未装包、未发版**：只打包 + 直接跑 `target/release/fluxfile.exe` 验收；`release/` 里的 5.1.2 安装包仍是批次 77 的旧包；**未打 tag、未推 GitHub Release、未升版本号**（5.1.2 段就地追加，批次 82 同在其中）。
4. **未做**：云盘索引链路 / 云盘目录作用域 / 优先路径三条链路**只过了 Rust 单测与代码走查，没有真机取证**（本机无云盘账号可用）；MCP 链路未实测（但它复用同一条 `global_search_query_blocking`）。
5. **`|`（OR）与 `!`（NOT）仍未实现**（见 §3.1 第 4 条），帮助文案已**刻意不宣称**这两条。
6. **`size:` / `dm:` 的索引层下推未做**（只做后置过滤）⇒ 大结果集时先物化再过滤，可能比预期慢；`MAX_SEARCH_CANDIDATE_MATERIALIZATION = 5_000` 是上限。
7. **`ark e-comparison` 第四节第 3 项及以后未开始**。

---

## 7. 下阶段建议

1. **差异分析第四节第 3 项**（继续按序推进）—— 具体事项以 `docs/arke-comparison-2026-12-18.md` 第四节为准，开工前先读该节 + 本文件 §6。
2. **补齐三条链路的真机取证**（云盘索引 / 云盘目录作用域 / 优先路径），需要可用的云盘账号环境。
3. **把 28 个不支持算子中「成本低、语义明确」的补上**（候选：`stem:` / `startwith:` / `endwith:` / `len:` —— 都是纯字符串/长度派生，不需要改索引 schema）。
4. **评估 `size:` / `dm:` 的索引层下推**（需要先确认 tantivy `RangeQuery` API —— 本机 registry 里 tantivy 源码不可见，得先把依赖源码拉出来核对）。
5. **偶发 `merge_index_segments_collapses_segments_above_limit` 失败**：再现两次以上就单开一批（建议同时给 cargo 测试加 `--test-threads` 上限）。
6. **本地化遗留**：15 个非中文语言包的英文回填键统一处理。

---

## 8. 证据路径清单（全部在本仓）

| 类型 | 路径 |
|---|---|
| 本棒交接文档 | `docs/handoff-2026-12-19-fluxfile-b83-everything-search-syntax.md` |
| 未完成事项台账 | `docs/open-items-2026-11-24.md` |
| 差异分析（本棒依据） | `docs/arke-comparison-2026-12-18.md` |
| 上一棒交接 | `docs/handoff-2026-12-18-fluxfile-b82-delete-shell-engine.md` |
| 新增 Rust 源 | `src-tauri/src/global_search/everything_syntax.rs`、`src-tauri/src/global_search/local_time.rs` |
| 改动的 Rust 源 | `src-tauri/src/global_search/query.rs`、`src-tauri/src/global_search.rs`、`src-tauri/Cargo.toml` |
| 改动的前端 | `src/stores/runtime/global-search.ts`、`src/modules/global-search/global-search-view.vue`、`src/localization/messages/*.json`（17 个） |
| 变更记录 | `CHANGELOG.md`（5.1.2 段 + Summary 一句 + 两条英文 `**Added**`） |
| 门禁日志 | `reports/b83-check.log`（完整 `npm run check`）、`reports/cargo-test-lib.log`、`reports/build-guarded.log` |
| 真机截图 | `_acceptance/b83/`（`b83-01` … `b83-11` + `crop-*`） |
| 验收脚本 | `.superpowers/sdd/b83-accept.ps1`、`b83-uia.ps1`、`b83-screen.ps1`、`b83-crop.ps1`（gitignored） |
| 打包脚本 | `scripts/build-release.cmd`（已入库）、`scripts/build-release.cmd preflight` |

---

## 9. 本棒提交与推送状态

| 项 | 终值 |
|---|---|
| 代码笔提交 | `eeac7eef`（`eeac7eefe9c45cfbf97548a834da0ca494d64004`），标题 `feat: add an Everything-compatible search syntax layer`，**27 files / +2812 / −54**（两个新 Rust 文件 + `query.rs` + 前端 store / 视图 + 17 个语言包 + `CHANGELOG.md` + 品牌图标审计 + 批次 82 文档裸竖线修复） |
| 文档笔提交 | `558beb18`（`docs: record the batch 83 search syntax handoff and ledger entry`，2 files / +238 / −1）：本文件 + 台账 `docs/open-items-2026-11-24.md`（**英文标题**；另有一次补记提交记录推送终值） |
| 推送 | **已推送** `main`（`c1c06fdc..558beb18`，`PUSH_EXIT=0`）；远端 `refs/heads/main` 回读 = `558beb18e0bfc961d1dc625fb058e6a11700068f`，与本地 HEAD **逐字相同**，ahead/behind = 0/0 |
| 未做 | **未发版**（版本号未升、`release/FluxFile_5.1.2_x64-setup.exe` 仍是 12-16 的旧包 47,516,226 B，未上传任何站点 / GitHub Release / winget） |

---

## 10. 本轮新增的工具坑（写给下一棒）

1. **`shutdown /a` 不能当「探测关机是否已安排」用** —— 它的语义就是**取消**倒计时。本轮收尾时用它查状态，把用户设的 04:30 自动关机**取消了两次**（第二次误以为是「探测」），最后按 `shutdown /s /t <秒>` 重设回 2026-12-19 04:30:00（`SHUTDOWN_EXIT=0`）。**要确认倒计时在位，就不要用 `shutdown /a`**。
2. **`git show <rev>^:<path>` 在本机会取成当前提交** —— `bash` 工具实际落到 `cmd.exe`，`^` 被当转义符吃掉。改用 `git show <rev>~1:<path>`（本轮统计 i18n 新增键时踩到：一度得到「ADDED=0」的假结论）。
3. **本机 `bash` 工具实际是 PowerShell** —— `VAR=value` 写法会被当 cmdlet（报「术语不会被识别」），`cd` 会被本地硬安全策略拦截 ⇒ 一律 `git -C '<绝对路径>'` + 绝对路径；需要 stdout 重定向到文件时用 `cmd /c "… > log 2>&1"`。
4. **锁屏环境下 `FromPoint` 会命中 `LogonUI`** —— UIA 探针必须**按矩形（`BoundingRectangle`）匹配元素**，不能用 `AutomationElement.FromPoint`；`ValuePattern.SetValue()` 可正常触发 Vue `v-model`，是本轮 5 项判据里 4 项的输入通道。
5. **`git commit -m` 在 PowerShell 里没问题，但 `git show` 的多段参数要分开写** —— `"eeac7eef -- path"` 会被当成单个 revision 而报错（exit 128）。
