# Batch 93 阶段台账（接力链 relay-01of05 / stage 1）

- 链：`relay-chain-20261201-151519`，链标签 `[1201-1515]`，本环为 **stage 1/5**
- 阶段主题：**batch93 guardrails：view-filter 测试补齐 + flatpak 托盘图标声明 + #580/#660 只读复裁**
- 会话 ID：`mvs_2c8cf2e8b17d4b46aeda10641edb9d35`
- 仓库根：`F:\soft\00selfmade\filemanager\sigma-file-manager`
- HEAD（本轮全程未变）：`bbfb53d66a416c2329b60b1ca684c5ccdace4184`
- 上游快照：`upstream/main` = `719b2dd3`（**本轮未 fetch**）
- 完成时间：2026-12-01（本地）

---

## 0. 一句话结论

batch 93 的三件事都做完了：**新增 `src/utils/__tests__/view-filter.test.ts`（11 用例全绿、阴性对照自证）**、
**flatpak 清单补 `build-options: libdir: /app/lib`（与上游 `2cfd0d22` 产物逐行一致、PyYAML 解析通过）**、
**#580/#660 复裁裁决＝「已落地，且部分实现超出上游」（符号级 + 行为级，Rust 侧 1883 passed / 0 failed）**。
本轮**零产品代码改动**，未 commit、未发版、未做 git 写操作。

---

## 1. 本轮写集（只有 3 个文件被动过）

| 文件 | 动作 | 字节 | sha256 |
|---|---|---|---|
| `src/utils/__tests__/view-filter.test.ts` | 新增 | 5794 | `0218E804B52DEB4348B5573FBF5443FADEB2CF8AF72C2A68A274EFBB1B43D7D8` |
| `flatpak/com.sigma-file-manager.app.yml` | 修改（+3 行） | 2531 | `60021BDCFB3579BDD53275D0047AE87A6ABC2355435E861EFBFB842BE17529FE` |
| `docs/plan-2026-12-03-batch93-upstream-roadmap.md` | 追加 §7.1（裁决） | 42656 | `D6C0979BEC542F2480D47F3E499D21B98C3B73676287831650C753D59CF46EF4` |

- 两个写者子会话**写集互不重叠**：flatpak 那一环只写 `flatpak/com.sigma-file-manager.app.yml`，
  view-filter 那一环只写 `src/utils/__tests__/view-filter.test.ts`。
- 控制器（本环）只写 `docs/` 下的台账与计划文档，**未直接编辑任何产品代码**。
- 写集核对（收口时执行 `git status --porcelain -uall`，过滤 `docs/`、`AGENTS.md`、`.superpowers/`）：
  非文档脏条目共 **4** 条 ＝ 本环目标 2 条（`flatpak/com.sigma-file-manager.app.yml`  M、
  `src/utils/__tests__/view-filter.test.ts`  ??）＋ 历史遗留未跟踪 2 条
  （`_notes-4.0.1.md`、`_releases-4.0.1.json`；两者已作为「历史遗留未跟踪（4）」登记在
  `docs/relay/chain-start-2026-12-01-batch93-97.md:100`）。
  ⇒ 本环新增/改动**恰好只有上述两个目标文件**；历史遗留条目原样不动（不提交、不丢弃）。

---

## 2. 交付一：view-filter 测试补齐（batch 93 第 ① 项）

### 事实

- 上游在 `4ab31484`（#651 依赖升级）里新增了 `src/utils/__tests__/view-filter.test.ts`（约 105 行）。
- 本仓 `src/utils/view-filter.ts` 与 `src/types/view-filter.ts` 与上游**逐字节一致**
  （`git diff upstream/main -- src/utils/view-filter.ts src/types/view-filter.ts` 无输出）。
- 唯一依赖差异：`minimatch` —— 本仓 `^10.2.5`，上游 `^11.0.9`。
- 本仓原先**没有**这个测试文件（batch 93 之前 `Test-Path` = False）。

