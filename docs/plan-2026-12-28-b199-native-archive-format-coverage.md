# 批次 199 计划：原生壳归档格式与错误边界的真机覆盖

- 日期：2026-12-28
- 仓库：`F:\soft\00selfmade\FluxFile`
- 接续：`docs/handoff-2026-12-28-fluxfile-b198-native-archive-preview-paging.md`（批次 198 §9 给出的推荐方向就是本批）

## 1. 背景与缺口

批次 195–198 把原生壳的归档页做到了「能列、能预览、能翻页、能解压」，但**格式覆盖面与错误边界一直靠单测撑着**：

| 格式 | 后端通道 | 单元测试 | 真机 |
| --- | --- | --- | --- |
| `.zip` | `browse.rs` 的 `collect_zip_entries` / `read_zip_entry` | 有 | **只有 b191 列过目录**，预览、翻页、条目名编码都没验 |
| `.tar` / `.tar.gz` / `.tar.bz2` / `.tar.xz` | 有 | 有 | b194 / b195 / b196 / b197 验过 |
| `.7z` | 有 | 有 | b194 起验过 |
| `.rar` | `browse.rs` 的 `collect_rar_entries` / `read_rar_entry`（`unrar_rs`） | 有 | **一次都没有** |

另外两个从没真机过的分支：

- **zip 条目名编码**：zip 的条目名可以是 UTF-8（标志位 11）、CP437 或 GBK。中文 Windows 的压缩工具（WinRAR 等）通常写**没有 UTF-8 标志的 GBK 名**。后端专门有 `archive::encoding::detect_zip_entry_encoding` 做加权探测，这条路径在真机上一次都没跑过。
- **错误分支**：损坏归档、空归档、加密归档（zip / 7z / rar）打开时报什么，用户能不能看懂。

## 2. 本批目标

1. **`.zip` 全链路真机**：列根目录 → 进子目录 → 预览正文 → 翻页（与批次 198 的新能力组合验证）→ 二进制 / 空文件边界。
2. **zip 中文条目名真机**：自造一个**条目名是 GBK 字节、没有 UTF-8 标志**的 zip，验证目录名与文件名都能正确显示（乱码即缺陷）。
3. **`.rar` 真机**：用仓库里已有的 RAR5 构造器造一个**真 RAR5 文件**，验证列条目 + 预览条目正文。
4. **错误分支真机**：损坏 zip / 空 zip / 加密 zip 三种样本各自打开，锁定用户看到的提示文案。

本批**以取证为主**：不预设产品改动；只有当真机暴露缺陷时才改代码（改了就必须重新打包 + 重跑门禁 + 重验收）。

## 3. 夹具（全部自造，放在 `_acceptance/b199-archive/fixture/`）

| 文件 | 造法 | 用途 |
| --- | --- | --- |
| `sample.zip` | **node 手写 zip**（存储方式、条目名直接写 GBK 字节、故意不置 UTF-8 标志位） | 列表 + 中文名 + 长文本翻页 + 二进制 + 空文件 |
| `bundle.rar` | 复用 `archive::formats::tests::build_rar5_fixture`（新增一个 `#[ignore]` 的落盘用例） | `.rar` 列条目 + 预览 |
| `broken.zip` | `sample.zip` 截断到 55% | 损坏归档错误分支 |
| `empty.zip` | 0 字节 | 空归档错误分支 |
| `locked.zip` | 7-Zip `a -tzip -p<pwd> -mem=AES256` | 加密归档错误分支 |

`sample.zip` 的条目：

- `readme.txt`（ASCII 名，UTF-8 中文正文）
- `docs/guide.txt`（1200 行长文本，供翻页）
- `资料/说明.txt`（**条目名是 GBK 字节**：`资料`=D4 C6 C1 CF，`说明`=CB B5 CD F4）
- `empty.txt`（0 字节）
- `blob.bin`（含 0x00 的二进制）

> 为什么手写 zip 而不用 7-Zip：7-Zip 会给中文名置 UTF-8 标志，测不到 `detect_zip_entry_encoding` 这条路。手写能精确控制标志位与名字节。

## 4. 验收轮次（隔离沙箱 `.superpowers/sdd/b186-accept.ps1`）

| 轮 | 内容 | 判定 |
| --- | --- | --- |
| r1 | `.zip` 全链路 | 根目录列出 `资料`（中文目录名不乱码）；双击进 `docs`；双击 `guide.txt` 弹出预览抽屉且能翻页（页码标签逐字）；`empty.txt` 提示「这个文件是空的。」；`blob.bin` 提示「这是二进制文件，无法预览文本内容。」 |
| r2 | `.rar` | 双击 `bundle.rar` 进归档页，列出 `docs` / `root.txt`；双击 `root.txt` 预览出正文 |
| r3 | 错误分支 | 双击 `broken.zip` / `empty.zip` / `locked.zip` 各自给出可读的错误提示（文案逐字锁定） |

坐标与探针契约沿用批次 198：客户端逻辑像素；归档列表行首 y = 118 / 162 / 206 / 250 / 294 / 338；抽屉占 client x 640..1280；翻页条「上一页」中心 (692,162)、「下一页」中心 (1228,162)、页码标签 (960,162)。

## 5. 风险与已知坑

- **`.rar` 样本不能靠外部工具造**：本机没装 WinRAR/rar，7-Zip 也不能写 rar ⇒ 复用 Rust 测试里的 RAR5 构造器落盘（新增 `#[ignore]` 用例，只在 `cfg(test)` 下编译，不进产品二进制）。
- **条目名 GBK 字节**：node 没有 GBK 编码器 ⇒ 直接写死字节常量，不依赖任何编码库。
- **加密 zip 的表现可能分两种**：能列条目但预览报错（zip 的中央目录不加密）；也可能连列都失败。两种都要照实记录，不预设。
- **`tally` 判定行不落盘**（批次 198 踩过）：验收脚本 stdout 必须重定向到 `<轮次目录>\accept.out.log`，收口脚本从那里回读。
- **窗口越屏会裁掉抽屉底部提示行**（批次 197 踩过）：错误提示取证优先用整窗截图 + 裁图。

## 6. 交付物

- 夹具与三轮验收留证：`_acceptance/b199-archive/`。
- 规格 §6.12.4（归档浏览页行追加批次 199）、§6.12.5（批次 199 证据段）、§6.12.6（归档行的未闭合项按实际结果更新）。
- 台账 `docs/open-items-2026-11-24.md` 末尾三行。
- `docs/handoff-2026-12-28-fluxfile-b199-native-archive-format-coverage.md`。
- 若本批改了产品代码：`npm run check` ＋ `scripts\build-release.cmd cargo-build-release` 全部重跑，且验收必须基于新打包的 exe。
