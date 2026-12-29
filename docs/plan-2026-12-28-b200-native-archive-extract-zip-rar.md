# 批次 200 计划：归档解压写操作在 `.zip` 与 `.rar` 上的真机覆盖

## 1. 背景

批次 196 交付了原生壳的归档**写操作**（「解压到…」与「解压到同名文件夹」），但真机取证只用了 `.7z` 与 `.tar` 两种夹具（`_acceptance/b196-archive/*/fixture/` 里是 `sample.7z` / `sample.tar` / `sample2.tar`）。用户最常用的 `.zip` 与批次 199 刚验通的 `.rar` 从没有被真机解压过。

批次 199 补齐了 `.zip` / `.rar` 的**只读**链路（浏览、预览、错误文案中文化），并留下 `.rar` 夹具的生成入口（`src-tauri/src/archive/formats.rs` 的 `emit_rar_fixture_for_acceptance`）。

本批次只做一件事：把「解压到…」这条写操作在 `.zip` 与 `.rar` 上真机打通，缺什么补什么。

## 2. 目标

1. `.zip` 与 `.rar` 各出「整包解压 / 选区解压 / 解压到同名文件夹」的真机截图与盘上落盘证据。
2. 补一条「覆盖确认」的真机证据：目标已有同名文件时出现确认条，点「取消」后**零写入**。
3. 暴露出来的缺陷当场修（改完重跑门禁 → 重打包 → 复验），不留给下一批。

## 3. 范围

**做**：

- 归档页顶栏两个写操作按钮的真机点击与落盘结果。
- 应用内共享路径对话框（`DialogPurpose::ExtractTarget`）的确认路径。
- 归档内**目录**选区的展开解压（`collect_archive_descendants` 分支）。
- 覆盖确认条（`extract-confirm-visible`）。

**不做**（沿用批次 199 的遗留项）：

- 归档内条目的重命名 / 删除 / 拖出（用户数据写操作）。
- 预览正文 > 4 MB 的截断提示（排版崩溃史）。
- 单文件压缩（`.gz` / `.bz2` / `.xz`）的解压——后端本来就只把这七种格式当归档。

## 4. 夹具

| 文件 | 来源 | 内容 |
| --- | --- | --- |
| `sample.zip` | `.superpowers/sdd/b200-make-fixtures.mjs`（node 手写 zip，stored） | `payload/data/notes.txt`、`payload/data/extra.bin`、`top.txt`（3 文件 2 目录） |
| `bundle.rar` | `formats.rs` 的 `emit_rar_fixture_for_acceptance`（`#[ignore]`，`SFM_RAR_FIXTURE_OUT`） | `docs/readme.txt`、`root.txt`（2 文件） |

`sample.zip` 特意带显式目录条目，让归档根目录第一行就是 `payload` 目录，**单击**即可选区。

破坏性靶子全部落在 `_acceptance/b200-archive/rN/fixture/` 下，不碰用户真实数据，也不建在 `%TEMP%` 下。

## 5. 轮次与判据

每轮独占一个夹具目录（坑位：夹具目录一旦出现子文件夹，导航器会改成「文件夹优先」排序，双击归档的坐标就会偏）。

| 轮次 | 夹具 | 动作 | 判据 |
| --- | --- | --- | --- |
| r1 | `sample.zip` | 双击归档 → 点「解压到…」→ 路径框回车（默认目标 = 归档所在目录） | toast「已解压 **3** 项到 …」；盘上出现 `payload/data/notes.txt`、`payload/data/extra.bin`、`top.txt` |
| r2 | `sample.zip` | 双击归档 → **单击** `payload` 行 → 点「解压到…」→ 回车 | toast「已解压 **2** 项」；盘上只有 `payload/…` 两个文件，**没有** `top.txt` |
| r3 | `sample.zip` | 双击归档 → 点「解压到同名文件夹」 | toast「已解压 3 项」；盘上出现 `sample/payload/…` 与 `sample/top.txt` |
| r4 | `bundle.rar` | 双击归档 → 点「解压到…」→ 回车 | toast「已解压 **2** 项」；盘上出现 `docs/readme.txt`、`root.txt` |
| r5 | `bundle.rar` | 双击归档 → 点「解压到同名文件夹」 | toast「已解压 2 项」；盘上出现 `bundle/docs/readme.txt`、`bundle/root.txt` |
| r6 | `sample.zip` | 双击归档 → 点「解压到同名文件夹」×2 → 确认条出现 → 点「取消」 | 第二次出现确认条「目标文件夹已有 3 个同名文件，覆盖它们？」；点「取消」后文件**内容与修改时间不变** |

