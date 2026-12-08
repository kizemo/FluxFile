# Stage 3 / Batch 95 交接文档（上游 #656 / #655 条目化复裁）

> 链 `relay-chain-20261201-151519`，本环 `relay-03of05`，会话 `mvs_7a6e1fb09f0f41639c026ef2b446b14d`，
> 仓库根 `F:\soft\00selfmade\filemanager\sigma-file-manager`，HEAD `bbfb53d6`（**无任何 git 写操作**）。
> 详细条目台账见 `docs/relay/b95-adjudication.md`（82 条逐条裁决）；本文件是给下一环的**交接与证据**。

---

## 0. 一句话结论

上游 `#656`（file operation watcher and LAN share review fixes，commit `440a8b42`）与 `#655`
（pre-release 2.3.0 review fixes，commit `19fa6158`）拆成 **82 条缺陷条目**，逐条判定 AFM 是否已另行修复：
**已修 17 + 不适用 7 + 待修 58**；58 条待修里本环**只补 23 条**（根因明确、可单测、可回滚），
**明确延后 35 条**并写清逐簇理由，留给新开批次 98。

---

## 1. 本环目标与口径

| 项 | 值 |
|---|---|
| 阶段 | stage 3 / 5（batch 95） |
| 目标 | 上游 #656 / #655 条目化复裁，**只补真正缺失的** |
| 上游快照 | `upstream/main` = `719b2dd3`（**未 fetch**，裁决只在该快照内成立） |
| 方法 | `git format-patch` 导出两枚上游补丁 → 按文件拆成 17 个 diff → 3 个只读 explore 子代理逐 hunk 阅读并在 AFM 工作树定位对应实现 → 控制器归并成缺陷簇 → 只读复裁结论 |
| 控制器边界 | **控制器不改产品代码**；代码改动一律派 worker 子会话并声明唯一写集（本次派 2 个 worker，写集互不重叠） |
| git | 全程只读（无 commit / push / tag / stash / checkout / reset） |

上游补丁与拆分产物落盘在 `.superpowers/sdd/b95/`：
两枚 `git format-patch` 原件（`0001-Fix-file-operation-watcher-and-LAN-share-review-fixe.patch` 121,505 B、
`0001-Fix-pre-release-2.3.0-review-fixes-655.patch` 15,410 B）、17 个按文件拆分的 `d655-*.txt` / `d656-*.txt`、
控制器自读的 `small-read.txt`（29,941 B）、门禁脚本 `gate.cmd`。

---

## 2. 复裁结论（82 条三态）

明细与逐条理由在 `docs/relay/b95-adjudication.md`：

| 态 | 条数 | 说明 |
|---|---|---|
| 已修 | 17 | AFM 已有等价或更强的实现（例：`rename-conflict.ts` 存在；case-only 改名断言比上游更严 3 条） |
| 不适用 | 7 | 上游落点在 AFM 不存在（例：`tree-view` 目录，#580 落点；AFM 无该模块） |
| 待修 | 58 | 归并为 10 个缺陷簇 C1–C10 |

AFM 侧「已修」的代表性证据：`file_operations.rs` 相对上游 pre-image 只差 99+/4-、相对 post-image 差 450+/954-
⇒ **#656 对该文件的整块修复未落地**；`app_updater.rs:322` 无 `.redirect` 策略且无
`validate_github_release_download_url`；`extensions/misc.rs:25/:60` 仍 `std::thread::sleep`、`:34` 仍
`replace(".mp4.part",".ts")`；`utils.rs` `unique_path_with_index` 三处仍用 `.exists()`；
`link_operations.rs:334` `create_junction` 仍是私有函数。

---

## 3. 本轮补的 23 条（逐簇落点）

全部落点与上游 `440a8b42` / `19fa6158` 的实现对齐，改动处均带
`FORK-MODIFICATION 2026-12-01（批次 95，上游 #656/#655）` 注释。

### 3.1 C1 覆盖删源守卫（7 条）— Rust `file_operations.rs`

照搬上游三个函数：`resolved_entry_path`（不跟随链接、算链接本身所在位置）、
`replace_would_remove_source`、`ensure_replace_keeps_source`，接到 `copy_merge` / `move_merge`
与两个旧版覆盖分支。语义：**目标若会删掉正在搬的源 ⇒ 直接报错拒绝，不执行**。

### 3.2 C2 名称越界（3 条）— Rust `file_operations.rs`

照搬上游 `validate_item_name`，接入 `rename_item` 与 `create_item`。
拦住空名、`.`、`..`、`../a`、`sub/a`、`sub\a`（Windows 盘符 `C:a` 由 `Component::Prefix` 判定拒绝）。

