# Handoff — UI 设计 token 统一与主题收口（2026-12-03 链，Task 19 收口）

> 本文自带完整全文，新会话无需回翻派工书、计划补丁或上一轮对话摘要。
> 所有数字均为 **2026-12-08 收口当场盘上回读值**；凡未回读的一律标注「推断」。

- 仓库根：`F:\soft\00selfmade\filemanager\sigma-file-manager`
- 收口 HEAD：`ece73d08` = `ece73d08608906a6930b40d36c739d0019d8cc97`
- 相对远端：`git rev-list --left-right --count origin/main...HEAD` = **0 47**（behind 0 / ahead 47；计数时点 = 上述收口 HEAD `ece73d08`）
- 版本：**4.0.6**（未升版）；**未 push、未打 tag、未发版、未更新 winget / aiec**
- SDD workspace：`F:\soft\00selfmade\filemanager\sigma-file-manager\.superpowers\sdd\2026-12-03-ui-design-tokens-theme-unification\`（`progress.md` 台账）
- scratch 根：`F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\`（仓库外，纯 ASCII 文件名）

---

## 1. 背景

用户对 UI/主题体系提出五条设计评审意见，并在方案会上作出裁决，构成本链的全部需求来源：

1. **token 单一源**：颜色/尺寸 token 不得在多处手写重复，必须有唯一源与可校验契约。
2. **视觉回归基线**：主题改造必须能证明「零视觉差异」，不能靠肉眼口头结论。
3. **图标按钮可访问性**：纯图标按钮必须有可访问名称，屏幕阅读器与自动化都能取到。
4. **reka 范式对标，但不引 Tailwind**：借鉴其组件/token 组织方式，不搬其生态依赖。
5. **避坑**：不引 demo 仓与个位数星标工具上生产，不破坏既有扩展主题的同构结构。

用户裁决汇总：

- 五条**全做**；
- 采用**方案 A**：构建时生成单一源，**运行时 token 通道与 `registry.ts` / `use-theme.ts` 不动**；
- 主线判据 = **零视觉差异**；
- 发现的真实缺陷**列清单**，不当场扩大范围随意改。

## 2. 目标

1. **DTCG token 契约收口**：建立 token 源 + 生成管线 + 契约文件 + 六道门禁。
2. **六主题统一**：base-light / base-dark 与四套 AFM 主题（warm-light / warm-dark / vivid-light / cool-light）同构，形状层只写颜色/形状/字体/阴影。
3. **图标按钮命名**：全部纯图标按钮具备可访问名称，并接入 `npm run check` 防回归。
4. **双层视觉基线**：Playwright（surface 层）与 WebDriver（真机层）各一套基线。
5. **check 十道**：在原有八道基础上加入 `verify:tokens` 与 `verify:icons`。

### 计划 Global Constraints（12 条，计划第 17-28 行，原样约束本链）

1. 颜色 token 裸 HSL 三元组，不自带 alpha（白名单：AFM `--popover`/`--input`；base-dark 另含 `--card`）。
2. FORK-MODIFICATION 锁定尺寸一律不动；不改 `html { font-size }`。
3. 深色覆盖按 §4.1 门禁 3：48 全集约束 AFM 主题；base-dark 减 20 显式继承豁免。
4. 对比度：正文/小字 ≥ 4.5:1；族色图标对标题栏 ≥ 3:1。
5. 形状层铁律 A/B：A 只写颜色/形状/字体/阴影，绝不写宽高间距位置，加线用 `box-shadow: inset`；B 每条选择器必带 `html[data-afm-theme='...']` 前缀。
6. 品牌钢蓝 `#607A87` 每套主题至少一处承载（R2）；承载 token `--brand-steel`，各主题现有 `--brand` 值不动。
7. 衬线栈含本机真实安装的 `"Noto Serif SC"`。
8. 不引 Tailwind；不搬 React 生态依赖；demo 仓与个位数星标工具不上生产。
9. `registry.ts` / `use-theme.ts` 零改动；扩展主题同构不破坏。
10. 探针/日志/临时脚本写 `.superpowers/sdd/`（纯 ASCII 文件名）；中文内容放 UTF-8 载荷文件。
11. 提交排除接力链未提交改动（`docs/relay/**`、`docs/AGENT-RELAY.md`、`docs/RELAY-*`、`docs/plan-relay.md`、`docs/relay.json`、`reports/**`）；严禁 `git add -A` / `git add .`。
12. 浏览器用 Edge；抓屏先确认 Default 桌面，`PrintWindow` 优先，不进影刀虚拟桌面。

