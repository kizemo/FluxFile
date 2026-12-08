# AFM UI 设计合同（DESIGN.md）

本文件是 Alpha File Manager 外观的唯一权威合同。改任何颜色/形状/字体/阴影前，先读这里，再走文末标准流程。单一 token 源在 `docs/brand/tokens/`（DTCG 格式），经 `npm run tokens`（style-dictionary）产出 `src/styles/tokens.css` 与 `src/modules/themes/afm-themes.generated.ts`。运行时双通道（`registry.ts` / `use-theme.ts`）不在本合同改动范围。

## 1. 品牌色（R2）
- 品牌钢蓝唯一权威值：`#607A87` = HSL `200 16.9% 45.3%`，定义在 `core.json` 的 `core.brand`。
- base-light / afm-warm-light / afm-vivid-light / afm-cool-light 的 `--brand` 直接等于该值。
- base-dark / afm-warm-dark 的 `--brand` 是同族提亮变体（`200 27.2% 70.4%` / `201 20.4% 63.5%`，保深底对比度），**不等于**精确钢蓝。
- 每套主题至少一处渲染精确钢蓝（R2 硬约束）：承载 token = `--brand-steel`；AFM 四主题落位 `.file-browser-status-bar` 的 inset 2px 左边线（形状层 `afm-themes.css`）；base 两主题落位仍待 B4 基线判据①冻结。
- 暗色主题承载精确钢蓝的承载 token 为 `--brand-steel`：六套主题统一提供该 token，值引用 `core.brand`（不复制字面量）；各主题现有 `--brand` 值一律不动（零视觉差异主线）。

## 2. 颜色 token 格式
- 颜色值一律裸 HSL 三元组 `H S% L%`（不带 `hsl()` 包裹），消费方用 `hsl(var(--x))`。
- alpha 例外按段白名单：AFM 四主题 = `--popover`、`--input`；base-dark = `--popover`、`--input`、`--card`；base-light 无 alpha。白名单外出现 ` / ` 即门禁判红。
- 48 个必需颜色 token 见 `token-contract.json` 的 `requiredColorTokens`，每套 AFM 主题必须全含。

## 3. 锁定尺寸（FORK-MODIFICATION，不动）
以下 12 项尺寸锁定，改外观不得触碰（理由：布局回归风险高于收益，已在上游 fork 固化）：
`--nav-sidebar-width:42px`、`--quick-access-panel-width:300px`、`--window-toolbar-height:48px`、`--action-toolbar-height:42px`、`--workspace-toolbar-height:48px`、`--navigator-list-view-entry-height:42px`、`--navigator-grid-view-dir-entry-height:52px`、`--navigator-grid-view-entry-height:120px`、`--navigator-grid-view-file-entry-height:86px`、`--control-button-width:46px`、`--tab-min-width:100px`、`--tab-max-width:280px`。
不改 `html { font-size }`。门禁 5 逐项核对名与值。

## 4. 字体栈
- 衬线（warm-light/warm-dark 的 `--font-display`）：`"Iowan Old Style", "Palatino Linotype", Palatino, Georgia, "Songti SC", "Source Han Serif SC", "Noto Serif SC", "Noto Serif CJK SC", serif`。`"Noto Serif SC"` 是本机真实安装的字体，CJK 回退到微软雅黑体系。
- 无衬线（vivid-light/cool-light 的 `--font-display`）：`system-ui, -apple-system, "Segoe UI", Roboto, "Helvetica Neue", "PingFang SC", "Microsoft YaHei", sans-serif`。
- 字体栈在 core.json 的 `core.serif` / `core.sans` 定义，主题别名引用。

## 5. 双层换肤同构
- base 层：`:root`（base-light）+ `.dark`（base-dark 覆盖）。base-dark 只覆盖颜色，未覆盖的颜色继承 base-light（豁免名单 = base-light 颜色名 − base-dark 颜色名，由门禁 3 从 DTCG 计算冻结进契约）。
- AFM 层：四套主题（afm-warm-light/afm-warm-dark/afm-vivid-light/afm-cool-light）经 `html[data-afm-theme]` + 注入 CSS 变量生效。afm-warm-dark 的 baseTheme='dark'，其余 'light'。
- 深色覆盖订正语义：48 全集只约束 AFM 四主题；base-dark = base-light 颜色减计算豁免，不要求全含 48。

## 6. 对比度门槛
- 正文/小字 ≥ 4.5:1（9 对 contrastPairs）；族色/工具栏图标 ≥ 3:1（`--toolbar-action-foreground` vs `--window-toolbar` / vs `--background`）。
- AFM 四主题硬判红；base-light/base-dark 两段只报告（继承语义下不强制）。alpha 前景与背景合成后再算（背景带 alpha 先合成到白底）。WCAG 相对亮度公式见 `scripts/verify-tokens.mjs`。

## 7. 形状层两铁律
- 铁律 A：形状层（`afm-themes.css`）只改颜色/形状/字体/阴影；凹陷用 `inset` 阴影，不用 `border`（避免布局位移）。
- 铁律 B：每条选择器必带 `html[data-afm-theme]` 前缀（不污染 base 层）。
- 形状层禁 `hsl()` 字面量与裸三元组硬编码；颜色一律走 token（`var(--x)` / `hsl(var(--x))`）。vivid 循环色经 `--vivid-cycle-1/2/3` token。

## 8. 组件范式
- 对标 nuxt/ui 的 reka-ui 用法（无头组件 + 自有样式），不引 Tailwind（与现有 BEM 双轨，收益低于成本）。
- 图标按钮必须有可访问名（`aria-label`，i18n `iconButton.*`），同时满足屏幕阅读器与 UIA 自动化定位。门禁 `verify:icons` 强制。

## 9. 避坑清单
- React 生态组件不搬进 Vue 项目。
- demo 仓（如 Flutter-UI-Kit）不当生产依赖。
- 个位数星标的工具只当思路来源，不上生产。
- 新增依赖仅 devDependencies；构建期工具不进运行时 bundle。

## 10. 改外观标准流程
1. 改 DTCG 源 `docs/brand/tokens/`（core.json / themes/*.json）。
2. `npm run tokens` 重新生成 tokens.css + afm-themes.generated.ts。
3. `npm run verify:tokens` 过五门禁（regen 一致 / 裸 HSL+白名单 / 豁免一致 / 对比度 / 锁定尺寸）。
4. 视觉基线：`npm run test:visual`（Playwright surface 矩阵）+ WebDriver PrintWindow 真机基线。
5. `npm run check` 全绿后逐路径提交（英文标题）。
真实缺陷列清单请用户裁决后才改，不静默改观感；零视觉差异是迁移主线。