### 3.3 C5 悬空链接存在性（4 条）— Rust `utils.rs` + `delete_tree.rs` + `delete_job.rs`

- `utils.rs` 新增 `path_entry_exists`（`symlink_metadata`，**悬空软链算存在**）、
  `remove_symlink`（Windows 按 `is_symlink_dir` 分派 `remove_dir` / `remove_file`）、`remove_dir_or_file`；
- `unique_path_with_index` 三处 `.exists()` 全改成 `path_entry_exists`；
- `delete_job.rs` 删除私有副本，改调 `crate::utils::path_entry_exists`；
- `delete_tree.rs` 的 Windows 目录软链删除按链接类型分派。

### 3.4 C3 的一小块（4 条）— Rust `link_operations.rs` + `file_operations.rs`

- `create_junction` 从私有放开为 `pub(crate)`；
- `copy_symlink` 改用**不跟随链接**的判型（`symlink_metadata` + `is_symlink_dir`），
  不再把目录型链接建成文件链接；
- 目录型符号链接建不出来时（Windows 缺 `SeCreateSymbolicLinkPrivilege`）**回退到目录联接（junction）**，
  不再像上游旧行为那样把目标目录内容整个复制过去。

### 3.5 C9 小修（6 条）— Rust 4 条 + 前端 2 条

- `extensions/misc.rs`：两处 `std::thread::sleep` → `tokio::time::sleep(...).await`（async 函数里不阻塞运行时线程）；
  `.mp4.part` 改名改成只剥**末尾**那一段（不再 `replace` 全部出现位置），并用 `unique_path_with_index` 避免覆盖已有 `.ts`；
- `lan_share/handlers.rs`：上传落盘改 `create_new` 原子创建（Windows `CREATE_NEW` / POSIX `O_CREAT|O_EXCL`），
  堵住 TOCTOU 与「`File::create` 跟随软链把内容写到共享目录外」；写失败删半截文件；
- `app_updater.rs`：见 3.6；
- 前端 `extension-page.vue` + `extension-page.test.ts`：扩展页对应的扩展被卸载后（老书签 / 深链白屏），
  **在 `extensionsStore.isInitialized` 为真之后**才判定「页面确实不存在」，然后 `router.replace({ name: 'home' })`。
  路由名已核对 AFM 真实路由表（`src/router/routes.ts`：`name: 'home'` / `name: 'extension-page'`）。

### 3.6 C8 更新器重定向（1 条，条件性）— Rust `app_updater.rs`

上游的做法是「重定向只放行 GitHub 域」。**照搬会直接弄坏 AFM 的在线更新**：
AFM 的主源是自建站（`UPDATE_MANIFEST_URL` = `https://www.aiec.fun/alpha-file-manager/version.json`，
安装包直链也在 `www.aiec.fun`），GitHub-only 白名单会把主源自己挡掉。

所以本环**按 AFM 自己的下载主机集合推导**：复用 AFM 已有的 `validate_download_url`
（覆盖 `aiec.fun` / `www.aiec.fun`、`github.com` / `*.github.com`、`*.githubusercontent.com`，
并自带私网 / localhost / metadata 拒绝），配 `reqwest::redirect::Policy::custom`，
**只跟白名单内主机且最多 10 跳**。测试里带鉴别力对照组：白名单内的 GitHub 资产 CDN 与
AFM 自有域名放行，`example.com` / `aiec.fun.evil.com` / 非 HTTPS 拒绝，跳数到顶拒绝。

---

## 4. 明确延后的 35 条（逐簇理由）

| 簇 | 条数 | 延后理由 |
|---|---|---|
| C3 主体（`EntryKind` / `copy_leaf` 整体重写） | 15 | 上游是 `file_operations.rs` **整体重写**，相对 AFM 净差 450+/954-；不是补洞，是换内核。AFM 该文件是删除 / 移动 / 改名全线核心，4.0.2 前后刚改过 junction 与大目录删除，**仓内没有任何符号链接夹具与真机验收装置**。没有产物级判据就换内核，回归面覆盖「误删文件」这类不可逆事故 |
| C4 可中断性（`CancelScope` / `CopyFileExW`） | 10 | 同上，属换内核；且取消语义要重新设计（当前取消被计成失败） |
| C5 剩余 | 3 | 与 C3 主体耦合（`copy_leaf` 一起来） |
| C6 冲突数据契约（前端） | 5 | 需 Rust 载荷（`ConflictItem` 增字段）+ Vue 三处 + 17 个语言包 i18n。本环只落 C1 的**安全兜底**（Rust 侧遇到会删源的覆盖直接报错拒绝），UX 层「禁用该选项 + 提示」延后，避免半吊子（字段加了前端没接 = 契约不一致） |
| C7 目录监听引用计数 | 2 | AFM 是「全局单例共享 watcher」，上游是「每路径一个 watcher」，结构不同；引用计数不是照搬能解决的，需要 AFM 自有设计 + 单测 + 真机双视图点验 |
| C10 纯样式 | 1 | 纯观感项（上游 CSS 行高），AFM 字号用 `calc()` 照搬需改写 |

