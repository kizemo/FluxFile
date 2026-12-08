# stage 5 = batch 97 nav-sidebar 能力吸收（stage-5-inventory）

> 状态：**已完成**（门禁 §3、真机验收 §4、命中率审计 §5 全部回填；用户数据已还原核对）。
> 本环**没有发布、没有上传、没有替换 `release\` 根目录的 4.0.2 旧包**；git 写操作全程为零，
> 工作树保持脏（stage 2/3/4 的历史改动刻意保留）。

- 链：`relay-chain-20261201-151519`，本环 = stage 5 / batch 97，session `mvs_546c3b9bcc574976b07cb4cf1ebea7b0`
- 仓库：`F:\soft\00selfmade\filemanager\sigma-file-manager`
- 上游交接：`docs\relay\stage-4-inventory.md`；批次路线图：`docs\plan-2026-12-03-batch93-upstream-roadmap.md` §2.5 / §5
- 判决工具：`scripts\audit-upstream-port.mjs`（本环新增 `--working-tree` 开关，见 §5.3）

---

## 1. 本环职责与边界

**做**：把上游两个能力嫁接到 **AFM 自有 nav-sidebar**——
1. `bd28f69f` UX (navigation panel): keyboard navigation and panel toggle shortcuts
   —— 面板内键盘导航（上下键移动选中行、回车打开、Esc/左方向键退出）。
2. `5a374462` UX (navigator): keep the row when switching panes with shortcuts
   —— 切换面板时**保留选中行 / 滚动位置**。

**不做（裁决）**：
- 绝不引入上游 `src/modules/navigator/components/navigation-panel/` 组件树
  （`navigation-panel.vue` / `navigation-panel-frame.vue` / `navigation-panel-toggle.vue` / `tree-view/*`）。
- 不新增上游那 2 个 i18n key（`shortcuts.toggleNavigationPanel` / `shortcuts.toggleInfoPanel`）——本批不引入上游快捷键注册表。
- 不碰 `navigator.vue` / `use-file-browser.ts` / `use-file-browser-keyboard-navigation.ts`（越界，属 navigator 分屏）。
- `#661`（WebKit 合成）保持「条件观察位」，本环不做。

---

## 2. 实现落点（唯一写集 = worker 子会话 `mvs_e155f6f442d54ba68d5d6fec737d2bd9`）

| 文件 | 状态 | 作用 |
|---|---|---|
| `src\modules\nav-sidebar\utils\nav-sidebar-row-navigation.ts` | 新增 | 纯计算：方向键 → 下一个 key（**到头不循环**） |
| `src\modules\nav-sidebar\utils\__tests__\nav-sidebar-row-navigation.test.ts` | 新增 | 上表单测 |
| `src\modules\nav-sidebar\composables\use-nav-sidebar-panel-state.ts` | 新增 | **模块级共享状态**：按 panelId 记 activeKey / scrollTop / 选中行矩形 |
| `src\modules\nav-sidebar\composables\__tests__\use-nav-sidebar-panel-state.test.ts` | 新增 | 上表单测 |
| `src\modules\navigator\components\file-browser\utils\nearest-rect.ts` | 新增 | **上游 `5a374462` 原文件逐字落到上游原路径**（审计工具按路径命中，异路径必然记 0） |
| `src\modules\navigator\components\file-browser\utils\__tests__\nearest-rect.test.ts` | 新增 | 上游原测试逐字落位 |
| `src\modules\nav-sidebar\nav-sidebar.vue` | 改 | 图标轨上下键 + → 进入面板；面板关闭后焦点还给触发按钮 |
| `src\modules\nav-sidebar\components\quick-access-panel.vue` | 改 | 面板内键盘导航 + 状态存取 |
| `src\modules\nav-sidebar\components\remote-nav-panel.vue` | 改 | 同上 |
| `src\modules\nav-sidebar\components\quick-access-entry.vue` | 改 | 行标记（`data-nav-panel-row` / `data-nav-row-key` / `aria-selected` / `data-nav-row-active`）+ 选中高亮 CSS |
| `src\modules\navigator\utils\blur-focused-dir-entry.ts` | 改 | 焦点在 nav 面板里时不抢焦点（上游用 `.navigation-panel` 类名，AFM 无此类名 → 改用 AFM 自己的 `[data-nav-panel]` 标记） |

控制器**未改任何产品代码**；控制器只改了工具文件 `scripts\audit-upstream-port.mjs`（新增 `--working-tree` 开关，判定算法一行未动，见 §5.3）。

### 2.1 交互规格（实现口径）

- 面板容器：`data-nav-panel="quick-access|remote"`、`tabindex="-1"`；行：`data-nav-panel-row`、`data-nav-row-key`、
  `aria-selected`、`data-nav-row-active="true"` + 可见高亮 `hsl(var(--foreground) / 8%)`。
- 面板内：`↑/↓` 移选中行、`Home/End` 首尾行、`Enter/Space` 打开选中行、`Esc/←` 退出面板（焦点回触发按钮）。
- 图标轨：`↑/↓` 在轨上按钮间移动焦点（不循环），`→` 进入该按钮对应的面板（快速访问面板仅在 `quickAccessOnHover` 为真时存在）。
- 面板是 hover 驱动的，键盘进入时用 `quickAccessKeyboardOpen` / `remoteKeyboardOpen` 把面板「钉住」，
  否则焦点一离开按钮 Tooltip 就把面板收走（面板卸载，键盘焦点随之丢失）。

### 2.2 与上游的**诚实差异**

| 维度 | 上游 `bd28f69f` | 本环实现 |
|---|---|---|
| 焦点模型 | 容器为唯一 Tab 停靠点，**程序化 focus 到行** | 容器持焦点 + `aria-activedescendant` 式语义（行带 `aria-selected` / `data-nav-row-active`） |
| 行 role | 上游 tree-view 行 | AFM 侧保持既有 `role="button"`（行内还嵌着编辑铅笔按钮），用 `aria-selected` 标注选中 |
| 快捷键注册 | 上游新增 2 个 i18n key + 快捷键表 | **不新增**（本批不引入上游快捷键注册表） |
| 面板组件树 | 上游 `navigation-panel/*` | **不引入**，能力重写进 AFM 自有 nav-sidebar |

> 因为上游是「在 navigation-panel 组件树里改写」，而本环是「在 AFM 自有 nav-sidebar 里重写」，
> **行级命中审计天然看不见这部分**——这是口径限制，不是把事做成了，见 §5。

---

## 3. 门禁（控制器侧独占机器复跑）

- 命令：`npm run check` = `ts` → `lint:check` → `test:unit:run` → `verify-changelog` → `verify:sandbox`
- 脚本：`.superpowers\sdd\b97\check.cmd`（纯 ASCII；stdout → `check.log`，退出码 → `check.exitcode.txt`）
- 日志：`.superpowers\sdd\b97\check.log`

| 轮次 | 结果 |
|---|---|
| 第 1 轮（worker 初稿） | `ts` 通过；`lint:eslint:check` **72 errors**，全部落在 worker 自己的 6 个文件（`@stylistic/*` + 1 条 `func-style`），仓库其余文件干净 → 已回派 worker 修 |
| 第 2 轮（worker 修后） | 见 §3.1 |

### 3.1 第 2 轮门禁最终结果

worker 自跑 + 控制器侧复跑，两边结论一致：

| 门禁 | 退出码 | 结果 |
|---|---|---|
| `npm run ts`（vue-tsc --build） | **0** | 0 error |
| `npm run lint:eslint:check`（全仓 `eslint . --max-warnings 0`） | **0** | 0 error / 0 warning |
| `npm run lint:stylelint:check`（全仓 stylelint） | **0** | 0 warning |
| `npm run test:unit:run`（全量，独占机器复跑） | **0** | **Test Files 371 passed (371) / Tests 4008 passed (4008)** |
| 定向单测（nav-sidebar + nearest-rect + navigator/utils） | **0** | 15 files / 223 tests passed |

- 第 1 轮那 72 条 eslint 错误**全部落在 worker 自己本轮新增/改动的 6 个文件**（`@stylistic/object-property-newline`、
  `object-curly-newline`、`quote-props`、`brace-style` + 1 条 `func-style`），仓库其余文件干净 —— 说明是本轮引入的风格问题，不是历史欠账。
- `--fix` 修掉 71 条；剩 1 条 `func-style` 实际位置是 `nav-sidebar.vue` 的 `focusNavPanelRoot` 内
  `const tryFocus = () => {...}`（不是 `getRailButtons`，后者本来就是函数声明），已改成函数声明并去掉残留分号。
- worker 第一次跑全量单测时出现 `352 files / 3842 tests passed` 但 **exit 1**，尾部是 19 条
  `[vitest-pool]: Failed to start forks worker … Timeout waiting for worker to respond`：
  起因是它把 eslint / vue-tsc / 全量单测 4 个重活并发跑在同一台机器上，vitest worker 抢不到资源，**不是用例失败**；
  独占机器复跑后 371 files / 4008 tests 全绿、exit 0。
- 控制器侧另跑 `npx eslint --max-warnings 0`（本批 8 个文件）= 0、`npx stylelint "src/modules/nav-sidebar/**/*.{css,vue}"` = 0，
  日志 `.superpowers\sdd\b97\lint6.log`，退出码 `lint6.exitcode.txt` / `stylelint6.exitcode.txt`。

