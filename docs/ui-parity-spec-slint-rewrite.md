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

### 6.12 所有可点元素 × 建议气泡遮罩覆盖全表（批次 141 建模，批次 143 / 144 / 145 / 146 / 147 / 148 / 149 / 151 真机补齐）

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
| 9 | 左轨 · 个人资料 | `(27, 156)` | 是 | 同上 | 批次 143 t9（遮罩点击 diff=0，阳性再点切页 diff=2749） |
| 10 | 左轨 · 打开远程位置 | `(27, 196)` | 是 | 同上 | 批次 143 t10（同 #9） |
| 11 | 左轨 · 驱动 | `(27, 236)` | 是 | 同上 | 批次 143 t11（同 #9） |
| 12 | 左轨 · 底部展开 / 收起开关 | `(27, H−64)` | 是 | 同上 | 批次 143 t12（遮罩后左轨区 diff changed=13/1800 采样，阳性展开 changed=297） |
| 13 | 左轨 · 底部设置齿轮 | `(27, H−32)` | 是 | 同上 | 批次 143 t13（重跑 b143t13r；遮罩点击 diff=0，阳性进设置页 diff=1728） |

**关于「次级工具栏按钮」的一条必须写明的事实**：原生壳里 `app-shell.slint:428-446` 的 `WindowToolbar` **只接了 `drag-window` / `minimize` / `toggle-maximize` / `close` 四个回调**，`share-clicked` / `status-center-clicked` / `search-clicked` **没有接线**。⇒ 这三个按钮「点了没反应」有**两个**成因（被遮罩吃掉 ＋ 本身没有回调），二者不可区分；但**「气泡关闭」这一点仍然能证明点击被遮罩吃掉** —— 若点击落到按钮上，按钮无回调 ⇒ 气泡会保持打开。批次 141 的 t2 轮与批次 143 的 t4 / t5 / t6 三轮（逐个按钮复核，整帧与地址栏 diff 均为 0）正是用这条来判定的。

**关于「左轨」的一条取证要求**：判定「路由不变」必须配一个**阳性对照**（同样的坐标在气泡**没开**时点下去确实会切路由），否则「路由没变」可能只是「点击根本没生效」。批次 141 用 t0 轮做对照：气泡未开时点 `(27, 116)` ⇒ 页面切到「快速访问」（占位页）。批次 143 把阳性对照并入每一轮：t7 先无气泡点 `(27, 76)` 切到导航器、t9 / t10 / t11 / t13 遮罩点击后无气泡再点同坐标分别切到个人资料 / 远程 / 驱动 / 设置页（整帧 diff `changed=2749` / `2749` / `2749` / `1728`），t12 再点同坐标左轨展开（diff `changed=297`）；对照组全部显著变化，证明遮罩轮次的 `diff=0` 是「点击被吃掉」而非「坐标打不中」。

#### 6.12.4 内容区按类别归并（规则 B，一律不被覆盖）

