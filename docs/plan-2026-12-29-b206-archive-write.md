# 批次 206 计划：归档写操作边界真机验收（补强 b204 / b205）

> 建立时间：2026-12-29
> 承接：`docs/handoff-2026-12-29-fluxfile-b205-archive-mkdir.md`（§8 下阶段建议第 1 条）
> 状态：已收口（九轮真机全部在最终 release 产物上跑完，源码改动已重打包并全矩阵重跑；权威数字见 `reports/b206-facts.txt`）

## 1. 背景

批次 204 接入归档内「重命名 / 删除」，批次 205 接入归档内「新建目录」，两批的真机验收都只覆盖了
zip 家族与 tar.gz 两类样本的少量路径。批次 205 交接 §8 第 1 条明确建议：下一批**不改源码**、
复用 b205 的最终 release 产物，把归档写操作的边界矩阵补齐，先确认产品行为是否真的站得住，
再决定要不要动代码。

边界矩阵（来自 b205 交接 §8 第 1 条 + 本轮实测补充）：

| 编号 | 场景 | 期望 |
| --- | --- | --- |
| r1 | `.tar.gz` 改名 / 删目录 | 写回成功，条目正确 |
| r2 | `.tar.bz2` 新建目录 / 改名 | 写回成功，条目正确 |
| r3 | `.tar.xz` 新建目录 / 子目录改名 | 写回成功，条目正确 |
| r4 | `.tar`（无压缩）新建目录 / 改名 | 写回成功，条目正确 |
| r5 | AES 加密 zip 新建目录 | 中文拒绝，归档字节不变 |
| r6 | ZipCrypto 加密 zip 改名 | 中文拒绝，归档字节不变 |
| r7 | zip 嵌套目录改名 / 删除（含隐式目录最后一项） | 写回成功且列表不残留 |
| r8 | 新建目录非法名（`a/b`、`..`、空名）＋ 中文名 | 非法名中文拒绝且对话框不关；中文名**未能取证**（探针中文投递被 winit 翻成乱码），改由 r9 覆盖中文路径 |
| r9 | `cn.zip` 中文路径（`/中文目录`）改名 / 删除 / 新建目录 | 写回成功，条目正确 |

## 2. 目标与验收判据

1. 九个场景全部在**最终 release 产物**（`src-tauri/target/release/fluxfile.exe`）上跑完，
   每轮隔离沙箱收尾必须满足：`PROBE_EXIT=0`、`OWN_PID_GONE check=True`、
   `OTHER_FLUXFILE_AFTER pids=34620`（用户实例不动）、`DATA_RESTORED files=222 mismatches=0`。
2. 写回类场景用「归档本体条目清单」与「写回前后 SHA256」双重取证；
   加密 zip 用 `PRE_SHA == POST_SHA` 证明归档字节没动。
3. 非法名场景以名称对话框内的中文错误行为准（红字 + 对话框不关）。
4. 门禁 `npm run check` 全绿；不动用户的真实数据；未获授权不 commit / push。

## 3. 实施步骤

1. 复用 b205 的 release 产物先跑一轮全矩阵（不重打包），把「产品缺陷」与「脚本坐标缺陷」分开。
2. 对确认属于产品缺陷的项，按推荐方案直接修源码 + 补单测，再重打包 release 产物。
3. 全矩阵在新产物上**全部重跑**（不允许复用旧轮次结论）。
4. 跑 `npm run check`，把门禁数字盘上回读进 `reports/b206-facts.txt`。
5. 补文档：spec §6.12.5 批次 206 证据段、§6.12.6 边界表、`docs/open-items-2026-11-24.md` 末尾三行、
   本计划文档与交接文档。

## 4. 夹具

`_acceptance/b206-archive-write/fixture-src/`（runner 每轮重建，`-PrepOnly` 可单独准备）：

- `sample.zip`：`docs/readme.txt`、`docs/nested/inner.txt`、`top.txt`、`notes.txt`
- `sample.tar` / `sample.tar.gz` / `sample.tar.bz2` / `sample.tar.xz`：同一棵目录树，`tar.exe` 打包
- `locked.zip`（444 B，AES 加密）、`zipcrypto.zip`（317 B，传统 ZipCrypto）：取自 b201 / b202 夹具
- `cn.zip`（443 B，夹具自带中文目录 `中文目录/子目录/`，供 r9 取证中文路径下的写操作）