---

## 4. 真机验收（打包产物级）

### 4.0 口径与前提

- **验收对象**：`npm run tauri:build` 的打包产物（`tauri dev` 结论一律作废）。
- **判据全部数字化**：本会话的模型看不到图片，所有画面判据只走
  `b97-probe.ps1 -Action diff` 的 `changed_pixels` / `bands` / `BAND y=..h=..`，
  以及 `b97-act.ps1 -Dump` 的 UIA 元素计数与 `name`/`cls`/`rect`。
- **驱动**：`.superpowers\sdd\b97\b97-act.ps1`（301 行）。执行顺序固定
  `-MoveAt → -ClickAt → -Keys → -Where → -Rows → -Selected → -Dump → -Shot`；
  内置 `SetProcessDPIAware()`、Default 桌面断言（不在 Default 桌面 → exit 3）、
  `PrintWindow(hwnd, hdc, 2)`、`ForceForeground`、`FindWebViewChild` 找 `Chrome_RenderWidgetHostHWND`。
- **差分**：`.superpowers\sdd\b97\b97-probe.ps1 -Action diff -A <png> -B <png>`，
  **两图一致 → exit 10（`changed_pixels=0`）；存在差异 → exit 0**。
  外层必须 `$PSNativeCommandUseErrorActionPreference=$false` 并自行打印 `EXIT=`，
  否则 exit 10 会把整条命令判成 failed。