| 类别 | 位置 | 被遮罩覆盖？ | 气泡打开时点它的行为 | 证据 |
| --- | --- | --- | --- | --- |
| 地址栏字段 | 第二行，约 `(600, 79)` | 否 | 获得焦点，**重开气泡** | 批次 139 / 140；批次 144 t1–t5 起始动作（点地址栏键入 `s0` 后地址栏区 `300,56,900,84` diff `changed=102 mean=30.79 max=620`，气泡打开） |
| 视图模式切换（列表 / 网格） | 第二行右侧，`(W−389, 69)` / `(W−341, 69)` | 否 | 正常切换视图 | 批次 140 g1；批次 144 t1（气泡开时点「网格」：内容区 `294,110,1000,680` diff `changed=186 mean=29.8 max=581`、地址栏区 diff `changed=47 mean=4.01 max=453`；再点「列表」内容区 diff `changed=36 mean=1.22 max=55`） |
| 信息面板开关 | 第二行 `(W−300, 69)` / `(W−20, 69)` | 否 | 正常开合 | 批次 144 t2（点隐藏：右区 `1000,48,1280,720` diff `changed=548 mean=28.28 max=523`、地址栏区 diff `changed=162 mean=36.93 max=620`（地址栏加宽、字段仍留 `s0` 草稿未清）；再点 `(W−20,69)` 右区 diff `changed=0` 复原） |
| 文件行 | 内容区 | 否 | 关气泡 ＋ **选中该行**；右键弹菜单 | 批次 139 t3；批次 144 t6 / t7（右键首行 `(400,158)`：菜单区 `390,150,560,320` diff `changed=109 mean=20.07 max=637`） |
| 目录树项 / 展开箭头 | 内容区左侧 | 否 | 关气泡 ＋ **进入该目录** | 批次 139 t4（批次 144 未复验） |
| 列表 / 网格末行（末卡）以下空白 | 内容区 | 否 | 关气泡 ＋ **草稿回退** | 批次 140 g1 / g3（批次 144 未复验） |
| 状态栏 · 排序 / 显示项目 / 密度 | 底部 | 否 | 正常弹出菜单并选中 | 批次 144 t3 / t3b / t4 / t5 / t5b（显示浮层区 `780,440,1010,650` diff `changed=295 mean=33.86 max=634`；排序浮层区 `550,550,770,700` diff `changed=144 mean=17.4 max=634`，点「大小」标签区 `630,690,770,720` diff `changed=14 mean=13.06 max=463`；密度浮层区 `530,520,680,700` diff `changed=101 mean=24.79 max=634`，点当前档「紧凑」无变化，改点「标准」后内容区 diff `changed=61` / `changed=119`、密度标签区 `530,692,700,720` diff `changed=9 mean=8 max=444`；点击显示项目后菜单关闭且内容区 diff `changed=74` / `changed=78`（t3b step=4），再点一次复原 diff `0`） |
| 弹出菜单 / 下拉列表项 | 菜单与下拉浮层 | 否 | 正常选中 / 切换复选 | 批次 144 t3 / t3b（显示项目复选切换与复原，见上）、t4（排序选择「大小」）、t5b（密度选择「标准」）、t6（右键菜单项 `(474,210)`「复制路径」生效并弹 toast）、t7（右键菜单项 `(474,242)`「打开路径」弹对话框）、t8 / t9（设置页主题 / 视图下拉行生效） |
| 模态对话框 | 遮罩层上的对话框 | 否 | 正常交互（建议气泡不在模态态出现） | 批次 144 t7（「打开路径」对话框区 `380,240,900,480` diff `changed=1725 mean=82.21 max=634`；分别用 X `(W/2+226,H/2−86)`、取消 `(W/2+100,H/2+72)`、遮罩 `(150,150)`、确认 `(W/2+188,H/2+72)` 四种关法后同区 vs 基线均 `changed=0 mean=0 max=0`；确认键按预填当前目录导航并弹 toast，内容区不变、批次 145 t1r / t2：在「打开路径」对话框的路径输入里追加不存在路径 `zz-missing-dir` 与含非法字符路径 `zz*bad` 后点确认，对话框区 vs 基线 `changed=0`、toast 区 `890,620,1270,715` diff t1r `changed=167 mean=21.14 max=634` / t2 `changed=165 mean=20.68 max=634`，帧 `b145t1r-toast.png`、`b145t2-toast.png` 均显示红叉「打开失败 / 目录不存在」，点 toast 关闭后同区 `changed=0`）；**批次 148**（共享 `modal-dialog.slint` 打开即聚焦并全选预填路径）：默认目录对话框打开后**不点输入框**直接按 Enter ⇒ 对话框关闭 ＋ success toast「已保存默认目录」＋ 落盘 `nativeShell.defaultDirectory`（t1）；打开后直接键入 `typed` ⇒ 输入框内容为 `typed`（全选替换、非追加），Enter ⇒ error toast「保存失败 / 目录不存在或不是文件夹」且设置不变（t2）；点输入框再点「保存」按钮的既有路径回归通过（t3）；共享同一组件的「打开路径」对话框打开即整段高亮预填路径、Enter 直接确认导航 ＋ toast「已打开文件夹」（t4）；**批次 149**（复用 release 5.1.3 补测边界）：默认目录对话框弹框后**不点输入框**按 Esc ⇒ 对话框区 `380,240,900,480` 与 toast 区 `890,620,1270,715` vs 开框均 `changed=0 mean=0 max=0`（**Esc 不关闭**，t1）；启动目录含空格时预填值含空格，Enter ⇒ 保存成功并原样落盘 `nativeShell.defaultDirectory`（t3）；160 次退格清空输入后 Enter ⇒ 写回空串（恢复默认目录）且设置变更、toast 出现（t4）；手动 `Ctrl+A` 全选因当前会话锁屏 / 无输入桌面未验（t2，详见 §6.12.5 批次 149 证据段）；**批次 151**（复用 release 5.1.3，先最小化占用前台的窗口后重跑）：默认目录对话框点输入框后手动 Ctrl+A ⇒ 预填路径整段蓝底高亮（`b151t2-selected-crop.png`）；键入 `manual` ⇒ 输入框只显示 `manual`（替换非追加，`b151t2-typed-crop.png`），Enter ⇒ error toast 且设置不变（详见 §6.12.5 批次 151 证据段） |
| 驱动悬停面板 | 左轨右侧浮层（逻辑 `x = root.sidebar-width + 4`，第 5 个导航项下方），面板内 `TouchArea` 仅用于 hover 追踪与行点击 | 否（内容区浮层，不属 §6.12.1 的遮罩两段） | 面板行点击打开对应驱动器；与地址栏建议气泡互斥（气泡打开时面板不展开、面板打开时点地址栏会关面板） **批次 152 真机通过**（重新打包的 release 5.1.3 产物）：面板区逻辑 `55,215,320,435` diff —— 基线 vs 悬停 `changed=52 mean=27.14 max=650`（面板展开）；悬停 vs 移开 `changed=52 mean=27.14 max=650`（与基线逐点相同 ⇒ 已关闭）；重开 vs 首次开 `changed=0 mean=0 max=0`（可复现）；t2 轮悬停到第 1 行后点该行 ⇒ 导航器切到 `C:/`（地址栏 `C:/`、树根 `C:/`、状态栏「共 53 项 · 29.6 GB」），面板同时关闭。实现要点：`drives-nav-panel.slint` 1 个 `TouchArea`（面板底板）、`drive-row.slint` 1 个 `TouchArea`（行）、`nav-rail-item.slint` 1 个 `TouchArea`（左轨单项）；左键 `drive-clicked`、中键 `drive-middle-clicked`；悬停态由叶子组件内 `Timer` 轮询 `TouchArea.has-hover` 后经回调上报（行 25ms / 面板 40ms / 左轨项 80ms，关闭宽限 400ms）——Slint 的 `changed` 处理器不接受 `元素.属性` 路径；驱动显示名去掉尾部 `(X:)`（`Win` / `Program` / `Office` / `数据` / `photos`，与旧版 `stripDriveLetterSuffix` 同口径），盘符在短标签列单独显示 |
| 提示 toast | 右下角浮层（逻辑 `890,620,1270,715`） | 否 | 正常关闭（建议气泡不在 toast 态出现） | 批次 144 t6（复制路径后 toast 区 `890,620,1270,715` diff `changed=210 mean=26.07 max=634`；点关闭 `(W−40,H−64)` 后同区 vs 基线 diff `changed=0 mean=0 max=0`；批次 145 t1r / t2 error toast「打开失败 / 目录不存在」区 `changed=167 mean=21.14 max=634` / `changed=165 mean=20.68 max=634`，t5 success toast「已清除缩略图缓存」区 `changed=1605 mean=34.57 max=602`，t6 success toast「已恢复默认目录」区 `changed=1608 mean=36.37 max=599`，t7 success toast「已复制版本信息」区 `changed=1608 mean=31.5 max=599`；各轮点关闭后同区 `changed=0 mean=0 max=0`） |
| 设置页内的一切控件 | 独立路由 | 否（气泡只存在于导航器页） | 正常生效 | 批次 144 t8 / t9（进设置页整窗 `54,48,1280,720` diff `changed=1900 mean=34.99`；切「外观」diff `changed=238 mean=4.15 max=634`；打开主题下拉 `1050,180,1270,480` diff `changed=731 mean=48.73 max=599`，选「深色」后同区 diff `changed=1064 mean=606.73 max=621`、整窗 diff `changed=3234 mean=607.66 max=622`；通用页打开视图下拉同区 diff `changed=392 mean=34.92 max=634`，选「网格」后同区 diff `changed=402 mean=35.99 max=634`）；批次 145 t3–t8（其余分类与控件逐项：通用页「显示隐藏文件」toggle 区 `1180,239,1250,283` diff `changed=52 mean=89.56 max=482`；快捷键页 6 个开关各在 `1180,195/251/307/363/419/475..519` 区 `changed=52 mean=89.56 max=482`；搜索页三组 stepper 各点「＋」三次：扫描深度区 `1128,344,1240,376` `changed=6 mean=14.09 max=623`、结果限制区 `1128,416,1240,448` `changed=1 mean=1.09 max=233`（偏移 2 px 复采 `changed=3`）、自动重建索引周期区 `1128,488,1240,520` `changed=4 mean=3 max=222`，帧 `b145t4r-period-plus.png` 显示 扫描深度 12 / 结果限制 80 / 自动重建索引周期 1485 分钟；并行扫描开关区 `1180,203,1250,247` `changed=52 mean=89.56 max=482`，关掉「空闲时自动重新索引」后卡片区 `260,120,1260,560` `changed=363 mean=9.57 max=599`；数据存储页「显示驱动器」开关区 `1180,184,1250,218` `changed=46 mean=95.67 max=482`，点「清除缩略图缓存」后 toast 区 `changed=1605` 且缓存标签区 `290,340,900,366` `changed=28 mean=10.61 max=634`；选项卡页「默认目录」卡片点「更改」弹对话框区 `380,240,900,480` `changed=910 mean=69.57 max=634`、点取消后同区 `changed=0`、点「重置」弹 toast 区 `changed=1608 mean=36.37 max=599`；关于页整页 `changed=1423 mean=29.73 max=650`，点「复制版本信息」弹 toast 区 `changed=1608 mean=31.5 max=599`；统计页整页 `changed=1969 mean=35.67 max=650`，切「远程」后占位卡 vs 统计卡 `260,120,1260,260` `changed=337 mean=16.67 max=634`，再切「实验性」/「拓展功能」左轨高亮区 `54,350,260,480` / `54,380,260,510` `changed=732 / 728` 而卡片区 `270,120,1260,260` 均 `changed=0`，三分类共用同一「尚未接入」占位卡）；**批次 146**（默认目录对话框「确认保存」路径）：「选项卡」页点「更改」弹对话框区 `380,240,900,480` `changed=910 mean=69.39 max=634`；点「保存」后 toast 区 `890,620,1270,715` `changed=1592 mean=33.65 max=599`（帧 `b146t5-after-save.png` 肉眼确认绿勾「已保存默认目录」＋路径）、标签行区 `292,233,1036,253` `changed=138 mean=57.87 max=634`（标签刷新为**键入后**的路径）；键入非法路径走 error 分支「保存失败 / 目录不存在」且**已存值不被覆盖**；**Enter 仅在路径输入框有焦点时生效**（未聚焦时对话框不关闭、无 toast、不落盘）；重启后标签回读所存路径；**批次 147**（外部拉起类按钮 ＋ 统计页「打开数据目录」）：自动播放「打开」⇒ 系统设置前台（`ApplicationFrameHost` / 标题「设置」，UIA 命中「自动播放」5 处，toast「已打开自动播放设置 / ms-settings:autoplay」）；关于页 GitHub 仓库 / 更新日志 / 问题反馈三链接 ⇒ 系统默认浏览器（Edge）新标签（标题 `kizemo/FluxFile: …` / `FluxFile/CHANGELOG.md at main · kizemo/FluxFile …` / `Issues · kizemo/FluxFile`），toast「已打开链接 / <url>」，标签已关闭并复位；统计页「打开数据目录」**实为应用内跳转导航器页**（地址栏指向 user-data 目录 ＋ toast「已打开数据目录」，无外部窗口新增，见 §6.12.6 更正）；**批次 148**（默认目录对话框 Enter 焦点）：打开即聚焦路径输入框并全选预填路径，不点输入框直接 Enter ⇒ 保存成功 toast 与落盘 `nativeShell.defaultDirectory`（t1）；直接键入替换预填、Enter 走 error 分支且设置不变（t2）；点输入框 ＋ 点「保存」回归通过（t3）；**批次 149**（默认目录对话框边界补测）：Esc 不关闭（对话框区 / toast 区 vs 开框均 `changed=0`，t1）；带空格路径 Enter 保存成功（`DEFAULT_DIR_JSON=…\b149-dialog-edges\fixture with spaces`，t3）；清空后 Enter 写回空串恢复默认目录（t4）；手动 Ctrl+A 未验（t2）；**批次 151**（先最小化占用前台的窗口后重跑）：手动 Ctrl+A 全选替换预填（`typed-crop.png` 只显示 `manual`），Enter ⇒ error toast「保存失败 / 目录不存在或不是文件夹」、`DEFAULT_DIR=<ABSENT>`、settings 未变（`F04AB387…`） |