## 3. 进度

### 3.1 分批结果

| 批次 | 任务 | 结果 | 代表提交 |
| --- | --- | --- | --- |
| 设计 | spec + plan（含 12 次计划补丁） | 批准并提交 | `3be9fbab`、`d21c4b15` |
| B1 | Task 0–8：迁移前取帧 / 夹具 / RED / 契约 / 构建管线 / vars 迁移 / 六门禁 / DESIGN.md / 真机帧比对 | 全部收口，任务级评审通过 | `6d5797cd` … `1574fde5` |
| B2 | Task 9–11：形状层 HSL 红线 / vivid 循环色 / 重复 token 别名去重 | 全部收口 | `5f14d1c6`、`46e98e04`、`21b6355c` |
| B3 | Task 12–15 + 15b：图标审计脚本 / 17 语言标签 / 批量命名 / check 接入 / brand-steel 承载 | 全部收口（Task 15b scoped re-review PASS） | `5149db59`、`90b2c138`、`8fee58d1`、`c4e68876`、`40a52ab4`、`13d1036a`、`8a700ec3` |
| B4 | Task 16–18：Playwright 主题矩阵 / WebView2 PrintWindow 基线+axe / 11 张基线入库 | 收口，A4（WebDriver 真机层）缺口登记 W-23 | `f13683af`、`dd3ce4b7`、`6bbe870c`、`170b40dd`、`5a40638f` |
| 收口 | Task 19：check 十道 / 打包 / 安装 / 真机探针 / handoff | 收口（Step 4 记 BLOCKED，其余完成） | `358c05e8`、`ece73d08` |

### 3.2 全部提交（`git log --oneline origin/main..HEAD` 盘上回读，47 笔）

> 计数时点 = `ece73d08`（ahead 47）：下列清单 47 条与之逐条对齐。其后 review-fix 提交（`9ed23d0f`、`2a83684d` 及本订正提交）不在本节计数内。

