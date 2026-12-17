# 批次 78 交接文档：README 中英文结构调整 + 全文去 AI 味（纯文档批，已提交并推送）

> 本文件数字均由本会话当场从盘上回读（`git diff --stat`、`npm run check` 日志、文件行数），未从摘要抄写。

## 一、背景与目标

用户指令两件事：

1. 把 GitHub README 里「FluxFile vs Sigma File Manager vs Windows 资源管理器」对比模块**上调**（原来排在「功能」章节之后，位置偏后）。
2. 对**整个 README 的文本**做优化、去除 AI 味，**英文版与中文版都要做**。

另：会话开头用户要求设置电脑 4 小时后自动关机（已执行 `shutdown /s /t 14400`，取消命令 `shutdown /a`）。

## 二、本批范围与边界

- **已提交并推送**（用户 2026-12-17 明确要求「提交并推送」）：提交 `4a50e713`「docs: move the comparison section up and tighten both READMEs」，3 files changed / 346 insertions / 241 deletions，已推 `origin/main`（`66b66622..4a50e713`）。**只推 `main`，未推 tag**（批次 77 教训：`--tags` 会把历史 tag 一并带上远端）。
- **零产品代码改动、零版本号改动、不打包、不发版**。

## 三、做了什么

### 1. 结构：对比模块上调（中英文同步）

对比章节从「功能」之后移到 **「亮点」之后、「功能」之前**，仍在所有 `x.y.z 改了什么 / What changed in x.y.z` 之前（项目铁律：对比章节必须排在版本升级说明之前）。

调整后的 `##` 章节顺序（两份一致）：

1. `## ✨ Highlights` / `## ✨ 亮点`
2. `## ⚖️ FluxFile vs Sigma File Manager vs Windows Explorer` / `… vs Windows 资源管理器`
3. `## 🧭 Features` / `## 🧭 功能`
4. `## 📸 Screenshots` / `## 📸 界面`（内含全部 `### x.y.z 改了什么`）
5. `## 📦 Download & install` / `## 📦 下载与安装`
6. `## 🆕 What's new in 3.8.0` / `## 🆕 3.8.0 新增了什么`
7. `## 👥 Community` / `## 👥 社区`
8. `## 💻 Build from source` / `## 💻 从源码构建`
9. `## Credits` / `## 致谢`
10. `## License` / `## 许可证`

对比表 20 行数据、图例行（`✅ has it · ➖ not part of that project · ❌ cannot` / `✅ 有 · ➖ 这个项目里没有 · ❌ 做不到`）、三条收尾引用块全部保留。

### 2. 文本：全文去 AI 味（按 `shuorenhua` 技能 `structural` 范围）

- 收紧绕弯长句、拆开分号串联的长句、删空话与口号式断言（如英文亮点里的 `Zero configuration.`、中文里的「零配置。」）。
- **保留**：全部事实（版本号、数字、sha、日期、PR 号、路径、命令、链接、代码 span、emoji、徽章、图片、语言切换条）与作者自己的判断（如「The best file manager for Windows and Linux」「最好用的资源管理器」、关于资源管理器的诚实提醒）。
- **不新增断言**，不改变褒贬方向与判断强度。

### 3. 顺带修掉的三处旧问题

1. 英文对比章节收尾引用块里把本应用写成旧品牌 **Alpha File Manager** ⇒ 改为 **FluxFile**（5.0.0 升级说明里「从 Alpha File Manager 4.0.6 升级」属历史指代，**未动**）。
2. 两份 README 顶部标语末尾各有一个**悬空 `**`**（渲染成字面星号）⇒ 已删（英文由子会话删、中文由本会话删）。
3. **39 张发布说明表**表头 3 列（`| | | |`）而数据行只有 2 列 ⇒ 统一成 2 列（英文 20 张、中文 19 张）。GFM 规范下分隔行与表头列数不一致会导致整块不被识别为表格。

## 四、门禁（盘上回读）

`npm run check` → **CHECK_EXIT=0**，日志 `.superpowers/sdd/b78-readme-check.log`：