#### 6.12.5 实现约束（改这块代码前必读）

1. **遮罩只允许两段**（左轨 ＋ 标题栏）。新增第三段前必须先在本表补一行，说明新段的元素清单与「关气泡 ＋ 不激活」的结论。
2. **改 `Metrics.control-button-width` 或窗口动作按钮数量时**，必须同步改 `app-shell.slint:536` 的 `Metrics.control-button-width * 3`，否则 §6.12.1 的右边界与实际不符（要么按钮又被盖住，要么多出一条无效空隙）。
3. **「被覆盖 ⇒ 只关气泡 ＋ 不激活」是刻意保留的行为**（§6.11.3 第 3 条），本表只是把它展开成全量清单；不要顺手改成「关气泡 ＋ 触发」。
4. **新增任何可点元素时**，必须在 §6.12.3 / §6.12.4 补一行，**并同步 §6.12.7 的机器清单**（`TouchArea` 声明数与「对应条目」引用）；本表是「遮罩覆盖」的唯一权威清单，不要另起一份。`npm run verify:scrim` 每次提交前把 §6.12 与 `src-tauri/ui/**/*.slint` 对账：改了 `.slint` 忘了改规格 ⇒ 门禁直接红。
5. **改左轨结构（页数 / 顺序 / 高度）时**，§6.12.3 第 7–13 行的 y 坐标（`76 + 40×(i−1)`）会变，需要同步。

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