```
ece73d08 fix(a11y): name icon-only tab and info panel buttons
358c05e8 fix(test): keep playwright suites out of vitest collection
5a40638f test(visual): commit theme baselines and Task 18 records
170b40dd fix(visual): satisfy eslint padding rule in theme matrix spec
6bbe870c fix(visual): add strict color-shift gate, theme assertion and aria-label key fix
2e431af4 docs(plan): add Task 17 fix-round criteria after review
dd3ce4b7 test(visual): add WebView2 PrintWindow theme baselines and axe gate
f13683af test(visual): add Playwright theme matrix baseline harness
8a700ec3 chore(tokens): guard brand-steel alias to core.brand
13d1036a test(themes): scope brand-steel carry assertion per theme
40a52ab4 feat(tokens): add dedicated brand-steel token for R2 carry
4e8725f1 docs(plan): correct status bar base color source in Task 15b
c4e68876 feat(a11y): enforce icon button names in check pipeline
d2a0c6da docs(plan): freeze brand-steel token for R2 carry and add Task 15b
8fee58d1 feat(a11y): name all icon buttons for screen readers and automation
90b2c138 feat(i18n): add iconButton labels across 17 locales
f42a9edd docs(plan): fix locale paths, insertOffset semantics, and Task 11 expectation
5149db59 feat(a11y): add icon button name audit script and baseline inventory
21b6355c refactor(brand): alias duplicate theme tokens to base and core
46e98e04 refactor(themes): route vivid cycle colors through tokens
5f14d1c6 test(themes): forbid hsl literals in shape layer (red)
1574fde5 chore(deps): add pixelmatch and pngjs for visual regression
97f8cc5a docs(brand): add DESIGN.md UI design contract
0acd362a docs(plan): correct Task 7 DESIGN.md brand-color section to match DTCG reality
1359fdcb fix(brand): check every DTCG color token for bare HSL and alpha whitelist
3d6d25f0 docs(plan): strengthen Task 6 gate2 to cover every DTCG color token per segment
111b2df9 feat(brand): add token verification gates to check pipeline
ea545347 docs(plan): align Task 5 fence output with committed artifact and repair prose regex
1cd16d4b fix(themes): keep a single license header and drop orphan font-stack JSDoc
b9d76e11 docs(plan): fix Task 5 fences for license header placement and unique token names
4e45a7ee refactor(themes): migrate base vars and theme constants to generated token source
4eb656c8 docs(plan): rewrite Task 10 fixture patch fence to satisfy repo eslint
25aff448 docs(plan): make Task 12 and Task 16 code blocks lint-clean
92833645 fix(brand): emit SPDX header from token build script
35ffe488 docs(plan): emit SPDX header from token build script and exempt brand-ink for base-light
96db9967 feat(brand): add style-dictionary token build pipeline and generated outputs
543fe1ec docs(plan): correct Task 4 build-tokens code block for repo lint rules
daac20a5 fix(brand): normalize three afm-warm-light color literals to canonical numeric form
d3e53884 feat(brand): add DTCG token source and shared token contract
ffac4432 test(themes): make token fixture equality test pass repo eslint rules
90632230 docs(plans): make Task 2 equality test block pass repo eslint rules
faa3a53a test(themes): add generated-token vs fixture equality test (red)
2f3e6b02 docs(plans): drop over-escaped .dark selector in Task 2 equality test block
f4648c58 docs(plans): fix escaped selector and comment-truncation bugs in Task 1 extraction script; pin theme key count 84
6d5797cd test(themes): snapshot 4.0.6 token values as zero-diff fixture
d21c4b15 docs(brand): add UI token unification implementation plan
3be9fbab docs(brand): add UI design token contract and theme unification spec
```

> 逐任务权威映射（含每任务评审结论）在台账 `progress.md`，按 `### Task <N>: complete (commits <base>..<head>)` 检索；上表批次划分由提交标题与台账交叉得出，不必再推导。

### 3.3 Task 19 收口步骤逐项结果

| Step | 内容 | 结果 |
| --- | --- | --- |
| 1 | `npm run check` 十道 | **绿**（首轮红，见下） |
| 2 | 打包 release exe | **完成**（两轮构建，见 3.4） |
| 3 | 静默安装 + 已装 exe 核验 | **PASS** |
| 4 | post 取帧 + 零视觉差异终判 | **BLOCKED**（几何不可比，见 §4.3） |
| 5 | UIA 按钮名验收 `unnamed=0` | **PASS**（独立进程退出码 0） |
| 6 | spec 豁免名单订正 | **跳过**（`EXACT_SET_MATCH=true`，无 diff 可写） |
| 7 | handoff 落盘 | 本文件 |
| 8 | `docs/open-items-2026-11-24.md` 收口条目 | 已追加 |
| 9 | 提交 + 回读 + 接力 prompt | 见 §3.5 |

### 3.4 check 十道与两轮构建

**Step 1 首轮红 → 修 → 绿**

- 首跑 `EXIT=1`：`e2e-visual/theme-matrix.spec.ts:34` 的 `test.beforeAll()` 被 **vitest 收集**（Playwright 的 `test` API 被当成 vitest 用例）。
- 修复提交 `358c05e8`（父 `5a40638f`）：`vitest.config.ts` 1 文件 / +15 / −1，`exclude` 改多行数组并加入 `'e2e-visual/**'`、`'e2e-webdriver/**'`，附 FORK-MODIFICATION 2026-12-08 注释。属**收集边界缺陷**，不改任何测试逻辑。
- 复跑全绿，日志 `reports/check-close3.log`（现盘上 **19,358 B**）。关键行（逐字）：