- **坐标**：本机 3840×2160 物理 / 2194×1234 逻辑 @175%；驱动入参是**物理像素**。
  抓帧是客户区 **2233×1259**，UIA 给的是**屏幕坐标**，客户端 y = 屏幕 y − 5。
- **删除性操作零**：全程只做悬停、点击、按键、UIA 读取、抓帧；未删改任何用户文件。

### 4.1 打包产物指纹（构建 exit 0）

构建：`.superpowers\sdd\b97\build.cmd`（纯 ASCII，stdout → `build.log`），`build.exitcode.txt` = **0**。

| 产物 | 字节 | sha256 | mtime |
|---|---|---|---|
| `src-tauri\target\release\alpha-file-manager.exe` | **88 689 664** | `A3B62288D9F4B4BC0838E0908FD89A14ACB01BCF829FDFE3A9C93C7A53147AE7` | 2026-12-01T23:46:46 |
| `...\bundle\nsis\Alpha File Manager_4.0.2_x64-setup.exe` | **46 942 178** | `A4AC68B07502A048EDA1E962B96765604D8FC962D59A69D86F0FF6C2BF35DF95` | 2026-12-01T23:46:44 |

- 安装包副本落在 `release\local-builds\`（同大小、同 sha）。
- **`release\` 根目录的 4.0.2 仍是 11-30 旧包**：46 978 466 B / `2361BEB659C1334A59108B6FFA1C5DEC26333B4CEAAA8166B60D32CCB6C7BFD7` / 2026-11-30T20:29:28。
  **未替换、未上传、未打 tag**（见 §6）。

### 4.2 Phase A：面板内键盘导航（判绿）

验收实例以打包产物启动，图标轨坐标 @175%：`46,203` = 快速访问触发、`46,413` = 远程面板。
面板 Group `quick-access-panel` rect = `94,82,525×1168`。

| # | 操作 | 帧差 | 结论 |
|---|---|---|---|
| A0 | 关态（`2100,1150` + `ESC`）vs 开态（`46,203`） | `changed_pixels=569088 bands=2`（`y=33..50 h=18`、`y=77..1256 h=1180`），UIA 295 → 398 | 面板确实开合，基线成立 |
| A1 | `RIGHT`（进面板/重开） | `563281 px` / `y=76..1256 h=1181` | 面板可见 |
| A2 | `DOWN`（第 1 行 → 第 2 行） | `44970 px` / `y=203..312 h=110` | 选中行下移 |
| A3 | `DOWN`（第 2 行 → 第 3 行） | `44736 px` / 2 带 `y=258..312 h=55`、`y=363..417 h=55` | 高亮带跟随 |
| **A4** | **阴性对照**：面板持焦点按 `X` | **`changed_pixels=0 bands=0 EXIT=10`** | `X` 无绑定 → 0 差异 |
| **A4'** | 紧接 `DOWN` | `46879 px` / `y=179..227 h=49`、`y=523..632 h=110` | 与 A4 对照 ⇒ **焦点确在面板内**，A4 的 0 有信息量 |
| A5 | `DOWN` + `UP` 回原位 vs 基线 c1 | `2208 px` / `1 带 y=179..227 h=49` | 基本回位；残留带见 §4.4 |
| **A6** | `HOME,DOWN,DOWN` 归零到第 3 行后 `ENTER` | DUMP **400 → 583**；新增标签页 `00数据汇总分析`（`type=Text y=29`，与既有 `release`/`00selfmade`/`src` 并列）；出现 `address-bar__breadcrumbs`（`1043,97,449,62`）与 `file-browser-list-view__header-*`，页面切到 file-browser | **`ENTER` 语义命中**：预测「第 3 行 = `00数据汇总分析`」被实测证实 |
| A7 | `ESC`（焦点在面板内） | 面板关闭，焦点回图标轨，DUMP 回落 | 退出路径成立 |

- 预测先给出、再实测：第 3 行名字由 UIA Group 聚合名 + 行 rect 反推，实测新标签页名与之逐字一致 ⇒ 不是事后解释。
- **父级链路 NOT VERIFIED**：`-Where` 读 `address-bar__part` 恒 `PARTS count=0`（面包屑子项名不暴露）；点地址栏编辑按钮 `1520,128` 后仍未出现 `Edit` 控件，元素数 583 → 761 疑为弹出层。
  因此「新标签页 = 预测叶子名」只是**弱链证据**，从 `00数据汇总分析` 往上的父级路径**未证实**。

### 4.3 Phase B：切换面板保留选中行 / 滚动位置（判绿，含非平凡滚动）

**行保留**：`-MoveAt 46,203`（quick）→ `-MoveAt 46,413`（remote）→ `-MoveAt 46,203`（quick）。

| 对比 | 帧差 | 结论 |
|---|---|---|
| p0（quick）vs p1（remote） | `163986 px` / 2 带 `y=179..227 h=49`、`y=389..943 h=555` | 面板**确实切换过**（UIA 756 / 787） |
| **p0 vs p2（回到 quick）** | **`changed_pixels=0`** | 行选中状态**逐像素复原**；因 p0≠p1，此 0 有鉴别力 |

**滚动保留（非零，非平凡）**：面板内容高于视口 —— 分区 trigger `收藏夹 153,82`、`已标记 153,1093`、
`常用 153,1398`、`历史 153,1476`，后两者 `offscreen=True`（落在 1168 高的面板之外）。

| # | 操作 | 观测 |
|---|---|---|
| B1 | `-ClickAt 46,203` → `RIGHT,END` | `常用` y **1398 → 1272**（滚动 **126 px**）、`历史` 1476 → 1350 |
| B2 | 切 remote（DUMP 431）再切回 quick（DUMP 400） | `常用` 仍 **1272**、`历史` 仍 **1350** |
| B3 | q1 vs q2 帧差 | **`changed_pixels=0`** |

⇒ **滚动位置与选中行一并被保留**，且位移量非零（126 px），不是「0 == 0」的平凡结论。

### 4.4 降级 / 未证实项（如实记录）

1. **2208 px 残留带未解释**：`DOWN+UP` 往返后与基线仍差 1 带（客户端 `y=179..227 h=49`）。同一带也出现在 quick↔remote 切换里，
   疑为面板顶部随交互变化的小元素（UIA 侧无独立元素可定位）。**故不主张逐像素可复现**，只主张「选中行/滚动位置的保留」这一点被 p0 vs p2、q1 vs q2 的 0 差异证实。
2. **`-Rows` / `-Selected` 不可用 → NOT VERIFIED**：UIA 对 `<div role="button">` 不暴露 ClassName，面板行 0 命中；
   `aria-selected` + `role="button"` 也非合法组合。改走「UIA 元素计数 + 像素差分」双口径。
   **这是探针够不到对象，不是产品缺陷。**
3. **ENTER 的父级链路**：见 §4.2 末条，NOT VERIFIED。
4. **未做**：`#661`（WebKit 合成）按裁决保持条件观察位，本环不做；`navigator.vue` / `use-file-browser.ts` 越界未验。

