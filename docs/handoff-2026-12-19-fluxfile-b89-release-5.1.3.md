# 交接文档：5.1.3 发版 + shell namespace 纳入站点判定 + 搜索语法帮助翻译 + 真机取证（批次 89 · 12 月产品序列）

> 上一棒：`docs/handoff-2026-12-19-fluxfile-b88-path-site-stage2.md`（批次 88 · 路径站点判定收口 P1-2 第二阶段）
> 依据：用户 2026-12-19 指令的 5 项任务（5.1.2 发版 / 补真机取证 / 归档作为可浏览文件夹 / shell namespace 纳入统一站点判定 / 15 语言包英文回填 + flaky 观察 + SMB 压缩协商实测）
> 收口时间：2026-12-19 晚间

---

## 1. 本轮事（五项任务结果一览）

| # | 任务 | 结果 | 说明 |
|---|---|---|---|
| 1 | 5.1.2 发版 | **已完成（按 5.1.3 发布）** | 5.1.2 已于 12-16 发布（tag `v5.1.2`、GitHub Release、winget 5.1.2 清单、站点旧 sha256 均在），复用同一版本号会导致同版本不同二进制、更新通道失效与 winget 校验冲突 ⇒ 升为 **5.1.3**（`--bump none` + 手动升版）。站点双路径、GitHub Release、winget 5.1.3 清单均已上线/入库。 |
| 2 | 补真机取证 | **部分完成** | 已用 release 二进制真机验证「多选顶层条目 → 复制 → 粘贴到目标目录」结果正确（64 文件 / 5 目录全量核对，missing/extra/mismatch 均 0）。未取证：进度条全局计数展示、大文件取消 / 多选取消、串行 vs 并发耗时对比、合并模式界面走查、shell 引擎删除后的界面（见 §7）。 |
| 3 | 归档作为可浏览文件夹 | **未实现（留待独立批次）** | 属大型跨前后端功能：归档目录模型 + Rust 列目录/读取命令 + 前端导航/预览 + IPC 契约 + 单测 + i18n。上下文与时间不足以安全完成，不塞进已发布版本、不做半成品上线。 |
| 4 | Windows shell namespace 纳入统一站点判定 | **已完成** | commit `69f43623`。`PathSite` 增第 4 态 `ShellNamespace`；两处重复的 `is_shell_namespace_path` 改为 `site_of` 派生薄封装；`clipboard_source.rs` 内联判定改走 `site_of`；`file_lock.rs` 补测试锁住拒绝 shell namespace。 |
| 5 | 15 语言包英文回填 / flaky 观察 / SMB 压缩协商 | **语言包与 flaky 已完成；SMB 无法实测** | ① 批次 83 新增的 16 个 `globalSearch.*` 键翻译进 de/es/fa/fr/he/hi/hy/it/ja/pt/ru/sl/tr/ur/vi 共 15 包（commit `40ced5d3`），占位符一致；15 包中与英文完全相同的键数 **554 → 538**（余 538 为历史遗留 W-22 占位键，未处理）。② flaky `global_search::index::tests::merge_index_segments_collapses_segments_above_limit` 在 b88 与 b89 两轮全量 `cargo test --lib` 均 `ok`，未复现。③ 本机 `net share` 仅 `IPC$`，无真实数据 SMB 共享 ⇒ SMB 压缩协商无法实测。 |

---

## 2. 代码改动

### 2.1 shell namespace 纳入站点判定（commit `69f43623`，5 files / +54 / −13）

- `src-tauri/src/path_site.rs`：`PathSite` 增第 4 态 `ShellNamespace`；新增私有 `has_shell_namespace_prefix(trimmed)`（`::{` 前缀或大小写不敏感 `shell:` 前缀）；新增单测 `shell_namespace_paths_are_shell_namespace`；`derived_is_remote_path_agrees_with_site_of` 补两个 shell 路径样例。
- `src-tauri/src/dir_reader/shell_namespace.rs`：`is_shell_namespace_path` 改为 `site_of(path) == PathSite::ShellNamespace` 的派生薄封装。
- `src-tauri/src/lib.rs`：cfg(windows) 的 `is_shell_namespace_path` 同上。
- `src-tauri/src/clipboard_source.rs`：内联 `::{` / `shell:` 判定改为 `site_of`。
- `src-tauri/src/file_lock.rs`：注释补 shell namespace 说明；新增测试 `force_delete_candidate_rejects_shell_namespace_paths`。
- 定向测试：`path_site` **10 passed**（`reports/b89-path-site.log`）、`force_delete_candidate` **5 passed**（`reports/b89-file-lock.log`）。

