# UI 设计规范优化与主题统一 —— 设计 spec

- 日期：2026-12-03
- 状态：设计已获用户逐节批准（范围问卷 + 方案问卷 + §1/§2/§3+§4/§5 四节确认，均于 2026-12-03 本会话内答复）；已自审订正（基线矩阵、axe 验收口径、夹具覆盖面、去重语义、B1 出包）；2026-12-03 盘上复核再订正三组事实（vivid 硬编码位置、base-dark --card 自带 alpha、门禁 3 深色覆盖语义）
- 后续：用户审本 spec 通过后，转 `superpowers:writing-plans` 出实施计划
- 上游输入：用户粘贴的五条设计评审意见（token 合同 / 视觉回归 / 可访问性 / reka 范式不引 Tailwind / 避坑）

## 1. 背景与目标

docs/ 里多份主题、间距、侧栏 handoff 表明外观反复返工，根因是缺 token 合同：
颜色 token 在 `src/styles/vars.css` 与 `src/modules/themes/afm-themes.ts` 双份维护，
vivid 主题四色循环在 `src/styles/afm-themes.css` 硬编码且网格/列表两处重复。

目标（用户问卷选定「五条意见全做」）：

1. 建 `docs/brand/DESIGN.md` 设计规范，用 style-dictionary 从 DTCG 单一 token 源产出，收口散落 CSS 变量。
2. 按规范统一、优化现有四套 AFM 主题（零视觉差异为主线，见 §4）。
3. 视觉回归基线：前端层 Playwright 跑 Vite build 产物；WebView 层沿用现有 WebDriver + PrintWindow 取帧。
4. 图标按钮补 aria-label/title + axe-core 门禁（同时修可访问性与自动化定位）。
5. 组件范式对标 nuxt/ui 的 reka 用法；不引 Tailwind；避坑清单写进规范。

## 2. 现状事实（已盘上核实）

- 换肤双层架构：token 层 `afm-themes.ts`（4 套主题各约 90 个变量）经
  `src/stores/storage/composables/use-theme.ts` 写 documentElement 内联 style；
  形状层 `src/styles/afm-themes.css` 靠 `<html data-afm-theme>` 作用域覆盖。
- `src/modules/themes/registry.ts` 经 `AFM_THEMES` 消费 variables；扩展主题与内置主题
  共用「baseTheme + variables 内联注入」通道（use-theme.ts:203-226），合同不得破坏该同构。
- 四套主题：afm-warm-light（D1 暖纸浅）/ afm-warm-dark（D2 暖纸暗）/
  afm-vivid-light（D3 跃动活力）/ afm-cool-light（D4 冷杉，静态浅色顶替「跟随系统」，
  老配置 'system' 经 LEGACY_THEME_ALIASES 落到冷杉）。经典暗色走 vars.css `.dark`。
- 主题观感来源：`.superpowers/sdd/design-demos/` D1/D2/D3 + direction-approved.md §6 用户逐字选择。
- `src/styles/index.css` import 顺序：vars.css → main.css → general.css → stagger-animation.css → afm-themes.css（最后）。
- afm-themes.css 全文件颜色硬编码仅 vivid 三色 × 6 行（网格 nth-child inset ×3：107/111/115 行；
  网格图标块 background-color ×3：125/129/133 行，带 14%/14%/18% alpha），已全文件 grep 核实；
  其余全部走 var()（103 行 --entry-accent: var(--primary) 是第一格现状，不动）。
- e2e-webdriver 子包已有 WebdriverIO 9 + EdgeDriver（符合用户「浏览器调试用 Edge」偏好）。
- 依赖现状：Vue 3.5.39 / reka-ui ^2.10.1 / BEM（stylelint-selector-bem-pattern）/ vite 8.1.3 /
  vitest 4.1.10；无 Tailwind、无 style-dictionary、无 Playwright、无 axe-core。
- 对比度求解器 `.superpowers/sdd/afm-palette-solve.cjs` 已存在（≥4.5:1 合规色求解）。

## 3. 已批准的核心决策

- 方案 A：style-dictionary 只做**构建时单一源**，运行时双通道零改动。
  （否决 B 自写脚本：偏离用户点名 DTCG；否决 C 纯 CSS 主题块：破坏扩展主题同构、级联风险大。）
- 主题统一口径：**零视觉差异**，保持已批准观感；发现真实缺陷先列清单请用户裁决后才改。
- 新增依赖仅 devDependencies：style-dictionary、@playwright/test、@axe-core/playwright、pixelmatch/pngjs。

