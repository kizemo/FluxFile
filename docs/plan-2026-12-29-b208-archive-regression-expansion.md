# 批次 208 计划：归档级回归测试扩到 tar 家族与两条相邻边界

> 建立时间：2026-12-29
> 承接：`docs/handoff-2026-12-29-fluxfile-b207-archive-regression.md`（§8 下阶段建议第 4 条）
> 状态：已收口（只新增测试代码，不改产品行为，不重打包 release；权威数字见 `reports/b208-facts.txt`）

## 1. 背景

批次 207 给批次 206 的缺陷补了一条归档级 Rust 回归测试（`deleting_the_last_entry_of_an_implicit_folder_falls_back_to_the_parent`）：真造一个**隐式目录**（归档里没有目录头、只由子条目的路径隐式形成的目录）的 zip，删掉最后一个条目后断言该目录随条目一起消失、父目录仍在、写后重载的候选链第一个仍存在的目录是父目录。

批次 207 只覆盖了 **zip** 一条写回路径（`archive::write::rewrite_zip`）。归档的 tar 家族（`tar` / `tar.gz` / `tar.bz2` / `tar.xz`）走的是**另一条**写回路径（`rewrite_tar`：条目先经 tar builder 再过压缩器），隐式目录与相邻边界在那边是否成立，此前没有任何用例钉住。

批次 207 的交接文档同时列了两条**相邻边界**，同样没有覆盖：

1. **重命名隐式目录的最后一个条目** ⇒ 隐式目录应当**存活**（条目还在它下面），重载不得误落到父目录；
2. **新建目录后立刻删除** ⇒ 归档应当**回到原状**（不能留下幽灵目录条目）。

## 2. 目标与验收判据

1. 新增 3 条**归档级** Rust 回归测试（都在 `src-tauri/src/native_ui.rs` 的 `#[cfg(test)] mod tests` 里）：
   - `deleting_the_last_entry_of_an_implicit_folder_falls_back_to_the_parent_in_tar_archives`：把批次 207 的形状复制到 `.tar` 与 `.tar.gz` 两种形态；
   - `renaming_the_last_entry_of_an_implicit_folder_keeps_the_folder`：重命名隐式目录最后一个条目后目录仍存在，重载候选链第一个仍存在的目录是**它自己**，不是父目录；
   - `creating_and_deleting_a_folder_leaves_the_archive_untouched`：新建目录再立刻删除后，归档条目集与操作前**逐条相等**，父目录列表回到原状（覆盖 `.zip` / `.tar` / `.tar.gz`）。
2. **不改产品代码** ⇒ release 产物不变（exe 指纹与批次 206 / 207 逐字一致），不重打包、不重跑真机矩阵。
3. 门禁 `npm run check` 全绿；不动用户的真实数据；未获授权不 commit / push。
4. tar 家族取 `.tar` 与 `.tar.gz` 两种形态（同一 `rewrite_tar` 路径 ＋ 压缩器差异各取一种），不铺满四个后缀，避免测试膨胀。

## 3. 实施步骤

1. 读清 `archive::write` 的三条写回入口（`rename_archive_entry` / `delete_archive_entry` / `create_directory_in_archive`）与 `require_supported` 支持的格式清单。
2. 在 `native_ui.rs` 的测试模块新增 3 条用例 ＋ 3 个辅助函数（`build_implicit_tar_bytes` / `write_implicit_tar_fixture` / `read_tar_entry_names` / `write_implicit_zip_fixture` / `read_archive_entry_names`）。
3. 跑 `scripts/build-release.cmd cargo-test`（全量 `--lib`），确认新用例通过且没有连带失败。
4. 跑 `npm run check`，把门禁数字盘上回读进 `reports/b208-facts.txt`。
5. 补文档：spec §6.12.5 批次 208 证据段、§6.12.6 边界行、`docs/open-items-2026-11-24.md` 末尾三行、本计划文档与交接文档。

## 4. 改动清单

| 文件 | 改动 |
| --- | --- |
| `src-tauri/src/native_ui.rs` | 测试模块新增 3 条用例 ＋ 5 个辅助函数 |

产品代码、Slint 界面、探针脚本、验收夹具均未改动。

## 5. 范围外（本批明确不做）

1. **不 commit / 不 push**：批次 192–b208 的累积改动仍未入库（对外发布属不可逆动作，需用户授权；用户 2026-12-29 明确「暂不提交推送」）。
2. **不重打包 release**：只新增测试代码，不进 release 产物；exe 指纹与批次 206 / 207 逐字一致（见 §7）。
3. **不铺满 tar 四个后缀**：`.tar.bz2` 与 `.tar.xz` 与 `.tar.gz` 共用 `rewrite_tar`，只差压缩器；覆盖两种形态已能钉住写回语义。
4. **不重开真机矩阵**：本批没有产品行为变化，批次 206 的九轮结论继续有效。
5. **不做归档拖出到文件系统**：新功能方向，工作量与架构变化大，不在本批。

## 6. 风险与应对

- **测试与实现同源可能假绿**：用例踩的是真实写回入口（`delete_archive_entry` / `rename_archive_entry` / `create_directory_in_archive`）、真实读取（`read_archive_dir`）与真实候选链（`archive_inner_fallback_paths`），夹具由 `zip::ZipWriter` 与 `tar::Builder` 真写。
- **tar 夹具的压缩层**：`.tar.gz` 用 `flate2` 的 `GzEncoder` / `GzDecoder` 包一层；`tar` 家族在 `Cargo.toml` 里是普通依赖，`tempfile` 是 dev-dependency，crate 内单元测试两者都能用。
- **隐式目录必须没有目录头**：夹具只写文件条目、不写目录头，才复刻 Windows 上 `Compress-Archive` 的形状；写了目录头就不是隐式目录了。
- **「新建后立刻删除」的比对口径**：比对的是**条目名集合**（逐条相等），不是归档字节 —— tar 写回会重排条目并刷新目录项的 mtime，字节不可能与原来一致。

## 7. 结论回填

- Rust 单测：`reports/b208-cargo-test.log` → `test result: ok. 2231 passed; 0 failed; 8 ignored; 0 measured; 0 filtered out; finished in 23.27s`（批次 207 的 2228 ⇒ +3），`CARGO_TEST_EXIT=0`。
- 新用例：`test native_ui::tests::deleting_the_last_entry_of_an_implicit_folder_falls_back_to_the_parent_in_tar_archives ... ok  ｜  test native_ui::tests::renaming_the_last_entry_of_an_implicit_folder_keeps_the_folder ... ok  ｜  test native_ui::tests::creating_and_deleting_a_folder_leaves_the_archive_untouched ... ok`。
- release 产物（未重打包）：`108256256` B / `2026-12-29 09:54:32` / SHA256 `D5A064C0C338C2F47246891B063F440ACA00CDDCA5CFB0852DA164133D45636A`，与批次 206 / 207 逐字一致（`EXE_UNCHANGED=true`）——本批只新增测试代码，测试代码不进 release 产物。
- 门禁：`reports/b208-npm-check.log` `CHECK_EXIT=0`；vitest `Test Files  399 passed (399) ＋ Test Files  3 passed (3)` / `Tests  4544 passed (4544) ＋ Tests  32 passed (32)`；`SLINT_UI_OK files=52 components=41 icons=43`；`SCRIM_OK files=41 touchareas=117 shell=13 inventory=41 rail=54 rightEdge=138`。