- `vue-tsc --build`：通过
- `eslint . --max-warnings 0` / `stylelint`：通过
- 单测：**Test Files 386 passed (386) / Tests 4180 passed (4180)**；另有一组 3 files / 32 tests 通过
- `verify-changelog`：`OK CHANGELOG.md 覆盖当前版本，条目顺序正确。`
- `verify:readme`：`OK README.md 的语言切换条之外没有中文。`
- `verify:changelog-language`：`OK CHANGELOG.md 全文没有中文。`
- `verify:commit-subject-language`：`OK HEAD 全历史 + 待提交标题都没有中文。`
- `verify:sandbox` / `verify:tokens` / `verify:icons` / `verify:sliders`：全部 OK

⚠️ 观察项：单测用例数 **4180**，比批次 77 台账里的 **4179** 多 1。**原因未单独取证** —— 最可能是 `readme-markdown-table.test.ts` 按表格形态生成用例，改了 39 张表的列数后用例数随之变化；未逐条核对，不作为结论。

## 五、已验证 / 推断 / 未验证

### 已验证

1. 门禁全绿（见 §四，CHECK_EXIT=0）。
2. 两份 README 章节顺序一致，对比章节位于「亮点」之后、「功能」之前。
3. 英文 README 除语言切换条外零 CJK（机器校验通过）。
4. 表格列数全部自洽（单测 `readme-markdown-table.test.ts` 随全量门禁通过）。
5. 文件行尾风格未变（LF、无 BOM、首行 `<!-- markdownlint-disable MD033 MD041 -->` 保留）。

### 推断（未单独取证）

1. 事实零丢失 —— 两个子会话各自用「与 `HEAD` 版本做 URL / 代码 span / 数字 / 图片链接 / emoji 多重集比对」的方法自证 diff 为 0，本会话**未复跑该比对脚本**；我只人工抽检了英文开头与中文 5.1.2 段落。
2. 中文版改写后的语气是否完全符合你的口味 —— 属主观判断，未做二次人工通读。

### 未验证

1. **未在 GitHub 页面实看渲染效果**（表格渲染、图片、排版）—— 已推送，但**仍未打开页面核对**，下一棒应看一眼仓库首页。
2. 未发版（无版本号变动）；远端 README 已是新内容（`origin/main` = `4a50e713`）。

## 六、证据路径

| 证据 | 路径 |
| --- | --- |
| 门禁全量日志 | `.superpowers/sdd/b78-readme-check.log` |
| 改动统计 | `git diff --stat`（README.md 263 行变动、README.zh-CN.md 217 行变动；合计 239 insertions / 241 deletions） |
| 改动文件 | `README.md`（625 → 622 行）、`README.zh-CN.md`（576 → 577 行） |

## 七、本轮踩坑

1. **bash 工具禁止「先 `cd` 再重定向写文件」**（本地安全策略报 `write/delete targets cannot be verified safely after a command working directory change`）⇒ 改用 `npm run check --prefix "F:\soft\00selfmade\FluxFile" > "绝对路径\log" 2>&1`，不要 `cd`。
2. **`npm run check` 全量耗时约 8.5 分钟**（单测 Duration 506.86s）⇒ 前台 60 秒后会被转后台，只能用同一个 task_id 反复 `task_output` 等到终态，不要另起等待命令。
3. **两份 README 合计 120 KB，手工改写会撑爆上下文** ⇒ 拆给两个 `worker` 子会话各管一份（文件不重叠），父会话只做派发、抽检与门禁。派发时必须写明：表格列数一致性、英文零 CJK、品牌名口径、不得 commit。
4. **中英文需要父会话对齐**：子会话各自删了「零配置」类口号，但中文版顶部残留的悬空 `**` 子会话判为「任务外」没动 ⇒ 父会话收口时补删。**中英文两份的措辞删改应由父会话最后对一遍**。
5. **GFM 表格判据**：表头与分隔行列数必须一致（否则整块塌成一段话）；数据行比表头少列不算缺陷（GFM 补空单元格）。本批把 39 张表从「表头 3 列 / 数据 2 列」统一为 2 列，属保守做法。

## 八、下一步计划（未启动）

1. **在 GitHub 页面实看渲染** —— 确认对比章节位置、39 张表渲染、图片与徽章正常（本批已推送，未实看）。
3. 批次 77 遗留（与本批无关，仍 OPEN）：侧车部署口径统一（legacy 目录双投）、写回链路在新发布包上复验、扩展 0.6.6 独立安装包真机重装、`package-lock.json` 根版本仍是 5.0.2。
