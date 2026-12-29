# 批次 211 计划：winget 提交 5.1.4 ＋ tar 家族回归扩到 bz2 / xz

> 批次编号 211 ｜ 日期 2026-12-29 ｜ 版本不变（5.1.4 已发布，本批不改产品行为）
> 上一棒：批次 210（`docs/handoff-2026-12-29-fluxfile-b210-release-5-1-4.md`）
> 触发：批次 210 handoff §8 下阶段建议第 1 条（winget 提交 PR）与第 4 条（tar 家族加固）；用户 2026-12-29 指令「继续推进下一阶段任务，如需要进行方向选择，不要询问，自动采用你的推荐方案」。

## 1. 背景与取舍

- 批次 210 建议顺序：① winget 提交 PR → ② 补齐 14 个本地化 changelog → ③ 归档拖出到文件系统 → ④ tar 家族扩到 `.tar.bz2` / `.tar.xz`。
- **本轮把 ② 降级、④ 提前**，理由是盘上回读后的新发现：
  - `src/modules/changelog/composables/use-changelog.ts` 的 `currentRelease` 已有 2026-10-14 的兜底：本地化文件里找不到当前版本时，**回退到英文 CHANGELOG 的同版本条目**（`releasesEn.find(...)`），而不是旧版的 `releases[0]` ⇒ 非中文用户看到的是**正确的 5.1.4 英文条目**，不是 4.0.6 的旧内容。既有 13 个本地化文件的内容本来就是英文（历史沿革），所以这不是缺陷，只是「翻译成 13 种语言」的增量工作，不该占用一轮。
  - 归档写操作的「7z / rar / 单文件压缩按设计拒绝」**已有测试钉住**：`src-tauri/src/archive/write.rs` 的 `ARCHIVE_WRITE_UNSUPPORTED` 明写「仅支持 zip / tar / tar.gz / tar.bz2 / tar.xz 这几种格式」，并有 `unsupported_formats_and_missing_archive_are_rejected`、`create_directory_rejects_unsupported_and_missing_archives` 两条用例 ⇒ 只需在台账里把口径写成「设计如此」，不必再补测试。
  - 真正缺的是 ④：批次 208 的隐式目录回归只覆盖 `.tar` 与 `.tar.gz`，而**产品侧写回路径明确支持 `.tar.bz2` 与 `.tar.xz`**（`ARCHIVE_WRITE_UNSUPPORTED` 的白名单、`write.rs` 的 `TarSink::Bz2` / `TarSink::Xz`），两种压缩器的写回行为目前**没有用例钉住**。

## 2. 本批目标与范围

- ① 向 `microsoft/winget-pkgs` 提交 `kizemo.FluxFile` 5.1.4 的清单 PR（当前品牌、当前版本、四个清单文件）。
- ④ 把批次 208 的归档写回回归形状扩到 `.tar.bz2` 与 `.tar.xz`。
- **不改产品行为**；不改版本号；不动用户真实数据。

## 3. 执行项

1. **winget 提交**（走仓库 runbook `docs/winget/README.md` 记录的流程）：
   - 先把 fork `kizemo/winget-pkgs` 的 master 快进到上游 master（fork 之前停在 2026-11-01，上游已到 2026-12-29）；
   - 用 contents API 在 fork 上建分支 `winget-fluxfile-5.1.4`，把 `manifests/k/kizemo/FluxFile/5.1.4/` 四个文件放进去（相对路径必须以含 `manifests/` 的那层为基准，否则会掉到仓库根）；
   - 向 `master` 开 PR，标题 `New package: kizemo.FluxFile version 5.1.4`；
   - 上游没有任何 `manifests/k/kizemo/` 目录 ⇒ 这是该包 ID 的首次提交；旧的 `kizemo.AlphaFileManager` PR #467381（旧品牌、4.0.5、自 2026-11 起挂着 `Needs-Author-Feedback`）以「被新 PR 取代」为由关闭并留言说明。
2. **tar 家族回归扩展**：`src-tauri/src/native_ui.rs` 的 `#[cfg(test)] mod tests`
   - `write_implicit_tar_fixture` 增加 `.tar.bz2`（`bzip2::write::BzEncoder`）与 `.tar.xz`（`xz2::write::XzEncoder`）两个分支；
   - `read_tar_entry_names` 增加对应的解码分支（`bzip2::read::BzDecoder` / `xz2::read::XzDecoder`）；
   - 两条用例的后缀表扩到五种：`deleting_the_last_entry_of_an_implicit_folder_falls_back_to_the_parent_in_tar_archives` → `.tar / .tar.gz / .tar.bz2 / .tar.xz`；`creating_and_deleting_a_folder_leaves_the_archive_untouched` → `.zip / .tar / .tar.gz / .tar.bz2 / .tar.xz`。
3. **台账口径**：把「7z / rar / 单文件压缩的写回 = 设计如此拒绝（中文错误文案，已有测试钉住）」写进台账。
4. **文档同步**：`docs/winget/README.md` 的「已提交的版本」表补上 5.1.4 / PR #520486，并记下 #467381 的关闭。
5. **收口**：门禁 → 台账 → 交接文档 → 事实快照 → 提交并推送。

## 4. 通过判据

- PR #520486 打开、只含四个清单文件、状态非草稿；旧 PR #467381 关闭且有留言。
- `cargo test --lib` 全量通过（不跑过滤子集），退出码 0。
- `npm run check` 全绿；`npm run check:winget` 退出码 0。
- 台账与 `docs/winget/README.md` 与盘上状态一致。

## 5. 已知边界

- winget 的校验流水线要下载安装包核对哈希、在沙箱里试装，**十几分钟起步**，第 08 步（沙箱试装）本项目历史实测最长约 35 分钟（WebView2 引导程序联网下载所致）⇒ PR 提交后不会立刻有校验结果，属正常。
- 校验通过后仍需**社区版主人工评审**，机器流程到此为止。
- 安装包目前**未做代码签名**（`docs/winget/README.md`「还没解决的事」），评审可能要求签名；5.1.4 的 PR 已如实写明未签名。
- 本批只扩测试，不改产品代码 ⇒ release 产物与已发布的 5.1.4 指纹保持一致，不需要重新打包。