## 4. 设计

### 4.1 Token 合同与生成管线（意见 1）

**单一源** `docs/brand/tokens/`（DTCG JSON）：

- `core.json`：品牌钢蓝 #607A87（= 200 16.9% 45.3%，R2 每套主题至少一处承载；承载 token = `--brand-steel`，各主题 `--brand` 一律不动）、
  字体栈（衬线栈必须含本机真实安装的 "Noto Serif SC"）、radius 刻度等共享 token。
- `themes/base-light.json`、`themes/base-dark.json`：经典浅/暗基座颜色。
- `themes/afm-warm-light.json`、`afm-warm-dark.json`、`afm-vivid-light.json`、`afm-cool-light.json`：
  每主题全量颜色 token（含 15 个 --family-*、tab/list-header/nav-rail；vivid 另有 --vivid-cycle-1/2/3 新增）。
- 颜色用 DTCG color 类型：`$value: { colorSpace: "hsl", components: [h, s, l], alpha }`，
  自定义 formatter 输出**裸 HSL 三元组**（如 `240 30% 99%`），供全仓 `hsl(var(--token) / N%)` 消费。

**生成物（两份，均提交入库）**：

- `src/styles/tokens.css`：`:root`（浅色基座）+ `.dark`（经典暗色）颜色/字体/radius/阴影层，
  顶替 vars.css 的对应段。自带 alpha 的例外按段白名单豁免：AFM 主题侧仅 `--popover`/`--input`；
  经典暗色 `.dark` 段另有 `--card`（225 10% 16% / 80%，盘上现状）；base-light 无 alpha 例外。
  除白名单外生成物不得出现自带 alpha 的颜色。
- `src/modules/themes/afm-themes.generated.ts`：四套 variables 记录。
  现有 `afm-themes.ts` 变薄壳：保留 `AfmThemeId`/`AfmThemeDefinition`/`AFM_THEME_IDS`/
  `isAfmThemeId`/`AFM_THEMES`/`getAfmTheme`，variables 改从生成物导入。
  **registry.ts 与 use-theme.ts 零改动。**

**vars.css 处置**：被迁移段移除（由 tokens.css 顶替，index.css 中 tokens.css 排在 vars.css 之前，
级联位置与原段一致）；带 FORK-MODIFICATION 注释的**锁定尺寸不进生成、原地不动**：
--nav-sidebar-width: 42px、--navigator-list-view-entry-height: 42px（运行时注入判据，四档 48/64/80/96）、
网格兜底 52/120、--navigator-grid-view-file-entry-height: 86px 等。
`html { font-size }` 不动；字号仍走 `calc(13px + var(--font-size-offset, 0px))` 通道。
双份维护的同名 token 收口为 DTCG 源单一定义（主题侧用别名引用，见 §4.2）；重复注释清理。
注意：AFM SANS_FONT_STACK 的 "Roboto"（大写）与 vars.css --font-display 的 "roboto"（小写）
是两个不同字符串，各自原样保留、不得互相别名。

**构建入口**：`scripts/build-tokens.mjs`（style-dictionary API + 自定义 css/ts format），
npm script `tokens`。生成物头部注释标明「由 docs/brand/tokens 生成，勿手改」。

**新门禁 `verify:tokens`**（scripts/verify-tokens.mjs，挂进 npm run check）：

1. 重生成到临时目录，与已提交产物逐字节 diff（防漂移）。
2. 裸 HSL 三元组校验（alpha 例外按段白名单：AFM 主题={--popover,--input}；base-dark={--popover,--input,--card}；base-light 无）。
3. 深色覆盖：48 个要求颜色 token 全集只约束 AFM 主题（现有测试已做）；base-dark 必须覆盖
   base-light 实际定义的颜色 token，减去 20 个显式继承豁免（--drive-progress-color-green/red、
   --icon-stroke、--moss、--moss-soft、--terra、--terra-soft、--tab-idle-bg、--tab-idle-border、
   --list-header-bg/border/foreground、--family-split/tree/info/more/extension/search/create/filter）；
   --border 与 --foreground 在 .dark 有覆盖、不在豁免清单。豁免清单固化进 token-contract.json。
4. 对比度断言：正文/小字 ≥4.5:1；族色图标对标题栏底色 ≥3:1（固化 afm-palette-solve.cjs 逻辑）。
5. 锁定尺寸值钉死（读 vars.css 断言 42/52/120/86 等原值）。