```
 Test Files  381 passed (381)
      Tests  4105 passed (4105)
CHANGELOG 条目 : 78
[sandbox-gate] PASS  extensions/kizemo.focus-sync/dist
[sandbox-gate] PASS  extensions/kizemo.git/dist
[sandbox-gate] OK  全部扩展入口通过
TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6
ICON_AUDIT total=134 named=113 unnamed=21 known=21 new=0
```

> `ICON_AUDIT unnamed=21` 是**派工范围外的既有债**，已进签名基线（`known=21`），门禁用 `new=0` 判绿且基线只许缩短。

**构建两轮**

- 第一轮（a11y 修复前，`bg_bb4c6ece`）：`BUILD_CMD_EXIT=0`，bundle **46,988,760 B** / SHA `671F2A7F…6677` / mtime 20:18:36；target exe 88,775,168 B / SHA `798EACF0…D46B`。
- 第二轮（`ece73d08` 之后，`bg_ba0a4346`）：`BUILD_CMD_EXIT=0`，cargo/rustc 1.90.0，`preflight ok`。
  - bundle setup：**46,988,841 B** / SHA **`3F51B345AAAB8B2303FFE20A051232D25938C44CDE75832F9D0DF39B99BB1145`** / mtime **2026-12-08 20:45:59**
  - 同步副本：`release\local-builds\Alpha File Manager_4.0.6_x64-setup.exe`（同 SHA）
  - target exe：**88,775,168 B** / SHA **`20C5CF3685A96519838BEDE281CA7D0256E4BDD9400537509739D6CDDA7810BB`** / mtime 20:46:01