#### 6.12.6 仍未闭合的边界

| 边界 | 说明 |
| --- | --- |
| 其它 DPI | 仍是本机 DPI（缩放 ×1.75） |
| 次级工具栏三按钮的「激活后行为」 | #4 分享、#5 状态中心、#6 搜索在原生壳层**无回调**（`app-shell.slint` 只接线拖拽 / 最小化 / 最大化 / 关闭）⇒ 真机只能证明「点击被遮罩吃掉：只关气泡 ＋ 草稿作废 ＋ 无弹层」，无法观测「无遮罩时点击会怎样」；等后续接线后需重验 |
| 目录树项 / 空白两类未在本批复验 | 沿用批次 139 t4 与批次 140 g1 / g3 真机证据 |
| 外部拉起类按钮（批次 147 已闭合；失败分支未逐一点验） | 自动播放「打开」（`ms-settings:autoplay`）与关于页三个项目链接（GitHub 仓库 / 更新日志 / 问题反馈）已在批次 147 t1 / t3 / t4 / t5 真机点击并观测到系统设置前台 / Edge 新标签，成功 toast 与 URL 均核对（见 §6.12.5 批次 147 证据段）；**统计页「打开数据目录」在批次 147 t2 实测为应用内跳转导航器页（`native_ui.rs:3064-3085`：`set_active_page("navigator")` ＋ `navigate_to` ＋ toast），并不拉起资源管理器**（原表述已更正）；四类按钮的**失败分支**（error toast）未逐一点验，源码见 `native_ui.rs:2908 / 3069 / 3073 / 3104`；设置页其余开关 / 步进器 / 按钮 / 对话框已在批次 145 t3–t8 逐项点击；「选项卡 → 默认目录」对话框的**确认保存**路径已在批次 146 闭合（见 §6.12.5 批次 146 证据段） |
| 默认目录对话框的 Enter 快捷键（批次 148 已闭合；批次 149 / 151 补测：Esc 不关闭 / 带空格路径 / 清空后恢复默认目录 / 手动全选 Ctrl+A 已闭合） | 批次 146 t4 记录的「路径输入框未聚焦时直接按 Enter 完全不生效」已在批次 148 修复：`modal-dialog.slint` 打开即聚焦输入框并全选预填路径（`changed visible` ⇒ `path-input.focus()` ＋ `path-input.select-all()`；修复提交 `e88980e6`）。批次 148 t1 不点输入框直接 Enter ⇒ 保存成功并落盘；t2 直接键入替换预填、Enter 走 error 分支且设置不变；t3 点输入框 ＋ 点「保存」回归通过；t4 共享组件「打开路径」对话框同样打开即高亮、Enter 直接确认导航。批次 149 补测（复用 release 5.1.3，不改源码）：t1 按 Esc 不关闭对话框（对话框区与 toast 区 vs 开框均 `changed=0`）；t3 带空格路径 Enter 保存成功并原样落盘；t4 160 次退格清空后 Enter 写回空串（恢复默认目录）；t2 手动 Ctrl+A 受当前会话锁屏 / 无输入桌面所限未验（`SendInput` 返回 0；`AttachThreadInput` ＋ `SetKeyboardState` ＋ `PostMessage` 仍无选区、键入为追加；见 §6.12.5 批次 149 证据段）。批次 151（复用 release 5.1.3，先最小化占用前台的窗口）重跑 t2：`FOCUSAPP ok=1`、`FG pid=37420 proc=fluxfile class=Window Class isapp=1`，手动 Ctrl+A 后预填路径整段蓝底高亮、键入 `manual` 只显示 `manual`（全选替换）、Enter 走 error toast 且设置不变（见 §6.12.5 批次 151 证据段）。未验：其它 DPI |
| Vue 端 | 不涉及：Vue 端没有「页内可编辑地址栏 ＋ 建议气泡」这套结构 |