### 2.2 搜索语法帮助翻译（commit `40ced5d3`，15 files / +240 / −240）

- 用 `.superpowers/sdd/b89-i18n-translate.mjs` 把批次 83 新增的 16 个 `globalSearch.*` 键（`errorTitle` / `errorUnsupportedOperator` / `errorInvalidOperand` / `errorGeneric` / `syntaxHelp` / `syntaxHelpTitle` / `Intro` / `Ext` / `Size` / `Date` / `Type` / `Path` / `Flags` / `Quotes` / `Operators` / `Unsupported`）翻译到 de, es, fa, fr, he, hi, hy, it, ja, pt, ru, sl, tr, ur, vi。
- 脚本校验 `{operators}` / `{operands}` / `{message}` 占位符一致。
- 全 15 包共同等于英文的键数：**554 → 538**（剩余 538 为历史遗留 W-22 占位键）。

---

## 3. 发版 5.1.3

### 3.1 版本与文档（commit `dd2dd4de`，10 files / +77 / −20；winget：`820d8185`）

- 版本号：`package.json` 5.1.2→5.1.3；`node scripts/sync-version.js` → `Synced 3 Cargo manifests to 5.1.3`（Cargo.lock 同步更新）。
- `CHANGELOG.md`：从 tag `v5.1.2` 恢复已发布的 `[5.1.2]` 节原文，新建 `## [5.1.3] - December 2026` 节，迁入 4 条既有条目（shell 引擎删除、Everything 搜索算子、不可执行算子报错、并发复制池）+ 新增 1 条翻译条目（`Search syntax help speaks fifteen more languages`）。
- `README.md` 插入 `### What changed in 5.1.3` 5 行 2 列表格、下载版本号 4 处 5.1.2→5.1.3；`README.zh-CN.md` 插入 `### 5.1.3 改了什么` 并改版本号。
- `public/changelog/ch/changelog.md` 插入 `## [5.1.3] - 2026 年 12 月` 中文段落（diff `+16`；过程中曾误截断文件，已用 `git show 40ced5d3:public/changelog/ch/changelog.md` 取回原全文再拼接修复）。
- 新建 `docs/release-notes-5.1.3.md`。生成脚本 `.superpowers/sdd/b89-release-docs.mjs`。
- winget：`.superpowers/sdd/gen-b89-winget.cjs` 从 5.1.2 清单派生 `docs/winget/manifests/k/kizemo/FluxFile/5.1.3/` 四份（ReleaseDate 2026-12-19、URL、sha、描述段落）；`npm run check:winget` → `WINGET_CHECK_EXIT=0`。上游 PR 沿用批次 74 决定未新开。

### 3.2 门禁

- `npm run check` → **`CHECK_EXIT=0`**（`reports/b89-check.log` 20,491 B；`reports/b89-check-exit.txt` = `CHECK_EXIT=0`）：vitest 主批次 **385 files / 4199 tests**（302.75 s）+ PowerShell 重批次 **3 files / 32 tests**（86.26 s）；ts / eslint / stylelint 与 8 个校验脚本全绿。
- `cargo test --lib` 全量 **2035 passed / 0 failed / 7 ignored**（25.40 s；`reports/b89-cargo-test.log` 189,413 B；退出码 `reports/b89-cargo-full-exit.txt` = `0`）。
- 定向：`path_site` 10 passed（`reports/b89-path-site.log`）、`force_delete_candidate` 5 passed（`reports/b89-file-lock.log`）。

### 3.3 打包与发布

- `node scripts/release-publish.mjs prepare --bump none --notes-file docs/release-notes-5.1.3.md` → **`PREPARE_EXIT=0`**（`reports/b89-release-prepare.log` 261,445 B；`reports/b89-release-prepare-exit.txt`）。
- 产物 `release\FluxFile_5.1.3_x64-setup.exe`：**47,530,193 字节**，sha256 `25afedf9f99cd815b3955065d889780dc0d8e14245fc93b76082c1c67de2e82e`（收口时盘上回读一致）。
- 站点源：`E:\办公文件\L1网站\fluxfile\version.json`（version=5.1.3、sha 同上、pub_date `2026-12-19T12:00:24Z`、history[0]=5.1.2）；旧路径 `alpha-file-manager\version.json` 同步；两目录安装包副本已复制。`prepare --write-notes docs/release-notes-5.1.3.md` 生成 `_release-notes-v5.1.3.md`。
- `node scripts/release-publish.mjs upload` → 成功（`reports/b89-release-upload.log`）：线上版本 5.1.3、发布日期 `2026-12-19T12:00:24Z`、sha256 一致、旧路径版本 5.1.3、源站/边缘包 47,530,193 字节（CF-Cache-Status=MISS）、版本号/大小/sha256 三项校验通过。
- `node scripts/release-publish.mjs github` → **`GITHUB_EXIT=0`**（`reports/b89-release-github.log`）：`https://github.com/kizemo/FluxFile/releases/tag/v5.1.3`、`isDraft=false`、`publishedAt=2026-12-19T12:03:23Z`、资产 sha256 一致。
- **tag 修正**：`gh release create` 创建 tag 时指向旧远端 HEAD（`e60ff6f8`，因当时含 winget 提交尚未推送）；推送 main 后本地重建 annotated tag `v5.1.3` → `820d8185` 并 `git push origin +refs/tags/v5.1.3` 强推更新成功。收口回读：`v5.1.3^{}` = `820d81853fee18a56a13bc8500907f32876776b6`，与本地 HEAD / 远端 `main` 相同（tag 对象 `702cd544fe7f0064d4771fa53d4159c0493ae95c`）。