### 交付

新增 `src/utils/__tests__/view-filter.test.ts`：**155 行 / 5794 字节 / LF（CRLF 对 = 0）**，
覆盖上游全部 11 类断言：空查询返回全部、glob 关闭时的子串匹配、隐藏项过滤、
引号包裹的通配（`*.pdf` / `photo.???` / `*.{txt,pdf}` / `[a-n]*` / `*.gz`）、
未加引号的通配不匹配、单星不跨目录段 vs globstar 跨目录、否定模式 `!`、
多于一个冒号时整表放行、花括号密集的性能护栏；另加 1 条上游没有的 `name:`（空值）用例。

### 已验证（含判据鉴别力）

| 判据 | 结果 |
|---|---|
| `node ./scripts/vitest-run.mjs run src/utils/__tests__/view-filter.test.ts` | **Test Files 1 passed / Tests 11 passed**，exit 0 |
| 同上 + `--reporter=verbose` | 11 条用例逐条 `✓` ⇒ 排除「0 用例假绿」 |
| **阴性对照**：把期望值改成 `'Folder-DELIBERATELY-WRONG'` | **1 failed \| 10 passed**，exit 1，diff 显示真实 minimatch 返回值 ⇒ 判据有鉴别力，探针确实打到被测对象 |
| 阴性对照后改回正确值重跑 | 11 passed，exit 0（可复现） |
| `npx eslint src/utils/__tests__/view-filter.test.ts --max-warnings 0` | exit 0，无输出 |
| `npm run ts`（`vue-tsc --build`，全仓） | exit 0 |

### 推断 / 未验证

- **推断**：上游 11 条断言在本仓 minimatch 10.2.5 上全部成立（写者逐条实测，非推断）。
  结论是「本仓可原样承接上游测试，无需为版本差异改写语义」。
- **未验证**：性能护栏是墙钟断言（实测 124 ms，阈值 2000 ms），在极端负载下可能抖动；
  该条与上游同源，非本轮新增风险。
- **未验证**：本轮未跑全仓 `npm run check`（由控制器统一跑，见 §5）。

---

## 3. 交付二：flatpak 托盘图标声明（batch 93 第 ② 项）

### 事实（与计划文档表述的偏差，已按事实校正）

- 计划文档 §1.1 记「`2cfd0d22` 命中 0%（0/2）、2 行分钟级」。**实测该提交是 3 行新增**
  （2 行内容 + 1 空行），内容为 `build-options:` / `  libdir: /app/lib`。
- 上游真正把托盘图标库**打包进来**的那一行（`shared-modules/libayatana-appindicator/...`）
  来自更早的 `3df1570d`（#551），且它依赖上游的 gitlink submodule `flatpak/shared-modules`
  （commit `a58e654b`）及其三个 shared-module JSON。**本仓既无该 submodule，也没有那三个 JSON 文件**。

### 交付

`flatpak/com.sigma-file-manager.app.yml` 在 `appstream-compose: false` 之后、`finish-args:` 之前插入：

```yaml
build-options:
  libdir: /app/lib
```

`git diff` 真实输出（3 行新增，无删除、无重排）：

```
diff --git a/flatpak/com.sigma-file-manager.app.yml b/flatpak/com.sigma-file-manager.app.yml
index 952b42c5..852b4c0b 100644
--- a/flatpak/com.sigma-file-manager.app.yml
+++ b/flatpak/com.sigma-file-manager.app.yml
@@ -5,6 +5,9 @@ sdk: org.gnome.Sdk
 command: sigma-file-manager
 appstream-compose: false
 
+build-options:
+  libdir: /app/lib
+
 finish-args:
   - --socket=wayland
   - --socket=fallback-x11
```

### 已验证

