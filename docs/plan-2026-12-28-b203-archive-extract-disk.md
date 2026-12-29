# 批次 203 计划：加密归档解压写盘真机轮（7z 头 / 7z 条目 / rar5 成员 / ZipCrypto + 绝对路径 / 不存在目录）

日期：2026-12-28　前置：批次 202（`docs/handoff-2026-12-28-fluxfile-b202-native-archive-password-formats.md`）

## 1. 目标

在批次 202 已打通四类加密归档「打开 / 列表 / 预览」密码链的基础上，补齐同一批夹具的**解压写盘**真机验证：

1. 整包「解压到同名文件夹」（`extract-same-folder`，1036,72）在四类加密样本上的密码行为：
   - 7z 加密头（打开时已输密码 ⇒ 缓存密码直接解压，不再弹框）
   - 7z 加密条目（明文列表 ⇒ 点解压后弹密码框，错密码被拒、正密码解压）
   - rar5 成员加密（同上）
   - ZipCrypto（同上）
2. 「解压到…」（`extract-to-dialog`，1144,72）的**选区 + 绝对路径（带盘符）**目标目录：`rar-encrypted.rar` 只选 `docs`，目标为 `_acceptance\b203-archive\abs-out`。
3. 「解压到…」的**不存在目录校验**：先输不存在的 `missing203` ⇒ toast「解压失败 / 目标文件夹不存在」且对话框保持；再改为已存在的 `out203` ⇒ 用缓存密码直接完成解压。

非目标：不改产品代码（除非真机轮暴露缺陷）、不新增格式、不做压缩写盘。

## 2. 已完成：后端单测（4 条 + helper）

文件：`src-tauri/src/archive/extract_selection.rs` tests 段

- helper `assert_password_extraction(archive, destination, expected)`：
  - 正密码清单排序匹配 `expected`；
  - 无密码 / 错密码调 `extract_archive_selection_to_directory_with_password` 返回 Err 且目标目录不落文件；
  - 正密码返回 `expected.len()` 且逐文件字节一致；
  - `plan_archive_extraction_with_password` 产出同清单且全部条目为 collision。
- 用例（密码统一 `fluxfile202`，夹具构造器复用 `formats::tests::build_*`）：
  - `extracts_zipcrypto_archive_with_password`
  - `extracts_sevenz_encrypted_header_archive_with_password`（无密码清单 `is_err()`）
  - `extracts_sevenz_encrypted_data_archive_with_password`（无密码清单可列出 `docs/readme.txt`、`top.txt`）
  - `extracts_rar5_encrypted_member_archive_with_password`（同明文清单）
- 结果：`cargo-test archive` ⇒ `101 passed; 0 failed; 1 ignored`（日志 `reports/b203-cargo-test.log`）。

## 3. 真机轮设计（release 产物）

工具链：`.superpowers\sdd\b186-accept.ps1`（沙箱 + 用户数据备份恢复）+ `.superpowers\sdd\b186-probe.ps1`（动作注入）；runner `.superpowers\sdd\b203-rounds.ps1`（纯 ASCII）。
探针 `Type-Text` 追加 OEM 键映射：`':' = 0xBA`、`'\' = 0xDC`、`'_' = 0xBD`；fallback 扫描码 `':' = 0x27`、`'\' = 0x2B`、`'_' = 0x0C`（WM_CHAR 仍直投 `$code`，映射只是补齐 WM_KEYDOWN 键位）。

夹具源：`_acceptance\b203-archive\fixture-src\`（自 b202 fixture-src 复制，字节一致）。

| 轮 | 夹具 | 动作 | 期望落盘 |
| --- | --- | --- | --- |
| b203r1 | `sevenz-header.7z` | 打开 → 密码框输 `fluxfile202` → 列表 → 点「解压到同名文件夹」 | `sevenz-header\docs\readme.txt` 25 B、`sevenz-header\top.txt` 22 B；**不**再弹密码框 |
| b203r2 | `sevenz-data.7z` | 打开（明文列表）→ 点「解压到同名文件夹」→ 密码框 `wrongpass` 被拒 → `fluxfile202` → toast | `sevenz-data\docs\readme.txt` 23 B、`top.txt` 20 B |
| b203r3 | `rar-encrypted.rar` | 打开 → 单击行 0 `docs`(120,118) → 点「解压到…」→ 路径框 `ctrl+A` + 输绝对路径 `_acceptance\b203-archive\abs-out` → 确定 → 密码框错拒 → 正密码 → toast | `abs-out\docs\readme.txt` 32 B；**无** `abs-out\top.txt` |
| b203r4 | `zipcrypto.zip` | 打开 → 点「解压到同名文件夹」→ `wrongpass` 被拒 → `fluxfile202` → toast | `zipcrypto\docs\readme.txt` 21 B、`top.txt` 18 B |
| b203r5 | `sevenz-header.7z`（预建 `out203`） | 打开输密码（行移到 330,226）→ 点「解压到…」→ 输 `missing203` → 确定 ⇒ toast 目标文件夹不存在、对话框保持 → 改输 `out203` → 确定 ⇒ 缓存密码直接解压 → toast | `out203\docs\readme.txt` 25 B、`out203\top.txt` 22 B |

每轮 `_acceptance\b203-archive\<tag>\fixture-tree.txt` 记录 相对路径 | bytes | sha16 | mtime；r3 额外记录 `ABS/` 树。

## 4. 证据与留证

- 证据目录：`_acceptance\b203-archive\b203r1..r5\`（`*-shot-*.png`、`accept-run1.out.log`、`fixture-tree.txt`）
- runner 日志：`reports\b203-rounds.log`
- 单测日志：`reports\b203-cargo-test.log`
- 门禁日志：`reports\b203-npm-check.log`

## 5. 完成判据

- 5 轮 `ROUND_EXIT exit=0`，截图显示预期对话框、toast 与列表，树文件字节与期望逐一相符（r3 不含 `top.txt`）。
- `npm run check` 全绿（未改前端/Slint/scrim，计数应保持 b202 基线）。
- 更新 `docs/ui-parity-spec-slint-rewrite.md` §6.12、`docs/open-items-2026-11-24.md` 末尾、handoff 文档。
- 未获授权不 commit / push。

## 6. 风险与决策

- 绝对路径输入 `:` `\` `_` 若 `mshot:dialogtyped` 显示残缺：先看日志 `CHAR ch=...` 行判别是注入还是产品问题；必要时改用 `utext:`（同一 `Type-Text` 路径）或缩短为无下划线绝对路径再验。
- 打开 7z 加密头后「解压到同名文件夹」若再次弹密码框：判定为缓存密码未接通的**产品缺陷**，直接修 `native_ui.rs` 并重新 `cargo-build-release`。
- r3 选区 `docs` 若行定位失败：退化为单击行 1 `top.txt`（期望仅 `abs-out\top.txt` 16 B）。