### 4.5 用户数据安全（备份 → 还原已核对）

- 破坏性动作前置：`.superpowers\sdd\b94\app.ps1 -Action backup` → `BACKUP ok files=38`（含 manifest + sha256）。
- 验收结束 `Get-Process alpha-file-manager | Kill()`（PID 52580）。
- **踩坑**：Kill 后 3 秒仍有 1 个同名进程残留 → `restore` 被自身守卫拦住，报 `ERR=STILL_RUNNING count=1` EXIT=4（还原未执行）。
- 处置：轮询 Kill 至计数归零（`ZERO at attempt 0` / `FINAL_ALIVE=0`）后再还原 → **`RESTORE ok verified_files=38`**，38 个文件哈希逐一核对通过。

**真机验收证据目录**：`.superpowers\sdd\b97\evidence\`
—— UIA 转储 `uia-tree-00/01`、`uia-a0-closed`、`uia-a1-open`、`uia-b1`、`uia-c1-row3`、`uia-c2`、`uia-c6`、`uia-c7`、`uia-c8-edit`、`uia-p-closed`、`uia-p0-quick`、`uia-p1-remote`、`uia-p2-quick2`、`uia-q1-end`、`uia-q1r`、`uia-q2-back`；
PNG `a0..a5`、`b1..b4`、`c1-row3`、`c2-negx`、`c3-down`、`c4-up`、`c5-home2`、`c7-enter`、`p-closed`、`p0-quick`、`p1-remote`、`p2-quick2`、`q1-end`、`q1r-remote`、`q2-back`、`s1..s7`、`shot-00-boot`。

---

## 5. 上游移植命中率审计（判决工具口径）

### 5.1 HEAD 基线（`node scripts/audit-upstream-port.mjs --max 100`）

- merge-base = `0f723276`；upstream commits not in AFM = **1459**
- `bd28f69f` = **9%** → 落在「behind」档（<60%）
- `5a374462` = **0%** → 落在「behind」档（<60%）

`bd28f69f` 文件级明细（HEAD 基线）：

```
  0%  (0/2)   ×17  src/localization/messages/*.json          ← 本批裁决不吸收
  0%  (0/10)  src/modules/navigator/components/navigation-panel/navigation-panel-frame.vue   [AFM 无此文件]
  0%  (0/12)  .../navigation-panel-toggle.vue   [AFM 无此文件]
  0%  (0/40)  .../navigation-panel.vue          [AFM 无此文件]
  0%  (0/2)   .../tree-view/directory-tree-context.ts   [AFM 无此文件]
  0%  (0/12)  .../tree-view/tree-view-node.vue   [AFM 无此文件]
  0%  (0/31)  .../tree-view/tree-view.vue       [AFM 无此文件]
 75%  (3/4)   src/modules/navigator/components/navigator-toolbar-actions/navigator-toolbar-actions.vue
 16%  (8/50)  src/modules/navigator/pages/navigator.vue
  0%  (0/25)  src/modules/navigator/utils/__tests__/blur-focused-dir-entry.test.ts   [AFM 无此文件]
  0%  (0/57)  src/modules/navigator/utils/__tests__/navigator-pane-switch.test.ts     [AFM 无此文件]
  0%  (0/5)   src/modules/navigator/utils/blur-focused-dir-entry.ts
  0%  (0/30)  src/modules/navigator/utils/navigator-pane-switch.ts   [AFM 无此文件]
  0%  (0/4)   src/modules/settings/ui/categories/shortcuts/shortcuts.vue
 77%  (20/26) src/stores/runtime/shortcuts.ts
  0%  (0/2)   src/types/user-settings.ts
```

`5a374462` 文件级明细（HEAD 基线）：

```
  0%  (0/1)   src/modules/navigator/components/file-browser/composables/use-file-browser-keyboard-navigation.ts
  0%  (0/42)  src/modules/navigator/components/file-browser/composables/use-file-browser.ts
  0%  (0/2)   src/modules/navigator/components/file-browser/file-browser.vue
  0%  (0/32)  src/modules/navigator/components/file-browser/utils/__tests__/nearest-rect.test.ts   [AFM 无此文件]
  0%  (0/26)  src/modules/navigator/components/file-browser/utils/nearest-rect.ts                      [AFM 无此文件]
  0%  (0/8)   src/modules/navigator/pages/navigator.vue
```

### 5.2 工作区口径（`--working-tree`，成果）

日志 `.superpowers\sdd\b97\audit-worktree.log`。与 §5.1 同算法，只换了 AFM 侧文件的内容来源。

| commit | HEAD 基线 | 工作区 | 净增 |
|---|---|---|---|
| `bd28f69f` | 9% | **10%** | +1 pt |
| `5a374462` | 0% | **52%** | +52 pt |

逐文件增量（只列有变化的）：

| 文件 | HEAD | 工作区 |
|---|---|---|
| `src/modules/navigator/utils/blur-focused-dir-entry.ts` | 0% (0/5) | **80% (4/5)** |
| `src/modules/navigator/components/file-browser/utils/nearest-rect.ts` | 0% (0/26) `[AFM 无此文件]` | **100% (26/26)** |
| `src/modules/navigator/components/file-browser/utils/__tests__/nearest-rect.test.ts` | 0% (0/32) `[AFM 无此文件]` | **100% (32/32)** |

- `blur-focused-dir-entry.ts` 的 5 行里命中 4 行：上游加的是
  `&& !activeElement.closest('.navigation-panel')`，AFM **没有 `.navigation-panel` 这个类名**，
  worker 改用 AFM 自有标记 `&& !activeElement.closest('[data-nav-panel]')` —— 语义等价、标记不同，
  所以那一行必然不命中，这是**有意的适配**，不是漏做。
- `nearest-rect.ts`（26 行）与它的测试（32 行）**逐字落到上游原路径 → 100% 命中**。
  这是本环唯一「原样吸收」的上游代码；也是为什么必须落原路径：审计工具按上游路径在 AFM 同路径找文件，
  换个目录就必然记 0。

### 5.3 `--working-tree` 开关的透明说明

- 改动点**只有一处**：`readAfmFile()` 在 working-tree 模式下改读工作区文件（读不到再回落 `HEAD:`）。
- **判定算法一行未动**：新增行提取、trim 后行集合比对、文件级/提交级百分比、阈值分档与默认模式完全一致。
- 默认行为**不变**：不带该开关时仍读 `HEAD:<file>`。
- 原因：接力链禁止 git 提交，工作区成果不在 HEAD 里，默认模式永远看不到。
- 报告同时给出 HEAD 基线与工作区两个数字，差值才是本批的净贡献。

### 5.4 诚实结论（不粉饰）

**按判决工具的 commit 级口径，本环这两个上游 commit 都落在「behind」档，都没到 90% landed：**

| commit | commit 级 | 档位 |
|---|---|---|
| `bd28f69f` | 10% | <60% → **behind** |
| `5a374462` | 52% | <60% → **behind** |

**为什么是这个数，以及它说明了什么：**

1. `bd28f69f` 的新增行里，**主体是被裁决明确不吸收的部分**：
   上游 `navigation-panel/` 组件树 6 个文件 107 行 + 17 个语言包各 2 行 i18n = 141 行，
   外加 `navigator-pane-switch.ts` 及其测试 87 行（属 navigator 分屏）。
   这些合计占该 commit 新增行的大头，逐字命中必然是 0。
   AFM 侧对应的能力**是重写**的：写进了 `src/modules/nav-sidebar/*`（上游根本没有这个模块），
   行级审计按「上游新增行是否出现在 AFM 同路径文件里」判定，**原理上就看不见重写**。
2. `5a374462` 里真正可移植的纯算法件（`nearest-rect.ts` + 其测试 = 58 行）**已 100% 逐字落地**；
   没落地的是 navigator 分屏侧的 53 行（`use-file-browser.ts` 42 行 + 其余 11 行），按裁决**越界不吸收**。
   58 / 111 ≈ 52% 就是这个结构决定的数字。
3. **code-only 第二口径**（剔除 i18n JSON 与文档类文件，只看代码行）：
   `bd28f69f` = 35/312 ≈ **11%**；`5a374462` = 58/111 ≈ **52%**。两档都仍在 behind 档，与 commit 级结论一致。

**因此本环的诚实表述是：**

- 「上游代码逐字吸收」的部分 = `nearest-rect.ts` + 其测试（58 行，100% 命中）+ `blur-focused-dir-entry.ts` 的等价适配（4/5 行）；
- 「能力已实现」的部分 = 面板内键盘导航 + 切换面板保留选中行/滚动位置 —— **但它落在 AFM 自有 nav-sidebar，不在上游路径上，
  行级审计计不到**；
- **不能**写成「≥90% landed」，也不能说「上游两个 commit 已移植完成」。
  本环真正做到的是：**按裁决把两个能力嫁接进 AFM 自有 nav-sidebar，并把可逐字吸收的那部分做到 100% 命中**；
  审计数字低的原因是**裁决口径**（故意不吸收的大头）+ **重写移植的度量局限**，不是功能没做。
- 裁决本身出自 `docs\plan-2026-12-03-batch93-upstream-roadmap.md` §2.5（用户 2026-12-01 拍板），
  与本环 §1「不做」清单一一对应。

---

## 6. 发布 / 分发检查点

- human checkpoint「release or distribution of artifacts」**命中** → **blocked by design**：本环不发布、不上传、不替换 `release\` 根目录的 4.0.2 旧包。
- 新构建产物按 `scripts\publish-bundle-to-release.mjs` 的规则落到 `release\local-builds\`（同名且内容不同 → 改写 quarantine，不覆盖已发布资产）。

---

## 7. 本轮工具坑

1. bash 工具的 shell 是 **PowerShell**；`cd /f/...` 会报「找不到路径 F:\f\...」。用绝对路径，或 `Set-Location`——但 `Set-Location` + 写文件重定向会被本地硬安全策略拦，**后台长任务一律用绝对路径调用**。
2. `scripts\audit-upstream-port.mjs` 的 `--max N` 是**阈值**不是 commit 上限：它会遍历 merge-base 之后**全部 1459 个 upstream commit**，单次跑 ≈ 25 分钟，必须后台跑。
3. `npm run tauri:build` 自带 `scripts\publish-bundle-to-release.mjs`：同名 + 内容不同 → 写 `release\local-builds\`，**不会**覆盖 `release\` 根目录的已发布包。
4. UIA 全扫 Descendants 在本应用 Chromium 树不可靠 → 须「精确 FindFirst + 屏幕实拍」双口径。
5. 审计工具读 `HEAD:<file>` → 看不见未提交成果，这正是 `--working-tree` 的来由。
6. 上游语言包是 **17 个**（ch,de,en,es,fa,fr,he,hi,hy,it,ja,pt,ru,sl,tr,ur,vi），不是任务书里写的 18。
7. `-MoveAt` 只产生悬停、**不建立键盘焦点**：纯悬停后 `RIGHT/DOWN` 完全无反应（0 px）。必须先 `-ClickAt` 轨道按钮。
8. `-ClickAt 46,203` 会把**已开**的面板关掉（DUMP 400 → 297）；随后 `RIGHT` 才重开。写验收脚本时要按「先关再开」设计。
9. `b97-probe -Action diff` 在**两图一致**时 exit 10：外层不关原生命令错误语义，整条命令会被判 failed（输出其实有效）。
10. `b94/app.ps1 -Action restore` 的前置守卫要求进程数为 0；`Kill()` 后约 3 秒仍可能有 1 个同名进程残留 → `ERR=STILL_RUNNING` EXIT=4。必须轮询到计数归零再还原。
11. `Get-ChildItem -Filter` 只接受单个字符串（传数组报「无法将 System.Object[] 转换为参数 Filter」）；给差分输出接 `Select-Object -First N` 会截断上游进程导致退出码失真，改用 `Select-String`。
