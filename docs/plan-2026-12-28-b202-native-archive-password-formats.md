# 批次 202 计划：加密归档密码链的剩余格式与路径（7z 加密头 / 7z 加密条目 / rar 成员加密 / ZipCrypto / 「解压到…」）

## 1. 背景

批次 201 打通了原生壳加密归档的「密码输入 → 解密 → 预览 / 解压写盘」闭环，但只做了 AES-256 加密 zip 的「解压到同名文件夹」路径。交接 `docs/handoff-2026-12-28-fluxfile-b201-native-archive-password.md` §5「推断（未真机）」列出三条缺口：7z / rar 的密码传递只走到代码接通、zip 传统 ZipCrypto 未单独取证、「解压到…」（自定义目标目录）路径的密码对话框未真机截图。

## 2. 目标

1. 自造四类加密夹具（zipcrypto / 7z 加密头 / 7z 明文头加密条目 / rar5 成员加密），后端各配一条单测并在 `sevenz_password_marker` 补 7z 明文头 + 加密数据的错密码映射。
2. release 打包产物 + 隔离沙箱真机验收六轮，覆盖：7z 加密头打开即弹密码框（错密码错误行 → 取消；正密码列目录 → 预览）、7z 加密条目 / rar 加密成员 / ZipCrypto 的「明文列目录 → 双击条目弹框 → 错 → 正 → 预览」、「解压到…」自定义目标目录（预建 `out202`，路径对话框替换预填 → 密码对话框 → 错 → 正 → 落盘）。
3. 门禁全绿；文档收口（§6.12.5 证据段 / §6.12.6 边界 / 台账 / 交接）。

## 3. 范围

**做**：

- `src-tauri/src/archive/formats.rs` tests：`build_zipcrypto_zip_fixture`、`build_7z_encrypted_fixture`、`build_rar5_encryption_extra` / `build_rar5_encrypted_file_header` / `build_rar5_encrypted_fixture`、`emit_b202_encrypted_fixtures_when_env_is_set`（env 驱动、缺省 no-op）。
- `src-tauri/src/archive/browse.rs`：`sevenz_password_marker` 加 7z 明文头 + 加密数据错密码映射（`has_password` + 文本含 `failed to skip 7z entry` / `failed to read archive entry` ⇒ `ARCHIVE_ERROR_WRONG_PASSWORD`）；四条新单测。
- 验收装置 `.superpowers/sdd/b202-rounds.ps1`（六轮 runner，纯 ASCII）。

**不做**：

- 不改 Slint 组件（无新 `TouchArea` ⇒ §6.12.7 机器清单与门禁计数不变）；
- 不改前端 Vue 路径；
- 密码落盘保存、归档内写回、其它 DPI / 平台。

## 4. 夹具

| 文件 | 来源 | 内容 | 大小 |
| --- | --- | --- | --- |
| `zipcrypto.zip` | `build_zipcrypto_zip_fixture`（`zip 8.6` `with_deprecated_encryption`） | `docs/readme.txt`（`zipcrypto readme 202\n`）、`top.txt`（`zipcrypto top 202\n`），密码 `fluxfile202` | 317 B |
| `sevenz-header.7z` | `build_7z_encrypted_fixture(..., encrypt_header=true)` | `docs/readme.txt`（`sevenz header readme 202\n`）、`top.txt`（`sevenz header top 202\n`），AES-256 + 加密头，密码 `fluxfile202` | 326 B |
| `sevenz-data.7z` | `build_7z_encrypted_fixture(..., encrypt_header=false)` | `docs/readme.txt`（`sevenz data readme 202\n`）、`top.txt`（`sevenz data top 202\n`），明文头 + AES-256 加密条目，密码 `fluxfile202` | 273 B |
| `rar-encrypted.rar` | `build_rar5_encrypted_fixture`（FILE_ENCRYPTION extra，AES-256-CBC，kdf_count=8） | `docs/readme.txt`（`rar5 encrypted readme 202 lines\n` 32 B）、`top.txt`（`rar5 top 202 ok\n` 16 B），明文头 + 成员加密，密码 `fluxfile202` | 230 B |

