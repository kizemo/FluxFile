# 批次 201 计划：原生壳加密归档的密码输入 → 解密 → 预览 / 解压写盘

## 1. 背景

批次 199 把加密条目做成了错误提示（「这个归档条目已加密，需要密码才能读取。」），后代拿不到内容；批次 200 把 `.zip` / `.rar` 的解压写盘链路验通。本批在两者之上补上「输入密码」的前置环节，形成「加密归档 ⇒ 密码对话框 ⇒ 解密 ⇒ 预览 / 解压落盘」的闭环。

后端（`archive::browse` / `archive::extract_selection` / `archive::preview`）此前只有「浏览链不带密码」：`jobs.rs` 的 Vue 解压任务有密码参数，而原生壳走的 `browse.rs` → `extract_selection.rs` 一路写死 `None`；且 `collect_zip_entries` / `read_zip_entry` 用 `by_index` 枚举条目，遇到 AES 加密条目会直接以 `PASSWORD_REQUIRED` 失败，连条目名都列不出来。

## 2. 目标

1. 加密 zip（AES-256）在归档页**不需要密码即可列目录**（zip 条目名不入密）；双击加密条目预览、解压时弹**密码对话框**（Slint 新组件，掩码输入、可重试）。
2. 错误密码 ⇒ 中文提示「密码不正确，请重新输入。」、输入框清空、对话框不关；正确密码 ⇒ 正常预览 / 解压落盘。
3. zip / 7z / rar 三条读取链都接受密码：后端 `browse.rs`、`extract_selection.rs`、`preview.rs` 增加 `*_with_password` 变体（旧签名保留为 `None` 包装，Vue 端与既有调用不受影响）；7z / rar 加密头打开时列目录即提示密码。
4. 真机验收（release 打包产物，隔离沙箱）：错误密码 + 正确密码（预览 + 解压落盘）各出截图与盘上证据。

## 3. 范围

**做**：

- 后端：`browse.rs`（列目录改 `by_index_raw`、条目读取 `by_index_decrypt`、7z/rar 打开与读取带密码、密码错误标记 `__ARCHIVE_PASSWORD_REQUIRED__` / `__ARCHIVE_WRONG_PASSWORD__`）；`extract_selection.rs`、`preview.rs` 传递密码。
- 原生壳：`archive-password-dialog.slint` 新组件；`native_ui.rs` 三条路径（打开归档 / 预览 / 解压）接密码对话框；错误分类与中文文案。
- 规格 §6.12.4 新行 + §6.12.7 机器清单（新组件 5 个 `TouchArea`）。

**不做**：

- 密码记忆 / 落盘保存（只留内存，随归档页关闭清空）；
- 归档内条目的重命名 / 删除 / 写回归档本体；
- 预览正文 > 4 MB 截断提示；
- 其它 DPI、其它窗口尺寸、非 Windows 平台。

## 4. 夹具

| 文件 | 来源 | 内容 |
| --- | --- | --- |
| `locked.zip` | `browse.rs` 单测 `emit_aes_zip_fixture_when_env_is_set`（`SFM_AES_ZIP_FIXTURE_OUT` 环境变量驱动，`zip::AesMode::Aes256`） | `docs/readme.txt`（`encrypted readme 201\n`）、`top.txt`（`top secret 201\n`），密码 `fluxfile201` |

## 5. 轮次与判据

| 轮次 | 动作 | 判据 |
| --- | --- | --- |
| r1 | 打开加密 zip ⇒ 归档页列目录（无需密码）⇒ 双击 `docs` 目录 / 返回 ⇒ 双击 `top.txt` | 密码对话框出现（`b201r1-pw.png`）；页面标题「输入密码」、说明「这个归档条目已加密，需要密码才能预览。」 |
| r2 | 对话框里键入错误密码 → 点「确定」 | 错误行「密码不正确，请重新输入。」（`b201r2-wrong.png`）；对话框保持打开；盘上 `fixture/` 无新文件；点「取消」后对话框消失（`b201r2-cancel.png`） |
| r3 | 重新双击 `top.txt` → 键入正确密码 `fluxfile201` → 点「确定」 | 对话框关闭、右侧预览面板出现 `top.txt` 正文 `top secret 201`（`b201r3-preview.png`）；随后点「解压到同名文件夹」⇒ success toast「解压完成 · 已解压 2 项到 …\locked」；盘上 `locked\docs\readme.txt`、`locked\top.txt` 内容与夹具源一致（`fixture-tree.txt`） |

## 6. 坐标口径（客户端逻辑像素，scale 1.75，offset 0,0）

- 归档页行 0 命中点 `(330, 182)`（夹具目录平铺，只有 zip 一个文件）；行 0 名字 x≈74。
- 密码对话框面板 512×224 居中于 1280×720 ⇒ 面板原点 `(384, 248)`；输入框区域居中约 `(640, 342)`；「取消」中心 `(740, 432)`；「确定」中心 `(828, 432)`（与共享路径对话框确认键同坐标）。
- 对话框打开即聚焦密码输入框（`changed visible` 里 `password-input.focus()`），键入用探针 `type` 动词（小写字母 + 数字），确认用鼠标点「确定」而不是 Enter。
- toast 卡 x 904..1264、y 632..704，5 秒寿命 ⇒ 触发后 2 秒内截图。

## 7. 动作串（草案）

```
wait:12000; measure; mshot:nav; winmove:0,-80; wait:1500; dclickxy:330,182; wait:2500; mshot:archive
```

- r1：`… ; dclickxy:330,226; wait:1500; mshot:dotdir; ...`（具体行坐标见真机实测）⇒ 双击 `top.txt` ⇒ `mshot:pw`
- r2：`type:wrongpass; wait:500; clickxy:828,432; wait:1200; mshot:wrong; clickxy:740,432; wait:800; mshot:cancel`
- r3：双击 `top.txt` ⇒ `type:fluxfile201; clickxy:828,432; wait:1500; mshot:preview; clickxy:1036,72; wait:2500; mshot:toast`

## 8. 已知坑位（沿用批次 196 / 199 / 200）

1. 每轮夹具目录独立；窗口 `winmove:0,-80` 防底部裁切。
2. 验收判定行只在 stdout，必须重定向到 `<OutDir>\accept-run*.out.log`。
3. `mshot` 与 `crop` 同名互相覆盖，截图名错开。
4. 不碰用户正在运行的实例；只走 `.superpowers\sdd\b186-accept.ps1` 私有桌面沙箱。
5. `SFM_E2E_DATA_DIR` 在 release 编译掉：沙箱脚本自带「备份 → 验收 → 恢复」（`DATA_RESTORED … mismatches=0`）。
6. 打包只用 `scripts\build-release.cmd cargo-build-release`（后台跑、日志落 `reports/`、不挂 stdout 管道）。
7. 探针 `type` 只适合小写字母 / 数字（键位表没有 `:` 等）；密码 `fluxfile201` 在安全字符集内。

## 9. 收口

- 门禁：`npm run check` 全绿；`cargo test --lib archive` 全绿（含本批新增用例）。
- 打包：`scripts\build-release.cmd cargo-build-release`，日志 `reports\b201-build-release.log`。
- 文档：规格 §6.12.4 / §6.12.5 / §6.12.6 + 台账 `docs/open-items-2026-11-24.md` 末尾 + 交接文档。
