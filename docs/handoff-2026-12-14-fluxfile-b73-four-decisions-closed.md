# 批次 73 交接文档 —— 台账 4 项待拍板事宜按推荐方案全部落地

> **日期**：2026-12-14
> **仓库**：`F:\soft\00selfmade\FluxFile`（FluxFile，仓库 `kizemo/FluxFile`）
> **本批性质**：**零产品代码改动**。只改了 3 处文档（`AGENTS.md` §A9、本台账、本交接文档）+ 做了 2 处**机器级**修复（可逆）。
> **用户指令原文**：「请先读 F:/soft/00selfmade/FluxFile/AGENTS.md（重点 §0、§2）、docs/handoff-2026-12-14-fluxfile-5.1.0-release.md 与 docs/open-items-2026-11-24.md 首行，自行掌握背景、目标、进度与下一阶段计划后再动手；禁止用 tauri dev 做界面验收，release 验收必须备份、灌夹具、先杀进程再 restore。四项待拍板事宜，根据你的推荐方案执行」

---

## 一、接手这批时的状态（盘上回读，不是记忆）

- **上一棒**：批次 72 已把 **5.1.0 正式发版**闭环（提交 `b333dc11`、tag `v5.1.0`、安装包 47,522,933 B、winget 上游 PR #506020），随后 `290760ae` 补了发版交接文档与台账。
- **本批开工时**：HEAD = `290760ae`，`git status --porcelain` = **0 行**（工作区干净）。
- **台账 `docs/open-items-2026-11-24.md` 里挂着 4 项待拍板**（§2 OPEN 区）：
  ① 云盘索引配额口径；② 云盘目录递归检索口径；③ 是否允许跑 `rustup` 修 stable 工具链；④ 是否保持 Windows 4689 审计开启。
- **读完后第一手判断**：① ② 其实**早已闭合**（批次 69 / 批次 70 就拍板并落地了），真正还开着的只有 **③ 工具链** 和 **④ 4689**。本轮照旧把 4 项逐项复核并落账，不假装「4 项都没做过」。

---

## 二、四项逐项结论

### 2.1 ① 云盘索引配额口径 —— **沿用 A，不改实现**（零改动）

- **原口径**：批次 69 用户拍板「按推荐方案执行」⇒ 沿用 **A「每连接 20k + 合计随连接数伸缩」**（真机实测 百度 20000 + 夸克 1870 = 21870 条），明确**不改**成全局 60k、不做分页续扫。
- **本轮复核（盘上回读）**：`%APPDATA%\com.sigma-file-manager.app\remote-index\meta.json` **仍存在**，segments `max_doc: 23334`，与批次 45 / 批次 69 的 **23,334 条**逐位一致 ⇒ 口径与实现**都没有漂移**。
- **处置**：**零改动**。台账 §1 的行补了「批次 73 复核无改动」标注，§2 的待拍板行标成 `~~已闭合~~`。
- **不做什么**：不改配额算法、不重建索引、不碰用户真实数据（重建会写 `remote-index/`，本轮无必要）。

### 2.2 ② 云盘目录递归检索口径 —— **走云盘索引，已闭合**（零改动）

- **原口径**：批次 69 拍板走**云盘索引**（快、零 API 配额），批次 70 把 UI 侧的「范围声明」落地并真机坐实（CDP 取证：过滤框收到 `mp4`、状态栏「云盘搜索仅覆盖已建索引范围」上屏、`errorFound=false`、云盘 mp4 结果命中）；后端检索通道（批次 59）与前端报错透传（批次 65）此前已就位。
- **本轮复核**：实现与 17 个语言包文案都在盘上，**无需任何改动**。
- **处置**：**零改动**。台账同样标 `~~已闭合~~`。
- **不做什么**：**不要**顺手改成「网盘实时遍历」——那会烧 API 配额，是拍板时被明确否掉的路线。

### 2.3 ③ 本机工具链 —— **修 shim，不修 stable**（已执行，坐实）