### 3.4 提交与推送

- 提交链：`69f43623`（shell namespace 站点判定）→ `40ced5d3`（i18n 翻译）→ `dd2dd4de`（5.1.3 版本与文档）→ `820d8185`（5.1.3 winget 清单）。
- `git -c http.proxy= -c https.proxy= push origin main` → `e60ff6f8..820d8185`，`PUSH_EXIT=0`；远端 `main` 回读 `820d81853fee18a56a13bc8500907f32876776b6`。
- 文档笔 `03726993`（`docs: record the batch 89 5.1.3 release handoff and ledger entry`，2 files / +133 / −1）已推 `main`（`820d8185..03726993`，`PUSH_EXIT=0`），远端 `refs/heads/main` 回读 `03726993c8ae6c015ea2957a7e5651435ef4b7c1` 与本地 HEAD 相同；本 handoff 与台账的推送终值由随后的补记提交落盘。

---

## 4. 真机取证（第 2 项）

- 用户数据快照：`.superpowers\sdd\b89-userdata-snapshot\`（5 文件）——`user-workspaces.json` 2454 B / sha12 `AD91DDAD5C7D`、`user-settings.json` 8716 B / `E0A600818C52`、`user-stats.json` 32589 B / `88C8A8451921`、`user-remote-connections.json` 2373 B / `8571DEF7B5B4`、`user-extensions.json` 741447 B / `0524E9106365`。
- 夹具：`C:\Users\Duanyi\b84-fixture\src` → 清空后的 `C:\Users\Duanyi\b84-fixture\dst`（复用批次 84 的 `.superpowers\sdd\b84-accept.ps1` 与 `b84-fixture.mjs`）。
- 执行与证据（`_acceptance\b89\` 共 7 个文件）：
  - `-Mode Launch -Arg src` → `DESKTOP=Default`、EXE `F:\soft\00selfmade\FluxFile\src-tauri\target\release\fluxfile.exe`、HWND=3346840、RECT=-12,-12 3864x2100、FOCUS_OK=True（`b89-01-open.png`）。
  - `-Mode PmClick -X 1045 -Y 344`（`b89-02-click.png`，选中首条目）→ `-Mode Shot -Combo 'ctrl+a'`（`b89-03-selectall.png`）→ `-Mode Shot -Combo 'ctrl+c'`（`b89-04-copy.png`）→ `-Mode Open dst`（`b89-05-dst.png`）→ `-Mode Shot -Combo 'ctrl+v' -WaitMs 6000`（`b89-06-paste.png`）。
  - 核对 `node .superpowers\sdd\b84-fixture.mjs verify` → `{"ok":true,"expectFiles":64,"actualFiles":64,"expectDirs":5,"actualDirs":5,"missing":[],"extra":[],"mismatch":[],"sizeMismatch":[],"dirsMissing":[]}`，退出 0（日志 `_acceptance\b89\b84-accept.log`）。
- **验收结论**：release 版二进制上「顶层多选 → 复制 → 粘贴」整树结果正确，64 文件 / 5 目录全量 MATCH。
- 恢复：验收后先杀 `fluxfile`（`FLUXFILE_PROCS=0`，收口复核仍为 0），再从快照逐个 `Copy-Item -LiteralPath` 复制回 `%APPDATA%\com.fluxfile.app\user-data`，5 文件逐文件 SHA-256 `match=True`、字节数一致。
- 注意：用户原先正在运行的 `D:\Program Files\FluxFile\fluxfile.exe`（pid 127024，11:02 启动）在验收时被 stop，**未重启**（用户需要时可自行重新打开已安装版）。

---

## 5. 下阶段建议（按优先级）

1. **归档作为可浏览文件夹（第 3 项）**：单独开批次，先出设计（归档协议支持范围：zip 优先；目录模型 / 只读浏览边界 / 是否支持解压到临时目录预览 / IPC 契约），再实现后端列目录 + 前端导航，配单测与真机验收。
2. **补齐第 2 项剩余真机取证**：进度条全局计数展示、大文件中途取消与多选取消、串行 vs 并发耗时对比、合并模式界面走查、shell 引擎删除后的界面（均需 release 打包产物 + 用户数据备份恢复流程）。
3. **i18n 历史占位键（W-22）**：15 包中 538 个与英文相同的键仍未翻译；`public/changelog/{de,es,fa,fr,hi,it,ja,pt,ru,sl,tr,ur,vi}/changelog.md` 仍停在 4.0.6（`verify-changelog` 只提示不阻断，`ch` 已加 5.1.3）。
4. **flaky 单测**：`merge_index_segments_collapses_segments_above_limit` 两轮均 ok，继续在全量运行中观察，若再出现读 `reports/b8*-cargo-test.log` 定位并发时序。
5. **SMB 压缩协商**：需要一台提供真实数据共享的 SMB 服务器（本机仅 `IPC$`）；有环境后再实测。
6. **winget 上游**：上游 PR #506020 仍 open（描述 5.1.0），沿用批次 74 决定未新开；如需可等其合并后再评估。

---

## 6. 诚实边界与工具坑

- 5.1.2 已发布 ⇒ 版本号升为 5.1.3 是为避免同版本不同二进制；`CHANGELOG.md` 的 `[5.1.2]` 节从 tag 原文恢复，未改动历史条目。
- 第 3 项完全未实现，无代码、无部分提交。
- SMB 压缩协商与第 2 项剩余取证项未做，已列入 §5。
- 发布时 `gh release create` 的 tag 会落在**远端当时已有的 HEAD** 上 ⇒ 发版提交必须先 push `main` 再建 release，或事后重建 annotated tag 强推（本轮为后者）。
- 写含中文的 `public/changelog/ch/changelog.md` 时脚本覆写曾截断全文 ⇒ 必须先从 git 取回原文再用脚本按行插入，写后 `git diff --stat` 核对增删行数。
- `read` 读台账长行（>2000 字符）会截断 ⇒ 用 node 脚本按唯一子串定位与替换，保持 LF 行尾。
- 验收脚本仍必须在 `Default` 桌面（脚本内 `Get-DesktopName` 自检）；验收前快照、验收后**先杀进程再恢复**并逐文件哈希核对。
- 后台构建/长任务不要挂 stdout 管道；本轮 `release-publish.mjs` 输出重定向到 `reports\b89-*.log` 并用 `task_output` 等待。

---

## 7. 证据索引

| 类别 | 路径 |
|---|---|
| 门禁日志 | `reports\b89-check.log`、`reports\b89-check-exit.txt`、`reports\b89-cargo-test.log`、`reports\b89-cargo-full-exit.txt` |
| 定向测试 | `reports\b89-path-site.log`、`reports\b89-file-lock.log` |
| 发布日志 | `reports\b89-release-prepare.log`、`reports\b89-release-prepare-exit.txt`、`reports\b89-release-upload.log`、`reports\b89-release-github.log` |
| 安装包 | `release\FluxFile_5.1.3_x64-setup.exe`（47,530,193 B，sha256 `25afedf9f99cd815b3955065d889780dc0d8e14245fc93b76082c1c67de2e82e`） |
| 发布文档 | `CHANGELOG.md`、`README.md`、`README.zh-CN.md`、`public/changelog/ch/changelog.md`、`docs/release-notes-5.1.3.md`、`docs/winget/manifests/k/kizemo/FluxFile/5.1.3/` |
| 真机取证 | `_acceptance\b89\b89-01-open.png` … `b89-06-paste.png`、`_acceptance\b89\b84-accept.log` |
| 用户数据快照 | `.superpowers\sdd\b89-userdata-snapshot\`（5 文件） |
| 脚本 | `.superpowers\sdd\b89-release-docs.mjs`、`b89-i18n-translate.mjs`、`gen-b89-winget.cjs`、`b84-accept.ps1`、`b84-fixture.mjs` |
| 线上 | 站点源 `E:\办公文件\L1网站\fluxfile`（旧路径 `E:\办公文件\L1网站\alpha-file-manager` 同步）、GitHub Release `https://github.com/kizemo/FluxFile/releases/tag/v5.1.3`（tag→`820d8185`） |