落盘命令：设 `SFM_B202_FIXTURE_PASSWORD` 与四个 `*_FIXTURE_OUT` env（全路径）后跑 `scripts\build-release.cmd cargo-test <绝对日志> emit_b202_encrypted_fixtures_when_env_is_set`（`_acceptance/b202-archive/fixture-src/` 需先建好）。

## 5. 轮次与判据

| 轮次 | 夹具 | 动作 | 判据 |
| --- | --- | --- | --- |
| b202r1 | `sevenz-header.7z` | 双击归档 → 密码框 → 键入 `wrongpass` → 确定 → 取消 | 密码框说明「这个归档已加密，需要密码才能打开。」；错密码 ⇒ 错误行「密码不正确，请重新输入。」、对话框不关；取消后对话框消失、零写入 |
| b202r2 | `sevenz-header.7z` | 双击归档 → 密码框 → 键入 `fluxfile202` → 确定 → 双击 `top.txt`（行 1 `(120,162)`） | 对话框关闭并列出 `docs` / `top.txt`；双击 `top.txt` 直接预览正文 `sevenz header top 202`（复用内存密码） |
| b202r3 | `sevenz-data.7z` | 双击归档（无需密码列目录）→ 双击 `top.txt` → 错密码 → 正密码 | 对话框说明「这个归档条目已加密，需要密码才能预览。」；错 ⇒ 错误行；正 ⇒ 预览 `sevenz data top 202` |
| b202r4 | `rar-encrypted.rar` | 同 r3 | 同 r3，预览正文 `rar5 top 202 ok` |
| b202r5 | `zipcrypto.zip` | 同 r3 | 同 r3，预览正文 `zipcrypto top 202` |
| b202r6 | `rar-encrypted.rar` + 预建 `out202/` | 夹具目录含子目录 ⇒ 归档行下移到 `(330,226)`；双击归档 → 点「解压到…」`(1144,72)` → 路径对话框 `ctrl+A` + `type:out202` → 确定 `(828,432)` → 解压密码框 → `badpass` → 错误行 → `fluxfile202` | 解压密码框说明「这个归档已加密，需要密码才能解压。」；错密码错误行；正密码 ⇒ success toast「解压完成 · 已解压 2 项到 …」；盘上新增 `out202/docs/readme.txt`（32 B）与 `out202/top.txt`（16 B），SHA256 前 16 位与夹具源一致 |

## 6. 坐标口径（客户端逻辑像素，scale 1.75）

- 导航器归档行：夹具目录平铺时 `(330,182)`；含 `out202` 子目录（文件夹优先）时 `(330,226)`。
- 归档页条目行：`docs`（文件夹）行 0，`top.txt`（文件）行 1，双击点 `(120,162)`（b201 已实测）。
- 密码对话框：输入框 `(640,342)`，确定 `(828,432)`，取消 `(740,432)`。
- 路径对话框（`ModalDialog` 512×224）：确认 `(828,432)`，打开即聚焦并全选预填文本 ⇒ 直接 `ctrl+A` + `type` 替换。
- 归档页顶栏「解压到…」`(1144,72)`。
- toast 裁剪区 `880,600,1280,712`，点击后 2 秒内截图。

## 7. 收口

- 门禁：`npm run check` 退出码 0；`cargo test --lib archive` 97 passed / 0 failed / 1 ignored。
- 打包：`scripts\build-release.cmd cargo-build-release <绝对日志>`，记录 exe 字节数 / 时间 / SHA256。
- 文档：规格 §6.12.5 证据段 ＋ §6.12.6 边界行（划掉已补项，新增仍有边界）＋ 台账 `docs/open-items-2026-11-24.md` 末尾三行 ＋ 交接 `docs/handoff-2026-12-28-fluxfile-b202-native-archive-password-formats.md`。