- **`publish-bundle` 拒绝覆盖已发布同名包**：`release\` 顶层那份 4.0.6 是已发布资产（46,984,365 B / SHA `BD1ABB41…39E5`），内容不同 ⇒ 新包只落 `release\local-builds\`。判据必须用「构建前快照 + mtime 晚于构建开始 + SHA 变化」，**不能用字节数**（两轮 target exe 字节完全相同）。
- 与 4.0.6 已发布包的差异仅为本链新增的源码（a11y 属性、token 管线、测试/基线），**版本号刻意不升**。

**安装（第二轮）**

- 先杀实例：`OLD_PROCS=1` → `AFTER_KILL=0`；`Start-Process -ArgumentList '/S' -Wait` → **`INSTALL_EXIT=0`**
- 注册表：`DisplayName=Alpha File Manager`、`DisplayVersion=4.0.6`、`InstallLocation=D:\Program Files\Alpha File Manager`
- 已装 exe：`D:\Program Files\Alpha File Manager\alpha-file-manager.exe`，**88,775,168 B** / mtime **2026-12-08 20:45:24** / `FileVersion=4.0.6` / `ProductVersion=4.0.6` / SHA `804A3BC6…3440`
- **不比已装 exe 与 bundle exe 的 SHA**：NSIS 会改写 exe，两者 SHA 必然不同（本轮实测 `804A3BC6…3440` vs `20C5CF36…10BB`）；判据 = 字节相同 + mtime ≥ 构建开始 −5 min + 版本号。
- 记录文件：`F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\close-install.txt`（含首轮 `=== CORRECTION ===` 段与二轮 `BUILD2` 段）。

### 3.5 收口提交

- `358c05e8` fix(test): keep playwright suites out of vitest collection（1 文件 / +15 / −1）
- `ece73d08` fix(a11y): name icon-only tab and info panel buttons（22 文件 / +533 / −29）
- 收口文档提交：`docs(brand): close out UI token unification with handoff`（本文件 + `docs/open-items-2026-11-24.md`）

### 3.6 a11y 修复（Step 5 由 FAIL 转 PASS 的那次）

- 缺陷（修复前判据三次一致 `UIA_BUTTONS total=64 unnamed=11`）：
  - 9 × `tab__close-button` — `src/modules/tab-bar/tab/tab.vue:325-332`
  - 1 × `tab-bar__add-tab-button` — `src/modules/tab-bar/tab-bar.vue:307-314`
  - 1 × `info-panel-header__reset-btn` — `src/modules/navigator/components/info-panel/info-panel-header.vue:87-94`
  - 三处模板均无 `aria-label`；Tooltip 文案**不构成**可访问名称。
- 修复：三处加 `aria-label`（分别用 `t('iconButton.tabBar.tab.closeTab')`、`t('tabs.newTab')`、`t('settings.infoPanel.resetSize')`）+ 给图标加 `aria-hidden`；`en` 新增 `iconButton.tabBar.tab.closeTab`，其余 16 语言由 `sync-i18n` 补英文占位。
- 门禁零感知的根因：旧审计只认 `size="icon"`，而三处是 `x-small icon` 与 `size="xs"`。
- 新审计规则（`scripts/audit-icon-button-names.mjs`，+154/−23）：`button`/`Button` 可见子节点全为图标且自身无 `aria-label`/`aria-labelledby`/`title` 即计入；排除自身或祖先 `aria-hidden="true"`；支持 `--target`/`--out`；签名基线 ratchet。
- 判别力样本（仓库外，未提交）：`…\afm-tokens\samples\bad\` → `unnamed=3 new=3`、**EXIT=1**；`samples\good\` → `unnamed=0 new=0`、**EXIT=0**。
- 修复后复验：`UIA_BUTTONS total=64 unnamed=0`，且**独立进程** `pwsh -NoProfile -File uia-check.ps1` → `UIA_PROC_EXIT=0`（2026-12-08 收口当场回读）。

## 4. 已验证 / 推断 / 未验证

### 4.1 已验证（有盘上证据）

| 结论 | 证据（全路径） |
| --- | --- |
| check 十道全绿（381 文件 / 4105 用例） | `F:\soft\00selfmade\filemanager\sigma-file-manager\reports\check-close3.log`（19,358 B） |
| token 六门禁通过 | 同上，`TOKENS_VERIFY_OK root=81 dark=54 exempt=20 alias=6` |
| 图标命名门禁生效且无新增债 | 同上，`ICON_AUDIT total=134 named=113 unnamed=21 known=21 new=0` |
| 扩展沙箱门禁通过 | 同上，两条 `[sandbox-gate] PASS` |
| 审计脚本有判别力 | `F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\samples\{bad,good}\`（bad EXIT=1 / good EXIT=0） |
| 二轮安装包与已装 exe | `...\afm-tokens\close-install.txt` + `D:\Program Files\Alpha File Manager\alpha-file-manager.exe`（88,775,168 B / 4.0.6） |
| 真机按钮名 `unnamed=0` 且退出码 0 | `...\afm-tokens\uia-check.ps1` 输出 `UIA_BUTTONS total=64 unnamed=0`、`UIA_PROC_EXIT=0` |
| 11 张主题基线入库 | `e2e-visual\baselines\` 6 张（1440×900）：afm-warm-light 22,609 / afm-warm-dark 22,988 / afm-vivid-light 30,525 / afm-cool-light 22,393 / light 21,726 / dark 22,765 B；`e2e-webdriver\test\baselines\` 5 张（2208×1200）：afm-warm-light 115,658 / afm-warm-dark 113,036 / afm-vivid-light 112,529 / afm-cool-light 111,028 / dark 108,460 B |
| 修复可完整回归 | 修复后全量 check 复跑仍 `EXIT=0`，且真机 `unnamed` 11→0 |

### 4.2 推断（有依据但未实证）

- **`A3`（Playwright 层 8 passed）退出码 0 属推断**：`task18-playwright.log` 只存 stdout，按契约不得重跑该层。
- **`DevToolsActivePort` 缺失的成因**：推断 `wry 0.57.0/src/webview2/mod.rs:300-333` 无条件覆盖 `additional_browser_arguments`；与 2026-12-08 17:19 的一次绿跑（`reports/task17-wdio-run8b.log`：6 passing / 5 帧 `DIFF pixels=0`）矛盾未解。
- **真机层 5 张基线来历**：由 17:19 绿跑产生 + Task 18 Step 2 逐张目检，不是本轮重新生成。

### 4.3 未验证（不得声称）

- **「零视觉回归」未签认**：Step 4 判 **BLOCKED** —— `pre\current-main.png` 1477×789（Task 0 窗口态）vs `post\current-main.png` 2208×1200（最大化态），`compare-frames.mjs` 输出 `FRAMES_FAIL size mismatch`，几何不可比 ⇒ 像素对无效。满矩阵（8 主题 × 3 surface）亦缺失：CDP 9222 在已装 release 包不可达，`count=1` 属预期降级。**B1 的零视觉差异结论只能由 Task 16/17/18 的受控同态基线兜底**（6 张 1440×900 + 5 张 2208×1200 各自同尺寸）。
- **WebDriver 真机层未绿（W-23）**：`DevToolsActivePort file doesn't exist`，累计 7 次重试全红，非瞬态。
- **覆盖缺口（已裁决接受）**：真机层 5 张基线取景「设置 → UI 外观」页 ⇒ 文件浏览器状态条 R2 承载区在帧外；surface 层已证承载。
- **未做的对外动作**：未 push、未打 tag、未发 GitHub Release、未更新 aiec / winget（PR #467381 仍停 4.0.5）、**未代码签名**。
- **15 语言 `iconButton.*` 仍是英文占位**（仅 `en` 为真值，`ch` 之外其余为 `sync-i18n` 英文占位）。
- **axe 非 naming 违规待裁决（W-24）**：`color-contrast` serious 3 节点 + `image-alt` critical 2 节点。