- **原状态**：台账 §2 写着「本机 `stable` 工具链损坏 ⇒ `npm run tauri:build` 与 `npm run tauri -- build` 两条路径在本机当前是坏的」；批次 69 的拍板是「**本轮不跑 `rustup`**」。
- **本轮现场回读**（`reports/b73-facts.txt` / `b73-facts2.txt`）：
  - `~/.cargo\bin` 里只有 `cargo-audit.exe` / `cargo-tauri.exe` / `rustup.exe` / `tauri-driver.exe` / `tauri.exe` —— **没有 `cargo.exe` shim**，而**该目录已在用户 PATH**（USER 与 PROC 两处都命中）⇒ 「cargo 找不到」不是 PATH 问题，是**代理文件被删了**。
  - rustup toolchains：`stable`（default，`libcore-*.rlib` **2,314,352 B = 残缺桩**）、`1.85.0`（54,096,342 B）、`1.90.0`（58,969,112 B = 健康）。
  - `rustup show` 的 active = **1.90.0**，原因是**目录 override**（`F:\soft\00selfmade\FluxFile` 与 `src-tauri` 两处）。
- **根因**：**两条路坏掉的真因是缺 shim，不是 stable 残缺**。rustup 的「代理」本来就**是 `rustup.exe` 的副本**（同一文件、同一大小 12,814,336 B）—— 补回名字即可，不需要下载任何东西。
- **处置（推荐方案，已执行）**：
  ```powershell
  Copy-Item "$env:USERPROFILE\.cargo\bin\rustup.exe" "$env:USERPROFILE\.cargo\bin\cargo.exe" -Force
  Copy-Item "$env:USERPROFILE\.cargo\bin\rustup.exe" "$env:USERPROFILE\.cargo\bin\rustc.exe" -Force
  ```
  **可逆性**：删掉这两个文件即完全复原（不改任何 rustup 配置、不动 toolchain）。
- **验证**（**必须在仓库根跑**，因为 override 在仓库目录上）：

  | 命令 | 结果 |
  |---|---|
  | 仓库根 `cargo --version` | **1.90.0** |
  | 仓库根 `rustc --version` | **1.90.0** |
  | 仓库根 `cargo metadata` | **EXIT=0** |
  | 仓库外 `cargo --version` | 1.97.1（默认 stable，正常） |

  ⇒ `npm run tauri:build` 与 `npm run tauri -- build` **两条路同时恢复**。
- **刻意不做**：**不跑 `rustup toolchain install stable --force`**。理由：项目两处目录 override 把工具链锁在 1.90.0，**stable 的残缺标准库对本项目零影响**；重装要下数百 MB、修的是一条**用不到的**工具链，且属于「大量耗时」类动作。用户本轮授权是「按推荐方案执行」，推荐方案就是**修 shim 不修 stable**。
- **本轮也没有**新增受版本管理的 `scripts/build-release.cmd` 包装脚本、**没有**加 `rust-toolchain.toml`、**没有**改 `package.json` 的 `tauri:build`（怕波及 CI 与既有打包约定）；这三条留作后续批次决策。

### 2.4 ④ Windows 4689 进程终止审计 —— **保持开启 + 修正策略 + 不重启**（已执行，坐实，**原结论被证伪**）

- **原状态**：批次 69 把「Process Termination / Process Creation」从 *No Auditing* 改成 *Success*，并写下「**内核侧进程审计标志需重启后生效**」「**需用户重启一次机器**」；台账 §2 还挂着「4689 事件未落地」。
- **本轮先做阳性对照**（先跑「必然命中」的，再跑「必然不命中」的）：
  - 机器 **2026-12-14 07:57 重启过**（晚于 07-13 的策略设置）⇒ 「必须重启才生效」本该已经满足；
  - 但重启后 **4689 = 0**、4688 = 28 且**最新一条停在开机那一秒 07:57:30**；
  - 我再手工「起进程 → 杀进程」，**4688 / 4689 均无新增** ⇒ 排除「只是还没重启」。
- **根因坐实**：`auditpol /backup` **全量转储**（`reports/b73-audit-backup-utf8.txt`）显示本机真实 GUID 映射是：

  | 子类别 | 真实 GUID |
  |---|---|
  | **进程创建 Process Creation** | `{0CCE922B-69AE-11D9-BED3-505054503030}` |
  | **进程终止 Process Termination** | `{0CCE922C-69AE-11D9-BED3-505054503030}` |
  | 目录服务访问 | `{0CCE923B-…}` ← **批次 69 误开的那个** |
  | 目录服务更改 | `{0CCE923C-…}` ← **批次 69 误开的那个** |

  ⇒ **批次 69 把 GUID 记错了**：它开的是「目录服务访问 / 目录服务更改」，所以进程事件**永远不会落地**。
  旁证：Security 日志里有 **2 条 4719「审核策略被修改」**（2026-12-13 15:33:13，账户 Duanyi），事件正文写明「**类别: DS 访问**」⇒ 坐实当时改的正是那两个目录服务子类别。
  ⇒ **「必须重启才生效」这个结论随之作废。**