每轮把夹具复制到 `_acceptance/b206-archive-write/<tag>/fixture/`，跑完记录
`fixture-tree.txt`（含 `PRE_SHA=` / `POST_SHA=`）与 `fixture-entries.txt`（写回后的条目清单）。

## 5. 已知探针约束（避免把脚本问题当产品问题）

1. 归档页列表按「目录优先 + 字母序」排列，行 y 坐标是 118 / 162 / 206 / 250；
   新建目录后目录会插到目录区，脚本硬编码的行号必须重新量。
2. 沙箱探针走 `PostMessage`，`SendInput` 到不了私有桌面；中文不能靠虚拟键投递
   （把码位当 VK 会被 winit 翻成乱码），改用 `VK_PACKET` 路径后**仍被 winit 的 `ToUnicodeEx` 翻成乱码**
   （实测输入框内是 `-噀顅U`）⇒ 「界面新建中文名目录」在真机上无法取证，改由 r9 用「夹具自带中文目录」覆盖中文路径。
3. Radix toast 读不到 UIA，验收 toast 必须配屏幕实拍截图。

## 6. 风险与应对

- **打包慢**：Rust release 全量重编 5 分钟左右，提前丢后台，日志重定向到文件，不挂 stdout 管道。
- **误伤用户真实数据**：release 构建下 `SFM_E2E_DATA_DIR` 被编译掉，只能走
  「备份真实文件 → 灌夹具 → 验收 → 恢复」，且恢复前必须确认进程已退出。
- **改源码后结论作废**：任何源码改动都必须重打包并全矩阵重跑。

## 7. 结论（收口回填）

1. **归档写操作主路径全部成立**：`tar` / `tar.gz` / `tar.bz2` / `tar.xz` 四后缀的改名、新建目录、删除都写回归档本体，
   九轮真机逐轮核对条目清单与写回前后 SHA256（`reports/b206-facts.txt` 的 `--- b206rN ---` 段含 `PRE_SHA` / `POST_SHA` / `ENTRY`）。
2. **加密 zip 的写操作按设计拒绝**：AES 与 ZipCrypto 两种加密 zip 都以中文「暂不支持修改已加密的归档。」拒绝，
   归档字节前后一致（`PRE_SHA == POST_SHA`）。
3. **修掉一个真实产品缺陷**：删除隐式目录的最后一个条目后，写后重载会拿已经消失的内部路径去开归档，
   导致红 toast「无法打开归档 / 归档操作失败。」＋列表残留旧内容。
   修复见 `src-tauri/src/native_ui.rs`（`try_open_archive_path` ＋ `reopen_archive_after_write` ＋ `archive_inner_fallback_paths`），
   修复后删除末条目自动回到仍存在的上级目录，只剩绿 toast「已删除 / inner.txt」，九轮 `APP_ERR_BYTES=0`。
4. **非法名拦得住**：`a/b`、`..`、空名都在名称对话框内被中文拒绝且对话框不关。
5. **中文路径可用**：`cn.zip` 的 `/中文目录` 下改名 / 删除 / 新建目录写回成功。
   但「界面里新建中文名目录」这条路**在真机上无法取证**（探针投递的中文码位被 winit 的 `ToUnicodeEx` 翻成乱码 `-噀顅U`），
   已在 spec §6.12.6 与 handoff §9 标为未闭合项；后端单测已覆盖中文名写回。
6. **门禁全绿**：`npm run check` → `CHECK_EXIT=0`（`reports/b206-npm-check.log`）；
   vitest 并发 399 文件 / 4540 测试 ＋ 串行 3 文件 / 32 测试；
   `SLINT_UI_OK files=52 components=41 icons=43`；`SCRIM_OK files=41 touchareas=117 shell=13 inventory=41 rail=54 rightEdge=138`。
   Rust 单测 `cargo test archive` → `test result: ok. 114 passed; 0 failed; 1 ignored; 0 measured; 2120 filtered out`（b205 为 113 ⇒ +1）。
7. **产物**：`scripts/build-release.cmd cargo-build-release` → `Finished \`release\` profile [optimized] target(s) in 7m 50s`、`BUILD_EXIT=0`；
   `src-tauri/target/release/fluxfile.exe` 108,256,256 B / 2026-12-29 09:54:32 / SHA256 `D5A064C0C338C2F47246891B063F440ACA00CDDCA5CFB0852DA164133D45636A`。
8. **未做**：未 commit / push（未获授权）；b192–b206 的累积改动仍留在工作区。