## 5. 下阶段计划

1. **W-23（WebDriver 真机层）**：核 `wry`/`tauri-driver` 的 `additional_browser_arguments` 覆盖行为，或改用 `tauri-driver --native-driver` 之外的通路；绿之后重跑真机层并把 5 张基线改为本轮生成。
2. **Step 4 补证**：让 `pre` 与 `post` 使用**同一窗口几何**（固定非最大化尺寸）重取，或改用受控同态基线的差分口径，才能签认「零视觉回归」。
3. **15 语言 `iconButton.*` 真翻译批次**（当前英文占位）；注意 `sync-i18n` 会再次补占位，需在翻译后复跑。
4. **W-24 用户裁决**：`color-contrast` 3 节点 + `image-alt` 2 节点是否本轮修，或单独立项。
5. **发布动作全部待用户授权**：`git push`、`v4.0.7`/`v4.0.6` tag、GitHub Release、站点上传、winget 上游投递、代码签名。
6. **可选**：把 `ICON_AUDIT` 的 21 处既有债逐条补名，基线只许缩短（当前 `new=0` 已守住）。

## 6. 本轮工具坑（照抄可省一次踩）

1. **vitest 会收集 Playwright spec**：`test.beforeAll()` 被当成 vitest API ⇒ `vitest.config.ts` 必须显式 `exclude` `e2e-visual/**`、`e2e-webdriver/**`。
2. **`publish-bundle` 绝不覆盖已发布同名包**：新包落 `release\local-builds\`；判新包用「构建前快照 + mtime 晚于构建开始 + SHA 变化」，**字节数无判别力**（两轮 target exe 字节完全相同）。
3. **NSIS 会改写 exe**：已装 exe 的 SHA ≠ bundle exe 的 SHA；只比字节 + mtime + `FileVersion`。同版本重装 NSIS 可返回 **2**（不是失败）。
4. **`& script.ps1` 里的 `exit` 不回填 `$LASTEXITCODE`**（实测空串）⇒ 取真实退出码用 `pwsh -NoProfile -File <script>`。
5. **UIA 探针要等 WebView2 无障碍树激活**：起应用后首个 10 s 内 `FindAll(Descendants, Button)` 返回 0 节点；留 ≥12 s 才具判别力。`total=0 unnamed=0` 是**时序假象**，不能判绿。
6. **Tooltip 文案不是可访问名称**：`aria-label` / `aria-labelledby` / `title` 才算。
7. **旧图标审计只认 `size="icon"`**：`x-small icon`、`size="xs"` 全漏 ⇒ 门禁零感知；新规则按「可见子节点全为图标」判定，并保留签名基线 ratchet。
8. **CDP `--remote-debugging-port=9222` 对 wry/Tauri 已装 release 包无效**：环境变量 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` 与 HKLM/HKCU `AdditionalBrowserArguments` 均试过，不可达。
9. **`capture-frames.mjs` 在 CDP 不通时仍 `exit 0`** 并只写 `BLOCKED` note ⇒ 只看退出码会误判为成功。
10. **取帧脚本会 `Stop-Process -Force` 所有 `alpha-file-manager`**（`:32` 启动前、`:49` `finish()`）⇒ 取帧后必须重新 `Start-Process` 再跑 UIA。
11. **`Tee-Object` 独占日志** ⇒ 共享读要用 `FileStream(..., FileShare::ReadWrite)`。
12. **后台构建读 log 不读 `task_output`**（输出全重定向，task_output 恒空）；构建脚本 `.cmd` 必须**纯 ASCII**（cmd 按 ANSI 代码页读）。
13. **台账/文档追加**：`[System.IO.File]::AppendAllText` + `UTF8Encoding($false)` + LF；`Add-Content` 会写 CRLF。
14. **DeepSeek 子代理无视觉**（`read` PNG 返回 `model does not support images`）⇒ 目检/取帧类任务不得派它；派工必须**同时**传 `model` 与 `effort`（漏 effort 直接报错）。
15. **Token Plan 2056 会让子代理直接 `failed`**，不是超时。
16. **额度 ack 必须按 session 分组**：`{"acks": {"<session_id>": {"task_ids": [...], "until_ms": ...}}}`；扁平 `{"task_ids": …}` 会被 `load_acks()` 静默丢弃。

