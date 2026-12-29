# FluxFile UI 视觉一致性规范（Slint 重写事实源）

> **用途**：FluxFile 未来用 Slint 1.16.1 原生重写整个 GUI。用户已拍板「重写后的界面需要保持和原来的 UI 界面设计相同」⇒ 本文件把现有 WebView2 + Vue 前端的**视觉事实**固化成可验收、可执行的规范，作为 Slint 实现的唯一事实源。
>
> **纪律**：本文件只记录**源码里能找到出处**的值。每个数值都带 `文件路径:行号`；源码中没有的，写「源码中未定义（待确认）」，不做推测。
>
> **语言约定**：正文简体中文；文件路径、目录名、标识符、CSS 变量名、类名一律保留英文原名。
>
> **范围**：只描述「看起来是什么样」。功能逻辑、IPC 协议、后端命令不在本文件范围。
>
> **例外**：§6.8 记录原生壳（Slint 1.16.1）**已实现并真机验收过**的交互语义。原生壳是本规范的重写产物本身，必须与规范一致；但该节**不改写 Vue 端的要求**，也不构成对 Vue 端的补丁清单。

---

## 0. 文档定位与阅读方式

| 项 | 说明 |
| --- | --- |
| 目标读者 | Slint 重写实现者、视觉验收人 |
| 上游约束 | `AGENTS.md`（项目宪章，`F:\soft\00selfmade\FluxFile\AGENTS.md`） |
| 前端事实源 | `F:\soft\00selfmade\FluxFile\src\`（Vue 3 + Pinia + vue-router） |
| 共享类型 | `F:\soft\00selfmade\FluxFile\src-shared\` |
| 路由入口 | `src/router/routes.ts` |
| 样式入口 | `src/styles/index.css` → `preflight.css` / `tokens.css` / `vars.css` / `afm-themes.css` / `main.css` |
| 语言包 | `src/localization/messages/*.json`，共 17 份，中文 locale code = `ch`（`src/localization/messages/ch.json`） |
| 原生壳事实源 | `F:/soft/00selfmade/FluxFile/src-tauri/ui/`（Slint 1.16.1 原生壳）+ `src-tauri/src/native_ui.rs`；**§6.8–§6.11 起**逐节登记原生壳已实现并验收过的交互事实 |

### 0.1 代码组织与本规范章节的对应

现有前端**不是** `src/views/` + `src/components/` 的经典布局，而是模块化结构：

| 目录 | 内容 | 出处 |
| --- | --- | --- |
| `src/modules/<name>/pages/*.vue` | 路由页（8 个） | `src/router/routes.ts:18-77` |
| `src/modules/<name>/components/*.vue` | 模块内组件（219 个 .vue） | 文件系统统计 |
| `src/components/ui/**` | 通用 UI 原语（123 个 .vue，shadcn-vue 风格） | 文件系统统计 |
| `src/core/actions/` | 动作注册表、快捷键绑定、菜单/命令面板适配层 | `src/core/actions/registry.ts` |
| `src/stores/` | Pinia 状态（runtime / storage / schemas） | `src/stores/` |
| `src/styles/` | 全局样式与设计令牌 | `src/styles/` |

⇒ 下面的「组件目录」一节按 **`src/components/ui` + `src/modules/*/components`** 合并统计，不存在独立的 `src/components` 骨架目录。

---

## 1. 目标与验收口径

### 1.1 「与原 UI 相同」的可判定定义

用户原始约束（原话）：「使用 slint 重新构建的界面，需要保持和原来的 UI 界面设计相同」。

本规范把这句话翻译成**三层可判定判据**。判定对象是「同一分辨率、同一设置项组合下，Slint 产物与现有 release 打包版（`npm run tauri:build` 产物）的对照」。

| 层级 | 判据 | 量化口径 | 通过标准 |
| --- | --- | --- | --- |
| L1 结构一致 | 区域构成一致 | 逐屏比对「区域组件树」（§3.2） | 区域数量、相对位置、层级关系完全一致；允许内部实现不同 |
| L2 视觉一致 | 关键色值与几何量一致 | 同一物理像素坐标抽样（见 §1.2） | 抽样点色差 ΔRGB ≤ 3/255（或双方都落同一档近似色，见 §8）；几何量偏差 ≤ 1 物理像素 |
| L3 交互一致 | 同路径、同反馈 | 同一操作序列（见 §6） | 焦点环、hover 态、选中态、菜单项高亮、Toast 出现位置与消失时长**语义**一致 |

> **判定纪律**：L2 抽样必须在 **DPI 相同的物理像素坐标系**下做。本机 DPI 144（150% 缩放），CSS 逻辑像素 ×1.5 才是物理像素；AGENTS.md §2 明确记录过「忘除 1.5 把目录卡 78 读成 52 而误判产品 bug」的坑。

### 1.2 必须一致 vs 允许实现差异

| 分类 | 条目 | 说明 |
| --- | --- | --- |
| **必须一致** | 全部颜色令牌值（§2.1/§2.2） | 深浅两套都要覆盖；这是「看起来一样」的地基 |
| **必须一致** | 全部尺寸令牌（侧栏 42px、工具栏 48px、信息面板 280px、列表行高四档 48/64/80/96、网格卡高 120/180/240/300 等，§2.4/§7.2） | 这些决定视觉密度，肉眼最敏感 |
| **必须一致** | 字体族、字号三档、行高 1.5（§2.3） | 中文界面的行高差 1px 就明显 |
| **必须一致** | 圆角档位（§2.5）、边框与分隔线做法（§2.7） | |
| **必须一致** | 图标形状与尺寸档（§5.2） | 允许渲染引擎差异导致的抗锯齿差 |
| **必须一致** | 路由集合与导航入口（§3.1） | 主页已从导航轨摘掉，但路由保留 |
| **必须一致** | 快捷键语义（§6.3） | 键位可以不同（用户可自定义），**动作集合**必须一致 |
| **允许近似** | `backdrop-filter` 毛玻璃 | 见 §8.2，Slint 无原生 backdrop-filter；允许用「背景快照 + blur」或「半透明纯色」近似，**前提是抽样点色差 ≤ 3/255 且模糊半径视觉接近** |
| **允许近似** | 阴影 | CSS `box-shadow` 多层柔和阴影 → Slint 侧可用预渲染图片或分层半透明矩形 |
| **允许近似** | 渐变 | 源码中渐变使用极少（§2.9），可用多段纯色或 femtovg shader 近似 |
| **允许近似** | 滚动条样式 | 源码自定义了滚动条外观（§2.1 `--scrollbar-*`），Slint 侧允许用系统默认滚动条 |
| **允许近似** | 文本抗锯齿/字距/连字 | 排版引擎不同必然有差异；允许亚像素级字形偏差 |
| **允许近似** | 动画曲线与时长 | 允许整体快慢偏差 ≤ 30%，允许换 easing（§2.9） |
| **允许实现差异** | 内部实现结构（组件拆分、状态管理） | 只要求结果像素一致 |
| **允许实现差异** | 原生壳数字行的「草稿 + 显式提交」模型，以及原生壳独有的两个上限（扫描深度 ≤ 999、自动重建周期 ≤ 43200，Vue 端无上限） | 批次 135/136 已结案为「原生壳专属增强」，**不回灌 Vue 端**；口径见 §6.8 |

### 1.3 验收样本矩阵

一次完整验收至少覆盖以下组合（截图逐屏对比）：

| 维度 | 取值 | 出处 |
| --- | --- | --- |
| 主题 | 经典暗色（默认）、经典浅色、AFM 暖纸浅色、AFM 柔光通透 | `src/modules/themes/afm-themes.ts:63-69`、§2.2 |
| 缩略图档位 | small / medium / large / xlarge | `src/modules/navigator/components/file-browser/utils/file-browser-thumbnail-sizes.ts:112-157` |
| 字号档位 | default / large / extra-large | `src/utils/font-size.ts:26-41` |
| 视图模式 | 列表 / 网格 / 大图（photos） | `src/modules/navigator/components/file-browser/file-browser-grid-view.vue`、`file-browser-photos-view.vue` |
| 面板状态 | 信息面板开 / 关、分栏开 / 关、搜索面板开 / 关 | `src/modules/navigator/pages/navigator.vue:1849-2180` |
| 屏幕 | §3.1 的 8 屏 | `src/router/routes.ts:18-77` |

---

## 2. 设计令牌全量清单

### 2.0 令牌总览

| 文件 | 声明数 | 说明 |
| --- | --- | --- |
| `src/styles/tokens.css:2-84` | 81 | 基础 `:root`，其中 **75 条颜色** + 6 条非颜色（blur/radius×2/font-mono/shadow×2） |
| `src/styles/tokens.css:86-141` | 54 | `.dark` 暗色覆盖（54 个颜色令牌有暗色值） |
| `src/styles/vars.css:1-116` | 40 | 结构尺寸 / 动效 / 拖放 / 圆角派生（`--` 计数脚本会多算 2 条注释内提及） |
| `src/modules/themes/afm-themes.generated.ts` | 428 | 5 套 AFM 品牌主题的颜色变量覆盖（**生成文件**） |
| `src/modules/themes/accents.ts` | 168 | 主色调（accent）变量的深浅两套值 |
| **合计** | **771** | 基础令牌名 **121** 个（81 + 40） |

> `src/styles/tokens.css:1` 标注 `Generated from docs/brand/tokens by scripts/build-tokens.mjs. DO NOT EDIT.` ⇒ **`tokens.css` 是生成物**，改令牌应改 `docs/brand/tokens` 再跑生成脚本（脚本已核验，见 §2.11.1–§2.11.3）。
>
> `src/modules/themes/afm-themes.generated.ts` 同样是生成物（由 `src/modules/themes/afm-themes.ts` 导入，见 `afm-themes.ts:5-7`；真源与构建过程见 §2.11）。

### 2.1 颜色令牌（`:root`，浅色基线）

全部为**裸 HSL 三元组**，不带 alpha（`afm-themes.ts:20-22` 明确规定：全仓有 `hsl(var(--token) / N%)` 的二次加 alpha 写法，token 自带 alpha 会让那些声明整体失效）。唯一例外是 `--popover` 与 `--input`（暗色下带 alpha）。

#### 2.1.1 基础语义色

| 令牌 | 浅色值 | 暗色值 | 用途 | 出处 |
| --- | --- | --- | --- | --- |
| `--background` | `0 0% 100%` | `225 10% 16%` | 页面底色 | `tokens.css:17` / `:93` |
| `--background-2` | `220 13% 94.5%` | `225 10% 17.5%` | 次级底 | `tokens.css:13` / `:89` |
| `--background-3` | `220 14% 99.5%` | `225 12% 14.5%` | 主区底色（`app-layout__main` 用它） | `tokens.css:14` / `:90`；使用点 `src/layouts/window/app.vue:97` |
| `--foreground` | `224 71.4% 4.1%` | `0 0% 75%` | 正文 | `tokens.css:18` / `:94` |
| `--muted` | `220 14.3% 95.9%` | `225 10% 20%` | 弱化底 | `tokens.css:19` / `:95` |
| `--muted-foreground` | `220 8.9% 46.1%` | `0 0% 62%` | 弱化文字 | `tokens.css:20` / `:96` |
| `--card` | `0 0% 100%` | `225 10% 16% / 80%` | 卡片底（暗色带 alpha） | `tokens.css:23` / `:99` |
| `--card-foreground` | `224 71.4% 4.1%` | `210 20% 98%` | 卡片文字 | `tokens.css:24` / `:100` |
| `--popover` | `0 0% 100%` | `225 10% 16% / 60%` | 浮层底（暗色带 alpha） | `tokens.css:21` / `:97` |
| `--popover-foreground` | `224 71.4% 4.1%` | `0 0% 75%` | 浮层文字 | `tokens.css:22` / `:98` |
| `--input` | `220 14% 96%` | `225 10% 16% / 50%` | 输入框底 | `tokens.css:26` / `:102` |
| `--border` | `220 13% 91%` | `225 10% 20%` | 通用边框 | `tokens.css:25` / `:101` |
| `--ring` | `220 13% 45%` | `216 12.2% 83.9%` | 焦点环 | `tokens.css:33` / `:109` |

#### 2.1.2 动作色 / 状态色

| 令牌 | 浅色值 | 暗色值 | 用途 | 出处 |
| --- | --- | --- | --- | --- |
| `--primary` | `220.9 39.3% 11%` | `198 19% 38%` | 主色 | `tokens.css:27` / `:103` |
| `--primary-foreground` | `210 20% 98%` | `220.9 39.3% 11%` | 主色上的文字 | `tokens.css:28` / `:104` |
| `--secondary` | `220 14.3% 95.9%` | `222 10% 18%` | 次级按钮 | `tokens.css:29` / `:105` |
| `--secondary-foreground` | `220.9 39.3% 11%` | `0 0% 60%` | | `tokens.css:30` / `:106` |
| `--destructive` | `0 84.2% 60.2%` | `0 62.8% 50%` | 危险操作 | `tokens.css:31` / `:107` |
| `--destructive-foreground` | `210 20% 98%` | `210 20% 98%` | | `tokens.css:32` / `:108` |
| `--success` | `174 100% 27%` | `174 100% 27%` | 成功（两套同值） | `tokens.css:34` / `:110` |
| `--dangerous` | `4 82% 58%` | `4 82% 58%` | 危险（两套同值） | `tokens.css:35` / `:111` |
| `--warning` | `38 70% 50%` | `43 70% 56%` | 警告 | `tokens.css:36` / `:112` |
| `--icon` | `220 9% 38%` | `0 0% 62%` | 图标色 | `tokens.css:16` / `:92` |
| `--icon-stroke` | `220 9% 38%` | 源码中未定义（暗色未覆盖） | 图标描边 | `tokens.css:62` |

#### 2.1.3 品牌 / 强调色

| 令牌 | 浅色值 | 暗色值 | 出处 |
| --- | --- | --- | --- |
| `--brand` | `200 16.9% 45.3%` | `200 27.2% 70.4%` | `tokens.css:37` / `:113` |
| `--brand-steel` | `200 16.9% 45.3%` | `200 16.9% 45.3%` | `tokens.css:38` / `:114` |
| `--brand-foreground` | `0 0% 100%` | `220 14% 8%` | `tokens.css:39` / `:115` |
| `--accent` | `220 13% 40%` | `198 19% 58%` | `tokens.css:40` / `:116` |
| `--accent-foreground` | `0 0% 100%` | `220 14% 8%` | `tokens.css:41` / `:117` |
| `--accent-ink` | `220 16% 28%` | `198 24% 76%` | `tokens.css:42` / `:118` |
| `--accent-muted` | `220 13% 93%` | `225 10% 20%` | `tokens.css:43` / `:119` |

#### 2.1.4 表面 / 状态 / 滚动条

| 令牌 | 浅色值 | 暗色值 | 出处 |
| --- | --- | --- | --- |
| `--surface-sidebar` | `220 13% 93%` | `225 12% 13%` | `tokens.css:48` / `:123` |
| `--surface-panel` | `0 0% 100%` | `225 11% 19%` | `tokens.css:49` / `:124` |
| `--surface-settings-card` | `42 40% 96%` | `225 10% 17%` | `tokens.css:50` / `:125` |
| `--surface-settings-nested` | `40 32% 92%` | `225 11% 14%` | `tokens.css:51` / `:126` |
| `--surface-stripe` | `220 14% 97%` | `225 10% 18%` | `tokens.css:52` / `:127` |
| `--state-hover` | `220 14% 98%` | `225 10% 20%` | `tokens.css:53` / `:128` |
| `--state-selected` | `220 13% 93%` | `225 10% 22%` | `tokens.css:54` / `:129` |
| `--state-active` | `220 13% 91%` | `225 10% 24%` | `tokens.css:55` / `:130` |
| `--border-subtle` | `220 13% 91%` | `225 10% 20%` | `tokens.css:56` / `:131` |
| `--tab-surface-active` | `220 13% 93%` | `225 11% 22%` | `tokens.css:57` / `:132` |
| `--tab-indicator` | `220.9 39.3% 11%` | `198 19% 58%` | `tokens.css:58` / `:133` |
| `--scrollbar-track` | `220 14% 97%` | `225 12% 13%` | `tokens.css:59` / `:134` |
| `--scrollbar-thumb` | `220 16% 50%` | `225 10% 44%` | `tokens.css:60` / `:135` |
| `--scrollbar-thumb-hover` | `220 18% 40%` | `225 12% 52%` | `tokens.css:61` / `:136` |
| `--nav-rail-background` | `220 13% 93%` | `225 12% 13%` | `tokens.css:44` / `:120` |
| `--nav-rail-foreground` | `220 9% 38%` | `0 0% 62%` | `tokens.css:45` / `:121` |
| `--nav-rail-muted-foreground` | `220 8.9% 46.1%` | `0 0% 62%` | `tokens.css:46` / `:122` |
| `--window-toolbar` | `220 14% 96%` | `220 11% 19%` | `tokens.css:15` / `:91` |
| `--row-dir-bg` | `220 12% 96.5%` | `225 10% 16%` | `tokens.css:67` / `:137` |
| `--row-file-bg` | `220 12% 96.5%` | `225 10% 16%` | `tokens.css:70` / `:140` |
| `--toolbar-action-foreground` | `12 42% 46%` | `12 40% 62%` | `tokens.css:68` / `:138` |
| `--switch-checked-background` | `30 24% 34%` | `32 28% 62%` | `tokens.css:69` / `:139` |

#### 2.1.5 功能色 / 族色

| 令牌 | 浅色值 | 暗色值 | 出处 |
| --- | --- | --- | --- |
| `--moss` | `150 25% 34%` | 源码中未定义 | `tokens.css:63` |
| `--moss-soft` | `150 30% 92%` | 源码中未定义 | `tokens.css:64` |
| `--terra` | `6 52% 45%` | 源码中未定义 | `tokens.css:65` |
| `--terra-soft` | `6 55% 94%` | 源码中未定义 | `tokens.css:66` |
| `--family-split` | `174 40% 30%` | 源码中未定义 | `tokens.css:76` |
| `--family-tree` | `150 25% 34%` | 源码中未定义 | `tokens.css:77` |
| `--family-info` | `200 16.9% 45.3%` | 源码中未定义 | `tokens.css:78` |
| `--family-more` | `220 13% 40%` | 源码中未定义 | `tokens.css:79` |
| `--family-extension` | `200 16.9% 45.3%` | 源码中未定义 | `tokens.css:80` |
| `--family-search` | `200 16.9% 45.3%` | 源码中未定义 | `tokens.css:81` |
| `--family-create` | `174 40% 30%` | 源码中未定义 | `tokens.css:82` |
| `--family-filter` | `220 13% 38%` | 源码中未定义 | `tokens.css:83` |
| `--drive-progress-color-green` | `174 100% 27%` | 同 | `tokens.css:3` |
| `--drive-progress-color-red` | `4 82% 58%` | 同 | `tokens.css:4` |

> **风险点**：上表「源码中未定义」= `.dark` 块里**没有**覆盖这个令牌 ⇒ 暗色下这些族色沿用浅色值。Slint 侧必须复刻这一「缺口」，否则暗色模式的图标族色会变。是否要补齐暗色值属于设计决策（§9 Q3）。

### 2.2 AFM 品牌主题（5 套变量覆盖）

| 主题 id | 基色 | 写入 `<html data-afm-theme>` | 出处 |
| --- | --- | --- | --- |
| `afm-warm-light` | light | `afm-warm-light` | `afm-themes.ts:78-83` |
| `afm-warm-dark` | dark | `afm-warm-dark` | `afm-themes.ts:84-89` |
| `afm-vivid-light` | light | `afm-vivid-light` | `afm-themes.ts:90-95` |
| `afm-cool-light` | light | `afm-cool-light` | `afm-themes.ts:96-101` |
| `afm-soft-light` | light | `afm-soft-light` | `afm-themes.ts:102-107` |

覆盖值本体在生成文件 `src/modules/themes/afm-themes.generated.ts`（428 条声明）；该文件是**生成物**，真源 = 7 个 DTCG 主题 JSON（见 §2.11.1、§2.11.5）。

**主题化三通道**（`src/stores/storage/composables/use-theme.ts`）：

| 通道 | 机制 | 出处 |
| --- | --- | --- |
| ① 明暗基座 | `document.documentElement.classList.toggle('dark', …)` | `use-theme.ts:60-63` |
| ② 变量覆盖 | 把变量写成 `document.documentElement.style` 内联样式（优先级高于样式表） | `use-theme.ts:77-82` |
| ③ 形状特征 | 写 `<html data-afm-theme="…">`，由 `src/styles/afm-themes.css` 做作用域覆盖 | `use-theme.ts:91-102`；用法见 `afm-themes.ts:54-57` |
| ④ 主色调 | accent 变量**后写覆盖**主题变量 | `use-theme.ts:253-259`（顺序：先主题、后 accent） |

**主题切换动画**：View Transition API，`clip-path: circle(0 → maxRadius)`，**500ms，`ease-in-out`**，作用在 `::view-transition-new(root)`；`prefers-reduced-motion: reduce` 时不启用（`use-theme.ts:25`、`:111-144`、`:146-157`）。

**主题化约束**（`afm-themes.ts:18-40`）：
1. 颜色令牌必须裸 HSL 三元组，不能自带 alpha（唯一例外 `--popover` / `--input`）。
2. 只写颜色令牌与形状令牌；带 FORK-MODIFICATION 注释的**尺寸类变量一律不动**（`--nav-sidebar-width: 42px` 是用户明确要求保留的硬约束；`--navigator-list-view-entry-height: 42px` 是运行时注入判据）。
3. 深色变体必须覆盖 `.dark` 块里**全部**颜色令牌。
4. 可读性硬门槛：正文与小字对比度 **≥ 4.5:1**。

### 2.3 字体族 / 字号 / 字重 / 行高

| 项 | 值 | 出处 |
| --- | --- | --- |
| 正文族回退链 | `var(--default-font-family, ui-sans-serif, system-ui, sans-serif, 'Apple Color Emoji', 'Segoe UI Emoji', 'Segoe UI Symbol', 'Noto Color Emoji')` | `src/styles/preflight.css:28-39` |
| 应用级绑定 | `.app-layout { --default-font-family: var(--font, system-ui); font-family: var(--default-font-family) }` | `src/layouts/window/app.vue:80-87` |
| 用户字体注入 | `<div class="app-layout" :style="{ '--font': userSettingsStore.defaultFontFamily }">` | `src/layouts/window/app.vue:31`；计算源 `src/stores/storage/user-settings.ts:452` |
| 显示体族 | `system-ui, -apple-system, "Segoe UI", roboto, "Helvetica Neue", "PingFang SC", "Microsoft YaHei", sans-serif` | `tokens.css:47` |
| 等宽族 | `ui-monospace, sfmono-regular, menlo, monaco, consolas, "Liberation Mono", "Courier New", monospace` | `tokens.css:8` |
| 等宽实际写法 | 多数组件**硬编码** `ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", "Courier New", monospace`（未走 `--font-mono`） | 例：`src/modules/global-search/global-search-view.vue:1038`、`src/modules/navigator/components/file-browser/file-browser-list-header.vue:436` |
| 全局行高 | `1.5` | `preflight.css:47` |
| 基准正文字号 | 16px（浏览器默认，源码**未显式**设 `html { font-size }`） | `src/utils/font-size.ts:15-17` |
| 列表正文 | `13px`（`calc(13px + var(--font-size-offset, 0px))`） | `src/utils/font-size.ts:20` |
| 次要文字 | `11px` | `file-browser-thumbnail-sizes.ts:86-90`（推导说明行 11×1.5） |
| 页面大标题 | `2rem` / `font-weight: 600` / `letter-spacing: -0.025em` | `src/layouts/page/default.vue:97-102` |
| 页面副标题 | `0.95rem` | `src/layouts/page/default.vue:104-107` |
| 字号三档偏移 | 默认 `0px` / 大 `+2px` / 特大 `+4px`（绝对像素，非比例） | `src/utils/font-size.ts:26-41` |
| 字号档生效链路 | 字号：`calc(13px + var(--font-size-offset))`；行高：`base + 1.5 × offset × 行数` | `src/utils/font-size.ts:19-24`、`file-browser-thumbnail-sizes.ts:179-231` |
| 暖纸主题字体 | 覆盖 `--font` 与 `--default-font-family` 为衬线 `--font-display`，并直接给 `.app-layout` 声明 `font-family`（绕开内联样式压制） | `src/styles/afm-themes.css:592-607` |
| `font-feature-settings` / `font-variation-settings` | `var(--default-font-feature-settings, normal)` / `var(--default-font-variation-settings, normal)` | `preflight.css:41-45` |
| `tab-size` | `4` | `preflight.css:48` |

> ⚠️ **字号三档是绝对 px 偏移，不是比例**（`font-size.ts:10-13` 明文）。Slint 侧必须复刻「+2/+4 绝对像素」的语义，而不是按 1.15/1.3 缩放，否则列表/网格行高算式会整体错位。

> ⚠️ **禁止改根字号**：`font-size.ts:23-24` 记录全仓有几百处 rem 布局，改 `html { font-size }` 会把固定高度的侧栏与工具栏一起顶开。

### 2.4 间距刻度与固定尺寸

项目**没有**统一的 spacing scale 变量集合；间距是按组件就地写死的。固定尺寸有专门变量（`src/styles/vars.css`）：

| 令牌 | 值 | 用途 | 出处 |
| --- | --- | --- | --- |
| `--nav-sidebar-width` | `42px` | 左侧图标轨宽（**用户硬约束，不得改**） | `vars.css:21`；约束说明 `afm-themes.ts:24-26` |
| `--quick-access-panel-width` | `300px` | 快速访问面板宽（由 260px 改来） | `vars.css:26`；改动理由 `vars.css:23-25` |
| `--window-toolbar-height` | `48px` | 标题栏高 | `vars.css:27` |
| `--action-toolbar-height` | `42px` | 操作工具条高 | `vars.css:28` |
| `--workspace-toolbar-height` | `48px` | 工作区工具条高 | `vars.css:29` |
| `--info-panel-width-value` / `--info-panel-width` | `280` / `calc(… × 1px)` | 信息面板宽 | `vars.css:30-31` |
| `--info-panel-preview-height` | `180px` | 预览区高 | `vars.css:32` |
| `--info-panel-header-height` | `32px` | 面板头高 | `vars.css:33` |
| `--info-panel-sub-header-height` | `16px` | 子头高 | `vars.css:34` |
| `--info-panel-properties-header-height` | `36px` | 属性区分组头高 | `vars.css:35` |
| `--info-panel-properties-rows-min-width` | `250px` | 属性行最小宽 | `vars.css:36` |
| `--navigator-sorting-header-height` | `36px` | 排序表头高 | `vars.css:37` |
| `--control-button-width` | `46px` | 控件按钮宽 | `vars.css:59` |
| `--tab-height` | `calc(var(--window-toolbar-height) - 16px)` = 32px | 标签页高 | `vars.css:58` |
| `--tab-min-width` / `--tab-max-width` | `100px` / `280px` | 标签宽度自适应上下限（双标签组时下限翻倍） | `vars.css:111-115` |
| `--font-size-offset` | `0px` | 字号档位根变量（兜底） | `vars.css:68-78` |
| `--ring-outline-offset` | `-2px` | 焦点环外扩偏移 | `vars.css:61` |
| `--drop-target-outline` / `--drop-target-outline-offset` | `2px dashed hsl(var(--primary) / 60%)` / `-2px` | 拖放目标虚线框 | `vars.css:10-11` |
| `--drop-target-background` / `--drop-target-subtle-background` | `hsl(var(--primary) / 15%)` / `hsl(var(--primary) / 8%)` | 拖放目标底 | `vars.css:8-9` |
| `--dir-entry-transition` | `all 0.3s ease-in-out` | 目录行过渡 | `vars.css:60` |

**页面容器间距**（`src/layouts/page/default.vue`）：

| 项 | 值 | 出处 |
| --- | --- | --- |
| 内容最大宽 | `1200px`（可由 `maxWidth` prop 覆盖） | `default.vue:37` |
| 容器内边距 | `padding: 20px 40px; padding-right: 46px` | `default.vue:80-81` |
| 区块间距 | `gap: 24px` | `default.vue:83` |
| 头尾间距 | `gap: 8px` | `default.vue:93` |
| 窄屏 | `padding: 24px 16px; padding-right: 22px` | `default.vue:109-113` |

### 2.5 圆角

| 令牌 | 计算式 | 实际值 | 出处 |
| --- | --- | --- | --- |
| `--radius` | `0.5rem` | 8px | `tokens.css:6` |
| `--radius-full` | `9999px` | 9999px | `tokens.css:7` |
| `--radius-xl` | `calc(var(--radius) + 4px)` | 12px | `vars.css:79` |
| `--radius-lg` | `var(--radius)` | 8px | `vars.css:80` |
| `--radius-md` | `calc(var(--radius) - 2px)` | 6px | `vars.css:81` |
| `--radius-sm` | `calc(var(--radius) - 4px)` | 4px | `vars.css:82` |
| `--radius-xs` | `min(calc(var(--radius) / 2.5), 6px)` | 3.2px | `vars.css:83` |

使用点举例：AFM 主题区块 `border-radius: var(--radius-sm)`（`afm-themes.css:34`、`:39`、`:187`）、`var(--radius)`（`afm-themes.css:90`、`:101`、`:639`、`:655`）、`var(--radius-md)`（`afm-themes.css:120`）、`.app-layout__extension-embed` 用 `var(--radius-sm)`（`src/layouts/window/app.vue:138`）。

### 2.6 阴影 / 层级

| 令牌 | 值 | 出处 |
| --- | --- | --- |
| `--shadow-md` | `0 4px 6px -1px rgb(0 0 0 / 2%), 0 2px 4px -1px rgb(0 0 0 / 2%), 0 12px 24px rgb(0 0 0 / 5%)` | `tokens.css:9` |
| `--shadow-lg` | `0 10px 15px -3px rgb(0 0 0 / 10%), 0 4px 6px -4px rgb(0 0 0 / 7%), 0 20px 40px rgb(0 0 0 / 30%)` | `tokens.css:10` |
| 驱动进度发光 | `--drive-progress-glow-green: 0 0 20px 6px hsl(174deg 100% 27% / 15%)`；`--drive-progress-glow-red: 0 0 20px 6px hsl(4deg 82% 58% / 15%)` | `vars.css:17-18` |
| 驱动进度底 | `hsl(174deg 100% 27% / 25%)` / `hsl(4deg 82% 58% / 18%)` | `vars.css:15-16` |

**「加一根线」的项目惯例**：一律用 `box-shadow: inset`（不占布局），不用 `border-right`（会挤动内容 2px）—— `afm-themes.css:13`、`:617`。具体用法：

| 位置 | 阴影 | 出处 |
| --- | --- | --- |
| 主题色左边条 | `inset 2px 0 0 hsl(var(--accent))` / `inset 2px 0 0 hsl(var(--brand-steel))` | `afm-themes.css:56`、`:67`、`:151`、`:191`、`:661`、`:666` |
| 设置区块左边条 | `inset 4px 0 0 hsl(var(--primary))` + `var(--shadow-md)` | `afm-themes.css:90-91` |
| 跃动活力三色循环 | `inset 4px 0 0 hsl(var(--vivid-cycle-1/2/3))` + `var(--shadow-md)` | `afm-themes.css:107`、`:111`、`:115` |
| 列表头上边线 | `inset 0 1px 0 0 hsl(var(--list-header-border))` | `afm-themes.css:481` |
| 侧栏右边线 | `inset -1px 0 0 hsl(var(--border-subtle))` | `afm-themes.css:629` |

### 2.7 边框与分隔线

| 项 | 值 | 出处 |
| --- | --- | --- |
| 全局默认边框色 | `* { border-color: hsl(var(--border)); }` | `src/styles/main.css:17-19` |
| 默认边框样式 | `border: 0 solid`（preflight 复位） | `preflight.css:7-16` |
| 列表头底 / 边 / 字 | `--list-header-bg: 220 14% 98%`、`--list-header-border: 220 13% 91%`、`--list-header-foreground: 220 9% 38%` | `tokens.css:73-75`（暗色未覆盖 → 暗色沿用浅色值，**缺口**） |
| 标签 idle 底 / 边 | `--tab-idle-bg: 220 14% 97%`、`--tab-idle-border: 220 13% 91%` | `tokens.css:71-72`（暗色未覆盖） |
| 分隔线组件 | `src/components/ui/separator/separator.vue` | 文件存在 |
| 拖放目标 | `2px dashed hsl(var(--primary) / 60%)`，`outline-offset: -2px` | `vars.css:10-11` |

### 2.8 透明度 / 模糊

| 项 | 值 | 出处 |
| --- | --- | --- |
| 全局模糊基数 | `--backdrop-filter-blur: 32px` | `tokens.css:5` |
| 对话框遮罩模糊 | `blur(var(--sigma-dialog-overlay-backdrop-blur, 8px))` | `src/components/ui/dialog/dialog-content.vue:50` |
| Toast 卡片模糊 | `blur(24px)`，过渡 `backdrop-filter 160ms ease, background-color 160ms ease` | `src/components/ui/toaster/toast-card.vue:21`、`:25` |
| 拖拽浮层模糊 | `blur(12px)` | `src/modules/navigator/components/file-browser/file-browser-drag-overlay.vue:70`、`file-browser-inbound-drag-overlay.vue:85` |
| 扩展详情模糊 | `blur(20px)` | `src/modules/extensions/components/extension-detail.vue:1176`、`:1369`、`extension-detail-controls.vue:349` |
| 扩展管理器模糊 | `blur(24px)` | `src/modules/extensions/components/extensions-manager.vue:762` |
| 标签拖拽模糊 | `blur(24px)` | `src/modules/tab-bar/tab-draggable/tab-draggable.vue:89` |
| Dashboard 模糊 | `blur(10px)` | `src/modules/dashboard/pages/dashboard.vue:1289` |
| 背景管理器模糊 | `blur(8px)` | `src/components/ui/background-manager/background-manager-dialog.vue:532` |
| 更新日志模糊 | `blur(2px)` | `src/modules/changelog/components/changelog-dialog.vue:820` |
| 渐进模糊 | `blur(var(--progressive-blur-amount, 0))` + `mask-image: linear-gradient(...)` | `src/styles/main.css:91-106`；组件 `src/components/ui/progressive-blur/progressive-blur.vue` |
| 横向滚动渐隐 | `mask-image: linear-gradient(to right, transparent …, black …, transparent 100%)` | `src/styles/main.css:65-83` |
| 全局视觉滤镜 | `body { filter: brightness(calc(var(--sigma-visual-filter-brightness,100)*1%)) contrast(…) }`；图片反向补偿 | `src/styles/main.css:31-43` |
| 融合（infusion）滤镜 | `blur(var(--infusion-blur)) contrast(…) brightness(…)` | `src/styles/main.css:45-51`；组件 `src/components/ui/infusion/infusion.vue` |

**`backdrop-filter` 使用总量：37 处**（`src/**/*.vue` + `src/styles/*.css` 全量 grep）。分布：浮层家族（popover / dropdown / context-menu / select / combobox / tooltip）统一走 `blur(var(--backdrop-filter-blur))`；其余为固定值。

### 2.9 动效时长与缓动

| 动效 | 时长 / 缓动 | 出处 |
| --- | --- | --- |
| hover 进入 | `0s`（瞬时） | `vars.css:5` |
| hover 离开 | `0.15s ease-out` | `vars.css:6-7` |
| 目录行过渡 | `all 0.3s ease-in-out` | `vars.css:60` |
| 淡入 | `sigma-ui-fade-in`，`0.5s ease` | `main.css:109-117`、`:204-208` |
| 淡入（慢） | `1s ease` | `main.css:210-214` |
| 淡入+缩放 | `scale(0.95) → 1` | `main.css:129-139` |
| 旋转 | `sigma-ui-spin 1s linear infinite` | `main.css:153-161`、`:216-218` |
| Vue 过渡（fade-slide-top） | `all 0.3s ease`，进入态 `blur(4px) + translateY(8px)` | `main.css:221-231` |
| 折叠展开 | `height: 0 → var(--reka-collapsible-content-height)` | `main.css:163-181` |
| 骨架屏脉冲 | `sigma-ui-skeleton-pulse 2s cubic-bezier(0.4, 0, 0.6, 1)` | `main.css:235-241` |
| 主题切换 | View Transition `500ms ease-in-out` | `use-theme.ts:25`、`:129-133` |
| Toast 过渡 | `160ms ease`（blur + background-color） | `toast-card.vue:25` |
| 拖放 / 拖拽过渡 | 源码中未统一定义（各组件就地写） | — |
| 设置项入场错峰 | `src/utils/stagger-animation.ts`、`src/utils/settings-item-stagger.ts` | 文件存在 |

### 2.10 z-index 层级顺序

| 值 | 用途 | 出处 |
| --- | --- | --- |
| `0` | 侧栏内部基础层 | `src/modules/nav-sidebar/nav-sidebar.vue:1191` |
| `1` | 侧栏内部子层 / 扩展嵌入页 / 工具栏第 2 层 | `nav-sidebar.vue:1219`、`:1234`、`:1255`、`:1267`；`src/layouts/window/app.vue:114`；`window-toolbar.vue:309` |
| `4` | 工具栏动作层 | `window-toolbar.vue:328` |
| `6` | 工具栏第三层 | `window-toolbar.vue:352` |
| `10` | 侧栏整体 / 工具栏整体 | `nav-sidebar.vue:1166`；`window-toolbar.vue:296` |
| `60` | Toaster | `src/components/ui/toaster/toaster.vue:31` |
| Radix 浮层族 | 由 `reka-ui` / `@radix-vue` 内部管理，源码中未显式数值 | `src/components/ui/dialog/`、`popover/` 等 |

> Slint 侧需要**显式**建立 z-order 栈（Slint 是按兄弟顺序绘制，没有 z-index 概念）。建议按上表排序实现：基础层 → 面板 → 工具栏 → 浮层 → Toast。

### 2.11 令牌流水线与「Slint 重写该吃什么」

> **引用约定**：本节涉及的 JSON 是机器写出的 DTCG 格式，按「文件路径 + 键路径」引用（如 `docs/brand/tokens/themes/base-light.json` → `themes.base-light.brand-steel`），行号无稳定含义；脚本 / TS / CSS 文件仍用 `文件路径:行号`。

#### 2.11.1 令牌流水线

| 阶段 | 源文件 | 生成脚本 | 产物 | 消费方 | 出处 |
| --- | --- | --- | --- | --- | --- |
| ① 品牌核心（DTCG） | `docs/brand/tokens/core.json` | StyleDictionary 源之一 | **无独立产物**；被各主题以 `{core.*}` 别名引用 | 7 套主题的 `brand` / `brand-steel` / `primary` / `ring` / `font-display` | `scripts/build-tokens.mjs:12`；别名实例 `docs/brand/tokens/themes/base-light.json:345`（`brand`）、`:349`（`brand-steel`） |
| ② 校验契约 | `docs/brand/token-contract.json` | 无（手写） | 无 | `scripts/verify-tokens.mjs:11` 读取 | `docs/brand/token-contract.json:2-137` |
| ③ 基础浅色主题 | `docs/brand/tokens/themes/base-light.json`（81 键 / 74 颜色） | `scripts/build-tokens.mjs:56` | `src/styles/tokens.css` 的 `:root` 块 | 整个 Web 前端 | `scripts/build-tokens.mjs:56`；group `themes.base-light` |
| ④ 基础暗色主题 | `docs/brand/tokens/themes/base-dark.json`（54 键 / 54 颜色） | `scripts/build-tokens.mjs:56` | `src/styles/tokens.css` 的 `.dark` 块 | 同上 | 同上；group `themes.base-dark` |
| ⑤ AFM 主题 ×5 | `docs/brand/tokens/themes/afm-{warm-light,warm-dark,vivid-light,cool-light,soft-light}.json` | `scripts/build-tokens.mjs:60-67`（`TS_MAP`）、`:75-82` | `src/modules/themes/afm-themes.generated.ts` 的 5 个常量 | `src/modules/themes/afm-themes.ts:82`（等 5 处）→ `use-theme.ts:231-235` 写成内联变量 | `scripts/build-tokens.mjs:60-67`、`:82` |
| ⑥ 主题注册表（手写） | `src/modules/themes/afm-themes.ts` | 无 | 无 | `use-theme.ts:216-251` 解析 `themeOption` | `src/modules/themes/afm-themes.ts:63-108` |
| ⑦ 主色调（手写） | `src/modules/themes/accents.ts` | 无 | 无 | **运行时**注入：`use-theme.ts:205-213` → `:77-82` 写 `document.documentElement.style` | `src/modules/themes/accents.ts:53-264`；`src/stores/storage/composables/use-theme.ts:205-213` |
| ⑧ 形状特征层（手写） | `src/styles/afm-themes.css` | 无 | 无 | `<html data-afm-theme="…">` 作用域命中 | `src/styles/afm-themes.css:1-12`；`use-theme.ts:91-102` |
| ⑨ 结构尺寸（手写） | `src/styles/vars.css`（40 条） | 无 | 无 | 全局 | `src/styles/vars.css:1-116`；`verify-tokens.mjs:153-156` 校验其中 12 条锁定尺寸 |
| ⑩ 校验器 | `scripts/verify-tokens.mjs` | — | — | `npm run verify:tokens`，已并入 `npm run check` | `package.json:35`、`:71` |

**关键判定**：`src/styles/tokens.css` 与 `src/modules/themes/afm-themes.generated.ts` **都是生成物**（文件头自带 `DO NOT EDIT`，`src/styles/tokens.css:1`、`src/modules/themes/afm-themes.generated.ts:5`）；而 `src/modules/themes/accents.ts`、`src/styles/afm-themes.css`、`src/styles/vars.css` **是手写源**。

#### 2.11.2 `core.json` 的真源地位

| 项 | 内容 | 出处 |
| --- | --- | --- |
| 只含 4 个令牌 | `core.brand`（color，hsl `200 16.9% 45.3%`）、`core.radius`（dimension，`0.5rem`）、`core.serif`（fontFamily 衬线链）、`core.sans`（fontFamily 无衬线链） | `docs/brand/tokens/core.json:3`、`:14`、`:21`、`:25` |
| `core.brand` 的别名引用 | `base-light`：`brand` + `brand-steel` + `family-info` + `family-extension` + `family-search`；`base-dark`：`brand-steel`；`afm-warm-light`：`brand` + `brand-steel` + `primary`；`afm-warm-dark`：`brand-steel`；`afm-vivid-light`：`brand` + `brand-steel`；`afm-cool-light`：`primary` + `ring` + `brand` + `brand-steel` + `tab-indicator`；`afm-soft-light`：`brand-steel` | `base-light.json:345`、`:349`；`base-dark.json:269`；`afm-warm-light.json:280`、`:284`；`afm-warm-dark.json:301`；`afm-vivid-light.json:273`、`:277`；`afm-cool-light.json:273`、`:277`；`afm-soft-light.json:298` |
| `core.serif` / `core.sans` → `font-display` | 暖纸浅色 / 暖纸暗色用 `core.serif`；柔光通透 / 跃动活力 / 冷冽用 `core.sans` | `afm-warm-light.json:538`、`afm-warm-dark.json:569`、`afm-soft-light.json:566`、`afm-vivid-light.json:531`、`afm-cool-light.json:524` |
| `base-light.font-display` 是内联字面量 | 与 `core.sans` 内容一致，仅 `Roboto` / `roboto` 大小写不同 | `base-light.json:441`；`core.json:27` |
| `core.radius` 未被别名引用 | `base-light.radius` 是内联 `0.5rem` | `base-light.json:33` |
| 别名不许就地展开（强制条款） | gate 6 要求 7 套主题的 `brand-steel` 必须是 `$value: "{core.brand}"`，**不许内联字面量** | `scripts/verify-tokens.mjs:157-169` |
| 生成时别名已解析 | 5 套 AFM 主题的 `--brand-steel` 全部是 `'200 16.9% 45.3%'` | `src/modules/themes/afm-themes.generated.ts:36`、`:124`、`:212`、`:303`、`:391` |

#### 2.11.3 生成物 vs 真源边界

| 文件 | 性质 | 能不能手改 | 改完必须跑 |
| --- | --- | --- | --- |
| `docs/brand/tokens/core.json` | **真源** | 能（改完要同步引用方） | `npm run verify:tokens` |
| `docs/brand/tokens/themes/*.json` | **真源** | 能 | `npm run tokens`（= `scripts/build-tokens.mjs`，`package.json:70`）→ `npm run verify:tokens` |
| `docs/brand/token-contract.json` | **真源（校验契约）** | 能 | `npm run verify:tokens` |
| `src/styles/tokens.css` | **生成物** | 不能 | `npm run tokens` |
| `src/modules/themes/afm-themes.generated.ts` | **生成物** | 不能 | `npm run tokens` |
| `src/modules/themes/accents.ts` | 手写源 | 能 | `npm run check`（含 `src/modules/themes/__tests__/accents.test.ts`，断言见 `accents.ts:21`） |
| `src/styles/afm-themes.css` | 手写源 | 能 | `npm run check` |
| `src/styles/vars.css` | 手写源 | 能 | `npm run check`（gate 5 校验 12 条 `lockedSizes`） |

#### 2.11.4 结论：Slint 重写该吃什么

**结论**：Slint 端的主题表应当**以 `docs/brand/tokens/**/*.json`（DTCG）+ `docs/brand/token-contract.json` 为输入自动生成**，而不是照抄 `src/styles/tokens.css` 里生成出来的 CSS 变量文本。

| # | 理由 | 依据 |
| --- | --- | --- |
| 1 | **单一真源**：`core.json` 的 `core.brand` 通过别名驱动全部 7 套主题的品牌色；照抄 CSS 等于把别名**就地展开**并在 Slint 端复制一份品牌色，破坏这条约束 | `scripts/verify-tokens.mjs:157-169` |
| 2 | **可校验**：已有 6 道 gate（再生字节比对 / 裸 HSL + alpha 白名单 / 暗色继承豁免 / 对比度 / 尺寸锁定 / 别名约束），可直接移植成「Slint 主题表 vs DTCG 源」的逐值校验 | `scripts/verify-tokens.mjs:34-169` |
| 3 | **可自动生成**：DTCG → CSS 与 DTCG → Slint 是同构的两条输出边，生成器骨架可复用 | `scripts/build-tokens.mjs:11-15`、`:60-82` |
| 4 | **CSS 方言不可直接编译**：CSS 侧的 `hsl(var(--x) / N%)` 二次加 alpha、`rem` 单位、`--` 前缀名都不是 Slint 属性；照抄等于重写一遍 CSS 解析器 | `src/modules/themes/afm-themes.ts:20-22`；`src/styles/vars.css:6`、`:83` |

落地建议（4 步）：

| 步 | 动作 | 落点 |
| --- | --- | --- |
| 1 | 新增 `scripts/build-slint-tokens.mjs`：读 `docs/brand/tokens/**/*.json`，输出 `src-tauri/ui/theme.slint` + 一份 Rust 常量表（命名去掉 `--` 前缀，与 §2 的令牌名一一对应） | 与 `scripts/build-tokens.mjs` 同风格 |
| 2 | 新增校验：把 `verify-tokens.mjs` 的 gate 2/3/4/6 移植成「Slint 主题表 vs DTCG 源」逐值比对，并入 `npm run check` | `package.json:35` 已有同类挂点 |
| 3 | `vars.css` 的 40 条结构尺寸令牌与 `token-contract.json` 的 12 条 `lockedSizes` 作为**硬约束**移植 | `docs/brand/token-contract.json:124-137` |
| 4 | accent 走**运行时**（对应 `use-theme.ts:205-213` 的内联注入），**不**并入编译期主题表；「先主题、后 accent」的覆盖顺序必须保留 | `src/modules/themes/accents.ts:278-286`；`use-theme.ts:253-259` |

#### 2.11.5 主题文件清单

| 文件 | 主题 id | 总键数 | 颜色键数 | 生成常量 | 用途 | 出处 |
| --- | --- | --- | --- | --- | --- | --- |
| `docs/brand/tokens/themes/base-light.json` | `base-light` | 81 | 74 | （直接写 `:root`） | 经典浅色主题 | group `themes.base-light`；`scripts/build-tokens.mjs:56` |
| `docs/brand/tokens/themes/base-dark.json` | `base-dark` | 54 | 54 | （直接写 `.dark`） | 经典暗色主题 | group `themes.base-dark`；`scripts/build-tokens.mjs:56` |
| `docs/brand/tokens/themes/afm-warm-light.json` | `afm-warm-light` | 85 | 80 | `AFM_WARM_LIGHT_VARIABLES` | AFM 暖纸浅色 | group `themes.afm-warm-light`；`scripts/build-tokens.mjs:61` |
| `docs/brand/tokens/themes/afm-warm-dark.json` | `afm-warm-dark` | 85 | 80 | `AFM_WARM_DARK_VARIABLES` | AFM 暖纸暗色 | group `themes.afm-warm-dark`；`scripts/build-tokens.mjs:62` |
| `docs/brand/tokens/themes/afm-vivid-light.json` | `afm-vivid-light` | 88 | 83 | `AFM_VIVID_LIGHT_VARIABLES` | AFM 跃动活力（键数最多的一套，含 `--vivid-cycle-*` 三色循环） | group `themes.afm-vivid-light`；`scripts/build-tokens.mjs:63`；`src/styles/afm-themes.css:107-115` |
| `docs/brand/tokens/themes/afm-cool-light.json` | `afm-cool-light` | 85 | 80 | `AFM_COOL_LIGHT_VARIABLES` | AFM 冷冽浅色 | group `themes.afm-cool-light`；`scripts/build-tokens.mjs:64` |
| `docs/brand/tokens/themes/afm-soft-light.json` | `afm-soft-light` | 85 | 80 | `AFM_SOFT_LIGHT_VARIABLES` | AFM 柔光通透（第 5 套，2026-12-22 新增） | group `themes.afm-soft-light`；`scripts/build-tokens.mjs:65-66` |

> 颜色键数口径：按 DTCG `$type === 'color'` 统计，依据 `scripts/verify-tokens.mjs:46-53`；同源注释见 `scripts/verify-tokens.mjs:48`（base-light 74 / base-dark 54 / AFM 80，afm-vivid-light 83）。

#### 2.11.6 令牌侧的逐值校验办法（哪些差异允许、哪些不允许）

§1.2 已把「必须一致 / 允许近似」的口径定死。**令牌层是「必须一致」里最硬的一档**：判定办法是拿 `docs/brand/tokens/themes/*.json` 的 DTCG 源值，对 Slint 端主题表做**逐值（Δ=0）比对**，而不是拿 CSS 文本比对。

| # | 判据 | 规则 | 依据（可移植的 gate） |
| --- | --- | --- | --- |
| ① | **值逐字相同** | HSL 三元组字符串与 DTCG 源**完全一致**（Δ=0），不接受"近似色" | `scripts/verify-tokens.mjs:34-44`（gate 1 字节级再生比对） |
| ② | **命名一一对应** | 令牌名去掉 `--` 前缀后与 Slint 属性名相同，不做重命名 | 附录 B |
| ③ | **裸 HSL + alpha 白名单** | 颜色值必须是裸 `H S% L%`；带 alpha 只允许白名单内令牌：浅色主题**无**、base-dark 允许 `--popover` / `--input` / `--card`、AFM 允许 `--popover` / `--input` | `scripts/verify-tokens.mjs:45-65`（gate 2）；`docs/brand/token-contract.json:52-61` |
| ④ | **暗色继承豁免名单** | base-dark **刻意**不覆盖的 20 个令牌是已知缺口，Slint 端必须**同样不覆盖**（补齐即构成视觉差异） | `scripts/verify-tokens.mjs:78-82`（gate 3）；`docs/brand/token-contract.json:62-83` |
| ⑤ | **对比度门槛** | AFM 主题硬失败：正文 ≥ 4.5:1、图标 ≥ 3:1；base 主题只报告不失败 | `scripts/verify-tokens.mjs:83-152`（gate 4）；`docs/brand/token-contract.json:84-123` |
| ⑥ | **尺寸锁定** | 12 条 `lockedSizes` 逐字比对，不允许 Slint 端"顺手优化" | `scripts/verify-tokens.mjs:153-156`（gate 5）；`docs/brand/token-contract.json:124-137` |
| ⑦ | **品牌色单一来源** | Slint 端也必须只有一个「品牌色」来源（对应 `core.brand`），不得在多个主题里各自内联 | `scripts/verify-tokens.mjs:157-169`（gate 6） |

> **一句话判定法**：**令牌层不允许任何"近似"** —— §1.2 允许的毛玻璃近似、阴影近似、抗锯齿差异都发生在**令牌之外**（渲染 / 合成阶段），不进本节逐值校验；本节只管「同一个令牌在两端是不是同一个值」。

---

## 3. 界面清单

### 3.1 路由表

| 路径 | 路由 name | 中文名 | 用途 | 布局 | 出处 |
| --- | --- | --- | --- | --- | --- |
| `/navigator` | `navigator` | 导航器 | 文件浏览器主界面 | `default` | `src/router/routes.ts:59-64`；中文名 `src/localization/messages/ch.json:24` |
| `/dashboard` | `dashboard` | 快速访问 | 收藏夹 / 快捷入口管理 | `default` | `routes.ts:65-70`；`ch.json:25` |
| `/settings` | `settings` | 设置 | 全局设置（6 大分类） | `default` | `routes.ts:71-76`；`ch.json:27` |
| `/home` | `home` | 主页 | 磁盘/用户目录总览（**已从导航轨摘掉**，路由仍保留：老书签、深链、快捷键可达） | `home` | `routes.ts:14-22`；摘除理由 `routes.ts:14-17` |
| `/quick-view` | `quick-view` | 快速查看 | 单文件/目录预览独立窗口 | `quick-view` | `routes.ts:24-29` |
| `/print-view` | `print-view` | 打印预览 | 打印排版预览 | `quick-view` | `routes.ts:31-36` |
| `/extension/:fullPageId` | `extension-page` | 扩展全屏页 | 扩展提供的整页 UI（iframe 嵌入） | `default`（`keepAlive`） | `routes.ts:38-43` |
| `/extensions` | `extensions` | 扩展功能 | **重定向**到设置页「拓展功能」分类（旧地址兼容） | — | `routes.ts:52-56`；合并说明 `routes.ts:45-51` |

**导航轨数据源**：`routes` 数组同时是侧边栏数据源（`stores/runtime/app.ts` 的 `pages` 逐项映射它），所以侧栏只有 **3 个入口**（导航器 / 快速访问 / 设置），主页必须从数组里摘掉而不是加隐藏标记（`routes.ts:14-17`）。

**导航图标**：来自 `@lucide/vue`，在 `routes` 数组里以组件形式声明（`routes.ts:58-77`）：`FolderClosedIcon`（导航器）、`BookmarkIcon`（快速访问）、`SettingsIcon`（设置）。

### 3.2 每屏区域构成

| 屏 | 区域数 | 区域清单（自上而下 / 从左到右） | 出处 |
| --- | --- | --- | --- |
| 应用外壳（所有屏共用） | 7 | ① Infusion 融合层 ② Toaster ③ ChangelogDialog ④ ExtensionDialog ⑤ CommandPalette ⑥ ExtensionModalsContainer ⑦ TooltipProvider(包裹 NavSidebar + 主区) | `src/layouts/window/app.vue:33-75` |
| 应用外壳主区 | 4 | ① WindowToolbar ② 扩展嵌入页（iframe，absolute 覆盖）③ RouterView 包装层 ④ 路由组件 | `app.vue:41-73` |
| 导航器 `/navigator` | 12 | ① `navigator-page` ② `__main` ③ `__compact-header` ④ `__main-resizable` ⑤ `__panes-wrapper` ⑥ `__tree-and-panes` ⑦ `__folder-tree-panel` / `__folder-tree` ⑧ `__panes-section` ⑨ `__panes-container` ⑩ `__panes`（单栏/双栏/三栏 `__pane`） ⑪ `__search-panel` ⑫ `__info-panel-handle` + `__info-panel-slide` | `src/modules/navigator/pages/navigator.vue:1849-2180` |
| 快速访问 `/dashboard` | — | Hero 区 + 分类分组（`dashboard-category-section-header` / `dashboard-tag-section-header`）+ 收藏卡（`entry-card`）+ 标签（`entry-card-tags`）+ 动作条（`dashboard-action-bar`）+ 排序控件 + 空态 + 多个对话框 | `src/modules/dashboard/pages/dashboard.vue`；组件目录 `src/modules/dashboard/components/` |
| 设置 `/settings` | 6 | ① 头（`ui/header.vue`）② 分类导航（`ui/nav.vue` / `nav-item.vue`）③ 搜索（`ui/search.vue`）④ 内容（`ui/content.vue` / `view.vue`）⑤ 动作区（`ui/actions.vue`）⑥ 条目（`ui/item.vue`） | `src/modules/settings/ui/` |
| 主页 `/home` | — | 横幅（`home-banner`）+ 磁盘区（`drives-section` / `drive-card`）+ 用户目录区（`user-directories-section` / `user-directory-card`）+ 远程区（`remote-entries-section`）+ 挂载对话框 + 进度指示器 | `src/modules/home/` |
| 快速查看 `/quick-view` | — | 独立窗口布局 `src/layouts/window/quick-view.vue`（250 B，内容在页面内） | 文件存在 |
| 打印预览 `/print-view` | — | 独立窗口布局 `quick-view` | `routes.ts:31-36` |
| 扩展全屏页 | — | iframe 容器 + `extension-embed` | `app.vue:44-59` |

### 3.3 通用页面容器（`default` 布局）

| 区域 | 说明 | 出处 |
| --- | --- | --- |
| `page-layout` | `ScrollArea` 包裹，`height: calc(100vh - var(--window-toolbar-height))`，`user-select: none` | `src/layouts/page/default.vue:31-34`、`:65-72` |
| `page-layout__container` | 最大宽 1200px 居中，内边距 20/40 | `default.vue:35-38`、`:74-84` |
| `page-layout__top` | `prepend` 插槽 + 标题头 | `default.vue:39-58` |
| `page-layout__header` | 标题 + 副标题，间距 8px | `default.vue:91-95` |

---

## 4. 组件目录

### 4.1 统计

| 集合 | .vue 数 | 出处 |
| --- | --- | --- |
| `src/components/ui/**`（通用原语） | 123 | 文件系统统计 |
| `src/components/**`（含 base / dir-entry / sortable-list / drop-target / icons） | 131 | 文件系统统计 |
| `src/modules/*/components/**` | 219 | 文件系统统计 |
| `src/**/*.vue` 合计 | 356（含页面与布局） | 文件系统统计 |

### 4.2 通用原语（`src/components/ui`）按族分组

| 族 | 组件 | 关键 props / variants / slots | 出处 |
| --- | --- | --- | --- |
| 按钮 | `button.vue`、`confirm-button.vue` | variant（default/secondary/outline/ghost/destructive）、size | `src/components/ui/button/button.vue` |
| 输入 | `input.vue`、`number-field/*`（increment/decrement/content） | | `src/components/ui/input/input.vue` |
| 选择 | `select/*`（trigger/value/content/item/group/label/separator/scroll-up/scroll-down） | | `src/components/ui/select/` |
| 组合框 | `combobox/*`（7 个子件）+ `src/components/base/combobox.vue` | | `src/components/ui/combobox/` |
| 复选 | `checkbox.vue` | | `src/components/ui/checkbox/checkbox.vue` |
| 开关 | `switch.vue` | 底色走 `--switch-checked-background`（`tokens.css:69`/`:139`） | `src/components/ui/switch/switch.vue` |
| 滑块 | `slider.vue` | | `src/components/ui/slider/slider.vue` |
| 标签页 | `tabs/*`（list/trigger/content） | | `src/components/ui/tabs/` |
| 折叠 | `collapsible/*`（trigger/content） | 动画变量 `--reka-collapsible-content-height`（`main.css:169`） | `src/components/ui/collapsible/` |
| 对话框 | `dialog/*`（9 个子件：content/title/description/header/footer/close/scroll-content/trigger） | 遮罩模糊 `--sigma-dialog-overlay-backdrop-blur`（`dialog-content.vue:50`） | `src/components/ui/dialog/` |
| 抽屉 | `drawer/*`（7 个子件） | | `src/components/ui/drawer/` |
| 浮层 | `popover/*`（trigger/content） | `blur(var(--backdrop-filter-blur))`（`popover-content.vue:68`） | `src/components/ui/popover/` |
| 下拉菜单 | `dropdown-menu/*`（12 个子件，含 sub-content） | `blur(...)`（`dropdown-menu-content.vue:68`、`:47`） | `src/components/ui/dropdown-menu/` |
| 右键菜单 | `context-menu/*`（10 个子件） | `blur(...)`（`context-menu-content.vue:45`、`:50`） | `src/components/ui/context-menu/` |
| 命令面板 | `command/*`（10 个子件） | | `src/components/ui/command/` |
| 提示 | `tooltip/*`（provider/trigger/content） | `blur(...)`（`tooltip-content.vue:45`）；延迟由 `userSettings.tooltipDelayMs` 驱动（`app.vue:39`） | `src/components/ui/tooltip/` |
| 卡片 | `card/*`（6 个子件） | | `src/components/ui/card/` |
| 提示条 | `alert.vue` | | `src/components/ui/alert/alert.vue` |
| 空态 | `empty-state.vue` | | `src/components/ui/empty-state/empty-state.vue` |
| 骨架屏 | `skeleton.vue` | 脉冲动画 `main.css:235-241` | `src/components/ui/skeleton/skeleton.vue` |
| 进度 | `toast-progress.vue`、`src/modules/home/components/indicators/{circular-progress,linear-bar,edge-indicator}.vue` | | 文件存在 |
| 标签选择 | `tag-selector.vue`、`tag-overflow-list.vue` | | `src/components/ui/tag-selector/` |
| 分面过滤 | `faceted-filter.vue` | | `src/components/ui/faceted-filter/faceted-filter.vue` |
| 可拖拽布局 | `resizable/*`（panel-group/handle） | | `src/components/ui/resizable/` |
| 滚动区 | `scroll-area/*`（scroll-area/scroll-bar） | 自定义滚动条配色见 §2.1.4 | `src/components/ui/scroll-area/` |
| 渐隐模糊 | `progressive-blur.vue` | `src/components/ui/progressive-blur/progressive-blur.vue` |
| 融合背景 | `infusion.vue`、`infusion-wrapper.vue` | 滤镜见 `main.css:45-51` | `src/components/ui/infusion/` |
| 分隔线 | `separator.vue` | | `src/components/ui/separator/separator.vue` |
| Toast | `toaster.vue`、`toast-card.vue`、`toast-header.vue`、`toast-progress.vue`、`toast-static.vue` | 基于 `vue-sonner`（`src/components/ui/toaster/app-toast.ts:13`） | `src/components/ui/toaster/` |
| 日期悬浮 | `date-hover-display.vue` | | `src/components/ui/date-hover-display/date-hover-display.vue` |
| 排序列表 | `sortable-list.vue` + `sortable-geometry.ts` | | `src/components/sortable-list/` |
| 拖放目标卡 | `drop-target-card.vue` | | `src/components/drop-target-card/` |

### 4.3 「必须 1:1 还原」的骨架组件（≤10 条）

判定标准：视觉承载面积最大 / 用户每天都要看 / 尺寸令牌直接决定布局密度。

| # | 组件 | 路径 | 为什么必须 1:1 | 关键尺寸/状态 |
| --- | --- | --- | --- | --- |
| 1 | **应用外壳** | `src/layouts/window/app.vue` | 决定全窗口分栏比例与浮层层级 | `app.vue:80-98`；`--window-toolbar-height: 48px` |
| 2 | **左侧导航轨（NavSidebar）** | `src/modules/nav-sidebar/nav-sidebar.vue` | 42px 宽的图标轨，含 header / items / spacer / footer 四段 + 悬停浮出面板 | `nav-sidebar.vue:775-1073`；`--nav-sidebar-width: 42px` |
| 3 | **标题栏（WindowToolbar）** | `src/modules/window-toolbar/window-toolbar.vue` | 48px 高，含渐进模糊背景 + 动作层 + 三层 teleport 目标 | `window-toolbar.vue:217-241` |
| 4 | **导航器页骨架（NavigatorPage）** | `src/modules/navigator/pages/navigator.vue` | 树 / 分栏 / 搜索面板 / 信息面板四向可拖拽布局 | `navigator.vue:1849-2180`；`--info-panel-width: 280px` |
| 5 | **文件列表视图（ListView）** | `src/modules/navigator/components/file-browser/file-browser-list-view.vue` | 行高四档 48/64/80/96 是全应用密度基准 | `file-browser-thumbnail-sizes.ts:112-157` |
| 6 | **文件网格视图与卡片** | `file-browser-grid-view.vue`、`file-browser-grid-card.vue` | 网格卡高四档 120/180/240/300 + 最小列宽 170/225/300/420 | 同上；`file-browser-grid-card.vue:413`（`--icon-full` 变体） |
| 7 | **目录树（TreeView）** | `file-browser-tree-view.vue` | 左侧树 + 展开/折叠指示 + 拖放 | `src/modules/navigator/components/file-browser/file-browser-tree-view.vue` |
| 8 | **面包屑 / 地址栏** | `file-browser-address-bar.vue` + `address-bar-editor-dialog.vue` | 路径编辑与建议列表是导航器高频交互 | `file-browser-address-bar.vue`；`address-bar-editor-dialog.vue:1520` |
| 9 | **状态栏（StatusBar）** | `file-browser-status-bar.vue` | 底部信息条，含计数/选择/操作区 | `src/modules/navigator/components/file-browser/file-browser-status-bar.vue` |
| 10 | **Toast / 模态框 / 右键菜单** | `src/components/ui/toaster/`、`dialog/`、`context-menu/` | 全局反馈通道（浮层族 + Toast） | `toaster.vue:31`（z-index 60）；`dialog-content.vue:50`；`context-menu-content.vue:45` |

> 工具栏族（`file-browser-toolbar.vue` + `navigator-toolbar-actions.vue` + `file-browser-toolbar-nav-buttons.vue`）与标签栏（`src/modules/tab-bar/tab-bar.vue`）同样是高频骨架，但因组件数量多、组合方式可变，列在 §4.2 与 §7 描述，**不在本 10 条硬清单内**。

---

## 5. 图标与资源

### 5.1 图标体系

| 项 | 结论 | 出处 |
| --- | --- | --- |
| 图标库 | **@lucide/vue**（Vue 组件版，内联 SVG，24×24 viewBox，`fill="none"`） | `src/utils/lucide-icons.ts:24-28`（`import.meta.glob` 扫描 `node_modules/@lucide/vue/dist/esm/icons/*.mjs`）；`routes.ts:6`（`import { FolderClosedIcon … } from '@lucide/vue'`） |
| 加载方式 | 异步组件 + 动态 import，加载占位先渲染一个 `visibility: hidden` 的 24×24 空 SVG（默认 size 24） | `src/utils/lucide-icons.ts:61-86` |
| 命名别名 | 每个图标注册 kebab / Pascal / 小写三种别名 | `src/utils/lucide-icons.ts:45-56` |
| 描边色 | 走 `--icon-stroke` 令牌（AFM 主题下目录图标用低饱和绿、文件图标走浅米灰） | `src/styles/afm-themes.css:560-583`；令牌 `tokens.css:62` |
| 内联自绘图标 | 少数例外：`src/components/icons/github-icon.vue`、`ubuntu-wsl-icon.vue` | 文件存在 |
| 导航轨图标 | `FolderClosedIcon` / `BookmarkIcon` / `SettingsIcon` | `routes.ts:62`、`:68`、`:74` |

**图标尺寸档**（源码未统一成变量，实测档位）：

| 场景 | 尺寸 | 出处 |
| --- | --- | --- |
| 文件列表行内文件图标 | 19px | `file-browser-thumbnail-sizes.ts:99`（说明行内只剩 19px 文件图标） |
| 网格非媒体文件卡图标 | 24px（`GRID_FILE_ENTRY_ICON_PX`） | `file-browser-thumbnail-sizes.ts:82` |
| 网格目录卡图标 | 24px | `file-browser-thumbnail-sizes.ts:75` |
| 网格卡完整图标（`--icon-full` 变体） | 48px（+ 8px 外边距） | `file-browser-thumbnail-sizes.ts:70-71` |
| Lucide 默认 | 24×24 | `src/utils/lucide-icons.ts:64` |

> ⚠️ 本机实测记录（`AGENTS.md` §2）：全局搜索结果行内的图标稳定为 **28×28**，面板其它图标为 19×19 / 25×25；靠尺寸挑行是可靠做法。Slint 侧需要保留这套「按尺寸区分语义」的约定。

### 5.2 位图与媒体资源

| 目录 | 内容 | 出处 |
| --- | --- | --- |
| `src/assets/icons/` | `logo-1024x1024.png` / `-dark.png`、`logo-32x32.png` / `-dark.png`、`logo-copying-32x32.png`、`FluxFile图标.png`（589 KB）、`FluxFile图标.psd`（10.3 MB） | 文件系统统计 |
| `src/assets/images/` | `wechat-qrcode.jpg`（41.6 KB） | 文件系统统计 |
| `src/assets/media/dashboard/` | `dashboard-top-bg.jpg`、`dashboard-top-bg-warm.jpg` | 文件系统统计 |
| `src/assets/media/default-background/` | `Exile by Aleksey Hoffman.jpg`（1.05 MB，默认主页背景） | 文件系统统计 |
| `src/assets/media/source-backgrounds/` | 17 张壁纸 + 2 个 mp4（`Drone Footage…mp4` 5.6 MB、`Slum…mp4` 4.7 MB、`Starry Sky…mp4` 6.4 MB） | 文件系统统计 |
| `src/assets/media/source-backgrounds-previews/` | 上述壁画的低分辨率预览（5.5 KB–41 KB） | 文件系统统计 |

> **资源体积警示**：`src/assets/media/` 合计约 **21 MB**（含 3 个 mp4 约 16.7 MB）。100 MB 内存预算下，Slint 重写必须走「按需解码 + 磁盘缓存」而不是全量内嵌（现有 Vue 版靠 `src-tauri` 侧缩略图缓存）。这是**内存**约束，不是视觉约束，但会影响 §1.3 验收时的背景图表现。

### 5.3 字体加载方式

| 项 | 现状 | 出处 |
| --- | --- | --- |
| Web 前端 | **不内嵌字体文件**，全部用系统字体族（`--font-display` / `--font-mono` / 用户设置 `defaultFontFamily`） | `tokens.css:8`、`:47`；`preflight.css:28-39`；`src/layouts/window/app.vue:31` |
| `@font-face` | **源码中未定义任何 `@font-face`**（全仓 grep 无命中） | — |
| msyh.ttc | 出现在 **Slint 胖原型**里：`unstable-fontique-08` 注册 msyh.ttc（**19,704,352 B / 2 families**），占用内存约 19 MB | `docs/open-items-2026-11-24.md:8` |
| Slint 侧结论 | 字体是**最重的单点**：注册微软雅黑即吃 ~19 MB。100 MB 预算下要么只注册必要 subset，要么走系统字体 | 同上 |

---

## 6. 交互与状态规范

### 6.1 交互状态视觉定义

| 状态 | 视觉定义 | 出处 |
| --- | --- | --- |
| hover | 底色 `--state-hover`；**进入瞬时（0s）、离开 0.15s ease-out** | `tokens.css:53`/`:128`；`vars.css:4-7` |
| selected（选中） | 底色 `--state-selected` | `tokens.css:54`/`:129` |
| active（按下） | 底色 `--state-active` | `tokens.css:55`/`:130` |
| 焦点环 | `--ring` 色 + `--ring-outline-offset: -2px` | `tokens.css:33`/`:109`；`vars.css:61` |
| 按钮 focus | `outline: none`（由组件自行画焦点环） | `src/styles/main.css:10-15` |
| disabled | 源码中**未定义统一 `--disabled` 令牌**；禁用态由各组件 opacity/颜色自行处理 | — |
| loading | 骨架屏（`skeleton.vue` + `sigma-ui-skeleton-pulse 2s cubic-bezier(0.4,0,0.6,1)`）与旋转（`sigma-ui-spin 1s linear infinite`） | `main.css:235-241`、`:216-218` |
| empty | `src/components/ui/empty-state/empty-state.vue`；导航器另有 `file-browser-error.vue`、`file-browser-loading.vue` | 文件存在 |
| error | `file-browser-error.vue`；全局 `src/utils/error-handler.ts` | 文件存在 |
| 拖放目标 | 底 `hsl(var(--primary)/15%)`（弱化 `/8%`）+ `2px dashed hsl(var(--primary)/60%)` 虚线框，`outline-offset: -2px` | `vars.css:8-11` |
| 拖拽浮层 | `blur(12px)` 浮层 + 方向指示 | `file-browser-drag-overlay.vue:70`、`file-browser-inbound-drag-overlay.vue:85` |
| 目录/文件行区隔底 | `--row-dir-bg` / `--row-file-bg` | `tokens.css:67`、`:70` |

### 6.2 焦点与光标

| 项 | 规则 | 出处 |
| --- | --- | --- |
| 按钮光标 | `button:not(:disabled), [role="button"]:not(:disabled) { cursor: pointer }` | `main.css:5-8` |
| 焦点 outline | 按钮 `:focus` / `:focus-visible` 均 `outline: none` | `main.css:10-15` |
| 全局 focus-visible 环 | 源码中**未定义全局 `:focus-visible` 样式**（由组件各自实现） | — |
| 页面不可选中 | `page-layout { user-select: none }` | `src/layouts/page/default.vue:71` |
| 拖拽不抢焦点 | 专门的 `src/utils/drag-no-activate.ts` | 文件存在 |
| **数字行焦点模型** | 原生壳数字行是「草稿 + 显式提交」，焦点与提交语义与 Vue 端**不同** ⇒ 改这块之前先看 §6.8，不要按 Vue 端直觉改 | §6.8 |
| **地址栏草稿语义** | 原生壳地址栏是「就地编辑」，键入未确认的路径必须**回退到当前目录**（不是提交）⇒ 改这块之前先看 §6.9 | §6.9 |
| **地址栏空白点击与气泡层级** | 建议气泡**不再用全窗遮罩盖住页面**；点页面空白处即作废草稿，点行 / 点树项则「关气泡 + 选中目标」一起发生 ⇒ 改这块之前先看 §6.10 | §6.10 |
| **窗口动作按钮与 Vue 端差异** | 气泡打开时标题栏最右的窗口动作按钮（最小化 / 最大化 / 关闭）**仍可点**；Vue 端地址栏没有「草稿」概念，不参与回退语义 ⇒ 改这块之前先看 §6.11 | §6.11 |

### 6.3 键盘快捷键全表（默认键位）

数据源：`src/stores/runtime/shortcuts.ts`（`defaultKeys`）；绑定格式为 `{ ctrl?, alt?, shift?, meta?, key }`（`src/core/actions/shortcut-bindings.ts:25-39`）。

| 动作 id | 默认键位 | 出处 |
| --- | --- | --- |
| `switchToHomePage` | `Alt+1` | `shortcuts.ts:69-75` |
| `switchToNavigatorPage` | `Alt+2` | `shortcuts.ts:78-84` |
| `switchToDashboardPage` | `Alt+3` | `shortcuts.ts:87-93` |
| `switchToSettingsPage` | `Alt+4` | `shortcuts.ts:96-102` |
| `switchToExtensionsPage` | `Alt+5`（旧扩展页，现重定向到设置） | `shortcuts.ts:105-111`；`routes.ts:45-51` |
| `toggleGlobalSearch` | `Ctrl+Shift+F` | `shortcuts.ts:117-123` |
| `toggleFilter` | `Ctrl+F` | `shortcuts.ts:131-136` |
| `reloadCurrentDirectory` | `F5` | `shortcuts.ts:144-148` |
| `toggleSettingsSearch` | `Ctrl+F` | `shortcuts.ts:156-161` |
| `toggleCommandPalette` | `Ctrl+Shift+P` | `shortcuts.ts:169-175` |
| `toggleAddressBar` | `Ctrl+L` | `shortcuts.ts:181-186` |
| `openEntry` | `Ctrl+P` | `shortcuts.ts:194-198` |
| `navigatePageBack` / `navigatePageForward` | **空绑定**（未设默认键） | `shortcuts.ts:218-234` |
| `toggleSplitView` | `Ctrl+S` | `shortcuts.ts:242-247` |
| `createNewFile` | `Ctrl+Shift+M` | `shortcuts.ts:256-261` |
| `createNewDirectory` | `Ctrl+Shift+N` | `shortcuts.ts:271-276` |
| `copyCurrentDirectoryPath` | `Ctrl+Shift+C` | `shortcuts.ts:286-291` |
| `openCopiedPath` | `Ctrl+Shift+V` | `shortcuts.ts:301-306` |
| `copy` | `Ctrl+C` | `shortcuts.ts:316-320` |
| `cut` | `Ctrl+X` | `shortcuts.ts:330-334` |
| `paste` | `Ctrl+V` | `shortcuts.ts:344-348` |
| `selectAll` | `Ctrl+A` | `shortcuts.ts:358-362` |
| `delete` | `Delete` | `shortcuts.ts:372-376` |
| `deletePermanently` | `Shift+Delete` | `shortcuts.ts:385-389` |
| `rename` | `F2` | `shortcuts.ts:399-403` |
| `escape` | `Escape` | `shortcuts.ts:413-417` |
| `quickView` | `Space` | `shortcuts.ts:423-427` |
| `print` | `Ctrl+O` | `shortcuts.ts:437-441` |
| `properties` | `Alt+Enter` | `shortcuts.ts:452-456` |
| `openNewTab` | `Ctrl+T` | `shortcuts.ts:467-471` |
| `duplicateCurrentTab` | `Ctrl+Alt+T` | `shortcuts.ts:481-486` |
| `closeCurrentTab` | `Ctrl+W` | `shortcuts.ts:496-500` |
| `restoreLastClosedTab` | `Ctrl+Shift+T` | `shortcuts.ts:510-515` |
| `switchToNextTab` | `Ctrl+Tab` | `shortcuts.ts:525-529` |
| `switchToPreviousTab` | `Ctrl+Shift+Tab` | `shortcuts.ts:539-544` |
| `openTerminal` | `Alt+T` | `shortcuts.ts:554-558` |
| `openTerminalAdmin` | `Alt+Shift+T` | `shortcuts.ts:568-572` |
| `navigateUp` / `navigateDown` | `ArrowUp` / `ArrowDown` | `shortcuts.ts:583-601` |
| `navigateLeft` / `navigateRight` | `ArrowLeft` / `ArrowRight` | `shortcuts.ts:611-629` |
| `openSelected` | `Enter` | `shortcuts.ts:639-643` |
| `navigateHistoryBack` | `Alt+ArrowLeft` / `MouseButton4` | `shortcuts.ts:653-673` |
| `navigateHistoryForward` | `Alt+ArrowRight` / `MouseButton5` | `shortcuts.ts:683-703` |
| `goUpDirectory` | `Alt+ArrowUp` | `shortcuts.ts:713-717` |
| `switchToLeftPane` / `switchToRightPane` | `Ctrl+ArrowLeft` / `Ctrl+ArrowRight` | `shortcuts.ts:727-745` |
| `uiZoomIncrease` / `uiZoomDecrease` | `Ctrl+=` / `Ctrl+-` | `shortcuts.ts:755-770` |
| `toggleFullscreen` | `F11` | `shortcuts.ts:777-780` |

**用户可自定义**：`shortcuts.ts` 提供 `defaultKeys`，实际绑定存于 `UserShortcuts`，通过 `src/core/actions/shortcut-bindings.ts` 的「action-id 优先、legacy 兜底」迁移机制读取。**Slint 侧必须实现同一套持久化与迁移语义**，否则老用户快捷键全丢。

**快捷键面板来源**：`src/modules/settings/ui/categories/shortcuts/shortcuts.vue`（70.6 KB，完整清单 UI）。

### 6.4 右键菜单

| 项 | 说明 | 出处 |
| --- | --- | --- |
| 通用原语 | `src/components/ui/context-menu/*`（10 子件：trigger/content/group/item/label/separator/shortcut/sub/sub-trigger/sub-content） | `src/components/ui/context-menu/` |
| 目录树右键菜单 | `file-tree-context-menu.vue` | `src/modules/navigator/components/file-browser/file-tree-context-menu.vue` |
| 文件浏览器右键菜单 | `file-browser-context-menu.vue` + `file-browser-context-menu-header.vue` | `src/modules/navigator/components/file-browser/` |
| 菜单动作来源 | `src/core/actions/registry.ts` + `context-menu-adapter.ts`（同一份动作表同时喂给右键菜单与命令面板） | `src/core/actions/` |
| 浮层样式 | `blur(var(--backdrop-filter-blur))` | `context-menu-content.vue:45` |

### 6.5 Toast

| 项 | 值 | 出处 |
| --- | --- | --- |
| 底层库 | `vue-sonner`（`sonnerToast`） | `src/components/ui/toaster/app-toast.ts:13` |
| 自定义 toast 类型 | `ToastStatic`（静态）、`ToastProgress`（带进度），白名单强制 | `app-toast.ts:14-16` |
| 调用形态 | `toast('标题', { description })` 或 `toast({ title, description })` | `app-toast.ts:19-33` |
| 位置 / 层级 | `Toaster` 固定层，`z-index: 60` | `src/components/ui/toaster/toaster.vue:31` |
| 模糊 | 容器 `blur(0)`（`toaster.vue:63`、`:69`），卡片 `blur(24px)` | `toaster.vue:63`、`:69`；`toast-card.vue:21` |
| 过渡 | `160ms ease`（blur + background-color） | `toast-card.vue:25` |

### 6.6 模态框

| 项 | 说明 | 出处 |
| --- | --- | --- |
| 通用原语 | `src/components/ui/dialog/*`（9 子件） | `src/components/ui/dialog/` |
| 遮罩模糊 | `blur(var(--sigma-dialog-overlay-backdrop-blur, 8px))` | `dialog-content.vue:50` |
| 面板本体模糊 | `blur(var(--backdrop-filter-blur))` | `dialog-content.vue:75` |
| 抽屉 | `src/components/ui/drawer/*` | `src/components/ui/drawer/` |
| 对话框实例总数 | 约 20 个业务对话框（重命名、冲突、批量改名、比较同步、挂载、主机密钥信任、远程权限、传输冲突、扩展二进制、扩展详情等） | `src/modules/*/components/*dialog*.vue` |

### 6.7 拖拽

| 项 | 说明 | 出处 |
| --- | --- | --- |
| 拖拽不抢焦点 | `src/utils/drag-no-activate.ts` | 文件存在 |
| 平滑拖拽光标 | `src/utils/smooth-dnd-cursor.ts` | 文件存在 |
| 拖放目标注册 | `src/utils/page-drop-targets.ts` | 文件存在 |
| 拖放浮层组件 | `file-browser-drag-overlay.vue`、`file-browser-inbound-drag-overlay.vue` | `src/modules/navigator/components/file-browser/` |
| 拖放目标卡 | `src/components/drop-target-card/drop-target-card.vue` | 文件存在 |

### 6.8 原生壳数字行的焦点与提交模型（批次 131–136 事实）

> **为什么单独一节**：设置页的数字行是**原生壳与 Vue 端行为唯一已经分叉**的控件 —— 两边的落盘时机、钳制范围、结束动作都不一样。本节把原生壳**已实现并真机验收过**的行为钉死，避免后续按 Vue 端直觉改错（批次 135 发现的缺口就是「键入的值静默不落盘」）。
>
> **口径**：本节描述的是原生壳（Slint 1.16.1）自己的实现事实，出处为 `src-tauri/ui/` 与 `src-tauri/src/native_ui.rs`；它**不是**对 Vue 端的改写要求。

#### 6.8.1 两套模型对照

| 维度 | Vue 端（既有 UI） | 原生壳（Slint） |
| --- | --- | --- |
| 组件 | `number-field`（reka-ui `NumberFieldRoot` 封装） | `NumberStepper`（自绘 `Rectangle` + `FocusScope`） |
| 状态模型 | **输入即存**：没有草稿态，`@update:model-value` 直接写盘 | **草稿 + 显式提交**：值区是 `FocusScope`，键入期间改的是 `draft-value` |
| 落盘时机 | 每次改动写一次盘（每个键击都写） | 一次编辑写一次盘（提交时写一次） |
| 键入期间的显示 | 组件自身的输入框显示 | 显示 `draft-value`，末尾跟一个竖线光标（`number-stepper.slint:282`），提交前不落盘 |
| 结束键入的动作 | **没有**独立的「结束」动作（输入即存） | Enter / Tab 移焦 / 点页面空白 / 点卡片空白 / 翻开关 / 切分类 / 离开设置页 ⇒ **提交**；Escape ⇒ **取消**（回退草稿） |
| 上下限 | 扫描深度只有下限 1、结果上限 10–500、自动重建周期只有下限 15 | 扫描深度 **1–999**、结果上限 **10–500**、自动重建周期 **15–43200**（原生壳多两个上限） |
| 负号 | —— | **不支持**：三个字段最小值都是正数，设计上就是正数域（批次 136 结案） |
| 步进按钮 | 点一下 = 一步 | 点一下 = 一步；**按住 = 连发**（500 ms 后每 150 ms 一步），且**一次按住只落盘一次** |

出处：Vue 端 `src/components/ui/number-field/number-field.vue:7-13`、`src/modules/settings/ui/categories/search/global-search.vue:273-296`、`:880`、`:911-923`、`:938-951`；原生壳 `src-tauri/ui/components/number-stepper.slint:41-43`、`:104-111`、`:129-155`、`:189-194`、`:270-298`、`src-tauri/ui/components/settings-page.slint:855-856`、`:898-899`、`:957-958`、`src-tauri/src/native_ui.rs:1421-1428`。

> ⚠️ **原生壳与 Vue 端共用同一个 `user-settings.json`**（键名相同）。原生壳多出的两个上限（999 / 43200）是原生壳自己加的，Vue 端没有 ⇒ 两端写同一个键时，取值范围并不相同。

#### 6.8.2 原生壳的提交时机总表

| 触发动作 | 行为 | 出处 |
| --- | --- | --- |
| Enter | 提交草稿（钳制后落盘） | `number-stepper.slint:305-308` |
| Tab 移走焦点 | 提交草稿 | `number-stepper.slint:296-298`（`focus-lost`） |
| Escape | **取消**草稿，值不变 | `number-stepper.slint:301-304`、`:182-186` |
| 点步进按钮 | 先提交草稿，再步进 | `number-stepper.slint:115-120` |
| 按住步进按钮 | 草稿先折进值里，随指针走；**释放时落盘一次** | `number-stepper.slint:129-155` |
| 点页面空白处 | 提交草稿 | `settings-page.slint:229-236`（`page-background`） |
| 点卡片空白处 | 提交草稿 | `settings-page.slint:696`、`:713-720`（`card-background`） |
| 翻开关 | **先**提交草稿，再通知宿主 | `settings-page.slint:773-777`、`:813-818` |
| 切分类 | 先提交草稿，再切 | `settings-page.slint:203` |
| 离开设置页 | 提交草稿 | `app-shell.slint:775-778` |

#### 6.8.3 实现约束（改这块代码前必读）

1. **`FocusScope` 没有程序化移焦的 API**：Slint 1.16.1 的 `FocusScope` 只有 `enabled` / `focus-on-click` / `focus-on-tab-navigation` / `has-focus` 四个内建属性 ⇒「点空白处让控件失焦」这条路**不存在**，只能走**显式提交**。不要再去找移焦 API。
2. **提交只有一条路径**：宿主请求提交 → `changed commit-request` → `commit-edit()` → `commit-value()` → `value-changed` 回调 → 宿主写盘。越界钳制、草稿清空、回调发出三件事都发生在这条路径上，**不存在第二套提交逻辑**。
3. **提交请求是空操作**：`commit-edit()` 第一行是 `if (!root.editing) { return; }` ⇒ 没有待定键入时提交请求不会误写盘。**改这段代码时不要把这行去掉**。
4. **跨作用域提交用「页面级计数器 + 属性绑定」**：`settings-page` 的 `commit-request` 计数器自增，三个 `NumberStepper` 绑定同一个计数器（`settings-page.slint:858`、`:901`、`:961`）⇒ 不依赖 Slint 的 id 在嵌套作用域里的可见性，编译风险最低。
5. **已验证可用的 Slint 语法**（均通过编译）：`public function`（宿主可直接调用）、`changed <property>`（对 `in property` 同样触发）、元素块内 `TouchArea`。
6. **两个兜底 `TouchArea` 必须放在各自容器的首位**：页面根下的 `page-background`、搜索卡下的 `card-background` 都是**首个子元素** ⇒ 绘制在最底层，页面上所有控件都在它上面、优先拿到点击，只有真正的空白处才会落到它。放到后面会被控件吃掉点击。
7. **开关要「先提交再通知」**：自动重建索引开关会隐藏「自动重建索引周期」那一行，先提交再隐藏，行消失时键入值已经落盘。

#### 6.8.4 落盘口径（验收用）

- 原生壳写的键在 `NATIVE_SHELL_SETTING_KEYS`（23 键）白名单里，键名与 Vue 端相同（`globalSearch.scanDepth` / `globalSearch.resultLimit` / `globalSearch.autoReindexWhenIdle` …）。
- 一次落盘 = **4 个文件事件**（tmp 创建 / tmp 变更 / 原文件删除 / tmp 改名）⇒ 计数时 4 个事件算 1 次。
- 写盘走 `write_settings_keys()`（`native_ui.rs:1700`）；扫描深度在 Rust 侧还会再过一次 `clamp_scan_depth()`（`native_ui.rs:1437-1439`）。

#### 6.8.5 已结案为「原生壳专属增强」的三条

原生壳数字行比 Vue 端多三项能力：① **按住连发**；② **一次按住一次落盘**；③ **结束键入即提交**（点空白 / 点卡片空白 / 翻开关 / 切分类 / 离开设置页）。

Vue 端数字框是「输入即存」模型、没有草稿态 ⇒ **不打算在 Vue 端补齐**这三项：补齐反而会把「每个键击写一次盘」的落盘量放大。若将来 Vue 端要换成草稿模型，再回头对齐。

### 6.9 原生壳其它可键入控件的提交语义（批次 138 审计结论）

> **为什么单独一节**：批次 137 §10 第 1 项要求「把原生壳设置页其余可键入控件（如果有）纳入同一套提交模型」。本节给出**审计结论**：原生壳**一共只有 3 处可键入控件**，其中设置页**只有数字行一处** ⇒ **不需要扩 `commit-request` 机制**；另外两处（地址栏路径框、路径输入对话框）的键入是**查询型 / 对话框型**，与数字行的「草稿 + 显式提交」不是同一种模型 ⇒ **不应并入**。
>
> **但审计中查出一处真缺陷**：地址栏是**就地编辑**，键入未确认的路径后会一直留在地址栏上、谎称是当前目录，且建议气泡不关闭（Slint 的 `FocusScope` 点空白不会自动失焦，b135/b136 已实证）。本批已修，语义与修法记在 §6.9.3。

#### 6.9.1 原生壳可键入控件清点

审计口径：全仓 grep `TextInput` / `LineEdit` 只命中这三处（原生壳 31 个 `.slint` 文件）。

| 控件 | 位置 | 所在页面 | 键入模型 | 是否落盘 | 本批结论 |
| --- | --- | --- | --- | --- | --- |
| 数字行值区 | `components/number-stepper.slint:270-298` | 设置页 | 草稿 + 显式提交 | 是（`user-settings.json`） | 已纳入 §6.8，**不需要改动** |
| 地址栏路径框 | `components/combobox.slint:90` | 导航器 | 查询型：键入只过滤建议气泡 | 否 | **不并入** §6.8；本批修缺陷（§6.9.3） |
| 路径输入对话框 | `components/modal-dialog.slint:96` | 打开文件夹等 | 对话框型：Enter 提交，取消键作废 | 否（提交即执行动作） | **不并入** §6.8 |

⇒ **批次 137 §10 第 1 项的正面答案：设置页没有其它可键入控件，不需要扩 `commit-request` 机制。**

#### 6.9.2 三种键入模型为什么不能并成一套

| 维度 | 数字行（§6.8） | 地址栏路径框 | 路径输入对话框 |
| --- | --- | --- | --- |
| 键入期间的文本去向 | 草稿属性 `draft-value` | 直接写在地址栏字段上 | 直接写在对话框字段上 |
| 结束键入的动作 | Enter / Tab / 点空白 = 提交；Escape = 取消 | Enter = 导航；Escape = 作废；失焦 = 作废 | Enter = 提交动作；Escape / 取消键 / X / 遮罩 = 取消 |
| 提交的后果 | **写盘**（一次编辑写一次盘） | **导航**（换当前目录） | **执行动作**（打开文件夹等） |
| 取消的后果 | 草稿回退，已提交值不变 | 地址栏恢复当前目录 | 丢弃（每次打开都重新预填） |
| 是否落盘 | 是 | 否 | 否 |
| 未确认文本的归宿 | 提交后落盘 | **必须回退到当前目录**，否则地址栏谎称当前目录 | 取消即丢弃 |

三者共同点只有「结束键入 = 提交 or 作废」；**提交的后果完全不同**（落盘 / 导航 / 执行动作）⇒ 强行并成一套 `commit-request` 会把「导航」和「写盘」混成同一个事件，属过度设计。

#### 6.9.3 本批修掉的缺陷：地址栏草稿悬空

**缺陷现象**：在地址栏键入一条路径（不按回车、不选建议），文本一直留在地址栏上，显示的路径 ≠ 真实当前目录；建议气泡也不关闭。

**语义决定**：失焦 = **作废并回退到当前目录**（等同隐式 Escape，与 Windows 资源管理器地址栏一致），**不是提交** —— 「失焦即导航」会在用户点文件时突然跳走，属数据打断。

| 触发动作 | 修复后行为 | 出处 |
| --- | --- | --- |
| 字段失焦 | 作废：恢复当前目录 | `combobox.slint:104-113`（`changed has-focus`） |
| Escape | 作废：恢复当前目录 | `combobox.slint:122-128`（`FocusScope` 的 `key-pressed`） |
| 单击文件行（选中） | 作废 + 选中该行 | `native_ui.rs:2180-2186`（`on_row_selected`） |
| 双击文件行（打开） | 作废 + 打开 | `native_ui.rs:2164-2170`（`on_entry_activated`） |
| 点目录树项 / 路径打开 | 作废 + 导航 | `native_ui.rs:2151-2157`（`on_path_activated`） |
| 后退 / 前进 / 上一级 | 作废 + 执行动作 | `native_ui.rs:2238-2240`、`:2248-2250`、`:2258-2260` |
| 刷新 / 切视图模式 | 作废 + 执行动作 | `native_ui.rs:2268-2270`、`:2278-2284` |
| 地址栏回车（文本为空 / 目录不存在） | 作废 | `native_ui.rs:2557-2565`、`:2591` |
| 打开路径输入对话框 | 作废 | `native_ui.rs:1138-1139`、`:2962-2963` |
| **建议气泡开着时点窗口别处** | **作废 + 关气泡** | `app-shell.slint:472-489`（全窗遮罩的 `clicked`） |
| 离开导航器页 | 作废 | `app-shell.slint:787-796`（`changed active-page`） |

**唯一真源**：地址栏字段的「正确值」只有 Rust 知道（`state.directory`）⇒ 全部作废动作统一走 `cancel_combo_draft()`（`native_ui.rs:1867-1871`），Slint 侧只负责发信号；`on_combo_cancel` 处理器在 `native_ui.rs:2600-2604`。

#### 6.9.4 实现约束（改这块代码前必读）

1. **不要在 Slint 里拼回退文本**：正确路径由 Rust 持有，Slint 侧只知道「该作废了」⇒ 一律回调给 Rust。
2. **作废是幂等的**：没有草稿时调用 `combo-cancel` 只是把字段重写成当前目录，肉眼无变化 ⇒ 可以在多个点击点无条件调用，不必先判断「有没有草稿」。
3. **遮罩会吞掉点击**：建议气泡打开时窗口上有一层全窗 `TouchArea` 遮罩（`app-shell.slint:462-489`）⇒ **点文件行的点击到不了行**（`row-selected` 根本不触发）。所以遮罩自己的 `clicked` 里必须显式发一次作废，否则草稿会悬空。
4. **Escape 必须由 `FocusScope` 收**：`TextInput` 不处理 Escape ⇒ 键入区包一层 `FocusScope` 才能收到（`combobox.slint:84-129`）；该 scope 自身不抢焦点（`focus-on-click` 默认 false），TextInput 仍是焦点持有者。
5. **不要用 `changed open` 判断「气泡被关闭」**：Rust 侧 `on_combo_text_changed`（`native_ui.rs:2530-2541`）每次键入都会重设 `combo_menu_visible`，`has_items` 抖动会让 `open` 反复开关 ⇒ 用它判断会在用户键入途中误触发回退，把正在输入的文本清掉。
6. **「点空白」不会自动失焦**：`FocusScope` 点空白不自动失焦（b135/b136 已实证）⇒ 地址栏的失焦回退只在**焦点真的离开字段**时发生。

#### 6.9.5 批次 138 留下的两个缺口

| 缺口 | 批次 138 的现象 | 批次 139 的结论 |
| --- | --- | --- |
| 点真空白处不回退 | 键入未确认路径后，点文件列表末行以下 / 右侧信息面板空白处，地址栏仍显示草稿 | **已闭合**：页面自己接管空白点击，见 §6.10 |
| 遮罩打开时点树 / 点行无效 | 建议气泡开着时，点目录树或文件行**没有反应**（只有关气泡的效果） | **已闭合**：气泡的遮罩不再覆盖页面，见 §6.10 |

### 6.10 原生壳地址栏的空白点击与气泡层级（批次 139 事实）

> **为什么单独一节**：批次 138 留下两个缺口 —— 「点真空白处不回退」与「气泡开着时点树 / 点行无效」。本节把两条缺口的**语义**与**实现约束**钉死：地址栏的建议气泡**不再用全窗遮罩盖住页面**，页面的空白点击改由页面自己接管。
>
> **口径**：本节描述原生壳（Slint 1.16.1）自己的实现事实，出处为 `src-tauri/ui/`；它**不是**对 Vue 端的改写要求。

#### 6.10.1 两条缺口的结论

| 缺口（批次 138 §8） | 本批结论 | 语义 |
| --- | --- | --- |
| 点真空白处不回退 | **已闭合**：点页面空白处 = 失焦 = 作废 | 键入未确认的路径在「点空白」时回退到当前目录 |
| 遮罩打开时点树 / 点行无效 | **已闭合**：气泡的遮罩不再覆盖页面 | 点文件行 / 点树项 = 选中目标 + 关气泡 + 作废草稿，三件事一起发生 |

#### 6.10.2 遮罩的职责拆分

| 遮罩 | 覆盖范围 | 可见条件 | 作用 |
| --- | --- | --- | --- |
| 全窗遮罩 | 整个窗口 | 右键菜单 / 显示项目 / 排序 / 密度 / 主题 / 文件视图，任一打开 | 点别处关掉这些菜单（保持批次 118 起的行为） |
| 气泡遮罩（批次 139 新增） | **左轨 + 窗口标题栏**，即页面之外的部分 | 建议气泡打开 | 点窗口的外框关掉气泡；页面内部的点击**不被吞掉** |

⇒ **气泡遮罩只覆盖页面之外**：页面在窗口里是「标题栏下方、侧轨右侧」的那块区域。气泡遮罩覆盖侧轨与标题栏，页面里的行、树项、空白都归页面自己 ⇒ 点行 / 点树项时，点击会真的落到目标上。

#### 6.10.3 空白的归属（谁吃掉「点空白」）

| 位置 | 接手者 | 出处 |
| --- | --- | --- |
| 页面里的任何空白（信息面板、树的空处、页边） | 页面背景 `TouchArea`：页面的**首个子元素**，画在最底层 | `components/navigator-page.slint` 的 `background-area` |
| 文件列表末行以下 | 列表视图的空白条 `TouchArea`：画在 flickable 之上，起点在末行之后 | `components/file-browser-list-view.slint` 的 `blank-area` |
| 网格视图最后一张卡片以下 | 网格视图的空白条 `TouchArea` | `components/file-browser-grid-view.slint` 的 `blank-area` |
| 行 / 卡片 / 树项 | 它们自己的 `TouchArea`（都在页面背景之上） | 各视图 |

**页面背景是页面的首个子元素** ⇒ 它画在最底层，页面上所有控件都在它上面、优先拿到点击，**只有真正的空白处才会落到它**（与 §6.8.3 第 6 条同一条规矩）。

#### 6.10.4 实现约束（改这块代码前必读）

1. **气泡不能回到全窗遮罩**：把 `combo-menu-visible` 放回全窗遮罩的可见条件里，缺口 2 会原样回来。
2. **空白条必须画在 flickable 之上**：画在 flickable 之下时，flickable 自己的命中测试可能先把点击吃掉。
3. **空白条不能压到行**：起点是「末行 / 末卡片之后」，高度按**模型里真实画出来的行数**算（`entries.length`），不是 `total-count`（后者是列表总数，模型被截断时会把空白条算宽）。
4. **作废仍然只走 `cancel_combo_draft()`**：Rust 侧是唯一真源，Slint 侧只发信号；作废是幂等的（没有草稿时只是把字段重写成当前目录）。
5. **点击行 / 树项时不需要额外作废**：`native_ui.rs` 的 `on_row_selected` / `on_path_activated` / `on_entry_activated` 在批次 138 已经调过 `cancel_combo_draft()` ⇒ 气泡关、草稿回退、目标选中三件事一起发生。
6. **右键不受影响**：空白条的 `clicked` 只在左键触发；行的右键仍由行自己的 `pointer-event` 上报。

#### 6.10.5 仍未闭合的边界（批次 139 结案）

| 边界 | 说明 |
| --- | --- |
| 页面外的按钮 | 气泡开着时点窗口标题栏 / 侧轨仍然只是「关气泡」，不激活按钮（与批次 138 的遮罩行为一致，本批没有顺手改） |
| 网格视图的空白 | 网格视图的空白条按内容高度算；内容比视口高时（可滚动）空白条高度为 0，不会偷点击 |
| 次级工具栏三按钮的「激活后行为」 | 三个按钮本身没有回调（§6.12.3 说明），本批只证明点击被遮罩吃掉；以后接线后需重新取证「激活后」行为 |
| 其它 DPI | 本轮仍是本机 DPI（缩放 ×1.75） |
| Vue 端 | 不涉及：Vue 端地址栏是 roving 组件，没有「草稿」概念 |

### 6.11 窗口动作按钮与 Vue 端地址栏的差异（批次 140 事实）

> **为什么单独一节**：批次 139 结案时留下两条待办 —— ① 标题栏最右侧的**窗口动作按钮簇**（最小化 / 最大化 / 关闭）在建议气泡打开时仍被气泡遮罩挡住；② 原生壳与 Vue 端在「地址栏草稿」上的差异**从未登记进规格**。本节把两条钉死。

#### 6.11.1 窗口动作按钮：气泡打开时仍可点（批次 140 的口径）

| 位置（标题栏 / 左轨） | 气泡打开时点它的行为 | 理由 |
| --- | --- | --- |
| **窗口动作按钮**（最小化 / 最大化 / 关闭，最右 3 × `Metrics.control-button-width` = **138px**） | **直接触发按钮**，气泡不拦截 | 桌面惯例：窗口按钮是「外壳级」操作，不该被一个页内浮层挡住；被挡住时用户看到的是「点了没反应」 |
| 次级工具栏按钮（分享 / 状态中心 / 搜索，92px） | 只关气泡，**不激活按钮**（沿用批次 138 / 139 行为） | 保留既有行为，本批不顺手改；见 §6.11.3 |
| 左轨（侧边导航） | 只关气泡，不激活按钮（沿用批次 138 / 139 行为） | 同上 |

**实现**：气泡遮罩的标题栏段宽度收窄为 `parent.width - root.sidebar-width - Metrics.control-button-width * 3` ⇒ 右侧 138px 的窗口动作按钮簇落在遮罩之外，点击直接落到 `components/window-toolbar.slint` 的 `WindowActionButton`（`minimize` / `toggle-maximize` / `close` 三个回调）。

**真机证据（批次 140，g2b 轮）**：`_acceptance/b140-window-buttons/b140g2b/b140g2b-bubble-open.png` —— 建议气泡真实打开并列出 6 条建议（`s01`–`s06`），标题栏最右的最小化/最大化/关闭三键**完整可见、未被遮罩覆盖**；此时点击最大化**生效**（客户区 2240×1260 → 3840×2076 → 再点恢复 2240×1260），Escape 后地址栏恢复夹具路径（`zoom-after-escape.png`）。

#### 6.11.2 Vue 端地址栏：没有「草稿」，因此不参与回退语义

| 事实 | 出处 |
| --- | --- |
| Vue 端**显示区与编辑区是分离的**：地址栏显示的是 `fb.pathInput.value`（当前目录），编辑区是独立的弹层 `AddressBarEditorDialog` | `file-browser.vue:477-484` |
| 弹层只对外发三个事件：`openDirectory` / `openFile` / `reveal`；**没有**「草稿被改写」的通道 | `address-bar-editor-dialog.vue:91-95` |
| 键入的文本只存在于弹层自己的 `query` 变量里（`open()` 写入初值、`close()` 时弹层关闭即丢弃） | `address-bar-editor-dialog.vue:156`、`:1247-1257`、`:1358-1359` |

⇒ **Vue 端不存在「地址栏显示的路径 ≠ 真实当前目录」这个状态**，也就不存在批次 138 修掉的「草稿悬空」缺陷。⇒ §6.10 的「点空白回退」语义是**原生壳特有**的：原生壳把 Vue 的「只读显示 + 编辑弹层」换成了「地址栏内联可编辑字段」，才需要一套「结束键入 = 提交 or 作废」的规则。**Vue 端不参与这套语义，也不打算补齐**（补齐等于给 Vue 端造一个它本来就没有的状态）。

#### 6.11.3 实现约束（改这块代码前必读）

1. **遮罩宽度里的 `3` 是窗口动作按钮的数量**：改 `components/window-toolbar.slint` 的窗口动作按钮数量或宽度时，必须同步改 `app-shell.slint` 气泡遮罩那一行的 `Metrics.control-button-width * 3`，否则要么按钮又被遮罩挡住，要么遮罩右侧留出一条无效空隙。
2. **不要把 `combo-menu-visible` 放回全窗遮罩的可见条件**（§6.10.4 第 1 条）：那会把「点行 / 点树无效」的原缺口带回来。
3. **次级按钮「只关气泡」是刻意保留的行为**，不要顺手改成「关气泡 ＋ 触发」：它与窗口动作按钮的口径不同（后者是外壳级操作，前者是页内操作），混在一起会让「点空白到底触发了什么」变得不可预期。
4. **窗口动作按钮走窗口自己的回调**（`minimize` / `toggle-maximize` / `close`），点击时**不必**额外发 `combo-cancel()`：这几个动作要么关窗口、要么改变窗口尺寸，地址栏草稿的存亡已无意义。

#### 6.11.4 仍未闭合的边界

| 边界 | 说明 |
| --- | --- |
| 次级工具栏按钮 / 左轨 | 气泡打开时仍「只关气泡、不激活」（刻意保留，见 §6.11.1） |
| ~~网格视图的空白点击~~ | **批次 140 已闭合（g1 轮 PASS）**：切「网格」→ 点地址栏 → 键入无匹配草稿 `zzzg`（气泡未开）→ 点末卡以下空白（物理 1122,1167）→ 地址栏恢复夹具路径 `C:\Users\Duanyi\zzz-b140-fixture`（`_acceptance/b140-window-buttons/b140g1/zoom-after-blank.png`） |
| 其它 DPI | 仍是本机 DPI |

### 6.12 所有可点元素 × 建议气泡遮罩覆盖全表（批次 141 建模，批次 143 / 144 / 145 / 146 / 147 / 148 / 149 / 151 真机补齐，批次 153 新增「个人资料悬停面板」，批次 154 新增「远程悬停面板 / 远程页 / 远程连接行」）

> **为什么单独一节**：§6.11 只登记了三类位置（窗口动作按钮 / 次级工具栏按钮 / 左轨）的口径，但「遮罩到底盖住了哪些可点元素」从来没有一张完整表 —— 改遮罩宽度时很容易漏掉某一类元素，或把一条「只关气泡」误改成「关气泡 ＋ 触发」。本节把原生壳里**每一个可点元素**列全，逐条给出「是否被遮罩覆盖」「气泡打开时点它会怎样」「证据出处」。

#### 6.12.1 遮罩的实际几何（整窗逻辑坐标，W = 窗口宽，H = 窗口高）

| 遮罩段 | 绝对 x 范围 | 绝对 y 范围 | 命中后的动作 | 代码位置 |
| --- | --- | --- | --- | --- |
| 左轨段 | `[0, 54]`（折叠态）／`[0, 196]`（展开态） | `[0, H]`（全高） | `combo-cancel()` ＋ 关气泡 | `app-shell.slint:516-525`（宽度写的是 `root.sidebar-width`） |
| 标题栏段 | `[54, W − 138]`（折叠态）／`[196, W − 138]`（展开态） | `[0, 48]` | `combo-cancel()` ＋ 关气泡 | `app-shell.slint:533-542`（起点同样写 `root.sidebar-width`） |
| 窗口动作按钮段 | `[W − 138, W]` | `[0, 48]` | **不在遮罩内** | `app-shell.slint:536`（宽度里减去了 3 × `Metrics.control-button-width`） |

⇒ 遮罩右边界 = `W − 3 × Metrics.control-button-width` = `W − 138`。**整个窗口里唯一不被遮罩覆盖的壳层区域，就是标题栏最右这 138px。**
⇒ **左轨带是 `root.sidebar-width`（折叠态 54px / 展开态 196px），不是 42px**：`app-shell.slint:49` 的 `sidebar-width: sidebar-expanded ? 196px : 54px`，遮罩左段的 `width` 写的就是 `root.sidebar-width`。`42px` 是 `Metrics.nav-sidebar-width`，那是**左轨面板的内容宽**（54 − 2 × `Metrics.nav-sidebar-margin` 6px），**不是遮罩带的宽度**。批次 141 写的「左轨带 `[0, 42]`」是按面板内容宽写的，与代码不符，本批已按代码改正。

#### 6.12.2 判定规则（这张表为什么是完整的）

遮罩只有上面两段，所以「是否被覆盖」只需两条规则：

1. **规则 A —— 在左轨带内**（`x < root.sidebar-width`，即折叠态 `x < 54`、展开态 `x < 196`）或**在标题栏带内**（`y < 48` 且 `x < W − 138`）⇒ **被覆盖**：点击被遮罩吃掉，只关气泡 ＋ 作废地址栏草稿，**目标本身不执行**。
2. **规则 B —— 在内容区**（`x ≥ root.sidebar-width`（折叠态 `≥ 54`）且 `y ≥ 48`）⇒ **不被覆盖**：点击直接落到目标本身；气泡的关闭由页面自己的「点空白 / 点行 / 点树项」通道完成（§6.10），**两者同时发生**。

⇒ 这两条规则覆盖了原生壳的全部可点元素：壳层（左轨 ＋ 标题栏）逐元素列在 §6.12.3，内容区按类别归并在 §6.12.4。

#### 6.12.3 壳层逐元素（标题栏 ＋ 左轨，完整 13 项）

命中中心为**整窗逻辑坐标**；物理像素 = 逻辑 × 本机缩放 1.75。

| # | 元素 | 命中中心 | 被遮罩覆盖？ | 气泡打开时点它的行为 | 证据 |
| --- | --- | --- | --- | --- | --- |
| 1 | 标题栏 · 最小化 | `(W−115, 24)` | **否** | **窗口最小化**，进程仍在 | 批次 141 t1 |
| 2 | 标题栏 · 最大化 / 还原 | `(W−69, 24)` | **否** | **窗口缩放**（气泡同时关闭） | 批次 140 g2b |
| 3 | 标题栏 · 关闭 | `(W−23, 24)` | **否** | **进程退出** | 批次 141 t4 |
| 4 | 标题栏 · 分享（次级工具栏） | `(W−224, 24)` | 是 | 只关气泡 ＋ 草稿作废，**按钮不激活** | 批次 143 t4（整帧与地址栏 diff=0） |
| 5 | 标题栏 · 状态中心（次级工具栏） | `(W−192, 24)` | 是 | 同上 | 批次 143 t5（同 #4 判定） |
| 6 | 标题栏 · 搜索（次级工具栏） | `(W−160, 24)` | 是 | 同上 | 批次 141 t2 ＋ 批次 143 t6（同 #4 判定） |
| 7 | 左轨 · 导航器 | `(27, 76)` | 是 | 只关气泡 ＋ 草稿作废，路由不变 | 批次 143 t7（dashboard 起点；遮罩点击 diff=0，切页阳性对照 diff=2749） |
| 8 | 左轨 · 快速访问 | `(27, 116)` | 是 | 只关气泡 ＋ 草稿作废，**路由不变** | 批次 141 t3 ＋ t0 对照 |
| 9 | 左轨 · 个人资料 | `(27, 156)` | 是 | 只关气泡 ＋ 草稿作废，**路由不变**（批次 153 起：点击不再切页，改为展开「个人资料悬停面板」） | 批次 143 t9（遮罩点击 diff=0，阳性再点切页 diff=2749）；**批次 153** 起该坐标改为悬停展开面板、点击不再切页（面板本身见 §6.12.4「个人资料悬停面板」行） |
| 10 | 左轨 · 打开远程位置 | `(27, 196)` | 是 | 同上 | 批次 143 t10（同 #9） |
| 11 | 左轨 · 驱动 | `(27, 236)` | 是 | 同上 | 批次 143 t11（同 #9） |
| 12 | 左轨 · 底部展开 / 收起开关 | `(27, H−64)` | 是 | 同上 | 批次 143 t12（遮罩后左轨区 diff changed=13/1800 采样，阳性展开 changed=297） |
| 13 | 左轨 · 底部设置齿轮 | `(27, H−32)` | 是 | 同上 | 批次 143 t13（重跑 b143t13r；遮罩点击 diff=0，阳性进设置页 diff=1728） |

**关于「次级工具栏按钮」的一条必须写明的事实**：原生壳里 `app-shell.slint:428-446` 的 `WindowToolbar` 此前只接了 `drag-window` / `minimize` / `toggle-maximize` / `close` 四个回调，`share-clicked` / `status-center-clicked` / `search-clicked` **没有接线**（**批次 186 已接线**：分享复制当前路径并弹 toast、状态中心弹当前目录与统计 toast、搜索切到「搜索」页；上述三按钮在气泡打开时仍被遮罩吃掉的行为不变，见 §6.12.5 批次 186 证据段）。⇒ 这三个按钮「点了没反应」有**两个**成因（被遮罩吃掉 ＋ 本身没有回调），二者不可区分；但**「气泡关闭」这一点仍然能证明点击被遮罩吃掉** —— 若点击落到按钮上，按钮无回调 ⇒ 气泡会保持打开。批次 141 的 t2 轮与批次 143 的 t4 / t5 / t6 三轮（逐个按钮复核，整帧与地址栏 diff 均为 0）正是用这条来判定的。

**关于「左轨」的一条取证要求**：判定「路由不变」必须配一个**阳性对照**（同样的坐标在气泡**没开**时点下去确实会切路由），否则「路由没变」可能只是「点击根本没生效」。批次 141 用 t0 轮做对照：气泡未开时点 `(27, 116)` ⇒ 页面切到「快速访问」（占位页）。批次 143 把阳性对照并入每一轮：t7 先无气泡点 `(27, 76)` 切到导航器、t9 / t10 / t11 / t13 遮罩点击后无气泡再点同坐标分别切到个人资料 / 远程 / 驱动 / 设置页（整帧 diff `changed=2749` / `2749` / `2749` / `1728`），t12 再点同坐标左轨展开（diff `changed=297`）；对照组全部显著变化，证明遮罩轮次的 `diff=0` 是「点击被吃掉」而非「坐标打不中」。

#### 6.12.4 内容区按类别归并（规则 B，一律不被覆盖）

| 类别 | 位置 | 被遮罩覆盖？ | 气泡打开时点它的行为 | 证据 |
| --- | --- | --- | --- | --- |
| 地址栏字段 | 第二行，约 `(600, 79)` | 否 | 获得焦点，**重开气泡** | 批次 139 / 140；批次 144 t1–t5 起始动作（点地址栏键入 `s0` 后地址栏区 `300,56,900,84` diff `changed=102 mean=30.79 max=620`，气泡打开） |
| 视图模式切换（列表 / 网格） | 第二行右侧，`(W−389, 69)` / `(W−341, 69)` | 否 | 正常切换视图 | 批次 140 g1；批次 144 t1（气泡开时点「网格」：内容区 `294,110,1000,680` diff `changed=186 mean=29.8 max=581`、地址栏区 diff `changed=47 mean=4.01 max=453`；再点「列表」内容区 diff `changed=36 mean=1.22 max=55`） |
| 信息面板开关 | 第二行 `(W−300, 69)` / `(W−20, 69)` | 否 | 正常开合 | 批次 144 t2（点隐藏：右区 `1000,48,1280,720` diff `changed=548 mean=28.28 max=523`、地址栏区 diff `changed=162 mean=36.93 max=620`（地址栏加宽、字段仍留 `s0` 草稿未清）；再点 `(W−20,69)` 右区 diff `changed=0` 复原） |
| 文件行 | 内容区 | 否 | 关气泡 ＋ **选中该行**；右键弹菜单 | 批次 139 t3；批次 144 t6 / t7（右键首行 `(400,158)`：菜单区 `390,150,560,320` diff `changed=109 mean=20.07 max=637`）；**批次 186**：隔离沙箱右键文件行 `(400,147)` 弹出 10 项菜单（`b186m-step1.png`，菜单项 i 中心 `(click_x+74, click_y+20+32i)`），右键不改选中、操作按右键目标路径生效；剪切/粘贴、复制/粘贴（同目录自动重命名 `alpha (1).txt`）、重命名（`RemoteNameDialog` 确认中心 `(782,410)`，落盘并 toast「已重命名」）、新建文件夹（右键目录 `alpha` ⇒ 建于 `alpha\newdir`，toast「已新建文件夹 newdir」）、删除（`RemoteDeleteConfirm` 删除中心 `(762,400)`，确认文案点名文件并移入回收站）逐项真机通过（见 §6.12.5 批次 186 证据段） |
| 目录树项 / 展开箭头 | 内容区左侧 | 否 | 关气泡 ＋ **进入该目录** | 批次 139 t4（批次 144 未复验） |
| 列表 / 网格末行（末卡）以下空白 | 内容区 | 否 | 关气泡 ＋ **草稿回退** | 批次 140 g1 / g3（批次 144 未复验） |
| 状态栏 · 排序 / 显示项目 / 密度 | 底部 | 否 | 正常弹出菜单并选中 | 批次 144 t3 / t3b / t4 / t5 / t5b（显示浮层区 `780,440,1010,650` diff `changed=295 mean=33.86 max=634`；排序浮层区 `550,550,770,700` diff `changed=144 mean=17.4 max=634`，点「大小」标签区 `630,690,770,720` diff `changed=14 mean=13.06 max=463`；密度浮层区 `530,520,680,700` diff `changed=101 mean=24.79 max=634`，点当前档「紧凑」无变化，改点「标准」后内容区 diff `changed=61` / `changed=119`、密度标签区 `530,692,700,720` diff `changed=9 mean=8 max=444`；点击显示项目后菜单关闭且内容区 diff `changed=74` / `changed=78`（t3b step=4），再点一次复原 diff `0`） |
| 弹出菜单 / 下拉列表项 | 菜单与下拉浮层 | 否 | 正常选中 / 切换复选 | 批次 144 t3 / t3b（显示项目复选切换与复原，见上）、t4（排序选择「大小」）、t5b（密度选择「标准」）、t6（右键菜单项 `(474,210)`「复制路径」生效并弹 toast）、t7（右键菜单项 `(474,242)`「打开路径」弹对话框）、t8 / t9（设置页主题 / 视图下拉行生效）；**批次 186**：右键菜单 10 项 id 0..9（打开 / 新建文件夹 / 复制 / 剪切 / 粘贴 / 重命名 / 删除 / 复制路径 / 打开路径 / 刷新），目标行 `(400,147)` 时 10 项中心 y 依次 `167/199/231/263/295/327/359/391/423/455`，逐项真机触发并核对磁盘结果（见 §6.12.5 批次 186 证据段） |
| 模态对话框 | 遮罩层上的对话框 | 否 | 正常交互（建议气泡不在模态态出现） | 批次 144 t7（「打开路径」对话框区 `380,240,900,480` diff `changed=1725 mean=82.21 max=634`；分别用 X `(W/2+226,H/2−86)`、取消 `(W/2+100,H/2+72)`、遮罩 `(150,150)`、确认 `(W/2+188,H/2+72)` 四种关法后同区 vs 基线均 `changed=0 mean=0 max=0`；确认键按预填当前目录导航并弹 toast，内容区不变、批次 145 t1r / t2：在「打开路径」对话框的路径输入里追加不存在路径 `zz-missing-dir` 与含非法字符路径 `zz*bad` 后点确认，对话框区 vs 基线 `changed=0`、toast 区 `890,620,1270,715` diff t1r `changed=167 mean=21.14 max=634` / t2 `changed=165 mean=20.68 max=634`，帧 `b145t1r-toast.png`、`b145t2-toast.png` 均显示红叉「打开失败 / 目录不存在」，点 toast 关闭后同区 `changed=0`）；**批次 148**（共享 `modal-dialog.slint` 打开即聚焦并全选预填路径）：默认目录对话框打开后**不点输入框**直接按 Enter ⇒ 对话框关闭 ＋ success toast「已保存默认目录」＋ 落盘 `nativeShell.defaultDirectory`（t1）；打开后直接键入 `typed` ⇒ 输入框内容为 `typed`（全选替换、非追加），Enter ⇒ error toast「保存失败 / 目录不存在或不是文件夹」且设置不变（t2）；点输入框再点「保存」按钮的既有路径回归通过（t3）；共享同一组件的「打开路径」对话框打开即整段高亮预填路径、Enter 直接确认导航 ＋ toast「已打开文件夹」（t4）；**批次 149**（复用 release 5.1.3 补测边界）：默认目录对话框弹框后**不点输入框**按 Esc ⇒ 对话框区 `380,240,900,480` 与 toast 区 `890,620,1270,715` vs 开框均 `changed=0 mean=0 max=0`（**Esc 不关闭**，t1）；启动目录含空格时预填值含空格，Enter ⇒ 保存成功并原样落盘 `nativeShell.defaultDirectory`（t3）；160 次退格清空输入后 Enter ⇒ 写回空串（恢复默认目录）且设置变更、toast 出现（t4）；手动 `Ctrl+A` 全选因当前会话锁屏 / 无输入桌面未验（t2，详见 §6.12.5 批次 149 证据段）；**批次 151**（复用 release 5.1.3，先最小化占用前台的窗口后重跑）：默认目录对话框点输入框后手动 Ctrl+A ⇒ 预填路径整段蓝底高亮（`b151t2-selected-crop.png`）；键入 `manual` ⇒ 输入框只显示 `manual`（替换非追加，`b151t2-typed-crop.png`），Enter ⇒ error toast 且设置不变（详见 §6.12.5 批次 151 证据段） |
| 驱动悬停面板 | 左轨右侧浮层（逻辑 `x = root.sidebar-width + 4`，第 5 个导航项下方），面板内 `TouchArea` 仅用于 hover 追踪与行点击 | 否（内容区浮层，不属 §6.12.1 的遮罩两段） | 面板行点击打开对应驱动器；与地址栏建议气泡互斥（气泡打开时面板不展开、面板打开时点地址栏会关面板） **批次 152 真机通过**（重新打包的 release 5.1.3 产物）：面板区逻辑 `55,215,320,435` diff —— 基线 vs 悬停 `changed=52 mean=27.14 max=650`（面板展开）；悬停 vs 移开 `changed=52 mean=27.14 max=650`（与基线逐点相同 ⇒ 已关闭）；重开 vs 首次开 `changed=0 mean=0 max=0`（可复现）；t2 轮悬停到第 1 行后点该行 ⇒ 导航器切到 `C:/`（地址栏 `C:/`、树根 `C:/`、状态栏「共 53 项 · 29.6 GB」），面板同时关闭。实现要点：`drives-nav-panel.slint` 1 个 `TouchArea`（面板底板）、`drive-row.slint` 1 个 `TouchArea`（行）、`nav-rail-item.slint` 1 个 `TouchArea`（左轨单项）；左键 `drive-clicked`、中键 `drive-middle-clicked`；悬停态由叶子组件内 `Timer` 轮询 `TouchArea.has-hover` 后经回调上报（行 25ms / 面板 40ms / 左轨项 80ms，关闭宽限 400ms）——Slint 的 `changed` 处理器不接受 `元素.属性` 路径；驱动显示名去掉尾部 `(X:)`（`Win` / `Program` / `Office` / `数据` / `photos`，与旧版 `stripDriveLetterSuffix` 同口径），盘符在短标签列单独显示 |
| 个人资料悬停面板 | 左轨右侧浮层（逻辑 `x = root.sidebar-width + 4` ＝ 58，第 3 个导航项「个人资料」下方，逻辑 `y = 142`），面板内 `TouchArea` 仅用于 hover 追踪与行点击 | 否（内容区浮层，不属 §6.12.1 的遮罩两段） | 面板行点击在导航器打开该目录（等价旧版 `personal-nav-panel.vue`）；与「驱动悬停面板」、地址栏建议气泡三者互斥（悬停其一立即关其余两个；气泡打开时两个面板都不展开） | **批次 153 真机通过**（重新打包的 release 5.1.3 产物）：面板区逻辑 `55,138,330,272` diff —— 基线 vs 悬停 `changed=164 mean=32.72 max=650`（面板展开，7 行：首页 / 桌面 / 下载 / 文件 / 图片 `G:/photos` / 视频 / 音乐）；悬停 vs 移开 `changed=164 mean=32.72 max=650`（与基线逐点相同 ⇒ 已关闭）；重开 vs 首次开 `changed=0 mean=0 max=0`（可复现）；点「图片」行 ⇒ 导航器切到 `G:/photos`（地址栏 `G:/photos`、树根 `G:/`、状态栏「共 253 项 · 87.1 MB」）**且面板同时关闭**；Esc 关闭（展开 vs Esc 后 `changed=164 mean=32.72 max=650` ⇒ 回到基线）。实现要点：`personal-nav-panel.slint` 1 个 `TouchArea`（面板底板）、`personal-row.slint` 1 个 `TouchArea`（行）、`nav-rail-item.slint` 1 个 `TouchArea`（左轨单项，与驱动面板共用）；面板宽 320px、行高 30px、名称与路径同行（名称列占行内文本区 45%）、图标 14px；行左键 `personal-clicked` 打开该目录、中键 `personal-middle-clicked` 等价左键；悬停态由叶子组件内 `Timer` 轮询 `TouchArea.has-hover` 后经回调上报（行 25ms / 面板 40ms，关闭宽限 400ms）；本批**不做**拖拽换序与右键「设置指向」（Slint 1.16 的 `PointerEvent` 无位置字段且无 enter/leave，无法可靠跟踪拖拽） |
| 远程悬停面板 | 左轨右侧浮层（逻辑 `x = root.sidebar-width + 4` ＝ 58，第 4 个导航项「打开远程位置」下方），面板内 `TouchArea` 仅用于 hover 追踪、行点击与顶部两个动作行 | 否（内容区浮层，不属 §6.12.1 的遮罩两段） | 面板行点击打开该远程连接（切到原生「远程」页并列出远端目录）；「远程连接设置」与「＋」切到远程页；「网络驱动器」切到设置页「远程」分类并刷新网络驱动器列表（批次 165 起，不再弹占位 toast）；与「驱动悬停面板」「个人资料悬停面板」、地址栏建议气泡四者互斥 | **批次 154 真机通过**（见 §6.12.5 批次 154 证据段） |
| 远程页 | 内容区（`active-page == "remote"`）：卡片一「已保存的连接」、卡片二「目录内容 · <连接名>」 | 否 | 点连接行打开该连接并列出远端目录；点远端文件夹进入子目录；点远端文件给出「暂不支持预览」的提示 toast；刷新按钮重列当前目录；卡片一的「＋」打开新建连接表单；连接失败时**卡片二正文显示真实错误**（不再显示「这个目录是空的」） | **批次 154 真机通过**（见 §6.12.5 批次 154 证据段）；**批次 155** 追加「＋」按钮与卡片内错误；**批次 156** 追加目录内容的三个写操作按钮（新建目录 / 重命名 / 删除）＋「单击选中、双击打开」；**批次 157** 追加「上传」「下载」两个传输按钮（复用 `remote::transfer` 的编排：**同名不覆盖**、跳过数与失败数如实报出；传输期间卡片头部右侧显示进度行，写操作按钮同时变灰）；**批次 158** 追加传输中的「取消」按钮（传输运行时五个动作按钮隐藏，最右槽位换成红色 ✕ 取消按钮）与「同名文件已存在」冲突对话框（见下一行）；**批次 194** 远程行的双击从原生 `double_clicked` 迁移到 TouchArea 内 400ms 窗口自检（与 b189 的列表 / 网格卡片同一做法，因 `Flickable` 内 Slint 原生双击判定会被 `click_state.reset()` 打断），真机双击远程目录行可进入子目录（见 §6.12.5 批次 194 证据段） |
| 远程连接行 | 悬停面板与远程页共用的行（`remote-row.slint`）：协议图标 ＋ 名称 ＋「双屏」徽标 ＋ 主机名 | 否 | 行点击打开该连接；面板内行点击同时关闭面板；**远程页里的行尾多出「编辑」「删除」两个按钮**（悬停面板里没有，面板宽度不够） | **批次 154 真机通过**（见 §6.12.5 批次 154 证据段）；**批次 155** 追加行尾按钮 |
| 远程连接表单 | 窗口层浮层（`remote-connection-form.slint`，面板 520×506，整窗居中，自带遮罩） | 否（窗口层浮层，不属 §6.12.1 的遮罩两段） | 八个字段：名称 / 协议（芯片行：FTP / FTPS / FTPS 隐式 / SFTP）/ 主机 / 端口 / 用户名 / 密码 / 初始目录 / 本地目录（双屏）；编辑已有密文的连接时多一行「清空已保存的密码」（勾选后保存即清掉密文并把连接表 `credentialKey` 置空）；「保存」写盘并关闭，「取消」与 X 关闭，点遮罩关闭；校验失败时错误行留在面板里、**字段内容不丢** | **批次 155**（见 §6.12.5 批次 155 证据段）；**批次 166**（清空已保存密码入口 ＋ 凭据目录修复，见 §6.12.5 批次 166 证据段） |
| 删除确认面板 | 窗口层浮层（`remote-delete-confirm.slint`，面板 380×160，整窗居中，自带遮罩） | 否（窗口层浮层，不属 §6.12.1 的遮罩两段） | 「删除」才真正删除这条连接；「取消」与点遮罩放弃删除。**批次 156 起同一个面板也用于删除远端条目**（标题改成「删除远程条目」） | **批次 155**（见 §6.12.5 批次 155 证据段） |
| 远程条目名称对话框 | 窗口层浮层（`remote-name-dialog.slint`，面板 420×180，整窗居中，自带遮罩） | 否（窗口层浮层，不属 §6.12.1 的遮罩两段） | 「新建目录」与「重命名」共用同一个面板：名称输入框打开即聚焦；「确定」把名字交给 Rust 侧（**名字先在本地校验**，不合法时错误行留在面板里、面板不关）；「取消」与点遮罩放弃 | **批次 156**（见 §6.12.5 批次 156 证据段） |
| 远程条目删除确认面板 | 窗口层浮层（复用 `remote-delete-confirm.slint`，面板 380×160，整窗居中，自带遮罩；标题「删除远程条目」） | 否（窗口层浮层，不属 §6.12.1 的遮罩两段） | 「删除」才真正删除选中的条目（**目录必须为空**，服务器拒绝时如实报出）；「取消」与点遮罩放弃删除 | **批次 156**（见 §6.12.5 批次 156 证据段） |
| 远程删除部分失败清单 | 窗口层浮层（`remote-remove-failures-dialog.slint`，面板 560×440，整窗居中，自带遮罩；标题「删除部分失败」） | 否（窗口层浮层，不属 §6.12.1 的遮罩两段） | 递归删除目录部分失败时弹出：汇总行「已删除 N 项，M 项没删掉。」，下方可滚动清单逐条列出路径与原因（`Flickable`，限高 300px），底部「知道了」按钮、点遮罩或 Esc 关闭；关闭只清空清单并关面板，不清 warning toast | **批次 170**（见 §6.12.5 批次 170 证据段） |
| 远程覆盖冲突对话框 | 窗口层浮层（`remote-conflict-dialog.slint`，面板 480×216，整窗居中，自带遮罩） | 否（窗口层浮层，不属 §6.12.1 的遮罩两段） | 传输遇到目标已有同名文件时弹出，点名显示「「<名称>」已存在」与目标路径；三个具体动作按钮：**跳过**（主按钮/安全默认，保留原文件）、**覆盖**（destructive 色，替换该文件）、**全部覆盖**（对本次传输之后遇到的同名项同样生效、不再逐个询问）；按 Esc 或点遮罩 = **取消整个传输**（不是跳过）。选择跳过记成 `skipped(user_skipped)` | **批次 158**（见 §6.12.5 批次 158 证据段） |
| 宿主机密钥确认框 | 窗口层浮层（`remote-hostkey-dialog.slint`，面板 560×300；密钥变更时 560×400，整窗居中，自带遮罩） | 否（窗口层浮层，不属 §6.12.1 的遮罩两段） | 首次连接未知主机时弹出指纹确认，显示主机、密钥类型、信任类型与服务器指纹；「信任并连接」把指纹写入 `remote-known-hosts.json` 并重试打开目录，「取消」与点遮罩放弃；**主机密钥变更时只显示新旧两个指纹与「拒绝」**，不给一键覆盖，需到设置页「远程 → 已信任的主机」删掉旧记录再重新连接核对新指纹 | **批次 162**（见 §6.12.5 批次 162 证据段） |
| 网络驱动器挂载对话框 | 窗口层浮层（`network-mount-dialog.slint`，面板 560×520，整窗居中，自带遮罩） | 否（窗口层浮层，不属 §6.12.1 的遮罩两段） | 协议固定 SMB；五个字段：主机 / 共享名 / 盘符（可空，空则自动分配）/ 用户名 / 密码（可空，匿名挂载）；「扫描网络共享」列出局域网内可发现的共享，点结果行回填主机与共享名；「挂载」写盘并关闭（成功后刷新滑轨与设置页的驱动器列表并弹 toast），「取消」、X、点遮罩或 Esc 关闭；校验失败或挂载失败时错误行留在面板里、**字段内容不丢**；设置页「远程」分类的第二张卡片「网络驱动器」列出已挂载的网络驱动器（名称 / 路径 / 容量），每行可「卸载」，卡片头部可「刷新」与「添加网络驱动器」；左轨远程悬停面板的「网络驱动器」项改为跳到设置页远程分类并刷新列表 | **批次 165**（见 §6.12.5 批次 165 证据段） |
| 提示 toast | 右下角浮层（逻辑 `890,620,1270,715`） | 否 | 正常关闭（建议气泡不在 toast 态出现） | 批次 144 t6（复制路径后 toast 区 `890,620,1270,715` diff `changed=210 mean=26.07 max=634`；点关闭 `(W−40,H−64)` 后同区 vs 基线 diff `changed=0 mean=0 max=0`；批次 145 t1r / t2 error toast「打开失败 / 目录不存在」区 `changed=167 mean=21.14 max=634` / `changed=165 mean=20.68 max=634`，t5 success toast「已清除缩略图缓存」区 `changed=1605 mean=34.57 max=602`，t6 success toast「已恢复默认目录」区 `changed=1608 mean=36.37 max=599`，t7 success toast「已复制版本信息」区 `changed=1608 mean=31.5 max=599`；各轮点关闭后同区 `changed=0 mean=0 max=0`） |
| 全局搜索页 | 内容区（`active-page == "search"`）：顶部搜索输入框 ＋ 返回 / 搜索按钮，下方结果列表（每行名称 / 路径 / 大小，点击激活） | 否 | 输入关键字 Enter 或点搜索按钮触发全局搜索（先查搜索索引，空结果回退递归目录搜索）；点结果行在导航器中打开该目录（文件打开其父目录）；点返回或 Esc 切回导航器 | 批次 186（待真机验收后补证据） |
| 本地文件操作对话框 | 窗口层浮层：`remote-name-dialog.slint` 复用为新建文件夹 / 重命名名称框；`remote-delete-confirm.slint` 复用为本地删除确认框（走回收站） | 否（窗口层浮层，不属 §6.12.1 的遮罩两段） | 名称框确认后执行新建 / 重命名，空名留在面板内报错；删除确认后把所选项目移到回收站；Esc 或取消放弃 | 批次 186（待真机验收后补证据） |
| 标签栏 | 导航器页顶部通栏（`tab-bar.slint`，高 `Metrics.tab-height` = 32px）：每个标签一个 180px 芯片（标题 ＋ 关闭 `×`），右侧固定 44px 的 `+` 按钮 | 否（内容区顶栏，不属 §6.12.1 的遮罩两段） | 点标签芯片激活该标签；点 `×` 关闭该标签（最后一个标签不可关闭）；点 `+` 在当前目录新建标签并激活；切换 / 新建 / 关闭后内容区（树、网格、信息栏）整体位于标签栏下方 | **批次 189**（`_acceptance/b189-native-tabs/`：`b189-tabs3.png` 3 枚「fixture」芯片第 3 枚激活、地址栏 Combobox 完整位于标签栏下方不再遮挡；`b189-select0.png` 点第 1 枚激活；`b189-closed1.png` / `b189-oneleft.png` 关闭后 2 枚 → 1 枚；`b189-lastkept.png` 与 oneleft 同哈希 ⇒ 最后标签不可关闭；`b189-newagain.png` 再点 `+` 新建后 2 枚且新标签激活；见 §6.12.5 批次 189–191 证据段） |
| 变更日志页 | 内容区（`active-page == "changelog"`）：顶部 48px 栏（标题「更新日志」＋「返回」），左侧 280px 版本列表（`changelog-page.slint`），右侧所选版本标题与正文 | 否（内容区页面，不属 §6.12.1 的遮罩两段） | 点版本行切换右侧正文；点「返回」回到设置页「关于」分类；关于卡的「更新日志」按钮进入本页并默认选中最新版本（内嵌 `public/changelog/ch/changelog.md`，不联网） | **批次 190**（`_acceptance/b190-changelog/`：`b190-changelog.png` 进变更日志页，版本列表＋默认选中最新 5.1.4 正文＋「返回」按钮；`b190-entry2.png` 点第二行切到 5.1.2；`b190-back.png` 与 `b190-about.png` 同字节 93,541 ⇒ 点「返回」回到设置「关于」分类；见 §6.12.5 批次 189–191 证据段） |
| 归档浏览页 | 内容区（`active-page == "archive"`）：顶部 48px 栏（「返回」「上级」＋归档名＋内部路径＋「新建目录」「重命名」「删除」「解压到同名文件夹」「解压到…」＋「归档」徽标），下方归档内条目列表（`archive-page.slint`） | 否（内容区页面，不属 §6.12.1 的遮罩两段） | 双击导航器里的可浏览归档文件（`.zip` / `.7z` / `.rar` / `.tar*` 等）进入本页；**单击行只选中**、双击目录行进子目录、双击文件行打开只读文本预览面板；「上级」回到上一层归档目录（根目录再点回到导航器）；「返回」直接回导航器 | **批次 191**（`_acceptance/b191-archive/`：`b191-archive1.png` 根目录 `/` 列出 `folder`（1 项）/ `root.txt`（14 B）＋「只读」徽标；`b191-infolder.png` 进 `/folder` 列出 `inner.txt`（15 B）；`b191-filetoast.png` 点文件行 toast「暂不支持预览」；`b191-up.png` 回根目录；`b191-upback.png` 根目录再点「上级」退出归档；`b191-reopen.png` 与 archive1 同哈希 ⇒ 再次双击可重开；`b191-returned.png` 点「返回」回导航器；见 §6.12.5 批次 189–191 证据段）；**批次 194**（`_acceptance/b194-archive/`：`b194-archive-b194-7z-root.png` 双击 `sample.7z` 进归档页（标题 `sample.7z`、内部路径 `/`、条目 `payload` 2 项）；`b194-archive-b194-7z-payload.png` 进 `/payload` 后列 `data` / `docs`；`b194-archive-b194-tar-root.png` 双击 `sample.tar` 进归档页（标题 `sample.tar`、内部路径 `/`）；`b194-archive-b194-tar-payload.png` 进 `/payload` 列 `data` / `docs` 各 1 项 —— 两份样本条目名逐字一致；`b194-archive-b194-back.png` 点「返回」回导航器；见 §6.12.5 批次 194 证据段）；**批次 195**（`_acceptance/b195-archive/`：`b195-b195-preview.png` 双击 `sample.7z` → `payload` → `data` → 双击 `notes.txt` 弹出右侧只读预览抽屉（标题 `notes.txt`、副标题 `26 B · UTF-8`、正文 `b194 archive sample` / `notes`）；`b195-b195-preview-closed.png` 点「关闭」回列表；像素取样 `b1953-b1953-closed-moved.png` 指针移开后行色 `#FCEDE4` = `state-selected` ⇒ 关闭预览后选中态保留；见 §6.12.5 批次 195 证据段）；**批次 196**（`_acceptance/b196-archive/`：顶栏新增「解压到…」与「解压到同名文件夹」两个写操作按钮；「解压到…」用共享路径对话框选目标目录（预填归档所在目录），目标目录不存在时报错且对话框不关；目标已有同名文件时页底出现覆盖确认条「目标文件夹已有 N 个同名文件，覆盖它们？」→「覆盖」/「取消」；r1 整包解压写出 2 项、r2b 选区解压只写出选中条目、r3b 解压到同名文件夹写出 3 项、r4b 取消后零写入、r5b 覆盖后 toast「解压完成」；见 §6.12.5 批次 196 证据段）；**批次 197**（`_acceptance/b197-archive/`：归档预览的边界支持 —— 二进制 / 空文件 / 超长截断 / GBK 四类各有真机截图，提示文案逐字锁定（p5 二进制抽屉副标题 `512 B`（无编码名）＋ 底部「这是二进制文件，无法预览文本内容。」、p5 空文件副标题 `0 B · UTF-8` ＋ 底部「这个文件是空的。」、p3 超长正文副标题含大小与编码 ＋ 底部「内容较长，仅显示前 8192 个字符。」且窗口仍是 1280×720、p3 GBK 副标题含 `GBK` ＋ 正文为正确中文 ＋ 底部无提示；p2 先用第一包拿到二进制 / 空文件两帧，该轮随后在点 `long.txt` 时触发排版 panic ⇒ 超长与 GBK 两项作废；p4 复验二进制 / 空文件时抽屉底部被窗口越屏黑带裁掉，p5 加长等待重跑取到完整底部提示行）；真机还暴露并修掉一个排版崩溃：正文 64 K 字符丢进带 `word-wrap` 的文本控件时 Slint 1.16.1 在 `euclid-0.22.14/src/vector.rs:698` 的 `cast().unwrap()` panic、窗口随即变成 0×0 ⇒ 正文上限改为 8 K 字符 **＋** 500 行双限，提示文案改由后端按实际截断原因生成；见 §6.12.5 批次 197 证据段）；**批次 198**（`_acceptance/b198-archive/`：归档预览抽屉**顶部**新增翻页条 —— 左侧「上一页」、右侧「下一页」、居中页码标签「第 X/Y 页 · 共 N 行」；单页内容不显示翻页条；后端按**字符预算**切页（一页 8 K 字符 **或** 500 行，先到者切；字符预算先到时允许**在行中切分**，避免整行超长正文把 Slint 排版路径拖崩），翻页只对已解码的正文重算切片、**不重读归档**（`PreviewContent` 缓存在 `NavState`）；读取上限由 512 KB 抬到 4 MB，读不满时提示「内容较长，仅预览了前 4.0 MB 的内容。」；p1 真机（**字符预算**路径，夹具 `fixture/paged.tar`）：`b198p1-page1.png` 第 1/3 页（`paged.txt` 1200 行 × 每行 18 字符 ⇒ 字符预算先到 ⇒ 实测 455 行/页）、b198p1-page2.png` 第 2/3 页（正文从 `line 0456 padding` 起）、b198p1-page3.png` 第 3/3 页（正文从 `line 0911 padding` 起）且「下一页」转为禁用态，翻页条局部裁图 b198p1-bar1/2/3.png` 逐字锁定「第 1/3 页 · 共 1200 行」「第 2/3 页 · 共 1200 行」「第 3/3 页 · 共 1200 行」；p2 真机（**行预算**路径，夹具 `fixture/lines.tar`）：`b198p2-lines1/2/3.png` 三帧 ＋ `b198p2-lines2back.png`（点「上一页」回到第 2 页）逐字锁定「第 2/3 页 · 共 1200 行」与「上一页」可用；见 §6.12.5 批次 198 证据段）；**批次 199**（`_acceptance/b199-archive/`：归档格式与错误边界的真机覆盖 —— `.zip` 全链路（列目录 → 进子目录 → 预览 → 翻页 → 二进制 / 空文件边界）、`.rar` 列表 ＋ 预览、损坏 / 0 字节 / AES-256 加密 zip 三则错误分支；`b199r1-ziplist.png` 归档根逐字列出 `docs` / `资料`（GBK 中文条目名解码正确）/ `blob.bin` / `empty.txt` / `readme.txt`；`b199r1-bar1.png` 页码标签逐字「第 1/4 页 · 共 1200 行」＋「上一页」禁用态；`b199r1-zltitle.png` 预览标题逐字「说明.txt」＋ 副标题「78 B · UTF-8」；`b199r1b-blobnote.png` 底部提示逐字「这是二进制文件，无法预览文本内容。」、`b199r1b-emptynote.png` 逐字「这个文件是空的。」；`b199r2-rarlist.png` `.rar` 列出 `docs` / `root.txt`，`b199r2-rartitle.png` 预览标题逐字 `root.txt` ＋ 副标题「6 B · UTF-8」；`b199r4-root.png` 合法空归档显示空态逐字「这个归档文件夹是空的」；`b199r5b-toast.png` / `b199r6b-toast.png` 错误提示逐字「无法打开归档」＋「这个归档文件无法读取，可能已损坏或不是受支持的格式。」；`b199r7b-toast.png` 逐字「无法打开归档」＋「这个归档条目已加密，需要密码才能读取。」；见 §6.12.5 批次 199 证据段）；**批次 200**（`_acceptance/b200-archive/`：归档**解压写操作**在 `.zip` 与 `.rar` 上的真机覆盖 —— 整包解压 / 选区解压 / 解压到同名文件夹 / 覆盖确认条（含「取消 ⇒ 零写入」）/ 失败分支五类，`.zip` 夹具 `sample.zip`（`payload/data/notes.txt`、`payload/data/extra.bin`、`top.txt`）、`.rar` 夹具 `bundle.rar`（`docs/readme.txt`、`root.txt`）、失败分支夹具 = `sample.zip` ＋ 目标目录里与归档内文件夹同名的 `payload` **文件**（写目录时撞车 ⇒ 后端拒绝）；`b200r1-run1-toast.png` 解压成功 toast 逐字「解压完成」＋「已解压 3 项到 …」；`b200r2-run1-sel.png` 选中 `payload` 目录后只落盘 2 项（不含 `top.txt`）⇒ 选区语义成立；`b200r3-run1-toast.png` 同名文件夹落盘 `sample/` 三个文件；`b200r4-run1-toast.png` `.rar` 整包落盘 2 项、`b200r5-run1-toast.png` `.rar` 同名文件夹落盘 `bundle/`；`b200r6-run2-confirm.png` 页底覆盖确认条（取消 / 覆盖）与 `b200r6-run2-cancel.png` 点「取消」后确认条消失且盘上文件与第一次解压逐字一致；`b200r7-run1-toast.png` 失败分支 toast 逐字「解压失败」＋「目标文件夹无法创建，请检查路径或权限。」；见 §6.12.5 批次 200 证据段）；**批次 204**（见 §6.12.5 批次 204 证据段：选中条目可「重命名」「删除」，写回归档本体；zip 与 tar 家族支持，加密 / 7z / rar 明确中文拒绝）；**批次 205**（见 §6.12.5 批次 205 证据段：归档内「新建目录」写回 zip / tar 家族归档本体，根与子目录新建、同名冲突 / 非法名 / 加密 zip / 7z / rar 明确中文拒绝；`RemoteNameDialog` 错误行换行显示完整长句）；**批次 206**（见 §6.12.5 批次 206 证据段：tar 四后缀写操作、两种加密 zip 写拒绝、嵌套目录改名与删除、新建目录非法名与中文路径九轮真机；并修复「删除隐式目录最后一个条目后重载失败」缺陷） |
| 归档密码对话框 | 窗口层浮层（`archive-password-dialog.slint`，面板 512×224，整窗居中，自带遮罩）：标题「输入密码」＋说明行＋掩码密码输入框（`InputType.password`）＋错误行＋「取消」「确定」＋右上角关闭 X | 否（窗口层浮层，不属 §6.12.1 的遮罩两段） | 加密归档（AES zip 的加密条目 / 7z / rar 加密头）需要密码时自动弹出：打开归档、预览条目、解压三条路径都走这里，打开即聚焦输入框、Enter 确认；密码错误时错误行显示「密码不正确，请重新输入。」、输入框清空、面板不关，可重试；「取消」/ X / 点遮罩关闭并放弃本次操作；正确密码后继续原来的动作（打开 / 预览 / 继续解压），密码只留在内存、不落盘 | **批次 201**（见 §6.12.5 批次 201 证据段）；**批次 202**（见 §6.12.5 批次 202 证据段：7z 加密头 / 7z 加密条目 / rar5 成员加密 / zip 传统 ZipCrypto 四类夹具 ＋「解压到…」自定义目标目录路径六轮真机）；**批次 203**（见 §6.12.5 批次 203 证据段：四类加密样本解压写盘真机 r1–r5 ＋ 绝对路径目标目录 ＋ 不存在目录提示） |
| 扩展详情页 | 内容区（`active-page == "extension"`）：顶部 48px 栏（「返回」＋扩展名＋`id · 版本 x`＋「已启用 / 已停用」徽标），下方可滚动只读正文（`extension-page.slint`） | 否（内容区页面，不属 §6.12.1 的遮罩两段） | 在设置页「拓展功能」分类点已安装扩展行进入本页；正文按段展示描述 / 发布者 / 许可证 / 分类 / 权限 / 激活事件 / 贡献命令 / 仓库 / 本地来源 / 安装时间 / 自动更新；点「返回」回到设置页「拓展功能」分类 | **批次 192**（见 §6.12.5 批次 192 证据段） |
| 快速访问页 | 内容区（`active-page == "dashboard"`，`dashboard-page.slint`）：顶部 48px 标题栏（「快速访问」），左侧 220px 分类列（「全部」＋用户自建的收藏分类，每行带条目数；另有「未分类」虚拟分区，收分类被删后落空的收藏，有内容时才出现），右侧收藏条目列（图标＋名称，顶部显示「共 N 项」/「没有收藏项」） | 否（内容区页面，不属 §6.12.1 的遮罩两段） | 在左轨点「快速访问」进入本页（**批次 212 之前该入口没有对应页面 ⇒ 内容区空白**）；点左侧分类行切换右列条目；点右侧收藏条目 ⇒ 导航器页跳到该目录并弹 success toast「已打开收藏」；目标不是目录时弹 error toast「打开失败」 | **批次 212**（见 §6.12.5 批次 212 证据段） |
| 关于页 · 在线更新区 | 内容区（设置页「关于」分类，about 卡内新增「在线更新」区：分隔线 ＋ 标题 ＋ 状态行 ＋「检查更新」按钮 ＋「查看发布页」/「查看更新说明」按钮（仅在发现新版本时出现）＋ 更新说明正文） | 否（内容区页面，不属 §6.12.1 的遮罩两段） | 点「检查更新」异步联网查版本：已是最新 ⇒ 状态行「已是最新版本（X）」＋ success toast；发现新版本 ⇒ 状态行「发现新版本 X（来源 Y）」＋ 发布页 / 更新说明按钮出现，点「查看发布页」交给系统浏览器、点「查看更新说明」进变更日志页（批次 190 的内嵌页）；检查失败 ⇒ error toast「检查更新失败」＋ 状态行「检查失败：…」 | **批次 193**（见 §6.12.5 批次 193 证据段） |
| 设置页内的一切控件 | 独立路由 | 否（气泡只存在于导航器页） | 正常生效 | 批次 144 t8 / t9（进设置页整窗 `54,48,1280,720` diff `changed=1900 mean=34.99`；切「外观」diff `changed=238 mean=4.15 max=634`；打开主题下拉 `1050,180,1270,480` diff `changed=731 mean=48.73 max=599`，选「深色」后同区 diff `changed=1064 mean=606.73 max=621`、整窗 diff `changed=3234 mean=607.66 max=622`；通用页打开视图下拉同区 diff `changed=392 mean=34.92 max=634`，选「网格」后同区 diff `changed=402 mean=35.99 max=634`）；批次 145 t3–t8（其余分类与控件逐项：通用页「显示隐藏文件」toggle 区 `1180,239,1250,283` diff `changed=52 mean=89.56 max=482`；快捷键页 6 个开关各在 `1180,195/251/307/363/419/475..519` 区 `changed=52 mean=89.56 max=482`；搜索页三组 stepper 各点「＋」三次：扫描深度区 `1128,344,1240,376` `changed=6 mean=14.09 max=623`、结果限制区 `1128,416,1240,448` `changed=1 mean=1.09 max=233`（偏移 2 px 复采 `changed=3`）、自动重建索引周期区 `1128,488,1240,520` `changed=4 mean=3 max=222`，帧 `b145t4r-period-plus.png` 显示 扫描深度 12 / 结果限制 80 / 自动重建索引周期 1485 分钟；并行扫描开关区 `1180,203,1250,247` `changed=52 mean=89.56 max=482`，关掉「空闲时自动重新索引」后卡片区 `260,120,1260,560` `changed=363 mean=9.57 max=599`；数据存储页「显示驱动器」开关区 `1180,184,1250,218` `changed=46 mean=95.67 max=482`，点「清除缩略图缓存」后 toast 区 `changed=1605` 且缓存标签区 `290,340,900,366` `changed=28 mean=10.61 max=634`；选项卡页「默认目录」卡片点「更改」弹对话框区 `380,240,900,480` `changed=910 mean=69.57 max=634`、点取消后同区 `changed=0`、点「重置」弹 toast 区 `changed=1608 mean=36.37 max=599`；关于页整页 `changed=1423 mean=29.73 max=650`，点「复制版本信息」弹 toast 区 `changed=1608 mean=31.5 max=599`；统计页整页 `changed=1969 mean=35.67 max=650`，切「远程」后占位卡 vs 统计卡 `260,120,1260,260` `changed=337 mean=16.67 max=634`，再切「实验性」/「拓展功能」左轨高亮区 `54,350,260,480` / `54,380,260,510` `changed=732 / 728` 而卡片区 `270,120,1260,260` 均 `changed=0`，三分类共用同一「尚未接入」占位卡）；**批次 146**（默认目录对话框「确认保存」路径）：「选项卡」页点「更改」弹对话框区 `380,240,900,480` `changed=910 mean=69.39 max=634`；点「保存」后 toast 区 `890,620,1270,715` `changed=1592 mean=33.65 max=599`（帧 `b146t5-after-save.png` 肉眼确认绿勾「已保存默认目录」＋路径）、标签行区 `292,233,1036,253` `changed=138 mean=57.87 max=634`（标签刷新为**键入后**的路径）；键入非法路径走 error 分支「保存失败 / 目录不存在」且**已存值不被覆盖**；**Enter 仅在路径输入框有焦点时生效**（未聚焦时对话框不关闭、无 toast、不落盘）；重启后标签回读所存路径；**批次 147**（外部拉起类按钮 ＋ 统计页「打开数据目录」）：自动播放「打开」⇒ 系统设置前台（`ApplicationFrameHost` / 标题「设置」，UIA 命中「自动播放」5 处，toast「已打开自动播放设置 / ms-settings:autoplay」）；关于页 GitHub 仓库 / 更新日志 / 问题反馈三链接 ⇒ 系统默认浏览器（Edge）新标签（标题 `kizemo/FluxFile: …` / `FluxFile/CHANGELOG.md at main · kizemo/FluxFile …` / `Issues · kizemo/FluxFile`），toast「已打开链接 / <url>」，标签已关闭并复位；统计页「打开数据目录」**实为应用内跳转导航器页**（地址栏指向 user-data 目录 ＋ toast「已打开数据目录」，无外部窗口新增，见 §6.12.6 更正）；**批次 148**（默认目录对话框 Enter 焦点）：打开即聚焦路径输入框并全选预填路径，不点输入框直接 Enter ⇒ 保存成功 toast 与落盘 `nativeShell.defaultDirectory`（t1）；直接键入替换预填、Enter 走 error 分支且设置不变（t2）；点输入框 ＋ 点「保存」回归通过（t3）；**批次 149**（默认目录对话框边界补测）：Esc 不关闭（对话框区 / toast 区 vs 开框均 `changed=0`，t1）；带空格路径 Enter 保存成功（`DEFAULT_DIR_JSON=…\b149-dialog-edges\fixture with spaces`，t3）；清空后 Enter 写回空串恢复默认目录（t4）；手动 Ctrl+A 未验（t2）；**批次 151**（先最小化占用前台的窗口后重跑）：手动 Ctrl+A 全选替换预填（`typed-crop.png` 只显示 `manual`），Enter ⇒ error toast「保存失败 / 目录不存在或不是文件夹」、`DEFAULT_DIR=<ABSENT>`、settings 未变（`F04AB387…`） |

#### 6.12.5 实现约束（改这块代码前必读）

1. **遮罩只允许两段**（左轨 ＋ 标题栏）。新增第三段前必须先在本表补一行，说明新段的元素清单与「关气泡 ＋ 不激活」的结论。
2. **改 `Metrics.control-button-width` 或窗口动作按钮数量时**，必须同步改 `app-shell.slint:536` 的 `Metrics.control-button-width * 3`，否则 §6.12.1 的右边界与实际不符（要么按钮又被盖住，要么多出一条无效空隙）。
3. **「被覆盖 ⇒ 只关气泡 ＋ 不激活」是刻意保留的行为**（§6.11.3 第 3 条），本表只是把它展开成全量清单；不要顺手改成「关气泡 ＋ 触发」。
4. **新增任何可点元素时**，必须在 §6.12.3 / §6.12.4 补一行，**并同步 §6.12.7 的机器清单**（`TouchArea` 声明数与「对应条目」引用）；本表是「遮罩覆盖」的唯一权威清单，不要另起一份。`npm run verify:scrim` 每次提交前把 §6.12 与 `src-tauri/ui/**/*.slint` 对账：改了 `.slint` 忘了改规格 ⇒ 门禁直接红。
5. **改左轨结构（页数 / 顺序 / 高度）时**，§6.12.3 第 7–13 行的 y 坐标（`76 + 40×(i−1)`）会变，需要同步。
6. **批次 153 起，左轨「个人资料」不再是路由页**：点击不再切页，改为展开侧栏悬停面板（与批次 152 的「驱动」同口径）。`native_ui.rs` 的 `ACTIVE_PAGES` 已去掉 `"personal"`（`--native-ui-active=personal` 作废，退回导航器页），`app-shell.slint` 的 `select-page` 对 `page == "drives" || page == "personal"` 直接 return。**改左轨导航项时必须同步这两处**，否则会出现「点了没反应」或「切到一个空占位页」。
7. **批次 155 起，远程连接的新增 / 编辑 / 删除都在原生壳里做**：① 表单与删除确认面板挂在**窗口层**（`app-shell.slint`），**不放页内** —— 页内弹层会被窗口遮罩盖住（`combobox.slint` 的注释已写明这一点）。② **协议用芯片行，不用下拉**（同样是怕页内 popup 被 scrim 盖住）；网盘四家协议**不进表单**（凭据是 cookie / OAuth 会话，由登录流程创建），编辑网盘连接会被拒（提示「网盘连接由登录流程创建，请到设置页管理。」），但**删除网盘连接允许**（批次 166 起删除会同时删掉应用数据目录里的 DPAPI 密文条目，网盘会话随之失效）。③ **写盘顺序是硬约束**：新设密码时先写 DPAPI 密文（`save_credential`，键＝连接 id），后写连接表 JSON（临时文件 ＋ rename）；**清空密码 / 删除连接时先写表、后删密文**，密文删失败只记日志、不抛错。④ **密码框留空 ＝ 不改动已保存的密码**（编辑时不回读明文密码）；**批次 166 起**编辑已有密文的连接时表单多一行「清空已保存的密码」，勾选后保存＝清掉密文并把连接表 `credentialKey` 置空（与旧版 Vue `clearPassword` 同语义：勾选优先于同时输入的密码）；**密文一律落在应用数据目录（`%APPDATA%\com.fluxfile.app\remote-credentials.json`）**，与 `registry::resolve_connection` 和 Tauri 命令的读取目录一致；旧构建误写到 `user-data\remote-credentials.json` 的遗留密文在保存新密码 / 清空密码 / 删除连接时一并清除。⑤ 连接表用 `serde_json::Value` 读写，**只改 `connections` 数组**，未知的顶层键原样保留。⑥ 共享 crate 的错误文案里「请到设置页重新保存一次密码」在 `native_ui.rs` 层改写成「请到「远程位置」页的连接表单里重新保存一次密码。」—— **只改原生层**，Vue 端文案仍指向设置页。
8. **批次 158 起，远程传输的取消与覆盖冲突归原生壳管理**：① 取消令牌 `remote::TransferCancel` 随 `TransferOptions` 传入 `upload_many_controlled` / `download_many_controlled`；检查点 = 文件之间 / 目录递归每层 / FTP·FTPS·SFTP 分块上传的块间（网盘协议只在文件边界生效；下载是整份读进内存，取消在读完该文件后生效）；块间取消后半截的远端文件由 `transfer` 调 `remove_path` 尽力删除（**批次 160 更正：批次 159 记的「SFTP 取消后远端残留半截文件」结论**作废** —— 那一轮的证据来自一个自身有缺陷的验收夹具（写句柄把返回长度当状态码发回，客户端把上传判成「写失败」、根本没进取消分支），不能证明产品缺陷；FTP / FTPS 取消删除半截远端文件的结论不受影响，见批次 160 证据段**）；② 冲突询问器 `remote::ConflictResolver` 在**传输线程**同步调用：原生实现 `NativeConflictResolver` 经 `invoke_from_event_loop` 打开对话框，再阻塞在 `mpsc::Receiver` 上等 UI 回调回话（事件循环不被阻塞）；`OverwriteAll` 由 `ConflictGate` 记住，后续冲突不再询问；③ 冲突对话框只对**同名文件**询问，目录同名仍走「合并且记 `already_exists`」；④ Esc / 点遮罩 = 取消整个传输（`ConflictDecision::Cancel`），选「跳过」记 `user_skipped`；⑤ 文件选择器被用户关掉时必须把 `remote-progress-text` 清空并把 `remote-transfer-running` 复位（批次 157 的遗留缺陷，本批修正），传输期间删除按钮的 `TouchArea` 也必须带 `!root.transfer-running`；⑥ UI 标准（ui-ux-pro-max 检索「confirmation dialog destructive action」「modal dialog keyboard focus escape」）：对话框点名具体条目、按钮用动作本身命名（不用「是 / 否」）、安全选项「跳过」为主按钮、破坏性「覆盖」用 destructive 色且不作默认、Esc 可关闭。
9. **批次 165 起，网络驱动器由原生壳管理**：① 挂载面板挂在**窗口层**（`network-mount-dialog.slint`，`app-shell.slint` 的 `network-mount-visible` 控制显隐，属性名不与同名回调 `network-mount-open` 冲突），设置页「远程」分类是上下两张等分卡片（`remote-card-height = (页面高 − 101 − 12) / 2`）：上「已信任的主机」、下「网络驱动器」（刷新 / 添加网络驱动器 / 每行名称·路径·容量 / 卸载）；② 协议固定 SMB（Windows 口径），主机与共享名必填、盘符（留空由后端 `net use *` 分配）与用户名 / 密码可空；③ 扫描 / 挂载 / 卸载全部在后台线程执行并经 `invoke_from_event_loop` 回写，扫描期间 `network-scan-running` 防重入；④ `refresh_drive_models` 同时刷新滑轨与设置页的驱动器模型（`drive_type == "Network"` 过滤），启动 / 挂载成功或失败 / 卸载 / 点刷新 / 面板跳转时调用；⑤ 左轨远程悬停面板「网络驱动器」项不再弹占位 toast，改为关面板 → 切设置页 → `remote` 分类 → 刷新已信任主机与驱动器模型；⑥ UI 标准：挂载失败或校验失败时错误行留在面板里、字段内容不丢（打开时清空字段并自动扫描，聚焦主机输入框），Esc / 点遮罩 / X / 取消都关闭面板。
10. **批次 170 起，递归删除目录部分失败时由窗口层清单对话框展示完整失败列表**：`remote-remove-failures-dialog.slint`（面板 560×440，整窗居中，自带遮罩；标题「删除部分失败」、汇总行「已删除 N 项，M 项没删掉。」、`Flickable` 限高 300px 逐条列出路径（`overflow: elide`）与原因（`wrap: word-wrap`）、底部「知道了」按钮；恰好 3 个 `TouchArea`）。它挂在 `app-shell.slint` 窗口层、紧跟 `RemoteHostkeyDialog` 之后；与其它 remote 窗口层弹层一样**同一时刻只开一个**（Escape 分支顺序：`network-mount-visible` → `remote-hostkey-open` → `remote-remove-failures-open` → `remote-conflict-open` → …）。Rust 侧 `finish_remote_write` 的 `Removed(report)` 部分失败分支保留逐条 `eprintln!` 与 warning toast，并把 `report.failures` 经 `removal_failure_rows` 映射进模型、设 `remote-remove-failures-removed = report.removed` 并打开对话框，随后照旧 `open_remote_directory` 重载列表；`on_remote_remove_failures_dismissed` 只关面板并清空清单，**不清 warning toast**（toast 自行超时消失）。
11. **批次 171 起，窗口层对话框必须把焦点还给快捷键作用域**：键盘快捷键挂在 `app-shell.slint` 的 `shortcut-scope := FocusScope`（L1565，初始焦点由 Window 的 `forward-focus` 给到）。带文本输入的窗口层对话框（`dialog-visible`、`remote-form-open`、`remote-name-open`、`network-mount-visible`）打开时焦点被输入框抢走，关闭后必须 `shortcut-scope.focus()` 归还，否则 Esc / F5 / Backspace / Alt+方向 / Ctrl+A 等快捷键全部失活（批次 170 真机 p2 的首证）；不带文本输入的窗口层对话框（`remote-remove-failures-open`、`remote-hostkey-open`、`remote-conflict-open`、`remote-delete-open`、`remote-entry-delete-open`）打开时应把焦点主动交给 `shortcut-scope`，保证 Esc 可用。这 9 个 `changed` 块集中在 `app-shell.slint` L1682–1733，由 `scripts/verify-slint-ui.mjs` 第 8 项静态断言（`FOCUS_RETURN_ON_CLOSE` / `FOCUS_ON_OPEN`，随 `npm run check` 默认执行）兜底 —— **新增或改名窗口层对话框时必须同步这两个名单**，否则门禁红。**不要**把整窗内容包进持久 `FocusScope`（输入时快捷键会误触发）。Escape 分支顺序不动（`network-mount-visible` → `remote-hostkey-open` → `remote-remove-failures-open` → `remote-conflict-open` → `remote-name-open` → `remote-entry-delete-open` → `remote-delete-open` → `remote-form-open` → 悬停面板 → 快捷键）。

**真机证据（批次 141，release 5.1.3 打包产物）**：`release/local-builds/FluxFile_5.1.3_x64-setup.exe`（51,407,340 B，SHA256 `33AE88788817E99B1658EE919CDCBBE243C475886898B44C8B9E9D9A874286F9`）静默 `/S` 安装后，用原生壳取证。本机 DPI 168 / 缩放 ×1.75，客户区 **2240×1260 物理像素**（= 1280×720 逻辑像素），桌面 `Default`，五轮 `app.err` 均 **0 B**。夹具 `C:\Users\Duanyi\zzz-b141-bubble` 含**子目录** `s01`–`s06` ＋ `sub`。

| 轮次 | 操作 | 观测 | 结论 | 帧 |
| --- | --- | --- | --- | --- |
| **t0**（阳性对照） | 气泡**未开** → 点左轨「快速访问」`(27,116)` 物理 `(47,203)` | 左轨第 2 个图标高亮 ＋ 内容区切到 dashboard 占位页 | 同坐标点击**确实能生效** ⇒ 后面 t3 的「路由不变」才可判为「被遮罩吃掉」 | `_acceptance/b141-scrim-coverage/b141t0/b141t0-control-dashboard.png` |
| **t1** | 点地址栏 → 键入 `s0`（气泡开、列出 s01–s06 六条建议）→ 点最小化 `(W−115,24)` | `IsIconic=True`、窗口矩形移到 `(-32000,-32000)`、**进程仍在** | 最小化**不被覆盖** | `b141t1/b141t1-bubble-open.png`（气泡真实打开）；最小化后的整窗帧 `b141t1-step6.png` 仅 1290 B（窗口已最小化，**该帧不可作视觉证据**，判定以 `IsIconic` ＋ 进程存活为准） |
| **t2** | 气泡开 → 点次级工具栏「搜索」`(W−160,24)` | 窗口尺寸不变、**气泡关闭**、搜索面板未开、地址栏草稿作废（恢复 `C:\Users\Duanyi\zzz-b141-bubble`） | 搜索按钮**被覆盖**（点击被遮罩吃掉，只关气泡） | `b141t2/b141t2-step6.png`（整窗）、`b141t2/b141t2-after-search.png`（地址栏放大对照） |
| **t3** | 气泡开 → 点左轨「快速访问」`(27,116)` | **气泡关闭** ＋ 草稿作废 ＋ **路由仍在导航器页**（未切到 dashboard） | 左轨**被覆盖**（对照 t0） | `b141t3/b141t3-step6.png`（整窗）、`b141t3/b141t3-after-rail.png`（地址栏放大对照） |
| **t4** | 气泡开 → 点关闭 `(W−23,24)` | `Get-Process fluxfile` 计数 **0**、窗口 `visible=False` | 关闭按钮**不被覆盖**（进程退出） | `b141t4/b141t4-step2.png`（气泡开）；进程已退出，故无末帧 |

配套证据：Rust 定向单测 `cargo test --lib native_ui::tests` → **17 passed / 0 failed / 2109 filtered out**（5 条新增，日志 `reports/cargo-test-b141.log`）；用户数据每轮「先杀进程 → 再 restore」后 `manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6251123`，`user-stats.json` 回到 **32604 B** / SHA256 `452D5BDC58021CCD6E2BB7223B3182502DA6C40A3A646DA1008C4C7D9CE85730`（与验收前盘上真值逐字节一致），restore 多余文件只 MOVE 到 `_acceptance/b141-scrim-coverage/moved-extra-files`，**不做永久删除**；验收驱动脚本 `.superpowers/sdd/b141-accept.ps1`，逐轮日志 `reports/b141t0.log`–`reports/b141t4.log`，总日志 `reports/b141-accept.log`。

**真机证据（批次 143，release 5.1.3 重新打包产物，补齐 §6.12.3 的几何行）**：`release/local-builds/FluxFile_5.1.3_x64-setup.exe`（51,406,132 B，SHA256 `29C85CD0BFA39A36862DC0575BA13628683B776FBEC83C527F4AD4A54EAF9FED`）静默 `/S` 安装后（安装文件 `D:\Program Files\FluxFile\fluxfile.exe` 102,920,704 B，SHA256 `20F5EB434A436A7AE579C2854B40EDDBBAE1FE8BDDD6C2B09D0BCAD8F944DFB0`，mtime 2026-12-24 21:19:46），用原生壳 `--native-ui --native-ui-dir=…\b143-scrim-evidence\fixture` 取证。本机 DPI 168 / 缩放 ×1.75，客户区 2240×1260 物理像素（= 1280×720 逻辑像素），桌面 `Default`，九轮 `APP_ERR_BYTES=0`。夹具在仓库内 `_acceptance/b143-scrim-evidence/fixture`（`s01`–`s06` ＋ `sub`）。

判定口径：每轮先点地址栏并键入 `s0` 打开建议气泡（`bubble-open` vs `base` 地址栏区 `300,56,900,84` diff：`changed=106 mean=32.57 max=620`），再点目标；「遮罩命中」的判据是 **点击后整帧与开气泡前基线在内容区 / 地址栏区 diff 均为 `changed=0 mean=0 max=0`**（气泡关闭、草稿作废、目标未执行），且每轮尽量配**阳性对照**（气泡已关后同坐标再点一次，整帧 diff 显著变化）。帧与日志：`_acceptance/b143-scrim-evidence/<轮次>/`、`reports/<轮次>.log`。

| 轮次 | 目标（命中中心逻辑坐标） | 遮罩点击后 vs 基线 | 阳性对照（无气泡再点同坐标） | 结论 | 帧目录 |
| --- | --- | --- | --- | --- | --- |
| **t4** | 标题栏 · 分享 `(W−224,24)` | 内容区 `54,110,1280,680` diff 0；地址栏 diff 0；窗口尺寸不变 | 三按钮无回调，阳性对照不可观测（见 §6.12.3 说明） | 被遮罩覆盖：只关气泡 ＋ 草稿作废，无弹层 | `_acceptance/b143-scrim-evidence/b143t4/` |
| **t5** | 标题栏 · 状态中心 `(W−192,24)` | 同 t4（diff 全 0） | 同上 | 同上 | `b143t5/` |
| **t6** | 标题栏 · 搜索 `(W−160,24)` | 同 t4（diff 全 0） | 同上 | 同上 | `b143t6/` |
| **t7** | 左轨 · 导航器 `(27,76)`（以 `--native-ui-active=dashboard` 启动） | 先无气泡点 `(27,76)` ⇒ 切到导航器（vs dashboard diff `changed=2749 mean=41.87`）；再开气泡点同坐标 ⇒ 整帧 = 导航器基线（diff 0），地址栏 diff 0 | 先点切页本身就是坐标阳性对照 | 被遮罩覆盖：只关气泡 ＋ 草稿作废，路由不变 | `b143t7/` |
| **t9** | 左轨 · 个人资料 `(27,156)` | 内容区 diff 0；地址栏 diff 0 | 同坐标再点 ⇒ 切到个人资料页（diff `changed=2749 mean=41.87`） | 同 t7 | `b143t9/` |
| **t10** | 左轨 · 打开远程位置 `(27,196)` | 内容区 diff 0；地址栏 diff 0 | diff `changed=2749 mean=41.98` | 同 t7 | `b143t10/` |
| **t11** | 左轨 · 驱动 `(27,236)` | 内容区 diff 0；地址栏 diff 0 | diff `changed=2749 mean=41.94` | 同 t7 | `b143t11/` |
| **t12** | 左轨 · 底部展开 / 收起开关 `(27,H−64)` | 左轨区 `0,110,196,680` diff `changed=13 mean=0.25 max=35`（1800 采样，≤0.7%，属个别采样点边缘抖动）；地址栏 diff 0 | 同坐标再点 ⇒ 左轨展开为 196px（同区 diff `changed=297 mean=21.13 max=642`） | 被遮罩覆盖：未展开，只关气泡 | `b143t12/` |
| **t13** | 左轨 · 底部设置齿轮 `(27,H−32)` | 内容区 diff 0；地址栏 diff 0 | 同坐标再点 ⇒ 进入设置页（diff `changed=1728 mean=33.01 max=650`） | 同 t7 | `b143t13r/`（首次 `b143t13` 因启动后立即输入未落地、气泡未开而未采信；加 3000 ms 启动等待重跑为 `b143t13r`） |

批次 143 每轮「先杀进程 → 再 restore」：`RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6251123`，`user-stats.json` 回到 32604 B / SHA256 `452D5BDC58021CCD6E2BB7223B3182502DA6C40A3A646DA1008C4C7D9CE85730`（与验收前真值逐字节一致）；验收驱动 `.superpowers/sdd/b143-accept.ps1`、探针 `.superpowers/sdd/b143-probe.ps1`、用户数据 `.superpowers/sdd/b143-userdata.ps1`，逐轮日志 `reports/b143t4.log`–`reports/b143t13r.log`，总日志 `reports/b143-accept.log`（`t13r` 单独日志 `reports/b143t13r.log`）。

**真机证据（批次 144，复用 release 5.1.3 安装产物，补齐 §6.12.4 的几何行）**：本批**源码零改动**（`.slint` / Rust / Vue 均未改）⇒ 不重新打包，直接复用批次 143 已安装的 `D:\Program Files\FluxFile\fluxfile.exe`（**102,920,704 B**，mtime 2026-12-24 21:19:46，ProductVersion 5.1.3，SHA256 `20F5EB434A436A7AE579C2854B40EDDBBAE1FE8BDDD6C2B09D0BCAD8F944DFB0`，2026-12-24 盘上回读一致）与同一安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe`（51,406,132 B，SHA256 `29C85CD0BFA39A36862DC0575BA13628683B776FBEC83C527F4AD4A54EAF9FED`）。本机 DPI 168 / 缩放 ×1.75，客户区 2240×1260 物理像素（= 1280×720 逻辑像素），桌面 `Default`，主九轮＋补两轮共 11 轮 `APP_ERR_BYTES=0`。夹具在仓库内 `_acceptance/b144-content-evidence/fixture`（`d01`–`d03` 目录、`clip01.mp4` 2048 B、`hole01.txt`（Hidden）、`note01.txt`、`pic01.png` 32×32 红；`showHiddenFiles=True` ⇒ 列表共 7 项）。

判定口径：每轮先截无气泡基线 `base` → 点目标 → 等 1000–1800 ms 截帧 → 在逻辑坐标矩形上做 diff（逐像素 RGB 差之和 >24 计 changed；探针 `Get-FrameDiff` 按面积自动选采样步长：≥200000→step 16、<200000→step 8、<50000→step 4；物理 = 逻辑 × 1.75）。**两处阴性观测的定案必须写明**：① t3 主轮对「显示项目」浮层内 402,320 px² 的大矩形用了 step=16，细文字差被采样跳过，报 `changed=0` 属**假阴性** —— 视觉核对 `b144t3-display-toggle.png` 列表确实只剩 4 个文件、状态栏「共 4 项 · 2.2 KB」，故补轮 t3b 改用 step=4 小块重测，得到下表数值；② t5 主轮点的是当前档「紧凑」（截图该行已打勾、状态栏标签「密度：紧凑」）⇒ 无变化属预期，补轮 t5b 改点「标准」复核。浮层坐标经 slint 公式核算吻合（显示浮层 `popup-x=792 popup-y=448 popup-height=190`、行 0 中心 `(892,491)`；密度浮层 `x=544 y=531 popup-height=160`、行 0 中心 `(604,574)`、行 1 中心 `(604,604)`）。

| 轮次 | 操作 | 关键 DIFF（逻辑坐标，vs 对照帧） | 结论 | 帧目录 |
| --- | --- | --- | --- | --- |
| **t1** | 点地址栏键入 `s0` 开气泡 → 点视图「网格」→ 再点「列表」 | `bubble-open vs base` 地址栏区 `300,56,900,84` `changed=102 mean=30.79 max=620`；点「网格」后内容区 `294,110,1000,680` `changed=186 mean=29.8 max=581`、地址栏区 `changed=47 mean=4.01 max=453`；`bubble-open vs after-grid` 地址栏区 `changed=149 mean=34.8`；点「列表」后内容区 `changed=36 mean=1.22 max=55` | 地址栏与视图切换**不被覆盖**，正常切换 | `_acceptance/b144-content-evidence/b144t1/` |
| **t2** | 开气泡 → 点信息面板开关隐藏 → 再点 `(W−20,69)` 复原 | 隐藏后右区 `1000,48,1280,720` `changed=548 mean=28.28 max=523`、地址栏区 `changed=162 mean=36.93 max=620`（地址栏加宽、字段仍留 `s0` 草稿）；再点后右区 vs 基线 `changed=0` | 信息面板开关**不被覆盖**，开合正常 | `b144t2/` |
| **t3** | 开气泡 → 点状态栏「显示项目」→ 点「显示文件夹」 | 浮层区 `780,440,1010,650` `changed=295 mean=33.86 max=634`；切掉后浮层区 `changed=304 mean=35.07 max=634`；大矩形 `294,110,1000,680` 报 `changed=0`（step=16 假阴性，见 t3b） | 菜单弹出与复选切换正常（数值以 t3b 为准） | `b144t3/` |
| **t3b**（补轮） | 同上，改 step=4 小块并再点一次复原 | 切掉后内容区 `290,130,560,300` `changed=74 mean=7.61 max=637`、`290,300,560,470` `changed=78 mean=10.01 max=634`；浮层区 `changed=304 mean=35.07 max=634`；再点一次后 `290,130,560,300` 与状态栏区 `294,692,470,720` 均 `changed=0` | 显示项目复选生效且可复原，菜单正常关闭 | `b144t3b/` |
| **t4** | 开气泡 → 点状态栏「排序」→ 点「大小」 | 浮层区 `550,550,770,700` `changed=144 mean=17.4 max=634`；点「大小」后 vs 浮层帧 `changed=144`；标签区 `630,690,770,720` `changed=14 mean=13.06 max=463` | 排序菜单弹出与选中正常 | `b144t4/` |
| **t5** | 开气泡 → 点状态栏「密度」→ 点行 0「紧凑」 | 浮层区 `530,520,680,700` `changed=101 mean=24.79 max=634`；点「紧凑」（当前档）后同区 `changed=101`（仅关菜单，档位不变，属预期） | 菜单弹出正常；点当前值无变化，见 t5b | `b144t5/` |
| **t5b**（补轮） | 同 t5，改点行 1「标准」 | 选中后 vs 浮层帧 `530,520,680,700` `changed=101 mean=24.84 max=634`；vs 基线内容区 `290,130,560,300` `changed=61 mean=6.57 max=637`、`290,300,560,470` `changed=119 mean=15.5 max=637`；状态栏标签区 `530,692,700,720` `changed=9 mean=8 max=444` | 密度切换生效，标签变为「密度：标准」 | `b144t5b/` |
| **t6** | 开气泡 → 右键首行 `(400,158)` → 点「复制路径」→ 点 toast 关闭 | 菜单区 `390,150,560,320` `changed=109 mean=20.07 max=637`；复制后 vs 菜单帧 `changed=109`；toast 区 `890,620,1270,715` `changed=210 mean=26.07 max=634`；点关闭 `(W−40,H−64)` 后 vs 基线 `changed=0 mean=0 max=0` | 右键菜单项生效、toast 在**右下角**、可关闭 | `b144t6/` |
| **t7** | 开气泡 → 右键首行 → 点「打开路径」→ 分别用 X / 取消 / 遮罩 / 确认关闭 | 对话框区 `380,240,900,480` `changed=1725 mean=82.21 max=634`；四种关法后同区 vs 基线均 `changed=0 mean=0 max=0` | 模态对话框正常交互；确认键按预填当前目录导航并弹 toast，内容区不变 | `b144t7/` |
| **t8** | 进设置页 → 切「外观」→ 打开主题下拉 → 选「深色」 | 整窗 `54,48,1280,720` `changed=1900 mean=34.99`；切外观 `changed=238 mean=4.15 max=634`；打开下拉区 `1050,180,1270,480` `changed=731 mean=48.73 max=599`；选深色同区 `changed=1064 mean=606.73 max=621`、整窗 `changed=3234 mean=607.66 max=622` | 设置页控件正常生效 | `b144t8/` |
| **t9** | 设置页通用分类 → 打开视图下拉 → 选「网格」 | 进设置页默认分类 vs settings `changed=0`；打开下拉区 `1050,180,1270,340` `changed=392 mean=34.92 max=634`；选网格局区 `changed=402 mean=35.99 max=634` | 设置页控件正常生效 | `b144t9/` |

数据恢复：每轮「先杀进程 → 再 restore」，回读值 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6251123 settings_bytes=9226 settings_sha=505E31A57E91EE6D5B6F0055DFECBB1BCFD3280987F7A2B791949002025B3419 proc_final=0`、`RESTORE_STATS bytes=32604 sha=452D5BDC58021CCD6E2BB7223B3182502DA6C40A3A646DA1008C4C7D9CE85730`（与验收前真值逐字节一致），结束 `ALIVE=0`；restore 多余文件只 MOVE 到 `_acceptance/b144-content-evidence/moved-extra-files`，不做永久删除。验收驱动 `.superpowers/sdd/b144-accept.ps1` 与 `.superpowers/sdd/b144-supplement.ps1`（补轮 t3b / t5b）、探针 `.superpowers/sdd/b144-probe.ps1`、用户数据 `.superpowers/sdd/b144-userdata.ps1`；总日志 `reports/b144-accept.log`、`reports/b144-supplement.log`，逐轮日志 `reports/b144t1.log`–`reports/b144t9.log`、`reports/b144t3b.log`、`reports/b144t5b.log`。

**真机证据（批次 145，复用 release 5.1.3 安装产物，补齐 §6.12.4 的模态对话框失败分支与设置页控件行）**：本批**源码零改动**（`.slint` / Rust / Vue 均未改）⇒ 不重新打包，直接复用批次 143 已安装的 `D:\Program Files\FluxFile\fluxfile.exe`（**102,920,704 B**，ProductVersion 5.1.3，SHA256 `20F5EB434A436A7AE579C2854B40EDDBBAE1FE8BDDD6C2B09D0BCAD8F944DFB0`）与同一安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe`（51,406,132 B，SHA256 `29C85CD0BFA39A36862DC0575BA13628683B776FBEC83C527F4AD4A54EAF9FED`）。本机 DPI 168 / 缩放 ×1.75，客户区 2240×1260 物理像素（= 1280×720 逻辑像素），桌面 `Default`，主验收 8 轮（t1–t8）＋补两轮（t1r / t4r）共 10 轮 `APP_ERR_BYTES=0`。夹具在仓库内 `_acceptance/b145-dialog-settings/fixture`（`d01`–`d03` 目录、`d03\nested`、`note01.txt`、`d01\a.txt`、`d02\b.txt`）。

判定口径：同批次 144（逻辑坐标矩形逐像素 diff，RGB 差和 >24 计 changed；`Get-FrameDiff` 面积 ≥200000→step 16、<200000→step 8、<50000→step 4）。**两轮首跑未采信**：① b145t1 冷启动后右键菜单已开（菜单区 `390,150,560,320` diff `changed=109 mean=20.07 max=637`）但点「打开路径」未生效（对话框区 vs 基线 `changed=0`，随后键入落空），加长等待重跑为 b145t1r 通过；② b145t4 首跑点左轨设置齿轮未生效（整窗 vs 基线仅 `changed=26`，搜索页三组 stepper 与开关 diff 全 0），重跑 b145t4r 通过。设置页点位按 `settings-page.slint` 几何相加根偏移 `(48,48)` 与卡顶 `y=125` 核算（分类列表 x=154、y=130+36×i；卡片右内侧控件 x=`W−64`）。

| 轮次 | 操作 | 关键 DIFF（逻辑坐标，vs 对照帧） | 结论 | 帧目录 |
| --- | --- | --- | --- | --- |
| **t1r** | 右键首行 → 点菜单「打开路径」→ 点路径输入框追加 `zz-missing-dir` → 点确认 | 菜单区 `390,150,560,320` `changed=112 mean=20.55 max=637`；对话框区 `380,240,900,480` vs 基线 `changed=1725 mean=82.23 max=634`；输入区 `400,320,880,362` vs 对话框 `changed=10 mean=2.81 max=634`；确认后 toast 区 `890,620,1270,715` `changed=167 mean=21.14 max=634`、对话框区 vs 基线 `changed=0`；点 toast 关闭后 toast 区 `changed=0` | 不存在路径 ⇒ 对话框关闭 ＋ error toast「打开失败 / 目录不存在」（帧 `b145t1r-toast.png` 肉眼确认） | `_acceptance/b145-dialog-settings/`（`b145t1r-*.png`） |
| **t2** | 同上，追加含非法字符路径 `zz*bad` | 菜单区 `changed=109 mean=20.07 max=637`；对话框区 `changed=1727 mean=80.64 max=634`；输入区 vs 对话框 `changed=7 mean=1.19 max=562`；确认后 toast 区 `changed=165 mean=20.68 max=634`、对话框区 `changed=0`；关闭后 toast 区 `changed=0` | 非法路径 ⇒ 同样走 error 分支：对话框关闭 ＋「打开失败 / 目录不存在」（帧 `b145t2-toast.png` 肉眼确认） | `_acceptance/b145-dialog-settings/`（`b145t2-*.png`） |
| **t3** | 设置 → 常规 → 「显示隐藏文件」开关 → 快捷键页 6 个开关逐个点击 | 常规整窗 vs 基线 `changed=1899 mean=34.65 max=650`；开关区 `1180,239,1250,283` `changed=52 mean=89.56 max=482`；切快捷键页整窗 `changed=977 mean=13.83 max=634`；6 个开关区（y 195..519）逐个 `changed=52 mean=89.56 max=482` | 常规页与快捷键页开关逐项生效 | `_acceptance/b145-dialog-settings/`（`b145t3-*.png`） |
| **t4r** | 设置 → 搜索页 → 三组 stepper 各点「＋」3 次 → 并行扫描开关 → 关掉自动重新索引 | 进设置整窗 `changed=1899 mean=34.65 max=650`；搜索页 vs 基线 `changed=1011 mean=28.7 max=650`；扫描深度区 `changed=6 mean=14.09 max=623`（2 px 偏移复采 `changed=2`）、结果限制区 `changed=1 mean=1.09 max=233`（复采 `changed=3`）、自动重建索引周期区 `changed=4 mean=3 max=222`（复采 `changed=2`）；并行扫描区 `changed=52 mean=89.56 max=482`；自动重新索引关掉后卡片区 `260,120,1260,560` `changed=363 mean=9.57 max=599` | 三组 stepper 步进（帧 `b145t4r-period-plus.png` 显示 12 / 80 / 1485 分钟）＋两个开关均生效 | `_acceptance/b145-dialog-settings/`（`b145t4r-*.png`） |
| **t5** | 数据存储页 → 「显示驱动器」开关 → 「清除缩略图缓存」→ 关 toast | 整窗 vs 基线 `changed=1550 mean=31.97 max=650`；开关区 `1180,184,1250,218` `changed=46 mean=95.67 max=482`；toast 区 `changed=1605 mean=34.57 max=602`、缓存标签区 `290,340,900,366` `changed=28 mean=10.61 max=634`；关闭后 toast 区 `changed=0` | 开关与清除按钮生效（success toast「已清除缩略图缓存」） | `_acceptance/b145-dialog-settings/`（`b145t5-*.png`） |
| **t6** | 选项卡页 → 「默认目录」卡点「更改」→ 取消 → 点「重置」→ 关 toast | 整窗 vs 基线 `changed=1900 mean=34.66 max=650`；对话框区 `380,240,900,480` `changed=910 mean=69.57 max=634`；取消后同区 `changed=0`；重置后 toast 区 `changed=1608 mean=36.37 max=599`；关闭后 `changed=0` | 「更改」弹模态并可取消、「重置」生效（success toast「已恢复默认目录」） | `_acceptance/b145-dialog-settings/`（`b145t6-*.png`） |
| **t7** | 关于页 → 「复制版本信息」→ 关 toast | 整窗 vs 基线 `changed=1423 mean=29.73 max=650`；toast 区 `changed=1608 mean=31.5 max=599`；关闭后 `changed=0` | 复制按钮生效（success toast「已复制版本信息」，内容 `FluxFile 5.1.3`，系统剪贴板被写入一次） | `_acceptance/b145-dialog-settings/`（`b145t7-*.png`） |
| **t8** | 统计页 → 远程 → 实验性 → 拓展功能 | 统计页整窗 vs 基线 `changed=1969 mean=35.67 max=650`；远程 vs 统计卡片区 `260,120,1260,260` `changed=337 mean=16.67 max=634`；实验性 vs 远程左轨高亮区 `54,350,260,480` `changed=732 mean=25.87 max=627`、卡片区 `270,120,1260,260` `changed=0`；拓展功能 vs 实验性左轨区 `54,380,260,510` `changed=728 mean=28.09 max=627`、卡片区 `changed=0` | 三个占位分类可切换（左轨高亮变化），且共用同一「尚未接入」占位卡 | `_acceptance/b145-dialog-settings/`（`b145t8-*.png`） |

数据恢复：每轮「先杀进程 → 再 restore」，回读值 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6251123 settings_bytes=9226 settings_sha=505E31A57E91EE6D5B6F0055DFECBB1BCFD3280987F7A2B791949002025B3419 proc_final=0`、`RESTORE_STATS bytes=32604 sha=452D5BDC58021CCD6E2BB7223B3182502DA6C40A3A646DA1008C4C7D9CE85730`（与验收前真值逐字节一致），结束 `ALIVE=0`；restore 多余文件只 MOVE 到 `_acceptance/b145-dialog-settings/moved-extra-files`，不做永久删除。验收驱动 `.superpowers/sdd/b145-accept.ps1` 与 `.superpowers/sdd/b145-supplement.ps1`（补轮 t1r / t4r）、探针 `.superpowers/sdd/b145-probe.ps1`、用户数据 `.superpowers/sdd/b145-userdata.ps1`；总日志 `reports/b145-accept.log`、`reports/b145-supplement.log`，逐轮日志 `reports/b145t1.log`–`reports/b145t8.log`、`reports/b145t1r.log`、`reports/b145t4r.log`。

**真机证据（批次 146，复用 release 5.1.3 安装产物，补齐 §6.12.4 的「默认目录」确认保存路径）**：本批**源码零改动**（`.slint` / Rust / Vue 均未改）⇒ 不重新打包，直接复用批次 143 已安装的 `D:\Program Files\FluxFile\fluxfile.exe`（**102,920,704 B**，ProductVersion 5.1.3，SHA256 `20F5EB434A436A7AE579C2854B40EDDBBAE1FE8BDDD6C2B09D0BCAD8F944DFB0`）与同一安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe`（51,406,132 B，SHA256 `29C85CD0BFA39A36862DC0575BA13628683B776FBEC83C527F4AD4A54EAF9FED`）。本机 DPI 168 / 缩放 ×1.75，客户区 2240×1260 物理像素（= 1280×720 逻辑像素），桌面 `Default`，主验收 3 轮（t1–t3）＋补充 5 轮（t2r / t4 / t5 / t6 / t7）共 8 轮 `APP_ERR_BYTES=0`。夹具在仓库内 `_acceptance/b146-default-dir/fixture`（另建 `fixturetyped` 供键入测试）；release 下 `SFM_E2E_DATA_DIR` 不生效 ⇒ 用户数据走真实 `%APPDATA%\com.fluxfile.app\user-data`，每轮「先杀进程 → 再 restore」。

源码口径核对：`native_ui.rs:1766-1800` `save_default_directory`（空值 ⇒ 清空并持久化；非目录 ⇒ `push_toast("保存失败","目录不存在或不是文件夹","error")` 且**不动已存值**；有效目录 ⇒ 写 `state.default_directory`、更新标签、持久化 `KEY_DEFAULT_DIRECTORY` = `nativeShell.defaultDirectory`、toast「已保存默认目录」＋路径）；`native_ui.rs:2959-2984` `on_change_default_directory`（title「默认目录」、confirm-label「保存」、预填已存值或当前目录）；`native_ui.rs:3159-3168` `on_dialog_confirm`（`purpose == DefaultDirectory` ⇒ 转 `save_default_directory` 后 return，不会导航）；`components/modal-dialog.slint` 的 `TextInput accepted => root.dialog-confirm(root.path-text)`。

| 轮次 | 操作 | 关键 DIFF 与盘上回读 | 结论 | 帧 |
| --- | --- | --- | --- | --- |
| **t1** | 「更改」→ 点「保存」（预填有效路径） | 对话框区 `380,240,900,480` `changed=910 mean=69.39 max=634`；保存后 toast 区 `890,620,1270,715` `changed=1592 mean=33.65 max=599`；标签行区 `292,233,1036,253` `changed=128 mean=52.72 max=634`；落盘 `DEFAULT_DIR=…\b146-default-dir\fixture`、settings 9334 B / SHA `1A531121…` | 「保存」按钮生效：success toast ＋ 落盘 ＋ 标签刷新 | `b146t1-toast.png` |
| **t2 / t2r** | 「更改」→ 点输入框 → 键入 `\d01` → Enter | t2r 输入区 `400,320,880,362` vs 对话框 `changed=4 mean=0.96 max=530`，帧 `b146t2r-typed.png` 显示路径实为 `…\fixtured01` ⇒ **反斜杠被探针吞掉**（0x5C 非合法 VK）；t2 确认后 toast 区 `changed=1613`、对话框区 vs 基线 `changed=0`、标签区 `changed=0`，落盘值仍是 `…\fixture` | 键入非法路径 ⇒ error 分支「保存失败 / 目录不存在」（帧 `b146t2-toast.png` 肉眼确认红叉），**已存值不被失败分支覆盖** | `b146t2r-typed.png`、`b146t2-toast.png` |
| **t3** | 先存有效值 → 再存不存在路径 | 第二次确认后 toast 区 vs saved `changed=139 mean=18.76 max=628`（error toast）、标签区 `changed=0`、对话框区 `changed=0`（已关闭）；落盘仍是 `…\fixture` | 失败分支不改写已存值 | `b146t3-error-toast.png` |
| **t4** | 「更改」→ **不点输入框** → 直接按 Enter | 对话框区 vs 基线 `changed=910 mean=69.39 max=634`（**与开框时逐字相同 ⇒ 对话框未关闭**）、标签行区 `changed=930 mean=378.44 max=450`（整行被模态遮罩压暗）、toast 区 `changed=2280 mean=430 max=430`（整块被遮罩覆盖 ⇒ **无 toast**）；落盘 `DEFAULT_DIR=<ABSENT>`、settings 9226 B / SHA `505E31A5…` 未变 | **Enter 在路径输入框未聚焦时完全不生效**：不确认、不关闭、不落盘（帧 `b146t4-after-save.png` 肉眼确认对话框仍在、路径仍是预填值） | `b146t4-after-save.png` |
| **t5** | 点输入框 → 键入 `typed` → 点「保存」 | 输入区 `changed=5 mean=1.41 max=637`；标签行区 `changed=138 mean=57.87 max=634`；toast 区 `changed=1592 mean=33.65 max=599`；对话框区 `changed=25 mean=4.18`（该矩形 y 240..253 与标签行重叠，非对话框残留）；落盘 `DEFAULT_DIR=…\b146-default-dir\fixturetyped`、settings 9339 B / SHA `25264526…` | **键入的值被真正使用**（落盘路径 = 预填 ＋ 键入后缀 `typed`），success toast「已保存默认目录」（帧 `b146t5-after-save.png` 肉眼确认绿勾 ＋ 路径） | `b146t5-after-save.png` |
| **t6** | 点输入框 → 键入 `typed` → **按 Enter** | 与 t5 同值（标签 `changed=138 mean=57.87`、toast `changed=1592`、对话框 `changed=25`）；落盘 `DEFAULT_DIR=…\fixturetyped`、9339 B / SHA `25264526…` | **输入框有焦点时 Enter 与「保存」按钮等价**：同样落盘键入值、同样 success toast | `b146t6-toast.png` |
| **t7** | 重启应用 → 进设置 →「选项卡」 | 标签行区 vs t4（无值基线）`changed=138 mean=57.87 max=634`；vs t5 保存后帧 `changed=0 mean=0 max=0`（**逐像素相同**）；帧 `b146t7-tabs.png` 肉眼显示 `F:\soft\00selfmade\FluxFile\_acceptance\b146-default-dir\fixturetyped` | **保存 → 落盘 → 重启回读闭环成立**：设置值被持久化并在下次启动读回显示 | `b146t7-tabs.png` |

数据恢复：每轮「先杀进程 → 再 restore」，回读值 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6251123 settings_bytes=9226 settings_sha=505E31A57E91EE6D5B6F0055DFECBB1BCFD3280987F7A2B791949002025B3419 proc_final=0`、`RESTORE_STATS bytes=32604 sha=452D5BDC58021CCD6E2BB7223B3182502DA6C40A3A646DA1008C4C7D9CE85730`（与验收前真值逐字节一致），结束 `ALIVE=0`；多余文件只 MOVE 到 `_acceptance/b146-default-dir/moved-extra-files`，不做永久删除。**不声称「重启后会打开该目录」**：`user-workspaces.json` 的当前标签页优先于 `defaultDirectory`，本批只证明「设置值被持久化并回读」。验收驱动 `.superpowers/sdd/b146-accept.ps1`（主三轮）与 `.superpowers/sdd/b146-supplement.ps1`（补五轮）、独立帧 diff `.superpowers/sdd/b146-diff.ps1`、用户数据 `.superpowers/sdd/b146-userdata.ps1`，探针复用 `.superpowers/sdd/b145-probe.ps1`；总日志 `reports/b146-accept.log`、`reports/b146-supplement.log`，逐轮日志 `reports/b146t1.log`–`reports/b146t7.log`。

**真机证据（批次 147，复用 release 5.1.3 安装产物，闭合 §6.12.6 的「外部拉起类按钮」边界）**：本批**源码零改动**（`.slint` / Rust / Vue 均未改）⇒ 不重新打包，直接复用批次 143 已安装的 `D:\Program Files\FluxFile\fluxfile.exe`（**102,920,704 B**，ProductVersion 5.1.3，SHA256 `20F5EB434A436A7AE579C2854B40EDDBBAE1FE8BDDD6C2B09D0BCAD8F944DFB0`）与同一安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe`（51,406,132 B，SHA256 `29C85CD0BFA39A36862DC0575BA13628683B776FBEC83C527F4AD4A54EAF9FED`）。本机 DPI 168 / 缩放 ×1.75，客户区 2240×1260 物理像素（= 1280×720 逻辑像素），桌面 `Default`，五轮（t1–t5）均 `APP_ERR_BYTES=0`。夹具在仓库内 `_acceptance/b147-external-launch/fixture`（`alpha.txt`、`beta.txt`）；release 下 `SFM_E2E_DATA_DIR` 不生效 ⇒ 用户数据走真实 `%APPDATA%\com.fluxfile.app\user-data`，每轮「先杀进程 → 再 restore」。

源码口径核对：`native_ui.rs:2894-2910` `on_open_autoplay` ⇒ `open_windows_settings("ms-settings:autoplay")`，成功 toast「已打开自动播放设置 / ms-settings:autoplay」；`native_ui.rs:3064-3085` `on_open_user_data` ⇒ **应用内** `app.set_active_page("navigator")` ＋ `navigate_to(&app, &state, &dir)` ＋ toast「已打开数据目录 / <dir>」（**不拉起资源管理器**，§6.12.6 原表述已更正）；`native_ui.rs:3090-3106` `on_open_link` ⇒ 白名单 `https://github.com/kizemo/FluxFile` 前缀或 `https://www.aiec.fun`，`open_with_default_app(Path::new(url))`（= `explorer.exe <url>`，走系统默认浏览器），成功 toast「已打开链接 / <url>」；`settings-page.slint:1169 / 1181 / 1193` 三个按钮的 URL 分别为 `https://github.com/kizemo/FluxFile`、`https://github.com/kizemo/FluxFile/blob/main/CHANGELOG.md`、`https://github.com/kizemo/FluxFile/issues/`。

判定口径：点击前先 `winsnap` 记录全窗口列表（`pid` / `proc` / `class` / `title` / `rect`）并 `appdown`（`SetWindowPos(HWND_NOTOPMOST)` 取消应用置顶，使外部窗口不被遮住）→ 点击 → `waitfg:<proc>,<regex>,10000` 轮询前台进程与标题 → `winsnap` 后 `windiff` → 外部窗口截图（`extshot`）与 UIA 命中 → 若为 Edge 新标签则 `closetab`（**仅当前台进程为 `msedge` 且标题匹配时**发 Ctrl+W，避免误关用户已有标签）→ `focusapp` 把 FluxFile 拉回前台并断言。

| 轮次 | 操作 | 关键观测（盘上回读） | 结论 | 帧与快照 |
| --- | --- | --- | --- | --- |
| **t1** | 设置 → 数据存储 → 点自动播放「打开」`(W−88,259)` | `WINSNAP pre count=12 → post count=10`，`WINSDIFF added=0 removed=2`（移除 `wetype_update` 状态栏窗与 `SystemSettings` 的 `Windows.UI.Core.CoreWindow` 条目）；`FG proc=ApplicationFrameHost class=ApplicationFrameWindow title=设置 rect=2706,483,3335,1066`；`UIA elems=33`、**命中 5 处**（`自动播放`×2、`在所有媒体和设备上使用自动播放`、`选择自动播放默认设置`×2）；toast 区 `890,620,1270,715` vs storage 帧 `changed=1606 mean=32.21 max=599`（帧 `b147t1-autoplay.png` 肉眼确认「已打开自动播放设置 / ms-settings:autoplay」）；`FOCUSAPP ok=1` 后 `FG proc=fluxfile isapp=1` | 自动播放「打开」**真实拉起并切到系统设置的自动播放页**；本机原有设置窗口未被关闭（本轮只切页），仅记录 | `b147t1-autoplay.png`、`b147t1-ext-autoplay.png`、`b147t1-wins-pre.txt` / `-post.txt` |
| **t2** | 设置 → 统计 → 点「打开数据目录」`(376,237)` | `WINSNAP pre count=10 → post count=10`，`WINSDIFF added=0 removed=0`（**无任何外部窗口新增**）；toast 区 vs stats 帧 `changed=2180 mean=52.16 max=599`、整窗 `54,48,1280,720` `changed=1971 mean=37.96 max=650`；前台始终 `MiniMax Code`；帧 `b147t2-opened.png` 肉眼确认已切到导航器页、地址栏 `C:\Users\Duanyi\AppData\Roaming\com.fluxfile.app\user-data`、toast「已打开数据目录 / C:\Users\Duanyi\AppData\Roaming\com.fluxfile.app\…」 | **「打开数据目录」= 应用内跳转，不是拉起资源管理器**：无外部窗口、前台未换，应用内切页并给出 toast（与 §6.12.6 更正的源码口径一致） | `b147t2-stats.png`、`b147t2-opened.png`、`b147t2-wins-pre.txt` / `-post.txt` |
| **t3** | 设置 → 关于 → 点 GitHub 仓库链接 `(358,277)` | `WAITFG ok=1 elapsed=3 proc=msedge`，标题 `github.com/kizemo/FluxFile 和另外 18 个页面 - 个人 2 - Microsoft Edge`；`WINSDIFF pre 9 → post 9 added=1 removed=1`（新增 `msedge` `Chrome_WidgetWin_1` 标题 `kizemo/FluxFile: … 和另外 18 个页面`，移除原 `陕西 · 3D 旅行地图 和另外 17 个页面`）；toast 区 vs about 帧 `changed=1606 mean=29.43 max=599`（帧 `b147t3-clicked.png` 肉眼确认 toast「已打开链接 / https://github.com/kizemo/FluxFile」）；`closetab` 后恢复 `陕西 · 3D 旅行地图 和另外 17 个页面`（未误关用户标签）；`FOCUSAPP ok=1` | GitHub 链接**真实在系统默认浏览器（Edge）新标签打开仓库页**；成功 toast；标签已关闭、应用回前台 | `b147t3-clicked.png`、`b147t3-ext-github.png`、`b147t3-wins-pre.txt` / `-post.txt` |
| **t4** | 设置 → 关于 → 点更新日志链接 `(502,277)` | `WAITFG ok=1 elapsed=2 proc=msedge`，标题 `FluxFile/CHANGELOG.md at main · kizemo/FluxFile 和另外 18 个页面`；`WINSDIFF added=1 removed=1`；toast 区 vs about 帧 `changed=1605 mean=31.25 max=599`（帧 `b147t4-clicked.png` 肉眼确认 toast「已打开链接 / https://github.com/kizemo/FluxFile/blob/main/CHANGELOG.md」）；`closetab` 后标题恢复原态；`FOCUSAPP ok=1` | 更新日志链接**真实打开 CHANGELOG 页**；成功 toast；标签已关闭、应用回前台 | `b147t4-clicked.png`、`b147t4-ext-changelog.png`、`b147t4-wins-pre.txt` / `-post.txt` |
| **t5** | 设置 → 关于 → 点问题反馈链接 `(646,277)` | `WAITFG ok=1 elapsed=1 proc=msedge`，标题 `Issues · kizemo/FluxFile 和另外 18 个页面`；`WINSDIFF added=1 removed=1`；toast 区 vs about 帧 `changed=1604 mean=29.79 max=599`（帧 `b147t5-clicked.png` 肉眼确认 toast「已打开链接 / https://github.com/kizemo/FluxFile/issues/」）；`closetab` 后标题恢复原态；`FOCUSAPP ok=1` | 问题反馈链接**真实打开 Issues 页**；成功 toast；标签已关闭、应用回前台 | `b147t5-clicked.png`、`b147t5-ext-issues.png`、`b147t5-wins-pre.txt` / `-post.txt` |

数据恢复：每轮「先杀进程 → 再 restore」，回读值 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6251123 settings_bytes=9226 settings_sha=505E31A57E91EE6D5B6F0055DFECBB1BCFD3280987F7A2B791949002025B3419 proc_final=0`、`RESTORE_STATS bytes=32604 sha=452D5BDC58021CCD6E2BB7223B3182502DA6C40A3A646DA1008C4C7D9CE85730`（与验收前真值逐字节一致；`reports/b147-restore-final.log`），结束 `ALIVE=0`；多余文件只 MOVE 到 `_acceptance/b147-external-launch/moved-extra-files`，不做永久删除。验收驱动 `.superpowers/sdd/b147-accept.ps1`（`-Tags` 可指定单轮重跑）、探针 `.superpowers/sdd/b147-probe.ps1`（新增 `winsnap` / `windiff` / `waitfg` / `extshot` / `closetab` / `uia` / `appdown` / `focusapp` 动作）、用户数据 `.superpowers/sdd/b147-userdata.ps1`；逐轮日志 `reports/b147t1.log`–`reports/b147t5.log`（accept 驱动输出经 `Write-Host` 未落总日志；restore 回读落 `reports/b147-restore-final.log`）。**t2 首跑未采信**（1.75 缩放下 `wait:3000` 内首击未落地，`step3` 与 `base` 同为 137866 B）：延长到 `wait:4000` 并对左轨 / 分类点击做幂等双点后重跑通过。

**真机证据（批次 148，源码改动重新打包 release 5.1.3，闭合 §6.12.6 的「默认目录对话框的 Enter 快捷键」边界）**：源码只改 `src-tauri/ui/components/modal-dialog.slint`（`changed visible` ⇒ 打开时 `path-input.focus()` ＋ `path-input.select-all()`，并把 `TextInput` 命名 `path-input`；Rust / Vue 未改；修复提交 `e88980e6`），重新打包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe`（**51,402,452 B**，SHA256 `29438905755A6A4B62BA04310677FDA75BFE6DF49AA4536BBC3E93FFEA96B66C`），静默 `/S` 安装（`INSTALL_EXIT=0`）后回读 `D:\Program Files\FluxFile\fluxfile.exe`（**102,918,144 B**，LastWriteTime 2026-12-25 00:40:42，SHA256 `207CC36A99032AEDE000581A8299F04A918A83AE67DE8ABBD9ACCA93E2365B75`）。本机 DPI 168 / 缩放 ×1.75，客户区 2240×1260 物理像素（= 1280×720 逻辑像素），桌面 `Default`，四轮（t1–t4）均 `APP_ERR_BYTES=0`。夹具在仓库内 `_acceptance/b148-dialog-focus/fixture`（`alpha.txt`、`beta.txt`）；release 下 `SFM_E2E_DATA_DIR` 不生效 ⇒ 用户数据走真实 `%APPDATA%\com.fluxfile.app\user-data`，每轮「先杀进程 → 再 restore」。

| 轮次 | 操作 | 关键观测（盘上回读） | 结论 | 帧与快照 |
| --- | --- | --- | --- | --- |
| **t1** | 设置 →「选项卡」→ 点「更改」→ **不点输入框** → 按 Enter | 开框裁切 `b148t1-open-crop.png` 显示「默认目录」输入框整段蓝底高亮预填 `F:\soft\00selfmade\FluxFile\_acceptance\b148-dialog-focus\fixture`，对话框区 vs tabs `changed=916 mean=81.93 max=634`；`KEY_SENT=return` 后对话框区 vs tabs `changed=22 mean=4.26 max=634`（边框残留级别）、toast 区 `890,620,1270,715` vs tabs `changed=1593 mean=34 max=599`，裁切 `b148t1-saved-crop.png` 显示绿勾「已保存默认目录 / F:\soft\00selfmade\FluxFile\_acceptance\b148-dial…」；落盘 `DEFAULT_DIR_JSON=F:\\soft\\00selfmade\\FluxFile\\_acceptance\\b148-dialog-focus\\fixture`，settings 9335 B / SHA `4FDB987EAC0BA16158C64415CBFA9E5F9193755C166B63D9F9A181427457AF25` | **打开即聚焦并全选**，Enter 等价「保存」按钮：保存预填路径并落盘 | `b148t1-open-crop.png` / `-saved-crop.png`；`reports/b148t1.log` |
| **t2** | 同开框 → **不点输入框** 直接 `KEYEVENTF_UNICODE` 键入 `typed` → 按 Enter | `TYPED=typed`；输入区 `408,326,872,358` vs open `changed=240 mean=92.63 max=650`，裁切 `b148t2-typed-crop.png` 显示仅 `typed`（无预填残留）；Enter 后对话框区 vs open `changed=916 mean=81.93 max=634`（已关闭）、toast 区 vs open `changed=2260 mean=434.62 max=459`（整块被 error toast 替换），裁切 `b148t2-failed-crop.png` 显示红叉「保存失败 / 目录不存在或不是文件夹」；落盘 `DEFAULT_DIR=<ABSENT>`、settings 9226 B / SHA `505E31A57E91EE6D5B6F0055DFECBB1BCFD3280987F7A2B791949002025B3419` 未变 | 全选后直接键入**替换**预填；Enter 走「保存失败」error 分支且不改写已存值 | `b148t2-open-crop.png` / `-typed-crop.png` / `-failed-crop.png`；`reports/b148t2.log` |
| **t3** | 同开框 → 点输入框 `(W/2+200,H/2−18)` → 点「保存」按钮 `(W/2+188,H/2+72)` | 对话框区 vs open `changed=915 mean=80.3 max=666`、toast 区 vs open `changed=2262 mean=435.84 max=459`，裁切 `b148t3-saved-crop.png` 显示绿勾「已保存默认目录」；落盘 `DEFAULT_DIR_JSON=…\b148-dialog-focus\fixture` | 既有「点输入框 ＋ 点保存」路径**回归通过**（聚焦改动不影响点击确认） | `b148t3-saved-crop.png`；`reports/b148t3.log` |
| **t4** | 导航器页右击第 1 行 `(400,158)` → 菜单点「打开路径」`(474,242)` → **不点输入框** 按 Enter | 裁切 `b148t4-open-crop.png` 显示共享对话框「打开路径」输入框整段蓝底高亮预填 fixture；`KEY_SENT=return` 后对话框区 vs open `changed=1801 mean=94.37 max=634`（对话框关闭、恢复导航器页）、toast 区 vs menu `changed=207 mean=26.36 max=650`，整窗帧 `b148t4-opened.png` 显示地址栏 `F:\soft\00selfmade\FluxFile\_acceptance\b148-dialog-focus\fixture`、列表 `alpha.txt` / `beta.txt`、右下 toast「已打开文件夹 / F:\soft\00selfmade\FluxFile\_acceptance\b148-dialog-focus\fixture」；settings 9226 B / SHA `505E31A5…` 未变 | 共享组件「打开路径」对话框同样**打开即聚焦并全选**，Enter 直接确认导航（回归无副作用） | `b148t4-open-crop.png` / `-opened.png`；`reports/b148t4.log` |

数据恢复：每轮「先杀进程 → 再 restore」，回读值 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6251123 settings_bytes=9226 settings_sha=505E31A57E91EE6D5B6F0055DFECBB1BCFD3280987F7A2B791949002025B3419 proc_final=0`、`RESTORE_STATS bytes=32604 sha=452D5BDC58021CCD6E2BB7223B3182502DA6C40A3A646DA1008C4C7D9CE85730`（与验收前真值逐字节一致；`reports/b148-restore-final.log`），结束 `ALIVE=0`；多余文件只 MOVE 到 `_acceptance/b148-dialog-focus/moved-extra-files`，不做永久删除。验收驱动 `.superpowers/sdd/b148-accept.ps1`（`-Tags` 可指定单轮重跑）、探针 `.superpowers/sdd/b148-probe.ps1`（新增 `crop:<name>,<x0>,<y0>,<x1>,<y1>` 2x 放大裁切动作）、用户数据 `.superpowers/sdd/b148-userdata.ps1`；总日志 `reports/b148-accept-t1.log`、`reports/b148-accept-t234.log`，逐轮日志 `reports/b148t1.log`–`reports/b148t4.log`；门禁 `reports/check-b148.log`（`CHECK_EXIT=0`，`Test Files 398 passed (398)` / `Tests 4432 passed (4432)`）。

**真机证据（批次 149，复用已安装 release 5.1.3 产物，闭合「Esc 不关闭」「带空格路径」「清空后 Enter 恢复默认目录」边界；手动全选 Ctrl+A 受会话锁定所限未验）**：本轮**不改源码、不重新打包**，沿用批次 148 安装的 `D:\Program Files\FluxFile\fluxfile.exe`（**102,918,144 B**，SHA256 `207CC36A99032AEDE000581A8299F04A918A83AE67DE8ABBD9ACCA93E2365B75`；安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe` 51,402,452 B，SHA256 `29438905755A6A4B62BA04310677FDA75BFE6DF49AA4536BBC3E93FFEA96B66C`）。本机 DPI 168 / 缩放 ×1.75，客户区 2240×1260 物理像素（= 1280×720 逻辑像素），桌面 `Default`；启动参数 `--native-ui --native-ui-dir="F:\soft\00selfmade\FluxFile\_acceptance\b149-dialog-edges\fixture with spaces"`（启动目录本身含空格 ⇒ 对话框预填值含空格）；夹具 `_acceptance/b149-dialog-edges/fixture with spaces`（`alpha.txt`、`beta.txt`）；release 下 `SFM_E2E_DATA_DIR` 不生效 ⇒ 用户数据走真实 `%APPDATA%\com.fluxfile.app\user-data`，每轮「先杀进程 → 再 restore」；四轮均 `APP_ERR_BYTES=0`。

| 轮次 | 操作 | 关键观测（盘上回读） | 结论 | 帧与快照 |
| --- | --- | --- | --- | --- |
| **t1** | 设置 →「选项卡」→ 点「更改」→ 弹框后**不点输入框** → 按 Esc | 开框裁切 `b149t1-open-crop.png` 显示输入框整段高亮预填含空格路径；`KEY_SENT=escape` 后对话框区 `380,240,900,480` vs open `changed=0 mean=0 max=0`、toast 区 `890,620,1270,715` vs open `changed=0 mean=0 max=0`；随后点「取消」关闭，对话框区 vs open `changed=916 mean=84.43 max=634`、vs esc 同样 `changed=916 mean=84.43 max=634`（esc 帧仍为开框态）；落盘 `DEFAULT_DIR=<ABSENT>`、settings 9226 B / SHA `505E31A5…` 未变 | **Esc 不关闭对话框**（帧无任何变化；用取消关闭后才出现差异） | `b149t1-open-crop.png` / `-esc-crop.png`；`reports/b149t1.log` |
| **t3** | 同开框 → 按 Enter | `KEY_SENT=return` 后对话框区 vs open `changed=914 mean=81.41 max=666`（已关闭）、toast 区 vs open `changed=2262 mean=435.84 max=459`；落盘 `DEFAULT_DIR_JSON=F:\\soft\\00selfmade\\FluxFile\\_acceptance\\b149-dialog-edges\\fixture with spaces`、settings 9347 B / SHA `88DE47FBCCD3E440B5C23D5F47C4E1187EF8BF19D00E7F207B1013E2D73D601A` | **带空格路径 Enter 保存成功**并原样落盘（空格保留） | `b149t3-open-crop.png` / `-saved-crop.png`；`reports/b149t3.log` |
| **t4** | 同开框 → 160 次退格清空 → 按 Enter | `BACKSPACES=160`；输入区 `408,326,872,358` vs open `changed=284 mean=109.05 max=400`（裁切 `b149t4-cleared-crop.png` 为空）；`KEY_SENT=return` 后对话框区 vs open `changed=916 mean=84.43 max=634`（已关闭）、toast 区 vs open `changed=2257 mean=433.2 max=459`；落盘 `DEFAULT_DIR_JSON=`（键存在、值为空串）、settings 9264 B / SHA `3292B64ADA5AD3542C0A94F4C068485D4B11B77428DC5AD0D85E5D8FA867CF93` | **清空后 Enter 恢复默认目录**（写回空串） | `b149t4-open-crop.png` / `-cleared-crop.png` / `-restored-crop.png`；`reports/b149t4.log` |
| **t2**（未闭合） | 同开框 → 点输入框 → 发 Ctrl+A → 键入 `manual` | `FOCUSAPP ok=0`、`FG pid=0 proc=Idle`；两次注入：① `SendInput` `HOTKEY=ctrl+a SENT=0`（`reports/b149t2-attempt1.log`）；② `AttachThreadInput` ＋ `SetKeyboardState` 置 Ctrl 按下 ＋ `PostMessage` A 的 down/up：`HOTKEY=ctrl+a SENT=0 POST=attached=1 set=1`；`selected-crop.png` 无选区高亮，键入后 `typed-crop.png` 显示路径尾部为 `…spacesamanar`（追加、非替换），输入区 vs open `changed=325 mean=133.77 max=650`；Enter 后对话框区 vs open `changed=916 mean=84.43 max=634`、toast 区 vs open `changed=2260 mean=434.62 max=459`（error toast）、`DEFAULT_DIR=<ABSENT>`、settings 9226 B / SHA `505E31A5…` 未变 | **未验**（当前 Windows 会话锁屏 / 无输入桌面，修饰键注入两条通道均失败；error 分支与设置不变可作辅证，但不记作 Ctrl+A 通过） | `attempt1-failed/`、`b149t2-selected-crop.png` / `-typed-crop.png` / `-failed-crop.png`；`reports/b149t2.log`、`reports/b149t2-attempt1.log` |

数据恢复：每轮「先杀进程 → 再 restore」，回读值 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6251123 settings_bytes=9226 settings_sha=505E31A57E91EE6D5B6F0055DFECBB1BCFD3280987F7A2B791949002025B3419 proc_final=0`、`RESTORE_STATS bytes=32604 sha=452D5BDC58021CCD6E2BB7223B3182502DA6C40A3A646DA1008C4C7D9CE85730`（与验收前真值逐字节一致；独立复跑落 `reports/b149-restore-final.log`），四轮均 `PROC_AFTER_STOP=0`、`ALIVE=0`，`extra_moved=0`（本轮无多余文件需移出）。验收驱动 `.superpowers/sdd/b149-accept.ps1`（`-Tags` 可指定单轮重跑）、探针 `.superpowers/sdd/b149-probe.ps1`（新增 `Probe149` 修饰键 fallback）、用户数据 `.superpowers/sdd/b149-userdata.ps1`；日志 `reports/b149-accept.log`、`reports/b149-accept-t2b.log`，逐轮 `reports/b149t1.log`–`reports/b149t4.log`、`reports/b149t2-attempt1.log`、`reports/b149-restore-final.log`。

**真机证据（批次 151，复用已安装 release 5.1.3 产物，闭合「默认目录对话框手动 Ctrl+A 全选」边界；批次 150 首跑因前台被全屏窗口占用而作废，见 `docs/handoff-2026-12-25-fluxfile-b150-ctrl-a-attempt.md`）**：本轮**不改源码、不重新打包**，沿用批次 148 安装的 `D:\Program Files\FluxFile\fluxfile.exe`（**102,918,144 B**，SHA256 `207CC36A99032AEDE000581A8299F04A918A83AE67DE8ABBD9ACCA93E2365B75`；安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe` 51,402,452 B，SHA256 `29438905755A6A4B62BA04310677FDA75BFE6DF49AA4536BBC3E93FFEA96B66C`）。本机 DPI 168 / 缩放 ×1.75，客户区 2240×1260 物理像素（= 1280×720 逻辑像素），桌面 `Default`；启动参数沿用 `b149-probe.ps1`（`--native-ui --native-ui-dir="…fixture with spaces"`）；夹具 `_acceptance/b151-ctrl-a/fixture with spaces`（`alpha.txt`、`beta.txt`）；release 下 `SFM_E2E_DATA_DIR` 不生效 ⇒ 用户数据走真实 `%APPDATA%\com.fluxfile.app\user-data`，每轮「先杀进程 → 再 restore」；`APP_ERR_BYTES=0`。**前台阻塞解法**：验收前最小化占用前台的 MiniMax Code 全屏窗口（pid 45780 / hwnd 396424），探针 `FOCUSAPP ok=1`、`FG pid=37420 proc=fluxfile class=Window Class isapp=1 rect=44,44,2284,1304 title=FluxFile` ⇒ SendInput 落到 FluxFile；结束后 `ShowWindow(9)` 恢复该窗口。

| 轮次 | 操作 | 关键观测（盘上回读） | 结论 | 帧与快照 |
| --- | --- | --- | --- | --- |
| **t2** | 设置 →「选项卡」→ 点「更改」→ 点输入框 `(W/2+200,H/2−18)` → 手动 Ctrl+A → 键入 `manual` | 开框裁切 `b151t2-open-crop.png` 显示对话框与预填含空格路径；`FOCUSAPP ok=1`、`FG pid=37420 proc=fluxfile class=Window Class isapp=1`；`HOTKEY=ctrl+a SENT=4 POST=`；裁切 `b151t2-selected-crop.png` 显示预填路径整段蓝底高亮；`TYPED=manual`、裁切 `b151t2-typed-crop.png` 只显示 `manual`（替换非追加）、输入区 `408,326,872,358` vs open `changed=267 mean=103.76 max=650`；`KEY_SENT=return` 后对话框区 `380,240,900,480` vs open `changed=916 mean=83.18 max=634`（已关闭）、toast 区 `890,620,1270,715` vs open `changed=2260 mean=434.62 max=459`（error toast）；`DEFAULT_DIR=<ABSENT>`、settings 9226 B / SHA `F04AB387798268AA323DD5E5B3CAA086647966D5B14E4483AEDB0F72BB1A361E` 未变 | **手动 Ctrl+A 全选后键入替换生效**（预填整段被选中、键入只留 `manual`；Enter 走 error 分支且设置不变） | `b151t2-open-crop.png` / `-selected-crop.png` / `-typed-crop.png` / `-failed-crop.png`；`reports/b151t2.log` |

数据恢复：本轮「先杀进程 → 再 restore」，回读值 `PROC_AFTER_STOP=0`、`RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=4362526 settings_bytes=9226 settings_sha=F04AB387798268AA323DD5E5B3CAA086647966D5B14E4483AEDB0F72BB1A361E proc_final=0`、`RESTORE_STATS bytes=32449 sha=B1302F4103C6235C9A56E0C0FF4C90B14C3104CEA22FF2D5192B86EFF6EA51D3`、`ALIVE=0`、`ACCEPT_DONE`；验收驱动 `.superpowers/sdd/b151-accept.ps1`、用户数据 `.superpowers/sdd/b151-userdata.ps1`（探针复用 `.superpowers/sdd/b149-probe.ps1`）；日志 `reports/b151-accept.log`、`reports/b151t2.log`；门禁 `npm run verify:scrim` ⇒ `SCRIM_OK files=20 touchareas=43 shell=13 inventory=20 rail=54 rightEdge=138`。

**真机证据（批次 152，新打包产物；本项目第一个「左轨悬停面板」实现，取代旧版 Vue `drives-nav-panel.vue` 的占位页）**：本批**改了源码并重新打包**（`scripts/build-release.cmd`），安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe` **51,427,198 B**（mtime 2026-12-25 10:37:50，SHA256 `6ABF8E9083A6B88B84981FF446867EE318556F7E01328ADE43A45880621FC5DE`），已安装 `D:\Program Files\FluxFile\fluxfile.exe` **103,040,512 B**（mtime 10:36:40，SHA256 `44A259D792858A03997ADFDB3CA7B96AA4B739249A899EA96E3A19B5F33F6157`），静默安装 `INSTALL_EXIT=0`。本机 DPI 168 / 缩放 ×1.75，客户区 2240×1260 物理像素（= 1280×720 逻辑像素），桌面 `Default`；两轮 `APP_ERR_BYTES=0`。

**坐标口径纠正（改本节任何「帧」数字前必读）**：探针 `crop:` / `diff:` 的矩形是**逻辑像素**（物理 = 逻辑 × 1.75；打印出的 `REGION=` 才是物理）。批次 152 之前的验收把裁剪框按物理像素写 ⇒ 框根本没盖到面板，`changed=191` 之类数字量的是左轨悬停高亮而不是面板。面板实际落位：逻辑 `x = 58`（= `sidebar-width 54` + 4）、宽 260、高随盘符数变化（5 个盘符 ⇒ 高 210）。本轮比较框取逻辑 `55,215,320,435`。

| 轮次 | 操作 | 关键观测（盘上回读） | 结论 | 帧与快照 |
| --- | --- | --- | --- | --- |
| **t1** | 悬停左轨「驱动」`(27,236)` → 移开 → 再悬停 → 点面板第 1 行 | 面板区逻辑 `55,215,320,435`：基线 vs 悬停 `changed=52 mean=27.14 max=650`；悬停 vs 移开 `changed=52 mean=27.14 max=650`（与基线逐点相同 ⇒ 已关闭）；重开 vs 首次开 `changed=0 mean=0 max=0`（可复现）；点行后地址栏裁切显示 `C:/`、树根 `C:/`、状态栏「共 53 项 · 29.6 GB」 | **面板能开、能关、能复现；点行打开对应驱动器** | `b152t1-opened.png` / `-closed.png` / `-reopened.png` / `-opened-drive.png`；`reports/b152t1.log` |
| **t2** | 悬停「驱动」→ 悬停到第 1 行 → 点第 1 行 | 基线 vs 展开 `changed=52 mean=27.14 max=650`；点行后整窗 vs 基线 `changed=45 mean=4.79 max=645`，帧 `b152t2-t2-after.png` 显示地址栏 `C:/`、树根 `C:/`、共 53 项 · 29.6 GB，**面板同时关闭** | **真实用户路径（指针先落到行上再点）成立** | `b152t2-t2-open.png` / `-t2-onrow.png` / `-t2-after.png`；`reports/b152t2.log` |

**两条必须记下来的环境坑（本轮两次假阴性的根因）**：① 探针 `crop:` / `diff:` 矩形是逻辑像素（见上）。② 本机有影刀 RPA 在跑（`ShadowBot.VirtualDesktop` 等），会**抢走真实鼠标**：探针 `SetCursorPos` 之后 `GetCursorPos` 读到别的位置（首跑 `MOVE_SENT=47,413 screen=267,633 cursor=344,581`）⇒ `TouchArea.has-hover` 一直为假、面板永不展开。判定口径：**`MOVE_SENT` 行里 `screen=` 与 `cursor=` 不相等就是被抢**。规避：每次悬停**连发两次** `mmove`（间隔 700ms）再截图，且核对 `cursor=` 与 `screen=` 一致。首轮「面板打不开」据此判为**假阴性**（非代码缺陷）：鼠标未被抢时（`cursor=487,853`）面板正常展开，整窗帧可见标题「驱动」＋数量 5＋五行盘符。

**批次 152 的实现约束（改这块代码前必读）**：① Slint 1.16.1 的 `changed` 处理器**只接受本组件的单个标识符**，不接受 `元素.属性` 路径（解析失败会连带 73 个 Rust 错误）⇒ 悬停态一律用叶子组件内 `Timer` 轮询 `TouchArea.has-hover` 再经 `callback` 上报（行 25ms / 面板 40ms / 左轨项 80ms；关闭宽限 400ms，见 `app-shell.slint` 的 `drives-close-timer`）。② `PointerEvent` **没有位置字段**，`PointerEventKind` 也**没有 enter/leave**（只有 Cancel/Down/Up/Move）⇒ 不能用指针坐标判定「点在第几行」，行点击交给 `TouchArea.clicked`。③ 点左轨「驱动」**不切页**（`app-shell.slint` 的 `select-page` 对 `page == "drives"` 直接 `return`），`native_ui.rs` 的 `ACTIVE_PAGES` 也已去掉 `"drives"`；`--native-ui-active=drives` 作废并退回 navigator。④ 驱动显示名按旧版口径去掉尾部 `(X:)`（`Win` / `Program` / `Office` / `数据` / `photos`），短标签列单独显示盘符（`C` / `D` / `E` / `F` / `G`）。⑤ `icons.slint` 是 `scripts/build-slint-icons.mjs` 的生成物，**只能改生成器再重生成**（`npm run verify:tokens` 逐字节比对，手改必红）；本轮为驱动行图标在生成器 `ICON_NAMES` 里补了 `network` / `usb` / `terminal`（映射：network→`Icons.network`、removable→`Icons.usb`、wsl→`Icons.terminal`、其余→`Icons.hard-drive`）。

数据恢复：两轮「先杀进程 → 再 restore」，回读值 `PROC_AFTER_STOP=0`、`RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=5053914 settings_bytes=9226 settings_sha=67F0E365790C1409A9216DF6C561A8368FD4C13B069D8E8288BFA073F262A629 proc_final=0`、`RESTORE_STATS bytes=32449 sha=C69E4466AD34CD56DA6725E3558B655BF2222402D1969BDC53FC4161C8115B91`、`ALIVE=0`、`ACCEPT_DONE`；验收驱动 `.superpowers/sdd/b152-accept.ps1`（已把比较框改成逻辑像素，并把每次悬停改为连发两次）、用户数据 `.superpowers/sdd/b152-userdata.ps1`（探针复用 `.superpowers/sdd/b149-probe.ps1`）；日志 `reports/b152-accept4.log`、`reports/b152t1.log`、`reports/b152t2.log`、`reports/b152t3.log`；取证 `_acceptance/b152-drives-panel/t1/`、`t2/`、`t3/`。

**真机证据（批次 153，新打包产物；本项目第二个「左轨悬停面板」实现，取代旧版 Vue `personal-nav-panel.vue` 的整页占位卡）**：本批**改了源码并重新打包**（`scripts/build-release.cmd`），安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe` **51,482,630 B**（mtime 2026-12-25 14:15:30，SHA256 `58B76E7124917E8E2E664DEB9A8C31E585E7AF21B05028999DC91F26F3B7B987`），已安装 `D:\Program Files\FluxFile\fluxfile.exe` **103,485,952 B**（mtime 14:14:16，SHA256 `8C51AC14694B4254D3866AE5EBC04AF025F591464D4010B906FBBF4E13426F7E`），静默安装 `INSTALL_EXIT=0`。本机 DPI 168 / 缩放 ×1.75，客户区 2240×1260 物理 = 1280×720 逻辑；三轮 `APP_ERR_BYTES=0`。

面板落位（实测，与代码一致）：逻辑 `x = 58`（= `sidebar-width 54` + 4）、`y = 142`、宽 320、行高 30、行距 2、名称与路径同行；7 行时面板高 264（跨 y 142..406）。比较框取逻辑 `55,138,330,272`（探针 `crop:` / `diff:` 的矩形是**逻辑像素**，物理 = ×1.75，沿用批次 152 的口径纠正）。

| 轮次 | 操作 | 关键观测（盘上回读） | 结论 | 帧与快照 |
| --- | --- | --- | --- | --- |
| **t1** | 悬停左轨「个人资料」`(27,156)` → 移开 → 再悬停 → 点第 5 行「图片」 | 面板区 `55,138,330,272`：基线 vs 悬停 `changed=164 mean=32.72 max=650`（面板展开）；悬停 vs 移开 `changed=164 mean=32.72 max=650`（与基线逐点相同 ⇒ 已关闭；`b153t1-base.png` 与 `b153t1-closed.png` **SHA256 完全一致**）；重开 vs 首次开 `changed=0 mean=0 max=0`（可复现，两帧 SHA256 一致）；点行后整窗 vs 基线 `changed=39 mean=4.21 max=642`，地址栏 `G:/photos`、树根 `G:/`、状态栏「共 253 项 · 87.1 MB」，**面板同时关闭** | 面板能开、能关、能复现；点行在导航器打开该目录且面板关闭 | `b153t1-opened.png` / `-closed.png` / `-reopened.png` / `-opened-dir.png` |
| **t2** | 悬停「个人资料」→ 悬停到第 5 行 → 点第 5 行 | 基线 vs 展开 `changed=164 mean=32.72 max=650`；点行后整窗 vs 基线 `changed=39 mean=4.21 max=642`（与 t1 收尾数值完全一致 ⇒ 可复现），地址栏 `G:/photos`，面板已关 | 真实用户路径（指针先落到行上再点）成立 | `b153t2-t2-open.png` / `-t2-onrow.png` / `-t2-after.png` |
| **t3** | 悬停「个人资料」→ 按 Esc | 基线 vs 展开 `changed=164 mean=32.72 max=650`；展开 vs Esc 后 `changed=164 mean=32.72 max=650`（与基线逐点相同 ⇒ 已关闭） | Esc 可关闭面板 | `b153t3-t3-open.png` / `-t3-esc.png` |

面板内容（整窗帧 `b153t1-opened.png` 目视）：标题「个人资料」，7 行 = 首页 `C:/Users/Duanyi`（house 图标）/ 桌面 `D:/Users/Duanyi/Desktop`（monitor）/ 下载 `F:/Downloads`（download）/ 文件 `F:/Documents`（file-text）/ 图片 `G:/photos`（picture，来自 `user-settings.json` 的 `userDirectories`）/ 视频 `C:/Users/Duanyi/Videos`（video）/ 音乐 `C:/Users/Duanyi/Music`（music）。路径统一正斜杠（对齐旧版 `normalizePath`），Windows API 接受正斜杠、`navigate_to` 不受影响。

**本轮踩到的三条坑**：① **`dirs::video_dir()` / `dirs::audio_dir()` 在 Windows 返回 `None`** ⇒ 「视频 / 音乐」两行会整个缺失，而旧版走 Tauri path API 一定有 ⇒ 改用注册表 `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders` 取已知文件夹（`{18989B1D-99B5-455B-841C-AB7C74E4DDFC}` 视频 / `{4BD8D571-6D19-48D3-BE97-422220080E43}` 音乐，命中则展开 `%USERPROFILE%` / `%OneDrive%` / `%HOMEDRIVE%+%HOMEPATH%`），未命中回退 `%USERPROFILE%\<Videos|Music>`（**不要求目录存在**，与旧版一致）。② **探针 `Click-At` 只投递合成鼠标消息、不移动真实光标** ⇒ t1 首跑里真实光标一直停在左轨「个人资料」上，点击后面板虽被关闭，但左轨仍处悬停态、80ms 轮询又把面板重新展开，量到「点行后面板不关」的**假阴性**（像素证据：点击后的两帧里左轨图标区 `changed=2207 max=35` ＝ 悬停高亮仍在）。已修 `.superpowers/sdd/b149-probe.ps1`：`Click-At` 先 `SetCursorPos` 到目标再投递消息，并打印 `screen=` / `cursor=` 供核对；修后重跑 t1，收尾数值与 t2 完全一致（`changed=39 mean=4.21 max=642`），面板正常关闭。③ 探针 `crop:` / `diff:` 矩形是逻辑像素（同上）。

**批次 153 的实现约束（改这块代码前必读）**：① 「个人资料」不再是路由页：`app-shell.slint` 的 `select-page` 对 `page == "personal"` 直接 `return`，`native_ui.rs` 的 `ACTIVE_PAGES` 也去掉 `"personal"`（`--native-ui-active=personal` 作废并退回 navigator），占位页 `visible` 追加 `&& root.active-page != "personal"`。② 三个浮层互斥：地址栏建议气泡（`combo-menu-visible`）、驱动悬停面板、个人资料悬停面板 —— 悬停其一立即关其余两个。③ 面板内 `TouchArea` 只做 hover 追踪与行点击，**不做**拖拽换序与右键「设置指向」（Slint 1.16 的 `PointerEvent` 无位置字段、无 enter/leave）。④ `icons.slint` 是 `scripts/build-slint-icons.mjs` 的生成物，本轮在生成器 `ICON_NAMES` 补了 `house` / `monitor` / `download` / `file-text` / `picture` / `video` / `music`（`picture` 由别名表 `ICON_SOURCES` 映射到源文件 `image.mjs`），重生成 `SLINT_ICONS_OK icons=37`；生成器 `buildIconPath` 里的变量名**不能叫 `source`**（与 `readFileSync` 的结果同名会报 `Identifier 'source' has already been declared`）。

数据恢复：三轮「先杀进程 → 再 restore」，回读值 `PROC_AFTER_STOP=0`、`RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=5864325 settings_bytes=9226 settings_sha=46D761CDD388A63E5AB64758E3D80DF2910913825FC6CBB76D199AB5E0E73EC4 proc_final=0`、`RESTORE_STATS bytes=32449 sha=6CE824E4D9C9BEE0A5089E7F133099F167EFA877832014CB3B59CBB02F72847A`、`ALIVE=0`、`ACCEPT_DONE`；验收驱动 `.superpowers/sdd/b153-accept.ps1`、用户数据 `.superpowers/sdd/b153-userdata.ps1`（探针复用 `.superpowers/sdd/b149-probe.ps1`）；日志 `reports/b153-accept.log`、`reports/b153-accept-t1fix.log`、`reports/b153t1.log`、`reports/b153t2.log`、`reports/b153t3.log`、`reports/cargo-test-b153.log`、`reports/check-b153-fast.log`；取证 `_acceptance/b153-personal-panel/t1/`（修探针后的干净证据）、`t1-preclickfix/`（修探针前的假阴性证据）、`t2/`、`t3/`。

**真机证据（批次 154，新打包产物；本项目第三个「左轨悬停面板」实现，取代旧版 Vue `remote-nav-panel.vue` 的整页占位卡）**：本批**改了源码并重新打包**（`scripts/build-release.cmd`），构建 `Finished \`release\` profile [optimized] target(s) in 22m 13s` ＋ NSIS 打包 `49.13 MiB`；安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe` **51,515,701 B**（mtime 2026-12-25 16:38:24 UTC+8，SHA256 `CA8562AC0516DF5BC80AB5545CDBE4181F6B0FEDCEF096735587363F2BB49776`），已安装 `D:\Program Files\FluxFile\fluxfile.exe` **104,025,088 B**（mtime 16:37:02，SHA256 `401C6A0331CD8EB725DF8FD9BB0A7D7B222467AD6455467810729ABD58FCB554`），静默安装 `INSTALL_EXIT=0`。本机 DPI 168 / 缩放 ×1.75，客户区 2240×1260 物理 = 1280×720 逻辑像素，桌面 `Default`；五轮 `APP_ERR_BYTES=0`。

面板落位（实测，与代码一致）：逻辑 `x = 58`（= `sidebar-width 54` + 4）、`y = 182`（= 56 + 3×40 + 6）、宽 260；用户真实连接表 6 条 ⇒ 面板高 298（跨 y 182..480）；「网盘」分区头在 y 250、「远程连接」分区头在 y 366，第一条服务器行在 y 386。比较框取逻辑 `55,178,325,482`（探针 `crop:` / `diff:` 的矩形是**逻辑像素**，物理 = ×1.75，沿用批次 152 的口径纠正）。

面板内容目视（`_acceptance/b154-remote-panel/t1/b154t1-opened-crop.png`）：两个动作行「远程连接设置」「网络驱动器」＋「网盘」分区 3 行（百度网盘 `pan.baidu.com` / 夸克网盘 `pan.quark.cn` / 阿里云盘 `api.aliyundrive.com`，云图标）＋「远程连接」分区 3 行（速豹堂 `192.168.1.9:22` 带「双屏」徽标 / aiec.fun `47.120.26.175:22` 带「双屏」徽标 / jury.xin `124.223.115.201:22`，服务器图标，分区标题右侧带「＋」）。6 条全部来自用户真实连接表 `user-remote-connections.json`，不是假数据。

五轮 diff（`reports/b154-diff-summary.txt`）：**t1** 基线 vs 悬停 `changed=114 mean=37.16 max=650`，移开后与基线逐点相同（`opened vs closed changed=114 mean=37.16 max=650` ⇒ 已关闭），重开 vs 首次开 `changed=0 mean=0 max=0`（可复现）；**t2** 点第一条服务器行 ⇒ 面板区 `changed=114 mean=37.16 max=650`，整窗 `base2 vs t2-page` `changed=712 mean=24.62 max=653`（远程页出现）；**t3** 点「远程连接设置」⇒ 整窗 `changed=763 mean=24.53 max=653`；**t4** Esc ⇒ `t4-open vs t4-esc changed=114 mean=37.16 max=650`（回到基线，面板关闭）；**t5** 点「＋」⇒ 整窗 `changed=707 mean=24.02 max=653`。

远程页目视（`_acceptance/b154-remote-panel/t2/b154t2-t2-page-crop.png`）：标题「远程位置」＋状态行；卡片一「已保存的连接」列出全部 6 条（右侧计数 `6`，服务器行带「双屏」徽标、右侧 `host:port`，网盘行右侧只 `host`）；卡片二「目录内容 · 速豹堂」，右侧路径 `/vol1/@team/study_platform/wp_root`。状态行给出**真实错误**：「读取远程目录失败：这条连接标记了已保存密码，但本机找不到对应的加密记录。请到设置页重新保存一次密码。连接：e2b24ab525544dc7adeb5cedb192179b」——远端 IO 真的发出去了，失败原因来自本机凭据库（加密记录缺失），错误**没有**被吞掉。

已知边界（本批明确不做，留给下一批）：① 新增 / 编辑 / 删除连接表单（改用户真实数据，删除还要二次确认）；② 连接失败时卡片二正文显示「这个目录是空的」（列表为空），错误详情只在状态行，下一批随连接管理一起改成卡片内提示；③ 宿主机密钥信任流程、网盘 OAuth 授权均未实现（网盘行点击走同一条凭据路径）；④「网络驱动器」只给诚实 toast「网络驱动器还没有接入原生外壳」，不做假跳转。

门禁：`cargo test native_ui::tests` ⇒ `running 31 tests` / `test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 2109 filtered out; finished in 2.25s`（日志 `reports/cargo-test-b154.log`）；`npm run check` ⇒ **全绿**（run-s 链跑到最后一步 `verify:scrim` 并打印 `SCRIM_OK files=28 touchareas=54 shell=13 inventory=28 rail=54 rightEdge=138`（`run-s` 遇首个非零退出即中断 ⇒ 12 个子步骤全部退出码 0）；vitest `Test Files  398 passed (398)` / `Tests  4440 passed (4440)`（单测主跑；另有一组门禁自测 `Test Files  3 passed (3)`）；`verify:slint-ui` ⇒ `SLINT_UI_OK files=39 components=33 icons=39`；`verify:sliders` ⇒ `SLIDER_NAMES_OK sliders=10 named=10`；ts / eslint / stylelint 无告警输出；日志无 `npm ERR!` 行）（日志 `reports/check-b154.log`）。

数据恢复：五轮「先杀进程 → 再 restore」，每轮回读 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=5998374 settings_bytes=9226 settings_sha=AB245CDECBA3198EC1BF514C8039B90601A87B11A272B5B839FB33C90E2F3A25 proc_final=0`，末轮 `ALIVE=0`、`ACCEPT_DONE`；验收驱动 `.superpowers/sdd/b154-accept.ps1`、用户数据 `.superpowers/sdd/b154-userdata.ps1`、探针 `.superpowers/sdd/b154-probe.ps1`（复用 `.superpowers/sdd/b149-probe.ps1` 的 DSL）；日志 `reports/b154-accept.log`、`reports/b154t1.log`…`reports/b154t5.log`；取证 `_acceptance/b154-remote-panel/t1/`…`t5/`（含 `backup-userdata/`、`backup-manifest.txt`）。

**真机证据（批次 155，原生「远程」页连接管理：新增 / 编辑 / 删除 ＋ 二次确认 ＋ 连接失败卡片内提示；新打包产物）**：本批**改了源码并重新打包**（`scripts/build-release.cmd`），构建 `Finished \`release\` profile [optimized] target(s) in 6m 48s` ＋ NSIS 打包 `49.27 MiB`；安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe` **51,663,433 B**（mtime 2026-12-25 17:50:57 UTC+8，SHA256 `F50B8A281EAECB902E43311CF23275F26B5D8C95B9A5EDDC0B1BB1A9327F33E1`），已装 `D:\Program Files\FluxFile\fluxfile.exe` **104,212,480 B**（mtime 17:50:58，SHA256 `1F2277CF16DE2FFD87C014A8050E553599C6543F03A975F0D4D354E14121FEEF`；NSIS 静默重装同版本返回 2，脚本改走「从 `target/release` 覆盖已装 exe」的兜底路径，字节数与安装包内一致）；本机 DPI 168 / 缩放 ×1.75，客户区 2240×1260 物理 = 1280×720 逻辑像素，桌面 `Default`；六轮 `APP_ERR_BYTES=0`。

表单落位与目视（`_acceptance/b155-remote-forms/u3/b155u3-u3-filled-crop.png`）：「新建远程连接」面板 520×470 居中（客户端 (380,125)），协议芯片行四选一（FTP / FTPS / FTPS 隐式 / SFTP，**默认选中 SFTP**），字段自上而下为名称 / 服务器 / 端口 / 用户名 / 密码 / 初始目录 / 本地目录（标签宽 104、字段高 30、字段 x=508、宽 368），底部提示「密码留空表示不改动已保存的密码；本地目录留空表示不摆双屏。」，右下「取消 / 保存」，右上「×」；「删除远程连接」确认面板 380×160 居中（客户端 (450,280)），问句「确定要删除「<名称>」吗？删除后无法恢复。」，按钮「取消」（逻辑 x≈658）「删除」（逻辑 x≈745–761）。

六轮实测（`reports/b155-accept3.log`）：**u1** 远程页列出夹具 2 条（整窗 `changed=1265 mean=29.96 max=650`）；**u2** 点「＋」弹出表单，名称框用 `type:`（PostMessage WM_CHAR）得到 `alpha`（**大写被吞成小写**）、主机框用 `utext:`（SendInput KEYEVENTF_UNICODE）得到 `Beta`（**大小写保真**）⇒ 两条输入通路都能落字，但只有 `SendInput` 通路能录大小写混排的凭据；**u3** 五个字段全部用 `utext:` 录入（`Gamma FTP` / `10.0.0.9` / `2121` / `tester` / `fake-pass-1`）后点「保存」⇒ 整窗 `changed=2862 mean=325.41 max=650`，连接表由 2 条变 3 条（新增 `Gamma FTP/sftp/2121`），`remote-credentials.json` 出现 **1 条 DPAPI 密文**（389 B，键 = 连接 id）⇒ **「先写密文、后写连接表」的口径成立**；**u4** 点第一行「编辑」⇒ 名称框预填 `Alpha FTP`，`backspaces:4` ＋ `utext:FTP2` 后保存 ⇒ 名字变成 `AlphaFTP2` 且协议 / 端口不变（`ftp/21`）⇒ 编辑回填与保存成立；**u5** 新建 `Delta FTP` ⇒ 点第 3 行「删除」弹出二次确认面板 ⇒ 点「取消」连接仍在（count=3）⇒ 再点「删除」后 **count=2** 且 `remote-credentials.json` 回到 **0 条密文** ⇒ **删除同时清了连接表条目与 DPAPI 密文**；**u6** 点第一条连接 ⇒ 目录卡片内直接显示红色真实错误「直连目标失败: 由于目标计算机积极拒绝，无法连接。 (os error 10061)」⇒ 批次 154 遗留的「这个目录是空的」已改掉。

本轮踩到的三条坑：① **验收一度跑在旧安装包上** —— 我用「构建日志的创建时间」判断安装包是否新鲜，但 `reports/build-guarded.log` 是复用截断的（创建时间停在 2026-12-22），结果把批次 154 的旧包当成新包跑了一轮全假 ⇒ **判断产物新鲜度必须以构建任务本身的终态为准，不能拿日志文件的时间戳当参照**。② **探针类名误用** —— 新增的 `FocusApp` / `SendUnicodeText` 定义在 `Probe147`，调用却写成 `[Probe140]::` ⇒ `utext:` 动作直接抛 `RuntimeException`（被探针吃成 `TRAP` 行，验收继续跑但那一轮没录进字）。③ **删除按钮点位偏了 100+ px** —— 我按源码估「删除」按钮在逻辑 (606,400)，实拍帧量得在 **x≈745–761**（取消在 658）⇒ 点在面板空白处，面板不关、连接不删；**浮层按钮位置必须从实拍帧量，不能只靠读源码推算**。

门禁：`cargo test native_ui::tests` ⇒ `running 37 tests` / `test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 2109 filtered out; finished in 0.66s`（日志 `reports/cargo-test-b155.log`，31 → 37）；`npm run check` ⇒ **全绿**（日志 `reports/check-b155.log`）：vitest `Test Files 398 passed (398)` / `Tests 4440 passed (4440)`（另有一组门禁自测 `3 passed (3)` / `32 passed (32)`）；`verify:slint-ui` ⇒ `SLINT_UI_OK files=41 components=35 icons=39`；`verify:scrim` ⇒ `SCRIM_OK files=30 touchareas=70 shell=13 inventory=30 rail=54 rightEdge=138`；`SLINT_TOKENS_OK themes=7 fields=98 default=afm-soft-light`；`SLINT_ICONS_OK icons=40`；`TOKENS_VERIFY_OK root=81 dark=60 exempt=15 alias=7 slint=7 slintTokens=572`；`ICON_AUDIT total=140 named=119 unnamed=21 known=21 new=0`；`SLIDER_NAMES_OK sliders=10 named=10`；`RESULT: VALID (0 violations / 20 patterns)` ×2。

数据恢复：六轮「先杀进程 → 再 restore」，每轮 `RESTORE manifest=47 mismatches=0 extra_moved=0/1 live_files=47 live_bytes=5265842 settings_bytes=9226 settings_sha=D46E8A…`（u3 / u5 的 `extra_moved=1` 是本轮新建的 `remote-credentials.json` 被挪回备份区，属预期），末轮 `ALIVE=0`、`ACCEPT_DONE`、`proc_final=0`，收尾 `USER_RESTARTED=1`；验收驱动 `.superpowers/sdd/b155-accept.ps1`、用户数据 `.superpowers/sdd/b155-userdata.ps1`、探针 `.superpowers/sdd/b155-probe.ps1`、编排 `.superpowers/sdd/b155-run-accept.ps1`；日志 `reports/b155-accept3.log`（有效轮）、`reports/b155-accept2.log`（跑在旧包上的作废轮）、`reports/b155u1.log`…`reports/b155u6.log`；取证 `_acceptance/b155-remote-forms/u1/`…`u6/`（含 `backup-userdata/`、`backup-manifest.txt`）。

**真机证据（批次 156，原生「远程」页目录内容写操作：新建目录 / 重命名 / 删除 ＋ 名称对话框 ＋ 条目删除二次确认；新打包产物）**：本批**改了源码并重新打包**（`scripts/build-release.cmd`），安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe` **51,601,978 B**（mtime 2026-12-25 20:40:47，SHA256 `615535C52C875C6DF77E0F026A0F24E6F909A622639F0B75684D1D545D421651`），已装 `D:\Program Files\FluxFile\fluxfile.exe` **104,044,544 B**（mtime 2026-12-25 20:40:49，SHA256 `9E25DA75B37C2ED68EC960FCB38A828C963DF8BA6201730D9B3183ED04722D66`）；本机 DPI 168 / 缩放 ×1.75，客户区 2240×1260 物理 = 1280×720 逻辑像素，桌面 `Default`；六轮 `APP_ERR_BYTES=0`（**0 字节的应用错误输出**）。**写操作的靶子是本机临时起的最小 FTP 服务端 `127.0.0.1:2121`**（`.superpowers/sdd/b156-ftpserver.py`），用户真实远端（速豹堂 `192.168.1.9` / aiec.fun `47.120.26.175` / jury.xin `124.223.115.201`）本轮**没有做任何写操作**。

六轮实测（`reports/b156-accept.log`，逐轮帧 `_acceptance/b156-remote-write/fixture/w1..w6/`）：

| 轮次 | 操作 | 关键观测（盘上回读） | 结论 | 帧与快照 |
| --- | --- | --- | --- | --- |
| **w1** | 打开「远程」页 → 点开夹具连接（`ftp://127.0.0.1:2121`） | 目录卡片渲染正常（标题「目录内容 · Local FTP」＋ 右上三个写操作按钮 ＋ 空态「这个目录是空的」）；`FTPROOT count=0`；`FTPLOG writes=0`（零写操作） | 只读列表正常，写操作按钮在位 | `fixture/w1/` |
| **w2** | 点「新建目录」→ 名称对话框录 `b156new` → 确定 | 服务端收到 `MKD b156new`；远端目录出现该目录（`FTPROOT count=1 -> b156new:dir`） | 新建目录成立 | `fixture/w2/` |
| **w3** | 选中该目录 → 点「重命名」→ 改成 `b156renamed` → 确定 | 服务端收到 `RENAME …/b156new -> …/b156renamed`；目录卡片显示新名字（`FTPROOT count=1 -> b156renamed:dir`） | 重命名成立 | `fixture/w3/` |
| **w4** | 选中该目录 → 点「删除」→ 二次确认面板 → 确定 | 服务端收到 `RMD b156new`；远端目录回到空（`FTPROOT count=0`） | 删除成立 | `fixture/w4/` |
| **w5** | 选中该目录 → 点「删除」→ 二次确认面板 → **取消** | 条目仍在（`FTPROOT count=1 -> b156new:dir`），服务端**没有**收到 `RMD` | 取消即放弃删除 | `fixture/w5/` |
| **w6** | 点「新建目录」→ 名称对话框录非法名 `.` → 确定 | 对话框内直接报错（名字非法；若该字符打不出来就是空名，空名同样被拒），服务端**零写操作**（本轮 `FTPLOG` 无新增 `MKD`/`RMD`/`RENAME`/`DELE`；`FTPROOT count=0`） | 名字本地先校验，不合法时一秒都不花在网络上 | `fixture/w6/` |

本轮踩到的坑（下一批直接照抄）：① **探针点输入框必须落在框内** —— 名称输入框实际只到逻辑 x≈773，按「框内空白」点 x=780 会点在框外，焦点被面板抢走，录入的字符全部落空（现象：框里有插入符但内容为空、确定后报「条目名不能为空」）；改成 x=700（框内、文字右侧）才稳。② **`SendInput`（`utext:`）要求窗口是系统前台窗口** —— 本轮环境拿不到前台锁，字符被系统丢弃 ⇒ 改用 `WM_CHAR` 通路（`type:`，直接 `PostMessage` 给窗口，不需要前台）；该通路在批次 155 已验证能在 Slint `TextInput` 上落字（**大写会被吞成小写**，所以只用于全小写的名字）。③ **注入的按键打不出标点** —— `WM_CHAR` 通路只能把**字母与数字**送进 Slint `TextInput`，**标点被静默丢掉**（`b156-new` 变成 `b156new`、`a/b` 变成 `ab`）；探针补了 `MapVirtualKeyW(vk, MAPVK_VK_TO_VSC)` 的真实扫描码后**仍然丢**（丢在哪一层未定位到 winit / Slint），所以本轮验收的名字一律用**纯字母数字**（`b156new` / `b156renamed`）；**带标点的名字由单元测试兜底**：`an_illegal_remote_name_is_refused_before_the_network` 断言 `b156-new` 被接受、`a/b`、`a\b`、`.`、`..`、空名与控制字符被拒绝。④ **对话框开着的时候别截图** —— `PrintWindow` 会打断 `TextInput` 的键盘焦点（截图后打字落空，点击仍然有效）。⑤ **点击输入框会把插入符放到点击位置** —— 清空预填文本要点在文字右侧的框内空白处，退格数量要**大于**文本长度。⑥ **w6 的非法名改成 `.`** —— 探针打不出标点之后，非法名换用同样被本地校验拒绝的 `.`（`validate_remote_entry_name` 拒 `.` / `..` / 空名 / 路径分隔符 / 控制字符）；若该字符同样打不出来，框里就是空名，空名一样被本地校验拒绝 —— 两种情况本轮都断言「服务端零写操作」。

门禁：`cargo test native_ui::tests` ⇒ `running 39 tests` / `test result: ok. 39 passed; 0 failed`（基线 37，本批 +2：`a_remote_write_action_names_its_own_outcome`、`an_illegal_remote_name_is_refused_before_the_network`；日志 `reports/cargo-b156b.log`）；`npm run check` ⇒ **全绿**（日志 `reports/b156-check2.log`）：vitest `Test Files 398 passed (398) / 3 passed (3)` / `Tests 4441 passed (4441) / 32 passed (32)`（前者为产品单测，后者为门禁自测）；`verify:slint-ui` ⇒ `SLINT_UI_OK files=42 components=36 icons=42`；`verify:scrim` ⇒ `SCRIM_OK files=31 touchareas=77 shell=13 inventory=31 rail=54 rightEdge=138`；`build-slint-icons` ⇒ `SLINT_ICONS_OK icons=43`。

数据恢复：六轮「先杀进程 → 再 restore」，回读 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=5251047 settings_bytes=9226 settings_sha=FA399C7670B9AB7CBA26072142377C984C404AE0569434633A4A2B80B24AD2B0 proc_final=0`，末轮 `ALIVE=0`、`ACCEPT_DONE`、收尾 `USER_RESTARTED=1`、`FTP_SERVER_STOPPED=True`；验收驱动 `.superpowers/sdd/b156-accept.ps1`、编排 `.superpowers/sdd/b156-run-accept.ps1`、探针 `.superpowers/sdd/b156-probe.ps1`、本地 FTP 靶子 `.superpowers/sdd/b156-ftpserver.py`（自测 `FTP_SELFTEST_OK`）；日志 `reports/b156-accept.log`、`reports/b156w1.log`…`reports/b156w6.log`；取证 `_acceptance/b156-remote-write/`。
**真机证据（批次 157，原生「远程」页传输类操作：上传 / 下载 ＋ 进度显示；新打包产物）**：本批**改了源码并重新打包**（`scripts/build-release.cmd`），安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe` **51,677,266 B**（mtime 2026-12-25 22:42:33，SHA256 `3A87982D5F3FBCA589ABCE2C137285529955264927128371C003BB41C29F847D`），已装 `D:\Program Files\FluxFile\fluxfile.exe` **104,615,936 B**（SHA256 `6A343B137898D8C7043B99691ED37E050BB394F0FCC1112DA500F2C339C6ED84`）；本机 DPI 168 / 缩放 ×1.75，客户区 2240×1260 物理 = 1280×720 逻辑像素，桌面 `Default`；五轮 `APP_ERR_BYTES=0`（**0 字节的应用错误输出**）。**靶子是本机临时起的最小 FTP 服务端 `127.0.0.1:2121`**（`.superpowers/sdd/b157-ftpserver.py`），用户真实远端（速豹堂 `192.168.1.9` / aiec.fun `47.120.26.175` / jury.xin `124.223.115.201`）本轮**没有做任何写操作**。

五轮实测（`reports/b157-accept.log`，逐轮帧 `_acceptance/b157-remote-transfer/fixture/w1..w5/`）：

| 轮次 | 操作 | 关键观测（盘上回读） | 结论 |
| --- | --- | --- | --- |
| **w1** | 打开「远程」页 → 点开夹具连接（**空根目录**） | 服务端收到 `MLSD` 2 次、完成 2 次（空目录也是空列表，不是断线）；`transfers=0 listings=2 listings_done=2 ->`；`count=0 ->`；`APP_ERR b157w1 bytes=0 panics=0` | 只读列表在**空目录**下正常（上一轮挂掉的正是这一种） |
| **w2** | 点「上传」→ 原生文件对话框选本地夹具 → 确定 | 服务端收到 `CMD STOR upload-me.txt -> F:\soft\00selfmade\FluxFile\_acceptance\b157-remote-transfer\ftproot\upload-me.txt (33 bytes)`；`count=1 -> upload-me.txt:33`；`APP_ERR b157w2 bytes=0 panics=0` | 上传**真正落盘**，远端出现新文件 |
| **w3** | 选中远端条目 → 点「下载」→ 原生文件夹对话框选落点 → 确定 | 服务端收到 `CMD RETR remote-side.txt (30 bytes)`；本地落点 `count=1 -> remote-side.txt:30`；`APP_ERR b157w3 bytes=0 panics=0` | 下载**落到本地文件夹**，字节数与远端一致 |
| **w4** | 再点一次「上传」，选**同名**本地文件（远端已有同名文件） | 服务端**没有**收到 STOR（同名直接跳过）；远端仍是 `count=2 -> remote-side.txt:30, upload-me.txt:42`（远端那份**未被**本地的短文件覆盖）；`APP_ERR b157w4 bytes=0 panics=0` | 同名**跳过**而不是静默覆盖，toast 如实报出跳过数 |
| **w5** | 点「上传」选 48 MB 大文件 → 观察头部进度行 | 服务端收到 `CMD STOR big-upload.bin -> F:\soft\00selfmade\FluxFile\_acceptance\b157-remote-transfer\ftproot\big-upload.bin (50331648 bytes)`；进度帧取到 3 / 3 张（`b157w5-w5-progress-1.png / b157w5-w5-progress-2.png / b157w5-w5-progress-3.png`），帧里头部进度行实拍为「上传中 · 0/1 个文件 · 13.2 MB / 48.0 MB · ftp://b157ftp01/big-upload.bin」，传输期间三个写按钮变灰；`APP_ERR b157w5 bytes=0 panics=0` | **传输进行中**的头部进度行可见（方向 + 文件数 + 已传/总字节 + 远端路径），传输完成后远端列表出现 48.0 MB 的大文件 |

**五轮全部符合预期**：列目录（空目录 / 有文件两种）、上传落盘、下载落盘、同名跳过、进度显示；每轮 `APP_ERR_BYTES=0`，收尾用户数据回读一致。

本轮踩到的坑（下一批直接照抄）：① **FTP 靶子空目录返回 `str` 而不是 `bytes`** —— `listing_mlsd()` 在目录为空时 `return ""`，空载荷仍要过一次 `data.sendall(payload)` ⇒ `sendall("")` 抛 `TypeError` ⇒ **服务端会话当场崩掉、一条回复都不回** ⇒ 客户端报「服务器在回复完成前关闭了连接」。现象极具迷惑性：**空根目录的轮次全挂、有文件的轮次全过**（w1 / w2 / w5 挂，w3 / w4 过），用户侧看到的错误完全指向「服务器断了」。修法：`return b""`。② **服务端日志要在命令到达时就记** —— 靶子原来在**传输结束后**才记 `CMD MLSD`，于是「服务端崩了」与「客户端根本没发 MLSD」在日志里长得一样；现在命令一到就记 `CMD MLSD`、传输完成再记 `DONE MLSD`，验收驱动据此判断「这一轮列目录起没起来」，没起来就重跑该轮（最多 3 次）。③ **要拍到「传输进行中」的进度态，就得让传输慢下来** —— 48 MB 走本机回环是秒级，三张进度帧全落在完成态；给靶子加 `--stor-delay-ms`（768 块 × 8 ms ≈ 6 s）后进度态稳定可见。④ **用 EPSV 客户端写探针时别顺手读掉那条回复** —— 产品客户端发 `MLSD` 后**不读回复**，而是先把数据通道读到 EOF，再读**一条**控制行（必须 226 / 250）；探针照抄这个顺序才对。

门禁：`cargo test native_ui::tests` ⇒ `running 42 tests` / `test result: ok. 42 passed; 0 failed`（基线 39，本批 +3；日志 `reports/b157-cargo-test.log`）；`npm run check` ⇒ **全绿**（退出码 `reports/b157-check.exit.txt` = `exit=0`，日志 `reports/b157-check.log`）：vitest `Test Files 398 passed (398)` / `Tests 4442 passed (4442)`（产品单测）＋ 门禁自测 `3 passed (3)` / `32 passed (32)`；`RESULT: VALID (0 violations / 20 patterns)` ×2；`SLINT_TOKENS_OK themes=7 fields=98 default=afm-soft-light`；`SLINT_ICONS_OK icons=44`；`TOKENS_VERIFY_OK root=81 dark=60 exempt=15 alias=7 slint=7 slintTokens=572`；`SLIDER_NAMES_OK sliders=10 named=10`；`SLINT_UI_OK files=42 components=36 icons=43`；`SCRIM_OK files=31 touchareas=79 shell=13 inventory=31 rail=54 rightEdge=138`。

数据恢复：五轮「先杀进程 → 再 restore」，回读 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=5251047 settings_bytes=9226 settings_sha=FA399C7670B9AB7CBA26072142377C984C404AE0569434633A4A2B80B24AD2B0 proc_final=0`，末轮 `ALIVE=0`、`PROC_AFTER_STOP=0`、`ACCEPT_DONE`；验收驱动 `.superpowers/sdd/b157-accept.ps1`、编排 `.superpowers/sdd/b157-run-accept.ps1`、探针 `.superpowers/sdd/b157-probe.ps1`、用户数据 `.superpowers/sdd/b157-userdata.ps1`、本地 FTP 靶子 `.superpowers/sdd/b157-ftpserver.py`、靶子协议探针 `.superpowers/sdd/b157-epsv-mlsd-probe.py`（空根目录 `MLSD` → 数据 0 字节 → 完成回复 `226 Transfer complete`）；日志 `reports/b157-accept.log`、`reports/b157w1.log`…`reports/b157w5.log`、`reports/b157-selftest-ftp3.log`；取证 `_acceptance/b157-remote-transfer/`。

**真机证据（批次 158，原生「远程」页传输取消 ＋ 覆盖冲突对话框；新打包产物）**：本批**改了源码并重新打包**（`scripts/build-release.cmd`）：Rust release `Finished `release` profile [optimized] target(s) in 9m 36s` ＋ NSIS `Finished 1 bundle ... (49.35 MiB)`；安装包 `release/local-builds/FluxFile_5.1.3_x64-setup.exe` **51,748,235 B**（mtime 2026-12-26 09:32:31，SHA256 `876E6F2FC9AC9F3642A81595D1A3E9A69DBDAAEC835945FF5CECFBA99F5345FF`）。静默 `/S` 安装返回 `INSTALL_EXIT=0`，但**同版本静默重装没有替换已装的 exe**（已装文件 sha 与新构建不一致）⇒ 验收脚本走「从 `src-tauri/target/release/fluxfile.exe` 覆盖已装 exe」的兜底路径；覆盖后 `D:\Program Files\FluxFile\fluxfile.exe` **104,830,464 B**（mtime 2026-12-26 09:32:33，SHA256 `088457E1B869763C38E8B9719D32E6B9364859367E3D153B7B0879B83AC5FA01`，与构建产物逐字一致，ProductVersion **5.1.3**）—— 验收跑在新代码上。本机 DPI 168 / 缩放 ×1.75，客户区 2240×1260 物理 = 1280×720 逻辑像素，桌面 `Default`；五轮 `APP_ERR_BYTES=0`（**0 字节的应用错误输出**、`panics=0`）。**靶子是本机临时起的最小 FTP 服务端 `127.0.0.1:2121`**（`.superpowers/sdd/b158-ftpserver.py`），用户真实远端本轮**没有做任何写操作**。

五轮实测（`reports/b158-accept-run.log`，逐轮帧 `_acceptance/b158-transfer-conflict/fixture/w1..w5/`，服务端命令日志 `_acceptance/b158-transfer-conflict/ftp-w1.log`…`ftp-w5.log`）：

| 轮次 | 操作 | 关键观测（盘上回读） | 结论 |
| --- | --- | --- | --- |
| **w1** | 远端已有 `upload-me.txt`（30 B）→ 点「上传」选同名本地文件 → 冲突对话框点**跳过** | 服务端**零 STOR**（`FTPLOG stor=0 retr=0 dele=0`）；远端仍是 `upload-me.txt:30:35BE9800C033`（字节数与哈希**未变**） | 跳过**真的不写远端**，原文件保留 |
| **w2** | 同样冲突 → 点**覆盖** | 服务端收到 `CMD STOR upload-me.txt -> ...\ftproot\upload-me.txt (33 bytes)`；远端变成 `upload-me.txt:33:F5D47E53FE93`（本地 33 B 已落盘，原 30 B 被替换） | 覆盖**真的替换了远端文件** |
| **w3** | 远端 `pkg\a.txt` ＋ `pkg\b.txt`（各 25 B）→ 下载整目录到本地同名布局 → 第一次冲突点**全部覆盖** | 服务端 `CMD RETR a.txt (25 bytes)` ＋ `CMD RETR b.txt (25 bytes)`（**两次 RETR 都发生**）；本地落点 `pkg\a.txt:25:F6B4C6505222` ＋ `pkg\b.txt:25:4EFB492D4FBB`（与远端哈希逐字一致） | 「全部覆盖」**只询问一次**，之后的同名项不再弹框且照样落盘 |
| **w4** | 选 48 MB 大文件上传（靶子 `--stor-delay-ms 8`）→ 传输中点红色 ✕**取消** | 服务端 `CMD STOR big-upload.bin -> ...\ftproot\big-upload.bin (30932992 bytes)`（只写了一半）**紧跟着 `CMD DELE big-upload.bin`**；远端目录回到 `files=0` | 取消**掐断正在写的文件并删掉半截远端文件** |
| **w5** | 冲突对话框开着时按 **Esc** | 服务端**零 STOR**（`stor=0`）；远端仍是 `upload-me.txt:30:35BE9800C033`（未被覆盖） | Esc = **取消整个传输**，不是跳过 |

**五轮全部符合预期**：跳过 / 覆盖 / 全部覆盖 / 传输中取消 / Esc 取消五条路径都成立；每轮 `APP_ERR_BYTES=0`，收尾 `ALIVE=0`、`ACCEPT_DONE`、`ACCEPT_RUNNER_DONE`。

用户数据：每轮「先杀进程（`APP_PROCS_AFTER_STOP=0` / `PROC_AFTER_STOP=0`）→ 再 restore」，五轮均回读 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 proc_final=0`；验收前 `BACKUP files=47 bytes=6028041`，收尾再 restore 一次，数字与验收前逐字一致 ⇒ **真实用户数据未被夹具污染**（restore 的多余文件只 MOVE 不删除；本轮每轮 `extra_moved=0`，所以 `_acceptance/b158-transfer-conflict/moved-extra-files` 目录未被创建）。

配套门禁：`cargo test --lib`（全量）⇒ `test result: ok. 2150 passed; 0 failed; 7 ignored`（日志 `reports/b158-cargo-full2.log`）；`npm run check` ⇒ **全绿**（日志 `reports/b158-check3.log`；**收尾清理文档里的反引号占位符（批次 157 遗留的写入瑕疵）后整体重跑一次** ⇒ `reports/b158-check4.log`、退出码文件 `reports/b158-check4.exit.txt` = `CHECK4_EXIT=0`，终值一致）：vitest `Test Files 398 passed (398)` / `Tests 4444 passed (4444)` ＋ 串行重批次 `Test Files 3 passed (3)` / `Tests 32 passed (32)`；`RESULT: VALID (0 violations / 20 patterns)` ×2；`TOKENS_OK root=81 dark=60`；`SLINT_TOKENS_OK themes=7 fields=98 default=afm-soft-light`；`SLINT_ICONS_OK icons=44`；`SLIDER_NAMES_OK sliders=10 named=10`；`SLINT_UI_OK files=43 components=37 icons=43`；`SCRIM_OK files=32 touchareas=85 shell=13 inventory=32 rail=54 rightEdge=138`。

本轮同时**修掉一个真实缺陷**（上传路径多出来的第四个取消检查点）：`src-tauri/src/remote/transfer.rs` 的上传路径曾在「读完本地文件之后、写远端之前」多一个取消检查点 —— 那一次检查会落在**用户刚在冲突对话框里给出「覆盖」之后、文件真正写出去之前**，于是用户的表态被**静默丢掉**：既没跳过也没覆盖，报告里只留一句「已取消」。现已删除（该处 1004–1011 行为说明注释），取消检查点与 §6.12.5 第 8 条第 ① 项口径**逐字对齐**：文件之间 / 目录递归每层 / provider 分块上传的块间；入口守卫（传输开始前、进入单个文件前）保留。Rust 侧取消检查点分布：`transfer.rs` 730 / 790（上传：开始前 / 文件之间）、1105（上传：目录递归每层）、1029（上传：provider 块间）、1279 / 1345（下载：开始前 / 文件之间）、1608（下载：目录递归每层）。

本轮验收脚本踩到的两个坑（下一批直接照抄）：① **「日志里出现 `NFD none`」不能判定原生文件对话框没打开** —— 探针在对话框刚弹出、还没拿到句柄时会先打一行 `NFD none`，随后才是 `NFD edit handle=… / NFD typed=… / NFD closed`，对话框其实开了、文件也确实选了；本轮 w1 因此多跑了一次 attempt（功能证据本身正确）。② **门禁不能只看出退出码** —— 走 `.superpowers/sdd/b157-bg.ps1` 包装脚本跑 `npm run check` 时，脚本写出了 `exit=0` 但**日志文件根本没生成**（命令没真跑起来时的兜底值）；同一个包装脚本跑打包却是好的。⇒ 门禁结论必须**同时**看到真实日志与退出码两样。

**真机证据（批次 159，FTPS 显式 / FTPS 隐式 / SFTP 的上传跳过・覆盖・取消 ＋ 目录同名冲突合并；复用 release 5.1.3 产物，未重新打包）**：本批**不改产品代码、不重新打包**，复用批次 158 安装的 `D:\Program Files\FluxFile\fluxfile.exe`（**104,830,464 B**，mtime 2026-12-26 09:32:33，SHA256 `088457E1B869763C38E8B9719D32E6B9364859367E3D153B7B0879B83AC5FA01`，ProductVersion **5.1.3**）。本机 DPI 168 / 缩放 ×1.75，客户区 2240×1260 物理 = 1280×720 逻辑像素，桌面 `Default`；**靶子全部是本机自起、只绑 `127.0.0.1` 的临时服务端**（`.superpowers/sdd/b159-ftps-server.py` 端口 2122 / 2123，`.superpowers/sdd/b159-sftp-server.py` 端口 2222，明文 FTP 端口 2121），用户真实远端本轮**零写操作**。八轮逐轮 `APP_ERR_BYTES=0`：e1 / e2 / e3 / i1 / i2 / s1 / d1 通过，**s2（SFTP 取消）的结论已在批次 160 作废**（那一轮撞上的是夹具缺陷，不是产品缺陷，见批次 160 证据段）。

八轮实测（`reports/b159-accept-run.log` 首跑 + `reports/b159-accept-run2.log` 重跑 s2 / d1；逐轮 `reports/b159e1.log`…`reports/b159d1.log`；帧 `_acceptance/b159-remote-protocols/fixture/<tag>/`；服务端命令日志 `_acceptance/b159-remote-protocols/srv-e1.log`…`srv-d1.log`）：

| 轮次 | 操作 | 关键观测（盘上回读） | 结论 |
| --- | --- | --- | --- |
| **e1** | FTPS 显式（`:2122`）远端已有 `upload-me.txt` → 上传同名本地文件 → 冲突对话框点**跳过** | 服务端只有 `CMD AUTH TLS` ×4、**零 STOR**；`VERDICT e1 ok=True stor=0 remote_sha=0FFA9882C6A3 seeded_sha=0FFA9882C6A3 tls_ok=4` | 跳过后远端原文件逐字未变 |
| **e2** | FTPS 显式 同冲突 → 点**覆盖** | 服务端 `CMD STOR upload-me.txt -> …\serveroot\upload-me.txt (33 bytes)`；`VERDICT e2 ok=True stor=1 remote_sha=26C13B363FF0 upload_sha=26C13B363FF0 tls_ok=5` | 覆盖真的替换了远端文件 |
| **e3** | FTPS 显式 48 MB 上传（`--stor-delay-ms 8`）→ 传输中点 ✕**取消** | 服务端 `CMD STOR big-upload.bin (29622272 bytes)` 后紧跟 `CMD DELE big-upload.bin`；`VERDICT e3 ok=True remote_present=False stor=1 dele=1 tls_ok=6` | 取消掐断并删掉半截远端文件 |
| **i1** | FTPS 隐式（`:2123`）覆盖同名文件 | 服务端 `CMD STOR upload-me.txt (33 bytes)`；`VERDICT i1 ok=True stor=1 remote_sha=26C13B363FF0 upload_sha=26C13B363FF0 tls_ok=5` | 覆盖替换成立（隐式 TLS） |
| **i2** | FTPS 隐式 48 MB 上传 → 取消 | 服务端 `CMD STOR big-upload.bin (31457280 bytes)` 后紧跟 `CMD DELE big-upload.bin`；`VERDICT i2 ok=True remote_present=False stor=1 dele=1 tls_ok=6` | 取消掐断并删掉半截远端文件（隐式 TLS） |
| **s1** | SFTP（`:2222`）覆盖同名文件 | 服务端 `CMD OPEN /upload-me.txt flags=0x301 mode=wb` → `CMD WRITE_BEGIN` → `CMD CLOSE /upload-me.txt written=33`；`VERDICT s1 ok=True auth_ok=5 open=1 close_bytes=33 upload_bytes=33 remote_sha=26C13B363FF0` | SFTP 覆盖替换成立 |
| **s2** | SFTP 48 MB 上传（靶子 `--write-bps` 限速）→ 取消 | 服务端 `CMD OPEN /big-upload.bin mode=wb` → `CMD WRITE_BEGIN /big-upload.bin` → `CMD CLOSE /big-upload.bin written=491324`，**没有任何 `CMD REMOVE`**；`VERDICT s2 ok=False remote_present=True remove=0 remove_fail=0 close_bytes=491324 big=50331648` | **结论已在批次 160 作废**：那一轮**没有发生取消** —— 夹具把写句柄的返回长度当状态码发回，客户端在攒够 16 个写包时把上传判成**写失败**（在 `written=491324` 处中断），失败发生在探针点取消**之前** ⇒ 走「失败」分支（失败路径不删远端半截文件），与服务端全程无 `CMD REMOVE` 逐字自洽（对照 FTP / FTPS 取消均 `dele=1`）；根因见批次 160 证据段 |
| **d1** | 明文 FTP 目录同名：远端 `pkg/a.txt` 对本地 `Downloads\pkg\local-only.txt` → 下载 `pkg` 到 `Downloads` | 服务端只有 `CMD RETR a.txt (25 bytes)`；`VERDICT d1 ok=True retr=1 remote_a=F6B4C6505222 local_only=03A1C6A40718 local_a=F6B4C6505222`；探针没点任何冲突按钮（无冲突对话框） | 目录同名不弹框、走**合并**：`local-only.txt` 保留，`a.txt` 落盘与远端一致（与 §6.12.5 第 8 条第 ③ 项口径一致） |

**s2 说明（批次 160 已更正：那一轮不是产品缺陷）**：本段原本把 s2 记成「真实缺陷」并把根因指向 `sftp_provider.rs` 的调用链。批次 160 复核后**该定位作废**：真正的原因是**验收夹具自身有缺陷** —— paramiko 的写句柄必须返回 `SFTP_OK`（paramiko 把返回值直接当 `SSH_FXP_STATUS` 状态码发回），批次 159 的夹具返回 `len(data)` ⇒ 客户端判「写失败」而非「被取消」；失败发生在探针点取消**之前** ⇒ `transfer.rs` 的取消分支（判据是取消令牌）从未命中 ⇒ 自然没有 `remove_path`、没有 `CMD REMOVE`、留下 491,324 B。**产品侧的 SFTP 取消清理链条经代码复核与 FTP / FTPS 同构且完整**（`transfer.rs` L1029–1042 → `sftp_provider.rs` L564–605 块间取消 → `transfer.rs` L1061–1065 → `sftp_provider.rs` L706–745 发 `SSH_FXP_REMOVE`）。批次 159 的 s2 判定作废；重跑 `s1` / `s2` 的状态见批次 160 证据段。

验收脚本自身修正（已改 `.superpowers/sdd/b159-accept.ps1`）：① FTP / FTPS 取消分支判据从查 `'upload-me.txt'` 改为查 `'big-upload.bin'`（首跑查错文件名，`remote_present` 恒 False，掩盖了 s2 残留）；② SFTP 取消分支同样改为 `'big-upload.bin'`；③ d1 的 `$localOnly` 去掉多套一层 `Join-Path`（首跑在此抛 `ChildPath` 缺失而中止）；④ `b158-accept.ps1` L283 的 NFD 判定从 `NFD none` 改为 `NFD typed=`。探针日志里的 `CROP_ERROR … crop region too small 140x-63` 是非致命噪声（e1 / e2 / i1 / s1 / d1 均有），判据走服务端日志 + 目录树，不影响结论。

用户数据：每轮「先杀进程 → 再 restore」（包含首跑与重跑全部轮次），回读均 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`；备份 `_acceptance/b159-remote-protocols/backup-userdata`（47 files / 6,028,041 B）、`backup-appdata`（3 files / 8,291 B）。首跑 d1 崩在判据行时 runner 未走到 restore，已手动确认无 `fluxfile` 进程后 restore 回 `live_bytes=6028041`；重跑由 runner 自动 restore，收尾 `ACCEPT_DONE`、`ACCEPT_RUNNER_DONE`。

**真机证据（批次 160，判定批次 159 的「SFTP 取消后远端残留半截文件」：**结论作废，根因是验收夹具缺陷，不是产品缺陷**；本批不改产品代码、不重新打包，继续复用批次 158 安装的 `D:\Program Files\FluxFile\fluxfile.exe`（**104,830,464 B**，SHA256 `088457E1B869763C38E8B9719D32E6B9364859367E3D153B7B0879B83AC5FA01`，ProductVersion **5.1.3**））**：本轮只有一个目标 —— 判定批次 159 记的 s2 现象到底是不是产品缺陷。**结论：不是**；批次 159 的 s2 证据**整条作废**，§6.12.5 第 8 条第 ① 项对 SFTP 的口径恢复为「与 FTP / FTPS 同构成立（真机复核待补）」。

**根因（协议级，可逐字复查）**：① paramiko 的 `SFTPHandle.write`（`C:\Python314\Lib\site-packages\paramiko\sftp_handle.py` L108–144）**必须返回 `SFTP_OK`** —— paramiko 的 `SFTPServer` 在 `CMD_WRITE` 分支里把该返回值**直接当作 `SSH_FXP_STATUS` 的状态码**发回客户端。② 批次 159 的夹具 `.superpowers/sdd/b159-sftp-server.py` 的 `LoggingHandle.write` 末尾 `return len(data)`（一次约 32,740）⇒ 状态码非 0。③ 客户端 `russh-sftp` 3.0.1 的 `check_write_result` 因此把这次写判成**失败**；客户端只在写包队列攒满并发上限（`max_concurrent_writes = 16`）时才轮询最早的 ack（`client/fs/file.rs` L358–481）⇒ 上传在攒够 16 个写包后中断，服务端记录 `CMD CLOSE /big-upload.bin written=491324`（与该上限吻合）。④ 那一轮**根本没发生「取消」**：写失败发生在上传开始后约 0.3 s，而探针的取消点击在原生文件对话框确认后约 2.4 s ⇒ 点取消时上传早已失败结束。⑤ `transfer.rs` L1061 的取消分支判据是 `Err(_error) if is_cancelled(cancel)`（**看令牌，不看错误类型**）：令牌此刻尚未置位 ⇒ 走 `Err(error) => report.record_failure(...)` ⇒ **不调 `remove_path`** ⇒ 服务端没有 `CMD REMOVE` ⇒ 远端留下 491,324 B。批次 159 的服务端命令序列（`reports/b159-accept-run2.log` L44–47；原 `srv-s2.log` 已被本轮复验覆盖）逐字为：`CMD AUTH` ×4 → `CMD LIST` → `CMD OPEN /big-upload.bin flags=0x301 mode=wb` → `CMD WRITE_BEGIN` → `CMD AUTH` → `CMD LIST / (1 entries)` → `CMD CLOSE /big-upload.bin written=491324`（**`CMD CLOSE` 排在所有 `AUTH` / `LIST` 之后 ⇒ 是 paramiko 收尾关句柄，不是客户端发的 CLOSE**），全程 `remove=0 remove_fail=0`。

**代码复核（SFTP 与 FTP / FTPS 同构且完整）**：`transfer.rs` L1029–1042（有取消令牌 ⇒ 走 `write_file_with_progress_cancellable`）→ `sftp_provider.rs` L564–605（按 `REMOTE_WRITE_CHUNK_BYTES = 256 KiB` 分块，**每块之前**查一次取消；命中则 `file.close().await` 并返回 `Err(protocol("传输已取消"))`）→ `transfer.rs` L1061–1065（令牌已置位 ⇒ 命中取消分支 ⇒ `provider.remove_path(...)`）→ `sftp_provider.rs` L706–745（`remove_path` **新开一个会话**并 `sftp.remove_file(normalized)` ⇒ 发出 `SSH_FXP_REMOVE`）。⇒ 产品侧链条完整；批次 159 的现象由夹具缺陷单独解释。

**本轮改动（只有夹具与验收脚本，产品代码零改动）**：① `.superpowers/sdd/b159-sftp-server.py` 的 `LoggingHandle.write` 末尾改为 `return paramiko.SFTP_OK`（保留原有 `--write-bps` 限速逻辑）；② `.superpowers/sdd/b159-accept.ps1` 新增 `Test-InputDesktop` 守卫：每轮 attempt 前用 `OpenInputDesktop` 探输入桌面，**不可用就直接 `ROUND_ABORT`**，不再把「屏幕锁着、点击全是空操作」误判成产品缺陷（脚本 `ParseFile` 0 error、纯 ASCII）。

**本轮复验状态：已完成（解锁后重跑，2026-12-26 15:2x）**。验收机解锁后重跑 `b159-run-accept.ps1 -Tags 's1,s2'`，s1：`VERDICT s1 ok=True auth_ok=5 open=1 close_bytes=33 upload_bytes=33 remote_sha=26C13B363FF0`；s2：`VERDICT s2 ok=True remote_present=False remove=1 remove_fail=0 close_bytes=6553600 big=50331648`。远端树：`TREE b159s2-remote files=0 ->`。服务端统计：`SFTPLOG b159s2 auth=6 auth_ok=6 list=4 open=1 wbegin=1 close=1 close_bytes=6553600 remove=1 remove_fail=0`。**判定：真机复核通过** —— 取消后远端半截文件被删除（`remote_present=False`、`remove=1`、`remove_fail=0`），服务端确实收到 `CMD REMOVE /big-upload.bin`（且该 REMOVE 出现在**新的 CONNECT 之后** ⇒ 与 `sftp_provider.rs` L706–745「`remove_path` 新开会话」的实现一致；`CMD CLOSE` 也确实由客户端发出、排在 REMOVE 之前）⇒ §6.12.5 第 8 条第 ① 项「块间取消后由 `transfer` 调 `remove_path` 尽力删除」对 SFTP / FTP / FTPS **真机一致成立**。

**复验环境与方法**：验收机已解锁（`OpenInputDesktop=True`、`LogonUI` 未运行、`GetCursorPos` 返回真实坐标）⇒ 探针的 hover 展开左轨「远程」悬停面板恢复正常，`s1` / `s2` 两轮都真正走到了 SFTP 上传轮。批次 159 的夹具缺陷已修（`write` 末尾 `return paramiko.SFTP_OK`）⇒ 写包不再被判失败，客户端能正常发 CLOSE（`s1` 的 `CMD CLOSE` 排在末尾的 `AUTH` / `LIST` 之前 ⇒ 是客户端自己发的，与批次 159 那版「CLOSE 排在最后」＝ paramiko 收尾关句柄的形态正好相反）。

**取消命中点**：`s2` 轮 `close_bytes=6553600`（= 25 × 256 KiB，源文件 50331648 B）⇒ 取消在**块间**命中，块间取消检查点工作正常；随后 `transfer.rs` 的取消分支调 `provider.remove_path` ⇒ 服务端 `CMD REMOVE` ⇒ 远端目录最终 `CMD LIST / (0 entries)`。

**锁屏那版复验仍作废**：`reports/b159s1.log` / `reports/b159s2.log` 现在是**本次重跑**的探针轨迹；锁屏那版（2026-12-26 14:08–14:12，两轮全部 `NFD none`、服务端 `auth=0`）已备份到 `_acceptance/b160-rerun-prebackup/`，属环境问题、不是产品结论。


**真机证据（批次 161，推进 §6.12.6 边界表未闭合项：FTPS 显式 / FTPS 隐式 / SFTP 的下载与新建·重命名·删除六轮真机验全部通过；三项未实现能力与 `SFTP_OPERATION_TIMEOUT` 口径给出代码现状评估；产品代码零改动，复用已装 release 5.1.3）**：接批次 160 handoff §12；继续复用已安装的 `D:\Program Files\FluxFile\fluxfile.exe`（**104,830,464 B**，SHA256 `088457E1B869763C38E8B9719D32E6B9364859367E3D153B7B0879B83AC5FA01`，ProductVersion **5.1.3**），本机自起只绑 `127.0.0.1` 的靶子（FTPS 显式 `:2122`、FTPS 隐式 `:2123`、SFTP `:2222`），用户真实远端零写操作；连接 `b159ftpsx01` / `b159ftpsi01` / `b159sftp01`，环境：桌面 `Default`、DPI 168（×1.75）、客户区 1280×720 逻辑像素。

六轮结果（`reports/b161-run.log` 与 `reports/b161-run3.log` 逐字回读；每轮 `APP_ERR … bytes=0 panics=0`）：

- **e4** FTPS 显式下载：`FTPLOG b161e4 stor=0 retr=1 dele=0 mkd=0 rmd=0 rnfr=0 rnto=0 listings=3 auth_tls=4 tls_ok=4 pass=0 -> CMD RETR dl-me.txt (43 bytes)`；`TREE b161e4-remote files=1 dirs=0 -> dl-me.txt:43:4A962D9AEDEF`、`TREE b161e4-local files=1 dirs=0 -> dl-me.txt:43:4A962D9AEDEF`；`VERDICT e4 ok=True retr=1 remote_sha=4A962D9AEDEF local_sha=4A962D9AEDEF seeded_sha=4A962D9AEDEF tls_ok=4`。
- **i3** FTPS 隐式下载：`FTPLOG b161i3 stor=0 retr=1 dele=0 mkd=0 rmd=0 rnfr=0 rnto=0 listings=3 auth_tls=0 tls_ok=4 pass=0 -> CMD RETR dl-me.txt (43 bytes)`；`TREE b161i3-remote files=1 dirs=0 -> dl-me.txt:43:4A962D9AEDEF`、`TREE b161i3-local files=1 dirs=0 -> dl-me.txt:43:4A962D9AEDEF`；`VERDICT i3 ok=True retr=1 remote_sha=4A962D9AEDEF local_sha=4A962D9AEDEF seeded_sha=4A962D9AEDEF tls_ok=4`。
- **s3** SFTP 下载：`SFTPLOG b161s3 auth=4 auth_ok=4 list=3 open=1 read_open=1 write_open=0 wbegin=0 close=1 remove=0 remove_fail=0 mkd=0 rmd=0 rename=0 -> CMD AUTH user=demo ok=True | CMD LIST / (1 entries) | … | CMD OPEN /dl-me.txt flags=0x0 mode=rb | CMD CLOSE /dl-me.txt written=0`；`TREE b161s3-remote files=1 dirs=0 -> dl-me.txt:43:4A962D9AEDEF`、`TREE b161s3-local files=1 dirs=0 -> dl-me.txt:43:4A962D9AEDEF`；`VERDICT s3 ok=True auth_ok=4 read_open=1 close=1 remote_sha=4A962D9AEDEF local_sha=4A962D9AEDEF seeded_sha=4A962D9AEDEF`。
- **e5** FTPS 显式新建·重命名·删除：`FTPLOG b161e5 stor=0 retr=0 dele=0 mkd=1 rmd=1 rnfr=1 rnto=1 listings=5 auth_tls=8 tls_ok=8 pass=0 -> CMD MKD b161new | CMD RNFR b161new | CMD RNTO b161renamed | CMD RMD b161renamed`；`TREE b161e5-remote files=0 dirs=0`；`VERDICT e5 ok=True mkd=1 rnfr=1 rnto=1 rmd=1 dele=0 left_files=0 left_dirs=0 tls_ok=8`。
- **i4** FTPS 隐式新建·重命名·删除：`FTPLOG b161i4 stor=0 retr=0 dele=0 mkd=1 rmd=1 rnfr=1 rnto=1 listings=5 auth_tls=0 tls_ok=8 pass=0 -> CMD MKD b161new | CMD RNFR b161new | CMD RNTO b161renamed | CMD RMD b161renamed`；`TREE b161i4-remote files=0 dirs=0`；`VERDICT i4 ok=True mkd=1 rnfr=1 rnto=1 rmd=1 dele=0 left_files=0 left_dirs=0 tls_ok=8`。
- **s4** SFTP 新建·重命名·删除：`SFTPLOG b161s4 auth=8 auth_ok=8 list=5 open=0 read_open=0 write_open=0 wbegin=0 close=0 remove=0 remove_fail=0 mkd=1 rmd=1 rename=1 -> CMD AUTH user=demo ok=True | CMD LIST / (0 entries) | … | CMD MKDIR /b161new | … | CMD RENAME /b161new -> /b161renamed | … | CMD RMDIR /b161renamed | … | CMD LIST / (0 entries)`；`TREE b161s4-remote files=0 dirs=0`；`VERDICT s4 ok=True mkd=1 rename=1 rmd=1 remove=0 left_files=0 left_dirs=0`。

**首跑 i3 / s3 失败是探针竞态，不是产品缺陷**：首跑两轮都停在原生「选择文件夹」对话框 —— 探针日志 `NFD edits=1` → `NFD typed=<downloads>` → `NFD enter ignored, sending IDOK` → `NFD still open`，服务端只看到列目录（`FTPLOG b161i3 … tls_ok=2 pass=0 ->`（无命令记录）；`SFTPLOG b161s3 auth=2 auth_ok=2 list=2 open=0 …`），下载从未开始；同批 e4 成功时探针日志是 `NFD edits=2` → … → `NFD closed`。归因：对话框刚可见时探针立刻枚举子控件、只拿到 1 个 `Edit`（初始化未完成），随后键入的路径被 shell 初始化覆盖 ⇒ 路径无效 ⇒ Enter/IDOK 不关闭对话框。⇒ 属验收探针与环境层的竞态，与产品下载链无关（产品下载链已在 e4 验通）。

**本轮只改验收装置（产品代码零改动）**：① `.superpowers/sdd/b158-probe.ps1` 的 `Set-NativeDialogPath`：找到对话框后等 900 ms 再枚举编辑框，键入后 `WM_GETTEXT` 回读路径（日志 `NFD text1=`），不等则重输一次（`NFD text2=`），再不行用 `WM_SETTEXT` 直写（`NFD text3=`）；仍不关闭则 `GetDlgItem(dlg, 1)` 取确定按钮并 `BM_CLICK`（日志 `NFD clicking ok button=`）。② `.superpowers/sdd/b161-accept.ps1` 每轮尝试上限 3→5，并新增 `NFD still open` 门禁（命中即 `ROUND_RETRY` 自动换新尝试）。改后重跑 `-Tags 'i3,s3'`（`reports/b161-run3.log`）：两轮**零重试、首试即过**，探针日志为 `NFD edits=1` → `NFD typed=F:\soft\00selfmade\FluxFile\_acceptance\b159-remote-protocols\fixture\downloads` → `NFD text1=F:\soft\00selfmade\FluxFile\_acceptance\b159-remote-protocols\fixture\downloads` → `NFD enter ignored, sending IDOK` → `NFD clicking ok button=…` → `NFD closed`。

**未实现能力的代码现状评估（批次 161 盘上回读；批次 162 已闭合其中 ② 宿主机密钥信任）**：① **网盘 OAuth 授权**：后端命令全部存在并注册于 `src-tauri/src/lib.rs`（`remote_baidu_login_start/pending/claim/cancel`、`remote_quark_login_*`、`remote_aliyun_login_start/observed/close/pending/claim/cancel`、`remote_onedrive_login_*` ＋ `auth_status/save_session/delete_session`）；原生壳 `src-tauri/src/native_ui.rs` 只识别网盘协议（`remote_is_netdisk` L2483：百度 / 夸克 / 阿里 / OneDrive），编辑与保存两处返回「网盘连接由登录流程创建，请到设置页管理。」（L3660、L3833），无登录启动 / 等待 / 认领接线；`src-tauri/ui/**` 仅有 `remote-nav-panel.slint` 的「网盘」占位文案。② **宿主机密钥信任**：批次 161 时后端命令齐备（`src-tauri/src/remote/commands.rs` 的 `remote_list_known_hosts` L808 / `remote_trust_host` L825 / `remote_forget_host` L862，注册于 `lib.rs` L531–533）而原生壳 `native_ui.rs` 与 `src-tauri/ui/**` 零引用（验收用 known_hosts 为预置）；**批次 162 已接线并真机验通**（五轮 a / b / c / d1 / d2 全过，见 §6.12.5 批次 162 证据段）：壳层改为直接用 `remote::known_hosts` 模块（`decide` / `trust` / `forget` / `load`），SFTP 侧 `HostKeyHandler` 在握手时按 (host, port, kind) 判定，未信任 / 已变更分别回抛结构化错误 `HostKeyUnknown` / `HostKeyChanged` ⇒ 弹窗确认（未知可「信任并连接」，已变更只给「拒绝」），设置页「远程 → 已信任的主机」可列可删。③ **网络驱动器接入**：后端 `src-tauri/src/dir_reader/commands.rs` 有 `mount_network_share`（L222 → `network_shares::mount_network_share`）与 `scan_network_shares`（L234 → `spawn_blocking(network_scan::scan_network_shares)`），注册于 `lib.rs` L576–577；原生壳只有 `on_remote_network_clicked` 弹 toast「网络驱动器还没有接入原生外壳：请在设置页挂载网络驱动器后再用。」（`native_ui.rs:5299`），`remote-nav-panel.slint` 只有「网络驱动器」等占位文案，无挂载表单 / 扫描结果 / 回调。

**`SFTP_OPERATION_TIMEOUT` 口径评估（本轮未改代码）**：`sftp_provider.rs:56` `SFTP_OPERATION_TIMEOUT = 30 s`；`with_timeout`（L285）用 `tokio::time::timeout` 包住**整次操作**（建连 ＋ 握手 ＋ 整份读 / 写），超时返回 `RemoteError::disconnected("{what}超过 {} 秒仍未完成，已放弃这次操作")`；`new()`（L314）注入该常量，`with_timeout(...)`（L317）可注入。被整次包裹的调用点：读取远端目录 L418、读取远端条目属性 L462、下载 `read_file`（L466、L480，整份读进内存）、上传 L513 / L557 / L604（含一次性、带进度、可取消版）、创建远程目录 L634、设置远程权限 L660、读取远程权限 L693、删除远程条目 L744、重命名远程条目 L775。`ftp_provider.rs:64` `FTP_OPERATION_TIMEOUT = SFTP_OPERATION_TIMEOUT`（两者共用同一常量，各处 `tokio::time::timeout(self.timeout, …)`）。**影响**：传输类操作受 30 s 整体上限约束，大文件或慢链路（例如 48 MB @ 1.5 MB/s ≈ 32 s）会被整体掐断、与是否有进展无关；带取消的上传在整次超时先到时也会先于取消检查点返回失败。**建议口径**（待排期）：元数据类（列目录 / 属性 / 建目录 / 改名 / 删除 / 权限）保留整次 30 s；传输类（`read_file` / `write_file*`）改为「无进展（空闲）超时」（每收到一块重置计时）或按文件大小 × 基准速率缩放，且取消令牌优先于超时。

**真机证据（批次 162：宿主机密钥信任（known_hosts）原生壳接线 —— 未知首连弹「信任并连接」、密钥变更只给「拒绝」、设置页可列可删已信任主机；五轮真机全过；本批有产品代码改动并重新打包安装）**：接批次 161 handoff §16 第 2 条的 ② 宿主机密钥信任。

**产品改动（本批唯一一批带产品代码的批次）**：① **结构化错误通道**：`src-tauri/src/remote/error.rs` 新增 `RemoteErrorKind::HostKeyUnknown` / `HostKeyChanged`（L23 / L28）并给 `RemoteError` 加 `fingerprint` / `expected_fingerprint` / `key_type` 三个字段（L86–101），`host_key_unknown` / `host_key_changed` 构造器（L115–139）把指纹与密钥类型带给壳层；SFTP 侧 `sftp_provider.rs` 的 `HostKeyHandler`（L126–163）握手时调 `known_hosts::decide` 判定，`host_key_rejection`（L167–183）把「未信任 / 已变更」分别映射成两种结构化错误（**不再退化成一句字符串**）。② **原生壳接线**：`native_ui.rs` 的 `maybe_open_hostkey_dialog`（L3085–3151）在列目录 / 写操作 / 传输三条链路的错误收尾处被调用（`finish_remote_listing` L2901、`finish_remote_write` L3424、传输收尾 L3856），命中主机密钥错误就把 host / port / 指纹 / 期望指纹 / 密钥类型 / 信任类型灌进壳层属性并 `set_remote_hostkey_open(true)`；`trust_kind_for_protocol`（L3061）**按协议定信任类型**（SFTP ⇒ SSH 公钥，FTPS 显式 / 隐式 ⇒ X.509；协议不明时只在 `key_type == "X509"` 时兜底，**绝不用 `key_type` 反推 SSH**）；`confirm_remote_hostkey`（L3202）写入 `remote-known-hosts.json` 后**自动重试打开同一目录**（只重放列目录，不自动重放写 / 传）；`clear_hostkey_dialog`（L3155）负责取消 / Esc / 点遮罩。③ **对话框**：新增 `src-tauri/ui/components/remote-hostkey-dialog.slint`（227 行；**未知**＝面板 560×300，显示 host:port / 密钥类型 / 信任类型 / 服务器指纹，按钮「信任并连接」＋「取消」；**已变更**＝面板 560×400，同时显示服务器新指纹与已信任旧指纹，**只有「拒绝」一个按钮**并提示去设置页「远程」删除旧记录后重新连接 ⇒ **不提供一键覆盖旧信任**），挂在 `app-shell.slint` L1434–1456 的窗口层（与「远程」页的删除 / 重命名 / 冲突对话框同一父容器、同一写法），Esc 优先关闭该弹窗（L1477–1481）。④ **设置页「已信任的主机」**：`settings-page.slint` L1244–1379 在「远程」分类加卡片（刷新按钮 + 空态文案 + 行列表；行内显示 host:port / 指纹 / 信任时间 / 算法 / 类型标签 + 「删除」按钮，回调 `known-host-forget(host, port, kind)` 与 `known-hosts-refresh`），**按 (host, port, kind) 三元组删除**，SSH 公钥与 X.509 证书互不影响；`models.slint` 新增 `KnownHostRow`。⑤ **台账**：`verify-slint-ui` 的 `REQUIRED_FILES` 增 `remote-hostkey-dialog.slint`；`scrim-coverage.test.mjs` 基线改为 33 文件 / 89 TouchArea（新增对话框 4 个 TouchArea：遮罩关闭 / 面板吞点击 / 确认 / 取消·拒绝）。

**打包与安装**：第 3 次 `scripts/build-release.cmd` 成功（`reports/build-guarded.log` **2,527 行、`ERR_COUNT=0`**、`Finished release profile [optimized] target(s) in 5m 01s`）；`src-tauri\target\release\fluxfile.exe` **105,106,944 B**、SHA256 `F9F1FF3F424E520795E4A9717A32F2EF698D58A735FE5F5E4714150D0BB0D6D3`；NSIS 安装包 `release\local-builds\FluxFile_5.1.3_x64-setup.exe` **51,789,829 B**、SHA256 `E20E6DE7B8EE16870EE33A98FE335ED394156E792DD4C87BB9B4BC97ACA76994`（`release\FluxFile_5.1.3_x64-setup.exe` 是已发布资产的旧副本，未覆盖）；已装 `D:\Program Files\FluxFile\fluxfile.exe` **105,106,944 B**、SHA256 `F9F1…BB0D6D3`（与构建产物逐字一致）。**用户数据零污染**：每轮「先杀进程 → 再 restore」，收尾回读 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`；`remote-known-hosts.json` 恢复为用户自己的两条真实记录（`192.168.1.9:22`、`47.120.26.175:22`），`fluxfile` 进程 0 个。

**五轮真机结果**（`reports/b162-run2.log`；靶子只有本机自起的、只绑 `127.0.0.1` 的 SFTP `:2222` 与 FTPS 显式 `:2122`，**用户真实远端零写操作**；桌面 `Default`、DPI 168（×1.75）、客户区 2240×1260 物理 = 1280×720 逻辑；每轮 `APP_ERR … bytes=0 panics=0`）：

- **a**（SFTP、known_hosts 为空）：首连弹「首次连接这台主机」面板（截帧 `_acceptance/b162-hostkey-trust/out-a/b162a-a-dialog.png`：主机 `127.0.0.1:2222`、密钥类型 `Ed25519`、信任类型 `ssh`、服务器指纹 `SHA256:2JjCNUC774ykPZMuskRX3i2+klH+LUJWOPSBexkp+eg`）；点「信任并连接」后写入记录并自动重连 ⇒ `VERDICT a ok=True ssh_entry=True list=True entries=1`；服务端 `srv-a.log` 第三次 CONNECT `SSH handshake ok` → `CMD AUTH user=demo ok=True` → `CMD LIST / (0 entries)`（前两次 CONNECT 是客户端拒绝主机密钥时的握手中断：`SSH handshake failed … [WinError 10053]`）。
- **b**（SFTP、服务端换成另一把 Ed25519 主机密钥、known_hosts 里存着旧指纹）：弹「主机密钥已变更」面板（`out-b/b162b-b-dialog.png`：同时显示服务器新指纹 `SHA256:dEp8rh9bqFV3T4blgrrPYQWGpuN1ZyxVCoAi9QnJg3M` 与已信任旧指纹 `SHA256:2Jj…`，**只有一个「拒绝」按钮**）；点「拒绝」后不写任何记录、不重连 ⇒ `VERDICT b ok=True old_entry=True alt_entry=False list=False entries=1`；`srv-b.log` 全程零 `CMD LIST`。
- **c**（SFTP、known_hosts 有一条旧记录）：设置页「远程 → 已信任的主机」列出该条（`out-c/b162c-c-list.png`），点「删除」后列表清空并弹 toast「已删除信任记录 / 已删除 127.0.0.1:2222 的信任记录。」（`out-c/b162c-c-deleted.png`）；重新连接又回到「首次连接这台主机」确认框（**不自动信任**）⇒ `VERDICT c ok=True entries_after_forget=0 list=False`；`srv-c.log` 零 `CMD LIST`。
- **d1**（FTPS 显式 `:2122`、known_hosts 里只有一条 SSH 记录）：弹 X.509 确认框 ⇒ 点「信任并连接」后 known_hosts 变成 2 条（旧 SSH ＋ 新 X.509）且目录可列 ⇒ `VERDICT d1 ok=True ssh_entry=True x509_entry=True list=True entries=2`；`srv-d1.log` 有 `TLS handshake ok (explicit)` 与列表请求。
- **d2**（SFTP `:2222`、known_hosts 里只有一条 X.509 记录）：弹 SSH 公钥确认框 ⇒ 信任后 known_hosts 变成 2 条（旧 X.509 ＋ 新 SSH）且目录可列 ⇒ `VERDICT d2 ok=True x509_entry=True ssh_entry=True list=True entries=2`；`srv-d2.log` `CMD AUTH user=demo ok=True` ＋ `CMD LIST / (0 entries)`。

**首跑五轮「几乎全败」是验收装置缺陷，不是产品缺陷（已定位并修好）**：首跑 `reports/b162-run.log` 里 a / d1 / d2 都判 `ok=False`，看起来像「弹窗根本不出现」。真因是探针动作序列里**对连接名点了两次**（相隔 3.5 s）：第一击触发首连失败 → 弹窗出现；第二击落在对话框的**全屏遮罩**上 ⇒ 被当成「取消」关掉弹窗 ⇒ 随后的「信任并连接」点击打在空白处。证据：`_acceptance/b162-hostkey-trust/out-a/b162a-step10.png` **拍到了弹窗打开的那一帧**（面板、指纹、「信任并连接」按钮齐全），而同一轮 2.5 s 后的 `b162a-a-dialog.png` 已无弹窗。修法：`.superpowers/sdd/b162-accept.ps1` 的 `$Open` 只点一次连接名并等 5 s（`mclick:remote-page-conn-name; wait:5000;`）；另把 `.superpowers/sdd/b158-probe.ps1` 里设置页按钮的命名点按布局公式改准（`settings-known-delete-0` y 183→232、`settings-known-delete-1` y 275→324、`settings-known-refresh` y 108→158；原值落在卡片说明文字上 ⇒ 首跑案例 c 点空、条目未删）。**产品代码零改动**，只改验收装置后重跑，五轮全过。

**未验 / 边界**：网盘协议不走主机密钥路径；「一键替换旧密钥」按设计不做（必须先在设置页删旧记录）；只覆盖原生壳的连接 / 列目录 / 写操作 / 传输链路；其它 DPI 未验；对话框焦点环未验。

**真机证据（批次 163：远端传输类操作超时口径由「整次 30 秒」改为「无进展（空闲）超时」；本批有产品代码改动并重新打包安装）**：接批次 161 证据段末尾的「建议口径（待排期）」，计划文档 `docs/plan-2026-12-26-b163-transfer-timeout.md`。

**产品改动**：① 新增 `src-tauri/src/remote/timeout.rs`（209 行，8,136 B；`mod timeout;` 挂 `src-tauri/src/remote/mod.rs:53`）：`IdleClock`（L34；`new` L41 / `touch` L52 / `remaining` L58 / `idle_error` L66，用 `tokio::time::Instant` ＋ `AtomicU64 last_touch_ms`，`touch` 与 `remaining` 可跨任务并发调用）、`with_idle_timeout`（L78：`loop` 里每次醒来重读 `remaining()`，剩余为零就返回空闲超时错误，否则 `tokio::select! { biased; result = &mut work => return result, _ = tokio::time::sleep(remaining) => {} }`，被 `touch` 过就继续等）、`prefer_cancelled`（L100：取消令牌已置位时底层返回的任何失败统一成 `RemoteError::protocol("传输已取消")`，让 `remote::transfer` 走取消分支删半截远端文件）；空闲超时文案「{what}超过 30 秒没有任何进展，已放弃这次操作」，与其它超时同属 `Disconnected`。② `sftp_provider.rs`：`SFTP_OPERATION_TIMEOUT`（L60，注释改为只覆盖元数据与建连）不再套传输类；新增 `SFTP_DOWNLOAD_CHUNK_BYTES = 64 * 1024`（L66）；`read_file`（L495）改为 `sftp.open` ＋ 分块读（每块 `clock.touch()`，L505 / L524）＋ `file.close()`，整体 `with_idle_timeout(&clock, "下载远程文件", work)`（L535）；`write_file`（L543 / `with_idle_timeout` L576）、`write_file_with_progress`（L586 / L624）、`write_file_with_progress_cancellable`（L632 / L676，每块 `touch` 在 L645 / L665，再经 `prefer_cancelled` L677）改空闲超时（"上传远程文件"）；元数据类（`list` / `stat` / `make_dir` / `set_permissions` / `get_permissions` / `remove_path` / `rename_path`）仍 `with_timeout` 整次 30 s。**russh-sftp 单请求超时（批次 163 真机发现并修）**：新增 `SFTP_REQUEST_TIMEOUT_SECS = 60`（L76），`open_sftp_session` 建好 `SftpSession` 后调 `set_timeout(SFTP_REQUEST_TIMEOUT_SECS)`（L305）—— 库的 `client::Config::request_timeout_secs` 默认 **10 秒**（按单个请求计时、不看是否还有进展），会在 30 秒空闲窗口之前开火：s2 真机停摆轮原本在约 10 秒处就失败，且慢链路上一个 >10 秒的请求会无视进展被判超时；放宽到空闲窗口 2 倍后由 `with_idle_timeout` 的 30 秒收口（元数据类仍由外层 `with_timeout` 30 秒收口）。③ `ftp_provider.rs`：`FTP_OPERATION_TIMEOUT`（L68）注释同改；`read_listing`（L623）改分块读（每块 `touch`），`list_via_control`（L319）传 `None`、`retrieve_via_control`（L409）带 `Some(clock)`；`read_file`（L851 / `with_idle_timeout` L868 "下载 FTP 文件"）、`write_file`（L874 / L895）、`write_file_with_progress`（L901 / L924）、`write_file_with_progress_cancellable`（L931 / L961 ＋ `prefer_cancelled` L962）改空闲超时（"上传 FTP 文件"）。④ `ftps_provider.rs`（此前传输路径**完全没有超时**）：`read_file`（L467 / L483 "下载 FTPS 文件"）、`write_file`（L489 / L513）、`write_file_with_progress`（L519 / L545）、`write_file_with_progress_cancellable`（L552 / L580 ＋ `prefer_cancelled` L581）全部补上 `with_idle_timeout`（"上传 FTPS 文件"）；`open()` 的「建立 FTPS 连接」仍整次 30 s（L372）。**口径**：每完成一块（读 / 写的每个分块）重置计时，连续 30 s 没有任何进展才放弃；取消令牌优先于超时；不做按大小缩放；不改网盘 provider 超时；不做「上传失败也清理半截远端文件」。

**测试与门禁**：`timeout.rs` 内含 6 条 `#[tokio::test(start_paused = true)]`（L115 / L133 / L152 / L170 / L188 / L197：无进展超时 / `touch` 重置截止 / 进展后停摆再等一个窗口 / 取消优先于超时 / 成功结果不被过期令牌改写 / 非取消失败保留原错误）；`remote::` 子集 ⇒ `test result: ok. 950 passed; 0 failed; 2 ignored; …1211 filtered out`（`reports/b163-cargo-test-module.log`，6 条全在日志）；全量 `cargo test` ⇒ **`test result: ok. 2156 passed; 0 failed; 7 ignored`**（`reports/b163-cargo-test.log`，b158 时为 2150）；`npm run check` 退出码 0（`reports/b163-check.log` 317 行：vitest `Test Files 398 passed (398)` / `Tests 4448 passed (4448)` ＋ 串行 `Test Files 3 passed` / `Tests 32 passed`、`SLINT_UI_OK files=44 components=38 icons=43`、`SCRIM_OK files=33 touchareas=89 shell=13 inventory=33 rail=54 rightEdge=138`、`SLINT_ICONS_OK icons=44`、`TOKENS_OK root=81 dark=60`、`SLIDER_NAMES_OK sliders=10 named=10`、`ICON_AUDIT total=140 named=119 unnamed=21 known=21 new=0`）。**补上 `set_timeout` 修复后重跑**：`cargo test` 全量 ⇒ `test result: ok. 2156 passed; 0 failed; 7 ignored`（`reports/b163-cargo-test2.log` 2,528 行）；`npm run check` 退出码 0（`reports/b163-check2.log` 317 行：`Test Files 398 passed (398)` / `Tests 4449 passed (4449)` ＋ 串行 `Test Files 3 passed` / `Tests 32 passed`、`SLINT_UI_OK files=44 components=38 icons=43`、`SCRIM_OK files=33 touchareas=89 shell=13 inventory=33 rail=54 rightEdge=138`、`SLINT_ICONS_OK icons=44`、`TOKENS_OK root=81 dark=60`、`SLIDER_NAMES_OK sliders=10 named=10`、`ICON_AUDIT total=140 named=119 unnamed=21 known=21 new=0`）。

**打包与安装**：`scripts/build-release.cmd` 退出码 0（`reports/build-guarded.log` **2,519 行、`ERR_COUNT=0`**）；`src-tauri\target\release\fluxfile.exe` **105,101,312 B**、SHA256 `C11CA063D1B03C654B8F18B49743FF278C688F03424C172150E57FFD1C499F7A`；NSIS 安装包 `release\local-builds\FluxFile_5.1.3_x64-setup.exe` **51,807,434 B**、SHA256 `D005497D2F8311B42123ED0BDA0A745EF33523699A1A9ECBFB4F2943E5A6A992`（`release\FluxFile_5.1.3_x64-setup.exe` 是已发布资产的旧副本，未覆盖）；已装 `D:\Program Files\FluxFile\fluxfile.exe` **105,101,312 B**、SHA256 `C11CA063D1B03C654B8F18B49743FF278C688F03424C172150E57FFD1C499F7A`（静默安装后哈希不符，runner 用 `Copy-Item` 从构建产物回退覆盖，与 `built_sha` 逐字一致）。**第二次打包（含 `set_timeout` 修复）**：`scripts/build-release.cmd` 退出码 0（`reports/build-guarded.log` 2,519 行、`ERR_COUNT=0`、`Finished release profile in 4m 25s`）；`src-tauri\target\release\fluxfile.exe` **105,220,608 B**、SHA256 `F3C1BB9B6BEDFC3F3F9325BBD369D484351A2298A28AC29B11F90BD463A9201F`；安装包 `release\local-builds\FluxFile_5.1.3_x64-setup.exe` **51,834,337 B**、SHA256 `732BBA7DE955FF80D7DD78507038FA12A2654FF4C7CD3D8F12356AE1DE540987`。

**真机验收（s1 / s2）**：① 首跑 `reports/b163-run.log` 两轮都被 `Test-InputDesktop` 守卫中止（`ROUND_ABORT b163s1/b163s2 (input desktop unavailable: the screen is locked, every click would be a no-op)`、`SFTPLOG b163s1 auth=0 …`、`WALL b163s1 secs=0`）⇒ 无产品结论；收尾 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`、`ACCEPT_RUNNER_DONE`。② 解锁后（`WATCH_UNLOCKED 18:17:47`）跑 `reports/b163-run2.log`（第一次打包的产物）：**s1（慢链路 `--write-bps 1200000`，48 MB 约 42 s > 30 s）通过** —— `VERDICT s1 ok=True close_bytes=50331648 remote_bytes=50331648 remote_sha=42EA91AA2C48 big_sha=42EA91AA2C48 bps=1200000 min_secs=41.9 wall_secs=86.6`；`SFTPLOG b163s1 auth=4 auth_ok=4 list=3 open=1 wbegin=1 close=1 close_bytes=50331648 remove=0 remove_fail=0 -> CMD AUTH … | CMD OPEN /big-upload.bin flags=0x301 mode=wb | CMD WRITE_BEGIN /big-upload.bin | CMD CLOSE /big-upload.bin written=50331648 | CMD LIST / (1 entries)`、`APP_ERR b163s1 bytes=0 panics=0`。**s2（停摆 `--write-bps 300`）暴露一个真实缺陷**：上传在约 10 秒处就失败（远端文件创建于 18:19:59.787、服务端日志末次写入 18:20:10，只到 `CMD WRITE_BEGIN`、无 `CMD CLOSE`；`srv-s2-first.log` 与 `_acceptance/b163-transfer-timeout/first-out-s2/` 已归档），根因是 `russh-sftp` 的 `client::Config::request_timeout_secs` 默认 **10 秒**（按单个请求计时、不看是否还有进展）先于 30 秒空闲窗口开火 ⇒ 已按上文 ② 调 `set_timeout(60)` 并重跑单测/门禁/重新打包。另：该轮脚本在量远端文件哈希时因 SFTP 服务端仍持有写句柄抛 `Get-FileHash … being used by another process` 崩掉（未产出 `VERDICT s2`、未走收尾 restore）；已修 `.superpowers/sdd/b163-accept.ps1`（先 `Stop-Servers` 再量远端文件；`ROUND_ABORT` 后跳过判定不与陈旧日志对账；每轮开头最多等 120 秒解锁）与 `b163-run-accept.ps1`（`try/finally` 保证异常时也杀进程并 restore），并给夹具 `.superpowers/sdd/b159-sftp-server.py` 的写句柄补 `flush()`（让远端半截字节真正落盘）、把 s2 探针改成每 3–5 秒拍一帧以捕获提示文案。③ **第三次（含修复的第二次产物，`reports/b163-run3.log`，`WATCH_UNLOCKED 18:46:34`）两轮全过**：安装包 `732BBA7DE955FF80D7DD78507038FA12A2654FF4C7CD3D8F12356AE1DE540987`（51,834,337 B）静默安装 `INSTALL_EXIT=0`，已装 exe **105,220,608 B**、SHA256 `F3C1BB9B6BEDFC3F3F9325BBD369D484351A2298A28AC29B11F90BD463A9201F`（与 `built_sha` 一致，无需回退）。**s1 通过**：`VERDICT s1 ok=True close_bytes=50331648 remote_bytes=50331648 remote_sha=42EA91AA2C48 big_sha=42EA91AA2C48 bps=1200000 min_secs=41.9 wall_secs=86.5`、`SFTPLOG b163s1 auth=4 auth_ok=4 list=3 open=1 wbegin=1 close=1 close_bytes=50331648 remove=0 remove_fail=0 -> CMD AUTH user=demo ok=True | CMD LIST / (0 entries) | … | CMD OPEN /big-upload.bin flags=0x301 mode=wb | CMD WRITE_BEGIN /big-upload.bin | CMD CLOSE /big-upload.bin written=50331648 | CMD LIST / (1 entries)`、`APP_ERR b163s1 bytes=0 panics=0`。**s2 通过（约 30 秒放弃）**：`VERDICT s2 ok=True wbegin=1 close_bytes=-1 remote_bytes=32740 big=50331648 bps=300 wall_secs=70.4`、`SFTPLOG b163s2 auth=4 auth_ok=4 list=3 open=1 wbegin=1 close=0 close_bytes=-1 remove=0 remove_fail=0 -> CMD AUTH user=demo ok=True | CMD LIST / (0 entries) | … | CMD OPEN /big-upload.bin flags=0x301 mode=wb | CMD WRITE_BEGIN /big-upload.bin | CMD AUTH user=demo ok=True | CMD LIST / (1 entries)`（**无 `CMD CLOSE`**、无 `CMD REMOVE`）、`APP_ERR b163s2 bytes=0 panics=0`；时间线：远端 `big-upload.bin` 创建 **18:49:08.916**（首包 **32,740 B** 已 `flush` 落盘），截帧 `_acceptance/b163-transfer-timeout/out-s2/b163s2-s2-t3.png`…`b163s2-s2-t25.png`（18:49:13–18:49:35）显示「上传中 · 0/1 个文件 · 256.0 KB / 48.0 MB · ftp://b163sftp02/big-upload.bin」＋ 取消 ✕，`b163s2-s2-t30.png`（18:49:40）显示「上传完成 / 已传输 0 个文件（0 B）失败 1 项：ftp://b163sftp02/big-upload.bin…」与远端列表 `big-upload.bin 32.0 KB` ⇒ 30 秒空闲窗口（失败落在 26.5–31.6 s 之间）生效，不再是库的 10 秒。用户数据每轮「先杀进程 → 再 restore」，回读 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`，收尾 `ALIVE=0`、`ACCEPT_DONE`、`ACCEPT_RUNNER_DONE`。

**批次 164 证据段（上传失败也清理半截远端文件；产品代码有改动；已打包、真机 s2 验收通过）**：接批次 163 证据段落尾的遗留项（批次 163 handoff §8 候选 ③），交接文档 `docs/handoff-2026-12-26-fluxfile-b164-upload-failure-cleanup.md`。

**产品改动**：`src-tauri/src/remote/transfer.rs` —— `upload_file` 记录 `had_existing_target = existing.contains(&name)`（目标上传前是否已存在；冲突判断改为 `had_existing_target && !overwrite`）与 `written_so_far: Arc<AtomicU64>`（有进度汇聚器时分块写路径的 `on_progress` 先 `written.store(written_now, Ordering::Relaxed)` 再 `sink.advance_file`）；非取消失败分支改为：`!had_existing_target || written_so_far > 0` 时 `provider.remove_path(connection_id, target, false)` 尽力删半截文件，再 `report.record_failure`。取消分支保持总是删；覆盖上传未写任何数据即失败时不删（保留原文件）；新建目标的半截文件总会清理。

**测试**：新增 `FailingUploadProvider` 替身 ＋ 3 条单测（`a_failed_upload_removes_the_half_written_new_remote_file` / `an_overwrite_rejected_before_any_write_keeps_the_original_remote_file` / `a_failed_overwrite_after_writing_removes_the_half_written_file`）；`reports/b164-cargo-test.log` 首跑 2155 passed / 4 failed（`busy::tests::*` 3 条 ＋ `global_search::index::tests::w20_serial_commit_merge_preserves_all_segment_files`，既有环境 / 并行 flaky，与本批无关），重跑 `reports/b164-cargo-test2.log` = **2159 passed / 0 failed / 7 ignored**（24.49 s）。门禁 `npm run check` 全绿退出码 0（`reports/b164-check.log`：vitest 398 files / 4449 tests ＋ 串行 3 / 32；`SLINT_UI_OK files=44 components=38 icons=43`、`SCRIM_OK files=33 touchareas=89`）。

**打包**：`scripts\build-release.cmd` 成功（`reports/build-guarded.log`）；exe **105,473,536 B**、SHA256 `3659A41FEF85939F69FD57360EBEB2F02435701229E50CDCB2EE53282B147707`；安装包 `release\local-builds\FluxFile_5.1.3_x64-setup.exe` **51,794,741 B**、SHA256 `11543E195177190276B08F47C724FCB7EC6D60A6D989F94228CF71CF327AD952`。

**真机验收（s2，两轮）**：① 首跑 `reports/b164-run.log`：安装成功（`INSTALL_EXIT=0`、`INSTALL_FALLBACK=copy-from-target`、已装 exe 与 `built_sha` 一致），s2 `VERDICT s2 ok=True wbegin=1 close_bytes=-1 remote_bytes=32740 wall_secs=71`，但 `SFTPLOG b163s2 … remove=0 remove_fail=1` —— 客户端确实发出了 `REMOVE /big-upload.bin`（服务端日志 `REMOVE_FAIL … errno=13 PermissionError`），失败根因在夹具：服务端写线程在限速 sleep（约 109 s）中仍以不可删除共享模式持有写句柄，Windows 下 `os.remove` 报 PermissionError 13。**已修夹具** `.superpowers/sdd/b159-sftp-server.py`：`open()` 在 Windows 走 `open_share_delete()`（`CreateFileW` 带 `FILE_SHARE_READ|WRITE|DELETE` + `msvcrt.open_osfhandle`），让删除行为等同 POSIX unlink（名字立即可见消失、最后一个句柄关闭时释放）。② 复验 `reports/b164-run2.log`：**`VERDICT s2 ok=True wbegin=1 close_bytes=-1 remote_bytes=-1 big=50331648 wall_secs=71`**、`SFTPLOG b163s2 auth=5 auth_ok=5 list=3 open=1 wbegin=1 close=0 close_bytes=-1 remove=1 remove_fail=0 -> CMD OPEN /big-upload.bin flags=0x301 mode=wb | CMD WRITE_BEGIN /big-upload.bin | CMD REMOVE /big-upload.bin | CMD LIST / (0 entries)`、`APP_ERR b163s2 bytes=0 panics=0`；每轮 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`，收尾 `ALIVE=0`、`ACCEPT_DONE`、`ACCEPT_RUNNER_DONE`（第二轮 `INSTALL_EXIT=2`：同版本同 SHA 安装守卫静默退出，已装 exe SHA 与 `built_sha` 一致）。已知边界（设计取舍）：`progress: None` 走 `write_file` 路径时覆盖上传失败不清理、覆盖上传首块未写出即失败不清理。

**批次 165 证据段（网络驱动器接入原生壳：设置页「远程」分类上下两张卡片 ＋「添加网络驱动器」窗口层面板（SMB 扫描 / 手工填写 / 校验 / 挂载）＋ 每行卸载 ＋ 左轨远程悬停面板「网络驱动器」项跳设置页；产品代码有改动；已打包、真机四轮验收通过）**：接 handoff b164 §8 候选 ②，计划 `docs/plan-2026-12-26-b165-network-drive.md`，交接 `docs/handoff-2026-12-26-fluxfile-b165-network-drive.md`。

**产品改动**：`src-tauri/ui/models.slint`（`NetworkDriveRow` / `NetworkShareRow`）；新增 `src-tauri/ui/components/network-mount-dialog.slint`（560×520 面板，7 个 `TouchArea`）；`settings-page.slint`（`remote-card-height = (页面高 − 101 − 12) / 2`，第二张「网络驱动器」卡片：刷新 / 添加网络驱动器 / 空态 / 行 72 步 64 高 / 卸载）；`app-shell.slint`（属性 `network-mount-visible` 与回调 `network-mount-open` **不能同名**（Slint 编译期硬错，属性改名 `network-mount-visible`），窗口层挂面板、Esc 优先关闭、7 个回调转发）；`src-tauri/src/dir_reader.rs`（`scan_network_shares_blocking` / `mount_network_share_blocking` / `disconnect_drive_blocking` 三个阻塞入口 ＋ `pub(crate) use network_scan::NetworkShareEntry`）；`src-tauri/src/native_ui.rs`（`network_drive_rows` / `refresh_drive_models` / `network_share_row` / `open_network_mount` / `start_network_scan` / `network_share_picked` / `save_network_mount` / `unmount_network_drive`、7 个回调、启动改 `refresh_drive_models`、`on_remote_network_clicked` 改为跳设置页远程分类并刷新模型、1 条单测）；`scripts/verify-slint-ui.mjs`（`REQUIRED_FILES` 44 → 45）、`scripts/__tests__/scrim-coverage.test.mjs`（files 33 → 34 / touchareas 89 → 96 基线）。

**测试与门禁**：`cargo test --lib` 最终 **2160 passed / 0 failed / 7 ignored**（`reports/b165-cargo-test3.log`；首跑 `reports/b165-cargo-test.log` 因 Slint 属性与回调同名编译失败 → 改名后 `reports/b165-cargo-test2.log` 2159 passed / 1 failed（`global_search::index::tests::w20_serial_commit_merge_preserves_all_segment_files`：tantivy `ErrorInThread("An index writer was killed")`，与本批无关的既有偶发），单跑 `reports/b165-cargo-retest.log` 1 passed、整跑复跑全绿）；`npm run check` 退出码 0（`reports/b165-check.log`：vitest 398 files / 4451 tests ＋ 串行 3 / 32；`SLINT_UI_OK files=45 components=39 icons=43`、`SCRIM_OK files=34 touchareas=96 shell=13 inventory=34 rail=54 rightEdge=138`、`ICON_AUDIT total=140 named=119 unnamed=21 known=21 new=0`、`TOKENS_VERIFY_OK root=81 dark=60 exempt=15 alias=7 slint=7 slintTokens=572`、`SLIDER_NAMES_OK sliders=10 named=10`）。终态后在 spec 文档追加证据（未改源码）后复核仍为 `SCRIM_OK files=34 touchareas=96 shell=13 inventory=34 rail=54 rightEdge=138` / `SLINT_UI_OK files=45 components=39 icons=43`。

**打包**：`scripts\build-release.cmd` 成功（`reports/build-guarded.log`，`Finished release profile [optimized] target(s) in 15m 01s`）；exe **105,460,224 B** / SHA256 `4A2B426521C3F5DA6B76DDA2DFE9C08FDDACDF5EEA9660DCA146F8B1EA559A98`；安装包 `release\local-builds\FluxFile_5.1.3_x64-setup.exe` **51,863,553 B** / SHA256 `751E4859CC4F4575B098847FE62E538EBBEAC66BD97557FC5EE64FAE17057CCA`（mtime 2026-12-26 22:17:29）。

**真机验收（四轮，`reports/b165-run.log` t1 ＋ `reports/b165-run2.log` t2–t4）**：环境：release 产物静默安装（首跑 `INSTALL_EXIT=0`；第二跑同 SHA `INSTALL_EXIT=2` 属同版本守卫）、已装 exe 与 `built_sha` 逐字一致、桌面 `Default`、DPI 168（×1.75）、客户区 2240×1260 物理 = 1280×720 逻辑；临时 SMB 共享 `net share FluxFileProbe165=<repo>\_acceptance\b165-network-drive\share /grant:everyone,read`（`SHARE_READY=True`、验收尾 `SHARE_REMOVED=True`）。**t1**（设置页 → 远程分类）：上下两张卡片（已信任的主机 / 网络驱动器）＋「刷新」「添加网络驱动器」＋空态文案；点「添加网络驱动器」弹面板，自动扫描 `找到 5 个共享位置…`（列表可见 `\\172.27.128.1\FluxFileProbe165` / `\\192.168.1.2` 仅主机 / `\\192.168.1.8\FluxFileProbe165`）；空表单点「挂载」⇒ 红色错误行「请填写主机名称或 IP 地址。」、面板不关；点「扫描网络共享」重扫不崩（`APP_ERR b165t1 bytes=0 panics=0`）；点结果行 0 ⇒ 主机 `172.27.128.1` ＋ 共享名 `FluxFileProbe165` 自动填入、错误行清空；「取消」后整帧与打开前远程页逐字节相同（145,795 B）。**t2**（手工填写 → 挂载）：主机 `127.0.0.1` / 共享名 `FluxFileProbe165` / 盘符 `Z:` → 点「挂载」⇒ 面板关闭、卡片立即出现行：「数据 / Z:/ / NTFS · 可用 46.9 GB / 共 431.0 GB」＋「卸载」；`MOUNT_CHECK tag=t2 z_file=True`（驱动脚本读 `Z:\hello165.txt` 成功；`net use` 在本进程枚举不到应用进程建立的 WNet 映射属预期）；`b165t2-app.err` 仅 44 B 既有日志 `[native-ui] drive-connected: Z:\ focus=true`（无 panic）。**t3**（左轨远程悬停面板）：悬停「打开远程位置」→ 面板显示「远程连接设置 / 网络驱动器 / 网盘 / 远程连接」；点「网络驱动器」⇒ 落到设置页「远程」分类、网络驱动器卡片列出已挂载的 `Z:/` 行（`APP_ERR b165t3 bytes=0`）。**t4**（卸载）：进入设置页远程分类时仍列出 `Z:/` 行；点该行「卸载」⇒ 卡片回空态「还没有映射网络驱动器。点击右上角『添加网络驱动器』连接局域网里的共享文件夹。」；`UNMOUNT_CHECK tag=t4 z_gone=True z_in_net_use=False z_drive=False`（`APP_ERR b165t4 bytes=0`）。每轮均「先杀进程 → restore」：`RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`，收尾 `ALIVE=0`、`ACCEPT_DONE`、`ACCEPT_RUNNER_DONE`。**本轮工具坑**：① Slint 属性与回调不可同名（`network-mount-open` 属性改名 `network-mount-visible`）；② 对话框打开后首个 `utext`（KEYEVENTF_UNICODE SendInput）必定丢失（4/4 复现，与字段无关），验收驱动先发一次热身 `utext` 并取消重开再正式输入（字段本身可收 `type:` 的 PostMessage 字符，非产品缺陷）；③ `type:` 的标点会被丢弃（主机 `127.0.0.1` 落成 `127001`），带点号的值用 `utext`；④ `cargo test --lib` 首跑编译失败后日志被旧进程占用，需等旧任务终态后换日志名重跑。

**已知边界**：仅 SMB 协议；盘符留空由后端自动分配未单独真机点验；用户名 / 密码非空（带凭据挂载）与挂载失败错误行未单独点验；面板 X 按钮 / Esc / 点遮罩关闭未单独点验（取消已验证）；点驱动器滑轨里的网络盘未点验。

**批次 166 证据段（凭据目录修复 ＋「清空已保存的密码」入口；产品代码有改动；已打包、真机三轮验收通过）**：接批次 165 handoff §8，计划 `docs/plan-2026-12-26-b166-credential-clear.md`，交接 `docs/handoff-2026-12-26-fluxfile-b166-credential-clear.md`。

**产品改动**：`src-tauri/src/native_ui.rs` —— `RemoteFormInput` 增 `clear_password: bool`；`write_remote_connection(user_data_dir, app_data_dir, input)` / `remove_remote_connection(user_data_dir, app_data_dir, id)` 接收 `app_data_dir`，密文写 / 删一律改走应用数据目录（旧构建写到 `user-data\remote-credentials.json` 的遗留副本在保存新密码 / 清空 / 删除时由 `delete_credential_from_both_dirs` 顺带清除）；清空密码＝表先写 `credentialKey: null` 再删密文（勾选优先于同时输入的密码，与 Vue 端 `clearPassword` 同语义）；`open_remote_form_edit` 按 `connection.credential_key.is_some()` 设 `can-clear-password`；`save_remote_form` / `confirm_remote_delete` 与两个回调改传 `app_data_base_directory()`。`src-tauri/ui/components/remote-connection-form.slint` —— 面板 470 → 506 高；新增 `field-clear-password`（in-out）与 `can-clear-password`（in）属性；在提示行下新增一行复选框「清空已保存的密码」（`visible: root.can-clear-password`，勾选态实心主色 ＋ `Icons.check`，整行一个 `TouchArea`）；TouchArea 9 → 10。`src-tauri/ui/app-shell.slint` —— 新增 `remote-form-clear-password` / `remote-form-can-clear-password` 并透传到表单。`scripts/__tests__/scrim-coverage.test.mjs`（touchareas 96 → 97）。

**测试与门禁**：`cargo test --lib` = **2162 passed / 0 failed / 7 ignored**（`reports/b166-cargo-test.log`，22.57 s；较上批 +2 条新单测：`clearing_the_password_drops_the_key_and_the_cipher_even_with_a_typed_password`、`saving_a_new_password_removes_the_legacy_copy_from_the_user_data_directory`；既有 b155 表单测试改用 `user-data` ＋ 根两个临时目录，并在新增连接用例里用 `remote::resolve_connection(&user_data, &app_data, &id)` 断言内核能解出刚保存的密码）。`npm run check` 退出码 0（`reports/b166-check.log`：vitest 398 files / 4452 tests ＋ 串行 3 files / 32 tests；`SLINT_UI_OK files=45 components=39 icons=43`、`SCRIM_OK files=34 touchareas=97 shell=13 inventory=34 rail=54 rightEdge=138`、`TOKENS_VERIFY_OK root=81 dark=60 exempt=15 alias=7 slint=7 slintTokens=572`、`ICON_AUDIT total=140 named=119 unnamed=21 known=21 new=0`、`SLIDER_NAMES_OK sliders=10 named=10`）。

**打包**：`scripts\build-release.cmd` 成功（`reports/build-guarded.log`，`Finished release profile [optimized] target(s) in 4m 14s`）；exe **105,372,160 B** / SHA256 `FAC477C09D82125B9274F5F461FEAF416259B6DE76AF778239BB42280817B0BE`（mtime 2026-12-26 23:14:44）；安装包 `release\local-builds\FluxFile_5.1.3_x64-setup.exe` **51,766,705 B** / SHA256 `58047B60CDFCC1BA70DE914F411FC0586F441BE956D91C623FC6EFE6D6D14B0C`（mtime 2026-12-26 23:14:43）。

**真机验收（三轮 t1–t3，`reports/b166-run.log` ＋ t2 复跑 `reports/b166-run-t2b.log`；探针 `.superpowers/sdd/b166-probe.ps1`、驱动 `b166-accept.ps1`、runner `b166-run-accept.ps1`）**：环境 release 静默安装（首跑 `INSTALL_EXIT=0`；t2 复跑同 SHA `INSTALL_EXIT=2` 属同版本守卫、已装 exe 与 `built_sha` 一致）、桌面 `Default`、DPI 168（×1.75）、客户区 2240×1260 物理 = 1280×720 逻辑；每轮先 restore 到 b159 基线再灌空连接表 `{"connections":[]}`，记 `BASE vault=4 legacy_exists=False`。**t1（新建带密码连接）**：新建 `Probe166`（`127.0.0.1` / `demo` / `pass166`）保存 ⇒ `STATE b166t1 conn_count=1 id=b19e45d7084f4f9c98e767b4df56b0c2 cred_key=b19e45d7084f4f9c98e767b4df56b0c2 vault_base=4 vault_now=5 vault_added=1 vault_removed=0 legacy_exists=False legacy_added=0` —— 密文落到应用数据根 vault，`user-data\remote-credentials.json` 未生成；`APP_ERR bytes=0 panics=0`。**t2（编辑清空密码）**：新建后点 `remote-page-edit-0`，帧 `b166t2-t2-edit-before.png` 肉眼确认面板多出「清空已保存的密码」未勾选行；点 `form-clear-password` 后 `b166t2-t2-ticked.png` 显示橙底勾选；保存后再打开编辑 `b166t2-t2-edit-after.png` 该行消失（`credentialKey` 已空 ⇒ 不再显示）；`STATE b166t2 conn_count=1 id=afcbc4177c8347128145bc73f989f2b0 cred_key=(none) vault_base=4 vault_now=4 vault_added=0 vault_removed=0 legacy_exists=False legacy_added=0`；帧比对 `DIFF t2-edit-before vs t2-edit-after rect=404,499,876,529 step=4 samples=944 changed=43 mean=11.69 max=603`（首跑 `reports/b166-run.log` 里该行 `samples=0` 是驱动把末两参误写成宽高 472,30 致负矩形，**非产品问题**，已改正并独立复跑，见 `reports/b166-run-t2b.log`）；`APP_ERR bytes=0 panics=0`。**t3（删除连接清理真实密文）**：新建后点 `remote-page-delete-0` → `confirm-delete` ⇒ `STATE b166t3 conn_count=0 id= cred_key=(none) vault_base=4 vault_now=4 vault_added=0 vault_removed=0 legacy_exists=False legacy_added=0`（连接表空、vault 相对基线无新增残留）；`APP_ERR bytes=0 panics=0`。每轮均「先杀进程 → restore」：`RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`；收尾 `ALIVE=0`、`ACCEPT_DONE`、`ACCEPT_RUNNER_DONE`。**本轮工具坑**：① 探针 `diff` 动作参数是 `x0,y0,x1,y1`（右下角坐标，不是宽高），负矩形会静默给出 `samples=0`；② 表单增高后所有 form 点位整体上移 18 逻辑像素（面板 520×506 落在 `(380,107)`，字段 y＝230/268/306/344/382/420/458，芯片 y＝190，保存/取消 y＝573，清空行点击点 `460,513`）；③ 同版本安装包二次静默安装返回 `INSTALL_EXIT=2` 属守卫，不是失败（exe 哈希与 `built_sha` 一致已核对）。

**批次 167 证据段（端到端 SFTP 凭据验证；本批产品代码零改动、未重新打包，复用批次 166 release 产物；计划 `docs/plan-2026-12-26-b167-sftp-e2e-auth.md`，交接 `docs/handoff-2026-12-26-fluxfile-b167-sftp-e2e-auth.md`）**：补齐批次 166 的「未做真实服务器端到端鉴权验密」边界。装置：本地 SFTP 夹具服务器 `.superpowers/sdd/b159-sftp-server.py`（`--port 2222 --user demo --password b159pass`，主机密钥 `_acceptance\b159-remote-protocols\certs\ssh_host_ed25519_key`，服务根 `_acceptance\b167-sftp-e2e-auth\serveroot` 内放 `hello-sftp.txt` 与 `docs/readme.txt` 共 2 个条目）；探针复用 `.superpowers/sdd/b166-probe.ps1`（表单新点位），驱动 `.superpowers/sdd/b167-accept.ps1`，runner `.superpowers/sdd/b167-run-accept.ps1`（不重新安装，核对已装 exe 与 `built_sha` 一致 = `FAC477C0…`、105,372,160 B）；每轮先 restore 到 b159 基线、灌空连接表 `{"connections":[]}`，`BASE vault=4 legacy_exists=False`，桌面 `Default`、DPI 168（×1.75）、客户区 2240×1260 物理 = 1280×720 逻辑。**t1（正确密码）**：原生表单新建 `ProbeSFTP`（`127.0.0.1` / `2222` / `demo` / `b159pass`）保存 → 点连接行 → 未知主机密钥弹窗 → 点「信任并连接」→ 服务器日志 `CMD AUTH user=demo ok=True`、`CMD LIST / (2 entries)`；`VERDICT t1 ok=True auth_ok=True list=True list_two=True conn_id=True cred_key_set=True vault_added=1`；帧 `out-t1/b167t1-t1-after.png` 显示 `目录内容 · ProbeSFTP` 下列出 `docs`（文件夹）与 `hello-sftp.txt`（26 B），连接行 `127.0.0.1:2222`；`APP_ERR b167t1 bytes=0 panics=0`。**t2（错误密码）**：新建 `ProbeSFTPBad`（`demo` / `wrongpass`）保存 → 点连接行 → 信任主机密钥 → 服务器日志只有 `CMD AUTH user=demo ok=False`、无任何 `CMD LIST`；`VERDICT t2 ok=True auth_fail=True auth_ok=False list=False conn_id=True cred_key_set=True vault_added=1`；帧 `out-t2/b167t2-t2-after.png` 显示顶部与内容区红字「服务器拒绝了该用户名或密码」、不列任何条目；`APP_ERR b167t2 bytes=0 panics=0`。每轮 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`；收尾 `ALIVE=0`、`ACCEPT_DONE`、`ACCEPT_RUNNER_DONE`，夹具 python 进程归零。两条合起来证明：原生表单保存的密码确实经应用数据目录的 DPAPI vault 解析并送进 SSH 密码认证（正确密码能列目录、错误密码被拒且界面如实报错）。

**批次 168 证据段（原生远程页非空目录递归删除；产品代码有改动；单测、门禁、打包与 release 真机验收三轮 t1 / t2 / t3 全过）**：接批次 167 handoff §6 第 4 项与本表「目录内容的写操作与传输」行的删除边界。计划 `docs/plan-2026-12-27-b168-recursive-remote-delete.md`，交接 `docs/handoff-2026-12-27-fluxfile-b168-recursive-remote-delete.md`。**产品改动**：新增 `src-tauri/src/remote/remove_tree.rs`（`REMOTE_REMOVE_MAX_DEPTH = 64`；`RemoteRemoveFailure { path, message }`；`RemoteRemoveReport { removed, failures }`（`is_complete` / `first_failure`）；`remove_tree` 先 `normalize_remote_path`、拒绝远端根 `/`，再做后序递归：`read_dir` → 仅 `is_dir && !is_symlink` 才递归、其余 `remove_path(..., false)` → 子项失败继续删兄弟、本层不净不删目录且不重复记失败、干净才 `remove_path(dir, true)` 并 `removed += 1`；`read_dir` 失败原样记失败）；`remote/mod.rs` 导出；`native_ui.rs` 新增 `RemoteWriteOutcome { Done, Removed(report) }`、`removal_success_message`（「已删除 N 项。」）/ `removal_partial_message`（「已删除 N 项，M 项没删掉。第一项：路径（原因）」），`run_remote_write` 对 `Remove { is_dir: true }` 调 `remote::remove_tree`，`finish_remote_write` 完整走成功 toast ＋ `open_remote_directory` 重载、不全则逐条 `eprintln!` ＋ warning toast「<动作>部分失败」并同样重载，删除确认的请求 / 确认 / 取消三处维护 `remote-entry-delete-is-dir`；`app-shell.slint` 新增 `remote-entry-delete-is-dir`，`RemoteDeleteConfirm` 的 `question` 对目录改为「确定要删除文件夹「…」及其中全部内容吗？删除后无法恢复。」（未新增 TouchArea，`SCRIM_OK` 计数与 b167 相同）。**测试与门禁**：`cargo test --lib` 全量 **2169 passed / 1 failed / 7 ignored**（`reports/b168-cargo-test.log`；新增 8 条单测：`remove_tree.rs` 7 条 ＋ `native_ui.rs` 的 `a_directory_removal_reports_both_what_went_and_what_stayed`；唯一失败 `global_search::index::tests::w20_serial_commit_merge_preserves_all_segment_files` 为既有 W-20 并发高负载环境偶发，门禁结束后单跑 `reports/b168-w20-rerun3.log` 1 passed / 13.09 s）；`npm run check` 退出码 0（`reports/b168-check.log`：vitest 398 files / 4456 tests＋串行 3 files / 32 tests；`SLINT_UI_OK files=45 components=39 icons=43`、`SCRIM_OK files=34 touchareas=97 shell=13 inventory=34 rail=54 rightEdge=138`、`TOKENS_VERIFY_OK root=81 dark=60 exempt=15 alias=7 slint=7 slintTokens=572`、`ICON_AUDIT total=140 named=119 unnamed=21 known=21 new=0`、`SLIDER_NAMES_OK sliders=10 named=10`）。**打包与真机验收**：`scripts\build-release.cmd` 成功（`reports/build-guarded.log`：`Finished \`release\` profile [optimized] target(s) in 4m 32s`）；新 exe **105,651,200 B** / SHA256 `4ADA862545D5E06B57E1AF20A9118B6F78F238CD46A7C9E0DB4E65B35CB17CB0`（mtime 2026-12-27 00:27:51）、新安装包 `release\local-builds\FluxFile_5.1.3_x64-setup.exe` **51,824,873 B** / SHA256 `371ADAA7F32DA07198D85E9CEB77053EDB5BC436848678AC0DD94CC881A33BD6`（mtime 2026-12-27 00:27:50）；**真机验收（三轮 t1 / t2 / t3 全过，`reports/b168-run.log`，驱动 `.superpowers/sdd/b168-accept.ps1` / `b168-run-accept.ps1`、占位夹具 `b168-hold-open.py`，探针复用 `b166-probe.ps1`，SFTP 夹具 `b159-sftp-server.py`）**：安装 `INSTALL_EXIT=0`、`INSTALL_FALLBACK=copy-from-target sha=4ADA8625…`、`EXE_BYTES=105651200 sha=4ADA8625… built_sha=4ADA8625…`（已装 exe 与 built 一致）；环境桌面 `Default`、DPI 168（×1.75）、客户区 2240×1260 物理 = 1280×720 逻辑。**t1（递归删除）** `VERDICT t1 ok=True auth_ok=True rm_a=True rm_b=True rmdir_sub=True rmdir_tree=True ordered=True fail=False keep_removed=False reload_list=True tree_gone=True keep_there=True`；`SERVERLOG t1 CMD LIST / (2 entries) | CMD LIST /tree (2 entries) | CMD REMOVE /tree/a.txt | CMD LIST /tree/sub (1 entries) | CMD REMOVE /tree/sub/b.txt | CMD RMDIR /tree/sub | CMD RMDIR /tree | CMD LIST / (1 entries)`；`DISK t1 keep.txt`；`APP_ERR b168t1 bytes=0 panics=0`；确认面板帧 `out-t1/b168t1-t1-confirm.png` 肉眼核对到「确定要删除文件夹「tree」及其中全部内容吗？删除后无法恢复。」，`out-t1/b168t1-step57.png` 显示列表只剩 `keep.txt` 与绿色✓ toast 标题「删除」（正文行被窗口捕获底缘裁掉，由单测 `a_directory_removal_reports_both_what_went_and_what_stayed` 覆盖）。**t2（部分失败）** `VERDICT t2 ok=True auth_ok=True rm_a=True remove_fail=True rmdir_any=False keep_removed=False reload_list=True tree_there=True a_gone=True b_there=True keep_there=True`；`SERVERLOG t2 CMD LIST / (2 entries) | CMD LIST /tree (2 entries) | CMD REMOVE /tree/a.txt | CMD LIST /tree/sub (1 entries) | REMOVE_FAIL /tree/sub/b.txt errno=13 error=PermissionError(13, '另一个程序正在使用此文件，进程无法访问。') | CMD LIST / (2 entries)`；`DISK t2 tree,keep.txt,tree\sub,tree\sub\b.txt`；`APP_ERR b168t2 bytes=102 panics=0`（`[native-ui] remote removal left behind: /tree/sub/b.txt — 远端拒绝了访问：Permission denied`）；`out-t2/b168t2-t2-confirm.png` 同样显示目录整句、`out-t2/b168t2-step57.png` 显示橙色警示 toast 标题「删除部分失败」且列表仍为 `tree` / `keep.txt`。**t3（取消）** `VERDICT t3 ok=True auth_ok=True remove_any=False rmdir_any=False fail=False a_there=True b_there=True keep_there=True`；`SERVERLOG t3 CMD LIST / (2 entries)`；`APP_ERR b168t3 bytes=0 panics=0`；`out-t3/b168t3-t3-after.png` 确认框已关、`tree` / `keep.txt` 两项原样且 `tree` 仍选中。每轮 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`，收尾 `ALIVE=0`、`ACCEPT_DONE`、`ACCEPT_RUNNER_DONE`；服务端日志 `_acceptance/b168-recursive-remote-delete/srv-t1.log` / `srv-t2.log` / `srv-t3.log`。

**批次 169 证据段（FTP / FTPS 递归删除真机点验；产品代码零改动、未重新打包，复用批次 168 release 产物）**：闭合批次 168 证据段留下的「FTP / FTPS 递归未真机点验」边界。计划 `docs/plan-2026-12-27-b169-ftp-ftps-recursive-delete.md`，交接 `docs/handoff-2026-12-27-fluxfile-b169-ftp-ftps-recursive-delete.md`。装置：夹具 `.superpowers/sdd/b159-ftps-server.py`（服务根 `_acceptance/b169-ftp-recursive-delete/serveroot` 每轮重建为 `tree/a.txt`、`tree/sub/b.txt`、`keep.txt`），探针复用 `b158-probe.ps1`（动作序列沿用批次 161 的 `$Open`，选中 `remote-page-entry-0` 目录 `tree` → `remote-page-delentry` → `confirm-delete`），驱动 `.superpowers/sdd/b169-accept.ps1`、runner `b169-run-accept.ps1`（不重装，核对已装 exe 与 `built_sha` 一致 = `4ADA862545D5E06B57E1AF20A9118B6F78F238CD46A7C9E0DB4E65B35CB17CB0`、105,651,200 B）。**三轮全过（`reports/b169-run.log` 9,938 B；`reports/b169-run.err.log` 0 B）**：f1 纯 FTP（`ftp`，端口 2121，无 TLS）`VERDICT ok=True dele=2 rmd=2 ordered=True reload=True tree_gone=True keep_there=True left_files=1 left_dirs=0 tls_ok=0 auth_tls=0`，`ORDER idxA=33 idxB=49 idxSub=56 idxTree=62 lastList=69`；e1 FTPS 显式（`ftps_explicit`，2122）`ok=True … tls_ok=9 auth_tls=9`，`ORDER 49/73/84/94 lastList=105`；i1 FTPS 隐式（`ftps_implicit`，2123）`ok=True … tls_ok=9 auth_tls=0`，`ORDER 37/55/63/70 lastList=78`。三轮服务器命令序列一致：`CWD /tree | CWD /tree | DELE a.txt | CWD /tree/sub | CWD /tree/sub | DELE b.txt | CWD /tree | RMD sub | RMD tree`（2 条 `CMD DELE` ＋ 2 条 `CMD RMD`，后序成立，`RMD tree` 之后仍有列目录重载）；每轮 `TREE … files=1 dirs=0 -> keep.txt:20`、`APP_ERR bytes=0 panics=0`、`RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`；收尾 `ALIVE=0`、`ACCEPT_DONE`、`ACCEPT_RUNNER_DONE`，夹具进程归零。**截图核对**：`out-e1/b169e1-b169e1-confirmcrop.png` 与 `out-f1/b169f1-b169f1-confirmcrop.png`（1330×560）均显示标题「删除远程条目」、正文「确定要删除文件夹「tree  及其中全部内容吗？删除后无法恢复。」、按钮「取消」/ 红色「删除」（观察项：`tree` 后右引号 `」` 在界面上不可见，疑似字体缺字形，未改代码）；`out-e1/b169e1-b169e1-toast.png`（2240×1260）显示 toast「✓ 删除 / 已删除 4 项。」且「目录内容 · Local FTPS Explicit」只剩 `keep.txt`（20 B）；`out-e1/…-donecrop.png` 与 `out-i1/…-donecrop.png` 终态列表均只剩 `keep.txt`（20 B）。**首轮驱动 bug**：首轮三轮功能全过，仅 f1 因 `$tlsOk` 运算符优先级（PowerShell `-and` 与 `-or` 同优先级左结合）被误判 `ok=False`；加括号修复后全量重跑三轮，首轮日志另存 `reports/b169-run-first.log`（9,941 B）。取证 `_acceptance/b169-ftp-recursive-delete/`（`srv-f1/e1/i1.log`、`out-f1/e1/i1` 各 17 文件，共 55 文件 / 3,543,852 B）。

**批次 170 证据段（远程递归删除部分失败清单抬进窗口层对话框；产品代码有改动；单测、门禁、打包与 release 真机验收三轮 p1 / p2 / p3 全过）**：接批次 169 handoff §6 第 1 项（候选 B），计划 `docs/plan-2026-12-27-b170-remote-remove-failures-ui.md`，交接 `docs/handoff-2026-12-27-fluxfile-b170-remove-failures-ui.md`。**产品改动**：新增 `src-tauri/ui/components/remote-remove-failures-dialog.slint`（面板 560×440，整窗居中，自带遮罩；标题「删除部分失败」、汇总行「已删除 N 项，M 项没删掉。」、`Flickable` 限高 300px 逐条显示路径（`overflow: elide`）与原因（`wrap: word-wrap`）、右下「知道了」按钮；恰好 3 个 `TouchArea` —— 遮罩 / 面板吞点击 / 按钮）；`models.slint` 新增 `RemoteRemoveFailureItem { path, message }`；`app-shell.slint` 新增 `remote-remove-failures` / `remote-remove-failures-removed` / `remote-remove-failures-open`、回调 `remote-remove-failures-dismissed`、窗口层挂载（`RemoteHostkeyDialog` 之后）与 Escape 分支（hostkey 之后 conflict 之前）；`native_ui.rs` 新增 `removal_failure_rows`（顺序与文本原样透传）、`finish_remote_write` 部分失败分支在逐条 `eprintln!` 与 warning toast 之后设模型并打开对话框（照旧重载）、`on_remote_remove_failures_dismissed` 关面板并清空清单（不动 toast）、单测 `a_partial_removal_lists_every_failure_for_the_ui`。**测试与门禁**：`cargo test --lib` = **2170 passed / 1 failed / 7 ignored**（`reports/b170-cargo-test.log`，17.17 s；唯一失败为既有 W-20 偶发 `w20_serial_commit_merge_preserves_all_segment_files`，单跑复测 `reports/b170-w20-rerun.log` 1 passed / 12.50 s；新单测 passed）；`npm run check` 退出码 0（`reports/b170-check.log`：vitest 398 files / 4461 tests ＋ 串行 3 files / 32 tests；`SLINT_UI_OK files=46 components=40 icons=43`、`SCRIM_OK files=35 touchareas=100 shell=13 inventory=35 rail=54 rightEdge=138`、`TOKENS_VERIFY_OK root=81 dark=60 exempt=15 alias=7 slint=7 slintTokens=572`、`ICON_AUDIT total=140 named=119 unnamed=21 known=21 new=0`、`SLIDER_NAMES_OK sliders=10 named=10`）。**打包**：`scripts\build-release.cmd` 成功（`reports/b170-build-wrapper.log` EXIT=0；`reports/build-guarded.log` `Finished release profile [optimized] target(s) in 4m 21s`）；新 exe **105,943,552 B** / SHA256 `DFE239A77804639CF0C454326D4D6BA8F737DFCF359B6940ADE18113F68CC2C6`（mtime 2026-12-27 10:06:52）；新安装包 `release\local-builds\FluxFile_5.1.3_x64-setup.exe` **51,960,199 B** / SHA256 `89CDB9C8C030FE418FAAAAD1AC7351A76E8A77171F61BA065C66FAB1DF05AC47`（mtime 2026-12-27 10:06:50）。**真机验收（SFTP，驱动 `.superpowers/sdd/b170-accept.ps1`、runner `b170-run-accept.ps1`，纯 ASCII；探针 `b166-probe.ps1` 新增点位 `remote-remove-ok` `(844,544)` 与 `remote-remove-scrim` `(150,150)`；占位夹具 `b168-hold-open.py` 同时占住 `tree/a.txt` 与 `tree/sub/b.txt`，服务根另放可删的 `tree/c.txt`、`tree/sub/d.txt` 与 `keep.txt`）**：p1（按「知道了」）`VERDICT p1 ok=True auth_ok=True remove_fail_a=True remove_fail_b=True rm_c=True rm_d=True rmdir_any=False keep_removed=False reload_list=True tree_there=True a_there=True b_there=True c_gone=True d_gone=True keep_there=True leftover_log=2 dialog_shot=True crop_shot=True afterdismiss_shot=True dialog_diff=350`，服务器日志 `CMD LIST / (2 entries) | CMD LIST /tree (3 entries) | REMOVE_FAIL /tree/a.txt … | CMD REMOVE /tree/c.txt | CMD LIST /tree/sub (2 entries) | REMOVE_FAIL /tree/sub/b.txt … | CMD REMOVE /tree/sub/d.txt | CMD LIST / (2 entries)`，`DIFF dialog vs afterdismiss rect=360,140,920,580 step=16 samples=980 changed=350 mean=38.11 max=650`（`reports/b170-run.log`）；p2（Esc）首轮 `key:escape` 与复跑 `realkey:escape` 均因探针先经表单输入（`TextInput` 夺走 `shortcut-scope` 焦点，表单关闭后未归还）而 `dialog_diff=0`（`reports/b170-run.log` 的 p2 与 `reports/b170-run2.log`），改为直写种子 SFTP 连接（`SEED id=b170sftp01 … conn_bytes=226 cred_bytes=349 known_bytes=179`，不经表单）后 `VERDICT p2 ok=True … dialog_diff=350`（`reports/b170-run3.log`）；p3（点遮罩）`VERDICT p3 ok=True … dialog_diff=350`（`reports/b170-run.log`）。每轮 `APP_ERR bytes=200 panics=0`（两条 `remote removal left behind`：`/tree/a.txt` 与 `/tree/sub/b.txt`，原因「远端拒绝了访问：Permission denied」）；每轮与收尾 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`，收尾 `ALIVE=0`、`ACCEPT_DONE`、`ACCEPT_RUNNER_DONE`。**截图核对**：`_acceptance/b170-remove-failures-ui/out-p1/b170p1-dlg.png` 可见标题「删除部分失败」、汇总「已删除 2 项，2 项没删掉。」、两行清单 `/tree/a.txt` 与 `/tree/sub/b.txt`（原因「远端拒绝了访问：Permission denied」）与按钮「知道了」；`out-p1/b170p1-afterdismiss.png` 可见对话框消失且列表只剩 `tree` 与 `keep.txt`（残留项重载可见）；探针 `UIA elems=0`（Slint 文本不暴露 UIA，文字证据以截图为唯一来源）。**未验边界**：几十条失败时的滚动性能 / 上限、对话框打开时并发第二次 `finish_remote_write` 覆盖清单、长路径换行/省略；以及「表单输入后 `shortcut-scope` 失焦」的既有现象未修（本轮仅定位并绕过）。

**批次 171 证据段（表单输入后 `shortcut-scope` 焦点丢失修复；产品代码有改动；门禁扩展、cargo test、`npm run check`、打包与 release 真机验收三轮 p1 / p2 / p3 全过）**：接批次 170 handoff §7 工具坑 1 与 §9 第 1 项（推荐），计划 `docs/plan-2026-12-27-b171-shortcut-focus.md`，交接 `docs/handoff-2026-12-27-fluxfile-b171-shortcut-focus.md`。**产品改动**：`src-tauri/ui/app-shell.slint` 在 `shortcut-scope := FocusScope`（L1565）之后（L1682–1733）新增 9 个 `changed` 焦点块 —— 带文本输入对话框**关闭归还**（`!root.<prop>` ⇒ `shortcut-scope.focus()`）：`dialog-visible`（L1689）、`remote-form-open`（L1694）、`remote-name-open`（L1699）、`network-mount-visible`（L1704）；无文本输入对话框**打开给焦点**（`if (root.<prop>)` ⇒ `shortcut-scope.focus()`）：`remote-remove-failures-open`（L1709）、`remote-hostkey-open`（L1714）、`remote-conflict-open`（L1719）、`remote-delete-open`（L1724）、`remote-entry-delete-open`（L1729）。Escape 分支顺序（L1578–L1622）与 `shortcut-scope` 本体未动；未改 Rust 代码、未增删 `TouchArea`（`SCRIM_OK files=35 touchareas=100` 与批次 170 一致）。**门禁同步**：`scripts/verify-slint-ui.mjs` 新增第 8 项（L192–226）：`FOCUS_RETURN_ON_CLOSE = ['dialog-visible','remote-form-open','remote-name-open','network-mount-visible']`、`FOCUS_ON_OPEN = ['remote-remove-failures-open','remote-hostkey-open','remote-conflict-open','remote-delete-open','remote-entry-delete-open']`，正则 `/changed\s+([a-z0-9-]+)\s*=>\s*\{([\s\S]*?)\n\s{4}\}/g` 提取 `changed` 块后逐项断言块内含 `shortcut-scope.focus()` 与 `!root.<name>` 或 `if (root.<name>)`；`npm run verify:slint-ui` 输出 `SLINT_UI_OK files=46 components=40 icons=43`。**测试与门禁**：`cargo test`（`reports/b171-cargo-test.log`，201,257 B）退出码 0：`running 2178 tests` / `2171 passed; 0 failed; 7 ignored`（27.29 s）；`npm run check` 退出码 0（`reports/b171-check.log`，20,738 B：vitest 398 files / 4462 tests ＋ 串行 3 files / 32 tests；`SLINT_TOKENS_OK themes=7 fields=98 default=afm-soft-light`、`SLINT_ICONS_OK icons=44`、`TOKENS_VERIFY_OK root=81 dark=60 exempt=15 alias=7 slint=7 slintTokens=572`、`ICON_AUDIT total=140 named=119 unnamed=21 known=21 new=0`、`SLIDER_NAMES_OK sliders=10 named=10`、`SLINT_UI_OK files=46 components=40 icons=43`、`SCRIM_OK files=35 touchareas=100 shell=13 inventory=35 rail=54 rightEdge=138`；verify-changelog / verify:readme / verify:changelog-language / verify:commit-subject-language 通过）。**打包**：`scripts\build-release.cmd` 后台成功（`reports/b171-build-guarded.log`，258,538 B，`Finished \`release\` profile [optimized] target(s) in 5m 33s`、`[publish-bundle] 已发布到 release/`）；新 exe **105,950,720 B** / SHA256 `5C4DA1C1245E1E59753CB8B7FE3F7B936274393B426BF621E62A27A19589C3AB`（mtime 2026-12-27 10:39:00）；新安装包 `release\local-builds\FluxFile_5.1.3_x64-setup.exe` **51,953,822 B** / SHA256 `0723D0967CA44225100371D1291421061B3FABF8E644833FD06350105639D1D3`（mtime 2026-12-27 10:38:59）。**真机验收（SFTP，三轮全过）**：驱动 `.superpowers/sdd/b171-accept.ps1` 与 runner `b171-run-accept.ps1`（纯 ASCII），`reports/b171-run.log`（12,705 B）/ `reports/b171-run.err.log`（0 B）；桌面 `Default`、`INSTALL_EXIT=0`、`EXE_BYTES=105950720 sha=5C4DA1C1… built_sha=同`；**p1**（表单新建连接 → 递归删除部分失败 → PostMessage `key:escape`，即批次 170 失败路径）`VERDICT p1 ok=True … dialog_diff=350`；**p2**（表单路径 + SendInput `realkey:escape`）`VERDICT p2 ok=True … dialog_diff=350`；**p3**（直写种子连接 + PostMessage Esc 回归对照）`VERDICT p3 ok=True … dialog_diff=350`；三轮同口径 `DIFF dialog vs afterdismiss rect=360,140,920,580 step=16 samples=980 changed=350 mean=38.11 max=650`、`leftover_log=2`、`APP_ERR b171pN bytes=200 panics=0`；截图 `out-p1/b171p1-dlg.png` 肉眼确认「删除部分失败 / 已删除 2 项，2 项没删掉。/ /tree/a.txt / /tree/sub/b.txt（远端拒绝了访问：Permission denied）/ 知道了」，`out-p1/b171p1-afterdismiss.png` 显示对话框消失且列表只剩 `tree` 与 `keep.txt`；每轮与收尾 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`，收尾 `ALIVE=0`、`ACCEPT_DONE`、`ACCEPT_RUNNER_DONE`，夹具 python 归零。**本轮工具坑**：`Remove-Item` 清旧日志被本地安全策略阻断（Permission denied），改为直接让重定向覆盖；`build-release.cmd cargo-test` 的日志参数必须是绝对路径；wrapper 日志末尾 exit-code 行可能不落盘，以任务退出码与 `b171-build-guarded.log` 为准。**未验边界**：其余 7 个焦点 `changed` 块仅有门禁与编译保证、未逐项真机点验；表单 / 模态打开期间快捷键误触发未专项验；其它 DPI 与批次 170 遗留边界（几十条失败滚动、并发覆盖清单、长路径换行 / 省略）未做。

**批次 172 证据段（其余 7 个焦点 `changed` 块真机用例；产品代码零改动、复用批次 171 release 产物；验收改跑隔离桌面沙箱；7 轮 t1–t7 全过）**：接批次 171 handoff §8 与 §9 第 3 项，计划 `docs/plan-2026-12-27-b172-focus-blocks-sandbox.md`，交接 `docs/handoff-2026-12-27-fluxfile-b172-focus-blocks-sandbox.md`。**装置（纯 ASCII）**：`b172-make-probe.mjs` 从 `b166-probe.ps1` 机械派生 `b172-probe.ps1`（`70,650 B`；`CreateDesktopW(0x1FF)` + `CreateProcessW(lpDesktop='WinSta0\FluxFileB172', CREATE_UNICODE_ENVIRONMENT, STARTF_USESTDHANDLES)` + `EnumDesktopWindows` 找 `Tauri Window` 与 `#32770` + 纯 `PostMessage` 键鼠 + `PrintWindow(hwnd,hdc,2)`；`realkey` / `hotkey` 在沙箱直接 throw；`utext` 退回 WM_CHAR 的 `Type-Text`）；驱动 `b172-accept.ps1`（15,585 B）、runner `b172-run-accept.ps1`（3,381 B）；全程不 `SetCursorPos` / `SendInput` / `SetForegroundWindow`。**7 轮全过（`reports/b172-run.log`，14,141 B）**：t1 `dialog-visible` 关闭归还（路径对话框开 → `dialog-cancel` 关 `changed=1802` → 选中文件行 `changed=131`、`key:escape` 清选中往返 `changed=131`）；t2 `remote-name-open`（`nd-dlg vs nd-closed changed=1081`；关后 Esc 清选中 `changed=131`；`CMD AUTH user=demo ok=True` + `CMD LIST / (3 entries)`、无 `CMD MKDIR`）；t3 `network-mount-visible`（`nm-dlg vs nm-closed changed=668`；关后 Esc 清选中 `changed=131`）；t4 `remote-delete-open` 打开给焦点（`rd-dlg vs rd-after changed=1148`；连接 JSON 仍含 `b172sftp01`、无 `CMD AUTH`）；t5 `remote-entry-delete-open`（`ed-dlg vs ed-after changed=1148`；无 `CMD REMOVE` / `CMD RMDIR`、`tree/a.txt` 仍在）；t6 `remote-hostkey-open`（`hk-dlg vs hk-after changed=2719`；known-hosts 仍 0 条、无 `CMD AUTH`）；t7 `remote-conflict-open`（`cf-dlg vs cf-after changed=1883`；无 `CMD WRITE_BEGIN /upload-me.txt`、远端 `upload-me.txt` 仍为远端内容）。每轮 `err_bytes=0 panics=0`、`RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`，收尾 `ALIVE=0 ACCEPT_DONE ACCEPT_RUNNER_DONE`。**沙箱事实**：`PrintWindow` 对 Slint 原生窗口出真实帧（`SIZE=2240x1260`、PNG 139,333 B）；纯 `PostMessage` 的 `WM_MOUSEMOVE` **不**触发 Slint 悬停（悬停面板 diff=0）⇒ 远程页用 `mclick:rail-remote` 直达、焦点存活判据用「选中 → Esc 清选中」；点击 / 右键菜单 / 对话框 / `type:` / Esc / 原生文件对话框 `nfd` 全部生效。**截图**：`out-t2/b172t2-nd-dlg.png`「新建目录」输入框带光标；`out-t6/b172t6-hk-dlg.png`「首次连接这台主机」；`out-t7/b172t7-cf-dlg.png`「目标已存在同名文件」。**未重跑**门禁 / cargo test / 打包（源码零改动）；已装 exe 与 `built_sha` 一致（105,950,720 B / SHA256 `5C4DA1C1245E1E59753CB8B7FE3F7B936274393B426BF621E62A27A19589C3AB`），安装包 51,953,822 B / SHA256 `0723D0967CA44225100371D1291421061B3FABF8E644833FD06350105639D1D3`；`INSTALL_EXIT=2`（重复静默安装返回码，未深究）。

**批次 173 证据段（带文本框窗口层对话框 Esc 关闭修复：4 个对话框 14 个 `TextInput` 包 `FocusScope` 收 Escape；产品代码有改动；`npm run check`、打包与隔离桌面沙箱真机 4 轮 r1–r4 全过）**：接批次 172 handoff §8 / §9，计划 `docs/plan-2026-12-27-b173-dialog-esc-focus.md`，交接 `docs/handoff-2026-12-27-fluxfile-b173-dialog-esc-focus.md`。**根因与修复**：Slint 的 `process_key_input` 只沿焦点元素的父链向上冒泡（`i-slint-core` `window.rs`）；这 4 个窗口层对话框（`modal-dialog.slint`、`remote-connection-form.slint`、`remote-name-dialog.slint`、`network-mount-dialog.slint`）打开后会自动把焦点交给内部 `TextInput`，而 Escape 处理写在窗口层兄弟节点 `shortcut-scope` 的 `key-pressed` 上 ⇒ 输入框持有焦点时 Esc 永远到不了 `shortcut-scope`（批次 149 记录的「默认目录对话框 Esc 不关闭」即此根因；`network-mount-visible` / `remote-form-open` / `remote-name-open` 的 Esc 分支因此全部失效）。修复照 §6.9 第 4 条（`combobox.slint` 既有模式）：用一次性脚本 `.superpowers/sdd/b173-apply-esc.mjs` 给 4 个组件共 **14 个 `TextInput`**（1 + 7 + 1 + 5）各包一层 `FocusScope`（`focus-on-click: false`、同输入框容器同尺寸），`key-pressed` 收到 Escape 调所属对话框既有取消回调（`root.dialog-cancel()` / `root.form-cancel()` / `root.name-cancelled()`），其余键 `reject` 继续冒泡；不改 Rust、不改 Vue、不增删 `TouchArea`；`SCRIM_OK files=35 touchareas=100 shell=13 inventory=35 rail=54 rightEdge=138` 不变。**修复前沙箱对照**（b172 旧 exe）：路径对话框 Esc 后对话框区 `base vs pd-esc changed=1802`、网络挂载 `base vs nm-esc changed=716`、连接表单 `rf-esc vs rf-closed changed=586`、名称对话框 `nd-esc vs nd-closed changed=1079` ⇒ 4 个都不关框（`reports/b173-probe1.log` / `reports/b173-probe2.log`）。**门禁**：`npm run check` 退出码 0（`reports/b173-check.log`，21,054 B：vitest 398 files / 4467 tests ＋ 串行 3 files / 32 tests；`SLINT_UI_OK files=46 components=40 icons=43`、`SCRIM_OK files=35 touchareas=100 shell=13 inventory=35 rail=54 rightEdge=138`）。**打包**：`scripts/build-release.cmd` 后台成功（`reports/build-guarded.log`，`Finished \`release\` profile [optimized] target(s) in 4m 30s`）；新 exe **105,905,664 B** / SHA256 `6AA17A5E30D3ECCCF08B329B69A5EB7DF5842160C4296D47FEE598F3803867C3`（mtime 2026-12-27 11:53:27）；新安装包 `release\local-builds\FluxFile_5.1.3_x64-setup.exe` **51,949,791 B** / SHA256 `42BF0462A60048871C71678DA5E576CAA55A936CDADC6784F6A80AE559235FF9`（mtime 11:53:26）。**真机验收（隔离桌面沙箱，4 轮 r1–r4 全过）**：驱动 `.superpowers/sdd/b173-accept.ps1`（13,895 B）+ runner `b173-run-accept.ps1`（3,372 B），复用 b172 沙箱探针 `b172-probe.ps1`，全程不占前台鼠标键盘；`reports/b173-run.log`（9,226 B）；`INSTALL_EXIT=0` → `INSTALL_FALLBACK=copy-from-target sha=6AA17A5E…` → `EXE_BYTES=105905664 sha=6AA17A5E… built_sha=同`。判据双口径：**Esc 后对话框区帧与打开前基线 ≤40（关闭）** ＋ **再开一次截「开框帧」与基线 ≥300 / ≥500（证明触发路径真的能开框）**；截屏会打断 `TextInput` 焦点（批次 156），所以 Esc 发送在第一次截屏之前。逐轮 `VERDICT`：r1 `dialog-visible` 路径对话框 `ok=True pairs=base->pd-open>=500(1798),pd-open->pd-closed>=300(1798),sel->afteresc>=40(131),base->pd-esc<=40(0) … err_bytes=0`（Esc 后回到基线、关后焦点归还，选中→Esc 清选中往返 131）；r2 `remote-name-open` `ok=True pairs=listed->nd-open>=500(1081),nd-open->nd-closed>=300(1081),listed->nd-esc<=40(0) … detail=auth=True list=True mkdir=False extra_dirs=0 tree=True`；r3 `remote-form-open` `ok=True pairs=page->rf-open>=300(586),rf-open->rf-closed>=300(586),page->rf-esc<=40(0) … detail=conn_has_seed=True conn_count=1`；r4 `network-mount-visible` `ok=True pairs=page->nm-open>=300(759),nm-open->nm-closed>=300(759),page->nm-esc<=40(0) … err_bytes=0`。每轮 `panics=0 err_bytes=0`、`RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`；收尾 `ALIVE=0 ACCEPT_DONE ACCEPT_RUNNER_DONE`、`fluxfile=0`、夹具 python=0。**截图肉眼核对**：`out-r3/b173r3-rf-open.png`「新建远程连接」八字段表单（SFTP 高亮）、`out-r4/b173r4-nm-open.png`「添加网络驱动器」+ 扫描 8 个共享结果、`out-r3/b173r3-rf-esc.png` 远程页干净无表单（其余 `-esc` / `-closed` 帧由 diff 判据覆盖）。**顺带更新**：`AGENTS.md` §2.8 登记 b172 沙箱装置为模板、标注旧模板已不在本机、补 2026-12-27 五条沙箱新事实。**未验边界**：同 §6.12.6 焦点行（表单 / 模态打开期间快捷键误触发、其它 DPI、悬停、真实 `SendInput`）；网络驱动器其它边界（盘符留空自动分配、带凭据挂载、挂载失败错误行、X / 点遮罩关闭、滑轨网络盘点击）仍未逐项真机点验。

**批次 174 证据段（网络驱动器挂载对话框剩余边界真机补验：盘符留空自动分配、卸载、挂载失败错误行＋字段保留、X / 点遮罩关闭；产品代码零改动、复用批次 173 release 产物；隔离桌面沙箱 5 轮 s1–s5 全过）**：接批次 173 handoff §8 / §9 第 1 项，计划 `docs/plan-2026-12-27-b174-network-drive-boundaries.md`，交接 `docs/handoff-2026-12-27-fluxfile-b174-network-drive-boundaries.md`。**装置**：驱动 `.superpowers/sdd/b174-accept.ps1`（10,162 B）＋ runner `b174-run-accept.ps1`（5,165 B）复用 `b172-probe.ps1`，全程 `PostMessage`、不占前台；runner 建临时共享 `FluxFileProbe174`（`net share … /grant:everyone,read`，`share` 目录 `hello174.txt`）并在收尾删映射 + 删共享；`INSTALL_SKIP installed exe matches the built exe sha=6AA17A5E…`（未改产品代码，不重打包）。沙箱键入限制（b156）：`PostMessage(WM_CHAR)` 丢标点、大写变小写（`reports/b174-probe1.log` 实测 `127.0.0.1` → `127001`），故用全小写主机 `localhost` 与共享名 `fluxfileprobe174` / `nosuchshare174`；手工前提与清理脚本 `b174-net-probe.ps1` / `b174-net-probe2.ps1` / `b174-net-clean.ps1`。**5 轮全过（`reports/b174-run.log`，10,263 B）**：s1 盘符留空 → `VERDICT s1 ok=True pairs=page->filled>=300(759),filled->mounted>=300(687) … detail=letter=Z mapped=True file=True`（`net use` 自动分配 Z: 指向 `localhost\fluxfileprobe174`、`Z:\hello174.txt` 可读；`APP_ERR_BYTES=44` 为 `[native-ui] drive-connected: Z:\ focus=true` 诊断行、无 panic）；s2 卸载行 0 → `ok=True pairs=before->unmounted>=20(38) … detail=leftover= gone=True`；s3 挂载失败 → `ok=True pairs=filled->failed>=5(67),failed->closed>=300(763),filled2->failed2<=50(0) … detail=mapped=False`（错误行「net use failed (exit code 2): 发生系统错误 67。」、字段 `localhost` / `nosuchshare174` / `q` 原样保留、面板不关、取消后关）；s4 X 关闭 → `ok=True pairs=x-open->x-closed>=300(758),page->x-closed<=40(0)`；s5 点遮罩关闭 → `ok=True pairs=m-open->m-closed>=300(758),page->m-closed<=40(0)`。每轮 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`；收尾 `ALIVE=0 ACCEPT_DONE ACCEPT_RUNNER_DONE`、`SHARE_REMOVED=True MAPPINGS_GONE=True`、`fluxfile=0`、`net use` 无残留映射、`net share FluxFileProbe174` 已不存在。**截图肉眼核对**：`out-s1/b174s1-mounted.png` 设置页网络驱动器卡片列出「数据 / Z:/ / NTFS · 可用 41.6 GB / 共 431.0 GB / 卸载」；`out-s3/b174s3-failed.png` 面板错误行「net use failed (exit code 2): 发生系统错误 67。」且主机 `localhost`、共享名 `nosuchshare174`、盘符 `q` 均在。**观察项**：runner 进程退出码为 2，因收尾 `net share FluxFileProbe174` 探测共享不存在返回 2 留在 `$LASTEXITCODE`（脚本内正常收尾并打印 `ACCEPT_RUNNER_DONE`），不是异常。**仍未验**：带凭据挂载（无独立 SMB 测试账号，未擅自建 OS 用户）、左轨远程悬停面板「网络驱动器」项点击（沙箱不触发悬停，不占前台）、非 SMB 协议、其它 DPI。

**批次 175 证据段（`verify:slint-ui` 增第 9 项静态兜底：全仓每个 `TextInput` 必须处于收 Escape 并调取消回调的 `FocusScope` 内；产品代码零改动、不打包、无真机项；`npm run check` 全绿 + 新单测 9 条）**：接批次 174 handoff §9 第 1 项（接 b173 §9 第 4 项），计划 `docs/plan-2026-12-27-b175-slint-ui-esc-gate.md`，交接 `docs/handoff-2026-12-27-fluxfile-b175-slint-ui-esc-gate.md`。**改动**：`scripts/verify-slint-ui.mjs`（14,806 B）保留原 1–8 项与 CLI 输出，新增导出 `ROOT`（vitest 下 `import.meta.url` 非 file 方案时回退 `process.cwd()`，同 `verify-scrim-coverage.mjs` 写法）、`maskSlint`（把 `//` / `/* */` 注释与双引号字符串逐字符换成空格、保留长度与换行）、`textInputEscapeErrors`、`runSlintUiChecks`，第 9 项追加在 1–8 项之后，`main()` 用 `import.meta.url === file:///…` 守卫。**判定规则**：`src-tauri/ui/**/*.slint` 全量扫描；`TextInput {` 与 `FocusScope {` 用屏蔽后的文本按花括号配平定位（允许 `name :=` 前缀）；每个 `TextInput` 必须严格包含于某祖先 `FocusScope` 内，且该 `FocusScope` 的 `key-pressed(...) => { … }` 中有 `if (...Key.Escape...) { … }` 分支，分支体含 `/root\.[A-Za-z0-9_-]*cancel[A-Za-z0-9_-]*\s*\(/i` 调用（覆盖 `dialog-cancel` / `form-cancel` / `name-cancelled`）；不要求显式 `focus-on-click: false`（`combobox.slint` 既有写法如此，规格 §6.9 记默认不抢焦点）；违规报 `<路径>:<行>: TextInput must sit inside a FocusScope whose key-pressed handles Key.Escape and calls a root cancel callback`。**既有 15 个 `TextInput` 盘点全部通过**：`combobox.slint` 1、`modal-dialog.slint` 1、`network-mount-dialog.slint` 5、`remote-connection-form.slint` 7、`remote-name-dialog.slint` 1（`number-stepper.slint` 用 `Text` + `FocusScope`，无 `TextInput`）。**单测**：`scripts/__tests__/slint-ui-gate.test.mjs`（4,776 B）9 条：当前源码 `runSlintUiChecks()` `errors=[]` 且 `info={files:46,components:40,icons:43}`、`textInputEscapeErrors=[]`；变异反例 `modal-dialog.slint` `FocusScope→Rectangle` 报 1 条、`remote-name-dialog.slint` `Key.Escape→Key.Return` 报 1 条、`network-mount-dialog.slint` `root.form-cancel();→root.form-save();` 报 5 条、`remote-connection-form.slint` 追加裸 `TextInput` 报 1 条、注释里伪造合规 `FocusScope` 仍报 1 条、`maskSlint` 去字符串 / 注释花括号且保长保换行、`Label { text: "TextInput { }"; }` 字符串内 `TextInput` 不报错。**门禁**：首次 `npm run check` 因 eslint `@stylistic/arrow-parens` / `operator-linebreak` / `indent-binary-ops` 共 16 条格式错失败（`reports/b175-check.log`，2,886 B）；`npx eslint --fix` 后复跑 `npm run check` 退出码 0（`reports/b175-check2.log`，21,042 B：vitest 399 files / 4480 tests ＋ 串行 3 files / 32 tests；`SLINT_UI_OK files=46 components=40 icons=43`、`SCRIM_OK files=35 touchareas=100 shell=13 inventory=35 rail=54 rightEdge=138`）。**范围**：产品代码（`.slint` / Rust / Vue）零改动、不打包、无真机验收项；未做边界见批次 174 handoff §8（其它 DPI、b170 遗留、带凭据挂载、网盘 OAuth 等）。

**批次 176 证据段（部分删除失败对话框的三条遗留边界真机补验：几十条失败清单的滚动、并发第二次删除覆盖清单（**产品代码有改动**）、长路径在窄面板里的省略；隔离桌面沙箱 3 轮 p1–p3 全过）**：接批次 175 handoff §8 / §9 第 1 项（b170 遗留），计划 `docs/plan-2026-12-27-b176-remove-failure-boundaries.md`，交接 `docs/handoff-2026-12-27-fluxfile-b176-remove-failure-boundaries.md`。**根因与修复（并发覆盖清单）**：`src-tauri/src/native_ui.rs` 的 `finish_remote_write` 在部分失败分支直接 `set_remote_remove_failures(...)` **整体替换** `ModelRc`；远程页每次写操作各起一个线程（批次 168），`on_remote_entry_delete_confirmed` 又不设任何忙碌标志 ⇒ 第一次删除的失败对话框还开着时，第二次删除的报告到达会把第一次的失败行连同它的 `removed` 计数一起丢掉。修复：新增纯函数 `merge_removal_failures(dialog_open, existing, existing_removed, report)`——对话框**未打开**时整体替换（保持原行为），**已打开**时把本次报告的失败行追加到现有行并把 `removed` 计数累加；`finish_remote_write` 改为先读现有模型行（`row_count()` / `row_data(i)`）再合并回写。不引入忙碌守卫（会改变交互语义并牵动多个回调）；成功分支与「知道了」回调（清空模型 + `open=false`）不动。面板本身**不设「仅显示前 N 条」**（清单全部行进 `Flickable`），本批不改 `.slint`。新增单测 `a_second_removal_appends_to_the_open_failure_dialog`（`cargo test` 退出码 0，`reports/b176-cargo-test.log`，12,324 B：1 passed / 0 failed / 2178 filtered out）。**打包**：`scripts/build-release.cmd` 后台成功（`reports/build-guarded.log`，258,504 B，`Finished \`release\` profile [optimized] target(s) in 5m 45s`）；新 exe **105,978,368 B** / SHA256 `C840A1B41F5974CDC86A4969187700061A6A20FCF1BA029AD2BC73DCA2072BED`（mtime 2026-12-27 15:22:03）；新安装包 `release\local-builds\FluxFile_5.1.3_x64-setup.exe` **51,938,266 B** / SHA256 `A4D7D77EA9566D3BC1D74AF5F2E643AB62E59F756BEEAB9957578821BAA05315`（mtime 15:22:01）；**门禁**：`npm run check` 退出码 0（`reports/b176-check.log`，21,058 B：vitest 399 files / 4482 tests ＋ 串行 3 files / 32 tests；`SLINT_UI_OK files=46 components=40 icons=43`、`SCRIM_OK files=35 touchareas=100 shell=13 inventory=35 rail=54 rightEdge=138`）。**真机验收（隔离桌面沙箱，3 轮 p1–p3 全过）**：驱动 `.superpowers/sdd/b176-accept.ps1`（19,570 B）＋ runner `b176-run-accept.ps1`（3,146 B）＋ 探针 `b176-probe.ps1`（70,533 B，由 `b176-make-probe.mjs` 从 `b172-probe.ps1` 生成，新增 `wheel:` 动作发 `WM_MOUSEWHEEL=0x020A`）＋ 占位夹具 `b176-hold-many.py`（1,693 B，`CreateFileW` 不带 `FILE_SHARE_DELETE` 让服务端 `os.remove` 触发 `PermissionError`）；全程 `PostMessage`、不占前台鼠标键盘；`reports/b176-run-p1.log`（3,130 B）、`reports/b176-run-p23.log`（5,029 B）、`reports/b176p1.log` / `b176p2.log` / `b176p3.log`；取证 `_acceptance/b176-remove-boundaries/`（94 文件 / 6,634,180 B）。逐轮 `VERDICT`：p1 `ok=True auth_ok=True remove_fail=22 leftovers=22 dialog_shot=True crop_dlg=True crop_summary=True rows1=True rows2=True rows3=True many_there=True held_there=22 free_gone=True keep_there=True scroll1_diff=162 scroll2_diff=219 backtop_diff=134 list_reloads=3`（22 条失败全进清单、滚轮下滚两次与回滚均有帧差、被占文件仍在、自由文件已删、`keep.txt` 未动；摘要「已删除 2 项，22 项没删掉。」）；p2 `ok=True … remove_fail=16 leftovers=16 … held_there=16 free_gone=True keep_there=True list_reloads=4`（两次重叠删除：d2 的 2 条先到并开对话框、d1 的 14 条后到被合并；摘要「已删除 2 项，16 项没删掉。」——修复前只会显示「已删除 1 项，12 项没删掉。」）；p3 `ok=True … remove_fail=1 leftovers=1 … held_there=True keep_there=True`（深层长路径在窄面板里按 `overflow: elide` 省略为「/long/long-segment-one-0123456789abc/long-segment-two-0123456789abc/long-segme…」，原因行「远端拒绝了访问：Permission denied」完整可读）。每轮 `panics=0`；收尾 `ALIVE=0 ACCEPT_DONE ACCEPT_RUNNER_DONE`、`RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`。**未验边界**：面板不设「仅显示前 N 条」（本批只证滚动可用与面板存活）；其它 DPI、悬停面板、真实 `SendInput` 键盘路径沿用批次 172 / 174 的未验项。

**批次 177 证据段（部分删除失败对话框的规模压力轮：单次 120 条 / 两次重叠合并 140 条；产品代码零改动、复用批次 176 release 产物；隔离桌面沙箱 2 轮 q1–q2 全过）**：接批次 176 handoff §8 / §9 第 2 项，计划 `docs/plan-2026-12-27-b177-remove-failures-scale.md`，交接 `docs/handoff-2026-12-27-fluxfile-b177-remove-failures-scale.md`。**装置**：驱动 `.superpowers/sdd/b177-accept.ps1`（19,234 B，按轮设置 `$script:SftpRetry`：q1=2 / q2=5，`--remove-retry-ms 20` 固定；夹具 q1 = `many/` 120 个被占 + `free-1.txt` / `free-2.txt` + 根 `keep.txt`，q2 = `d1/` 100 个被占 + `free-a.txt`、`d2/` 40 个被占 + `free-b.txt` + 根 `keep.txt`）＋ runner `b177-run-accept.ps1`（3,148 B，`INSTALL_SKIP installed exe matches the built exe sha=C840A1B4…`）＋ 复用探针 `b176-probe.ps1`（70,533 B）与夹具 `b176-hold-many.py`（1,693 B）＋ 测试服务端 `b159-sftp-server.py`（16,259 B，新增 `--remove-retry`（默认 20）/ `--remove-retry-ms`（默认 50），`remove()` 按这两个值重试）。**q1**：`VERDICT q1 ok=True auth_ok=True remove_fail=120 leftovers=120 dialog_shot=True crop_dlg=True crop_summary=True rows1=True rows2=True rows3=True rows4=True many_there=True held_there=120 free_gone=True keep_there=True scroll1_diff=189 scroll2_diff=155 scroll3_diff=180 closed_diff=368 list_reloads=3`，`panics=0`；摘要截图「已删除 2 项，120 项没删掉。」，滚到底尾行 `/many/held-010..014.txt`，每行下方「远端拒绝了访问：Permission denied」；点「知道了」关闭帧差 368。**q2**：`VERDICT q2 ok=True auth_ok=True remove_fail=140 leftovers=140 dialog_shot=True crop_dlg=True crop_summary=True rows1=True rows2=True d1_there=True d2_there=True held_a=100 held_b=40 held_there=140 free_gone=True keep_there=True scroll1_diff=156 list_reloads=4`，`panics=0`；摘要截图「已删除 2 项，140 项没删掉。」（两次重叠删除 100 + 40 合并追加，`removed` 累加为 2）。**q2 首跑失败与修正**：`retry=2 × 20 ms` 下 `d1` 的 100 文件删除不到 3 s 就结束 ⇒ 失败对话框在脚本点第二次删除确认之前弹出并遮住界面 ⇒ 第二次删除没发到服务端（`ok=False remove_fail=100 leftovers=100 held_there=140 free_gone=False`，`srv-q2.log` 里 `held-b` 0 行），属装置时序而非产品缺陷；改为按轮 `Retry`（q2=5 ≈ 6 s）重跑后 `ok=True`。每轮与收尾 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`，收尾 `ALIVE=0 ACCEPT_DONE ACCEPT_RUNNER_DONE`。**裁决**：面板维持全量行进 `Flickable`，**不引入分页 / 虚拟列表**；触发重评条件＝失败清单进入千级或大清单滚动出现卡顿 / 内存异常。取证 `_acceptance/b177-remove-failures-scale/`（201 文件 / 4,141,976 B）；日志 `reports/b177-run.log`（6,185 B）、`b177-run-q2.log`（3,295 B）、`b177q1.log`（6,224 B）、`b177q2.log`（5,819 B）。

**批次 178 证据段（`removed` 计数在混合序列下的语义：第一次整目录成功 → 第二次部分失败 / 对话框关闭后再部分失败；产品代码零改动、复用批次 176 release 产物；隔离桌面沙箱 2 轮 r1–r2 全过）**：接批次 177 handoff §8 / §9 第 2 项，计划 `docs/plan-2026-12-27-b178-remove-counter-semantics.md`，交接 `docs/handoff-2026-12-27-fluxfile-b178-remove-counter-semantics.md`。**装置**：驱动 `.superpowers/sdd/b178-accept.ps1`（19,002 B，`--remove-retry 1 --remove-retry-ms 20`；夹具 r1 = `okone/` 2 个自由文件 + `part1/` 3 个被占 + `free-1.txt` + 根 `keep.txt`，r2 = `p1/` 2 个被占 + `free-1.txt`、`p2/` 3 个被占 + `free-a.txt` / `free-b.txt` + 根 `keep.txt`）＋ runner `b178-run-accept.ps1`（3,154 B，`INSTALL_SKIP installed exe matches the built exe sha=C840A1B4…`）＋ 复用探针 `b176-probe.ps1`（70,533 B）与夹具 `b176-hold-many.py`（1,693 B）＋ 测试服务端 `b159-sftp-server.py`（16,259 B）。**r1**（第一次整目录成功 → 第二次部分失败）：`VERDICT r1 ok=True auth_ok=True remove_fail=3 leftovers=3 afterok_shot=True dialog_shot=True crop_dlg=True crop_summary=True okone_gone=True part1_there=True held_there=3 free_gone=True keep_there=True list_reloads=4`，`panics=0`；`afterok` 帧显示列表只剩 `part1` 与 `keep.txt`、无对话框（整目录成功不弹框），摘要截图「已删除 1 项，3 项没删掉。」（`removed` 只算第二次的 1 个自由文件，未把第一次成功删掉的 2 个算进去）。**r2**（部分失败对话框 → 点「知道了」关闭 → 再部分失败）：`VERDICT r2 ok=True auth_ok=True remove_fail=5 leftovers=5 dialog1_shot=True crop_dlg1=True crop_summary1=True closed1_shot=True closed1_diff=349 dialog2_shot=True crop_dlg2=True crop_summary2=True p1_there=True p2_there=True held_p1=2 held_p2=3 free_gone=True keep_there=True list_reloads=4`，`panics=0`；第一框摘要「已删除 1 项，2 项没删掉。」、关闭后帧差 349、第二次部分失败后新框摘要「已删除 2 项，3 项没删掉。」（`removed` 重置为第二次的 2 个自由文件，未累计第一次的 1；失败行只有第二次的 3 条，未残留第一次的 2 条）。两轮 app stderr 均 `panics=0`（`leftovers=3 / 5`），每轮与收尾 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`，`ALIVE=0 ACCEPT_DONE ACCEPT_RUNNER_DONE`。**源码口径**：`src-tauri/src/native_ui.rs:3724` `merge_removal_failures(dialog_open=false, …)` 直接 `(fresh, report.removed)`；`on_remote_remove_failures_dismissed`（`:6641`）只置 `open=false` 并清空模型（`removed` 不清但下次 `open=false` 时被整体替换，不泄漏）；单测 `:7636` 已断言「关闭后再开新框从空开始」。

**批次 179 证据段（把 b162–b178 提交入库并打快照 tag `b178-snapshot`；产品代码零改动、未升版、未推送）**：接批次 178 handoff §9 第 1 项与用户指令「先列出 b162–b178 待提交文件清单，授权后提交并打 tag」，计划 `docs/plan-2026-12-27-b179-commit-tag-b162-b178.md`，交接 `docs/handoff-2026-12-27-fluxfile-b179-commit-tag-b162-b178.md`。**范围**：只读盘上核对 `git status --porcelain=v1 -uall` 共 52 条（19 修改 + 33 新增），从中排除无关文件 `.workbuddy-ai/memory/2026-12-21.md`（10,114 B，保持未跟踪），经问卷获授权提交 **51 个文件**（19 修改 + 16 个 `docs/plan-2026-12-2{6,7}-b1{62..78}*.md` + 3 个 Rust 源 `native_ui/file_picker.rs` / `remote/remove_tree.rs` / `remote/timeout.rs` + 1 个测试 `scripts/__tests__/slint-ui-gate.test.mjs` + 12 个 Slint 组件）并打**快照 tag `b178-snapshot`**（不升版；`v5.1.3` 指向 2026-12-19 的 `820d8185`，是 HEAD 的祖先，不改写历史 tag；历史升版提交 `dd2dd4de` 需同步改 10 个文件，超出本批授权）。**执行与回读**：`git add -- <51 个显式路径>`（未用 `git add -A` / `.`）→ `STAGED=51`；提交前 `npm run verify:commit-subject-language` 输出 `OK    HEAD 全历史 + 待提交标题都没有中文。`（退出码 0）；`git commit -m "feat: add remote management, host-key trust, and focus-gated dialogs (b162-b178)"` → 提交 **`505d6d4d5ed67e4234e5d3c1d5280a1786524f1a`**（短 `505d6d4d`，51 files changed / 13930 insertions(+) / 992 deletions(-)，父提交 `84771b3c` batch 152）；`git tag -a b178-snapshot -m "FluxFile b162-b178 snapshot (v5.1.3 working tree, no version bump)"` → annotated tag 对象 `33a1e160` 指向该提交（`git rev-parse 'b178-snapshot^{commit}'` 与 `HEAD` 均为 `505d6d4d5ed67e4234e5d3c1d5280a1786524f1a`）；提交后 `git status --porcelain=v1 -uall` 只剩 `?? .workbuddy-ai/memory/2026-12-21.md`，再跑 `verify:commit-subject-language` 退出码 0。**未做**：未 `git push`（含 tags，需用户另行授权）、未升版 5.1.4（`package.json` / `src-tauri/Cargo.toml` 仍 5.1.3，`CHANGELOG.md` / `README*.md` / release notes 等 10 个升版文件未改）、未打包、未发版；产品代码零改动，沿用批次 176 `reports/b176-check.log`（退出码 0）与 release 产物（exe 105,978,368 B / SHA256 `C840A1B41F5974CDC86A4969187700061A6A20FCF1BA029AD2BC73DCA2072BED`；安装包 51,938,266 B / SHA256 `A4D7D77EA9566D3BC1D74AF5F2E643AB62E59F756BEEAB9957578821BAA05315`）。**工作区现状**：提交后 b179 收尾写文档产生的改动（`docs/open-items-2026-11-24.md`、`docs/ui-parity-spec-slint-rewrite.md`、新增 `docs/plan-2026-12-27-b179-commit-tag-b162-b178.md`）留在工作区未提交，待下一棒授权；`.superpowers/sdd/b179-ledger-append.mjs` 被 `.gitignore` 忽略。

**批次 180 证据段（部分删除失败清单千级压力轮：单次 1000 条被占文件失败全部入清单；产品代码零改动、复用批次 176 release 产物；隔离桌面沙箱 1 轮 k1 一次通过）**：接批次 179 handoff §8 第 3 项（千级压力轮），计划 `docs/plan-2026-12-27-b180-remove-failures-thousand.md`，交接 `docs/handoff-2026-12-27-fluxfile-b180-remove-failures-thousand.md`。**装置**：`.superpowers/sdd/b180-make-probe.mjs`（1,852 B）从 `b176-probe.ps1` 派生 `b180-probe.ps1`（71,134 B），新增 `appmem:<label>` 动作打印应用进程 `ws_mb` / `private_mb` / `handles`；`.superpowers/sdd/b180-hold-many.py`（1,918 B）改为从**清单文件**逐行读路径（1000 条路径作命令行参数会超 Windows 32K 上限）；`.superpowers/sdd/b180-accept.ps1`（17,846 B）单轮 k1：`many/` 下 1000 个 `held-0001..1000.txt` 被占 ＋ `free-1.txt` / `free-2.txt` ＋ 根 `keep.txt`，服务端 `--remove-retry 1 --remove-retry-ms 0`，确认删除后等 30 s；`.superpowers/sdd/b180-run-accept.ps1`（3,158 B）。**真机结果**（`reports/b180-run.log` 5,038 B、`reports/b180k1.log` 8,936 B，`INSTALL_SKIP installed exe matches the built exe sha=C840A1B4…`）：`HOLDING count=1000 wanted=1000 failed=0`；`APP_ERR b180k1 bytes=106000 leftovers=1000 panics=0`；服务端 `REMOVE_FAIL=1000`、`CMD LIST /` 3 次；`VERDICT k1 ok=True auth_ok=True remove_fail=1000 leftovers=1000 panics=0 dialog_shot=True crop_dlg=True crop_summary=True rows_ok=True many_there=True held_there=1000 free_gone=True keep_there=True scroll1_diff=194 scroll2_diff=230 scroll3_diff=213 scroll4_diff=218 scroll5_diff=229 scroll6_diff=226 backtop_diff=0 closed_diff=365 mem_samples=5 list_reloads=3`。**截图肉眼核对**：`_acceptance/b180-remove-failures-thousand/out-k1/b180k1-summary.png`「已删除 2 项，1000 项没删掉。」；`b180k1-rows1.png` 首屏 `/many/held-0991.txt` … `held-0996.txt`，`b180k1-rows8.png` 滚到底尾行 `/many/held-0010.txt` … `held-0014.txt`（每行「远端拒绝了访问：Permission denied」，与批次 177 q1 尾行一致）；第 7 次滚轮（`scroll6→scrolled7`）帧差 0 = 已在底部饱和，10 段 `+30000` 回到顶部与首屏帧差 0；点「知道了」后 `b180k1-closed.png` 面板关闭（帧差 365），列表只剩 `many` / `keep.txt`。**内存**：`APPMEM before ws_mb=62.1 private_mb=25.5 handles=489` → `afterwait 64.5 / 27.5 / 483` → `open 64.5 / 27.5 / 483` → `scrolled 64.5 / 27.5 / 480` → `closed 63.5 / 26.8 / 479`（千行清单只增约 2.4 MB 工作集、关闭后回落 1 MB、滚到底无继续增长，句柄数稳定 ≈480）。**裁决**：千级（1000 条）下清单不截断、滚动顺滑、内存无异常、面板可正常关闭 ⇒ 维持**不设上限、不引入分页 / 虚拟列表**，重评触发条件改为「超过千级（数千条）或滚动出现卡顿 / 内存异常」。**收尾**：`RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`；`ALIVE=0 ACCEPT_DONE ACCEPT_RUNNER_DONE`；取证目录 `_acceptance/b180-remove-failures-thousand/` 1056 文件 / 5,113,563 B（`srv-k1.log` 327,337 B）；未提交 / 未升版 / 未推送 / 未发版，`npm run check` 未重跑（产品代码零改动，沿用 `reports/b176-check.log`）。

**批次 181 证据段（把 b179 之后的文档改动提交入库并推送到 GitHub：main 推送到 `ca326378`，快照 tag `b178-snapshot` 一并推送；产品代码零改动、未升版、未发布）**：接用户指令「授权提交推送到GitHub」与批次 180 交接 §9 第 1 项，计划 `docs/plan-2026-12-27-b181-commit-push-github.md`，交接 `docs/handoff-2026-12-27-fluxfile-b181-commit-push-github.md`。**提交**：工作区 6 条记录中排除无关的 `.workbuddy-ai/memory/2026-12-21.md`，按显式路径 `git add -- AGENTS.md docs/open-items-2026-11-24.md docs/ui-parity-spec-slint-rewrite.md docs/plan-2026-12-27-b179-commit-tag-b162-b178.md docs/plan-2026-12-27-b180-remove-failures-thousand.md`（`STAGED=5`，未用 `git add -A` / `git add .`）；提交前 `npm run verify:commit-subject-language` → `OK    HEAD 全历史 + 待提交标题都没有中文。`（退出码 0）；`git commit -m "docs: record batch 180 thousand-row removal stress round and refresh ledger"` → `ca326378a5457cbca9217103f6bc29b72c0ab3d3`（5 files changed / 103 insertions(+) / 2 deletions(-)，父提交 `505d6d4d`）。**推送**：本机代理 `verge-mihomo`（127.0.0.1:7897）在测出现上游故障（HTTP 502 / TLS 握手被中断），改走直连成功（`git -c http.proxy= -c https.proxy= -c http.version=HTTP/1.1`）：`ls-remote --heads origin main` 原为 `bb3b2d53fd7b1b57d24ec8f0f74cc2ed52512dfd`（本地 `origin/main..HEAD` 落后 0 / 领先 38）→ `git push origin main` → `bb3b2d53..ca326378  main -> main`（退出码 0）；本地 87 个 tag 中仅缺 `b178-snapshot`（远端 86 个）→ `git push origin refs/tags/b178-snapshot` → `[new tag] b178-snapshot -> b178-snapshot`（退出码 0）。**回读**：`ls-remote --heads origin main` = `ca326378a5457cbca9217103f6bc29b72c0ab3d3`（与本地 `HEAD` 同值）；`ls-remote --tags origin b178-snapshot` = `33a1e160667fabcc3b785388864d670810dc8e9f`（annotated tag 对象，解引用指向 `505d6d4d5ed67e4234e5d3c1d5280a1786524f1a`）；工作区仅剩未跟踪 `.workbuddy-ai/memory/2026-12-21.md`。b181 本批计划/规格/台账/AGENTS 文档改动另以第二个提交（英文标题）推送；未升版 5.1.4（仍 5.1.3）、未发版、未改受保护常量、未重跑 `npm run check`（产品代码零改动，沿用 `reports/b176-check.log`）。

**批次 182 证据段（按用户指令「请现在本机应用更新，我进行检查测试，通过后再考虑打包发版」：重新打包并把本机已装应用更新到新构建，产品代码零改动、未升版、未发版、未提交推送）**：接批次 181 交接 §6 第 1 项与用户指令，计划 `docs/plan-2026-12-27-b182-local-app-update.md`，交接 `docs/handoff-2026-12-27-fluxfile-b182-local-app-update.md`。**打包**：`scripts\build-release.cmd`（后台任务 `bg_fbe81c2c-969d-4cb2-8c72-1312799517b8`，`WRAPPER_EXIT=0`；包装日志 `reports/b182-build-wrapper.log`，内部日志 `reports/build-guarded.log`）→ `rustc 1.90.0` preflight ok → `Finished \`release\` profile [optimized] target(s) in 4m 44s` → `Finished 1 bundle at ... FluxFile_5.1.3_x64-setup.exe (49.53 MiB)`；新安装包 `release\local-builds\FluxFile_5.1.3_x64-setup.exe` **51,938,784 B** / mtime 2026-12-27 18:12:56 / SHA256 `0D86FF748F0F8EB299AE6AA57668B0AC60115C563365F2CAF0603626C19F9610`（`bundle\nsis` 同值）；`src-tauri\target\release\fluxfile.exe` **105,978,368 B** / mtime 18:12:58 / SHA256 `703EC441E9309BECE31959E9F0CD4F9011B1D08FAF9179FFA29234E0880E7967`（tauri 打 bundle type 补丁后）。**本机安装**：无 `fluxfile` 进程时 `setup.exe /S` 静默安装 → `INSTALL_EXIT=0`；已装 `D:\Program Files\FluxFile\fluxfile.exe` **105,978,368 B** / mtime 18:12:08 / SHA256 `C783E3C0B566963EF2DE47687F54A92D2706A85AEBDCEADEE4151102458B85BD`（与 `target\release` 的差异只是 tauri 装包后才写入的 bundle type 元数据补丁，代码一致）。**启动与快捷方式**：`Start-Process` 启动已装 exe → `LAUNCH_PID=42480`，5 s 后 `ALIVE=1`；开始菜单 `C:\ProgramData\Microsoft\Windows\Start Menu\Programs\FluxFile.lnk` 与 `FluxFile 原生界面.lnk`（`--native-ui`）均在。**状态**：版本仍 **5.1.3**（`package.json` / `src-tauri\Cargo.toml` 未改）、未改 CHANGELOG/README/release notes、未发版、未提交推送；b181 之后产品代码零改动（b176 构建 15:22:03 与本次 18:12:08 代码一致，仅构建时间/打包元数据不同）；b182 收尾文档改动留在工作区（未授权提交），另有无关 `.workbuddy-ai/memory/2026-12-21.md` 未跟踪。

**批次 183 证据段（按用户指令「本机运行的还是 5.1.3，请检查」：把 5.1.3 之后已入库的 141 个提交归为 5.1.4，完成升版机械改动、告警全绿门禁、重新打包并把本机已装应用升级到 5.1.4 启动供用户检查测试；产品代码零改动、未发版、未提交推送）**：根因＝b182 只重打 5.1.3 同版本构建、从未升版（`package.json` / `Cargo.toml` / CHANGELOG / README 全是 5.1.3）⇒ 用户所见版本号仍是 5.1.3。计划 `docs/plan-2026-12-27-b183-bump-5-1-4-and-install.md`，交接 `docs/handoff-2026-12-27-fluxfile-b183-bump-5-1-4-and-install.md`。**升版（沿 `dd2dd4de` 的 10 文件口径）**：`package.json` `"version": "5.1.4"`；`src-tauri/Cargo.toml`、`src-tauri/default-file-manager-common/Cargo.toml`、`src-tauri/default-file-manager-launcher/Cargo.toml` 均 `version = "5.1.4"`；`src-tauri/Cargo.lock` 三处包版本 5.1.4（`^version = "5\.1\.4"` 计数 3）；`src-tauri/tauri.conf.json` 的 `"version": "../package.json"` 自动跟随；`CHANGELOG.md` 新增 `## [5.1.4] - December 2026`（7 条英文：归档只读浏览 / Slint 原生界面 `--native-ui` / 原生壳远程管理 FTP·FTPS·SFTP·DPAPI·递归删除失败清单·主机密钥信任·SMB 网络驱动器 / soft-light 默认主题与强调色·图标·布局编辑器 / 后台内存（隐藏到托盘挂起 webview、搜索索引 24 h 空闲重建与 24 MB 写入上限、缩略图缓存 96 MB 双解码 worker）/ 扩展命名空间与本地化 / 对话框焦点与键盘修复）；`docs/release-notes-5.1.4.md` 新建同正文；`public/changelog/ch/changelog.md` 新增 `## [5.1.4] - 2026 年 12 月` 中文对应条目；`README.md` 新增 `### What changed in 5.1.4`（6 行）并改 3 处版本引用，`README.zh-CN.md` 新增 `### 5.1.4 改了什么`（6 行）并改 3 处版本引用（`FluxFile_5.1.4_x64-setup.exe` / 发布页链接 / `当前版本是 **5.1.4**` / `—— 5.1.4 也在那里`）。**门禁**：`npm run verify-changelog` → `OK    CHANGELOG.md 覆盖当前版本，条目顺序正确。`（退出码 0）；`npm run verify:readme` → `OK    README.md 的语言切换条之外没有中文。`（退出码 0）；`npm run verify:changelog-language` → `OK    CHANGELOG.md 全文没有中文。`（退出码 0）；产品代码零改动 ⇒ 未重跑全量 `npm run check`（沿用 `reports/b176-check.log`）。**打包**：`scripts\build-release.cmd` 后台任务 `bg_7317a816-c9a4-41d0-8684-821694757afe` succeeded（包装日志 `reports\b183-build-wrapper.log` 226 B；内层 `reports\build-guarded.log` **258,304 B**：`rustc 1.90.0` preflight ok → `Compiling fluxfile v5.1.4` → `Finished \`release\` profile [optimized] target(s) in 7m 02s`（版本号变动触发主 crate 全量重编译，较 b182 同版本重打 4m 44s 更久）→ `Info Patching ...\fluxfile.exe with bundle type information: nsis` → `Running makensis to produce ...\FluxFile_5.1.4_x64-setup.exe` → `Finished 1 bundle at ... FluxFile_5.1.4_x64-setup.exe (49.56 MiB)` → `[publish-bundle] 已发布到 release/`）；**新安装包落 `release\` 根而非 `local-builds`**：`release\FluxFile_5.1.4_x64-setup.exe` **51,969,092 B** / mtime 2026-12-27 18:40:08 / SHA256 `63648A81283A48BDB00063E8B503103FD5EF7288EC8739EC9823A443907C234D`（`src-tauri\target\release\bundle\nsis\FluxFile_5.1.4_x64-setup.exe` 同值；5.1.4 尚未发布 ⇒ publish-bundle 直接写根，5.1.2/5.1.3 旧副本改写入 `release\local-builds\`）；`src-tauri\target\release\fluxfile.exe` **105,984,512 B** / mtime 18:40:10 / SHA256 `B036154684525CE66BAA1B75CEC6DA856B8F75CD4FB4A44B596679F9F5455F1A`。**本机安装与启动**：无 `fluxfile` 进程时 `FluxFile_5.1.4_x64-setup.exe /S` → `INSTALL_EXIT=0`；已装 `D:\Program Files\FluxFile\fluxfile.exe` **105,984,512 B** / mtime 18:39:20 / SHA256 `18C9FE2FE4573080C7C4A2B243B5E53CE26170CA288BC10875D4A7CA8AB172CE`，**FileVersion=5.1.4、ProductVersion=5.1.4**；`Start-Process` 启动 → `LAUNCH_PID=34620`，6 s 后 `PROCS=1 ALIVE=True`、窗口标题 `FluxFile`；开始菜单 `FluxFile.lnk` 与 `FluxFile 原生界面.lnk` 已重写（mtime 18:41:27）。**状态与未验证**：工作区改动未提交未推送（版本/变更日志/README/release notes 9 个文件 + b182 遗留规格·台账·计划，外加无关 `.workbuddy-ai/memory/2026-12-21.md` 未跟踪）；未发版；未改 `flatpak/com.fluxfile.app.metainfo.xml`（仍 5.1.3，与上次升版一致）；只读了 PE `VersionInfo` 的 5.1.4，**界面内版本字符串未截屏核对**；5.1.4 具体功能未在沙箱逐项真机验收（留给用户检查测试）；打包日志有一条 `Error code 26: File opened that is not a database file` 噪声行（未影响打包成功，来源未追）。

**批次 184 证据段（只读核查：5.1.4 下「内存超 300M / 未采用新 UI 架构 / 仍有多个 WebView2 进程」的原因与下一步；产品代码零改动、未打包、未提交推送）**：接用户反馈，计划 `docs/plan-2026-12-27-b184-default-entry-and-memory-diagnosis.md`，交接 `docs/handoff-2026-12-27-fluxfile-b184-default-entry-and-memory-diagnosis.md`。**盘上取证**：已装 `D:\Program Files\FluxFile\fluxfile.exe` 5.1.4（SHA256 `18C9FE2FE4573080C7C4A2B243B5E53CE26170CA288BC10875D4A7CA8AB172CE`）；用户运行中 pid 34620 命令行无参数 ⇒ 走默认 Tauri + WebView2 入口（`src-tauri/src/main.rs:21` 仅 `--native-ui` 才进 `native_ui::try_run_from_args()`，`native_ui.rs:313` 无参数返回 false）；开始菜单 `FluxFile.lnk` 无参数、`FluxFile 原生界面.lnk` 带 `--native-ui`；进程树 7 个（主进程 WS 113.4 MB、renderer WS 344.4 MB / Private 284.8 MB，合计约 785.6 MB WS / 728.3 MB Private）；WebView2 已带 `--js-flags=--max-old-space-size=128` 等参数；`native_ui.rs:163` `ACTIVE_PAGES = navigator / dashboard / remote / settings`。**结论**：原生壳是可选第二入口、默认入口未切换 ⇒ 普通启动仍是 Vue + WebView2；WebView2 多进程是 Chromium 架构固有；JS 堆上限与托盘挂起不改变窗口可见时的内存结构。**未验证**：`--native-ui` 模式进程数与内存未实测（未起新实例，避免干扰 pid 34620 与真实数据）；原生壳 vs Vue 完整功能缺口清单未逐项核实。

**批次 185 证据段（按批次 184 交接 §6 与用户指令：隔离沙箱实测 `--native-ui` 原生壳的进程数与内存、产出原生壳 vs Vue 界面功能缺口清单、评估是否切换默认入口；产品代码零改动、未打包、未提交推送）**：计划 `docs/plan-2026-12-27-b185-native-ui-memory-and-gap.md`，交接 `docs/handoff-2026-12-27-fluxfile-b185-native-ui-memory-and-gap.md`。**隔离沙箱实测**：自写 `.superpowers/sdd/b185-measure.ps1`（纯 ASCII；`CreateDesktopW('FluxFileB185')` 建私有桌面 + `CreateProcessW` 启动已装 5.1.4 `D:\Program Files\FluxFile\fluxfile.exe --native-ui --native-ui-dir="F:\soft\00selfmade\FluxFile\_acceptance\b185-native-memory\fixture"`；按 `Win32_Process.ParentProcessId` BFS 取进程树 3 次采样，启动后 4 s 首采、间隔 8 s；只停自己进程树，跳过启动前已存在的用户 pid 34620；启动前后对 `%APPDATA%\com.fluxfile.app` / `com.sigma-file-manager.app` 根级文件与 `user-data` 共 114 文件快照并自动恢复）。干净重跑日志 `.superpowers/sdd/b185-measure.out.txt`（`EXIT=0`，`MEASURE_DONE`）：**1 个进程**（仅 `fluxfile.exe` pid 116596，无 `msedgewebview2` 子进程）、WS **78.0 / 78.1 / 78.1 MB**、Private **24.2 / 24.2 / 24.3 MB**、Handles 479、stderr 0 字节、沙箱桌面存在可见窗口（`Window Class:vis=1`）、`TREE_STOPPED left=0 other_fluxfile_after=34620`、`SANDESK_CLOSED=True`。对比批次 184 的默认 Vue + WebView2 模式（7 进程，WS 约 785.6 MB / Private 约 728.3 MB）：WS 约减少 707.5 MB（90.0%）、Private 约减少 704.0 MB（96.7%）、进程数 7 → 1。**收尾坑与修复**：首跑 `Get-DescendantIds` 在只有 1 个进程时返回标量 `Int32`，`$treeIds.ToArray()` 抛错导致 `trap` 未停沙箱进程、数据恢复未执行；已改为 `@(Get-DescendantIds ...)`、`trap` 补「只停自己进程树」、`Copy-Item` 改 `-Path`，并单独停掉首跑沙箱 pid 166008、从备份恢复唯一变化文件 `user-extensions.json`（626,485 B，注册表缓存重写）；干净重跑亦自动恢复（`DATA_RESTORED changed=1`）。**缺口清单（静态代码取证：`src/router/routes.ts`、`src-tauri/src/native_ui.rs`、`src-tauri/ui/**/*.slint`、`src/modules/*`）**：P0＝基础文件操作（`menu_items()` 仅 打开 / 复制路径 / 打开路径… / 刷新 4 项，无新建文件夹 / 重命名 / 删除 / 复制 / 剪切 / 粘贴；`SHORTCUT_IDS` 仅 6 个导航键）与全局搜索界面（工具栏 `search-clicked()` 未接 Rust，只落盘 5 个 `globalSearch.*` 键，Vue `global-search` 98 KB）；P1＝工具栏 #4 分享 / #5 状态中心 / #6 搜索无回调（`app-shell.slint` 只接拖拽 / 最小化 / 最大化 / 关闭）、多标签/工作区（`tabs` 分类只覆盖默认启动目录，Vue `tab-bar` 38 KB）、设置 `extensions` / `experimental` 为无内容占位分类且无 `/extension/:fullPageId`、无更新检查/变更日志（仅 `open-link` / `copy-version-info`）、无归档只读浏览（`zip` / `archive` / `extract` / `compress` 命中 0）；P2＝快捷预览 / 打印视图 / 主页隐藏路由、本地化（`locale` / `language` 命中 0，文案硬编码中文）、外观（无图标主题 / 缩放 / 字体 / 视觉效果）。设置持久化已写 23 个共享键 `NATIVE_SHELL_SETTING_KEYS`（`native_ui.rs:1445`）到 `user-settings.json`；远程页已有 SFTP / FTP / FTPS + SMB 网络驱动器。**评估**：暂不切换默认入口（P0 缺口会使基础文件管理不可用）；保持 `FluxFile.lnk`（Vue + WebView2）默认与 `FluxFile 原生界面.lnk`（`--native-ui`）可选并存，按 P0 → P1 补齐并真机验收后再复评。

**批次 186 证据段（按 b185 交接 §6 与用户指令：补齐原生壳新建文件夹 / 重命名 / 删除 / 复制 / 剪切 / 粘贴，接通全局搜索页与工具栏 #4 分享 / #5 状态中心 / #6 搜索回调；隔离桌面沙箱真机验收通过；未提交推送）**：计划 `docs/plan-2026-12-27-b186-native-ui-file-ops-and-search.md`，交接 `docs/handoff-2026-12-27-fluxfile-b186-native-ui-file-ops-and-search.md`。**产品改动**：`src-tauri/src/native_ui.rs` 的 `menu_items()` 扩为 10 项（打开 / 新建文件夹 / 复制 / 剪切 / 粘贴 / 重命名 / 删除 / 复制路径 / 打开路径 / 刷新），`handle_menu_action` 接 `execute_local_action` / `paste_clipboard` / `confirm_local_name` / `confirm_local_delete` / `run_global_search` / `activate_search_result`；复用 `file_operations.rs` 的 `create_item` / `rename_item` / `delete_items(..., true)`（进回收站）/ `copy_items` / `move_items`，粘贴同目录冲突自动重命名；工具栏 `share-clicked` 复制当前路径 + toast、`status-center-clicked` 显示当前目录与统计 toast、`search-clicked` 切到搜索页；Slint 侧新增/更新搜索页与相关模型（`verify-slint-ui` 报 files=47 components=41 icons=43）。**构建**：`scripts/build-release.cmd cargo-build-release` 成功（`reports/cargo-build-release.log`，`Finished release profile [optimized] target(s) in 7m 14s`），产物 `src-tauri/target/release/fluxfile.exe` 106,087,936 B（2026-12-27 21:23:28）。**沙箱真机验收**（私有桌面，`.superpowers/sdd/b186-accept.ps1` + `b186-probe.ps1`，逻辑 1280x720 @ scale 1.75，证据 `_acceptance/b186-native-ops/`）：右键文件行 `(400,147)` → 10 项菜单可见（`b186m-step1.png`，项 i 中心 `(click_x+74, click_y+20+32i)`）；剪切 `beta.txt` 粘贴进 `alpha` ⇒ 磁盘核对 `alpha\beta.txt`、原位消失（`b186b-step4.png`、`b186b-step6.png` toast「已剪切 1 个项目」）；复制 `alpha.txt` 同目录粘贴 ⇒ 生成 `alpha (1).txt` 24 B 且原件保留（`b186c-step4.png`）；重命名对话框（确认中心 `(782,410)`）→ 确认 ⇒ toast「已重命名」且磁盘改名成功（`b186d-step5.png` / `b186d-step7.png`；探针 `backspaces` 对 Slint TextInput 无效、`utext` 在非空框产出 `deltatxtamma.txt`，即「清空输入」注入未走通，功能路径已落盘验证）；新建文件夹（右键目录 `alpha`）⇒ 建于 `alpha\newdir` + toast「已新建文件夹 newdir」（`b186e-step4.png` / `b186e-step6.png`）；删除确认框（`b186f-delconfirm.png`）点名文件，确认（删除按钮中心 `(762,400)`）后移入回收站并从夹具消失；搜索页（`b186g-searchpage.png`）输入 `alpha` + Enter ⇒ 「找到 44 个结果」（`b186g-searchresults.png`），点首条结果 ⇒ 切回 navigator 定位目录 + toast「已定位到文件」（`b186g-afterresult.png`）；工具栏分享（1056,24）⇒ toast「已复制当前路径」（`b186g-share.png`）；状态中心（1088,24）⇒ toast 显示当前目录（`b186g-status.png`）。每轮 `PROBE_EXIT=0`、`OWN_PID_GONE check=True`、`OTHER_FLUXFILE_AFTER pids=34620`（用户实例未动）、`APP_ERR_BYTES=0`。**门禁**：`npm run check` 退出码 0（`reports/b186-check2.log` 21,054 B / `reports/b186-check2.exit` = 0；`Test Files 399 passed (399)` / `Tests 4502 passed (4502)` ＋串行 `Test Files 3 passed (3)` / `Tests 32 passed (32)`；`SLINT_UI_OK files=47 components=41 icons=43`、`SCRIM_OK files=36 touchareas=103 shell=13 inventory=36 rail=54 rightEdge=138`）；首次 `npm run check` 曾红在两条门禁测试的期望计数未随本批更新（`scrim-coverage.test.mjs` 35→36 / 100→103、`slint-ui-gate.test.mjs` 46→47 / 40→41），已同步。**本轮新坑**：验收包装脚本 `Invoke-Restore` 对已存在目录用 `Copy-Item -Recurse` 覆盖时把源目录嵌套复制进去，导致真实 `user-data\media` 出现 `media\media\…` 9 份嵌套副本；已改脚本（先移除目标目录再复制、用户数据目录内同样跳过 `user-extensions.json`、仅在 diff 非零时恢复）并从干净备份恢复两处 `media` 为原始 6 文件 / 2,766,310 B，污染目录改名 `media.nested-20261227` 隔离留存。

**批次 187 证据段（名称对话框打开即全选预填文本 + b186 遗留边界真机复验 + `cargo test --lib native_ui`；未提交推送）**：计划 `docs/plan-2026-12-27-b187-native-ui-dialog-selectall-and-boundaries.md`，交接 `docs/handoff-2026-12-27-fluxfile-b187-native-ui-dialog-selectall-and-boundaries.md`。**改动**：`src-tauri/ui/components/remote-name-dialog.slint` 的 `focus-timer` 触发块在 `name-input.focus();` 后加 `name-input.select-all();`（沿用 `modal-dialog.slint` 批次 148 的「打开即全选」模式），重命名 / 新建目录共用。**旧构建取证（b187a）**：`hkey:ctrl+a` 在 Slint `TextInput` 有效（`gamma.txt` → `deltatxt`）；探针 `utext`（`Type-Text` 合成 `WM_KEYDOWN` → winit `ToUnicodeEx`）打不出 `"."`，证明 b186d「旧名清不掉」根因是未全选而非退格无效。**构建与单测**：`scripts/build-release.cmd cargo-build-release` 成功（`reports/b187-build-release.log`），`src-tauri/target/release/fluxfile.exe` 106,088,448 B（22:02:46）；`cargo test --lib native_ui` → `50 passed; 0 failed; 2129 filtered out`（`reports/b187-cargo-test-native_ui.log`）。**沙箱真机（新构建，`_acceptance/b187-native-boundaries*/`）**：b187b 重命名 `gamma.txt` 打开对话框**不手动全选**直接键入 `delta` + 确认（`782,410`）⇒ 磁盘改名 `delta`（`b187b-renameTyped.png` / `b187b-renamed.png`）；右键 `alpha` → 新建文件夹 → `utext:newfolder` + 确认 ⇒ `alpha\newfolder` + toast「已新建文件夹 newfolder」（`b187b-newfolder.png`）；空剪贴板右键粘贴 ⇒ toast「剪贴板为空 / 先复制或剪切项目」（`b187b-emptypaste.png`）；b187e 复制 `beta.txt` → 删除（toast「已移到回收站 / 1 个项目」）→ 粘贴 ⇒ toast「粘贴失败 / Source path does not exist: …」且无残留（`b187e-pastefail2.png`）；b187d（`icacls /deny "<user>:(OI)(CI)(W)"` 目录）拒写同时枚举为空（应用 0 项），右键无行可点，**该轮作废**（夹具问题非产品缺陷；该拒绝 ACL 还会让 ESLint 扫描报 `EPERM: scandir` 致 `npm run check` 首跑退出码 1，已 `icacls <dir> /remove:d <user>` 撤掉两处拒绝 ACE）。三轮 `PROBE_EXIT=0`、`OWN_PID_GONE check=True`、`OTHER_FLUXFILE_AFTER pids=34620`、`APP_ERR_BYTES=0`、`DATA_RESTORED files=222 mismatches=0`。**门禁**：`verify-slint-ui` → `SLINT_UI_OK files=47 components=41 icons=43`、`verify-scrim-coverage` → `SCRIM_OK files=36 touchareas=103 shell=13 inventory=36 rail=54 rightEdge=138`；完整 `npm run check` 退出码 0（`reports/b187-check.log` 21,053 B / `reports/b187-check.exit` = 0：`Test Files 399 passed (399)` / `Tests 4506 passed (4506)` ＋串行 `Test Files 3 passed (3)` / `Tests 32 passed (32)`；首跑曾因 ACL 拒绝目录让 ESLint 报 `EPERM: scandir` 退出 1，撤 ACE 后通过）。**观察项**：`file_operations.rs` 错误详情为英文（`Source path does not exist: …`），未本地化。

**批次 188 证据段（原生壳设置页「拓展功能 / 实验性」两个占位分类接入真实只读内容；release 重建 + 隔离沙箱 2 轮真机取证；门禁全绿；未提交推送）**：计划 `docs/plan-2026-12-27-b188-native-settings-extensions-experimental.md`，交接 `docs/handoff-2026-12-27-fluxfile-b188-native-settings-extensions-experimental.md`。**产品改动**：`models.slint` 新增 `export struct ExtensionRow { id, name, version, detail, enabled }`；`settings-page.slint` 新增 6 属性（`extension-rows` / `extension-count` / `extensions-dir-label` / `default-file-manager-available` / `default-file-manager-active` / `mcp-mode-label`）与 3 回调（`extensions-refresh` / `open-extensions-dir` / `experimental-status-refresh`），占位卡前新增两张卡片——**拓展功能**（标题「已安装的扩展」、副标题「共 N 个扩展 · 扩展目录」、按钮「打开扩展目录」「刷新」、空态、`Flickable` 列表行含 name / `id · 版本 x.y.z` / detail / 右侧「已启用 / 已停用」徽标）与**实验性**（标题「实验性功能」、刷新按钮、默认文件管理器只读状态、分隔线、MCP 档位文案「当前档位：X（原生界面不启动 MCP 服务，档位来自主界面保存的配置）」），占位卡 `visible` 追加 `&& category != "extensions" && category != "experimental"`；`app-shell.slint` 绑定 6 属性 + 转发 3 回调 + `category-selected` 中按分类触发刷新；`native_ui.rs` 新增 `extensions_registry_file_path` / `extensions_directory` / `extension_rows_from_registry`（解析 `user-extensions.json` 的 `installedExtensions`：name 空回退 id、version 缺省 unknown、detail 取 description 否则 localSourcePath、enabled 默认 false、按 name 小写再按 id 排序）/ `refresh_extensions` / `refresh_experimental_status`（Windows 下 `default_file_manager_available()` 与 `is_current_default_file_manager()`，MCP 用 `crate::mcp::auth::load_mode_in` 映射 readOnly→只读 / writable→可写 / askEachTime→每次审批 / 其余→关闭）/ `open_extensions_directory`（目录不存在→错误 toast「扩展目录不存在」；存在→切 navigator + `navigate_to` + toast「已打开扩展目录」），回调接线 3 条，启动初始化 `refresh_known_hosts` 后追加两调用，单测 +2 条。**只读设计**：原生壳 `--native-ui` 在 Tauri 启动前接管进程、无 `AppHandle`，写操作（默认文件管理器切换、MCP 开关、扩展启停 / 安装 / 卸载、市场源、扩展设置）留给主界面；不写 `user-extensions.json`。**单测**：`cargo test --lib native_ui` ⇒ 52 passed / 0 failed / 2129 filtered out。**构建**：`scripts/build-release.cmd cargo-build-release` 成功（8m 46s），`src-tauri/target/release/fluxfile.exe` 106,270,208 B（2026-12-27 22:39:25）。**沙箱真机验收**（`b186-accept.ps1` + `b186-probe.ps1`，`-Active settings`，逻辑 1280x720 @ scale 1.75，分类项 i 中心 `(154, 128+36·i)`，`experimental` i=8 → (154,416)、`extensions` i=9 → (154,452)，卡片内「刷新」(1187,156)、「打开扩展目录」(1075,156)）：b188（`_acceptance/b188-native-settings/`）切「拓展功能」⇒ `b188-extensions.png` 列 3 个扩展（Clipboard History `sigma.clipboard · 版本 1.0.1`、Focus Sync `kizemo.focus-sync · 版本 0.6.6`、Git Tools `kizemo.git · 版本 0.1.0`，全「已启用」），副标题「共 3 个扩展 · C:\Users\Duanyi\AppData\Roaming\com.fluxfile.app\extensions」；切「实验性」⇒ `b188-experimental.png`「当前状态：FluxFile 不是默认文件管理器」+ MCP「当前档位：只读」；b188b（`_acceptance/b188-native-settings-b/`）两分类各点「刷新」⇒ `b188b-exprefresh.png` / `b188b-extrefresh.png`（无报错、列表稳定）；点「打开扩展目录」⇒ `b188b-openeddir.png` 切到导航器、地址栏为扩展目录、5 项（`.temp`、`hetima.light-themes`、`kizemo.focus-sync`、`kizemo.git`、`sigma.clipboard`）、toast「已打开扩展目录」+ 路径。两轮 `PROBE_EXIT=0`、`OWN_PID_GONE check=True`、`OTHER_FLUXFILE_AFTER pids=34620`、`APP_ERR_BYTES=0`、`DATA_RESTORED files=222 mismatches=0`；唯一数据变化 `user-extensions.json`（`RESTORE_SKIP_USERDATA`，既有的 `startup_storage_bootstrap.rs` 启动迁移引导改写，非本轮代码写入）。**门禁**：`npm run check` 退出码 0（`reports/b188-check.log` 21,252 B / `reports/b188-check.exit` = 0：`Test Files 399 passed (399)` / `Tests 4508 passed (4508)` ＋串行 `Test Files 3 passed (3)` / `Tests 32 passed (32)`；`SLINT_UI_OK files=47 components=41 icons=43`、`SCRIM_OK files=36 touchareas=103 shell=13 inventory=36 rail=54 rightEdge=138`；未新增 TouchArea，期望计数无需更新）。

**批次 189–191 证据段（原生壳多标签栏 b189 / 设置关于页接入内嵌变更日志只读页 b190 / 归档只读浏览页 b191；含地址栏 Combobox 下移修复与 Flickable 内双击自检；release 重建 + 隔离沙箱三轮真机取证；门禁全绿；未提交推送）**：计划 `docs/plan-2026-12-27-b189-b191-native-tabs-changelog-archive.md`，交接 `docs/handoff-2026-12-27-fluxfile-b189-b191-native-tabs-changelog-archive.md`。**b189 产品改动**：`models.slint` 新增 `TabRow { title, active }`；新建 `components/tab-bar.slint`（高 `Metrics.tab-height`=32px，每枚 180px 芯片含标题 + 右侧 28px 关闭 `×`，最右固定 44px `+`，回调 `tab-selected` / `tab-closed` / `tab-added`）；`navigator-page.slint` 顶部挂载并把三列下移 `Metrics.tab-height`；`app-shell.slint` 透传 `tabs` / `tab-count` 与三回调；`native_ui.rs` 新增 `TabSnapshot`、`NavState` 三字段、`tab_title` / `tab_rows` / `sync_active_tab` / `tab_after_close` / `select_tab` / `open_new_tab` / `close_tab`、`refresh_view` 同步、首标签初始化、三回调注册、单测 +3。**修复 1（Combobox 被压）**：`app-shell.slint:1431` 的 `trigger-y` 由 `Metrics.window-toolbar-height + 8px` 改为 `Metrics.window-toolbar-height + Metrics.tab-height + 8px`——旧 exe 真机截图里路径 Combobox 压在第三枚标签芯片上，新 exe `b189-tabs3.png` 已确认 Combobox 完整位于标签栏下方。**修复 2（Flickable 内双击不发射）**：真机诊断动作 `fclickpos:390,323,390,182`（两次不同坐标快速单击）最终 `docs` 行选中（`_acceptance/b191-diag/diag2-after.png`），证明两次快速 `clicked` 都被 Slint 正常派发，缺的只是 Flickable 内原生 `double_clicked`（与 Slint `window.rs:754-757` 的 `click_state.reset()` 打断双击判定吻合，真实鼠标同样受影响）；`components/file-browser-list-view.slint` 与 `components/file-browser-grid-card.slint` 各新增 `click-window` / `last-click-index` / `last-click-path`、两个交替 `Timer`（`interval: 400ms`，分别在 `click-window == 1/2` 时运行、到期清 0）与 `handle-row-click(index, path)` / `handle-card-click(path)`（同窗口内同索引 / 同路径二次 `clicked` ⇒ 清状态并 `entry-activated(path)` / `card-activated()`），行 / 卡片 `TouchArea.clicked` 改为先选中再调自检处理，**移除**原生 `double-clicked` 绑定；`remote-page.slint` 未改。**b190 产品改动**：`models.slint` 新增 `ChangelogEntry { version, date, body, is_latest }`；新建 `components/changelog-page.slint`（顶部 48px 栏「更新日志」＋「返回」，左侧 280px 版本列表，右侧版本标题与 `Flickable` 正文）；`settings-page.slint` 新增 `callback open-changelog()` 并改「更新日志」按钮；`app-shell.slint` 新增 `changelog-entries` / `changelog-count` / `changelog-active-index`、`active-page == "changelog"` 挂载与占位条件；`native_ui.rs` 新增 `BUNDLED_CHANGELOG`（`include_str!` 中文 `public/changelog/ch/changelog.md`，不联网）、`format_changelog_title` / `clean_changelog_body` / `parse_changelog` / `apply_changelog_entry` / `show_changelog_page`、三回调与单测 +2；只读。**b191 产品改动**：`models.slint` 新增 `ArchiveRow { name, path, is_dir, size_label, detail }`；新建 `components/archive-page.slint`（顶栏 48px：「返回」x16..88 /「上级」x96..168 / 归档名 / 内部路径 /「只读」徽标；行高 44 整行单击 `entry-open(i)`）；`app-shell.slint` 新增 `archive-name` / `archive-path` / `archive-rows` / `archive-row-count`、`active-page == "archive"` 挂载与回调；`native_ui.rs` 新增 `ArchiveBrowse`、`NavState.archive`、`archive_suffix_matches` / `is_browsable_archive`（`archive/formats.rs:40` 的 `BROWSABLE_ARCHIVE_SUFFIXES`）/ `archive_rows` / `open_archive_path`、`on_entry_activated` 归档分支（L5760–5779）、三归档回调与单测 +2。未新增 TouchArea 声明。**单测**：`cargo test --lib native_ui` ⇒ `59 passed; 0 failed; 0 ignored; 2129 filtered out`（b188 为 52，新增 7 条：3 标签 + 2 变更日志 + 2 归档）。**构建**：`scripts/build-release.cmd cargo-build-release` 成功（`Finished release profile [optimized] target(s) in 5m 27s`，`reports/b191-build-release.log`），`src-tauri/target/release/fluxfile.exe` **106,921,984 B**、mtime **2026-12-28T00:52:01.9835472+08:00**、SHA256 **5092D6A6A19430AFDAF6E6E8806C5FAFEE04792272116958E85614489CD5DFC3**（修复前旧 exe 106,878,464 B / `F3CA4ADD…B26E` 未用于最终验收）。**沙箱真机验收**（`b186-accept.ps1` + `b186-probe.ps1`，逻辑 1280x720 @ scale 1.75）：**b189**（`_acceptance/b189-native-tabs/`，`-Active navigator`，`+` 逻辑 (1258,64)、芯片中心 x=120 / 220、y=64）14 张 `PRINT=True SIZE=2240x1260`：`b189-tabs3.png` 3 枚「fixture」芯片第 3 枚激活且 Combobox 完整下移；`b189-select0.png` 点第 1 枚激活；`b189-closed1.png`（147,582 B）→ `b189-oneleft.png`（145,891 B）关到 1 枚；`b189-lastkept.png` 与 oneleft 同哈希 ⇒ 最后标签点 × 不关闭；`b189-newagain.png`（147,577 B）再点 `+` 回 2 枚且新标签激活。**b190**（`_acceptance/b190-changelog/`，`-Active settings`，关于分类中心 (154,488)、「更新日志」按钮 (508,277)、版本行 i 中心 y=116+40i、返回 (1188,72)）：`b190-changelog.png` 版本列表 + 默认最新 5.1.4 正文 + 返回；`b190-entry2.png` 切到 5.1.2；`b190-back.png` 与 `b190-about.png` 同字节 93,541 ⇒ 返回关于分类。**b191**（`_acceptance/b191-archive/`，夹具 `sample.zip` 含 `folder/inner.txt` + `root.txt`）：`b191-archive1.png` 归档页标题 `sample.zip` / 路径 `/` /「只读」徽标 / 行 `folder`（1 项）+ `root.txt`（14 B）；`b191-infolder.png` 进 `/folder` 显示 `inner.txt`（15 B）；`b191-filetoast.png` 点文件行弹 toast「暂不支持预览」；`b191-up.png` 回根目录；`b191-upback.png` 根目录再点「上级」退出归档回导航器（`sample.zip` 选中）；`b191-reopen.png` 再 `dclickxy:390,320`（60ms 节奏）重进归档，哈希与 archive1 同为 `B9E3A8DF…` ⇒ 双击自检生效；`b191-returned.png` 点「返回」回导航器。三轮 `PROBE_EXIT=0`、`OWN_PID_GONE check=True`（b189 pid 47492 / b190 pid 84580 / b191 pid 130468）、`OTHER_FLUXFILE_AFTER pids=34620`、`APP_ERR_BYTES=0`、`DATA_RESTORED files=222 mismatches=0`、`ACCEPT_DONE`；唯一数据变化 `user-extensions.json`（`RESTORE_SKIP_USERDATA`，既有启动迁移引导改写，非本轮代码写入）。**取证说明**：b191 轮 `WINDOW_RECT=264,264,2504,1524`，窗口底边 1524 超出 2560x1440 屏幕 84px，PrintWindow 的归档页与同轮导航器截图底部约 73px 为黑色（采集伪影，非页面缺陷；b189 轮窗口 y=44 无黑带；toast 下半截同样被黑带截掉，但标题「暂不支持预览」清晰可见）。**门禁**：`npm run check` **退出码 0**（`reports/b191-npm-check.log`：`Test Files 399 passed (399)` / `Tests 4509 passed (4509)` ＋串行 `Test Files 3 passed (3)` / `Tests 32 passed (32)`；`SLINT_UI_OK files=50 components=41 icons=43`、`SCRIM_OK files=39 touchareas=110 shell=13 inventory=39 rail=54 rightEdge=138`；`TOKENS_VERIFY_OK root=81 dark=60 exempt=15 alias=7 slint=7 slintTokens=572`、`SLIDER_NAMES_OK sliders=10 named=10`、`ICON_AUDIT total=140 named=119 unnamed=21 known=21 new=0`）。

**批次 192 证据段（原生壳设置页「拓展功能」卡片下钻只读扩展详情页；release 重建 + 隔离沙箱真机取证；门禁全绿；未提交推送）**：计划 `docs/plan-2026-12-28-b192-native-extension-page.md`，交接 `docs/handoff-2026-12-28-fluxfile-b192-native-extension-page.md`。**产品改动**：新建 `src-tauri/ui/components/extension-page.slint`（SPDX 头、`import { Theme }`、私有 `PageButton` 1 个 `TouchArea`、`ExtensionPage` 属性 `extension-name` / `extension-id` / `extension-version` / `extension-enabled` / `extension-body` 与回调 `back()`；顶部 48px 栏「返回」+ 扩展名 + `id · 版本` + 右侧「已启用 / 已停用」徽标；下方 `Flickable` + `body-text` `wrap: word-wrap`、`interactive: body-text.height > self.height`；空态「没有可显示的扩展信息。」）；`components/settings-page.slint` 新增 `callback extension-selected(string)`，扩展行加 hover 背景与行内 `row-touch` `TouchArea`（`clicked => root.extension-selected(row.id)`），TouchArea 声明 4 → 5；`app-shell.slint` import `ExtensionPage`、新增 5 个 `in property` 与 `callback extension-selected(string)` / `callback extension-back()`、转发 SettingsPage 回调、挂载 `ExtensionPage`（`visible: root.active-page == "extension"`）、占位页 `visible` 追加 `&& root.active-page != "extension"`；`native_ui.rs` 新增 `struct ExtensionDetail`、`extension_manifest_field` / `extension_manifest_list`、纯函数 `extension_detail_from_registry`（解析 `installedExtensions[id]` 的 manifest：name / version / enabled / description / publisher（字符串或对象 `.name`）/ license / categories / permissions / activationEvents / contributes.commands（title 优先）/ repository（字符串或对象 `.url`）/ localSourcePath / installedAt（`format_remote_time`）/ autoUpdate，正文 11 段「标签\n值\n\n」）、`show_extension_page`（注册表读不到 / 找不到 id 各弹 toast 并保持当前页，成功写 5 属性并 `set_active_page("extension")`）、回调 `on_extension_selected` / `on_extension_back`（回设置页 `extensions` 分类）、单测 +2（`extension_detail_formats_the_manifest_metadata` / `extension_detail_tolerates_missing_fields_and_unknown_ids`）；不新增 Slint struct、不动 `models.slint`；只读，不写 `user-extensions.json`、不启停扩展。**验证**：`node ./scripts/verify-slint-ui.mjs` → `SLINT_UI_OK files=51 components=41 icons=43`；`node ./scripts/verify-scrim-coverage.mjs` → `SCRIM_OK files=40 touchareas=112 shell=13 inventory=40 rail=54 rightEdge=138`；`scripts/__tests__/{slint-ui-gate,scrim-coverage}.test.mjs` 2 files / 18 tests 通过；`cargo test native_ui` → `61 passed; 0 failed; 2129 filtered out`（`reports/b192-cargo-test-native_ui.log`）；`scripts/build-release.cmd cargo-build-release` 退出码 0（`Finished release profile in 10m 05s`，`reports/b192-build-release.log`），exe 107,300,352 B / SHA256 `DB4B8AD78946C475A8F531AC63026DD16D4FBBBAAADE132E715F516B5752A8F3`。**隔离沙箱真机验收**（`_acceptance/b192-extension-page/`，用户实例 pid 34620 全程存活）：`-Active settings -Actions "wait:1500;clickxy:154,452;wait:1200;mshot:extensions;clickxy:400,239;wait:1200;mshot:detail;clickxy:101,73;wait:1200;mshot:back"`；`b192r2-extensions.png`（拓展功能分类 3 行已安装扩展）→ `b192r2-detail.png`（Clipboard History / `sigma.clipboard · 版本 1.0.1` / 「已启用」徽标 / 11 段元数据正文）→ `b192r2-back.png` 与 `b192r2-extensions.png` SHA256 前 16 位同为 `537627FCF3240C7A`（完整回到拓展功能分类）；`PROBE_EXIT=0`、`OWN_PID_GONE check=True`、`OTHER_FLUXFILE_AFTER pids=34620`、`APP_ERR_BYTES=0`、`DATA_RESTORED files=222 mismatches=0`。首轮验收（`b192-*.png`）因「返回」按钮坐标漏加左侧 48px rail 偏移（写成 `clickxy:52,72`，实际应为 `clickxy:101,73`）未命中，重跑修正后通过；两轮快照差异均只有 `user-extensions.json` 的 `kizemo.focus-sync.settings.customSettings.__binaries` 字段（`RESTORE_SKIP_USERDATA` 按设计跳过）。`npm run check`：退出码 0（ts / eslint / stylelint / 单测 399 files · 4512 tests + 串行 3 files · 32 tests / verify-changelog / verify:readme / verify:changelog-language / verify:commit-subject-language / verify:sandbox / verify:tokens / verify:icons / verify:sliders / verify:slint-ui / verify:scrim 全部通过；`reports/b192-npm-check.log`）。

**批次 193 证据段（原生壳设置页「关于」分类接入在线更新检查与变更日志联动；release 重建 + 隔离沙箱真机取证；门禁全绿；未提交推送）**：计划 `docs/plan-2026-12-28-b193-native-update-check.md`，交接 `docs/handoff-2026-12-28-fluxfile-b193-native-update-check.md`。**产品改动**：`components/settings-page.slint` 新增 5 个 `in property`（`update-status-label` / `update-notes-label` / `update-release-url` / `update-available` / `update-checking`）与 `callback check-for-update()`；about 卡高 304px → 452px，卡内新增「在线更新」区（分隔线 y=300 / 标题 y=312 / 状态行 y=336 / 「检查更新」按钮 y=360，标签 `root.update-checking ? "检查中…" : "检查更新"` / 「查看发布页」x=164 `visible: root.update-available` → `open-link(root.update-release-url)` / 「查看更新说明」x=308 `visible: root.update-available` → `open-changelog()` / 更新说明正文 y=404 `wrap: word-wrap`），全部复用既有 `ActionButton`、**未新增 TouchArea 声明**；`app-shell.slint` 绑定同名 5 属性并转发 `check-for-update()` 回调；`native_ui.rs` 新增 `is_allowed_external_url(url)`（白名单 `https://github.com/kizemo/FluxFile` 与 `https://www.aiec.fun`，允许带 `/` 的子路径，拒绝 `…aiec.fun.evil.example` / `FluxFileEvil` / `http`）并改 `on_open_link` 改调它、`update_notes_preview(Option<&str>)`（截断 160 字符 ＋ `…`）、`update_status_text(check, current_version)`（「发现新版本 X（来源 Y）」/「已是最新版本（当前版本）」）、`run_update_check`（自建 tokio current-thread runtime ＋ `block_on(crate::app_updater::check_for_updates(...))`；**不用** `tauri::async_runtime`——否则 `cargo test --lib` 报 `STATUS_ENTRYPOINT_NOT_FOUND`）、`start_update_check`（先写「正在检查更新…」并置 `update-checking` → `std::thread::spawn` 后台跑 → `slint::invoke_from_event_loop` 回写状态行 / 发布页 URL / 更新说明 ＋ `push_toast`；失败走 error toast「检查更新失败」＋ 状态行「检查失败：…」）、回调 `on_check_for_update`（已有检查在跑直接返回，防重复发起），单测 +3（`external_links_are_limited_to_the_project_own_sites` / `update_status_text_reports_both_outcomes` / `update_notes_preview_is_short_and_never_splits_a_character`）；**不新增 Slint struct、不动 `models.slint`**。**验证**：`cargo test --lib native_ui` ⇒ 64 passed / 0 failed / 2129 filtered out（`reports/b193-cargo-test-native_ui.log`）；`npm run check` 退出码 0（vitest 主套件全绿 ＋ 串行 3 files / 32 tests；`SLINT_UI_OK files=51 components=41 icons=43`；`SCRIM_OK files=40 touchareas=112 shell=13 inventory=40 rail=54 rightEdge=138`——**TouchArea 计数与 b192 基线一致 ⇒ §6.12.7 inventory 本批无改动**；`reports/b193-npm-check.log`）；`scripts/build-release.cmd cargo-build-release` 退出码 0（`Finished release profile in 9m 31s`，`reports/b193-build-release.log`），exe 107,610,624 B / 2026-12-28 10:25:00 / SHA256 `17A7DB078374C61855AE1CB1B17B75268C44A91798AA2956D7C889EF4A7B684B`；隔离沙箱验收（`_acceptance/b193-update/`，`-Active settings`，用户实例 pid 34620 存活）：`b193-b193-about.png`（关于页 ＋「在线更新」区 ＋「检查更新」按钮）、`b193-b193-toast.png`（success toast「已是最新版本 / 当前版本 5.1.4（来源 aiec.fun）」）、`b193-b193-result.png`（状态行回写「已是最新版本（5.1.4）」），`PROBE_EXIT=0`、`OWN_PID_GONE pid=88864 check=True`、`OTHER_FLUXFILE_AFTER pids=34620`、`APP_ERR_BYTES=0`、`DATA_RESTORED files=222 mismatches=0`、`ACCEPT_DONE`；版本源实测 `https://www.aiec.fun/fluxfile/version.json` → HTTP 200、59,474 B、`version=5.1.3`，本机构建版本 5.1.4 ⇒ 真机必然走「已是最新」分支（与实测一致）。**未闭合**：失败分支（网络不通 / 站点不可达）没有强制失败的开关 ⇒ 未做真机，只由单测 ＋ 代码路径覆盖；只手动触发，无启动自检 / 轮询 / 冷却持久化；不下载不安装安装包（原生壳无 `AppHandle` 推不了 Tauri 事件进度）⇒「查看发布页」交给浏览器；「发现新版本」分支的布局与两个按钮的点击行为未真机（线上版本低于本地构建版本，真机必然走「已是最新」）；新增文案硬编码中文，未接 17 语言包；更新说明纯文本、截断 160 字符。**未提交 / 未 push / 未升版 / 未打 tag**。

**批次 194 证据段（原生壳远程页行双击迁移到 TouchArea 内 400ms 窗口自检 ＋ 归档 `.7z` / `.tar` 真机样本；release 重建 + 隔离沙箱两轮真机取证；门禁全绿；未提交推送）**：计划 `docs/plan-2026-12-28-b194-native-remote-double-click-archive-samples.md`，交接 `docs/handoff-2026-12-28-fluxfile-b194-native-remote-double-click-archive-samples.md`。**产品改动（只有这一处）**：`src-tauri/ui/components/remote-page.slint` 根级新增 `click-window` / `last-click-index` / `last-click-path` 三个属性 ＋ 两个交替 `Timer`（`interval: 400ms`，分别在 `click-window == 1` / `== 2` 时运行、到期清 0）＋ `function handle-row-click(index, path)`（同窗口内同索引 / 同路径的二次 `clicked` ⇒ 清状态并打开）；行内 `file-area := TouchArea` 的 `clicked` 改为「先 `root.entry-selected(file.path)` ＋ 再 `root.handle-row-click(i, file.path)`」，**删除** `double-clicked` 绑定（全仓已无 `double-clicked =>` 处理器）；与 b189 在 `file-browser-list-view.slint` / `file-browser-grid-card.slint` 的做法一致（`Flickable` 内 Slint 原生双击判定会被 `click_state.reset()` 打断）；**不新增 TouchArea 声明**（`remote-page.slint` 仍 9、全仓仍 112）⇒ §6.12.7 inventory 本批无改动；后端与 `models.slint` 未动。**归档样本**：`_acceptance/b194-archive/fixture/sample.7z`（264 B，choco `7z.exe` 生成）与 `sample.tar`（4,608 B，system32 `tar.exe` 生成），**同一棵目录树** `payload/data/notes.txt` ＋ `payload/docs/readme.txt`（生成用源目录已移出夹具目录到 `payload-src`，保证导航器行 0 ＝ `sample.7z`、行 1 ＝ `sample.tar`）。**验证**：`npm run check` 退出码 0（`reports/b194-npm-check.log`；`SLINT_UI_OK files=51 components=41 icons=43`、`SCRIM_OK files=40 touchareas=112 shell=13 inventory=40 rail=54 rightEdge=138`，计数与 b192 / b193 基线一致）；`scripts/build-release.cmd cargo-build-release` 退出码 0（`Finished release profile [optimized] target(s) in 9m 56s`，`reports/b194-build-release.log`），`src-tauri/target/release/fluxfile.exe` 107,584,512 B / 2026-12-28 10:43:00 / SHA256 `AF784726478E7FA6D6211BD5E85D0D3FC04E3CBCC7547D387B0630D4005B0EA4`；隔离沙箱**归档轮**（`_acceptance/b194-archive/`，`-Active navigator`）：`b194-archive-b194-7z-root.png`（标题 `sample.7z`、内部路径 `/`、条目 `payload`）、`b194-archive-b194-7z-payload.png`（`/payload` 列 `data` / `docs`）、`b194-archive-b194-tar-root.png`（标题 `sample.tar`、路径 `/`）、`b194-archive-b194-tar-payload.png`（`/payload` 列 `data` / `docs`，与 7z 逐字一致）、`b194-archive-b194-back.png`（点「返回」回导航器），`PROBE_EXIT=0`、`OWN_PID_GONE pid=13916 check=True`、`OTHER_FLUXFILE_AFTER pids=34620`（用户实例 pid 34620 未被碰）、`DATA_RESTORED files=222 mismatches=0`、`ACCEPT_DONE`（`reports/b194-accept-archive.log`）；隔离沙箱**远程轮**（`_acceptance/b194-remote/`，`-Active remote`）：新建 SFTP 连接 → 首次连接弹宿主机密钥确认框并「信任并连接」→ 再点一次连接行才列目录 → `b194u-list.png`（根目录列 `docs` ＋ `hello.txt` 26 B）→ **双击 `docs` 行 ⇒ `b194u-dbl.png` 路径指示变 `/docs`、列表换成 `readme.txt` 28 B**，服务端独立佐证 `reports/b194-sftp.log` 的 `SSH handshake ok` → `CMD AUTH user=demo ok=True` → `CMD LIST / (2 entries)` → `CMD LIST /docs (1 entries)`；`PROBE_EXIT=0`、`OWN_PID_GONE pid=144400 check=True`、`OTHER_FLUXFILE_AFTER pids=34620`、`DATA_RESTORED files=222 mismatches=0`、`ACCEPT_DONE`（`reports/b194-accept-remote5.log`）；**用户数据零残留**：`user-remote-connections.json` 302 B / `remote-known-hosts.json` 463 B / `remote-credentials.json` 6,113 B，三个文件对 `b194` / `localhost` / `b159pass` / `127001` / `2222` **全部 0 命中**。**验收装置改动（非产品代码）**：`.superpowers/sdd/b186-probe.ps1` 的 `Type-Text` 改为「标点优先用 US 扫描码 ＋ 打印实际发出的扫描码」——原实现走「`WM_KEYDOWN` ＋ 布局扫描码」路径，OEM 标点块在非 US 布局下扫描码不对、字符被丢弃，键入 `127.0.0.1` 后界面里只剩 `127001`；连锁后果是 `127001` 被 DNS 解析成公网 IP `66.45.246.141`，前两轮远程验收因此分别报 `直连目标失败: os error 10061` 与「服务器拒绝了该用户名或密码」（**经查均为探针缺陷、不是产品缺陷**：应用保存的就是用户输入的 `127001`，错误文案准确）；本轮远程轮改用 `localhost` 绕过标点。**未闭合**：远程行双击的超时分支（两次点击不在 400ms 窗口内）无强制失败开关、未真机；远程行双击只验了 SFTP ＋ 目录行（FTP / FTPS / 网盘与文件行未验）；`.rar` 未真机；损坏 / 加密 / 空归档错误分支未真机；归档页仍只读（无预览 / 解压 / 拖出 / 重命名 / 删除）；网格卡片双击仍只有代码与门禁。

**批次 195 证据段（原生壳归档页只读文本预览闭环；行语义统一为「单击选中 / 双击打开」；release 重建 + 隔离沙箱三轮真机取证；门禁全绿；未提交推送）**：计划 `docs/plan-2026-12-28-b195-native-archive-preview.md`，交接 `docs/handoff-2026-12-28-fluxfile-b195-native-archive-preview.md`。**产品改动**：新建 `src-tauri/src/archive/preview.rs`（`MAX_PREVIEW_BYTES = 512 KB`、`BINARY_SNIFF_BYTES = 8 KB`、`pub struct ArchivePreview { name, path, text, encoding, size, truncated, binary }`、`pub fn preview_archive_entry(path)` 复用 `browse::read_archive_entry_bytes(path, Some(512 KB))`、大小用 `stat_archive_entry`（失败退回已读字节数）、前 8 KB 含 `0x00` 判二进制、私有 `decode_text()` 解码顺序 UTF-8 严格 → GB18030 → Shift_JIS → Big5 → Windows-1252（UTF-8 末尾被截断时取 `valid_up_to()` 前缀）、单测 +5）；`archive/mod.rs` 加 `pub mod preview;`；`archive-page.slint` 新增 `selected-index`（页内 `in-out`）+ `preview-visible` / `preview-title` / `preview-subtitle` / `preview-body` / `preview-note` + `callback preview-close()`、新增批次 194 同款双击自检（`click-window` / `last-click-index` / `last-click-path` + 两个交替 400ms `Timer` + `handle-row-click(index, path, is-dir)`）、行 `TouchArea` 的 `clicked` 改为「先 `selected-index = i` 再 `handle-row-click`」、行背景加选中态、新增右侧只读预览抽屉（宽 `min(62% 页宽, 640px)`、标题 / 副标题 / 「关闭」`PageButton` / `Flickable` + `wrap: word-wrap` 正文 / 底部提示行）；**未新增 `TouchArea` 声明**（「关闭」复用本页已有的 `PageButton`）⇒ `archive-page.slint` 仍 2、`remote-page.slint` 仍 9、全仓仍 112 ⇒ §6.12.7 inventory 本批无改动；`app-shell.slint` 新增 5 个 `in property` + `callback archive-preview-close()` 并转发（由 `.superpowers/sdd/b195-shell-apply.mjs` 落盘）；`native_ui.rs` 的 `on_archive_entry_open` 语义改为「双击打开」（文件行不再弹「暂不支持预览」toast，改调 `open_archive_preview`）、新增 `on_archive_preview_close` 与 `open_archive_preview` （二进制 ⇒「这是二进制文件，无法预览文本内容。」、空文件 ⇒「这个文件是空的。」、超长 ⇒「内容较长，仅显示前 512 KB。」、失败 ⇒ error toast「无法预览」）、`open_archive_path` 成功后关闭旧预览。**验证**：`cargo test --lib preview` ⇒ `test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 2185 filtered out; finished in 0.05s`（`reports/b195-cargo-test.log`）；`npm run check` 退出码 0（`reports/b195-npm-check.log`；`SLINT_UI_OK files=51 components=41 icons=43`、`SCRIM_OK files=40 touchareas=112 shell=13 inventory=40 rail=54 rightEdge=138`，TouchArea 计数与 b194 基线一致 ⇒ §6.12.7 inventory 本批无改动）；`scripts/build-release.cmd cargo-build-release` 退出码 0（``Finished `release` profile [optimized] target(s) in 7m 33s``，`reports/b195-build-release.log`），`src-tauri/target/release/fluxfile.exe` 107,774,464 B / 2026-12-28 11:50:10 / SHA256 `02FC83CE803257D0DC488FF5355F05E3DEC768D692839D51715CA5ECB3A9D67B`；隔离沙箱三轮（`_acceptance/b195-archive/`，`-Active navigator`，用户实例 pid 34620 全程存活；每轮 `PROBE_EXIT=0`、`OWN_PID_GONE check=True`、`OTHER_FLUXFILE_AFTER pids=34620`、`DATA_RESTORED files=222 mismatches=0`、`ACCEPT_DONE`）：**第一轮（正式）** `b195-b195-preview.png` （右侧抽屉显示 `notes.txt` / `26 B · UTF-8` / 正文两行）与 `b195-b195-preview-closed.png`（点「关闭」回列表）；**第二轮（补证）** `b1952-b1952-closed-moved.png`（指针移开后行色 `#FCEDE4` = `state-selected`）；**第三轮（完整序列复现）** `b1953-b1953-preview.png` 与第一轮**逐字节同哈希** `3D699A7FEE1F9D48`、`b1953-b1953-closed.png` 与第一轮关闭帧同哈希 `21B7A2EBCFBE1863`、`b1953-b1953-closed-moved.png` 行色 `#FCEDE4` ⇒ 关闭预览后选中态保留。**本轮坑**：归档页行语义改成「单击选中 / 双击打开」后，验收脚本里 `dclickxy` 次数少一次就会停在上一层目录（本轮第二轮就少了一次，导致「预览」帧与「关闭」帧同哈希）；探针的 hover 与选中是两套颜色，判「选中态是否保留」必须先 `mmovexy` 把指针移开再取样，不能靠肉眼。


**批次 196 证据段（原生壳归档页写操作闭环：目标目录选择 ＋ 整包 / 选区 / 同名文件夹三条解压路径 ＋ 覆盖确认；release 重建 + 隔离沙箱六轮真机取证；门禁全绿；未提交推送）**：接批次 195 交接 §8 第 1 项，计划 `docs/plan-2026-12-28-b196-native-archive-extract.md`，交接 `docs/handoff-2026-12-28-fluxfile-b196-native-archive-extract.md`。**改动（工作区未提交）**：`src-tauri/src/archive/extract_selection.rs`（新增 `ExtractionPlan` / `archive_file_inner_paths` / `plan_archive_extraction`，只算不写；单测 +2）；`src-tauri/src/native_ui.rs`（`DialogPurpose::ExtractTarget`；`NavState` 增加 `archive_selected` / `pending_extract`；新回调 `on_archive_entry_select` / `on_archive_extract_to_dialog` / `on_archive_extract_same_folder` / `on_archive_extract_confirm_accept` / `on_archive_extract_confirm_cancel`；新函数 `open_archive_extract_target_dialog` / `confirm_archive_extract_target` / `plan_archive_extract` / `run_archive_extract`，解压放后台线程、结果经 `slint::invoke_from_event_loop` 回写 toast；离开归档页时清选区与待解压任务）；`src-tauri/ui/components/archive-page.slint`（顶栏「解压到…」「解压到同名文件夹」两个 `PageButton` ＋ 底部覆盖确认条 ＋ 行点击上报选区；**未新增 `TouchArea` 声明** ⇒ 本文件仍 2、全仓仍 112）；`src-tauri/ui/app-shell.slint`（2 个属性 ＋ 5 个回调 ＋ `ArchivePage` 接线）。**门禁**：`cargo test --lib archive` ⇒ `test result: ok. 80 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out`（`reports/b196-cargo-test.log`）；`npm run check` 退出码 0（`reports/b196-npm-check.log`：vitest 399 files / 4519 tests ＋ 串行 3 files / 32 tests；`SLINT_UI_OK files=51 components=41 icons=43`、`SCRIM_OK files=40 touchareas=112 shell=13 inventory=40 rail=54 rightEdge=138` ⇒ §6.12.7 inventory 本批无改动）。**打包**：`scripts\build-release.cmd cargo-build-release` 退出码 0（`Finished `release` profile [optimized] target(s) in 5m 08s`，`reports/b196-build-release.log`），exe 107,714,048 B / 2026-12-28 13:48:47 / SHA256 `1136B5A4F31EE97F4193B2DBAB1603E43D87B0AD59458083B39D9F0DC4F9F1D3`。**真机（隔离沙箱 `.superpowers/sdd/b186-accept.ps1`；客户端 1280×720 逻辑像素、DPI 168、scale 1.75；用户实例 pid 34620 全程存活）**：r0 量几何并确认顶栏两个新按钮（`b196r0-archive.png`）；r1 整包解压：「解压到…」→ 回车（预填＝归档所在目录）⇒ 目标目录写出 `payload/data/notes.txt`（26 B）＋ `payload/docs/readme.txt`（27 B），toast「解压完成 / 已解压 2 项到 …」（`b196r1-dialog.png` 标题「解压到」、预填路径整段高亮；`b196r1-toast.png`）；r2b 选区解压：单击 `extra.txt` 行 → 「解压到…」→ 回车 ⇒ 只写出 `extra.txt`（21 B，正文 `b196 selection sample`），`payload/` 未写出 ⇒ 选区确实生效（`b196r2b-toast.png` toast「已解压 1 项」）；r3b「解压到同名文件夹」⇒ 写出 `sample2/payload/data/notes.txt`、`sample2/payload/docs/readme.txt`、`sample2/extra.txt` 共 3 项；r4b 覆盖确认 → 点「取消」⇒ 确认条消失、无 toast、磁盘 mtime 未变；r5b 覆盖确认 → 点「覆盖」⇒ toast「解压完成 / 已解压 3 项到 …」。每轮均 `PROBE_EXIT=0`、`OWN_PID_GONE check=True`、`OTHER_FLUXFILE_AFTER pids=34620`、`DATA_RESTORED files=222 mismatches=0`、`ACCEPT_DONE`。**本轮坑**：① **r2 那轮沙箱进程走的是 Vue 入口而不是原生壳**（`b196r2-base.png` 是 WebView2 界面），探针打出的 `out` 进了那个 Vue 实例自己的地址栏 ⇒ 该轮作废；改用「不敲字符」的选区样本（`sample2.tar` 两个顶层条目）重跑为 r2b（原生壳，正常）。**用户实例 pid 34620 未被触碰**：探针只向自己启动的 PID 的窗口发消息。② **沙箱里不要用探针的 `type` / `utext` 动作打路径**：`b186-probe.ps1` 的 `Type-Unicode` 只是 `Type-Text` 的别名（走 WM_CHAR / WM_KEYDOWN），键位表里没有 `:` 与 `\`，绝对路径打不出来 ⇒ 验收目标目录一律用**相对路径**（相对归档所在目录解析）或预填路径。③ 归档页顶栏按钮坐标按「内容区左边距 54px ＋ 顶栏高 48px」换算：`解压到…` 中心 `x = 客户端宽 − 136`、`解压到同名文件夹` 中心 `x = 客户端宽 − 244`、覆盖确认条「取消 / 覆盖」中心 `x = 客户端宽 − 156 / 客户端宽 − 60`、行 0 命中点 `y ≈ 118`（行高 44px）。

**批次 197 证据段（原生壳归档预览的边界支持：二进制 / 空文件 / 超长截断 / GBK 四类真机截图与提示文案锁定；解码链改造 + 修掉排版崩溃；release 重建 + 隔离沙箱真机取证；门禁全绿；未提交推送）**：接批次 196 交接 §8 的「预览边界轮」，计划 `docs/plan-2026-12-28-b197-native-archive-preview-edges.md`，交接 `docs/handoff-2026-12-28-fluxfile-b197-native-archive-preview-edges.md`。**改动（工作区未提交）**：`src-tauri/src/archive/preview.rs`（整文件重写：`MAX_DISPLAY_CHARS = 8 * 1024` ＋ 新增 `MAX_DISPLAY_LINES = 500` 双上限；`looks_binary` 改为「含 `0x00` **或**除 `\t \r \n` 外的控制字符占比 > 5%」；解码链改为 UTF-8 严格 → Shift_JIS（假名预判、**不裁尾**）→ GBK → Big5 → GB18030 → Windows-1252；候选解码允许丢末尾 1–4 字节再解 ⇒ 被读取上限切在半截的 GBK 文本不再退化成乱码；`ArchivePreview` 新增 `note` 字段，截断文案由后端按实际截断原因生成；单测从 5 条扩到 11 条）；`src-tauri/src/native_ui.rs`（`open_archive_preview` 的底部提示直接用 `preview.note`，不再在界面侧硬编码上限数字）。**门禁**：`cargo test --lib archive` ⇒ `test result: ok. 85 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out`（`reports/b197-cargo-archive2.log`，退出码 0）；`npm run check` 退出码 0（`reports/b197-npm-check2.log`：vitest 399 files / 4521 tests ＋ 串行 3 files / 32 tests；`SLINT_UI_OK files=51 components=41 icons=43`、`SCRIM_OK files=40 touchareas=112 shell=13 inventory=40 rail=54 rightEdge=138` ⇒ §6.12.7 inventory 本批无改动）。**打包**：`scripts\build-release.cmd cargo-build-release` 退出码 0（`Finished `release` profile [optimized] target(s) in 5m 51s`，`reports/b197-build-release2.log`），exe 107,547,648 B / 2026-12-28 14:46:32 / SHA256 `533A8281EDA3F038882B0519B3B6CA1E6BF0DB7A79FA6CC0510892B0DF882B1B`。**真机（隔离沙箱 `.superpowers/sdd/b186-accept.ps1`；客户端 1280×720 逻辑像素、DPI 168、scale 1.75；用户实例 pid 34620 全程存活）**：p1 首帧确认原生壳（`b197p1-nav.png`：导航器列表里 `edges.tar` 743.5 KB）；p2 首次进入归档页并点到二进制 / 空文件（`b197p2-root.png` 四行 `binary.bin` / `empty.txt` / `gbk.txt` / `long.txt`；`b197p2-binary.png` 抽屉副标题 `512 B`、底部「这是二进制文件，无法预览文本内容。」；`b197p2-empty.png` 抽屉副标题 `0 B · UTF-8`、底部「这个文件是空的。」）—— **该轮在点 `long.txt` 时暴露真缺陷**：应用在 Slint 排版 64 K 字符正文时 panic（`euclid-0.22.14/src/vector.rs:698` 的 `cast().unwrap()`，`Option::unwrap()` on None），窗口随即变成 0×0，后续截图全部 `bad window size 0x0`，**该轮的超长与 GBK 两项作废**；根因是正文规模进了带 `word-wrap` 的文本控件的排版路径 ⇒ 正文上限改为 8 K 字符 ＋ 500 行双限、提示文案改由后端生成；p3 用最终包重跑，超长文本抽屉副标题含大小与编码、正文有内容、底部「内容较长，仅显示前 8192 个字符。」且窗口仍是 1280×720（不再崩），GBK 抽屉副标题含 `GBK`、正文为正确中文、底部无提示；p4 复验二进制 / 空文件两帧时抽屉底部被窗口越屏黑带裁掉（b191 已知采集伪影）⇒ p5 加长等待重跑取到完整底部提示行（「这是二进制文件，无法预览文本内容。」/「这个文件是空的。」）；p1–p5 每轮 `PROBE_EXIT=0` / `OWN_PID_GONE check=True` / `OTHER_FLUXFILE_AFTER pids=34620` / `DATA_RESTORED files=222 mismatches=0` / `ACCEPT_DONE`。
**批次 198 证据段（原生壳归档预览的分页：抽屉顶部翻页条 ＋ 后端按字符预算切页，翻页不重读归档；读取上限抬到 4 MB；release 重建 ＋ 隔离沙箱真机取证；门禁全绿；未提交推送）**：接批次 197 交接 §8 的「预览分页轮」，计划 `docs/plan-2026-12-28-b198-native-archive-preview-paging.md`，交接 `docs/handoff-2026-12-28-fluxfile-b198-native-archive-preview-paging.md`。**改动（工作区未提交）**：`src-tauri/src/archive/preview.rs`（`MAX_PREVIEW_BYTES` 512 KB → 4 MB；`MAX_DISPLAY_CHARS = 8 * 1024` / `MAX_DISPLAY_LINES = 500` 的语义由「整篇上限」改为「**一页预算**」；解码与分页拆成两层 —— `PreviewContent`（name / path / text / encoding / size / truncated / binary）负责读与解码，`ArchivePreview` 新增 `page` / `page_count` / `total_lines` / `total_chars`；新增 `read_preview_content` / `preview_archive_entry_page` / `paginate` / `split_into_pages`（字符预算先到则行中切，行预算先到则行尾切）/ `human_bytes`；单测从 11 条扩到 **14** 条）；`src-tauri/src/native_ui.rs`（`NavState` 新增 `archive_preview: Option<PreviewContent>` 缓存已解码正文；`open_archive_preview` 改成「读内容 → 存状态 → `paginate(&content, 0)` → 下发」；新增 `apply_archive_preview`（标题 / 副标题 / 正文 / 提示 / 页码 / 页数 / 页码标签一次性下发）与 `archive_preview_page_label`（单行按字符、多行按行）；新增 `on_archive_preview_page_set(int)` 回调；关闭预览 / `archive_back` / `archive_up` / 切换归档内目录都会清掉缓存）；`src-tauri/ui/components/archive-page.slint`（`PageButton` 新增 `button-enabled`，禁用时文字转 `muted-foreground`、光标转 `default`、`clicked` 里先判断再触发；抽屉顶部新增翻页条，高 36px，仅 `preview-page-count > 1` 时出现，正文 `Flickable` 随之下移）；`src-tauri/ui/app-shell.slint`（新增 `archive-preview-page` / `archive-preview-page-count` / `archive-preview-page-label` 属性与 `archive-preview-page-set(int)` 回调并接到 `ArchivePage`）。**裁决**：① 翻页条放抽屉**顶部**而非底部 —— 批次 197 实测抽屉底部的提示行会被窗口越屏的黑带裁掉，放顶部取证稳定；② 一页预算沿用批次 197 已验证的安全值（8 K 字符 / 500 行），不另起新阈值；③ 字符预算允许**行中切分**，因为批次 197 的排版崩溃（`euclid-0.22.14/src/vector.rs:698` 的 `cast().unwrap()`）正是一行超长正文触发的，只按行切会让整行进界面；④ 复用已有 `PageButton` 只加禁用态 ⇒ `.slint` 的 `TouchArea` 声明数不变（`archive-page.slint` 仍为 2、全仓仍为 112）⇒ §6.12.7 机器清单与 `scripts/verify-scrim-coverage.mjs` 本批无改动（与批次 195 / 196 同策略）。**门禁**：`cargo test --lib archive` ⇒ `test result: ok. 87 passed; 0 failed; 0 ignored; 0 measured; 2120 filtered out`（`reports/b198-cargo-archive.log`，退出码 0）；`npm run check` 退出码 0（`reports/b198-npm-check.log`：`vitest Test Files  399 passed (399)` ／ `Tests  4523 passed (4523)`；`SLINT_UI_OK files=51 components=41 icons=43`、`SCRIM_OK files=40 touchareas=112 shell=13 inventory=40 rail=54 rightEdge=138`）。**打包**：`scripts\build-release.cmd cargo-build-release` 退出码 0（`Finished `release` profile [optimized] target(s) in 7m 48s`，`reports/b198-build-release.log`），exe 107,948,032 B / 2026-12-28 16:31:43 / SHA256 `D0CC31B82AAEFBBD1627882F6A3D1F720DE3A4FC916A48443804B368C96A5DAC`。**真机（隔离沙箱 `.superpowers/sdd/b186-accept.ps1`）**：两轮夹具都在 `_acceptance/b198-archive/fixture/` 下自造 —— p1 轮用 `paged.tar`（4,299,776 B，条目 `binary.bin` / `empty.txt` / `gbk.txt` / `huge.txt` / `paged.txt` / `wide.txt`；`paged.txt` 为 1200 行 × 每行 18 字符 ⇒ **字符预算**先到 ⇒ 实测 455 行/页 ⇒ 3 页），p2 轮用 `lines.tar`（4,096 B，只含 `lines.txt` = 1200 行 × 每行 1 字符 ⇒ **行预算**先到 ⇒ 500 / 500 / 200 行 ⇒ 3 页）；p1 / p2 两轮退出码分别为 0 / 0；`OWN_PID_GONE check=True` / `OTHER_FLUXFILE_AFTER pids=34620` / `DATA_RESTORED files=222 mismatches=0`；`MEASURE dpi=168 scale=1.75 client_phys=2240x1260 client_log=1280x720 offset=0,0`；页面顺序实测：抽屉顶部翻页条在客户端逻辑坐标「上一页」`(692,162)`、「下一页」`(1228,162)`、页码标签居中 `(960,162)`，归档列表 6 行行首 y = 118 / 162 / 206 / 250 / 294 / 338（行高 44px）。**已知采集坑（沿用批次 197）**：抽屉的「关闭」按钮在客户端 y ≈ 106–138，而「下一页」在 y ≈ 148–176，两者 x 都是 1228，点错一档就会点空 —— 本轮按 y 精确定位避开了。**未闭合**：`.rar` 仍只后缀匹配与单测、未真机；损坏 / 加密 / 空归档的错误分支未真机；归档内条目的重命名 / 删除写操作未做。
**批次 199 证据段**（归档格式与错误边界的真机覆盖 —— 以取证为主，暴露出的缺陷当场修掉）：**夹具**（全部自造于 `_acceptance/b199-archive/fixture/`）：`sample.zip` 52,522 B（`readme.txt` / `docs/guide.txt`（1200 行）/ `资料/说明.txt`（**GBK 字节条目名**，故意不置 UTF-8 标志位）/ `empty.txt` / `blob.bin`）、`broken.zip` 28,887 B（截断 55%）、`empty.zip` 0 B、`emptyok.zip` 22 B（合法但 0 条目）、`locked.zip` 261 B（7-Zip `a -tzip -p… -mem=AES256` 强加密）、`bundle.rar` 137 B（由 `src-tauri/src/archive/formats.rs` 的 `emit_rar_fixture_for_acceptance` 忽略用例落盘，`7z l` 交叉验证列出 `docs\readme.txt` ＋ `root.txt`）。**真机轮次**（隔离沙箱 `.superpowers/sdd/b186-accept.ps1`，每轮独占一个夹具目录 ⇒ 文件浏览器行号恒为 182）：r1 轮（`.zip` 全链路）根目录列出 GBK 中文名 `资料` ⇒ `archive::encoding::detect_zip_entry_encoding` 真机通过；`docs/guide.txt` 预览翻页取到「第 1/4 页 · 共 1200 行」；r1b 轮取到二进制与空文件两则提示逐字锁定；r2 轮（`.rar`）列表与预览均通；r4 轮（合法空归档）空态文案逐字锁定；r5 / r6 / r7 轮（损坏 / 0 字节 / AES-256 加密 zip）**暴露缺陷**：错误 toast 标题已是中文「无法打开归档」，但描述直接透出后端英文原文（如 `Failed to read archive: invalid Zip archive: Could not n…`）⇒ 违反仓库章程 §1「应用界面文案必须是简体中文」。**修复**：在原生壳层 `src-tauri/src/native_ui.rs` 新增 `fn archive_error_message(raw: &str) -> String`（逐条后端英文句映射到中文；原始英文改为 `eprintln!` 记日志、不上屏），并加单测 `archive_error_message_speaks_chinese_for_every_known_backend_sentence`（12 条已知后端句逐条断言「不含 ASCII 字母」＋ 4 条逐字断言 ＋ 兜底断言）。**复验**（新 exe）：r5b / r6b / r7b 三轮重跑，三则描述逐字为「这个归档文件无法读取，可能已损坏或不是受支持的格式。」（损坏 ＋ 0 字节）与「这个归档条目已加密，需要密码才能读取。」（AES-256），英文不再上屏。**门禁**：`cargo test --lib archive` 退出码 0（`reports/b199-cargo-archive.log`：`test result: ok. 88 passed; 0 failed; 1 ignored`——1 个忽略项即本批新增的落盘用例）；`npm run check` 退出码 0（`reports/b199-npm-check.log`：`vitest Test Files  399 passed (399)` ／ `Tests  4525 passed (4525)`；`SLINT_UI_OK files=51 components=41 icons=43`、`SCRIM_OK files=40 touchareas=112 shell=13 inventory=40 rail=54 rightEdge=138`——遮罩声明数不变，§6.12.7 清单不动）；**打包**：`scripts\build-release.cmd cargo-build-release` 退出码 0（`Finished release profile [optimized] target(s) in 6m 10s`，`reports/b199-build-release.log`），exe 107,929,600 B / 2026-12-28 17:43:29 / SHA256 `C1DFF75BF773077F62D8AC54AFE201D1584C17CE0A13DF6B5385901F18496953`。**未闭合**：预览正文 > 4 MB 的截断提示本批不做（4 MB 正文有 Slint 排版崩溃史）；归档内条目的重命名 / 删除写操作仍不做。

**批次 200 证据段**（归档**解压写操作**在 `.zip` 与 `.rar` 上的真机覆盖 —— 批次 196 只覆盖 `.7z` / `.tar`，最常见的 `.zip` 与 `.rar` 从未真机解压过）：**夹具**（全部自造于 `_acceptance/b200-archive/fixture-src/`）：`sample.zip` 978 B（`payload/data/notes.txt` 116 B、`payload/data/extra.bin` 256 B、`top.txt` 60 B，node 手写 stored zip）、`bundle.rar` 137 B（批次 199 由 Rust 忽略用例落盘）、`unsafe.zip` 146 B（node 手写 zip，条目名 `a:b.txt`；用于查明「条目名非法时归档页显示什么」，见本段末尾）。**真机轮次**（隔离沙箱 `.superpowers/sdd/b186-accept.ps1`，每轮独占一个夹具目录 ⇒ 归档在文件浏览器里恒为第 1 行 y=182；只有 r6 第二轮因为夹具目录里已经多了同名子文件夹而按「文件夹优先」排序、归档行下移到 y=226）：r1 轮（`.zip` 整包解压到「解压到…」的默认目标＝归档所在目录）盘上得到 `payload\data\extra.bin`（256 B，SHA256 前 16 位 `E330D0E66C3B31B5`）、`payload\data\notes.txt`（116 B，SHA256 前 16 位 `0274682B17AFB4F3`）、`top.txt`（60 B，SHA256 前 16 位 `46408B67E58BC717`） ⇒ **3 项整包解压成立**；r2 轮（`.zip` 选区解压：单击行 `payload` 目录选中后走「解压到…」）盘上只有 `payload\data\extra.bin`（256 B，SHA256 前 16 位 `E330D0E66C3B31B5`）、`payload\data\notes.txt`（116 B，SHA256 前 16 位 `0274682B17AFB4F3`） ⇒ **选区只解 2 项、`top.txt` 未被解出**，选区语义成立；r3 轮（`.zip` 解压到同名文件夹）盘上得到 `sample\payload\data\extra.bin`（256 B，SHA256 前 16 位 `E330D0E66C3B31B5`）、`sample\payload\data\notes.txt`（116 B，SHA256 前 16 位 `0274682B17AFB4F3`）、`sample\top.txt`（60 B，SHA256 前 16 位 `46408B67E58BC717`） ⇒ 同名文件夹成立；r4 轮（`.rar` 整包解压）盘上得到 `docs\readme.txt`（48 B，SHA256 前 16 位 `4238D5BFD4AF4AC1`）、`root.txt`（6 B，SHA256 前 16 位 `B47C4C5F82A3B469`） ⇒ **`.rar` 写链路成立**；r5 轮（`.rar` 解压到同名文件夹）盘上得到 `bundle\docs\readme.txt`（48 B，SHA256 前 16 位 `4238D5BFD4AF4AC1`）、`bundle\root.txt`（6 B，SHA256 前 16 位 `B47C4C5F82A3B469`）；r6 轮（覆盖确认条）分两次探针运行：第一次解压到同名文件夹，第二次在同一个夹具目录里再打开同一个归档、再点「解压到同名文件夹」⇒ 页底出现覆盖确认条（`b200r6-run2-confirm.png` 文案逐字「目标文件夹已有 3 个同名文件，覆盖它们？」，`b200r6-run2-confirmbtn.png` 是「取消 / 覆盖」两键），点「取消」后确认条消失（`b200r6-run2-cancel.png` 为空白）且盘上文件集合、字节数、SHA256、修改时间与第一次解压**逐字一致**（两次探针运行相隔数分钟 ⇒ 若发生覆盖重写，修改时间必然前移）⇒ **取消 ⇒ 零写入**；r7 轮（失败分支）在目标目录里放一个与归档内文件夹同名的**普通文件** `payload` ⇒ 解压时建不出那个目录、后端拒绝 ⇒ toast 逐字「解压失败」＋「目标文件夹无法创建，请检查路径或权限。」，盘上落盘 `payload`（7 B，SHA256 前 16 位 `1A48940A9383BE19`） ⇒ **失败发生在写盘之前**。**缺陷与修复**：本批暴露「解压失败 toast 的描述直接透出后端英文原句」（`extract_selection.rs` 的 `Archive file not found:` / `Invalid archive path:` / `Unsafe archive entry path:` / `Failed to create destination:` / `Failed to create folder:` / `Failed to write …:` / `Archive entry was truncated while reading:`），违反仓库章程 §1「应用界面文案必须是简体中文」⇒ 在原生壳层 `src-tauri/src/native_ui.rs` 新增 `fn archive_extract_error_message(raw: &str) -> String`（逐句映射成中文）与常量 `ARCHIVE_ERROR_FALLBACK`（「归档操作失败。」），并把 `plan_archive_extract` / `plan_archive_extraction` / `run_archive_extract` 三处改为「原文进 `eprintln!("[extract] …")` 日志、映射后上屏」；新增单测 `archive_extract_error_message_speaks_chinese_for_every_known_backend_sentence`（13 条已知后端句逐条断言「不含 ASCII 字母」＋ 5 条逐字断言 ＋ 兜底断言）。**门禁**：`cargo test --lib archive` 退出码 0（`reports/b200-cargo-archive.log`：`test result: ok. 89 passed; 0 failed; 1 ignored`——1 条净增即本批新增的单测）；`npm run check` 退出码 0（`reports/b200-npm-check.log`：`vitest Test Files  399 passed (399)` ／ `Tests  4527 passed (4527)`；`SLINT_UI_OK files=51 components=41 icons=43`、`SCRIM_OK files=40 touchareas=112 shell=13 inventory=40 rail=54 rightEdge=138`——遮罩声明数不变，§6.12.7 清单不动）；**打包**：`scripts\build-release.cmd cargo-build-release` 退出码 0（`Finished release profile [optimized] target(s) in 5m 42s`，`reports/b200-build-release.log`），exe 107,895,808 B / 2026-12-28 18:08:00 / SHA256 `A49D546C86CAB7CB0196EE376CC75F3A155B1AFE94709CAB01F422C18AFD1635`。**顺带查明（本批不改）**：条目名带冒号的 zip（`a:b.txt`，Windows 非法字符）在归档页被过滤成空页（逐字「这个归档文件夹是空的」），点「解压到…」会报「解压完成 · 已解压 0 项到 …」⇒ 这类条目被静默丢弃；这属产品取舍，本批不动，记为待办。**未闭合**：预览正文 > 4 MB 的截断提示本批不做（4 MB 正文有 Slint 排版崩溃史）；归档内条目的重命名 / 删除 / 拖出写操作仍不做。

**批次 201 证据段**（加密归档的「密码输入 → 解密 → 预览 / 解压写盘」闭环：AES-256 加密 zip 四轮真机 r1–r4；新增窗口层组件 `archive-password-dialog.slint`；release 重建 ＋ 隔离沙箱真机取证；门禁全绿；未提交推送）：① **计划与交接**：`docs/plan-2026-12-28-b201-native-archive-password.md`、`docs/handoff-2026-12-28-fluxfile-b201-native-archive-password.md`。② **改动（工作区未提交）**：后端 `src-tauri/src/archive/browse.rs`（`collect_zip_entries` 与 `read_zip_entry` 枚举改 `by_index_raw` ⇒ AES zip 无需密码即可列目录；`read_zip_entry` 用 `by_index_decrypt`、7z 用 `Password::from(text)`、rar 用 `RarArchive::open_with_password`；新增 `__ARCHIVE_PASSWORD_REQUIRED__` 与 `__ARCHIVE_WRONG_PASSWORD__` 两个密码错误标记；新增 `read_archive_entry_bytes_with_password` / `read_archive_dir_with_password` / `collect_archive_descendants_with_password` / `stat_archive_entry_with_password`，旧函数保留为 `None` 包装；新增单测 `encrypted_zip_lists_without_password_and_reads_with_the_right_one` 与落盘用例 `emit_aes_zip_fixture_when_env_is_set`）、`src-tauri/src/archive/extract_selection.rs`（整包 / 选区 / 解压计划三条链带密码）、`src-tauri/src/archive/preview.rs`（`read_preview_content_with_password`）；原生壳 `src-tauri/src/native_ui.rs`（`NavState.archive_password` 与 `PendingPassword { OpenArchive, Preview, Extract }`；`archive_password_error_kind` 区分「需要密码 / 密码错误」；`prompt_archive_password` / `confirm_archive_password` 驱动对话框，打开归档 / 预览条目 / 解压三条路径遇密码错误时弹框，错密码 ⇒ 错误行「密码不正确，请重新输入。」＋清空输入＋对话框不关，正确密码写回内存缓存继续原动作；归档返回 / 根目录 / 关闭时清空密码并隐藏对话框；新增单测 `archive_password_errors_are_classified_and_speak_chinese`）与界面 `src-tauri/ui/components/archive-password-dialog.slint`（512×224 窗口层浮层、整窗遮罩、掩码输入 `InputType.password`、`FocusScope` 收 Escape ⇒ 取消、`TextInput.accepted` ⇒ 确认、5 个 `TouchArea`）＋ `src-tauri/ui/app-shell.slint` 挂载与属性 / 回调透传。③ **夹具**（`_acceptance/b201-archive/fixture-src/`）：`locked.zip` 444 B（SHA256 `B96C3F0B0F6C2081E909CC1740F579CD9B5119FF0E0FE93111567737A43B1E1E`；AES-256；密码 `fluxfile201`；条目 `docs/readme.txt` 21 B（`encrypted readme 201\n`）与 `top.txt` 15 B（`top secret 201\n`）），由 `browse.rs` 单测 `emit_aes_zip_fixture_when_env_is_set` 经环境变量 `SFM_AES_ZIP_FIXTURE_OUT` / `SFM_AES_ZIP_FIXTURE_PASSWORD` 落盘（7-Zip CLI 被本机沙箱策略以「zip -m 会删源文件」误拦 ⇒ 沿用仓库 `SFM_RAR_FIXTURE_OUT` 的 Rust 用例落盘惯例）。④ **真机**（隔离沙箱 `.superpowers/sdd/b186-accept.ps1`，客户端逻辑 1280×720、scale 1.75；用户正在运行的实例 pid 34620 全程未被触碰）：r1 打开 `locked.zip` ⇒ 归档页无密码列出 `docs`（1 项）与 `top.txt`（15 B）⇒ 双击 `top.txt` 弹密码对话框，标题「输入密码」、说明「这个归档条目已加密，需要密码才能预览。」（`b201r1-run1-pw.png` 60,269 B），盘上仅 `locked.zip`；r2 键入错误密码 `wrongpass` ⇒ 错误行「密码不正确，请重新输入。」、输入框清空且焦点回输入框、对话框保持打开（`b201r2-run1-wrong.png` 65,565 B）⇒ 点「取消」对话框消失回归档页（`b201r2-run1-cancel.png` 43,978 B）、零写入（树仅 `locked.zip` 444 B / `B96C3F0B0F6C2081`）；r3 键入正确密码 `fluxfile201` ⇒ 对话框关闭、抽屉显示 `top.txt`「15 B · UTF-8」正文 `top secret 201`（`b201r3-run1-preview.png` 54,602 B）⇒ 点「解压到同名文件夹」⇒ 复用内存密码，success toast「解压完成 · 已解压 2 项到 …」（`b201r3-run1-toast.png` 17,889 B），盘上落盘 `locked\docs\readme.txt` 21 B / `AB4381A6C856D740` 与 `locked\top.txt` 15 B / `8FF8D8D97CE5379C`，与夹具源逐字一致；r4 直接点「解压到同名文件夹」⇒ 弹密码对话框，说明「这个归档已加密，需要密码才能解压。」（`b201r4-run1-pwextract.png` 60,782 B）⇒ 键入错误密码 `badpass` ⇒ 错误行（`b201r4-run1-wrong.png` 64,377 B）⇒ 键入正确密码 `fluxfile201` ⇒ 解压成功 toast ＋ 盘上同一棵树（`b201r4-run1-toast.png` 17,047 B）；各轮 `PROBE_EXIT=0`、`OWN_PID_GONE check=True`、`OTHER_FLUXFILE_AFTER pids=34620`、`DATA_RESTORED files=222 mismatches=0`、`ACCEPT_DONE`。⑤ **门禁与产物**：`cargo test --lib archive` ⇒ `test result: ok. 92 passed; 0 failed; 1 ignored; 0 measured; 2120 filtered out`（`reports/b201-cargo-archive2.log`；比批次 200 的 89 多 3 条：`browse.rs` 2 条（`encrypted_zip_lists_without_password_and_reads_with_the_right_one`、`emit_aes_zip_fixture_when_env_is_set`）＋ `native_ui.rs` 1 条（`archive_password_errors_are_classified_and_speak_chinese`，名字含 archive 被同一过滤器命中））；`npm run check` 退出码 0（`reports/b201-npm-check.log`；vitest `Test Files 399 passed (399)` ／ `Tests 4529 passed (4529)`；`SLINT_UI_OK files=52 components=41 icons=43`、`SCRIM_OK files=41 touchareas=117 shell=13 inventory=41 rail=54 rightEdge=138` ⇒ 新组件 5 个 `TouchArea`，两份门禁自测基线已同步）；`scripts/build-release.cmd cargo-build-release` 退出码 0（`Finished release profile [optimized] target(s) in 6m 46s`，`reports/b201-build-release.log` ＋ `reports/b201-build-release-exit.txt`），exe 108,007,936 B / 2026-12-28 19:22:38 / SHA256 `99611A5D5AD6EC3C353EBB1E2820FB165DFCAD420F08E3E87C7A42FAB1F43823`；收口复核 `reports/b201-verify-close.txt`。⑥ **未闭合**：7z / rar 的加密头与加密条目只接通代码路径，无加密样本单测、无真机轮；zip 传统 ZipCrypto 加密条目未真机；「解压到…」（自定义目标目录）路径的密码对话框只见代码、真机只走「解压到同名文件夹」；密码不落盘、不跨归档会话记忆；归档内重命名 / 删除写操作、预览正文 > 4 MB 截断提示仍不做。

**批次 202 证据段**（加密归档密码链剩余格式与路径补齐：7z 加密头 / 7z 加密条目 / rar5 成员加密 / zip 传统 ZipCrypto 四类夹具 ＋「解压到…」自定义目标目录路径；六轮真机 r1–r6；release 重建 ＋ 隔离沙箱真机取证；门禁全绿；未提交推送）：① **计划与交接**：`docs/plan-2026-12-28-b202-native-archive-password-formats.md`、`docs/handoff-2026-12-28-fluxfile-b202-native-archive-password-formats.md`。② **改动（工作区未提交，只动后端测试夹具与错误映射，未改 Slint / 前端）**：`src-tauri/src/archive/formats.rs` 新增夹具构造器 `build_zipcrypto_zip_fixture`（`zip` 8.6 的 `FileOptionsExt::with_deprecated_encryption` ＋ `ZipWriter`）、`build_7z_encrypted_fixture`（`sevenz-rust2` 的 `ArchiveWriter` ＋ `AesEncoderOptions`，`encrypt_header` 开关）、`build_rar5_encrypted_fixture`（成员加密：FILE_ENCRYPTION extra，`enc_flags` 只置 `0x0001`、`kdf_count=8`、固定 salt `[0x5A;16]` / iv `[0xC3;16]`、明文 16 字节整数倍，复用 `unrar-rs` 公开 crypto 与 `test_support::encrypt_aes256_cbc`）以及 env 驱动落盘用例 `emit_b202_encrypted_fixtures_when_env_is_set`（`SFM_B202_FIXTURE_PASSWORD` 默认 `fluxfile202`；`SFM_ZIPCRYPTO_FIXTURE_OUT` / `SFM_SEVENZ_HEADER_FIXTURE_OUT` / `SFM_SEVENZ_DATA_FIXTURE_OUT` / `SFM_RAR_ENCRYPTED_FIXTURE_OUT`）；`src-tauri/src/archive/browse.rs` 的 `sevenz_password_marker` 给 `Other` 分支补映射：已有密码且文本含 `failed to skip 7z entry` 或 `failed to read archive entry` ⇒ `__ARCHIVE_WRONG_PASSWORD__`；新增 4 条后端单测（`zipcrypto_zip_lists_without_password_and_reads_with_the_right_one`、`encrypted_header_sevenz_requires_password_to_list_and_reads_with_the_right_one`、`encrypted_data_sevenz_lists_without_password_and_reads_with_the_right_one`、`encrypted_member_rar_lists_without_password_and_reads_with_the_right_one`）。③ **夹具**（`_acceptance/b202-archive/fixture-src/`，统一密码 `fluxfile202`）：`zipcrypto.zip` 317 B（SHA256 `F02683A3102B89ACCC52F27A28FBD418DDC92719230D85AA719F4A8AF339A747`；ZipCrypto 加密条目，`top.txt` 18 B 正文 `zipcrypto top 202`，`docs/readme.txt`）；`sevenz-header.7z` 326 B（`DB9B2E3943651D8327F4CC137A8F73B90BC3440C59361DA6916BA06DFF9BDB15`；加密封包头，`top.txt` 22 B 正文 `sevenz header top 202`，`docs/readme.txt`）；`sevenz-data.7z` 273 B（`F617669E205A1722AF1896D04411066F1C7AD9A25E7A70733D470FF60B0458BF`；明文头 ＋ 加密数据，`top.txt` 20 B 正文 `sevenz data top 202`，`docs/readme.txt`）；`rar-encrypted.rar` 230 B（`53DAF9C43CB979683F18164B0C7C92903179B22A84A65B2A4ECD69559806DA62`；成员加密，`top.txt` 16 B 正文 `rar5 top 202 ok`，`docs/readme.txt` 32 B 正文 `rar5 encrypted readme 202 lines`）。④ **验证**：`cargo test --lib archive` 退出码 0，`test result: ok. 97 passed; 0 failed; 1 ignored; 0 measured; 2120 filtered out`（`reports/b202-cargo-test.log`；b201 是 92 ⇒ 本批 +5 条）；夹具落盘 `reports/b202-fixtures.log`（1 passed）；`npm run check` 退出码 0（`reports/b202-npm-check.log` 21,062 B：vitest `Test Files 399 passed (399)` / `Tests 4531 passed (4531)` ＋ 串行 `Test Files 3 passed (3)` / `Tests 32 passed (32)`；`SLINT_UI_OK files=52 components=41 icons=43`、`SCRIM_OK files=41 touchareas=117 shell=13 inventory=41 rail=54 rightEdge=138`，与 b201 基线一致）；`scripts\build-release.cmd cargo-build-release` 退出码 0（`Finished release profile [optimized] target(s) in 5m 51s`，`reports/b202-build-release.log` ＋ `reports/b202-build-release-exit.txt`），exe 108,007,936 B / 2026-12-28 20:56:29 / SHA256 `C3D25EEE8CA42BA2F6C24090C30AD7C42D537FBF539C8B63132E8F6829F2DFBE`；隔离沙箱真机六轮（`_acceptance/b202-archive/b202r1` … `b202r6/`，runner `.superpowers/sdd/b202-rounds.ps1`，每轮 `PROBE_EXIT=0`、`OWN_PID_GONE pid=… check=True`、`OTHER_FLUXFILE_AFTER pids=34620`、`DATA_RESTORED files=222 mismatches=0`、`ACCEPT_DONE`）：r1 `sevenz-header.7z` 双击即弹密码框「输入密码 / 这个归档已加密，需要密码才能打开。」（`b202r1-run1-pw.png`），错密码 `wrongpass` ⇒ 错误行「密码不正确，请重新输入。」＋输入框清空＋框保持（`b202r1-run1-wrong.png`），点「取消」⇒ 对话框关闭回归档页且未进入归档（`b202r1-run1-cancel.png`；app stderr `archive open needs password: __ARCHIVE_PASSWORD_REQUIRED__` / `archive password retry failed: __ARCHIVE_WRONG_PASSWORD__`）；r2 正确密码 `fluxfile202` ⇒ 列出 `docs`（1 项）与 `top.txt` 22 B（`b202r2-run1-listing.png`），双击 `top.txt` 复用内存密码直接预览「22 B · UTF-8」正文 `sevenz header top 202`（`b202r2-run1-preview.png`）；r3 `sevenz-data.7z` 无密码即可列出（`b202r3-run1-archive.png`），双击 `top.txt` ⇒ 密码框「输入密码 / 这个归档条目已加密，需要密码才能预览。」（`b202r3-run1-pw.png`），错密码被拒（`b202r3-run1-wrong.png`），正确密码 ⇒ 预览「20 B · UTF-8」正文 `sevenz data top 202`（`b202r3-run1-preview.png`）；r4 `rar-encrypted.rar` 同一链路：无密码列表（`b202r4-run1-archive.png`）→ 预览密码框（`b202r4-run1-pw.png`）→ 错密码（`b202r4-run1-wrong.png`）→ 预览「16 B · UTF-8」正文 `rar5 top 202 ok`（`b202r4-run1-preview.png`）；r5 `zipcrypto.zip` 同一链路：无密码列表 → 预览密码框 → 错密码 → 正确密码 ⇒ 预览「18 B · UTF-8」正文 `zipcrypto top 202`（`b202r5-run1-preview.png`）；r6 `rar-encrypted.rar` ＋ 夹具目录预建 `out202` 子目录（归档行按「文件夹优先」下移到 `(330,226)`）：点「解压到…」`(1144,72)` ⇒ 路径对话框（`b202r6-run1-dialog.png`）→ 全选键入 `out202`（`b202r6-run1-dialogtyped.png`）→ 确认 `(828,432)` ⇒ 密码框「输入密码 / 这个归档已加密，需要密码才能解压。」（`b202r6-run1-extractpw.png`）→ 错密码 `badpass` ⇒ 错误行（`b202r6-run1-wrong.png`）→ 正确密码 `fluxfile202` ⇒ toast「解压完成 / 已解压 2 项到 F:/soft/00selfmade/FluxFile/_accept…」（`b202r6-run1-win-toast.png`，裁剪 `b202r6-run1-toast.png`）＋盘上落盘 `out202\docs\readme.txt` 32 B / SHA256 前 16 位 `BF4B236F0351C644`、`out202\top.txt` 16 B / `8CCB982CB00765A7`（`b202r6/fixture-tree.txt`，与夹具源逐字一致）。⑤ **未闭合**：加密 7z 的**解压写盘**只走了后端单测、没有单独真机轮（真机解压写盘只验了 rar 加密样本 r6）；密码落盘 / 跨归档会话记忆仍不做；归档内重命名 / 删除、拖出、预览 > 4 MB 截断提示仍不做。⑥ **未提交 / 未 push / 未升版 / 未打 tag / 未发版**。⑦ **下一步**：归档内条目的重命名 / 删除（写回归档本体）或预览正文 > 4 MB 截断提示，或按用户授权把 b192–b202 工作区改动收口提交 / 推送。

**批次 203 证据段**（加密归档解压写盘的真机闭环：7z 加密头 / 7z 加密条目 / rar5 成员加密 / zip 传统 ZipCrypto 四类自造夹具的解压写盘真机轮 ＋「解压到…」绝对路径目标目录与不存在目录校验提示；五轮真机 r1–r5；复用 b202 release 打包产物；隔离沙箱真机取证；门禁全绿；未提交推送）：① **计划与交接**：`docs/plan-2026-12-28-b203-archive-extract-disk.md`、`docs/handoff-2026-12-28-fluxfile-b203-native-archive-extract-disk.md`。② **改动（工作区未提交，只动后端测试与探针，未改产品代码、未改 Slint / 前端）**：`src-tauri/src/archive/extract_selection.rs` tests 段新增 helper `assert_password_extraction` ＋ 4 条单测（`extracts_zipcrypto_archive_with_password` / `extracts_sevenz_encrypted_header_archive_with_password` / `extracts_sevenz_encrypted_data_archive_with_password` / `extracts_rar5_encrypted_member_archive_with_password`，统一密码 `fluxfile202`）；`.superpowers/sdd/b186-probe.ps1`（`Type-Text` 修掉 `$vkMap` 键类型不匹配并用 `WM_KEYDOWN`→`WM_CHAR`→`WM_KEYUP` 连投；`Get-KeyCode` 新增 `end` / `home`）；`.superpowers/sdd/b203-rounds.ps1` 五轮 runner。③ **夹具**（`_acceptance/b203-archive/fixture-src/`，与 b202 同源同密码）：`rar-encrypted.rar` 230 B `53DAF9C43CB97968`、`sevenz-data.7z` 273 B `F617669E205A1722`、`sevenz-header.7z` 326 B `DB9B2E3943651D83`、`zipcrypto.zip` 317 B `F02683A3102B89AC`（SHA256 前 16 位）。④ **单测**：`reports/b203-cargo-test.log` `101 passed; 0 failed; 1 ignored; 2120 filtered out`（b202 97 ⇒ +4）。⑤ **release 产物**：复用 b202 的 `src-tauri/target/release/fluxfile.exe` 108,007,936 B / 2026-12-28 20:56:29 / SHA256 `C3D25EEE8CA42BA2F6C24090C30AD7C42D537FBF539C8B63132E8F6829F2DFBE`（b203 未改产品代码）。⑥ **真机五轮**（`reports/b203-rounds.log` `B203_ROUNDS_DONE` / `ROUNDS_EXIT=0` 与 `reports/b203-r3-retry3.log`，每轮 `PROBE_EXIT=0` / `OWN_PID_GONE check=True` / `OTHER_FLUXFILE_AFTER pids=34620` / `DATA_RESTORED files=222 mismatches=0`）：**r1** 7z 加密头整包同名文件夹 → 无二次密码框直接解压，落盘 `sevenz-header\docs\readme.txt` 25 B `9F4A9038CB415398` / `sevenz-header\top.txt` 22 B `7E1090FCC55E1C8B`，toast「解压完成 · 已解压 2 项」；**r2** 7z 加密条目 → 错密码 `wrongpass` 被拒（`b203r2-run1-wrong.png`）→ `fluxfile202` 后落盘 `sevenz-data\docs\readme.txt` 23 B `EDF979D99C297A18` / `sevenz-data\top.txt` 20 B `08BD798913CFB3A8`；**r3** rar5 成员加密选区 `docs` → 「解压到…」绝对路径目标 `F:/soft/.../b203r3/fixture/../../abs-out`（保留预填绝对路径按 End 后追加 `/../../abs-out`）→ 错密码被拒 → `fluxfile202` → toast「解压完成 · 已解压 1 项到 F:/soft/.../abs-out」＋盘落 `abs-out\docs\readme.txt` 32 B `BF4B236F0351C644`（`b203r3/fixture-tree.txt` 3 行，仅 `docs\readme.txt`，无 `top.txt`）；**r4** zipcrypto 整包同名文件夹 → 落盘 `zipcrypto\docs\readme.txt` 21 B `5CD5447B515E6229` / `zipcrypto\top.txt` 18 B `E187B2808FAA90D3`（`b203r4-run1-wrong.png` 错密码错误行）；**r5** 7z 加密头含预建 `out203/` → 「解压到…」先填不存在目录 `missing203` → error toast「解压失败 / 目标文件夹不存在」＋路径对话框保持（`b203r5-run1-missing.png`）→ 改填 `out203` 缓存密码直接解压 → 落盘 `out203\docs\readme.txt` 25 B `9F4A9038CB415398` / `out203\top.txt` 22 B `7E1090FCC55E1C8B`。⑦ **未闭合**：归档内重命名 / 删除、拖出、预览 > 4 MB 截断提示仍不做；密码落盘 / 跨归档会话记忆仍不做；绝对路径输入走「保留预填盘符前缀 + 追加无 Shift 相对段」，探针仍无法逐字打出带 `:` 的整段绝对路径（winit 无 Shift 布局转换把 `:` 落成 `;`）。⑧ **未提交 / 未 push / 未升版 / 未打 tag / 未发版**。⑨ **下一步**：按用户授权把 b192–b203 工作区改动收口提交 / 推送，或做归档内写操作 / 预览截断提示。

**批次 204 证据段**（归档内条目重命名 / 删除，写回归档本体：新增后端模块 `src-tauri/src/archive/write.rs`（`rename_archive_entry` / `delete_archive_entry`；zip 逐条 `by_index_raw` + `raw_copy_file_rename` 原样搬运，tar / tar.gz / tar.bz2 / tar.xz 走 `TarSink` 重写，同目录 `.fluxfile-write-<pid>-<nanos>.tmp` 临时文件 + `fs::rename` 原子替换；加密 zip / 7z / rar / 单文件压缩以中文错误拒绝且归档不动）；`archive-page.slint` 顶栏新增「重命名」「删除」两按钮（`selected-index >= 0` 才可用），徽标「只读」改「归档」；`app-shell.slint` 新增 `archive-delete-open` 等属性与 `RemoteDeleteConfirm` 实例「删除归档条目」；`native_ui.rs` 的 `LocalNameOperation::ArchiveRename` 复用 `RemoteNameDialog` 改名，成功 toast「已重命名」/「已删除」并重载列表；`cargo test archive` `reports/b204-cargo-test.log` `109 passed / 0 failed / 1 ignored / 2120 filtered out`（b203 101 ⇒ +8）；release 重建 `src-tauri/target/release/fluxfile.exe` 108,106,240 B / 2026-12-28 22:13:16 / SHA256 `5733EF41F4E52102266F398C4F459F8EE97F11615F4797966717487E50E118A0`（`reports/b204-build-release.log` 19,259 B，`Finished release profile [optimized] target(s) in 5m 17s`）；`npm run check` `CHECK_EXIT=0`（`reports/b204-npm-check.log` 21,066 B；vitest 并发 399 文件 / 4535 测试、串行 3 文件 / 32 测试全过；`SLINT_UI_OK files=52 components=41 icons=43`、`SCRIM_OK files=41 touchareas=117 shell=13 inventory=41 rail=54 rightEdge=138`）；真机四轮 `.superpowers/sdd/b204-rounds.ps1`（每轮 `PROBE_EXIT=0` / `OWN_PID_GONE check=True` / `OTHER_FLUXFILE_AFTER pids=34620` / `DATA_RESTORED files=222 mismatches=0`）：r1 `sample.zip` 选中 `notes.txt` → 「重命名」→ 填 `notes-new.txt` → 列表刷新 + toast「已重命名」（`b204r1-run1-renamed.png`）→ 再选中「删除」→ 确认框「确定要删除「notes-new.txt」吗？删除后无法恢复。」（`b204r1-run1-delete-confirm.png`）→ 确认 → toast「已删除」「notes-new.txt」（`b204r1-run1-toast.png`），归档本体条目只剩 `docs/nested/inner.txt` / `docs/readme.txt` / `top.txt`（`_acceptance/b204-archive/b204r1/fixture-entries.txt`，371 B `05C62FF914F83FE8`）；r2 空名被拒「名称不能为空。」（`b204r2-run1-empty-name.png`）、与目录同名冲突被拒「这个文件夹中已存在同名条目。」（`b204r2-run1-conflict-name.png`）且对话框保持、Escape 关框（`b204r2-run1-closed-name.png`）与删除确认 Escape 取消后归档原样（477 B `309B33A74AA23258`，`notes.txt` 仍在，`b204r2-run1-delete-cancelled.png`）；r3 `sample.tar` 改名 `notes.txt`→`notes2.txt` 并删除目录 `docs` 后条目只剩 `notes2.txt` / `top.txt`（3072 B `4B671EADA6BE7676`，`b204r3-run1-tar-deleted.png`）；r4 加密 7z（密码 `fluxfile202`）对 `top.txt` 改名被拒「暂不支持修改此格式的归档（仅支持 zip、tar、tar.gz、tar.bz2、tar.xz）。」（`b204r4-run1-unsupported.png`）且归档未变（326 B `DB9B2E3943651D83`））

**批次 205 证据段**（归档内新建目录 + 名称对话框错误行换行：`src-tauri/src/archive/write.rs` 新增 `EntryChange::CreateDirectory`、`create_directory_in_archive`、`normalize_parent_path`、`has_folder_conflict`（大小写不敏感，且覆盖只以子项隐式存在的目录），zip 与 tar 四后缀（`tar` / `tar.gz` / `tar.bz2` / `tar.xz`）写回新建目录条目，同名冲突 / 非法名 / 加密 zip / 7z / rar 以中文错误拒绝且归档不动；`ARCHIVE_WRITE_UNSUPPORTED` 文案改为「暂不支持修改此格式的归档，仅支持 zip / tar / tar.gz / tar.bz2 / tar.xz 这几种格式。」（旧文案里与 ASCII 相邻的全角 `、` 与尾部 `）` 在本机 Windows 的 Slint 1.16.1 字体回退下占位但不绘制，改成 ` / ` 分隔与中文句末后完整可见）；`src-tauri/ui/components/archive-page.slint` 顶栏新增「新建目录」按钮（`x: parent.width - 532px`、宽 80px，归档名 / 内部路径宽度 `-460px` 改 `-548px`），`app-shell.slint` 转发 `archive-entry-new-folder`；`native_ui.rs` 新增 `LocalNameOperation::ArchiveMkdir { archive_path, parent_inner }` 与 `on_archive_entry_new_folder`，成功后清错误 / 关框 / `open_archive_path` 重载 / `set_active_page("archive")` / toast「已新建目录」+ 目录名，无归档时 toast「未打开归档 / 请先打开一个归档再新建目录。」；`remote-name-dialog.slint` 错误行改为 `wrap: word-wrap; height: 42px;`（长句两行完整显示，「名称」标签在错误行显示时隐藏）；`cargo test archive` `reports/b205-cargo-test.log` 22,147 B `test result: ok. 113 passed; 0 failed; 1 ignored; 0 measured; 2120 filtered out; finished in 0.37s`（b204 109 ⇒ +4）；release 重建 `src-tauri/target/release/fluxfile.exe` 108,129,280 B / 2026-12-29 00:40:34 / SHA256 `89F93E1D44970121AEE30E17D82A9031D14FD381B6599D410942BE0FF3C89BCD`（`reports/b205-build-release.log` 19,259 B，`Finished release profile [optimized] target(s) in 5m 02s`，退出码 0）；`npm run check` `CHECK_EXIT=0`（`reports/b205-npm-check.log` 20,729 B；vitest 并发 399 文件 / 4537 测试、串行 3 文件 / 32 测试全过；`SLINT_UI_OK files=52 components=41 icons=43`、`SCRIM_OK files=41 touchareas=117 shell=13 inventory=41 rail=54 rightEdge=138`）；真机四轮 `.superpowers/sdd/b205-rounds.ps1`（全部在最终 release exe 上重跑；每轮 `PROBE_EXIT=0` / `OWN_PID_GONE check=True` / `OTHER_FLUXFILE_AFTER pids=34620` / `DATA_RESTORED files=222 mismatches=0`）：r1 `sample.zip` 根目录新建 `newdir` 成功，toast「已新建目录 / newdir」（`b205r1-run1-toast.png`），条目含 `newdir/`（`_acceptance/b205-archive-mkdir/b205r1/fixture-entries.txt`，567 B `76D83307A82C19CD`）；r2 `sample.zip` 进入 `docs` 新建 `sub` 成功（条目 `docs/sub/`，571 B `C9310F54A3B8AA74`），再建 `nested` 被拒「这个文件夹中已存在同名条目。」且对话框保持（`final-crops/b205r2-conflict-final-2x.png`）、Escape 关框（`b205r2-run1-closed-name.png`）；r3 `sample.tar.gz` 根新建 `tdir` 与 `docs` 内新建 `tsub` 均写回（条目 `tdir/`、`docs/tsub/`，279 B `3F145F3AF5E7DB1B`，`b205r3-run1-tdir-created.png` / `b205r3-run1-tsub-created.png`）；r4 加密 7z（密码 `fluxfile202`）新建 `xdir` 被拒，错误句两行完整显示「暂不支持修改此格式的归档，仅支持 zip / tar / tar.gz / tar.bz2 / tar.xz 这几种格式。」（`final-crops/b205r4-unsupported-final-2x.png`），归档未变 326 B `DB9B2E3943651D83`，Escape 关框）

**批次 206 证据段**（归档写操作边界真机补强 ＋ 修复 1 个写后重载缺陷：按批次 205 交接 §8 第 1 条，先不改源码复用 b205 的 release 产物把写操作边界矩阵跑满 —— r1 `sample.tar.gz` 改名 ＋ 删目录、r2 `sample.tar.bz2` 新建目录 ＋ 改名、r3 `sample.tar.xz` 新建目录 ＋ 子目录改名、r4 `sample.tar` 新建目录 ＋ 改名、r5 AES 加密 zip 新建目录、r6 传统 ZipCrypto 加密 zip 改名、r7 zip 嵌套目录改名 ＋ 删除（含隐式目录最后一项）、r8 新建目录非法名 `a/b` / `..` / 空名 ＋ 中文名、r9 `cn.zip` 中文路径下的改名 / 删除 / 新建目录；**r7 暴露产品缺陷**：删除隐式目录的最后一个条目后，`native_ui.rs` 的 `on_archive_delete_confirmed` 仍用当前内部路径 `docs/nested2` 重载，而该隐式目录随最后一个条目一起消失，后端报 `Path does not exist in archive` ⇒ 界面同时弹绿 toast「已删除 / inner.txt」与红 toast「无法打开归档 / 归档操作失败。」、列表停留在旧内容（`b206r7-run1-app.err`）；**修复**：`native_ui.rs` 拆出 `try_open_archive_path`（返回后端消息、不弹 toast）＋ `reopen_archive_after_write`（按 `archive_inner_fallback_paths` 逐级向上取最近仍存在的父目录，终点是归档根）＋ 新增单测 `archive_inner_fallback_paths_walk_up_to_the_archive_root`，改名 / 新建目录 / 删除三处的写后重载统一走该函数；**真机九轮全部在最终 release 产物上重跑**（`src-tauri/target/release/fluxfile.exe` 108256256 B / 2026-12-29 09:54:32 / SHA256 `D5A064C0C338C2F47246891B063F440ACA00CDDCA5CFB0852DA164133D45636A`，`reports/b206-build-release.log` `Finished `release` profile [optimized] target(s) in 7m 50s`、`BUILD_EXIT=0`；每轮 `PROBE_EXIT=0` / `OWN_PID_GONE check=True` / `OTHER_FLUXFILE_AFTER pids=34620` / `DATA_RESTORED files=222 mismatches=0` / `ACCEPT_DONE`，九轮 `APP_ERR_BYTES=0`）：r1 `sample.tar.gz` 改名 `notes.txt` → `notes2.txt` ＋ 删除 `docs` 整棵，写回后条目 `notes2.txt` / `top.txt` / `docs` / `docs/nested` / `docs/nested/inner.txt` / `docs/readme.txt` / `notes.txt` / `tbz` / `top2.txt` / `docs` / `docs/nested` / `docs/nested/inner.txt` / `docs/readme2.txt` / `notes.txt` / `top.txt` / `txz` / `docs` / `docs/nested` / `docs/nested/inner.txt` / `docs/readme.txt` / `notes2.txt` / `tdir` / `top.txt` / `docs` / `docs/readme.txt` / `top.txt` / `docs/readme.txt` / `top.txt` / `notes.txt` / `top.txt` / `-噀顅U` / `docs/nested/inner.txt` / `docs/readme.txt` / `notes.txt` / `top.txt` / `顶层文件中文件` / `中文目录/子目录/更深文件中文件` / `中文目录/cnchild`（写回前 2EE39E0F6753F454 ⇒ 写回后 695594077107201E）；r2 `sample.tar.bz2` 新建目录 `tbz` ＋ 改名 `top.txt` → `top2.txt`，条目 `docs` / `docs/nested` / `docs/nested/inner.txt` / `docs/readme.txt` / `notes.txt` / `tbz` / `top2.txt` / `docs` / `docs/nested` / `docs/nested/inner.txt` / `docs/readme2.txt` / `notes.txt` / `top.txt` / `txz` / `docs` / `docs/nested` / `docs/nested/inner.txt` / `docs/readme.txt` / `notes2.txt` / `tdir` / `top.txt` / `docs` / `docs/readme.txt` / `top.txt` / `docs/readme.txt` / `top.txt` / `notes.txt` / `top.txt` / `-噀顅U` / `docs/nested/inner.txt` / `docs/readme.txt` / `notes.txt` / `top.txt` / `顶层文件中文件` / `中文目录/子目录/更深文件中文件` / `中文目录/cnchild`；r3 `sample.tar.xz` 新建目录 `txz` ＋ 进 `docs` 改名 `readme.txt` → `readme2.txt`，条目 `docs` / `docs/nested` / `docs/nested/inner.txt` / `docs/readme2.txt` / `notes.txt` / `top.txt` / `txz` / `docs` / `docs/nested` / `docs/nested/inner.txt` / `docs/readme.txt` / `notes2.txt` / `tdir` / `top.txt` / `docs` / `docs/readme.txt` / `top.txt` / `docs/readme.txt` / `top.txt` / `notes.txt` / `top.txt` / `-噀顅U` / `docs/nested/inner.txt` / `docs/readme.txt` / `notes.txt` / `top.txt` / `顶层文件中文件` / `中文目录/子目录/更深文件中文件` / `中文目录/cnchild`；r4 `sample.tar` 新建目录 `tdir` ＋ 改名 `notes.txt` → `notes2.txt`，条目 `docs` / `docs/nested` / `docs/nested/inner.txt` / `docs/readme.txt` / `notes2.txt` / `tdir` / `top.txt` / `docs` / `docs/readme.txt` / `top.txt` / `docs/readme.txt` / `top.txt` / `notes.txt` / `top.txt` / `-噀顅U` / `docs/nested/inner.txt` / `docs/readme.txt` / `notes.txt` / `top.txt` / `顶层文件中文件` / `中文目录/子目录/更深文件中文件` / `中文目录/cnchild`（脚本行坐标按「目录优先 ＋ 字母序」重取：新建目录后 `notes.txt` 落在第 3 行 y=206）；r5 AES 加密 zip 新建目录被拒「暂不支持修改已加密的归档。」，归档字节不变（B96C3F0B0F6C2081 ⇒ B96C3F0B0F6C2081），条目原样 `docs` / `docs/readme.txt` / `top.txt` / `docs/readme.txt` / `top.txt` / `notes.txt` / `top.txt` / `-噀顅U` / `docs/nested/inner.txt` / `docs/readme.txt` / `notes.txt` / `top.txt` / `顶层文件中文件` / `中文目录/子目录/更深文件中文件` / `中文目录/cnchild`；r6 传统 ZipCrypto 加密 zip 改名被拒同一句，归档字节不变（F02683A3102B89AC ⇒ F02683A3102B89AC），条目原样 `docs/readme.txt` / `top.txt` / `notes.txt` / `top.txt` / `-噀顅U` / `docs/nested/inner.txt` / `docs/readme.txt` / `notes.txt` / `top.txt` / `顶层文件中文件` / `中文目录/子目录/更深文件中文件` / `中文目录/cnchild`；r7 zip 嵌套目录改名 `nested` → `nested2` ＋ 删 `docs/readme.txt` ＋ 进 `nested2` 删 `inner.txt`，修复后删除末条目时自动回到仍存在的上级目录，不再弹红 toast，条目 `notes.txt` / `top.txt` / `-噀顅U` / `docs/nested/inner.txt` / `docs/readme.txt` / `notes.txt` / `top.txt` / `顶层文件中文件` / `中文目录/子目录/更深文件中文件` / `中文目录/cnchild`；r8 新建目录的非法名 `a/b` / `..` / 空名均在名称对话框内被中文拒绝且对话框不关（`a/b`：「名称不能包含 \ / : * ? " < > | 或控制字符，也不能以空格或点结尾。」；空名：「名称不能为空。」），归档条目除探针输入产生的乱码目录外原样保留；第四步「界面新建中文名目录」在隔离沙箱里无法取证（投递消息的中文码位被 winit 的 `ToUnicodeEx` 翻成 `-噀顅U`），中文路径改由 r9 覆盖；r9 `cn.zip`（夹具自带中文目录 `中文目录/`）进 `/中文目录` 改名 ＋ 删除 ＋ 新建目录 `cnchild`，写回后条目 `顶层文件中文件` / `中文目录/子目录/更深文件中文件` / `中文目录/cnchild`（中文路径下的写操作成立）；`cargo test archive` `reports/b206-cargo-test.log` `test result: ok. 114 passed; undefined failed; undefined ignored;`（b205 113 ⇒ +1）；`npm run check` `CHECK_EXIT=0`（`reports/b206-npm-check.log`；vitest 399 passed (399) ＋ 3 passed (3) / 4540 passed (4540) ＋ 32 passed (32) 全过；`files=52 components=41 icons=43`；`files=41 touchareas=117 shell=13 inventory=41 rail=54 rightEdge=138`））

**批次 207 证据段（归档写操作缺陷的归档级 Rust 回归测试：真造隐式目录 zip → 删掉最后一个条目 → 断言该目录随条目消失、父目录仍在、写后重载的候选链第一个仍存在的目录是父目录；只新增测试代码，release 产物未重打包、指纹与批次 206 一致；门禁全绿；未提交推送）**：计划 `docs/plan-2026-12-29-b207-archive-regression.md`，交接 `docs/handoff-2026-12-29-fluxfile-b207-archive-regression.md`。**改动**：`src-tauri/src/native_ui.rs` 的 `#[cfg(test)] mod tests` 新增 1 条用例 `deleting_the_last_entry_of_an_implicit_folder_falls_back_to_the_parent`（用 `tempfile::tempdir()` ＋ `zip::ZipWriter` 真造「`docs/nested` 无目录头」的 zip，条目 `docs/readme.txt` / `docs/nested/inner.txt` / `top.txt`；调 `crate::archive::write::delete_archive_entry(&path, "docs/nested/inner.txt")` 后依次断言：条目真的从归档文件里消失且其它条目仍在、`read_archive_dir` 对 `docs/nested` 返回 `Path does not exist in archive`（隐式目录随最后一个条目消失）、父目录 `docs` 仍在且只剩 `readme.txt`、`archive_inner_fallback_paths("docs/nested")` 的候选链里第一个仍存在的目录是 `docs` 即重载落到父目录）；产品代码、Slint 界面、探针脚本、验收夹具均未改。**单测**：`reports/b207-cargo-test.log` `test result: ok. 2228 passed; 0 failed; 8 ignored; 0 measured; 0 filtered out; finished in 21.83s`（批次 206 的 114 ⇒ +1），`CARGO_TEST_EXIT=0`。**release 产物**：本批只新增测试代码，测试代码不进 release 产物，故未重打包；`src-tauri/target/release/fluxfile.exe` 108256256 B / 2026-12-29 09:54:32 / SHA256 `D5A064C0C338C2F47246891B063F440ACA00CDDCA5CFB0852DA164133D45636A`，与批次 206 逐字一致（`EXE_UNCHANGED=true`）。**门禁**：`reports/b207-npm-check.log` `CHECK_EXIT=0`；vitest Test Files  399 passed (399) ＋ Test Files  3 passed (3) / Tests  4542 passed (4542) ＋ Tests  32 passed (32)；`SLINT_UI_OK files=52 components=41 icons=43`；`SCRIM_OK files=41 touchareas=117 shell=13 inventory=41 rail=54 rightEdge=138`。

**批次 208 证据段（归档级回归测试扩到 tar 家族与两条相邻边界：把批次 207 的隐式目录形状复制到 `.tar` 与 `.tar.gz` 两种 tar 形态，另补「重命名隐式目录最后一个条目 ⇒ 隐式目录存活、重载不落到父目录」与「新建目录后立刻删除 ⇒ 归档回到原状」两条边界；只新增测试代码，release 产物未重打包、指纹与批次 206 / 207 一致；门禁全绿；未提交推送）**：计划 `docs/plan-2026-12-29-b208-archive-regression-expansion.md`，交接 `docs/handoff-2026-12-29-fluxfile-b208-archive-regression-expansion.md`。**改动**：`src-tauri/src/native_ui.rs` 的 `#[cfg(test)] mod tests` 新增 3 条用例与 5 个辅助函数（`build_implicit_tar_bytes` / `write_implicit_tar_fixture` / `read_tar_entry_names` / `write_implicit_zip_fixture` / `read_archive_entry_names`）；产品代码、Slint 界面、探针脚本、验收夹具均未改。**单测**：`reports/b208-cargo-test.log` `test result: ok. 2231 passed; 0 failed; 8 ignored; 0 measured; 0 filtered out; finished in 23.27s`（批次 207 的 2228 ⇒ +3），`CARGO_TEST_EXIT=0`。**release 产物**：本批只新增测试代码，测试代码不进 release 产物，故未重打包；`src-tauri/target/release/fluxfile.exe` 108256256 B / 2026-12-29 09:54:32 / SHA256 `D5A064C0C338C2F47246891B063F440ACA00CDDCA5CFB0852DA164133D45636A`，与批次 206 / 207 逐字一致（`EXE_UNCHANGED=true`）。**门禁**：`reports/b208-npm-check.log` `CHECK_EXIT=0`；vitest Test Files  399 passed (399) ＋ Test Files  3 passed (3) / Tests  4544 passed (4544) ＋ Tests  32 passed (32)；`SLINT_UI_OK files=52 components=41 icons=43`；`SCRIM_OK files=41 touchareas=117 shell=13 inventory=41 rail=54 rightEdge=138`。

**批次 212 证据段（原生壳「快速访问」页落地：修掉左轨「快速访问」入口内容区空白的真实缺陷，并按盘上事实重估批次 185 的原生壳缺口清单；只读页不写用户数据；门禁全绿）**：计划 `docs/plan-2026-12-29-b212-native-quick-access-page.md`，交接 `docs/handoff-2026-12-29-fluxfile-b212-native-quick-access-page.md`。**背景**：用户 2026-12-29 问「更换 webview2 的完成进度如何了」⇒ 本批先按盘上事实盘点「用原生 Slint 壳替代 Vue + WebView2」这条主线（原生壳 1 进程 / WS 78.1 MB，Vue 侧 7 进程 / WS 785.6 MB，批次 185 实测）。**盘点结论**：批次 185 的缺口清单已明显过期 —— P0 两项（基础文件操作、全局搜索界面）均已闭合（`menu_items()` 10 项；`run_global_search` + `search-page.slint`），P1 中工具栏三按钮（186）、多标签（189）、扩展页（192）、更新检查与变更日志（190/193）、归档只读浏览与写操作（191–208）均已闭合；仍未闭合的是 P2（快捷预览 / 打印视图 / 主页 / 本地化 / 真实缩略图）与默认入口仍指向 Vue + WebView2（原生壳需 `--native-ui`）⇒ 已据此重写 §6.12.6 的缺口清单行。**真实缺陷（批次 185 未记录）**：`nav-sidebar.slint` 左轨第 2 项是 `{ page: "dashboard", label: "快速访问" }`，`app-shell.slint` 的 `select-page` 只把 `drives` / `personal` 提前 return（悬停面板），`dashboard` 正常走 `root.active-page = "dashboard"`，但页面区**没有任何 `active-page == "dashboard"` 的分支** ⇒ 点它内容区整个空白；`native_ui.rs` 的 `ACTIVE_PAGES` 含 `"dashboard"` ⇒ `--native-ui-active=dashboard` 同样落到空白页。**改动**：`src-tauri/ui/models.slint` 新增 `FavoriteCategoryRow`（id / name / count / selected）与 `FavoriteRow`（name / path / is-dir）；`src-tauri/ui/components/dashboard-page.slint`（新增 2 处 `TouchArea` 声明：分类按钮组件 ＋ 条目行）两栏页面，顶栏「快速访问」、左侧 220px 分类列（「全部」＋用户自建分类，每行右侧带条目数；另有「未分类」虚拟分区，收分类被删后落空的收藏，有内容时才出现）、右侧收藏条目列（图标＋名称，顶部「共 N 项」/「没有收藏项」）；`src-tauri/ui/app-shell.slint` 导入组件与两个模型、新增 4 属性（`favorite-categories` / `favorite-category-count` / `favorites` / `favorite-count`）＋ 2 回调（`favorite-category-selected` / `favorite-activated`）、页面区挂载 `DashboardPage`（`visible: root.active-page == "dashboard"`）、并给「未知页面占位符」补上排除条件 `&& root.active-page != "dashboard"`（不补则占位符会盖住新页面）；`src-tauri/src/native_ui.rs` 新增 `FavoriteItem` / `FavoriteCategory` / `DashboardState` / `UNCATEGORIZED_CATEGORY_ID` 与 `parse_favorites` / `load_favorites` / `favorite_category_rows` / `favorite_rows` / `refresh_favorite_models`，两回调接线（选分类重填模型；点收藏 ⇒ 目录则导航器页跳转 ＋ success toast「已打开收藏」，非目录则 error toast「打开失败」），**只读**（不增删改收藏、不写 `user-stats.json`）。**口径对齐 Vue 侧**：alias 为空串或纯空白时回退文件名（`src/utils/favorite-display-name.ts`）、「未分类」虚拟分区与 `dashboard.vue` 的 `favoriteSections` 一致（分类删掉后收藏落到这里，不凭空消失）、分类行带条目数与 `DashboardCategorySectionHeader` 的 `:count` 一致。**单测**：`reports/b212-cargo-test.log` `test result: ok. 2237 passed; 0 failed; 8 ignored; 0 measured; 0 filtered out; finished in 20.82s`（批次 211 的 2231 ⇒ +6），`CARGO_TEST_EXIT=0`；新增 6 条全 `ok`（`favorites_are_parsed_in_the_order_of_the_file` / `the_all_row_comes_first_and_carries_the_total_count` / `selecting_a_category_filters_the_rows_and_marks_the_row` / `an_empty_alias_falls_back_to_the_file_name` / `favorites_without_a_category_get_their_own_row` / `a_malformed_favorites_file_yields_no_rows_instead_of_panicking`）。**门禁**：`reports/b212-npm-check.log` `CHECK_EXIT=0`；vitest 并发 Test Files  399 passed (399) / Tests  4552 passed (4552)，串行 Test Files  3 passed (3) / Tests  32 passed (32)；`SLINT_UI_OK files=53 components=41 icons=43`；`SCRIM_OK files=42 touchareas=119 shell=13 inventory=42 rail=54 rightEdge=138`。**release 产物**：`src-tauri/target/release/fluxfile.exe` 108,239,872 B / 2026-12-29 15:16:56 / SHA256 `C66776AACD255F9568DCF078471FB594CBC9AAF525B24A6293B8B775DAE5870A`（本次 Rust release 编译 `Finished \`release\` profile [optimized] target(s) in 5m 06s`，`BUILD_EXIT=0`）；开发构建安装包 `src-tauri/target/release/bundle/nsis/FluxFile_5.1.4_x64-setup.exe` 52,349,134 B / SHA256 `E931500FD4D937633A2CE659197988587A6590D5D3EE671FE703CDE5714B71DE`（**不在 `release/` 目录、不对外发布**；`release/FluxFile_5.1.4_x64-setup.exe` 仍是已发布的 52,450,940 B 资产 ⇒ winget 清单的 `InstallerSha256` 不受影响）。**真机三轮**（`.superpowers/sdd/b212-rounds.ps1`，全部在上述 release exe 上跑；每轮 `PROBE_EXIT=0` / `OWN_PID_GONE check=True` / `DATA_DIFF changed=0 added=0 removed=0` ⇒ 用户真实数据零变化）：**r1** 点左轨第 2 项 ⇒ 内容区渲染「快速访问」页（左侧分类：全部 16 / 办公 4 / 数据 2 / 学习 3 / 软件 7，合计 16 自洽；右侧「共 16 项」＋ 16 条收藏条目，`b212r1-step1.png`）；**r2** 点第一条收藏 ⇒ 导航器页跳到 `E:/办公文件/G1销售管理/G04 统计数据/03单品计划执行` ＋ 右下角绿色 toast「已打开收藏」（`b212r2-step2.png`）；**r3** 点左侧「数据」分类 ⇒ 右列切到「共 2 项」＋ 2 条且该行高亮（`b212r3-step2.png`）。**独立复核**（只读子代理）判定「可提交」，指出的三点已在批内修掉（alias 空串回退、「未分类」分区、`parse_favorites` 的「纯函数」注释与实际不符 —— 它会探磁盘判断目录/文件）。**踩坑**：`app-shell.slint` 的「未知页面占位符」必须把新页名加进排除列表，否则盖住新页面；Slint 模型字符串字段是 `SharedString`（需 `.into()`）；`verify:scrim` C7 是声明级口径；`scripts/__tests__/` 存着门禁基线断言（新增源文件要同步）；探针 `clickxy` 用逻辑客户端像素（第一条收藏在 y≈199，不是 126）；全量门禁与打包 / 真机验收并发会把 vitest 挤断。**仍未闭合**：快速访问页仍只读（收藏增删改与拖拽排序未做）、原生壳仍非默认入口、快捷预览 / 打印视图 / 主页 / 本地化 / 真实缩略图未做。




#### 6.12.6 仍未闭合的边界
| 归档写操作边界（批次 206 已闭合主要路径，批次 207 补齐归档级回归，批次 208 扩到 tar 家族与相邻边界） | 批次 206 在最终 release 产物上真机跑满九轮：tar 四后缀（`tar` / `tar.gz` / `tar.bz2` / `tar.xz`）的改名 / 新建目录 / 删除全部写回归档本体并逐条核对条目；AES 加密 zip 与传统 ZipCrypto zip 的写操作以中文错误拒绝且归档字节不变；zip 嵌套目录的改名与删除通过，并修掉了「删除隐式目录最后一个条目后重载当前路径失败、弹红 toast、列表残留」的产品缺陷（`native_ui.rs` 的 `try_open_archive_path` ＋ `reopen_archive_after_write` ＋ `archive_inner_fallback_paths`）；中文路径（`cn.zip` 的 `/中文目录`）下的改名 / 删除 / 新建目录同样通过。批次 207 把这条链路固化成归档级 Rust 回归测试（`native_ui.rs` 新增 `deleting_the_last_entry_of_an_implicit_folder_falls_back_to_the_parent`：真造隐式目录 zip，删掉最后一个条目后断言该目录随条目消失、父目录仍在、重载候选链第一个仍存在的目录是父目录），只新增测试代码，release 产物未重打包且指纹与批次 206 一致。批次 208 再把这条链路扩到 tar 写回路径（`.tar` 与 `.tar.gz`：`deleting_the_last_entry_of_an_implicit_folder_falls_back_to_the_parent_in_tar_archives`）并补齐两条相邻边界（`renaming_the_last_entry_of_an_implicit_folder_keeps_the_folder`：重命名最后一个条目后隐式目录存活、重载不落到父目录；`creating_and_deleting_a_folder_leaves_the_archive_untouched`：新建目录后立刻删除，归档条目集与操作前逐条相等），同样只新增测试代码，release 产物未重打包且指纹与批次 206 / 207 一致。仍未闭合：7z / rar / 单文件压缩的写回仍以中文拒绝（设计如此）；归档条目拖出到文件系统未做；「用界面新建中文名目录」在隔离沙箱里无法取证（投递消息的中文码位被 winit 的 `ToUnicodeEx` 翻成乱码），但中文路径下的改名 / 删除 / 新建目录已由批次 206 的 r9 轮真机覆盖（见 §6.12.5 批次 206 证据段） |

| 边界 | 说明 |
| --- | --- |
| 其它 DPI | 仍是本机 DPI（缩放 ×1.75） |
| 次级工具栏三按钮的「激活后行为」 | #4 分享、#5 状态中心、#6 搜索在原生壳层**无回调**（`app-shell.slint` 只接线拖拽 / 最小化 / 最大化 / 关闭）⇒ 真机只能证明「点击被遮罩吃掉：只关气泡 ＋ 草稿作废 ＋ 无弹层」，无法观测「无遮罩时点击会怎样」；等后续接线后需重验。**批次 186 已接线并真机验证**：#4 分享复制当前路径并弹 toast「已复制当前路径」、#5 状态中心弹当前目录 toast（`b186g-share.png` / `b186g-status.png`）、#6 搜索切到搜索页（`b186g-searchpage.png`）；气泡打开时三按钮仍被遮罩吃掉（本次未重验，沿用批次 141/143 证据） |
| 目录树项 / 空白两类未在本批复验 | 沿用批次 139 t4 与批次 140 g1 / g3 真机证据 |
| 外部拉起类按钮（批次 147 已闭合；失败分支未逐一点验） | 自动播放「打开」（`ms-settings:autoplay`）与关于页三个项目链接（GitHub 仓库 / 更新日志 / 问题反馈）已在批次 147 t1 / t3 / t4 / t5 真机点击并观测到系统设置前台 / Edge 新标签，成功 toast 与 URL 均核对（见 §6.12.5 批次 147 证据段）；**统计页「打开数据目录」在批次 147 t2 实测为应用内跳转导航器页（`native_ui.rs:3064-3085`：`set_active_page("navigator")` ＋ `navigate_to` ＋ toast），并不拉起资源管理器**（原表述已更正）；四类按钮的**失败分支**（error toast）未逐一点验，源码见 `native_ui.rs:2908 / 3069 / 3073 / 3104`；设置页其余开关 / 步进器 / 按钮 / 对话框已在批次 145 t3–t8 逐项点击；「选项卡 → 默认目录」对话框的**确认保存**路径已在批次 146 闭合（见 §6.12.5 批次 146 证据段） |
| 默认目录对话框的 Enter 快捷键（批次 148 已闭合；批次 149 / 151 补测：Esc 不关闭 / 带空格路径 / 清空后恢复默认目录 / 手动全选 Ctrl+A 已闭合） | 批次 146 t4 记录的「路径输入框未聚焦时直接按 Enter 完全不生效」已在批次 148 修复：`modal-dialog.slint` 打开即聚焦输入框并全选预填路径（`changed visible` ⇒ `path-input.focus()` ＋ `path-input.select-all()`；修复提交 `e88980e6`）。批次 148 t1 不点输入框直接 Enter ⇒ 保存成功并落盘；t2 直接键入替换预填、Enter 走 error 分支且设置不变；t3 点输入框 ＋ 点「保存」回归通过；t4 共享组件「打开路径」对话框同样打开即高亮、Enter 直接确认导航。批次 149 补测（复用 release 5.1.3，不改源码）：t1 按 Esc 不关闭对话框（对话框区与 toast 区 vs 开框均 `changed=0`）；t3 带空格路径 Enter 保存成功并原样落盘；t4 160 次退格清空后 Enter 写回空串（恢复默认目录）；t2 手动 Ctrl+A 受当前会话锁屏 / 无输入桌面所限未验（`SendInput` 返回 0；`AttachThreadInput` ＋ `SetKeyboardState` ＋ `PostMessage` 仍无选区、键入为追加；见 §6.12.5 批次 149 证据段）。批次 151（复用 release 5.1.3，先最小化占用前台的窗口）重跑 t2：`FOCUSAPP ok=1`、`FG pid=37420 proc=fluxfile class=Window Class isapp=1`，手动 Ctrl+A 后预填路径整段蓝底高亮、键入 `manual` 只显示 `manual`（全选替换）、Enter 走 error toast 且设置不变（见 §6.12.5 批次 151 证据段）。未验：其它 DPI |
| Vue 端 | 不涉及：Vue 端没有「页内可编辑地址栏 ＋ 建议气泡」这套结构 |
| 网盘连接不可编辑（但可删除） | 本批表单只覆盖 FTP / FTPS / FTPS 隐式 / SFTP 四种协议；网盘连接（百度 / 夸克 / 阿里 / OneDrive）的凭据是 cookie / OAuth 会话，点「编辑」会提示「网盘连接由登录流程创建，请到设置页管理」；**网盘连接的删除仍然允许**（批次 166 起同时删除应用数据目录里的 DPAPI 密文条目，会话随之失效） |
| 「显式清空密码」原生壳入口（**批次 166 已闭合**） | 编辑已有密文的连接时表单多一行「清空已保存的密码」；勾选后保存＝删掉密文（应用数据目录 + legacy user-data 副本）并把连接表 `credentialKey` 置空，勾选优先于同时输入的密码；新建连接或没有密文的连接不显示该行。同时修复 **凭据目录缺陷**：批次 155–165 原生表单把密文写进了 `user-data\remote-credentials.json`，而读取端（`registry::resolve_connection` 与 Tauri 命令）一律读 `%APPDATA%\com.fluxfile.app\remote-credentials.json` ⇒ 原生表单存的密码在打开连接时报「找不到加密记录」、删除连接也删不掉真正的密文；批次 166 起读写都走应用数据目录，旧构建遗留的 user-data 副本在写入 / 清空 / 删除时顺带清掉（已处于「表里有 credentialKey、两处都无密文」的旧连接仍按原提示重新保存一次密码，未做静默迁移）；**批次 167 已真机端到端验密**（原生表单存密码 → 本地 SFTP 服务器密码认证：正确密码 `AUTH ok=True` 并列出远端 2 个条目，错误密码 `AUTH ok=False` 且界面显示「服务器拒绝了该用户名或密码」），见 §6.12.5 批次 167 证据段 |
| 目录内容的写操作与传输（批次 156 / 157 / 158 已闭合；部分边界未做） | 远端**新建目录 / 重命名 / 删除**已在批次 156 真机通过（协议：FTP）；**上传 / 下载**在批次 157 补齐（复用 `remote::transfer` 的编排，**同名不覆盖**、跳过数与失败数如实报出）；**传输取消**与**覆盖冲突对话框（跳过 / 覆盖 / 全部覆盖）**在批次 158 补齐（`TransferOptions` 的取消令牌与冲突询问器，见 §6.12.5 第 8 条）；删除**要求目录为空**在原生壳已被**批次 168** 取代：远程页删除目录改为后序递归（`remote::remove_tree`，深度上限 64 层、符号链接按非目录条目删不进目标、根目录 `/` 拒绝；部分失败按项汇总 ＋ warning toast「…部分失败」并照旧刷新列表），单测、门禁、打包与真机验收三轮全过（t1 递归删除 / t2 部分失败 / t3 取消，见 §6.12.5 批次 168 证据段）；**FTP 系三种协议（纯 FTP / FTPS 显式 / FTPS 隐式）的非空目录递归删除已在批次 169 真机点验**（产品代码零改动、复用 b168 产物，三轮 f1 / e1 / i1 全过，见 §6.12.5 批次 169 证据段）；**部分失败的完整清单已在批次 170 抬进窗口层对话框**（`remote-remove-failures-dialog.slint`，真机 p1–p3 按钮 / Esc / 点遮罩关闭全过，见 §6.12.5 批次 170 证据段）；**批次 176 已补验该对话框的三条遗留边界**：几十条失败清单时面板仍可滚（滚轮下滚 / 回滚均有帧差，清单不截断）、并发第二次删除的失败行与 `removed` 计数**合并追加**而不是覆盖（**产品代码有改动**：`merge_removal_failures`）、长路径在窄面板里按 `overflow: elide` 省略而原因行完整可读（见 §6.12.5 批次 176 证据段）；**批次 177 已做规模压力轮**：单次 120 条失败 / 两次重叠合并 140 条失败（**产品代码零改动**、复用 b176 release 产物），滚轮四段三段帧差 189 / 155 / 180（q1）与 156（q2）、点「知道了」关闭帧差 368、`panics=0`，面板维持**不设上限、不引入分页 / 虚拟列表**（原触发重评条件「失败清单进入千级或大清单滚动出现卡顿 / 内存异常」中的**千级已在批次 180 验证通过**，现触发条件改为「超过千级（数千条）或滚动出现卡顿 / 内存异常」），见 §6.12.5 批次 177 证据段与批次 180 证据段；**批次 178 已补验 `removed` 计数在混合序列下的语义**（第一次整目录成功不弹框 → 第二次部分失败只算第二次；对话框点「知道了」关闭后再部分失败从空开始重新计数；**产品代码零改动**、复用 b176 release 产物），见 §6.12.5 批次 178 证据段；**批次 179 已把 b162–b178 的 51 个文件提交入库**（commit `505d6d4d`，英文标题、51 files / 13930 insertions / 992 deletions；快照 tag `b178-snapshot` 指向该提交；未升版、未推送、未发版；无关文件 `.workbuddy-ai/` 排除在工作区未跟踪），见 §6.12.5 批次 179 证据段；**批次 180 已做千级压力轮**：单次 1000 条被占文件失败全部入清单、从顶部滚到底并回到顶部、内存无异常、面板可正常关闭（**产品代码零改动**、复用 b176 release 产物），见 §6.12.5 批次 180 证据段；**批次 181 已把 b179 之后的文档改动提交并推送到 GitHub**（提交 `ca326378`，`main` 推送 `bb3b2d53..ca326378`，快照 tag `b178-snapshot` 已推；未升版、未发版），见 §6.12.5 批次 181 证据段；**批次 182 已按用户指令重新打包并更新本机已装应用供检查测试**（新安装包 `0D86FF74…`、已装 exe `C783E3C0…`、应用已启动；**产品代码零改动**、未升版 / 未发版 / 未提交推送），见 §6.12.5 批次 182 证据段；**网盘 provider 的递归删除未做**；取消只在检查点生效（下载是整份读进内存，读完当前文件才停；网盘协议只在文件边界取消）；**进度只到「文件数 + 字节数」**，没有单文件内的百分比；FTPS 显式 / FTPS 隐式 / SFTP 的**上传**（跳过 / 覆盖 / 取消）已在批次 159 真机验，但 **SFTP 取消后的远端半截文件清理**：批次 159 记的「残留」结论**已作废**（夹具缺陷导致那一轮根本没发生取消，证据无效，见 §6.12.5 批次 160 证据段）；解锁后重跑的真机复核**已通过**（取消后远端半截文件被删除、服务端出现 `CMD REMOVE`、远端目录为空）⇒ §6.12.5 第 8 条第 ① 项对 SFTP / FTP / FTPS **一致成立**；FTPS 显式 / FTPS 隐式 / SFTP 的**下载**与**新建 / 重命名 / 删除**已在批次 161 真机验通（六轮 e4 / i3 / s3 / e5 / i4 / s4 全过，见 §6.12.5 批次 161 证据段；远端树为空、哈希一致）；**网盘 OAuth 授权、「网络驱动器」接入仍未实现（批次 154 遗留；宿主机密钥信任已在批次 162 接线，见 §6.12.5 批次 162 证据段；代码现状评估见下方两行）** |
| 网盘 OAuth 授权（后端命令齐备，原生壳零接线） | 后端 `remote_baidu_login_*` / `remote_quark_login_*` / `remote_aliyun_login_*` / `remote_onedrive_login_*`（＋ `auth_status/save_session/delete_session`）均已注册于 `lib.rs`；原生壳 `native_ui.rs` 只识别网盘协议（`remote_is_netdisk` L2483）、编辑保存两处返回「网盘连接由登录流程创建，请到设置页管理。」（L3660 / L3833），无登录入口 / 授权 URL / 轮询认领接线；`src-tauri/ui/**` 仅 `remote-nav-panel.slint` 有「网盘」占位文案。待做：登录入口 → `*_login_start` 取授权 URL → 轮询 `pending` / `claim`（OneDrive 另需会话保存与过期状态），需改 `.slint` + 打包真机验（浏览器回调 / 二维码）；详见 §6.12.5 批次 161 证据段 |
| 宿主机密钥信任管理（批次 162 已闭合并真机验通；部分边界未做） | 批次 162 在原生壳接通：未知主机首连弹 `remote-hostkey-dialog.slint`（指纹 ＋ 密钥类型 ＋ 信任类型，「信任并连接」写入 `remote-known-hosts.json` 并自动重试打开目录，「取消」/ Esc / 点遮罩放弃）；密钥变更只给「拒绝」与去设置页删除旧记录的提示（**不提供一键覆盖旧信任**）；设置页「远程 → 已信任的主机」列出主机 / 端口 / 类型 / 指纹 / 信任时间 / 算法，可「删除」单条并刷新；`TrustKind` 由协议决定（SFTP ⇒ SSH 公钥；FTPS 显式 / 隐式 ⇒ X.509；协议不明时 `key_type == "X509"` 兜底）；**真机五轮 a / b / c / d1 / d2 全过**（`reports/b162-run2.log`：首连信任⇒写入并重连可列目录、密钥变更⇒只拒绝且旧记录不动、设置页删除⇒条目清空且重连回到确认框、FTPS⇒补写 X.509 行、SFTP⇒补写 SSH 行），见 §6.12.5 批次 162 证据段。未做边界：只覆盖原生壳的连接 / 列目录 / 写操作 / 传输链路，网盘协议不走此路径；「一键替换旧密钥」按设计不做 |
| 「网络驱动器」接入（批次 165 已闭合并真机验通；部分边界未做） | 批次 165 在原生壳接通：设置页「远程」分类上下两张等分卡片（上「已信任的主机」、下「网络驱动器」：刷新 / 添加网络驱动器 / 空态 / 每行名称·路径·容量 / 卸载）；窗口层「添加网络驱动器」面板（`network-mount-dialog.slint`，SMB 固定协议，主机与共享名必填、盘符与用户名/密码可空；打开即自动扫描并可手动重扫，点结果行回填主机与共享名，校验失败错误行留在面板、字段不丢）；挂载 / 卸载 / 扫描全在后台线程并经 `invoke_from_event_loop` 回写；`refresh_drive_models` 同时刷新滑轨与设置页（`drive_type == "Network"` 过滤）；左轨远程悬停面板「网络驱动器」项改为跳设置页远程分类并刷新模型（不再弹占位 toast）；真机四轮 t1–t4 全过（`reports/b165-run.log`、`reports/b165-run2.log`：扫描到临时共享并回填、空表单校验、手工填 `127.0.0.1` + `FluxFileProbe165` + `Z:` 挂载后卡片出现且 `Z:\hello165.txt` 可读、面板跳转、卸载后卡片回空态且 `Z:` 消失），见 §6.12.5 批次 165 证据段。未做边界：非 SMB 协议（NFS / WebDAV）不支持（与 Vue 版 Windows 口径一致）；**批次 174 已补验**：盘符留空自动分配（自动落到 Z:，`net use` 与盘内文件核对通过）、设置页网络驱动器行卸载、挂载失败错误行且字段内容原样保留（`发生系统错误 67`，面板不关）、X 关闭、点遮罩关闭（5 轮 s1–s5 全过，见 §6.12.5 批次 174 证据段）；Esc 关闭已在批次 173 修复并真机验通（r4）；仍未单独真机点验：带凭据（用户名 / 密码）挂载、左轨远程悬停面板「网络驱动器」项点击 |
| 传输超时口径（批次 163 已改：传输类改「无进展（空闲）超时」，元数据类保持整次 30 s；真机 s1 / s2 待解锁执行） | 新增 `src-tauri/src/remote/timeout.rs`（`IdleClock` / `with_idle_timeout` / `prefer_cancelled`）；`sftp_provider.rs` 的 `read_file` / `write_file*`、`ftp_provider.rs` 的 `read_file` / `write_file*` 与 `read_listing`、`ftps_provider.rs` 的 `read_file` / `write_file*` 改为每完成一块 `touch` 重置计时，连续 30 s 无进展才放弃（错误文案「{what}超过 30 秒没有任何进展，已放弃这次操作」）；取消优先于超时；元数据类（列目录 / 属性 / 建目录 / 改名 / 删除 / 权限）与建连仍 `SFTP_OPERATION_TIMEOUT` / `FTP_OPERATION_TIMEOUT` 整次 30 s；FTPS 传输路径此前完全无超时，本批顺带补上；另把 `russh-sftp` 的单请求超时从库默认 10 秒调到 60 秒（`SFTP_REQUEST_TIMEOUT_SECS` / `set_timeout`），否则它会先于空闲窗口开火；真机两轮通过（`reports/b163-run3.log`：s1 慢链路 48 MB 完整上传 `wall_secs=86.5`；s2 约 30 秒放弃、远端留半截 32,740 B、无 `CMD CLOSE`）。未做：按大小缩放、网盘 provider 超时。**上传失败清理半截远端文件（批次 164 已改，真机 s2 验通）**：`remote::transfer::upload_file` 非取消失败分支在「目标原本不存在 或 已写出过至少一块」时 `remove_path` 尽力删半截文件（覆盖上传未写任何数据即失败不删、保留原文件）；新增 3 条单测，`cargo test` 重跑全绿 2159 passed / 0 failed（`reports/b164-cargo-test2.log`）；真机 s2 复验 `remove=1 remote_bytes=-1 ok=True`（`reports/b164-run2.log`，首轮夹具缺陷见证据段）。详见 §6.12.5 批次 163 / 批次 164 证据段 |
| 窗口层对话框关闭 / 打开后的快捷键焦点（**批次 171 闭合表单路径；批次 172 已闭合其余 7 块**） | 批次 170 真机 p2 暴露：经过带文本输入的表单（remote-connection-form）后 `shortcut-scope` 失焦，Esc 等快捷键全部失效（PostMessage 与 SendInput 都到不了 key-pressed）。批次 171 在 `src-tauri/ui/app-shell.slint` L1682–1733 新增 9 个 `changed` 焦点归还 / 给焦点块（4 个带输入框对话框关闭时归还：`dialog-visible`、`remote-form-open`、`remote-name-open`、`network-mount-visible`；5 个无输入框对话框打开时给焦点：`remote-remove-failures-open`、`remote-hostkey-open`、`remote-conflict-open`、`remote-delete-open`、`remote-entry-delete-open`），`scripts/verify-slint-ui.mjs` 第 8 项静态兜底；release 真机三轮 p1（表单路径 + PostMessage Esc）/ p2（表单路径 + SendInput Esc）/ p3（种子连接 + PostMessage Esc 回归对照）全过，`dialog_diff=350`，见 §6.12.5 批次 171 证据段。其余 7 个块（`dialog-visible`、`remote-name-open`、`network-mount-visible`、`remote-hostkey-open`、`remote-conflict-open`、`remote-delete-open`、`remote-entry-delete-open`）已在批次 172 的隔离桌面沙箱逐项真机点验（t1–t7 全过：关闭归还 3 块用「取消按钮关框 → 选中文件行 → Esc 清选中往返 changed=131」、打开给焦点 4 块用「`key:escape` 直关且无副作用」，见 §6.12.5 批次 172 证据段）；**批次 173 已闭合「输入框持有焦点时 Esc 关闭」**：这 4 个带文本框对话框打开后自动聚焦输入框，原先窗口层兄弟节点 `shortcut-scope` 收不到 Esc（Slint 键事件只沿焦点父链冒泡），批次 173 给 4 个组件共 14 个 `TextInput` 各包一层 `FocusScope` 收 Escape 并走既有取消回调（`dialog-cancel` / `form-cancel` / `name-cancelled`），release 真机 4 轮 r1–r4 全过（Esc 后对话框区帧回到基线 0 差异、再开帧 586–1798 差异、无副作用；r1 关后 Esc 清选中往返 131），见 §6.12.5 批次 173 证据段；仍**未验**：表单 / 模态打开期间快捷键是否误触发、其它 DPI、悬停交互（纯 `PostMessage` 的 `WM_MOUSEMOVE` 不触发 Slint 悬停 ⇒ 悬停面板仍只有交互桌面证据）、真实 `SendInput` 键盘路径（沙箱禁用，仅批次 171 p2 在交互桌面验过）；**批次 175 已加静态兜底**：`scripts/verify-slint-ui.mjs` 第 9 项要求全仓每个 `TextInput` 都处于 `key-pressed` 收 `Key.Escape` 并调 `root.*cancel*()` 的 `FocusScope` 内（单测 9 条，见 §6.12.5 批次 175 证据段） |

| 默认入口未切换到原生壳（批次 184 记录） | 5.1.4 仍默认走 Tauri + WebView2 的 Vue 界面；Slint 原生壳（`--native-ui` / 「FluxFile 原生界面」快捷方式）是可选第二入口，所以普通启动仍有多个 WebView2 子进程、单个 renderer 约 344 MB（整棵进程树约 786 MB WS）。切换默认入口之前需先实测原生壳内存并补齐功能缺口（设置占位分类、Vue 隐藏路由能力等），详见 §6.12.5 批次 184 证据段 |
| 原生壳内存与进程数未实测（批次 184 记录，**批次 185 已实测闭合**） | 批次 185 隔离沙箱实测：`--native-ui` 为 1 个进程（无 WebView2 子进程）、WS 78.1 MB / Private 24.3 MB、Handles 479；对比默认 Vue + WebView2 的 7 进程 / WS 约 785.6 MB / Private 约 728.3 MB；只测空闲启动后 4 s / 12 s / 20 s 三个采样点，负载与长时间泄漏未测，见 §6.12.5 批次 185 证据段 |
| 默认入口未切换至原生壳（批次 185 评估：暂不切换） | 原生壳内存收益明确（WS 约 -90%、Private 约 -96.7%、进程 7 → 1），但 P0 缺口＝基础文件操作（上下文菜单仅 4 项，无新建文件夹 / 重命名 / 删除 / 复制 / 剪切 / 粘贴）与全局搜索界面缺失；保持 `FluxFile.lnk` 默认 Vue + WebView2 与 `FluxFile 原生界面.lnk`（`--native-ui`）可选并存，P0 → P1 补齐并真机验收后再复评，见 §6.12.5 批次 185 证据段 |
| 原生壳功能缺口清单（批次 185 产出，**批次 212 按盘上事实重估**） | 批次 185 的原始清单：P0＝基础文件操作、全局搜索界面；P1＝工具栏 #4 分享 / #5 状态中心 / #6 搜索无回调、多标签/工作区、设置 `extensions` / `experimental` 占位分类与扩展页面、应用更新/变更日志、归档只读浏览；P2＝快捷预览 / 打印视图 / 主页、本地化、图标主题 / 缩放 / 字体 / 视觉效果。**批次 212 重估（逐条盘上核对 `src-tauri/src/native_ui.rs` 与 `src-tauri/ui/**`）**：P0 两项**均已闭合**（右键菜单 10 项含新建文件夹 / 复制 / 剪切 / 粘贴 / 重命名 / 删除；全局搜索 `run_global_search` 已接线并有独立搜索页）；P1 中工具栏三按钮（批次 186）、多标签（批次 189）、扩展页（批次 192）、更新检查与变更日志（批次 190 / 193）、归档只读浏览与写操作（批次 191–208）**均已闭合**；**批次 212 新发现并闭合一项批次 185 未记录的缺陷**：左轨「快速访问」（`active-page == "dashboard"`）在批次 212 之前没有任何页面承接 ⇒ 点它内容区空白。**仍未闭合**：P2＝快捷预览（Vue `quick-view` 56 KB，独立窗口）、打印视图、主页（Vue `/home`）、原生壳本地化（文案硬编码中文）、图标主题 / 缩放 / 字体 / 视觉效果；**默认入口仍指向 Vue + WebView2**（原生壳需 `--native-ui`） |
| 原生壳基础文件操作与搜索的未闭合边界（批次 186 记录） | 本批只覆盖单文件 / 单目录的右键操作与搜索页基本链路；未验证：重命名对话框「清空既有文本」的文本注入（`backspaces` 对 Slint TextInput 无效，仅验证了对话框—输入—确认—落盘）、多选 / 拖拽 / 键盘快捷键触发菜单、空剪贴板粘贴的提示分支、搜索页分页与超大结果集性能、粘贴到不可写目录的失败 toast、删除到回收站后的还原；`cargo test --lib native_ui` 未单独跑（本轮仅跑前端门禁与 release 构建）；气泡打开时三按钮被遮罩吃掉沿用批次 141/143 证据未重验，详见 §6.12.5 批次 186 证据段 |
| 名称对话框「清空既有文本」（批次 187 已闭合） | 重命名 / 新建共用 `remote-name-dialog.slint`：打开并聚焦后自动 `select-all()` 全选预填文本（批次 187）；真机 b187b：不手动全选直接键入 `delta` + 确认 ⇒ `gamma.txt` 改名 `delta`；b187b 空剪贴板粘贴 toast「剪贴板为空」与 b187e 源不存在粘贴失败 toast「粘贴失败 / Source path does not exist: …」均通过。仍未覆盖：探针打不出 `"."`（OEM 句点）、拒绝 ACL 目录粘贴失败（枚举为空未命中，b187d 作废）、`file_operations.rs` 英文错误详情未本地化，详见 §6.12.5 批次 187 证据段 |
| 原生壳设置页 `extensions` / `experimental` 分类（**批次 188 已接入只读内容；写操作与市场源等未接入**） | 原生壳（`--native-ui`）设置页这两类此前只显示「尚未接入」占位卡；批次 188 接入：**拓展功能**列出 `user-extensions.json` 的 `installedExtensions`（名称 / `id · 版本` / 描述 / 已启用徽标），「刷新」重读注册表，「打开扩展目录」切导航器 `navigate_to` + toast「已打开扩展目录」；**实验性**只读显示默认文件管理器可用 / 是否当前，以及 MCP 档位（读 `mcp-access.json` 的 `mode`：`readOnly`→只读 / `writable`→可写 / `askEachTime`→每次审批 / 其余→关闭），「刷新」重读。真机证据 `_acceptance/b188-native-settings/`（`b188-extensions.png` 3 扩展、`b188-experimental.png` 不是默认 + 只读）与 `_acceptance/b188-native-settings-b/`（两分类刷新、`b188b-openeddir.png` 扩展目录 5 项 + toast）。**未接入（设计只读，原生壳无 `AppHandle`）**：扩展启用 / 停用 / 安装 / 卸载、市场源、扩展设置、MCP 开关与端口、默认文件管理器切换；扩展目录不存在的错误 toast 分支与零扩展空态未做真机轮（空态 / 损坏注册表有单测 `extension_rows_tolerate_an_empty_or_broken_registry`） |
| 原生壳多标签栏（**批次 189 已接入；未持久化等边界**） | 标签栏位于 `navigator-page.slint` 顶部（`tab-bar.slint`，高 32px），每枚芯片 180px（标题 + 关闭 `×`）、右侧 44px `+`；新建 / 切换 / 关闭由 `native_ui.rs` 改写 `NavState` 并 `refresh_view`，最后标签不可关闭；路径 Combobox `trigger-y` 已加 `Metrics.tab-height`（`app-shell.slint:1431`）避免遮挡。真机 `_acceptance/b189-native-tabs/`（`b189-tabs3.png` 3 枚第 3 枚激活、Combobox 下移；`b189-select0.png` 切换；`b189-closed1.png` / `b189-oneleft.png` 关闭；`b189-lastkept.png` 与 oneleft 同哈希；`b189-newagain.png` 再新建）。**未闭合**：标签状态不持久化（重启回单标签为推断，未验重启）；归档页打开时覆盖标签栏；未做拖拽重排 / 中键关闭 / 溢出滚动；标签数上限与 4 枚以上行为未测；未接标签右键菜单 | 
| 原生壳设置「关于 → 更新日志」变更日志页（**批次 190 已接入只读浏览；多语言与在线检查未接入**） | `--native-ui` 设置关于卡「更新日志」进入 `changelog-page.slint`（`active-page == "changelog"`），左侧版本列表、右侧标题 + 正文，默认选中最新的 5.1.4，数据来自内嵌 `BUNDLED_CHANGELOG`（`public/changelog/ch/changelog.md`，不联网）；`b190-changelog.png` / `b190-entry2.png` / `b190-back.png`（与 `b190-about.png` 同字节 93,541）证明进页 / 切版本 / 返回关于。**未闭合**：只内嵌中文 `ch` 条目，未接 17 语言包里的其他语言 changelog；不联网（**批次 193 已接「手动检查更新」与「查看发布页」**，见下一行）；Markdown 仅清理后纯文本渲染，无富文本；长正文滚动区间、键盘切版本未验 |
| 原生壳在线更新检查（**批次 193 已接手动检查；失败分支未真机 / 无自动轮询 / 无安装包下载**） | 设置页「关于」分类的「在线更新」区：点「检查更新」异步联网查版本（后端 `app_updater::check_for_updates`，主源 `https://www.aiec.fun/fluxfile/version.json` ＋ GitHub releases 兜底），状态行回写「已是最新版本（X）」/「发现新版本 X（来源 Y）」/「检查失败：…」并弹 success / error toast；发现新版本时「查看发布页」（交给系统浏览器，外链白名单只放行 `github.com/kizemo/FluxFile` 与 `www.aiec.fun`）与「查看更新说明」（进批次 190 的内嵌变更日志页）两个按钮出现；后台线程 ＋ `slint::invoke_from_event_loop` 回写，重复点击会被忽略。**未闭合**：失败分支（网络不通 / 站点不可达）没有强制失败的开关 ⇒ 未做真机，只由单测 ＋ 代码路径覆盖；只手动触发，无启动自检 / 定时轮询 / 冷却持久化；不下载不安装安装包（原生壳无 `AppHandle`，推不了 Tauri 事件进度）⇒ 交给浏览器；「发现新版本」分支的布局与两个按钮的点击行为未真机（线上版本 5.1.3 低于本地构建版本 5.1.4，真机必然走「已是最新」）；新增文案硬编码中文，未接 17 语言包；更新说明纯文本、截断 160 字符 | 
| 原生壳归档只读浏览页（**批次 191 已接入 `.zip` 真机；预览已于批次 195 闭合；解压写操作已于批次 196 闭合（`.7z` / `.tar` 与远程行双击已于批次 194 闭合）；`.rar` 与归档错误边界已于批次 199 闭合；`.zip` / `.rar` 的解压写操作已于批次 200 闭合**） | 双击（组件内 400ms 自检，替代 Flickable 内失效的原生 `double_clicked`）导航器可浏览归档进入 `archive-page.slint`（顶栏「返回」「上级」+ 归档名 + 内部路径 +「归档」徽标（批次 204 起右侧另有「重命名」「删除」「解压到同名文件夹」「解压到…」四个动作按钮；批次 205 起再加「新建目录」按钮，共五个动作按钮）），点目录行进子目录、点文件行 toast「暂不支持预览」、根目录再点「上级」退出归档、点「返回」回导航器；`_acceptance/b191-archive/` 的 `b191-archive1.png` / `b191-infolder.png` / `b191-filetoast.png` / `b191-up.png` / `b191-upback.png` / `b191-reopen.png`（与 archive1 同哈希）/ `b191-returned.png`。**未闭合**：**`.rar` 已于批次 199 真机闭合**（列表 ＋ 预览）；**损坏 / 加密 / 空归档的错误分支已于批次 199 真机闭合**（三则中文错误提示逐字锁定）；只读文本预览已闭合（批次 195）；**预览的边界分支已闭合（批次 197：二进制 / 空文件 / 超长截断 / GBK 四类真机截图与提示文案锁定，见 §6.12.5 批次 197 证据段）**；**解压写操作已闭合（批次 196：目标目录选择 ＋ 整包 / 选区 / 同名文件夹三条路径 ＋ 覆盖确认，见 §6.12.5 批次 196 证据段）；批次 200 已把写操作补到 `.zip` 与 `.rar`（整包 / 选区 / 同名文件夹 / 覆盖确认条与「取消 ⇒ 零写入」/ 失败分支五类真机取证，见 §6.12.5 批次 200 证据段）**；**批次 204 已接入归档内「重命名 / 删除」（写回归档本体；zip 与 tar 家族支持，加密 / 7z / rar / 单文件压缩明确中文拒绝，见 §6.12.5 批次 204 证据段）**；**批次 205 已接入归档内「新建目录」（写回归档本体；zip 与 tar 家族支持，同名冲突 / 非法名 / 加密 zip / 7z / rar / 单文件压缩明确中文拒绝，见 §6.12.5 批次 205 证据段）**；仍无拖出；**批次 199 已把格式家底与错误边界补齐**：`.zip` 全链路、`.rar` 列表 ＋ 预览、损坏 / 0 字节 / AES-256 加密 zip 三则中文错误提示逐字锁定（见 §6.12.5 批次 199 证据段）；归档页覆盖导航器标签栏；**批次 195 已把归档页行语义统一为「单击选中 / 双击打开」并接上只读文本预览抽屉**（**批次 197 已把预览的边界补齐**：二进制 / 空文件 / 超长截断 / GBK 四类各有真机截图与逐字锁定的提示文案；正文上限 8 K 字符 ＋ 500 行，提示文案由后端生成；**预览分页已于批次 198 闭合**（抽屉顶部翻页条：上一页 / 下一页 ＋ 居中「第 X/Y 页 · 共 N 行」；一页 8 K 字符 **或** 500 行双预算、字符预算先到时行中切分，翻页不重读归档；读取上限 4 MB，见 §6.12.5 批次 198 证据段））（双击文件条目 → 抽屉显示文件名 / 大小 / 编码 / 正文，点「关闭」回列表且选中态保留）；`remote-page.slint` 行已于批次 194 迁移到 TouchArea 内 400ms 窗口自检并真机验通；网格卡片双击仅有代码与 Slint 门禁、未单独真机轮；b191 轮截图底部黑带为窗口越屏的采集伪影（见 §6.12.5 批次 189–191 证据段）；**批次 202 已闭合密码链的剩余格式与路径**：7z 加密头 / 7z 加密条目 / rar5 成员加密 / zip 传统 ZipCrypto 四类夹具的密码对话框与预览真机通过，r6 把「解压到…」自定义目标目录 `out202` 的路径对话框 ＋ 解压密码框 ＋ 错密码重试 ＋ 2 项落盘跑通（见 §6.12.5 批次 202 证据段）；**批次 203 已把四类加密样本（7z 加密头 / 7z 加密条目 / rar5 成员加密 / zip 传统 ZipCrypto）的解压写盘补齐真机（r1–r5），并补上绝对路径目标目录与「目标文件夹不存在」校验提示的取证**（见 §6.12.5 批次 203 证据段）；**批次 204 已把归档内重命名 / 删除接上并真机取证（zip 改名 + 删除、tar 改名 + 删目录、空名 / 冲突拒绝、Escape 关框与取消、加密 7z 拒绝，见 §6.12.5 批次 204 证据段）**；**批次 205 已把归档内「新建目录」接上并真机取证（zip 根 / 子目录新建 + 同名冲突拒绝、tar.gz 根 / 子目录新建、加密 7z 拒绝且归档不变、错误长句两行完整显示，见 §6.12.5 批次 205 证据段）** |
| 原生壳扩展详情页（**批次 192 已接入只读详情；写操作与市场等未接入**） | 设置页「拓展功能」分类点已安装扩展行进入 `extension-page.slint`（`active-page == "extension"`）：顶部 48px 栏「返回」+ 扩展名 + `id · 版本 x` + 「已启用 / 已停用」徽标，正文为只读滚动文本（描述 / 发布者 / 许可证 / 分类 / 权限 / 激活事件 / 贡献命令 / 仓库 / 本地来源 / 安装时间 / 自动更新），点「返回」回设置页「拓展功能」分类；数据来自 `user-extensions.json` 的 `installedExtensions`，不写回注册表。**未接入（设计只读，原生壳无扩展运行时 / iframe）**：启用 / 停用 / 安装 / 卸载 / 扩展设置、扩展市场、Vue 详情页的 iframe 贡献界面；注册表读不到 / 找不到扩展的错误 toast 分支未做真机轮（`extension_detail_tolerates_missing_fields_and_unknown_ids` 有单测） |
| 原生壳归档密码输入（**批次 201 zip AES-256 真机；批次 202 把 7z 加密头 / 7z 加密条目 / rar5 成员加密 / zip 传统 ZipCrypto 四类夹具的密码对话框与预览补齐真机，并跑通「解压到…」自定义目标目录 `out202` 的密码链；批次 203 把四类样本的解压写盘补齐真机（r1–r5，含绝对路径目标目录 / 不存在目录提示）**） | `archive-password-dialog.slint` 512×224 窗口层掩码对话框：打开即聚焦输入框（`FocusScope` 收 Escape ⇒ 取消；`TextInput.accepted` ⇒ 确认）；打开归档 / 预览条目 / 解压三条路径都接密码（`NavState.archive_password` ＋ `PendingPassword`）；错密码 ⇒ 错误行「密码不正确，请重新输入。」＋输入框清空＋对话框保持打开可重试；「取消」/ X / 点遮罩关闭并放弃本次操作；密码只留内存、不落盘、随归档返回 / 关闭清空；AES zip 列目录走 `by_index_raw` ⇒ 无需密码即可浏览条目名，读条目数据走 `by_index_decrypt`；7z / rar / zipcrypto 的密码传递链已由 b202 单测与真机证明；同一次打开内缓存的密码在后续解压 / 预览复用（不再二次弹框）；见 §6.12.5 批次 201 / 202 / 203 证据段 |

#### 6.12.7 可点元素机器清单（`npm run verify:scrim` 对账用）

> 这一张表是 §6.12 的**机器对账面**，不是第二份清单：它是 §6.12.3 / §6.12.4 的索引，数字必须与 `src-tauri/ui/**/*.slint` 里的 `TouchArea` 声明数一致。门禁 `npm run verify:scrim`（脚本 `scripts/verify-scrim-coverage.mjs`）每次提交前重算一次：① 遮罩仍只有两段；② 左轨段宽仍是 `root.sidebar-width`；③ 标题栏段仍在窗口动作按钮之前收口；④ §6.12.1 的几何数字与代码一致；⑤ §6.12.2 的两条规则与 §6.12.1 同边；⑥ §6.12.3 的元素数与源码一致；⑦ 本表的声明数与源码一致；⑧ 本表每一行的「对应条目」引用都能在 §6.12.3 / §6.12.4 里找到。
> **「TouchArea 声明数」是声明级口径**：`for` 循环里的 `TouchArea` 只算 1 条声明（但代表 5 个元素），组件模板里的 `TouchArea` 也只算 1 条声明（但会被实例化多次）⇒ 元素级口径见 §6.12.3，声明级口径见本表，两者由门禁 C6 交叉验证。

<!-- scrim-inventory:start -->
| 文件 | TouchArea 声明数 | 覆盖类别 | 对应条目 |
| --- | --- | --- | --- |
| `src-tauri/ui/app-shell.slint` | 3 | 遮罩两段 ＋ 菜单底板 | §6.12.1 |
| `src-tauri/ui/components/archive-page.slint` | 2 | 内容区 | §6.12.4 归档浏览页 |
| `src-tauri/ui/components/archive-password-dialog.slint` | 5 | 内容区 | §6.12.4 归档密码对话框 |
| `src-tauri/ui/components/changelog-page.slint` | 2 | 内容区 | §6.12.4 变更日志页 |
| `src-tauri/ui/components/combobox.slint` | 1 | 内容区 | §6.12.4 地址栏字段 |
| `src-tauri/ui/components/context-menu.slint` | 1 | 内容区 | §6.12.4 弹出菜单 |
| `src-tauri/ui/components/dashboard-page.slint` | 2 | 内容区 | §6.12.4 快速访问页 |
| `src-tauri/ui/components/drive-row.slint` | 1 | 内容区 | §6.12.4 驱动悬停面板 |
| `src-tauri/ui/components/drives-nav-panel.slint` | 1 | 内容区 | §6.12.4 驱动悬停面板 |
| `src-tauri/ui/components/dropdown-trigger.slint` | 1 | 内容区 | §6.12.4 弹出菜单 |
| `src-tauri/ui/components/extension-page.slint` | 1 | 内容区 | §6.12.4 扩展详情页 |
| `src-tauri/ui/components/file-browser-address-bar.slint` | 5 | 内容区 | §6.12.4 地址栏字段 |
| `src-tauri/ui/components/file-browser-grid-card.slint` | 1 | 内容区 | §6.12.4 文件行 |
| `src-tauri/ui/components/file-browser-grid-view.slint` | 1 | 内容区 | §6.12.4 空白 |
| `src-tauri/ui/components/file-browser-list-view.slint` | 2 | 内容区 | §6.12.4 文件行 |
| `src-tauri/ui/components/file-browser-tree-view.slint` | 2 | 内容区 | §6.12.4 目录树项 |
| `src-tauri/ui/components/file-browser-status-bar.slint` | 3 | 内容区 | §6.12.4 状态栏 |
| `src-tauri/ui/components/modal-dialog.slint` | 5 | 内容区 | §6.12.4 模态对话框 |
| `src-tauri/ui/components/network-mount-dialog.slint` | 7 | 内容区 | §6.12.4 网络驱动器挂载对话框 |
| `src-tauri/ui/components/nav-rail-item.slint` | 1 | 左轨壳层 | §6.12.3 #7-#13 |
| `src-tauri/ui/components/nav-sidebar.slint` | 2 | 左轨壳层 | §6.12.3 #7-#13 |
| `src-tauri/ui/components/navigator-page.slint` | 1 | 内容区 | §6.12.4 空白 |
| `src-tauri/ui/components/number-stepper.slint` | 2 | 内容区 | §6.12.4 设置页 |
| `src-tauri/ui/components/personal-nav-panel.slint` | 1 | 内容区 | §6.12.4 个人资料悬停面板 |
| `src-tauri/ui/components/personal-row.slint` | 1 | 内容区 | §6.12.4 个人资料悬停面板 |
| `src-tauri/ui/components/popup-list.slint` | 1 | 内容区 | §6.12.4 弹出菜单 |
| `src-tauri/ui/components/remote-conflict-dialog.slint` | 5 | 内容区 | §6.12.4 远程覆盖冲突对话框 |
| `src-tauri/ui/components/remote-connection-form.slint` | 10 | 内容区 | §6.12.4 远程连接表单 |
| `src-tauri/ui/components/remote-delete-confirm.slint` | 4 | 内容区 | §6.12.4 删除确认面板 |
| `src-tauri/ui/components/remote-hostkey-dialog.slint` | 4 | 内容区 | §6.12.4 宿主机密钥确认框 |
| `src-tauri/ui/components/remote-name-dialog.slint` | 4 | 内容区 | §6.12.4 远程条目名称对话框 |
| `src-tauri/ui/components/remote-remove-failures-dialog.slint` | 3 | 内容区 | §6.12.4 远程删除部分失败清单 |
| `src-tauri/ui/components/remote-nav-panel.slint` | 4 | 内容区 | §6.12.4 远程悬停面板 |
| `src-tauri/ui/components/remote-page.slint` | 9 | 内容区 | §6.12.4 远程页 |
| `src-tauri/ui/components/remote-row.slint` | 3 | 内容区 | §6.12.4 远程连接行 |
| `src-tauri/ui/components/search-page.slint` | 3 | 内容区 | §6.12.4 全局搜索页 |
| `src-tauri/ui/components/settings-page.slint` | 5 | 内容区 | §6.12.4 设置页 |
| `src-tauri/ui/components/tab-bar.slint` | 3 | 内容区 | §6.12.4 标签栏 |
| `src-tauri/ui/components/toast-card.slint` | 1 | 内容区 | §6.12.4 提示 toast |
| `src-tauri/ui/components/toggle-switch.slint` | 1 | 内容区 | §6.12.4 设置页 |
| `src-tauri/ui/components/view-mode-switch.slint` | 2 | 内容区 | §6.12.4 视图模式切换 |
| `src-tauri/ui/components/window-toolbar.slint` | 3 | 标题栏壳层 | §6.12.3 #1-#6 |
<!-- scrim-inventory:end -->

**批次 195 inventory 复核**：预览抽屉的「关闭」按钮复用 `archive-page.slint` 已有的 `PageButton`，**未新增 `TouchArea` 声明** ⇒ `archive-page.slint` 仍 2、`remote-page.slint` 仍 9、全仓仍 112，本批 inventory 无改动（`SCRIM_OK files=40 touchareas=112 shell=13 inventory=40 rail=54 rightEdge=138`）。

---

## 7. 布局与视图模式

### 7.1 侧栏 / 标签 / 分栏

| 项 | 值 | 出处 |
| --- | --- | --- |
| 左侧图标轨宽 | `42px`（**硬约束**） | `vars.css:21`；`afm-themes.ts:24-26` |
| 侧栏展开态 | `.nav-sidebar--expanded` 类切换 | `nav-sidebar.vue:776` |
| 侧栏四段结构 | header（含 logo `:788-801`）→ items（`:802`）→ spacer（`:1066`）→ footer（`:1073`） | `nav-sidebar.vue` |
| 侧栏图标 | `nav-sidebar-item-icon`（`:829`、`:872`、`:918`、`:957`、`:1006`、`:1044`、`:1087`、`:1119`） | 同上 |
| 侧栏展开浮出面板 | 快速访问（`nav-sidebar__quick-access-tooltip` `:842`）、个人目录（`:931`）、远程（`:970`）、磁盘（`:1019`） | 同上 |
| 快速访问面板宽 | `300px` | `vars.css:26` |
| 标签栏 | `src/modules/tab-bar/tab-bar.vue`；单标签 `tab/tab.vue`；拖拽排序 `tab-draggable/tab-draggable.vue` | 文件存在 |
| 标签宽度 | `min 100px` / `max 280px`（双标签组时下限翻倍） | `vars.css:111-115` |
| 标签高 | `calc(48px - 16px)` = 32px | `vars.css:58` |
| 分栏 | 导航器支持 1/2/3 个 `__pane`（`navigator.vue:1943`、`:1966`、`:1982`、`:2130`、`:2153`、`:2169`）；`toggleSplitView` 快捷键 | `navigator.vue`；`shortcuts.ts:242-247` |
| 可拖拽分隔条 | ① `navigator-page__info-panel-handle`（`:2033`）② `src/components/ui/resizable/resizable-handle.vue` ③ `info-panel-resizable-layout.vue` ④ `info-panel-drawer-layout.vue` | 同上 |
| 信息面板宽 | `280px`，可拖拽 | `vars.css:30-31` |

### 7.2 视图模式与密度档位

| 项 | 值 | 出处 |
| --- | --- | --- |
| 列表视图行高（媒体行，四档） | small `48` / medium `64` / large `80` / xlarge `96` | `file-browser-thumbnail-sizes.ts:115`、`:126`、`:137`、`:148` |
| 列表行高（含说明行） | `62` / `78` / `94` / `110` | 同上 `:116`、`:127`、`:138`、`:149` |
| 列表缩略图边长（四档） | `32` / `48` / `64` / `80` | 同上 `:114`、`:125`、`:136`、`:147` |
| 列表目录/非媒体行高 | **四档同值 `64`**（不随缩略图档缩放） | `file-browser-thumbnail-sizes.ts:108`（`LIST_FILE_ENTRY_HEIGHT`） |
| 列表目录行高（含说明） | `78` | `:110` |
| 网格媒体卡高（四档） | `120` / `180` / `240` / `300` | `:119`、`:130`、`:141`、`:152` |
| 网格目录卡高 | **四档同值 `52`** | `:49`（`GRID_DIR_ENTRY_HEIGHT_FLOOR`）、`:63` |
| 网格非媒体文件卡高 | **四档同值 `86`** | `:92-94`（`GRID_FILE_ENTRY_HEIGHT`） |
| 网格最小列宽（四档） | `170` / `225` / `300` / `420` | `:122`、`:133`、`:144`、`:155` |
| 运行时注入 CSS 变量 | `--navigator-list-view-entry-height` / `--navigator-grid-view-entry-height` / `--navigator-grid-view-dir-entry-height` / `--navigator-grid-view-file-entry-height` | `:266-280` |
| 静态兜底值（**注入未生效时的信号**） | `42px` / `120px` / `52px` / `86px` | `vars.css:39-57`；语义说明 `vars.css:39-48`（42 与 64 的差 = 注入是否生效的判据） |
| 字号档对高度的影响 | 高度 = base + `1.5 × offset × 文本行数`（一行 / 两行两种） | `file-browser-thumbnail-sizes.ts:179-231` |
| 不随字号缩放的量 | `listThumbnailPx`、`gridEntryHeight` | `file-browser-thumbnail-sizes.ts:202-206` |
| 大图视图 | `file-browser-photos-view.vue`（第三种视图） | `src/modules/navigator/components/file-browser/file-browser-photos-view.vue` |
| 视图过滤 | `src/utils/view-filter.ts`、`src/stores/runtime/view-filter.ts` | 文件存在 |

> ⚠️ **兜底值 42px 是刻意保留的诊断信号**（`vars.css:39-48`）：如果 Slint 侧把兜底改成 64，这个「注入有没有生效」的判据就被永久抹掉了。Slint 侧没有运行时注入的概念，但**列表行高必须按四档 48/64/80/96 走**，不能沿用 42。

### 7.3 排序与列

| 项 | 说明 | 出处 |
| --- | --- | --- |
| 排序表头高 | `36px` | `vars.css:37` |
| 排序控件 | `navigator-layout-sort-controls.vue` | `src/modules/navigator/components/navigator-toolbar-actions/` |
| 可编辑列 | `file-browser-list-columns-editor.vue`（含 `blur(24px)`，`file-browser-list-columns-editor.vue:280`） | 同上 |
| 列表头 | `file-browser-list-header.vue` + `file-browser-list-header-cell.vue` + `file-browser-list-sortable-column.vue` | 同上 |
| 列表头配色 | `--list-header-bg` / `--list-header-border` / `--list-header-foreground` | `tokens.css:73-75` |

---

## 8. Slint 1.16 等价映射与风险表

### 8.1 总体映射

| 能力 | Slint 1.16 对应手段 | 判定 | 代价 / 风险 | 建议做法 |
| --- | --- | --- | --- | --- |
| 颜色令牌 | 主题结构体 + 属性（`@theme` / 样式属性） | **可直接做** | 无 | 把 §2.1 的 75 个颜色令牌映射成两个主题结构体（light/dark），AFM 5 套主题作为 5 个变体；accent 作为运行时覆盖层（对应「后写覆盖先写」语义，`use-theme.ts:253-259`） |
| CSS 变量 → 主题 | 同上 | **可直接做** | 无 | 保留「基础明暗 + 主题覆盖 + accent 覆盖」三通道，顺序必须与 `use-theme.ts:256-258` 一致 |
| 深色模式切换 | 切换主题属性 | **可直接做** | 缺 View Transition 的圆形扩散动画 | 圆形 `clip-path` 扩散在 Slint 侧无原生等价；可用一个圆形半透明遮罩做 500ms `ease-in-out` 扩散近似（`use-theme.ts:25`、`:111-144`），或直接切换（属 §1.2「允许实现差异」） |
| 圆角矩形 | `Rectangle` 的圆角属性；若无则用 `Path` 绘制圆角矩形 | **需核验**（1.16 是否给 `Rectangle` 提供 `border-radius`） | 低 | 若无原生圆角，用 `Path` 的三次贝塞尔生成圆角矩形，统一封装一个 `rounded_rect()` 辅助函数，参数取自 §2.5 五个档位 |
| 阴影 | 无原生 `box-shadow` | **需近似** | 多层柔和阴影（`--shadow-md` 三层、`--shadow-lg` 三层）无法一次绘制 | 方案 A：预渲染 PNG（每主题 1 张）；方案 B：分层半透明矩形叠加 3 层（简单阴影）/ 用 `Path` 画模糊轮廓；建议 A，因为阴影只在卡片与设置区块出现，数量有限 |
| `inset` 左边条 / 上边线 | 画一条 2px / 4px / 1px 实色矩形 | **可直接做** | 极低 | 直接画实色矩形；注意项目惯例是「不占布局」（`afm-themes.css:13`），Slint 侧用绝对定位叠层实现 |
| 渐变 | Slint 1.x 无通用渐变画刷（**需核验 1.16**） | **需核验** | 低 | 源码中渐变使用极少（§2.9），可用多段纯色条近似，或 femtovg shader |
| `backdrop-filter` 毛玻璃 | **无原生 backdrop-filter** | **需自定义 / 需近似**（最高风险，详见 §8.2） | 高 | 见 §8.2 |
| 文本排版 | Slint 自带排版（femtovg / Skia 后端），Windows 上通常走 winit + femtovg | **需近似** | 中 | 字体度量与 Chromium 不同 ⇒ 行高、截断位置、基线会差几个百分点。缓解：① 所有行高用「字号 × 1.5」的显式值而不是自动行高；② 中文优先用系统字体（微软雅黑），避免内嵌字体（内存约束，见 §5.3）；③ 验收时按 §1.2「允许近似」判 |
| 字体加载 | `FontDatabase` 注册系统字体；自定义字体需 `unstable-fontique-08` | **需核验** | **高**（内存） | 胖原型实测注册 msyh.ttc 即吃 **19,704,352 B / 2 families**，占约 19 MB（`docs/open-items-2026-11-24.md:8`）。100 MB 预算下**必须**用系统字体，不注册 msyh.ttc |
| 内联 SVG 图标（Lucide） | 转 PNG 资源，或用 `Path` 构造 | **需自定义 / 需近似** | 中 | 方案 A：构建期把用到的 Lucide 图标批量转成 PNG（含 19/24/25/28/48 多档），零运行时开销（推荐，契合内存预算）；方案 B：用 `Path` 描边绘制 SVG path 数据（体积小但需写 path 解析/缩放逻辑） |
| 滚动条 | `ScrollView` 不提供可定制滚动条外观 | **需近似** | 低 | 用系统默认滚动条（§1.2 已允许）；若必须一致，自绘 8px 轨道 + `--scrollbar-thumb` 色块（`tokens.css:59-61`） |
| 列表虚拟化 | Slint 无内建虚拟列表 | **需自定义** | 中 | 现有 Vue 版用虚拟滚动（`file-browser-list-view.vue` 41 KB）。Slint 侧需自建：固定行高 + `for` 循环取窗口 + 滚动偏移裁剪；行高四档已知（§7.2），实现不难但必须自己踩「滚动条滚不到底」这个坑 |
| 网格布局 | `GridLayout` | **可直接做** | 低 | 最小列宽 170/225/300/420 → 按容器宽算列数 |
| 拖拽分隔条 | 指针事件 | **可直接做** | 低 | 复用 `resizable-handle.vue` 的交互语义 |
| 浮层（弹窗/菜单/提示） | 原生窗口 or 同一窗口内覆盖层 | **需核验** | 中 | Slint 的 Popup 窗口是独立 OS 窗口，无法做「父窗口内毛玻璃」。若坚持毛玻璃 ⇒ 必须在同一窗口内自绘覆盖层（放弃独立窗口的自动聚焦/置顶） |
| Toast | 覆盖层 | **可直接做** | 低 | z 序放最上（对应 z-index 60） |
| 右键菜单 | 指针事件 + 覆盖层 | **可直接做** | 低 | 需自绘菜单项、快捷键列、分隔线、子菜单 |
| 命令面板 | 覆盖层 | **可直接做** | 低 | `src/components/ui/command/*` 10 个子件 |
| 快捷键 | 全局键盘事件 | **可直接做** | 中 | 需复刻「action-id 优先、legacy 兜底」的持久化与迁移（`src/core/actions/shortcut-bindings.ts:73-107`），否则老用户快捷键丢失 |
| 表格/列表虚拟化 + 拖放 | 指针事件 | **需自定义** | 中 | 拖放浮层带 `blur(12px)`（`file-browser-drag-overlay.vue:70`）⇒ 同样受 §8.2 限制 |
| 进度/骨架屏 | 动画属性 | **可直接做** | 低 | 旋转 1s linear infinite；骨架脉冲 2s `cubic-bezier(0.4,0,0.6,1)`（`main.css:235-241`） |
| 视频背景（mp4） | 无原生视频播放 | **需自定义** | 中 | `src/assets/media/source-backgrounds/` 有 3 个 mp4（合计约 16.7 MB）。要么放弃视频背景（属 §1.2「允许实现差异」需用户确认，见 §9），要么接外部播放器（复杂度高） |
| 扩展 iframe 嵌入 | Slint 无 iframe | **Slint 做不到** | 高 | `/extension/:fullPageId` 路由与扩展全屏页（`routes.ts:38-43`）依赖 iframe 加载扩展 HTML。Slint 侧只能：① 放弃扩展全屏页能力；② 用 `WebView`/`wry` 之类再嵌一层浏览器（等于把 WebView2 内存又请回来，与 100 MB 预算冲突）。**必须由用户拍板**（§9 Q1） |
| 全局滤镜（亮度/对比度） | 逐元素着色 | **需近似** | 低 | `body { filter: brightness/contrast }`（`main.css:31-43`）在 Slint 侧要逐控件补偿，代价高；可近似为「全局降低不透明度叠加一层」 |
| 融合背景（infusion） | `blur` 滤镜链 | **需近似** | 中 | `src/components/ui/infusion/infusion.vue` 对媒体做 blur/contrast/brightness 链式滤镜 |

### 8.2 最高风险项：毛玻璃（backdrop-filter）

**现状**：全仓 **37 处** `backdrop-filter`（§2.8）。Slint **没有**原生 backdrop-filter（它是「对已渲染内容做后处理」，Slint 的绘制模型不提供这种合成）。

候选方案对比：

| 方案 | 做法 | 视觉还原度 | 性能 | 内存 | 风险 |
| --- | --- | --- | --- | --- | --- |
| **A. 背景快照 + blur** | 把浮层下方区域渲染成 `Image`，用 `slint::graphics::Image` 做 blur，再作为浮层底 | 中高（模糊半径可调） | 胖原型实测软件 box blur（333×1050 物理、radius 12）**6.135 ms / 帧（blob 模式）、6.700 ms / 帧（system 模式）** | 快照本身是离屏缓冲，按浮层面积算，浅色小浮层可接受 | 需自写 box blur（Slint 侧是否有可用的 `ImageFilter`/blur API **需核验 1.16**）；每帧成本随浮层面积线性增长 ⇒ 大浮层（如命令面板）可能掉帧 |
| **B. femtovg / 自定义 shader** | 用 Slint 的自定义着色器做背景采样 + 高斯模糊 | 高 | GPU 加速则快；软件渲染下等价于 A | 低 | Slint 1.16 的 shader API 与自定义渲染管线能力**需核验**；维护成本高 |
| **C. 半透明纯色近似** | 用 `hsl(var(--popover))` 的 alpha 直接铺 | 低（失去模糊层次） | 最好 | 最低 | 暗色下 `--popover` 本身带 `60%` alpha（`tokens.css:97`）⇒ 「无模糊」的观感在暗色主题下差距最小；浅色主题差距最大 |

**建议**：
1. **默认走 C**（半透明纯色），把 `--backdrop-filter-blur: 32px` 降级为「不透明度提升」的可调项；
2. 只对**面积小**的浮层（Tooltip、Dropdown、ContextMenu、Select、Combobox、Toast 卡片）走 **A**（快照 + blur），把 6–7 ms 的成本限制在小面积上；
3. 大面积浮层（对话框遮罩 8px、命令面板、扩展详情 20px）走 C；
4. 无论选哪个，都要在 §1.3 的验收矩阵里**单独列一行**对比浅色主题（差距最明显）下 Popover / Dialog / Toast 三个代表。

**GPU 渲染实测对毛玻璃方案的影响（2026-12-22 深夜，handoff §11.5）**：GPU/OpenGL 版实测 真实尺寸 3888×2164 下 **≈60.1 次/秒**（软件渲染只有 ≈37.5 次/秒）、负载段 CPU **≈0.37 核**（软件 ≈1.28 核）、GPU 显存 +约 120 MiB ⇒ **方案 B（femtovg 自定义 shader）在 GPU 后端下「快」这一栏已被证实**；但 GPU 版峰值专用工作集 **199.9 MB**（软件版 136.3 MB；缩略图降到 128px 后软件 ≈80 MB 在预算内、GPU ≈144 MB 仍超）⇒ **若走默认软件渲染，方案 B 不可用（软件渲染下 B 等价于 A）**。因此三条候选与渲染后端是**成对选择**：

| 渲染后端 | 毛玻璃口径 | 帧率代价 | 内存代价 |
| --- | --- | --- | --- |
| 软件渲染（默认） | **C 半透明纯色** + 小浮层走 A | 小浮层 6–7 ms/帧 | 在 100 MB 预算内 |
| 软件渲染（默认） | B 自定义 shader | 软件下退化为 A | 同上，但大浮层仍掉帧 |
| GPU 渲染（可选） | B 自定义 shader | GPU 加速，帧率满 60 | **峰值 ≈144–200 MB，超预算** |

⇒ **默认口径建议：软件渲染 + C 为主 + 小面积浮层走 A**（与 §8.2 原建议一致，且已被本轮实测加固）。

**证据出处**：胖原型实测数据见 `docs/open-items-2026-11-24.md:8`（软件 box blur 333×1050 物理、radius 12、6.135/6.700 ms 每帧；blob 模式专用工作集 36.4 MB、system 模式 17.6 MB）。该文件同时记录「软件毛玻璃每帧约 6–7 ms 属可感知代价（仅核函数基准，未接真实管线）」⇒ **必须实测，不能只信基准**。GPU 版实测见 `docs/handoff-2026-12-22-fluxfile-b117-resource-usage.md` §11.5 与 `docs/open-items-2026-11-24.md` 顶部「批次 117 追加五」。

### 8.3 内存与视觉的取舍（供排期参考）

| 项 | 现状 | Slint 胖原型实测 | 出处 |
| --- | --- | --- | --- |
| 现有 Vue 整树内存 | 约 370 MB（超 100 MB 预算） | — | 用户口径 |
| Slint blob 模式（字体/资源内嵌） | — | 专用工作集 36.4 MB / WS 56.6 MB / 私有 37.7 MB | `docs/open-items-2026-11-24.md:8` |
| Slint system 模式（系统字体） | — | 专用工作集 17.6 MB / WS 38.7 MB / 私有 19.3 MB | 同上 |
| **Slint + GPU（OpenGL/femtovg）真实尺寸压测** | — | **峰值专用工作集 199.9 MB / WS 242.4 MB / 私有提交 330.4 MB；帧率 ≈60.1 次/秒；负载 CPU ≈0.37 核；GPU 显存 +约 120 MiB** | handoff §11.5 |
| 侧车 | — | 约 5.3 MB | 同上 |
| 启动耗时 | — | blob 2,420 ms / system 1,656 ms | 同上 |
| 字体 blob 占用 | — | 约 19 MB（msyh.ttc 2 families） | 同上 |
| 窗口尺寸（实测） | — | 2231×1265 物理 | 同上 |

> **结论**：视觉一致性与内存预算**不冲突**，前提是 ① 不内嵌字体（用系统字体）、② 媒体资源按需解码而非全量内嵌、③ 毛玻璃只在小浮层上做。**冲突点只有两个**：扩展 iframe 全屏页、mp4 视频背景。
>
> **2026-12-22 补充（GPU 闸门实测后）**：上表两行 Slint 基线是**软件渲染**口径。GPU 渲染把真实尺寸帧率从 ≈37.5 抬到 ≈60.1 次/秒、CPU 降约七成，**但峰值内存反而从 136.3 MB 涨到 199.9 MB**（+63.6 MB），缩略图降到 128px 后软件版 ≈80 MB 在 100 MB 预算内、GPU 版 ≈144 MB 仍超 ⇒ **默认后端定软件渲染，GPU 作为设置项可选的高性能模式**（切换需重启进程）。这条同时决定了 §8.2 毛玻璃的默认口径（软件渲染 ⇒ 只能走 C + 小面积 A）。

> **结论**：视觉一致性与内存预算**不冲突**，前提是 ① 不内嵌字体（用系统字体）、② 媒体资源按需解码而非全量内嵌、③ 毛玻璃只在小浮层上做。**冲突点只有两个**：扩展 iframe 全屏页、mp4 视频背景。

---

## 9. 未决问题清单（按影响大小排序）

| # | 问题 | 影响 | 为何需要用户/设计侧拍板 | 关联 |
| --- | --- | --- | --- | --- |
| **Q1** | **扩展全屏页（iframe）怎么办？** `/extension/:fullPageId` 依赖 WebView2 iframe 加载扩展 HTML。Slint 侧要么放弃该能力，要么再嵌一层浏览器（与 100 MB 预算直接冲突）。 | **最高**：涉及产品功能存亡，不是视觉问题 | 需用户在「保留功能（接受内存代价）」与「放弃功能」之间选 | `routes.ts:38-43`；`app.vue:44-59`；§8.1 末行 |
| **Q2** | **毛玻璃是否允许「半透明纯色」近似？** | **高**：影响 37 处浮层的观感 | 用户已要求「界面设计相同」，但毛玻璃是 Slint 结构性缺失，需明确「允许近似」的边界与验收豁免清单 | §8.2；§1.2 |
| **Q3** | **暗色主题下缺失覆盖的令牌要不要补齐？** `--moss` / `--terra` / `--family-*`（12 个）、`--icon-stroke`、`--list-header-*`、`--tab-idle-*` 在 `.dark` 里没有覆盖值，暗色沿用浅色值 | 中高：补齐＝与「原 UI 相同」冲突（会改变现有暗色观感）；不补＝复刻缺口 | 属于「保持原样」vs「顺手修正」的取舍，需明确 | `tokens.css:63-83` vs `:86-141`；§2.1.5 |
| **Q4** | **图标是否要求逐像素还原？** | 中：Lucide 是描边 SVG，Slint 转 PNG 会有抗锯齿差异 | 若允许 ±1px 与抗锯齿差异，实施成本大降；若要求逐像素，需改用 `Path` 矢量绘制 | §5.1；§1.2 |
| **Q5** | **mp4 动态背景是否保留？** 3 个 mp4 合计约 16.7 MB | 中 | 内存预算与功能取舍 | `src/assets/media/source-backgrounds/`；§8.1 |
| **Q6** | **字体是否统一用微软雅黑？** 现有 Web 版不内嵌字体、跟随系统；Slint 侧若要跨机器像素一致需内嵌（+19 MB） | 中 | 「跨机器一致」vs「内存预算」 | §5.3；§8.1 |
| **Q7** | **主题切换动画（500ms 圆形扩散）必须保留吗？** | 低中：Slint 无 View Transition 等价物 | 近似方案（圆形遮罩扩散）成本不高，但需要确认是否值得 | `use-theme.ts:25`、`:111-144` |
| **Q8** | **滚动条是否必须自定义外观？** | 低 | 系统默认滚动条成本最低 | `tokens.css:59-61`；§8.1 |
| **Q9** | **AFM 5 套品牌主题（428 条变量）是否全部要 1:1 还原？** | 低中：量大但机械 | 若只还原「经典暗色 + 一套 AFM」，工作量显著下降 | `afm-themes.ts:63-69`；`afm-themes.generated.ts` |
| **Q10** | **快捷键键位必须与现有完全一致吗？** | 低 | 键位可自定义，但「动作集合」必须一致 | §6.3 |

### 9.0 拍板结果（批次 152，用户逐组确认，2026-12-25）

> 下表为**已裁决**口径，实施时直接按此执行，不再回问。裁决依据：用户确认「功能等价、布局接近即可，不逐像素对齐」。

| # | 裁决 | 落地口径 |
| --- | --- | --- |
| Q1 | **原生壳内放弃扩展全屏页** | 原生壳不嵌浏览器层；默认入口仍是 WebView2 时该功能照旧可用 |
| Q2 | **毛玻璃允许「半透明纯色」近似** | 37 处浮层一律按半透明纯色实现，列入验收豁免清单 |
| Q3 | **暗色缺失令牌不补** | `--moss` / `--terra` / `--family-*` / `--icon-stroke` / `--list-header-*` / `--tab-idle-*` 复刻现有缺口 |
| Q4 | **图标允许 ±1px 与抗锯齿差异** | 用 PNG 转换，不改 `Path` 矢量绘制 |
| Q5 | **原生壳不保留 mp4 动态背景** | 3 个 mp4（约 16.7 MB）不进原生壳 |
| Q6 | **不内嵌字体** | 跟随系统字体，省 19 MB |
| Q7 | **不做主题切换圆形扩散动画** | 瞬时切换 |
| Q8 | **滚动条用系统默认** | 不自定义外观 |
| Q9 | **主题先做 3 套** | 经典暗色 ＋ 经典浅色 ＋ 1 套 AFM；其余 4 套按需再补 |
| Q10 | **快捷键动作集合一致、键位沿用现有默认** | 键位仍可自定义 |

配套裁决（同轮）：

- **页面覆盖方向**：旧版只有 navigator / dashboard / settings 三条路由，`personal` / `remote` / `drives` 在旧版是**侧栏悬停面板**而非整页。原生壳下一棒按「还原成侧栏悬停面板」推进，**不做整页**；首批做 `drives`。
- **`drives` 面板范围**：只做「标题 ＋ 数量 ＋ 盘符行（图标 / 盘符 / 名称）＋ 空态」；点击在导航器打开、中键开新标签、Esc / 左方向键关闭。**不做**容量条、挂载对话框、网络共享扫描（旧版面板里也没有）。
- **触发方式**：鼠标悬停展开；**地址栏建议气泡打开时不展开面板**（两个浮层互斥）。
- **验收节奏**：批量接线后**统一打包一次**做真机验收。

### 9.1 本次**未能从源码确认**的内容（明确列出，不隐瞒）

| 项 | 原因 |
| --- | --- |
| `src/modules/themes/registry.ts`（内置主题注册表，242 行 / 7,727 B） | 本次仍未读取；它与 `src/modules/themes/afm-themes.ts:63-108` 的主题注册表是什么关系（同一份注册表的两处副本，还是两个层次）待核 |
| `src/styles/afm-themes.css`（35.9 KB，700+ 行）里**全部**形状覆盖规则 | 本次只抓取了与圆角/阴影/毛玻璃/字体/图标色相关的行；**衬线小标题、彩色左边条、彩色图标块**等 `data-afm-theme` 作用域规则只抓到片段（`afm-themes.css:34-120`、`:151`、`:187-191`、`:473-481`、`:560-583`、`:592-607`、`:617-666`） |
| `src/styles/preflight.css` 第 71 行之后的 327 行（浏览器复位细则） | 只读了前 70 行；可能含 `focus-visible` / `::selection` / 表单控件样式 |
| `src/components/ui/**` 123 个原语的**逐个 props/variants/slots** | 只核对了目录与少数关键原语（button/dialog/toast/popover/context-menu）；`select` / `combobox` / `tabs` / `slider` / `switch` 的完整 props 未逐一记录 |
| 各业务对话框（改名、冲突、批量改名、比较同步等）的**内部布局** | 只记录了文件位置与遮罩模糊参数 |
| **禁用态（disabled）** 的统一视觉定义 | 源码中未找到统一令牌，各组件实现不同 ⇒ 需逐组件核对 |
| **全局 `:focus-visible`** 焦点环样式 | 源码中未找到统一定义 |
| Slint 1.16.1 的具体 API 能力 | 本机未编译验证 Slint 1.16.1；§8 中标注「需核验」的条目（`Rectangle` 圆角、渐变画刷、`ImageFilter`/blur API、shader 能力、`Style`/主题 API）必须在实现前用真实 1.16.1 文档或原型逐项确认 |
| `src/modules/global-search/global-search-view.vue`（37.9 KB）等大组件的内部区域构成 | 未逐一拆解 |
| 扩展主题（用户自装扩展提供的主题）的变量格式 | 走同一条内联变量通道（`use-theme.ts:248-250`），但扩展侧变量集未穷举 |

### 9.2 第二轮已补齐的条目（已从上表移出）

| 原未确认项 | 本轮结论 | 出处 |
| --- | --- | --- |
| `docs/brand/tokens/` 目录与 `scripts/build-tokens.mjs` 的实际内容 | **已确认**：真源 = `docs/brand/tokens/`（1 个 `core.json` + 7 个主题 JSON，DTCG 格式）；构建 = `scripts/build-tokens.mjs`（StyleDictionary）；产物 = `src/styles/tokens.css` + `src/modules/themes/afm-themes.generated.ts`；校验 = `scripts/verify-tokens.mjs`（6 道 gate，已并入 `npm run check`） | 详见 §2.11.1–§2.11.6；`scripts/build-tokens.mjs:12`、`:60-67`、`:82`；`scripts/verify-tokens.mjs:34-169`；`package.json:35` |
| `src/modules/themes/accents.ts` 的 168 条逐项取值 | **结构已确认**：6 个预设色相（`orange` / `blue` / `green` / `purple` / `pink` / `amber`）× 2 变体（`light` / `dark`）× 14 个变量 = 168；14 个变量名固定为 `--primary`、`--primary-foreground`、`--brand`、`--brand-steel`、`--brand-foreground`、`--brand-ink`、`--ring`、`--accent`、`--accent-foreground`、`--accent-ink`、`--accent-muted`、`--tab-indicator`、`--tab-active-border`、`--state-active`；取值一律是裸 HSL 三元组；`'theme'`（跟随主题）**不产出覆盖**，运行时一个变量都不写 | `src/modules/themes/accents.ts:35-43`（色相 id）、`:53-264`（色板表）、`:55-88`（`orange` 一套 = 14 变量 × 2 变体）、`:278-286`（`resolveAccentVariables`，`'theme'` 返回 `null`） |
| `src/modules/themes/afm-themes.generated.ts` 里 428 条变量的逐条取值 | **不必再抄录**：该文件是**生成物**，逐条取值的真源是 7 个 DTCG 主题 JSON，按「文件路径 + 键路径」枚举即可；键数已逐套核对 | `src/modules/themes/afm-themes.generated.ts:5`（文件头 `DO NOT EDIT`）；`docs/brand/tokens/themes/*.json`；`scripts/build-tokens.mjs:60-67`；键数见 §2.11.5 |
| `src/styles/afm-themes.css` 是生成物还是手写源 | **手写源**：它是「形状特征层」（圆角 / 阴影 / 毛玻璃 / 衬线小标题 / 彩色左边条等 `data-afm-theme` 作用域规则），与令牌层分开；只有 `tokens.css` 与 `afm-themes.generated.ts` 两类是生成物 | `src/styles/afm-themes.css:1-12`（文件头自述令牌层 vs 形状层）；对照 `src/styles/tokens.css:1`、`src/modules/themes/afm-themes.generated.ts:5` |

> 注：本表只登记「从「未能确认」移出」的条目及出处；流水线全貌见 §2.11，生成物 / 手写源边界表见 §2.11.3，两者不重复展开。

---

## 附录 A：关键文件索引

| 用途 | 路径 |
| --- | --- |
| 路由表 | `src/router/routes.ts` |
| 应用外壳 | `src/layouts/window/app.vue` |
| 通用页面容器 | `src/layouts/page/default.vue` |
| 基础令牌（生成） | `src/styles/tokens.css` |
| 结构 / 尺寸令牌 | `src/styles/vars.css` |
| AFM 主题形状覆盖 | `src/styles/afm-themes.css` |
| 基础层与关键帧 | `src/styles/main.css` |
| 浏览器复位（含全局行高） | `src/styles/preflight.css` |
| 主题应用逻辑 | `src/stores/storage/composables/use-theme.ts` |
| AFM 主题定义 | `src/modules/themes/afm-themes.ts` |
| AFM 主题色板（生成） | `src/modules/themes/afm-themes.generated.ts` |
| 主色调 | `src/modules/themes/accents.ts` |
| 缩略图四档度量（唯一来源） | `src/modules/navigator/components/file-browser/utils/file-browser-thumbnail-sizes.ts` |
| 字号三档 | `src/utils/font-size.ts` |
| 快捷键默认表 | `src/stores/runtime/shortcuts.ts` |
| 快捷键绑定与迁移 | `src/core/actions/shortcut-bindings.ts` |
| 动作注册表 | `src/core/actions/registry.ts` |
| 图标加载 | `src/utils/lucide-icons.ts` |
| 中文语言包 | `src/localization/messages/ch.json` |
| Slint 胖原型实测数据 | `docs/open-items-2026-11-24.md:8` |
| 原生壳外壳（Slint） | `src-tauri/ui/app-shell.slint` |
| 原生壳设置页（Slint） | `src-tauri/ui/components/settings-page.slint` |
| 原生壳数字行（Slint） | `src-tauri/ui/components/number-stepper.slint` |
| 原生壳设置持久化（Rust） | `src-tauri/src/native_ui.rs` |

## 附录 B：Slint 实现侧令牌文件骨架建议（不属本文件交付范围，仅作接口参考）

```
src-tauri/ui/theme.slint          # 75 个颜色令牌 × light/dark + accent 覆盖层
src-tauri/ui/metrics.slint        # 40 条结构尺寸令牌（§2.4）
src-tauri/ui/motion.slint         # §2.9 时长与缓动
src-tauri/ui/icons/              # 构建期导出的 Lucide PNG（19/24/25/28/48 档）
src-tauri/ui/components/          # §4.3 的 10 个骨架组件
```

> 建议在 Slint 侧**把 §2 的令牌名保持同名**（如 `--nav-sidebar-width` → `nav-sidebar-width`），使两侧可逐条对账。

---

## 附录 C：批次 117 两项前置检查结论（2026-12-23）

以下两项结论已写入用户拍板（handoff §11.6），不再重开。

### C.1 扩展 fullPage 页 URL 的外部可达性

- 扩展清单里的 fullPage 入口是**相对扩展包内的路径**（由扩展宿主映射到内部协议 / 内置资源），不是外部网络地址。
- 结论：**只有绝对 `http(s)://` URL**（例如扩展入口本身指向远端、或页面主动申请外链）才可能交给系统默认浏览器打开；其余本地打包页（相对路径 / 内部协议）以及 `.js` / `embed` 类嵌页**没有外部 URL 可交**。
- 拍板落地方式：能取到绝对 `http(s)` 地址时用系统默认浏览器打开；取不到时**不得伪造外链**，在实现该功能前需定降级表现（提示不可用 / 留在内置窗口），此条列为待决项，不阻塞第一批骨架组件。

### C.2 Slint 1.16.1 的 blur / `ImageFilter` / 自定义 shader 能力

- Slint 1.16.1 语言层**没有**背景模糊（backdrop blur）或 `ImageFilter` 一类的滤镜原语，也**没有**面向应用代码的自定义 shader 公开接口（`femtovg` 内部有 shader 实现，但不对 `.slint` 代码开放）。
- `drop-shadow-blur` 只能作用于元素自身的投影，不能作为「对背后内容做模糊」的毛玻璃替身。
- 因此毛玻璃按拍板方案实现：
  - 默认档 **C**：半透明纯色（仅用 `Theme` 令牌的带 alpha 颜色，零额外成本）；
  - 小面积浮层（Tooltip / Dropdown / ContextMenu / Select / Combobox / Toast）走 **A**：由宿主 Rust 抓取背景快照、自行做 box blur 后把结果作为图片交给 Slint 浮层。
- 该能力缺口不影响外壳 / 导航轨 / 标题栏骨架组件（均用纯色 + 令牌，无背景模糊）。

### C.3 实现侧补充：`slint!` 宏替代 `slint-build`

- 本机 cargo 的 schannel TLS 握手失败且离线索引缺 `slint-build`，但 `slint` / `slint-macros` / `i-slint-compiler` 1.16.1 均已在本地 registry 缓存。
- 因此 `src-tauri/src/native_ui.rs` 改用 `slint::slint!` 过程宏内联编译 `ui/app-shell.slint`，**不引入 `slint-build` 构建依赖**，`build.rs` 不参与 Slint 编译。
- 生成物 `src-tauri/ui/theme.slint`、`src-tauri/ui/icons.slint` 仍由 `scripts/build-slint-tokens.mjs` / `scripts/build-slint-icons.mjs` 产出，并已纳入 `scripts/verify-tokens.mjs`（gate1 字节比对 + gate7 逐 token 比对：7 主题 / 87 字段 / 571 颜色 token）。