五道门禁与相等测试共享契约文件 `docs/brand/token-contract.json`（置于 tokens/ 目录之外，避免被
style-dictionary source 拾取）：48 个要求颜色 token、按段 alpha 白名单、20 个继承豁免、9 组对比度对、
阈值 4.5/3、锁定尺寸原值。门禁脚本与 vitest 测试均读同一 JSON，免改 tsconfig。

**零差异证明**：迁移前把现有手写变量值快照成夹具
`src/modules/themes/__tests__/fixtures/afm-theme-values-4.0.6.json`
（覆盖 vars.css 全部被迁移段：颜色/字体/radius/阴影 + 四套主题 variables；
锁定尺寸不在夹具内、由门禁 5 单独钉死），新增相等测试：生成物与夹具逐项深相等。
迁移后该测试与门禁 1 长期保等价。

### 4.2 主题统一（交付 ②）

- 四套主题观感不变（direction-approved.md §6）；统一 = 单一源 + 命名一致 + 去重 + 硬编码收编。
- **去重语义**：只消除双份维护——主题 JSON 中与基座相同的值用 DTCG 别名引用
  （如 `{themes.base-light.primary}`），生成器解析为同一字面值；运行时「基座 + 主题覆盖」
  关系原样保留，不删除任何运行期 token，零视觉变化。
- vivid 四色循环硬编码 `hsl(172deg 100% 38%)` / `hsl(349deg 100% 68%)` / `hsl(42deg 100% 62%)`
  （网格 nth-child inset ×3 与网格图标块 background-color ×3，共 6 行）收编为
  `--vivid-cycle-1/2/3` 裸 HSL token（值 '172 100% 38%'/'349 100% 68%'/'42 100% 62%'，
  unitless hue 与原 deg 同色）：网格 inset 改 `hsl(var(--vivid-cycle-N))`，
  图标块保留原 alpha 消费 `hsl(var(--vivid-cycle-N) / 14%)`（第三色 18%），值不变；
  第一格 `--entry-accent: var(--primary)` 沿用现状不动。
- 形状层 afm-themes.css 保持手写，两条铁律不动：
  A. 只写颜色/形状/字体/阴影，绝不写宽度/高度/间距/位置，加线用 box-shadow: inset 不用 border-left；
  B. 每条选择器必带 html[data-afm-theme='...'] 前缀（特异性 0,2,1 压过 Vue scoped 0,2,0）。
- 迁移中发现真实缺陷（对比度不达标等）：列清单单独请用户裁决，不静默改观感。

### 4.3 DESIGN.md（docs/brand/DESIGN.md）

内容清单：品牌识别（R2 钢蓝承载）；token 分类与裸 HSL 规则（alpha 例外）；锁定尺寸清单及理由；
字体栈规则（Noto Serif SC 本机真实安装，"Noto Serif CJK SC" 不存在会回退雅黑）；
双层换肤架构与扩展主题同构；对比度门槛（4.5:1 / 3:1）；形状层两条铁律；
组件范式（reka-ui 用法对标 nuxt/ui，BEM，不引 Tailwind）；避坑清单（React 生态不搬进 Vue、
demo 仓不当依赖、个位数星标工具只当思路来源）；改外观标准流程（改 DTCG 源 → npm run tokens →
verify:tokens → 视觉基线 → 真机验收）。

### 4.4 视觉回归基线（意见 2）

- **前端层**：新增 `e2e-visual/`（@playwright/test，root devDep），跑 `vite build` + `vite preview`
  产物；`channel: 'msedge'` 用本机 Edge，不下载 Chromium。覆盖全部可选主题状态
  （四套 AFM + 经典暗色）× 关键界面（列表/网格/设置外观/标签/侧栏）；pixelmatch 阈值比对；
  基线图库 `e2e-visual/baselines/` 入库；更新基线须显式批准。npm script `test:visual`。
- **WebView 层**：扩展 e2e-webdriver（wdio + EdgeDriver），取帧 `PrintWindow(hwnd, hdc, 2)`，
  取帧前**断言当前线程在 Default 桌面**（复用 reports/task29-desktop-check.ps1 逻辑），
  绝不进影刀虚拟桌面。
- 兜底：B1 迁移前用已装 4.0.6 真机取帧；B1 完成后出一次包真机取帧 spot check
  （用户偏好：需装机实测直接打包不等要求），与相等测试互为印证。

### 4.5 可访问性与自动化命名（意见 3）

- 枚举全部纯图标按钮（工具栏 15 族、侧栏、标签控件、设置齿轮、状态中心等），
  补 aria-label + title，走现有 i18n 机制（中英双语）；枚举用 grep 审计脚本核 completeness。
