# 界面主题设计稿（2026-12-22，批次 115）

本目录是 `/impeccable` 重设计工作产出的**方向稿**，用于让用户先选型，再进入实现阶段。

## 文件

| 文件 | 说明 |
| --- | --- |
| `mockup.html` | 单文件三方向设计稿，26,916 B。`<body data-dir="a\|b\|c">` 切换主题，地址栏 hash `#a` / `#b` / `#c` 对应三个方向；右上角 chip 标注当前方向名与说明。 |
| `dir-a.png` | 方向 A 渲染图（1680×1120）。 |
| `dir-b.png` | 方向 B 渲染图（1680×1120）。 |
| `dir-c.png` | 方向 C 渲染图（1680×1120）。 |

渲染方式（本机 Edge 无头，**不要用 Chrome**）：

```powershell
& 'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe' --headless=new --disable-gpu `
  --hide-scrollbars --force-device-scale-factor=1 --window-size=1680,1120 --virtual-time-budget=4000 `
  --screenshot="<out>\dir-a.png" "file:///F:/soft/00selfmade/FluxFile/docs/design/2026-12-22-theme-mockups/mockup.html#a"
```

## 三个方向

### A · 柔光通透

- 侧栏：浅色玻璃质感（半透明底 + `backdrop-filter: blur`），选中项是淡主色胶囊（accent 13% 底 + 柔和投影）。
- 主色默认 `#e2622b`（暖橙）。
- 气质：接近 Arke 的轻盈明亮，适合长时间浏览。

### B · 深色立体侧栏（对齐用户附图）

- 侧栏：深蓝渐变底，选中项用**主色渐变填充**（`linear-gradient(180deg, #7280ff, #4a5bf0)`）+ 外阴影 + inset 高光，形成圆角矩形的立体感。
- 主色默认 `#5b6cff`。
- 气质：层次最重，选中态在深色底上最跳。

### C · 极简描边

- 侧栏：零阴影，1.5px 主色描边表示选中，列表高密度排布。
- 主色默认 `#2f6bff`。
- 气质：信息密度最高，适合大列表与远程 / 归档路径工作流。

## 三稿共有、可直接落地的机制

1. **主色调可换**：右下角浮层是「主色调」选择器，7 个色板（橙 / 蓝 / 靛 / 紫 / 粉 / 绿 / 琥珀）加「浅色 / 深色 / 跟随系统」三档。设计上只驱动一组 CSS 变量（accent / accent-ink / accent-soft / 选中渐变端点），**换色即换外观**，不需要为每种主色各做一套皮肤。
2. **图标系统**：全部使用内联 SVG，避免字体图标在不同缩放下的错位。
3. **结构一致性**：标题栏、标签页、图标轨、侧边栏、工具栏、文件列表、信息栏在三个方向里是同一套骨架，只有「材质」不同 —— 意味着选定方向后，全站换肤是一次性的令牌替换，而不是逐页重画。
4. **覆盖范围**：本稿只画了「文件浏览器 + 侧栏 + 主色调选择器」作为材质样板。**全站所有路由页的换肤在实现阶段统一按同一套令牌落地**（实现时需逐页过一遍，不能只换侧栏）。

## 与实现阶段的衔接

落地时按仓库既有结构走，不新造体系：

| 关注点 | 现有文件 |
| --- | --- |
| 设计令牌 | `src/styles/tokens.css` |
| 主题集合 | `src/styles/afm-themes.css`、`src/modules/themes/afm-themes.ts` |
| 主题设置页 | `src/modules/settings/ui/categories/appearance/theme.vue` |
| 主题运行时 | `src/stores/storage/composables/use-theme.ts` |
| 侧栏实现 | `src/modules/nav-sidebar/nav-sidebar.vue` |

验收注意：`tauri dev` 下路由页内容区空白是**已知特性**，界面验收必须用 `npm run tauri:build` 的打包产物。