| 判据 | 结果 |
|---|---|
| PyYAML 解析（`yaml.safe_load`） | `build-options -> {'libdir': '/app/lib'}`；顶层键含 `build-options`；`libdir == /app/lib` ⇒ **True** |
| 结构复核 | `build-options` 为顶层键、`libdir` 缩进 2 空格、值 `/app/lib` |
| `git diff` | 与上游 `2cfd0d22` 的产物逐行一致 |

### 未验证（诚实边界）

- **本机无 flatpak-builder ⇒ Linux flatpak 构建未验证**。此改动只在 YAML 静态层面成立，
  实际构建行为需在有 flatpak-builder 的 Linux 环境复验。
- **未加 `shared-modules/libayatana-appindicator/...` 那一行**（刻意裁决）：
  本仓无对应 submodule 与 JSON，加上会让 flatpak-builder 直接构建失败；
  引入 submodule 属 git 写操作（人工验收点）。⇒ **flatpak 托盘图标在 Linux 上仍可能不可用**，
  这是本轮**未闭合**的缺口，已登记给后续批次。
- 未改 `runtime-version` / `finish-args` / `modules` 段。

---

## 4. 交付三：#580 / #660 只读复裁（batch 93 第 ③ 项）

裁决全文已写回计划文档 `docs/plan-2026-12-03-batch93-upstream-roadmap.md` **§7.1**（只追加，未改写既有内容）。
本节是结论摘要。

### `19f83a92` #580 只改大小写的重命名 ⇒ **已落地，且部分实现超出上游**

- 命中低（85%）的原因判定：**重写移植导致的行不匹配**，不是缺陷仍在。
- 符号级：上游 27 个前端落点中，AFM 侧对应物齐全
  （`file_operations.rs:1831-1918` 的 `RenameConflict`/`names_equal_case_insensitive`/
  `volume_is_case_insensitive`/`classify_rename_conflict`；`dir_reader/path_volume.rs:65-77` 三处错误分支均为 `Ok(false)`，
  与上游修法一致；`dir_size.rs` 的 `PATH_ALIASES`/`canonical_cache_path`/`remap_cached_path`/`remap_size_cache_keys`；
  `src/composables/record-renamed-path.ts`；`src/utils/rename-conflict.ts`；
  `dir-sizes`/`item-counts`/`link-metadata`/`clipboard`/`user-settings`/`user-stats`/`workspaces` 各 store）。
  AFM 侧 `volume_is_case_insensitive` 的注释明写「FORK-MODIFICATION（批次 87，上游 #580）」。
- **唯一不适用的落点**：上游 `src/modules/navigator/components/tree-view/**` —— AFM **没有 tree-view 结构**
  （`src/**/tree-view/**` 0 命中）⇒ 属 AFM 侧不存在的功能面，**非缺陷**。
- 行为级：Rust 单测覆盖上游 #580 的行为契约，逐条绿 ——
  `classify_rename_conflict_allows_case_only_source_when_folding`、
  `case_only_listing_treats_a_single_stored_name_as_the_same_file`、
  `case_only_listing_rejects_a_separate_exact_name`、
  `case_only_listing_refuses_when_the_directory_cannot_be_read`、
  `case_only_rename_needs_intermediate_when_direct_rename_misses_the_new_case`、
  `batch_rename::conflict::tests::pure_case_only_rename_stays_allowed`、
  `batch_rename::conflict::tests::case_only_target_hitting_unchanged_sibling_is_blocked` 等。
- AFM 还多出上游没有的：`batch_rename` 套件、`src/composables/__tests__/record-renamed-path.test.ts`、
  `src/utils/__tests__/rename-conflict.test.ts`。
- **未验证**：真机（Windows 卷）上实际的大小写改名未点验。

### `420732e4` #660 损坏设置/工作区恢复 ⇒ **已落地，且覆盖面超出上游**