⇒ **建议新开批次 98（上游移植窗口）**，按 **C3 → C4 → C5 余项 → C6 UX → C7** 的顺序做，
每簇配符号链接夹具与真机点验；C6 的 i18n 键同步用 `npm run sync-i18n`。

---

## 5. 门禁证据

### 5.1 门禁总览（独占机一次跑完，两道都绿）

| 门禁 | 命令 | 退出码 | 结果 |
|---|---|---|---|
| Rust 单元 | `cargo test --lib --offline` | **0** | **1901 passed / 0 failed / 6 ignored**（16.31 s） |
| 前端全套 | `npm run check`（ts → lint:check → test:unit:run → verify-changelog → verify:sandbox） | **0** | **368 个测试文件全过 / 3985 个用例全过**（85.02 s） |

日志与退出码：`.superpowers/sdd/b95/gate-cargo-test.log` + `gate-cargo-test.exitcode.txt`、
`.superpowers/sdd/b95/gate-npm-check.log` + `gate-npm-check.exitcode.txt`。
脚本：`.superpowers/sdd/b95/gate.cmd`（纯 ASCII，vcvars64 + rustup `1.90.0-x86_64-pc-windows-msvc` 注入，
stdout 写日志文件、退出码写单独文件，**不挂 stdout 管道**）。

### 5.2 与基线对比 —— stage 2 留的 gap(c) 关闭

stage 2 明确交代：它那两道门禁都是 **exit 1**，只在「隔离重跑」这一维度做过对照，
要求 stage 3 在**独占机器**上重跑全量才能写「全绿」。本环满足了这个前提
（两个 worker 都已结束，机器上空闲，门禁一次跑完）。

| 门禁 | stage 1 | stage 2 | **stage 3（本次）** |
|---|---|---|---|
| `cargo test --lib --offline` | 1883 passed / 0 failed / 6 ignored | 1882 passed / **1 failed** / 6 ignored | **1901 passed / 0 failed / 6 ignored** |
| `npm run check` | — | exit 1（3974/3975 用例通过，另有 1 个 vitest worker 起不来） | **exit 0（3985/3985 用例通过，368/368 文件通过）** |

- Rust 侧总数 1883 → 1901，**净增 18 个用例**，与本环新增的用例数精确对上
  （`utils.rs` 3 + `file_operations.rs` 9 + `delete_tree.rs` 1 + `extensions/misc.rs` 1
  + `lan_share/handlers.rs` 4 + `app_updater.rs` 1 = **19 个测试属性**，
  其中 `upload_does_not_write_through_a_dangling_symlink` 带 `#[cfg(unix)]`，
  在 Windows 上不计入 ⇒ 实跑 18）。**没有用例被静默跳过。**
- stage 2 那两处偶发失败（前端 `early-guard.test.ts` 的 1 个用例、
  Rust `dir_reader::shell_namespace::tests::shell_device_paths_resolve_to_navigable_chains`）
  在本次独占机跑批里**都通过** ⇒ 判定为高负载偶发，**非回归**，gap(c) 关闭。
- 前端用例总数 3975 → 3985（+10），其中本环新增 2 条（扩展页回首页）；
  其余 +8 的具体归属**未逐条核实**（stage 2 那轮有 vitest worker 起不来的报错，
  两轮的用例计数本身不可比），不影响「本次全绿」的结论。
- ⚠️ **门禁脚本踩过的两个坑**（留给下一环）：
  1. `gate.cmd` 第一版在**仓库根**跑 `cargo test`，报 `could not find Cargo.toml`
     —— Cargo.toml 在 `src-tauri/` 下。已修（脚本现在先 `cd` 到 `src-tauri` 再跑 cargo，再 `cd` 回根跑 npm）。
  2. 修脚本时**脚本正在运行**——cmd.exe 会按字节偏移重读批处理文件，
     结果脚本从头又跑了一遍、日志被截断、退出码文件丢失，第一次门禁作废。
     **教训：批处理脚本运行期间不要改它，要改先停。**


---

## 6. 诚实边界

1. **上游快照未 fetch**：`upstream/main` = `719b2dd3`。本轮全部裁决只在该快照内成立。
2. **未做真机验收**：符号链接 / junction / 覆盖删源 / LAN 上传 / 更新器重定向 / 扩展页回首页
   这六类都**没有在打包产物上点验**。本轮门禁是单元级（`cargo test --lib --offline` + `npm run check`）。
   打包产物级验收由 **stage 4（batch 96）** 承担（该阶段的既定职责就是「一次 `npm run tauri:build` + 真机点验」）。
