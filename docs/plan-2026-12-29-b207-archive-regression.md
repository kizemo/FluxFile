# 批次 207 计划：归档写操作缺陷的归档级 Rust 回归测试

> 建立时间：2026-12-29
> 承接：`docs/handoff-2026-12-29-fluxfile-b206-archive-write.md`（§8 下阶段建议第 2 条）
> 状态：已收口（只新增测试代码，不改产品行为，不重打包 release；权威数字见 `reports/b207-facts.txt`）

## 1. 背景

批次 206 在真机九轮里修掉一个产品缺陷：**删除隐式目录（归档里没有目录头、只由子条目的路径隐式形成的目录）的最后一个条目后，那个目录会随条目一起从归档里消失**，于是写后重载打不开当前路径，弹红 toast「无法打开归档」，列表停在旧内容。

批次 206 的修法落在 `src-tauri/src/native_ui.rs`：

- `try_open_archive_path`：读归档内某目录并回填归档浏览页，失败时把后端消息交回调用方而不是直接弹 toast；
- `reopen_archive_after_write`：写操作之后重载列表，按候选链逐级上溯；
- `archive_inner_fallback_paths`：给出候选链（当前目录 → 各级父目录 → 归档根）。

批次 206 只给了 `archive_inner_fallback_paths` 一条**纯函数**单测（断言候选链的形状），**没有**覆盖「隐式目录随最后一个条目消失」这个**归档层面的事实**，也没有把「重载落到父目录」这个结果钉住。缺陷只要回归（例如 `delete_archive_entry` 的写回逻辑改动、或 `read_archive_dir` 的目录树构建改动），纯函数单测照样全绿。

## 2. 目标与验收判据

1. 新增一条**归档级** Rust 回归测试：真造一个 zip（隐式目录 `docs/nested` 没有目录头），删掉 `docs/nested` 里最后一个条目，断言：
   - 该条目真的从归档文件里消失，其它条目仍在；
   - 隐式目录 `docs/nested` 随最后一个条目一起从归档里消失（`read_archive_dir` 对它返回 `Path does not exist in archive`）；
   - 父目录 `docs` 仍在，且只剩它自己的那个条目；
   - 写后重载的候选链里**第一个仍存在**的目录是 `docs`（父目录），也就是重载落到父目录而不是消失的目录。
2. 测试放在 `src-tauri/src/native_ui.rs` 的 `#[cfg(test)] mod tests` 里（不是 `src-tauri/tests/` 集成测试）：`archive_inner_fallback_paths` 是私有函数，只有 crate 内测试能调；`zip` 是普通依赖、`tempfile` 是 dev-dependency，crate 内单元测试两者都能用，`tests/` 集成测试拿不到普通依赖。
3. **不改产品代码** ⇒ release 产物不变（exe 指纹与批次 206 逐字一致），不重打包、不重跑真机矩阵。
4. 门禁 `npm run check` 全绿；不动用户的真实数据；未获授权不 commit / push。

## 3. 实施步骤

1. 读清三个落点：`archive::write::delete_archive_entry`（写回）、`archive::browse::read_archive_dir`（列目录）、`archive_inner_fallback_paths`（候选链）。
2. 在 `native_ui.rs` 的测试模块新增一条用例 `deleting_the_last_entry_of_an_implicit_folder_falls_back_to_the_parent`，用 `tempfile::tempdir()` ＋ `zip::ZipWriter` 真造夹具。
3. 跑 `scripts/build-release.cmd cargo-test`（全量 `--lib`），确认新用例通过且没有连带失败。
4. 跑 `npm run check`，把门禁数字盘上回读进 `reports/b207-facts.txt`。
5. 补文档：spec §6.12.5 批次 207 证据段、§6.12.6 边界行、`docs/open-items-2026-11-24.md` 末尾三行、本计划文档与交接文档。

## 4. 改动清单

| 文件 | 改动 |
| --- | --- |
| `src-tauri/src/native_ui.rs` | 测试模块新增 1 条用例 `deleting_the_last_entry_of_an_implicit_folder_falls_back_to_the_parent` |

产品代码、Slint 界面、探针脚本、验收夹具均未改动。

## 5. 范围外（本批明确不做）

1. **不 commit / 不 push**：批次 192–b207 的累积改动仍未入库（对外发布属不可逆动作，需用户授权）。
2. **不重打包 release**：只新增测试代码，不进 release 产物；exe 指纹与批次 206 逐字一致（见 §7）。
3. **不做归档拖出到文件系统**：新功能方向，工作量与架构变化大，不在本批。
4. **不重开真机矩阵**：本批没有产品行为变化，批次 206 的九轮结论继续有效。

## 6. 风险与应对

- **测试与实现同源可能假绿**：用例同时踩了「写回」（`delete_archive_entry`）、「读」（`read_archive_dir`）与「重载候选链」（`archive_inner_fallback_paths`）三段真实代码，断言里的目录名与条目名来自真实夹具，不是写死的结果。
- **归档协议路径口径**：`read_archive_dir` 收的是「归档文件路径 ＋ 内层路径」，用 `archive_full_path` 拼（与产品里 `try_open_archive_path` 同一口径）。
- **隐式目录在磁盘上没有目录头**：夹具用 `zip::ZipWriter` 只写文件条目、不写 `add_directory`，复刻 `Compress-Archive` 与 `ZipFile.CreateFromDirectory` 在 Windows 上产出的形状。

## 7. 结论回填

- Rust 单测：`reports/b207-cargo-test.log` → `test result: ok. 2228 passed; 0 failed; 8 ignored; 0 measured; 0 filtered out; finished in 21.83s`（批次 206 的 114 ⇒ +1），`CARGO_TEST_EXIT=0`。
- 新用例：`test native_ui::tests::deleting_the_last_entry_of_an_implicit_folder_falls_back_to_the_parent ... ok`。
- release 产物（未重打包）：`108256256` B / `2026-12-29 09:54:32` / SHA256 `D5A064C0C338C2F47246891B063F440ACA00CDDCA5CFB0852DA164133D45636A`，与批次 206 逐字一致（`EXE_UNCHANGED=true`）——本批只新增测试代码，测试代码不进 release 产物。
- 门禁：`reports/b207-npm-check.log` `CHECK_EXIT=0`；vitest `Test Files  399 passed (399) ＋ Test Files  3 passed (3)` / `Tests  4542 passed (4542) ＋ Tests  32 passed (32)`；`SLINT_UI_OK files=52 components=41 icons=43`；`SCRIM_OK files=41 touchareas=117 shell=13 inventory=41 rail=54 rightEdge=138`。
