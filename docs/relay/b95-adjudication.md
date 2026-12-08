# Batch 95 条目化复裁台账（上游 #656 / #655）

- 仓库根：`F:\soft\00selfmade\filemanager\sigma-file-manager`
- 链：`relay-chain-20261201-151519`，本环 = relay-03of05，stage 3 / 5
- 本环会话：`mvs_7a6e1fb09f0f41639c026ef2b446b14d`
- 上游 commit：`440a8b42`（#656 "Fix: file operation, watcher and LAN share review fixes"）、`19fa6158`（#655 "Fix: pre-release 2.3.0 review fixes"）
- 上游快照：`upstream/main` = `719b2dd3`（**本轮未 fetch**，见 §5）
- 原始补丁落盘：`.superpowers/sdd/b95/0001-Fix-file-operation-watcher-and-LAN-share-review-fixe.patch`（121,505 B）、`0001-Fix-pre-release-2.3.0-review-fixes-655.patch`（15,410 B）；按文件拆分的 diff：同目录 `d656-*` / `d655-*.txt`

---

## 0. 口径与方法

1. **只做条目化复裁，不整包移植**。判定依据是**上游 diff 里的行为变更 hunk**（新增/删除函数、错误处理、返回值语义、并发/顺序、路径与权限校验、数据一致性），纯格式化 / 重命名 / 注释 / i18n 文案不算条目。
2. AFM 侧一律以**当前工作树**为准（含未提交改动），全部结论给出 `文件:行号` 或 `ABSENT`。
3. **不采用** `git cherry`、不采用 GitHub compare 文件计数（沿用 plan 文档 §1 的既有结论：AFM 与上游是重写移植的深度分叉，这两种口径会把已落地的项误判为未落地）。
4. 分叉度量化（file_operations.rs）：AFM 相对上游 **pre-image** 只差 `99 insertions(+), 4 deletions(-)`；相对上游 **post-image** 差 `450 insertions(+), 954 deletions(-)` ⇒ **#656 对该文件的整块修复在 AFM 完全没有落地**。
5. 裁决三态：**已修**（AFM 有等价或更强实现）/ **不适用**（上游改动的前提在 AFM 不存在）/ **待修**（AFM 确实缺这段行为）。待修项再分「本轮补」与「延后」两档，理由见 §4。

## 1. 汇总

| 分组 | 条目数 | 已修 | 不适用 | 待修 |
|---|---:|---:|---:|---:|
| §2.1 #656 `file_operations.rs`（含 #655 的 4 条） | 48 | 3 | 3 | 42 |
| §2.2 #656 `dir_watcher` / `delete_job` / `link_operations` / `utils` | 18 | 11 | 2 | 5 |
| §2.3 #656 其余文件 + #655 其余文件 | 16 | 3 | 2 | 11 |
| **合计** | **82** | **17** | **7** | **58** |

⇒ **命中率低 ≠ 缺陷仍在**：82 条里 17 条 AFM 早已自行修过（含 3 条比上游更严的测试断言），7 条前提在 AFM 不成立。真正缺的是 58 条，集中在 **9 个缺陷簇**。

---

## 2. 条目清单

### 2.1 #656 `src-tauri/src/file_operations.rs`（48 条）