- 符号级：`startup_storage_bootstrap.rs` 的 `restore_storage_file_from_backup:92`、
  `archive_damaged_storage_file:121`、`recover_storage_file:152`、
  `recover_user_storage_files_in_user_data_dir:197`、`recover_user_storage_files:484` 齐全；
  `write_file_atomically` 已按上游同一改法从 `windows_installation` 上移到 `utils.rs:340`
  （`windows_installation.rs:33` 改为 `pub use crate::utils::write_file_atomically;`）；
  `lib.rs:793-796` 在 `setup_handler` 里调用 `recover_user_storage_files`；
  前端通知链 `use-init.ts:66` + `stores/storage/utils/startup-storage-{bootstrap,recovery-notice}.ts` 齐全，
  且 AFM 有两份**上游没有**的前端单测。
- **覆盖面超出上游**：上游 `UserStorageFileRecoveries` 是 `[Option<...>; 4]`，
  **AFM 是 `[Option<...>; 5]`**（多出 `remote_connections`）。
- **AFM 的一处刻意分歧（非缺陷，代码注释已写明）**：上游在「坏档挪到 `.corrupt`」失败时直接 `ResetToDefaults` 收场；
  AFM 改成「存档失败也不中断恢复流程，后面照样尝试从备份恢复」，且只保留最近一份坏档存档
  （Windows 上 `fs::rename` 目标已存在会失败，而这是常态）。
- 行为级：Rust 单测逐条绿 —— `recovers_every_user_storage_file_including_remote_connections`、
  `restores_truncated_storage_file_from_backup`、
  `resets_empty_storage_file_without_backup_and_keeps_damaged_copy`、
  `does_not_restore_from_damaged_backup`。
- **未验证**：真机启动时损坏 `user-settings.json` 的端到端恢复**未点验**（该场景会动用户真实数据，
  属 batch 96 真机点验范围，且须先备份 + 杀进程 + 哈希证明恢复）。

### §7 另两项未动

`fd9dc0a6`（#649，48%）与 `c25fcc3c`（#662，39%）本轮**未逐项对拍**，
裁决强度维持「倾向已落地 / 未逐项对拍」不变。

---

## 5. 门禁证据

| 门禁 | 命令 | 结果 |
|---|---|---|
| Rust 单元测试 | `cargo test --lib --offline`（工具链 1.90.0-x86_64-pc-windows-msvc，日志 `.superpowers/sdd/b93/cargo-test-lib.log`，sha256 `35B45CCAA346439BF65FF1C69DF4ABED8A27A4AECCC62DEC4742D283B396B5D4`） | **1883 passed / 0 failed / 6 ignored**，exit 0 |
| 前端类型 | `npm run ts` | exit 0 |
| 新测试文件 lint | `npx eslint src/utils/__tests__/view-filter.test.ts --max-warnings 0` | exit 0 |
| 全仓门禁 | `npm run check` | 见 §5.1 |

### 5.1 全仓门禁 `npm run check` 结果

- 命令：`npm run check` ＝ `run-s ts lint:check test:unit:run verify-changelog verify:sandbox`
  （五道子门禁**串行**，任一段失败即整体非零退出）。
- **退出码 0**：后台任务 `bg_969f467f-feec-4da5-ae7c-fb97ae96e8f3` 报 `Command exited with code 0`，
  日志末行自带 `CHECK_EXIT=0` ⇒ **五段全过**（含全仓类型检查、全仓 lint、全仓前端单测、changelog、扩展沙箱）。
- 日志：`.superpowers/sdd/b93/npm-run-check.log`，2450 B，sha256 `F354B2B0E815A01B466EF85355194149064CC3124C88AED2E85853476B823E03`。
- 留存尾部可见：`OK    CHANGELOG.md 覆盖当前版本，条目顺序正确。`；
  sandbox-gate 两个扩展入口 `PASS`（0 violations / 20 patterns）→ `全部扩展入口通过`。