- **处置（推荐方案，已执行）**：4 条 `auditpol /set`，**全部 exit=0**：
  ```powershell
  auditpol /set "/subcategory:{0CCE922B-69AE-11D9-BED3-505054503030}" /success:enable   # 进程创建
  auditpol /set "/subcategory:{0CCE922C-69AE-11D9-BED3-505054503030}" /success:enable   # 进程终止
  auditpol /set "/subcategory:{0CCE923B-69AE-11D9-BED3-505054503030}" /success:disable  # 撤回:目录服务访问
  auditpol /set "/subcategory:{0CCE923C-69AE-11D9-BED3-505054503030}" /success:disable  # 撤回:目录服务更改
  ```
  **正反成对**：开进程创建/终止，**关**掉误开的目录服务两项 ⇒ 不在用户机器上留无关的高频审计。
- **验证**：启用后**立刻**（**没有重启**）再跑一次阳性对照 ⇒ **4689 737 → 898（Δ161）**、4688 **Δ174**，最新 4689 的时间戳 = **对照那一刻**。
  最终 `auditpol /backup` 复核（`reports/b73-audit-backup-final-utf8.txt`）：**进程创建 / 进程终止 = Success**，目录服务两项 = **No Auditing**。
- **价值**：以后「应用被外部强杀」这类事故（批次 63/64/68 追的那个 2026-12-12 12:27:41 悬案）**能直接读出施杀进程与主体**，不用再靠日志缺失反推。
- **没有重启机器**：没必要，且用户机器正在跑构建。

---

## 三、本轮到底改了什么（清单）

**仓库内（3 个文件，纯文档）**

| 文件 | 改动 |
|---|---|
| `AGENTS.md` | 新增 **§A9**：两条硬事实（rustup 代理缺失的正解 + 4689 GUID 记错且不需要重启），含可复制命令与四个「⚠️ 别踩」 |
| `docs/open-items-2026-11-24.md` | §2 的 4 行全部收敛为 `~~已闭合~~` 或补批注；§1 两行补「批次 73 复核」；建议列表整段重写为「批次 73 起」；§7 证据区新增批次 73 条目；变更记录新增 1 行；顶部「最近更新」换成批次 73、旧条降级为「上一更新」 |
| `docs/handoff-2026-12-14-fluxfile-b73-four-decisions-closed.md` | 本文件 |

**仓库外 / 机器级（2 项，均可逆）**

| 对象 | 改动 | 怎么复原 |
|---|---|---|
| `C:\Users\Duanyi\.cargo\bin\cargo.exe` | 新增（`rustup.exe` 的副本，12,814,336 B） | 删掉该文件 |
| `C:\Users\Duanyi\.cargo\bin\rustc.exe` | 新增（同上） | 删掉该文件 |
| 本机审核策略 | 开：进程创建 / 进程终止；关：目录服务访问 / 目录服务更改 | `auditpol /set "/subcategory:{GUID}" /success:enable`（开）与 `/success:disable`（关）反向执行即可 |

**没有做的事（重要）**