| ID | 上游改动意图 | AFM 对应 | 裁决 | 证据 / 缺口 |
|---|---|---|---|---|
| D655-1 | 改名只改大小写测试改用目录列举断言 | `file_operations.rs:3009,3205` | 已修 | `assert_renamed_to_stored_name` 断言新名在旧名不在，强于上游 |
| D655-2 | 目录改名测试改用目录列举断言 | `file_operations.rs:3009,3222` | 已修 | 同 helper，等价且更强 |
| D655-3 | 大小写敏感卷测试收窄到 linux | `file_operations.rs:3267` | 待修 | 仍是 `#[cfg(unix)]`，macOS 默认不敏感卷上前提不成立 |
| D655-4 | 临时改名测试改用目录列举断言 | `file_operations.rs:3009,3296` | 已修 | 等价且更强 |
| D656-1 | Windows 建链接用 `is_symlink_dir` 判类型 | `file_operations.rs:100-105` | 待修 | 仍用 `meta.is_dir()`，目录链接会被建成 `symlink_file` |
| D656-2 | 目录链接创建失败回退 junction | `file_operations.rs:92-115` | 待修 | 无回退；`link_operations.rs:334` `create_junction` 仍是私有 |
| D656-3 | 链接复制失败按目标类型回退 | `file_operations.rs:280` | 待修 | 仍用 `meta.is_dir()`（不跟随链接）恒 false，目标为目录时当文件复制 |
| D656-4 | 带进度递归复制同样按目标类型回退 | `file_operations.rs:392` | 待修 | 同上，链接指向目录时复制直接失败 |
| D656-5 | 新增 `copy_leaf` 统一叶子复制 | ABSENT | 待修 | 普通文件 / 链接 / 失败回退各写一份 |
| D656-6 | 新增 `copy_top_level_leaf` 传递悬空链接 | ABSENT | 待修 | 顶层悬空链接走 `copy_file_resilient`，链接丢失或报错 |
| D656-7 | 新增 `EntryKind` 按 `symlink_metadata` 分类 | ABSENT | 待修 | 无此枚举，链接被当目录处理 |
| D656-8 | 冲突项新增 `replace_removes_source` 字段 | `file_operations.rs:37-48` | 待修 | `ConflictItem` 无该字段，前端拿不到覆盖风险 |
| D656-9 | 类型冲突用 `EntryKind` 判 is_dir | `file_operations.rs:618,622` | 待修 | 仍用 `is_dir()` 跟随链接，链接被报成目录 |
| D656-10 | 冲突检测不再下钻链接目录 | `file_operations.rs:648,656` | 待修 | `is_file()/is_dir()` 跟随链接，会扫进链接目标内容 |
| D656-11 | `check_conflicts` 改走统一 kind 分派 | `file_operations.rs:666-709` | 待修 | 旧结构；悬空链接源在 677 被 `exists()` 跳过 |
| D656-12 | 新增 `push_conflict_for_kinds` 分派器 | — | 不适用 | 【重构】行为差异已计入 D656-09~11 |
| D656-13 | 新增 `resolved_entry_path` 解析条目真实路径 | ABSENT | 待修 | 无此辅助函数，无法判定覆盖是否删源 |
| D656-14 | 新增 `replace_would_remove_source` 判定 | ABSENT | 待修 | 无此判定，无法识别 dest 是源祖先 / 同目标 |
| D656-15 | 新增 `ensure_replace_keeps_source` 守卫 | ABSENT | 待修 | 无此守卫，也无 `is_regular_file` 分派 |
| D656-16 | `copy_merge` 覆盖前校验不删源 | `file_operations.rs:916,953` | 待修 | Replace 直接 `remove_dir_all` / `remove_dir_or_file(dest)` |
| D656-17 | `move_merge` 覆盖前校验不删源 | `file_operations.rs:1029,1071` | 待修 | Replace 先删目标目录，无同源保护 |
| D656-18 | 复制旧版覆盖策略加同源保护 | `file_operations.rs:1254` | 待修 | 直接 `remove_dir_or_file`，可能删掉源所在目录 |
| D656-19 | 移动旧版覆盖策略加同源保护 | `file_operations.rs:1593` | 待修 | 同上，直接删除目标目录 |
| D656-20 | 复制 / 移动用 `path_entry_exists` 判存在 | `file_operations.rs:1205,1245,1537,1584` | 待修 | 仍用 `exists()`，悬空链接被判为不存在 |
| D656-21 | 改名 / 删除 / 新建用 `path_entry_exists` | `file_operations.rs:2505,2533,2565,2690` | 待修 | 仍用 `exists()`，悬空链接无法删除 / 改名 / 判重 |
| D656-22 | 目的地存在性判断用 `path_entry_exists` | `file_operations.rs:2423` | 待修 | `destination_blocks_rename` 仍用 `dest.exists()` |
| D656-23 | 新增 `validate_item_name` 名称校验 | ABSENT | 待修 | 空名 / 分隔符 / `./..` / 盘符相对名无统一入口 |
| D656-24 | `rename_item` 校验新名不越出目录 | `file_operations.rs:2502-2507` | 待修 | 未校验，`../a`、`sub/a`、`C:a`、`.` 均可改名 |
| D656-25 | `create_item` 复用 `validate_item_name` | `file_operations.rs:2640-2660` | 待修 | 仅查空与分隔符，不拒 `.` `..` 与盘符相对名 |
| D656-26 | `delete_items` 改用 `remove_dir_or_file` | `file_operations.rs:2574-2577` | 待修 | 用 `is_dir()` 分派，Windows 目录链接走 `remove_dir_all` |
| D656-27 | `remove_dir_or_file` 迁 utils 并按链接分派 | `file_operations.rs:725` | 待修 | 仍本地实现且 `is_dir()` 跟随链接，非链接感知 |
| D656-28 | 新增 `CancelScope` 线程局部取消标志 | ABSENT | 待修 | `copy_move_job.rs:111` 传入 cancel，但内层无作用域可读 |
| D656-29 | 新增 `copy_file_cancellable` 可中断拷贝 | `file_operations.rs:136-159` | 待修 | `copy_file_resilient` 直接 `fs::copy`，大文件不可中断 |
| D656-30 | 新增 `CopyFileExW` 声明与进度回调 | ABSENT | 待修 | 无 Windows 可中断拷贝原语，无 `ERROR_REQUEST_ABORTED` 处理 |
| D656-31 | 新增 `copy_file_once` 按取消标志分派 | ABSENT | 待修 | 无分派入口，`fs::copy` 路径拿不到取消标志 |
| D656-32 | `copy_error_message` 取消错误不带路径前缀 | ABSENT | 待修 | 无可取消拷贝即无此错误形态 |
| D656-33 | 新增 `copy_merge_children` 含取消检查 | ABSENT | 待修 | `copy_merge` 全程无取消检查，合并大树不可中断 |
| D656-34 | 新增 `move_merge_children` 含取消检查 | ABSENT | 待修 | `move_merge` 全程无取消检查 |
| D656-35 | 合并分支识别取消错误 | `file_operations.rs:1232-1235,1570-1573` | 待修 | 取消被计入 `failed_count`，而非置 `cancelled` |
| D656-36 | `copy_items_impl` 进入取消作用域 | `file_operations.rs:1131` | 待修 | 无 `CancelScope::enter`，内层读不到取消标志 |
| D656-37 | `move_items_impl` 进入取消作用域 | `file_operations.rs:1462` | 待修 | 同上 |
| D656-38 | 顶层叶子复制用 `copy_top_level_leaf` | `file_operations.rs:1341,1395` | 待修 | 仍 `copy_file_resilient`，顶层链接被当普通文件 |
| D656-39 | 移动回退复制用 `copy_leaf` | `file_operations.rs:1690,1748` | 待修 | 仍 `copy_file_resilient`，链接目标内容被拉平 |
| D656-40 | `try_rename_or_copy_delete` 按 kind 分派 | `file_operations.rs:795-800` | 待修 | 仍 `source.is_dir()` 跟随链接；删除失败被吞成 `Ok(())` |
| D656-41 | `copy_merge` 叶子走 `copy_leaf` | `file_operations.rs:860,885,904,926` | 待修 | 仍 `copy_file_resilient`，自动改名后链接丢失 |
| D656-42 | `copy_dir_recursive` 改走 `entry_kind` / `copy_leaf` | `file_operations.rs:254-301` | 待修 | 旧结构，链接目录按 `symlink_metadata` 判型 |
| D656-43 | 新增 `unique_sibling_path` | — | 不适用 | 【重构】等价抽取重复计算 |
| D656-44 | `CANCELLED_MESSAGE` 常量替代字面量 | — | 不适用 | 【重构】字符串值不变 |