- **诚实边界（重要）**：当时该命令的管道形状是
  `npm run check 2>&1 | Select-Object -Last 45 | Tee-Object <log>`，
  ⇒ **日志文件只保留了最后 45 行**，`ts` / `lint:check` / `test:unit:run` 三段的完整输出**不在留存日志中**。
  因此「全仓门禁通过」这一结论**依据的是整体退出码 0**，不是日志正文；
  该三段另有独立留证（vitest 单文件 11 passed 见 §2、`npm run ts` exit 0、新测试文件 eslint exit 0，见 §5 表），
  但**全仓单测的用例总数/断言数未在本轮留存日志中留痕**。
- **未验证**：未对 `npm run check` 做阴性对照（人为破坏一处再跑一次看退出码是否翻红）；
  退出码 0 与 `run-s` 的串行语义本身构成判据，但未做坏样本对照。

---

## 6. 诚实边界（本环明确没做的事）

1. **未做真机界面验收**：本环三件事都不需要装包点验（纯测试 + YAML 声明 + 只读复裁）。
   真机项属 batch 94 / 96。
2. **未 commit / 未 push / 未 tag**：git 写操作是人工验收点，本环一律未做。
   工作树新增 2 个未提交文件（测试 + flatpak 清单），留给人工决定是否入库。
3. **未 fetch 上游**：上游快照仍是 `719b2dd3`（2026-11-26 前后）；上游此后的增量不在本环裁决覆盖范围。
4. **flatpak Linux 构建未验证**（本机无 flatpak-builder），且托盘图标依赖行**未闭合**（见 §3）。
5. **#580/#660 的真机行为未点验**；行为级证据全部来自仓库内**既有**单测，本环未新增相关测试。
6. **未跑 `git cherry` / GitHub compare**：命中率只按 `scripts/audit-upstream-port.mjs` 口径（链规要求）。
7. **eslint 基线漂移**：`lint:eslint:check` 的 error 数基线随提交漂移，本环只对**新增/改动文件**单独跑过 eslint
   （0 告警）；全仓 lint 结果以 `npm run check` 的实际输出为准。

---

## 7. 给下一环（stage 2 / batch 94）的交接要点

1. **stage 2 主题**：batch 94 —— 拖拽后「抓取」光标卡住（上游 `7f7b6e01`）。
   **前置是真机复现**：AFM 现在用的是上游当初判定不充分的那套 CSS 做法
   （`src/modules/tab-bar/tab-draggable/tab-draggable.vue:85` 与 `:93` 靠 CSS 给
   `.draggable-list__item--drag-active` 加 `cursor: grabbing`）。
   复现才移植 `src/utils/smooth-dnd-cursor.ts`（上游 21 行）；复现不了就把结论写进 handoff 并关闭该项。
2. **真机验收必须用 `npm run tauri:build` 的打包产物**；`tauri dev` 的界面结论一律作废。
   Rust 工具链钉在 `1.90.0-x86_64-pc-windows-msvc`（cargo 不在 PATH），
   `.superpowers\sdd\b63-build.cmd` 有 vcvars64 + rustup 注入配方；
   本环的等价脚本见 `.superpowers\sdd\b93\cargo-test-lib.cmd`（纯 ASCII、内部重定向、不挂管道）。
3. **batch 93 遗留的未闭合缺口**（建议在 batch 95 或 96 处理）：
   flatpak 托盘图标的 `shared-modules/libayatana-appindicator` 依赖行仍未落地
   （需要 submodule 引入 ⇒ git 写操作 ⇒ 人工验收点）。
4. **§7 另两项**（#649 48% / #662 39%）仍待逐项对拍，可在 batch 95 的条目化复裁里一并做。
5. 接力装置文件（`docs/relay/*.ps1`）属装置写集，本环**未改**；台账回写只走 `relay-ledger.ps1` 闸门。

---

## 8. 证据路径（仓库相对根）