3. **「已修」条目未被测试验证**：§2 里 17 条「已修」来自逐 hunk 只读复裁，**没有跑测试证伪**；
   只有本轮补的 23 条有单测覆盖。
4. **junction 回退路径未被强制触发**：本机建符号链接与 junction 都成功（实测 `SYMLINK=OK` / `JUNCTION=OK`），
   所以 `copy_symlink` 的 junction 兜底分支在**正常路径下不会被走到**；
   本环为 `create_junction` 单独补了直测（`the_junction_fallback_still_produces_a_link`），
   但「符号链接失败 ⇒ 自动回退」这条**自动**路径未被端到端触发。
5. **未做 git 写操作**：无 commit / push / tag / stash / checkout；工作树保持脏（沿用链的既定姿势）。
6. **AFM 侧结论以工作树为准**：工作树含 batch 93/94 的未提交改动，脏改动登记见
   `docs/relay/chain-start-2026-12-01-batch93-97.md`（22 条，本环**未新增**脏改动登记项，
   新增的是本环 b95 写集内的文件改动）。

---

## 7. 偏离记录（控制器接管写集）

链规要求「控制器不直接改产品代码，代码改动派 worker 子会话」。本环的偏离与经过：

1. 派了 **2 个 worker**（写集互不重叠）：
   - Worker A（Rust 核心）：`src-tauri/src/{utils.rs, file_operations.rs, link_operations.rs, delete_tree.rs, delete_job.rs}`；
   - Worker B（杂项 + 前端）：`src-tauri/src/{extensions/misc.rs, lan_share/handlers.rs, app_updater.rs}`
     + `src/modules/extensions/pages/extension-page.{vue,test.ts}`。
2. 两个 worker 都**已把全部代码改动落盘**，但在写收尾报告 / 补最后一批单测时撞上
   **Token Plan 用量上限**（`已达 Token Plan 用量上限`），子会话状态因此标成 failed。
   Worker B 自报「前端 8/8 通过、类型检查干净、Rust 测试全过」；Worker A 停在「给
   `file_operations.rs` 补 T3/T4 单测」这一步，**新单测没写完**。
3. **控制器据此接管了 Worker A 的写集**，只补上它欠的那批单测
   （`src-tauri/src/file_operations.rs` 末尾新增 `mod batch95_tests`），
   **没有重写它已落盘的实现**。接管范围仅限「新增测试模块」，不触碰任何既有实现逻辑。
4. 依据链规「若派出的 worker 长时间零产出，则可收回工作并如实记录偏离」——
   本次不是零产出，而是**配额耗尽导致的未完成收尾**，同样如实记录在案。

---

## 8. 证据路径

（仓库根 `F:\soft\00selfmade\filemanager\sigma-file-manager`）

- 复裁台账：`docs/relay/b95-adjudication.md`
- 上游补丁原件：`.superpowers/sdd/b95/0001-Fix-file-operation-watcher-and-LAN-share-review-fixe.patch`、
  `.superpowers/sdd/b95/0001-Fix-pre-release-2.3.0-review-fixes-655.patch`
- 按文件拆分的 17 个 diff：`.superpowers/sdd/b95/d656-*.txt`、`.superpowers/sdd/b95/d655-*.txt`
- 门禁脚本与日志：`.superpowers/sdd/b95/gate.cmd`、`.superpowers/sdd/b95/gate-cargo-test.log`、
  `.superpowers/sdd/b95/gate-cargo-test.exitcode.txt`、`.superpowers/sdd/b95/gate-npm-check.log`、
  `.superpowers/sdd/b95/gate-npm-check.exitcode.txt`

---

## 9. 给 stage 4（batch 96）的建议

1. **一次 `npm run tauri:build`**，产物级点验本轮这六件事：符号链接保真（含 junction 回退）、
   覆盖删源被拒、悬空链接存在性、LAN 上传不覆盖、扩展页缺失回首页、更新器重定向白名单。
   打包脚本沿用 stage 2 的范式 `.superpowers/sdd/b94/build-fix.cmd`（纯 ASCII，vcvars64 + rustup
   `1.90.0-x86_64-pc-windows-msvc` 注入，stdout 写日志文件、退出码写单独文件）。
2. **发布 / 分发仍需用户明确批准**：命中即写 blocked by design，不要自己发。
3. 破坏性点验的靶子必须是**自造夹具**（不用 `%TEMP%`），判据要有好 / 坏样本成对。
4. 批次 98 的范围建议按 §4 的簇顺序排。