### 2.2 #656 `dir_watcher` / `delete_job` / `link_operations` / `utils`（18 条）

| ID | 上游改动意图 | AFM 对应 | 裁决 | 证据 / 缺口 |
|---|---|---|---|---|
| DW-1 | 同路径重复 watch 改为引用计数递增 | `dir_watcher.rs:481-488` | 待修 | AFM 第二次 watch 直接 Ok 不计数；双视图同目录先关者掐断另一处 |
| DW-2 | unwatch 递减计数，末位释放者才停监听 | `dir_watcher.rs:558-582` | 待修 | unwatch 立即 remove + unwatch；一处关闭即掐断另一处 |
| DW-3 | watcher 带 id，退出线程不误删继任登记项 | — | 不适用 | AFM 单例消费线程永不自退，无「线程退出删登记」路径 |
| DW-4 | `stop_signal` 由 `Mutex<bool>` 改 `AtomicBool` | — | 不适用 | AFM 无每路 watcher 停止信号，改用单线程 + 有界队列 |
| DW-5 | `watch_directory` 内建 watcher/watch，失败返回 Err | `dir_watcher.rs:428,512-522` | 已修 | 失败均 map_err→Err，不再静默 |
| DW-6 | watch 成功后才登记 ACTIVE_WATCHERS | `dir_watcher.rs:531-534` | 已修 | insert 在 watch() 成功之后 |
| DW-7 | 退出前 drop(watcher) 释放原生句柄 | `dir_watcher.rs:575,692-735` | 已修 | unwatch 放句柄，退出时 `release_all_watches` |
| DW-8 | unwatch 未命中路径不再 WARN | `dir_watcher.rs:601-605` | 已修 | 2026-11-02 已降为 debug |
| DW-9 | 抽出 `emit_dir_change`/`run_watcher_loop` | `dir_watcher.rs:314,351` | 已修 | 【重构】AFM 自有等价拆分，事件语义一致 |
| DW-10 | 删除 `active_watcher_count`/`paths` | `dir_watcher.rs:56-68` | 已修 | 【重构】AFM 保留同义 helper，仅用于诊断日志 |
| DW-11 | 节流判定改 `is_none_or`/`is_some_and` | `dir_watcher.rs:242-308` | 已修 | 【重构】300ms 节流语义一致，有单测 |
| DJ-1 | 存在性检查改 `path_entry_exists` | `delete_tree.rs:383,621` | 已修 | 扫描与删除全程 `symlink_metadata` |
| DJ-2 | 删除分支改 `remove_dir_or_file` | `delete_tree.rs:640-658,690` | 已修 | 联接走 remove_dir、软链走 remove_file |
| LO-1 | `create_junction` 改 `pub(crate)` 供跨模块复用 | `link_operations.rs:334,377` | 待修 | 仍私有；Windows 建目录软链失败时无 junction 回退 |
| UT-1 | 新增 `path_entry_exists`（`symlink_metadata` 语义） | `delete_job.rs:599-602` | 已修 | AFM 有同名等价实现（私有，仅恢复路径用） |
| UT-2 | 新增 `remove_symlink`：Windows 目录软链用 remove_dir | ABSENT | 待修 | 全仓 `is_symlink_dir` 0 命中；软链一律 `fs::remove_file`（`delete_tree.rs:596`） |
| UT-3 | 新增 `remove_dir_or_file`（软链只删链接本身） | `delete_tree.rs:640-658,690` | 已修 | 删除链路等价；`file_operations.rs:725` 同名私有函数不感知软链 |
| UT-4 | `unique_path_with_index` 改用 `path_entry_exists` | `utils.rs:228,246,256` | 待修 | 三处仍用 `exists()`，悬空软链名会被当空位复用（写穿到链接目标） |

