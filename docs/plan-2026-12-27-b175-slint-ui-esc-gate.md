# 批次 175 计划：`verify:slint-ui` 增第 9 项静态兜底（每个 `TextInput` 必须处于收 Escape 的 `FocusScope` 内）

- 日期：2026-12-27
- 版本：5.1.3（不升版、不提交、不推送）
- 前置：`docs/handoff-2026-12-27-fluxfile-b174-network-drive-boundaries.md` §9 第 1 项（接 b173 §9 第 4 项）
- 性质：纯脚本 + 单测；**产品代码零改动**、无需打包、无真机验收项。

## 1. 目标

批次 173 修复了「窗口层对话框打开后焦点进 `TextInput`，Escape 处理在兄弟节点 `shortcut-scope` 上导致 Esc 失效」的缺陷：给 4 个组件（`modal-dialog.slint`、`remote-connection-form.slint`、`remote-name-dialog.slint`、`network-mount-dialog.slint`）共 14 个 `TextInput` 各包了一层带 `Key.Escape` 处理的 `FocusScope`。当时没有静态门禁兜底，后续新增对话框若照旧写 `TextInput` 会再次踩坑。

本批给 `scripts/verify-slint-ui.mjs` 增**第 9 项检查**：

> 全仓 `src-tauri/ui/**/*.slint` 中，每一个 `TextInput` 都必须处于某个祖先 `FocusScope` 内，且该 `FocusScope` 的 `key-pressed` 中存在一个处理 `Key.Escape` 的 `if` 块，该块内调用形如 `root.*cancel*()` 的取消回调。

这样新对话框只要写 `TextInput` 就必须同时给 Escape 出口，否则 `npm run check` 变红。

## 2. 范围与裁决

- 改 `scripts/verify-slint-ui.mjs`（保留原 1–8 项与 CLI 输出 `SLINT_UI_OK files=46 components=40 icons=43`；导出 `ROOT` / `maskSlint` / `textInputEscapeErrors` / `runSlintUiChecks` 供单测调用与变异验证）。
- 新建 `scripts/__tests__/slint-ui-gate.test.mjs`（正例 + 变异反例，证明门禁能变红）。
- 不改 `.slint` / Rust / Vue；不新增 `TouchArea`（`verify:scrim` 计数不变）；不改 `package.json`（`verify:slint-ui` 已在 `npm run check` 链里）。
- 不在本批做：其它 DPI、b170 遗留边界、带凭据挂载、网盘 OAuth、右引号字形（均记在 b174 handoff §9）。

## 3. 判定规则（第 9 项）

1. **扫描范围**：`src-tauri/ui` 下递归全部 `.slint`（与第 2 / 5 项同一份 `slintFiles` 列表）。
2. **屏蔽注释与字符串**：`maskSlint(source)` 先把 `//` 行注释、`/* */` 块注释、双引号字符串（含 `\"` 转义）逐字符替换为空格，保留长度与换行 ⇒ 注释 / 字符串里的花括号不会干扰块扫描，注释里伪造的 `FocusScope` 不算数，字符串里的 `TextInput { }` 不算数。
3. **块定位**：用屏蔽后的文本按花括号配平找到每个 `FocusScope { ... }` 与 `TextInput { ... }` 的起止区间（允许前缀 `name :=`）。
4. **祖先关系**：`TextInput` 必须被某个 `FocusScope` 严格包含（`scope.start < input.start && input.end < scope.end`）。
5. **Escape 出口**：该 `FocusScope` 体内找 `key-pressed(...) => { ... }` 处理块，块内找 `if (...Key.Escape...) { ... }` 分支，该分支体内必须有 `/root\.[A-Za-z0-9_-]*cancel[A-Za-z0-9_-]*\s*\(/i` 调用（覆盖 `dialog-cancel` / `form-cancel` / `name-cancelled` / `form-cancel()`）。
6. **不要求**：显式 `focus-on-click: false`（`combobox.slint` 既有写法没有该属性，规格 §6.9 记默认不抢焦点），避免过严。
7. **报错格式**：`<仓库相对路径>:<TextInput 所在行>: TextInput must sit inside a FocusScope whose key-pressed handles Key.Escape and calls a root cancel callback`，一处违规一条。
8. **既有 15 个 `TextInput` 盘点（全部应通过）**：`combobox.slint` 1、`modal-dialog.slint` 1、`network-mount-dialog.slint` 5、`remote-connection-form.slint` 7、`remote-name-dialog.slint` 1；`number-stepper.slint` 无 `TextInput`（用 `Text` + `FocusScope`）。

## 4. 用例矩阵（`scripts/__tests__/slint-ui-gate.test.mjs`，9 条）