- 新增测试：`src/utils/__tests__/view-filter.test.ts`
- flatpak 清单：`flatpak/com.sigma-file-manager.app.yml`
- 复裁裁决全文：`docs/plan-2026-12-03-batch93-upstream-roadmap.md` §7.1
- Rust 单测日志：`.superpowers/sdd/b93/cargo-test-lib.log`
- 类型检查日志：`.superpowers/sdd/b93/ts.log`
- 全仓门禁日志：`.superpowers/sdd/b93/npm-run-check.log`
- Rust 测试脚本：`.superpowers/sdd/b93/cargo-test-lib.cmd`
- 上游参照：`git show upstream/main:src/utils/__tests__/view-filter.test.ts`、
  `git show 2cfd0d22 -- flatpak/com.sigma-file-manager.app.yml`、
  `git show 19f83a92`、`git show 420732e4`

---

## 9. 台账回写与链锁交接（收口记录，2026-12-01）

| 步骤 | 结果 |
|---|---|
| 台账 patch A（`docs/relay/patch-stage1-append.json`，`append_stage` id=1） | `LEDGER_CAS_OK` → `LEDGER_COMMITED`，sha `CA95CE4D…EE10` → `3F0F9A4B…5786A`，stages 0→1 |
| 台账 patch B（`docs/relay/patch-stage1-close.json`，`stage_done=1` + `stage_fields` + `sessions_append` + `notes_append`×3 + `ledger_docs_append` + `bump_current_stage`） | `LEDGER_CAS_OK` → `LEDGER_COMMITED`，sha `3F0F9A4B…5786A` → `DF8BF274…4ECB`，current_stage 1→2，sessions 0→1，notes 0→3；`LEDGER_SESSION_REGISTERED session=mvs_2c8cf2e8b17d4b46aeda10641edb9d35 source=stage_field` |
| 台账 patch C（`docs/relay/patch-stage1-next-session.json`，`next_session_id`） | `LEDGER_CAS_OK` → `LEDGER_COMMITED`，sha `DF8BF274…4ECB` → `DC1F0A21…B4C`；`LEDGER_NEXT_SESSION_SET after=mvs_efeee8303bcc4ed090f59fb053ef7626` |
| 起环许可 | `SPAWN_PERMIT ok nonce=1b1cfb2a44e3412d owner=mvs_2c8cf2e8b17d4b46aeda10641edb9d35 stage=1`（permit TTL 300 s） |
| stage 2 会话 | `mvs_efeee8303bcc4ed090f59fb053ef7626`，title `relay-02of05-batch94-dragcursor [1201-1515]`，workspace_dir `F:\soft\00selfmade\filemanager`（parent hosting，location.mode=current） |
| 链锁交接 | `SPAWN_VERIFIED ok nonce=1b1cfb2a44e3412d from=mvs_2c8cf2e8b17d4b46aeda10641edb9d35 to=mvs_efeee8303bcc4ed090f59fb053ef7626 driver_adopted=false`；链锁现属主 = stage 2 会话 |

台账终态：`status=running`、`current_stage=2`、`max_stages=5`、`stages=1`（stage 1 = done）、`sessions=1`、`notes=3`、
`next_session_id=mvs_efeee8303bcc4ed090f59fb053ef7626`、sha256 `DC1F0A219D7A3FE23985E79C7E2B7B121FBEDD6660C3B6A057762CBAF84FCB4C`。

**闸门机制备忘（给下一环）**：`stage_done` 在同一个 patch 内**先于** `append_stage` 解析，
所以「声明 stage」与「关闭 stage」必须分两个 patch；把本环自己的会话 id 写进 `stage_fields.session_id`，
闸门会自动登记会话轨迹（`LEDGER_SESSION_REGISTERED`），不必依赖 `sessions_append`。

本环新增的 patch 文件（工作树未跟踪的中间产物，供审计与下一环参考，非产品交付物）：
`docs/relay/patch-stage1-append.json`、`docs/relay/patch-stage1-close.json`、`docs/relay/patch-stage1-next-session.json`。