### 2.3 #656 其余文件 + #655 其余文件（16 条）

| ID | 上游改动意图 | AFM 对应 | 裁决 | 证据 / 缺口 |
|---|---|---|---|---|
| 656-app_updater#1 | 下载重定向只放行白名单 GitHub 域且限 10 跳 | `app_updater.rs:322` | 待修 | `build_http_client` 无 `.redirect` 策略，reqwest 默认跟任意主机 |
| 656-misc#1 | async 函数内改 `tokio::time::sleep`，不阻塞运行时 | `extensions/misc.rs:25,60` | 待修 | 两处仍是 `std::thread::sleep`（500ms / 重试） |
| 656-misc#2 | `.mp4.part` 改名去重名，不覆盖已有 `.ts` | `extensions/misc.rs:33-35` | 待修 | 仍 `replace(".mp4.part",".ts")` 直写，未用 `unique_path_with_index` |
| 656-lan_share#1 | 上传改分块流式写盘，不整块进内存 | `lan_share/handlers.rs:291-318` | 已修 | `field.chunk()` 循环 + BufWriter |
| 656-lan_share#2 | 唯一名用 `create_new` 原子创建，杜绝覆盖与链接写穿 | `lan_share/handlers.rs:274-279` | 待修 | 仍 `get_unique_path` + `File::create`（可截断、跟随符号链接） |
| 656-lan_share#3 | 写失败时删除半截文件 | `lan_share/handlers.rs:331-336` | 已修 | `upload_ok=false` 分支 `remove_file(dest_path)` |
| 656-Cargo#1 | 声明 tokio 的 `fs` 与 `io-util` feature | `Cargo.toml:54` | 已修 | 已声明 `io-util`；`fs` 经 feature 合并启用 |
| 656-clipboard#1 | `ConflictItem` 增加 `replace_removes_source` 字段 | `stores/runtime/clipboard.ts:82-93` | 待修 | 接口无该字段，后端 `file_operations.rs:40-44` 亦无 |
| 656-conflict-dialog#1 | 统一按行取分辨率，replace 会删源时回退默认 | `file-browser-conflict-dialog.vue:128-141,183-200` | 待修 | `replaceCount`/`handleConfirm` 仍直读 `rowResolutions`，无 `isResolutionAllowed` |
| 656-conflict-dialog#2 | 批量「全部替换」跳过不允许 replace 的行 | `file-browser-conflict-dialog.vue:166-177` | 待修 | `applyAllTo` 无任何合法性判断 |
| 656-conflict-dialog#3 | 禁用 replace 选项并提示目标包含源文件 | `file-browser-conflict-dialog.vue:326-331,364-371` | 待修 | 只有 `typeMismatch` 提示；`SelectItem` 无 `:disabled`，缺 i18n 键 |
| 656-grid-card#1 | 固定名称 / 元数据行高并禁止压缩 | `file-browser-grid-card.vue:742-757` | 待修 | `__name`/`__meta` 无 height/line-height/flex-shrink；AFM 字号为 `calc()`，照搬需改写 |
| 655-app_dirs#1 | Linux-only AppImage 检测测试加 `#[cfg(unix)]` | `app_dirs.rs:220-221` | 不适用 | AFM 只有 tests 模块，无 AppImage/appdir 检测测试 |
| 655-app_updater#1 | chromium AppImage 改名使 webkit 资产排在前 | `app_updater.rs:353-364` | 不适用 | AFM 只发布单一 linux.AppImage（`.github/workflows/release.yml:232`），无 webkit/chromium 双资产排序问题 |
| 655-extension-page#1 | 扩展页不存在时跳首页，且先等扩展加载完 | `extension-page.vue:84` 之后 | 待修 | 无 `router.replace`；store 有 `isInitialized`（`stores/runtime/extensions.ts:176,2470`）可用 |
| 655-extension-page.test#1 | 契约：等扩展加载完再判定缺失、缺失跳 home | `extension-page.test.ts:20-34,91-95` | 待修 | 无 `routerReplaceMock`、无 `isInitialized`、无这两条断言 |