- @axe-core/playwright 挂进前端视觉 spec，每主题每页面跑一遍；serious/critical 违规阻断；
  命名类违规本轮必修，其余先出清单再定修复范围（修掉或登记台账
  docs/open-items-2026-11-24.md 请用户裁决）。
- 收益：Playwright/wdio 定位器从此按可访问名找控件（修「按名字找设置永远找不到」）。

## 5. 批次与验收

| 批次 | 内容 | 验收 |
| --- | --- | --- |
| B1 | DTCG 源 + 管线 + tokens.css + 生成 TS + verify:tokens + 相等夹具 + DESIGN.md 初版 | npm run check 全绿；相等测试深相等；B1 后出一次包，真机 spot check 与迁移前一致 |
| B2 | vivid 收编、双份维护去重（别名化）、形状层 var 化（值不变） | check 全绿；verify:tokens 值断言不变 |
| B3 | 图标按钮 aria-label/title 补齐（i18n） | check 全绿；枚举审计无遗漏 |
| B4 | Playwright + wdio 视觉基线 + axe 门禁 | 基线入库；命名类 axe 违规=0；其余 serious/critical 修掉或登记请裁决；check 全绿 |
| 收口 | tauri build 出包 + 真机验收（用户偏好：直接打包不等要求） | BUILD_EXIT=0；安装验收 PASS；exe 落 release/ |

每批提交逐路径 add、英文标题；**不 push、不打 tag、不发版**（须用户当轮明确授权）。

## 6. 硬约束清单（任何批次不得违反）

1. 颜色 token 裸 HSL 三元组，不自带 alpha（例外按段白名单：AFM 主题 --popover/--input；base-dark 另有 --card 原样保留；base-light 无）。
2. FORK-MODIFICATION 锁定尺寸一律不动；不改 html { font-size }。
3. 深色覆盖按 §4.1 门禁 3 订正语义：48 全集约束 AFM 主题；base-dark 覆盖 base-light 颜色 token 减 20 显式继承豁免。
4. 对比度：正文/小字 ≥4.5:1；族色图标对标题栏 ≥3:1。
5. 形状层铁律 A/B（§4.2）。
6. 品牌钢蓝 #607A87 每套主题至少一处承载（R2）；承载 token = `--brand-steel`，各主题 `--brand` 一律不动。
7. 衬线栈含本机真实安装的 "Noto Serif SC"。
8. 不引 Tailwind；不搬 React 生态依赖；demo 仓与个位数星标工具不上生产。
9. registry.ts / use-theme.ts 运行时通道零改动；扩展主题同构不破坏。
10. 探针/日志/临时脚本写 .superpowers/sdd/（纯 ASCII）；中文内容放 UTF-8 载荷文件。
11. 提交排除接力链未提交改动（docs/relay/**、docs/AGENT-RELAY.md、docs/RELAY-*、
    docs/plan-relay.md、docs/relay.json、reports/**）；严禁 git add -A / git add .。
12. 浏览器用 Edge；抓屏先确认 Default 桌面，PrintWindow 优先。

## 7. 范围外

- 不改主题观感（色相/间距/圆角/字体选择），除非缺陷清单获用户裁决。
- 不做对外动作：push / tag / GitHub Release / aiec 站点 / winget 均不在本轮授权内。
- 不动产品功能代码（本轮只动样式/token/命名/测试基建）。
- 不新增运行时依赖（全部 devDependencies）。

## 8. 风险与开放项

- style-dictionary 自定义 formatter 输出裸 HSL 需自写并测试（DTCG 标准 format 不直接产此形态）。
  探针实证（2026-12-03）：style-dictionary 5.8.0，registerFormat 与 exportPlatform 可用，
  内联 format 函数不可用（Can't find format）。
- tokens.css 顶替 vars.css 被迁移段时级联位置必须与原顺序一致，否则特异性/覆盖关系漂移；
  相等测试 + 真机 spot check 双保险。
- Playwright 对 Vite build 产物的路由/存储 mock 需要夹具（应用依赖 Tauri API，纯浏览器跑需 stub）；
  若 stub 成本过高，前端层基线降级为「设置页/主题预览等可独立渲染 surface」，WebView 层承担主界面基线。
- axe 存量违规数量未知，B4 先跑一遍出清单再定修复范围（命名类必修，其余登记）。
- 迁移中若发现对比度/硬编码漂移缺陷：列清单请用户裁决（§4.2），不静默改。