# 批次 209 计划：把批次 192–b208 的累积改动提交并推送到 origin/main

> 批次编号 209 ｜ 日期 2026-12-29 ｜ 版本不变（本批不动产品代码、不升版、不发版）
> 上一棒：批次 208（`docs/handoff-2026-12-29-fluxfile-b208-archive-regression-expansion.md`）
> 触发：批次 208 handoff §8 下阶段建议第 1 条「提交并推送批次 192–b208 的累积改动（需用户授权）」

## 1. 背景

- 本仓库 `main` 分支自批次 181 之后就没有再推送过：`git ls-remote origin refs/heads/main` = `c276f0e6`，而本地 `main` = `5c1b1cdc`（`git branch -vv` 显示 `[origin/main: ahead 2]`），即批次 182–192 的两个 commit（`f9b23082` 原生壳文件操作/搜索/设置/标签/更新日志/归档、`5c1b1cdc` 原生壳只读扩展详情页）也还压在本地。
- 叠加批次 193–208 的累积改动后，工作区累计 24 个已跟踪文件被修改、3 个 Rust/Slint 源文件新增、17 份批次计划文档未入库，合计 `24 files changed, 4024 insertions(+), 207 deletions(-)`。
- 批次 183 的 5.1.4 升版改动（`package.json`、3 个 `Cargo.toml`、`Cargo.lock`、`CHANGELOG.md`、两个 `README`、`public/changelog/ch/changelog.md`、新增 `docs/release-notes-5.1.4.md`）同样一直没入库；按 b183 计划 §1 的授权边界，它属于「本机装好 5.1.4 供用户检查」的一部分，**发版未做**（`gh release list` 盘上回读：GitHub 最新 release 仍是 `v5.1.3`，本地 tag 也只到 `v5.1.3`）。
- 用户 2026-12-29 已就本项明确「暂不提交推送」；本批按用户指令**先做提交前准备与门禁复跑，提交与推送前取得授权**。

## 2. 本批范围

- 只做**版本库层面**的动作：把已验证的工作区改动整理成可审阅的提交序列、复跑全量门禁、准备提交清单。
- 不改产品代码、不改 Slint 界面、不升版、不打 tag、不发版、不对外发布。
- 提交与推送属于不可逆的对外动作，**必须先取得用户授权**（用户本轮指令原文：「提交推送须先取得用户授权」）。

## 3. 执行项

1. 盘点工作区累积改动，分类「该入库 / 不该入库」，逐文件点名，不使用 `git add -A` / `git add .`。
2. 排除项：`.workbuddy-ai/memory/2026-12-21.md`（另一个工具的工作日志，非本项目产品文档）⇒ 写入 `.gitignore` 的 `.workbuddy-ai/` 规则，避免误入库。
3. 复跑全量门禁 `npm run check`（覆盖最终树：代码 + 新增批次计划文档 + `.gitignore` 改动），日志落 `reports/b209-npm-check.log`。
4. 准备三个提交的清单（文件逐个点名）：

   - C1 `feat: native shell archive preview, extraction and write operations (b193-b208)`：`src-tauri/src/archive/{browse,extract_selection,formats,mod,preview,write}.rs`、`src-tauri/src/native_ui.rs`、`src-tauri/ui/app-shell.slint`、`src-tauri/ui/components/{archive-page,archive-password-dialog,remote-name-dialog,remote-page,settings-page}.slint`、`scripts/__tests__/{scrim-coverage,slint-ui-gate}.test.mjs`。
   - C2 `chore(release): 5.1.4 version, changelog and readme notes`：`package.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/default-file-manager-common/Cargo.toml`、`src-tauri/default-file-manager-launcher/Cargo.toml`、`CHANGELOG.md`、`public/changelog/ch/changelog.md`、`README.md`、`README.zh-CN.md`、`docs/release-notes-5.1.4.md`。
   - C3 `docs: record batch plans, parity spec and batch 209 push record`：`AGENTS.md`、`.gitignore`、`docs/plan-*.md`（批次 182–208 累积 ＋ 本批 b209）、`docs/ui-parity-spec-slint-rewrite.md`、`docs/open-items-2026-11-24.md`（追加批次 209 记录）。
4. 取得用户授权后执行三个提交，再按 `git -c http.proxy= -c https.proxy= -c http.version=HTTP/1.1 push origin main` 推送（沿用 §2.29 的直连 + HTTP/1.1 口径），推送后回读 `git ls-remote origin refs/heads/main` 确认远端落到新 sha。

## 4. 通过判据

- `npm run check` 退出码 0（盘上日志 `reports/b209-npm-check.log`）。
- 三个提交逐文件核对，提交标题无中文（`npm run verify:commit-subject-language` 已并入门禁）。
- 推送后远端 `refs/heads/main` 与本地 `HEAD` 一致。
- 未打 tag、未发版、未改用户真实数据。

## 5. 已知边界（授权前需要知道）

- 5.1.4 **尚未对外发布**（GitHub 最新 release = `v5.1.3`），而 C2 里的 `README.md` / `README.zh-CN.md` 已把下载入口写成 5.1.4 ⇒ 推送后到正式发版之间，公开 README 上的「release 5.1.4」与 `releases/latest` 实际指向 v5.1.3 会有一段时间差。这是批次 183 既有状态，本批不擅自改写对外文案。
- 批次 208 之后**没有任何源码改动**（盘上回读：`src-tauri/src` 最新 mtime `native_ui.rs` 2026-12-29 11:21:49 < `reports/b208-cargo-test.log` 11:23:32），故批次 208 的 Rust 全量单测结论（`2231 passed / 0 failed / 8 ignored`）继续适用，本批不重跑 Rust 单测、不重打包 release 产物。