## 7. 关键文件全路径索引

**规范与计划**

- spec：`F:\soft\00selfmade\filemanager\sigma-file-manager\docs\superpowers\specs\2026-12-03-ui-design-tokens-theme-unification-design.md`（§4.1 门禁 3 豁免名单在 90-94 行）
- 计划：`...\docs\superpowers\plans\2026-12-03-ui-design-tokens-theme-unification.md`（3586 行；Global Constraints 17-28；Task 19 在 3344 起）
- 设计契约：`...\docs\brand\DESIGN.md`
- 图标审计快照：`...\docs\brand\icon-button-audit.json`

**token 源与门禁**

- token 构建：`...\scripts\build-tokens.mjs`（3,100 B，style-dictionary 管线；`src\assets\` 下只有 icons/images/media，**不放** token 源）
- 契约：`...\docs\brand\token-contract.json`（2,963 B；`requiredColorTokens` 48 / `baseDarkInheritExempt` 20 / `alphaAllowedBaseDark`=`--popover,--input,--card` / `alphaAllowedAfm`=`--popover,--input`）
- 校验：`...\scripts\verify-tokens.mjs`（9,139 B；成功行 `TOKENS_VERIFY_OK … alias=6`）
- 主题层：`...\src\styles\afm-themes.css`（**576 个换行、末尾有换行**；`split` 口径 577。64 选择器；`--brand-steel` 承载见 `:67` / `:151` / `:191`）
- 状态条真实底色：`...\src\modules\navigator\components\file-browser\file-browser-status-bar.vue:611`（25,987 B；`hsl(var(--background-2))`）
- 图标审计：`...\scripts\audit-icon-button-names.mjs`
- 重名守卫：`...\src\stores\storage\composables\use-theme.ts`（本链零改动）

**测试与基线**

- 夹具测试：`...\src\modules\themes\__tests__\afm-token-fixture.test.ts:57-75`（2,844 B）；主题断言：`...\src\modules\themes\__tests__\afm-themes.test.ts:556`（R2）、`:570-588`（作用域聚合 `toEqual([])`；18,401 B）
- surface 层：`...\e2e-visual\`（`theme-matrix.spec.ts`、`baselines\*.png` ×6）
- 真机层：`...\e2e-webdriver\`（`wdio.conf.js` 14912 B、`test\baselines\*.png` ×5、`.drivers\msedgedriver.exe`）
- check 入口：`...\package.json:34`（十道 `run-s`）

**SDD 与 scratch**

- 台账：`...\.superpowers\sdd\2026-12-03-ui-design-tokens-theme-unification\progress.md`
- 派工/报告：同目录 `task-19-brief.md`、`task-19-fix-dispatch.md`、`task-19-fix-report.md`、`chain-model-policy.md`、`task-18-*.md`
- 构建 wrapper：`...\.superpowers\sdd\build-close.cmd`（不入库，纯 ASCII）
- scratch 根：`F:\soft\00selfmade\filemanager\.superpowers\sdd\afm-tokens\`（`uia-check.ps1`、`uia-diag.ps1`、`uia-unnamed.ps1`、`capture-frames.mjs`、`compare-frames.mjs`、`close-build-started.txt`、`close-build2-started.txt`、`close-install.txt`、`exempt-reconcile.txt`、`samples\{bad,good}\`）
- 帧目录：`F:\soft\00selfmade\filemanager\.superpowers\sdd\ui-tokens-frames\{pre,post}\`
- 日志：`...\reports\check-close3.log`、`...\reports\build-close.log`、`...\reports\task17-wdio-run8b.log`

**台账（用户侧 OPEN 项）**：`...\docs\open-items-2026-11-24.md`（本链收口条目在文末；B-2 / B-5 / B-6 / W-14 / W-17 / W-18 / W-4 / W-20 / W-23 均未改动语义；W-24 已由 review-fix 补登为 3 条，逐条状态见该文件）
## W-24 ③ 滑块可访问名（2026-12-08 收尾，已真机复验）

- 修法：`aria-labelledby` 指向既有 i18n 标签 span，**不新增 i18n key、不动 17 个语言包**。
- 提交：`ce920300`（父 `9bf1217f`），7 文件 +357/−13。`slider.vue` 增 `thumbLabelledby` prop（`reactiveOmit` + `useForwardProps` 透传到 reka-ui `SliderThumb`），三个设置页模板补 `thumb-labelledby`（6/3/1 = 10），新增 `scripts/audit-slider-names.mjs` 守门与 3 条组件单测，`package.json` 加 `verify:sliders` 并挂进 `check`。
- 门禁：`npm run check` EXIT=0（382 文件 / 4109 用例）；`SLIDER_NAMES_OK sliders=10 named=10`。
- 评审：verifier `bg_49b6dbdc` R1–R8 全 PASS（阻断 0，Minor 3 转后续改进项）。
- 真机：4.0.6 包 46,985,975 B / SHA256 `51E170C0…EC6AFC`，静默安装 EXIT=0，执行体 mtime 22:20:40；UIA 复验 `SLIDERS total=10 unnamed=0`（主界面 326 节点、设置首页 102 节点两处均为 0，探针具备判别力）。
- 仍未修（待用户裁决）：`color-contrast` 3 节点、`image-alt` 2 节点；评审 M-1 的 `home-banner.vue:428/440/452` 三处同类滑块是否纳入守门。
- 证据：`.superpowers\sdd\afm-tokens\w24-uia-probe.ps1` / `w24-uia-probe.log` / `w24-uia-inv-*.txt` / `w24-check-controller.log`；`.superpowers\sdd\2026-12-03-ui-design-tokens-theme-unification\w24-slider-name-{brief,report,review-brief,review}.md`