#### 6.12.7 可点元素机器清单（`npm run verify:scrim` 对账用）

> 这一张表是 §6.12 的**机器对账面**，不是第二份清单：它是 §6.12.3 / §6.12.4 的索引，数字必须与 `src-tauri/ui/**/*.slint` 里的 `TouchArea` 声明数一致。门禁 `npm run verify:scrim`（脚本 `scripts/verify-scrim-coverage.mjs`）每次提交前重算一次：① 遮罩仍只有两段；② 左轨段宽仍是 `root.sidebar-width`；③ 标题栏段仍在窗口动作按钮之前收口；④ §6.12.1 的几何数字与代码一致；⑤ §6.12.2 的两条规则与 §6.12.1 同边；⑥ §6.12.3 的元素数与源码一致；⑦ 本表的声明数与源码一致；⑧ 本表每一行的「对应条目」引用都能在 §6.12.3 / §6.12.4 里找到。
> **「TouchArea 声明数」是声明级口径**：`for` 循环里的 `TouchArea` 只算 1 条声明（但代表 5 个元素），组件模板里的 `TouchArea` 也只算 1 条声明（但会被实例化多次）⇒ 元素级口径见 §6.12.3，声明级口径见本表，两者由门禁 C6 交叉验证。

<!-- scrim-inventory:start -->
| 文件 | TouchArea 声明数 | 覆盖类别 | 对应条目 |
| --- | --- | --- | --- |
| `src-tauri/ui/app-shell.slint` | 3 | 遮罩两段 ＋ 菜单底板 | §6.12.1 |
| `src-tauri/ui/components/combobox.slint` | 1 | 内容区 | §6.12.4 地址栏字段 |
| `src-tauri/ui/components/context-menu.slint` | 1 | 内容区 | §6.12.4 弹出菜单 |
| `src-tauri/ui/components/drive-row.slint` | 1 | 内容区 | §6.12.4 驱动悬停面板 |
| `src-tauri/ui/components/drives-nav-panel.slint` | 1 | 内容区 | §6.12.4 驱动悬停面板 |
| `src-tauri/ui/components/dropdown-trigger.slint` | 1 | 内容区 | §6.12.4 弹出菜单 |
| `src-tauri/ui/components/file-browser-address-bar.slint` | 5 | 内容区 | §6.12.4 地址栏字段 |
| `src-tauri/ui/components/file-browser-grid-card.slint` | 1 | 内容区 | §6.12.4 文件行 |
| `src-tauri/ui/components/file-browser-grid-view.slint` | 1 | 内容区 | §6.12.4 空白 |
| `src-tauri/ui/components/file-browser-list-view.slint` | 2 | 内容区 | §6.12.4 文件行 |
| `src-tauri/ui/components/file-browser-tree-view.slint` | 2 | 内容区 | §6.12.4 目录树项 |
| `src-tauri/ui/components/file-browser-status-bar.slint` | 3 | 内容区 | §6.12.4 状态栏 |
| `src-tauri/ui/components/modal-dialog.slint` | 5 | 内容区 | §6.12.4 模态对话框 |
| `src-tauri/ui/components/nav-rail-item.slint` | 1 | 左轨壳层 | §6.12.3 #7-#13 |
| `src-tauri/ui/components/nav-sidebar.slint` | 2 | 左轨壳层 | §6.12.3 #7-#13 |
| `src-tauri/ui/components/navigator-page.slint` | 1 | 内容区 | §6.12.4 空白 |
| `src-tauri/ui/components/number-stepper.slint` | 2 | 内容区 | §6.12.4 设置页 |
| `src-tauri/ui/components/popup-list.slint` | 1 | 内容区 | §6.12.4 弹出菜单 |
| `src-tauri/ui/components/settings-page.slint` | 4 | 内容区 | §6.12.4 设置页 |
| `src-tauri/ui/components/toast-card.slint` | 1 | 内容区 | §6.12.4 提示 toast |
| `src-tauri/ui/components/toggle-switch.slint` | 1 | 内容区 | §6.12.4 设置页 |
| `src-tauri/ui/components/view-mode-switch.slint` | 2 | 内容区 | §6.12.4 视图模式切换 |
| `src-tauri/ui/components/window-toolbar.slint` | 3 | 标题栏壳层 | §6.12.3 #1-#6 |
<!-- scrim-inventory:end -->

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