---

## 3. 58 条「待修」的缺陷簇归并

| 簇 | 条目 | 性质 | 影响 |
|---|---|---|---|
| C1 覆盖删源（数据丢失） | D656-13~19（7） | 上游有守卫，AFM 完全没有 | 把 `A/x` 覆盖到 `A` 会**删掉正在搬的文件** |
| C2 名称越界（越权写入） | D656-23~25（3） | 上游有 `validate_item_name` | 改名/新建可传 `../a`、`sub/a`、`C:a`、`.` |
| C3 符号链接保真 | D656-1~7, D656-38~42（15）+ UT-2 | 上游用 `EntryKind`/`copy_leaf` 整体重写 | 目录软链被建成文件链接、无 junction 回退、复制链接拉平内容 |
| C4 可中断性 | D656-28~37（10） | 上游引入 `CancelScope` + `CopyFileExW` | `copy_move_job.rs:111` 传了 cancel，但内层零取消点；取消被计成失败 |
| C5 悬空链接存在性 | D656-20~22（3）+ UT-4 | `exists()` → `symlink_metadata` | 悬空软链判为「不存在」，删不掉、改不了名；名字被当空位复用会写穿链接目标 |
| C6 冲突数据契约（前端） | D656-8 + 656-clipboard#1 + 656-conflict-dialog#1~3（5） | Rust 载荷 + Vue + i18n 三处联动 | UI 允许选「替换」，而该替换会删掉源文件 |
| C7 目录监听引用计数 | DW-1、DW-2（2） | AFM 架构不同（共享 watcher） | 两个视图看同一目录，先关一个会掐断另一个的监听 |
| C8 更新器重定向 | 656-app_updater#1（1） | 上游加白名单策略 | 下载可被 302 到任意主机（供应链面） |
| C9 小修 | D655-3、656-misc#1、656-misc#2、656-lan_share#2、655-extension-page#1、655-extension-page.test#1（6） | 局部、可单测 | 见 §2.3 |
| C10 纯样式 | 656-grid-card#1（1） | 上游改卡片行高 | AFM 字号用 `calc()`，照搬需改写；纯观感项 |

## 4. 处置：哪些「本轮补」，哪些延后

本轮（batch 95）**只补根因明确、可单测、可回滚**的条目，共 23 条：