- **零产品代码改动**（`src/`、`src-tauri/` 一行没动）。
- **没有发版**、没有改版本号、没有动 `CHANGELOG.md`。
- **没有做界面验收**，所以**没有触碰用户真实数据**（`%APPDATA%\com.sigma-file-manager.app\user-data\` 全程未被读写）⇒ 本轮**不涉及**「备份 → 灌夹具 → 先杀进程再 restore」流程（该流程只在真机界面验收时需要）。
- **没有用 `tauri dev`**（AGENTS.md 铁律：dev 构建下路由页内容区空白，界面结论一律作废）。

---

## 四、门禁与打包

- **门禁** `npm run check` → **CHECK_EXIT=0（vitest 386 文件 / 4175 用例（主跑）+ 3 文件 / 32 用例（PS 重批次串行复跑）；ts + eslint + stylelint + changelog/readme/语言/提交标题/sandbox 等全绿，日志 `reports\b73-check.log`）**
- **打包** `npm run tauri:build`（后台，日志 `reports/b73-build.log`）→ **BUILD_EXIT=0**（Rust release 编译 9m 32s，`src-tauri\target\release\fluxfile.exe` **89,998,336 B**、ProductVersion 回读 **5.1.0**；NSIS 安装包 **47,517,969 B**、sha256 `02116B6F…CAC2`，落 `release\local-builds\FluxFile_5.1.0_x64-setup.exe`，与 `src-tauri\target\release\bundle\nsis\` 产物 sha256 逐字一致；**已发布资产 `release\FluxFile_5.1.0_x64-setup.exe` **47,522,933 B** / sha256 `4202C735…3A24` 未被覆盖**；`npm run check:winget` → **EXIT=0**）
- **已发布资产未被覆盖**：`release\FluxFile_5.1.0_x64-setup.exe` = **47,522,933 B / 2026-12-14 15:42:53**（5.1.0 发版资产，本轮打包产物按 `scripts/publish-bundle-to-release.mjs` 的规则落 `release\local-builds\`，内容不同不覆盖已发布资产）⇒ `npm run check:winget` 不受影响。
- **提交拆分（本批纯文档，共两次）**：① `AGENTS.md §A9` + 本交接文档 —— 标题 `docs: record the batch 73 toolchain and 4689 audit findings`；② 本台账更新（`docs/open-items-2026-11-24.md`）—— 标题 `docs: update the open items ledger for batch 73`，并把提交 ① 的 hash 写进台账「最近更新」行（**台账在提交 ① 之后才落盘 ⇒ 那里才有可回读的 hash**）。两个提交一起推到 `main`。
- **门禁红过一轮再转绿（如实记录）**：首轮 `npm run check` → **失败 1 条**（`src/utils/__tests__/readme-markdown-table.test.ts`：本交接文档表格里一个单元格内写了 `enable|disable`，**裸 `|` 被当成列分隔符** ⇒ 该表被判 4 列）⇒ 已改成 `/success:enable` 与 `/success:disable` 分开写 ⇒ 重跑门禁转绿。**这正是那道门禁该拦的东西**（markdown 表列数不一致时 GitHub 不会渲染成表格），首轮日志留证 `reports/b73-check-fail1.log`。

---

## 五、已验证 / 推断 / 未验证

**已验证（盘上回读、有输出佐证）**

1. `~/.cargo\bin` 无 `cargo.exe` / `rustc.exe`；补回后仓库根 `cargo` / `rustc` = 1.90.0、`cargo metadata` EXIT=0。
2. rustup toolchains 体积对比：stable `libcore-*.rlib` = 2,314,352 B（残缺桩）vs 1.90.0 = 58,969,112 B；目录 override 两处。
3. 审核策略全量转储：进程创建/终止 = Success，目录服务两项 = No Auditing（改前转储里目录服务两项 = Success、进程两项 = No Auditing）。
4. 4689 阳性对照：启用前 737 → 启用后 898（Δ161），4688 Δ174，**无需重启**。
5. 4719 事件 2 条（2026-12-13 15:33:13，账户 Duanyi，「类别: DS 访问」）⇒ 坐实批次 69 改错了子类别。
6. 云盘索引 `remote-index/meta.json` segments `max_doc: 23334`；本地索引 `global-search/index/meta.json` 4 段、opstamp 1,197,091。
7. `npm run check` 全绿（数字见 §四）；`npm run tauri:build` 成功产出安装包（数字见 §四）。

**推断（未直接量到，但证据强）**

1. 「4689 不落地」与「要重启」无关，与「GUID 记错」有关 —— 由「重启过仍不落地」+「策略转储显示记错」+「改正后立刻落地」三段证据串起来，判定成立。
2. 机器上 2 条 4719 是批次 69 那次改策略留下的 —— 时间（2026-12-13 15:33）与批次 69 交接一致，属高可信推断。

**未验证 / 明确没做**

1. **本轮没有任何界面级证据**（无截图、无 UIA 取证）—— 因为本轮 4 项全是策略/环境层，不涉及界面。
2. **未做装机验收**（没装 release 包、没起应用、没动 user-data）—— 本轮无界面变更，装机验收无对象。
3. **未验证 `npm run tauri -- build`（dev 模式）**是否也能跑 —— 只验证了 `cargo metadata` 这一层 CLI 依赖的最小充分条件。
4. **未验证 winget 上游 PR #506020 的审核结果** —— 等微软 reviewer。
5. **stable 工具链仍然是坏的**（刻意不修）—— 对本项目无影响；若将来有项目要用 stable，得单独修。

---

## 六、证据路径

| 证据 | 路径 |
|---|---|
| 现场回读（工具链 / PATH / override / 体积） | `reports/b73-facts.txt`、`reports/b73-facts2.txt` |
| 审计策略改前全量转储 | `reports/b73-audit-backup.txt`、`reports/b73-audit-backup-utf8.txt` |
| 子类别 GUID 全表 | `reports/b73-subcategories.txt` |
| 4719「审核策略被修改」事件 | `reports/b73-4719.txt` |
| 审计策略改后最终转储 | `reports/b73-audit-backup-final.txt`、`reports/b73-audit-backup-final-utf8.txt` |
| 4689 阳性对照取证 | `reports/b73-4689-verify.txt` |
| 本轮 release 打包日志 | `reports/b73-build.log` |
| 三支一次性探针 / 修复脚本（gitignore 区，不入库） | `.superpowers/sdd/b73-probe.ps1`、`.superpowers/sdd/b73-fix.ps1`、`.superpowers/sdd/b73-audit-fix.ps1` |
| 台账补丁脚本（gitignore 区，不入库） | `.superpowers/sdd/b73-ledger-patch.txt`、`.superpowers/sdd/b73-ledger-patch.mjs` |

---

## 七、本轮踩过的工具坑（别重试）

1. **内联 pwsh 里定义函数 + `$script:` 变量 ⇒ 变量为 null**（报「不能对值为 Null 的表达式调用方法」）。**必须写成 `.ps1` 文件再执行**（函数作用域才成立）。
2. **`auditpol /get /subcategory:{GUID} /v` 报 `Error 0x00000057`**、`auditpol /list /subcategory /v` 报 87 —— **取全量策略一律用 `auditpol /backup /file:<path>` 转储后读文件**，别试 `/get ... /v`。
3. **auditpol 的中文输出在控制台按 ANSI 显示成乱码** ⇒ 写 UTF-8 文件再读。
4. **取 GUID 的唯一可靠来源是 `/backup` 转储**：`/list /subcategory` 只返回 39 行且**不含 GUID**。
5. **auditpol 中文「类别」名要能对上 GUID**（这正是批次 69 踩的坑）：`0CCE922B/922C` = 进程创建/终止，`0CCE923B/923C` = 目录服务访问/更改 —— 差别只在一个字符。
6. **后台打包不许挂 stdout 管道**（`Tee-Object` / `| Select-String`）—— 一律 `> logfile 2>&1`；读正在写的日志用 `Get-Content -Tail`，**不要 `ReadAllText`**（文件被占用会抛异常）。
7. **验证 `cargo --version` 必须在仓库根**：仓库外命中默认 stable（1.97.1），会误判成「没修好」。
8. **阳性对照要排在前面**：先跑「必然命中」的，再跑「必然不命中」的，否则空结果有两种解释。

---

## 八、下一阶段建议（批次 74 起）

1. **发版由用户拍板**：5.1.0 已于 2026-12-14 发布；本轮**无产品代码变更** ⇒ 要不要出 5.1.1 / 5.2.0 等用户定。
2. **winget**：等上游 PR #506020 的微软审核结果；**在此之前对外不要承诺「winget 可装」**。要让自动通道在下一版可用，还需用户配一次仓库 secret `WINGET_TOKEN`（PAT + `public_repo` scope）。
3. **CI 的完整 tag 流水线仍未跑通**（跑通会真实发布 release）⇒ 放到下一次真发版时顺带验证，不要单独造演练 release。
4. **CI 仍全 failed（历史性）**：`Publish to winget` 失败步骤 = `Check the winget token`，发布不依赖 CI，走站点 SFTP + GitHub REST API 手动双通道。
5. **看门狗 `browser_alive` 通道**（台账 §2 第 1 行，仍是唯一剩下的技术项）：机制口径批次 67 已修好，事故真实机制仍未坐实；下一棒若再出现 `browser_alive=false`，**直接照日志里的 `browser_pids` / `webview_pids` 定性**。
6. **可选的后续小事**（都不急）：给 `scripts/` 加一个受版本管理的打包包装脚本；加 `rust-toolchain.toml` 固化 1.90；给 CI 装 `cargo` shim 语义（CI 上 rustup 自带 shim，本机是本机特有问题）。
7. **不要**再跑 `rustup` 重装 stable（对本项目零影响）；**不要**因为 4689 已开就重启机器（已证明不需要）。