| # | 用例 | 期望 |
| --- | --- | --- |
| 1 | 当前仓库源码 `runSlintUiChecks()` | `errors=[]`、`info={files:46, components:40, icons:43}` |
| 2 | 当前仓库源码 `textInputEscapeErrors(files)` | `[]` |
| 3 | 变异：`modal-dialog.slint` 的 `FocusScope {` 换成 `Rectangle {` | 1 条错、含该路径与规则文案 |
| 4 | 变异：`remote-name-dialog.slint` 的 `Key.Escape` 换成 `Key.Return` | 1 条错 |
| 5 | 变异：`network-mount-dialog.slint` 的 `root.form-cancel();` 全换成 `root.form-save();` | 5 条错（5 个输入框全报） |
| 6 | 变异：`remote-connection-form.slint` 末尾加一个未包 `TextInput` | 1 条错 |
| 7 | 变异：去掉 `FocusScope` 但在注释里伪造一整段合规 `FocusScope { key-pressed ... }` | 仍报 1 条错（注释不算） |
| 8 | `maskSlint` 去字符串 / 注释里的花括号 | 长度不变、无 `{` 残留、换行数不变 |
| 9 | 变异：在 `Label { text: "TextInput { }"; }` 字符串里写 `TextInput` | 不报错 |

## 5. 验收门禁

1. `node scripts/verify-slint-ui.mjs` 输出 `SLINT_UI_OK files=46 components=40 icons=43`、退出 0。
2. `node scripts/vitest-run.mjs run scripts/__tests__/slint-ui-gate.test.mjs` 9 passed。
3. 完整 `npm run check` 全绿（含新单测与 eslint / stylelint / 各 verify 脚本）。
4. 无产品代码改动 ⇒ 不打包、无真机验收项。

## 6. 实施步骤

1. 重写 `scripts/verify-slint-ui.mjs`：加 `resolveRoot()`（vitest 下 `import.meta.url` 非 file 方案时回退 cwd，同 `verify-scrim-coverage.mjs` 写法）、`maskSlint`、`blockEnd` / `findBlocks` / `scopeHandlesEscape`、`textInputEscapeErrors`、`runSlintUiChecks`（原逻辑原样保留为 1–8 项，第 9 项追加）、`main()` 用 `import.meta.url === file:///...` 守卫，导出供测试。
2. 新建 `scripts/__tests__/slint-ui-gate.test.mjs`（9 条）。
3. 跑局部验证（脚本本身 + 单测）→ 后台跑完整 `npm run check`（日志重定向到 `reports/b175-check*.log`，不挂管道）。
4. eslint 报格式问题（`@stylistic/arrow-parens` 等 16 条）⇒ `npx eslint --fix` 后复跑 `npm run check`。
5. 回写文档：本计划 §7、规格 §6.12.5 批次 175 证据段、§6.12.6 焦点行补一句门禁第 9 项、台账末尾三行、新 handoff。

## 7. 实施结论

- **结果**：静态兜底落地，`npm run check` 退出码 0（`reports/b175-check2.log`，21,042 B：vitest 399 files / 4480 tests ＋ 串行 3 files / 32 tests；`SLINT_UI_OK files=46 components=40 icons=43`、`SCRIM_OK files=35 touchareas=100 shell=13 inventory=35 rail=54 rightEdge=138`）。
- **改动文件（盘上字节）**：`scripts/verify-slint-ui.mjs` 14,806 B（改）；`scripts/__tests__/slint-ui-gate.test.mjs` 4,776 B（新，9 条用例）；本计划（字节见盘上）；规格 §6.12.5 批次 175 证据段 + §6.12.6 焦点行；`docs/open-items-2026-11-24.md` 末尾三行；新 handoff。
- **第 9 项规则**：见本计划 §3（屏蔽注释 / 字符串 → 花括号配平定位 `FocusScope` / `TextInput` → 要求祖先 `FocusScope` 的 `key-pressed` 中 `if (...Key.Escape...)` 分支调用 `/root\.[A-Za-z0-9_-]*cancel[A-Za-z0-9_-]*\s*\(/i`）。既有 15 个 `TextInput` 全部合规（1+1+5+7+1）。
- **单测 9 条**：当前源码正例 2 条 + 变异反例 5 条（`FocusScope→Rectangle` 1 条错、`Key.Escape→Key.Return` 1 条错、`form-cancel→form-save` 5 条错、裸 `TextInput` 1 条错、注释伪造 `FocusScope` 1 条错）+ `maskSlint` 1 条 + 字符串内 `TextInput` 1 条；局部跑 `node ./scripts/vitest-run.mjs run scripts/__tests__/slint-ui-gate.test.mjs` 得 `Test Files 1 passed (1)` / `Tests 9 passed (9)`。
- **过程中的一次失败**：首轮 `npm run check` 在 `lint:eslint:check` 退出 1（`reports/b175-check.log` 2,886 B，16 条 `@stylistic/arrow-parens` / `operator-linebreak` / `indent-binary-ops` 格式错，均可自动修复）；`npx eslint --fix` 后 `npm run lint:eslint:check` 0 warning 0 error，复跑完整 `npm run check` 全绿。
- **环境坑**：vitest 下 `import.meta.url` 是 Vite dev-server 的 URL 而非 `file:` 方案，`fileURLToPath(new URL('..', import.meta.url))` 抛 `TypeError: The URL must be of scheme file` ⇒ 用 `resolveRoot()` try/catch 回退 `process.cwd()`（照 `verify-scrim-coverage.mjs`）；否则单测连模块都导入不了。
- **未做 / 未验**：无真机项（产品代码零改动、不打包）；未加显式 `focus-on-click: false` 强制（`combobox.slint` 无此属性）；未覆盖「`focus-on-click: true` 或其它键抢焦点」这类语义问题（门禁只看静态结构）。