- **C1 覆盖删源守卫**（Rust，7 条）：照搬上游 `resolved_entry_path` / `replace_would_remove_source` / `ensure_replace_keeps_source`，接到 `copy_merge` / `move_merge` / 两个旧版覆盖分支。
- **C2 名称越界**（Rust，3 条）：照搬上游 `validate_item_name`，接入 `rename_item` / `create_item`。
- **C5 悬空链接存在性的一部分**（Rust，4 条）：`path_entry_exists` / `remove_symlink` / `remove_dir_or_file` 上提到 `utils.rs`，`unique_path_with_index` 改用它，`delete_tree.rs` 的 Windows 目录软链删除按 `is_symlink_dir` 分派。
- **C3 的一小块**（Rust，4 条）：`create_junction` 放开 `pub(crate)` + `copy_symlink` 改用不跟随链接的判型 + 目录链接失败回退 junction。
- **C9 小修**（Rust 4 条 + 前端 2 条）：`#[cfg(target_os = "linux")]`；`extensions/misc.rs` 两处 `tokio::time::sleep` + `.mp4.part` 去重名改名；LAN 上传 `create_new` 原子创建；扩展页缺失回首页 + 两条测试。
- **C8 更新器重定向**（Rust，1 条，条件性）：白名单主机集合**必须按 AFM 自己的下载地址推导**，不能照抄 GitHub-only（AFM 有自己的发布通道，照抄会弄坏更新）；推导不出则本轮不做。

**明确延后的 35 条**（逐簇理由）：

1. **C3 主体 15 条 + C4 10 条 + C5 剩余 3 条 + C6 5 条 + C7 2 条 + C10 1 条** —— 合计 35 条。
   - **C3 主体 / C4**：上游是 `file_operations.rs` 的**整体重写**（`EntryKind` + `copy_leaf` + `CancelScope` + Windows `CopyFileExW`），相对 AFM 当前文件净差 450+/954-；这不是「补一个洞」，而是换一套内核。AFM 的 `file_operations.rs` 是删除 / 移动 / 改名全线的核心，且 4.0.2 前后刚改过 junction 与大目录删除，仓内没有任何符号链接夹具与真机验收装置。**在没有符号链接夹具 + 真机点验的前提下换这套内核，回归面覆盖「误删文件」这一类不可逆事故**，不满足家规「真机验收必须有产物级判据」。
   - **C6**：需要 Rust 载荷（`ConflictItem` 增字段）+ Vue 三处改动 + 17 个语言包新增 i18n 键。本轮只落 C1 的**安全兜底**（Rust 侧遇到会删源的覆盖直接报错拒绝），UX 层「禁用该选项 + 提示」延后，避免半吊子（字段加了但前端没接 = 契约不一致）。
   - **C7**：AFM 是「全局单例共享 watcher」，上游是「每路径一个 watcher」，两者结构不同；引用计数不是照搬能解决的，需要 AFM 自有设计 + 单测 + 真机双视图点验。
   - **C10**：纯观感项（上游 CSS 行高），AFM 字号用 `calc()` 照搬需改写，价值低于本轮其它项。

   ⇒ 建议**新开批次 98（上游移植窗口）**，按 C3 → C4 → C5 余项 → C6 UX → C7 的顺序做，每簇配符号链接夹具与真机点验；C6 的 i18n 键同步用 `npm run sync-i18n`。

## 5. 诚实边界

1. **上游快照未 fetch**：`upstream/main` = `719b2dd3`（plan 文档 §9 第 1 条）。本裁决只在该快照内成立，上游此后的改动未知。
2. **复裁是只读的**：本文件 §2 的 82 条裁决来自**逐 hunk 阅读上游 diff + 在 AFM 工作树里定位对应实现**；除 §4 列出的 23 条外，**没有跑测试验证过「已修」条目**（只读复裁）。
3. **未做真机验收**：符号链接、junction、覆盖删源、LAN 上传、更新器重定向五类都需要产物级点验，本轮**均未在打包产物上点验**；本轮门禁是 `cargo test --lib --offline` + `npm run check`（见 `docs/relay/stage-3-inventory.md`）。
4. **未做 git 写操作**：无 commit / push / tag / stash / checkout；工作树保持脏（沿用链的既定姿势：脏改动登记不提交）。
5. **AFM 侧结论以工作树为准**：工作树含未提交改动（如 `src/modules/navigator/components/file-browser/file-browser-list-columns-editor.vue`、`src/modules/tab-bar/tab-draggable/tab-draggable.vue` 来自 batch 94），`git status` 明细见 `docs/relay/chain-start-2026-12-01-batch93-97.md`。