## 6. 坐标口径（客户端逻辑像素，scale 1.75，offset 0,0）

- 内容区左边距 54px，顶栏高 48px ⇒ 归档页原点在 client (54, 48)。
- 归档页行高 44px，列表从页内 y=48 开始 ⇒ **行 0 命中点 y = 118**，名字文字 x = 74。
- 顶栏按钮（页内 y=8，高 32 ⇒ client y 中心 72）：
  - 「解压到同名文件夹」页内 x = 宽−300、宽 112 ⇒ client x **1036**；
  - 「解压到…」页内 x = 宽−180、宽 88 ⇒ client x **1144**。
- 覆盖确认条在页底：「取消」client **(1124, 692)**，「覆盖」client **(1220, 692)**。
- 共享路径对话框：面板 512×224 居中于窗口 ⇒ 确认键「解压」client **(828, 432)**，但**优先用回车**（对话框打开时焦点在路径框且预填路径全选，见 `modal-dialog.slint` 批次 148 注释）。
- toast 卡 x 904..1264、y 632..704，生命周期 5 秒 ⇒ 触发后 2 秒内截图。

## 7. 动作串

```
wait:12000; measure; mshot:nav; winmove:0,-80; wait:1500; dclickxy:330,182; wait:2500; mshot:archive; clickxy:1144,72; wait:1200; mshot:dialog; key:enter; wait:1500; mshot:win-toast; crop:toast,880,600,1280,712
```

- 「解压到同名文件夹」把 `clickxy:1144,72` 换成 `clickxy:1036,72`，并**去掉** `key:enter`（该按钮不经过对话框）。
- 选区解压在 `dclickxy` 之后插 `clickxy:120,118`（单击 `payload` 行）。
- 覆盖确认在第二次「解压到同名文件夹」之后插 `mshot:confirm; crop:confirm,700,640,1280,720`，再 `clickxy:1124,692`（取消）。

## 8. 已知坑位（沿用批次 196 / 199）

1. **每轮夹具目录必须独立**：夹具目录出现子文件夹后导航器改「文件夹优先」排序，双击归档坐标会偏。
2. **窗口要上移**：`winmove:0,-80`，否则窗口底部的确认条 / 提示行被裁掉。
3. **验收判定行只在 stdout**：必须把探针输出重定向到 `<OutDir>\accept.out.log`。
4. **`mshot` 与 `crop` 同名会互相覆盖**：截图名要错开。
5. **不要碰用户正在运行的实例**（pid 34620）：验收只走 `.superpowers\sdd\b186-accept.ps1` 的私有桌面沙箱。
6. **`SFM_E2E_DATA_DIR` 在 release 构建里被编译掉**：真机验收走「备份 → 灌夹具 → 验收 → 恢复」，`DATA_RESTORED files=… mismatches=0` 才是全绿。
7. **探针 `type` 动词打不了绝对路径**（键位表没有 `:` 与 `\`）⇒ 本批次**不输入路径**，用对话框的预填默认值。

## 9. 缺陷预案

已知风险点：解压失败时 toast 的描述直接用后端英文原句（`native_ui.rs` 的 `run_archive_extract`：`Err(message) => push_toast(app, state, "解压失败", &message, "error")`），而 `extract_selection.rs` 的错误全是英文（`Failed to write '…'` / `Unsafe archive entry path: …` / `Archive file not found: …`）。按 AGENTS.md §1，界面文案必须是简体中文 ⇒ 若真机出现英文描述，本批次当场加中文映射并补单测。

## 10. 收口

- 门禁：`npm run check`（一条命令跑完 ts + eslint + stylelint + 单测 + changelog + 文档校验）全绿。
- Rust：`cargo test --lib archive` 全绿。
- 打包：`scripts\build-release.cmd cargo-build-release`（后台跑，日志落 `reports/`，不挂 stdout 管道）。
- 文档：规格 §6.12.4 / §6.12.5 / §6.12.6 更新 + 台账末尾三行 + 本计划 + 交接文档。
