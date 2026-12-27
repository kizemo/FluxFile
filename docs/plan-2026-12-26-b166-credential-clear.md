# 批次 166 计划：原生壳凭据目录修复 ＋ 连接表单「清空已保存的密码」

- 日期：2026-12-26
- 版本：5.1.3（未升版、未发版、未提交）
- 前置：批次 165（网络驱动器接入原生壳）已完成并交付

## 1. 背景

批次 155 起原生壳接管远程连接的新增 / 编辑 / 删除，但存在两处遗留：

1. **凭据目录不一致（真实缺陷）**：`native_ui.rs` 的 `write_remote_connection` / `remove_remote_connection`
   把 DPAPI 密文交给 `crate::remote::save_credential(user_data_dir, …)`，落在
   `%APPDATA%\com.fluxfile.app\user-data\remote-credentials.json`；而所有读取端
   （`registry::resolve_connection` 与全部 Tauri 命令）一律读应用数据目录
   `%APPDATA%\com.fluxfile.app\remote-credentials.json`。后果：原生表单存的密码在打开连接时报
   「找不到加密记录」，删除连接也删不掉真正的密文。
2. **「显式清空密码」原生壳无入口**（§6.12.6 已登记边界）：编辑连接时密码框留空＝保留已存密码，
   但没有任何入口能把已存密码清掉（旧版 Vue 靠 `clearPassword` 标记），只能删除连接再重建。

## 2. 范围（已拍板）

1. `native_ui.rs`：`write_remote_connection` / `remove_remote_connection` 接收 `app_data_dir`，
   密文的写 / 删一律走应用数据目录；旧构建误写到 `user-data` 的遗留副本在保存新密码 / 清空 / 删除时一并清除。
   写盘顺序：新设密码＝先写密文后写表；清空 / 删除＝先写表后删密文（密文删失败只记日志）。
2. `remote-connection-form.slint`：面板 470 → 506 高，新增一行「清空已保存的密码」复选框
   （属性 `field-clear-password` / `can-clear-password`），仅当编辑的连接 `credentialKey` 非空时显示；
   勾选后保存 = 清掉密文并把连接表 `credentialKey` 置空；勾选优先于同时输入的密码。
   `app-shell.slint` 透传属性。TouchArea 9 → 10。
3. 单测：`native_ui.rs` 测试改用 `user-data` ＋ 根两个临时目录；新增「清空密码（含遗留副本）」
   「改密码清掉 user-data 遗留副本」两条；并在新增连接测试里用 `remote::resolve_connection` 验证内核能解出刚存的密码。
4. 文档 / 基线：`docs/ui-parity-spec-slint-rewrite.md` §6.12.4 / §6.12.5 / §6.12.6 / §6.12.7、
   `scripts/__tests__/scrim-coverage.test.mjs`（touchareas 96 → 97）。

## 3. 不做

- 网盘四家 OAuth 授权原生接线（体量大、无法无人值守真机闭环，留待后续批次）。
- 对「表里有 `credentialKey`、两处都无密文」的旧连接不做静默迁移，沿用既有报错并提示重新保存一次密码。
- 变更旧版 Vue 端任何代码。

## 4. 验收方案

- 门禁 `npm run check`；Rust 单测 `cargo test --lib`；release 打包 `scripts\build-release.cmd`。
- 真机三轮（`.superpowers/sdd/b166-accept.ps1`，探针 `b166-probe.ps1`，runner `b166-run-accept.ps1`；
  每轮先 restore 到 b159 基线再灌空连接表 `user-remote-connections.json`）：
  - t1：新建连接 Probe166（含密码）→ 保存 ⇒ 密文出现在应用数据根 vault（vault_added=1），
    `user-data\remote-credentials.json` 不存在 / 无新增项。
  - t2：新建后编辑 row 0 看「清空已保存的密码」行（截图 `t2-edit-before.png`）→ 点勾选（`t2-ticked.png`）
    → 保存 → 再打开编辑（`t2-edit-after.png`）：复选框区域 `404,499,472,30` 前后 diff 变化；
    `credentialKey` 为空、vault_added=0。
  - t3：新建后删除 row 0 并确认 ⇒ 连接表为空、vault_added=0（真实密文被删掉）。
- 收尾 restore 核对基线 `manifest=47 mismatches=0 … live_bytes=6028041`。
